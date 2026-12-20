# Записи 676001–677000

[По модулям](README.md) · [Предыдущий том](symbols-0676.md) · [Следующий том](symbols-0678.md)

<a id="sym-676001"></a>

## UE::Geometry::TBackgroundModelingComputeSource::CheckStatus

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BackgroundModelingComputeSource.h, строка 323 · function

```
TBackgroundModelingComputeSource<OpType,OpTypeFactory>::FStatus UE::Geometry::TBackgroundModelingComputeSource::CheckStatus() const
```

AST · строки 323–362

```
325 Объявляет — FStatus Status;
327 Если (bWaitingForActiveTasksToFinish)
329   Записывает в Status.TaskStatus значение EBackgroundComputeTaskStatus::InProgress
330   Записывает в Status.ElapsedTime значение AccumTime - LastStartTime
332 Иначе
332   Если (ActiveBackgroundTask == nullptr)
334     Записывает в Status.TaskStatus значение EBackgroundComputeTaskStatus::NotComputing
335     Записывает в Status.ElapsedTime значение AccumTime - LastInvalidateTime
337   Иначе
337     Если (!ActiveBackgroundTask->IsDone())
339       Записывает в Status.TaskStatus значение EBackgroundComputeTaskStatus::InProgress
340       Записывает в Status.ElapsedTime значение AccumTime - LastStartTime
342     Иначе
342       Если (ActiveBackgroundTask->GetTask().IsAborted())
344         Записывает в Status.TaskStatus значение EBackgroundComputeTaskStatus::Aborted
345         Записывает в Status.ElapsedTime значение LastInvalidateTime - LastStartTime
347       Иначе
349         Если (TaskState == EBackgroundComputeTaskState::ComputingResult)
351           Записывает в LastEndTime значение AccumTime
355         Записывает в Status.TaskStatus значение (TaskState == EBackgroundComputeTaskState::WaitingToCancel ? EBackgroundComputeTaskStatus::DirtyResultAvailable : EBackgroundComputeTaskStatus::ValidResultAvailable)
358         Записывает в Status.ElapsedTime значение LastEndTime - LastStartTime
361 Возвращает Status
```

<a id="sym-676002"></a>

## UE::Geometry::TBackgroundModelingComputeSource::ExtractResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BackgroundModelingComputeSource.h, строка 367 · function

```
TUniquePtr<OpType> UE::Geometry::TBackgroundModelingComputeSource::ExtractResult()
```

AST · строки 367–386

```
369 Вызывает check(ActiveBackgroundTask != nullptr && ActiveBackgroundTask->IsDone())
370 Объявляет — TUniquePtr<OpType> Result = ActiveBackgroundTask->GetTask().ExtractOperator();
372 Операция — delete ActiveBackgroundTask
373 Записывает в ActiveBackgroundTask значение nullptr
376 Если (TaskState != EBackgroundComputeTaskState::WaitingToCancel)
378   Записывает в TaskState значение EBackgroundComputeTaskState::NotActive
380 Иначе
382   Вызывает StartNewCompute()
385 Возвращает Result
```

<a id="sym-676003"></a>

## UE::Geometry::FMeshBoundaryCache::Calculate

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BaseOps/SimpleMeshProcessingBaseOp.h, строка 24 · prototype

```
UE_API void UE::Geometry::FMeshBoundaryCache::Calculate(const FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0676.md#sym-675780)

<a id="sym-676004"></a>

## UE::Geometry::FSimpleMeshProcessingBaseOp::FSimpleMeshProcessingBaseOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BaseOps/SimpleMeshProcessingBaseOp.h, строка 38 · prototype

```
UE_API UE::Geometry::FSimpleMeshProcessingBaseOp::FSimpleMeshProcessingBaseOp(const FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-0676.md#sym-675782)

<a id="sym-676005"></a>

## UE::Geometry::FSimpleMeshProcessingBaseOp::~FSimpleMeshProcessingBaseOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BaseOps/SimpleMeshProcessingBaseOp.h, строка 40 · prototype

```
UE::Geometry::FSimpleMeshProcessingBaseOp::~FSimpleMeshProcessingBaseOp()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676006"></a>

## UE::Geometry::FSimpleMeshProcessingBaseOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BaseOps/SimpleMeshProcessingBaseOp.h, строка 43 · prototype

```
UE_API void UE::Geometry::FSimpleMeshProcessingBaseOp::SetTransform(const FTransformSRT3d & XForm)
```

[Разбор связанной реализации](symbols-0676.md#sym-675783)

Комментарий исходника

```
set ability on protected transform.
```

<a id="sym-676007"></a>

## UE::Geometry::FSimpleMeshProcessingBaseOp::UpdateResultMeshPositions

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BaseOps/SimpleMeshProcessingBaseOp.h, строка 46 · prototype

```
UE_API void UE::Geometry::FSimpleMeshProcessingBaseOp::UpdateResultMeshPositions()
```

[Разбор связанной реализации](symbols-0676.md#sym-675784)

Комментарий исходника

```
copy the PositionBuffer locations back to the ResultMesh
```

<a id="sym-676008"></a>

## UE::Geometry::FSimpleMeshProcessingBaseOp::UpdateResultMeshNormals

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BaseOps/SimpleMeshProcessingBaseOp.h, строка 49 · prototype

```
UE_API void UE::Geometry::FSimpleMeshProcessingBaseOp::UpdateResultMeshNormals()
```

[Разбор связанной реализации](symbols-0676.md#sym-675785)

Комментарий исходника

```
recompute noramls of ResultMesh
```

<a id="sym-676009"></a>

## UE::Geometry::FVoxelBaseOp::~FVoxelBaseOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BaseOps/VoxelBaseOp.h, строка 19 · prototype

```
UE::Geometry::FVoxelBaseOp::~FVoxelBaseOp()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676010"></a>

## UE::Geometry::FVoxelBaseOp::GetAverageTranslation

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BaseOps/VoxelBaseOp.h, строка 33 · function

```
FVector3d UE::Geometry::FVoxelBaseOp::GetAverageTranslation(TArrayView<const TransformType> Transforms)
```

AST · строки 33–46

```
35 Если (Transforms.IsEmpty())
37   Возвращает FVector3d::ZeroVector
40 Объявляет — FVector3d Avg(0, 0, 0);
41 Перебор — for (const FTransformSRT3d& Transform : Transforms)
43   Обновляет Avg операцией += с Transform.GetTranslation()
45 Возвращает Avg / double(Transforms.Num())
```

<a id="sym-676011"></a>

## UE::Geometry::FVoxelBaseOp::PostProcessResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BaseOps/VoxelBaseOp.h, строка 48 · prototype

```
UE_API void UE::Geometry::FVoxelBaseOp::PostProcessResult(FProgressCancel * Progress,double MeshCellSize)
```

[Разбор связанной реализации](symbols-0676.md#sym-675786)

<a id="sym-676012"></a>

## UE::Geometry::FEditNormalsOp::~FEditNormalsOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CleaningOps/EditNormalsOp.h, строка 50 · prototype

```
UE::Geometry::FEditNormalsOp::~FEditNormalsOp()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676013"></a>

## UE::Geometry::FEditNormalsOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CleaningOps/EditNormalsOp.h, строка 69 · prototype

```
UE_API void UE::Geometry::FEditNormalsOp::SetTransform(const FTransformSRT3d & Transform)
```

[Разбор связанной реализации](symbols-0676.md#sym-675787)

<a id="sym-676014"></a>

## UE::Geometry::FEditNormalsOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CleaningOps/EditNormalsOp.h, строка 75 · prototype

```
UE_API void UE::Geometry::FEditNormalsOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675788)

<a id="sym-676015"></a>

## UE::Geometry::FEditNormalsOp::CalculateResultWholeMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CleaningOps/EditNormalsOp.h, строка 78 · prototype

```
UE_API void UE::Geometry::FEditNormalsOp::CalculateResultWholeMesh(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675789)

<a id="sym-676016"></a>

## UE::Geometry::FEditNormalsOp::CalculateResultSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CleaningOps/EditNormalsOp.h, строка 79 · prototype

```
UE_API void UE::Geometry::FEditNormalsOp::CalculateResultSelection(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675794)

<a id="sym-676017"></a>

## UE::Geometry::FHoleFillOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CleaningOps/HoleFillOp.h, строка 67 · prototype

```
UE_API void UE::Geometry::FHoleFillOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675806)

Комментарий исходника

```
FDynamicMeshOperator implementation
```

<a id="sym-676018"></a>

## UE::Geometry::FHoleFillOp::FillSingleTriangleHole

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CleaningOps/HoleFillOp.h, строка 69 · prototype

```
UE_API bool UE::Geometry::FHoleFillOp::FillSingleTriangleHole(const FEdgeLoop & Loop,int32 & NewGroupID)
```

[Разбор связанной реализации](symbols-0676.md#sym-675805)

<a id="sym-676019"></a>

## UE::Geometry::FRemeshMeshOp::~FRemeshMeshOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CleaningOps/RemeshMeshOp.h, строка 55 · prototype

```
UE::Geometry::FRemeshMeshOp::~FRemeshMeshOp()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676020"></a>

## UE::Geometry::FRemeshMeshOp::SetUserSpecifiedConstraints

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CleaningOps/RemeshMeshOp.h, строка 124 · prototype

```
UE_API void UE::Geometry::FRemeshMeshOp::SetUserSpecifiedConstraints(const FMeshConstraints & Constraints)
```

[Разбор связанной реализации](symbols-0676.md#sym-675809)

Комментарий исходника

```
Add arbitrary mesh constraints besides the boundary/seam constraints that are computed by this op
```

<a id="sym-676021"></a>

## UE::Geometry::FRemeshMeshOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CleaningOps/RemeshMeshOp.h, строка 126 · prototype

```
UE_API void UE::Geometry::FRemeshMeshOp::SetTransform(const FTransformSRT3d & Transform)
```

[Разбор связанной реализации](symbols-0676.md#sym-675808)

<a id="sym-676022"></a>

## UE::Geometry::FRemeshMeshOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CleaningOps/RemeshMeshOp.h, строка 131 · prototype

```
UE_API void UE::Geometry::FRemeshMeshOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675810)

Комментарий исходника

```

FDynamicMeshOperator implementation
```

<a id="sym-676023"></a>

## UE::Geometry::FRemeshMeshOp::CalculateTargetEdgeLength

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CleaningOps/RemeshMeshOp.h, строка 135 · prototype

```
UE_API double UE::Geometry::FRemeshMeshOp::CalculateTargetEdgeLength(const FDynamicMesh3 * Mesh,int TargetTriCount,double PrecomputedMeshArea=0.0)
```

[Разбор связанной реализации](symbols-0676.md#sym-675812)

<a id="sym-676024"></a>

## UE::Geometry::FRemeshMeshOp::CreateRemesher

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CleaningOps/RemeshMeshOp.h, строка 140 · prototype

```
UE_API TUniquePtr<FRemesher> UE::Geometry::FRemeshMeshOp::CreateRemesher(ERemeshType Type,FDynamicMesh3 * TargetMesh)
```

[Разбор связанной реализации](symbols-0676.md#sym-675807)

<a id="sym-676025"></a>

## UE::Geometry::FRemoveOccludedTrianglesOp::~FRemoveOccludedTrianglesOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CleaningOps/RemoveOccludedTrianglesOp.h, строка 22 · prototype

```
UE::Geometry::FRemoveOccludedTrianglesOp::~FRemoveOccludedTrianglesOp()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676026"></a>

## UE::Geometry::FRemoveOccludedTrianglesOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CleaningOps/RemoveOccludedTrianglesOp.h, строка 73 · prototype

```
UE_API void UE::Geometry::FRemoveOccludedTrianglesOp::SetTransform(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0676.md#sym-675813)

<a id="sym-676027"></a>

## UE::Geometry::FRemoveOccludedTrianglesOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CleaningOps/RemoveOccludedTrianglesOp.h, строка 79 · prototype

```
UE_API void UE::Geometry::FRemoveOccludedTrianglesOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675814)

<a id="sym-676028"></a>

## UE::Geometry::FBooleanMeshesOp::~FBooleanMeshesOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/BooleanMeshesOp.h, строка 59 · prototype

```
UE::Geometry::FBooleanMeshesOp::~FBooleanMeshesOp()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676029"></a>

## UE::Geometry::FBooleanMeshesOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/BooleanMeshesOp.h, строка 76 · prototype

```
UE_API void UE::Geometry::FBooleanMeshesOp::SetTransform(const FTransformSRT3d & Transform)
```

[Разбор связанной реализации](symbols-0676.md#sym-675818)

<a id="sym-676030"></a>

## UE::Geometry::FBooleanMeshesOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/BooleanMeshesOp.h, строка 82 · prototype

```
UE_API void UE::Geometry::FBooleanMeshesOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675819)

<a id="sym-676031"></a>

## UE::Geometry::FBooleanMeshesOp::GetCreatedBoundaryEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/BooleanMeshesOp.h, строка 85 · function

```
const TArray<int> & UE::Geometry::FBooleanMeshesOp::GetCreatedBoundaryEdges() const
```

Границы Ctags · строки 85–88

```
87 Возвращает CreatedBoundaryEdges
```

<a id="sym-676032"></a>

## UE::Geometry::FCubeGridBooleanOp::~FCubeGridBooleanOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/CubeGridBooleanOp.h, строка 27 · prototype

```
UE::Geometry::FCubeGridBooleanOp::~FCubeGridBooleanOp()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676033"></a>

## UE::Geometry::FCubeGridBooleanOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/CubeGridBooleanOp.h, строка 102 · prototype

```
UE_API void UE::Geometry::FCubeGridBooleanOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675826)

<a id="sym-676034"></a>

## UE::Geometry::FCurveSweepOp::~FCurveSweepOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/CurveSweepOp.h, строка 31 · prototype

```
UE::Geometry::FCurveSweepOp::~FCurveSweepOp()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676035"></a>

## UE::Geometry::FCurveSweepOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/CurveSweepOp.h, строка 82 · prototype

```
UE_API void UE::Geometry::FCurveSweepOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675827)

<a id="sym-676036"></a>

## UE::Geometry::FMirrorOp::~FMirrorOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/MirrorOp.h, строка 20 · prototype

```
UE::Geometry::FMirrorOp::~FMirrorOp()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676037"></a>

## UE::Geometry::FMirrorOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/MirrorOp.h, строка 48 · prototype

```
UE_API void UE::Geometry::FMirrorOp::SetTransform(const FTransformSRT3d & Transform)
```

[Разбор связанной реализации](symbols-0676.md#sym-675829)

<a id="sym-676038"></a>

## UE::Geometry::FMirrorOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/MirrorOp.h, строка 54 · prototype

```
UE_API void UE::Geometry::FMirrorOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675830)

<a id="sym-676039"></a>

## UE::Geometry::FSelfUnionMeshesOp::~FSelfUnionMeshesOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/SelfUnionMeshesOp.h, строка 19 · prototype

```
UE::Geometry::FSelfUnionMeshesOp::~FSelfUnionMeshesOp()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676040"></a>

## UE::Geometry::FSelfUnionMeshesOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/SelfUnionMeshesOp.h, строка 32 · prototype

```
UE_API void UE::Geometry::FSelfUnionMeshesOp::SetTransform(const FTransformSRT3d & Transform)
```

[Разбор связанной реализации](symbols-0676.md#sym-675831)

<a id="sym-676041"></a>

## UE::Geometry::FSelfUnionMeshesOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/SelfUnionMeshesOp.h, строка 38 · prototype

```
UE_API void UE::Geometry::FSelfUnionMeshesOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675832)

<a id="sym-676042"></a>

## UE::Geometry::FSelfUnionMeshesOp::GetCreatedBoundaryEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/SelfUnionMeshesOp.h, строка 41 · function

```
TArray<int> UE::Geometry::FSelfUnionMeshesOp::GetCreatedBoundaryEdges() const
```

AST · строки 41–44

```
43 Возвращает CreatedBoundaryEdges
```

<a id="sym-676043"></a>

## UE::Geometry::FVoxelBlendMeshesOp::~FVoxelBlendMeshesOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/VoxelBlendMeshesOp.h, строка 21 · prototype

```
UE::Geometry::FVoxelBlendMeshesOp::~FVoxelBlendMeshesOp()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676044"></a>

## UE::Geometry::FVoxelBlendMeshesOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/VoxelBlendMeshesOp.h, строка 36 · prototype

```
UE_API void UE::Geometry::FVoxelBlendMeshesOp::SetTransform(const FTransformSRT3d & Transform)
```

[Разбор связанной реализации](symbols-0676.md#sym-675834)

<a id="sym-676045"></a>

## UE::Geometry::FVoxelBlendMeshesOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/VoxelBlendMeshesOp.h, строка 42 · prototype

```
UE_API void UE::Geometry::FVoxelBlendMeshesOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675835)

<a id="sym-676046"></a>

## UE::Geometry::FVoxelMorphologyMeshesOp::~FVoxelMorphologyMeshesOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/VoxelMorphologyMeshesOp.h, строка 42 · prototype

```
UE::Geometry::FVoxelMorphologyMeshesOp::~FVoxelMorphologyMeshesOp()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676047"></a>

## UE::Geometry::FVoxelMorphologyMeshesOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/VoxelMorphologyMeshesOp.h, строка 55 · prototype

```
UE_API void UE::Geometry::FVoxelMorphologyMeshesOp::SetTransform(const FTransformSRT3d & Transform)
```

[Разбор связанной реализации](symbols-0676.md#sym-675838)

<a id="sym-676048"></a>

## UE::Geometry::FVoxelMorphologyMeshesOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/VoxelMorphologyMeshesOp.h, строка 61 · prototype

```
UE_API void UE::Geometry::FVoxelMorphologyMeshesOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675839)

<a id="sym-676049"></a>

## UE::Geometry::FVoxelSolidifyMeshesOp::~FVoxelSolidifyMeshesOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/VoxelSolidifyMeshesOp.h, строка 21 · prototype

```
UE::Geometry::FVoxelSolidifyMeshesOp::~FVoxelSolidifyMeshesOp()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676050"></a>

## UE::Geometry::FVoxelSolidifyMeshesOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/VoxelSolidifyMeshesOp.h, строка 35 · prototype

```
UE_API void UE::Geometry::FVoxelSolidifyMeshesOp::SetTransform(const FTransformSRT3d & Transform)
```

[Разбор связанной реализации](symbols-0676.md#sym-675843)

<a id="sym-676051"></a>

## UE::Geometry::FVoxelSolidifyMeshesOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CompositionOps/VoxelSolidifyMeshesOp.h, строка 41 · prototype

```
UE_API void UE::Geometry::FVoxelSolidifyMeshesOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675844)

<a id="sym-676052"></a>

## UE::Geometry::FGenerateCrossSectionOp::~FGenerateCrossSectionOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CurveOps/GenerateCrossSectionOp.h, строка 22 · prototype

```
UE::Geometry::FGenerateCrossSectionOp::~FGenerateCrossSectionOp()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676053"></a>

## UE::Geometry::FGenerateCrossSectionOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CurveOps/GenerateCrossSectionOp.h, строка 29 · prototype

```
UE_API void UE::Geometry::FGenerateCrossSectionOp::SetTransform(const FTransformSRT3d & Transform)
```

[Разбор связанной реализации](symbols-0676.md#sym-675847)

<a id="sym-676054"></a>

## UE::Geometry::FGenerateCrossSectionOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CurveOps/GenerateCrossSectionOp.h, строка 35 · prototype

```
UE_API void UE::Geometry::FGenerateCrossSectionOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675848)

<a id="sym-676055"></a>

## UE::Geometry::FGenerateCrossSectionOp::GetCutLoops

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CurveOps/GenerateCrossSectionOp.h, строка 39 · prototype

```
UE_API TArray<TArray<FVector3d>> UE::Geometry::FGenerateCrossSectionOp::GetCutLoops() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675849)

<a id="sym-676056"></a>

## UE::Geometry::FGenerateCrossSectionOp::GetCutSpans

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CurveOps/GenerateCrossSectionOp.h, строка 40 · prototype

```
UE_API TArray<TArray<FVector3d>> UE::Geometry::FGenerateCrossSectionOp::GetCutSpans() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675850)

<a id="sym-676057"></a>

## UGenerateCrossSectionOpFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CurveOps/GenerateCrossSectionOp.h, строка 60 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UGenerateCrossSectionOpFactory::MakeNewOperator()
```

[Разбор связанной реализации](symbols-0676.md#sym-675851)

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-676058"></a>

## UE::Geometry::FTriangulateCurvesOp::~FTriangulateCurvesOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CurveOps/TriangulateCurvesOp.h, строка 97 · prototype

```
UE::Geometry::FTriangulateCurvesOp::~FTriangulateCurvesOp()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676059"></a>

## UE::Geometry::FTriangulateCurvesOp::AddSpline

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CurveOps/TriangulateCurvesOp.h, строка 104 · prototype

```
UE_API void UE::Geometry::FTriangulateCurvesOp::AddSpline(USplineComponent * Spline,double ErrorTolerance)
```

[Разбор связанной реализации](symbols-0676.md#sym-675852)

Комментарий исходника

```
Sample a spline with the given ErrorTolerance and add it as a curve
```

<a id="sym-676060"></a>

## UE::Geometry::FTriangulateCurvesOp::AddWorldCurve

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CurveOps/TriangulateCurvesOp.h, строка 111 · prototype

```
UE_API void UE::Geometry::FTriangulateCurvesOp::AddWorldCurve(TArrayView<const FVector3d> WorldSpaceVertices,bool bClosed,const FTransform & ReferenceTransform)
```

[Разбор связанной реализации](symbols-0676.md#sym-675853)

Комментарий исходника

```
Add a curve in world space
@param WorldSpaceVertices The vertices of the curve, in world space
@param bClosed Whether the curve is closed, i.e. should include an edge from the last vertex back to the first vertex
@param ReferenceTransform The transform that would take the curve vertices from local space to world space
Note: The first curve's Reference Transform is used as the local reference frame for the triangulation, and will be the operator's Result Transform
```

<a id="sym-676061"></a>

## UE::Geometry::FTriangulateCurvesOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CurveOps/TriangulateCurvesOp.h, строка 146 · prototype

```
UE_API void UE::Geometry::FTriangulateCurvesOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675854)

Комментарий исходника

```

FDynamicMeshOperator interface
```

<a id="sym-676062"></a>

## UE::Geometry::FTriangulateCurvesOp::ApplyThickness

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CurveOps/TriangulateCurvesOp.h, строка 162 · prototype

```
UE_API void UE::Geometry::FTriangulateCurvesOp::ApplyThickness(double UseUVScaleFactor)
```

[Разбор связанной реализации](symbols-0676.md#sym-675861)

<a id="sym-676063"></a>

## UE::Geometry::FEdgeLoopInsertionOp::~FEdgeLoopInsertionOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CuttingOps/EdgeLoopInsertionOp.h, строка 21 · prototype

```
UE::Geometry::FEdgeLoopInsertionOp::~FEdgeLoopInsertionOp()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676064"></a>

## UE::Geometry::FEdgeLoopInsertionOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CuttingOps/EdgeLoopInsertionOp.h, строка 47 · prototype

```
UE_API void UE::Geometry::FEdgeLoopInsertionOp::SetTransform(const FTransformSRT3d & Transform)
```

[Разбор связанной реализации](symbols-0676.md#sym-675862)

<a id="sym-676065"></a>

## UE::Geometry::FEdgeLoopInsertionOp::GetLoopEdgeLocations

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CuttingOps/EdgeLoopInsertionOp.h, строка 54 · prototype

```
UE_API void UE::Geometry::FEdgeLoopInsertionOp::GetLoopEdgeLocations(TArray<TPair<FVector3d,FVector3d>> & EndPointPairsOut) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675863)

Комментарий исходника

```
Converts LoopEids into pairs of endpoints, since ResultMesh is inaccessible without
extracting it. Can be used to render the added loops.
Clears EndPointPairsOut before use.
```

<a id="sym-676066"></a>

## UE::Geometry::FEdgeLoopInsertionOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CuttingOps/EdgeLoopInsertionOp.h, строка 57 · prototype

```
UE_API void UE::Geometry::FEdgeLoopInsertionOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675864)

Комментарий исходника

```
FDynamicMeshOperator implementation
```

<a id="sym-676067"></a>

## UE::Geometry::FGroupEdgeInsertionOp::~FGroupEdgeInsertionOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CuttingOps/GroupEdgeInsertionOp.h, строка 22 · prototype

```
UE::Geometry::FGroupEdgeInsertionOp::~FGroupEdgeInsertionOp()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676068"></a>

## UE::Geometry::FGroupEdgeInsertionOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CuttingOps/GroupEdgeInsertionOp.h, строка 50 · prototype

```
UE_API void UE::Geometry::FGroupEdgeInsertionOp::SetTransform(const FTransformSRT3d & Transform)
```

[Разбор связанной реализации](symbols-0676.md#sym-675865)

<a id="sym-676069"></a>

## UE::Geometry::FGroupEdgeInsertionOp::GetEdgeLocations

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CuttingOps/GroupEdgeInsertionOp.h, строка 57 · prototype

```
UE_API void UE::Geometry::FGroupEdgeInsertionOp::GetEdgeLocations(TArray<TPair<FVector3d,FVector3d>> & EndPointPairsOut) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675866)

Комментарий исходника

```
Converts GroupEdgeEids into pairs of endpoints, since ResultMesh is inaccessible without
extracting it. Can be used to render the added loops.
Clears EndPointPairsOut before use.
```

<a id="sym-676070"></a>

## UE::Geometry::FGroupEdgeInsertionOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CuttingOps/GroupEdgeInsertionOp.h, строка 60 · prototype

```
UE_API void UE::Geometry::FGroupEdgeInsertionOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675867)

Комментарий исходника

```
FDynamicMeshOperator implementation
```

<a id="sym-676071"></a>

## UE::Geometry::FPlaneCutOp::~FPlaneCutOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CuttingOps/PlaneCutOp.h, строка 21 · prototype

```
UE::Geometry::FPlaneCutOp::~FPlaneCutOp()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676072"></a>

## UE::Geometry::FPlaneCutOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CuttingOps/PlaneCutOp.h, строка 34 · prototype

```
UE_API void UE::Geometry::FPlaneCutOp::SetTransform(const FTransformSRT3d & Transform)
```

[Разбор связанной реализации](symbols-0676.md#sym-675868)

<a id="sym-676073"></a>

## UE::Geometry::FPlaneCutOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/CuttingOps/PlaneCutOp.h, строка 40 · prototype

```
UE_API void UE::Geometry::FPlaneCutOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675869)

<a id="sym-676074"></a>

## UE::Geometry::FExtrudeOp::~FExtrudeOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/ExtrudeOp.h, строка 49 · prototype

```
UE::Geometry::FExtrudeOp::~FExtrudeOp()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676075"></a>

## UE::Geometry::FExtrudeOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/ExtrudeOp.h, строка 71 · function

```
void UE::Geometry::FExtrudeOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–74

```
73 Записывает в ResultTransform значение Transform
```

<a id="sym-676076"></a>

## UE::Geometry::FExtrudeOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/ExtrudeOp.h, строка 77 · prototype

```
UE_API void UE::Geometry::FExtrudeOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675871)

Комментарий исходника

```
FDynamicMeshOperator implementation
```

<a id="sym-676077"></a>

## UE::Geometry::FExtrudeOp::BooleanExtrude

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/ExtrudeOp.h, строка 80 · prototype

```
UE_API bool UE::Geometry::FExtrudeOp::BooleanExtrude(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675872)

<a id="sym-676078"></a>

## UE::Geometry::FExtrudeOp::MoveAndStitchExtrude

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/ExtrudeOp.h, строка 81 · prototype

```
UE_API bool UE::Geometry::FExtrudeOp::MoveAndStitchExtrude(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675876)

<a id="sym-676079"></a>

## UE::Geometry::FLatticeDeformerOp::FLatticeDeformerOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/LatticeDeformerOp.h, строка 21 · prototype

```
UE_API UE::Geometry::FLatticeDeformerOp::FLatticeDeformerOp(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> InOriginalMesh,TSharedPtr<UE::Geometry::FFFDLattice,ESPMode::ThreadSafe> InLattice,const TArray<FVector3d> & InLatticeControlPoints,UE::Geometry::ELatticeInterpolation InInterpolationType,bool bInDeformNormals)
```

Реализация для этой записи пока не установлена.

<a id="sym-676080"></a>

## UE::Geometry::FLatticeDeformerOp::FLatticeDeformerOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/LatticeDeformerOp.h, строка 27 · prototype

```
UE_API UE::Geometry::FLatticeDeformerOp::FLatticeDeformerOp(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> InOriginalMesh,TSharedPtr<FDynamicSubmesh3,ESPMode::ThreadSafe> InSubmesh,FTransform3d InWorldTransform,TSharedPtr<UE::Geometry::FFFDLattice,ESPMode::ThreadSafe> InLattice,const TArray<FVector3d> & InLatticeControlPoints,UE::Geometry::ELatticeInterpolation InInterpolationType,bool bInDeformNormals)
```

Реализация для этой записи пока не установлена.

<a id="sym-676081"></a>

## UE::Geometry::FLatticeDeformerOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/LatticeDeformerOp.h, строка 36 · prototype

```
UE_API void UE::Geometry::FLatticeDeformerOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675880)

Комментарий исходника

```
FDynamicMeshOperator implementation
```

<a id="sym-676082"></a>

## UE::Geometry::FMeshOffsetBaseOp::FMeshOffsetBaseOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/MeshOffsetOps.h, строка 31 · function

```
UE::Geometry::FMeshOffsetBaseOp::FMeshOffsetBaseOp(const FDynamicMesh3 * Mesh)
```

AST · строки 31–31

```
31 Инициализирует — : FSimpleMeshProcessingBaseOp(Mesh)
31 Пустое тело функции.
```

<a id="sym-676083"></a>

## UE::Geometry::FMeshOffsetBaseOp::CalculateOffset

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/MeshOffsetOps.h, строка 35 · prototype

```
void UE::Geometry::FMeshOffsetBaseOp::CalculateOffset(FProgressCancel * Progress)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-676084"></a>

## UE::Geometry::FMeshOffsetBaseOp::GetOffsetDistance

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/MeshOffsetOps.h, строка 54 · function

```
double UE::Geometry::FMeshOffsetBaseOp::GetOffsetDistance(int32 VertexID,double DefaultValue=1.0) const
```

AST · строки 54–59

```
56 Объявляет — double Weight = (bUseWeightMap) ? WeightMap->GetValue(VertexID) : DefaultValue;
57 Записывает в Weight значение FMathd::Clamp(Weight, 0.0, 1.0)
58 Возвращает OffsetSign * OffsetRange.Interpolate(Weight)
```

<a id="sym-676085"></a>

## UE::Geometry::FMeshOffsetBaseOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/MeshOffsetOps.h, строка 62 · function

```
void UE::Geometry::FMeshOffsetBaseOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 62–125

```
64 Вызывает BoundaryCache.Calculate(*ResultMesh)
66 Если (bCreateShell)
68   Вызывает check(BoundaryLoops.IsValid())
70   Объявляет — FDynamicMesh3 InnerMesh;
71   Вызывает InnerMesh.Copy(*ResultMesh)
72   Объявляет — bool bIsPositiveOffset = (OffsetSign >= 0);
73   Если (bIsPositiveOffset)
75     Вызывает InnerMesh.ReverseOrientation()
78   Вызывает CalculateOffset(Progress)
79   Вызывает UpdateResultMeshPositions()
81   Если (!bIsPositiveOffset)
83     Вызывает ResultMesh->ReverseOrientation()
86   Объявляет — UE::Geometry::FDynamicMeshEditor Editor(ResultMesh.Get());
87   Объявляет — UE::Geometry::FMeshIndexMappings MeshMap;
88   Вызывает Editor.AppendMesh(&InnerMesh, MeshMap)
90   Объявляет — bool bWeldStitch = bFixedBoundary;
93   Перебор — for (UE::Geometry::FEdgeLoop& BaseLoop : BoundaryLoops->Loops)
95     Объявляет — int32 LoopCount = BaseLoop.GetVertexCount();
96     Объявляет — TArray<int32> OffsetLoop;
97     Вызывает OffsetLoop.SetNum(LoopCount)
98     Цикл — for (int k = 0; k < LoopCount; ++k)
100       Записывает в OffsetLoop[k] значение MeshMap.GetNewVertex(BaseLoop.Vertices[k])
103     Объявляет — TArray<int32>& LoopA = (bIsPositiveOffset) ? BaseLoop.Vertices : OffsetLoop;
104     Объявляет — TArray<int32>& LoopB = (bIsPositiveOffset) ? OffsetLoop : BaseLoop.Vertices;
106     Если (bWeldStitch)
108       Вызывает Editor.WeldVertexLoops(LoopA, LoopB)
110     Иначе
112       Объявляет — UE::Geometry::FJoinMeshLoops Join(ResultMesh.Get(), LoopA, LoopB);
113       Вызывает Join.Apply()
116   Вызывает UpdateResultMeshNormals()
118 Иначе
120   Вызывает CalculateOffset(Progress)
121   Вызывает UpdateResultMeshPositions()
122   Вызывает UpdateResultMeshNormals()
```

<a id="sym-676086"></a>

## UE::Geometry::FIterativeOffsetMeshOp::FIterativeOffsetMeshOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/MeshOffsetOps.h, строка 137 · function

```
UE::Geometry::FIterativeOffsetMeshOp::FIterativeOffsetMeshOp(const FDynamicMesh3 * Mesh)
```

AST · строки 137–137

```
137 Инициализирует — : FMeshOffsetBaseOp(Mesh)
137 Пустое тело функции.
```

<a id="sym-676087"></a>

## UE::Geometry::FIterativeOffsetMeshOp::CalculateOffset

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/MeshOffsetOps.h, строка 144 · function

```
void UE::Geometry::FIterativeOffsetMeshOp::CalculateOffset(FProgressCancel * Progress)
```

AST · строки 144–154

```
146 Если (Steps > 1 && SmoothAlpha > 0)
148   Вызывает Offset_Smoothed(Progress)
150 Иначе
152   Вызывает Offset(Progress)
```

<a id="sym-676088"></a>

## UE::Geometry::FIterativeOffsetMeshOp::Offset

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/MeshOffsetOps.h, строка 156 · function

```
void UE::Geometry::FIterativeOffsetMeshOp::Offset(FProgressCancel * Progress)
```

AST · строки 156–209

```
158 Вызывает check(BaseNormals.IsValid())
160 Объявляет — int32 UseSteps = FMath::Max(1, Steps);
161 Если (UseSteps == 1)
163   Перебор — for (int32 vid : ResultMesh->VertexIndicesItr())
165     Объявляет — double Dist = GetOffsetDistance(vid);
167     Объявляет — FVector3d OffsetPosition = ResultMesh->GetVertex(vid);
168     Если (bFixedBoundary == false || BoundaryCache.bIsBoundary[vid] == false)
170       Обновляет OffsetPosition операцией += с Dist * BaseNormals->GetNormals()[vid]
172     Записывает в PositionBuffer[vid] значение OffsetPosition
175 Иначе
177   Объявляет — FMeshNormals StepNormals(ResultMesh.Get());
178   Цикл — for (int32 k = 0; k < UseSteps; ++k)
180     Объявляет — FMeshNormals& UseNormals = (k == 0) ? *BaseNormals : StepNormals;
183     Перебор — for (int32 vid : ResultMesh->VertexIndicesItr())
185       Объявляет — double Dist = GetOffsetDistance(vid);
186       Объявляет — double OffsetPerStep = Dist / (double)UseSteps;
188       Объявляет — FVector3d OffsetPosition = ResultMesh->GetVertex(vid);
189       Если (bFixedBoundary == false || BoundaryCache.bIsBoundary[vid] == false)
191         Обновляет OffsetPosition операцией += с OffsetPerStep * UseNormals.GetNormals()[vid]
193       Записывает в PositionBuffer[vid] значение OffsetPosition
197     Перебор — for (int32 vid : ResultMesh->VertexIndicesItr())
199       Вызывает ResultMesh->SetVertex(vid, PositionBuffer[vid])
201     Вызывает StepNormals.ComputeVertexNormals()
204   Перебор — for (int32 vid : ResultMesh->VertexIndicesItr())
206     Записывает в PositionBuffer[vid] значение ResultMesh->GetVertex(vid)
```

<a id="sym-676089"></a>

## UE::Geometry::FIterativeOffsetMeshOp::Offset_Smoothed

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/MeshOffsetOps.h, строка 212 · function

```
void UE::Geometry::FIterativeOffsetMeshOp::Offset_Smoothed(FProgressCancel * Progress)
```

AST · строки 212–304

```
214 Вызывает check(BaseNormals.IsValid())
215 Объявляет — int32 UseSteps = FMath::Max(1, Steps);
216 Объявляет — TArray<FVector3d> SmoothedBuffer = PositionBuffer;
218 Объявляет — bool bHasSmoothing = (SmoothAlpha > 0);
219 Объявляет — FDynamicMesh3 ProjectMesh;
220 Объявляет — FDynamicMeshAABBTree3 Spatial;
221 Если (bReprojectSmooth && bHasSmoothing)
223   Вызывает ProjectMesh.Copy(*ResultMesh, false, false, false, false)
224   Вызывает Spatial.SetMesh(&ProjectMesh, true)
227 Объявляет — FMeshNormals StepNormals(ResultMesh.Get());
228 Цикл — for (int32 k = 0; k < UseSteps; ++k)
230   Объявляет — FMeshNormals& UseNormals = (k == 0) ? *BaseNormals : StepNormals;
233   Объявляет — int32 NumVertices = ResultMesh->MaxVertexID();
234   Перебор — for (int32 vid : ResultMesh->VertexIndicesItr())
236     Объявляет — double Dist = GetOffsetDistance(vid);
237     Объявляет — double OffsetPerStep = Dist / (double)UseSteps;
239     Объявляет — FVector3d OffsetPosition = ResultMesh->GetVertex(vid);
240     Если (bFixedBoundary == false || BoundaryCache.bIsBoundary[vid] == false)
242       Обновляет OffsetPosition операцией += с OffsetPerStep * UseNormals.GetNormals()[vid]
244     Записывает в PositionBuffer[vid] значение OffsetPosition
247   Если (bReprojectSmooth && bHasSmoothing)
249     Перебор — for (int32 vid : ResultMesh->VertexIndicesItr())
251       Вызывает ProjectMesh.SetVertex(vid, PositionBuffer[vid])
253     Вызывает Spatial.Build()
257   Если (bHasSmoothing)
259     Вызывает ParallelFor(NumVertices, [&](int32 vid) { if (ResultMesh->IsReferencedVertex(vid) == false || BoundaryCache.bIsBoundary[vid]) { SmoothedBuffer[vid] = PositionBuffer[vid]; return; } FVector3d Centroid = FMeshWeights::UniformCentroid(*ResultMesh, vid, [&](int32 nbrvid) { return PositionBuffer[nbrvid]; }); SmoothedBuffer[vid] = UE::Geometry::Lerp(PositionBuffer[vid], Centroid, SmoothAlpha); if (bReprojectSmooth) { SmoothedBuffer[vid] = Spatial.FindNearestPoint(SmoothedBuffer[vid]); } } /*, EParallelForFlags::ForceSingleThread*/)
274     Если (bFixedBoundary == false)
276       Вызывает ParallelFor(BoundaryCache.BoundaryVerts.Num(), [&](int32 idx) { int32 vid = BoundaryCache.BoundaryVerts[idx]; FVector3d Centroid = FMeshWeights::FilteredUniformCentroid(*ResultMesh, vid, [&](int32 nbrvid) { return PositionBuffer[nbrvid]; }, [&](int32 nbrvid) { return BoundaryCache.bIsBoundary[nbrvid]; }); SmoothedBuffer[vid] = UE::Geometry::Lerp(PositionBuffer[vid], Centroid, BoundaryAlpha); })
286     Перебор — for (int32 vid : ResultMesh->VertexIndicesItr())
288       Записывает в PositionBuffer[vid] значение SmoothedBuffer[vid]
293   Перебор — for (int32 vid : ResultMesh->VertexIndicesItr())
295     Вызывает ResultMesh->SetVertex(vid, PositionBuffer[vid])
297   Вызывает StepNormals.ComputeVertexNormals()
300 Перебор — for (int32 vid : ResultMesh->VertexIndicesItr())
302   Записывает в PositionBuffer[vid] значение ResultMesh->GetVertex(vid)
```

<a id="sym-676090"></a>

## UE::Geometry::FIterativeOffsetMeshOp::Offset_Smoothed::__anonaa5783de0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/MeshOffsetOps.h, строка 260 · function

```
UE::Geometry::FIterativeOffsetMeshOp::Offset_Smoothed::__anonaa5783de0102(int32 vid)
```

Лямбда AST · строки 260–272

```
259 Захват лямбды — [&]
261 Если (ResultMesh->IsReferencedVertex(vid) == false || BoundaryCache.bIsBoundary[vid])
263   Записывает в SmoothedBuffer[vid] значение PositionBuffer[vid]
264   Завершает вызов без значения
266 Объявляет — FVector3d Centroid = FMeshWeights::UniformCentroid(*ResultMesh, vid, [&](int32 nbrvid) { return PositionBuffer[nbrvid]; });
267 Записывает в SmoothedBuffer[vid] значение UE::Geometry::Lerp(PositionBuffer[vid], Centroid, SmoothAlpha)
268 Если (bReprojectSmooth)
270   Записывает в SmoothedBuffer[vid] значение Spatial.FindNearestPoint(SmoothedBuffer[vid])
```

<a id="sym-676091"></a>

## UE::Geometry::FIterativeOffsetMeshOp::Offset_Smoothed::__anonaa5783de0102::__anonaa5783de0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/MeshOffsetOps.h, строка 266 · function

```
UE::Geometry::FIterativeOffsetMeshOp::Offset_Smoothed::__anonaa5783de0102::__anonaa5783de0202(int32 nbrvid)
```

Лямбда AST · строки 266–266

```
266 Захват лямбды — [&]
266 Возвращает PositionBuffer[nbrvid]
```

<a id="sym-676092"></a>

## UE::Geometry::FIterativeOffsetMeshOp::Offset_Smoothed::__anonaa5783de0302

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/MeshOffsetOps.h, строка 277 · function

```
UE::Geometry::FIterativeOffsetMeshOp::Offset_Smoothed::__anonaa5783de0302(int32 idx)
```

Лямбда AST · строки 277–283

```
276 Захват лямбды — [&]
278 Объявляет — int32 vid = BoundaryCache.BoundaryVerts[idx];
279 Объявляет — FVector3d Centroid = FMeshWeights::FilteredUniformCentroid(*ResultMesh, vid, [&](int32 nbrvid) { return PositionBuffer[nbrvid]; }, [&](int32 nbrvid) { return BoundaryCache.bIsBoundary[nbrvid]; });
282 Записывает в SmoothedBuffer[vid] значение UE::Geometry::Lerp(PositionBuffer[vid], Centroid, BoundaryAlpha)
```

<a id="sym-676093"></a>

## UE::Geometry::FIterativeOffsetMeshOp::Offset_Smoothed::__anonaa5783de0302::__anonaa5783de0402

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/MeshOffsetOps.h, строка 280 · function

```
UE::Geometry::FIterativeOffsetMeshOp::Offset_Smoothed::__anonaa5783de0302::__anonaa5783de0402(int32 nbrvid)
```

Лямбда AST · строки 280–280

```
280 Захват лямбды — [&]
280 Возвращает PositionBuffer[nbrvid]
```

<a id="sym-676094"></a>

## UE::Geometry::FIterativeOffsetMeshOp::Offset_Smoothed::__anonaa5783de0302::__anonaa5783de0502

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/MeshOffsetOps.h, строка 281 · function

```
UE::Geometry::FIterativeOffsetMeshOp::Offset_Smoothed::__anonaa5783de0302::__anonaa5783de0502(int32 nbrvid)
```

Лямбда AST · строки 281–281

```
281 Захват лямбды — [&]
281 Возвращает BoundaryCache.bIsBoundary[nbrvid]
```

<a id="sym-676095"></a>

## UE::Geometry::FLaplacianOffsetMeshOp::FLaplacianOffsetMeshOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/MeshOffsetOps.h, строка 317 · function

```
UE::Geometry::FLaplacianOffsetMeshOp::FLaplacianOffsetMeshOp(const FDynamicMesh3 * Mesh)
```

AST · строки 317–317

```
317 Инициализирует — : FMeshOffsetBaseOp(Mesh)
317 Пустое тело функции.
```

<a id="sym-676096"></a>

## UE::Geometry::FLaplacianOffsetMeshOp::CalculateOffset

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/MeshOffsetOps.h, строка 322 · function

```
void UE::Geometry::FLaplacianOffsetMeshOp::CalculateOffset(FProgressCancel * Progress)
```

Передаёт управление Offset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает Offset()
```

<a id="sym-676097"></a>

## UE::Geometry::FLaplacianOffsetMeshOp::Offset

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/DeformationOps/MeshOffsetOps.h, строка 327 · function

```
void UE::Geometry::FLaplacianOffsetMeshOp::Offset()
```

AST · строки 327–349

```
329 Вызывает check(BaseNormals.IsValid())
330 Объявляет — ELaplacianWeightScheme UseScheme = (bUniformWeights) ? ELaplacianWeightScheme::Uniform : ELaplacianWeightScheme::ClampedCotangent;
333 Объявляет — TUniquePtr<UE::Solvers::IConstrainedMeshSolver> Scaler = UE::MeshDeformation::ConstructConstrainedMeshDeformer( UseScheme, *ResultMesh);
336 Объявляет — double Weight = FMathd::Max(Softness, 0.001) / 100.0;
338 Перебор — for (int32 vid : ResultMesh->VertexIndicesItr())
340   Объявляет — double Dist = GetOffsetDistance(vid);
342   Объявляет — FVector3d OffsetPosition = ResultMesh->GetVertex(vid);
343   Обновляет OffsetPosition операцией += с Dist * BaseNormals->GetNormals()[vid]
345   Вызывает Scaler->AddConstraint(vid, Weight, OffsetPosition, false)
348 Вызывает Scaler->Deform(PositionBuffer)
```

<a id="sym-676098"></a>

## UE::Geometry::FDynamicMeshOperator::FDynamicMeshOperator

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingOperators.h, строка 28 · function

```
UE::Geometry::FDynamicMeshOperator::FDynamicMeshOperator()
```

AST · строки 28–32

```
30 Записывает в ResultMesh значение MakeUnique<FDynamicMesh3>()
31 Записывает в ResultTransform значение FTransformSRT3d::Identity()
```

<a id="sym-676099"></a>

## UE::Geometry::FDynamicMeshOperator::~FDynamicMeshOperator

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingOperators.h, строка 33 · prototype

```
UE::Geometry::FDynamicMeshOperator::~FDynamicMeshOperator()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676100"></a>

## UE::Geometry::FDynamicMeshOperator::SetResultTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingOperators.h, строка 38 · function

```
void UE::Geometry::FDynamicMeshOperator::SetResultTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в ResultTransform значение Transform
```

<a id="sym-676101"></a>

## UE::Geometry::FDynamicMeshOperator::SetResultInfo

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingOperators.h, строка 46 · function

```
void UE::Geometry::FDynamicMeshOperator::SetResultInfo(const FGeometryResult & Info)
```

Выполняет присваивание ResultInfo из Info. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в ResultInfo значение Info
```

<a id="sym-676102"></a>

## UE::Geometry::FDynamicMeshOperator::ExtractResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingOperators.h, строка 54 · function

```
TUniquePtr<FDynamicMesh3> UE::Geometry::FDynamicMeshOperator::ExtractResult()
```

Возвращает результат MoveTemp с аргументами ResultMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает MoveTemp(ResultMesh)
```

<a id="sym-676103"></a>

## UE::Geometry::FDynamicMeshOperator::GetResultTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingOperators.h, строка 62 · function

```
const FTransformSRT3d & UE::Geometry::FDynamicMeshOperator::GetResultTransform() const
```

Границы Ctags · строки 62–65

```
64 Возвращает ResultTransform
```

<a id="sym-676104"></a>

## UE::Geometry::FDynamicMeshOperator::GetResultInfo

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingOperators.h, строка 70 · function

```
const FGeometryResult & UE::Geometry::FDynamicMeshOperator::GetResultInfo() const
```

Границы Ctags · строки 70–73

```
72 Возвращает ResultInfo
```

<a id="sym-676105"></a>

## UE::Geometry::FDynamicMeshOperator::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingOperators.h, строка 79 · prototype

```
void UE::Geometry::FDynamicMeshOperator::CalculateResult(FProgressCancel * Progress)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-676106"></a>

## UE::Geometry::IDynamicMeshOperatorFactory::~IDynamicMeshOperatorFactory

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingOperators.h, строка 93 · prototype

```
UE::Geometry::IDynamicMeshOperatorFactory::~IDynamicMeshOperatorFactory()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676107"></a>

## UE::Geometry::IDynamicMeshOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingOperators.h, строка 95 · prototype

```
TUniquePtr<FDynamicMeshOperator> UE::Geometry::IDynamicMeshOperatorFactory::MakeNewOperator()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-676108"></a>

## UE::Geometry::TGenericDataOperator::TGenericDataOperator

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingOperators.h, строка 120 · function

```
UE::Geometry::TGenericDataOperator::TGenericDataOperator(bool bCreateInitialObject=true)
```

AST · строки 120–126

```
122 Если (bCreateInitialObject)
124   Записывает в Result значение MakeUnique<ResultType>()
```

<a id="sym-676109"></a>

## UE::Geometry::TGenericDataOperator::~TGenericDataOperator

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingOperators.h, строка 128 · prototype

```
UE::Geometry::TGenericDataOperator::~TGenericDataOperator()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676110"></a>

## UE::Geometry::TGenericDataOperator::SetResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingOperators.h, строка 133 · function

```
void UE::Geometry::TGenericDataOperator::SetResult(TUniquePtr<ResultType> && ResultIn)
```

AST · строки 133–136

```
135 Записывает в Result значение MoveTemp(ResultIn)
```

<a id="sym-676111"></a>

## UE::Geometry::TGenericDataOperator::ExtractResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingOperators.h, строка 141 · function

```
TUniquePtr<ResultType> UE::Geometry::TGenericDataOperator::ExtractResult()
```

Возвращает результат MoveTemp с аргументами Result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает MoveTemp(Result)
```

<a id="sym-676112"></a>

## UE::Geometry::TGenericDataOperator::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingOperators.h, строка 150 · prototype

```
void UE::Geometry::TGenericDataOperator::CalculateResult(FProgressCancel * Progress)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-676113"></a>

## UE::Geometry::IGenericDataOperatorFactory::~IGenericDataOperatorFactory

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingOperators.h, строка 165 · prototype

```
UE::Geometry::IGenericDataOperatorFactory::~IGenericDataOperatorFactory()
```

Явное объявление · строки 165–165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676114"></a>

## UE::Geometry::IGenericDataOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingOperators.h, строка 167 · prototype

```
TUniquePtr<TGenericDataOperator<ResultType>> UE::Geometry::IGenericDataOperatorFactory::MakeNewOperator()
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-676115"></a>

## FModelingOperatorsModule::StartupModule

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingOperatorsModule.h, строка 13 · prototype

```
void FModelingOperatorsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0676.md#sym-675899)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-676116"></a>

## FModelingOperatorsModule::ShutdownModule

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingOperatorsModule.h, строка 14 · prototype

```
void FModelingOperatorsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0676.md#sym-675900)

<a id="sym-676117"></a>

## UE::Geometry::TDeleterTask::TDeleterTask

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingTaskTypes.h, строка 31 · function

```
UE::Geometry::TDeleterTask::TDeleterTask(FAsyncTask<DeleteTaskType> * TaskIn)
```

AST · строки 31–33

```
32 Инициализирует — : Task(TaskIn)
33 Пустое тело функции.
```

<a id="sym-676118"></a>

## UE::Geometry::TDeleterTask::DoWork

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingTaskTypes.h, строка 38 · function

```
void UE::Geometry::TDeleterTask::DoWork()
```

AST · строки 38–46

```
41 Вызывает Task->EnsureCompletion()
43 Вызывает check(Task->IsDone())
45 Операция — delete Task
```

<a id="sym-676119"></a>

## UE::Geometry::TDeleterTask::GetStatId

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingTaskTypes.h, строка 50 · function

```
TStatId UE::Geometry::TDeleterTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами TDeleterTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(TDeleterTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-676120"></a>

## UE::Geometry::FAsyncTaskExecuterWithAbort::FAsyncTaskExecuterWithAbort

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingTaskTypes.h, строка 83 · function

```
UE::Geometry::FAsyncTaskExecuterWithAbort::FAsyncTaskExecuterWithAbort(Arg0Type && Arg0,ArgTypes &&...Args)
```

AST · строки 83–88

```
84 Инициализирует — : FAsyncTask<TTask>(Forward<Arg0Type>(Arg0), Forward<ArgTypes>(Args)...)
87 Вызывает FAsyncTask<TTask>::GetTask().SetAbortSource(&bAbort)
```

<a id="sym-676121"></a>

## UE::Geometry::FAsyncTaskExecuterWithAbort::~FAsyncTaskExecuterWithAbort

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingTaskTypes.h, строка 90 · function

```
UE::Geometry::FAsyncTaskExecuterWithAbort::~FAsyncTaskExecuterWithAbort()
```

AST · строки 90–96

```
92 Если (TaskCounter.Get())
94   Операция — --(*TaskCounter)
```

<a id="sym-676122"></a>

## UE::Geometry::FAsyncTaskExecuterWithAbort::CancelAndDelete

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingTaskTypes.h, строка 103 · function

```
void UE::Geometry::FAsyncTaskExecuterWithAbort::CancelAndDelete()
```

AST · строки 103–107

```
105 Записывает в bAbort значение true
106 Вызывает (new FAutoDeleteAsyncTask<TDeleterTask<TTask>>(this))->StartBackgroundTask()
```

<a id="sym-676123"></a>

## UE::Geometry::FAsyncTaskExecuterWithProgressCancel::FAsyncTaskExecuterWithProgressCancel

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingTaskTypes.h, строка 125 · function

```
UE::Geometry::FAsyncTaskExecuterWithProgressCancel::FAsyncTaskExecuterWithProgressCancel(Arg0Type && Arg0,ArgTypes &&...Args)
```

AST · строки 125–131

```
126 Инициализирует — : FAsyncTaskExecuterWithAbort<TTask>(Forward<Arg0Type>(Arg0), Forward<ArgTypes>(Args)...)
129 Вызывает FAsyncTask<TTask>::GetTask().SetAbortSource(&bAbort)
130 Записывает в Progress значение FAsyncTask<TTask>::GetTask().GetProgress()
```

<a id="sym-676124"></a>

## UE::Geometry::FAsyncTaskExecuterWithProgressCancel::PollProgress

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingTaskTypes.h, строка 133 · function

```
bool UE::Geometry::FAsyncTaskExecuterWithProgressCancel::PollProgress(float & OutProgressFrac,FText & OutProgressMessage)
```

AST · строки 133–163

```
135 Если (!Progress)
137   Возвращает false
139 Записывает в OutProgressFrac значение Progress->GetProgress()
140 Объявляет — bool bNewProgress = false;
141 Если (OutProgressFrac != LastProgressFrac)
143   Записывает в OutProgressMessage значение Progress->GetProgressMessage()
144   Записывает в LastProgressMessage значение OutProgressMessage
145   Записывает в LastProgressFrac значение OutProgressFrac
146   Возвращает true
148 Иначе
148   Если (OutProgressFrac == 0.0f)
155     Записывает в OutProgressMessage значение Progress->GetProgressMessage()
156     Если (!OutProgressMessage.IdenticalTo(LastProgressMessage))
158       Записывает в LastProgressMessage значение OutProgressMessage
159       Возвращает true
162 Возвращает false
```

<a id="sym-676125"></a>

## UE::Geometry::FAbortableBackgroundTask::FAbortableBackgroundTask

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingTaskTypes.h, строка 188 · function

```
UE::Geometry::FAbortableBackgroundTask::FAbortableBackgroundTask()
```

AST · строки 188–191

```
190 Записывает в Progress.CancelF значение [this]() { return (bExternalAbortFlag != nullptr) ? *bExternalAbortFlag : false; }
```

<a id="sym-676126"></a>

## UE::Geometry::FAbortableBackgroundTask::FAbortableBackgroundTask::__anon027ac0b60102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingTaskTypes.h, строка 190 · function

```
UE::Geometry::FAbortableBackgroundTask::FAbortableBackgroundTask::__anon027ac0b60102()
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — [this]
190 Возвращает (bExternalAbortFlag != nullptr) ? *bExternalAbortFlag : false
```

<a id="sym-676127"></a>

## UE::Geometry::FAbortableBackgroundTask::SetAbortSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingTaskTypes.h, строка 194 · function

```
void UE::Geometry::FAbortableBackgroundTask::SetAbortSource(bool * bAbortFlagLocation)
```

Выполняет присваивание bExternalAbortFlag из bAbortFlagLocation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 194–197

```
196 Записывает в bExternalAbortFlag значение bAbortFlagLocation
```

<a id="sym-676128"></a>

## UE::Geometry::FAbortableBackgroundTask::IsAborted

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingTaskTypes.h, строка 200 · function

```
bool UE::Geometry::FAbortableBackgroundTask::IsAborted() const
```

AST · строки 200–203

```
202 Возвращает (bExternalAbortFlag != nullptr) ? *bExternalAbortFlag : false
```

<a id="sym-676129"></a>

## UE::Geometry::FAbortableBackgroundTask::GetProgress

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ModelingTaskTypes.h, строка 206 · function

```
FProgressCancel * UE::Geometry::FAbortableBackgroundTask::GetProgress()
```

Применяет унарный оператор & к Progress и возвращает результат.

AST · строки 206–209

```
208 Возвращает &Progress
```

<a id="sym-676130"></a>

## UE::Geometry::FRecomputeUVsOp::~FRecomputeUVsOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/RecomputeUVsOp.h, строка 43 · prototype

```
UE::Geometry::FRecomputeUVsOp::~FRecomputeUVsOp()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676131"></a>

## UE::Geometry::FRecomputeUVsOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/RecomputeUVsOp.h, строка 102 · function

```
void UE::Geometry::FRecomputeUVsOp::SetTransform(const FTransformSRT3d & XForm)
```

Выполняет присваивание ResultTransform из XForm. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в ResultTransform значение XForm
```

<a id="sym-676132"></a>

## UE::Geometry::FRecomputeUVsOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/RecomputeUVsOp.h, строка 111 · prototype

```
UE_API void UE::Geometry::FRecomputeUVsOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675904)

<a id="sym-676133"></a>

## UE::Geometry::FRecomputeUVsOp::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/RecomputeUVsOp.h, строка 119 · prototype

```
UE_API bool UE::Geometry::FRecomputeUVsOp::IsValid() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675917)

Комментарий исходника

```
Check if operation is valid to do work. It may not be valid if there are conflicting or inconsistent options passed to it from the user.
```

<a id="sym-676134"></a>

## UE::Geometry::FRecomputeUVsOp::NormalizeUVAreas

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/RecomputeUVsOp.h, строка 123 · prototype

```
UE_API void UE::Geometry::FRecomputeUVsOp::NormalizeUVAreas(const FDynamicMesh3 & Mesh,FDynamicMeshUVOverlay * Overlay,const TileConnectedComponents & TileComponents,float GlobalScale=1.0f)
```

[Разбор связанной реализации](symbols-0676.md#sym-675902)

<a id="sym-676135"></a>

## UE::Geometry::FRecomputeUVsOp::CollectIslandComponentsPerTile

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/RecomputeUVsOp.h, строка 125 · prototype

```
UE_API void UE::Geometry::FRecomputeUVsOp::CollectIslandComponentsPerTile(const FDynamicMeshUVOverlay & UVOverlay,TArray<TileConnectedComponents> & ComponentsPerTile,bool & UseExistingUVTopology)
```

[Разбор связанной реализации](symbols-0676.md#sym-675905)

<a id="sym-676136"></a>

## UE::Geometry::FRecomputeUVsOp::CalculateResult_Basic

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/RecomputeUVsOp.h, строка 127 · prototype

```
UE_API bool UE::Geometry::FRecomputeUVsOp::CalculateResult_Basic(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675912)

<a id="sym-676137"></a>

## UE::Geometry::FRecomputeUVsOp::CalculateResult_RegionOptimization

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/RecomputeUVsOp.h, строка 128 · prototype

```
UE_API bool UE::Geometry::FRecomputeUVsOp::CalculateResult_RegionOptimization(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675915)

<a id="sym-676138"></a>

## URecomputeUVsOpFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/RecomputeUVsOp.h, строка 149 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> URecomputeUVsOpFactory::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-676139"></a>

## URecomputeUVsOpFactory::__anon586606b00102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/RecomputeUVsOp.h, строка 158 · function

```
URecomputeUVsOpFactory::__anon586606b00102()
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — []
158 Возвращает 0
```

<a id="sym-676140"></a>

## UUVEditorTexelDensitySettings::InSamplingMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/TexelDensityOp.h, строка 30 · prototype

```
UE_API bool UUVEditorTexelDensitySettings::InSamplingMode() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675925)

<a id="sym-676141"></a>

## UE::Geometry::FUVEditorTexelDensityOp::~FUVEditorTexelDensityOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/TexelDensityOp.h, строка 66 · prototype

```
UE::Geometry::FUVEditorTexelDensityOp::~FUVEditorTexelDensityOp()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676142"></a>

## UE::Geometry::FUVEditorTexelDensityOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/TexelDensityOp.h, строка 83 · prototype

```
UE_API void UE::Geometry::FUVEditorTexelDensityOp::SetTransform(const FTransformSRT3d & Transform)
```

[Разбор связанной реализации](symbols-0676.md#sym-675926)

<a id="sym-676143"></a>

## UE::Geometry::FUVEditorTexelDensityOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/TexelDensityOp.h, строка 89 · prototype

```
UE_API void UE::Geometry::FUVEditorTexelDensityOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675928)

<a id="sym-676144"></a>

## UE::Geometry::FUVEditorTexelDensityOp::ExecutePacker

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/TexelDensityOp.h, строка 92 · prototype

```
UE_API void UE::Geometry::FUVEditorTexelDensityOp::ExecutePacker(FDynamicMeshUVPacker & Packer)
```

[Разбор связанной реализации](symbols-0676.md#sym-675929)

<a id="sym-676145"></a>

## UE::Geometry::FUVEditorTexelDensityOp::ScaleMeshSubRegionByDensity

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/TexelDensityOp.h, строка 93 · prototype

```
UE_API void UE::Geometry::FUVEditorTexelDensityOp::ScaleMeshSubRegionByDensity(FDynamicMeshUVOverlay * UVLayer,const TArray<int32> & Tids,TSet<int32> & UVElements,int32 TileResolution)
```

[Разбор связанной реализации](symbols-0676.md#sym-675927)

<a id="sym-676146"></a>

## UUVTexelDensityOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/TexelDensityOp.h, строка 114 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UUVTexelDensityOperatorFactory::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-676147"></a>

## UUVTexelDensityOperatorFactory::__anon50762a400102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/TexelDensityOp.h, строка 121 · function

```
UUVTexelDensityOperatorFactory::__anon50762a400102()
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — []
121 Возвращает 0
```

<a id="sym-676148"></a>

## UE::Geometry::FUVLayoutOp::~FUVLayoutOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/UVLayoutOp.h, строка 33 · prototype

```
UE::Geometry::FUVLayoutOp::~FUVLayoutOp()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676149"></a>

## UE::Geometry::FUVLayoutOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/UVLayoutOp.h, строка 53 · prototype

```
UE_API void UE::Geometry::FUVLayoutOp::SetTransform(const FTransformSRT3d & Transform)
```

[Разбор связанной реализации](symbols-0676.md#sym-675933)

<a id="sym-676150"></a>

## UE::Geometry::FUVLayoutOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/UVLayoutOp.h, строка 59 · prototype

```
UE_API void UE::Geometry::FUVLayoutOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675934)

<a id="sym-676151"></a>

## UE::Geometry::FUVLayoutOp::ExecutePacker

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/UVLayoutOp.h, строка 62 · prototype

```
UE_API void UE::Geometry::FUVLayoutOp::ExecutePacker(FDynamicMeshUVPacker & Packer)
```

[Разбор связанной реализации](symbols-0676.md#sym-675935)

<a id="sym-676152"></a>

## UUVLayoutOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/UVLayoutOp.h, строка 81 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UUVLayoutOperatorFactory::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-676153"></a>

## UUVLayoutOperatorFactory::__anon3a9b68e70102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/UVLayoutOp.h, строка 87 · function

```
UUVLayoutOperatorFactory::__anon3a9b68e70102()
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — []
87 Возвращает 0
```

<a id="sym-676154"></a>

## UE::Geometry::FUVProjectionOp::~FUVProjectionOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/UVProjectionOp.h, строка 35 · prototype

```
UE::Geometry::FUVProjectionOp::~FUVProjectionOp()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676155"></a>

## UE::Geometry::FUVProjectionOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/UVProjectionOp.h, строка 68 · prototype

```
UE_API void UE::Geometry::FUVProjectionOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675937)

Комментарий исходника

```

FDynamicMeshOperator implementation
```

<a id="sym-676156"></a>

## UE::Geometry::FUVProjectionOp::CalculateResult_Box

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/UVProjectionOp.h, строка 71 · prototype

```
UE_API void UE::Geometry::FUVProjectionOp::CalculateResult_Box(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675940)

<a id="sym-676157"></a>

## UE::Geometry::FUVProjectionOp::CalculateResult_Plane

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/UVProjectionOp.h, строка 72 · prototype

```
UE_API void UE::Geometry::FUVProjectionOp::CalculateResult_Plane(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675943)

<a id="sym-676158"></a>

## UE::Geometry::FUVProjectionOp::CalculateResult_ExpMap

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/UVProjectionOp.h, строка 73 · prototype

```
UE_API void UE::Geometry::FUVProjectionOp::CalculateResult_ExpMap(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675946)

<a id="sym-676159"></a>

## UE::Geometry::FUVProjectionOp::CalculateResult_Cylinder

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/ParameterizationOps/UVProjectionOp.h, строка 74 · prototype

```
UE_API void UE::Geometry::FUVProjectionOp::CalculateResult_Cylinder(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675949)

<a id="sym-676160"></a>

## UE::Geometry::FLinearExtrusionOp::~FLinearExtrusionOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/PolyModelingOps/LinearExtrusionOp.h, строка 24 · prototype

```
UE::Geometry::FLinearExtrusionOp::~FLinearExtrusionOp()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676161"></a>

## UE::Geometry::FLinearExtrusionOp::CalculateResultInPlace

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/PolyModelingOps/LinearExtrusionOp.h, строка 117 · prototype

```
UE_API bool UE::Geometry::FLinearExtrusionOp::CalculateResultInPlace(FDynamicMesh3 & EditMesh,FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675954)

Комментарий исходника

```
Compute result applied directly to EditMesh
@return true on success, false on error or if Progress is cancelled
```

<a id="sym-676162"></a>

## UE::Geometry::FLinearExtrusionOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/PolyModelingOps/LinearExtrusionOp.h, строка 123 · prototype

```
UE_API void UE::Geometry::FLinearExtrusionOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675952)

Комментарий исходника

```

FDynamicMeshOperator interface
```

<a id="sym-676163"></a>

## UE::Geometry::FRegionOffsetOp::~FRegionOffsetOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/PolyModelingOps/RegionOffsetOp.h, строка 24 · prototype

```
UE::Geometry::FRegionOffsetOp::~FRegionOffsetOp()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676164"></a>

## UE::Geometry::FRegionOffsetOp::CalculateResultInPlace

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/PolyModelingOps/RegionOffsetOp.h, строка 108 · prototype

```
UE_API bool UE::Geometry::FRegionOffsetOp::CalculateResultInPlace(FDynamicMesh3 & EditMesh,FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675960)

Комментарий исходника

```
Compute result applied directly to EditMesh
@return true on success, false on error or if Progress is cancelled
```

<a id="sym-676165"></a>

## UE::Geometry::FRegionOffsetOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/PolyModelingOps/RegionOffsetOp.h, строка 114 · prototype

```
UE_API void UE::Geometry::FRegionOffsetOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675958)

Комментарий исходника

```

FDynamicMeshOperator interface
```

<a id="sym-676166"></a>

## UE::Geometry::FSkinBindingOp::~FSkinBindingOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SkinningOps/SkinBindingOp.h, строка 29 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Geometry::FSkinBindingOp::~FSkinBindingOp()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676167"></a>

## UE::Geometry::FSkinBindingOp::SetTransformHierarchyFromReferenceSkeleton

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SkinningOps/SkinBindingOp.h, строка 45 · prototype

```
UE_API void UE::Geometry::FSkinBindingOp::SetTransformHierarchyFromReferenceSkeleton(const FReferenceSkeleton & InRefSkeleton)
```

[Разбор связанной реализации](symbols-0676.md#sym-675964)

<a id="sym-676168"></a>

## UE::Geometry::FSkinBindingOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SkinningOps/SkinBindingOp.h, строка 47 · prototype

```
UE_API void UE::Geometry::FSkinBindingOp::CalculateResult(FProgressCancel * InProgress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675965)

<a id="sym-676169"></a>

## UE::Geometry::FCotanSmoothingOp::FCotanSmoothingOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SmoothingOps/CotanSmoothingOp.h, строка 18 · prototype

```
UE_API UE::Geometry::FCotanSmoothingOp::FCotanSmoothingOp(const FDynamicMesh3 * Mesh,const FSmoothingOpBase::FOptions & OptionsIn)
```

[Разбор связанной реализации](symbols-0676.md#sym-675966)

<a id="sym-676170"></a>

## UE::Geometry::FCotanSmoothingOp::FCotanSmoothingOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SmoothingOps/CotanSmoothingOp.h, строка 21 · prototype

```
UE_API UE::Geometry::FCotanSmoothingOp::FCotanSmoothingOp(const FDynamicMesh3 * Mesh,const FSmoothingOpBase::FOptions & OptionsIn,const FDynamicSubmesh3 & Submesh)
```

[Разбор связанной реализации](symbols-0676.md#sym-675967)

Комментарий исходника

```
Support for smoothing only selected geometry
```

<a id="sym-676171"></a>

## UE::Geometry::FCotanSmoothingOp::~FCotanSmoothingOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SmoothingOps/CotanSmoothingOp.h, строка 23 · prototype

```
UE::Geometry::FCotanSmoothingOp::~FCotanSmoothingOp()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676172"></a>

## UE::Geometry::FCotanSmoothingOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SmoothingOps/CotanSmoothingOp.h, строка 25 · prototype

```
UE_API void UE::Geometry::FCotanSmoothingOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675969)

<a id="sym-676173"></a>

## UE::Geometry::FCotanSmoothingOp::Smooth

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SmoothingOps/CotanSmoothingOp.h, строка 29 · prototype

```
UE_API void UE::Geometry::FCotanSmoothingOp::Smooth(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675970)

Комментарий исходника

```
Compute the smoothed result by using Cotan Biharmonic
```

<a id="sym-676174"></a>

## UE::Geometry::FCotanSmoothingOp::GetSmoothPower

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SmoothingOps/CotanSmoothingOp.h, строка 31 · prototype

```
UE_API double UE::Geometry::FCotanSmoothingOp::GetSmoothPower(int32 VertexID,bool bIsBoundary)
```

[Разбор связанной реализации](symbols-0676.md#sym-675968)

<a id="sym-676175"></a>

## UE::Geometry::FIterativeSmoothingOp::FIterativeSmoothingOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SmoothingOps/IterativeSmoothingOp.h, строка 18 · prototype

```
UE_API UE::Geometry::FIterativeSmoothingOp::FIterativeSmoothingOp(const FDynamicMesh3 * Mesh,const FSmoothingOpBase::FOptions & OptionsIn)
```

[Разбор связанной реализации](symbols-0676.md#sym-675971)

<a id="sym-676176"></a>

## UE::Geometry::FIterativeSmoothingOp::FIterativeSmoothingOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SmoothingOps/IterativeSmoothingOp.h, строка 21 · prototype

```
UE_API UE::Geometry::FIterativeSmoothingOp::FIterativeSmoothingOp(const FDynamicMesh3 * Mesh,const FSmoothingOpBase::FOptions & OptionsIn,const FDynamicSubmesh3 & Submesh)
```

[Разбор связанной реализации](symbols-0676.md#sym-675972)

Комментарий исходника

```
Support for smoothing only selected geometry
```

<a id="sym-676177"></a>

## UE::Geometry::FIterativeSmoothingOp::~FIterativeSmoothingOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SmoothingOps/IterativeSmoothingOp.h, строка 23 · prototype

```
UE::Geometry::FIterativeSmoothingOp::~FIterativeSmoothingOp()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676178"></a>

## UE::Geometry::FIterativeSmoothingOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SmoothingOps/IterativeSmoothingOp.h, строка 27 · prototype

```
UE_API void UE::Geometry::FIterativeSmoothingOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675973)

Комментарий исходника

```
Apply smoothing. results in an updated ResultMesh
Note: if canceled using the optional FProgressCancel, the results may be in an unusable state.
```

<a id="sym-676179"></a>

## UE::Geometry::FIterativeSmoothingOp::GetSmoothAlpha

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SmoothingOps/IterativeSmoothingOp.h, строка 31 · prototype

```
UE_API double UE::Geometry::FIterativeSmoothingOp::GetSmoothAlpha(int32 VertexID,bool bIsBoundary)
```

[Разбор связанной реализации](symbols-0676.md#sym-675974)

<a id="sym-676180"></a>

## UE::Geometry::FIterativeSmoothingOp::Smooth_Forward

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SmoothingOps/IterativeSmoothingOp.h, строка 34 · prototype

```
UE_API void UE::Geometry::FIterativeSmoothingOp::Smooth_Forward(bool bUniform,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0676.md#sym-675977)

Комментарий исходника

```
uniform iterative smoothing
```

<a id="sym-676181"></a>

## UE::Geometry::FIterativeSmoothingOp::Smooth_Implicit_Cotan

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SmoothingOps/IterativeSmoothingOp.h, строка 37 · prototype

```
UE_API void UE::Geometry::FIterativeSmoothingOp::Smooth_Implicit_Cotan(FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0676.md#sym-675975)

Комментарий исходника

```
cotan smoothing iterations
```

<a id="sym-676182"></a>

## UE::Geometry::FIterativeSmoothingOp::Smooth_MeanValue

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SmoothingOps/IterativeSmoothingOp.h, строка 40 · prototype

```
UE_API void UE::Geometry::FIterativeSmoothingOp::Smooth_MeanValue(FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0676.md#sym-675976)

Комментарий исходника

```
mean value smoothing iterations
```

<a id="sym-676183"></a>

## UE::Geometry::FSmoothingOpBase::FSmoothingOpBase

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SmoothingOps/SmoothingOpBase.h, строка 65 · prototype

```
UE_API UE::Geometry::FSmoothingOpBase::FSmoothingOpBase(const FDynamicMesh3 * Mesh,const FOptions & OptionsIn)
```

[Разбор связанной реализации](symbols-0676.md#sym-675979)

<a id="sym-676184"></a>

## UE::Geometry::FSmoothingOpBase::FSmoothingOpBase

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SmoothingOps/SmoothingOpBase.h, строка 68 · prototype

```
UE_API UE::Geometry::FSmoothingOpBase::FSmoothingOpBase(const FDynamicMesh3 * Mesh,const FOptions & OptionsIn,const FDynamicSubmesh3 & Submesh)
```

[Разбор связанной реализации](symbols-0676.md#sym-675980)

Комментарий исходника

```
Support for smoothing only selected geometry
```

<a id="sym-676185"></a>

## UE::Geometry::FSmoothingOpBase::~FSmoothingOpBase

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SmoothingOps/SmoothingOpBase.h, строка 70 · prototype

```
UE::Geometry::FSmoothingOpBase::~FSmoothingOpBase()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676186"></a>

## UE::Geometry::FSmoothingOpBase::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SmoothingOps/SmoothingOpBase.h, строка 73 · prototype

```
UE_API void UE::Geometry::FSmoothingOpBase::SetTransform(const FTransformSRT3d & XForm)
```

[Разбор связанной реализации](symbols-0676.md#sym-675981)

Комментарий исходника

```
set ability on protected transform.
```

<a id="sym-676187"></a>

## UE::Geometry::FSmoothingOpBase::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SmoothingOps/SmoothingOpBase.h, строка 76 · prototype

```
void UE::Geometry::FSmoothingOpBase::CalculateResult(FProgressCancel * Progress)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-676188"></a>

## UE::Geometry::FSmoothingOpBase::UpdateResultMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SmoothingOps/SmoothingOpBase.h, строка 79 · prototype

```
UE_API void UE::Geometry::FSmoothingOpBase::UpdateResultMesh()
```

[Разбор связанной реализации](symbols-0676.md#sym-675982)

Комментарий исходника

```
copy the PositionBuffer locations back to the ResultMesh and recompute normal if it exists.
```

<a id="sym-676189"></a>

## UE::Geometry::FBendMeshOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SpaceDeformerOps/BendMeshOp.h, строка 18 · prototype

```
UE_API void UE::Geometry::FBendMeshOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675884)

<a id="sym-676190"></a>

## UE::Geometry::FFlareMeshOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SpaceDeformerOps/FlareMeshOp.h, строка 18 · prototype

```
UE_API void UE::Geometry::FFlareMeshOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675891)

<a id="sym-676191"></a>

## UE::Geometry::FMeshSpaceDeformerOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SpaceDeformerOps/MeshSpaceDeformerOp.h, строка 23 · prototype

```
UE_API void UE::Geometry::FMeshSpaceDeformerOp::SetTransform(const FTransformSRT3d & Transform)
```

[Разбор связанной реализации](symbols-0676.md#sym-675894)

<a id="sym-676192"></a>

## UE::Geometry::FMeshSpaceDeformerOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SpaceDeformerOps/MeshSpaceDeformerOp.h, строка 36 · prototype

```
UE_API void UE::Geometry::FMeshSpaceDeformerOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675895)

Комментарий исходника

```
Copies over the original mesh into result mesh, and initializes ObjectToGizmo in preparation to whatever work the base class does.
Note that the function will return if OriginalMesh was null but doesn't have a way to log the error, so the base class should
check OriginalMesh itself as well.
```

<a id="sym-676193"></a>

## UE::Geometry::FTwistMeshOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/SpaceDeformerOps/TwistMeshOp.h, строка 18 · prototype

```
UE_API void UE::Geometry::FTwistMeshOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0676.md#sym-675896)

<a id="sym-676194"></a>

## ComputeSimplify

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CleaningOps/SimplifyMeshOp.cpp, строка 33 · function

```
void ComputeSimplify(FDynamicMesh3 * TargetMesh,const bool bReproject,int OriginalTriCount,FDynamicMesh3 & OriginalMesh,FDynamicMeshAABBTree3 & OriginalMeshSpatial,EEdgeRefineFlags MeshBoundaryConstraint,EEdgeRefineFlags GroupBoundaryConstraint,EEdgeRefineFlags MaterialBoundaryConstraint,bool bPreserveSharpEdges,bool bAllowSeamCollapse,bool bPreventNormalFlips,bool bPreventTinyTriangles,const ESimplifyTargetType TargetMode,const float TargetPercentage,const int TargetCount,const float TargetEdgeLength,const float TargetQuadricError,const float AngleThreshold,typename SimplificationType::ESimplificationCollapseModes CollapseMode,bool bUseQuadricMemory,float GeometricTolerance,float RegularizeWeight,TFunction<double (const FDynamicMesh3 &,int VertexA,int VertexB)> CustomGeometricErrorScaleF,TFunction<double (const FDynamicMesh3 &,int VertexA,int VertexB)> CustomEdgeLengthScaleF,TFunction<double (const FDynamicMesh3 &,int Vertex)> CustomQuadricErrorScaleF)
```

AST · строки 33–145

```
50 Объявляет — SimplificationType Reducer(TargetMesh);
52 Записывает в Reducer.ProjectionMode значение (bReproject) ? SimplificationType::ETargetProjectionMode::AfterRefinement : SimplificationType::ETargetProjectionMode::NoProjection
55 Записывает в Reducer.DEBUG_CHECK_LEVEL значение 0
58 Записывает в Reducer.bAllowSeamCollapse значение bAllowSeamCollapse
59 Записывает в Reducer.bRetainQuadricMemory значение bUseQuadricMemory
61 Записывает в Reducer.CustomGeometricErrorScaleF значение CustomGeometricErrorScaleF
62 Записывает в Reducer.CustomQuadricErrorScaleF значение CustomQuadricErrorScaleF
63 Записывает в Reducer.CustomEdgeLengthScaleF значение CustomEdgeLengthScaleF
65 Записывает в Reducer.RegularizeWeight значение RegularizeWeight
67 Если (bAllowSeamCollapse)
69   Вызывает Reducer.SetEdgeFlipTolerance(1.e-5)
72   Если (TargetMesh->Attributes())
74     Вызывает TargetMesh->Attributes()->SplitAllBowties()
77 Если (!bPreventNormalFlips)
79   Вызывает Reducer.SetEdgeFlipTolerance(-1.1)
82 Объявляет — FMeshConstraints constraints;
83 Вызывает FMeshConstraintsUtil::ConstrainAllBoundariesAndSeams(constraints, *TargetMesh, MeshBoundaryConstraint, GroupBoundaryConstraint, MaterialBoundaryConstraint, true, !bPreserveSharpEdges, bAllowSeamCollapse)
88 Вызывает Reducer.SetExternalConstraints(MoveTemp(constraints))
91 Записывает в Reducer.MeshBoundaryConstraint значение MeshBoundaryConstraint
92 Записывает в Reducer.GroupBoundaryConstraint значение GroupBoundaryConstraint
93 Записывает в Reducer.MaterialBoundaryConstraint значение MaterialBoundaryConstraint
95 Если (TargetMode == ESimplifyTargetType::MinimalPlanar)
97   Записывает в Reducer.CollapseMode значение SimplificationType::ESimplificationCollapseModes::AverageVertexPosition
98   Записывает в GeometricTolerance значение 0
100 Иначе
102   Записывает в Reducer.CollapseMode значение CollapseMode
106 Объявляет — FMeshProjectionTarget ProjTarget(&OriginalMesh, &OriginalMeshSpatial);
107 Если (bReproject || GeometricTolerance > 0)
109   Вызывает Reducer.SetProjectionTarget(&ProjTarget)
113 Если (GeometricTolerance > 0)
115   Записывает в Reducer.GeometricErrorConstraint значение SimplificationType::EGeometricErrorCriteria::PredictedPointToProjectionTarget
116   Записывает в Reducer.GeometricErrorTolerance значение GeometricTolerance
119 Если (TargetMode == ESimplifyTargetType::Percentage)
121   Объявляет — double Ratio = (double)TargetPercentage / 100.0;
122   Объявляет — int UseTarget = FMath::Max(4, (int)(Ratio * (double)OriginalTriCount));
123   Вызывает Reducer.SimplifyToTriangleCount(UseTarget)
125 Иначе
125   Если (TargetMode == ESimplifyTargetType::TriangleCount)
127     Вызывает Reducer.SimplifyToTriangleCount(TargetCount)
129   Иначе
129     Если (TargetMode == ESimplifyTargetType::VertexCount)
131       Вызывает Reducer.SimplifyToVertexCount(TargetCount)
133     Иначе
133       Если (TargetMode == ESimplifyTargetType::EdgeLength)
135         Вызывает Reducer.SimplifyToEdgeLength(TargetEdgeLength)
137       Иначе
137         Если (TargetMode == ESimplifyTargetType::MinimalPlanar)
139           Вызывает Reducer.SimplifyToMinimalPlanar(AngleThreshold)
141         Иначе
141           Если (TargetMode == ESimplifyTargetType::QuadricError)
143             Вызывает Reducer.SimplifyToMaxError(TargetQuadricError)
```

<a id="sym-676195"></a>

## FSimplifyMeshOp::ComputeStandardSimplifier

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CleaningOps/SimplifyMeshOp.cpp, строка 147 · function

```
bool FSimplifyMeshOp::ComputeStandardSimplifier(IMeshReduction * MeshReduction,const FMeshDescription & SrcMeshDescription,FDynamicMesh3 & OutResult,float PercentReduction,bool bTriBasedReduction,bool bDiscardAttributes,FProgressCancel * Progress)
```

AST · строки 147–236

```
151 Если (!ensure(MeshReduction))
153   Возвращает false
158 Объявляет — const FStaticMeshConstAttributes SrcAttrs(SrcMeshDescription);
159 Если (!SrcAttrs.GetVertexInstanceUVs().IsValid())
161   Вызывает UE_LOGF(LogGeometry, Error, "FSimplifyMeshOp::ComputeStandardSimplifier -- mesh description is missing standard static mesh attributes expected by the simplifier")
163   Возвращает false
168 Объявляет — FMeshDescription DstMeshDescription(SrcMeshDescription);
170 Если (Progress && Progress->Cancelled())
172   Возвращает false
175 Объявляет — FOverlappingCorners OverlappingCorners;
176 Вызывает FStaticMeshOperations::FindOverlappingCorners(OverlappingCorners, SrcMeshDescription, 1.e-5f)
178 Если (Progress && Progress->Cancelled())
180   Возвращает false
183 Объявляет — FMeshReductionSettings ReductionSettings;
184 Записывает в ReductionSettings.TerminationCriterion значение bTriBasedReduction ? EStaticMeshReductionTerimationCriterion::Triangles : EStaticMeshReductionTerimationCriterion::Vertices
185 Записывает в ReductionSettings.PercentTriangles значение PercentReduction
186 Записывает в ReductionSettings.PercentVertices значение PercentReduction
188 Объявляет — float FoundMaxDeviation_Unused = 0.f;
189 Вызывает MeshReduction->ReduceMeshDescription(DstMeshDescription, FoundMaxDeviation_Unused, SrcMeshDescription, OverlappingCorners, ReductionSettings)
191 Если (Progress && Progress->Cancelled())
193   Возвращает false
197 Объявляет — FMeshDescriptionToDynamicMesh Converter;
198 Вызывает Converter.Convert(&DstMeshDescription, OutResult)
199 Если (bDiscardAttributes)
201   Вызывает OutResult.DiscardAttributes()
205 Объявляет — bool bFailedModifyNeedsRegen = false;
208 Объявляет — FDynamicMesh3* ComponentMesh = &OutResult;
210 Объявляет — FMergeCoincidentMeshEdges Merger(ComponentMesh);
211 Записывает в Merger.MergeSearchTolerance значение 10.0f * FMathf::ZeroTolerance
212 Записывает в Merger.OnlyUniquePairs значение false
213 Если (Merger.Apply() == false)
215   Записывает в bFailedModifyNeedsRegen значение true
218 Если (Progress && Progress->Cancelled())
220   Возвращает false
224 Если (bFailedModifyNeedsRegen)
226   Вызывает OutResult.Clear()
227   Вызывает Converter.Convert(&DstMeshDescription, OutResult)
228   Если (bDiscardAttributes)
230     Вызывает OutResult.DiscardAttributes()
235 Возвращает true
```

<a id="sym-676196"></a>

## FSimplifyMeshOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CleaningOps/SimplifyMeshOp.cpp, строка 240 · function

```
void FSimplifyMeshOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 240–454

```
242 Если (Progress && Progress->Cancelled())
244   Завершает вызов без значения
248 Объявляет — FDynamicMesh3* TargetMesh = ResultMesh.Get();
250 Если (Progress && Progress->Cancelled())
252   Завершает вызов без значения
255 Объявляет — int OriginalTriCount = OriginalMesh->TriangleCount();
256 Объявляет — double UseGeometricTolerance = (bGeometricDeviationConstraint) ? GeometricTolerance : 0.0;
257 Если (SimplifierType == ESimplifyType::QEM)
259   Объявляет — bool bUseQuadricMemory = true;
260   Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, !bDiscardAttributes)
261   Вызывает ComputeSimplify<FQEMSimplification>(TargetMesh, bReproject, OriginalTriCount, *OriginalMesh, *OriginalMeshSpatial, MeshBoundaryConstraint, GroupBoundaryConstraint, MaterialBoundaryConstraint, bPreserveSharpEdges, bAllowSeamCollapse, bPreventNormalFlips, bPreventTinyTriangles, TargetMode, TargetPercentage, TargetCount, TargetEdgeLength, TargetQuadricError, MinimalPlanarAngleThresh, FQEMSimplification::ESimplificationCollapseModes::MinimalQuadricPositionError, bUseQuadricMemory, UseGeometricTolerance, RegularizeWeight, CustomGeometricErrorScaleF, CustomEdgeLengthScaleF, CustomQuadricErrorScaleF)
274 Иначе
274   Если (SimplifierType == ESimplifyType::Attribute)
276     Объявляет — bool bUseQuadricMemory = false;
277     Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, !bDiscardAttributes)
278     Если (!ResultMesh->HasAttributes() && !ResultMesh->HasVertexNormals())
280       Вызывает FMeshNormals::QuickComputeVertexNormals(*ResultMesh, false)
282     Вызывает ComputeSimplify<FAttrMeshSimplification>(TargetMesh, bReproject, OriginalTriCount, *OriginalMesh, *OriginalMeshSpatial, MeshBoundaryConstraint, GroupBoundaryConstraint, MaterialBoundaryConstraint, bPreserveSharpEdges, bAllowSeamCollapse, bPreventNormalFlips, bPreventTinyTriangles, TargetMode, TargetPercentage, TargetCount, TargetEdgeLength, TargetQuadricError, MinimalPlanarAngleThresh, FAttrMeshSimplification::ESimplificationCollapseModes::MinimalQuadricPositionError, bUseQuadricMemory, UseGeometricTolerance, RegularizeWeight, CustomGeometricErrorScaleF, CustomEdgeLengthScaleF, CustomQuadricErrorScaleF)
295   Иначе
295     Если (SimplifierType == ESimplifyType::MinimalPlanar)
297       Объявляет — bool bUseQuadricMemory = false;
298       Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, !bDiscardAttributes)
299       Если (!ResultMesh->HasAttributes() && !ResultMesh->HasVertexNormals())
301         Вызывает FMeshNormals::QuickComputeVertexNormals(*ResultMesh, false)
303       Вызывает ComputeSimplify<FQEMSimplification>(TargetMesh, bReproject, OriginalTriCount, *OriginalMesh, *OriginalMeshSpatial, MeshBoundaryConstraint, GroupBoundaryConstraint, MaterialBoundaryConstraint, bPreserveSharpEdges, bAllowSeamCollapse, bPreventNormalFlips, bPreventTinyTriangles, ESimplifyTargetType::MinimalPlanar, TargetPercentage, TargetCount, TargetEdgeLength, TargetQuadricError, MinimalPlanarAngleThresh, FQEMSimplification::ESimplificationCollapseModes::MinimalQuadricPositionError, bUseQuadricMemory, UseGeometricTolerance, RegularizeWeight, CustomGeometricErrorScaleF, CustomEdgeLengthScaleF, CustomQuadricErrorScaleF)
316     Иначе
316       Если (SimplifierType == ESimplifyType::MinimalExistingVertex)
318         Объявляет — bool bUseQuadricMemory = true;
319         Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, !bDiscardAttributes)
320         Вызывает ComputeSimplify<FQEMSimplification>(TargetMesh, bReproject, OriginalTriCount, *OriginalMesh, *OriginalMeshSpatial, MeshBoundaryConstraint, GroupBoundaryConstraint, MaterialBoundaryConstraint, bPreserveSharpEdges, bAllowSeamCollapse, bPreventNormalFlips, bPreventTinyTriangles, TargetMode, TargetPercentage, TargetCount, TargetEdgeLength, TargetQuadricError, MinimalPlanarAngleThresh, FQEMSimplification::ESimplificationCollapseModes::MinimalExistingVertexError, bUseQuadricMemory, UseGeometricTolerance, RegularizeWeight, CustomGeometricErrorScaleF, CustomEdgeLengthScaleF, CustomQuadricErrorScaleF)
333       Иначе
333         Если (SimplifierType == ESimplifyType::MinimalPolygroup)
335           Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, !bDiscardAttributes)
336           Объявляет — FGroupTopology Topology(ResultMesh.Get(), true);
337           Если (Progress && Progress->Cancelled())
339             Завершает вызов без значения
342           Объявляет — FPolygroupRemesh Remesh(ResultMesh.Get(), &Topology, ConstrainedDelaunayTriangulate<double>);
343           Записывает в Remesh.SimplificationAngleTolerance значение PolyEdgeAngleTolerance
344           Вызывает Remesh.Compute()
346         Иначе
346           Если (SimplifierType == ESimplifyType::ClusterBased)
348             Объявляет — MeshClusterSimplify::FSimplifyOptions SimplifyOptions;
349             Записывает в SimplifyOptions.TargetEdgeLength значение TargetEdgeLength
350             Записывает в SimplifyOptions.FixBoundaryAngleTolerance значение BoundaryEdgeAngleTolerance
351             Записывает в SimplifyOptions.OptionalTargetEdgeLengthScale значение ClusterTargetEdgeLengthScaleF
353             Объявляет — auto RefineFlagsToConstraintLevel = [](EEdgeRefineFlags Flags) { if (bool(int(Flags) & (int)EEdgeRefineFlags::NoCollapse)) { return MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Fixed; } else if (bool(int(Flags) & (int)EEdgeRefineFlags::NoFlip)) { return MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Constrained; } return MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Free; };
365             Записывает в SimplifyOptions.PreserveEdges.Boundary значение RefineFlagsToConstraintLevel(MeshBoundaryConstraint)
366             Записывает в SimplifyOptions.PreserveEdges.PolyGroup значение RefineFlagsToConstraintLevel(GroupBoundaryConstraint)
367             Записывает в SimplifyOptions.PreserveEdges.Material значение RefineFlagsToConstraintLevel(MaterialBoundaryConstraint)
369             Если (bDiscardAttributes)
372               Вызывает SimplifyOptions.PreserveEdges.SetSeamConstraints(MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Free)
373               Записывает в SimplifyOptions.PreserveEdges.Material значение MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Free
374               Записывает в SimplifyOptions.bTransferAttributes значение false
376             Иначе
378               Вызывает SimplifyOptions.PreserveEdges.SetSeamConstraints(MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Constrained)
380               Записывает в SimplifyOptions.PreserveEdges.TangentSeam значение MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Free
381               Записывает в SimplifyOptions.bTransferAttributes значение true
385             Записывает в SimplifyOptions.PreserveEdges.NormalSeam значение bPreserveSharpEdges ? MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Constrained : MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Free
389             Вызывает MeshClusterSimplify::Simplify(*OriginalMesh, *ResultMesh, SimplifyOptions)
391           Иначе
393             Если (!MeshReduction)
396               Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, !bDiscardAttributes)
397               Завершает вызов без значения
400             Объявляет — const FMeshDescription* SrcMeshDescription = OriginalMeshDescription.Get();
402             Если (Progress && Progress->Cancelled())
404               Завершает вызов без значения
407             Объявляет — float PercentReduction = 1.f;
408             Если (TargetMode == ESimplifyTargetType::Percentage)
410               Записывает в PercentReduction значение FMath::Max(TargetPercentage / 100., .001)
412             Иначе
412               Если (TargetMode == ESimplifyTargetType::TriangleCount)
414                 Объявляет — int32 NumTris = SrcMeshDescription->Polygons().Num();
415                 Записывает в PercentReduction значение NumTris > 0 ? (float)TargetCount / (float)NumTris : 0.f
417               Иначе
417                 Если (TargetMode == ESimplifyTargetType::VertexCount)
419                   Объявляет — int32 NumVerts = SrcMeshDescription->Vertices().Num();
420                   Записывает в PercentReduction значение NumVerts > 0 ? (float)TargetCount / (float)NumVerts : 0.f
422             Объявляет — bool bTargetIsTriangleCount = TargetMode != ESimplifyTargetType::VertexCount;
424             Если (!ComputeStandardSimplifier(MeshReduction, *SrcMeshDescription, *ResultMesh, PercentReduction, bTargetIsTriangleCount, bDiscardAttributes, Progress))
427               Завершает вызов без значения
432 Если (Progress && Progress->Cancelled())
434   Завершает вызов без значения
437 Если (!ResultMesh->HasAttributes())
439   Вызывает FMeshNormals::QuickComputeVertexNormals(*ResultMesh)
442 Если (!TargetMesh->HasAttributes() && bResultMustHaveAttributesEnabled)
444   Вызывает TargetMesh->EnableAttributes()
445   Если (TargetMesh->HasVertexUVs())
447     Вызывает CopyVertexUVsToOverlay(*TargetMesh, *TargetMesh->Attributes()->PrimaryUV())
449   Если (TargetMesh->HasVertexNormals())
451     Вызывает CopyVertexNormalsToOverlay(*TargetMesh, *TargetMesh->Attributes()->PrimaryNormals())
```

<a id="sym-676197"></a>

## FSimplifyMeshOp::CalculateResult::__anon9850dd3a0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CleaningOps/SimplifyMeshOp.cpp, строка 354 · function

```
FSimplifyMeshOp::CalculateResult::__anon9850dd3a0102(EEdgeRefineFlags Flags)
```

Лямбда AST · строки 354–364

```
353 Захват лямбды — []
355 Если (bool(int(Flags) & (int)EEdgeRefineFlags::NoCollapse))
357   Возвращает MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Fixed
359 Иначе
359   Если (bool(int(Flags) & (int)EEdgeRefineFlags::NoFlip))
361     Возвращает MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Constrained
363 Возвращает MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Free
```

<a id="sym-676198"></a>

## FVoxelBooleanMeshesOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CompositionOps/VoxelBooleanMeshesOp.cpp, строка 21 · function

```
void FVoxelBooleanMeshesOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 21–204

```
23 Ветка препроцессора — #if WITH_PROXYLOD
25   Объявляет — struct FVoxelBoolInterrupter : IVoxelBasedCSG::FInterrupter { FVoxelBoolInterrupter(FProgressCancel* ProgressCancel) : Progress(ProgressCancel) {} FProgressCancel* Progress; virtual ~FVoxelBoolInterrupter(){} virtual bool wasInterrupted(int percent = -1) override final { bool Cancelled = Progress && Progress->Cancelled(); return Cancelled; } } Interrupter(Progress);
39   Объявляет — FMeshDescription ResultMeshDescription;
40   Объявляет — FStaticMeshAttributes Attributes(ResultMeshDescription);
41   Вызывает Attributes.Register()
43   Если (VoxelCount < 16)
45     Записывает в VoxelCount значение 16
49   Записывает в VoxelSizeD значение ComputeVoxelSize()
52   Записывает в VoxelSizeD значение FMath::Max(VoxelSizeD, 0.001)
55   Объявляет — const double MaxIsoOffset = 2 * VoxelSizeD;
62   Объявляет — double CSGIsoSurface = 0.;
66   Объявляет — TUniquePtr<IVoxelBasedCSG> VoxelCSGTool = IVoxelBasedCSG::CreateCSGTool(VoxelSizeD);
67   Объявляет — FVector MergedOrigin;
70   Объявляет — FMeshDescription MeshDescriptions[2];
71   Цикл — for (int i = 0; i < 2; ++i)
74     Объявляет — FStaticMeshAttributes AddAttributes(MeshDescriptions[i]);
75     Вызывает AddAttributes.Register()
77     Объявляет — FConversionToMeshDescriptionOptions ToMeshDescriptionOptions;
78     Записывает в ToMeshDescriptionOptions.bSetPolyGroups значение false
79     Объявляет — FDynamicMeshToMeshDescription DynamicMeshToMeshDescription(ToMeshDescriptionOptions);
81     Вызывает DynamicMeshToMeshDescription.Convert(Meshes[i].Get(), MeshDescriptions[i])
84   Объявляет — IVoxelBasedCSG::FPlacedMesh A(&MeshDescriptions[0], Transforms[0]);
85   Объявляет — IVoxelBasedCSG::FPlacedMesh B(&MeshDescriptions[1], Transforms[1]);
87   Выбор ветви — switch (Operation)
89     Ветка EBooleanOperation::DifferenceAB
90       Записывает в CSGIsoSurface значение 0.
91       Вызывает VoxelCSGTool->ComputeDifference(Interrupter, A, B, ResultMeshDescription, MergedOrigin, AdaptivityD, CSGIsoSurface)
92       Выходит из ближайшего цикла или switch — break;
93     Ветка EBooleanOperation::DifferenceBA
94       Записывает в CSGIsoSurface значение 0.
95       Вызывает VoxelCSGTool->ComputeDifference(Interrupter, B, A, ResultMeshDescription, MergedOrigin, AdaptivityD, CSGIsoSurface)
96       Выходит из ближайшего цикла или switch — break;
97     Ветка EBooleanOperation::Intersect
98       Записывает в CSGIsoSurface значение FMath::Clamp(IsoSurfaceD, -MaxIsoOffset, MaxIsoOffset)
99       Вызывает VoxelCSGTool->ComputeIntersection(Interrupter, A, B, ResultMeshDescription, MergedOrigin, AdaptivityD, CSGIsoSurface)
100       Выходит из ближайшего цикла или switch — break;
101     Ветка EBooleanOperation::Union
102       Записывает в CSGIsoSurface значение FMath::Clamp(IsoSurfaceD, 0., MaxIsoOffset)
103       Вызывает VoxelCSGTool->ComputeUnion(Interrupter, A, B, ResultMeshDescription, MergedOrigin, AdaptivityD, CSGIsoSurface)
104       Выходит из ближайшего цикла или switch — break;
105     Ветка default
106       Вызывает check(0)
109   Записывает в ResultTransform значение FTransform3d(MergedOrigin)
111   Если (Interrupter.wasInterrupted())
113     Завершает вызов без значения
116   Объявляет — const bool bNeedAdditionalRemeshing = (CSGIsoSurface != IsoSurfaceD);
119   Если ( bNeedAdditionalRemeshing )
122     Объявляет — int32 NumRemeshes = FMath::CeilToInt( FMath::Abs(IsoSurfaceD - CSGIsoSurface) / MaxIsoOffset );
124     Объявляет — double DeltaIsoSurface = (IsoSurfaceD - CSGIsoSurface) / NumRemeshes;
126     Цикл — for (int32 i = 0; i < NumRemeshes; ++i)
128       Если (Interrupter.wasInterrupted())
130         Завершает вызов без значения
133       Объявляет — IVoxelBasedCSG::FPlacedMesh PlacedMesh;
134       Записывает в PlacedMesh.Mesh значение &ResultMeshDescription
135       Записывает в PlacedMesh.Transform значение static_cast<FTransform>(ResultTransform)
137       Объявляет — TArray< IVoxelBasedCSG::FPlacedMesh> SourceMeshes;
138       Вызывает SourceMeshes.Add(PlacedMesh)
141       Вызывает VoxelCSGTool->ComputeUnion(Interrupter, SourceMeshes, ResultMeshDescription, MergedOrigin, AdaptivityD, DeltaIsoSurface)
143       Записывает в ResultTransform значение FTransform3d(MergedOrigin)
147   Если (!Interrupter.wasInterrupted())
150     Объявляет — FMeshDescriptionToDynamicMesh Converter;
151     Вызывает Converter.Convert(&ResultMeshDescription, *ResultMesh)
153   Иначе
155     Завершает вызов без значения
159   Объявляет — bool bFixNormals = bAutoSimplify;
161   Если (bAutoSimplify)
163     Объявляет — FQEMSimplification Reducer(ResultMesh.Get());
164     Объявляет — FMeshConstraints constraints;
165     Вызывает FMeshConstraintsUtil::ConstrainAllSeams(constraints, *ResultMesh, true, false)
166     Вызывает Reducer.SetExternalConstraints(MoveTemp(constraints))
167     Записывает в Reducer.Progress значение Progress
169     Объявляет — const double MaxDisplacementSqr = 3. * VoxelSizeD * VoxelSizeD;
171     Вызывает Reducer.SimplifyToMaxError(MaxDisplacementSqr)
176   Если (bFixNormals && !Interrupter.wasInterrupted())
178     Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> OpResultMesh(ExtractResult().Release());
181     Объявляет — FEditNormalsOp EditNormalsOp;
182     Записывает в EditNormalsOp.OriginalMesh значение OpResultMesh
183     Записывает в EditNormalsOp.bFixInconsistentNormals значение true
184     Записывает в EditNormalsOp.bInvertNormals значение false
185     Записывает в EditNormalsOp.bRecomputeNormals значение true
186     Записывает в EditNormalsOp.NormalCalculationMethod значение ENormalCalculationMethod::AreaAngleWeighting
187     Записывает в EditNormalsOp.SplitNormalMethod значение ESplitNormalMethod::FaceNormalThreshold
188     Записывает в EditNormalsOp.bAllowSharpVertices значение true
189     Записывает в EditNormalsOp.NormalSplitThreshold значение 60.f
191     Вызывает EditNormalsOp.SetTransform(FTransform(ResultTransform))
193     Вызывает EditNormalsOp.CalculateResult(Progress)
195     Записывает в ResultMesh значение EditNormalsOp.ExtractResult()
198   Ветка препроцессора — #else // WITH_PROXYLOD
200     Записывает в *ResultMesh значение *Meshes[0]
201     Записывает в ResultTransform значение Transforms[0]
```

<a id="sym-676199"></a>

## FVoxelBooleanMeshesOp::CalculateResult::FVoxelBoolInterrupter::FVoxelBoolInterrupter

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CompositionOps/VoxelBooleanMeshesOp.cpp, строка 27 · function

```
FVoxelBooleanMeshesOp::CalculateResult::FVoxelBoolInterrupter::FVoxelBoolInterrupter(FProgressCancel * ProgressCancel)
```

AST · строки 27–27

```
27 Инициализирует — : Progress(ProgressCancel)
27 Пустое тело функции.
```

<a id="sym-676200"></a>

## FVoxelBooleanMeshesOp::CalculateResult::FVoxelBoolInterrupter::~FVoxelBoolInterrupter

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CompositionOps/VoxelBooleanMeshesOp.cpp, строка 29 · function

```
FVoxelBooleanMeshesOp::CalculateResult::FVoxelBoolInterrupter::~FVoxelBoolInterrupter()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-676201"></a>

## FVoxelBooleanMeshesOp::CalculateResult::FVoxelBoolInterrupter::wasInterrupted

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CompositionOps/VoxelBooleanMeshesOp.cpp, строка 30 · function

```
bool FVoxelBooleanMeshesOp::CalculateResult::FVoxelBoolInterrupter::wasInterrupted(int percent=-1)
```

AST · строки 30–34

```
32 Объявляет — bool Cancelled = Progress && Progress->Cancelled();
33 Возвращает Cancelled
```

<a id="sym-676202"></a>

## FVoxelBooleanMeshesOp::ComputeVoxelSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CompositionOps/VoxelBooleanMeshesOp.cpp, строка 206 · function

```
float FVoxelBooleanMeshesOp::ComputeVoxelSize() const
```

AST · строки 206–229

```
208 Объявляет — float Size = 0.f;
209 Объявляет — auto GrowSize = [&Size, this](const FDynamicMesh3& DynamicMesh, const FTransformSRT3d& Xform) { FAxisAlignedBox3d AABB = DynamicMesh.GetBounds(true); FVector Scale = Xform.GetScale3D(); FVector Extents = 2. * AABB.Extents(); // Scale with the local space scale. Extents.X = Extents.X * FMath::Abs(Scale.X); Extents.Y = Extents.Y * FMath::Abs(Scale.Y); Extents.Z = Extents.Z * FMath::Abs(Scale.Z); float MajorAxisSize = FMath::Max3(Extents.X, Extents.Y, Extents.Z); Size = FMath::Max(MajorAxisSize / VoxelCount, Size); };
223 Вызывает GrowSize(*Meshes[0], Transforms[0])
224 Вызывает GrowSize(*Meshes[1], Transforms[1])
227 Возвращает Size
```

<a id="sym-676203"></a>

## FVoxelBooleanMeshesOp::ComputeVoxelSize::__anonf8149e860102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CompositionOps/VoxelBooleanMeshesOp.cpp, строка 210 · function

```
FVoxelBooleanMeshesOp::ComputeVoxelSize::__anonf8149e860102(const FDynamicMesh3& DynamicMesh, const FTransformSRT3d& Xform)
```

Лямбда AST · строки 210–221

```
209 Захват лямбды — [&Size, this]
211 Объявляет — FAxisAlignedBox3d AABB = DynamicMesh.GetBounds(true);
212 Объявляет — FVector Scale = Xform.GetScale3D();
213 Объявляет — FVector Extents = 2. * AABB.Extents();
215 Записывает в Extents.X значение Extents.X * FMath::Abs(Scale.X)
216 Записывает в Extents.Y значение Extents.Y * FMath::Abs(Scale.Y)
217 Записывает в Extents.Z значение Extents.Z * FMath::Abs(Scale.Z)
219 Объявляет — float MajorAxisSize = FMath::Max3(Extents.X, Extents.Y, Extents.Z);
220 Записывает в Size значение FMath::Max(MajorAxisSize / VoxelCount, Size)
```

<a id="sym-676204"></a>

## FVoxelMergeMeshesOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CompositionOps/VoxelMergeMeshesOp.cpp, строка 20 · function

```
void FVoxelMergeMeshesOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 20–175

```
22 Ветка препроцессора — #if WITH_PROXYLOD
24   Объявляет — struct FVoxelBoolInterrupter : IVoxelBasedCSG::FInterrupter { FVoxelBoolInterrupter(FProgressCancel* ProgressCancel) : Progress(ProgressCancel) {} FProgressCancel* Progress; virtual ~FVoxelBoolInterrupter() {} virtual bool wasInterrupted(int percent = -1) override final { bool Cancelled = Progress && Progress->Cancelled(); return Cancelled; } } Interrupter(Progress);
37   Объявляет — FMeshDescription MergedMeshesDescription;
38   Объявляет — FStaticMeshAttributes Attributes(MergedMeshesDescription);
39   Вызывает Attributes.Register()
42   Записывает в VoxelSizeD значение ComputeVoxelSize()
45   Записывает в VoxelSizeD значение FMath::Max(VoxelSizeD, 0.001)
48   Объявляет — TUniquePtr<IVoxelBasedCSG> VoxelCSGTool = IVoxelBasedCSG::CreateCSGTool(VoxelSizeD);
51   Объявляет — TArray<FMeshDescription> MeshDescriptions;
52   Вызывает MeshDescriptions.SetNum(Meshes.Num())
53   Цикл — for (int i = 0; i < Meshes.Num(); ++i)
55     Объявляет — FStaticMeshAttributes AddAttributes(MeshDescriptions[i]);
56     Вызывает AddAttributes.Register()
58     Объявляет — FConversionToMeshDescriptionOptions ToMeshDescriptionOptions;
59     Записывает в ToMeshDescriptionOptions.bSetPolyGroups значение false
60     Объявляет — FDynamicMeshToMeshDescription DynamicMeshToMeshDescription(ToMeshDescriptionOptions);
62     Вызывает DynamicMeshToMeshDescription.Convert(Meshes[i].Get(), MeshDescriptions[i])
65   Объявляет — TArray<IVoxelBasedCSG::FPlacedMesh> PlacedMeshes;
66   Вызывает PlacedMeshes.Reserve(Meshes.Num())
67   Цикл — for (int i = 0; i < MeshDescriptions.Num(); ++i)
69     Объявляет — IVoxelBasedCSG::FPlacedMesh PlacedMesh(&MeshDescriptions[i], Transforms[i]);
70     Вызывает PlacedMeshes.Add(PlacedMesh)
74   Объявляет — const double MaxIsoOffset = 2 * VoxelSizeD;
75   Объявляет — const double CSGIsoSurface = FMath::Clamp(IsoSurfaceD, 0., MaxIsoOffset);
76   Объявляет — FVector MergedOrigin;
77   Объявляет — bool bSuccess = VoxelCSGTool->ComputeUnion(Interrupter, PlacedMeshes, MergedMeshesDescription, MergedOrigin, AdaptivityD, CSGIsoSurface);
78   Записывает в ResultTransform значение FTransform3d(MergedOrigin)
80   Если (!bSuccess || Interrupter.wasInterrupted())
82     Завершает вызов без значения
85   Объявляет — const bool bNeedAdditionalRemeshing = (CSGIsoSurface != IsoSurfaceD);
88   Если (bNeedAdditionalRemeshing)
91     Объявляет — int32 NumRemeshes = FMath::CeilToInt(FMath::Abs(IsoSurfaceD - CSGIsoSurface) / MaxIsoOffset);
93     Объявляет — double DeltaIsoSurface = (IsoSurfaceD - CSGIsoSurface) / NumRemeshes;
95     Цикл — for (int32 i = 0; i < NumRemeshes; ++i)
97       Если (Interrupter.wasInterrupted())
99         Завершает вызов без значения
102       Объявляет — IVoxelBasedCSG::FPlacedMesh PlacedMesh;
103       Записывает в PlacedMesh.Mesh значение &MergedMeshesDescription
104       Записывает в PlacedMesh.Transform значение static_cast<FTransform>(ResultTransform)
106       Объявляет — TArray< IVoxelBasedCSG::FPlacedMesh> SourceMeshes;
107       Вызывает SourceMeshes.Add(PlacedMesh)
110       Вызывает VoxelCSGTool->ComputeUnion(Interrupter, SourceMeshes, MergedMeshesDescription, MergedOrigin, AdaptivityD, DeltaIsoSurface)
112       Записывает в ResultTransform значение FTransform3d(MergedOrigin)
116   Если (!Interrupter.wasInterrupted())
119     Объявляет — FMeshDescriptionToDynamicMesh Converter;
120     Вызывает Converter.Convert(&MergedMeshesDescription, *ResultMesh)
122   Иначе
124     Завершает вызов без значения
128   Объявляет — bool bFixNormals = bAutoSimplify;
130   Если (bAutoSimplify)
132     Объявляет — FQEMSimplification Reducer(ResultMesh.Get());
133     Объявляет — FMeshConstraints constraints;
134     Вызывает FMeshConstraintsUtil::ConstrainAllSeams(constraints, *ResultMesh, true, false)
135     Вызывает Reducer.SetExternalConstraints(MoveTemp(constraints))
136     Записывает в Reducer.Progress значение Progress
138     Объявляет — const double MaxDisplacementSqr = 3. *VoxelSizeD * VoxelSizeD;
140     Вызывает Reducer.SimplifyToMaxError(MaxDisplacementSqr)
145   Если (bFixNormals && !Interrupter.wasInterrupted())
148     Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> OpResultMesh(ExtractResult().Release());
151     Объявляет — FEditNormalsOp EditNormalsOp;
152     Записывает в EditNormalsOp.OriginalMesh значение OpResultMesh
153     Записывает в EditNormalsOp.bFixInconsistentNormals значение true
154     Записывает в EditNormalsOp.bInvertNormals значение false
155     Записывает в EditNormalsOp.bRecomputeNormals значение true
156     Записывает в EditNormalsOp.NormalCalculationMethod значение ENormalCalculationMethod::AreaAngleWeighting
157     Записывает в EditNormalsOp.SplitNormalMethod значение ESplitNormalMethod::FaceNormalThreshold
158     Записывает в EditNormalsOp.bAllowSharpVertices значение true
159     Записывает в EditNormalsOp.NormalSplitThreshold значение 60.f
161     Вызывает EditNormalsOp.SetTransform(FTransform(ResultTransform))
163     Вызывает EditNormalsOp.CalculateResult(Progress)
165     Записывает в ResultMesh значение EditNormalsOp.ExtractResult()
169   Ветка препроцессора — #else // WITH_PROXYLOD
171     Записывает в *ResultMesh значение *Meshes[0]
172     Записывает в ResultTransform значение Transforms[0]
```

<a id="sym-676205"></a>

## FVoxelMergeMeshesOp::CalculateResult::FVoxelBoolInterrupter::FVoxelBoolInterrupter

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CompositionOps/VoxelMergeMeshesOp.cpp, строка 26 · function

```
FVoxelMergeMeshesOp::CalculateResult::FVoxelBoolInterrupter::FVoxelBoolInterrupter(FProgressCancel * ProgressCancel)
```

AST · строки 26–26

```
26 Инициализирует — : Progress(ProgressCancel)
26 Пустое тело функции.
```

<a id="sym-676206"></a>

## FVoxelMergeMeshesOp::CalculateResult::FVoxelBoolInterrupter::~FVoxelBoolInterrupter

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CompositionOps/VoxelMergeMeshesOp.cpp, строка 28 · function

```
FVoxelMergeMeshesOp::CalculateResult::FVoxelBoolInterrupter::~FVoxelBoolInterrupter()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-676207"></a>

## FVoxelMergeMeshesOp::CalculateResult::FVoxelBoolInterrupter::wasInterrupted

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CompositionOps/VoxelMergeMeshesOp.cpp, строка 29 · function

```
bool FVoxelMergeMeshesOp::CalculateResult::FVoxelBoolInterrupter::wasInterrupted(int percent=-1)
```

AST · строки 29–33

```
31 Объявляет — bool Cancelled = Progress && Progress->Cancelled();
32 Возвращает Cancelled
```

<a id="sym-676208"></a>

## FVoxelMergeMeshesOp::ComputeVoxelSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CompositionOps/VoxelMergeMeshesOp.cpp, строка 178 · function

```
float FVoxelMergeMeshesOp::ComputeVoxelSize() const
```

AST · строки 178–201

```
180 Объявляет — float Size = 0.f;
181 Объявляет — auto GrowSize = [&Size, this](const FDynamicMesh3& DynamicMesh, const FTransformSRT3d& Xform) { FAxisAlignedBox3d AABB = DynamicMesh.GetBounds(true); FVector Scale = Xform.GetScale3D(); FVector Extents = 2. * AABB.Extents(); // Scale with the local space scale. Extents.X = Extents.X * FMath::Abs(Scale.X); Extents.Y = Extents.Y * FMath::Abs(Scale.Y); Extents.Z = Extents.Z * FMath::Abs(Scale.Z); float MajorAxisSize = FMath::Max3(Extents.X, Extents.Y, Extents.Z); Size = FMath::Max(MajorAxisSize / VoxelCount, Size); };
194 Цикл — for (int32 i = 0; i < Meshes.Num(); ++i)
196   Вызывает GrowSize(*Meshes[i], Transforms[i])
199 Возвращает Size
```

<a id="sym-676209"></a>

## FVoxelMergeMeshesOp::ComputeVoxelSize::__anona06ceef60102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CompositionOps/VoxelMergeMeshesOp.cpp, строка 182 · function

```
FVoxelMergeMeshesOp::ComputeVoxelSize::__anona06ceef60102(const FDynamicMesh3& DynamicMesh, const FTransformSRT3d& Xform)
```

Лямбда AST · строки 182–193

```
181 Захват лямбды — [&Size, this]
183 Объявляет — FAxisAlignedBox3d AABB = DynamicMesh.GetBounds(true);
184 Объявляет — FVector Scale = Xform.GetScale3D();
185 Объявляет — FVector Extents = 2. * AABB.Extents();
187 Записывает в Extents.X значение Extents.X * FMath::Abs(Scale.X)
188 Записывает в Extents.Y значение Extents.Y * FMath::Abs(Scale.Y)
189 Записывает в Extents.Z значение Extents.Z * FMath::Abs(Scale.Z)
191 Объявляет — float MajorAxisSize = FMath::Max3(Extents.X, Extents.Y, Extents.Z);
192 Записывает в Size значение FMath::Max(MajorAxisSize / VoxelCount, Size)
```

<a id="sym-676210"></a>

## CollapseDegenerateEdgesOnVertexPath

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CuttingOps/EmbedPolygonsOp.cpp, строка 24 · function

```
void CollapseDegenerateEdgesOnVertexPath(FDynamicMesh3 & Mesh,TArray<int> & VertexIDsIO,TArray<int> & PathVertCorrespondIO)
```

AST · строки 24–115

```
28 Объявляет — TArray<int> VertexIDs = VertexIDsIO;
29 Объявляет — TMultiMap<int, int> VertexIDToPathVertIdx;
30 Цикл — for (int PathIdx = 0; PathIdx < PathVertCorrespondIO.Num(); PathIdx++)
32   Вызывает VertexIDToPathVertIdx.Add(VertexIDs[PathVertCorrespondIO[PathIdx]], PathIdx)
36 Объявляет — TSet<int> Edges;
37 Цикл — for (int LastIdx = VertexIDs.Num() - 1, Idx = 0; Idx < VertexIDs.Num(); LastIdx = Idx++)
39   Объявляет — int EID = Mesh.FindEdge(VertexIDs[LastIdx], VertexIDs[Idx]);
40   Если (EID >= 0)
42     Вызывает Edges.Add(EID)
46 Объявляет — const double DegenerateEdgeTol = .1;
47 Объявляет — double Tol2 = DegenerateEdgeTol * DegenerateEdgeTol;
48 Объявляет — FVector3d A, B;
49 Объявляет — int Collapsed = 0;
50 Объявляет — TArray<int> FoundValues;
51 Тело цикла — do
53   Записывает в Collapsed значение 0
54   Перебор — for (int EID : Edges)
56     Если (!Mesh.IsEdge(EID))
58       Переходит к следующей итерации — continue;
60     Вызывает Mesh.GetEdgeV(EID, A, B)
61     Объявляет — double DSq = DistanceSquared(A,B);
62     Если (DSq > Tol2)
64       Переходит к следующей итерации — continue;
67     Объявляет — FIndex2i EV = Mesh.GetEdgeV(EID);
69     Если (Mesh.HasAttributes() && Mesh.Attributes()->IsSeamVertex(EV.B, false))
71       Вызывает Swap(EV.A, EV.B)
73       Если (Mesh.HasAttributes() && Mesh.Attributes()->IsSeamVertex(EV.B, false))
75         Переходит к следующей итерации — continue;
78     Объявляет — FDynamicMesh3::FEdgeCollapseInfo CollapseInfo;
79     Объявляет — EMeshResult Result = Mesh.CollapseEdge(EV.A, EV.B, CollapseInfo);
80     Если (Result == EMeshResult::Ok)
83       Если (VertexIDToPathVertIdx.Contains(CollapseInfo.RemovedVertex))
85         Вызывает FoundValues.Reset()
86         Вызывает VertexIDToPathVertIdx.MultiFind(CollapseInfo.RemovedVertex, FoundValues)
87         Перебор — for (int V : FoundValues)
89           Вызывает VertexIDToPathVertIdx.Add(CollapseInfo.KeptVertex, V)
91         Вызывает VertexIDToPathVertIdx.Remove(CollapseInfo.RemovedVertex)
93       Операция — Collapsed++
51 Условие продолжения — (Collapsed > 0)
100 Вызывает VertexIDsIO.Reset()
101 Перебор — for (int VID : VertexIDs)
103   Если (Mesh.IsVertex(VID))
105     Объявляет — int NewIdx = VertexIDsIO.Num();
106     Вызывает VertexIDsIO.Add(VID)
107     Вызывает FoundValues.Reset()
108     Вызывает VertexIDToPathVertIdx.MultiFind(VID, FoundValues)
109     Перебор — for (int V : FoundValues)
111       Записывает в PathVertCorrespondIO[V] значение NewIdx
```

<a id="sym-676211"></a>

## FEmbedPolygonsOp::CleanPolygon

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CuttingOps/EmbedPolygonsOp.cpp, строка 117 · function

```
TArray<FPolygon2d> FEmbedPolygonsOp::CleanPolygon(const FPolygon2d & Input)
```

AST · строки 117–139

```
119 Объявляет — TArray<FPolygon2d> Result;
121 Объявляет — FGeneralPolygon2d GeneralPolygon(Input);
122 Объявляет — FGeneralPolygon2d Empty;
123 Объявляет — TUnionPolygon2Polygon2<FGeneralPolygon2d, double> Union(GeneralPolygon, Empty);
124 Объявляет — bool bResolveSuccess = Union.ComputeResult();
125 Если (bResolveSuccess && !Union.Result.IsEmpty())
128   Цикл — for (int32 Idx = 0; Idx < Union.Result.Num(); ++Idx)
130     Вызывает Result.Add(Union.Result[Idx].GetOuter())
133 Иначе
136   Вызывает Result.Add(Input)
138 Возвращает Result
```

<a id="sym-676212"></a>

## FEmbedPolygonsOp::BooleanPath

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CuttingOps/EmbedPolygonsOp.cpp, строка 141 · function

```
void FEmbedPolygonsOp::BooleanPath(FProgressCancel * Progress)
```

AST · строки 141–318

```
143 Если (ResultMesh->TriangleCount() == 0 || ResultMesh->VertexCount() == 0)
145   Завершает вызов без значения
148 Объявляет — FAxisAlignedBox3d Bounds = OriginalMesh->GetBounds();
149 Объявляет — double MeshDiameter = Bounds.MaxDim();
151 Объявляет — FFrame3d Frame = PolygonFrame;
153 Объявляет — FVector3d Dir = Frame.Z();
154 Объявляет — FInterval1d Range;
155 Цикл — for (int CornerIdx = 0; CornerIdx < 8; CornerIdx++)
157   Объявляет — FVector3d Corner = Bounds.GetCorner(CornerIdx);
158   Вызывает Range.Contain(Dir.Dot(Corner - Frame.Origin))
161 Вызывает Range.Expand(1.0)
163 Записывает в Frame.Origin значение Frame.Origin + Range.Min * Dir
165 Объявляет — TArray<FPolygon2d> CutPolygons = CleanPolygon(GetPolygon());
167 Объявляет — FDynamicMesh3 ExtrudedPolygons;
168 Вызывает ExtrudedPolygons.EnableMeshComponents(ResultMesh->GetComponentsFlags())
169 Если (ResultMesh->HasAttributes())
171   Вызывает ExtrudedPolygons.EnableAttributes()
172   Вызывает ExtrudedPolygons.Attributes()->EnableMatchingAttributes(*ResultMesh->Attributes())
174 Объявляет — FDynamicMeshEditor AppendEditor(&ExtrudedPolygons);
175 Объявляет — FMeshIndexMappings IndexMaps_Unused;
177 Перебор — for (const FPolygon2d& CutPolygon : CutPolygons)
179   Объявляет — FGeneralizedCylinderGenerator ExtrudePolyGen;
180   Записывает в ExtrudePolyGen.CrossSection значение CutPolygon
181   Записывает в ExtrudePolyGen.InitialFrame значение Frame
182   Вызывает ExtrudePolyGen.Path.Add(Frame.Origin)
183   Вызывает ExtrudePolyGen.Path.Add(PolygonFrame.Origin + Range.Max * Dir)
184   Записывает в ExtrudePolyGen.bCapped значение true
185   Записывает в ExtrudePolyGen.bUVScaleRelativeWorld значение true
186   Записывает в ExtrudePolyGen.UnitUVInWorldCoordinates значение MeshDiameter
187   Объявляет — FDynamicMesh3 ExtrudePoly;
188   Вызывает ExtrudePoly.EnableMeshComponents(ResultMesh->GetComponentsFlags())
189   Если (ResultMesh->HasAttributes())
191     Вызывает ExtrudePoly.EnableAttributes()
192     Вызывает ExtrudePoly.Attributes()->EnableMatchingAttributes(*ResultMesh->Attributes())
194   Вызывает ExtrudePoly.Copy(&ExtrudePolyGen.Generate())
195   Вызывает AppendEditor.AppendMesh(&ExtrudePoly, IndexMaps_Unused)
197 Объявляет — FMeshBoolean::EBooleanOp BoolOp = FMeshBoolean::EBooleanOp::Difference;
198 Выбор ветви — switch (Operation)
200   Ветка EEmbeddedPolygonOpMethod::InsertPolygon
201     Записывает в BoolOp значение FMeshBoolean::EBooleanOp::NewGroupInside
202     Выходит из ближайшего цикла или switch — break;
203   Ветка EEmbeddedPolygonOpMethod::TrimInside
204     Записывает в BoolOp значение FMeshBoolean::EBooleanOp::TrimInside
205     Выходит из ближайшего цикла или switch — break;
206   Ветка EEmbeddedPolygonOpMethod::TrimOutside
207     Записывает в BoolOp значение FMeshBoolean::EBooleanOp::TrimOutside
208     Выходит из ближайшего цикла или switch — break;
209   Ветка EEmbeddedPolygonOpMethod::CutThrough
210     Записывает в BoolOp значение FMeshBoolean::EBooleanOp::Difference
211     Выходит из ближайшего цикла или switch — break;
212   Ветка EEmbeddedPolygonOpMethod::CutOutside
213     Записывает в BoolOp значение FMeshBoolean::EBooleanOp::Intersect
214     Выходит из ближайшего цикла или switch — break;
215   Ветка default
216     Вызывает unimplemented()
219 Если (Progress && Progress->Cancelled())
221   Завершает вызов без значения
224 Объявляет — int MaxGroupID = ResultMesh->MaxGroupID();
225 Объявляет — FMeshBoolean Boolean(ResultMesh.Get(), &ExtrudedPolygons, ResultMesh.Get(), BoolOp);
226 Записывает в Boolean.Progress значение Progress
227 Записывает в Boolean.bSimplifyAlongNewEdges значение true
228 Записывает в Boolean.bPutResultInInputSpace значение true
229 Вызывает Boolean.Compute()
237 Записывает в bOperationSucceeded значение true
239 Если (Progress && Progress->Cancelled())
241   Завершает вызов без значения
245 Если (Operation == EEmbeddedPolygonOpMethod::TrimInside || Operation == EEmbeddedPolygonOpMethod::TrimOutside)
247   Записывает в EmbeddedEdges значение Boolean.CreatedBoundaryEdges
249 Иначе
249   Если (Boolean.CreatedBoundaryEdges.Num() > 0 && bAttemptFixHolesOnBoolean)
251     Объявляет — FMeshBoundaryLoops OpenBoundary(Boolean.Result, false);
252     Объявляет — TSet<int> ConsiderEdges(Boolean.CreatedBoundaryEdges);
253     Записывает в OpenBoundary.EdgeFilterFunc значение [&ConsiderEdges](int EID) { return ConsiderEdges.Contains(EID); }
257     Вызывает OpenBoundary.Compute()
259     Если (Progress && Progress->Cancelled())
261       Завершает вызов без значения
266     Объявляет — const bool bNeedsNormalsAndUVs = Boolean.Result->HasAttributes();
268     Объявляет — const double MeshUVScaleFactor = (1.0 / Boolean.Result->GetBounds().MaxDim());
270     Перебор — for (FEdgeLoop& Loop : OpenBoundary.Loops)
272       Объявляет — FMinimalHoleFiller Filler(Boolean.Result, Loop);
273       Вызывает Filler.Fill(ResultMesh->AllocateTriangleGroup())
275       Если (bNeedsNormalsAndUVs)
278         Объявляет — TArray<FVector3d> VertexPositions;
279         Вызывает Loop.GetVertices(VertexPositions)
281         Объявляет — FVector3d PlaneOrigin, PlaneNormal;
282         Вызывает PolygonTriangulation::ComputePolygonPlane<double>(VertexPositions, PlaneNormal, PlaneOrigin)
283         Обновляет PlaneNormal операцией *= с -1.0
285         Объявляет — FDynamicMeshEditor Editor(ResultMesh.Get());
286         Объявляет — FFrame3d ProjectionFrame(PlaneOrigin, PlaneNormal);
287         Вызывает Editor.SetTriangleNormals(Filler.NewTriangles)
288         Вызывает Editor.SetTriangleUVsFromProjection(Filler.NewTriangles, ProjectionFrame, MeshUVScaleFactor)
291     Перебор — for (int EID : Boolean.CreatedBoundaryEdges)
293       Если (Boolean.Result->IsEdge(EID) && Boolean.Result->IsBoundaryEdge(EID))
295         Вызывает EdgesOnFailure.Add(EID)
299   Иначе
301     Записывает в EdgesOnFailure значение Boolean.CreatedBoundaryEdges
306 Если (Operation == EEmbeddedPolygonOpMethod::CutOutside || Operation == EEmbeddedPolygonOpMethod::CutThrough || Operation == EEmbeddedPolygonOpMethod::InsertPolygon)
308   Перебор — for (int EID : ResultMesh->EdgeIndicesItr())
310     Объявляет — FDynamicMesh3::FEdge Edge = ResultMesh->GetEdge(EID);
311     Если (ResultMesh->GetTriangleGroup(Edge.Tri[0]) < MaxGroupID != ResultMesh->GetTriangleGroup(Edge.Tri[1]) < MaxGroupID)
314       Вызывает EmbeddedEdges.Add(EID)
```

<a id="sym-676213"></a>

## FEmbedPolygonsOp::BooleanPath::__anon3f1f84b50102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CuttingOps/EmbedPolygonsOp.cpp, строка 254 · function

```
FEmbedPolygonsOp::BooleanPath::__anon3f1f84b50102(int EID)
```

Лямбда AST · строки 254–256

```
253 Захват лямбды — [&ConsiderEdges]
255 Возвращает ConsiderEdges.Contains(EID)
```

<a id="sym-676214"></a>

## FEmbedPolygonsOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CuttingOps/EmbedPolygonsOp.cpp, строка 320 · function

```
void FEmbedPolygonsOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 320–613

```
322 Записывает в bOperationSucceeded значение false
324 Если (Progress && Progress->Cancelled())
326   Завершает вызов без значения
328 Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, !bDiscardAttributes)
330 Если (bCutWithBoolean)
332   Вызывает BooleanPath(Progress)
333   Завершает вызов без значения
336 Объявляет — double MeshDiameter = OriginalMesh->GetBounds().MaxDim();
337 Объявляет — double UVScaleFactor = 1.0 / MeshDiameter;
339 Объявляет — bool bCollapseDegenerateEdges = true;
341 Объявляет — FFrame3d Frame = PolygonFrame;
342 Записывает в Frame.Origin значение Frame.Origin + (2*MeshDiameter*Frame.Z())
344 Объявляет — TArray<FPolygon2d> CutPolygons = CleanPolygon(GetPolygon());
346 Если (!ensure(!CutPolygons.IsEmpty()))
348   Завершает вызов без значения
352 Объявляет — FPolygon2d Polygon = CutPolygons[0];
354 Объявляет — TArray<TPair<float, int>> SortedHitTriangles;
355 Вызывает TMeshQueries<FDynamicMesh3>::FindHitTriangles_LinearSearch(*ResultMesh, FRay3d(Frame.FromPlaneUV(Polygon[0]), -Frame.Z()), SortedHitTriangles)
357 Если (SortedHitTriangles.Num() < 1)
360   Завершает вызов без значения
363 Объявляет — int SecondHit = 1;
364 Если (Operation == EEmbeddedPolygonOpMethod::CutThrough || Operation == EEmbeddedPolygonOpMethod::CutOutside)
366   Цикл с условием — while (SecondHit < SortedHitTriangles.Num() && FMath::IsNearlyEqual(SortedHitTriangles[SecondHit].Key, SortedHitTriangles[0].Key))
368     Операция — SecondHit++
370   Если (SecondHit >= SortedHitTriangles.Num())
373     Записывает в SecondHit значение -1
377 Если (Progress && Progress->Cancelled())
379   Завершает вызов без значения
382 Операция — enum EDeleteMethod { DeleteNone, DeleteInside, DeleteOutside }
389 Объявляет — auto CutAllHoles = [](FDynamicMesh3& Mesh, const FFrame3d& F, const TArray<int>& TriStarts, const FPolygon2d& Polygon, EDeleteMethod DeleteMethod, TArray<TArray<int>>& AllPathVertIDs, TArray<TArray<int>>& AllPathVertCorrespond, bool bCollapseDegenerateEdges) { for (int TriStart : TriStarts) { if (!Mesh.IsTriangle(TriStart)) { return false; } } FMeshFaceSelection Selection(&Mesh); TArray<TArray<FVector2d>> PolygonPaths; for (int PathIdx = 0; PathIdx < TriStarts.Num(); PathIdx++) { PolygonPaths.Add(Polygon.GetVertices()); } bool bDidEmbed = EmbedProjectedPaths(&Mesh, TriStarts, F, PolygonPaths, AllPathVertIDs, AllPathVertCorrespond, true, &Selection); if (!bDidEmbed) { return false; } check(PolygonPaths.Num() == AllPathVertIDs.Num()); check(AllPathVertIDs.Num() == AllPathVertCorrespond.Num()); FDynamicMeshEditor MeshEditor(&Mesh); if (DeleteMethod != EDeleteMethod::DeleteNone) { bool bDidRemove; if (DeleteMethod == EDeleteMethod::DeleteOutside) { if (Selection.Num() == 0) { return false; // refuse to delete the entire mesh w/ a hole cut } TArray<int> InvSelection; InvSelection.Reserve(Mesh.TriangleCount() - Selection.Num()); for (int TID : Mesh.TriangleIndicesItr()) { if (!Selection.IsSelected(TID)) { InvSelection.Add(TID); } } bDidRemove = MeshEditor.RemoveTriangles(InvSelection, true); } else { if (Selection.Num() == Mesh.TriangleCount()) { return false; // refuse to delete the entire mesh w/ a hole cut } bDidRemove = MeshEditor.RemoveTriangles(Selection.AsArray(), true); } if (!bDidRemove) { return false; } } else { int GID = Mesh.AllocateTriangleGroup(); for (int TID : Selection) { Mesh.SetTriangleGroup(TID, GID); } } // remove triangles could have removed a path vertex entirely in weird cases; just consider that a failure for (const TArray<int>& PathVertIDs : AllPathVertIDs) { for (int VID : PathVertIDs) { if (!Mesh.IsVertex(VID)) { return false; } } } // collapse degenerate edges if we got em if (bCollapseDegenerateEdges) { for (int PathIdx = 0; PathIdx < AllPathVertIDs.Num(); PathIdx++) { CollapseDegenerateEdgesOnVertexPath(Mesh, AllPathVertIDs[PathIdx], AllPathVertCorrespond[PathIdx]); } } // For hole cut to be counted as success, hole cut vertices must be valid, unique, and correspond to valid boundary edges for (const TArray<int>& PathVertIDs : AllPathVertIDs) { TSet<int> SeenVIDs; for (int LastIdx = PathVertIDs.Num() - 1, Idx = 0; Idx < PathVertIDs.Num(); LastIdx = Idx++) { check(Mesh.IsVertex(PathVertIDs[Idx])); // collapse shouldn't leave invalid verts in, and we check + fail out on invalid verts above that, so seeing them here should be impossible int EID = Mesh.FindEdge(PathVertIDs[LastIdx], PathVertIDs[Idx]); if (!Mesh.IsEdge(EID) || (!Mesh.IsBoundaryEdge(EID) && DeleteMethod != EDeleteMethod::DeleteNone)) { return false; } if (SeenVIDs.Contains(PathVertIDs[Idx])) { return false; } SeenVIDs.Add(PathVertIDs[Idx]); } } return true; };
501 Объявляет — auto CutHole = [CutAllHoles](FDynamicMesh3& Mesh, const FFrame3d& F, int TriStart, const FPolygon2d& PolygonArg, EDeleteMethod DeleteMethod, TArray<int>& PathVertIDs, TArray<int>& PathVertCorrespond, bool bCollapseDegenerateEdges) { TArray<int> TriStarts; TriStarts.Add(TriStart); TArray<TArray<int>> AllPathVertIDs, AllPathVertCorrespond; bool bResult = CutAllHoles(Mesh, F, TriStarts, PolygonArg, DeleteMethod, AllPathVertIDs, AllPathVertCorrespond, bCollapseDegenerateEdges); if (bResult && ensure(AllPathVertIDs.Num() == 1 && AllPathVertCorrespond.Num() ==1)) { PathVertIDs = AllPathVertIDs[0]; PathVertCorrespond = AllPathVertCorrespond[0]; } return bResult; };
515 Если (Progress && Progress->Cancelled())
517   Завершает вызов без значения
520 Объявляет — EDeleteMethod DeleteMethod = EDeleteMethod::DeleteInside;
521 Если (Operation == EEmbeddedPolygonOpMethod::InsertPolygon)
523   Записывает в DeleteMethod значение EDeleteMethod::DeleteNone
525 Иначе
525   Если (Operation == EEmbeddedPolygonOpMethod::TrimOutside || Operation == EEmbeddedPolygonOpMethod::CutOutside)
527     Записывает в DeleteMethod значение EDeleteMethod::DeleteOutside
530 Объявляет — bool bIsCutOperation = Operation == EEmbeddedPolygonOpMethod::CutThrough || Operation == EEmbeddedPolygonOpMethod::CutOutside;
531 Если (!bIsCutOperation || SecondHit == -1)
533   Объявляет — TArray<int> PathVertIDs, PathVertCorrespond;
534   Объявляет — bool bCutSide1 = CutHole(*ResultMesh, Frame, SortedHitTriangles[0].Value, Polygon, DeleteMethod, PathVertIDs, PathVertCorrespond, bCollapseDegenerateEdges);
535   Вызывает RecordEmbeddedEdges(PathVertIDs)
536   Если (!bCutSide1 || PathVertIDs.Num() < 2)
538     Записывает в EdgesOnFailure значение EmbeddedEdges
539     Завершает вызов без значения
542 Иначе
544   Объявляет — TArray<int> HitTris;
545   Вызывает HitTris.Add(SortedHitTriangles[0].Value)
546   Вызывает HitTris.Add(SortedHitTriangles[SecondHit].Value)
547   Объявляет — TArray<TArray<int>> AllPathVertIDs, AllPathVertCorrespond;
548   Объявляет — bool bCutSide2 = CutAllHoles(*ResultMesh, Frame, HitTris, Polygon, DeleteMethod, AllPathVertIDs, AllPathVertCorrespond, bCollapseDegenerateEdges);
549   Вызывает RecordEmbeddedEdges(AllPathVertIDs[0])
550   Вызывает RecordEmbeddedEdges(AllPathVertIDs[1])
551   Если (!bCutSide2 || AllPathVertIDs[0].Num() < 2 || AllPathVertIDs[1].Num() < 2)
553     Записывает в EdgesOnFailure значение EmbeddedEdges
554     Завершает вызов без значения
556   Объявляет — FDynamicMeshEditor MeshEditor(ResultMesh.Get());
557   Объявляет — FDynamicMeshEditResult ResultOut;
558   Объявляет — bool bReverseOrientation = Operation == EEmbeddedPolygonOpMethod::CutOutside;
559   Объявляет — bool bStitched = MeshEditor.StitchSparselyCorrespondedVertexLoops(AllPathVertIDs[0], AllPathVertCorrespond[0], AllPathVertIDs[1], AllPathVertCorrespond[1], ResultOut, bReverseOrientation);
560   Если (!bStitched)
563     Завершает вызов без значения
565   Если (ResultMesh->HasAttributes())
567     Вызывает MeshEditor.SetTubeNormals(ResultOut.NewTriangles, AllPathVertIDs[0], AllPathVertCorrespond[0], AllPathVertIDs[1], AllPathVertCorrespond[1], bReverseOrientation)
568     Объявляет — TArray<float> UValues;
568     Вызывает UValues.SetNumUninitialized(AllPathVertCorrespond[1].Num() + 1)
569     Объявляет — FVector3f ZVec = -(FVector3f)Frame.Z();
570     Объявляет — float Along = 0;
571     Цикл — for (int UIdx = 0; UIdx < UValues.Num(); UIdx++)
573       Записывает в UValues[UIdx] значение Along
574       Обновляет Along операцией += с Distance(Polygon[UIdx % Polygon.VertexCount()], Polygon[(UIdx + 1) % Polygon.VertexCount()])
577     Цикл — for (int UVIdx = 0, NumUVLayers = ResultMesh->Attributes()->NumUVLayers(); UVIdx < NumUVLayers; UVIdx++)
579       Вызывает MeshEditor.SetGeneralTubeUVs(ResultOut.NewTriangles, AllPathVertIDs[0], AllPathVertCorrespond[0], AllPathVertIDs[1], AllPathVertCorrespond[1], UValues, ZVec, UVScaleFactor, FVector2f::Zero(), UVIdx )
612 Записывает в bOperationSucceeded значение true
```

<a id="sym-676215"></a>

## FEmbedPolygonsOp::CalculateResult::__anon3f1f84b50202

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CuttingOps/EmbedPolygonsOp.cpp, строка 390 · function

```
FEmbedPolygonsOp::CalculateResult::__anon3f1f84b50202(FDynamicMesh3& Mesh, const FFrame3d& F, const TArray<int>& TriStarts, const FPolygon2d& Polygon, EDeleteMethod DeleteMethod, TArray<TArray<int>>& AllPathVertIDs, TArray<TArray<int>>& AllPathVertCorrespond, bool bCollapseDegenerateEdges)
```

Лямбда AST · строки 390–499

```
389 Захват лямбды — []
391 Перебор — for (int TriStart : TriStarts)
393   Если (!Mesh.IsTriangle(TriStart))
395     Возвращает false
398 Объявляет — FMeshFaceSelection Selection(&Mesh);
400 Объявляет — TArray<TArray<FVector2d>> PolygonPaths;
401 Цикл — for (int PathIdx = 0; PathIdx < TriStarts.Num(); PathIdx++)
403   Вызывает PolygonPaths.Add(Polygon.GetVertices())
405 Объявляет — bool bDidEmbed = EmbedProjectedPaths(&Mesh, TriStarts, F, PolygonPaths, AllPathVertIDs, AllPathVertCorrespond, true, &Selection);
406 Если (!bDidEmbed)
408   Возвращает false
411 Вызывает check(PolygonPaths.Num() == AllPathVertIDs.Num())
412 Вызывает check(AllPathVertIDs.Num() == AllPathVertCorrespond.Num())
414 Объявляет — FDynamicMeshEditor MeshEditor(&Mesh);
415 Если (DeleteMethod != EDeleteMethod::DeleteNone)
417   Объявляет — bool bDidRemove;
418   Если (DeleteMethod == EDeleteMethod::DeleteOutside)
420     Если (Selection.Num() == 0)
422       Возвращает false
424     Объявляет — TArray<int> InvSelection;
425     Вызывает InvSelection.Reserve(Mesh.TriangleCount() - Selection.Num())
426     Перебор — for (int TID : Mesh.TriangleIndicesItr())
428       Если (!Selection.IsSelected(TID))
430         Вызывает InvSelection.Add(TID)
433     Записывает в bDidRemove значение MeshEditor.RemoveTriangles(InvSelection, true)
435   Иначе
437     Если (Selection.Num() == Mesh.TriangleCount())
439       Возвращает false
441     Записывает в bDidRemove значение MeshEditor.RemoveTriangles(Selection.AsArray(), true)
443   Если (!bDidRemove)
445     Возвращает false
448 Иначе
450   Объявляет — int GID = Mesh.AllocateTriangleGroup();
451   Перебор — for (int TID : Selection)
453     Вызывает Mesh.SetTriangleGroup(TID, GID)
458 Перебор — for (const TArray<int>& PathVertIDs : AllPathVertIDs)
460   Перебор — for (int VID : PathVertIDs)
462     Если (!Mesh.IsVertex(VID))
464       Возвращает false
470 Если (bCollapseDegenerateEdges)
472   Цикл — for (int PathIdx = 0; PathIdx < AllPathVertIDs.Num(); PathIdx++)
474     Вызывает CollapseDegenerateEdgesOnVertexPath(Mesh, AllPathVertIDs[PathIdx], AllPathVertCorrespond[PathIdx])
479 Перебор — for (const TArray<int>& PathVertIDs : AllPathVertIDs)
481   Объявляет — TSet<int> SeenVIDs;
482   Цикл — for (int LastIdx = PathVertIDs.Num() - 1, Idx = 0; Idx < PathVertIDs.Num(); LastIdx = Idx++)
484     Вызывает check(Mesh.IsVertex(PathVertIDs[Idx]))
485     Объявляет — int EID = Mesh.FindEdge(PathVertIDs[LastIdx], PathVertIDs[Idx]);
486     Если (!Mesh.IsEdge(EID) || (!Mesh.IsBoundaryEdge(EID) && DeleteMethod != EDeleteMethod::DeleteNone))
488       Возвращает false
490     Если (SeenVIDs.Contains(PathVertIDs[Idx]))
492       Возвращает false
494     Вызывает SeenVIDs.Add(PathVertIDs[Idx])
498 Возвращает true
```

<a id="sym-676216"></a>

## FEmbedPolygonsOp::CalculateResult::__anon3f1f84b50302

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CuttingOps/EmbedPolygonsOp.cpp, строка 502 · function

```
FEmbedPolygonsOp::CalculateResult::__anon3f1f84b50302(FDynamicMesh3& Mesh, const FFrame3d& F, int TriStart, const FPolygon2d& PolygonArg, EDeleteMethod DeleteMethod, TArray<int>& PathVertIDs, TArray<int>& PathVertCorrespond, bool bCollapseDegenerateEdges)
```

Лямбда AST · строки 502–513

```
501 Захват лямбды — [CutAllHoles]
503 Объявляет — TArray<int> TriStarts;
504 Вызывает TriStarts.Add(TriStart)
505 Объявляет — TArray<TArray<int>> AllPathVertIDs, AllPathVertCorrespond;
506 Объявляет — bool bResult = CutAllHoles(Mesh, F, TriStarts, PolygonArg, DeleteMethod, AllPathVertIDs, AllPathVertCorrespond, bCollapseDegenerateEdges);
507 Если (bResult && ensure(AllPathVertIDs.Num() == 1 && AllPathVertCorrespond.Num() ==1))
509   Записывает в PathVertIDs значение AllPathVertIDs[0]
510   Записывает в PathVertCorrespond значение AllPathVertCorrespond[0]
512 Возвращает bResult
```

<a id="sym-676217"></a>

## FEmbedPolygonsOp::RecordEmbeddedEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/CuttingOps/EmbedPolygonsOp.cpp, строка 615 · function

```
void FEmbedPolygonsOp::RecordEmbeddedEdges(TArray<int> & PathVertIDs)
```

AST · строки 615–630

```
617 Цикл — for (int LastIdx = PathVertIDs.Num() - 1, Idx = 0; Idx < PathVertIDs.Num(); LastIdx = Idx++)
619   Объявляет — int A = PathVertIDs[LastIdx];
620   Объявляет — int B = PathVertIDs[Idx];
621   Если (ResultMesh->IsVertex(A) && ResultMesh->IsVertex(B))
623     Объявляет — int EID = ResultMesh->FindEdge(A, B);
624     Если (ResultMesh->IsEdge(EID))
626       Вызывает EmbeddedEdges.Add(EID)
```

<a id="sym-676218"></a>

## FModelingOperatorsEditorOnlyModule::StartupModule

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/ModelingOperatorsEditorOnlyModule.cpp, строка 7 · function

```
void FModelingOperatorsEditorOnlyModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-676219"></a>

## FModelingOperatorsEditorOnlyModule::ShutdownModule

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/ModelingOperatorsEditorOnlyModule.cpp, строка 12 · function

```
void FModelingOperatorsEditorOnlyModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-676220"></a>

## FCalculateTangentsOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/ParameterizationOps/CalculateTangentsOp.cpp, строка 11 · function

```
void FCalculateTangentsOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 11–64

```
13 Если (Progress && Progress->Cancelled())
15   Завершает вызов без значения
18 Объявляет — TUniquePtr<FMeshTangentsd> Tangents = MakeUnique<FMeshTangentsd>(SourceMesh.Get());
20 Если (SourceMesh->HasAttributes() == false || SourceMesh->Attributes()->NumUVLayers() < 1 || SourceMesh->Attributes()->NumNormalLayers() == 0)
24   Записывает в bNoAttributesError значение true
25   Вызывает Tangents->InitializeTriVertexTangents(true)
26   Вызывает SetResult(MoveTemp(Tangents))
27   Завершает вызов без значения
30 Если (TargetUVLayer < 0 || TargetUVLayer >= SourceMesh->Attributes()->NumUVLayers())
32   Объявляет — int32 ClampedLayer = FMath::Clamp(TargetUVLayer, 0, SourceMesh->Attributes()->NumUVLayers() - 1);
33   Вызывает UE_LOGF(LogGeometry, Warning, "Tangents compute requested invalid UV layer: %d. Using layer %d instead", TargetUVLayer, ClampedLayer)
34   Записывает в TargetUVLayer значение ClampedLayer
37 Выбор ветви — switch (CalculationMethod)
40   Ветка default
41   Ветка EMeshTangentsType::FastMikkTSpace
42     Вызывает CalculateStandard(Progress, Tangents)
43     Выходит из ближайшего цикла или switch — break;
45   Ветка EMeshTangentsType::PerTriangle
46     Вызывает CalculateStandard(Progress, Tangents)
47     Выходит из ближайшего цикла или switch — break;
49   Ветка EMeshTangentsType::MikkTSpace
50   Ветка препроцессора — #if WITH_MIKKTSPACE
51     Вызывает CalculateMikkT(Progress, Tangents)
52     Ветка препроцессора — #else
53       Вызывает CalculateStandard(Progress, Tangents)
55   Выходит из ближайшего цикла или switch — break;
58   Ветка EMeshTangentsType::CopyExisting
59     Вызывает CopyFromSource(Progress, Tangents)
60     Выходит из ближайшего цикла или switch — break;
63 Вызывает SetResult(MoveTemp(Tangents))
```

<a id="sym-676221"></a>

## FCalculateTangentsOp::CalculateStandard

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/ParameterizationOps/CalculateTangentsOp.cpp, строка 67 · function

```
void FCalculateTangentsOp::CalculateStandard(FProgressCancel * Progress,TUniquePtr<FMeshTangentsd> & Tangents)
```

AST · строки 67–76

```
69 Объявляет — const FDynamicMeshNormalOverlay* NormalOverlay = SourceMesh->Attributes()->PrimaryNormals();
70 Объявляет — const FDynamicMeshUVOverlay* UVOverlay = SourceMesh->Attributes()->GetUVLayer(TargetUVLayer);
72 Объявляет — FComputeTangentsOptions Options;
73 Записывает в Options.bAveraged значение (CalculationMethod != EMeshTangentsType::PerTriangle)
75 Вызывает Tangents->ComputeTriVertexTangents(NormalOverlay, UVOverlay, Options)
```

<a id="sym-676222"></a>

## FCalculateTangentsOp::CopyFromSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/ParameterizationOps/CalculateTangentsOp.cpp, строка 79 · function

```
void FCalculateTangentsOp::CopyFromSource(FProgressCancel * Progress,TUniquePtr<FMeshTangentsd> & Tangents)
```

AST · строки 79–91

```
81 Объявляет — int32 NumTangents = SourceTangents->GetTangents().Num();
82 Если (NumTangents != SourceMesh->MaxTriangleID() * 3)
84   Вызывает ensure(NumTangents == 0)
85   Записывает в bNoAttributesError значение true
86   Вызывает Tangents->InitializeTriVertexTangents(true)
87   Завершает вызов без значения
90 Вызывает Tangents->CopyTriVertexTangents(*SourceTangents)
```

<a id="sym-676223"></a>

## FCalculateTangentsOp::CalculateMikkT

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/ParameterizationOps/CalculateTangentsOp.cpp, строка 94 · function

```
void FCalculateTangentsOp::CalculateMikkT(FProgressCancel * Progress,TUniquePtr<FMeshTangentsd> & Tangents)
```

Передаёт управление DynamicMeshMikkTWrapper::ComputeTangents с аргументами *Tangents, TargetUVLayer. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает DynamicMeshMikkTWrapper::ComputeTangents(*Tangents, TargetUVLayer)
```

<a id="sym-676224"></a>

## FParameterizeMeshOp::FLinearMesh::FLinearMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/ParameterizationOps/ParameterizeMeshOp.cpp, строка 30 · function

```
FParameterizeMeshOp::FLinearMesh::FLinearMesh(const FDynamicMesh3 & Mesh,UE::Geometry::FPolygroupSet * InputGroups)
```

Границы Ctags · строки 30–151

```
32 Объявляет — TArray<FVector3f>& Positions = this->VertexBuffer;
36 Объявляет — TArray<int32> TriFromID;
37 Объявляет — TArray<int32> TriToID;
38 Объявляет — TArray<int32> VertFromID;
42 Объявляет — const int32 MaxTriID = Mesh.MaxTriangleID();
43 Объявляет — const int32 NumTris = Mesh.TriangleCount();
46 Вызывает TriFromID.SetNum(MaxTriID)
49 Вызывает TriToID.Empty(NumTris)
51 Объявляет — int32 count = 0;
52 Перебор — for (int TriID : Mesh.TriangleIndicesItr())
54   Вызывает TriToID.Add(TriID)
55   Записывает в TriFromID[TriID] значение count
56   Операция — count++
62 Объявляет — const int32 MaxVertID = Mesh.MaxVertexID();
63 Объявляет — const int32 NumVerts = Mesh.VertexCount();
66 Вызывает VertFromID.Empty(MaxVertID)
67 Вызывает VertFromID.AddUninitialized(MaxVertID)
70 Вызывает VertToID.Empty(NumVerts)
72 Объявляет — int32 count = 0;
73 Перебор — for (int VtxID : Mesh.VertexIndicesItr())
75   Вызывает VertToID.Add(VtxID)
76   Записывает в VertFromID[VtxID] значение count
77   Операция — count++
83 Объявляет — int32 NumVerts = Mesh.VertexCount();
84 Вызывает Positions.Empty(NumVerts)
86 Перебор — for (const FVector3d& Vertex : Mesh.VerticesItr())
88   Вызывает Positions.Add(static_cast<FVector3f>(Vertex))
92 Объявляет — const int32 NumTris = Mesh.TriangleCount();
96 Вызывает IndexBuffer.Empty(NumTris * 3)
97 Перебор — for (const FIndex3i& Tri : Mesh.TrianglesItr())
99   Цикл — for (int i = 0; i < 3; ++i)
101     Объявляет — int VtxID = Tri[i];
102     Объявляет — int32 RemapVtx = VertFromID[VtxID];
103     Вызывает IndexBuffer.Add(RemapVtx)
111 Вызывает AdjacencyBuffer.Empty(NumTris * 3)
114 Если (InputGroups)
116   Перебор — for (int TriID : Mesh.TriangleIndicesItr())
118     Объявляет — FIndex3i NbrTris = Mesh.GetTriNeighbourTris(TriID);
119     Цикл — for (int32 i = 0; i < 3; ++i)
121       Объявляет — const int32 NbrID = NbrTris[i];
123       Объявляет — int32 RemapNbrID = FDynamicMesh3::InvalidID;
124       Если (NbrID != FDynamicMesh3::InvalidID)
126         Объявляет — const int32 CurTriGroup = InputGroups->GetGroup(TriID);
127         Объявляет — const int32 NbrTriGroup = InputGroups->GetGroup(NbrID);
129         Записывает в RemapNbrID значение (CurTriGroup == NbrTriGroup) ? TriFromID[NbrID] : FDynamicMesh3::InvalidID
132       Вызывает AdjacencyBuffer.Add(RemapNbrID)
137 Иначе
139   Перебор — for (int TriID : Mesh.TriangleIndicesItr())
141     Объявляет — FIndex3i NbrTris = Mesh.GetTriNeighbourTris(TriID);
142     Цикл — for (int32 i = 0; i < 3; ++i)
144       Объявляет — int32 NbrID = NbrTris[i];
146       Объявляет — int32 RemapNbrID = (NbrID != FDynamicMesh3::InvalidID) ? TriFromID[NbrID] : FDynamicMesh3::InvalidID;
147       Вызывает AdjacencyBuffer.Add(RemapNbrID)
```

<a id="sym-676225"></a>

## FParameterizeMeshOp::CopyNewUVsToMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/ParameterizationOps/ParameterizeMeshOp.cpp, строка 155 · function

```
void FParameterizeMeshOp::CopyNewUVsToMesh(FDynamicMesh3 & Mesh,const FLinearMesh & LinearMesh,const FDynamicMesh3 & FlippedMesh,const TArray<FVector2D> & UVVertexBuffer,const TArray<int32> & UVIndexBuffer,const TArray<int32> & VertexRemapArray,bool bReverseOrientation)
```

AST · строки 155–229

```
164 Если (!Mesh.HasAttributes())
166   Вызывает Mesh.EnableAttributes()
168 Объявляет — FDynamicMeshUVOverlay* UVOverlay = Mesh.Attributes()->GetUVLayer(UVLayer);
169 Если (UVOverlay == nullptr)
171   Вызывает Mesh.Attributes()->SetNumUVLayers(UVLayer + 1)
172   Записывает в UVOverlay значение Mesh.Attributes()->GetUVLayer(UVLayer)
176 Вызывает UVOverlay->ClearElements()
177 Вызывает checkSlow(UVOverlay->ElementCount() == 0)
180 Объявляет — int32 NumUVs = UVVertexBuffer.Num();
181 Объявляет — TArray<int32> UVOffsetToElID;
181 Вызывает UVOffsetToElID.Reserve(NumUVs)
183 Цикл — for (int32 i = 0; i < NumUVs; ++i)
185   Объявляет — FVector2D UV = UVVertexBuffer[i];
188   Объявляет — const int32 NewID = UVOverlay->AppendElement(FVector2f(UV));
189   Вызывает UVOffsetToElID.Add(NewID)
192 Объявляет — int32 NumUVTris = UVIndexBuffer.Num() / 3;
193 Цикл — for (int32 i = 0; i < NumUVTris; ++i)
195   Объявляет — int32 t = i * 3;
197   Объявляет — FIndex3i UVTri(UVIndexBuffer[t], UVIndexBuffer[t + 1], UVIndexBuffer[t + 2]);
200   Объявляет — FIndex3i TriVertIDs;
201   Цикл — for (int c = 0; c < 3; ++c)
204     Объявляет — int32 Offset = VertexRemapArray[UVTri[c]];
206     Объявляет — int32 VertID = LinearMesh.VertToID[Offset];
208     Записывает в TriVertIDs[c] значение VertID
212   Объявляет — int32 TriID = FlippedMesh.FindTriangle(TriVertIDs[0], TriVertIDs[1], TriVertIDs[2]);
214   Вызывает checkSlow(TriID != FDynamicMesh3::InvalidID)
216   Объявляет — FIndex3i ElTri;
217   Если (bReverseOrientation)
219     Записывает в ElTri значение FIndex3i(UVOffsetToElID[UVTri[1]], UVOffsetToElID[UVTri[0]], UVOffsetToElID[UVTri[2]])
221   Иначе
223     Записывает в ElTri значение FIndex3i(UVOffsetToElID[UVTri[0]], UVOffsetToElID[UVTri[1]], UVOffsetToElID[UVTri[2]])
227   Вызывает UVOverlay->SetTriangle(TriID, ElTri)
```

<a id="sym-676226"></a>

## FParameterizeMeshOp::LayoutToUDIMByPolygroup

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/ParameterizationOps/ParameterizeMeshOp.cpp, строка 231 · function

```
void FParameterizeMeshOp::LayoutToUDIMByPolygroup(FDynamicMesh3 & InOutMesh,UE::Geometry::FPolygroupSet & PolygroupSet)
```

AST · строки 231–256

```
233 Объявляет — FDynamicMeshUVEditor UVEditor(&InOutMesh, UVLayer, true);
234 Объявляет — TMap<int32, TArray<int32> > TidsPerTile;
236 Перебор — for (int32 Tid : InOutMesh.TriangleIndicesItr())
238   Если (UVEditor.GetOverlay()->IsSetTriangle(Tid))
240     Объявляет — int32 TidGroup = PolygroupSet.GetGroup(Tid);
241     Вызывает TidsPerTile.FindOrAdd(TidGroup).Add(Tid)
245 Объявляет — TArray<int32> Tiles;
246 Вызывает TidsPerTile.GetKeys(Tiles)
247 Вызывает Tiles.Sort()
248 Цикл — for (int32 FlatGroupID = 0; FlatGroupID < Tiles.Num(); ++FlatGroupID)
250   Объявляет — FVector2i TilePos;
251   Записывает в TilePos.X значение FlatGroupID % 10
252   Записывает в TilePos.Y значение FlatGroupID / 10
254   Вызывает ensure(UVEditor.UDIMPack(Width, Gutter, TilePos, TidsPerTile.Find(Tiles[FlatGroupID])))
```

<a id="sym-676227"></a>

## FParameterizeMeshOp::ComputeUVs_UVAtlas

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/ParameterizationOps/ParameterizeMeshOp.cpp, строка 259 · function

```
bool FParameterizeMeshOp::ComputeUVs_UVAtlas(FDynamicMesh3 & Mesh,TFunction<bool (float)> & Interrupter)
```

AST · строки 259–334

```
261 Ветка препроцессора — #if NO_UVATLAS
263   Вызывает ensureMsgf(false, TEXT("UVAtlas not available; this should not be called!"))
264   Возвращает false
266   Ветка препроцессора — #else // NO_UVATLAS
268     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ParameterizeMeshOp_ComputeUVs_UVAtlas)
271     Объявляет — bool bNonDegenerate = true;
272     Если (Mesh.TriangleCount() == 1)
274       Перебор — for (int32 TriID : Mesh.TriangleIndicesItr())
276         Объявляет — double Area = Mesh.GetTriArea(TriID);
277         Записывает в bNonDegenerate значение bNonDegenerate && FMath::Abs(Area) > 1.e-5
281     Если (!bNonDegenerate)
283       Вызывает NewResultInfo.AddError(FGeometryError(0, LOCTEXT("DegenerateMeshError", "Mesh Contains Degenerate Triangles, Cannot be processed by UVAtlas")))
284       Возвращает false
290     Объявляет — const bool bFixOrientation = true;
291     Объявляет — FDynamicMesh3 FlippedMesh(EMeshComponents::FaceGroups);
292     Вызывает FlippedMesh.Copy(Mesh, false, false, false, false)
293     Если (bFixOrientation)
295       Вызывает FlippedMesh.ReverseOrientation(false)
299     Объявляет — FLinearMesh LinearMesh(FlippedMesh, (bRespectInputGroups && InputGroups.IsValid()) ? InputGroups.Get() : nullptr);
302     Объявляет — TArray<FVector2D> UVVertexBuffer;
303     Объявляет — TArray<int32> UVIndexBuffer;
304     Объявляет — TArray<int32> VertexRemapArray;
307     Объявляет — float MaxStretch = Stretch;
308     Объявляет — int32 MaxChartNumber = NumCharts;
310     Объявляет — TUniquePtr<IProxyLODParameterization> ParameterizationTool = IProxyLODParameterization::CreateTool();
311     Объявляет — bool bSuccess = ParameterizationTool->GenerateUVs(Width, Height, Gutter, LinearMesh.VertexBuffer, LinearMesh.IndexBuffer, LinearMesh.AdjacencyBuffer, Interrupter, UVVertexBuffer, UVIndexBuffer, VertexRemapArray, MaxStretch, MaxChartNumber);
317     Если (bSuccess)
319       Вызывает CopyNewUVsToMesh(Mesh, LinearMesh, FlippedMesh, UVVertexBuffer, UVIndexBuffer, VertexRemapArray, bFixOrientation)
321     Иначе
323       Вызывает NewResultInfo.AddError(FGeometryError(0, LOCTEXT("UVAtlasFailed", "UVAtlas failed")))
326     Если (bPackToUDIMSByOriginPolygroup && bRespectInputGroups && InputGroups.IsValid())
328       Вызывает LayoutToUDIMByPolygroup(Mesh, *InputGroups)
331     Возвращает bSuccess
```

<a id="sym-676228"></a>

## FParameterizeMeshOp::ComputeUVs_XAtlas

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/ParameterizationOps/ParameterizeMeshOp.cpp, строка 344 · function

```
bool FParameterizeMeshOp::ComputeUVs_XAtlas(FDynamicMesh3 & Mesh,TFunction<bool (float)> & Interrupter)
```

AST · строки 344–387

```
346 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ParameterizeMeshOp_ComputeUVs_XAtlas)
349 Объявляет — const bool bFixOrientation = true;
350 Объявляет — FDynamicMesh3 FlippedMesh(EMeshComponents::FaceGroups);
351 Вызывает FlippedMesh.Copy(Mesh, false, false, false, false)
352 Если (bFixOrientation)
354   Вызывает FlippedMesh.ReverseOrientation(false)
358 Объявляет — FLinearMesh LinearMesh(FlippedMesh, (bRespectInputGroups && InputGroups.IsValid()) ? InputGroups.Get() : nullptr);
361 Объявляет — TArray<FVector2D> UVVertexBuffer;
362 Объявляет — TArray<int32> UVIndexBuffer;
363 Объявляет — TArray<int32> VertexRemapArray;
365 Объявляет — XAtlasWrapper::XAtlasChartOptions ChartOptions;
366 Записывает в ChartOptions.MaxIterations значение XAtlasMaxIterations
367 Объявляет — XAtlasWrapper::XAtlasPackOptions PackOptions;
368 Объявляет — bool bSuccess = XAtlasWrapper::ComputeUVs(LinearMesh.IndexBuffer, LinearMesh.VertexBuffer, ChartOptions, PackOptions, UVVertexBuffer, UVIndexBuffer, VertexRemapArray);
377 Если (bSuccess)
379   Вызывает CopyNewUVsToMesh(Mesh, LinearMesh, FlippedMesh, UVVertexBuffer, UVIndexBuffer, VertexRemapArray, bFixOrientation)
381 Иначе
383   Вызывает NewResultInfo.AddError(FGeometryError(0, LOCTEXT("XAtlasFailed", "XAtlas failed")))
386 Возвращает bSuccess
```

<a id="sym-676229"></a>

## FParameterizeMeshOp::ComputeUVs_PatchBuilder

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/ParameterizationOps/ParameterizeMeshOp.cpp, строка 392 · function

```
bool FParameterizeMeshOp::ComputeUVs_PatchBuilder(FDynamicMesh3 & InOutMesh,FProgressCancel * ProgressCancel)
```

AST · строки 392–431

```
394 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ParameterizeMeshOp_ComputeUVs_PatchBuilder)
396 Объявляет — FPatchBasedMeshUVGenerator UVGenerator;
398 Объявляет — TUniquePtr<FPolygroupSet> PolygroupConstraint;
399 Если (bRespectInputGroups && InputGroups.IsValid())
401   Записывает в UVGenerator.GroupConstraint значение InputGroups.Get()
404 Записывает в UVGenerator.TargetPatchCount значение FMath::Max(1, InitialPatchCount)
405 Записывает в UVGenerator.bNormalWeightedPatches значение true
406 Записывает в UVGenerator.PatchNormalWeight значение FMath::Clamp(PatchCurvatureAlignmentWeight, 0.0, 999999.0)
407 Записывает в UVGenerator.MinPatchSize значение 2
409 Записывает в UVGenerator.MergingThreshold значение FMath::Clamp(PatchMergingMetricThresh, 0.001, 9999.0)
410 Записывает в UVGenerator.MaxNormalDeviationDeg значение FMath::Clamp(PatchMergingAngleThresh, 0.0, 180.0)
412 Записывает в UVGenerator.NormalSmoothingRounds значение FMath::Clamp(ExpMapNormalSmoothingSteps, 0, 9999)
413 Записывает в UVGenerator.NormalSmoothingAlpha значение FMath::Clamp(ExpMapNormalSmoothingAlpha, 0.0, 1.0)
415 Записывает в UVGenerator.bAutoAlignPatches значение true
416 Записывает в UVGenerator.bAutoPack значение bEnablePacking
417 Записывает в UVGenerator.PackingTextureResolution значение FMath::Clamp(this->Width, 16, 4096)
418 Записывает в UVGenerator.PackingGutterWidth значение this->Gutter
421 Объявляет — FDynamicMeshUVEditor UVEditor(&InOutMesh, UVLayer, true);
422 Объявляет — FGeometryResult Result = UVGenerator.AutoComputeUVs(*UVEditor.GetMesh(), *UVEditor.GetOverlay(), ProgressCancel);
424 Если (bPackToUDIMSByOriginPolygroup && bRespectInputGroups && InputGroups.IsValid())
426   Вызывает LayoutToUDIMByPolygroup(InOutMesh, *InputGroups)
429 Вызывает SetResultInfo(NewResultInfo)
430 Возвращает (Result.HasFailed() == false)
```

<a id="sym-676230"></a>

## FParameterizeMeshOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/ParameterizationOps/ParameterizeMeshOp.cpp, строка 435 · function

```
void FParameterizeMeshOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 435–488

```
437 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ParameterizeMeshOp_CalculateResult)
439 Если (!InputMesh.IsValid())
441   Вызывает SetResultInfo(FGeometryResult::Failed())
442   Завершает вызов без значения
445 Записывает в ResultMesh значение MakeUnique<FDynamicMesh3>(*InputMesh)
446 Если (Progress && Progress->Cancelled())
448   Вызывает SetResultInfo(FGeometryResult::Cancelled())
449   Завершает вызов без значения
453 Если (Method == EParamOpBackend::PatchBuilder)
455   Вызывает ComputeUVs_PatchBuilder(*ResultMesh, Progress)
456   Завершает вызов без значения
460 Объявляет — TFunction<bool(float)> Interrupter = [Progress](float)->bool {return !(Progress && Progress->Cancelled()); };
462 Ветка препроцессора — #if NO_UVATLAS
463   Объявляет — constexpr bool bUseXAtlas = true;
464   Объявляет — auto LogUVAtlasWarning = [] { UE_LOGF(LogGeometry, Warning, "AutoUV method UVAtlas not available; falling back to XAtlas instead."); };
468   Вызывает UE_CALL_ONCE(LogUVAtlasWarning)
469   Ветка препроцессора — #else // NO_UVATLAS
470     Объявляет — const bool bUseXAtlas = (Method == EParamOpBackend::XAtlas);
473 Записывает в NewResultInfo значение FGeometryResult(EGeometryResultType::InProgress)
476 Объявляет — bool bOK;
477 Если (bUseXAtlas)
479   Записывает в bOK значение ComputeUVs_XAtlas(*ResultMesh, Interrupter)
481 Иначе
483   Записывает в bOK значение ComputeUVs_UVAtlas(*ResultMesh, Interrupter)
486 Вызывает NewResultInfo.SetSuccess(bOK, Progress)
487 Вызывает SetResultInfo(NewResultInfo)
```

<a id="sym-676231"></a>

## FParameterizeMeshOp::CalculateResult::__anon202bf1340102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/ParameterizationOps/ParameterizeMeshOp.cpp, строка 460 · function

```
bool FParameterizeMeshOp::CalculateResult::__anon202bf1340102(float)
```

Лямбда AST · строки 460–460

```
460 Захват лямбды — [Progress]
460 Возвращает !(Progress && Progress->Cancelled())
```

<a id="sym-676232"></a>

## FParameterizeMeshOp::CalculateResult::__anon202bf1340202

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/ParameterizationOps/ParameterizeMeshOp.cpp, строка 465 · function

```
FParameterizeMeshOp::CalculateResult::__anon202bf1340202
```

Лямбда AST · строки 465–467

```
464 Захват лямбды — []
466 Вызывает UE_LOGF(LogGeometry, Warning, "AutoUV method UVAtlas not available; falling back to XAtlas instead.")
```

<a id="sym-676233"></a>

## UParameterizeMeshOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Private/ParameterizationOps/ParameterizeMeshOp.cpp, строка 492 · function

```
TUniquePtr<FDynamicMeshOperator> UParameterizeMeshOperatorFactory::MakeNewOperator()
```

AST · строки 492–536

```
494 Объявляет — TUniquePtr<FParameterizeMeshOp> Op = MakeUnique<FParameterizeMeshOp>();
496 Записывает в Op->InputMesh значение OriginalMesh
497 Записывает в Op->InputGroups значение GetPolygroups()
499 Выбор ветви — switch (Settings->Method)
501   Ветка EParameterizeMeshUVMethod::PatchBuilder
502     Записывает в Op->Method значение EParamOpBackend::PatchBuilder
503     Записывает в Op->InitialPatchCount значение PatchBuilderProperties->InitialPatches
504     Записывает в Op->bRespectInputGroups значение PatchBuilderProperties->bUsePolygroups
505     Записывает в Op->PatchCurvatureAlignmentWeight значение PatchBuilderProperties->CurvatureAlignment
506     Записывает в Op->PatchMergingMetricThresh значение PatchBuilderProperties->MergingDistortionThreshold
507     Записывает в Op->PatchMergingAngleThresh значение PatchBuilderProperties->MergingAngleThreshold
508     Записывает в Op->bPackToUDIMSByOriginPolygroup значение PatchBuilderProperties->bLayoutUDIMPerPolygroup
509     Записывает в Op->ExpMapNormalSmoothingSteps значение PatchBuilderProperties->SmoothingSteps
510     Записывает в Op->ExpMapNormalSmoothingAlpha значение PatchBuilderProperties->SmoothingAlpha
511     Записывает в Op->bEnablePacking значение PatchBuilderProperties->bRepack
512     Записывает в Op->Width значение PatchBuilderProperties->TextureResolution
513     Записывает в Op->Height значение PatchBuilderProperties->TextureResolution
514     Выходит из ближайшего цикла или switch — break;
515   Ветка EParameterizeMeshUVMethod::UVAtlas
516     Записывает в Op->Method значение EParamOpBackend::UVAtlas
517     Записывает в Op->Stretch значение UVAtlasProperties->IslandStretch
518     Записывает в Op->bRespectInputGroups значение UVAtlasProperties->bUsePolygroups
519     Записывает в Op->bPackToUDIMSByOriginPolygroup значение UVAtlasProperties->bLayoutUDIMPerPolygroup
520     Записывает в Op->NumCharts значение UVAtlasProperties->NumIslands
521     Записывает в Op->Width значение UVAtlasProperties->TextureResolution
522     Записывает в Op->Height значение UVAtlasProperties->TextureResolution
523     Выходит из ближайшего цикла или switch — break;
524   Ветка EParameterizeMeshUVMethod::XAtlas
525     Записывает в Op->Method значение EParamOpBackend::XAtlas
526     Записывает в Op->XAtlasMaxIterations значение XAtlasProperties->MaxIterations
527     Выходит из ближайшего цикла или switch — break;
530 Записывает в Op->UVLayer значение GetSelectedUVChannel()
532 Объявляет — FTransformSRT3d Transform(TargetTransform);
533 Вызывает Op->SetTransform(Transform)
535 Возвращает Op
```

<a id="sym-676234"></a>

## UE::Geometry::FSimplifyMeshOp::~FSimplifyMeshOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/CleaningOps/SimplifyMeshOp.h, строка 76 · prototype

```
UE::Geometry::FSimplifyMeshOp::~FSimplifyMeshOp()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676235"></a>

## UE::Geometry::FSimplifyMeshOp::ComputeStandardSimplifier

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/CleaningOps/SimplifyMeshOp.h, строка 135 · prototype

```
UE_API bool UE::Geometry::FSimplifyMeshOp::ComputeStandardSimplifier(IMeshReduction * MeshReduction,const FMeshDescription & SrcMeshDescription,FDynamicMesh3 & OutResult,float PercentReduction,bool bTriBasedReduction,bool bDiscardAttributes,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0677.md#sym-676195)

Комментарий исходника

```
Simple helper to compute UE Standard simplified mesh

@param MeshReduction Interface for mesh reduction; must be non-null
@param SrcMeshDescription Input mesh
@param OutResult Simplified mesh will be written to this mesh
@param PercentReduction Percent to reduce
@param bTriBasedReduction Whether to reduce based on triangles; otherwise, will reduce based on vertices
@param bDiscardAttributes Whether to discard attributes when simplifying
@param Progress If non-null, can early-out if this is set to request cancellation
@return true if succeeded, false otherwise (e.g. if cancelled)
```

<a id="sym-676236"></a>

## UE::Geometry::FSimplifyMeshOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/CleaningOps/SimplifyMeshOp.h, строка 140 · function

```
void UE::Geometry::FSimplifyMeshOp::SetTransform(const FTransform & Transform)
```

AST · строки 140–143

```
142 Записывает в ResultTransform значение (FTransform3d)Transform
```

<a id="sym-676237"></a>

## UE::Geometry::FSimplifyMeshOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/CleaningOps/SimplifyMeshOp.h, строка 149 · prototype

```
UE_API void UE::Geometry::FSimplifyMeshOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0677.md#sym-676196)

<a id="sym-676238"></a>

## UE::Geometry::FVoxelBooleanMeshesOp::~FVoxelBooleanMeshesOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/CompositionOps/VoxelBooleanMeshesOp.h, строка 24 · prototype

```
UE::Geometry::FVoxelBooleanMeshesOp::~FVoxelBooleanMeshesOp()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676239"></a>

## UE::Geometry::FVoxelBooleanMeshesOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/CompositionOps/VoxelBooleanMeshesOp.h, строка 50 · prototype

```
UE_API void UE::Geometry::FVoxelBooleanMeshesOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0677.md#sym-676198)

<a id="sym-676240"></a>

## UE::Geometry::FVoxelBooleanMeshesOp::ComputeVoxelSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/CompositionOps/VoxelBooleanMeshesOp.h, строка 55 · prototype

```
UE_API float UE::Geometry::FVoxelBooleanMeshesOp::ComputeVoxelSize() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676202)

Комментарий исходника

```
compute the voxel size based on the voxel count and the input geometry
```

<a id="sym-676241"></a>

## UE::Geometry::FVoxelMergeMeshesOp::~FVoxelMergeMeshesOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/CompositionOps/VoxelMergeMeshesOp.h, строка 24 · prototype

```
UE::Geometry::FVoxelMergeMeshesOp::~FVoxelMergeMeshesOp()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676242"></a>

## UE::Geometry::FVoxelMergeMeshesOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/CompositionOps/VoxelMergeMeshesOp.h, строка 43 · prototype

```
UE_API void UE::Geometry::FVoxelMergeMeshesOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0677.md#sym-676204)

<a id="sym-676243"></a>

## UE::Geometry::FVoxelMergeMeshesOp::ComputeVoxelSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/CompositionOps/VoxelMergeMeshesOp.h, строка 48 · prototype

```
UE_API float UE::Geometry::FVoxelMergeMeshesOp::ComputeVoxelSize() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676208)

Комментарий исходника

```
compute the voxel size based on the voxel count and the input geometry
```

<a id="sym-676244"></a>

## UE::Geometry::FEmbedPolygonsOp::~FEmbedPolygonsOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/CuttingOps/EmbedPolygonsOp.h, строка 35 · prototype

```
UE::Geometry::FEmbedPolygonsOp::~FEmbedPolygonsOp()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676245"></a>

## UE::Geometry::FEmbedPolygonsOp::GetPolygon

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/CuttingOps/EmbedPolygonsOp.h, строка 45 · function

```
FPolygon2d UE::Geometry::FEmbedPolygonsOp::GetPolygon()
```

AST · строки 45–48

```
47 Возвращает EmbedPolygon
```

<a id="sym-676246"></a>

## UE::Geometry::FEmbedPolygonsOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/CuttingOps/EmbedPolygonsOp.h, строка 62 · prototype

```
UE_API void UE::Geometry::FEmbedPolygonsOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0677.md#sym-676214)

<a id="sym-676247"></a>

## UE::Geometry::FEmbedPolygonsOp::RecordEmbeddedEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/CuttingOps/EmbedPolygonsOp.h, строка 71 · prototype

```
UE_API void UE::Geometry::FEmbedPolygonsOp::RecordEmbeddedEdges(TArray<int> & PathVertIDs)
```

[Разбор связанной реализации](symbols-0677.md#sym-676217)

<a id="sym-676248"></a>

## UE::Geometry::FEmbedPolygonsOp::BooleanPath

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/CuttingOps/EmbedPolygonsOp.h, строка 73 · prototype

```
UE_API void UE::Geometry::FEmbedPolygonsOp::BooleanPath(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0677.md#sym-676212)

<a id="sym-676249"></a>

## UE::Geometry::FEmbedPolygonsOp::CleanPolygon

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/CuttingOps/EmbedPolygonsOp.h, строка 78 · prototype

```
UE_API TArray<FPolygon2d> UE::Geometry::FEmbedPolygonsOp::CleanPolygon(const FPolygon2d & Input)
```

[Разбор связанной реализации](symbols-0677.md#sym-676211)

Комментарий исходника

```
Fix issues like self-intersection on an input polygon
Note: We could change this to return an array of general polygons in the future, to handle the most general case,
but currently the embedding process does not support holes
```

<a id="sym-676250"></a>

## FModelingOperatorsEditorOnlyModule::StartupModule

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/ModelingOperatorsEditorOnlyModule.h, строка 13 · prototype

```
void FModelingOperatorsEditorOnlyModule::StartupModule()
```

[Разбор связанной реализации](symbols-0677.md#sym-676218)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-676251"></a>

## FModelingOperatorsEditorOnlyModule::ShutdownModule

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/ModelingOperatorsEditorOnlyModule.h, строка 14 · prototype

```
void FModelingOperatorsEditorOnlyModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0677.md#sym-676219)

<a id="sym-676252"></a>

## UE::Geometry::FCalculateTangentsOp::~FCalculateTangentsOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/ParameterizationOps/CalculateTangentsOp.h, строка 35 · prototype

```
UE::Geometry::FCalculateTangentsOp::~FCalculateTangentsOp()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676253"></a>

## UE::Geometry::FCalculateTangentsOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/ParameterizationOps/CalculateTangentsOp.h, строка 53 · prototype

```
UE_API void UE::Geometry::FCalculateTangentsOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0677.md#sym-676220)

<a id="sym-676254"></a>

## UE::Geometry::FCalculateTangentsOp::CalculateStandard

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/ParameterizationOps/CalculateTangentsOp.h, строка 55 · prototype

```
UE_API void UE::Geometry::FCalculateTangentsOp::CalculateStandard(FProgressCancel * Progress,TUniquePtr<FMeshTangentsd> & Tangents)
```

[Разбор связанной реализации](symbols-0677.md#sym-676221)

<a id="sym-676255"></a>

## UE::Geometry::FCalculateTangentsOp::CalculateMikkT

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/ParameterizationOps/CalculateTangentsOp.h, строка 56 · prototype

```
UE_API void UE::Geometry::FCalculateTangentsOp::CalculateMikkT(FProgressCancel * Progress,TUniquePtr<FMeshTangentsd> & Tangents)
```

[Разбор связанной реализации](symbols-0677.md#sym-676223)

<a id="sym-676256"></a>

## UE::Geometry::FCalculateTangentsOp::CopyFromSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/ParameterizationOps/CalculateTangentsOp.h, строка 57 · prototype

```
UE_API void UE::Geometry::FCalculateTangentsOp::CopyFromSource(FProgressCancel * Progress,TUniquePtr<FMeshTangentsd> & Tangents)
```

[Разбор связанной реализации](symbols-0677.md#sym-676222)

<a id="sym-676257"></a>

## UE::Geometry::FParameterizeMeshOp::~FParameterizeMeshOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/ParameterizationOps/ParameterizeMeshOp.h, строка 35 · prototype

```
UE::Geometry::FParameterizeMeshOp::~FParameterizeMeshOp()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676258"></a>

## UE::Geometry::FParameterizeMeshOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/ParameterizationOps/ParameterizeMeshOp.h, строка 78 · function

```
void UE::Geometry::FParameterizeMeshOp::SetTransform(const FTransformSRT3d & XForm)
```

Выполняет присваивание ResultTransform из XForm. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–81

```
80 Записывает в ResultTransform значение XForm
```

<a id="sym-676259"></a>

## UE::Geometry::FParameterizeMeshOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/ParameterizationOps/ParameterizeMeshOp.h, строка 87 · prototype

```
UE_API void UE::Geometry::FParameterizeMeshOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0677.md#sym-676230)

<a id="sym-676260"></a>

## UE::Geometry::FParameterizeMeshOp::FLinearMesh::FLinearMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/ParameterizationOps/ParameterizeMeshOp.h, строка 95 · prototype

```
UE::Geometry::FParameterizeMeshOp::FLinearMesh::FLinearMesh(const FDynamicMesh3 & Mesh,UE::Geometry::FPolygroupSet * InputGroups)
```

[Разбор связанной реализации](symbols-0677.md#sym-676224)

<a id="sym-676261"></a>

## UE::Geometry::FParameterizeMeshOp::ComputeUVs_UVAtlas

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/ParameterizationOps/ParameterizeMeshOp.h, строка 112 · prototype

```
UE_API bool UE::Geometry::FParameterizeMeshOp::ComputeUVs_UVAtlas(FDynamicMesh3 & InOutMesh,TFunction<bool (float)> & Interrupter)
```

[Разбор связанной реализации](symbols-0677.md#sym-676227)

<a id="sym-676262"></a>

## UE::Geometry::FParameterizeMeshOp::ComputeUVs_XAtlas

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/ParameterizationOps/ParameterizeMeshOp.h, строка 113 · prototype

```
UE_API bool UE::Geometry::FParameterizeMeshOp::ComputeUVs_XAtlas(FDynamicMesh3 & InOutMesh,TFunction<bool (float)> & Interrupter)
```

[Разбор связанной реализации](symbols-0677.md#sym-676228)

<a id="sym-676263"></a>

## UE::Geometry::FParameterizeMeshOp::ComputeUVs_PatchBuilder

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/ParameterizationOps/ParameterizeMeshOp.h, строка 114 · prototype

```
UE_API bool UE::Geometry::FParameterizeMeshOp::ComputeUVs_PatchBuilder(FDynamicMesh3 & InOutMesh,FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0677.md#sym-676229)

<a id="sym-676264"></a>

## UE::Geometry::FParameterizeMeshOp::CopyNewUVsToMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/ParameterizationOps/ParameterizeMeshOp.h, строка 116 · prototype

```
UE_API void UE::Geometry::FParameterizeMeshOp::CopyNewUVsToMesh(FDynamicMesh3 & Mesh,const FLinearMesh & LinearMesh,const FDynamicMesh3 & FlippedMesh,const TArray<FVector2D> & UVVertexBuffer,const TArray<int32> & UVIndexBuffer,const TArray<int32> & VertexRemapArray,bool bReverseOrientation)
```

[Разбор связанной реализации](symbols-0677.md#sym-676225)

<a id="sym-676265"></a>

## UE::Geometry::FParameterizeMeshOp::LayoutToUDIMByPolygroup

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/ParameterizationOps/ParameterizeMeshOp.h, строка 125 · prototype

```
UE_API void UE::Geometry::FParameterizeMeshOp::LayoutToUDIMByPolygroup(FDynamicMesh3 & InOutMesh,UE::Geometry::FPolygroupSet & InputGroups)
```

[Разбор связанной реализации](symbols-0677.md#sym-676226)

<a id="sym-676266"></a>

## UParameterizeMeshOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/ParameterizationOps/ParameterizeMeshOp.h, строка 144 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UParameterizeMeshOperatorFactory::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-676267"></a>

## UParameterizeMeshOperatorFactory::__anon4b038b7d0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/ParameterizationOps/ParameterizeMeshOp.h, строка 160 · function

```
UParameterizeMeshOperatorFactory::__anon4b038b7d0102()
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — []
160 Возвращает 0
```

<a id="sym-676268"></a>

## UParameterizeMeshOperatorFactory::__anon4b038b7d0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/Public/ParameterizationOps/ParameterizeMeshOp.h, строка 161 · function

```
UParameterizeMeshOperatorFactory::__anon4b038b7d0202()
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — []
161 Возвращает nullptr
```

<a id="sym-676269"></a>

## FSkeletalMeshModifiersModule::StartupModule

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletalMeshModifiersModule.cpp, строка 7 · function

```
void FSkeletalMeshModifiersModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-676270"></a>

## FSkeletalMeshModifiersModule::ShutdownModule

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletalMeshModifiersModule.cpp, строка 12 · function

```
void FSkeletalMeshModifiersModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-676271"></a>

## SkeletonClipboard::CopyToClipboard

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 16 · function

```
void SkeletonClipboard::CopyToClipboard(const USkeletonModifier & InModifier,const TArray<FName> & InBonesToCopy)
```

Передаёт управление CopyBonesToClipboard с аргументами InModifier, InBonesToCopy. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает CopyBonesToClipboard(InModifier, InBonesToCopy)
```

<a id="sym-676272"></a>

## SkeletonClipboard::CopyBonesToClipboard

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 21 · function

```
void SkeletonClipboard::CopyBonesToClipboard(const USkeletonModifier & InModifier,const TArray<FName> & InBonesToCopy)
```

AST с фрагментами · строки 21–104

```
23 Объявляет — const FReferenceSkeleton& RefSkeleton = InModifier.GetReferenceSkeleton();
26 Объявляет — TFunction<void(const int32, TArray<FName>&)> GetChildrenRecursive = [&](const int32 BoneIndex, TArray<FName>& InOutBoneAndChildren) { if (!ensureMsgf(BoneIndex != INDEX_NONE, TEXT("Unexpected cannot find bone index in skeleton, cannot copy bone"))) { return; } TArray<int32> DirectChildIndices; RefSkeleton.GetDirectChildBones(BoneIndex, DirectChildIndices); for (int32 ChildIndex : DirectChildIndices) { if (ChildIndex != INDEX_NONE) { InOutBoneAndChildren.AddUnique(RefSkeleton.GetBoneName(ChildIndex)); GetChildrenRecursive(ChildIndex, InOutBoneAndChildren); } } };
47 Объявляет — TArray<FName> BonesToCopyWithChildren;
48 Перебор — for (const FName& BoneToCopy : InBonesToCopy)
50   Вызывает BonesToCopyWithChildren.AddUnique(BoneToCopy)
52   Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(BoneToCopy);
53   Если (BoneIndex != INDEX_NONE)
55     Вызывает GetChildrenRecursive(BoneIndex, BonesToCopyWithChildren)
60 Вызывает BonesToCopyWithChildren.StableSort([&](const FName Bone0, const FName Bone1) { const int32 Index0 = RefSkeleton.FindBoneIndex(Bone0); const int32 Index1 = RefSkeleton.FindBoneIndex(Bone1); return Index0 < Index1; })
68 Объявляет — FHierarchyClipboardData ClipboardData;
69 Записывает в ClipboardData.Type значение EBoneClipboardDataType::Bones
70 Вызывает ClipboardData.Bones.Reserve(InBonesToCopy.Num())
72 Перебор — for (const FName& BoneName : BonesToCopyWithChildren)
74   Объявляет — const FName ParentName = InModifier.GetParentName(BoneName);
76   Объявляет — FBoneClipboardData BoneData;
78   Записывает в BoneData.BoneName значение BoneName
80   Записывает в BoneData.ParentBoneName значение ParentName
82   Объявляет — constexpr bool bGlobal = true;
83   Записывает в BoneData.Global значение InModifier.GetBoneTransform(BoneName, bGlobal)
85   Объявляет — constexpr bool bLocal = false;
86   Записывает в BoneData.Local значение InModifier.GetBoneTransform(BoneName, bLocal)
89   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS BoneData.ParentIndex_DEPRECATED = ParentName != NAME_None ? BonesToCopyWithChildren.IndexOfByKey(ParentName) : INDEX_NONE;
91   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
94   Вызывает ClipboardData.Bones.Add(MoveTemp(BoneData))
98 Объявляет — FString ClipboardText;
99 Объявляет — static const FHierarchyClipboardData DefaultData;
100 Вызывает FHierarchyClipboardData::StaticStruct()->ExportText(ClipboardText, &ClipboardData, &DefaultData, nullptr, PPF_None, nullptr)
103 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardText)
```

<a id="sym-676273"></a>

## SkeletonClipboard::CopyBonesToClipboard::__anon8e4340a10102

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 28 · function

```
SkeletonClipboard::CopyBonesToClipboard::__anon8e4340a10102(const int32 BoneIndex, TArray<FName>& InOutBoneAndChildren)
```

Лямбда AST · строки 28–45

```
27 Захват лямбды — [&]
29 Если (!ensureMsgf(BoneIndex != INDEX_NONE, TEXT("Unexpected cannot find bone index in skeleton, cannot copy bone")))
31   Завершает вызов без значения
34 Объявляет — TArray<int32> DirectChildIndices;
35 Вызывает RefSkeleton.GetDirectChildBones(BoneIndex, DirectChildIndices)
37 Перебор — for (int32 ChildIndex : DirectChildIndices)
39   Если (ChildIndex != INDEX_NONE)
41     Вызывает InOutBoneAndChildren.AddUnique(RefSkeleton.GetBoneName(ChildIndex))
42     Вызывает GetChildrenRecursive(ChildIndex, InOutBoneAndChildren)
```

<a id="sym-676274"></a>

## SkeletonClipboard::CopyBonesToClipboard::__anon8e4340a10202

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 61 · function

```
SkeletonClipboard::CopyBonesToClipboard::__anon8e4340a10202(const FName Bone0, const FName Bone1)
```

Лямбда AST · строки 61–65

```
60 Захват лямбды — [&]
62 Объявляет — const int32 Index0 = RefSkeleton.FindBoneIndex(Bone0);
63 Объявляет — const int32 Index1 = RefSkeleton.FindBoneIndex(Bone1);
64 Возвращает Index0 < Index1
```

<a id="sym-676275"></a>

## SkeletonClipboard::FHierarchyImportErrorContext::FHierarchyImportErrorContext

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 112 · function

```
SkeletonClipboard::FHierarchyImportErrorContext::FHierarchyImportErrorContext(const bool bInNotify)
```

AST · строки 112–116

```
113 Инициализирует — : FOutputDevice() , NumErrors(0) , bNotify(bInNotify)
116 Пустое тело функции.
```

<a id="sym-676276"></a>

## SkeletonClipboard::FHierarchyImportErrorContext::Serialize

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 118 · function

```
void SkeletonClipboard::FHierarchyImportErrorContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

AST · строки 118–125

```
120 Если (bNotify)
122   Вызывает UE_LOGF(LogTemp, Error, "Error Importing Bones: %ls", V)
124 Операция — NumErrors++
```

<a id="sym-676277"></a>

## SkeletonClipboard::PasteFromClipboard

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 131 · function

```
TArray<FName> SkeletonClipboard::PasteFromClipboard(USkeletonModifier & InOutModifier,const FName & InDefaultParent)
```

AST · строки 131–137

```
135 Объявляет — constexpr bool bUsingGlobalTransforms = true;
136 Возвращает PasteBonesFromClipboard(InOutModifier, InDefaultParent, bUsingGlobalTransforms)
```

<a id="sym-676278"></a>

## SkeletonClipboard::PasteBonesFromClipboard

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 139 · function

```
TArray<FName> SkeletonClipboard::PasteBonesFromClipboard(USkeletonModifier & InOutModifier,const FName & InDefaultParent,const bool bUsingGlobalTransforms)
```

AST · строки 139–233

```
142 Объявляет — FString ClipboardText;
143 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
145 Объявляет — FHierarchyClipboardData ClipboardData;
146 Объявляет — FHierarchyImportErrorContext ErrorPipe(true);
148 Объявляет — UScriptStruct* DataStruct = FHierarchyClipboardData::StaticStruct();
149 Вызывает DataStruct->ImportText(*ClipboardText, &ClipboardData, nullptr, PPF_None, &ErrorPipe, DataStruct->GetName(), true)
151 Если (ErrorPipe.NumErrors > 0 || ClipboardData.Bones.IsEmpty())
153   Возвращает {}
156 Объявляет — TArray<FName> NewBoneNames;
157 Вызывает NewBoneNames.Reserve(ClipboardData.Bones.Num())
159 Объявляет — TArray<FName> NewParentBoneNames;
160 Вызывает NewParentBoneNames.Reserve(ClipboardData.Bones.Num())
162 Объявляет — TArray<FTransform> LocalTransforms;
163 Вызывает LocalTransforms.Reserve(ClipboardData.Bones.Num())
167 Перебор — for (const FBoneClipboardData& BoneData : ClipboardData.Bones)
169   Объявляет — const bool bIsChildFromClipboard = ClipboardData.Bones.ContainsByPredicate( [&BoneData](const FBoneClipboardData& ClipboardData) { return ClipboardData.BoneName == BoneData.ParentBoneName; });
175   Если (bIsChildFromClipboard)
177     Вызывает NewBoneNames.Add(BoneData.BoneName)
178     Вызывает NewParentBoneNames.Add(BoneData.ParentBoneName)
181     Вызывает LocalTransforms.Add(BoneData.Local)
183   Иначе
185     Вызывает NewBoneNames.Add(BoneData.BoneName)
186     Вызывает NewParentBoneNames.Add(InDefaultParent)
188     Если (bUsingGlobalTransforms)
190       Объявляет — constexpr bool bGlobal = true;
191       Объявляет — const FTransform& ParentTransformGlobal = InOutModifier.GetBoneTransform(InDefaultParent, bGlobal);
192       Вызывает LocalTransforms.Add(BoneData.Global.GetRelativeTransform(ParentTransformGlobal))
194     Иначе
196       Вызывает LocalTransforms.Add(BoneData.Local)
204 Вызывает check(NewBoneNames.Num() == NewParentBoneNames.Num())
206 Объявляет — TArray<FName> ExistingBoneNames = InOutModifier.GetAllBoneNames();
208 Перебор — for (FName& BoneName : NewBoneNames)
210   Если (ExistingBoneNames.Contains(BoneName))
212     Объявляет — const FName NewBoneName = InOutModifier.GetUniqueName(BoneName, ExistingBoneNames);
213     Перебор — for (FName& ParentBoneName : NewParentBoneNames)
215       Объявляет — const bool bUsesDefaultParent = ParentBoneName == InDefaultParent;
216       Если (ParentBoneName == BoneName && !bUsesDefaultParent)
219         Записывает в ParentBoneName значение NewBoneName
223     Записывает в BoneName значение NewBoneName
224     Вызывает ExistingBoneNames.Add(BoneName)
230 Вызывает InOutModifier.AddBones(NewBoneNames, NewParentBoneNames, LocalTransforms)
232 Возвращает NewBoneNames
```

<a id="sym-676279"></a>

## SkeletonClipboard::PasteBonesFromClipboard::__anon8e4340a10302

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 171 · function

```
SkeletonClipboard::PasteBonesFromClipboard::__anon8e4340a10302(const FBoneClipboardData& ClipboardData)
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — [&BoneData]
172 Возвращает ClipboardData.BoneName == BoneData.ParentBoneName
```

<a id="sym-676280"></a>

## SkeletonClipboard::ClipboardDuplicateBones

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 235 · function

```
TArray<FName> SkeletonClipboard::ClipboardDuplicateBones(USkeletonModifier & InOutModifier,const TArray<FName> & InBonesToDuplicate)
```

AST · строки 235–289

```
237 Если (InBonesToDuplicate.IsEmpty())
239   Возвращает {}
242 Вызывает SkeletonClipboard::CopyBonesToClipboard(InOutModifier, InBonesToDuplicate)
244 Если (!SkeletonClipboard::IsBoneClipboardValid())
246   Возвращает {}
249 Объявляет — const FReferenceSkeleton& RefSkeleton = InOutModifier.GetReferenceSkeleton();
252 Объявляет — const int32 CommonParentIndex = [&RefSkeleton, &InBonesToDuplicate]() -> int32 { const auto GetParentIndies = [&RefSkeleton](const FName& BoneName) { TArray<int32> ParentIndices; int32 BoneIndex = RefSkeleton.FindBoneIndex(BoneName); while (BoneIndex != INDEX_NONE) { BoneIndex = RefSkeleton.GetParentIndex(BoneIndex); ParentIndices.Add(BoneIndex); } return ParentIndices; }; TArray<int32> CommonParentIndices = GetParentIndies(InBonesToDuplicate[0]); for (const FName& BoneName : InBonesToDuplicate) { if (BoneName != InBonesToDuplicate[0]) { const TArray<int32> ParentIndices = GetParentIndies(BoneName); CommonParentIndices.RemoveAll([ParentIndices](const int32 CommonParentIndex) { return !ParentIndices.Contains(CommonParentIndex); }); } } return CommonParentIndices.IsEmpty() ? INDEX_NONE : CommonParentIndices[0]; }();
283 Объявляет — const FName CommonParentName = CommonParentIndex == INDEX_NONE ? NAME_None : RefSkeleton.GetBoneName(CommonParentIndex);
287 Объявляет — constexpr bool bUsingGlobalTransforms = true;
288 Возвращает SkeletonClipboard::PasteBonesFromClipboard(InOutModifier, CommonParentName, bUsingGlobalTransforms)
```

<a id="sym-676281"></a>

## SkeletonClipboard::ClipboardDuplicateBones::__anon8e4340a10402

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 253 · function

```
int32 SkeletonClipboard::ClipboardDuplicateBones::__anon8e4340a10402()
```

Лямбда AST · строки 253–281

```
252 Захват лямбды — [&RefSkeleton, &InBonesToDuplicate]
254 Объявляет — const auto GetParentIndies = [&RefSkeleton](const FName& BoneName) { TArray<int32> ParentIndices; int32 BoneIndex = RefSkeleton.FindBoneIndex(BoneName); while (BoneIndex != INDEX_NONE) { BoneIndex = RefSkeleton.GetParentIndex(BoneIndex); ParentIndices.Add(BoneIndex); } return ParentIndices; };
267 Объявляет — TArray<int32> CommonParentIndices = GetParentIndies(InBonesToDuplicate[0]);
268 Перебор — for (const FName& BoneName : InBonesToDuplicate)
270   Если (BoneName != InBonesToDuplicate[0])
272     Объявляет — const TArray<int32> ParentIndices = GetParentIndies(BoneName);
273     Вызывает CommonParentIndices.RemoveAll([ParentIndices](const int32 CommonParentIndex) { return !ParentIndices.Contains(CommonParentIndex); })
280 Возвращает CommonParentIndices.IsEmpty() ? INDEX_NONE : CommonParentIndices[0]
```

<a id="sym-676282"></a>

## SkeletonClipboard::ClipboardDuplicateBones::__anon8e4340a10402::__anon8e4340a10502

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 255 · function

```
SkeletonClipboard::ClipboardDuplicateBones::__anon8e4340a10402::__anon8e4340a10502(const FName& BoneName)
```

Лямбда AST · строки 255–265

```
254 Захват лямбды — [&RefSkeleton]
256 Объявляет — TArray<int32> ParentIndices;
257 Объявляет — int32 BoneIndex = RefSkeleton.FindBoneIndex(BoneName);
258 Цикл с условием — while (BoneIndex != INDEX_NONE)
260   Записывает в BoneIndex значение RefSkeleton.GetParentIndex(BoneIndex)
261   Вызывает ParentIndices.Add(BoneIndex)
264 Возвращает ParentIndices
```

<a id="sym-676283"></a>

## SkeletonClipboard::ClipboardDuplicateBones::__anon8e4340a10402::__anon8e4340a10602

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 274 · function

```
SkeletonClipboard::ClipboardDuplicateBones::__anon8e4340a10402::__anon8e4340a10602(const int32 CommonParentIndex)
```

Лямбда AST · строки 274–276

```
273 Захват лямбды — [ParentIndices]
275 Возвращает !ParentIndices.Contains(CommonParentIndex)
```

<a id="sym-676284"></a>

## SkeletonClipboard::CopyBoneTransformsToClipboard

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 291 · function

```
void SkeletonClipboard::CopyBoneTransformsToClipboard(const USkeletonModifier & InModifier,TArray<FName> InBonesToCopy)
```

AST · строки 291–335

```
293 Объявляет — const FReferenceSkeleton& RefSkeleton = InModifier.GetReferenceSkeleton();
296 Вызывает InBonesToCopy.StableSort([&](const FName Bone0, const FName Bone1) { const int32 Index0 = RefSkeleton.FindBoneIndex(Bone0); const int32 Index1 = RefSkeleton.FindBoneIndex(Bone1); return Index0 < Index1; })
304 Объявляет — FHierarchyClipboardData ClipboardData;
305 Записывает в ClipboardData.Type значение EBoneClipboardDataType::BoneTransforms
306 Вызывает ClipboardData.Bones.Reserve(InBonesToCopy.Num())
308 Перебор — for (const FName& BoneName : InBonesToCopy)
310   Объявляет — const FName ParentName = InModifier.GetParentName(BoneName);
312   Объявляет — FBoneClipboardData BoneData;
314   Записывает в BoneData.BoneName значение BoneName
316   Записывает в BoneData.ParentBoneName значение ParentName
318   Объявляет — constexpr bool bGlobal = true;
319   Записывает в BoneData.Global значение InModifier.GetBoneTransform(BoneName, bGlobal)
321   Объявляет — constexpr bool bLocal = false;
322   Записывает в BoneData.Local значение InModifier.GetBoneTransform(BoneName, bLocal)
325   Вызывает ClipboardData.Bones.Add(BoneData)
329 Объявляет — FString ClipboardText;
330 Объявляет — static const FHierarchyClipboardData DefaultData;
331 Вызывает FHierarchyClipboardData::StaticStruct()->ExportText(ClipboardText, &ClipboardData, &DefaultData, nullptr, PPF_None, nullptr)
334 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardText)
```

<a id="sym-676285"></a>

## SkeletonClipboard::CopyBoneTransformsToClipboard::__anon8e4340a10702

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 297 · function

```
SkeletonClipboard::CopyBoneTransformsToClipboard::__anon8e4340a10702(const FName Bone0, const FName Bone1)
```

Лямбда AST · строки 297–301

```
296 Захват лямбды — [&]
298 Объявляет — const int32 Index0 = RefSkeleton.FindBoneIndex(Bone0);
299 Объявляет — const int32 Index1 = RefSkeleton.FindBoneIndex(Bone1);
300 Возвращает Index0 < Index1
```

<a id="sym-676286"></a>

## SkeletonClipboard::PasteBoneTransformsFromClipboard

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 337 · function

```
TArray<FName> SkeletonClipboard::PasteBoneTransformsFromClipboard(USkeletonModifier & InOutModifier,TArray<FName> InCandidateBoneNames,const EPasteBoneTransformsFromClipboardFlags Flags)
```

AST · строки 337–437

```
343 Объявляет — FString ClipboardText;
344 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
346 Объявляет — FHierarchyClipboardData ClipboardData;
347 Объявляет — FHierarchyImportErrorContext ErrorPipe(true);
349 Объявляет — UScriptStruct* DataStruct = FHierarchyClipboardData::StaticStruct();
350 Вызывает DataStruct->ImportText(*ClipboardText, &ClipboardData, nullptr, PPF_None, &ErrorPipe, DataStruct->GetName(), true)
352 Если (ErrorPipe.NumErrors > 0 || ClipboardData.Bones.IsEmpty())
354   Возвращает {}
357 Объявляет — TArray<FName> TargetBoneNames;
358 Вызывает TargetBoneNames.Reserve(ClipboardData.Bones.Num())
360 Объявляет — TArray<FTransform> LocalTransforms;
361 Вызывает LocalTransforms.Reserve(ClipboardData.Bones.Num())
363 Объявляет — const bool bTargetMatchesSource = Algo::AllOf(ClipboardData.Bones, [&InCandidateBoneNames](const FBoneClipboardData& BoneData) { return InCandidateBoneNames.Contains(BoneData.BoneName); });
369 Объявляет — const auto GetTargetTransformLambda( [&InOutModifier, Flags](const FBoneClipboardData& BoneData, const FName& TargetBoneName) { const FName ParentBoneName = InOutModifier.GetParentName(TargetBoneName); if (ParentBoneName == NAME_None) { return BoneData.Global; } else if (EnumHasAnyFlags(Flags, EPasteBoneTransformsFromClipboardFlags::UsingGlobalTransforms)) { constexpr bool bGlobal = true; const FTransform& ParentTransformGlobal = InOutModifier.GetBoneTransform(ParentBoneName, bGlobal); return BoneData.Global.GetRelativeTransform(ParentTransformGlobal); } else { return BoneData.Local; } });
390 Если (bTargetMatchesSource)
393   Перебор — for (const FBoneClipboardData& BoneData : ClipboardData.Bones)
395     Объявляет — const FName* TargetBoneNamePtr = InCandidateBoneNames.FindByKey(BoneData.BoneName);
396     Вызывает check(TargetBoneNamePtr)
398     Вызывает TargetBoneNames.Add(*TargetBoneNamePtr)
399     Вызывает LocalTransforms.Add(GetTargetTransformLambda(BoneData, *TargetBoneNamePtr))
402 Иначе
405   Объявляет — const FReferenceSkeleton& RefSkeleton = InOutModifier.GetReferenceSkeleton();
407   Цикл — for (int32 BoneIndex = 0; BoneIndex < ClipboardData.Bones.Num(); BoneIndex++)
409     Если (InCandidateBoneNames.IsValidIndex(BoneIndex))
411       Объявляет — const FBoneClipboardData& BoneData = ClipboardData.Bones[BoneIndex];
412       Объявляет — const FName& TargetBoneName = InCandidateBoneNames[BoneIndex];
414       Вызывает TargetBoneNames.Add(TargetBoneName)
415       Вызывает LocalTransforms.Add(GetTargetTransformLambda(BoneData, TargetBoneName))
417     Иначе
419       Выходит из ближайшего цикла или switch — break;
424   Вызывает TargetBoneNames.StableSort([&](const FName Bone0, const FName Bone1) { const int32 Index0 = RefSkeleton.FindBoneIndex(Bone0); const int32 Index1 = RefSkeleton.FindBoneIndex(Bone1); return Index0 < Index1; })
433 Объявляет — const bool bMoveChildren = EnumHasAnyFlags(Flags, EPasteBoneTransformsFromClipboardFlags::UpdateChildren);
434 Вызывает InOutModifier.SetBonesTransforms(TargetBoneNames, LocalTransforms, bMoveChildren)
436 Возвращает TargetBoneNames
```

<a id="sym-676287"></a>

## SkeletonClipboard::PasteBoneTransformsFromClipboard::__anon8e4340a10802

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 365 · function

```
SkeletonClipboard::PasteBoneTransformsFromClipboard::__anon8e4340a10802(const FBoneClipboardData& BoneData)
```

Лямбда AST · строки 365–367

```
364 Захват лямбды — [&InCandidateBoneNames]
366 Возвращает InCandidateBoneNames.Contains(BoneData.BoneName)
```

<a id="sym-676288"></a>

## SkeletonClipboard::PasteBoneTransformsFromClipboard::__anon8e4340a10902

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 371 · function

```
SkeletonClipboard::PasteBoneTransformsFromClipboard::__anon8e4340a10902(const FBoneClipboardData& BoneData, const FName& TargetBoneName)
```

Лямбда AST · строки 371–388

```
370 Захват лямбды — [&InOutModifier, Flags]
372 Объявляет — const FName ParentBoneName = InOutModifier.GetParentName(TargetBoneName);
374 Если (ParentBoneName == NAME_None)
376   Возвращает BoneData.Global
378 Иначе
378   Если (EnumHasAnyFlags(Flags, EPasteBoneTransformsFromClipboardFlags::UsingGlobalTransforms))
380     Объявляет — constexpr bool bGlobal = true;
381     Объявляет — const FTransform& ParentTransformGlobal = InOutModifier.GetBoneTransform(ParentBoneName, bGlobal);
382     Возвращает BoneData.Global.GetRelativeTransform(ParentTransformGlobal)
384   Иначе
386     Возвращает BoneData.Local
```

<a id="sym-676289"></a>

## SkeletonClipboard::PasteBoneTransformsFromClipboard::__anon8e4340a10a02

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 425 · function

```
SkeletonClipboard::PasteBoneTransformsFromClipboard::__anon8e4340a10a02(const FName Bone0, const FName Bone1)
```

Лямбда AST · строки 425–429

```
424 Захват лямбды — [&]
426 Объявляет — const int32 Index0 = RefSkeleton.FindBoneIndex(Bone0);
427 Объявляет — const int32 Index1 = RefSkeleton.FindBoneIndex(Bone1);
428 Возвращает Index0 < Index1
```

<a id="sym-676290"></a>

## SkeletonClipboard::IsClipboardValid

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 439 · function

```
bool SkeletonClipboard::IsClipboardValid()
```

Возвращает результат IsBoneClipboardValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–443

```
442 Возвращает IsBoneClipboardValid()
```

<a id="sym-676291"></a>

## SkeletonClipboard::IsBoneClipboardValid

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 445 · function

```
bool SkeletonClipboard::IsBoneClipboardValid()
```

AST · строки 445–461

```
448 Объявляет — FString ClipboardText;
449 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
451 Объявляет — FHierarchyClipboardData ClipboardData;
452 Объявляет — FHierarchyImportErrorContext ErrorPipe(false);
454 Объявляет — UScriptStruct* DataStruct = FHierarchyClipboardData::StaticStruct();
455 Вызывает DataStruct->ImportText(*ClipboardText, &ClipboardData, nullptr, PPF_None, &ErrorPipe, DataStruct->GetName(), true)
457 Возвращает ErrorPipe.NumErrors == 0 && ClipboardData.Type == EBoneClipboardDataType::Bones && !ClipboardData.Bones.IsEmpty()
```

<a id="sym-676292"></a>

## SkeletonClipboard::IsBoneTransformClipboardValid

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonClipboard.cpp, строка 463 · function

```
bool SkeletonClipboard::IsBoneTransformClipboardValid()
```

AST · строки 463–479

```
466 Объявляет — FString ClipboardText;
467 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
469 Объявляет — FHierarchyClipboardData ClipboardData;
470 Объявляет — FHierarchyImportErrorContext ErrorPipe(false);
472 Объявляет — UScriptStruct* DataStruct = FHierarchyClipboardData::StaticStruct();
473 Вызывает DataStruct->ImportText(*ClipboardText, &ClipboardData, nullptr, PPF_None, &ErrorPipe, DataStruct->GetName(), true)
475 Возвращает ErrorPipe.NumErrors == 0 && ClipboardData.Type == EBoneClipboardDataType::BoneTransforms && !ClipboardData.Bones.IsEmpty()
```

<a id="sym-676293"></a>

## USkeletonModifierLocals::FReferenceSkeletonCompatibilityChecker::FReferenceSkeletonCompatibilityChecker

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 49 · function

```
USkeletonModifierLocals::FReferenceSkeletonCompatibilityChecker::FReferenceSkeletonCompatibilityChecker(const FReferenceSkeleton & InRefSkeleton)
```

AST · строки 49–51

```
50 Инициализирует — : ReferenceSkeleton(InRefSkeleton)
51 Пустое тело функции.
```

<a id="sym-676294"></a>

## USkeletonModifierLocals::FReferenceSkeletonCompatibilityChecker::DoesParentChainMatch

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 53 · function

```
bool USkeletonModifierLocals::FReferenceSkeletonCompatibilityChecker::DoesParentChainMatch(const int32 InStartBoneIndex,const FReferenceSkeleton & InRefSkeleton) const
```

AST · строки 53–93

```
56 Если ( InStartBoneIndex == 0 )
59   Возвращает (ReferenceSkeleton.GetBoneName(0) == InRefSkeleton.GetBoneName(0))
62 Объявляет — int32 SkeletonBoneIndex = InStartBoneIndex;
64 Объявляет — int32 OtherBoneIndex = InRefSkeleton.FindBoneIndex( ReferenceSkeleton.GetBoneName(SkeletonBoneIndex) );
65 Если ( OtherBoneIndex == INDEX_NONE )
67   Возвращает false
70 Тело цикла — do
73   Объявляет — int32 ParentSkeletonBoneIndex = ReferenceSkeleton.GetParentIndex(SkeletonBoneIndex);
74   Объявляет — int32 ParentOtherBoneIndex = InRefSkeleton.GetParentIndex(OtherBoneIndex);
77   Если ( (ParentSkeletonBoneIndex == INDEX_NONE) || (ParentOtherBoneIndex == INDEX_NONE) )
79     Возвращает (ParentSkeletonBoneIndex == ParentOtherBoneIndex)
83   Если ( ReferenceSkeleton.GetBoneName(ParentSkeletonBoneIndex) != InRefSkeleton.GetBoneName(ParentOtherBoneIndex) )
85     Вызывает UE_LOGF(LogAnimation, Warning, "%ls : Hierarchy does not match %ls - %ls.", *ReferenceSkeleton.GetBoneName(SkeletonBoneIndex).ToString(), *ReferenceSkeleton.GetBoneName(ParentSkeletonBoneIndex).ToString(), *InRefSkeleton.GetBoneName(ParentOtherBoneIndex).ToString())
86     Возвращает false
90   Записывает в SkeletonBoneIndex значение ParentSkeletonBoneIndex
91   Записывает в OtherBoneIndex значение ParentOtherBoneIndex
70 Условие продолжения — ( true )
```

<a id="sym-676295"></a>

## USkeletonModifierLocals::FReferenceSkeletonCompatibilityChecker::IsCompatibleReferenceSkeleton

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 95 · function

```
bool USkeletonModifierLocals::FReferenceSkeletonCompatibilityChecker::IsCompatibleReferenceSkeleton(const FReferenceSkeleton & InRefSkeleton,bool bDoParentChainCheck=true) const
```

AST · строки 95–167

```
98 Объявляет — int32 NumOfBoneMatches = 0;
100 Объявляет — const int32 OtherNumBones = InRefSkeleton.GetRawBoneNum();
103 Цикл — for (int32 OtherBoneIndex=0; OtherBoneIndex<OtherNumBones; OtherBoneIndex++)
105   Объявляет — const FName OtherBoneName = InRefSkeleton.GetBoneName(OtherBoneIndex);
107   Объявляет — int32 SkeletonBoneIndex = ReferenceSkeleton.FindBoneIndex( OtherBoneName );
110   Если ( SkeletonBoneIndex != INDEX_NONE )
112     Операция — ++NumOfBoneMatches
115     Если (bDoParentChainCheck && !DoesParentChainMatch(SkeletonBoneIndex, InRefSkeleton))
117       Вызывает UE_LOGF(LogAnimation, Warning, "%ls : Hierarchy does not match.", *OtherBoneName.ToString())
118       Возвращает false
121   Иначе
123     Объявляет — int32 CurrentBoneId = OtherBoneIndex;
125     Цикл с условием — while (SkeletonBoneIndex == INDEX_NONE && CurrentBoneId != INDEX_NONE)
128       Объявляет — const int32 ParentOtherBoneIndex = InRefSkeleton.GetParentIndex(CurrentBoneId);
129       Если ( ParentOtherBoneIndex != INDEX_NONE )
132         Объявляет — FName ParentBoneName = InRefSkeleton.GetBoneName(ParentOtherBoneIndex);
133         Записывает в SkeletonBoneIndex значение ReferenceSkeleton.FindBoneIndex(ParentBoneName)
137       Если ( ParentOtherBoneIndex == 0 )
139         Выходит из ближайшего цикла или switch — break;
141       Иначе
143         Записывает в CurrentBoneId значение ParentOtherBoneIndex
148     Если ( SkeletonBoneIndex == INDEX_NONE )
150       Вызывает UE_LOGF(LogAnimation, Warning, "%ls : Missing joint on skeleton. Make sure to assign to the skeleton.", *OtherBoneName.ToString())
151       Возвращает false
155     Если (bDoParentChainCheck && !DoesParentChainMatch(SkeletonBoneIndex, InRefSkeleton))
157       Вызывает UE_LOGF(LogAnimation, Warning, "%ls : Hierarchy does not match.", *OtherBoneName.ToString())
158       Возвращает false
166 Возвращает (NumOfBoneMatches > 0)
```

<a id="sym-676296"></a>

## USkeletonModifierLocals::FSkeletonOnlyBones::FSkeletonOnlyBones

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 180 · function

```
USkeletonModifierLocals::FSkeletonOnlyBones::FSkeletonOnlyBones(const USkeleton * InSkeleton)
```

AST · строки 180–196

```
181 Инициализирует — : Skeleton(InSkeleton)
183 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
185 Вызывает SkeletonOnlyBones.Reserve(RefSkeleton.GetRawBoneNum())
186 Перебор — for (const FMeshBoneInfo& BoneInfo: RefSkeleton.GetRawRefBoneInfo())
188   Вызывает SkeletonOnlyBones.Add(BoneInfo.Name)
191 Перебор — for (const FVirtualBone& VB : InSkeleton->GetVirtualBones())
193   Вызывает SkeletonOnlyBones.Remove(VB.SourceBoneName)
194   Вызывает SkeletonOnlyBones.Remove(VB.TargetBoneName)
```

<a id="sym-676297"></a>

## USkeletonModifierLocals::FSkeletonOnlyBones::Remove

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 198 · function

```
void USkeletonModifierLocals::FSkeletonOnlyBones::Remove(const FReferenceSkeleton & InRefSkeleton)
```

AST · строки 198–218

```
200 Перебор — for (const FMeshBoneInfo& BoneInfo: InRefSkeleton.GetRawRefBoneInfo())
202   Вызывает SkeletonOnlyBones.Remove(BoneInfo.Name)
205 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
206 Цикл — for (int32 BoneIndex = RefSkeleton.GetRawBoneNum() - 1; BoneIndex >= 0; --BoneIndex)
208   Объявляет — const FName BoneName = RefSkeleton.GetBoneName(BoneIndex);
209   Если (!SkeletonOnlyBones.Contains(BoneName))
211     Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
212     Если (ParentIndex != INDEX_NONE)
214       Вызывает SkeletonOnlyBones.Remove(RefSkeleton.GetBoneName(ParentIndex))
```

<a id="sym-676298"></a>

## USkeletonModifierLocals::FSkeletonOnlyBones::NumBones

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 220 · function

```
int32 USkeletonModifierLocals::FSkeletonOnlyBones::NumBones() const
```

Возвращает результат SkeletonOnlyBones.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает SkeletonOnlyBones.Num()
```

<a id="sym-676299"></a>

## FMirrorOptions::MirrorTransform

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 231 · function

```
FTransform FMirrorOptions::MirrorTransform(const FTransform & InTransform) const
```

AST · строки 231–263

```
233 Объявляет — FTransform Transform = InTransform;
234 Вызывает Transform.SetLocation(MirrorVector(Transform.GetLocation()))
236 Если (bMirrorRotation)
238   Объявляет — FRotator Rotator(ForceInitToZero);
239   Выбор ветви — switch (MirrorAxis)
241     Ветка EAxis::X
243       Записывает в Rotator.Roll значение 180
244       Выходит из ближайшего цикла или switch — break;
246     Ветка EAxis::Y
248       Записывает в Rotator.Pitch значение 180
249       Выходит из ближайшего цикла или switch — break;
251     Ветка EAxis::Z
253       Записывает в Rotator.Yaw значение 180
254       Выходит из ближайшего цикла или switch — break;
256     Ветка default
257       Выходит из ближайшего цикла или switch — break;
259   Вызывает Transform.SetRotation(FQuat::MakeFromRotator(Rotator) * Transform.GetRotation())
262 Возвращает Transform
```

<a id="sym-676300"></a>

## FMirrorOptions::MirrorVector

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 265 · function

```
FVector FMirrorOptions::MirrorVector(const FVector & InVector) const
```

AST · строки 265–269

```
267 Объявляет — FVector Axis(ForceInitToZero);
267 Вызывает Axis.SetComponentForAxis(MirrorAxis, 1.f)
268 Возвращает InVector.MirrorByVector(Axis)
```

<a id="sym-676301"></a>

## FOrientOptions::OrientTransform

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 271 · function

```
FTransform FOrientOptions::OrientTransform(const FVector & InPrimaryTarget,const FTransform & InTransform) const
```

AST · строки 271–343

```
273 Если (Primary == EOrientAxis::None || InPrimaryTarget.IsNearlyZero())
275   Возвращает InTransform
278 Объявляет — auto GetOrientVector = [](const EOrientAxis& InOrientAxis) { switch(InOrientAxis) { case EOrientAxis::None: return FVector::ZeroVector; case EOrientAxis::PositiveX: return FVector::XAxisVector; case EOrientAxis::PositiveY: return FVector::YAxisVector; case EOrientAxis::PositiveZ: return FVector::ZAxisVector; case EOrientAxis::NegativeX: return -FVector::XAxisVector; case EOrientAxis::NegativeY: return -FVector::YAxisVector; case EOrientAxis::NegativeZ: return -FVector::ZAxisVector; default: break; } return FVector::ZeroVector; };
294 Объявляет — FTransform Transform = InTransform;
296 Объявляет — const FVector PrimaryOrientVector = GetOrientVector(Primary);
297 Объявляет — const FVector PrimaryAxis = Transform.TransformVectorNoScale(PrimaryOrientVector).GetSafeNormal();
298 Объявляет — const FVector PrimaryTarget = InPrimaryTarget.GetSafeNormal();
302 Объявляет — const FQuat Rotation = FQuat::FindBetweenNormals(PrimaryAxis, PrimaryTarget);
303 Объявляет — const FQuat NewRotation = (Rotation * Transform.GetRotation()).GetNormalized();
304 Вызывает Transform.SetRotation(NewRotation)
308 Если (Secondary == Primary || Secondary == EOrientAxis::None || SecondaryTarget.IsNearlyZero())
310   Возвращает Transform
313 Объявляет — FVector SecondTarget = SecondaryTarget.GetSafeNormal();
314 Если (FMath::IsNearlyEqual(FMath::Abs(FVector::DotProduct(PrimaryTarget, SecondTarget)), 1.0f))
317   Возвращает Transform
323 Записывает в SecondTarget значение SecondTarget - FVector::DotProduct(SecondTarget, PrimaryTarget) * PrimaryTarget
325 Если (!SecondTarget.IsNearlyZero())
327   Записывает в SecondTarget значение SecondTarget.GetSafeNormal()
329   Объявляет — const FVector SecondaryOrientVector = GetOrientVector(Secondary);
330   Объявляет — const FVector SecondaryAxis = Transform.TransformVectorNoScale(SecondaryOrientVector).GetSafeNormal();
333   Объявляет — const double DotProduct = FVector::DotProduct(SecondaryAxis, SecondTarget);
334   Объявляет — const bool bAreOpposites = (DotProduct + 1.0) < KINDA_SMALL_NUMBER;
336   Объявляет — const FQuat Rotation = bAreOpposites ? FQuat(PrimaryTarget, PI) : FQuat::FindBetweenNormals(SecondaryAxis, SecondTarget);
337   Объявляет — const FQuat NewRotation = (Rotation * Transform.GetRotation()).GetNormalized();
338   Вызывает Transform.SetRotation(NewRotation)
342 Возвращает Transform
```

<a id="sym-676302"></a>

## FOrientOptions::OrientTransform::__anon363127200102

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 279 · function

```
FOrientOptions::OrientTransform::__anon363127200102(const EOrientAxis& InOrientAxis)
```

Лямбда AST · строки 279–292

```
278 Захват лямбды — []
280 Выбор ветви — switch(InOrientAxis)
282   Ветка EOrientAxis::None
282     Возвращает FVector::ZeroVector
283   Ветка EOrientAxis::PositiveX
283     Возвращает FVector::XAxisVector
284   Ветка EOrientAxis::PositiveY
284     Возвращает FVector::YAxisVector
285   Ветка EOrientAxis::PositiveZ
285     Возвращает FVector::ZAxisVector
286   Ветка EOrientAxis::NegativeX
286     Возвращает -FVector::XAxisVector
287   Ветка EOrientAxis::NegativeY
287     Возвращает -FVector::YAxisVector
288   Ветка EOrientAxis::NegativeZ
288     Возвращает -FVector::ZAxisVector
289   Ветка default
289     Выходит из ближайшего цикла или switch — break;
291 Возвращает FVector::ZeroVector
```

<a id="sym-676303"></a>

## USkeletonModifier::ExternalUpdate

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 345 · function

```
void USkeletonModifier::ExternalUpdate(const FReferenceSkeleton & InRefSkeleton,const TArray<int32> & InIndexTracker)
```

AST · строки 345–355

```
347 Если (!ReferenceSkeleton)
349   Завершает вызов без значения
352 Записывает в *ReferenceSkeleton значение InRefSkeleton
353 Вызывает TransformComposer.Reset(new FTransformComposer(*ReferenceSkeleton))
354 Записывает в BoneIndexTracker значение InIndexTracker
```

<a id="sym-676304"></a>

## USkeletonModifier::ExternalUpdate

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 357 · function

```
void USkeletonModifier::ExternalUpdate(const FReferenceSkeleton & InRefSkeleton)
```

AST · строки 357–374

```
359 Если (!ReferenceSkeleton)
361   Завершает вызов без значения
364 Записывает в *ReferenceSkeleton значение InRefSkeleton
366 Вызывает TransformComposer.Reset(new FTransformComposer(*ReferenceSkeleton))
368 Объявляет — int32 NumBones = InRefSkeleton.GetRawBoneNum();
369 Вызывает BoneIndexTracker.Reset(NumBones)
370 Цикл — for (int32 Index = 0; Index < NumBones; Index++)
372   Вызывает BoneIndexTracker.Add(Index)
```

<a id="sym-676305"></a>

## USkeletonModifier::SetSkeletalMesh

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 376 · function

```
bool USkeletonModifier::SetSkeletalMesh(USkeletalMesh * InSkeletalMesh)
```

AST · строки 376–428

```
378 Записывает в SkeletalMesh значение nullptr
379 Вызывает MeshDescription.Reset()
380 Вызывает ReferenceSkeleton.Reset()
381 Вызывает TransformComposer.Reset()
382 Вызывает BoneIndexTracker.Reset()
384 Ветка препроцессора — #if WITH_EDITORONLY_DATA
386   Если (!InSkeletalMesh)
388     Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier: No skeletal mesh supplied to load.")
389     Возвращает false
392   Объявляет — const USkeleton* Skeleton = InSkeletalMesh->GetSkeleton();
393   Если (!Skeleton)
395     Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier: Skeletal Mesh supplied has no skeleton.")
396     Возвращает false
400   Если (InSkeletalMesh->GetPathName().StartsWith(TEXT("/Engine/")))
402     Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier: Cannot modify built-in engine asset.")
403     Возвращает false
407   Записывает в SkeletalMesh значение InSkeletalMesh
410   Записывает в MeshDescription значение MakeUnique<FMeshDescription>()
411   Вызывает SkeletalMesh->CloneMeshDescription(USkeletonModifierLocals::LODIndex, *MeshDescription)
413   Если (MeshDescription->IsEmpty())
415     Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier: mesh description is emtpy.")
416     Возвращает false
420   Вызывает SetReferenceSkeleton(SkeletalMesh->GetRefSkeleton())
422   Возвращает true
424   Ветка препроцессора — #else
425     Вызывает ensureMsgf(false, TEXT("Skeleton Modifier is an editor only feature."))
426     Возвращает false
```

<a id="sym-676306"></a>

## USkeletonModifier::SetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 430 · function

```
bool USkeletonModifier::SetDynamicMesh(UDynamicMesh * InDynamicMesh)
```

AST · строки 430–478

```
432 Записывает в WeakDynamicMesh значение nullptr
433 Вызывает ReferenceSkeleton.Reset()
434 Вызывает TransformComposer.Reset()
435 Вызывает BoneIndexTracker.Reset()
437 Ветка препроцессора — #if WITH_EDITORONLY_DATA
439   Если (!InDynamicMesh)
441     Возвращает false
444   Записывает в WeakDynamicMesh значение InDynamicMesh
445   Объявляет — FReferenceSkeleton MeshSkeleton;
447   Объявляет — const FDynamicMesh3& Mesh = InDynamicMesh->GetMeshRef();
449   Объявляет — const int32 NumBones = Mesh.Attributes()->GetNumBones();
450   Объявляет — FReferenceSkeletonModifier RefSkeletonModifier(MeshSkeleton, nullptr);
452   Объявляет — using namespace UE::Geometry;
453   Объявляет — const FDynamicMeshBoneNameAttribute* BoneNameAttrib = Mesh.Attributes()->GetBoneNames();
454   Объявляет — const FDynamicMeshBoneParentIndexAttribute* BoneParentIndexAttrib = Mesh.Attributes()->GetBoneParentIndices();
455   Объявляет — const FDynamicMeshBonePoseAttribute* BonePoses = Mesh.Attributes()->GetBonePoses();
457   Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
459     Объявляет — const int32 ParentBoneIndex = BoneParentIndexAttrib->GetValue(BoneIndex);
460     Объявляет — FName BoneName = BoneNameAttrib->GetValue(BoneIndex);
461     Объявляет — FMeshBoneInfo BoneInfo(BoneName, BoneName.ToString(), ParentBoneIndex);
463     Объявляет — FTransform Transform = BonePoses->GetValue(BoneIndex);
464     Вызывает RefSkeletonModifier.Add(BoneInfo, Transform)
468   Вызывает SetReferenceSkeleton(MeshSkeleton)
471   Возвращает true
473   Ветка препроцессора — #else
474     Вызывает ensureMsgf(false, TEXT("Skeleton Modifier is an editor only feature."))
475     Возвращает false
```

<a id="sym-676307"></a>

## USkeletonModifier::SetReferenceSkeleton

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 480 · function

```
bool USkeletonModifier::SetReferenceSkeleton(const FReferenceSkeleton & InReferenceSkeleton)
```

AST · строки 480–500

```
482 Вызывает ReferenceSkeleton.Reset()
483 Вызывает TransformComposer.Reset()
484 Вызывает BoneIndexTracker.Reset()
487 Записывает в ReferenceSkeleton значение MakeUnique<FReferenceSkeleton>()
488 Записывает в *ReferenceSkeleton значение InReferenceSkeleton
489 Вызывает TransformComposer.Reset(new FTransformComposer(*ReferenceSkeleton))
492 Объявляет — const int32 NumBones = ReferenceSkeleton->GetRawBoneNum();
493 Вызывает BoneIndexTracker.Reserve(NumBones)
494 Цикл — for (int32 Index = 0; Index < NumBones; Index++)
496   Вызывает BoneIndexTracker.Add(Index)
499 Возвращает true
```

<a id="sym-676308"></a>

## USkeletonModifier::SetReadOnly

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 502 · function

```
void USkeletonModifier::SetReadOnly(bool bInReadOnly)
```

Выполняет присваивание bReadOnly из bInReadOnly. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 502–505

```
504 Записывает в bReadOnly значение bInReadOnly
```

<a id="sym-676309"></a>

## USkeletonModifier::IsReadOnly

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 507 · function

```
bool USkeletonModifier::IsReadOnly() const
```

AST · строки 507–510

```
509 Возвращает bReadOnly
```

<a id="sym-676310"></a>

## USkeletonModifier::CommitSkeletonToDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 512 · function

```
bool USkeletonModifier::CommitSkeletonToDynamicMesh()
```

AST · строки 512–626

```
514 Если (!WeakDynamicMesh.IsValid())
516   Возвращает false
519 Объявляет — UDynamicMesh* DynamicMesh = WeakDynamicMesh.Get();
521 Объявляет — TSharedPtr<FDynamicMesh3> OldMeshShared = MakeShared<FDynamicMesh3>();
522 Вызывает DynamicMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { *OldMeshShared = ReadMesh; })
524 Вызывает EnsureSingleRoot()
526 Вызывает DynamicMesh->EditMesh([&](FDynamicMesh3& Mesh) { const int32 NumBones = ReferenceSkeleton->GetNum(); using namespace UE::Geometry; Mesh.Attributes()->EnableBones(NumBones); FDynamicMeshBoneNameAttribute* BoneNameAttrib = Mesh.Attributes()->GetBoneNames(); FDynamicMeshBoneParentIndexAttribute* BoneParentIndexAttrib = Mesh.Attributes()->GetBoneParentIndices(); FDynamicMeshBonePoseAttribute* BonePoses = Mesh.Attributes()->GetBonePoses(); for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex) { FName BoneName = ReferenceSkeleton->GetBoneName(BoneIndex); int32 ParentIndex = ReferenceSkeleton->GetParentIndex(BoneIndex); const FTransform& RefBonePose = ReferenceSkeleton->GetRefBonePose()[BoneIndex]; BoneNameAttrib->SetValue(BoneIndex, BoneName); BoneParentIndexAttrib->SetValue(BoneIndex, ParentIndex); BonePoses->SetValue(BoneIndex, RefBonePose); } })
550 Вызывает DynamicMesh->EditMesh([&](FDynamicMesh3& Mesh) { using namespace UE::Geometry; using namespace UE::AnimationCore; FBoneWeightsSettings BoneSettings; BoneSettings.SetNormalizeType(EBoneWeightNormalizeType::None); TArray<FName> SkinWeightProfiles; Mesh.Attributes()->GetSkinWeightsAttributes().GenerateKeyArray(SkinWeightProfiles); for (const FName SkinWeightProfile: SkinWeightProfiles) { FDynamicMeshVertexSkinWeightsAttribute* SkinWeights = Mesh.Attributes()->GetSkinWeightsAttribute(SkinWeightProfile); for (int32 VertexID : Mesh.VertexIndicesItr()) { FBoneWeights BoneWeights; SkinWeights->GetValue(VertexID, BoneWeights); if (const int32 NumBoneWeights = BoneWeights.Num()) { TArray<FBoneWeight> NewWeights; for (int32 Idx = 0; Idx < NumBoneWeights; ++Idx) { const FBoneWeight& OldBoneWeight = BoneWeights[Idx]; const int32 BoneIndex = OldBoneWeight.GetBoneIndex(); int32 NewBoneIndex = 0; if (ensure(BoneIndexTracker.IsValidIndex(BoneIndex))) { NewBoneIndex = BoneIndexTracker[BoneIndex]; } else { UE_LOGF(LogAnimation, Warning, "Skeleton Modifier - Commit: Invalid bone index provided (%d); falling back to 0 as bone index.", BoneIndex); } if (NewBoneIndex == INDEX_NONE) { // Bone was deleted: fall back to root so the vertex stays visible instead of collapsing to the origin. // Note: ideally we should dump the weights of the deleted bone to its parent at the same time the bone // is deleted NewBoneIndex = 0; } const uint16 AddedRawWeight = OldBoneWeight.GetRawWeight(); if (FBoneWeight* Existing = NewWeights.FindByPredicate( [NewBoneIndex](const FBoneWeight& W){ return W.GetBoneIndex() == NewBoneIndex; })) { // Multiple source weights collapsed to the same target bone (e.g. deleted bone + existing root weight on the same vert): sum, don't duplicate. Existing->SetRawWeight(static_cast<uint16>( FMath::Min<uint32>(uint32(Existing->GetRawWeight()) + uint32(AddedRawWeight), FBoneWeight::GetMaxRawWeight()))); } else { NewWeights.Add(FBoneWeight(NewBoneIndex, AddedRawWeight)); } } SkinWeights->SetValue(VertexID, FBoneWeights::Create(NewWeights, BoneSettings)); } } } })
615 Объявляет — TSharedPtr<FDynamicMesh3> NewMeshShared = MakeShared<FDynamicMesh3>();
616 Вызывает DynamicMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { *NewMeshShared = ReadMesh; })
618 Объявляет — TUniquePtr<FMeshReplacementChange> ReplaceChange = MakeUnique<FMeshReplacementChange>(OldMeshShared, NewMeshShared);
620 Объявляет — FScopedTransaction Transaction(LOCTEXT("SkeletonModifierCommitDynamicMesh", "Update Skeleton"));
621 Вызывает check(GUndo != nullptr)
622 Вызывает DynamicMesh->Modify()
623 Вызывает GUndo->StoreUndo(DynamicMesh, MoveTemp(ReplaceChange))
625 Возвращает true
```

<a id="sym-676311"></a>

## USkeletonModifier::CommitSkeletonToDynamicMesh::__anon363127200202

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 522 · function

```
USkeletonModifier::CommitSkeletonToDynamicMesh::__anon363127200202(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 522–522

```
522 Захват лямбды — [&]
522 Записывает в *OldMeshShared значение ReadMesh
```

<a id="sym-676312"></a>

## USkeletonModifier::CommitSkeletonToDynamicMesh::__anon363127200302

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 527 · function

```
USkeletonModifier::CommitSkeletonToDynamicMesh::__anon363127200302(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 527–547

```
526 Захват лямбды — [&]
528 Объявляет — const int32 NumBones = ReferenceSkeleton->GetNum();
530 Объявляет — using namespace UE::Geometry;
531 Вызывает Mesh.Attributes()->EnableBones(NumBones)
533 Объявляет — FDynamicMeshBoneNameAttribute* BoneNameAttrib = Mesh.Attributes()->GetBoneNames();
534 Объявляет — FDynamicMeshBoneParentIndexAttribute* BoneParentIndexAttrib = Mesh.Attributes()->GetBoneParentIndices();
535 Объявляет — FDynamicMeshBonePoseAttribute* BonePoses = Mesh.Attributes()->GetBonePoses();
537 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
539   Объявляет — FName BoneName = ReferenceSkeleton->GetBoneName(BoneIndex);
540   Объявляет — int32 ParentIndex = ReferenceSkeleton->GetParentIndex(BoneIndex);
541   Объявляет — const FTransform& RefBonePose = ReferenceSkeleton->GetRefBonePose()[BoneIndex];
543   Вызывает BoneNameAttrib->SetValue(BoneIndex, BoneName)
544   Вызывает BoneParentIndexAttrib->SetValue(BoneIndex, ParentIndex)
545   Вызывает BonePoses->SetValue(BoneIndex, RefBonePose)
```

<a id="sym-676313"></a>

## USkeletonModifier::CommitSkeletonToDynamicMesh::__anon363127200402

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 551 · function

```
USkeletonModifier::CommitSkeletonToDynamicMesh::__anon363127200402(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 551–612

```
550 Захват лямбды — [&]
552 Объявляет — using namespace UE::Geometry;
553 Объявляет — using namespace UE::AnimationCore;
555 Объявляет — FBoneWeightsSettings BoneSettings;
555 Вызывает BoneSettings.SetNormalizeType(EBoneWeightNormalizeType::None)
557 Объявляет — TArray<FName> SkinWeightProfiles;
558 Вызывает Mesh.Attributes()->GetSkinWeightsAttributes().GenerateKeyArray(SkinWeightProfiles)
560 Перебор — for (const FName SkinWeightProfile: SkinWeightProfiles)
562   Объявляет — FDynamicMeshVertexSkinWeightsAttribute* SkinWeights = Mesh.Attributes()->GetSkinWeightsAttribute(SkinWeightProfile);
564   Перебор — for (int32 VertexID : Mesh.VertexIndicesItr())
566     Объявляет — FBoneWeights BoneWeights;
567     Вызывает SkinWeights->GetValue(VertexID, BoneWeights)
569     Если (const int32 NumBoneWeights = BoneWeights.Num())
571       Объявляет — TArray<FBoneWeight> NewWeights;
572       Цикл — for (int32 Idx = 0; Idx < NumBoneWeights; ++Idx)
574         Объявляет — const FBoneWeight& OldBoneWeight = BoneWeights[Idx];
575         Объявляет — const int32 BoneIndex = OldBoneWeight.GetBoneIndex();
577         Объявляет — int32 NewBoneIndex = 0;
578         Если (ensure(BoneIndexTracker.IsValidIndex(BoneIndex)))
580           Записывает в NewBoneIndex значение BoneIndexTracker[BoneIndex]
582         Иначе
584           Вызывает UE_LOGF(LogAnimation, Warning, "Skeleton Modifier - Commit: Invalid bone index provided (%d); falling back to 0 as bone index.", BoneIndex)
587         Если (NewBoneIndex == INDEX_NONE)
592           Записывает в NewBoneIndex значение 0
595         Объявляет — const uint16 AddedRawWeight = OldBoneWeight.GetRawWeight();
596         Если (FBoneWeight* Existing = NewWeights.FindByPredicate( [NewBoneIndex](const FBoneWeight& W){ return W.GetBoneIndex() == NewBoneIndex; }))
600           Вызывает Existing->SetRawWeight(static_cast<uint16>( FMath::Min<uint32>(uint32(Existing->GetRawWeight()) + uint32(AddedRawWeight), FBoneWeight::GetMaxRawWeight())))
603         Иначе
605           Вызывает NewWeights.Add(FBoneWeight(NewBoneIndex, AddedRawWeight))
608       Вызывает SkinWeights->SetValue(VertexID, FBoneWeights::Create(NewWeights, BoneSettings))
```

<a id="sym-676314"></a>

## USkeletonModifier::CommitSkeletonToDynamicMesh::__anon363127200402::__anon363127200502

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 597 · function

```
USkeletonModifier::CommitSkeletonToDynamicMesh::__anon363127200402::__anon363127200502(const FBoneWeight& W)
```

Лямбда AST · строки 597–597

```
597 Захват лямбды — [NewBoneIndex]
597 Возвращает W.GetBoneIndex() == NewBoneIndex
```

<a id="sym-676315"></a>

## USkeletonModifier::CommitSkeletonToDynamicMesh::__anon363127200602

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 616 · function

```
USkeletonModifier::CommitSkeletonToDynamicMesh::__anon363127200602(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 616–616

```
616 Захват лямбды — [&]
616 Записывает в *NewMeshShared значение ReadMesh
```

<a id="sym-676316"></a>

## USkeletonModifier::IsReferenceSkeletonValid

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 628 · function

```
bool USkeletonModifier::IsReferenceSkeletonValid(const bool bLog) const
```

AST · строки 628–639

```
630 Если (!ReferenceSkeleton.IsValid())
632   Если (bLog)
634     Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier: No valid reference skeleton provided.")
636   Возвращает false
638 Возвращает true
```

<a id="sym-676317"></a>

## USkeletonModifier::PreCommitSkeletalMesh

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 641 · function

```
ESkeletalMeshModificationType USkeletonModifier::PreCommitSkeletalMesh()
```

AST · строки 641–756

```
643 Вызывает EnsureSingleRoot()
646 Объявляет — auto HasBoneIndexesChanged = [this]() { for (int32 Index = 0; Index < BoneIndexTracker.Num(); Index++) { if (BoneIndexTracker[Index] != Index) { return true; } } return false; };
658 Объявляет — auto BasicModificationCheck = [this, HasBoneIndexesChanged](const FReferenceSkeleton& InRefSkeleton) { const TArray<FMeshBoneInfo>& OtherBoneInfos = InRefSkeleton.GetRawRefBoneInfo(); const TArray<FTransform>& OtherBonePoses = InRefSkeleton.GetRawRefBonePose(); const int32 NumOtherBones = OtherBoneInfos.Num(); const TArray<FMeshBoneInfo>& NewBoneInfos = ReferenceSkeleton->GetRawRefBoneInfo(); const TArray<FTransform>& NewBonePoses = ReferenceSkeleton->GetRawRefBonePose(); const int32 NumNewBones = NewBoneInfos.Num(); ESkeletalMeshModificationType Modifications = ESkeletalMeshModificationType::None; if (NumNewBones > NumOtherBones) { EnumAddFlags(Modifications, ESkeletalMeshModificationType::BonesAdded); if (HasBoneIndexesChanged()) { EnumAddFlags(Modifications, ESkeletalMeshModificationType::HierarchyChanged); } } else if (NumNewBones < NumOtherBones) { EnumAddFlags(Modifications, ESkeletalMeshModificationType::BonesRemoved); for (int32 NewBoneIndex = 0; NewBoneIndex < NumNewBones; NewBoneIndex++) { // check names const FName NewBoneName = ReferenceSkeleton->GetBoneName(NewBoneIndex); const int32 OtherBoneIndex = InRefSkeleton.FindBoneIndex(NewBoneName); if (OtherBoneIndex == INDEX_NONE) { EnumAddFlags(Modifications, ESkeletalMeshModificationType::BonesRenamed); } else { // check parents names const FMeshBoneInfo& NewBoneInfo = NewBoneInfos[NewBoneIndex]; const FMeshBoneInfo& OtherBoneInfo = OtherBoneInfos[OtherBoneIndex]; const int32 NewParentIndex = NewBoneInfo.ParentIndex; const int32 OldParentIndex = OtherBoneInfo.ParentIndex; const FName NewParentName = NewParentIndex != INDEX_NONE ? NewBoneInfos[NewParentIndex].Name : NAME_None; const FName OldParentName = OldParentIndex != INDEX_NONE ? OtherBoneInfos[OldParentIndex].Name : NAME_None; if ((NewParentIndex != INDEX_NONE || OldParentIndex != INDEX_NONE) && NewParentName != OldParentName) { EnumAddFlags(Modifications, ESkeletalMeshModificationType::HierarchyChanged); } } } } else { for (int32 NewBoneIndex = 0; NewBoneIndex < NumNewBones; NewBoneIndex++) { // check names const FName NewBoneName = ReferenceSkeleton->GetBoneName(NewBoneIndex); const int32 OtherBoneIndex = InRefSkeleton.FindBoneIndex(NewBoneName); if (OtherBoneIndex == INDEX_NONE) { EnumAddFlags(Modifications, ESkeletalMeshModificationType::BonesRenamed); } else { // check index if (OtherBoneIndex != NewBoneIndex) { EnumAddFlags(Modifications, ESkeletalMeshModificationType::HierarchyChanged); } // check parents const FMeshBoneInfo& NewBoneInfo = NewBoneInfos[NewBoneIndex]; const FMeshBoneInfo& OtherBoneInfo = OtherBoneInfos[OtherBoneIndex]; if (NewBoneInfo.ParentIndex != OtherBoneInfo.ParentIndex) { EnumAddFlags(Modifications, ESkeletalMeshModificationType::HierarchyChanged); } // check transforms const FTransform& NewBoneTransform = NewBonePoses[NewBoneIndex]; const FTransform& OtherBoneTransform = OtherBonePoses[OtherBoneIndex]; if (!NewBoneTransform.Equals(OtherBoneTransform)) { EnumAddFlags(Modifications, ESkeletalMeshModificationType::TransformChanged); } // case-sensitive change only if (OtherBoneInfo.Name == NewBoneName && !OtherBoneInfo.Name.IsEqual(NewBoneName, ENameCase::CaseSensitive)) { EnumAddFlags(Modifications, ESkeletalMeshModificationType::BonesRenamed); } } } } return Modifications; };
755 Возвращает BasicModificationCheck(SkeletalMesh->GetRefSkeleton())
```

<a id="sym-676318"></a>

## USkeletonModifier::PreCommitSkeletalMesh::__anon363127200702

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 647 · function

```
USkeletonModifier::PreCommitSkeletalMesh::__anon363127200702()
```

Лямбда AST · строки 647–656

```
646 Захват лямбды — [this]
648 Цикл — for (int32 Index = 0; Index < BoneIndexTracker.Num(); Index++)
650   Если (BoneIndexTracker[Index] != Index)
652     Возвращает true
655 Возвращает false
```

<a id="sym-676319"></a>

## USkeletonModifier::PreCommitSkeletalMesh::__anon363127200802

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 659 · function

```
USkeletonModifier::PreCommitSkeletalMesh::__anon363127200802(const FReferenceSkeleton& InRefSkeleton)
```

Лямбда AST · строки 659–753

```
658 Захват лямбды — [this, HasBoneIndexesChanged]
660 Объявляет — const TArray<FMeshBoneInfo>& OtherBoneInfos = InRefSkeleton.GetRawRefBoneInfo();
661 Объявляет — const TArray<FTransform>& OtherBonePoses = InRefSkeleton.GetRawRefBonePose();
662 Объявляет — const int32 NumOtherBones = OtherBoneInfos.Num();
664 Объявляет — const TArray<FMeshBoneInfo>& NewBoneInfos = ReferenceSkeleton->GetRawRefBoneInfo();
665 Объявляет — const TArray<FTransform>& NewBonePoses = ReferenceSkeleton->GetRawRefBonePose();
666 Объявляет — const int32 NumNewBones = NewBoneInfos.Num();
668 Объявляет — ESkeletalMeshModificationType Modifications = ESkeletalMeshModificationType::None;
669 Если (NumNewBones > NumOtherBones)
671   Вызывает EnumAddFlags(Modifications, ESkeletalMeshModificationType::BonesAdded)
672   Если (HasBoneIndexesChanged())
674     Вызывает EnumAddFlags(Modifications, ESkeletalMeshModificationType::HierarchyChanged)
677 Иначе
677   Если (NumNewBones < NumOtherBones)
679     Вызывает EnumAddFlags(Modifications, ESkeletalMeshModificationType::BonesRemoved)
681     Цикл — for (int32 NewBoneIndex = 0; NewBoneIndex < NumNewBones; NewBoneIndex++)
684       Объявляет — const FName NewBoneName = ReferenceSkeleton->GetBoneName(NewBoneIndex);
685       Объявляет — const int32 OtherBoneIndex = InRefSkeleton.FindBoneIndex(NewBoneName);
686       Если (OtherBoneIndex == INDEX_NONE)
688         Вызывает EnumAddFlags(Modifications, ESkeletalMeshModificationType::BonesRenamed)
690       Иначе
693         Объявляет — const FMeshBoneInfo& NewBoneInfo = NewBoneInfos[NewBoneIndex];
694         Объявляет — const FMeshBoneInfo& OtherBoneInfo = OtherBoneInfos[OtherBoneIndex];
696         Объявляет — const int32 NewParentIndex = NewBoneInfo.ParentIndex;
697         Объявляет — const int32 OldParentIndex = OtherBoneInfo.ParentIndex;
698         Объявляет — const FName NewParentName = NewParentIndex != INDEX_NONE ? NewBoneInfos[NewParentIndex].Name : NAME_None;
699         Объявляет — const FName OldParentName = OldParentIndex != INDEX_NONE ? OtherBoneInfos[OldParentIndex].Name : NAME_None;
701         Если ((NewParentIndex != INDEX_NONE || OldParentIndex != INDEX_NONE) && NewParentName != OldParentName)
703           Вызывает EnumAddFlags(Modifications, ESkeletalMeshModificationType::HierarchyChanged)
708   Иначе
710     Цикл — for (int32 NewBoneIndex = 0; NewBoneIndex < NumNewBones; NewBoneIndex++)
713       Объявляет — const FName NewBoneName = ReferenceSkeleton->GetBoneName(NewBoneIndex);
714       Объявляет — const int32 OtherBoneIndex = InRefSkeleton.FindBoneIndex(NewBoneName);
715       Если (OtherBoneIndex == INDEX_NONE)
717         Вызывает EnumAddFlags(Modifications, ESkeletalMeshModificationType::BonesRenamed)
719       Иначе
722         Если (OtherBoneIndex != NewBoneIndex)
724           Вызывает EnumAddFlags(Modifications, ESkeletalMeshModificationType::HierarchyChanged)
728         Объявляет — const FMeshBoneInfo& NewBoneInfo = NewBoneInfos[NewBoneIndex];
729         Объявляет — const FMeshBoneInfo& OtherBoneInfo = OtherBoneInfos[OtherBoneIndex];
730         Если (NewBoneInfo.ParentIndex != OtherBoneInfo.ParentIndex)
732           Вызывает EnumAddFlags(Modifications, ESkeletalMeshModificationType::HierarchyChanged)
736         Объявляет — const FTransform& NewBoneTransform = NewBonePoses[NewBoneIndex];
737         Объявляет — const FTransform& OtherBoneTransform = OtherBonePoses[OtherBoneIndex];
738         Если (!NewBoneTransform.Equals(OtherBoneTransform))
740           Вызывает EnumAddFlags(Modifications, ESkeletalMeshModificationType::TransformChanged)
744         Если (OtherBoneInfo.Name == NewBoneName && !OtherBoneInfo.Name.IsEqual(NewBoneName, ENameCase::CaseSensitive))
746           Вызывает EnumAddFlags(Modifications, ESkeletalMeshModificationType::BonesRenamed)
752 Возвращает Modifications
```

<a id="sym-676320"></a>

## USkeletonModifier::PreCommitSkeleton

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 758 · function

```
ESkeletonModificationType USkeletonModifier::PreCommitSkeleton(const ESkeletalMeshModificationType InSkeletalMeshModifications) const
```

AST · строки 758–833

```
760 Объявляет — const bool bNeedSkeletonUpdate = EnumHasAnyFlags(InSkeletalMeshModifications, ESkeletalMeshModificationType::SkeletonUpdated);
761 Если (!bNeedSkeletonUpdate)
763   Возвращает ESkeletonModificationType::None
766 Объявляет — USkeleton* Skeleton = SkeletalMesh->GetSkeleton();
767 Объявляет — USkeletonModifierLocals::FReferenceSkeletonCompatibilityChecker Checker(Skeleton->GetReferenceSkeleton());
768 Если (Checker.IsCompatibleReferenceSkeleton(*ReferenceSkeleton))
771   Возвращает ESkeletonModificationType::SimpleMerge
774 Объявляет — USkeletalMeshMergeOptions* Options = NewObject<USkeletalMeshMergeOptions>();
775 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
777 Объявляет — FDetailsViewArgs DetailsViewArgs;
778 Записывает в DetailsViewArgs.bAllowSearch значение false
779 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
780 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
781 Объявляет — static constexpr bool bForceRefresh = true;
782 Вызывает DetailsView->SetObject(Options, bForceRefresh)
784 Объявляет — TSharedRef<SCustomDialog> OptionsDialog = SNew(SCustomDialog) .Title(NSLOCTEXT("SkeletonModifier", "SkeletonModifierMergeDialog", "SkeletonModifier Merge Options")) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f, 2.f) [ SNew(STextBlock) .Text(NSLOCTEXT("SkeletonModifier", "SkeletonModifierMergeText", "The current changes to the edited bone hierarchy are incompatible with the assigned skeleton asset.\n" "'Commit' to commit the current changes using the merge type below.\n" "'Cancel' to cancel the current changes and revert to the previous skeleton.\n")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(4.f, 2.f) [ SNew(SBox) .MinDesiredWidth(450) [ DetailsView ] ] ] .Buttons({ SCustomDialog::FButton(NSLOCTEXT("SkeletonModifier", "CommitButton", "Commit")), SCustomDialog::FButton(NSLOCTEXT("SkeletonModifier", "CancelButton", "Cancel")) });
816 Объявляет — const int32 Choice = OptionsDialog->ShowModal();
817 Если (Choice == 1 || Choice == -1)
819   Возвращает ESkeletonModificationType::Cancel
822 Выбор ветви — switch (Options->MergeType)
824   Ветка ESKeletalMeshMergeType::New
825     Возвращает ESkeletonModificationType::DuplicateAndMerge
826   Ветка ESKeletalMeshMergeType::Merge
827     Возвращает Options->bMergeAll ? ESkeletonModificationType::FullMergeAll : ESkeletonModificationType::FullMerge
828   Ветка default
829     Выходит из ближайшего цикла или switch — break;
832 Возвращает ESkeletonModificationType::None
```

<a id="sym-676321"></a>

## USkeletonModifier::CommitSkeletonToSkeletalMesh

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 835 · function

```
bool USkeletonModifier::CommitSkeletonToSkeletalMesh()
```

AST · строки 835–998

```
837 Если (!SkeletalMesh.IsValid() || !ReferenceSkeleton || !MeshDescription)
839   Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier: No mesh loaded. Cannot apply skeleton edits.")
840   Возвращает false
843 Ветка препроцессора — #if WITH_EDITORONLY_DATA
846   Объявляет — const ESkeletalMeshModificationType Modifications = PreCommitSkeletalMesh();
847   Если (Modifications == ESkeletalMeshModificationType::None)
849     Вызывает UE_LOGF(LogAnimation, Warning, "Skeleton Modifier: No modification needed.")
850     Возвращает false
854   Объявляет — ESkeletonModificationType SkeletonModifications = PreCommitSkeleton(Modifications);
855   Если (SkeletonModifications == ESkeletonModificationType::Cancel)
857     Вызывает UE_LOGF(LogAnimation, Warning, "Skeleton Modifier: Skeleton can't be modified.")
858     Возвращает false
862   Если (SkeletonModifications == ESkeletonModificationType::DuplicateAndMerge)
864     Объявляет — TArray<UObject*> SavedObjects;
865     Вызывает FEditorFileUtils::SaveAssetsAs({SkeletalMesh->GetSkeleton()}, SavedObjects)
867     Объявляет — USkeleton* NewSkeleton = SavedObjects.IsEmpty() ? nullptr : Cast<USkeleton>(SavedObjects[0]);
868     Если (!NewSkeleton)
870       Вызывает UE_LOGF(LogAnimation, Warning, "Skeleton Modifier: Skeleton can't be duplicated.")
871       Возвращает false
874     Вызывает SkeletalMesh->SetSkeleton(NewSkeleton)
875     Вызывает SkeletalMesh->MarkPackageDirty()
877     Если (NewSkeleton->GetPreviewMesh() != SkeletalMesh)
879       Вызывает NewSkeleton->SetPreviewMesh(SkeletalMesh.Get())
883   Объявляет — const bool bHasSkeletonOnlyBones = [Modifications, SkeletonModifications, SkeletalMeshPtr = SkeletalMesh.Get()]() { if (SkeletonModifications == ESkeletonModificationType::SimpleMerge && Modifications == ESkeletalMeshModificationType::BonesAdded) { USkeletonModifierLocals::FSkeletonOnlyBones SkeletonOnlyBones(SkeletalMeshPtr->GetSkeleton()); SkeletonOnlyBones.Remove(SkeletalMeshPtr->GetRefSkeleton()); return SkeletonOnlyBones.NumBones() > 0; } return false; }();
894   Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = ReferenceSkeleton->GetRawRefBoneInfo();
897   Вызывает CommitChangesToMeshDescription(Modifications)
900   Объявляет — USkeleton* Skeleton = SkeletalMesh->GetSkeleton();
902   Объявляет — TArray<EBoneTranslationRetargetingMode::Type> RetargetingModes;
903   Вызывает RetargetingModes.Init(EBoneTranslationRetargetingMode::Animation, BoneInfos.Num())
905   Цикл — for (int32 OldBoneIndex = 0, NumOldBones = BoneIndexTracker.Num(); OldBoneIndex < NumOldBones; ++OldBoneIndex)
907     Объявляет — const int32 NewBoneIndex = BoneIndexTracker[OldBoneIndex];
908     Если (RetargetingModes.IsValidIndex(NewBoneIndex))
910       Записывает в RetargetingModes[NewBoneIndex] значение Skeleton->GetBoneTranslationRetargetingMode(OldBoneIndex)
915   Вызывает FlushRenderingCommands()
919   Если (EnumHasAnyFlags(SkeletonModifications, ESkeletonModificationType::DoUpdate))
921     Вызывает Skeleton->Modify()
924   Вызывает SkeletalMesh->SetFlags(RF_Transactional)
925   Вызывает SkeletalMesh->Modify()
928   Вызывает SkeletalMesh->SetRefSkeleton(*ReferenceSkeleton)
929   Вызывает SkeletalMesh->GetRefBasesInvMatrix().Reset()
930   Вызывает SkeletalMesh->CalculateInvRefMatrices()
933   Вызывает SkeletalMesh->ModifyMeshDescription(USkeletonModifierLocals::LODIndex)
934   Вызывает SkeletalMesh->CreateMeshDescription(USkeletonModifierLocals::LODIndex, MoveTemp(*MeshDescription))
935   Вызывает SkeletalMesh->CommitMeshDescription(USkeletonModifierLocals::LODIndex)
938   Если (EnumHasAnyFlags(SkeletonModifications, ESkeletonModificationType::DoUpdate))
940     Вызывает NotifyFromSkeletonChanges()
942     Объявляет — auto UpdateSkeleton = [this, &SkeletonModifications, &RetargetingModes, bHasSkeletonOnlyBones]() { USkeleton* Skeleton = SkeletalMesh->GetSkeleton(); if (SkeletonModifications == ESkeletonModificationType::SimpleMerge) { constexpr bool bSkeletalMeshReferencesOnly = true; // merge the skeleton if there are several references or if the USkeleton's ref skeleton has bones that did not exist in the // non-modified ref skeleton. if (HasAnyOtherReferences(bSkeletalMeshReferencesOnly) || bHasSkeletonOnlyBones) { return Skeleton->MergeAllBonesToBoneTree(SkeletalMesh.Get()); } SkeletonModifications = ESkeletonModificationType::FullMerge; } bool bSkeletonModified = false; if (EnumHasAnyFlags(SkeletonModifications, ESkeletonModificationType::DeepMerge)) { bSkeletonModified = Skeleton->RecreateBoneTree(SkeletalMesh.Get()); } if (!bSkeletonModified) { return false; } // restore retargeting modes const TArray<FMeshBoneInfo>& BoneInfos = ReferenceSkeleton->GetRawRefBoneInfo(); for (int32 BoneIndex = 0, NumBones = BoneInfos.Num(); BoneIndex < NumBones; ++BoneIndex) { Skeleton->SetBoneTranslationRetargetingMode(BoneIndex, RetargetingModes[BoneIndex]); } return true; };
978     Если (UpdateSkeleton())
980       Вызывает PostCommitSkeleton(SkeletonModifications)
981       Вызывает Skeleton->MarkPackageDirty()
982       Вызывает FAssetNotifications::SkeletonNeedsToBeSaved(Skeleton)
984     Иначе
986       Вызывает ensure(false)
991   Вызывает SkeletalMesh->PostEditChange()
993   Возвращает true
994   Ветка препроцессора — #else
995     Вызывает ensureMsgf(false, TEXT("Skeleton Modifier is an editor only feature."))
996     Возвращает false
```

<a id="sym-676322"></a>

## USkeletonModifier::CommitSkeletonToSkeletalMesh::__anon363127200902

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 884 · function

```
USkeletonModifier::CommitSkeletonToSkeletalMesh::__anon363127200902()
```

Лямбда AST · строки 884–892

```
883 Захват лямбды — [Modifications, SkeletonModifications, SkeletalMeshPtr = SkeletalMesh.Get()]
885 Если (SkeletonModifications == ESkeletonModificationType::SimpleMerge && Modifications == ESkeletalMeshModificationType::BonesAdded)
887   Объявляет — USkeletonModifierLocals::FSkeletonOnlyBones SkeletonOnlyBones(SkeletalMeshPtr->GetSkeleton());
888   Вызывает SkeletonOnlyBones.Remove(SkeletalMeshPtr->GetRefSkeleton())
889   Возвращает SkeletonOnlyBones.NumBones() > 0
891 Возвращает false
```

<a id="sym-676323"></a>

## USkeletonModifier::CommitSkeletonToSkeletalMesh::__anon363127200a02

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 943 · function

```
USkeletonModifier::CommitSkeletonToSkeletalMesh::__anon363127200a02()
```

Лямбда AST · строки 943–976

```
942 Захват лямбды — [this, &SkeletonModifications, &RetargetingModes, bHasSkeletonOnlyBones]
944 Объявляет — USkeleton* Skeleton = SkeletalMesh->GetSkeleton();
945 Если (SkeletonModifications == ESkeletonModificationType::SimpleMerge)
947   Объявляет — constexpr bool bSkeletalMeshReferencesOnly = true;
950   Если (HasAnyOtherReferences(bSkeletalMeshReferencesOnly) || bHasSkeletonOnlyBones)
952     Возвращает Skeleton->MergeAllBonesToBoneTree(SkeletalMesh.Get())
954   Записывает в SkeletonModifications значение ESkeletonModificationType::FullMerge
957 Объявляет — bool bSkeletonModified = false;
958 Если (EnumHasAnyFlags(SkeletonModifications, ESkeletonModificationType::DeepMerge))
960   Записывает в bSkeletonModified значение Skeleton->RecreateBoneTree(SkeletalMesh.Get())
963 Если (!bSkeletonModified)
965   Возвращает false
969 Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = ReferenceSkeleton->GetRawRefBoneInfo();
970 Цикл — for (int32 BoneIndex = 0, NumBones = BoneInfos.Num(); BoneIndex < NumBones; ++BoneIndex)
972   Вызывает Skeleton->SetBoneTranslationRetargetingMode(BoneIndex, RetargetingModes[BoneIndex])
975 Возвращает true
```

<a id="sym-676324"></a>

## USkeletonModifier::CommitChangesToMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1000 · function

```
void USkeletonModifier::CommitChangesToMeshDescription(const ESkeletalMeshModificationType InSkeletalMeshModifications)
```

AST · строки 1000–1093

```
1002 Если (!SkeletalMesh.IsValid() || !ReferenceSkeleton || !MeshDescription)
1005   Завершает вызов без значения
1008 Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = ReferenceSkeleton->GetRawRefBoneInfo();
1009 Объявляет — const TArray<FTransform>& Transforms = ReferenceSkeleton->GetRawRefBonePose();
1011 Объявляет — FSkeletalMeshAttributes MeshAttributes(*MeshDescription);
1014 Если (!MeshAttributes.HasBones())
1016   Вызывает MeshAttributes.Register(true)
1019 Вызывает MeshAttributes.Bones().Reset(BoneInfos.Num())
1021 Объявляет — FSkeletalMeshAttributes::FBoneNameAttributesRef BoneNames = MeshAttributes.GetBoneNames();
1022 Объявляет — FSkeletalMeshAttributes::FBoneParentIndexAttributesRef BoneParentIndices = MeshAttributes.GetBoneParentIndices();
1023 Объявляет — FSkeletalMeshAttributes::FBonePoseAttributesRef BonePoses = MeshAttributes.GetBonePoses();
1025 Цикл — for (int Index = 0; Index < BoneInfos.Num(); ++Index)
1027   Объявляет — const FMeshBoneInfo& Info = BoneInfos[Index];
1028   Объявляет — const FBoneID BoneID = MeshAttributes.CreateBone();
1029   Вызывает BoneNames.Set(BoneID, Info.Name)
1030   Вызывает BoneParentIndices.Set(BoneID, Info.ParentIndex)
1031   Вызывает BonePoses.Set(BoneID, Transforms[Index])
1035 Если (EnumHasAnyFlags(InSkeletalMeshModifications, ESkeletalMeshModificationType::IndicesUpdated))
1037   Объявляет — using namespace UE::AnimationCore;
1038   Объявляет — FBoneWeightsSettings BoneSettings;
1038   Вызывает BoneSettings.SetNormalizeType(EBoneWeightNormalizeType::None)
1040   Перебор — for (const FName SkinWeightProfile: MeshAttributes.GetSkinWeightProfileNames())
1042     Объявляет — FSkinWeightsVertexAttributesRef SkinWeights = MeshAttributes.GetVertexSkinWeights(SkinWeightProfile);
1043     Если (SkinWeights.IsValid())
1045       Перебор — for (const FVertexID& VertexID: MeshDescription->Vertices().GetElementIDs())
1047         Объявляет — FVertexBoneWeights BoneWeights = SkinWeights.Get(VertexID);
1048         Если (const int32 NumBoneWeights = BoneWeights.Num())
1050           Объявляет — TArray<FBoneWeight> NewWeights;
1051           Цикл — for (int32 Idx = 0; Idx < NumBoneWeights; ++Idx)
1053             Объявляет — const FBoneWeight& OldBoneWeight = BoneWeights[Idx];
1054             Объявляет — const int32 BoneIndex = OldBoneWeight.GetBoneIndex();
1056             Объявляет — int32 NewBoneIndex = 0;
1057             Если (ensure(BoneIndexTracker.IsValidIndex(BoneIndex)))
1059               Записывает в NewBoneIndex значение BoneIndexTracker[BoneIndex]
1061             Иначе
1063               Вызывает UE_LOGF(LogAnimation, Warning, "Skeleton Modifier - Commit: Invalid bone index provided (%d); falling back to 0 as bone index.", BoneIndex)
1066             Если (NewBoneIndex == INDEX_NONE)
1071               Записывает в NewBoneIndex значение 0
1074             Объявляет — const uint16 AddedRawWeight = OldBoneWeight.GetRawWeight();
1075             Если (FBoneWeight* Existing = NewWeights.FindByPredicate( [NewBoneIndex](const FBoneWeight& W){ return W.GetBoneIndex() == NewBoneIndex; }))
1079               Вызывает Existing->SetRawWeight(static_cast<uint16>( FMath::Min<uint32>(uint32(Existing->GetRawWeight()) + uint32(AddedRawWeight), FBoneWeight::GetMaxRawWeight())))
1082             Иначе
1084               Вызывает NewWeights.Add(FBoneWeight(NewBoneIndex, AddedRawWeight))
1087           Вызывает SkinWeights.Set(VertexID, FBoneWeights::Create(NewWeights, BoneSettings))
```

<a id="sym-676325"></a>

## USkeletonModifier::CommitChangesToMeshDescription::__anon363127200b02

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1076 · function

```
USkeletonModifier::CommitChangesToMeshDescription::__anon363127200b02(const FBoneWeight& W)
```

Лямбда AST · строки 1076–1076

```
1076 Захват лямбды — [NewBoneIndex]
1076 Возвращает W.GetBoneIndex() == NewBoneIndex
```

<a id="sym-676326"></a>

## USkeletonModifier::PostCommitSkeleton

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1095 · function

```
void USkeletonModifier::PostCommitSkeleton(const ESkeletonModificationType InSkeletonModifications) const
```

AST · строки 1095–1134

```
1097 Если (InSkeletonModifications != ESkeletonModificationType::FullMergeAll)
1099   Завершает вызов без значения
1102 Объявляет — USkeleton* Skeleton = SkeletalMesh->GetSkeleton();
1104 Объявляет — TArray<const USkeletalMesh*> OtherSkeletalMeshUsingSkeleton;
1106 Объявляет — const IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
1108 Объявляет — FARFilter ARFilter;
1109 Вызывает ARFilter.ClassPaths.Add(USkeletalMesh::StaticClass()->GetClassPathName())
1110 Вызывает ARFilter.TagsAndValues.Add(TEXT("Skeleton"), FAssetData(Skeleton).GetExportTextName())
1112 Объявляет — TArray<FAssetData> SkeletalMeshAssetData;
1113 Если (AssetRegistry.GetAssets(ARFilter, SkeletalMeshAssetData))
1115   Перебор — for (const FAssetData& AssetData: SkeletalMeshAssetData)
1117     Объявляет — const USkeletalMesh* ExtraSkeletalMesh = Cast<USkeletalMesh>(AssetData.GetAsset());
1118     Если (IsValid(ExtraSkeletalMesh) && ExtraSkeletalMesh != SkeletalMesh)
1120       Вызывает OtherSkeletalMeshUsingSkeleton.Add(ExtraSkeletalMesh)
1125 Перебор — for (const USkeletalMesh* ExtraSkeletalMesh : OtherSkeletalMeshUsingSkeleton)
1128   Если (!Skeleton->MergeAllBonesToBoneTree(ExtraSkeletalMesh))
1130     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(NSLOCTEXT("SkeletonModifier", "SkeletonModifier_RemergingBones", "Failed to merge SkeletalMesh '{0}'."), FText::FromString(ExtraSkeletalMesh->GetName())))
```

<a id="sym-676327"></a>

## USkeletonModifier::EnsureSingleRoot

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1136 · function

```
void USkeletonModifier::EnsureSingleRoot()
```

AST · строки 1136–1162

```
1140 Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = ReferenceSkeleton->GetRawRefBoneInfo();
1141 Если (!BoneInfos.IsEmpty())
1143   Объявляет — TArray<FName> BonesToParent;
1144   Цикл — for (int32 Index = 1; Index < BoneInfos.Num(); Index++)
1146     Объявляет — const FMeshBoneInfo& BoneInfo = BoneInfos[Index];
1147     Если (BoneInfo.ParentIndex == INDEX_NONE)
1149       Вызывает BonesToParent.Add(BoneInfo.Name)
1153   Если (!BonesToParent.IsEmpty())
1155     Перебор — for (const FName& BoneName: BonesToParent)
1157       Вызывает UE_LOGF(LogAnimation, Warning, "Skeleton Modifier: %ls will be parented to the root bone before commiting.", *BoneName.ToString())
1159     Вызывает ParentBones(BonesToParent, {BoneInfos[0].Name})
```

<a id="sym-676328"></a>

## USkeletonModifier::HasAnyOtherReferences

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1164 · function

```
bool USkeletonModifier::HasAnyOtherReferences(const bool bSkeletalMeshOnly) const
```

AST · строки 1164–1203

```
1166 Объявляет — USkeleton* Skeleton = SkeletalMesh->GetSkeleton();
1167 Объявляет — UPackage* SkeletonPackage = Skeleton->GetPackage();
1168 Объявляет — UPackage* SkeletalMeshPackage = SkeletalMesh->GetPackage();
1170 Если (SkeletonPackage && SkeletalMeshPackage)
1172   Объявляет — TArray<FSoftObjectPath> Result;
1173   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1174   Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.GetRegistry();
1176   Объявляет — TArray<FName> References;
1177   Вызывает AssetRegistry.GetReferencers(SkeletonPackage->GetFName(), References)
1179   Объявляет — const FName SkeletalMeshPackageName = SkeletalMeshPackage->GetFName();
1181   Объявляет — TArray<FName> Dependencies;
1182   Перебор — for (const FName& Reference : References)
1184     Если (SkeletalMeshPackageName != Reference)
1186       Объявляет — const FString PackageString = Reference.ToString();
1187       Объявляет — const FSoftObjectPath FullAssetPath(FTopLevelAssetPath(*PackageString, *FPackageName::GetLongPackageAssetName(PackageString)));
1188       Объявляет — FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(FullAssetPath);
1189       Если (UClass* Class = AssetData.GetClass())
1191         Если (!bSkeletalMeshOnly || Class == USkeletalMesh::StaticClass())
1193           Вызывает Dependencies.AddUnique(*AssetData.GetObjectPathString())
1199   Возвращает !Dependencies.IsEmpty()
1202 Возвращает false
```

<a id="sym-676329"></a>

## USkeletonModifier::NotifyFromSkeletonChanges

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1205 · function

```
void USkeletonModifier::NotifyFromSkeletonChanges() const
```

AST · строки 1205–1237

```
1208 Если (bDebug)
1212   Объявляет — static const TArray<FTopLevelAssetPath> AssetPaths({ UAnimSequence::StaticClass()->GetClassPathName(), UAnimMontage::StaticClass()->GetClassPathName(), UPoseAsset::StaticClass()->GetClassPathName(), USkeletalMesh::StaticClass()->GetClassPathName()});
1218   Объявляет — FARFilter Filter;
1219   Записывает в Filter.ClassPaths значение AssetPaths
1221   Объявляет — const IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
1222   Объявляет — TArray<FAssetData> Assets;
1222   Вызывает AssetRegistry.GetAssets(Filter, Assets)
1224   Объявляет — const FAssetData SkeletonAssetData(SkeletalMesh->GetSkeleton());
1225   Объявляет — const FString SkeletonPath = SkeletonAssetData.GetExportTextName();
1227   Объявляет — static const FName Tag("Skeleton");
1228   Перебор — for (const FAssetData& AssetData: Assets)
1230     Объявляет — const FString TagValue = AssetData.GetTagValueRef<FString>(Tag);
1231     Если (TagValue == SkeletonPath)
1233       Вызывает UE_LOGF(LogAnimation, Warning, "%ls references that skeleton.", *AssetData.GetExportTextName())
```

<a id="sym-676330"></a>

## USkeletonModifier::AddBone

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1239 · function

```
bool USkeletonModifier::AddBone(const FName InBoneName,const FName InParentName,const FTransform & InTransform)
```

AST · строки 1239–1248

```
1241 Если (InBoneName == NAME_None)
1243   Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier - Add: Cannot add bone with no name.")
1244   Возвращает false
1247 Возвращает AddBones({InBoneName}, {InParentName}, {InTransform})
```

<a id="sym-676331"></a>

## USkeletonModifier::AddBones

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1250 · function

```
bool USkeletonModifier::AddBones(const TArray<FName> & InBoneNames,const TArray<FName> & InParentNames,const TArray<FTransform> & InTransforms)
```

AST · строки 1250–1340

```
1253 Если (!IsReferenceSkeletonValid())
1255   Возвращает false
1258 Объявляет — const int32 NumBonesToAdd = InBoneNames.Num();
1259 Если (NumBonesToAdd == 0)
1261   Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier - Add: The provided bone names array is empty.")
1262   Возвращает false
1265 Операция — struct FBoneData { FMeshBoneInfo BoneInfo; int32 TransformOffset; }
1271 Объявляет — TArray<FBoneData> BonesToAdd;
1272 Вызывает BonesToAdd.Reserve(NumBonesToAdd)
1274 Объявляет — auto GetParentName = [&](int32 Index) { if (InBoneNames.Num() == InParentNames.Num()) { return InParentNames[Index]; } return InParentNames.IsEmpty() ? NAME_None : InParentNames[0]; };
1283 Объявляет — const int NumBonesBefore = ReferenceSkeleton->GetRawBoneNum();
1285 Цикл — for (int32 Index = 0; Index < NumBonesToAdd; Index++)
1287   Объявляет — const FName& BoneName = InBoneNames[Index];
1288   Если (ReferenceSkeleton->FindBoneIndex(InBoneNames[Index]) == INDEX_NONE)
1290     Объявляет — const FName ParentName = GetParentName(Index);
1293     Объявляет — int32 ParentIndex = ReferenceSkeleton->FindBoneIndex(ParentName);
1294     Если (ParentIndex == INDEX_NONE && Index > 0)
1297       Записывает в ParentIndex значение InBoneNames.IndexOfByKey(ParentName)
1299       Если (ParentIndex > INDEX_NONE && ParentIndex < Index)
1301         Обновляет ParentIndex операцией += с NumBonesBefore
1304     Объявляет — const FMeshBoneInfo NewBoneInfo(BoneName, BoneName.ToString(), ParentIndex);
1305     Вызывает BonesToAdd.Add({NewBoneInfo, Index})
1309 Если (BonesToAdd.IsEmpty())
1311   Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier - Add: None of the provided names is avalable to be added.")
1312   Возвращает false
1315 Объявляет — auto GetTransform = [&](int32 Index) { if (InBoneNames.Num() == InTransforms.Num()) { return InTransforms[Index]; } return InTransforms.IsEmpty() ? FTransform::Identity : InTransforms[0]; };
1326 Объявляет — static constexpr bool bAllowMultipleRoots = true;
1327 Объявляет — FReferenceSkeletonModifier Modifier(*ReferenceSkeleton, nullptr);
1328 Перебор — for (FBoneData& BoneData: BonesToAdd)
1330   Вызывает Modifier.Add(BoneData.BoneInfo, GetTransform(BoneData.TransformOffset), bAllowMultipleRoots)
1335 Вызывает TransformComposer->Invalidate(INDEX_NONE)
1339 Возвращает true
```

<a id="sym-676332"></a>

## USkeletonModifier::AddBones::__anon363127200c02

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1275 · function

```
USkeletonModifier::AddBones::__anon363127200c02(int32 Index)
```

Лямбда AST · строки 1275–1281

```
1274 Захват лямбды — [&]
1276 Если (InBoneNames.Num() == InParentNames.Num())
1278   Возвращает InParentNames[Index]
1280 Возвращает InParentNames.IsEmpty() ? NAME_None : InParentNames[0]
```

<a id="sym-676333"></a>

## USkeletonModifier::AddBones::__anon363127200d02

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1316 · function

```
USkeletonModifier::AddBones::__anon363127200d02(int32 Index)
```

Лямбда AST · строки 1316–1322

```
1315 Захват лямбды — [&]
1317 Если (InBoneNames.Num() == InTransforms.Num())
1319   Возвращает InTransforms[Index]
1321 Возвращает InTransforms.IsEmpty() ? FTransform::Identity : InTransforms[0]
```

<a id="sym-676334"></a>

## USkeletonModifier::MirrorBone

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1342 · function

```
bool USkeletonModifier::MirrorBone(const FName InBoneName,const FMirrorOptions & InOptions)
```

AST · строки 1342–1351

```
1344 Если (InBoneName == NAME_None)
1346   Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier - Mirror: Cannot mirror bone with no name.")
1347   Возвращает false
1350 Возвращает MirrorBones({InBoneName}, InOptions)
```

<a id="sym-676335"></a>

## USkeletonModifier::MirrorBones

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1353 · function

```
bool USkeletonModifier::MirrorBones(const TArray<FName> & InBonesName,const FMirrorOptions & InOptions)
```

AST · строки 1353–1397

```
1355 Если (!IsReferenceSkeletonValid())
1357   Возвращает false
1361 Объявляет — TArray<int32> BonesToMirror;
1361 Вызывает GetBonesToMirror(InBonesName, InOptions, BonesToMirror)
1363 Объявляет — const int32 NumBonesToMirror = BonesToMirror.Num();
1364 Если (NumBonesToMirror == 0)
1366   Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier - Mirror: None of the provided names has been found.")
1367   Возвращает false
1371 Объявляет — TArray<FName> MirroredNames;
1371 Вызывает GetMirroredNames(BonesToMirror, InOptions, MirroredNames)
1374 Объявляет — TArray<int32> MirroredBones;
1374 Вызывает GetMirroredBones(BonesToMirror, MirroredNames, MirroredBones)
1375 Если (MirroredBones.Num() != NumBonesToMirror)
1377   Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier - Mirror: Couldn't find mirrored bones.")
1378   Возвращает false
1382 Объявляет — TArray<FTransform> MirroredTransforms;
1382 Вызывает GetMirroredTransforms(BonesToMirror, MirroredBones, InOptions, MirroredTransforms)
1386 Объявляет — FReferenceSkeletonModifier Modifier(*ReferenceSkeleton, nullptr);
1387 Цикл — for (int32 Index = 0; Index < NumBonesToMirror; Index++)
1389   Вызывает Modifier.UpdateRefPoseTransform(MirroredBones[Index], MirroredTransforms[Index])
1394 Вызывает TransformComposer->Invalidate(INDEX_NONE)
1396 Возвращает true
```

<a id="sym-676336"></a>

## USkeletonModifier::GetBonesToMirror

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1399 · function

```
void USkeletonModifier::GetBonesToMirror(const TArray<FName> & InBonesName,const FMirrorOptions & InOptions,TArray<int32> & OutBonesToMirror) const
```

AST · строки 1399–1437

```
1402 Вызывает OutBonesToMirror.Reset()
1404 Объявляет — TSet<int32> IndicesToMirror;
1405 Объявляет — auto GetBonesToMirror = [&](const int32 BoneIndex, auto&& GetBonesToMirror2) -> void { if (BoneIndex == INDEX_NONE) { return; } IndicesToMirror.Add(BoneIndex); if (InOptions.bMirrorChildren) { TArray<int32> Children; ReferenceSkeleton->GetRawDirectChildBones(BoneIndex, Children); for (int32 ChildIndex: Children) { GetBonesToMirror2(ChildIndex, GetBonesToMirror2); } } };
1424 Перебор — for (const FName& BoneName: InBonesName)
1426   Вызывает GetBonesToMirror(ReferenceSkeleton->FindRawBoneIndex(BoneName), GetBonesToMirror)
1429 Объявляет — const int32 NumBonesToMirror = IndicesToMirror.Num();
1430 Если (NumBonesToMirror == 0)
1432   Завершает вызов без значения
1435 Вызывает IndicesToMirror.Sort([](const int32 Index0, const int32 Index1) {return Index0 < Index1;})
1436 Записывает в OutBonesToMirror значение IndicesToMirror.Array()
```

<a id="sym-676337"></a>

## USkeletonModifier::GetBonesToMirror::__anon363127200e02

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1406 · function

```
void USkeletonModifier::GetBonesToMirror::__anon363127200e02(const int32 BoneIndex, auto&& GetBonesToMirror2)
```

Лямбда AST · строки 1406–1422

```
1405 Захват лямбды — [&]
1407 Если (BoneIndex == INDEX_NONE)
1409   Завершает вызов без значения
1412 Вызывает IndicesToMirror.Add(BoneIndex)
1414 Если (InOptions.bMirrorChildren)
1416   Объявляет — TArray<int32> Children;
1416   Вызывает ReferenceSkeleton->GetRawDirectChildBones(BoneIndex, Children)
1417   Перебор — for (int32 ChildIndex: Children)
1419     Вызывает GetBonesToMirror2(ChildIndex, GetBonesToMirror2)
```

<a id="sym-676338"></a>

## USkeletonModifier::GetBonesToMirror::__anon363127200f02

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1435 · function

```
USkeletonModifier::GetBonesToMirror::__anon363127200f02(const int32 Index0, const int32 Index1)
```

Лямбда AST · строки 1435–1435

```
1435 Захват лямбды — []
1435 Возвращает Index0 < Index1
```

<a id="sym-676339"></a>

## USkeletonModifier::GetMirroredNames

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1439 · function

```
void USkeletonModifier::GetMirroredNames(const TArray<int32> & InBonesToMirror,const FMirrorOptions & InOptions,TArray<FName> & OutBonesName) const
```

AST · строки 1439–1517

```
1444 Вызывает OutBonesName.Reset()
1445 Если (InBonesToMirror.IsEmpty())
1447   Завершает вызов без значения
1450 Объявляет — const FName LeftFindRegex = *FString::Printf(TEXT("([^}]*)%s([^}]*)"), *InOptions.LeftString);
1451 Объявляет — const FName RightReplaceRegex = *FString::Printf(TEXT("$1%s$2"), *InOptions.RightString);
1453 Объявляет — const FName RightFindRegex = *FString::Printf(TEXT("([^}]*)%s([^}]*)"), *InOptions.RightString);
1454 Объявляет — const FName LeftReplaceRegex = *FString::Printf(TEXT("$1%s$2"), *InOptions.LeftString);
1456 Объявляет — const TArray MirrorFindReplaceExpressions({ FMirrorFindReplaceExpression(LeftFindRegex, RightReplaceRegex, EMirrorFindReplaceMethod::RegularExpression), FMirrorFindReplaceExpression(RightFindRegex, LeftReplaceRegex, EMirrorFindReplaceMethod::RegularExpression) });
1461 Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = ReferenceSkeleton->GetRawRefBoneInfo();
1463 Объявляет — const auto FindReplaceFromEnd = [](const FName& InBoneName, const FString& InFind, const FString& InReplace, FName& OutResult) { if (InBoneName.IsNone() || InFind.IsEmpty() || InReplace.IsEmpty()) { // Since replacing can not occur, result to NAME_None implying a new name should be generated OutResult = NAME_None; return true; } const FString BoneNameString = InBoneName.ToString(); const int32 ReplaceIndex = BoneNameString.Find(InFind, ESearchCase::CaseSensitive, ESearchDir::FromEnd); if (ReplaceIndex != INDEX_NONE) { FString ReplaceBoneName = BoneNameString; ReplaceBoneName.RemoveAt(ReplaceIndex, InFind.Len()); ReplaceBoneName.InsertAt(ReplaceIndex, InReplace); OutResult = *ReplaceBoneName; return true; } return false; };
1490 Вызывает OutBonesName.Reserve(InBonesToMirror.Num())
1491 Вызывает Algo::Transform(InBonesToMirror, OutBonesName, [&](const int32 BoneIndex) { const FName BoneName = BoneInfos[BoneIndex].Name; const FName MirrorName = [&BoneName, &InOptions, &FindReplaceFromEnd, &MirrorFindReplaceExpressions]() { // Try to replace with an exact match from end, and if successful prefer it over // UMirrorDataTable::GetMirrorName that does look ups from the front. // Still use UMirrorDataTable::GetMirrorName to support regular expressions. FName MirrorName; if (!FindReplaceFromEnd(BoneName, InOptions.LeftString, InOptions.RightString, MirrorName) && !FindReplaceFromEnd(BoneName, InOptions.RightString, InOptions.LeftString, MirrorName)) { MirrorName = UMirrorDataTable::GetMirrorName(BoneName, MirrorFindReplaceExpressions); } return MirrorName; }(); if (MirrorName.IsNone() || MirrorName == BoneName) { return GetUniqueName(BoneName, OutBonesName); } return MirrorName; })
```

<a id="sym-676340"></a>

## USkeletonModifier::GetMirroredNames::__anon363127201002

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1464 · function

```
USkeletonModifier::GetMirroredNames::__anon363127201002(const FName& InBoneName, const FString& InFind, const FString& InReplace, FName& OutResult)
```

Лямбда AST · строки 1464–1488

```
1463 Захват лямбды — []
1465 Если (InBoneName.IsNone() || InFind.IsEmpty() || InReplace.IsEmpty())
1470   Записывает в OutResult значение NAME_None
1471   Возвращает true
1474 Объявляет — const FString BoneNameString = InBoneName.ToString();
1476 Объявляет — const int32 ReplaceIndex = BoneNameString.Find(InFind, ESearchCase::CaseSensitive, ESearchDir::FromEnd);
1477 Если (ReplaceIndex != INDEX_NONE)
1479   Объявляет — FString ReplaceBoneName = BoneNameString;
1480   Вызывает ReplaceBoneName.RemoveAt(ReplaceIndex, InFind.Len())
1481   Вызывает ReplaceBoneName.InsertAt(ReplaceIndex, InReplace)
1483   Записывает в OutResult значение *ReplaceBoneName
1484   Возвращает true
1487 Возвращает false
```

<a id="sym-676341"></a>

## USkeletonModifier::GetMirroredNames::__anon363127201102

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1492 · function

```
USkeletonModifier::GetMirroredNames::__anon363127201102(const int32 BoneIndex)
```

Лямбда AST · строки 1492–1516

```
1491 Захват лямбды — [&]
1493 Объявляет — const FName BoneName = BoneInfos[BoneIndex].Name;
1495 Объявляет — const FName MirrorName = [&BoneName, &InOptions, &FindReplaceFromEnd, &MirrorFindReplaceExpressions]() { // Try to replace with an exact match from end, and if successful prefer it over // UMirrorDataTable::GetMirrorName that does look ups from the front. // Still use UMirrorDataTable::GetMirrorName to support regular expressions. FName MirrorName; if (!FindReplaceFromEnd(BoneName, InOptions.LeftString, InOptions.RightString, MirrorName) && !FindReplaceFromEnd(BoneName, InOptions.RightString, InOptions.LeftString, MirrorName)) { MirrorName = UMirrorDataTable::GetMirrorName(BoneName, MirrorFindReplaceExpressions); } return MirrorName; }();
1510 Если (MirrorName.IsNone() || MirrorName == BoneName)
1512   Возвращает GetUniqueName(BoneName, OutBonesName)
1515 Возвращает MirrorName
```

<a id="sym-676342"></a>

## USkeletonModifier::GetMirroredNames::__anon363127201102::__anon363127201202

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1496 · function

```
USkeletonModifier::GetMirroredNames::__anon363127201102::__anon363127201202()
```

Лямбда AST · строки 1496–1508

```
1495 Захват лямбды — [&BoneName, &InOptions, &FindReplaceFromEnd, &MirrorFindReplaceExpressions]
1500 Объявляет — FName MirrorName;
1501 Если (!FindReplaceFromEnd(BoneName, InOptions.LeftString, InOptions.RightString, MirrorName) && !FindReplaceFromEnd(BoneName, InOptions.RightString, InOptions.LeftString, MirrorName))
1504   Записывает в MirrorName значение UMirrorDataTable::GetMirrorName(BoneName, MirrorFindReplaceExpressions)
1507 Возвращает MirrorName
```

<a id="sym-676343"></a>

## USkeletonModifier::GetMirroredBones

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1519 · function

```
void USkeletonModifier::GetMirroredBones(const TArray<int32> & InBonesToMirror,const TArray<FName> & InMirroredNames,TArray<int32> & OutMirroredBones)
```

AST · строки 1519–1602

```
1522 Объявляет — const int32 NumBones = InBonesToMirror.Num();
1524 Вызывает OutMirroredBones.Reset()
1525 Если (InBonesToMirror.IsEmpty() || NumBones != InMirroredNames.Num())
1527   Завершает вызов без значения
1531 Объявляет — const TSet<FName> UniqueMirroredNames(InMirroredNames);
1532 Если (UniqueMirroredNames.Num() != NumBones)
1534   Завершает вызов без значения
1537 Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = ReferenceSkeleton->GetRawRefBoneInfo();
1538 Объявляет — const TArray<FTransform>& BoneTransforms = ReferenceSkeleton->GetRawRefBonePose();
1540 Объявляет — TArray<FName> BonesToAdd, ParentNames;
1541 Объявляет — TArray<FTransform> Transforms;
1543 Цикл — for (int32 Index = 0; Index < NumBones; Index++)
1545   Объявляет — const FName& MirroredName = InMirroredNames[Index];
1546   Объявляет — const int32 MirroredIndex = ReferenceSkeleton->FindRawBoneIndex(MirroredName);
1547   Если (MirroredIndex == INDEX_NONE)
1549     Объявляет — const int32 RefBoneIndex = InBonesToMirror[Index];
1552     Вызывает BonesToAdd.Add(MirroredName)
1555     Объявляет — int32 ParentIndex = BoneInfos[RefBoneIndex].ParentIndex;
1556     Объявляет — FName ParentName = NAME_None;
1557     Если (ParentIndex != INDEX_NONE)
1559       Записывает в ParentName значение BoneInfos[ParentIndex].Name
1561       Объявляет — const int32 ParentIndexInMirrored = InBonesToMirror.IndexOfByKey(ParentIndex);
1562       Если (ParentIndexInMirrored != INDEX_NONE)
1564         Записывает в ParentName значение InMirroredNames[ParentIndexInMirrored]
1567     Вызывает ParentNames.Add(ParentName)
1570     Вызывает Transforms.Add(BoneTransforms[RefBoneIndex])
1572   Иначе
1574     Вызывает OutMirroredBones.Add(MirroredIndex)
1578 Если (BonesToAdd.IsEmpty())
1580   Завершает вызов без значения
1584 Вызывает OutMirroredBones.Reset()
1585 Если (!AddBones(BonesToAdd, ParentNames, Transforms))
1587   Завершает вызов без значения
1590 Вызывает OutMirroredBones.Reserve(NumBones)
1591 Цикл — for (int32 Index = 0; Index < NumBones; Index++)
1593   Объявляет — const FName& MirroredName = InMirroredNames[Index];
1594   Объявляет — const int32 MirroredIndex = ReferenceSkeleton->FindRawBoneIndex(MirroredName);
1595   Если (MirroredIndex == INDEX_NONE)
1597     Вызывает OutMirroredBones.Reset()
1598     Завершает вызов без значения
1600   Вызывает OutMirroredBones.Add(MirroredIndex)
```

<a id="sym-676344"></a>

## USkeletonModifier::GetMirroredTransforms

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1604 · function

```
void USkeletonModifier::GetMirroredTransforms(const TArray<int32> & InBonesToMirror,const TArray<int32> & InMirroredBones,const FMirrorOptions & InOptions,TArray<FTransform> & OutMirroredTransforms) const
```

AST · строки 1604–1648

```
1608 Вызывает OutMirroredTransforms.Reset()
1610 Объявляет — const int32 NumBonesToMirror = InBonesToMirror.Num();
1611 Если (NumBonesToMirror == 0)
1613   Завершает вызов без значения
1616 Объявляет — TArray<int32> BonesAndBonesToMirror;
1617 Вызывает BonesAndBonesToMirror.Append(InBonesToMirror)
1618 Вызывает BonesAndBonesToMirror.Append(InMirroredBones)
1621 Объявляет — TArray<FTransform> MirroredGlobal;
1622 Вызывает MirroredGlobal.Reserve(NumBonesToMirror)
1623 Цикл — for (int32 Index = 0; Index < NumBonesToMirror; Index++)
1626   Объявляет — const int32 RefBoneIndex = InBonesToMirror[Index];
1627   Объявляет — const FTransform GlobalTransform = TransformComposer->GetGlobalTransform(RefBoneIndex);
1630   Объявляет — const FTransform MirroredGlobalTransform = InOptions.MirrorTransform(GlobalTransform);
1632   Вызывает MirroredGlobal.Add(MirroredGlobalTransform)
1636 Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = ReferenceSkeleton->GetRawRefBoneInfo();
1637 Вызывает OutMirroredTransforms.Reserve(NumBonesToMirror)
1638 Цикл — for (int32 Index = 0; Index < NumBonesToMirror; Index++)
1640   Объявляет — const int32 RefBoneIndex = InBonesToMirror[Index];
1641   Объявляет — const int32 RefParentIndex = BoneInfos[RefBoneIndex].ParentIndex;
1642   Объявляет — const int32 ParentMirroredIndex = InBonesToMirror.IndexOfByKey(RefParentIndex);
1643   Объявляет — const int32 ParentIndex = BoneInfos[InMirroredBones[Index]].ParentIndex;
1644   Объявляет — const FTransform& ParentGlobal = ParentMirroredIndex != INDEX_NONE ? MirroredGlobal[ParentMirroredIndex] : TransformComposer->GetGlobalTransform(ParentIndex);
1646   Вызывает OutMirroredTransforms.Add(MirroredGlobal[Index].GetRelativeTransform(ParentGlobal))
```

<a id="sym-676345"></a>

## USkeletonModifier::SetBoneTransform

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1654 · function

```
bool USkeletonModifier::SetBoneTransform(const FName InBoneName,const FTransform & InNewTransform,const bool bMoveChildren)
```

AST · строки 1654–1663

```
1656 Если (InBoneName == NAME_None)
1658   Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier - Move: Cannot move bone with no name.")
1659   Возвращает false
1662 Возвращает SetBonesTransforms({InBoneName}, {InNewTransform}, bMoveChildren)
```

<a id="sym-676346"></a>

## USkeletonModifier::SetBonesTransforms

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1665 · function

```
bool USkeletonModifier::SetBonesTransforms(const TArray<FName> & InBoneNames,const TArray<FTransform> & InNewTransforms,const bool bMoveChildren)
```

AST · строки 1665–1765

```
1668 Если (!IsReferenceSkeletonValid())
1670   Возвращает false
1673 Объявляет — const int32 NumBonesToMove = InBoneNames.Num();
1674 Если (NumBonesToMove == 0 || NumBonesToMove != InNewTransforms.Num())
1676   Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier - Move: Discrepancy between bones and transforms (%d / %d).", NumBonesToMove, InNewTransforms.Num())
1677   Возвращает false
1680 Объявляет — TArray<int32> BoneIndices, Offsets;
1681 Вызывает BoneIndices.Reserve(NumBonesToMove)
1682 Вызывает Offsets.Reserve(NumBonesToMove)
1684 Цикл — for (int32 Index = 0; Index < NumBonesToMove; Index++)
1686   Объявляет — const int32 BoneIndex = ReferenceSkeleton->FindRawBoneIndex(InBoneNames[Index]);
1687   Если (BoneIndex != INDEX_NONE)
1689     Вызывает BoneIndices.Add(BoneIndex)
1690     Вызывает Offsets.Add(Index)
1694 Если (BoneIndices.IsEmpty())
1696   Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier - Move: None of the provided bones has been found.")
1697   Возвращает false
1701 Объявляет — TArray<int32> ChildrenToFix;
1702 Объявляет — TArray<FTransform> GlobalTransforms;
1704 Если (!bMoveChildren)
1707   Цикл — for (int32 Index = 0; Index < BoneIndices.Num(); Index++)
1709     Объявляет — TArray<int32> Children;
1710     Вызывает ReferenceSkeleton->GetRawDirectChildBones(BoneIndices[Index], Children)
1711     Перебор — for (int32 ChildIndex: Children)
1713       Если (!BoneIndices.Contains(ChildIndex))
1715         Вызывает ChildrenToFix.Add(ChildIndex)
1721   Вызывает ChildrenToFix.Sort([](const int32 Index0, const int32 Index1) {return Index0 > Index1;} )
1722   Объявляет — const int32 NumChildren = ChildrenToFix.Num();
1725   Вызывает GlobalTransforms.AddUninitialized(NumChildren)
1727   Цикл — for (int32 Index = 0; Index < NumChildren; Index++)
1729     Записывает в GlobalTransforms[Index] значение TransformComposer->GetGlobalTransform(ChildrenToFix[Index])
1735 Объявляет — FReferenceSkeletonModifier Modifier(*ReferenceSkeleton, nullptr);
1736 Цикл — for (int32 Index = 0; Index < BoneIndices.Num(); Index++)
1738   Объявляет — FTransform NewTransform = InNewTransforms[Offsets[Index]];
1739   Вызывает NewTransform.NormalizeRotation()
1740   Вызывает Modifier.UpdateRefPoseTransform(BoneIndices[Index], NewTransform)
1743   Вызывает TransformComposer->Invalidate(BoneIndices[Index])
1746 Если (!bMoveChildren)
1748   Объявляет — const int32 NumChildren = ChildrenToFix.Num();
1749   Цикл — for (int32 Index = 0; Index < NumChildren; Index++)
1751     Объявляет — const int32 ChildrenIndex = ChildrenToFix[Index];
1752     Объявляет — const int32 ParentIndex = ReferenceSkeleton->GetRawParentIndex(ChildrenIndex);
1753     Объявляет — const FTransform& NewParentGlobal = TransformComposer->GetGlobalTransform(ParentIndex);
1754     Объявляет — FTransform NewLocal = GlobalTransforms[Index].GetRelativeTransform(NewParentGlobal);
1755     Вызывает NewLocal.NormalizeRotation()
1756     Вызывает Modifier.UpdateRefPoseTransform(ChildrenIndex, NewLocal)
1757     Вызывает TransformComposer->Invalidate(ChildrenIndex)
1764 Возвращает true
```

<a id="sym-676347"></a>

## USkeletonModifier::SetBonesTransforms::__anon363127201302

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1721 · function

```
USkeletonModifier::SetBonesTransforms::__anon363127201302(const int32 Index0, const int32 Index1)
```

Лямбда AST · строки 1721–1721

```
1721 Захват лямбды — []
1721 Возвращает Index0 > Index1
```

<a id="sym-676348"></a>

## USkeletonModifier::RemoveBone

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1767 · function

```
bool USkeletonModifier::RemoveBone(const FName InBoneName,const bool bRemoveChildren)
```

AST · строки 1767–1776

```
1769 Если (InBoneName == NAME_None)
1771   Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier - Remove: Cannot remove bone with no name.")
1772   Возвращает false
1775 Возвращает RemoveBones({InBoneName}, bRemoveChildren)
```

<a id="sym-676349"></a>

## USkeletonModifier::RemoveBones

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1778 · function

```
bool USkeletonModifier::RemoveBones(const TArray<FName> & InBoneNames,const bool bRemoveChildren)
```

AST · строки 1778–1851

```
1780 Если (!IsReferenceSkeletonValid())
1782   Возвращает false
1785 Если (InBoneNames.IsEmpty())
1787   Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier - Remove: No bone provided.")
1788   Возвращает false
1792 Объявляет — const TArray<FMeshBoneInfo> InfosBeforeRemoval = ReferenceSkeleton->GetRawRefBoneInfo();
1794 Объявляет — TArray<FName> BonesToRemove;
1795 Если (bRemoveChildren)
1797   Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = ReferenceSkeleton->GetRawRefBoneInfo();
1798   Объявляет — auto IsParentToBeRemoved = [&](const FName BoneName) { const int32 BoneIndex = ReferenceSkeleton->FindRawBoneIndex(BoneName); if (BoneIndex != INDEX_NONE) { int32 ParentIndex = BoneInfos[BoneIndex].ParentIndex; while (ParentIndex != INDEX_NONE) { if (InBoneNames.Contains(BoneInfos[ParentIndex].Name)) { return true; } ParentIndex = BoneInfos[ParentIndex].ParentIndex; } } return false; };
1816   Перебор — for (const FName& BoneName: InBoneNames)
1818     Если (!IsParentToBeRemoved(BoneName))
1820       Вызывает BonesToRemove.Add(BoneName)
1824 Иначе
1826   Записывает в BonesToRemove значение InBoneNames
1831 Объявляет — FReferenceSkeletonModifier Modifier(*ReferenceSkeleton, nullptr);
1832 Перебор — for (const FName& BoneName: BonesToRemove)
1834   Вызывает Modifier.Remove(BoneName, bRemoveChildren)
1838 Если (InfosBeforeRemoval.Num() == ReferenceSkeleton->GetRawRefBoneInfo().Num())
1840   Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier - Remove: No bone has been removed.")
1841   Возвращает false
1845 Вызывает TransformComposer->Invalidate(INDEX_NONE)
1848 Вызывает UpdateBoneTracker(InfosBeforeRemoval)
1850 Возвращает true
```

<a id="sym-676350"></a>

## USkeletonModifier::RemoveBones::__anon363127201402

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1799 · function

```
USkeletonModifier::RemoveBones::__anon363127201402(const FName BoneName)
```

Лямбда AST · строки 1799–1814

```
1798 Захват лямбды — [&]
1800 Объявляет — const int32 BoneIndex = ReferenceSkeleton->FindRawBoneIndex(BoneName);
1801 Если (BoneIndex != INDEX_NONE)
1803   Объявляет — int32 ParentIndex = BoneInfos[BoneIndex].ParentIndex;
1804   Цикл с условием — while (ParentIndex != INDEX_NONE)
1806     Если (InBoneNames.Contains(BoneInfos[ParentIndex].Name))
1808       Возвращает true
1810     Записывает в ParentIndex значение BoneInfos[ParentIndex].ParentIndex
1813 Возвращает false
```

<a id="sym-676351"></a>

## USkeletonModifier::RenameBone

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1853 · function

```
bool USkeletonModifier::RenameBone(const FName InOldBoneName,const FName InNewBoneName)
```

AST · строки 1853–1862

```
1855 Если (InOldBoneName == NAME_None || InNewBoneName == NAME_None || InNewBoneName == InOldBoneName)
1857   Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier - Rename: cannot rename %ls with %ls.", *InOldBoneName.ToString(), *InNewBoneName.ToString())
1858   Возвращает false
1861 Возвращает RenameBones({InOldBoneName}, {InNewBoneName})
```

<a id="sym-676352"></a>

## USkeletonModifier::RenameBones

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1864 · function

```
bool USkeletonModifier::RenameBones(const TArray<FName> & InOldBoneNames,const TArray<FName> & InNewBoneNames)
```

AST · строки 1864–1899

```
1866 Если (!IsReferenceSkeletonValid())
1868   Возвращает false
1871 Если (InOldBoneNames.IsEmpty() || InNewBoneNames.Num() != InOldBoneNames.Num())
1873   Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier - Rename: Discrepancy between old and new names (%d / %d).", InOldBoneNames.Num(), InNewBoneNames.Num())
1874   Возвращает false
1879 Объявляет — FReferenceSkeletonModifier Modifier(*ReferenceSkeleton, nullptr);
1881 Объявляет — TArray<FName> NewBoneNames;
1883 Объявляет — const int32 NumBonesToRename = InOldBoneNames.Num();
1884 Цикл — for (int32 Index = 0; Index < NumBonesToRename; ++Index)
1886   Объявляет — const FName& OldName = InOldBoneNames[Index];
1887   Объявляет — const FName NewName = GetUniqueName(InNewBoneNames[Index], NewBoneNames);
1888   Если (OldName != NAME_None && !OldName.IsEqual(NewName, ENameCase::CaseSensitive))
1890     Вызывает NewBoneNames.Add(NewName)
1891     Вызывает Modifier.Rename(OldName, NewName)
1898 Возвращает true
```

<a id="sym-676353"></a>

## USkeletonModifier::ParentBone

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1901 · function

```
bool USkeletonModifier::ParentBone(const FName InBoneName,const FName InParentName)
```

AST · строки 1901–1910

```
1903 Если (InBoneName == NAME_None)
1905   Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier - Parent: Cannot parent a bone with no name.")
1906   Возвращает false
1909 Возвращает ParentBones({InBoneName}, {InParentName})
```

<a id="sym-676354"></a>

## USkeletonModifier::ParentBones

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1912 · function

```
bool USkeletonModifier::ParentBones(const TArray<FName> & InBoneNames,const TArray<FName> & InParentNames)
```

AST · строки 1912–1964

```
1914 Если (!IsReferenceSkeletonValid())
1916   Возвращает false
1919 Если (InBoneNames.IsEmpty())
1921   Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier - Parent: No bone provided.")
1922   Возвращает false
1926 Объявляет — const TArray<FMeshBoneInfo> InfosBeforeParenting = ReferenceSkeleton->GetRawRefBoneInfo();
1930 Объявляет — auto GetParentName = [&](int32 Index) { if (InBoneNames.Num() == InParentNames.Num()) { return InParentNames[Index]; } return InParentNames.IsEmpty() ? NAME_None : InParentNames[0]; };
1939 Объявляет — static constexpr bool bAllowMultipleRoots = true;
1941 Объявляет — FReferenceSkeletonModifier Modifier(*ReferenceSkeleton, nullptr);
1942 Цикл — for (int32 Index = 0; Index < InBoneNames.Num(); ++Index)
1944   Объявляет — const int32 BoneIndex = ReferenceSkeleton->FindRawBoneIndex(InBoneNames[Index]);
1945   Если (BoneIndex != INDEX_NONE)
1947     Объявляет — const FName NewParentName = GetParentName(Index);
1950     Объявляет — const int32 NewIndex = Modifier.SetParent(InBoneNames[Index], NewParentName, bAllowMultipleRoots);
1951     Если (NewIndex > INDEX_NONE)
1954       Вызывает TransformComposer->Invalidate(INDEX_NONE)
1961 Вызывает UpdateBoneTracker(InfosBeforeParenting)
1963 Возвращает true
```

<a id="sym-676355"></a>

## USkeletonModifier::ParentBones::__anon363127201502

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1931 · function

```
USkeletonModifier::ParentBones::__anon363127201502(int32 Index)
```

Лямбда AST · строки 1931–1937

```
1930 Захват лямбды — [&]
1932 Если (InBoneNames.Num() == InParentNames.Num())
1934   Возвращает InParentNames[Index]
1936 Возвращает InParentNames.IsEmpty() ? NAME_None : InParentNames[0]
```

<a id="sym-676356"></a>

## USkeletonModifier::OrientBone

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1966 · function

```
bool USkeletonModifier::OrientBone(const FName InBoneName,const FOrientOptions & InOptions)
```

AST · строки 1966–1975

```
1968 Если (InBoneName == NAME_None)
1970   Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier - Orient: Cannot orient a bone with no name.")
1971   Возвращает false
1974 Возвращает OrientBones({InBoneName}, InOptions)
```

<a id="sym-676357"></a>

## USkeletonModifier::OrientBones

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 1977 · function

```
bool USkeletonModifier::OrientBones(const TArray<FName> & InBoneNames,const FOrientOptions & InOptions)
```

AST · строки 1977–2075

```
1979 Если (!IsReferenceSkeletonValid())
1981   Возвращает false
1984 Если (InBoneNames.IsEmpty())
1986   Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier - Orient: No bone provided.")
1987   Возвращает false
1991 Объявляет — TArray<int32> BonesToOrient;
1991 Вызывает GetBonesToOrient(InBoneNames, InOptions, BonesToOrient)
1992 Объявляет — const int32 NumBonesToOrient = BonesToOrient.Num();
1993 Если (NumBonesToOrient == 0)
1995   Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier - Orient: None of the provided names has been found.")
1996   Возвращает false
1999 Объявляет — auto GetAlignedTransform = [&](const int32 BoneIndex) -> FTransform { const FTransform& BoneGlobal = TransformComposer->GetGlobalTransform(BoneIndex); const int32 ParentIndex = BoneIndex != INDEX_NONE ? ReferenceSkeleton->GetRawParentIndex(BoneIndex) : INDEX_NONE; const FTransform& ParentGlobal = TransformComposer->GetGlobalTransform(ParentIndex); FVector Direction = (BoneGlobal.GetLocation() - ParentGlobal.GetLocation()).GetSafeNormal(); TArray<int32> Children; ReferenceSkeleton->GetRawDirectChildBones(BoneIndex, Children); if (InOptions.bOrientChildren && Children.Num() == 1) { const FTransform& ChildGlobal = TransformComposer->GetGlobalTransform(Children[0]); Direction = (ChildGlobal.GetLocation() - BoneGlobal.GetLocation()).GetSafeNormal(); } if (Direction.IsNearlyZero()) { return BoneGlobal; } // compute the secondary target based on the plane formed by the bones if needed if (InOptions.bUsePlaneAsSecondary) { const FVector SecondaryDirection = (BoneGlobal.GetLocation() - ParentGlobal.GetLocation()).GetSafeNormal(); if (!SecondaryDirection.IsNearlyZero()) { const bool bComputePlane = (FMath::Abs(FVector::DotProduct(Direction, SecondaryDirection)) - 1.0f) < KINDA_SMALL_NUMBER; if (bComputePlane) { // use the plane normal as the secondary target, otherwise use InOptions' SecondaryTarget FOrientOptions Options = InOptions; Options.SecondaryTarget = FVector::CrossProduct(Direction, SecondaryDirection); return Options.OrientTransform(Direction, BoneGlobal); } } } return InOptions.OrientTransform(Direction, BoneGlobal); };
2043 Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = ReferenceSkeleton->GetRawRefBoneInfo();
2045 Объявляет — TArray<FName> BonesToAlign;
2045 Вызывает BonesToAlign.Reserve(NumBonesToOrient)
2046 Объявляет — TArray<FTransform> OrientedGlobal;
2046 Вызывает OrientedGlobal.Reserve(NumBonesToOrient)
2047 Цикл — for (int32 Index = 0; Index < NumBonesToOrient; ++Index)
2049   Объявляет — const int32 BoneIndex = BonesToOrient[Index];
2050   Вызывает BonesToAlign.Add(BoneInfos[BoneIndex].Name)
2051   Вызывает OrientedGlobal.Add(GetAlignedTransform(BoneIndex))
2055 Объявляет — TArray<FTransform> Transforms;
2055 Вызывает Transforms.Reserve(NumBonesToOrient)
2056 Цикл — for (int32 Index = 0; Index < BonesToAlign.Num(); Index++)
2058   Объявляет — const FName& BoneName = BonesToAlign[Index];
2059   Объявляет — const int32 BoneIndex = ReferenceSkeleton->FindRawBoneIndex(BoneName);
2060   Объявляет — const int32 ParentIndex = BoneInfos[BoneIndex].ParentIndex;
2061   Объявляет — const int32 ParentOrientedIndex = ParentIndex != INDEX_NONE ? BonesToAlign.IndexOfByKey(BoneInfos[ParentIndex].Name) : INDEX_NONE;
2062   Объявляет — const FTransform& ParentGlobal = ParentOrientedIndex != INDEX_NONE ? OrientedGlobal[ParentOrientedIndex] : TransformComposer->GetGlobalTransform(ParentIndex);
2064   Вызывает Transforms.Add(OrientedGlobal[Index].GetRelativeTransform(ParentGlobal))
2067 Если (BonesToAlign.IsEmpty())
2069   Вызывает UE_LOGF(LogAnimation, Error, "Skeleton Modifier - Orient: No bone to orient.")
2070   Возвращает false
2073 Объявляет — static constexpr bool bMoveChildren = false;
2074 Возвращает SetBonesTransforms(BonesToAlign, Transforms, bMoveChildren)
```

<a id="sym-676358"></a>

## USkeletonModifier::OrientBones::__anon363127201602

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 2000 · function

```
FTransform USkeletonModifier::OrientBones::__anon363127201602(const int32 BoneIndex)
```

Лямбда AST · строки 2000–2041

```
1999 Захват лямбды — [&]
2001 Объявляет — const FTransform& BoneGlobal = TransformComposer->GetGlobalTransform(BoneIndex);
2003 Объявляет — const int32 ParentIndex = BoneIndex != INDEX_NONE ? ReferenceSkeleton->GetRawParentIndex(BoneIndex) : INDEX_NONE;
2005 Объявляет — const FTransform& ParentGlobal = TransformComposer->GetGlobalTransform(ParentIndex);
2006 Объявляет — FVector Direction = (BoneGlobal.GetLocation() - ParentGlobal.GetLocation()).GetSafeNormal();
2008 Объявляет — TArray<int32> Children;
2009 Вызывает ReferenceSkeleton->GetRawDirectChildBones(BoneIndex, Children)
2011 Если (InOptions.bOrientChildren && Children.Num() == 1)
2014   Объявляет — const FTransform& ChildGlobal = TransformComposer->GetGlobalTransform(Children[0]);
2015   Записывает в Direction значение (ChildGlobal.GetLocation() - BoneGlobal.GetLocation()).GetSafeNormal()
2018 Если (Direction.IsNearlyZero())
2020   Возвращает BoneGlobal
2024 Если (InOptions.bUsePlaneAsSecondary)
2026   Объявляет — const FVector SecondaryDirection = (BoneGlobal.GetLocation() - ParentGlobal.GetLocation()).GetSafeNormal();
2027   Если (!SecondaryDirection.IsNearlyZero())
2029     Объявляет — const bool bComputePlane = (FMath::Abs(FVector::DotProduct(Direction, SecondaryDirection)) - 1.0f) < KINDA_SMALL_NUMBER;
2030     Если (bComputePlane)
2033       Объявляет — FOrientOptions Options = InOptions;
2034       Записывает в Options.SecondaryTarget значение FVector::CrossProduct(Direction, SecondaryDirection)
2035       Возвращает Options.OrientTransform(Direction, BoneGlobal)
2040 Возвращает InOptions.OrientTransform(Direction, BoneGlobal)
```

<a id="sym-676359"></a>

## USkeletonModifier::GetBonesToOrient

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 2077 · function

```
void USkeletonModifier::GetBonesToOrient(const TArray<FName> & InBonesName,const FOrientOptions & InOptions,TArray<int32> & OutBonesToOrient) const
```

AST · строки 2077–2115

```
2080 Вызывает OutBonesToOrient.Reset()
2082 Объявляет — TSet<int32> IndicesToOrient;
2083 Объявляет — auto GetBonesToOrient = [&](const int32 BoneIndex, auto&& GetBonesToOrient2) -> void { if (BoneIndex == INDEX_NONE) { return; } IndicesToOrient.Add(BoneIndex); if (InOptions.bOrientChildren) { TArray<int32> Children; ReferenceSkeleton->GetRawDirectChildBones(BoneIndex, Children); for (int32 ChildIndex: Children) { GetBonesToOrient2(ChildIndex, GetBonesToOrient2); } } };
2102 Перебор — for (const FName& BoneName: InBonesName)
2104   Вызывает GetBonesToOrient(ReferenceSkeleton->FindRawBoneIndex(BoneName), GetBonesToOrient)
2107 Объявляет — const int32 NumBonesToOrient = IndicesToOrient.Num();
2108 Если (NumBonesToOrient == 0)
2110   Завершает вызов без значения
2113 Вызывает IndicesToOrient.Sort([](const int32 Index0, const int32 Index1) {return Index0 < Index1;})
2114 Записывает в OutBonesToOrient значение IndicesToOrient.Array()
```

<a id="sym-676360"></a>

## USkeletonModifier::GetBonesToOrient::__anon363127201702

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 2084 · function

```
void USkeletonModifier::GetBonesToOrient::__anon363127201702(const int32 BoneIndex, auto&& GetBonesToOrient2)
```

Лямбда AST · строки 2084–2100

```
2083 Захват лямбды — [&]
2085 Если (BoneIndex == INDEX_NONE)
2087   Завершает вызов без значения
2090 Вызывает IndicesToOrient.Add(BoneIndex)
2092 Если (InOptions.bOrientChildren)
2094   Объявляет — TArray<int32> Children;
2094   Вызывает ReferenceSkeleton->GetRawDirectChildBones(BoneIndex, Children)
2095   Перебор — for (int32 ChildIndex: Children)
2097     Вызывает GetBonesToOrient2(ChildIndex, GetBonesToOrient2)
```

<a id="sym-676361"></a>

## USkeletonModifier::GetBonesToOrient::__anon363127201802

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 2113 · function

```
USkeletonModifier::GetBonesToOrient::__anon363127201802(const int32 Index0, const int32 Index1)
```

Лямбда AST · строки 2113–2113

```
2113 Захват лямбды — []
2113 Возвращает Index0 < Index1
```

<a id="sym-676362"></a>

## USkeletonModifier::UpdateBoneTracker

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 2117 · function

```
void USkeletonModifier::UpdateBoneTracker(const TArray<FMeshBoneInfo> & InOtherInfos)
```

AST · строки 2117–2129

```
2119 Цикл — for (int32 Index = 0; Index < BoneIndexTracker.Num(); ++Index)
2121   Объявляет — const int32 IndexToTrack = BoneIndexTracker[Index];
2122   Если (IndexToTrack > INDEX_NONE)
2124     Вызывает check(InOtherInfos.IsValidIndex(IndexToTrack))
2125     Объявляет — const int32 NewIndex = ReferenceSkeleton->FindRawBoneIndex(InOtherInfos[IndexToTrack].Name);
2126     Записывает в BoneIndexTracker[Index] значение NewIndex
```

<a id="sym-676363"></a>

## USkeletonModifier::GetUniqueName

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 2131 · function

```
FName USkeletonModifier::GetUniqueName(const FName InBoneName,const TArray<FName> & InBoneNames) const
```

AST · строки 2131–2317

```
2133 Если (!ReferenceSkeleton || InBoneName == NAME_None)
2135   Возвращает NAME_None
2138 Объявляет — static constexpr TCHAR Underscore = '_';
2139 Объявляет — static constexpr TCHAR Hashtag = '#';
2141 Объявляет — int32 LastHashtag = INDEX_NONE, LastDigit = INDEX_NONE;
2143 Объявляет — FString InBoneNameStr = InBoneName.ToString();
2146 Вызывает InBoneNameStr.TrimStartAndEndInline()
2147 Объявляет — const int32 NameLength = InBoneNameStr.Len();
2150 Объявляет — auto SanitizedName = [&]() { bool bHasAnyGoodChar = false; for (int32 Index = 0; Index < NameLength; ++Index) { TCHAR& C = InBoneNameStr[Index]; const bool bIsAlphaOrUnderscore = FChar::IsAlpha(C) || (C == Underscore); const bool bIsDigit = FChar::IsDigit(C); if (bIsDigit) { LastDigit = Index; } const bool bIsHashtag = C == Hashtag; if (bIsHashtag) { LastHashtag = Index; } const bool bGoodChar = bIsAlphaOrUnderscore || bIsHashtag || bIsDigit; bHasAnyGoodChar |= bGoodChar; if (!bGoodChar) { C = Underscore; } } return bHasAnyGoodChar; };
2182 Объявляет — const bool bHasAnyGoodChar = SanitizedName();
2183 Если (!bHasAnyGoodChar)
2185   Возвращает NAME_None
2191 Объявляет — int32 EndPadding = LastHashtag != INDEX_NONE ? LastHashtag : LastDigit != INDEX_NONE ? LastDigit : INDEX_NONE;
2192 Объявляет — int32 StartPadding = EndPadding;
2193 Объявляет — FString PaddingStr;
2195 Если (EndPadding != INDEX_NONE)
2198   Объявляет — bool bIsHashtag = InBoneNameStr[StartPadding] == Hashtag, bIsDigit = FChar::IsDigit(InBoneNameStr[StartPadding]);
2200   Цикл с условием — while (StartPadding > INDEX_NONE && (bIsHashtag || bIsDigit))
2202     Операция — --StartPadding
2203     Если (StartPadding > INDEX_NONE)
2205       Записывает в bIsHashtag значение InBoneNameStr[StartPadding] == Hashtag
2206       Записывает в bIsDigit значение FChar::IsDigit(InBoneNameStr[StartPadding])
2211   Записывает в StartPadding значение StartPadding+1
2212   Записывает в EndPadding значение StartPadding
2214   Операция — bIsHashtag = InBoneNameStr[EndPadding] == Hashtag, bIsDigit = FChar::IsDigit(InBoneNameStr[EndPadding])
2216   Цикл с условием — while (EndPadding < NameLength && (bIsHashtag || bIsDigit))
2218     Операция — ++EndPadding
2219     Если (EndPadding < NameLength)
2221       Записывает в bIsHashtag значение InBoneNameStr[EndPadding] == Hashtag
2222       Записывает в bIsDigit значение FChar::IsDigit(InBoneNameStr[EndPadding])
2225   Обновляет EndPadding операцией -= с 1
2228   Если (EndPadding >= StartPadding)
2230     Записывает в PaddingStr значение InBoneNameStr.Mid(StartPadding, EndPadding-StartPadding+1)
2234   Объявляет — static constexpr TCHAR Zero = '0';
2235   Вызывает InBoneNameStr.ReplaceInline(&Hashtag, &Zero)
2236   Вызывает PaddingStr.ReplaceInline(&Hashtag, &Zero)
2240 Объявляет — FString Prefix = InBoneNameStr;
2241 Объявляет — FString Suffix;
2242 Объявляет — int32 CurrentIndex = 1;
2244 Если (StartPadding != INDEX_NONE)
2246   Записывает в CurrentIndex значение PaddingStr.IsEmpty() ? INDEX_NONE : FCString::Atoi(*PaddingStr)
2247   Если (CurrentIndex == 0)
2249     Записывает в PaddingStr[PaddingStr.Len()-1] значение '1'
2250     Записывает в CurrentIndex значение 1
2252   Записывает в Prefix значение InBoneNameStr.Left(StartPadding)
2253   Записывает в Suffix значение InBoneNameStr.RightChop(EndPadding+1)
2257 Объявляет — auto IsNameAvailable = [&](const FString& InNameStr) { const FName Name(*InNameStr); const int32 Index = ReferenceSkeleton->FindRawBoneIndex(Name); if (Index != INDEX_NONE) { if (!ReferenceSkeleton->GetBoneName(Index).IsEqual(Name, ENameCase::CaseSensitive)) { const bool bContainsByPredicate = InBoneNames.ContainsByPredicate([Name](const FName& BoneName) { return BoneName.IsEqual(Name, ENameCase::CaseSensitive); }); if (!bContainsByPredicate) { return true; } } return false; } if (InBoneNames.Contains(Name)) { return false; } return true; };
2289 Объявляет — FString OutBoneNameStr = Prefix + PaddingStr + Suffix;
2290 Цикл с условием — while (!IsNameAvailable(OutBoneNameStr))
2293   Объявляет — FString NewIncrement = PaddingStr.FromInt(CurrentIndex++);
2296   Объявляет — const int32 IncrementLen = PaddingStr.Len();
2297   Объявляет — const int32 NewIncrementLen = NewIncrement.Len();
2298   Если (NewIncrementLen < IncrementLen)
2300     Объявляет — int32 Index = 0;
2301     Цикл с условием — while (Index < NewIncrementLen)
2303       Записывает в PaddingStr[IncrementLen-1-Index] значение NewIncrement[NewIncrementLen-1-Index]
2304       Операция — Index++
2307   Иначе
2309     Записывает в PaddingStr значение NewIncrement
2313   Записывает в OutBoneNameStr значение Prefix + PaddingStr + Suffix
2316 Возвращает FName(*OutBoneNameStr)
```

<a id="sym-676364"></a>

## USkeletonModifier::GetUniqueName::__anon363127201902

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 2151 · function

```
USkeletonModifier::GetUniqueName::__anon363127201902()
```

Лямбда AST · строки 2151–2179

```
2150 Захват лямбды — [&]
2152 Объявляет — bool bHasAnyGoodChar = false;
2153 Цикл — for (int32 Index = 0; Index < NameLength; ++Index)
2155   Объявляет — TCHAR& C = InBoneNameStr[Index];
2157   Объявляет — const bool bIsAlphaOrUnderscore = FChar::IsAlpha(C) || (C == Underscore);
2159   Объявляет — const bool bIsDigit = FChar::IsDigit(C);
2160   Если (bIsDigit)
2162     Записывает в LastDigit значение Index
2165   Объявляет — const bool bIsHashtag = C == Hashtag;
2166   Если (bIsHashtag)
2168     Записывает в LastHashtag значение Index
2171   Объявляет — const bool bGoodChar = bIsAlphaOrUnderscore || bIsHashtag || bIsDigit;
2172   Обновляет bHasAnyGoodChar операцией |= с bGoodChar
2173   Если (!bGoodChar)
2175     Записывает в C значение Underscore
2178 Возвращает bHasAnyGoodChar
```

<a id="sym-676365"></a>

## USkeletonModifier::GetUniqueName::__anon363127201a02

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 2258 · function

```
USkeletonModifier::GetUniqueName::__anon363127201a02(const FString& InNameStr)
```

Лямбда AST · строки 2258–2286

```
2257 Захват лямбды — [&]
2259 Объявляет — const FName Name(*InNameStr);
2261 Объявляет — const int32 Index = ReferenceSkeleton->FindRawBoneIndex(Name);
2262 Если (Index != INDEX_NONE)
2264   Если (!ReferenceSkeleton->GetBoneName(Index).IsEqual(Name, ENameCase::CaseSensitive))
2266     Объявляет — const bool bContainsByPredicate = InBoneNames.ContainsByPredicate([Name](const FName& BoneName) { return BoneName.IsEqual(Name, ENameCase::CaseSensitive); });
2271     Если (!bContainsByPredicate)
2273       Возвращает true
2277   Возвращает false
2280 Если (InBoneNames.Contains(Name))
2282   Возвращает false
2285 Возвращает true
```

<a id="sym-676366"></a>

## USkeletonModifier::GetUniqueName::__anon363127201a02::__anon363127201b02

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 2267 · function

```
USkeletonModifier::GetUniqueName::__anon363127201a02::__anon363127201b02(const FName& BoneName)
```

Лямбда AST · строки 2267–2269

```
2266 Захват лямбды — [Name]
2268 Возвращает BoneName.IsEqual(Name, ENameCase::CaseSensitive)
```

<a id="sym-676367"></a>

## USkeletonModifier::GetReferenceSkeleton

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 2319 · function

```
const FReferenceSkeleton & USkeletonModifier::GetReferenceSkeleton() const
```

Границы Ctags · строки 2319–2323

```
2321 Объявляет — static const FReferenceSkeleton Dummy;
2322 Возвращает ReferenceSkeleton ? *ReferenceSkeleton.Get() : Dummy
```

<a id="sym-676368"></a>

## USkeletonModifier::GetBoneIndexTracker

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 2325 · function

```
const TArray<int32> & USkeletonModifier::GetBoneIndexTracker() const
```

Границы Ctags · строки 2325–2328

```
2327 Возвращает BoneIndexTracker
```

<a id="sym-676369"></a>

## USkeletonModifier::GetBoneTransform

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 2330 · function

```
FTransform USkeletonModifier::GetBoneTransform(const FName InBoneName,const bool bGlobal) const
```

AST · строки 2330–2337

```
2332 Если (!ReferenceSkeleton.IsValid())
2334   Возвращает FTransform::Identity
2336 Возвращает GetTransform(ReferenceSkeleton->FindRawBoneIndex(InBoneName), bGlobal)
```

<a id="sym-676370"></a>

## USkeletonModifier::GetParentName

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 2339 · function

```
FName USkeletonModifier::GetParentName(const FName InBoneName) const
```

AST · строки 2339–2354

```
2341 Если (!IsReferenceSkeletonValid())
2343   Возвращает NAME_None
2346 Объявляет — const int32 BoneIndex = ReferenceSkeleton->FindBoneIndex(InBoneName);
2347 Если (BoneIndex == INDEX_NONE)
2349   Возвращает NAME_None
2351 Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = ReferenceSkeleton->GetRawRefBoneInfo();
2352 Объявляет — const int32 ParentIndex = BoneInfos[BoneIndex].ParentIndex;
2353 Возвращает (ParentIndex > INDEX_NONE) ? BoneInfos[ParentIndex].Name : NAME_None
```

<a id="sym-676371"></a>

## USkeletonModifier::GetChildrenNames

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 2356 · function

```
TArray<FName> USkeletonModifier::GetChildrenNames(const FName InBoneName,const bool bRecursive) const
```

AST · строки 2356–2396

```
2358 Объявляет — TArray<FName> ChildrenNames;
2360 Если (!IsReferenceSkeletonValid())
2362   Возвращает ChildrenNames
2365 Объявляет — const int32 BoneIndex = ReferenceSkeleton->FindRawBoneIndex(InBoneName);
2366 Если (BoneIndex == INDEX_NONE)
2368   Возвращает ChildrenNames
2371 Объявляет — TArray<int32> ChildrenIndices;
2372 Если (bRecursive)
2374   Объявляет — auto GetChildren = [&](const int32 InBoneIndex, auto&& GetChildren) -> void { TArray<int32> Children; ReferenceSkeleton->GetRawDirectChildBones(InBoneIndex, Children); ChildrenIndices.Append(Children); for (int32 ChildIndex: Children) { GetChildren(ChildIndex, GetChildren); } };
2383   Вызывает GetChildren(BoneIndex, GetChildren)
2385 Иначе
2387   Вызывает ReferenceSkeleton->GetRawDirectChildBones(BoneIndex, ChildrenIndices)
2390 Вызывает ChildrenNames.Reserve(ChildrenIndices.Num())
2392 Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = ReferenceSkeleton->GetRawRefBoneInfo();
2393 Вызывает Algo::Transform(ChildrenIndices, ChildrenNames, [&BoneInfos](int32 BoneIndex) { return BoneInfos[BoneIndex].Name; })
2395 Возвращает ChildrenNames
```

<a id="sym-676372"></a>

## USkeletonModifier::GetChildrenNames::__anon363127201c02

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 2375 · function

```
void USkeletonModifier::GetChildrenNames::__anon363127201c02(const int32 InBoneIndex, auto&& GetChildren)
```

Лямбда AST · строки 2375–2382

```
2374 Захват лямбды — [&]
2376 Объявляет — TArray<int32> Children;
2376 Вызывает ReferenceSkeleton->GetRawDirectChildBones(InBoneIndex, Children)
2377 Вызывает ChildrenIndices.Append(Children)
2378 Перебор — for (int32 ChildIndex: Children)
2380   Вызывает GetChildren(ChildIndex, GetChildren)
```

<a id="sym-676373"></a>

## USkeletonModifier::GetChildrenNames::__anon363127201d02

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 2393 · function

```
USkeletonModifier::GetChildrenNames::__anon363127201d02(int32 BoneIndex)
```

Лямбда AST · строки 2393–2393

```
2393 Захват лямбды — [&BoneInfos]
2393 Возвращает BoneInfos[BoneIndex].Name
```

<a id="sym-676374"></a>

## USkeletonModifier::GetAllBoneNames

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 2398 · function

```
TArray<FName> USkeletonModifier::GetAllBoneNames() const
```

AST · строки 2398–2412

```
2400 Объявляет — TArray<FName> BoneNames;
2401 Если (!IsReferenceSkeletonValid())
2403   Возвращает BoneNames
2406 Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = ReferenceSkeleton->GetRawRefBoneInfo();
2407 Вызывает BoneNames.Reserve(BoneInfos.Num())
2409 Вызывает Algo::Transform(BoneInfos, BoneNames, [](const FMeshBoneInfo& BoneInfo) { return BoneInfo.Name; })
2411 Возвращает BoneNames
```

<a id="sym-676375"></a>

## USkeletonModifier::GetAllBoneNames::__anon363127201e02

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 2409 · function

```
USkeletonModifier::GetAllBoneNames::__anon363127201e02(const FMeshBoneInfo& BoneInfo)
```

Лямбда AST · строки 2409–2409

```
2409 Захват лямбды — []
2409 Возвращает BoneInfo.Name
```

<a id="sym-676376"></a>

## USkeletonModifier::GetTransform

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkeletonModifier.cpp, строка 2414 · function

```
const FTransform & USkeletonModifier::GetTransform(const int32 InBoneIndex,const bool bGlobal) const
```

Границы Ctags · строки 2414–2428

```
2416 Если (!ReferenceSkeleton.IsValid())
2418   Возвращает FTransform::Identity
2421 Если (bGlobal)
2423   Возвращает TransformComposer.IsValid() ? TransformComposer->GetGlobalTransform(InBoneIndex) : FTransform::Identity
2426 Объявляет — const TArray<FTransform>& LocalTransforms = ReferenceSkeleton->GetRawRefBonePose();
2427 Возвращает LocalTransforms.IsValidIndex(InBoneIndex) ? LocalTransforms[InBoneIndex] : FTransform::Identity
```

<a id="sym-676377"></a>

## USkinWeightModifier::SetSkeletalMesh

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkinWeightModifier.cpp, строка 14 · function

```
bool USkinWeightModifier::SetSkeletalMesh(USkeletalMesh * InMesh)
```

AST · строки 14–77

```
17 Вызывает Reset()
19 Ветка препроцессора — #if WITH_EDITORONLY_DATA
22   Если (!InMesh)
24     Вызывает UE_LOGF(LogAnimation, Error, "Skin Weight Modifier: No skeletal mesh supplied to load.")
25     Возвращает false
29   Если (InMesh->GetPathName().StartsWith(TEXT("/Engine/")))
31     Вызывает UE_LOGF(LogAnimation, Error, "Skin Weight Modifier: Cannot modify built-in engine asset.")
32     Возвращает false
36   Записывает в Mesh значение InMesh
39   Записывает в MeshDescription значение MakeUnique<FMeshDescription>()
40   Вызывает InMesh->CloneMeshDescription(LODIndex, *MeshDescription)
41   Если (MeshDescription->IsEmpty())
43     Вызывает UE_LOGF(LogAnimation, Error, "Skin Weight Modifier: mesh description is empty.")
44     Возвращает false
48   Объявляет — const FSkeletalMeshConstAttributes MeshAttribs(*MeshDescription);
49   Объявляет — const FSkinWeightsVertexAttributesConstRef VertexSkinWeights = MeshAttribs.GetVertexSkinWeights();
50   Объявляет — const int32 NumVertices = MeshDescription->Vertices().Num();
51   Вызывает Weights.SetNum(NumVertices)
52   Объявляет — const FReferenceSkeleton& RefSkeleton = Mesh->GetRefSkeleton();
53   Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; VertexIndex++)
55     Объявляет — const FVertexID VertexID(VertexIndex);
56     Объявляет — int32 InfluenceIndex = 0;
57     Перебор — for (UE::AnimationCore::FBoneWeight BoneWeight: VertexSkinWeights.Get(VertexID))
59       Объявляет — const int32 BoneIndex = BoneWeight.GetBoneIndex();
60       Объявляет — const FName BoneName = RefSkeleton.GetBoneName(BoneIndex);
61       Объявляет — const float Weight = BoneWeight.GetWeight();
62       Вызывает Weights[VertexIndex].Add(BoneName, Weight)
63       Операция — ++InfluenceIndex
66     Если (InfluenceIndex > MAX_TOTAL_INFLUENCES)
68       Вызывает UE_LOGF(LogAnimation, Warning, "Skin Weight Modifier: Supplied skeletal mesh has a vertex with too many influences.")
71   Возвращает true
73   Ветка препроцессора — #else
74     Вызывает ensureMsgf(false, TEXT("Skin Weight Modifier: is an editor only feature."))
75     Возвращает false
```

<a id="sym-676378"></a>

## USkinWeightModifier::CommitWeightsToSkeletalMesh

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkinWeightModifier.cpp, строка 79 · function

```
bool USkinWeightModifier::CommitWeightsToSkeletalMesh()
```

AST · строки 79–148

```
81 Если (!Mesh)
83   Вызывает UE_LOGF(LogAnimation, Warning, "Skin Weight Modifier: No mesh loaded. Cannot apply weights to skeletal mesh.")
84   Возвращает false
87 Ветка препроцессора — #if WITH_EDITORONLY_DATA
90   Объявляет — FSkeletalMeshAttributes MeshAttribs(*MeshDescription);
91   Объявляет — FSkinWeightsVertexAttributesRef VertexSkinWeights = MeshAttribs.GetVertexSkinWeights();
93   Объявляет — UE::AnimationCore::FBoneWeightsSettings Settings;
94   Вызывает Settings.SetNormalizeType(UE::AnimationCore::EBoneWeightNormalizeType::Always)
96   Объявляет — TArray<UE::AnimationCore::FBoneWeight> SourceBoneWeights;
97   Вызывает SourceBoneWeights.Reserve(UE::AnimationCore::MaxInlineBoneWeightCount)
99   Объявляет — const int32 NumVertices = MeshDescription->Vertices().Num();
100   Объявляет — const TArray<FName> AllBoneNames = GetAllBoneNames();
101   Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; VertexIndex++)
103     Вызывает SourceBoneWeights.Reset()
105     Объявляет — const TMap<FName, float>& VertexWeights = Weights[VertexIndex];
106     Если (VertexWeights.IsEmpty())
109       Объявляет — const FName RootName = Mesh->GetRefSkeleton().GetBoneName(0);
110       Объявляет — const int32 BoneIndex = AllBoneNames.IndexOfByKey(RootName);
111       Объявляет — constexpr float FullWeight = 1.0f;
112       Вызывает SourceBoneWeights.Add(UE::AnimationCore::FBoneWeight(BoneIndex, FullWeight))
114     Иначе
116       Перебор — for (const TTuple<FName, float>& SingleBoneWeight : VertexWeights)
118         Объявляет — const FName BoneName = SingleBoneWeight.Key;
119         Объявляет — const int32 BoneIndex = AllBoneNames.IndexOfByKey(BoneName);
120         Объявляет — const float Weight = SingleBoneWeight.Value;
121         Вызывает SourceBoneWeights.Add(UE::AnimationCore::FBoneWeight(BoneIndex, Weight))
125     Вызывает VertexSkinWeights.Set(FVertexID(VertexIndex), UE::AnimationCore::FBoneWeights::Create(SourceBoneWeights, Settings))
132   Вызывает FlushRenderingCommands()
135   Вызывает Mesh->ModifyMeshDescription(LODIndex)
136   Вызывает Mesh->CreateMeshDescription(LODIndex, MoveTemp(*MeshDescription))
137   Вызывает Mesh->CommitMeshDescription(LODIndex)
139   Вызывает Mesh->PostEditChange()
142   Возвращает true
144   Ветка препроцессора — #else
145     Вызывает ensureMsgf(false, TEXT("Skin Weight Modifier: is an editor only feature."))
146     Возвращает false
```

<a id="sym-676379"></a>

## USkinWeightModifier::GetVertexWeights

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkinWeightModifier.cpp, строка 150 · function

```
TMap<FName,float> USkinWeightModifier::GetVertexWeights(int32 VertexID)
```

AST · строки 150–159

```
152 Если (!Weights.IsValidIndex(VertexID))
154   Вызывает UE_LOGF(LogAnimation, Warning, "Skin Weight Modifier: Supplied vertex index is not valid for this mesh.")
155   Возвращает TMap<FName, float>()
158 Возвращает Weights[VertexID]
```

<a id="sym-676380"></a>

## USkinWeightModifier::SetVertexWeights

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkinWeightModifier.cpp, строка 161 · function

```
bool USkinWeightModifier::SetVertexWeights(const int32 VertexID,const TMap<FName,float> & InWeights,const bool bReplaceAll)
```

AST · строки 161–194

```
166 Если (!Mesh)
168   Вызывает UE_LOGF(LogAnimation, Warning, "Skin Weight Modifier: No mesh loaded. Cannot set weights.")
169   Возвращает false
172 Если (!Weights.IsValidIndex(VertexID))
174   Вызывает UE_LOGF(LogAnimation, Warning, "Skin Weight Modifier: Supplied vertex index is not valid on this mesh. Cannot set weights.")
175   Возвращает false
178 Объявляет — TMap<FName, float>& VertexWeights = Weights[VertexID];
179 Если (bReplaceAll)
182   Записывает в VertexWeights значение InWeights
184 Иначе
187   Перебор — for (const TTuple<FName, float>& InWeight : InWeights)
189     Записывает в VertexWeights.FindOrAdd(InWeight.Key) значение InWeight.Value
193 Возвращает true
```

<a id="sym-676381"></a>

## USkinWeightModifier::NormalizeVertexWeights

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkinWeightModifier.cpp, строка 196 · function

```
bool USkinWeightModifier::NormalizeVertexWeights(const int32 VertexID)
```

AST · строки 196–211

```
198 Если (!Mesh)
200   Вызывает UE_LOGF(LogAnimation, Warning, "Skin Weight Modifier: No mesh loaded. Cannot normalize weights.")
201   Возвращает false
204 Если (!Weights.IsValidIndex(VertexID))
206   Вызывает UE_LOGF(LogAnimation, Warning, "Skin Weight Modifier: Supplied vertex ID was invalid. Cannot normalize vertex weights.")
207   Возвращает false
210 Возвращает NormalizeVertexInternal(VertexID)
```

<a id="sym-676382"></a>

## USkinWeightModifier::NormalizeAllWeights

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkinWeightModifier.cpp, строка 213 · function

```
bool USkinWeightModifier::NormalizeAllWeights()
```

AST · строки 213–228

```
215 Если (!(Mesh && MeshDescription))
217   Вызывает UE_LOGF(LogAnimation, Warning, "Skin Weight Modifier: No mesh loaded. Cannot normalize weights.")
218   Возвращает false
221 Объявляет — const int32 NumVertices = MeshDescription->Vertices().Num();
222 Цикл — for (int32 VertexID=0; VertexID<NumVertices; ++VertexID)
224   Вызывает NormalizeVertexInternal(VertexID)
227 Возвращает true
```

<a id="sym-676383"></a>

## USkinWeightModifier::EnforceMaxInfluences

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkinWeightModifier.cpp, строка 230 · function

```
bool USkinWeightModifier::EnforceMaxInfluences(const int32 MaxInfluences)
```

AST · строки 230–251

```
232 Если (!MeshDescription)
234   Вызывает UE_LOGF(LogAnimation, Warning, "Skin Weight Modifier: No mesh loaded. Cannot enforce max influences.")
235   Возвращает false
238 Объявляет — int32 Max = MaxInfluences;
239 Если (Max < 0)
241   Записывает в Max значение UE::AnimationCore::MaxInlineBoneWeightCount
244 Объявляет — const int32 NumVertices = MeshDescription->Vertices().Num();
245 Цикл — for (int32 VertexID=0; VertexID<NumVertices; ++VertexID)
247   Вызывает EnforceMaxInfluenceInternal(VertexID, Max)
250 Возвращает true
```

<a id="sym-676384"></a>

## USkinWeightModifier::PruneVertexWeights

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkinWeightModifier.cpp, строка 253 · function

```
bool USkinWeightModifier::PruneVertexWeights(const int32 VertexID,const float WeightThreshold)
```

AST · строки 253–270

```
255 Если (!Mesh)
257   Вызывает UE_LOGF(LogAnimation, Warning, "Skin Weight Modifier: No mesh loaded. Cannot prune weights.")
258   Возвращает false
261 Если (!Weights.IsValidIndex(VertexID))
263   Вызывает UE_LOGF(LogAnimation, Warning, "Skin Weight Modifier: Supplied vertex ID was invalid. Cannot prune weights.")
264   Возвращает false
267 Вызывает PruneVertexWeightInternal(VertexID, WeightThreshold)
269 Возвращает true
```

<a id="sym-676385"></a>

## USkinWeightModifier::PruneAllWeights

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkinWeightModifier.cpp, строка 272 · function

```
bool USkinWeightModifier::PruneAllWeights(const float WeightThreshold)
```

AST · строки 272–287

```
274 Если (!Mesh)
276   Вызывает UE_LOGF(LogAnimation, Warning, "Skin Weight Modifier: No mesh loaded. Cannot prune weights.")
277   Возвращает false
280 Объявляет — const int32 NumVertices = MeshDescription->Vertices().Num();
281 Цикл — for (int32 i=0; i<NumVertices; ++i)
283   Вызывает PruneVertexWeightInternal(i, WeightThreshold)
286 Возвращает true
```

<a id="sym-676386"></a>

## USkinWeightModifier::GetNumVertices

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkinWeightModifier.cpp, строка 289 · function

```
int32 USkinWeightModifier::GetNumVertices()
```

AST · строки 289–298

```
291 Если (!MeshDescription)
293   Вызывает UE_LOGF(LogAnimation, Warning, "Skin Weight Modifier: No mesh loaded. Cannot get vertex count.")
294   Возвращает INDEX_NONE
297 Возвращает MeshDescription->Vertices().Num()
```

<a id="sym-676387"></a>

## USkinWeightModifier::GetAllBoneNames

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkinWeightModifier.cpp, строка 300 · function

```
TArray<FName> USkinWeightModifier::GetAllBoneNames()
```

AST · строки 300–316

```
302 Если (!Mesh)
304   Вызывает UE_LOGF(LogAnimation, Warning, "Skin Weight Modifier: No mesh loaded. Cannot get bones.")
305   Возвращает TArray<FName>()
308 Объявляет — const FReferenceSkeleton& RefSkeleton = Mesh->GetRefSkeleton();
309 Объявляет — const int32 NumBones = RefSkeleton.GetNum();
310 Объявляет — TArray<FName> AllBoneNames;
311 Цикл — for (int32 i=0; i<NumBones; ++i)
313   Вызывает AllBoneNames.Add(RefSkeleton.GetBoneName(i))
315 Возвращает AllBoneNames
```

<a id="sym-676388"></a>

## USkinWeightModifier::NormalizeVertexInternal

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkinWeightModifier.cpp, строка 318 · function

```
bool USkinWeightModifier::NormalizeVertexInternal(const int32 VertexID)
```

AST · строки 318–357

```
321 Объявляет — TMap<FName, float>& VertexWeights = Weights[VertexID];
322 Если (VertexWeights.IsEmpty())
324   Объявляет — const FName RootBone = Mesh->GetRefSkeleton().GetBoneName(0);
325   Вызывает VertexWeights.Add(RootBone, 1.f)
326   Вызывает UE_LOGF(LogAnimation, Warning, "Skin Weight Modifier: Supplied vertex did not have any bone influences. Applied all weight to root bone.")
327   Возвращает true
331 Объявляет — float TotalWeight = 0.f;
332 Перебор — for (const TTuple<FName, float>& Weight : VertexWeights)
334   Обновляет TotalWeight операцией += с Weight.Value
338 Если (TotalWeight <= KINDA_SMALL_NUMBER)
341   Объявляет — const float SplitWeight = 1.f / VertexWeights.Num();
342   Перебор — for (TTuple<FName, float>& Weight : VertexWeights)
344     Записывает в Weight.Value значение SplitWeight
346   Вызывает UE_LOGF(LogAnimation, Warning, "Skin Weight Modifier: Supplied vertex had near zero total weight.")
347   Возвращает true
351 Перебор — for (TTuple<FName, float>& Weight : VertexWeights)
353   Обновляет Weight.Value операцией /= с TotalWeight
356 Возвращает true
```

<a id="sym-676389"></a>

## USkinWeightModifier::EnforceMaxInfluenceInternal

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkinWeightModifier.cpp, строка 359 · function

```
void USkinWeightModifier::EnforceMaxInfluenceInternal(const int32 VertexID,const int32 Max)
```

AST · строки 359–388

```
362 Объявляет — TMap<FName, float>& VertexWeights = Weights[VertexID];
365 Если (VertexWeights.Num() <= Max)
367   Завершает вызов без значения
371 Цикл с условием — while(VertexWeights.Num() > Max)
373   Объявляет — FName SmallestInfName = NAME_None;
374   Объявляет — float SmallestInf = TNumericLimits<float>::Max();
375   Перебор — for (const TTuple<FName, float> Weight : VertexWeights)
377     Если (Weight.Value <= SmallestInf)
379       Записывает в SmallestInf значение Weight.Value
380       Записывает в SmallestInfName значение Weight.Key
384   Вызывает VertexWeights.Remove(SmallestInfName)
387 Вызывает NormalizeVertexInternal(VertexID)
```

<a id="sym-676390"></a>

## USkinWeightModifier::PruneVertexWeightInternal

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkinWeightModifier.cpp, строка 390 · function

```
bool USkinWeightModifier::PruneVertexWeightInternal(const int32 VertexID,const float WeightThreshold)
```

AST · строки 390–409

```
393 Объявляет — TMap<FName, float>& VertexWeights = Weights[VertexID];
394 Объявляет — TArray<FName> InfluencesToPrune;
395 Перебор — for (const TTuple<FName, float>& Weight : VertexWeights)
397   Если (Weight.Value < WeightThreshold)
399     Вызывает InfluencesToPrune.Add(Weight.Key)
403 Перебор — for (const FName InfluenceToPrune : InfluencesToPrune)
405   Вызывает VertexWeights.Remove(InfluenceToPrune)
408 Возвращает true
```

<a id="sym-676391"></a>

## USkinWeightModifier::Reset

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Private/SkinWeightModifier.cpp, строка 411 · function

```
void USkinWeightModifier::Reset()
```

AST · строки 411–416

```
413 Записывает в Mesh значение nullptr
414 Вызывает MeshDescription.Reset()
415 Вызывает Weights.Reset()
```

<a id="sym-676392"></a>

## FSkeletalMeshModifiersModule::StartupModule

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletalMeshModifiersModule.h, строка 12 · prototype

```
void FSkeletalMeshModifiersModule::StartupModule()
```

[Разбор связанной реализации](symbols-0677.md#sym-676269)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-676393"></a>

## FSkeletalMeshModifiersModule::ShutdownModule

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletalMeshModifiersModule.h, строка 13 · prototype

```
void FSkeletalMeshModifiersModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0677.md#sym-676270)

<a id="sym-676394"></a>

## SkeletonClipboard::CopyToClipboard

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonClipboard.h, строка 22 · prototype

```
void SkeletonClipboard::CopyToClipboard(const USkeletonModifier & InModifier,const TArray<FName> & InBonesToCopy)
```

[Разбор связанной реализации](symbols-0677.md#sym-676271)

Комментарий исходника

```
DEPRECATED 5.8, instead use CopyBonesToClipboard
```

<a id="sym-676395"></a>

## SkeletonClipboard::CopyBonesToClipboard

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonClipboard.h, строка 32 · prototype

```
void SkeletonClipboard::CopyBonesToClipboard(const USkeletonModifier & InModifier,const TArray<FName> & InBonesToCopy)
```

[Разбор связанной реализации](symbols-0677.md#sym-676272)

Комментарий исходника

```
Copies InBonesToCopy data (name, parent, transform) into the clipboard. Also copies children of these bones.

@param InModifier				The skeleton modifier that provides the skeleton and the bones to copy.
@param InBonesToCopy				The bones which are copied
```

<a id="sym-676396"></a>

## SkeletonClipboard::PasteFromClipboard

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonClipboard.h, строка 38 · prototype

```
TArray<FName> SkeletonClipboard::PasteFromClipboard(USkeletonModifier & InOutModifier,const FName & InDefaultParent)
```

[Разбор связанной реализации](symbols-0677.md#sym-676277)

Комментарий исходника

```
DEPRECATED 5.8, instead use PasteBonesFromClipboard
```

<a id="sym-676397"></a>

## SkeletonClipboard::PasteBonesFromClipboard

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonClipboard.h, строка 49 · prototype

```
TArray<FName> SkeletonClipboard::PasteBonesFromClipboard(USkeletonModifier & InOutModifier,const FName & InDefaultParent,const bool bUsingGlobalTransforms)
```

[Разбор связанной реализации](symbols-0677.md#sym-676278)

Комментарий исходника

```
Paste new bones from the clipboard InBonesToCopy data (name, parent, transform) into the InOutModifier.

@param InOutModifier				The skeleton modifier that provides the skeleton to which the bones are pasted
@param InDefaultParent			The parent to which bones are pasted
@param bUsingGlobalTransforms	If true, pastes global transforms
```

<a id="sym-676398"></a>

## SkeletonClipboard::ClipboardDuplicateBones

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonClipboard.h, строка 60 · prototype

```
TArray<FName> SkeletonClipboard::ClipboardDuplicateBones(USkeletonModifier & InOutModifier,const TArray<FName> & InBonesToDuplicate)
```

[Разбор связанной реализации](symbols-0677.md#sym-676280)

Комментарий исходника

```
Duplicates InBonesToCopy data (name, parent, transform) using the clipboard. Also duplicates children of these bones.

@param InOutModifier				The skeleton modifier that provides the skeleton and the bones to duplicate.
@param InBonesToDuplicate		The bones that are being duplicated
```

<a id="sym-676399"></a>

## SkeletonClipboard::CopyBoneTransformsToClipboard

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonClipboard.h, строка 71 · prototype

```
void SkeletonClipboard::CopyBoneTransformsToClipboard(const USkeletonModifier & InModifier,TArray<FName> InBonesToCopy)
```

[Разбор связанной реализации](symbols-0677.md#sym-676284)

Комментарий исходника

```
Copies transforms of InBonesToCopy into the clipboard. 
Hierarchy info & transforms are retrieved via the InModifier.

@param InModifier				The skeleton modifier that provides the skeleton and the bones from which transforms are copied.
@param InBonesToCopy				The bones from which transforms are copied
```

<a id="sym-676400"></a>

## SkeletonClipboard::ENUM_CLASS_FLAGS

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonClipboard.h, строка 82 · prototype

```
SkeletonClipboard::ENUM_CLASS_FLAGS(EPasteBoneTransformsFromClipboardFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-676401"></a>

## SkeletonClipboard::PasteBoneTransformsFromClipboard

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonClipboard.h, строка 92 · prototype

```
TArray<FName> SkeletonClipboard::PasteBoneTransformsFromClipboard(USkeletonModifier & InOutModifier,TArray<FName> InCandidateBoneNames,const EPasteBoneTransformsFromClipboardFlags Flags)
```

[Разбор связанной реализации](symbols-0677.md#sym-676286)

Комментарий исходника

```
Paste transforms from the clipboard data into the InOutModifier.

@param InOutModifier				The skeleton modifier that provides the skeleton and the bones to which transforms are pasted.
@param InCandidateBoneNames		Bones where the transforms should be pasted, not necessarily considered
@param Flags						Flags to define how bone transforms should be pasted
@return							The bones that were affected by the paste action
```

<a id="sym-676402"></a>

## SkeletonClipboard::IsClipboardValid

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonClipboard.h, строка 99 · prototype

```
bool SkeletonClipboard::IsClipboardValid()
```

[Разбор связанной реализации](symbols-0677.md#sym-676290)

Комментарий исходника

```
DEPRECATED 5.8, instead use IsBoneClipboardValid and IsBoneTransformClipboardValid
```

<a id="sym-676403"></a>

## SkeletonClipboard::IsBoneClipboardValid

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonClipboard.h, строка 104 · prototype

```
bool SkeletonClipboard::IsBoneClipboardValid()
```

[Разбор связанной реализации](symbols-0677.md#sym-676291)

Комментарий исходника

```
Checks whether bone clipboard data is valid.
```

<a id="sym-676404"></a>

## SkeletonClipboard::IsBoneTransformClipboardValid

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonClipboard.h, строка 109 · prototype

```
bool SkeletonClipboard::IsBoneTransformClipboardValid()
```

[Разбор связанной реализации](symbols-0677.md#sym-676292)

Комментарий исходника

```
Checks whether bone transform clipboard data is valid.
```

<a id="sym-676405"></a>

## FBoneClipboardData::FBoneClipboardData

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonClipboard.h, строка 118 · prototype

```
GENERATED_USTRUCT_BODY () FBoneClipboardData::FBoneClipboardData()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676406"></a>

## FBoneClipboardData::FBoneClipboardData

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonClipboard.h, строка 122 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FBoneClipboardData::FBoneClipboardData(const FBoneClipboardData &)
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676407"></a>

## FBoneClipboardData::FBoneClipboardData

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonClipboard.h, строка 123 · prototype

```
FBoneClipboardData::FBoneClipboardData(FBoneClipboardData &&)
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676408"></a>

## FBoneClipboardData::operator =

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonClipboard.h, строка 124 · prototype

```
FBoneClipboardData & FBoneClipboardData::operator =(const FBoneClipboardData &)
```

Явное объявление · строки 124–124

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-676409"></a>

## FBoneClipboardData::operator =

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonClipboard.h, строка 125 · prototype

```
FBoneClipboardData & FBoneClipboardData::operator =(FBoneClipboardData &&)
```

Явное объявление · строки 125–125

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-676410"></a>

## FHierarchyClipboardData::GENERATED_USTRUCT_BODY

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonClipboard.h, строка 156 · prototype

```
FHierarchyClipboardData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-676411"></a>

## FMirrorOptions::GENERATED_USTRUCT_BODY

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 62 · prototype

```
FMirrorOptions::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-676412"></a>

## FMirrorOptions::MirrorTransform

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 79 · prototype

```
UE_API FTransform FMirrorOptions::MirrorTransform(const FTransform & InGlobalTransform) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676299)

<a id="sym-676413"></a>

## FMirrorOptions::MirrorVector

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 80 · prototype

```
UE_API FVector FMirrorOptions::MirrorVector(const FVector & InVector) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676300)

<a id="sym-676414"></a>

## FOrientOptions::GENERATED_USTRUCT_BODY

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 102 · prototype

```
FOrientOptions::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-676415"></a>

## FOrientOptions::OrientTransform

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 119 · prototype

```
UE_API FTransform FOrientOptions::OrientTransform(const FVector & InPrimaryTarget,const FTransform & InTransform) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676301)

<a id="sym-676416"></a>

## USkeletonModifier::SetSkeletalMesh

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 134 · prototype

```
UE_API bool USkeletonModifier::SetSkeletalMesh(USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-0677.md#sym-676305)

<a id="sym-676417"></a>

## USkeletonModifier::CommitSkeletonToSkeletalMesh

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 141 · prototype

```
UE_API bool USkeletonModifier::CommitSkeletonToSkeletalMesh()
```

[Разбор связанной реализации](symbols-0677.md#sym-676321)

Комментарий исходника

```
Applies the skeleton modifications to the skeletal mesh.
@return true if commit succeeded.
```

<a id="sym-676418"></a>

## USkeletonModifier::SetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 144 · prototype

```
UE_API bool USkeletonModifier::SetDynamicMesh(UDynamicMesh * InDynamicMesh)
```

[Разбор связанной реализации](symbols-0677.md#sym-676306)

<a id="sym-676419"></a>

## USkeletonModifier::SetReferenceSkeleton

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 146 · prototype

```
UE_API bool USkeletonModifier::SetReferenceSkeleton(const FReferenceSkeleton & InReferenceSkeleton)
```

[Разбор связанной реализации](symbols-0677.md#sym-676307)

<a id="sym-676420"></a>

## USkeletonModifier::SetReadOnly

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 148 · prototype

```
UE_API void USkeletonModifier::SetReadOnly(bool bInReadOnly)
```

[Разбор связанной реализации](symbols-0677.md#sym-676308)

<a id="sym-676421"></a>

## USkeletonModifier::IsReadOnly

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 149 · prototype

```
UE_API bool USkeletonModifier::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676309)

<a id="sym-676422"></a>

## USkeletonModifier::CommitSkeletonToDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 155 · prototype

```
UE_API bool USkeletonModifier::CommitSkeletonToDynamicMesh()
```

[Разбор связанной реализации](symbols-0677.md#sym-676310)

Комментарий исходника

```
Applies the skeleton modifications to the dynamic mesh.
@return true if commit succeeded.
```

<a id="sym-676423"></a>

## USkeletonModifier::AddBone

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 165 · prototype

```
UE_API bool USkeletonModifier::AddBone(const FName InBoneName,const FName InParentName,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0677.md#sym-676330)

Комментарий исходника

```
Creates a new bone in the skeleton hierarchy at desired transform
 @param InBoneName The new bone's name.
 @param InParentName The new bone parent's name. 
 @param InTransform The default local transform in the parent space.
 @return \c true if the operation succeeded, false otherwise.
```

<a id="sym-676424"></a>

## USkeletonModifier::AddBones

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 167 · prototype

```
UE_API bool USkeletonModifier::AddBones(const TArray<FName> & InBonesName,const TArray<FName> & InParentsName,const TArray<FTransform> & InTransforms)
```

[Разбор связанной реализации](symbols-0677.md#sym-676331)

<a id="sym-676425"></a>

## USkeletonModifier::MirrorBone

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 175 · prototype

```
UE_API bool USkeletonModifier::MirrorBone(const FName InBoneName,const FMirrorOptions & InOptions=FMirrorOptions ())
```

[Разбор связанной реализации](symbols-0677.md#sym-676334)

Комментарий исходника

```
Mirror bones
 @param InBoneName The new bone's name.
 @param InOptions The mirroring options
 @return \c true if the operation succeeded, false otherwise.
```

<a id="sym-676426"></a>

## USkeletonModifier::MirrorBones

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 177 · prototype

```
UE_API bool USkeletonModifier::MirrorBones(const TArray<FName> & InBonesName,const FMirrorOptions & InOptions=FMirrorOptions ())
```

[Разбор связанной реализации](symbols-0677.md#sym-676335)

<a id="sym-676427"></a>

## USkeletonModifier::SetBoneTransform

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 186 · prototype

```
UE_API bool USkeletonModifier::SetBoneTransform(const FName InBoneName,const FTransform & InNewTransform,const bool bMoveChildren)
```

[Разбор связанной реализации](symbols-0677.md#sym-676345)

Комментарий исходника

```
Sets the bone the desired local transform
 @param InBoneName The new bone's name that needs to be moved.
 @param InNewTransform The new local transform in the bone's parent space.
 @param bMoveChildren Propagate new transform to children
 @return \c true if the operation succeeded, false otherwise.
```

<a id="sym-676428"></a>

## USkeletonModifier::SetBonesTransforms

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 188 · prototype

```
UE_API bool USkeletonModifier::SetBonesTransforms(const TArray<FName> & InBoneNames,const TArray<FTransform> & InNewTransforms,const bool bMoveChildren)
```

[Разбор связанной реализации](symbols-0677.md#sym-676346)

<a id="sym-676429"></a>

## USkeletonModifier::RemoveBone

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 196 · prototype

```
UE_API bool USkeletonModifier::RemoveBone(const FName InBoneName,const bool bRemoveChildren)
```

[Разбор связанной реализации](symbols-0677.md#sym-676348)

Комментарий исходника

```
Remove a bone in the skeleton hierarchy
 @param InBoneName The new bone's name.
 @param bRemoveChildren Remove children recursively.
 @return \c true if the operation succeeded, false otherwise.
```

<a id="sym-676430"></a>

## USkeletonModifier::RemoveBones

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 198 · prototype

```
UE_API bool USkeletonModifier::RemoveBones(const TArray<FName> & InBoneNames,const bool bRemoveChildren)
```

[Разбор связанной реализации](symbols-0677.md#sym-676349)

<a id="sym-676431"></a>

## USkeletonModifier::RenameBone

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 206 · prototype

```
UE_API bool USkeletonModifier::RenameBone(const FName InOldBoneName,const FName InNewBoneName)
```

[Разбор связанной реализации](symbols-0677.md#sym-676351)

Комментарий исходника

```
Rename bones
 @param InOldBoneName The current bone's name.
 @param InNewBoneName The new bone's name.
 @return \c true if the operation succeeded, false otherwise.
```

<a id="sym-676432"></a>

## USkeletonModifier::RenameBones

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 208 · prototype

```
UE_API bool USkeletonModifier::RenameBones(const TArray<FName> & InOldBoneNames,const TArray<FName> & InNewBoneNames)
```

[Разбор связанной реализации](symbols-0677.md#sym-676352)

<a id="sym-676433"></a>

## USkeletonModifier::ParentBone

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 216 · prototype

```
UE_API bool USkeletonModifier::ParentBone(const FName InBoneName,const FName InParentName)
```

[Разбор связанной реализации](symbols-0677.md#sym-676353)

Комментарий исходника

```
Parent bones
 @param InBoneName The current bone's name.
 @param InParentName The new parent's name (Name_NONE to unparent).
 @return \c true if the operation succeeded, false otherwise.
```

<a id="sym-676434"></a>

## USkeletonModifier::ParentBones

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 218 · prototype

```
UE_API bool USkeletonModifier::ParentBones(const TArray<FName> & InBoneNames,const TArray<FName> & InParentNames)
```

[Разбор связанной реализации](symbols-0677.md#sym-676354)

<a id="sym-676435"></a>

## USkeletonModifier::OrientBone

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 226 · prototype

```
UE_API bool USkeletonModifier::OrientBone(const FName InBoneName,const FOrientOptions & InOptions=FOrientOptions ())
```

[Разбор связанной реализации](symbols-0677.md#sym-676356)

Комментарий исходника

```
Align bones
 @param InBoneName The current bone's name.
 @param InOptions The orienting options
 @return \c true if the operation succeeded, false otherwise.
```

<a id="sym-676436"></a>

## USkeletonModifier::OrientBones

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 228 · prototype

```
UE_API bool USkeletonModifier::OrientBones(const TArray<FName> & InBoneNames,const FOrientOptions & InOptions=FOrientOptions ())
```

[Разбор связанной реализации](symbols-0677.md#sym-676357)

<a id="sym-676437"></a>

## USkeletonModifier::GetBoneTransform

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 236 · prototype

```
UE_API FTransform USkeletonModifier::GetBoneTransform(const FName InBoneName,const bool bGlobal=false) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676369)

Комментарий исходника

```
Get Bone Transform
 @param InBoneName The current bone's name.
 @param bGlobal Whether it should return the parent space or global transform
 @return \c The current bone's transform
```

<a id="sym-676438"></a>

## USkeletonModifier::GetParentName

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 243 · prototype

```
UE_API FName USkeletonModifier::GetParentName(const FName InBoneName) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676370)

Комментарий исходника

```
Get Parent Name
 @param InBoneName The current bone's name.
 @return \c The current bone's parent name
```

<a id="sym-676439"></a>

## USkeletonModifier::GetChildrenNames

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 251 · prototype

```
UE_API TArray<FName> USkeletonModifier::GetChildrenNames(const FName InBoneName,const bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676371)

Комментарий исходника

```
Get Children Names
 @param InBoneName The parent's name.
 @param bRecursive If set to true grand-children will also be added recursively
 @return \c The children names list
```

<a id="sym-676440"></a>

## USkeletonModifier::GetAllBoneNames

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 257 · prototype

```
UE_API TArray<FName> USkeletonModifier::GetAllBoneNames() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676374)

Комментарий исходника

```
Get All Bone Names
 @return \c All bone names list
```

<a id="sym-676441"></a>

## USkeletonModifier::ExternalUpdate

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 261 · prototype

```
UE_API void USkeletonModifier::ExternalUpdate(const FReferenceSkeleton & InRefSkeleton,const TArray<int32> & InIndexTracker)
```

[Разбор связанной реализации](symbols-0677.md#sym-676303)

<a id="sym-676442"></a>

## USkeletonModifier::ExternalUpdate

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 262 · prototype

```
UE_API void USkeletonModifier::ExternalUpdate(const FReferenceSkeleton & InRefSkeleton)
```

[Разбор связанной реализации](symbols-0677.md#sym-676304)

<a id="sym-676443"></a>

## USkeletonModifier::GetUniqueName

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 264 · prototype

```
UE_API FName USkeletonModifier::GetUniqueName(const FName InBoneName,const TArray<FName> & InBoneNames={}) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676363)

<a id="sym-676444"></a>

## USkeletonModifier::GetReferenceSkeleton

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 266 · prototype

```
UE_API const FReferenceSkeleton & USkeletonModifier::GetReferenceSkeleton() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676367)

<a id="sym-676445"></a>

## USkeletonModifier::GetBoneIndexTracker

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 267 · prototype

```
UE_API const TArray<int32> & USkeletonModifier::GetBoneIndexTracker() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676368)

<a id="sym-676446"></a>

## USkeletonModifier::GetTransform

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 269 · prototype

```
UE_API const FTransform & USkeletonModifier::GetTransform(const int32 InBoneIndex,const bool bGlobal=false) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676376)

<a id="sym-676447"></a>

## USkeletonModifier::IsReferenceSkeletonValid

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 273 · prototype

```
UE_API bool USkeletonModifier::IsReferenceSkeletonValid(const bool bLog=true) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676316)

<a id="sym-676448"></a>

## USkeletonModifier::UpdateBoneTracker

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 275 · prototype

```
UE_API void USkeletonModifier::UpdateBoneTracker(const TArray<FMeshBoneInfo> & InOtherInfos)
```

[Разбор связанной реализации](symbols-0677.md#sym-676362)

<a id="sym-676449"></a>

## USkeletonModifier::GetBonesToMirror

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 278 · prototype

```
UE_API void USkeletonModifier::GetBonesToMirror(const TArray<FName> & InBonesName,const FMirrorOptions & InOptions,TArray<int32> & OutBonesToMirror) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676336)

Комментарий исходника

```
mirroring functions
```

<a id="sym-676450"></a>

## USkeletonModifier::GetMirroredNames

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 279 · prototype

```
UE_API void USkeletonModifier::GetMirroredNames(const TArray<int32> & InBonesToMirror,const FMirrorOptions & InOptions,TArray<FName> & OutBonesName) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676339)

<a id="sym-676451"></a>

## USkeletonModifier::GetMirroredBones

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 280 · prototype

```
UE_API void USkeletonModifier::GetMirroredBones(const TArray<int32> & InBonesToMirror,const TArray<FName> & InMirroredNames,TArray<int32> & OutMirroredBones)
```

[Разбор связанной реализации](symbols-0677.md#sym-676343)

<a id="sym-676452"></a>

## USkeletonModifier::GetMirroredTransforms

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 281 · prototype

```
UE_API void USkeletonModifier::GetMirroredTransforms(const TArray<int32> & InBonesToMirror,const TArray<int32> & InMirroredBones,const FMirrorOptions & InOptions,TArray<FTransform> & OutMirroredTransforms) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676344)

<a id="sym-676453"></a>

## USkeletonModifier::GetBonesToOrient

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 285 · prototype

```
UE_API void USkeletonModifier::GetBonesToOrient(const TArray<FName> & InBonesName,const FOrientOptions & InOptions,TArray<int32> & OutBonesToOrient) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676359)

Комментарий исходника

```
orient function
```

<a id="sym-676454"></a>

## USkeletonModifier::PreCommitSkeletalMesh

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 288 · prototype

```
UE_API ESkeletalMeshModificationType USkeletonModifier::PreCommitSkeletalMesh()
```

[Разбор связанной реализации](symbols-0677.md#sym-676317)

Комментарий исходника

```
pre/post commit
```

<a id="sym-676455"></a>

## USkeletonModifier::PreCommitSkeleton

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 289 · prototype

```
UE_API ESkeletonModificationType USkeletonModifier::PreCommitSkeleton(const ESkeletalMeshModificationType InSkeletalMeshModifications) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676320)

<a id="sym-676456"></a>

## USkeletonModifier::PostCommitSkeleton

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 290 · prototype

```
UE_API void USkeletonModifier::PostCommitSkeleton(const ESkeletonModificationType InSkeletonModifications) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676326)

<a id="sym-676457"></a>

## USkeletonModifier::EnsureSingleRoot

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 292 · prototype

```
UE_API void USkeletonModifier::EnsureSingleRoot()
```

[Разбор связанной реализации](symbols-0677.md#sym-676327)

<a id="sym-676458"></a>

## USkeletonModifier::HasAnyOtherReferences

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 295 · prototype

```
UE_API bool USkeletonModifier::HasAnyOtherReferences(const bool bSkeletalMeshOnly) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676328)

Комментарий исходника

```
does the skeleton have any references other than the skeletal mesh currently being edited
```

<a id="sym-676459"></a>

## USkeletonModifier::CommitChangesToMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 298 · prototype

```
UE_API void USkeletonModifier::CommitChangesToMeshDescription(const ESkeletalMeshModificationType InSkeletalMeshModifications)
```

[Разбор связанной реализации](symbols-0677.md#sym-676324)

Комментарий исходника

```
update mesh description on commit
```

<a id="sym-676460"></a>

## USkeletonModifier::NotifyFromSkeletonChanges

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 301 · prototype

```
UE_API void USkeletonModifier::NotifyFromSkeletonChanges() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676329)

Комментарий исходника

```
notification
```

<a id="sym-676461"></a>

## FTransformComposer::FTransformComposer

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 324 · function

```
FTransformComposer::FTransformComposer(const FReferenceSkeleton & InRefSkeleton)
```

AST · строки 324–329

```
325 Инициализирует — : RefSkeleton(InRefSkeleton) , Transforms(InRefSkeleton.GetRawRefBonePose())
328 Вызывает TransformCached.Init(false, Transforms.Num())
```

<a id="sym-676462"></a>

## FTransformComposer::GetGlobalTransform

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 331 · function

```
const FTransform & FTransformComposer::GetGlobalTransform(const uint32 Index)
```

Границы Ctags · строки 331–351

```
333 Если (!Transforms.IsValidIndex(Index))
335   Возвращает FTransform::Identity
338 Если (TransformCached[Index])
340   Возвращает Transforms[Index]
343 Объявляет — const int32 ParentIndex = RefSkeleton.GetRawParentIndex(Index);
344 Если (ParentIndex > INDEX_NONE)
346   Обновляет Transforms[Index] операцией *= с GetGlobalTransform(ParentIndex)
349 Записывает в TransformCached[Index] значение true
350 Возвращает Transforms[Index]
```

<a id="sym-676463"></a>

## FTransformComposer::Invalidate

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkeletonModifier.h, строка 353 · function

```
void FTransformComposer::Invalidate(const uint32 Index=INDEX_NONE)
```

AST · строки 353–370

```
355 Если (!TransformCached.IsValidIndex(Index))
357   Записывает в Transforms значение RefSkeleton.GetRawRefBonePose()
358   Вызывает TransformCached.Init(false, Transforms.Num())
359   Завершает вызов без значения
362 Записывает в Transforms[Index] значение RefSkeleton.GetRawRefBonePose()[Index]
363 Записывает в TransformCached[Index] значение false
365 Объявляет — TArray<int32> Children;
365 Вызывает RefSkeleton.GetRawDirectChildBones(Index, Children)
366 Перебор — for (const int32 ChildIndex: Children)
368   Вызывает Invalidate(ChildIndex)
```

<a id="sym-676464"></a>

## USkinWeightModifier::SetSkeletalMesh

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkinWeightModifier.h, строка 76 · prototype

```
UE_API bool USkinWeightModifier::SetSkeletalMesh(USkeletalMesh * InMesh)
```

[Разбор связанной реализации](symbols-0677.md#sym-676377)

Комментарий исходника

```
Call this first to load the weights for a skeletal mesh for fast editing.
@param InMesh - The skeletal mesh asset to load for weight editing
@return bool - true if the mesh weights were successfully loaded.
```

<a id="sym-676465"></a>

## USkinWeightModifier::CommitWeightsToSkeletalMesh

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkinWeightModifier.h, строка 84 · prototype

```
UE_API bool USkinWeightModifier::CommitWeightsToSkeletalMesh()
```

[Разбор связанной реализации](symbols-0677.md#sym-676378)

Комментарий исходника

```
Actually applies the weight modifications to the skeletal mesh. This action creates an undo transaction.
The skeletal mesh asset will be dirtied, but it is up to the user to save the asset if required.
@return true if weights were applied to a skeletal mesh, false otherwise
```

<a id="sym-676466"></a>

## USkinWeightModifier::GetSkeletalMesh

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkinWeightModifier.h, строка 91 · function

```
USkeletalMesh * USkinWeightModifier::GetSkeletalMesh()
```

AST · строки 91–91

```
91 Возвращает Mesh
```

<a id="sym-676467"></a>

## USkinWeightModifier::GetNumVertices

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkinWeightModifier.h, строка 98 · prototype

```
UE_API int32 USkinWeightModifier::GetNumVertices()
```

[Разбор связанной реализации](symbols-0677.md#sym-676386)

Комментарий исходника

```
Get the total number of vertices in the skeletal mesh.
@return int, number of vertices
```

<a id="sym-676468"></a>

## USkinWeightModifier::GetAllBoneNames

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkinWeightModifier.h, строка 105 · prototype

```
UE_API TArray<FName> USkinWeightModifier::GetAllBoneNames()
```

[Разбор связанной реализации](symbols-0677.md#sym-676387)

Комментарий исходника

```
Get an array of all bone names in the skeletal mesh.
@return array of bone names
```

<a id="sym-676469"></a>

## USkinWeightModifier::GetVertexWeights

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkinWeightModifier.h, строка 113 · prototype

```
UE_API TMap<FName,float> USkinWeightModifier::GetVertexWeights(const int32 VertexID)
```

[Разбор связанной реализации](symbols-0677.md#sym-676379)

Комментарий исходника

```
Get all bone weights for a single vertex.
@param VertexID the index of the vertex
@return a map of Bone Name to weight values for all bones that influence the specified vertex.
```

<a id="sym-676470"></a>

## USkinWeightModifier::SetVertexWeights

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkinWeightModifier.h, строка 123 · prototype

```
UE_API bool USkinWeightModifier::SetVertexWeights(const int32 VertexID,const TMap<FName,float> & InWeights,const bool bReplaceAll=false)
```

[Разбор связанной реализации](symbols-0677.md#sym-676380)

Комментарий исходника

```
Set bone weights for a single vertex. The weights are stored as supplied and not normalized until
either "CommitWeightsToSkeletalMesh()" or "NormalizeVertexWeights()" is called.
@param VertexID the index of the vertex
@param InWeights a map of Bone-Name to Weight for all bones that influence the specified vertex, ie {"Head": 0.6, "Neck": 0.4}
@param bReplaceAll if true, all weights on this vertex will be replaced with the input weights. Default is false.
```

<a id="sym-676471"></a>

## USkinWeightModifier::NormalizeVertexWeights

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkinWeightModifier.h, строка 134 · prototype

```
UE_API bool USkinWeightModifier::NormalizeVertexWeights(const int32 VertexID)
```

[Разбор связанной реализации](symbols-0677.md#sym-676381)

Комментарий исходника

```
Normalize weights on the specified vertex.
@param VertexID the index of the vertex to normalize weights on
@return true if normalization was performed, false otherwise
```

<a id="sym-676472"></a>

## USkinWeightModifier::NormalizeAllWeights

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkinWeightModifier.h, строка 141 · prototype

```
UE_API bool USkinWeightModifier::NormalizeAllWeights()
```

[Разбор связанной реализации](symbols-0677.md#sym-676382)

Комментарий исходника

```
Normalize weights on all vertices in the mesh.
@return true if normalization was performed, false otherwise
```

<a id="sym-676473"></a>

## USkinWeightModifier::EnforceMaxInfluences

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkinWeightModifier.h, строка 150 · prototype

```
UE_API bool USkinWeightModifier::EnforceMaxInfluences(const int32 MaxInfluences=-1)
```

[Разбор связанной реализации](symbols-0677.md#sym-676383)

Комментарий исходника

```
Strips out smallest influences to ensure each vertex does not have weight on more influences than MaxInfluences.
Influences with the smallest weight are culled first.
@param MaxInfluences The maximum number of influences to allow for each vertex in the mesh. If -1 is passed, will use the project-wide MaxInfluences amount.
@return true if influences were removed, false otherwise
```

<a id="sym-676474"></a>

## USkinWeightModifier::PruneVertexWeights

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkinWeightModifier.h, строка 160 · prototype

```
UE_API bool USkinWeightModifier::PruneVertexWeights(const int32 VertexID,const float WeightThreshold)
```

[Разбор связанной реализации](symbols-0677.md#sym-676384)

Комментарий исходника

```
Remove all weights below the given threshold value, on the given vertex.
Influences that are pruned will no longer receive weight from normalization.
@param VertexID the index of the vertex to prune weights on
@param WeightThreshold vertex weights below this value will be removed. 
@return true if influences were removed, false otherwise
```

<a id="sym-676475"></a>

## USkinWeightModifier::PruneAllWeights

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkinWeightModifier.h, строка 168 · prototype

```
UE_API bool USkinWeightModifier::PruneAllWeights(const float WeightThreshold)
```

[Разбор связанной реализации](symbols-0677.md#sym-676385)

Комментарий исходника

```
Remove all weights below the given threshold value, on all vertices.
@param WeightThreshold vertex weights below this value will be removed. 
@return true if influences were removed, false otherwise
```

<a id="sym-676476"></a>

## USkinWeightModifier::NormalizeVertexInternal

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkinWeightModifier.h, строка 181 · prototype

```
UE_API bool USkinWeightModifier::NormalizeVertexInternal(const int32 VertexID)
```

[Разбор связанной реализации](symbols-0677.md#sym-676388)

Комментарий исходника

```
fast internal procedures (do not validate inputs)
```

<a id="sym-676477"></a>

## USkinWeightModifier::EnforceMaxInfluenceInternal

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkinWeightModifier.h, строка 182 · prototype

```
UE_API void USkinWeightModifier::EnforceMaxInfluenceInternal(const int32 VertexID,const int32 Max)
```

[Разбор связанной реализации](symbols-0677.md#sym-676389)

<a id="sym-676478"></a>

## USkinWeightModifier::PruneVertexWeightInternal

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkinWeightModifier.h, строка 183 · prototype

```
UE_API bool USkinWeightModifier::PruneVertexWeightInternal(const int32 VertexID,const float WeightThreshold)
```

[Разбор связанной реализации](symbols-0677.md#sym-676390)

<a id="sym-676479"></a>

## USkinWeightModifier::Reset

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/Public/SkinWeightModifier.h, строка 186 · prototype

```
UE_API void USkinWeightModifier::Reset()
```

[Разбор связанной реализации](symbols-0677.md#sym-676391)

Комментарий исходника

```
reset all internal data when loading a new mesh
```

<a id="sym-676480"></a>

## FDummyMeshReconstructor::FDummyMeshReconstructor

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Private/DummyMeshReconstructor.cpp, строка 19 · function

```
FDummyMeshReconstructor::FDummyMeshReconstructor()
```

AST · строки 19–30

```
20 Инициализирует — : bKeepRunning(false) , bResendAllData(false) , TargetMRMesh(nullptr ) , ReconstructorThread(nullptr) , LastClearTime(FApp::GetCurrentTime())
29 Вызывает ReconstructedGeometry.Reserve(BRICK_COORD_RANDMAX*BRICK_COORD_RANDMAX*BRICK_COORD_RANDMAX)
```

<a id="sym-676481"></a>

## FDummyMeshReconstructor::~FDummyMeshReconstructor

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Private/DummyMeshReconstructor.cpp, строка 32 · function

```
FDummyMeshReconstructor::~FDummyMeshReconstructor()
```

AST · строки 32–39

```
35 Если (ReconstructorThread.IsValid())
37   Вызывает ReconstructorThread->Kill(true)
```

<a id="sym-676482"></a>

## FDummyMeshReconstructor::GetTargetMRMesh

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Private/DummyMeshReconstructor.cpp, строка 45 · function

```
const IMRMesh * FDummyMeshReconstructor::GetTargetMRMesh() const
```

AST · строки 45–45

```
45 Возвращает TargetMRMesh
```

<a id="sym-676483"></a>

## FDummyMeshReconstructor::SetTargetMRMesh

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Private/DummyMeshReconstructor.cpp, строка 47 · function

```
void FDummyMeshReconstructor::SetTargetMRMesh(IMRMesh * InTaget)
```

Выполняет присваивание TargetMRMesh из InTaget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в TargetMRMesh значение InTaget
```

<a id="sym-676484"></a>

## FDummyMeshReconstructor::StopThread

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Private/DummyMeshReconstructor.cpp, строка 49 · function

```
void FDummyMeshReconstructor::StopThread()
```

AST · строки 49–56

```
52 Если (ReconstructorThread.IsValid())
54   Вызывает ReconstructorThread->Kill(true)
```

<a id="sym-676485"></a>

## FDummyMeshReconstructor::StartThread

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Private/DummyMeshReconstructor.cpp, строка 58 · function

```
void FDummyMeshReconstructor::StartThread()
```

AST · строки 58–63

```
61 Вызывает bKeepRunning.AtomicSet(true)
62 Записывает в ReconstructorThread значение TUniquePtr<FRunnableThread>(FRunnableThread::Create(this, TEXT("Dummy Mesh Reconstructor")))
```

<a id="sym-676486"></a>

## FDummyMeshReconstructor::ResendAllData

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Private/DummyMeshReconstructor.cpp, строка 66 · function

```
void FDummyMeshReconstructor::ResendAllData()
```

Передаёт управление bResendAllData.AtomicSet с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает bResendAllData.AtomicSet(true)
```

<a id="sym-676487"></a>

## FDummyMeshReconstructor::IsRunning

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Private/DummyMeshReconstructor.cpp, строка 71 · function

```
bool FDummyMeshReconstructor::IsRunning() const
```

AST · строки 71–71

```
71 Возвращает bKeepRunning
```

<a id="sym-676488"></a>

## FDummyMeshReconstructor::Run

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Private/DummyMeshReconstructor.cpp, строка 75 · function

```
uint32 FDummyMeshReconstructor::Run()
```

AST · строки 75–132

```
81 Цикл с условием — while (bKeepRunning)
83   Если (TargetMRMesh != nullptr)
85     Если (bResendAllData)
88       Перебор — for (FPayload& Payload : ReconstructedGeometry)
90         Вызывает TargetMRMesh->SendBrickData(IMRMesh::FSendBrickDataArgs { nullptr, Payload.BrickId, Payload.PositionData, Payload.UVData, Payload.Tangents, Payload.ColorData, Payload.Indices })
101       Вызывает bResendAllData.AtomicSet(false)
107     Объявляет — const int32 NewPayloadIndex = NewRandomPayload();
108     Вызывает TargetMRMesh->SendBrickData(IMRMesh::FSendBrickDataArgs { nullptr, ReconstructedGeometry[NewPayloadIndex].BrickId, ReconstructedGeometry[NewPayloadIndex].PositionData, ReconstructedGeometry[NewPayloadIndex].UVData, ReconstructedGeometry[NewPayloadIndex].Tangents, ReconstructedGeometry[NewPayloadIndex].ColorData, ReconstructedGeometry[NewPayloadIndex].Indices })
120     Объявляет — const double CurrentTime = FApp::GetCurrentTime();
121     Если (CurrentTime - LastClearTime > 10.0f)
123       Записывает в LastClearTime значение CurrentTime
124       Вызывает TargetMRMesh->ClearAllBrickData()
128   Вызывает FPlatformProcess::Sleep(1.0f/5.0f)
131 Возвращает 0
```

<a id="sym-676489"></a>

## FDummyMeshReconstructor::Stop

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Private/DummyMeshReconstructor.cpp, строка 134 · function

```
void FDummyMeshReconstructor::Stop()
```

Передаёт управление bKeepRunning.AtomicSet с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает bKeepRunning.AtomicSet(false)
```

<a id="sym-676490"></a>

## FDummyMeshReconstructor::NewRandomPayload

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Private/DummyMeshReconstructor.cpp, строка 151 · function

```
int32 FDummyMeshReconstructor::NewRandomPayload()
```

AST · строки 151–298

```
153 Объявляет — static const int32 MIN_BOXES = 0;
154 Объявляет — static const int32 MAX_BOXES = 20;
155 Объявляет — static const FBox RANDOM_SIZE_BOX = FBox(FVector::ZeroVector, 0.25f*BRICK_SIZE);
157 Объявляет — const int32 NumBoxes = FMath::FloorToInt((float)FMath::RandRange(MIN_BOXES, MAX_BOXES));
158 Объявляет — const int32 NumUniqueVerts = NumBoxes * 8;
159 Объявляет — const int32 NumTris = NumBoxes * 6 * 2;
160 Объявляет — const int32 NumVertIndices = 3 * NumTris;
162 Объявляет — static IMRMesh::FBrickId NextBrickId = 0;
163 Объявляет — const IMRMesh::FBrickId BrickId = ++NextBrickId;
165 Объявляет — const FIntVector BrickCoords( FMath::FloorToInt((float)FMath::RandRange(0, BRICK_COORD_RANDMAX)), FMath::FloorToInt((float)FMath::RandRange(0, BRICK_COORD_RANDMAX)), FMath::FloorToInt((float)FMath::RandRange(0, BRICK_COORD_RANDMAX)) );
171 Объявляет — const FVector BrickOrigin(BRICK_SIZE.X*BrickCoords.X, BRICK_SIZE.Y*BrickCoords.Y, BRICK_SIZE.Z*BrickCoords.Z);
172 Объявляет — const FBox RandomLocationsBox = FBox(BrickOrigin, BrickOrigin + FVector(1024, 1024, 1024));
177 Вызывает ReconstructedGeometry.AddDefaulted(1)
178 Объявляет — FPayload& NewPayload = ReconstructedGeometry.Last();
179 Записывает в NewPayload.BrickId значение BrickId
180 Записывает в NewPayload.BrickCoords значение BrickCoords
181 Вызывает NewPayload.PositionData.Reserve(NumUniqueVerts)
182 Вызывает NewPayload.UVData.Reserve(NumUniqueVerts)
183 Вызывает NewPayload.Tangents.Reserve(NumUniqueVerts)
184 Вызывает NewPayload.ColorData.Reserve(NumUniqueVerts)
185 Вызывает NewPayload.Indices.Reserve(NumVertIndices)
187 Объявляет — auto AddBox = [](FVector Origin, FVector Extents, FPayload& NewPayloadIn) { const int32 IndexOffset = NewPayloadIn.PositionData.Num(); NewPayloadIn.PositionData.Emplace(FVector(Origin.X + Extents.X, Origin.Y - Extents.Y, Origin.Z + Extents.Z)); // IndexOffset+0 NewPayloadIn.ColorData.Emplace(FColor::MakeRandomColor()); NewPayloadIn.PositionData.Emplace(FVector(Origin.X + Extents.X, Origin.Y + Extents.Y, Origin.Z + Extents.Z)); // IndexOffset+1 NewPayloadIn.ColorData.Emplace(FColor::MakeRandomColor()); NewPayloadIn.PositionData.Emplace(FVector(Origin.X + Extents.X, Origin.Y + Extents.Y, Origin.Z - Extents.Z)); // IndexOffset+2 NewPayloadIn.ColorData.Emplace(FColor::MakeRandomColor()); NewPayloadIn.PositionData.Emplace(FVector(Origin.X + Extents.X, Origin.Y - Extents.Y, Origin.Z - Extents.Z)); // IndexOffset+3 NewPayloadIn.ColorData.Emplace(FColor::MakeRandomColor()); NewPayloadIn.PositionData.Emplace(FVector(Origin.X - Extents.X, Origin.Y - Extents.Y, Origin.Z + Extents.Z)); // IndexOffset+4 NewPayloadIn.ColorData.Emplace(FColor::MakeRandomColor()); NewPayloadIn.PositionData.Emplace(FVector(Origin.X - Extents.X, Origin.Y + Extents.Y, Origin.Z + Extents.Z)); // IndexOffset+5 NewPayloadIn.ColorData.Emplace(FColor::MakeRandomColor()); NewPayloadIn.PositionData.Emplace(FVector(Origin.X - Extents.X, Origin.Y + Extents.Y, Origin.Z - Extents.Z)); // IndexOffset+6 NewPayloadIn.ColorData.Emplace(FColor::MakeRandomColor()); NewPayloadIn.PositionData.Emplace(FVector(Origin.X - Extents.X, Origin.Y - Extents.Y, Origin.Z - Extents.Z)); // IndexOffset+7 NewPayloadIn.ColorData.Emplace(FColor::MakeRandomColor()); NewPayloadIn.UVData.Emplace(FVector2D(0, 0)); NewPayloadIn.Tangents.Emplace(FPackedNormal(FVector4(1, 0, 0, 1))); //NewPayloadIn.TangentZData.Emplace(FPackedNormal(0, 0, 1, 1)); NewPayloadIn.UVData.Emplace(FVector2D(0, 1)); NewPayloadIn.Tangents.Emplace(FPackedNormal(FVector4(1, 0, 0, 1))); //NewPayloadIn.TangentZData.Emplace(FPackedNormal(0, 0, 1, 1)); NewPayloadIn.UVData.Emplace(FVector2D(1,0)); NewPayloadIn.Tangents.Emplace(FPackedNormal(FVector4(1, 0, 0, 1))); //NewPayloadIn.TangentZData.Emplace(FPackedNormal(0, 0, 1, 1)); NewPayloadIn.UVData.Emplace(FVector2D(1, 1)); NewPayloadIn.Tangents.Emplace(FPackedNormal(FVector4(1, 0, 0, 1))); //NewPayloadIn.TangentZData.Emplace(FPackedNormal(0, 0, 1, 1)); NewPayloadIn.UVData.Emplace(FVector2D(0,0)); NewPayloadIn.Tangents.Emplace(FPackedNormal(FVector4(1, 0, 0, 1))); //NewPayloadIn.TangentZData.Emplace(FPackedNormal(0, 0, 1, 1)); NewPayloadIn.UVData.Emplace(FVector2D(0,1)); NewPayloadIn.Tangents.Emplace(FPackedNormal(FVector4(1, 0, 0, 1))); //NewPayloadIn.TangentZData.Emplace(FPackedNormal(0, 0, 1, 1)); NewPayloadIn.UVData.Emplace(FVector2D(1, 0)); NewPayloadIn.Tangents.Emplace(FPackedNormal(FVector4(1, 0, 0, 1))); //NewPayloadIn.TangentZData.Emplace(FPackedNormal(0, 0, 1, 1)); NewPayloadIn.UVData.Emplace(FVector2D(1,1)); NewPayloadIn.Tangents.Emplace(FPackedNormal(FVector4(1, 0, 0, 1))); //NewPayloadIn.TangentZData.Emplace(FPackedNormal(0, 0, 1, 1)); NewPayloadIn.Indices.Add(IndexOffset + 0); NewPayloadIn.Indices.Add(IndexOffset + 1); NewPayloadIn.Indices.Add(IndexOffset + 2); NewPayloadIn.Indices.Add(IndexOffset + 0); NewPayloadIn.Indices.Add(IndexOffset + 2); NewPayloadIn.Indices.Add(IndexOffset + 3); NewPayloadIn.Indices.Add(IndexOffset + 0); NewPayloadIn.Indices.Add(IndexOffset + 4); NewPayloadIn.Indices.Add(IndexOffset + 1); NewPayloadIn.Indices.Add(IndexOffset + 1); NewPayloadIn.Indices.Add(IndexOffset + 4); NewPayloadIn.Indices.Add(IndexOffset + 5); NewPayloadIn.Indices.Add(IndexOffset + 7); NewPayloadIn.Indices.Add(IndexOffset + 5); NewPayloadIn.Indices.Add(IndexOffset + 4); NewPayloadIn.Indices.Add(IndexOffset + 6); NewPayloadIn.Indices.Add(IndexOffset + 5); NewPayloadIn.Indices.Add(IndexOffset + 7); NewPayloadIn.Indices.Add(IndexOffset + 7); NewPayloadIn.Indices.Add(IndexOffset + 3); NewPayloadIn.Indices.Add(IndexOffset + 2); NewPayloadIn.Indices.Add(IndexOffset + 7); NewPayloadIn.Indices.Add(IndexOffset + 2); NewPayloadIn.Indices.Add(IndexOffset + 6); NewPayloadIn.Indices.Add(IndexOffset + 7); NewPayloadIn.Indices.Add(IndexOffset + 4); NewPayloadIn.Indices.Add(IndexOffset + 0); NewPayloadIn.Indices.Add(IndexOffset + 7); NewPayloadIn.Indices.Add(IndexOffset + 0); NewPayloadIn.Indices.Add(IndexOffset + 3); NewPayloadIn.Indices.Add(IndexOffset + 1); NewPayloadIn.Indices.Add(IndexOffset + 5); NewPayloadIn.Indices.Add(IndexOffset + 6); NewPayloadIn.Indices.Add(IndexOffset + 2); NewPayloadIn.Indices.Add(IndexOffset + 1); NewPayloadIn.Indices.Add(IndexOffset + 6); };
290 Цикл — for (int i = 0; i < NumBoxes; ++i)
292   Объявляет — auto wat = FVector(FMath::RandRange(5.0f, 100.0f), FMath::RandRange(5.0f, 100.0f), FMath::RandRange(5.0f, 100.0f));
294   Вызывает AddBox(FMath::RandPointInBox(RandomLocationsBox), FMath::RandPointInBox(RANDOM_SIZE_BOX), NewPayload)
297 Возвращает ReconstructedGeometry.Num() - 1
```

<a id="sym-676491"></a>

## FDummyMeshReconstructor::NewRandomPayload::__anon273e77020102

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Private/DummyMeshReconstructor.cpp, строка 188 · function

```
FDummyMeshReconstructor::NewRandomPayload::__anon273e77020102(FVector Origin, FVector Extents, FPayload& NewPayloadIn)
```

Лямбда AST · строки 188–287

```
187 Захват лямбды — []
189 Объявляет — const int32 IndexOffset = NewPayloadIn.PositionData.Num();
190 Вызывает NewPayloadIn.PositionData.Emplace(FVector(Origin.X + Extents.X, Origin.Y - Extents.Y, Origin.Z + Extents.Z))
191 Вызывает NewPayloadIn.ColorData.Emplace(FColor::MakeRandomColor())
192 Вызывает NewPayloadIn.PositionData.Emplace(FVector(Origin.X + Extents.X, Origin.Y + Extents.Y, Origin.Z + Extents.Z))
193 Вызывает NewPayloadIn.ColorData.Emplace(FColor::MakeRandomColor())
194 Вызывает NewPayloadIn.PositionData.Emplace(FVector(Origin.X + Extents.X, Origin.Y + Extents.Y, Origin.Z - Extents.Z))
195 Вызывает NewPayloadIn.ColorData.Emplace(FColor::MakeRandomColor())
196 Вызывает NewPayloadIn.PositionData.Emplace(FVector(Origin.X + Extents.X, Origin.Y - Extents.Y, Origin.Z - Extents.Z))
197 Вызывает NewPayloadIn.ColorData.Emplace(FColor::MakeRandomColor())
198 Вызывает NewPayloadIn.PositionData.Emplace(FVector(Origin.X - Extents.X, Origin.Y - Extents.Y, Origin.Z + Extents.Z))
199 Вызывает NewPayloadIn.ColorData.Emplace(FColor::MakeRandomColor())
200 Вызывает NewPayloadIn.PositionData.Emplace(FVector(Origin.X - Extents.X, Origin.Y + Extents.Y, Origin.Z + Extents.Z))
201 Вызывает NewPayloadIn.ColorData.Emplace(FColor::MakeRandomColor())
202 Вызывает NewPayloadIn.PositionData.Emplace(FVector(Origin.X - Extents.X, Origin.Y + Extents.Y, Origin.Z - Extents.Z))
203 Вызывает NewPayloadIn.ColorData.Emplace(FColor::MakeRandomColor())
204 Вызывает NewPayloadIn.PositionData.Emplace(FVector(Origin.X - Extents.X, Origin.Y - Extents.Y, Origin.Z - Extents.Z))
205 Вызывает NewPayloadIn.ColorData.Emplace(FColor::MakeRandomColor())
207 Вызывает NewPayloadIn.UVData.Emplace(FVector2D(0, 0))
208 Вызывает NewPayloadIn.Tangents.Emplace(FPackedNormal(FVector4(1, 0, 0, 1)))
211 Вызывает NewPayloadIn.UVData.Emplace(FVector2D(0, 1))
212 Вызывает NewPayloadIn.Tangents.Emplace(FPackedNormal(FVector4(1, 0, 0, 1)))
215 Вызывает NewPayloadIn.UVData.Emplace(FVector2D(1,0))
216 Вызывает NewPayloadIn.Tangents.Emplace(FPackedNormal(FVector4(1, 0, 0, 1)))
219 Вызывает NewPayloadIn.UVData.Emplace(FVector2D(1, 1))
220 Вызывает NewPayloadIn.Tangents.Emplace(FPackedNormal(FVector4(1, 0, 0, 1)))
223 Вызывает NewPayloadIn.UVData.Emplace(FVector2D(0,0))
224 Вызывает NewPayloadIn.Tangents.Emplace(FPackedNormal(FVector4(1, 0, 0, 1)))
227 Вызывает NewPayloadIn.UVData.Emplace(FVector2D(0,1))
228 Вызывает NewPayloadIn.Tangents.Emplace(FPackedNormal(FVector4(1, 0, 0, 1)))
231 Вызывает NewPayloadIn.UVData.Emplace(FVector2D(1, 0))
232 Вызывает NewPayloadIn.Tangents.Emplace(FPackedNormal(FVector4(1, 0, 0, 1)))
235 Вызывает NewPayloadIn.UVData.Emplace(FVector2D(1,1))
236 Вызывает NewPayloadIn.Tangents.Emplace(FPackedNormal(FVector4(1, 0, 0, 1)))
240 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 0)
241 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 1)
242 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 2)
244 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 0)
245 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 2)
246 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 3)
248 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 0)
249 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 4)
250 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 1)
252 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 1)
253 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 4)
254 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 5)
256 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 7)
257 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 5)
258 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 4)
260 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 6)
261 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 5)
262 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 7)
264 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 7)
265 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 3)
266 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 2)
268 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 7)
269 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 2)
270 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 6)
272 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 7)
273 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 4)
274 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 0)
276 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 7)
277 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 0)
278 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 3)
280 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 1)
281 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 5)
282 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 6)
284 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 2)
285 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 1)
286 Вызывает NewPayloadIn.Indices.Add(IndexOffset + 6)
```

<a id="sym-676492"></a>

## UDummyMeshReconstructor::StartReconstruction

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Private/DummyMeshReconstructor.cpp, строка 311 · function

```
void UDummyMeshReconstructor::StartReconstruction()
```

AST · строки 311–319

```
314 Вызывает EnsureImplExists()
315 Если (!ReconstructorImpl->IsRunning())
317   Вызывает ReconstructorImpl->StartThread()
```

<a id="sym-676493"></a>

## UDummyMeshReconstructor::StopReconstruction

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Private/DummyMeshReconstructor.cpp, строка 321 · function

```
void UDummyMeshReconstructor::StopReconstruction()
```

AST · строки 321–325

```
323 Вызывает EnsureImplExists()
324 Вызывает ReconstructorImpl->StopThread()
```

<a id="sym-676494"></a>

## UDummyMeshReconstructor::PauseReconstruction

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Private/DummyMeshReconstructor.cpp, строка 327 · function

```
void UDummyMeshReconstructor::PauseReconstruction()
```

AST · строки 327–331

```
329 Вызывает EnsureImplExists()
330 Вызывает ReconstructorImpl->StopThread()
```

<a id="sym-676495"></a>

## UDummyMeshReconstructor::IsReconstructionStarted

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Private/DummyMeshReconstructor.cpp, строка 333 · function

```
bool UDummyMeshReconstructor::IsReconstructionStarted() const
```

Возвращает результат ReconstructorImpl.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает ReconstructorImpl.IsValid()
```

<a id="sym-676496"></a>

## UDummyMeshReconstructor::IsReconstructionPaused

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Private/DummyMeshReconstructor.cpp, строка 338 · function

```
bool UDummyMeshReconstructor::IsReconstructionPaused() const
```

AST · строки 338–341

```
340 Возвращает ReconstructorImpl.IsValid() && !ReconstructorImpl->IsRunning()
```

<a id="sym-676497"></a>

## UDummyMeshReconstructor::ConnectMRMesh

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Private/DummyMeshReconstructor.cpp, строка 343 · function

```
void UDummyMeshReconstructor::ConnectMRMesh(UMRMeshComponent * Mesh)
```

AST · строки 343–347

```
345 Вызывает EnsureImplExists()
346 Вызывает ReconstructorImpl->SetTargetMRMesh(Mesh)
```

<a id="sym-676498"></a>

## UDummyMeshReconstructor::DisconnectMRMesh

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Private/DummyMeshReconstructor.cpp, строка 349 · function

```
void UDummyMeshReconstructor::DisconnectMRMesh()
```

AST · строки 349–355

```
351 Если (ReconstructorImpl.IsValid())
353   Вызывает ReconstructorImpl.Reset()
```

<a id="sym-676499"></a>

## UDummyMeshReconstructor::EnsureImplExists

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Private/DummyMeshReconstructor.cpp, строка 357 · function

```
void UDummyMeshReconstructor::EnsureImplExists()
```

AST · строки 357–363

```
359 Если (!ReconstructorImpl.IsValid())
361   Записывает в ReconstructorImpl значение MakeShareable(new FDummyMeshReconstructor())
```

<a id="sym-676500"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Private/DummyMeshReconstructorModule.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FDummyMeshReconstructorModule,DummyMeshReconstructor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-676501"></a>

## UDummyMeshReconstructor::StartReconstruction

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Public/DummyMeshReconstructor.h, строка 18 · prototype

```
void UDummyMeshReconstructor::StartReconstruction()
```

[Разбор связанной реализации](symbols-0677.md#sym-676492)

Комментарий исходника

```
~ UMeshReconstructorBase
```

<a id="sym-676502"></a>

## UDummyMeshReconstructor::StopReconstruction

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Public/DummyMeshReconstructor.h, строка 20 · prototype

```
void UDummyMeshReconstructor::StopReconstruction()
```

[Разбор связанной реализации](symbols-0677.md#sym-676493)

<a id="sym-676503"></a>

## UDummyMeshReconstructor::PauseReconstruction

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Public/DummyMeshReconstructor.h, строка 22 · prototype

```
void UDummyMeshReconstructor::PauseReconstruction()
```

[Разбор связанной реализации](symbols-0677.md#sym-676494)

<a id="sym-676504"></a>

## UDummyMeshReconstructor::IsReconstructionStarted

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Public/DummyMeshReconstructor.h, строка 24 · prototype

```
bool UDummyMeshReconstructor::IsReconstructionStarted() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676495)

<a id="sym-676505"></a>

## UDummyMeshReconstructor::IsReconstructionPaused

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Public/DummyMeshReconstructor.h, строка 26 · prototype

```
bool UDummyMeshReconstructor::IsReconstructionPaused() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676496)

<a id="sym-676506"></a>

## UDummyMeshReconstructor::ConnectMRMesh

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Public/DummyMeshReconstructor.h, строка 28 · prototype

```
void UDummyMeshReconstructor::ConnectMRMesh(UMRMeshComponent * Mesh)
```

[Разбор связанной реализации](symbols-0677.md#sym-676497)

<a id="sym-676507"></a>

## UDummyMeshReconstructor::DisconnectMRMesh

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Public/DummyMeshReconstructor.h, строка 30 · prototype

```
void UDummyMeshReconstructor::DisconnectMRMesh()
```

[Разбор связанной реализации](symbols-0677.md#sym-676498)

<a id="sym-676508"></a>

## UDummyMeshReconstructor::EnsureImplExists

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/Public/DummyMeshReconstructor.h, строка 34 · prototype

```
void UDummyMeshReconstructor::EnsureImplExists()
```

[Разбор связанной реализации](symbols-0677.md#sym-676499)

<a id="sym-676509"></a>

## Metasound::Editor::FindInMetaSoundPrivate::GetEnumPinValueString

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 24 · function

```
FString Metasound::Editor::FindInMetaSoundPrivate::GetEnumPinValueString(const UEdGraphPin & EnumPin)
```

AST · строки 24–58

```
26 Объявляет — using namespace Metasound::Frontend;
28 Если (const UMetasoundEditorGraphNode* MetaSoundNode = Cast<UMetasoundEditorGraphNode>(EnumPin.GetOwningNode()))
30   Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = MetaSoundNode->GetBuilderChecked().GetConstBuilder();
31   Если (const FMetasoundFrontendVertex* Vertex = FGraphBuilder::GetPinVertex(DocBuilder, &EnumPin))
33     Объявляет — FDataTypeRegistryInfo Info;
34     Если (IDataTypeRegistry::Get().GetDataTypeInfo(Vertex->TypeName, Info))
36       Если (Info.bIsEnum)
38         Объявляет — TSharedPtr<const Frontend::IEnumDataTypeInterface> EnumInterface = IDataTypeRegistry::Get().GetEnumInterfaceForDataType(Vertex->TypeName);
39         Если (EnumInterface)
41           Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
42           Вызывает FGraphBuilder::GetPinLiteral(EnumPin, DefaultLiteral)
43           Если (DefaultLiteral.IsValid())
45             Объявляет — const int32 EnumValue = FCString::Atoi(*DefaultLiteral.ToString());
46             Объявляет — const TOptional<FName> EnumName = EnumInterface->ToName(EnumValue);
47             Если (EnumName.IsSet())
49               Возвращает EnumName->ToString()
57 Возвращает FString()
```

<a id="sym-676510"></a>

## Metasound::Editor::FindInMetaSoundPrivate::GetMemberLiteralString

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 61 · function

```
FString Metasound::Editor::FindInMetaSoundPrivate::GetMemberLiteralString(const UMetasoundEditorGraphMember * Member,bool bUseFullValueString)
```

AST · строки 61–173

```
63 Объявляет — using namespace Metasound::Frontend;
65 Объявляет — FString LiteralString;
66 Объявляет — const bool bIsDefaultPaged = Member->IsDefaultPaged();
68 Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
69 Вызывает check(Settings)
70 Объявляет — auto GetPageName = [&Settings](const FGuid& PageID) { const FMetaSoundPageSettings* Page = Settings->FindPageSettings(PageID); if (Page) { return Page->Name.ToString(); } return LOCTEXT("FindMetasound_InvalidPage", "Invalid Page").ToString(); };
81 Объявляет — TSharedPtr<const Frontend::IEnumDataTypeInterface> EnumInterface;
82 Объявляет — FDataTypeRegistryInfo Info;
83 Если (IDataTypeRegistry::Get().GetDataTypeInfo(Member->GetDataType(), Info))
85   Если (Info.bIsEnum)
87     Записывает в EnumInterface значение IDataTypeRegistry::Get().GetEnumInterfaceForDataType(Member->GetDataType())
91 Вызывает Member->GetLiteral()->IterateDefaults([&LiteralString, bIsDefaultPaged, &GetPageName, bUseFullValueString, &EnumInterface](const FGuid& PageId, FMetasoundFrontendLiteral Literal) { if (bIsDefaultPaged) { LiteralString += FText::Format(LOCTEXT("FindMetasound_PageFormat", "{0} Page: "), FText::FromString(GetPageName(PageId))).ToString(); } if (bUseFullValueString) { bool bStringSet = false; if (EnumInterface) { int32 Value; Literal.TryGet(Value); TOptional<FName> Name = EnumInterface->ToName(Value); if (Name.IsSet()) { bStringSet = true; LiteralString += Name->ToString(); } } if (!bStringSet) { LiteralString += Literal.ToString(); } } // Shortened strings for certain types else { if (Literal.IsArray()) { // Don't list array contents (only show on tooltip to save space) LiteralString += FText::Format(LOCTEXT("FindMetasound_ArrayNumDescriptionFormat", "({0} element array)"), Literal.GetArrayNum()).ToString(); } else if (Literal.GetType() == EMetasoundFrontendLiteralType::UObject) { UObject* Object = nullptr; Literal.TryGet(Object); if (Object) { // Get a shorter name than ToString (which is LexToString) FString ObjectName; Object->GetName(ObjectName); LiteralString += ObjectName; } else { LiteralString += LOCTEXT("FindMetasound_NoneObject", "(None Object)").ToString(); } } else { bool bStringSet = false; if (EnumInterface) { int32 Value; Literal.TryGet(Value); TOptional<FName> Name = EnumInterface->ToName(Value); if (Name.IsSet()) { bStringSet = true; LiteralString += Name->ToString(); } } if (!bStringSet) { LiteralString += Literal.ToString(); } } } LiteralString += "\n"; })
170 Вызывает LiteralString.RemoveFromEnd("\n")
172 Возвращает LiteralString
```

<a id="sym-676511"></a>

## Metasound::Editor::FindInMetaSoundPrivate::GetMemberLiteralString::__anonc0f5ad910102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 71 · function

```
Metasound::Editor::FindInMetaSoundPrivate::GetMemberLiteralString::__anonc0f5ad910102(const FGuid& PageID)
```

Лямбда AST · строки 71–78

```
70 Захват лямбды — [&Settings]
72 Объявляет — const FMetaSoundPageSettings* Page = Settings->FindPageSettings(PageID);
73 Если (Page)
75   Возвращает Page->Name.ToString()
77 Возвращает LOCTEXT("FindMetasound_InvalidPage", "Invalid Page").ToString()
```

<a id="sym-676512"></a>

## Metasound::Editor::FindInMetaSoundPrivate::GetMemberLiteralString::__anonc0f5ad910202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 92 · function

```
Metasound::Editor::FindInMetaSoundPrivate::GetMemberLiteralString::__anonc0f5ad910202(const FGuid& PageId, FMetasoundFrontendLiteral Literal)
```

Лямбда AST · строки 92–167

```
91 Захват лямбды — [&LiteralString, bIsDefaultPaged, &GetPageName, bUseFullValueString, &EnumInterface]
93 Если (bIsDefaultPaged)
95   Обновляет LiteralString операцией += с FText::Format(LOCTEXT("FindMetasound_PageFormat", "{0} Page: "), FText::FromString(GetPageName(PageId))).ToString()
98 Если (bUseFullValueString)
100   Объявляет — bool bStringSet = false;
101   Если (EnumInterface)
103     Объявляет — int32 Value;
104     Вызывает Literal.TryGet(Value)
106     Объявляет — TOptional<FName> Name = EnumInterface->ToName(Value);
107     Если (Name.IsSet())
109       Записывает в bStringSet значение true
110       Обновляет LiteralString операцией += с Name->ToString()
114   Если (!bStringSet)
116     Обновляет LiteralString операцией += с Literal.ToString()
120 Иначе
122   Если (Literal.IsArray())
125     Обновляет LiteralString операцией += с FText::Format(LOCTEXT("FindMetasound_ArrayNumDescriptionFormat", "({0} element array)"), Literal.GetArrayNum()).ToString()
127   Иначе
127     Если (Literal.GetType() == EMetasoundFrontendLiteralType::UObject)
129       Объявляет — UObject* Object = nullptr;
130       Вызывает Literal.TryGet(Object)
131       Если (Object)
134         Объявляет — FString ObjectName;
135         Вызывает Object->GetName(ObjectName)
136         Обновляет LiteralString операцией += с ObjectName
138       Иначе
140         Обновляет LiteralString операцией += с LOCTEXT("FindMetasound_NoneObject", "(None Object)").ToString()
143     Иначе
145       Объявляет — bool bStringSet = false;
146       Если (EnumInterface)
148         Объявляет — int32 Value;
149         Вызывает Literal.TryGet(Value)
151         Объявляет — TOptional<FName> Name = EnumInterface->ToName(Value);
152         Если (Name.IsSet())
154           Записывает в bStringSet значение true
155           Обновляет LiteralString операцией += с Name->ToString()
159       Если (!bStringSet)
161         Обновляет LiteralString операцией += с Literal.ToString()
166 Обновляет LiteralString операцией += с "\n"
```

<a id="sym-676513"></a>

## Metasound::Editor::FFindInMetasoundResult::FFindInMetasoundResult

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 176 · function

```
Metasound::Editor::FFindInMetasoundResult::FFindInMetasoundResult(const FString & InResultName)
```

AST · строки 176–179

```
177 Инициализирует — :Value(InResultName), DuplicationIndex(0), Class(nullptr), Pin(), GraphNode(nullptr)
178 Пустое тело функции.
```

<a id="sym-676514"></a>

## Metasound::Editor::FFindInMetasoundResult::FFindInMetasoundResult

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 181 · function

```
Metasound::Editor::FFindInMetasoundResult::FFindInMetasoundResult(const FString & InResultName,TSharedPtr<FFindInMetasoundResult> & InParent,UClass * InClass,int InDuplicationIndex)
```

AST · строки 181–185

```
182 Инициализирует — : Parent(InParent), Value(InResultName), DuplicationIndex(InDuplicationIndex), Class(InClass), Pin(), GraphNode(nullptr)
184 Записывает в ValueText значение GetValueText()
```

<a id="sym-676515"></a>

## Metasound::Editor::FFindInMetasoundResult::FFindInMetasoundResult

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 187 · function

```
Metasound::Editor::FFindInMetasoundResult::FFindInMetasoundResult(const FString & InResultName,TSharedPtr<FFindInMetasoundResult> & InParent,UEdGraphPin * InPin)
```

AST · строки 187–191

```
188 Инициализирует — : Parent(InParent), Value(InResultName), DuplicationIndex(0), Class(nullptr), Pin(InPin), GraphNode(nullptr)
190 Записывает в ValueText значение GetValueText()
```

<a id="sym-676516"></a>

## Metasound::Editor::FFindInMetasoundResult::FFindInMetasoundResult

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 193 · function

```
Metasound::Editor::FFindInMetasoundResult::FFindInMetasoundResult(const FString & InResultName,TSharedPtr<FFindInMetasoundResult> & InParent,UEdGraphNode * InNode)
```

AST · строки 193–201

```
194 Инициализирует — : Parent(InParent), Value(InResultName), DuplicationIndex(0), Class(InNode->GetClass()), Pin(), GraphNode(InNode)
196 Если (GraphNode.IsValid())
198   Записывает в CommentText значение GraphNode->NodeComment
200 Записывает в ValueText значение GetValueText()
```

<a id="sym-676517"></a>

## Metasound::Editor::FFindInMetasoundResult::OnClick

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 203 · function

```
FReply Metasound::Editor::FFindInMetasoundResult::OnClick(TWeakPtr<class FEditor> MetaSoundEditor)
```

AST · строки 203–214

```
205 Если (GraphNode.IsValid())
207   Вызывает MetaSoundEditor.Pin()->GetGraphEditor()->JumpToNode(GraphNode.Get())
209 Иначе
209   Если (UEdGraphPin* ResolvedPin = Pin.Get())
211     Вызывает MetaSoundEditor.Pin()->GetGraphEditor()->JumpToPin(ResolvedPin)
213 Возвращает FReply::Handled()
```

<a id="sym-676518"></a>

## Metasound::Editor::FFindInMetasoundResult::GetCategory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 216 · function

```
FText Metasound::Editor::FFindInMetasoundResult::GetCategory() const
```

AST · строки 216–223

```
218 Если (Class == nullptr && Pin.Get())
220   Возвращает LOCTEXT("FindMetasound_PinCategory", "Pin")
222 Возвращает LOCTEXT("FindMetasound_NodeCategory", "Node")
```

<a id="sym-676519"></a>

## Metasound::Editor::FFindInMetasoundResult::CreateIcon

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 225 · function

```
TSharedRef<SWidget> Metasound::Editor::FFindInMetasoundResult::CreateIcon() const
```

AST · строки 225–323

```
227 Объявляет — FSlateColor IconColor = FSlateColor::UseForeground();
228 Объявляет — const FSlateBrush* Brush = nullptr;
229 Объявляет — bool bIsPin = false;
230 Если (const UEdGraphPin* ResolvedPin = Pin.Get())
232   Записывает в bIsPin значение true
233   Если (const UMetasoundEditorGraphNode* Node = Cast<UMetasoundEditorGraphNode>(ResolvedPin->GetOwningNode()))
236     Объявляет — FName DataTypeName;
237     Объявляет — bool bIsConstructorPin = false;
238     Если (const UMetasoundEditorGraphMember* Member = GetMetaSoundGraphMember(Node))
240       Записывает в DataTypeName значение Member->GetDataType()
241       Если (const UMetasoundEditorGraphVertex* Vertex = Cast<UMetasoundEditorGraphVertex>(Member))
243         Записывает в bIsConstructorPin значение Vertex->GetVertexAccessType() == EMetasoundFrontendVertexAccessType::Value
246     Иначе
246       Если (const UMetasoundEditorGraphExternalNode* ExternalNode = Cast<UMetasoundEditorGraphExternalNode>(Node))
248         Если (ResolvedPin->Direction == EGPD_Input)
250           Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = FGraphBuilder::GetBuilderFromPinChecked(*ResolvedPin).GetConstBuilder();
251           Объявляет — FMetasoundFrontendVertexHandle InputVertexHandle = FGraphBuilder::GetPinVertexHandle(DocBuilder, ResolvedPin);
252           Вызывает check(InputVertexHandle.IsSet())
253           Объявляет — const FMetasoundFrontendVertex* InputVertex = DocBuilder.FindNodeInput(InputVertexHandle.NodeID, InputVertexHandle.VertexID);
254           Вызывает check(InputVertex)
255           Записывает в DataTypeName значение InputVertex->TypeName
256           Записывает в bIsConstructorPin значение DocBuilder.GetNodeInputAccessType(InputVertexHandle.NodeID, InputVertexHandle.VertexID) == EMetasoundFrontendVertexAccessType::Value
258         Иначе
258           Если (ResolvedPin->Direction == EGPD_Output)
260             Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = FGraphBuilder::GetBuilderFromPinChecked(*ResolvedPin).GetConstBuilder();
261             Объявляет — FMetasoundFrontendVertexHandle OutputVertexHandle = FGraphBuilder::GetPinVertexHandle(DocBuilder, ResolvedPin);
262             Вызывает check(OutputVertexHandle.IsSet())
263             Объявляет — const FMetasoundFrontendVertex* OutputVertex = DocBuilder.FindNodeOutput(OutputVertexHandle.NodeID, OutputVertexHandle.VertexID);
264             Вызывает check(OutputVertex)
265             Записывает в DataTypeName значение OutputVertex->TypeName
266             Записывает в bIsConstructorPin значение DocBuilder.GetNodeOutputAccessType(OutputVertexHandle.NodeID, OutputVertexHandle.VertexID) == EMetasoundFrontendVertexAccessType::Value
271     Объявляет — const IMetasoundEditorModule& EditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
272     Записывает в Brush значение EditorModule.GetIconBrush(DataTypeName, bIsConstructorPin)
274   Иначе
276     Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.PinIcon"))
280   Объявляет — const UEdGraphSchema* Schema = ResolvedPin->GetSchema();
281   Записывает в IconColor значение Schema->GetPinTypeColor(ResolvedPin->PinType)
283 Иначе
283   Если (GraphNode.IsValid())
285     Если (UMetasoundEditorGraphNode* MetaSoundGraphNode = Cast<UMetasoundEditorGraphNode>(GraphNode))
289       Если (UMetasoundEditorGraphVariableNode* MetaSoundGraphVariableNode = Cast<UMetasoundEditorGraphVariableNode>(MetaSoundGraphNode))
291         Записывает в Brush значение FAppStyle::GetBrush(TEXT("Kismet.AllClasses.VariableIcon"))
292         Объявляет — UEdGraphPin* FirstPin = MetaSoundGraphVariableNode->GetPinAt(0);
293         Если (FirstPin)
295           Объявляет — const UEdGraphSchema* Schema = FirstPin->GetSchema();
296           Записывает в IconColor значение Schema->GetPinTypeColor(FirstPin->PinType)
299       Иначе
299         Если (UMetasoundEditorGraphMemberNode* MetaSoundGraphMemberNode = Cast<UMetasoundEditorGraphMemberNode>(MetaSoundGraphNode))
301           Записывает в Brush значение MetaSoundGraphNode->GetNodeTitleIconBrush()
302           Записывает в IconColor значение GraphNode->GetNodeTitleTextColor()
304         Иначе
306           Записывает в Brush значение MetaSoundGraphNode->GetNodeTitleIconBrush()
307           Записывает в IconColor значение GraphNode->GetNodeTitleColor()
310     Иначе
312       Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.NodeGlyph"))
316 Объявляет — static const FVector2D IconSize16 = FVector2D(16.0f, 16.0f);
318 Возвращает SNew(SImage) .Image(Brush) .ColorAndOpacity(IconColor) .ToolTipText(GetCategory()) .DesiredSizeOverride(IconSize16)
```

<a id="sym-676520"></a>

## Metasound::Editor::FFindInMetasoundResult::GetCommentText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 325 · function

```
FString Metasound::Editor::FFindInMetasoundResult::GetCommentText() const
```

AST · строки 325–328

```
327 Возвращает CommentText
```

<a id="sym-676521"></a>

## Metasound::Editor::FFindInMetasoundResult::GetValueText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 330 · function

```
FText Metasound::Editor::FFindInMetasoundResult::GetValueText()
```

AST · строки 330–471

```
332 Объявляет — using namespace Frontend;
334 Если (!ValueText.IsEmpty())
336   Возвращает ValueText
339 Объявляет — bool bIsOverriddenLiteral = false;
342 Объявляет — const UEdGraphPin* ResolvedPin = Pin.Get();
343 Объявляет — const UMetasoundEditorGraphMemberNode* MemberNode = Cast<UMetasoundEditorGraphMemberNode>(GraphNode);
344 Если (!MemberNode && ResolvedPin)
346   Записывает в MemberNode значение Cast<UMetasoundEditorGraphMemberNode>(ResolvedPin->GetOwningNode())
350 Если (const UMetasoundEditorGraphMember* Member = GetMetaSoundGraphMember(MemberNode))
353   Если (Member->GetDataType() != GetMetasoundDataTypeName<FTrigger>())
356     Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Member->GetFrontendBuilderChecked();
359     Записывает в ValueText значение FText::FromString(FindInMetaSoundPrivate::GetMemberLiteralString(Member, /*bUseFullValueString=*/false))
362     Если (const UMetasoundEditorGraphInput* Input = Cast<UMetasoundEditorGraphInput>(Member))
364       Если (const FPresetVertexMetadata* VertexMetadata = DocBuilder.FindConstVertexMetadata<FPresetVertexMetadata>(Input->NodeID))
366         Записывает в bIsOverriddenLiteral значение VertexMetadata->bOverrideInheritedDefault
371     Если (const UMetasoundEditorGraphVariable* Variable = Cast<UMetasoundEditorGraphVariable>(Member))
373       Объявляет — const FMetasoundFrontendVariable* FrontendVariable = DocBuilder.FindGraphVariable(Variable->GetMemberName());
374       Если (FrontendVariable)
376         Объявляет — auto IsMutatorNode = [&FrontendVariable](const UMetasoundEditorGraphMemberNode* Node) { return Node->GetNodeID() == FrontendVariable->MutatorNodeID; };
380         Объявляет — TArray<UMetasoundEditorGraphMemberNode*> Nodes = Variable->GetNodes();
381         Если ( UMetasoundEditorGraphMemberNode** MutatorNode = Nodes.FindByPredicate(IsMutatorNode))
383           Если (*MutatorNode && (*MutatorNode)->Pins[0]->HasAnyConnections())
385             Записывает в ValueText значение LOCTEXT("FindMetasound_VariableSetterConnectedDescription", "(See value from variable setter node connection)")
393 Иначе
393   Если (ResolvedPin)
395     Объявляет — const bool bIsUnconnectedInputPin = ResolvedPin->Direction == EGPD_Input && ResolvedPin->LinkedTo.Num() == 0;
396     Если (bIsUnconnectedInputPin)
398       Если (ResolvedPin->DefaultObject)
400         Объявляет — const AActor* DefaultActor = Cast<AActor>(ResolvedPin->DefaultObject);
401         Записывает в ValueText значение FText::FromString(DefaultActor ? *DefaultActor->GetActorLabel() : *ResolvedPin->DefaultObject->GetName())
403       Иначе
403         Если (!ResolvedPin->AutogeneratedDefaultValue.IsEmpty())
405           Записывает в ValueText значение FText::FromString(ResolvedPin->AutogeneratedDefaultValue)
407         Иначе
407           Если (!ResolvedPin->DefaultTextValue.IsEmpty())
409             Записывает в ValueText значение FText::FromString(ResolvedPin->DefaultTextValue.ToString())
412           Иначе
412             Если (ResolvedPin->PinType.PinCategory.ToString().Equals(TEXT("Int32")))
415               Записывает в ValueText значение FText::FromString(FindInMetaSoundPrivate::GetEnumPinValueString(*ResolvedPin))
418       Если (ValueText.IsEmpty() && !ResolvedPin->DefaultValue.IsEmpty())
421         Если (ResolvedPin->PinType.PinCategory != GetMetasoundDataTypeName<FTrigger>())
423           Записывает в ValueText значение FText::FromString(ResolvedPin->DefaultValue)
428       Если (const UMetasoundEditorGraphExternalNode* ExternalNode = Cast<UMetasoundEditorGraphExternalNode>(ResolvedPin->GetOwningNode()))
430         Если (ResolvedPin->Direction == EGPD_Input)
432           Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = FGraphBuilder::GetBuilderFromPinChecked(*ResolvedPin).GetConstBuilder();
433           Объявляет — FMetasoundFrontendVertexHandle InputVertexHandle = FGraphBuilder::GetPinVertexHandle(DocBuilder, ResolvedPin);
434           Вызывает check(InputVertexHandle.IsSet())
435           Объявляет — const FMetasoundFrontendVertex* InputVertex = DocBuilder.FindNodeInput(InputVertexHandle.NodeID, InputVertexHandle.VertexID);
436           Вызывает check(InputVertex)
437           Объявляет — const FMetasoundFrontendVertexLiteral* DefaultLiteral = DocBuilder.FindNodeInputDefault(InputVertexHandle.NodeID, InputVertex->Name);
438           Если (DefaultLiteral)
440             Объявляет — FMetasoundFrontendLiteral Literal = DefaultLiteral->Value;
442             Объявляет — const bool bIsDefaultConstructed = Literal.GetType() == EMetasoundFrontendLiteralType::None;
443             Если (!bIsDefaultConstructed)
445               Записывает в bIsOverriddenLiteral значение true
449             Если (Literal.GetType() == EMetasoundFrontendLiteralType::UObject)
451               Объявляет — UObject* Object = nullptr;
452               Вызывает Literal.TryGet(Object)
453               Если (Object)
455                 Объявляет — FString ObjectName;
456                 Вызывает Object->GetName(ObjectName)
457                 Записывает в ValueText значение FText::FromString(ObjectName)
466 Если (bIsOverriddenLiteral)
468   Записывает в ValueText значение FText::Format(LOCTEXT("FindMetasound_OverriddenValueDescriptionFormat", "{0} (overridden)"), ValueText)
470 Возвращает ValueText
```

<a id="sym-676522"></a>

## Metasound::Editor::FFindInMetasoundResult::GetValueText::__anonc0f5ad910302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 377 · function

```
Metasound::Editor::FFindInMetasoundResult::GetValueText::__anonc0f5ad910302(const UMetasoundEditorGraphMemberNode* Node)
```

Лямбда AST · строки 377–379

```
376 Захват лямбды — [&FrontendVariable]
378 Возвращает Node->GetNodeID() == FrontendVariable->MutatorNodeID
```

<a id="sym-676523"></a>

## Metasound::Editor::FFindInMetasoundResult::GetValueTooltipText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 473 · function

```
FText Metasound::Editor::FFindInMetasoundResult::GetValueTooltipText()
```

AST · строки 473–515

```
478 Объявляет — const UEdGraphPin* ResolvedPin = Pin.Get();
479 Объявляет — UMetasoundEditorGraphMemberNode* MemberNode = Cast<UMetasoundEditorGraphMemberNode>(GraphNode);
480 Если (!MemberNode && ResolvedPin)
482   Записывает в MemberNode значение Cast<UMetasoundEditorGraphMemberNode>(ResolvedPin->GetOwningNode())
486 Если (const UMetasoundEditorGraphMember* Member = GetMetaSoundGraphMember(MemberNode))
489   Возвращает FText::FromString(FindInMetaSoundPrivate::GetMemberLiteralString(Member, /*bUseFullValueString=*/true))
492 Иначе
492   Если (ResolvedPin)
495     Если (const UMetasoundEditorGraphExternalNode* ExternalNode = Cast<UMetasoundEditorGraphExternalNode>(ResolvedPin->GetOwningNode()))
497       Если (ResolvedPin->Direction == EGPD_Input)
499         Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = FGraphBuilder::GetBuilderFromPinChecked(*ResolvedPin).GetConstBuilder();
500         Объявляет — FMetasoundFrontendVertexHandle InputVertexHandle = FGraphBuilder::GetPinVertexHandle(DocBuilder, ResolvedPin);
501         Вызывает check(InputVertexHandle.IsSet())
502         Объявляет — const FMetasoundFrontendVertex* InputVertex = DocBuilder.FindNodeInput(InputVertexHandle.NodeID, InputVertexHandle.VertexID);
503         Вызывает check(InputVertex)
505         Если (const FMetasoundFrontendVertexLiteral* DefaultLiteral = DocBuilder.FindNodeInputDefault(InputVertexHandle.NodeID, InputVertex->Name))
507           Возвращает FText::FromString(DefaultLiteral->Value.ToString())
514 Возвращает GetValueText()
```

<a id="sym-676524"></a>

## Metasound::Editor::FFindInMetasoundResult::GetMetaSoundGraphMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 517 · function

```
const UMetasoundEditorGraphMember * Metasound::Editor::FFindInMetasoundResult::GetMetaSoundGraphMember(const UEdGraphNode * EdGraphNode)
```

AST · строки 517–524

```
519 Если (const UMetasoundEditorGraphMemberNode* MemberNode = Cast<UMetasoundEditorGraphMemberNode>(EdGraphNode))
521   Возвращает Cast<UMetasoundEditorGraphMember>(MemberNode->GetMember())
523 Возвращает nullptr
```

<a id="sym-676525"></a>

## Metasound::Editor::SFindInMetasound::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 526 · function

```
void Metasound::Editor::SFindInMetasound::Construct(const FArguments & InArgs,TSharedPtr<FEditor> InMetaSoundEditor)
```

AST · строки 526–564

```
528 Записывает в MetaSoundEditorPtr значение InMetaSoundEditor
530 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ SAssignNew(SearchTextField, SSearchBox) .HintText(LOCTEXT("FindMetasound_GraphSearchHint", "Search")) .OnTextChanged(this, &SFindInMetasound::OnSearchTextChanged) .OnTextCommitted(this, &SFindInMetasound::OnSearchTextCommitted) .DelayChangeNotificationsWhileTyping(false) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.f, 4.f, 0.f, 0.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SAssignNew(TreeView, STreeViewType) .TreeItemsSource(&ItemsFound) .OnGenerateRow(this, &SFindInMetasound::OnGenerateRow) .OnGetChildren(this, &SFindInMetasound::OnGetChildren) .OnSelectionChanged(this, &SFindInMetasound::OnTreeSelectionChanged) .OnMouseButtonDoubleClick(this, &SFindInMetasound::OnTreeSelectionDoubleClick) .SelectionMode(ESelectionMode::Single) ] ] ]
```

<a id="sym-676526"></a>

## Metasound::Editor::SFindInMetasound::FocusForUse

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 566 · function

```
void Metasound::Editor::SFindInMetasound::FocusForUse()
```

AST · строки 566–574

```
569 Объявляет — FWidgetPath FilterTextBoxWidgetPath;
570 Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(SearchTextField.ToSharedRef(), FilterTextBoxWidgetPath)
573 Вызывает FSlateApplication::Get().SetKeyboardFocus(FilterTextBoxWidgetPath, EFocusCause::SetDirectly)
```

<a id="sym-676527"></a>

## Metasound::Editor::SFindInMetasound::FocusForUse

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 576 · function

```
void Metasound::Editor::SFindInMetasound::FocusForUse(const FString & NewSearchTerms)
```

AST · строки 576–585

```
578 Вызывает FocusForUse()
580 Если (!NewSearchTerms.IsEmpty())
582   Вызывает SearchTextField->SetText(FText::FromString(NewSearchTerms))
583   Вызывает InitiateSearch()
```

<a id="sym-676528"></a>

## Metasound::Editor::SFindInMetasound::OnSearchTextChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 587 · function

```
void Metasound::Editor::SFindInMetasound::OnSearchTextChanged(const FText & Text)
```

AST · строки 587–590

```
589 Записывает в SearchValue значение Text.ToString()
```

<a id="sym-676529"></a>

## Metasound::Editor::SFindInMetasound::OnSearchTextCommitted

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 592 · function

```
void Metasound::Editor::SFindInMetasound::OnSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 592–598

```
594 Если (CommitType == ETextCommit::OnEnter)
596   Вызывает InitiateSearch()
```

<a id="sym-676530"></a>

## Metasound::Editor::SFindInMetasound::InitiateSearch

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 600 · function

```
void Metasound::Editor::SFindInMetasound::InitiateSearch()
```

AST · строки 600–659

```
602 Объявляет — TArray<FString> Tokens;
603 Если (SearchValue.Contains("\"") && SearchValue.ParseIntoArray(Tokens, TEXT("\""), true) > 0)
605   Перебор — for (auto &TokenIt : Tokens)
608     Записывает в TokenIt значение TokenIt.TrimQuotes()
610     Записывает в TokenIt значение TokenIt.Replace(TEXT(" "), TEXT(""))
615   Операция — struct FRemoveMatchingStrings { bool operator()(const FString& RemovalCandidate) const { return RemovalCandidate.IsEmpty(); } }
622   Вызывает Tokens.RemoveAll(FRemoveMatchingStrings())
624 Иначе
627   Вызывает SearchValue.ParseIntoArray(Tokens, TEXT(" "), true)
630 Цикл — for (auto It(ItemsFound.CreateIterator()); It; ++It)
632   Вызывает TreeView->SetItemExpansion(*It, false)
634 Вызывает ItemsFound.Empty()
635 Если (Tokens.Num() > 0)
637   Записывает в HighlightText значение FText::FromString(SearchValue)
638   Вызывает MatchTokens(Tokens)
642 Если (ItemsFound.Num() == 0)
644   Вызывает ItemsFound.Add(FSearchResult(MakeShared<FFindInMetasoundResult>(LOCTEXT("FindMetaSound_NoResults", "No Results found").ToString())))
646 Иначе
649   Объявляет — FText ResultsStats = FText::Format(LOCTEXT("FindMetaSound_NumResultsFmt", "{0} Result(s): {1} Matching Node(s), {2} Matching Pin(s)"), FoundNodeCount + FoundPinCount, FoundNodeCount, FoundPinCount);
650   Вызывает ItemsFound.Insert(FSearchResult(MakeShared<FFindInMetasoundResult>(ResultsStats.ToString())), 0)
653 Вызывает TreeView->RequestTreeRefresh()
655 Цикл — for (auto It(ItemsFound.CreateIterator()); It; ++It)
657   Вызывает TreeView->SetItemExpansion(*It, true)
```

<a id="sym-676531"></a>

## Metasound::Editor::SFindInMetasound::InitiateSearch::FRemoveMatchingStrings::operator ()

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 617 · function

```
bool Metasound::Editor::SFindInMetasound::InitiateSearch::FRemoveMatchingStrings::operator ()(const FString & RemovalCandidate) const
```

Возвращает результат RemovalCandidate.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 617–620

```
619 Возвращает RemovalCandidate.IsEmpty()
```

<a id="sym-676532"></a>

## Metasound::Editor::SFindInMetasound::MatchTokens

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 661 · function

```
void Metasound::Editor::SFindInMetasound::MatchTokens(const TArray<FString> & Tokens)
```

AST · строки 661–667

```
663 Вызывает RootSearchResult.Reset()
665 Объявляет — UEdGraph* Graph = MetaSoundEditorPtr.Pin()->GetGraphEditor()->GetCurrentGraph();
666 Вызывает MatchTokensInGraph(Graph, Tokens)
```

<a id="sym-676533"></a>

## Metasound::Editor::SFindInMetasound::MatchTokensInGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 669 · function

```
void Metasound::Editor::SFindInMetasound::MatchTokensInGraph(const UEdGraph * Graph,const TArray<FString> & Tokens)
```

AST · строки 669–836

```
671 Объявляет — using namespace Metasound::Frontend;
672 Если (!Graph)
674   Завершает вызов без значения
676 Записывает в RootSearchResult значение MakeShared<FFindInMetasoundResult>(FString("MetasoundRootResult"))
677 Записывает в FoundNodeCount значение 0
678 Записывает в FoundPinCount значение 0
680 Цикл — for (auto It(Graph->Nodes.CreateConstIterator()); It; ++It)
682   Объявляет — UEdGraphNode* Node = *It;
684   Объявляет — FString DisplayName;
685   Объявляет — FString NodeName = Node->GetNodeTitle(ENodeTitleType::FullTitle).ToString();
686   Объявляет — FString NodeType = Node->GetNodeTitle(ENodeTitleType::ListView).ToString();
687   Объявляет — FString DataTypeName;
688   Объявляет — FString MetadataString;
689   Объявляет — bool bIsMemberNode = false;
690   Если (const UMetasoundEditorGraphNode* MetaSoundNode = Cast<UMetasoundEditorGraphNode>(Node))
692     Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = MetaSoundNode->GetBuilderChecked().GetConstBuilder();
693     Записывает в DisplayName значение MetaSoundNode->GetDisplayName().ToString()
696     Если (const UMetasoundEditorGraphMember* MetaSoundMember = FFindInMetasoundResult::GetMetaSoundGraphMember(Node))
698       Записывает в bIsMemberNode значение true
699       Записывает в DataTypeName значение MetaSoundMember->GetDataType().ToString()
700       Записывает в NodeName значение MetaSoundMember->GetMemberName().ToString()
702       Если (const UMetasoundEditorGraphVariableNode* VariableNode = Cast<UMetasoundEditorGraphVariableNode>(MetaSoundNode))
704         Записывает в NodeName значение VariableNode->GetBreadcrumb().ClassName.ToString()
705         Выбор ветви — switch (VariableNode->GetClassType())
707           Ветка EMetasoundFrontendClassType::VariableMutator
709             Записывает в NodeType значение TEXT("Variable (Set)")
710             Выходит из ближайшего цикла или switch — break;
712           Ветка EMetasoundFrontendClassType::VariableAccessor
714             Записывает в NodeType значение TEXT("Variable (Get)")
715             Выходит из ближайшего цикла или switch — break;
717           Ветка EMetasoundFrontendClassType::VariableDeferredAccessor
719             Записывает в NodeType значение TEXT("Variable (Get Delayed)")
720             Выходит из ближайшего цикла или switch — break;
723           Ветка default
724             Выходит из ближайшего цикла или switch — break;
726         Если (const UMetasoundEditorGraphVariable* MetaSoundVariable = Cast<UMetasoundEditorGraphVariable>(MetaSoundMember))
728           Записывает в DisplayName значение MetaSoundVariable->GetDisplayName().ToString()
733     Иначе
733       Если (const UMetasoundEditorGraphExternalNode* ExternalNode = Cast<UMetasoundEditorGraphExternalNode>(Node))
735         Если (const FMetasoundFrontendNode* FrontendNode = DocBuilder.FindNode(ExternalNode->GetNodeID()))
737           Если (const FMetasoundFrontendClass* Class = DocBuilder.FindDependency(FrontendNode->ClassID))
739             Перебор — for (const FText& Keyword : Class->Metadata.GetKeywords())
741               Обновляет MetadataString операцией += с Keyword.ToString()
743             Перебор — for (const FText& CategoryHierarchy : Class->Metadata.GetCategoryHierarchy())
745               Обновляет MetadataString операцией += с CategoryHierarchy.ToString()
752   Объявляет — FString NodeResultName;
753   Если (!DisplayName.IsEmpty())
756     Если (bIsMemberNode)
758       Записывает в NodeResultName значение DisplayName + " - " + NodeType
760     Иначе
762       Записывает в NodeResultName значение DisplayName
765   Иначе
767     Записывает в NodeResultName значение NodeName + " - " + NodeType
770   Объявляет — FSearchResult NodeResult;
772   Объявляет — FString NodeSearchString = NodeName + NodeType + Node->NodeComment + DisplayName + DataTypeName + MetadataString;
773   Записывает в NodeSearchString значение NodeSearchString.Replace(TEXT(" "), TEXT(""))
775   Объявляет — bool bNodeMatchesSearch = StringMatchesSearchTokens(Tokens, NodeSearchString);
776   Если (bNodeMatchesSearch)
778     Записывает в NodeResult значение MakeShared<FFindInMetasoundResult>(NodeResultName, RootSearchResult, Node)
779     Операция — FoundNodeCount++
782   Цикл — for (TArray<UEdGraphPin*>::TIterator PinIt(Node->Pins); PinIt; ++PinIt)
784     Объявляет — UEdGraphPin* Pin = *PinIt;
785     Если (Pin && Pin->PinFriendlyName.CompareTo(FText::FromString(TEXT(" "))) != 0)
787       Объявляет — FText PinDisplayName = Pin->GetSchema()->GetPinDisplayName(Pin);
788       Объявляет — FString PinCategory = Pin->PinType.PinCategory.ToString();
790       Объявляет — FString PinValueString;
793       Объявляет — FString PinDataTypeName;
794       Если (const UMetasoundEditorGraphMember* MetaSoundMember = FFindInMetasoundResult::GetMetaSoundGraphMember(Node))
796         Записывает в PinDataTypeName значение MetaSoundMember->GetDataType().ToString()
797         Записывает в PinValueString значение FindInMetaSoundPrivate::GetMemberLiteralString(MetaSoundMember, /*bUseFullValueString=*/true)
799       Иначе
799         Если (PinCategory.Equals(TEXT("Int32")))
802           Объявляет — const FString EnumValueString = FindInMetaSoundPrivate::GetEnumPinValueString(*Pin);
803           Если (!EnumValueString.IsEmpty())
805             Записывает в PinValueString значение EnumValueString
809       Объявляет — FString PinSearchString = PinDisplayName.ToString() + Pin->PinName.ToString() + Pin->PinFriendlyName.ToString() + Pin->DefaultValue + PinCategory + Pin->PinType.PinSubCategory.ToString() + PinDataTypeName + (Pin->PinType.PinSubCategoryObject.IsValid() ? Pin->PinType.PinSubCategoryObject.Get()->GetFullName() : TEXT("")) + PinValueString;
811       Записывает в PinSearchString значение PinSearchString.Replace(TEXT(" "), TEXT(""))
812       Если (StringMatchesSearchTokens(Tokens, PinSearchString))
814         Если (!NodeResult.IsValid())
816           Записывает в NodeResult значение MakeShared<FFindInMetasoundResult>(NodeResultName, RootSearchResult, Node)
818         Объявляет — FSearchResult PinResult(MakeShared<FFindInMetasoundResult>(PinDisplayName.ToString(), NodeResult, Pin));
819         Вызывает NodeResult->Children.Add(PinResult)
820         Операция — FoundPinCount++
826   Если (bNodeMatchesSearch || (NodeResult.IsValid() && NodeResult->Children.Num() > 0))
828     Вызывает ItemsFound.Add(NodeResult)
832 Перебор — for (const UEdGraph* Subgraph : Graph->SubGraphs)
834   Вызывает MatchTokensInGraph(Subgraph, Tokens)
```

<a id="sym-676534"></a>

## Metasound::Editor::SFindInMetasound::OnGenerateRow

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 838 · function

```
TSharedRef<ITableRow> Metasound::Editor::SFindInMetasound::OnGenerateRow(FSearchResult InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 838–883

```
840 Объявляет — TSharedRef< SHorizontalBox> TableRowBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f) [ InItem->CreateIcon() ] + SHorizontalBox::Slot() .FillWidth(1) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2) [ SNew(STextBlock) .Text(FText::FromString(InItem->Value)) .HighlightText(HighlightText) .ToolTipText(FText::Format(LOCTEXT("FindMetasound_ResultSearchToolTipFmt", "{0}: {1}"), InItem->GetCategory(), FText::FromString(InItem->Value))) ];
862 Если (InItem->Pin.Get() || InItem->Children.Num() == 0)
864   Объявляет — const FText ValueTooltip = InItem->GetCommentText().IsEmpty() ? InItem->GetValueTooltipText() : FText::Format(LOCTEXT("FindMetasound_NodeValueWithCommentFmt", "[Comment: {0}]\n{1}"), FText::FromString(InItem->GetCommentText()), InItem->GetValueTooltipText());
867   Операция — TableRowBox->AddSlot() .FillWidth(1) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2) [ SNew(STextBlock) .Text(InItem->GetValueText()) .HighlightText(HighlightText) .ToolTipText(ValueTooltip) ]
879 Возвращает SNew(STableRow<TSharedPtr<FFindInMetasoundResult>>, OwnerTable) [ TableRowBox ]
```

<a id="sym-676535"></a>

## Metasound::Editor::SFindInMetasound::OnGetChildren

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 885 · function

```
void Metasound::Editor::SFindInMetasound::OnGetChildren(FSearchResult InItem,TArray<FSearchResult> & OutChildren)
```

AST · строки 885–888

```
887 Обновляет OutChildren операцией += с InItem->Children
```

<a id="sym-676536"></a>

## Metasound::Editor::SFindInMetasound::OnTreeSelectionChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 890 · function

```
void Metasound::Editor::SFindInMetasound::OnTreeSelectionChanged(FSearchResult Item,ESelectInfo::Type)
```

AST · строки 890–896

```
892 Если (Item.IsValid())
894   Вызывает Item->OnClick(MetaSoundEditorPtr)
```

<a id="sym-676537"></a>

## Metasound::Editor::SFindInMetasound::OnTreeSelectionDoubleClick

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 898 · function

```
void Metasound::Editor::SFindInMetasound::OnTreeSelectionDoubleClick(FSearchResult Item)
```

AST · строки 898–904

```
900 Если (Item.IsValid())
902   Вызывает Item->OnClick(MetaSoundEditorPtr)
```

<a id="sym-676538"></a>

## Metasound::Editor::SFindInMetasound::StringMatchesSearchTokens

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/FindInMetasound.cpp, строка 906 · function

```
bool Metasound::Editor::SFindInMetasound::StringMatchesSearchTokens(const TArray<FString> & Tokens,const FString & ComparisonString)
```

AST · строки 906–920

```
908 Объявляет — bool bFoundAllTokens = true;
910 Цикл — for (auto TokIT(Tokens.CreateConstIterator()); TokIT; ++TokIT)
912   Объявляет — const FString& Token = *TokIT;
913   Если (!ComparisonString.Contains(Token))
915     Записывает в bFoundAllTokens значение false
916     Выходит из ближайшего цикла или switch — break;
919 Возвращает bFoundAllTokens
```

<a id="sym-676539"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::IsInternalMetaSoundPinCategory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 34 · function

```
bool Metasound::Editor::FMetaSoundGraphPanelPinFactory::IsInternalMetaSoundPinCategory(FName InPinCategoryName)
```

AST · строки 34–41

```
36 Возвращает InPinCategoryName == PinCategoryAudio || InPinCategoryName == PinCategoryTime || InPinCategoryName == PinCategoryTimeArray || InPinCategoryName == PinCategoryTrigger || InPinCategoryName == PinCategoryWaveTable
```

<a id="sym-676540"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::FMetaSoundGraphPanelPinFactory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 43 · function

```
Metasound::Editor::FMetaSoundGraphPanelPinFactory::FMetaSoundGraphPanelPinFactory()
```

Передаёт управление RegisterCorePinTypes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает RegisterCorePinTypes()
```

<a id="sym-676541"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::CreatePin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 48 · function

```
TSharedPtr<SGraphPin> Metasound::Editor::FMetaSoundGraphPanelPinFactory::CreatePin(UEdGraphPin * InPin) const
```

AST · строки 48–89

```
50 Если (!InPin)
52   Возвращает nullptr
55 Объявляет — const UMetasoundEditorGraphNode* MetaSoundNode = Cast<UMetasoundEditorGraphNode>(InPin->GetOwningNode());
56 Если (!MetaSoundNode)
58   Возвращает nullptr
62 Объявляет — const Frontend::FDataTypeRegistryInfo RegistryInfo = MetaSoundNode->GetPinDataTypeInfo(*InPin);
63 Если (const FOnCreateMetaSoundPinWidget* DataTypeDelegate = DataTypeToWidgetDelegateMap.Find(RegistryInfo.DataTypeName))
65   Если (DataTypeDelegate->IsBound())
67     Объявляет — TSharedPtr<SGraphPin> PinWidget = DataTypeDelegate->Execute(InPin);
68     Если (PinWidget.IsValid())
70       Возвращает PinWidget
75 Объявляет — const FName& PinCategory = InPin->PinType.PinCategory;
76 Если (const FOnCreateMetaSoundPinWidget* CategoryDelegate = CategoryToWidgetDelegateMap.Find(PinCategory))
78   Если (CategoryDelegate->IsBound())
80     Объявляет — TSharedPtr<SGraphPin> PinWidget = CategoryDelegate->Execute(InPin);
81     Если (PinWidget.IsValid())
83       Возвращает PinWidget
88 Возвращает nullptr
```

<a id="sym-676542"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::FindPinType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 91 · function

```
const FEdGraphPinType * Metasound::Editor::FMetaSoundGraphPanelPinFactory::FindPinType(FName InDataTypeName) const
```

AST · строки 91–99

```
93 Если (const FPinConfiguration* PinConfiguration = PinTypes.Find(InDataTypeName))
95   Возвращает &PinConfiguration->PinType
98 Возвращает nullptr
```

<a id="sym-676543"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::GetChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 101 · function

```
TSharedRef<FMetaSoundGraphPanelPinFactory> Metasound::Editor::FMetaSoundGraphPanelPinFactory::GetChecked()
```

AST · строки 101–105

```
103 Объявляет — IMetasoundEditorModule& EditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
104 Возвращает StaticCastSharedRef<FMetaSoundGraphPanelPinFactory>(EditorModule.GetGraphPanelPinFactory())
```

<a id="sym-676544"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::GetCustomPinIcons

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 107 · function

```
bool Metasound::Editor::FMetaSoundGraphPanelPinFactory::GetCustomPinIcons(UEdGraphPin * InPin,const FSlateBrush * & OutConnectedIcon,const FSlateBrush * & OutDisconnectedIcon) const
```

AST · строки 107–118

```
109 Если (InPin)
111   Если (const UMetasoundEditorGraphNode* MetaSoundNode = Cast<UMetasoundEditorGraphNode>(InPin->GetOwningNode()))
113     Объявляет — Frontend::FDataTypeRegistryInfo RegistryInfo = MetaSoundNode->GetPinDataTypeInfo(*InPin);
114     Возвращает GetCustomPinIcons(RegistryInfo.DataTypeName, OutConnectedIcon, OutDisconnectedIcon)
117 Возвращает false
```

<a id="sym-676545"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::GetCustomPinIcons

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 120 · function

```
bool Metasound::Editor::FMetaSoundGraphPanelPinFactory::GetCustomPinIcons(FName InDataType,const FSlateBrush * & OutConnectedIcon,const FSlateBrush * & OutDisconnectedIcon) const
```

AST · строки 120–131

```
122 Объявляет — const FPinConfiguration* PinConfiguration = PinTypes.Find(InDataType);
123 Если (!PinConfiguration || (!PinConfiguration->PinConnectedIcon && !PinConfiguration->PinDisconnectedIcon))
125   Возвращает false
128 Записывает в OutConnectedIcon значение PinConfiguration->PinConnectedIcon
129 Записывает в OutDisconnectedIcon значение PinConfiguration->PinDisconnectedIcon ? PinConfiguration->PinDisconnectedIcon : PinConfiguration->PinConnectedIcon
130 Возвращает true
```

<a id="sym-676546"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::GetPinColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 133 · function

```
FLinearColor Metasound::Editor::FMetaSoundGraphPanelPinFactory::GetPinColor(const FEdGraphPinType & InPinType) const
```

AST · строки 133–190

```
135 Объявляет — const UMetasoundEditorSettings* Settings = GetDefault<UMetasoundEditorSettings>();
136 Вызывает check(Settings)
138 Если (InPinType.PinCategory == PinCategoryAudio)
140   Возвращает Settings->AudioPinTypeColor
143 Если (InPinType.PinCategory == PinCategoryBoolean)
145   Возвращает Settings->BooleanPinTypeColor
148 Если (InPinType.PinCategory == PinCategoryFloat)
150   Возвращает Settings->FloatPinTypeColor
153 Если (InPinType.PinCategory == PinCategoryInt32)
155   Возвращает Settings->IntPinTypeColor
158 Если (InPinType.PinCategory == PinCategoryObject)
160   Возвращает Settings->ObjectPinTypeColor
163 Если (InPinType.PinCategory == PinCategoryString)
165   Возвращает Settings->StringPinTypeColor
168 Если (InPinType.PinCategory == PinCategoryTime || InPinType.PinCategory == PinCategoryTimeArray)
170   Возвращает Settings->TimePinTypeColor
173 Если (InPinType.PinCategory == PinCategoryTrigger)
175   Возвращает Settings->TriggerPinTypeColor
178 Если (InPinType.PinCategory == PinCategoryWaveTable)
180   Возвращает Settings->WaveTablePinTypeColor
184 Если (const FLinearColor* CustomColor = CustomCategoryColors.Find(InPinType.PinCategory))
186   Возвращает *CustomColor
189 Возвращает Settings->DefaultPinTypeColor
```

<a id="sym-676547"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCorePinTypes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 192 · function

```
void Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCorePinTypes()
```

AST · строки 192–335

```
194 Объявляет — using namespace Frontend;
196 Вызывает RegisterCategoryPin(PinCategoryBoolean, FOnCreateMetaSoundPinWidget::CreateLambda([](UEdGraphPin* Pin) { return SNew(SMetasoundGraphPinBool, Pin); }))
201 Вызывает RegisterCategoryPin(PinCategoryFloat, FOnCreateMetaSoundPinWidget::CreateLambda([](UEdGraphPin* Pin) { return SNew(SMetasoundGraphPinFloat, Pin); }))
206 Вызывает RegisterCategoryPin(PinCategoryTime, FOnCreateMetaSoundPinWidget::CreateLambda([](UEdGraphPin* Pin) { return SNew(SMetasoundGraphPinFloat, Pin); }))
211 Вызывает RegisterCategoryPin(PinCategoryInt32, FOnCreateMetaSoundPinWidget::CreateLambda([](UEdGraphPin* Pin) -> TSharedPtr<SGraphPin> { if (SMetasoundGraphEnumPin::FindEnumInterfaceFromPin(Pin)) { return SNew(SMetasoundGraphEnumPin, Pin); } return SNew(SMetasoundGraphPinInteger, Pin); }))
220 Вызывает RegisterCategoryPin(PinCategoryObject, FOnCreateMetaSoundPinWidget::CreateLambda([](UEdGraphPin* Pin) { return SNew(SMetasoundGraphPinObject, Pin); }))
225 Вызывает RegisterCategoryPin(PinCategoryString, FOnCreateMetaSoundPinWidget::CreateLambda([](UEdGraphPin* Pin) { return SNew(SMetasoundGraphPinString, Pin); }))
230 Вызывает RegisterCategoryPin(PinCategoryAudio, FOnCreateMetaSoundPinWidget::CreateLambda([](UEdGraphPin* Pin) { return SNew(SMetasoundGraphPin, Pin); }))
235 Вызывает RegisterCategoryPin(PinCategoryTrigger, FOnCreateMetaSoundPinWidget::CreateLambda([](UEdGraphPin* Pin) { TSharedPtr<SGraphPin> PinWidget = SNew(SMetasoundGraphPin, Pin); const FSlateBrush& PinConnectedBrush = Style::GetSlateBrushSafe("MetasoundEditor.Graph.TriggerPin.Connected"); const FSlateBrush& PinDisconnectedBrush = Style::GetSlateBrushSafe("MetasoundEditor.Graph.TriggerPin.Disconnected"); PinWidget->SetCustomPinIcon(&PinConnectedBrush, &PinDisconnectedBrush); return PinWidget; }))
245 Объявляет — const IDataTypeRegistry& DataTypeRegistry = IDataTypeRegistry::Get();
247 Объявляет — TArray<FName> DataTypeNames;
248 Вызывает DataTypeRegistry.GetRegisteredDataTypeNames(DataTypeNames)
250 Перебор — for (FName DataTypeName : DataTypeNames)
252   Объявляет — FDataTypeRegistryInfo RegistryInfo;
253   Если (ensure(DataTypeRegistry.GetDataTypeInfo(DataTypeName, RegistryInfo)))
255     Объявляет — FName PinCategory = DataTypeName;
256     Объявляет — FName PinSubCategory;
258     Если (!IsInternalMetaSoundPinCategory(PinCategory))
260       Выбор ветви — switch (RegistryInfo.PreferredLiteralType)
262         Ветка ELiteralType::Boolean
263         Ветка ELiteralType::BooleanArray
265           Записывает в PinCategory значение PinCategoryBoolean
267           Выходит из ближайшего цикла или switch — break;
269         Ветка ELiteralType::Float
271           Записывает в PinCategory значение PinCategoryFloat
273           Выходит из ближайшего цикла или switch — break;
275         Ветка ELiteralType::FloatArray
277           Если (RegistryInfo.bIsArrayType)
279             Записывает в PinCategory значение PinCategoryFloat
282           Выходит из ближайшего цикла или switch — break;
284         Ветка ELiteralType::Integer
286           Записывает в PinCategory значение PinCategoryInt32
288           Выходит из ближайшего цикла или switch — break;
290         Ветка ELiteralType::IntegerArray
292           Если (RegistryInfo.bIsArrayType)
294             Записывает в PinCategory значение PinCategoryInt32
297           Выходит из ближайшего цикла или switch — break;
299         Ветка ELiteralType::String
301           Записывает в PinCategory значение PinCategoryString
303           Выходит из ближайшего цикла или switch — break;
305         Ветка ELiteralType::StringArray
307           Если (RegistryInfo.bIsArrayType)
309             Записывает в PinCategory значение PinCategoryString
312           Выходит из ближайшего цикла или switch — break;
314         Ветка ELiteralType::UObjectProxy
315         Ветка ELiteralType::UObjectProxyArray
317           Записывает в PinCategory значение PinCategoryObject
319           Выходит из ближайшего цикла или switch — break;
321         Ветка ELiteralType::None
322         Ветка ELiteralType::NoneArray
323         Ветка ELiteralType::Invalid
324         Ветка default
326           Операция — static_assert(static_cast<int32>(ELiteralType::Invalid) == 12, "Possible missing binding of pin category to primitive type");
328           Выходит из ближайшего цикла или switch — break;
332     Вызывает RegisterPin(DataTypeName, FGraphPinParams { .PinCategory = PinCategory, .PinSubCategory = PinSubCategory })
```

<a id="sym-676548"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCorePinTypes::__anon4f51ad1a0102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 197 · function

```
Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCorePinTypes::__anon4f51ad1a0102(UEdGraphPin* Pin)
```

Лямбда AST · строки 197–199

```
196 Захват лямбды — []
198 Возвращает SNew(SMetasoundGraphPinBool, Pin)
```

<a id="sym-676549"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCorePinTypes::__anon4f51ad1a0202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 202 · function

```
Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCorePinTypes::__anon4f51ad1a0202(UEdGraphPin* Pin)
```

Лямбда AST · строки 202–204

```
201 Захват лямбды — []
203 Возвращает SNew(SMetasoundGraphPinFloat, Pin)
```

<a id="sym-676550"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCorePinTypes::__anon4f51ad1a0302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 207 · function

```
Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCorePinTypes::__anon4f51ad1a0302(UEdGraphPin* Pin)
```

Лямбда AST · строки 207–209

```
206 Захват лямбды — []
208 Возвращает SNew(SMetasoundGraphPinFloat, Pin)
```

<a id="sym-676551"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCorePinTypes::__anon4f51ad1a0402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 212 · function

```
TSharedPtr<SGraphPin> Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCorePinTypes::__anon4f51ad1a0402(UEdGraphPin* Pin)
```

Лямбда AST · строки 212–218

```
211 Захват лямбды — []
213 Если (SMetasoundGraphEnumPin::FindEnumInterfaceFromPin(Pin))
215   Возвращает SNew(SMetasoundGraphEnumPin, Pin)
217 Возвращает SNew(SMetasoundGraphPinInteger, Pin)
```

<a id="sym-676552"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCorePinTypes::__anon4f51ad1a0502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 221 · function

```
Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCorePinTypes::__anon4f51ad1a0502(UEdGraphPin* Pin)
```

Лямбда AST · строки 221–223

```
220 Захват лямбды — []
222 Возвращает SNew(SMetasoundGraphPinObject, Pin)
```

<a id="sym-676553"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCorePinTypes::__anon4f51ad1a0602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 226 · function

```
Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCorePinTypes::__anon4f51ad1a0602(UEdGraphPin* Pin)
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — []
227 Возвращает SNew(SMetasoundGraphPinString, Pin)
```

<a id="sym-676554"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCorePinTypes::__anon4f51ad1a0702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 231 · function

```
Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCorePinTypes::__anon4f51ad1a0702(UEdGraphPin* Pin)
```

Лямбда AST · строки 231–233

```
230 Захват лямбды — []
232 Возвращает SNew(SMetasoundGraphPin, Pin)
```

<a id="sym-676555"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCorePinTypes::__anon4f51ad1a0802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 236 · function

```
Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCorePinTypes::__anon4f51ad1a0802(UEdGraphPin* Pin)
```

Лямбда AST · строки 236–242

```
235 Захват лямбды — []
237 Объявляет — TSharedPtr<SGraphPin> PinWidget = SNew(SMetasoundGraphPin, Pin);
238 Объявляет — const FSlateBrush& PinConnectedBrush = Style::GetSlateBrushSafe("MetasoundEditor.Graph.TriggerPin.Connected");
239 Объявляет — const FSlateBrush& PinDisconnectedBrush = Style::GetSlateBrushSafe("MetasoundEditor.Graph.TriggerPin.Disconnected");
240 Вызывает PinWidget->SetCustomPinIcon(&PinConnectedBrush, &PinDisconnectedBrush)
241 Возвращает PinWidget
```

<a id="sym-676556"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 337 · function

```
void Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterPin(FName InDataTypeName,const FGraphPinParams & Params)
```

AST · строки 337–365

```
339 Объявляет — using namespace Frontend;
340 Объявляет — FDataTypeRegistryInfo DataTypeInfo;
341 Если (!ensureMsgf(IDataTypeRegistry::Get().GetDataTypeInfo(InDataTypeName, DataTypeInfo), TEXT("Failed to find data type with name '%s'. Pin type not registered"), *InDataTypeName.ToString()))
343   Завершает вызов без значения
346 Объявляет — const FName PinCategory = Params.PinCategory.IsNone() ? PinCategoryObject : Params.PinCategory;
348 Объявляет — FEdGraphPinType PinType;
349 Записывает в PinType.PinCategory значение PinCategory
350 Записывает в PinType.PinSubCategory значение Params.PinSubCategory
351 Записывает в PinType.ContainerType значение DataTypeInfo.bIsArrayType ? EPinContainerType::Array : EPinContainerType::None
352 Записывает в PinType.PinSubCategoryObject значение IDataTypeRegistry::Get().GetUClassForDataType(InDataTypeName)
354 Объявляет — FPinConfiguration PinConfiguration;
355 Записывает в PinConfiguration.PinType значение PinType
356 Записывает в PinConfiguration.PinColor значение Params.PinColor ? TOptional<FLinearColor>(*Params.PinColor) : TOptional<FLinearColor>()
357 Записывает в PinConfiguration.PinConnectedIcon значение Params.PinConnectedIcon
358 Записывает в PinConfiguration.PinDisconnectedIcon значение Params.PinDisconnectedIcon
359 Вызывает PinTypes.Emplace(InDataTypeName, MoveTemp(PinConfiguration))
361 Если (Params.PinColor && !Params.PinCategory.IsNone())
363   Вызывает CustomCategoryColors.Add(Params.PinCategory, *Params.PinColor)
```

<a id="sym-676557"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::UnregisterPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 367 · function

```
void Metasound::Editor::FMetaSoundGraphPanelPinFactory::UnregisterPin(FName InDataTypeName)
```

AST · строки 367–392

```
369 Объявляет — FPinConfiguration RemovedConfig;
370 Если (PinTypes.RemoveAndCopyValue(InDataTypeName, RemovedConfig))
372   Объявляет — const FName& RemovedCategory = RemovedConfig.PinType.PinCategory;
373   Если (!RemovedCategory.IsNone() && RemovedConfig.PinColor.IsSet())
376     Объявляет — bool bCategoryStillInUse = false;
377     Перебор — for (const TPair<FName, FPinConfiguration>& Pair : PinTypes)
379       Если (Pair.Value.PinType.PinCategory == RemovedCategory && Pair.Value.PinColor.IsSet())
381         Записывает в bCategoryStillInUse значение true
382         Выходит из ближайшего цикла или switch — break;
386     Если (!bCategoryStillInUse)
388       Вызывает CustomCategoryColors.Remove(RemovedCategory)
```

<a id="sym-676558"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCategoryPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 394 · function

```
void Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCategoryPin(FName InPinCategory,FOnCreateMetaSoundPinWidget InDelegate)
```

AST · строки 394–398

```
396 Вызывает check(InDelegate.IsBound())
397 Вызывает CategoryToWidgetDelegateMap.Add(InPinCategory, MoveTemp(InDelegate))
```

<a id="sym-676559"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterDataTypePin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 400 · function

```
void Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterDataTypePin(FName InDataTypeName,FOnCreateMetaSoundPinWidget InDelegate)
```

AST · строки 400–404

```
402 Вызывает check(InDelegate.IsBound())
403 Вызывает DataTypeToWidgetDelegateMap.Add(InDataTypeName, MoveTemp(InDelegate))
```

<a id="sym-676560"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::UnregisterCategoryPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 406 · function

```
void Metasound::Editor::FMetaSoundGraphPanelPinFactory::UnregisterCategoryPin(FName InPinCategory)
```

Передаёт управление CategoryToWidgetDelegateMap.Remove с аргументами InPinCategory. Сам вызов записан как отдельная инструкция.

AST · строки 406–409

```
408 Вызывает CategoryToWidgetDelegateMap.Remove(InPinCategory)
```

<a id="sym-676561"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::UnregisterDataTypePin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.cpp, строка 411 · function

```
void Metasound::Editor::FMetaSoundGraphPanelPinFactory::UnregisterDataTypePin(FName InDataTypeName)
```

Передаёт управление DataTypeToWidgetDelegateMap.Remove с аргументами InDataTypeName. Сам вызов записан как отдельная инструкция.

AST · строки 411–414

```
413 Вызывает DataTypeToWidgetDelegateMap.Remove(InDataTypeName)
```

<a id="sym-676562"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::FMetaSoundGraphPanelPinFactory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.h, строка 12 · prototype

```
Metasound::Editor::FMetaSoundGraphPanelPinFactory::FMetaSoundGraphPanelPinFactory()
```

[Разбор связанной реализации](symbols-0677.md#sym-676540)

<a id="sym-676563"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::~FMetaSoundGraphPanelPinFactory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.h, строка 13 · prototype

```
Metasound::Editor::FMetaSoundGraphPanelPinFactory::~FMetaSoundGraphPanelPinFactory()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676564"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::CreatePin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.h, строка 15 · prototype

```
TSharedPtr<SGraphPin> Metasound::Editor::FMetaSoundGraphPanelPinFactory::CreatePin(UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676541)

<a id="sym-676565"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::FindPinType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.h, строка 17 · prototype

```
const FEdGraphPinType * Metasound::Editor::FMetaSoundGraphPanelPinFactory::FindPinType(FName InDataTypeName) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676542)

<a id="sym-676566"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::GetChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.h, строка 21 · prototype

```
TSharedRef<FMetaSoundGraphPanelPinFactory> Metasound::Editor::FMetaSoundGraphPanelPinFactory::GetChecked()
```

[Разбор связанной реализации](symbols-0677.md#sym-676543)

Комментарий исходника

```
Convenience getter for returning concrete private implementation
from owning editor module and casting accordingly.
```

<a id="sym-676567"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::GetCustomPinIcons

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.h, строка 23 · prototype

```
bool Metasound::Editor::FMetaSoundGraphPanelPinFactory::GetCustomPinIcons(UEdGraphPin * InPin,const FSlateBrush * & OutConnectedIcon,const FSlateBrush * & OutDisconnectedIcon) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676544)

<a id="sym-676568"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::GetCustomPinIcons

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.h, строка 24 · prototype

```
bool Metasound::Editor::FMetaSoundGraphPanelPinFactory::GetCustomPinIcons(FName InDataType,const FSlateBrush * & OutConnectedIcon,const FSlateBrush * & OutDisconnectedIcon) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676545)

<a id="sym-676569"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::GetPinColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.h, строка 26 · prototype

```
FLinearColor Metasound::Editor::FMetaSoundGraphPanelPinFactory::GetPinColor(const FEdGraphPinType & InPinType) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676546)

<a id="sym-676570"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCategoryPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.h, строка 28 · prototype

```
void Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCategoryPin(FName InPinCategory,FOnCreateMetaSoundPinWidget InDelegate)
```

[Разбор связанной реализации](symbols-0677.md#sym-676558)

<a id="sym-676571"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::UnregisterCategoryPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.h, строка 29 · prototype

```
void Metasound::Editor::FMetaSoundGraphPanelPinFactory::UnregisterCategoryPin(FName InPinCategory)
```

[Разбор связанной реализации](symbols-0677.md#sym-676560)

<a id="sym-676572"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterDataTypePin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.h, строка 31 · prototype

```
void Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterDataTypePin(FName InDataTypeName,FOnCreateMetaSoundPinWidget InDelegate)
```

[Разбор связанной реализации](symbols-0677.md#sym-676559)

<a id="sym-676573"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::UnregisterDataTypePin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.h, строка 32 · prototype

```
void Metasound::Editor::FMetaSoundGraphPanelPinFactory::UnregisterDataTypePin(FName InDataTypeName)
```

[Разбор связанной реализации](symbols-0677.md#sym-676561)

<a id="sym-676574"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.h, строка 34 · prototype

```
void Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterPin(FName InDataTypeName,const FGraphPinParams & Params=FGraphPinParams{ })
```

[Разбор связанной реализации](symbols-0677.md#sym-676556)

<a id="sym-676575"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::UnregisterPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.h, строка 35 · prototype

```
void Metasound::Editor::FMetaSoundGraphPanelPinFactory::UnregisterPin(FName InDataTypeName)
```

[Разбор связанной реализации](symbols-0677.md#sym-676557)

<a id="sym-676576"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::IsInternalMetaSoundPinCategory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.h, строка 50 · prototype

```
bool Metasound::Editor::FMetaSoundGraphPanelPinFactory::IsInternalMetaSoundPinCategory(FName InPinCategoryName)
```

[Разбор связанной реализации](symbols-0677.md#sym-676539)

Комментарий исходника

```
Returns whether the given name is an internally-managed MetaSound pin category
```

<a id="sym-676577"></a>

## Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCorePinTypes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetaSoundGraphPanelPinFactory.h, строка 53 · prototype

```
void Metasound::Editor::FMetaSoundGraphPanelPinFactory::RegisterCorePinTypes()
```

[Разбор связанной реализации](symbols-0677.md#sym-676547)

<a id="sym-676578"></a>

## Metasound::Editor::AssetDefinitionsPrivate::GetClassBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 61 · function

```
const FSlateBrush * Metasound::Editor::AssetDefinitionsPrivate::GetClassBrush(const FAssetData & InAssetData,FName InClassName,bool bIsThumbnail=false)
```

AST · строки 61–81

```
63 Объявляет — using namespace Frontend;
65 Объявляет — const FMetaSoundAssetClassInfo ClassInfo(InAssetData);
66 Если (!ClassInfo.bIsValid)
68   Вызывает UE_LOGF(LogMetaSound, VeryVerbose, "ClassBrush for asset '%ls' may return incorrect preset icon. Asset requires reserialization.", *InAssetData.GetObjectPathString())
73 Объявляет — FString BrushName = FString::Printf(TEXT("MetasoundEditor.%s"), *InClassName.ToString());
74 Если (ClassInfo.DocInfo.bIsPreset)
76   Обновляет BrushName операцией += с TEXT(".Preset")
78 Обновляет BrushName операцией += с bIsThumbnail ? TEXT(".Thumbnail") : TEXT(".Icon")
80 Возвращает &Metasound::Editor::Style::GetSlateBrushSafe(FName(*BrushName))
```

<a id="sym-676579"></a>

## Metasound::Editor::AssetDefinitionsPrivate::ExecuteBrowseToPresetParentAsset

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 83 · function

```
void Metasound::Editor::AssetDefinitionsPrivate::ExecuteBrowseToPresetParentAsset(const FToolMenuContext & InContext)
```

AST · строки 83–101

```
85 Объявляет — using namespace Frontend;
87 Если (UObject* MetaSound = UContentBrowserAssetContextMenuContext::LoadSingleSelectedAsset<UObject>(InContext))
89   Если (UAssetEditorSubsystem* AssetSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
91     Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Frontend::IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(MetaSound);
92     Если (const FPresetTemplate* PresetTemplate = DocumentBuilder.GetConstTemplateAs<FPresetTemplate>())
94       Если (UObject* ParentObject = PresetTemplate->Parent.GetObject(); GEditor && ParentObject)
96         Вызывает GEditor->SyncBrowserToObjects(TArray<UObject*>{ ParentObject })
```

<a id="sym-676580"></a>

## Metasound::Editor::AssetDefinitionsPrivate::ExecuteOpenPresetParentAsset

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 103 · function

```
void Metasound::Editor::AssetDefinitionsPrivate::ExecuteOpenPresetParentAsset(const FToolMenuContext & InContext)
```

AST · строки 103–121

```
105 Объявляет — using namespace Frontend;
107 Если (UObject* MetaSound = UContentBrowserAssetContextMenuContext::LoadSingleSelectedAsset<UObject>(InContext))
109   Если (UAssetEditorSubsystem* AssetSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
111     Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Frontend::IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(MetaSound);
112     Если (const FPresetTemplate* PresetTemplate = DocumentBuilder.GetConstTemplateAs<FPresetTemplate>())
114       Если (UObject* ParentObject = PresetTemplate->Parent.GetObject())
116         Вызывает AssetSubsystem->OpenEditorForAsset(ParentObject)
```

<a id="sym-676581"></a>

## Metasound::Editor::AssetDefinitionsPrivate::ExecuteCreateMetaSoundWithTemplate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 124 · function

```
void Metasound::Editor::AssetDefinitionsPrivate::ExecuteCreateMetaSoundWithTemplate(const FToolMenuContext & MenuContext,TInstancedStruct<FMetaSoundFrontendDocumentTemplate> DocTemplate)
```

AST · строки 124–171

```
126 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
128   Объявляет — const UScriptStruct* DocTemplateStruct = DocTemplate.GetScriptStruct();
129   Вызывает check(DocTemplateStruct)
131   Объявляет — const FText DisplayName = DocTemplateStruct->GetDisplayNameText();
133   Объявляет — UMetaSoundBaseFactory* Factory = NewObject<TFactoryClass>();
134   Вызывает check(Factory)
135   Записывает в Factory->Template значение MoveTemp(DocTemplate)
136   Записывает в Factory->SelectedObjects значение Context->LoadSelectedObjects<UObject>()
138   Если (Factory->SelectedObjects.IsEmpty())
140     Завершает вызов без значения
143   Вызывает check(Factory->SelectedObjects.Last())
144   Объявляет — UObject* Outermost = Factory->SelectedObjects.Last()->GetOutermost();
145   Вызывает check(Outermost)
147   Объявляет — FString PackagePath;
148   Объявляет — FString AssetName;
149   Объявляет — const FString Suffix = TEXT("_") + ObjectTools::SanitizeObjectName(DisplayName.ToString());
150   Вызывает IAssetTools::Get().CreateUniqueAssetName(Outermost->GetName(), Suffix, PackagePath, AssetName)
152   Если (UObject* NewMetaSound = IAssetTools::Get().CreateAssetWithDialog(AssetName, FPackageName::GetLongPackagePath(PackagePath), Factory->GetSupportedClass(), Factory))
154     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
155     Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(TArray<UObject*>({ NewMetaSound }))
159     Если (ISourceControlModule::Get().IsEnabled())
161       Объявляет — constexpr bool bCheckDirty = false;
162       Объявляет — constexpr bool bPromptToSave = false;
163       Вызывает FEditorFileUtils::PromptForCheckoutAndSave({ NewMetaSound->GetPackage() }, bCheckDirty, bPromptToSave)
166   Иначе
168     Вызывает UE_LOGF(LogMetaSound, Display, "Error creating new asset when creating '%ls' or creation of MetaSound with template was canceled by user.", *AssetName)
```

<a id="sym-676582"></a>

## Metasound::Editor::AssetDefinitionsPrivate::ExecuteReassignClassName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 173 · function

```
void Metasound::Editor::AssetDefinitionsPrivate::ExecuteReassignClassName(const FToolMenuContext & MenuContext)
```

AST · строки 173–276

```
175 Объявляет — using namespace Frontend;
176 Объявляет — using namespace Engine;
177 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
179   Объявляет — FMetaSoundAssetManager& AssetManager = FMetaSoundAssetManager::GetChecked();
180   Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
181   Вызывает check(AssetEditorSubsystem)
182   Объявляет — const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
184   Объявляет — TArray<UPackage*> PackagesToCheckout;
187   Объявляет — TArray<FTopLevelAssetPath> ClassNames;
188   Вызывает IMetasoundUObjectRegistry::Get().IterateRegisteredUClasses([&ClassNames](UClass& InClass) { ClassNames.Add(InClass.GetClassPathName()); })
193   Объявляет — FARFilter MetaSoundFilter;
194   Записывает в MetaSoundFilter.ClassPaths значение ClassNames
195   Записывает в MetaSoundFilter.bRecursiveClasses значение true
198   Объявляет — const TArray<UObject*> Objects = Context->LoadSelectedObjects<UObject>();
199   Перебор — for (UObject* SelectedObject : Objects)
201     Если (!SelectedObject)
203       Переходит к следующей итерации — continue;
207     Объявляет — const FTopLevelAssetPath MetaSoundPath(SelectedObject);
208     Объявляет — TArray<FName> OnDiskReferencers;
209     Вызывает AssetRegistry.GetReferencers(MetaSoundPath.GetPackageName(), OnDiskReferencers)
211     Объявляет — TArray<FAssetData> MetaSoundReferencers;
212     Если (!OnDiskReferencers.IsEmpty())
214       Записывает в MetaSoundFilter.PackageNames значение OnDiskReferencers
215       Вызывает AssetRegistry.GetAssets(MetaSoundFilter, MetaSoundReferencers)
218     Объявляет — TArray<UObject*> ReferencingObjects;
219     Вызывает Algo::TransformIf(MetaSoundReferencers, ReferencingObjects, [](const FAssetData& InAssetData) { return InAssetData.GetAsset() != nullptr; }, [](const FAssetData& InAssetData) { return InAssetData.GetAsset(); })
230     Перебор — for (UObject* ReferencingObject : ReferencingObjects)
232       Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(ReferencingObject)
236     Объявляет — const TScriptInterface<IMetaSoundDocumentInterface> DocInterface(SelectedObject);
237     Если (const IMetaSoundDocumentInterface* Interface = DocInterface.GetInterface())
239       Объявляет — const FMetasoundFrontendClassMetadata& RootGraphMetadata = Interface->GetConstDocument().RootGraph.Metadata;
240       Объявляет — const FMetasoundFrontendVersionNumber& Version = RootGraphMetadata.GetVersion();
241       Объявляет — const FNodeRegistryKey OldRegistryKey(EMetasoundFrontendClassType::External, RootGraphMetadata.GetClassName(), Version);
243       Если (AssetManager.ReassignClassName(DocInterface))
245         Вызывает SelectedObject->MarkPackageDirty()
246         Вызывает PackagesToCheckout.Emplace(SelectedObject->GetPackage())
249         Объявляет — const FNodeRegistryKey NewRegistryKey(EMetasoundFrontendClassType::External, RootGraphMetadata.GetClassName(), Version);
250         Перебор — for (UObject* ReferencingObject : ReferencingObjects)
252           Если (AssetManager.ReplaceReferencesInAsset(ReferencingObject, OldRegistryKey, NewRegistryKey))
254             Вызывает ReferencingObject->MarkPackageDirty()
255             Вызывает PackagesToCheckout.Emplace(ReferencingObject->GetPackage())
257           Иначе
259             Вызывает UE_LOGF(LogMetaSound, Warning, "Could not replace references in MetaSound '%ls' after reassigning class name of MetaSound '%ls'", *ReferencingObject->GetFullName(), *SelectedObject->GetFullName())
263       Иначе
265         Вызывает UE_LOGF(LogMetaSound, Warning, "Could not reassign class name of MetaSound '%ls'", *SelectedObject->GetFullName())
271   Если (!PackagesToCheckout.IsEmpty())
273     Вызывает FEditorFileUtils::PromptToCheckoutPackages(false, PackagesToCheckout)
```

<a id="sym-676583"></a>

## Metasound::Editor::AssetDefinitionsPrivate::ExecuteReassignClassName::__anon58386bb50102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 189 · function

```
Metasound::Editor::AssetDefinitionsPrivate::ExecuteReassignClassName::__anon58386bb50102(UClass& InClass)
```

Лямбда AST · строки 189–191

```
188 Захват лямбды — [&ClassNames]
190 Вызывает ClassNames.Add(InClass.GetClassPathName())
```

<a id="sym-676584"></a>

## Metasound::Editor::AssetDefinitionsPrivate::ExecuteReassignClassName::__anon58386bb50202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 221 · function

```
Metasound::Editor::AssetDefinitionsPrivate::ExecuteReassignClassName::__anon58386bb50202(const FAssetData& InAssetData)
```

Лямбда AST · строки 221–223

```
220 Захват лямбды — []
222 Возвращает InAssetData.GetAsset() != nullptr
```

<a id="sym-676585"></a>

## Metasound::Editor::AssetDefinitionsPrivate::ExecuteReassignClassName::__anon58386bb50302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 225 · function

```
Metasound::Editor::AssetDefinitionsPrivate::ExecuteReassignClassName::__anon58386bb50302(const FAssetData& InAssetData)
```

Лямбда AST · строки 225–227

```
224 Захват лямбды — []
226 Возвращает InAssetData.GetAsset()
```

<a id="sym-676586"></a>

## Metasound::Editor::AssetDefinitionsPrivate::SetObjectSettings

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 278 · function

```
void Metasound::Editor::AssetDefinitionsPrivate::SetObjectSettings(UMetaSoundEditorSubsystem &,UMetaSoundPatch &,UMetaSoundPatch &)
```

AST · строки 278–280

```
279 Пустое тело функции.
```

<a id="sym-676587"></a>

## Metasound::Editor::AssetDefinitionsPrivate::SetObjectSettings

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 282 · function

```
void Metasound::Editor::AssetDefinitionsPrivate::SetObjectSettings(UMetaSoundEditorSubsystem & EditorSubsystem,UMetaSoundSource & NewMetaSound,UMetaSoundSource & ParentMetaSound)
```

Передаёт управление EditorSubsystem.SetSoundWaveSettingsFromTemplate с аргументами NewMetaSound, ParentMetaSound. Сам вызов записан как отдельная инструкция.

AST · строки 282–285

```
284 Вызывает EditorSubsystem.SetSoundWaveSettingsFromTemplate(NewMetaSound, ParentMetaSound)
```

<a id="sym-676588"></a>

## Metasound::Editor::AssetDefinitionsPrivate::CanCreateMetaSoundPreset

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 290 · function

```
bool Metasound::Editor::AssetDefinitionsPrivate::CanCreateMetaSoundPreset(const FToolMenuContext & InContext)
```

AST · строки 290–309

```
292 Объявляет — using namespace Metasound::Frontend;
294 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
295 Если (!CBContext)
297   Возвращает false
300 Перебор — for (const FAssetData& Asset : CBContext->SelectedAssets)
302   Объявляет — const FMetaSoundAssetClassInfo ClassInfo(Asset);
303   Если (!EnumHasAnyFlags(ClassInfo.AccessFlags, EMetasoundFrontendClassAccessFlags::Referenceable))
305     Возвращает false
308 Возвращает true
```

<a id="sym-676589"></a>

## Metasound::Editor::AssetDefinitionsPrivate::ExecuteCreateMetaSoundPreset

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 312 · function

```
void Metasound::Editor::AssetDefinitionsPrivate::ExecuteCreateMetaSoundPreset(const FToolMenuContext & MenuContext)
```

AST · строки 312–403

```
314 Объявляет — using namespace Frontend;
316 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
318   Объявляет — TArray<UObject*> ObjectsToSync;
320   Перебор — for (TClass* ParentMetaSound : Context->LoadSelectedObjects<TClass>())
322     Объявляет — FString PackagePath;
323     Объявляет — FString AssetName;
324     Объявляет — UObject* NewMetaSound = nullptr;
326     Объявляет — const UPackage* ParentPackage = ParentMetaSound->GetPackage();
327     Вызывает check(ParentPackage)
328     Вызывает IAssetTools::Get().CreateUniqueAssetName(ParentPackage->GetName(), TEXT("_Preset"), PackagePath, AssetName)
330     Объявляет — TInstancedStruct<FPresetTemplate> PresetTemplate = TInstancedStruct<FPresetTemplate>::Make();
331     Записывает в PresetTemplate.GetMutable().Parent значение ParentMetaSound
333     Объявляет — IMetasoundEditorModule& MetaSoundEditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
334     Если (ParentPackage->bIsCookedForEditor)
339       Объявляет — UMetaSoundBaseFactory* Factory = NewObject<TFactoryClass>();
340       Вызывает check(Factory)
342       Записывает в NewMetaSound значение IAssetTools::Get().CreateAssetWithDialog(AssetName, FPackageName::GetLongPackagePath(PackagePath), Factory->GetSupportedClass(), Factory)
344     Иначе
347       Записывает в NewMetaSound значение IAssetTools::Get().DuplicateAssetWithDialogAndTitle(AssetName, FPackageName::GetLongPackagePath(PackagePath), ParentMetaSound, LOCTEXT("CreateMetaSoundPresetTitle", "Create MetaSound Preset"))
350     Если (NewMetaSound)
352       Объявляет — UMetaSoundEditorSubsystem& EditorSubsystem = UMetaSoundEditorSubsystem::GetChecked();
353       Вызывает EditorSubsystem.InitAsset(*NewMetaSound, UMetaSoundEditorSubsystem::FInitAssetArgs { .Template = MoveTemp(PresetTemplate), .SelectedObjects = { ParentMetaSound } })
359       Вызывает FGraphBuilder::RegisterGraphWithFrontend(*NewMetaSound)
362       Если (ParentPackage->bIsCookedForEditor)
364         Вызывает SetObjectSettings(EditorSubsystem, *CastChecked<TClass>(NewMetaSound), *ParentMetaSound)
367       Вызывает ObjectsToSync.Add(NewMetaSound)
369     Иначе
371       Вызывает UE_LOGF(LogMetaSound, Display, "Error creating new asset when creating preset '%ls' or asset creation was canceled by user.", *AssetName)
378   Вызывает ObjectsToSync.RemoveAllSwap([](const UObject* InObject) { return !InObject || !InObject->IsValidLowLevelFast(); })
383   Если (ObjectsToSync.Num() > 0)
385     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
386     Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(ObjectsToSync)
390     Перебор — for (UObject* InObject : ObjectsToSync)
392       Если (ISourceControlModule::Get().IsEnabled())
394         Объявляет — constexpr bool bCheckDirty = false;
395         Объявляет — constexpr bool bPromptToSave = false;
396         Объявляет — TArray<UPackage*> OutermostPackagesToCheckout;
397         Вызывает OutermostPackagesToCheckout.Add(InObject->GetOutermost())
398         Вызывает FEditorFileUtils::PromptForCheckoutAndSave(OutermostPackagesToCheckout, bCheckDirty, bPromptToSave)
400     Операция — ;
```

<a id="sym-676590"></a>

## Metasound::Editor::AssetDefinitionsPrivate::ExecuteCreateMetaSoundPreset::__anon58386bb50402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 379 · function

```
Metasound::Editor::AssetDefinitionsPrivate::ExecuteCreateMetaSoundPreset::__anon58386bb50402(const UObject* InObject)
```

Лямбда AST · строки 379–381

```
378 Захват лямбды — []
380 Возвращает !InObject || !InObject->IsValidLowLevelFast()
```

<a id="sym-676591"></a>

## Metasound::Editor::AssetDefinitionsPrivate::IsPreset

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 405 · function

```
bool Metasound::Editor::AssetDefinitionsPrivate::IsPreset(const FToolMenuContext & InContext)
```

AST · строки 405–418

```
407 Объявляет — using namespace Metasound::Frontend;
409 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
411   Если (CBContext->SelectedAssets.Num() == 1)
413     Возвращает FMetaSoundAssetClassInfo(CBContext->SelectedAssets.Last()).DocInfo.bIsPreset
417 Возвращает false
```

<a id="sym-676592"></a>

## Metasound::Editor::AssetDefinitionsPrivate::AddPresetActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 420 · function

```
void Metasound::Editor::AssetDefinitionsPrivate::AddPresetActions(const FSlateIcon & AssetIcon,const UClass & MetaSoundClass,const UClass & Class,FToolUIAction CreateFromTemplateAction,const FText & TemplateDisplayName)
```

AST · строки 420–466

```
422 Объявляет — const FText ClassName = Class.GetDisplayNameText();
424 Объявляет — const FName MetaSoundClassName = MetaSoundClass.GetFName();
425 Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(&Class);
426 Объявляет — FToolMenuSection* Section = CastChecked<UAssetDefinition_SoundAssetBase>(AssetDefinition)->FindSoundContextMenuSection(MetaSoundClassName);
427 Вызывает check(Section)
429 Объявляет — const FText MetaSoundClassDisplayName = MetaSoundClass.GetDisplayNameText();
430 Вызывает Section->AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([CreateAction = MoveTemp(CreateFromTemplateAction), MetaSoundClassDisplayName, MetaSoundClassName, TemplateName = TemplateDisplayName, ClassName, AssetIcon](FToolMenuSection& InSection) { using namespace Metasound::Editor; { const TAttribute<FText> Label = FText::Format(LOCTEXT("MetaSound_CreateFromPreset", "Create {0}..."), TemplateName); const TAttribute<FText> ToolTip = FText::Format(LOCTEXT("MetaSound_CreateFromPresetToolTipFormat", "Creates a {0} Preset using the selected MetaSound as a parent."), MetaSoundClassDisplayName); const FName MenuEntryName = *FString::Format(TEXT("{0}_CreateFromTemplate_{1}"), { MetaSoundClassName.ToString(), TemplateName.ToString()}); InSection.AddMenuEntry(MenuEntryName, Label, ToolTip, AssetIcon, CreateAction); } { const TAttribute<FText> Label = LOCTEXT("MetaSound_BrowseToPresetParentFormat", "Browse To Preset Parent"); const TAttribute<FText> ToolTip = FText::Format(LOCTEXT("MetaSound_BrowseToPresetParentToolTipFormat", "Browses to the selected {0} preset's parent asset in the content browser."), ClassName); const FSlateIcon FindInContentBrowserIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.FindInContentBrowser"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&AssetDefinitionsPrivate::ExecuteBrowseToPresetParentAsset); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&AssetDefinitionsPrivate::IsPreset); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateStatic(&AssetDefinitionsPrivate::IsPreset); InSection.AddMenuEntry("MetaSoundSource_BrowseToPresetParent", Label, ToolTip, FindInContentBrowserIcon, UIAction); } IMetasoundEditorModule& EditorModule = FModuleManager::GetModuleChecked<Metasound::Editor::IMetasoundEditorModule>(Metasound::Editor::IMetasoundEditorModule::ModuleName); if (!EditorModule.IsRestrictedMode()) { const TAttribute<FText> Label = LOCTEXT("MetaSound_EditPresetParentFormat", "Edit Preset Parent..."); const TAttribute<FText> ToolTip = FText::Format(LOCTEXT("MetaSound_OpenPresetParentToolTipFormat", "Opens the selected {0} preset's parent MetaSound asset."), ClassName); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&AssetDefinitionsPrivate::ExecuteOpenPresetParentAsset); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&AssetDefinitionsPrivate::IsPreset); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateStatic(&AssetDefinitionsPrivate::IsPreset); InSection.AddMenuEntry("MetaSoundSource_OpenToPresetParent", Label, ToolTip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"), UIAction); } }))
```

<a id="sym-676593"></a>

## Metasound::Editor::AssetDefinitionsPrivate::AddPresetActions::__anon58386bb50502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 431 · function

```
Metasound::Editor::AssetDefinitionsPrivate::AddPresetActions::__anon58386bb50502(FToolMenuSection& InSection)
```

Лямбда AST · строки 431–465

```
430 Захват лямбды — [CreateAction = MoveTemp(CreateFromTemplateAction), MetaSoundClassDisplayName, MetaSoundClassName, TemplateName = TemplateDisplayName, ClassName, AssetIcon]
432 Объявляет — using namespace Metasound::Editor;
435 Объявляет — const TAttribute<FText> Label = FText::Format(LOCTEXT("MetaSound_CreateFromPreset", "Create {0}..."), TemplateName);
436 Объявляет — const TAttribute<FText> ToolTip = FText::Format(LOCTEXT("MetaSound_CreateFromPresetToolTipFormat", "Creates a {0} Preset using the selected MetaSound as a parent."), MetaSoundClassDisplayName);
438 Объявляет — const FName MenuEntryName = *FString::Format(TEXT("{0}_CreateFromTemplate_{1}"), { MetaSoundClassName.ToString(), TemplateName.ToString()});
439 Вызывает InSection.AddMenuEntry(MenuEntryName, Label, ToolTip, AssetIcon, CreateAction)
442 Объявляет — const TAttribute<FText> Label = LOCTEXT("MetaSound_BrowseToPresetParentFormat", "Browse To Preset Parent");
443 Объявляет — const TAttribute<FText> ToolTip = FText::Format(LOCTEXT("MetaSound_BrowseToPresetParentToolTipFormat", "Browses to the selected {0} preset's parent asset in the content browser."), ClassName);
444 Объявляет — const FSlateIcon FindInContentBrowserIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.FindInContentBrowser");
446 Объявляет — FToolUIAction UIAction;
447 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&AssetDefinitionsPrivate::ExecuteBrowseToPresetParentAsset)
448 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&AssetDefinitionsPrivate::IsPreset)
449 Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateStatic(&AssetDefinitionsPrivate::IsPreset)
450 Вызывает InSection.AddMenuEntry("MetaSoundSource_BrowseToPresetParent", Label, ToolTip, FindInContentBrowserIcon, UIAction)
453 Объявляет — IMetasoundEditorModule& EditorModule = FModuleManager::GetModuleChecked<Metasound::Editor::IMetasoundEditorModule>(Metasound::Editor::IMetasoundEditorModule::ModuleName);
454 Если (!EditorModule.IsRestrictedMode())
456   Объявляет — const TAttribute<FText> Label = LOCTEXT("MetaSound_EditPresetParentFormat", "Edit Preset Parent...");
457   Объявляет — const TAttribute<FText> ToolTip = FText::Format(LOCTEXT("MetaSound_OpenPresetParentToolTipFormat", "Opens the selected {0} preset's parent MetaSound asset."), ClassName);
459   Объявляет — FToolUIAction UIAction;
460   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&AssetDefinitionsPrivate::ExecuteOpenPresetParentAsset)
461   Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&AssetDefinitionsPrivate::IsPreset)
462   Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateStatic(&AssetDefinitionsPrivate::IsPreset)
463   Вызывает InSection.AddMenuEntry("MetaSoundSource_OpenToPresetParent", Label, ToolTip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"), UIAction)
```

<a id="sym-676594"></a>

## Metasound::Editor::AssetDefinitionsPrivate::AddMetaSoundContextMenuAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 468 · function

```
FToolMenuSection * Metasound::Editor::AssetDefinitionsPrivate::AddMetaSoundContextMenuAction(const UClass & MetaSoundClass,const UClass & ActionClass,TArray<FToolMenuSection * > & OutSections)
```

AST · строки 468–534

```
470 Объявляет — const UAudioEditorSettings* EdSettings = GetDefault<UAudioEditorSettings>();
471 Вызывает check(EdSettings)
473 Объявляет — auto GetSection = [&](FName SectionName) -> FToolMenuSection* { auto MatchesName = [&SectionName](const FToolMenuSection* Section) { return Section->Name == SectionName; }; if (FToolMenuSection** SectionPtr = OutSections.FindByPredicate(MatchesName)) { check(*SectionPtr); return *SectionPtr; } return nullptr; };
488 Объявляет — FToolMenuSection* PlaybackSection = GetSection("Playback");
489 Объявляет — FToolMenuSection* SoundSection = GetSection("Sound");
491 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(&ActionClass);
492 Вызывает check(Menu)
494 Объявляет — const UEnum* EnumClass = StaticEnum<EToolMenuInsertType>();
495 Вызывает check(EnumClass)
496 Объявляет — const EToolMenuInsertType InsertType = static_cast<EToolMenuInsertType>(EnumClass->GetValueByName(EdSettings->MenuPosition));
498 Объявляет — const FName MetaSoundClassName = MetaSoundClass.GetFName();
499 Объявляет — FToolMenuSection& MetaSoundSection = Menu->FindOrAddSection(MetaSoundClassName);
500 Записывает в MetaSoundSection.Label значение MetaSoundClass.GetDisplayNameText()
502 Если (SoundSection)
504   Если (PlaybackSection)
506     Записывает в MetaSoundSection.InsertPosition значение FToolMenuInsert( PlaybackSection->Name, InsertType == EToolMenuInsertType::Last ? EToolMenuInsertType::Before : EToolMenuInsertType::After)
512     Записывает в SoundSection->InsertPosition значение FToolMenuInsert( MetaSoundSection.Name, InsertType == EToolMenuInsertType::Last ? EToolMenuInsertType::Before : EToolMenuInsertType::After)
518   Иначе
520     Записывает в MetaSoundSection.InsertPosition значение FToolMenuInsert({ }, InsertType)
521     Записывает в SoundSection->InsertPosition значение FToolMenuInsert( MetaSoundSection.Name, InsertType == EToolMenuInsertType::Last ? EToolMenuInsertType::Before : EToolMenuInsertType::After)
528 Иначе
530   Записывает в MetaSoundSection.InsertPosition значение FToolMenuInsert({ }, InsertType)
533 Возвращает OutSections.Add_GetRef(&MetaSoundSection)
```

<a id="sym-676595"></a>

## Metasound::Editor::AssetDefinitionsPrivate::AddMetaSoundContextMenuAction::__anon58386bb50602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 474 · function

```
FToolMenuSection * Metasound::Editor::AssetDefinitionsPrivate::AddMetaSoundContextMenuAction::__anon58386bb50602(FName SectionName)
```

Лямбда AST · строки 474–486

```
473 Захват лямбды — [&]
475 Объявляет — auto MatchesName = [&SectionName](const FToolMenuSection* Section) { return Section->Name == SectionName; };
479 Если (FToolMenuSection** SectionPtr = OutSections.FindByPredicate(MatchesName))
481   Вызывает check(*SectionPtr)
482   Возвращает *SectionPtr
485 Возвращает nullptr
```

<a id="sym-676596"></a>

## Metasound::Editor::AssetDefinitionsPrivate::AddMetaSoundContextMenuAction::__anon58386bb50602::__anon58386bb50702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 476 · function

```
Metasound::Editor::AssetDefinitionsPrivate::AddMetaSoundContextMenuAction::__anon58386bb50602::__anon58386bb50702(const FToolMenuSection* Section)
```

Лямбда AST · строки 476–478

```
475 Захват лямбды — [&SectionName]
477 Возвращает Section->Name == SectionName
```

<a id="sym-676597"></a>

## Metasound::Editor::AssetDefinitionsPrivate::AddTemplateActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 536 · function

```
void Metasound::Editor::AssetDefinitionsPrivate::AddTemplateActions(const FSlateIcon & AssetIcon,const UClass & Class,const UClass & MetaSoundClass,FToolUIAction CreateFromTemplateAction,TConstStructView<FMetaSoundFrontendDocumentTemplate> Template)
```

AST · строки 536–580

```
543 Объявляет — const FText ClassName = Class.GetDisplayNameText();
544 Объявляет — const UScriptStruct* ScriptStruct = Template.GetScriptStruct();
545 Вызывает check(ScriptStruct)
546 Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(&Class);
548 Объявляет — FToolMenuSection* Section = nullptr;
549 Если (const UAssetDefinition_SoundAssetBase* AudioAssetDef = Cast<const UAssetDefinition_SoundAssetBase>(AssetDefinition))
551   Записывает в Section значение AudioAssetDef->FindSoundContextMenuSection(MetaSoundClass.GetFName())
554 Если (!Section)
556   Объявляет — TArray<FToolMenuSection*> Sections;
557   Записывает в Section значение AddMetaSoundContextMenuAction(MetaSoundClass, Class, Sections)
560 Если (Section)
562   Объявляет — const FText MetaSoundClassDisplayName = MetaSoundClass.GetDisplayNameText();
563   Объявляет — const FText TemplateToolTip = Template.GetPtr()->GetEditorOptions().ToolTip;
564   Объявляет — auto AddEntryLambda = [CreateAction = MoveTemp(CreateFromTemplateAction), ScriptStruct, TemplateToolTip, ClassName, MetaSoundClassDisplayName, AssetIcon](FToolMenuSection& InSection) { using namespace Metasound::Editor; const FText TemplateName = ScriptStruct->GetDisplayNameText(); const TAttribute<FText> Label = FText::Format(LOCTEXT("MetaSound_CreateFromTemplate", "Create {0}..."), TemplateName); const TAttribute<FText> ToolTip = FText::Format( LOCTEXT("MetaSound_CreateFromTemplateToolTipFormat", "Creates a {0} with {1} Template, initialized using the selected assets. {2}"), MetaSoundClassDisplayName, TemplateName, TemplateToolTip); const FName MenuEntryName = *FString::Format(TEXT("MetaSound_CreateFromTemplate_{0}"), { TemplateName.ToString() }); InSection.AddMenuEntry(MenuEntryName, Label, ToolTip, AssetIcon, CreateAction); };
578   Вызывает Section->AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda(AddEntryLambda))
```

<a id="sym-676598"></a>

## Metasound::Editor::AssetDefinitionsPrivate::AddTemplateActions::__anon58386bb50802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 565 · function

```
Metasound::Editor::AssetDefinitionsPrivate::AddTemplateActions::__anon58386bb50802(FToolMenuSection& InSection)
```

Лямбда AST · строки 565–576

```
564 Захват лямбды — [CreateAction = MoveTemp(CreateFromTemplateAction), ScriptStruct, TemplateToolTip, ClassName, MetaSoundClassDisplayName, AssetIcon]
566 Объявляет — using namespace Metasound::Editor;
568 Объявляет — const FText TemplateName = ScriptStruct->GetDisplayNameText();
569 Объявляет — const TAttribute<FText> Label = FText::Format(LOCTEXT("MetaSound_CreateFromTemplate", "Create {0}..."), TemplateName);
570 Объявляет — const TAttribute<FText> ToolTip = FText::Format( LOCTEXT("MetaSound_CreateFromTemplateToolTipFormat", "Creates a {0} with {1} Template, initialized using the selected assets. {2}"), MetaSoundClassDisplayName, TemplateName, TemplateToolTip);
574 Объявляет — const FName MenuEntryName = *FString::Format(TEXT("MetaSound_CreateFromTemplate_{0}"), { TemplateName.ToString() });
575 Вызывает InSection.AddMenuEntry(MenuEntryName, Label, ToolTip, AssetIcon, CreateAction)
```

<a id="sym-676599"></a>

## UAssetDefinition_MetaSoundPatch::GetAssetColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 585 · function

```
FLinearColor UAssetDefinition_MetaSoundPatch::GetAssetColor() const
```

AST · строки 585–593

```
587 Если (const ISlateStyle* MetasoundStyle = FSlateStyleRegistry::FindSlateStyle("MetaSoundStyle"))
589   Возвращает MetasoundStyle->GetColor("MetaSoundPatch.Color").ToFColorSRGB()
592 Возвращает FColor::White
```

<a id="sym-676600"></a>

## UAssetDefinition_MetaSoundPatch::GetAssetClass

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 595 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MetaSoundPatch::GetAssetClass() const
```

Возвращает результат UMetaSoundPatch::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 595–598

```
597 Возвращает UMetaSoundPatch::StaticClass()
```

<a id="sym-676601"></a>

## UAssetDefinition_MetaSoundPatch::GetAssetCategories

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 600 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MetaSoundPatch::GetAssetCategories() const
```

AST · строки 600–616

```
602 Объявляет — static const auto Pinned_Categories = { EAssetCategoryPaths::Audio };
603 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, LOCTEXT("AssetSoundMetaSoundsSubMenu", "Advanced"), FCategoryPath(LOCTEXT("AssetSoundMetaSoundsSubMenuSection", "MetaSounds"), ECategoryMenuType::Section)) };
610 Если (GetDefault<UMetasoundEditorSettings>()->bPinMetaSoundPatchInAssetMenu)
612   Возвращает Pinned_Categories
615 Возвращает Categories
```

<a id="sym-676602"></a>

## UAssetDefinition_MetaSoundPatch::OpenAssets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 618 · function

```
EAssetCommandResult UAssetDefinition_MetaSoundPatch::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 618–630

```
620 Объявляет — Metasound::Editor::IMetasoundEditorModule& MetaSoundEditorModule = FModuleManager::GetModuleChecked<Metasound::Editor::IMetasoundEditorModule>(Metasound::Editor::IMetasoundEditorModule::ModuleName);
621 Если (!MetaSoundEditorModule.IsRestrictedMode())
623   Перебор — for (UMetaSoundPatch* Metasound : OpenArgs.LoadObjects<UMetaSoundPatch>())
625     Объявляет — TSharedRef<Metasound::Editor::FEditor> NewEditor = MakeShared<Metasound::Editor::FEditor>();
626     Вызывает NewEditor->InitMetasoundEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Metasound)
629 Возвращает EAssetCommandResult::Handled
```

<a id="sym-676603"></a>

## UAssetDefinition_MetaSoundPatch::GetThumbnailBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 632 · function

```
const FSlateBrush * UAssetDefinition_MetaSoundPatch::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 632–637

```
634 Объявляет — using namespace Metasound::Editor;
635 Объявляет — constexpr bool bIsThumbnail = true;
636 Возвращает AssetDefinitionsPrivate::GetClassBrush(InAssetData, InClassName, bIsThumbnail)
```

<a id="sym-676604"></a>

## UAssetDefinition_MetaSoundPatch::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 639 · function

```
const FSlateBrush * UAssetDefinition_MetaSoundPatch::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 639–643

```
641 Объявляет — using namespace Metasound::Editor;
642 Возвращает AssetDefinitionsPrivate::GetClassBrush(InAssetData, InClassName)
```

<a id="sym-676605"></a>

## UAssetDefinition_MetaSoundPatch::RebuildSoundContextMenuSections

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 645 · function

```
TArray<FToolMenuSection * > UAssetDefinition_MetaSoundPatch::RebuildSoundContextMenuSections() const
```

AST · строки 645–655

```
647 Объявляет — using namespace Metasound::Editor;
649 Объявляет — TArray<FToolMenuSection*> Sections = Super::RebuildSoundContextMenuSections();
650 Если (const UClass* MetaSoundClass = GetAssetClass().Get())
652   Вызывает AssetDefinitionsPrivate::AddMetaSoundContextMenuAction(*MetaSoundClass, *MetaSoundClass, Sections)
654 Возвращает Sections
```

<a id="sym-676606"></a>

## UAssetDefinition_MetaSoundSource::GetAssetColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 657 · function

```
FLinearColor UAssetDefinition_MetaSoundSource::GetAssetColor() const
```

AST · строки 657–665

```
659 Если (const ISlateStyle* MetasoundStyle = FSlateStyleRegistry::FindSlateStyle("MetaSoundStyle"))
661   Возвращает MetasoundStyle->GetColor("MetaSoundSource.Color").ToFColorSRGB()
664 Возвращает FColor::White
```

<a id="sym-676607"></a>

## UAssetDefinition_MetaSoundSource::GetAssetClass

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 667 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MetaSoundSource::GetAssetClass() const
```

Возвращает результат UMetaSoundSource::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 667–670

```
669 Возвращает UMetaSoundSource::StaticClass()
```

<a id="sym-676608"></a>

## UAssetDefinition_MetaSoundSource::GetAssetCategories

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 672 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MetaSoundSource::GetAssetCategories() const
```

AST · строки 672–683

```
674 Объявляет — static const auto Pinned_Categories = { EAssetCategoryPaths::Audio };
675 Объявляет — static const auto Categories = { EAssetCategoryPaths::Audio / LOCTEXT("AssetSoundMetaSoundSourceSubMenu", "MetaSounds") };
677 Если (GetDefault<UMetasoundEditorSettings>()->bPinMetaSoundSourceInAssetMenu)
679   Возвращает Pinned_Categories
682 Возвращает Categories
```

<a id="sym-676609"></a>

## UAssetDefinition_MetaSoundSource::OpenAssets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 685 · function

```
EAssetCommandResult UAssetDefinition_MetaSoundSource::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 685–725

```
687 Объявляет — using namespace Metasound;
689 Перебор — for (const FAssetData& AssetData : OpenArgs.Assets)
691   Объявляет — const UClass* AssetClass = AssetData.GetClass();
692   Если (AssetClass && IMetasoundUObjectRegistry::Get().IsRegisteredClass(*AssetClass))
694     Объявляет — Engine::FMetaSoundAssetManager& AssetManager = Engine::FMetaSoundAssetManager::GetChecked();
695     Объявляет — TWeakPtr<IToolkitHost> ToolkitHost = OpenArgs.ToolkitHost;
696     Объявляет — const bool bHostNull = !OpenArgs.ToolkitHost.IsValid();
697     Вызывает AssetManager.AddOrLoadAndUpdateFromObjectAsync(AssetData, [ToolkitMode = OpenArgs.GetToolkitMode(), bHostNull, ToolkitHost](FMetaSoundAssetKey, UObject& MetaSoundObject) { TSharedPtr<IToolkitHost> HostPtr = ToolkitHost.Pin(); if (bHostNull || HostPtr) { Editor::IMetasoundEditorModule* EditorModule = FModuleManager::GetModulePtr<Editor::IMetasoundEditorModule>(Editor::IMetasoundEditorModule::ModuleName); if (EditorModule) { if (EditorModule->IsRestrictedMode()) { TScriptInterface<const IMetaSoundDocumentInterface> DocInterface(&MetaSoundObject); check(DocInterface.GetObject()); const Frontend::FMetaSoundAssetClassInfo ClassInfo(*DocInterface.GetInterface()); if (!ClassInfo.bIsValid || !ClassInfo.DocInfo.bIsPreset) { return; } } TSharedRef<Editor::FEditor> NewEditor = MakeShared<Editor::FEditor>(); NewEditor->InitMetasoundEditor(ToolkitMode, HostPtr, &MetaSoundObject); } } })
724 Возвращает EAssetCommandResult::Handled
```

<a id="sym-676610"></a>

## UAssetDefinition_MetaSoundSource::OpenAssets::__anon58386bb50902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 698 · function

```
UAssetDefinition_MetaSoundSource::OpenAssets::__anon58386bb50902(FMetaSoundAssetKey, UObject& MetaSoundObject)
```

Лямбда AST · строки 698–720

```
697 Захват лямбды — [ToolkitMode = OpenArgs.GetToolkitMode(), bHostNull, ToolkitHost]
699 Объявляет — TSharedPtr<IToolkitHost> HostPtr = ToolkitHost.Pin();
700 Если (bHostNull || HostPtr)
702   Объявляет — Editor::IMetasoundEditorModule* EditorModule = FModuleManager::GetModulePtr<Editor::IMetasoundEditorModule>(Editor::IMetasoundEditorModule::ModuleName);
703   Если (EditorModule)
705     Если (EditorModule->IsRestrictedMode())
707       Объявляет — TScriptInterface<const IMetaSoundDocumentInterface> DocInterface(&MetaSoundObject);
708       Вызывает check(DocInterface.GetObject())
709       Объявляет — const Frontend::FMetaSoundAssetClassInfo ClassInfo(*DocInterface.GetInterface());
710       Если (!ClassInfo.bIsValid || !ClassInfo.DocInfo.bIsPreset)
712         Завершает вызов без значения
716     Объявляет — TSharedRef<Editor::FEditor> NewEditor = MakeShared<Editor::FEditor>();
717     Вызывает NewEditor->InitMetasoundEditor(ToolkitMode, HostPtr, &MetaSoundObject)
```

<a id="sym-676611"></a>

## UAssetDefinition_MetaSoundSource::GetThumbnailBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 727 · function

```
const FSlateBrush * UAssetDefinition_MetaSoundSource::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 727–732

```
729 Объявляет — using namespace Metasound::Editor;
730 Объявляет — constexpr bool bIsThumbnail = true;
731 Возвращает AssetDefinitionsPrivate::GetClassBrush(InAssetData, InClassName, bIsThumbnail)
```

<a id="sym-676612"></a>

## UAssetDefinition_MetaSoundSource::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 734 · function

```
const FSlateBrush * UAssetDefinition_MetaSoundSource::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 734–738

```
736 Объявляет — using namespace Metasound::Editor;
737 Возвращает AssetDefinitionsPrivate::GetClassBrush(InAssetData, InClassName)
```

<a id="sym-676613"></a>

## UAssetDefinition_MetaSoundSource::ExecutePlaySound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 740 · function

```
void UAssetDefinition_MetaSoundSource::ExecutePlaySound(const FToolMenuContext & InContext)
```

AST · строки 740–757

```
742 Если (UMetaSoundSource* MetaSoundSource = UContentBrowserAssetContextMenuContext::LoadSingleSelectedAsset<UMetaSoundSource>(InContext))
747   Объявляет — TSharedPtr<Metasound::Editor::FEditor> Editor = Metasound::Editor::FGraphBuilder::GetEditorForMetasound(*MetaSoundSource);
748   Если (Editor.IsValid())
750     Вызывает Editor->Play()
751     Завершает вызов без значения
754   Вызывает Metasound::Editor::FGraphBuilder::FGraphBuilder::RegisterGraphWithFrontend(*MetaSoundSource)
755   Вызывает UAssetDefinition_SoundBase::ExecutePlaySound(InContext)
```

<a id="sym-676614"></a>

## UAssetDefinition_MetaSoundSource::ExecuteStopSound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 759 · function

```
void UAssetDefinition_MetaSoundSource::ExecuteStopSound(const FToolMenuContext & InContext)
```

AST · строки 759–772

```
761 Если (UMetaSoundSource* MetaSoundSource = UContentBrowserAssetContextMenuContext::LoadSingleSelectedAsset<UMetaSoundSource>(InContext))
763   Объявляет — TSharedPtr<Metasound::Editor::FEditor> Editor = Metasound::Editor::FGraphBuilder::GetEditorForMetasound(*MetaSoundSource);
764   Если (Editor.IsValid())
766     Вызывает Editor->Stop()
767     Завершает вызов без значения
770   Вызывает UAssetDefinition_SoundBase::ExecuteStopSound(InContext)
```

<a id="sym-676615"></a>

## UAssetDefinition_MetaSoundSource::CanExecutePlayCommand

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 774 · function

```
bool UAssetDefinition_MetaSoundSource::CanExecutePlayCommand(const FToolMenuContext & InContext)
```

Возвращает результат UAssetDefinition_SoundBase::CanExecutePlayCommand с аргументами InContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 774–777

```
776 Возвращает UAssetDefinition_SoundBase::CanExecutePlayCommand(InContext)
```

<a id="sym-676616"></a>

## UAssetDefinition_MetaSoundSource::IsActionCheckedMute

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 779 · function

```
ECheckBoxState UAssetDefinition_MetaSoundSource::IsActionCheckedMute(const FToolMenuContext & InContext)
```

Возвращает результат UAssetDefinition_SoundBase::IsActionCheckedMute с аргументами InContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 779–782

```
781 Возвращает UAssetDefinition_SoundBase::IsActionCheckedMute(InContext)
```

<a id="sym-676617"></a>

## UAssetDefinition_MetaSoundSource::IsActionCheckedSolo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 784 · function

```
ECheckBoxState UAssetDefinition_MetaSoundSource::IsActionCheckedSolo(const FToolMenuContext & InContext)
```

Возвращает результат UAssetDefinition_SoundBase::IsActionCheckedSolo с аргументами InContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 784–787

```
786 Возвращает UAssetDefinition_SoundBase::IsActionCheckedSolo(InContext)
```

<a id="sym-676618"></a>

## UAssetDefinition_MetaSoundSource::ExecuteMuteSound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 789 · function

```
void UAssetDefinition_MetaSoundSource::ExecuteMuteSound(const FToolMenuContext & InContext)
```

Передаёт управление UAssetDefinition_SoundBase::ExecuteMuteSound с аргументами InContext. Сам вызов записан как отдельная инструкция.

AST · строки 789–792

```
791 Вызывает UAssetDefinition_SoundBase::ExecuteMuteSound(InContext)
```

<a id="sym-676619"></a>

## UAssetDefinition_MetaSoundSource::ExecuteSoloSound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 794 · function

```
void UAssetDefinition_MetaSoundSource::ExecuteSoloSound(const FToolMenuContext & InContext)
```

Передаёт управление UAssetDefinition_SoundBase::ExecuteSoloSound с аргументами InContext. Сам вызов записан как отдельная инструкция.

AST · строки 794–797

```
796 Вызывает UAssetDefinition_SoundBase::ExecuteSoloSound(InContext)
```

<a id="sym-676620"></a>

## UAssetDefinition_MetaSoundSource::CanExecuteMuteCommand

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 799 · function

```
bool UAssetDefinition_MetaSoundSource::CanExecuteMuteCommand(const FToolMenuContext & InContext)
```

Возвращает результат UAssetDefinition_SoundBase::CanExecuteMuteCommand с аргументами InContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 799–802

```
801 Возвращает UAssetDefinition_SoundBase::CanExecuteMuteCommand(InContext)
```

<a id="sym-676621"></a>

## UAssetDefinition_MetaSoundSource::CanExecuteSoloCommand

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 804 · function

```
bool UAssetDefinition_MetaSoundSource::CanExecuteSoloCommand(const FToolMenuContext & InContext)
```

Возвращает результат UAssetDefinition_SoundBase::CanExecuteSoloCommand с аргументами InContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 804–807

```
806 Возвращает UAssetDefinition_SoundBase::CanExecuteSoloCommand(InContext)
```

<a id="sym-676622"></a>

## UAssetDefinition_MetaSoundSource::GetThumbnailOverlay

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 809 · function

```
TSharedPtr<SWidget> UAssetDefinition_MetaSoundSource::GetThumbnailOverlay(const FAssetData & InAssetData) const
```

AST · строки 809–843

```
811 Объявляет — auto OnClickedLambdaOverride = [InAssetData]() -> FReply { if (UObject* Object = InAssetData.GetAsset()) { TSharedPtr<Metasound::Editor::FEditor> Editor = Metasound::Editor::FGraphBuilder::GetEditorForMetasound(*Object); if (UE::AudioEditor::IsSoundPlaying(InAssetData)) { if (Editor.IsValid()) { Editor->Stop(); } else { UE::AudioEditor::StopSound(); } } else { if (Editor.IsValid()) { Editor->Play(); } else { // Load and play sound UE::AudioEditor::PlaySound(Cast<USoundBase>(Object)); } } } return FReply::Handled(); };
842 Возвращает UAssetDefinition_SoundBase::GetSoundBaseThumbnailOverlay(InAssetData, MoveTemp(OnClickedLambdaOverride))
```

<a id="sym-676623"></a>

## UAssetDefinition_MetaSoundSource::GetThumbnailOverlay::__anon58386bb50a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 812 · function

```
FReply UAssetDefinition_MetaSoundSource::GetThumbnailOverlay::__anon58386bb50a02()
```

Лямбда AST · строки 812–841

```
811 Захват лямбды — [InAssetData]
813 Если (UObject* Object = InAssetData.GetAsset())
815   Объявляет — TSharedPtr<Metasound::Editor::FEditor> Editor = Metasound::Editor::FGraphBuilder::GetEditorForMetasound(*Object);
816   Если (UE::AudioEditor::IsSoundPlaying(InAssetData))
818     Если (Editor.IsValid())
820       Вызывает Editor->Stop()
822     Иначе
824       Вызывает UE::AudioEditor::StopSound()
827   Иначе
829     Если (Editor.IsValid())
831       Вызывает Editor->Play()
833     Иначе
836       Вызывает UE::AudioEditor::PlaySound(Cast<USoundBase>(Object))
840 Возвращает FReply::Handled()
```

<a id="sym-676624"></a>

## UAssetDefinition_MetaSoundSource::GetThumbnailActionOverlay

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 845 · function

```
bool UAssetDefinition_MetaSoundSource::GetThumbnailActionOverlay(const FAssetData & InAssetData,FAssetActionThumbnailOverlayInfo & OutActionOverlayInfo) const
```

AST · строки 845–899

```
847 Записывает в OutActionOverlayInfo.IsActionPlayingDelegate значение FIsActionPlaying::CreateLambda([InAssetData] () { return UE::AudioEditor::IsSoundPlaying(InAssetData); })
852 Объявляет — auto OnToolTipTextLambda = [InAssetData]() -> FText { if (UE::AudioEditor::IsSoundPlaying(InAssetData)) { return LOCTEXT("Thumbnail_StopSoundToolTip", "Stop selected sound"); } return LOCTEXT("Thumbnail_PlaySoundToolTip", "Play selected sound"); };
862 Объявляет — auto OnClickedLambda = [InAssetData]() -> FReply { if (UObject* Object = InAssetData.GetAsset()) { TSharedPtr<Metasound::Editor::FEditor> Editor = Metasound::Editor::FGraphBuilder::GetEditorForMetasound(*Object); if (UE::AudioEditor::IsSoundPlaying(InAssetData)) { if (Editor.IsValid()) { Editor->Stop(); } else { UE::AudioEditor::StopSound(); } } else { if (Editor.IsValid()) { Editor->Play(); } else { // Load and play sound UE::AudioEditor::PlaySound(Cast<USoundBase>(Object)); } } } return FReply::Handled(); };
894 Записывает в OutActionOverlayInfo.ActionButtonArgs значение SButton::FArguments() .ToolTipText_Lambda(OnToolTipTextLambda) .OnClicked_Lambda(OnClickedLambda)
898 Возвращает true
```

<a id="sym-676625"></a>

## UAssetDefinition_MetaSoundSource::GetThumbnailActionOverlay::__anon58386bb50b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 848 · function

```
UAssetDefinition_MetaSoundSource::GetThumbnailActionOverlay::__anon58386bb50b02()
```

Лямбда AST · строки 848–850

```
847 Захват лямбды — [InAssetData]
849 Возвращает UE::AudioEditor::IsSoundPlaying(InAssetData)
```

<a id="sym-676626"></a>

## UAssetDefinition_MetaSoundSource::GetThumbnailActionOverlay::__anon58386bb50c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 853 · function

```
FText UAssetDefinition_MetaSoundSource::GetThumbnailActionOverlay::__anon58386bb50c02()
```

Лямбда AST · строки 853–860

```
852 Захват лямбды — [InAssetData]
854 Если (UE::AudioEditor::IsSoundPlaying(InAssetData))
856   Возвращает LOCTEXT("Thumbnail_StopSoundToolTip", "Stop selected sound")
859 Возвращает LOCTEXT("Thumbnail_PlaySoundToolTip", "Play selected sound")
```

<a id="sym-676627"></a>

## UAssetDefinition_MetaSoundSource::GetThumbnailActionOverlay::__anon58386bb50d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 863 · function

```
FReply UAssetDefinition_MetaSoundSource::GetThumbnailActionOverlay::__anon58386bb50d02()
```

Лямбда AST · строки 863–892

```
862 Захват лямбды — [InAssetData]
864 Если (UObject* Object = InAssetData.GetAsset())
866   Объявляет — TSharedPtr<Metasound::Editor::FEditor> Editor = Metasound::Editor::FGraphBuilder::GetEditorForMetasound(*Object);
867   Если (UE::AudioEditor::IsSoundPlaying(InAssetData))
869     Если (Editor.IsValid())
871       Вызывает Editor->Stop()
873     Иначе
875       Вызывает UE::AudioEditor::StopSound()
878   Иначе
880     Если (Editor.IsValid())
882       Вызывает Editor->Play()
884     Иначе
887       Вызывает UE::AudioEditor::PlaySound(Cast<USoundBase>(Object))
891 Возвращает FReply::Handled()
```

<a id="sym-676628"></a>

## UAssetDefinition_MetaSoundSource::ActivateAssets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 901 · function

```
EAssetCommandResult UAssetDefinition_MetaSoundSource::ActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

AST · строки 901–934

```
903 Если (ActivateArgs.ActivationMethod == EAssetActivationMethod::Previewed)
905   Если (UMetaSoundSource* MetaSoundSource = ActivateArgs.LoadFirstValid<UMetaSoundSource>())
907     Объявляет — TSharedPtr<Metasound::Editor::FEditor> Editor = Metasound::Editor::FGraphBuilder::GetEditorForMetasound(*MetaSoundSource);
908     Объявляет — UAudioComponent* PreviewComp = GEditor->GetPreviewAudioComponent();
911     Если (Editor.IsValid())
913       Если (PreviewComp && PreviewComp->IsPlaying())
915         Если (!MetaSoundSource || PreviewComp->Sound == MetaSoundSource)
917           Вызывает Editor->Stop()
920       Иначе
922         Вызывает Editor->Play()
925       Возвращает EAssetCommandResult::Handled
927     Иначе
929       Возвращает UAssetDefinition_SoundBase::ActivateSoundBase(ActivateArgs)
933 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-676629"></a>

## UAssetDefinition_MetaSoundSource::GetAssetActionButtonExtensions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 936 · function

```
void UAssetDefinition_MetaSoundSource::GetAssetActionButtonExtensions(const FAssetData & InAssetData,TArray<FAssetButtonActionExtension> & OutExtensions) const
```

Передаёт управление UAssetDefinition_SoundBase::GetSoundBaseAssetActionButtonExtensions с аргументами InAssetData, OutExtensions. Сам вызов записан как отдельная инструкция.

AST · строки 936–939

```
938 Вызывает UAssetDefinition_SoundBase::GetSoundBaseAssetActionButtonExtensions(InAssetData, OutExtensions)
```

<a id="sym-676630"></a>

## UAssetDefinition_MetaSoundSource::RebuildSoundContextMenuSections

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 941 · function

```
TArray<FToolMenuSection * > UAssetDefinition_MetaSoundSource::RebuildSoundContextMenuSections() const
```

AST · строки 941–951

```
943 Объявляет — using namespace Metasound::Editor;
945 Объявляет — TArray<FToolMenuSection*> Sections = Super::RebuildSoundContextMenuSections();
946 Если (const UClass* MetaSoundClass = GetAssetClass().Get())
948   Вызывает AssetDefinitionsPrivate::AddMetaSoundContextMenuAction(*MetaSoundClass, *MetaSoundClass, Sections)
950 Возвращает Sections
```

<a id="sym-676631"></a>

## MenuExtension_MetaSoundTemplate::RegisterTemplateActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 957 · function

```
void MenuExtension_MetaSoundTemplate::RegisterTemplateActions(const FSlateIcon & AssetIcon)
```

AST · строки 957–1036

```
959 Объявляет — using namespace Metasound;
960 Объявляет — using namespace Metasound::Editor;
961 Объявляет — using namespace Metasound::Frontend;
963 Объявляет — const UClass* MetaSoundClass = TClass::StaticClass();
964 Вызывает check(MetaSoundClass)
966 Объявляет — const TSoftClassPtr<UClass> MetaSoundSoftClass(MetaSoundClass);
968 Цикл — for (TObjectIterator<UStruct> It; It; ++It)
970   Объявляет — UScriptStruct* Struct = Cast<UScriptStruct>(*It);
971   Если (!Struct)
973     Переходит к следующей итерации — continue;
976   Если (!Struct->IsChildOf(FMetaSoundFrontendDocumentTemplate::StaticStruct()))
978     Переходит к следующей итерации — continue;
983   Если (Struct == FPresetTemplate::StaticStruct())
985     Переходит к следующей итерации — continue;
989   Если (Struct->HasMetaData("Hidden"))
991     Переходит к следующей итерации — continue;
994   Объявляет — TInstancedStruct<FMetaSoundFrontendDocumentTemplate> TemplateInstance;
995   Вызывает TemplateInstance.InitializeAsScriptStruct(Struct)
996   Объявляет — TArray<TSoftClassPtr<UObject>> SupportedMetaSoundClasses = TemplateInstance.Get().GetEditorOptions().MetaSoundClasses;
997   Если (SupportedMetaSoundClasses.IsEmpty())
999     Вызывает IMetasoundUObjectRegistry::Get().IterateRegisteredUClasses([&SupportedMetaSoundClasses](UClass& RegClass) { SupportedMetaSoundClasses.Add(&RegClass); })
1005   Если (SupportedMetaSoundClasses.Contains(MetaSoundSoftClass))
1007     Объявляет — FToolUIAction DocTemplateCreateAction;
1008     Записывает в DocTemplateCreateAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([Struct](const FToolMenuContext& MenuContext) { TInstancedStruct<FMetaSoundFrontendDocumentTemplate> NewInstance; NewInstance.InitializeAsScriptStruct(Struct); return AssetDefinitionsPrivate::ExecuteCreateMetaSoundWithTemplate<TClass, TFactoryClass>(MenuContext, MoveTemp(NewInstance)); })
1015     Объявляет — const TArray<TSoftClassPtr<UObject>>& AssetActionClasses = TemplateInstance.GetPtr()->GetEditorOptions().AssetActionClasses;
1016     Если (AssetActionClasses.IsEmpty())
1018       Вызывает AssetDefinitionsPrivate::AddTemplateActions(AssetIcon, *MetaSoundClass, *MetaSoundClass, MoveTemp(DocTemplateCreateAction), TemplateInstance)
1020     Иначе
1022       Перебор — for (const TSoftClassPtr<UObject>& Class : AssetActionClasses)
1024         Объявляет — const UClass* ClassPtr = Class.Get();
1025         Если (!ClassPtr)
1027           Записывает в ClassPtr значение Class.LoadSynchronous()
1029         Вызывает check(ClassPtr)
1031         Вызывает AssetDefinitionsPrivate::AddTemplateActions(AssetIcon, *ClassPtr, *MetaSoundClass, DocTemplateCreateAction, TemplateInstance)
```

<a id="sym-676632"></a>

## MenuExtension_MetaSoundTemplate::RegisterTemplateActions::__anon58386bb50e02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 1000 · function

```
MenuExtension_MetaSoundTemplate::RegisterTemplateActions::__anon58386bb50e02(UClass& RegClass)
```

Лямбда AST · строки 1000–1002

```
999 Захват лямбды — [&SupportedMetaSoundClasses]
1001 Вызывает SupportedMetaSoundClasses.Add(&RegClass)
```

<a id="sym-676633"></a>

## MenuExtension_MetaSoundTemplate::RegisterTemplateActions::__anon58386bb50f02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 1009 · function

```
MenuExtension_MetaSoundTemplate::RegisterTemplateActions::__anon58386bb50f02(const FToolMenuContext& MenuContext)
```

Лямбда AST · строки 1009–1013

```
1008 Захват лямбды — [Struct]
1010 Объявляет — TInstancedStruct<FMetaSoundFrontendDocumentTemplate> NewInstance;
1011 Вызывает NewInstance.InitializeAsScriptStruct(Struct)
1012 Возвращает AssetDefinitionsPrivate::ExecuteCreateMetaSoundWithTemplate<TClass, TFactoryClass>(MenuContext, MoveTemp(NewInstance))
```

<a id="sym-676634"></a>

## MenuExtension_MetaSoundTemplate::__anon58386bb51002

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 1039 · function

```
MenuExtension_MetaSoundTemplate::__anon58386bb51002
```

Лямбда AST · строки 1039–1286

```
1038 Захват лямбды — []
1040 Если (!UToolMenus::IsToolMenuUIEnabled())
1042   Завершает вызов без значения
1045 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { using namespace Metasound::Editor; using namespace Metasound::Frontend; FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); // MetaSound Source Action Registration { const FSlateIcon AssetIcon = Metasound::Editor::Style::CreateSlateIcon("ClassIcon.MetasoundSource"); RegisterTemplateActions<UMetaSoundSource, UMetaSoundSourceFactory>(AssetIcon); const UClass* MetaSoundClass = UMetaSoundSource::StaticClass(); check(MetaSoundClass); FToolUIAction PresetCreateAction; PresetCreateAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&AssetDefinitionsPrivate::ExecuteCreateMetaSoundPreset<UMetaSoundSource, UMetaSoundSourceFactory>); PresetCreateAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&AssetDefinitionsPrivate::CanCreateMetaSoundPreset); AssetDefinitionsPrivate::AddPresetActions(AssetIcon, *MetaSoundClass, *MetaSoundClass, MoveTemp(PresetCreateAction), FPresetTemplate::StaticStruct()->GetDisplayNameText()); { const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(MetaSoundClass); FToolMenuSection* PlaybackSection = CastChecked<UAssetDefinition_SoundAssetBase>(AssetDefinition)->FindSoundContextMenuSection("Playback"); check(PlaybackSection); PlaybackSection->AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([AssetIcon](FToolMenuSection& InSection) { auto IsPlayingThis = [](const FToolMenuContext& InContext) { return UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, true /* bMustMatchContext */); }; auto IsNotPlayingThis = [](const FToolMenuContext& InContext) { return !UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, true /* bMustMatchContext */); }; auto IsNotPlayingAny = [](const FToolMenuContext& InContext) { return !UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, false /* bMustMatchContext */); }; auto IsPlayingAny = [](const FToolMenuContext& InContext) { return UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, false /* bMustMatchContext */); }; auto IsPlayingOther = [](const FToolMenuContext& InContext) { return UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, false /* bMustMatchContext */) && !UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, true /* bMustMatchContext */); }; { const TAttribute<FText> Label = LOCTEXT("Sound_PlaySound" , "Play"); const TAttribute<FText> ToolTip = LOCTEXT("Sound_PlaySoundTooltip", "Plays the selected sound."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Play.Small"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::ExecutePlaySound); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::CanExecutePlayCommand); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateLambda(IsNotPlayingThis); InSection.AddMenuEntry("Sound_PlaySound", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("Sound_RestartSound", "Restart"); const TAttribute<FText> ToolTip = LOCTEXT("Sound_RestartSoundTooltip", "Restarts the selected sound."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Cascade.RestartInLevel.Small"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::ExecutePlaySound); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::CanExecutePlayCommand); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateLambda(IsPlayingThis); InSection.AddMenuEntry("Sound_RestartSound", Label, ToolTip, Icon, UIAction); } { // Stop const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Stop.Small"); { // Selected const TAttribute<FText> StopSelectedToolTip = LOCTEXT("Sound_StopSoundTooltip", "Stops the selected sound."); { const TAttribute<FText> Label = LOCTEXT("Sound_StopSoundDisabled", "Stop"); FToolUIAction UIAction; UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda(IsPlayingThis); UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::ExecuteStopSound); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateLambda([IsNotPlayingAny, IsPlayingThis](const FToolMenuContext& Context) { return IsNotPlayingAny(Context) || IsPlayingThis(Context); }); InSection.AddMenuEntry("Sound_StopSound", Label, StopSelectedToolTip, Icon, UIAction); } } { // Other const TAttribute<FText> Label = TAttribute<FText>::CreateLambda([]() { if (const USoundBase* OtherSound = UAssetDefinition_SoundBase::GetPlayingSound()) { return FText::Format(LOCTEXT("Sound_StopSoundOtherFormat", "Stop ({0})"), FText::FromName(OtherSound->GetFName())); } return LOCTEXT("Sound_StopSoundOther", "Stop (Other)"); }); const TAttribute<FText> ToolTip = LOCTEXT("Sound_StopOtherSoundTooltip", "Stops the currently previewing (other) sound."); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::ExecuteStopSound); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateLambda(IsPlayingOther); InSection.AddMenuEntry("Sound_StopOtherSound", Label, ToolTip, Icon, UIAction); } } { const TAttribute<FText> Label = LOCTEXT("Sound_MuteSound", "Mute"); const TAttribute<FText> ToolTip = LOCTEXT("Sound_MuteSoundTooltip", "Mutes the selected sounds."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Mute.Small"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::ExecuteMuteSound); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::CanExecuteMuteCommand); UIAction.GetActionCheckState = FToolMenuGetActionCheckState::CreateStatic(&UAssetDefinition_MetaSoundSource::IsActionCheckedMute); InSection.AddMenuEntry("Sound_SoundMute", Label, ToolTip, Icon, UIAction, EUserInterfaceActionType::ToggleButton); } { const TAttribute<FText> Label = LOCTEXT("Sound_SoloSound", "Solo"); const TAttribute<FText> ToolTip = LOCTEXT("Sound_SoloSoundTooltip", "Solos the selected sounds."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Solo.Small"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::ExecuteSoloSound); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::CanExecuteSoloCommand); UIAction.GetActionCheckState = FToolMenuGetActionCheckState::CreateStatic(&UAssetDefinition_MetaSoundSource::IsActionCheckedSolo); InSection.AddMenuEntry("Sound_StopSolo", Label, ToolTip, Icon, UIAction, EUserInterfaceActionType::ToggleButton); } { const TAttribute<FText> Label = LOCTEXT("Sound_ClearMutedSoloed", "Clear Muted/Soloed"); const TAttribute<FText> ToolTip = LOCTEXT("Sound_ClearMutedSoloedTooltip", "Clear all flags to mute/solo specific assets."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "PropertyWindow.DiffersFromDefault"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::ExecuteClearMutesAndSolos); UIAction.IsActionVisibleDelegate = FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::CanExecuteClearMutesAndSolos); InSection.AddMenuEntry("Sound_ClearMuteSoloSettings", Label, ToolTip, Icon, UIAction); } })); } } // MetaSound Patch Action Registration { FToolUIAction CreateAction; CreateAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&AssetDefinitionsPrivate::ExecuteCreateMetaSoundPreset<UMetaSoundPatch, UMetaSoundFactory>); CreateAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&AssetDefinitionsPrivate::CanCreateMetaSoundPreset); const FSlateIcon AssetIcon = Metasound::Editor::Style::CreateSlateIcon("ClassIcon.MetasoundPatch"); RegisterTemplateActions<UMetaSoundPatch, UMetaSoundFactory>(AssetIcon); const UClass* MetaSoundClass = UMetaSoundPatch::StaticClass(); check(MetaSoundClass); AssetDefinitionsPrivate::AddPresetActions(AssetIcon, *MetaSoundClass, *MetaSoundClass, MoveTemp(CreateAction), FPresetTemplate::StaticStruct()->GetDisplayNameText()); } // Asset actions { const FNewToolMenuSectionDelegate AssetActionsSectionDelegate = FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { InSection.AddMenuEntry( "ReassignClassName", LOCTEXT("ReassignClassNameTitle", "Reassign Asset Class Guid"), LOCTEXT("ReassignClassNameTooltipText", "Reassigns class name (asset class guid) on selected assets and fixes up asset references.\n" \ "Useful for fixing up asset key errors caused by MetaSound assets with duplicate class names, \n " \ "which can occur when assets are duplicated outside of the editor."), FSlateIcon(), FToolMenuExecuteAction::CreateStatic(&AssetDefinitionsPrivate::ExecuteReassignClassName) ); }); Metasound::IMetasoundUObjectRegistry::Get().IterateRegisteredUClasses([&AssetActionsSectionDelegate](UClass& InClass) { const FString MenuName = TEXT("ContentBrowser.AssetContextMenu.") + InClass.GetName() + TEXT(".AssetActionsSubMenu"); UToolMenu* AssetActionsMenu = UToolMenus::Get()->ExtendMenu(FName(MenuName)); FToolMenuSection& MetaSoundAssetActionsMenu = AssetActionsMenu->AddSection("MetaSoundAssetContextActions", LOCTEXT("MetaSoundAssetContextActionsMenuHeading", "MetaSound")); MetaSoundAssetActionsMenu.AddDynamicEntry(NAME_None, AssetActionsSectionDelegate); }); } // "Browse MetaSound Inputs..." action - opens the MetaSound Input Browser with selected assets. { auto ExecuteBrowseInputs = [](const FToolMenuContext& InContext) { const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext); if (!CBContext) { return; } TArray<TWeakObjectPtr<UObject>> SelectedAssets; for (const FAssetData& AssetData : CBContext->SelectedAssets) { const UClass* AssetClass = AssetData.GetClass(); if (!AssetClass || !Metasound::IMetasoundUObjectRegistry::Get().IsRegisteredClass(*AssetClass)) { continue; } if (UObject* Asset = AssetData.GetAsset()) { SelectedAssets.Add(Asset); } } if (SelectedAssets.IsEmpty()) { return; } TSharedPtr<SDockTab> ExistingTab = FGlobalTabmanager::Get()->TryInvokeTab(SMetasoundInputBrowser::TabId); if (ExistingTab.IsValid()) { TSharedRef<SMetasoundInputBrowser> Browser = StaticCastSharedRef<SMetasoundInputBrowser>(ExistingTab->GetContent()); Browser->SetAssets(SelectedAssets); } }; // Register on the base context menu for mixed-type selections { UToolMenu* BaseMenu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu"); FToolMenuSection& Section = BaseMenu->FindOrAddSection("MetaSoundBrowseInputs", LOCTEXT("MetaSoundBrowseInputsHeading", "MetaSound")); const FNewToolMenuSectionDelegate BaseDelegate = FNewToolMenuSectionDelegate::CreateLambda( [ExecuteBrowseInputs](FToolMenuSection& InSection) { FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda(ExecuteBrowseInputs); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateLambda([](const FToolMenuContext& InContext) { const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext); if (!CBContext) { return false; } for (const FAssetData& AssetData : CBContext->SelectedAssets) { const UClass* AssetClass = AssetData.GetClass(); if (AssetClass && Metasound::IMetasoundUObjectRegistry::Get().IsRegisteredClass(*AssetClass)) { return true; } } return false; }); InSection.AddMenuEntry( "MetaSound_BrowseInputs", LOCTEXT("BrowseInputsTitle", "Browse MetaSound Inputs..."), LOCTEXT("BrowseInputsTooltip", "Open the MetaSound Input Browser to view and edit input values across selected assets in bulk."), Metasound::Editor::Style::CreateSlateIcon("MetasoundEditor.Metasound.Icon"), UIAction ); }); Section.AddDynamicEntry(NAME_None, BaseDelegate); } } }))
```

<a id="sym-676635"></a>

## MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 1046 · function

```
MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102()
```

Лямбда AST · строки 1046–1285

```
1045 Захват лямбды — []
1047 Объявляет — using namespace Metasound::Editor;
1048 Объявляет — using namespace Metasound::Frontend;
1050 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
1054 Объявляет — const FSlateIcon AssetIcon = Metasound::Editor::Style::CreateSlateIcon("ClassIcon.MetasoundSource");
1056 Вызывает RegisterTemplateActions<UMetaSoundSource, UMetaSoundSourceFactory>(AssetIcon)
1058 Объявляет — const UClass* MetaSoundClass = UMetaSoundSource::StaticClass();
1059 Вызывает check(MetaSoundClass)
1061 Объявляет — FToolUIAction PresetCreateAction;
1062 Записывает в PresetCreateAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&AssetDefinitionsPrivate::ExecuteCreateMetaSoundPreset<UMetaSoundSource, UMetaSoundSourceFactory>)
1063 Записывает в PresetCreateAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&AssetDefinitionsPrivate::CanCreateMetaSoundPreset)
1064 Вызывает AssetDefinitionsPrivate::AddPresetActions(AssetIcon, *MetaSoundClass, *MetaSoundClass, MoveTemp(PresetCreateAction), FPresetTemplate::StaticStruct()->GetDisplayNameText())
1067 Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(MetaSoundClass);
1068 Объявляет — FToolMenuSection* PlaybackSection = CastChecked<UAssetDefinition_SoundAssetBase>(AssetDefinition)->FindSoundContextMenuSection("Playback");
1069 Вызывает check(PlaybackSection)
1071 Вызывает PlaybackSection->AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([AssetIcon](FToolMenuSection& InSection) { auto IsPlayingThis = [](const FToolMenuContext& InContext) { return UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, true /* bMustMatchContext */); }; auto IsNotPlayingThis = [](const FToolMenuContext& InContext) { return !UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, true /* bMustMatchContext */); }; auto IsNotPlayingAny = [](const FToolMenuContext& InContext) { return !UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, false /* bMustMatchContext */); }; auto IsPlayingAny = [](const FToolMenuContext& InContext) { return UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, false /* bMustMatchContext */); }; auto IsPlayingOther = [](const FToolMenuContext& InContext) { return UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, false /* bMustMatchContext */) && !UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, true /* bMustMatchContext */); }; { const TAttribute<FText> Label = LOCTEXT("Sound_PlaySound" , "Play"); const TAttribute<FText> ToolTip = LOCTEXT("Sound_PlaySoundTooltip", "Plays the selected sound."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Play.Small"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::ExecutePlaySound); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::CanExecutePlayCommand); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateLambda(IsNotPlayingThis); InSection.AddMenuEntry("Sound_PlaySound", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("Sound_RestartSound", "Restart"); const TAttribute<FText> ToolTip = LOCTEXT("Sound_RestartSoundTooltip", "Restarts the selected sound."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Cascade.RestartInLevel.Small"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::ExecutePlaySound); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::CanExecutePlayCommand); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateLambda(IsPlayingThis); InSection.AddMenuEntry("Sound_RestartSound", Label, ToolTip, Icon, UIAction); } { // Stop const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Stop.Small"); { // Selected const TAttribute<FText> StopSelectedToolTip = LOCTEXT("Sound_StopSoundTooltip", "Stops the selected sound."); { const TAttribute<FText> Label = LOCTEXT("Sound_StopSoundDisabled", "Stop"); FToolUIAction UIAction; UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda(IsPlayingThis); UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::ExecuteStopSound); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateLambda([IsNotPlayingAny, IsPlayingThis](const FToolMenuContext& Context) { return IsNotPlayingAny(Context) || IsPlayingThis(Context); }); InSection.AddMenuEntry("Sound_StopSound", Label, StopSelectedToolTip, Icon, UIAction); } } { // Other const TAttribute<FText> Label = TAttribute<FText>::CreateLambda([]() { if (const USoundBase* OtherSound = UAssetDefinition_SoundBase::GetPlayingSound()) { return FText::Format(LOCTEXT("Sound_StopSoundOtherFormat", "Stop ({0})"), FText::FromName(OtherSound->GetFName())); } return LOCTEXT("Sound_StopSoundOther", "Stop (Other)"); }); const TAttribute<FText> ToolTip = LOCTEXT("Sound_StopOtherSoundTooltip", "Stops the currently previewing (other) sound."); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::ExecuteStopSound); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateLambda(IsPlayingOther); InSection.AddMenuEntry("Sound_StopOtherSound", Label, ToolTip, Icon, UIAction); } } { const TAttribute<FText> Label = LOCTEXT("Sound_MuteSound", "Mute"); const TAttribute<FText> ToolTip = LOCTEXT("Sound_MuteSoundTooltip", "Mutes the selected sounds."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Mute.Small"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::ExecuteMuteSound); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::CanExecuteMuteCommand); UIAction.GetActionCheckState = FToolMenuGetActionCheckState::CreateStatic(&UAssetDefinition_MetaSoundSource::IsActionCheckedMute); InSection.AddMenuEntry("Sound_SoundMute", Label, ToolTip, Icon, UIAction, EUserInterfaceActionType::ToggleButton); } { const TAttribute<FText> Label = LOCTEXT("Sound_SoloSound", "Solo"); const TAttribute<FText> ToolTip = LOCTEXT("Sound_SoloSoundTooltip", "Solos the selected sounds."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Solo.Small"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::ExecuteSoloSound); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::CanExecuteSoloCommand); UIAction.GetActionCheckState = FToolMenuGetActionCheckState::CreateStatic(&UAssetDefinition_MetaSoundSource::IsActionCheckedSolo); InSection.AddMenuEntry("Sound_StopSolo", Label, ToolTip, Icon, UIAction, EUserInterfaceActionType::ToggleButton); } { const TAttribute<FText> Label = LOCTEXT("Sound_ClearMutedSoloed", "Clear Muted/Soloed"); const TAttribute<FText> ToolTip = LOCTEXT("Sound_ClearMutedSoloedTooltip", "Clear all flags to mute/solo specific assets."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "PropertyWindow.DiffersFromDefault"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::ExecuteClearMutesAndSolos); UIAction.IsActionVisibleDelegate = FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::CanExecuteClearMutesAndSolos); InSection.AddMenuEntry("Sound_ClearMuteSoloSettings", Label, ToolTip, Icon, UIAction); } }))
1171 Объявляет — FToolUIAction CreateAction;
1172 Записывает в CreateAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&AssetDefinitionsPrivate::ExecuteCreateMetaSoundPreset<UMetaSoundPatch, UMetaSoundFactory>)
1173 Записывает в CreateAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&AssetDefinitionsPrivate::CanCreateMetaSoundPreset)
1174 Объявляет — const FSlateIcon AssetIcon = Metasound::Editor::Style::CreateSlateIcon("ClassIcon.MetasoundPatch");
1176 Вызывает RegisterTemplateActions<UMetaSoundPatch, UMetaSoundFactory>(AssetIcon)
1178 Объявляет — const UClass* MetaSoundClass = UMetaSoundPatch::StaticClass();
1179 Вызывает check(MetaSoundClass)
1180 Вызывает AssetDefinitionsPrivate::AddPresetActions(AssetIcon, *MetaSoundClass, *MetaSoundClass, MoveTemp(CreateAction), FPresetTemplate::StaticStruct()->GetDisplayNameText())
1185 Объявляет — const FNewToolMenuSectionDelegate AssetActionsSectionDelegate = FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { InSection.AddMenuEntry( "ReassignClassName", LOCTEXT("ReassignClassNameTitle", "Reassign Asset Class Guid"), LOCTEXT("ReassignClassNameTooltipText", "Reassigns class name (asset class guid) on selected assets and fixes up asset references.\n" \ "Useful for fixing up asset key errors caused by MetaSound assets with duplicate class names, \n " \ "which can occur when assets are duplicated outside of the editor."), FSlateIcon(), FToolMenuExecuteAction::CreateStatic(&AssetDefinitionsPrivate::ExecuteReassignClassName) ); });
1198 Вызывает Metasound::IMetasoundUObjectRegistry::Get().IterateRegisteredUClasses([&AssetActionsSectionDelegate](UClass& InClass) { const FString MenuName = TEXT("ContentBrowser.AssetContextMenu.") + InClass.GetName() + TEXT(".AssetActionsSubMenu"); UToolMenu* AssetActionsMenu = UToolMenus::Get()->ExtendMenu(FName(MenuName)); FToolMenuSection& MetaSoundAssetActionsMenu = AssetActionsMenu->AddSection("MetaSoundAssetContextActions", LOCTEXT("MetaSoundAssetContextActionsMenuHeading", "MetaSound")); MetaSoundAssetActionsMenu.AddDynamicEntry(NAME_None, AssetActionsSectionDelegate); })
1210 Объявляет — auto ExecuteBrowseInputs = [](const FToolMenuContext& InContext) { const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext); if (!CBContext) { return; } TArray<TWeakObjectPtr<UObject>> SelectedAssets; for (const FAssetData& AssetData : CBContext->SelectedAssets) { const UClass* AssetClass = AssetData.GetClass(); if (!AssetClass || !Metasound::IMetasoundUObjectRegistry::Get().IsRegisteredClass(*AssetClass)) { continue; } if (UObject* Asset = AssetData.GetAsset()) { SelectedAssets.Add(Asset); } } if (SelectedAssets.IsEmpty()) { return; } TSharedPtr<SDockTab> ExistingTab = FGlobalTabmanager::Get()->TryInvokeTab(SMetasoundInputBrowser::TabId); if (ExistingTab.IsValid()) { TSharedRef<SMetasoundInputBrowser> Browser = StaticCastSharedRef<SMetasoundInputBrowser>(ExistingTab->GetContent()); Browser->SetAssets(SelectedAssets); } };
1247 Объявляет — UToolMenu* BaseMenu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu");
1248 Объявляет — FToolMenuSection& Section = BaseMenu->FindOrAddSection("MetaSoundBrowseInputs", LOCTEXT("MetaSoundBrowseInputsHeading", "MetaSound"));
1250 Объявляет — const FNewToolMenuSectionDelegate BaseDelegate = FNewToolMenuSectionDelegate::CreateLambda( [ExecuteBrowseInputs](FToolMenuSection& InSection) { FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda(ExecuteBrowseInputs); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateLambda([](const FToolMenuContext& InContext) { const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext); if (!CBContext) { return false; } for (const FAssetData& AssetData : CBContext->SelectedAssets) { const UClass* AssetClass = AssetData.GetClass(); if (AssetClass && Metasound::IMetasoundUObjectRegistry::Get().IsRegisteredClass(*AssetClass)) { return true; } } return false; }); InSection.AddMenuEntry( "MetaSound_BrowseInputs", LOCTEXT("BrowseInputsTitle", "Browse MetaSound Inputs..."), LOCTEXT("BrowseInputsTooltip", "Open the MetaSound Input Browser to view and edit input values across selected assets in bulk."), Metasound::Editor::Style::CreateSlateIcon("MetasoundEditor.Metasound.Icon"), UIAction ); });
1282 Вызывает Section.AddDynamicEntry(NAME_None, BaseDelegate)
```

<a id="sym-676636"></a>

## MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 1072 · function

```
MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51202(FToolMenuSection& InSection)
```

Лямбда AST · строки 1072–1165

```
1071 Захват лямбды — [AssetIcon]
1073 Объявляет — auto IsPlayingThis = [](const FToolMenuContext& InContext) { return UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, true /* bMustMatchContext */); };
1074 Объявляет — auto IsNotPlayingThis = [](const FToolMenuContext& InContext) { return !UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, true /* bMustMatchContext */); };
1075 Объявляет — auto IsNotPlayingAny = [](const FToolMenuContext& InContext) { return !UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, false /* bMustMatchContext */); };
1076 Объявляет — auto IsPlayingAny = [](const FToolMenuContext& InContext) { return UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, false /* bMustMatchContext */); };
1077 Объявляет — auto IsPlayingOther = [](const FToolMenuContext& InContext) { return UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, false /* bMustMatchContext */) && !UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, true /* bMustMatchContext */); };
1080 Объявляет — const TAttribute<FText> Label = LOCTEXT("Sound_PlaySound" , "Play");
1081 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Sound_PlaySoundTooltip", "Plays the selected sound.");
1082 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Play.Small");
1084 Объявляет — FToolUIAction UIAction;
1085 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::ExecutePlaySound)
1086 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::CanExecutePlayCommand)
1087 Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateLambda(IsNotPlayingThis)
1088 Вызывает InSection.AddMenuEntry("Sound_PlaySound", Label, ToolTip, Icon, UIAction)
1091 Объявляет — const TAttribute<FText> Label = LOCTEXT("Sound_RestartSound", "Restart");
1092 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Sound_RestartSoundTooltip", "Restarts the selected sound.");
1093 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Cascade.RestartInLevel.Small");
1095 Объявляет — FToolUIAction UIAction;
1096 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::ExecutePlaySound)
1097 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::CanExecutePlayCommand)
1098 Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateLambda(IsPlayingThis)
1099 Вызывает InSection.AddMenuEntry("Sound_RestartSound", Label, ToolTip, Icon, UIAction)
1103 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Stop.Small");
1105 Объявляет — const TAttribute<FText> StopSelectedToolTip = LOCTEXT("Sound_StopSoundTooltip", "Stops the selected sound.");
1107 Объявляет — const TAttribute<FText> Label = LOCTEXT("Sound_StopSoundDisabled", "Stop");
1109 Объявляет — FToolUIAction UIAction;
1110 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda(IsPlayingThis)
1111 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::ExecuteStopSound)
1112 Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateLambda([IsNotPlayingAny, IsPlayingThis](const FToolMenuContext& Context) { return IsNotPlayingAny(Context) || IsPlayingThis(Context); })
1113 Вызывает InSection.AddMenuEntry("Sound_StopSound", Label, StopSelectedToolTip, Icon, UIAction)
1117 Объявляет — const TAttribute<FText> Label = TAttribute<FText>::CreateLambda([]() { if (const USoundBase* OtherSound = UAssetDefinition_SoundBase::GetPlayingSound()) { return FText::Format(LOCTEXT("Sound_StopSoundOtherFormat", "Stop ({0})"), FText::FromName(OtherSound->GetFName())); } return LOCTEXT("Sound_StopSoundOther", "Stop (Other)"); });
1125 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Sound_StopOtherSoundTooltip", "Stops the currently previewing (other) sound.");
1126 Объявляет — FToolUIAction UIAction;
1127 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::ExecuteStopSound)
1128 Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateLambda(IsPlayingOther)
1129 Вызывает InSection.AddMenuEntry("Sound_StopOtherSound", Label, ToolTip, Icon, UIAction)
1134 Объявляет — const TAttribute<FText> Label = LOCTEXT("Sound_MuteSound", "Mute");
1135 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Sound_MuteSoundTooltip", "Mutes the selected sounds.");
1136 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Mute.Small");
1138 Объявляет — FToolUIAction UIAction;
1139 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::ExecuteMuteSound)
1140 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::CanExecuteMuteCommand)
1141 Записывает в UIAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateStatic(&UAssetDefinition_MetaSoundSource::IsActionCheckedMute)
1142 Вызывает InSection.AddMenuEntry("Sound_SoundMute", Label, ToolTip, Icon, UIAction, EUserInterfaceActionType::ToggleButton)
1145 Объявляет — const TAttribute<FText> Label = LOCTEXT("Sound_SoloSound", "Solo");
1146 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Sound_SoloSoundTooltip", "Solos the selected sounds.");
1147 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Solo.Small");
1149 Объявляет — FToolUIAction UIAction;
1150 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::ExecuteSoloSound)
1151 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_MetaSoundSource::CanExecuteSoloCommand)
1152 Записывает в UIAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateStatic(&UAssetDefinition_MetaSoundSource::IsActionCheckedSolo)
1153 Вызывает InSection.AddMenuEntry("Sound_StopSolo", Label, ToolTip, Icon, UIAction, EUserInterfaceActionType::ToggleButton)
1156 Объявляет — const TAttribute<FText> Label = LOCTEXT("Sound_ClearMutedSoloed", "Clear Muted/Soloed");
1157 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Sound_ClearMutedSoloedTooltip", "Clear all flags to mute/solo specific assets.");
1158 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "PropertyWindow.DiffersFromDefault");
1160 Объявляет — FToolUIAction UIAction;
1161 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::ExecuteClearMutesAndSolos)
1162 Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_SoundBase::CanExecuteClearMutesAndSolos)
1163 Вызывает InSection.AddMenuEntry("Sound_ClearMuteSoloSettings", Label, ToolTip, Icon, UIAction)
```

<a id="sym-676637"></a>

## MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51202::__anon58386bb51302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 1073 · function

```
MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51202::__anon58386bb51302(const FToolMenuContext& InContext)
```

Лямбда AST · строки 1073–1073

```
1073 Захват лямбды — []
1073 Возвращает UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, true /* bMustMatchContext */)
```

<a id="sym-676638"></a>

## MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51202::__anon58386bb51402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 1074 · function

```
MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51202::__anon58386bb51402(const FToolMenuContext& InContext)
```

Лямбда AST · строки 1074–1074

```
1074 Захват лямбды — []
1074 Возвращает !UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, true /* bMustMatchContext */)
```

<a id="sym-676639"></a>

## MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51202::__anon58386bb51502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 1075 · function

```
MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51202::__anon58386bb51502(const FToolMenuContext& InContext)
```

Лямбда AST · строки 1075–1075

```
1075 Захват лямбды — []
1075 Возвращает !UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, false /* bMustMatchContext */)
```

<a id="sym-676640"></a>

## MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51202::__anon58386bb51602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 1076 · function

```
MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51202::__anon58386bb51602(const FToolMenuContext& InContext)
```

Лямбда AST · строки 1076–1076

```
1076 Захват лямбды — []
1076 Возвращает UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, false /* bMustMatchContext */)
```

<a id="sym-676641"></a>

## MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51202::__anon58386bb51702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 1077 · function

```
MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51202::__anon58386bb51702(const FToolMenuContext& InContext)
```

Лямбда AST · строки 1077–1077

```
1077 Захват лямбды — []
1077 Возвращает UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, false /* bMustMatchContext */) && !UAssetDefinition_SoundBase::IsPlayingContextAsset(InContext, true /* bMustMatchContext */)
```

<a id="sym-676642"></a>

## MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51202::__anon58386bb51802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 1112 · function

```
MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51202::__anon58386bb51802(const FToolMenuContext& Context)
```

Лямбда AST · строки 1112–1112

```
1112 Захват лямбды — [IsNotPlayingAny, IsPlayingThis]
1112 Возвращает IsNotPlayingAny(Context) || IsPlayingThis(Context)
```

<a id="sym-676643"></a>

## MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51202::__anon58386bb51902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 1118 · function

```
MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51202::__anon58386bb51902()
```

Лямбда AST · строки 1118–1124

```
1117 Захват лямбды — []
1119 Если (const USoundBase* OtherSound = UAssetDefinition_SoundBase::GetPlayingSound())
1121   Возвращает FText::Format(LOCTEXT("Sound_StopSoundOtherFormat", "Stop ({0})"), FText::FromName(OtherSound->GetFName()))
1123 Возвращает LOCTEXT("Sound_StopSoundOther", "Stop (Other)")
```

<a id="sym-676644"></a>

## MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 1186 · function

```
MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51a02(FToolMenuSection& InSection)
```

Лямбда AST · строки 1186–1196

```
1185 Захват лямбды — []
1187 Вызывает InSection.AddMenuEntry( "ReassignClassName", LOCTEXT("ReassignClassNameTitle", "Reassign Asset Class Guid"), LOCTEXT("ReassignClassNameTooltipText", "Reassigns class name (asset class guid) on selected assets and fixes up asset references.\n" \ "Useful for fixing up asset key errors caused by MetaSound assets with duplicate class names, \n " \ "which can occur when assets are duplicated outside of the editor."), FSlateIcon(), FToolMenuExecuteAction::CreateStatic(&AssetDefinitionsPrivate::ExecuteReassignClassName) )
```

<a id="sym-676645"></a>

## MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 1199 · function

```
MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51b02(UClass& InClass)
```

Лямбда AST · строки 1199–1205

```
1198 Захват лямбды — [&AssetActionsSectionDelegate]
1200 Объявляет — const FString MenuName = TEXT("ContentBrowser.AssetContextMenu.") + InClass.GetName() + TEXT(".AssetActionsSubMenu");
1201 Объявляет — UToolMenu* AssetActionsMenu = UToolMenus::Get()->ExtendMenu(FName(MenuName));
1202 Объявляет — FToolMenuSection& MetaSoundAssetActionsMenu = AssetActionsMenu->AddSection("MetaSoundAssetContextActions", LOCTEXT("MetaSoundAssetContextActionsMenuHeading", "MetaSound"));
1204 Вызывает MetaSoundAssetActionsMenu.AddDynamicEntry(NAME_None, AssetActionsSectionDelegate)
```

<a id="sym-676646"></a>

## MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 1211 · function

```
MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51c02(const FToolMenuContext& InContext)
```

Лямбда AST · строки 1211–1243

```
1210 Захват лямбды — []
1212 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
1213 Если (!CBContext)
1215   Завершает вызов без значения
1218 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedAssets;
1219 Перебор — for (const FAssetData& AssetData : CBContext->SelectedAssets)
1221   Объявляет — const UClass* AssetClass = AssetData.GetClass();
1222   Если (!AssetClass || !Metasound::IMetasoundUObjectRegistry::Get().IsRegisteredClass(*AssetClass))
1224     Переходит к следующей итерации — continue;
1226   Если (UObject* Asset = AssetData.GetAsset())
1228     Вызывает SelectedAssets.Add(Asset)
1232 Если (SelectedAssets.IsEmpty())
1234   Завершает вызов без значения
1237 Объявляет — TSharedPtr<SDockTab> ExistingTab = FGlobalTabmanager::Get()->TryInvokeTab(SMetasoundInputBrowser::TabId);
1238 Если (ExistingTab.IsValid())
1240   Объявляет — TSharedRef<SMetasoundInputBrowser> Browser = StaticCastSharedRef<SMetasoundInputBrowser>(ExistingTab->GetContent());
1241   Вызывает Browser->SetAssets(SelectedAssets)
```

<a id="sym-676647"></a>

## MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 1252 · function

```
MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51d02(FToolMenuSection& InSection)
```

Лямбда AST · строки 1252–1280

```
1251 Захват лямбды — [ExecuteBrowseInputs]
1253 Объявляет — FToolUIAction UIAction;
1254 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda(ExecuteBrowseInputs)
1255 Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateLambda([](const FToolMenuContext& InContext) { const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext); if (!CBContext) { return false; } for (const FAssetData& AssetData : CBContext->SelectedAssets) { const UClass* AssetClass = AssetData.GetClass(); if (AssetClass && Metasound::IMetasoundUObjectRegistry::Get().IsRegisteredClass(*AssetClass)) { return true; } } return false; })
1273 Вызывает InSection.AddMenuEntry( "MetaSound_BrowseInputs", LOCTEXT("BrowseInputsTitle", "Browse MetaSound Inputs..."), LOCTEXT("BrowseInputsTooltip", "Open the MetaSound Input Browser to view and edit input values across selected assets in bulk."), Metasound::Editor::Style::CreateSlateIcon("MetasoundEditor.Metasound.Icon"), UIAction )
```

<a id="sym-676648"></a>

## MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51d02::__anon58386bb51e02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.cpp, строка 1256 · function

```
MenuExtension_MetaSoundTemplate::__anon58386bb51002::__anon58386bb51102::__anon58386bb51d02::__anon58386bb51e02(const FToolMenuContext& InContext)
```

Лямбда AST · строки 1256–1271

```
1255 Захват лямбды — []
1257 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
1258 Если (!CBContext)
1260   Возвращает false
1262 Перебор — for (const FAssetData& AssetData : CBContext->SelectedAssets)
1264   Объявляет — const UClass* AssetClass = AssetData.GetClass();
1265   Если (AssetClass && Metasound::IMetasoundUObjectRegistry::Get().IsRegisteredClass(*AssetClass))
1267     Возвращает true
1270 Возвращает false
```

<a id="sym-676649"></a>

## UAssetDefinition_MetaSoundPatch::GetAssetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 18 · function

```
FText UAssetDefinition_MetaSoundPatch::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_MetaSoundPatch", "MetaSound Patch". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_MetaSoundPatch", "MetaSound Patch")
```

<a id="sym-676650"></a>

## UAssetDefinition_MetaSoundPatch::GetAssetColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 19 · prototype

```
FLinearColor UAssetDefinition_MetaSoundPatch::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676599)

<a id="sym-676651"></a>

## UAssetDefinition_MetaSoundPatch::GetAssetClass

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 20 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_MetaSoundPatch::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676600)

<a id="sym-676652"></a>

## UAssetDefinition_MetaSoundPatch::GetAssetCategories

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 21 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MetaSoundPatch::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676601)

<a id="sym-676653"></a>

## UAssetDefinition_MetaSoundPatch::OpenAssets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 22 · prototype

```
EAssetCommandResult UAssetDefinition_MetaSoundPatch::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676602)

<a id="sym-676654"></a>

## UAssetDefinition_MetaSoundPatch::GetThumbnailBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 24 · prototype

```
const FSlateBrush * UAssetDefinition_MetaSoundPatch::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676603)

<a id="sym-676655"></a>

## UAssetDefinition_MetaSoundPatch::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 25 · prototype

```
const FSlateBrush * UAssetDefinition_MetaSoundPatch::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676604)

<a id="sym-676656"></a>

## UAssetDefinition_MetaSoundPatch::RebuildSoundContextMenuSections

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 28 · prototype

```
TArray<FToolMenuSection * > UAssetDefinition_MetaSoundPatch::RebuildSoundContextMenuSections() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676605)

<a id="sym-676657"></a>

## UAssetDefinition_MetaSoundSource::GetAssetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 38 · function

```
FText UAssetDefinition_MetaSoundSource::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_MetaSoundSource", "MetaSound Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_MetaSoundSource", "MetaSound Source")
```

<a id="sym-676658"></a>

## UAssetDefinition_MetaSoundSource::GetAssetColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 39 · prototype

```
FLinearColor UAssetDefinition_MetaSoundSource::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676606)

<a id="sym-676659"></a>

## UAssetDefinition_MetaSoundSource::GetAssetClass

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 40 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_MetaSoundSource::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676607)

<a id="sym-676660"></a>

## UAssetDefinition_MetaSoundSource::GetAssetCategories

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 41 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MetaSoundSource::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676608)

<a id="sym-676661"></a>

## UAssetDefinition_MetaSoundSource::OpenAssets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 42 · prototype

```
EAssetCommandResult UAssetDefinition_MetaSoundSource::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676609)

<a id="sym-676662"></a>

## UAssetDefinition_MetaSoundSource::GetThumbnailOverlay

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 44 · prototype

```
TSharedPtr<SWidget> UAssetDefinition_MetaSoundSource::GetThumbnailOverlay(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676622)

<a id="sym-676663"></a>

## UAssetDefinition_MetaSoundSource::GetThumbnailActionOverlay

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 45 · prototype

```
bool UAssetDefinition_MetaSoundSource::GetThumbnailActionOverlay(const FAssetData & InAssetData,FAssetActionThumbnailOverlayInfo & OutActionOverlayInfo) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676624)

<a id="sym-676664"></a>

## UAssetDefinition_MetaSoundSource::ActivateAssets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 46 · prototype

```
EAssetCommandResult UAssetDefinition_MetaSoundSource::ActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676628)

<a id="sym-676665"></a>

## UAssetDefinition_MetaSoundSource::GetAssetActionButtonExtensions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 47 · prototype

```
void UAssetDefinition_MetaSoundSource::GetAssetActionButtonExtensions(const FAssetData & InAssetData,TArray<FAssetButtonActionExtension> & OutExtensions) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676629)

<a id="sym-676666"></a>

## UAssetDefinition_MetaSoundSource::GetThumbnailBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 49 · prototype

```
const FSlateBrush * UAssetDefinition_MetaSoundSource::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676611)

<a id="sym-676667"></a>

## UAssetDefinition_MetaSoundSource::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 50 · prototype

```
const FSlateBrush * UAssetDefinition_MetaSoundSource::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676612)

<a id="sym-676668"></a>

## UAssetDefinition_MetaSoundSource::RebuildSoundContextMenuSections

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 53 · prototype

```
TArray<FToolMenuSection * > UAssetDefinition_MetaSoundSource::RebuildSoundContextMenuSections() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676630)

<a id="sym-676669"></a>

## UAssetDefinition_MetaSoundSource::ExecutePlaySound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 56 · prototype

```
void UAssetDefinition_MetaSoundSource::ExecutePlaySound(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-0677.md#sym-676613)

Комментарий исходника

```
Menu Extension statics
```

<a id="sym-676670"></a>

## UAssetDefinition_MetaSoundSource::ExecuteStopSound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 57 · prototype

```
void UAssetDefinition_MetaSoundSource::ExecuteStopSound(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-0677.md#sym-676614)

<a id="sym-676671"></a>

## UAssetDefinition_MetaSoundSource::CanExecutePlayCommand

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 58 · prototype

```
bool UAssetDefinition_MetaSoundSource::CanExecutePlayCommand(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-0677.md#sym-676615)

<a id="sym-676672"></a>

## UAssetDefinition_MetaSoundSource::IsActionCheckedMute

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 59 · prototype

```
ECheckBoxState UAssetDefinition_MetaSoundSource::IsActionCheckedMute(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-0677.md#sym-676616)

<a id="sym-676673"></a>

## UAssetDefinition_MetaSoundSource::IsActionCheckedSolo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 60 · prototype

```
ECheckBoxState UAssetDefinition_MetaSoundSource::IsActionCheckedSolo(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-0677.md#sym-676617)

<a id="sym-676674"></a>

## UAssetDefinition_MetaSoundSource::ExecuteMuteSound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 61 · prototype

```
void UAssetDefinition_MetaSoundSource::ExecuteMuteSound(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-0677.md#sym-676618)

<a id="sym-676675"></a>

## UAssetDefinition_MetaSoundSource::ExecuteSoloSound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 62 · prototype

```
void UAssetDefinition_MetaSoundSource::ExecuteSoloSound(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-0677.md#sym-676619)

<a id="sym-676676"></a>

## UAssetDefinition_MetaSoundSource::CanExecuteMuteCommand

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 63 · prototype

```
bool UAssetDefinition_MetaSoundSource::CanExecuteMuteCommand(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-0677.md#sym-676620)

<a id="sym-676677"></a>

## UAssetDefinition_MetaSoundSource::CanExecuteSoloCommand

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundAssetDefinitions.h, строка 64 · prototype

```
bool UAssetDefinition_MetaSoundSource::CanExecuteSoloCommand(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-0677.md#sym-676621)

<a id="sym-676678"></a>

## Metasound::Editor::LiteralCustomization::GetGuidPropertyValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 24 · function

```
FGuid Metasound::Editor::LiteralCustomization::GetGuidPropertyValue(TSharedPtr<IPropertyHandle> GuidProperty)
```

AST · строки 24–51

```
28 Объявляет — FGuid Guid = FGuid::NewGuid();
30 Если (!ensure(GuidProperty.IsValid()))
32   Возвращает Guid
35 Объявляет — auto GetGuidUInt = [&GuidProperty](FName Section) { int32 Value = 0; TSharedPtr<IPropertyHandle> SectionHandle = GuidProperty->GetChildHandle(Section); if (ensure(SectionHandle.IsValid())) { SectionHandle->GetValue(Value); } return Value; };
45 Возвращает FGuid( GetGuidUInt(GET_MEMBER_NAME_CHECKED(FGuid, A)), GetGuidUInt(GET_MEMBER_NAME_CHECKED(FGuid, B)), GetGuidUInt(GET_MEMBER_NAME_CHECKED(FGuid, C)), GetGuidUInt(GET_MEMBER_NAME_CHECKED(FGuid, D)) )
```

<a id="sym-676679"></a>

## Metasound::Editor::LiteralCustomization::GetGuidPropertyValue::__anon20072c640102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 36 · function

```
Metasound::Editor::LiteralCustomization::GetGuidPropertyValue::__anon20072c640102(FName Section)
```

Лямбда AST · строки 36–44

```
35 Захват лямбды — [&GuidProperty]
37 Объявляет — int32 Value = 0;
38 Объявляет — TSharedPtr<IPropertyHandle> SectionHandle = GuidProperty->GetChildHandle(Section);
39 Если (ensure(SectionHandle.IsValid()))
41   Вызывает SectionHandle->GetValue(Value)
43 Возвращает Value
```

<a id="sym-676680"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::FMetasoundDefaultLiteralCustomizationBase

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 54 · function

```
Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::FMetasoundDefaultLiteralCustomizationBase(IDetailCategoryBuilder & InDefaultCategoryBuilder)
```

AST · строки 54–57

```
55 Инициализирует — : DefaultCategoryBuilder(&InDefaultCategoryBuilder)
56 Пустое тело функции.
```

<a id="sym-676681"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::~FMetasoundDefaultLiteralCustomizationBase

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 59 · function

```
Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::~FMetasoundDefaultLiteralCustomizationBase()
```

AST · строки 59–68

```
61 Если (UMetaSoundSettings* Settings = GetMutableDefault<UMetaSoundSettings>())
63   Если (OnPageSettingsUpdatedHandle.IsValid())
65     Вызывает Settings->GetOnPageSettingsUpdatedDelegate().Remove(OnPageSettingsUpdatedHandle)
```

<a id="sym-676682"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultComboBox

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 70 · function

```
void Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultComboBox(UMetasoundEditorGraphMemberDefaultLiteral & Literal,FText RowName)
```

AST · строки 70–229

```
72 Объявляет — using namespace Engine;
74 Вызывает check(DefaultCategoryBuilder)
76 Объявляет — TWeakObjectPtr<UMetasoundEditorGraphMemberDefaultLiteral> LiteralPtr(&Literal);
77 Если (UMetaSoundSettings* Settings = GetMutableDefault<UMetaSoundSettings>())
79   Объявляет — FOnPageSettingsUpdated& UpdatedDelegate = Settings->GetOnPageSettingsUpdatedDelegate();
80   Если (OnPageSettingsUpdatedHandle.IsValid())
82     Вызывает UpdatedDelegate.Remove(OnPageSettingsUpdatedHandle)
84   Записывает в OnPageSettingsUpdatedHandle значение UpdatedDelegate.AddLambda([this, LiteralPtr]() { UpdatePagePickerNames(LiteralPtr); if (PageDefaultComboBox.IsValid()) { PageDefaultComboBox->RefreshOptions(); } })
93 Иначе
95   Завершает вызов без значения
98 Операция — SAssignNew(PageDefaultComboBox, SSearchableComboBox) .OptionsSource(&AddablePageStringNames) .OnGenerateWidget_Lambda([](TSharedPtr<FString> InItem) { return SNew(STextBlock).Text(FText::FromString(*InItem)); }) .OnSelectionChanged_Lambda([this, LiteralPtr](TSharedPtr<FString> NameToAdd, ESelectInfo::Type InSelectInfo) { using namespace Engine; using namespace Frontend; if (InSelectInfo != ESelectInfo::OnNavigation) { if (!LiteralPtr.IsValid()) { return; } UMetasoundEditorGraphMember* Member = LiteralPtr->FindMember(); if (!Member) { return; } if (!NameToAdd.IsValid()) { return; } const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>(); check(Settings); if (const FMetaSoundPageSettings* PageSettings = Settings->FindPageSettings(FName(*NameToAdd))) { const FScopedTransaction Transaction(FText::Format(LOCTEXT("AddPageDefaultValueTransactionFormat", "Add '{0}' Page '{1}' Default Value"), FText::FromName(Member->GetMemberName()), FText::FromString(*NameToAdd))); FMetaSoundFrontendDocumentBuilder& Builder = Member->GetFrontendBuilderChecked(); UObject& MetaSound = Builder.CastDocumentObjectChecked<UObject>(); MetaSound.Modify(); LiteralPtr->Modify(); const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>(); check(EditorSettings); TArray<FGuid> ImplementedGuids; LiteralPtr->IterateDefaults([&ImplementedGuids](const FGuid& PageID, FMetasoundFrontendLiteral) { ImplementedGuids.Add(PageID); }); const FGuid FallbackPageID = EditorSettings->ResolveAuditionPage(ImplementedGuids, PageSettings->UniqueId); LiteralPtr->InitDefault(PageSettings->UniqueId); FMetasoundFrontendLiteral InitValue; if (LiteralPtr->TryFindDefault(InitValue, &FallbackPageID)) { LiteralPtr->SetFromLiteral(InitValue, PageSettings->UniqueId); } constexpr bool bPostTransaction = false; Member->UpdateFrontendDefaultLiteral(bPostTransaction, &PageSettings->UniqueId); FMetasoundAssetBase& MetasoundAsset = Editor::FGraphBuilder::GetOutermostMetaSoundChecked(*LiteralPtr); MetasoundAsset.GetModifyContext().AddMemberIDsModified({ Member->GetMemberID() }); UpdatePagePickerNames(LiteralPtr); PageDefaultComboBox->RefreshOptions(); FGraphBuilder::RegisterGraphWithFrontend(MetaSound); } } }) .Content() [ SNew(STextBlock) .Text(LOCTEXT("AddPageDefaultValuePrompt", "Add Page Default Value...")) ]
175 Операция — DefaultCategoryBuilder->AddCustomRow(RowName) .IsEnabled(GetEnabled()) .ValueContent() [ SNew(SHorizontalBox) .Visibility(Visibility) + SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ PageDefaultComboBox->AsShared() ] ] .ResetToDefaultContent() [ PropertyCustomizationHelpers::MakeResetButton(FSimpleDelegate::CreateLambda([this, LiteralPtr]() { using namespace Frontend; if (!LiteralPtr.IsValid()) { return; } UMetasoundEditorGraphMember* Member = LiteralPtr->FindMember(); if (!Member) { return; } const FScopedTransaction Transaction(LOCTEXT("ResetPageDefaultsTransaction", "Reset Paged Defaults")); const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>(); check(Settings); FMetaSoundFrontendDocumentBuilder& Builder = Member->GetFrontendBuilderChecked(); UObject& MetaSound = Builder.CastDocumentObjectChecked<UObject>(); MetaSound.Modify(); LiteralPtr->Modify(); LiteralPtr->ResetDefaults(); constexpr bool bPostTransaction = false; Member->UpdateFrontendDefaultLiteral(bPostTransaction); FMetasoundAssetBase& MetasoundAsset = Editor::FGraphBuilder::GetOutermostMetaSoundChecked(*LiteralPtr); MetasoundAsset.GetModifyContext().AddMemberIDsModified({ Member->GetMemberID() }); UpdatePagePickerNames(LiteralPtr); PageDefaultComboBox->RefreshOptions(); FGraphBuilder::RegisterGraphWithFrontend(MetaSound); }), LOCTEXT("ResetPageDefaultsTooltip", "Resets page defaults for the given member, leaving just the initial value for the required 'Default' page.")) ]
```

<a id="sym-676683"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultComboBox::__anon20072c640202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 85 · function

```
Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultComboBox::__anon20072c640202()
```

Лямбда AST · строки 85–91

```
84 Захват лямбды — [this, LiteralPtr]
86 Вызывает UpdatePagePickerNames(LiteralPtr)
87 Если (PageDefaultComboBox.IsValid())
89   Вызывает PageDefaultComboBox->RefreshOptions()
```

<a id="sym-676684"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultComboBox::__anon20072c640302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 101 · function

```
Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultComboBox::__anon20072c640302(TSharedPtr<FString> InItem)
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — []
102 Возвращает SNew(STextBlock).Text(FText::FromString(*InItem))
```

<a id="sym-676685"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultComboBox::__anon20072c640402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 105 · function

```
Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultComboBox::__anon20072c640402(TSharedPtr<FString> NameToAdd, ESelectInfo::Type InSelectInfo)
```

Лямбда AST · строки 105–168

```
104 Захват лямбды — [this, LiteralPtr]
106 Объявляет — using namespace Engine;
107 Объявляет — using namespace Frontend;
109 Если (InSelectInfo != ESelectInfo::OnNavigation)
111   Если (!LiteralPtr.IsValid())
113     Завершает вызов без значения
116   Объявляет — UMetasoundEditorGraphMember* Member = LiteralPtr->FindMember();
117   Если (!Member)
119     Завершает вызов без значения
122   Если (!NameToAdd.IsValid())
124     Завершает вызов без значения
127   Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
128   Вызывает check(Settings)
129   Если (const FMetaSoundPageSettings* PageSettings = Settings->FindPageSettings(FName(*NameToAdd)))
131     Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("AddPageDefaultValueTransactionFormat", "Add '{0}' Page '{1}' Default Value"), FText::FromName(Member->GetMemberName()), FText::FromString(*NameToAdd)));
135     Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = Member->GetFrontendBuilderChecked();
136     Объявляет — UObject& MetaSound = Builder.CastDocumentObjectChecked<UObject>();
137     Вызывает MetaSound.Modify()
138     Вызывает LiteralPtr->Modify()
140     Объявляет — const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>();
141     Вызывает check(EditorSettings)
143     Объявляет — TArray<FGuid> ImplementedGuids;
144     Вызывает LiteralPtr->IterateDefaults([&ImplementedGuids](const FGuid& PageID, FMetasoundFrontendLiteral) { ImplementedGuids.Add(PageID); })
149     Объявляет — const FGuid FallbackPageID = EditorSettings->ResolveAuditionPage(ImplementedGuids, PageSettings->UniqueId);
151     Вызывает LiteralPtr->InitDefault(PageSettings->UniqueId)
153     Объявляет — FMetasoundFrontendLiteral InitValue;
154     Если (LiteralPtr->TryFindDefault(InitValue, &FallbackPageID))
156       Вызывает LiteralPtr->SetFromLiteral(InitValue, PageSettings->UniqueId)
158     Объявляет — constexpr bool bPostTransaction = false;
159     Вызывает Member->UpdateFrontendDefaultLiteral(bPostTransaction, &PageSettings->UniqueId)
160     Объявляет — FMetasoundAssetBase& MetasoundAsset = Editor::FGraphBuilder::GetOutermostMetaSoundChecked(*LiteralPtr);
161     Вызывает MetasoundAsset.GetModifyContext().AddMemberIDsModified({ Member->GetMemberID() })
163     Вызывает UpdatePagePickerNames(LiteralPtr)
164     Вызывает PageDefaultComboBox->RefreshOptions()
165     Вызывает FGraphBuilder::RegisterGraphWithFrontend(MetaSound)
```

<a id="sym-676686"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultComboBox::__anon20072c640402::__anon20072c640502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 145 · function

```
Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultComboBox::__anon20072c640402::__anon20072c640502(const FGuid& PageID, FMetasoundFrontendLiteral)
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — [&ImplementedGuids]
146 Вызывает ImplementedGuids.Add(PageID)
```

<a id="sym-676687"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultComboBox::__anon20072c640602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 193 · function

```
Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultComboBox::__anon20072c640602()
```

Лямбда AST · строки 193–227

```
192 Захват лямбды — [this, LiteralPtr]
194 Объявляет — using namespace Frontend;
196 Если (!LiteralPtr.IsValid())
198   Завершает вызов без значения
201 Объявляет — UMetasoundEditorGraphMember* Member = LiteralPtr->FindMember();
202 Если (!Member)
204   Завершает вызов без значения
207 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ResetPageDefaultsTransaction", "Reset Paged Defaults"));
209 Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
210 Вызывает check(Settings)
212 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = Member->GetFrontendBuilderChecked();
213 Объявляет — UObject& MetaSound = Builder.CastDocumentObjectChecked<UObject>();
214 Вызывает MetaSound.Modify()
215 Вызывает LiteralPtr->Modify()
217 Вызывает LiteralPtr->ResetDefaults()
219 Объявляет — constexpr bool bPostTransaction = false;
220 Вызывает Member->UpdateFrontendDefaultLiteral(bPostTransaction)
222 Объявляет — FMetasoundAssetBase& MetasoundAsset = Editor::FGraphBuilder::GetOutermostMetaSoundChecked(*LiteralPtr);
223 Вызывает MetasoundAsset.GetModifyContext().AddMemberIDsModified({ Member->GetMemberID() })
224 Вызывает UpdatePagePickerNames(LiteralPtr)
225 Вызывает PageDefaultComboBox->RefreshOptions()
226 Вызывает FGraphBuilder::RegisterGraphWithFrontend(MetaSound)
```

<a id="sym-676688"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultNameWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 231 · function

```
TSharedRef<SWidget> Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultNameWidget(UMetasoundEditorGraphMemberDefaultLiteral & Literal,TSharedRef<IPropertyHandle> ElementProperty)
```

AST · строки 231–350

```
233 Объявляет — TSharedPtr<IPropertyHandle> PageNameProperty = ElementProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMetasoundEditorMemberPageDefault, PageName));
234 Если (!ensure(PageNameProperty.IsValid()))
236   Возвращает SNullWidget::NullWidget
239 Объявляет — FText PageNameText;
240 Вызывает PageNameProperty->GetValueAsFormattedText(PageNameText)
242 Объявляет — TSharedRef<SHorizontalBox> NameBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 0) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(PageNameText) ];
253 Объявляет — const UMetasoundEditorGraphMember* Member = Literal.FindMember();
254 Если (!ensure(Member))
256   Возвращает SNullWidget::NullWidget
260 Объявляет — const FGuid PageID = LiteralCustomization::GetGuidPropertyValue(ElementProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMetasoundEditorMemberPageDefault, PageID)));
261 Если (PageID != Frontend::DefaultPageID)
263   Объявляет — TWeakObjectPtr<UMetasoundEditorGraphMemberDefaultLiteral> LiteralPtr(&Literal);
265   Объявляет — FName PageName;
266   Вызывает PageNameProperty->GetValue(PageName)
267   Объявляет — const FText RemoveDescription = FText::Format(LOCTEXT("RemovePageDefaultTransactionFormat", "Remove '{0}' Page '{1}' Default Value"), FText::FromName(Member->GetMemberName()), FText::FromName(PageName));
268   Объявляет — TSharedRef<SWidget> RemovePageDefaultButton = PropertyCustomizationHelpers::MakeDeleteButton(FSimpleDelegate::CreateLambda([this, RemoveDescription, PageID, LiteralPtr]() { using namespace Frontend; if (!LiteralPtr.IsValid()) { return; } UMetasoundEditorGraphMember* Member = LiteralPtr->FindMember(); if (!Member) { return; } const FScopedTransaction Transaction(RemoveDescription); const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>(); check(Settings); FMetaSoundFrontendDocumentBuilder& Builder = Member->GetFrontendBuilderChecked(); UObject& MetaSound = Builder.CastDocumentObjectChecked<UObject>(); MetaSound.Modify(); LiteralPtr->Modify(); LiteralPtr->RemoveDefault(PageID); constexpr bool bPostTransaction = false; Member->UpdateFrontendDefaultLiteral(bPostTransaction, /*InPageID=*/nullptr, EMetaSoundLiteralChangeType::Remove); FMetasoundAssetBase& MetasoundAsset = Editor::FGraphBuilder::GetOutermostMetaSoundChecked(*LiteralPtr); MetasoundAsset.GetModifyContext().AddMemberIDsModified({ Member->GetMemberID() }); UpdatePagePickerNames(LiteralPtr); PageDefaultComboBox->RefreshOptions(); FGraphBuilder::RegisterGraphWithFrontend(MetaSound); }), RemoveDescription);
306   Операция — NameBox->AddSlot() .FillWidth(1) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2, 0) [ RemovePageDefaultButton ]
316 Если (Member->IsDefaultPaged())
318   Объявляет — TAttribute<EVisibility> ExecVisibility = TAttribute<EVisibility>::CreateLambda([MemberPtr = TWeakObjectPtr<const UMetasoundEditorGraphMember>(Member), PageID]() { if (const UMetasoundEditorGraphMember* GraphMember = MemberPtr.Get()) { const FMetaSoundFrontendDocumentBuilder& Builder = GraphMember->GetFrontendBuilderChecked(); if (const FMetasoundFrontendClassInput* ClassInput = Builder.FindGraphInput(GraphMember->GetMemberName())) { const bool bIsPreviewing = Editor::IsPreviewingPageInputDefault(Builder, *ClassInput, PageID); return bIsPreviewing ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; } return EVisibility::Collapsed; });
334   Объявляет — TSharedRef<SWidget> ExecImageWidget = SNew(SImage) .Image(Style::CreateSlateIcon("MetasoundEditor.Page.Executing").GetIcon()) .ColorAndOpacity(Style::GetPageExecutingColor()) .Visibility(MoveTemp(ExecVisibility));
339   Операция — NameBox->AddSlot() .FillWidth(1) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2, 0) [ ExecImageWidget ]
349 Возвращает NameBox
```

<a id="sym-676689"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultNameWidget::__anon20072c640702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 269 · function

```
Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultNameWidget::__anon20072c640702()
```

Лямбда AST · строки 269–303

```
268 Захват лямбды — [this, RemoveDescription, PageID, LiteralPtr]
270 Объявляет — using namespace Frontend;
272 Если (!LiteralPtr.IsValid())
274   Завершает вызов без значения
277 Объявляет — UMetasoundEditorGraphMember* Member = LiteralPtr->FindMember();
278 Если (!Member)
280   Завершает вызов без значения
283 Объявляет — const FScopedTransaction Transaction(RemoveDescription);
285 Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
286 Вызывает check(Settings)
288 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = Member->GetFrontendBuilderChecked();
289 Объявляет — UObject& MetaSound = Builder.CastDocumentObjectChecked<UObject>();
290 Вызывает MetaSound.Modify()
291 Вызывает LiteralPtr->Modify()
293 Вызывает LiteralPtr->RemoveDefault(PageID)
295 Объявляет — constexpr bool bPostTransaction = false;
296 Вызывает Member->UpdateFrontendDefaultLiteral(bPostTransaction, /*InPageID=*/nullptr, EMetaSoundLiteralChangeType::Remove)
298 Объявляет — FMetasoundAssetBase& MetasoundAsset = Editor::FGraphBuilder::GetOutermostMetaSoundChecked(*LiteralPtr);
299 Вызывает MetasoundAsset.GetModifyContext().AddMemberIDsModified({ Member->GetMemberID() })
300 Вызывает UpdatePagePickerNames(LiteralPtr)
301 Вызывает PageDefaultComboBox->RefreshOptions()
302 Вызывает FGraphBuilder::RegisterGraphWithFrontend(MetaSound)
```

<a id="sym-676690"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultNameWidget::__anon20072c640802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 319 · function

```
Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultNameWidget::__anon20072c640802()
```

Лямбда AST · строки 319–332

```
318 Захват лямбды — [MemberPtr = TWeakObjectPtr<const UMetasoundEditorGraphMember>(Member), PageID]
320 Если (const UMetasoundEditorGraphMember* GraphMember = MemberPtr.Get())
322   Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = GraphMember->GetFrontendBuilderChecked();
323   Если (const FMetasoundFrontendClassInput* ClassInput = Builder.FindGraphInput(GraphMember->GetMemberName()))
325     Объявляет — const bool bIsPreviewing = Editor::IsPreviewingPageInputDefault(Builder, *ClassInput, PageID);
326     Возвращает bIsPreviewing ? EVisibility::Visible : EVisibility::Collapsed
328   Возвращает EVisibility::Collapsed
331 Возвращает EVisibility::Collapsed
```

<a id="sym-676691"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::CustomizeDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 352 · function

```
void Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::CustomizeDefaults(UMetasoundEditorGraphMemberDefaultLiteral & InLiteral,IDetailLayoutBuilder & InDetailLayout)
```

Передаёт управление CustomizePageDefaultRows с аргументами InLiteral, InDetailLayout. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает CustomizePageDefaultRows(InLiteral, InDetailLayout)
```

<a id="sym-676692"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::CustomizePageDefaultRows

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 357 · function

```
void Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::CustomizePageDefaultRows(UMetasoundEditorGraphMemberDefaultLiteral & InLiteral,IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 357–437

```
359 Вызывает DefaultProperties.Reset()
361 Объявляет — const UMetasoundEditorGraphMember* Member = InLiteral.FindMember();
362 Если (!Member)
364   Завершает вызов без значения
367 Объявляет — const bool bIsPagedDefault = Member->IsDefaultPaged();
369 Если (bIsPagedDefault)
371   Объявляет — TWeakObjectPtr<UMetasoundEditorGraphMemberDefaultLiteral> LiteralPtr(&InLiteral);
372   Вызывает UpdatePagePickerNames(LiteralPtr)
375 Объявляет — TSharedPtr<IPropertyHandle> DefaultPageArrayHandle = InDetailLayout.AddObjectPropertyData(TArray<UObject*>({ &InLiteral }), UMetasoundEditorGraphMemberDefaultLiteral::GetDefaultsPropertyName());
376 Если (DefaultPageArrayHandle.IsValid())
378   Объявляет — uint32 NumElements = 0;
379   Объявляет — TSharedPtr<IPropertyHandleArray> DefaultValueArray = DefaultPageArrayHandle->AsArray();
380   Если (DefaultValueArray.IsValid())
382     Вызывает DefaultValueArray->GetNumElements(NumElements)
383     Объявляет — const bool bHasLocalPageValues = NumElements > 1;
384     Объявляет — const bool bShowPageModifiers = Editor::IsInputPageEditingEnabled(Member->GetFrontendBuilderChecked(), bHasLocalPageValues);
385     Если (bIsPagedDefault && bShowPageModifiers)
387       Вызывает BuildPageDefaultComboBox(InLiteral, DefaultPageArrayHandle->GetPropertyDisplayName())
390     Цикл — for (uint32 Index = 0; Index < NumElements; ++Index)
392       Объявляет — TSharedRef<IPropertyHandle> ElementProperty = DefaultValueArray->GetElement(Index);
393       Объявляет — TSharedPtr<IPropertyHandle> ValueProperty = ElementProperty->GetChildHandle("Value");
394       Если (!ValueProperty.IsValid())
396         Переходит к следующей итерации — continue;
399       Вызывает DefaultProperties.Add(ValueProperty)
401       Объявляет — IDetailPropertyRow& ValueRow = InDetailLayout.AddPropertyToCategory(ValueProperty);
402       Вызывает ValueRow.CustomWidget(true /*bShowChilden */)
405       Если (bIsPagedDefault && bShowPageModifiers)
407         Операция — (*ValueRow.CustomNameWidget()) [ BuildPageDefaultNameWidget(InLiteral, ElementProperty) ]
412       Иначе
414         Объявляет — TSharedRef<IPropertyHandle> PagedDefaultProperty = ElementProperty;
415         Объявляет — uint32 NumChildren = 0;
416         Если (ElementProperty->GetNumChildren(NumChildren) == FPropertyAccess::Result::Success && NumChildren > 0)
418           Записывает в PagedDefaultProperty значение ElementProperty->GetChildHandle(0).ToSharedRef()
420         Операция — (*ValueRow.CustomNameWidget()) [ PagedDefaultProperty->CreatePropertyNameWidget() ]
425       Вызывает ValueRow.ShowPropertyButtons(false)
428       Вызывает BuildDefaultValueWidget(ValueRow, ValueProperty)
429       Вызывает ValueRow.IsEnabled(GetEnabled())
430       Если (ResetOverride.IsSet())
432         Вызывает ValueRow.OverrideResetToDefault(ResetOverride.GetValue())
```

<a id="sym-676693"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildDefaultValueWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 439 · function

```
void Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildDefaultValueWidget(IDetailPropertyRow & ValueRow,TSharedPtr<IPropertyHandle> ValueProperty)
```

AST · строки 439–450

```
441 Если (!ValueProperty.IsValid())
443   Завершает вызов без значения
446 Операция — (*ValueRow.CustomValueWidget()) [ ValueProperty->CreatePropertyValueWidget() ]
```

<a id="sym-676694"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::CustomizeLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 452 · function

```
TArray<IDetailPropertyRow * > Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::CustomizeLiteral(UMetasoundEditorGraphMemberDefaultLiteral & InLiteral,IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 452–456

```
454 Вызывает CustomizeDefaults(InLiteral, InDetailLayout)
455 Возвращает { }
```

<a id="sym-676695"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::GetDefaultVisibility

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 458 · function

```
TAttribute<EVisibility> Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::GetDefaultVisibility() const
```

AST · строки 458–461

```
460 Возвращает Visibility
```

<a id="sym-676696"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::GetEnabled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 463 · function

```
TAttribute<bool> Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::GetEnabled() const
```

AST · строки 463–466

```
465 Возвращает Enabled
```

<a id="sym-676697"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::SetDefaultVisibility

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 468 · function

```
void Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::SetDefaultVisibility(TAttribute<EVisibility> InVisibility)
```

Выполняет присваивание Visibility из InVisibility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 468–471

```
470 Записывает в Visibility значение InVisibility
```

<a id="sym-676698"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::SetEnabled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 473 · function

```
void Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::SetEnabled(TAttribute<bool> InEnabled)
```

Выполняет присваивание Enabled из InEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 473–476

```
475 Записывает в Enabled значение InEnabled
```

<a id="sym-676699"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::SetResetOverride

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 478 · function

```
void Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::SetResetOverride(const TOptional<FResetToDefaultOverride> & InResetOverride)
```

Выполняет присваивание ResetOverride из InResetOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 478–481

```
480 Записывает в ResetOverride значение InResetOverride
```

<a id="sym-676700"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::UpdatePagePickerNames

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 483 · function

```
void Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::UpdatePagePickerNames(TWeakObjectPtr<UMetasoundEditorGraphMemberDefaultLiteral> LiteralPtr)
```

AST · строки 483–524

```
485 Объявляет — using namespace Frontend;
487 Вызывает AddablePageStringNames.Reset()
488 Вызывает ImplementedPageNames.Reset()
490 Если (!LiteralPtr.IsValid())
492   Завершает вызов без значения
495 Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
496 Вызывает check(Settings)
498 Объявляет — TSet<FGuid> ImplementedGuids;
499 Вызывает LiteralPtr->IterateDefaults([&ImplementedGuids](const FGuid& PageID, FMetasoundFrontendLiteral) { ImplementedGuids.Add(PageID); })
504 Вызывает Settings->IteratePageSettings([this, &ImplementedGuids](const FMetaSoundPageSettings& PageSettings) { if (!ImplementedGuids.Contains(PageSettings.UniqueId)) { AddablePageStringNames.Add(MakeShared<FString>(PageSettings.Name.ToString())); } })
512 Объявляет — auto GetPageName = [&Settings](const FGuid& PageID) { const FMetaSoundPageSettings* Page = Settings->FindPageSettings(PageID); if (Page) { return Page->Name; } return Metasound::Editor::GetMissingPageName(PageID); };
523 Вызывает Algo::Transform(ImplementedGuids, ImplementedPageNames, GetPageName)
```

<a id="sym-676701"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::UpdatePagePickerNames::__anon20072c640902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 500 · function

```
Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::UpdatePagePickerNames::__anon20072c640902(const FGuid& PageID, FMetasoundFrontendLiteral)
```

Лямбда AST · строки 500–502

```
499 Захват лямбды — [&ImplementedGuids]
501 Вызывает ImplementedGuids.Add(PageID)
```

<a id="sym-676702"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::UpdatePagePickerNames::__anon20072c640a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 505 · function

```
Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::UpdatePagePickerNames::__anon20072c640a02(const FMetaSoundPageSettings& PageSettings)
```

Лямбда AST · строки 505–510

```
504 Захват лямбды — [this, &ImplementedGuids]
506 Если (!ImplementedGuids.Contains(PageSettings.UniqueId))
508   Вызывает AddablePageStringNames.Add(MakeShared<FString>(PageSettings.Name.ToString()))
```

<a id="sym-676703"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::UpdatePagePickerNames::__anon20072c640b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDefaultLiteralCustomization.cpp, строка 513 · function

```
Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::UpdatePagePickerNames::__anon20072c640b02(const FGuid& PageID)
```

Лямбда AST · строки 513–521

```
512 Захват лямбды — [&Settings]
514 Объявляет — const FMetaSoundPageSettings* Page = Settings->FindPageSettings(PageID);
515 Если (Page)
517   Возвращает Page->Name
520 Возвращает Metasound::Editor::GetMissingPageName(PageID)
```

<a id="sym-676704"></a>

## Metasound::Editor::GetMissingPageName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 57 · function

```
const FName Metasound::Editor::GetMissingPageName(const FGuid & InPageID)
```

AST · строки 57–60

```
59 Возвращает FName(*FString::Printf(TEXT("Invalid (...%s)"), *InPageID.ToString().Mid(28, 8)))
```

<a id="sym-676705"></a>

## Metasound::Editor::BuildChildPath

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 62 · function

```
FName Metasound::Editor::BuildChildPath(const FString & InBasePath,FName InPropertyName)
```

AST · строки 62–65

```
64 Возвращает FName(InBasePath + TEXT(".") + InPropertyName.ToString())
```

<a id="sym-676706"></a>

## Metasound::Editor::BuildChildPath

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 67 · function

```
FName Metasound::Editor::BuildChildPath(const FName & InBasePath,FName InPropertyName)
```

AST · строки 67–70

```
69 Возвращает FName(InBasePath.ToString() + TEXT(".") + InPropertyName.ToString())
```

<a id="sym-676707"></a>

## Metasound::Editor::FMetaSoundDetailCustomizationBase::GetMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 72 · function

```
UObject * Metasound::Editor::FMetaSoundDetailCustomizationBase::GetMetaSound() const
```

AST · строки 72–84

```
74 Если (Builder.IsValid())
76   Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder();
77   Если (DocBuilder.IsValid())
79     Возвращает &DocBuilder.CastDocumentObjectChecked<UObject>()
83 Возвращает nullptr
```

<a id="sym-676708"></a>

## Metasound::Editor::FMetaSoundDetailCustomizationBase::InitBuilder

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 86 · function

```
void Metasound::Editor::FMetaSoundDetailCustomizationBase::InitBuilder(UObject & MetaSound)
```

AST · строки 86–90

```
88 Объявляет — using namespace Engine;
89 Вызывает Builder.Reset(&FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(MetaSound))
```

<a id="sym-676709"></a>

## Metasound::Editor::FMetaSoundDetailCustomizationBase::IsGraphEditable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 92 · function

```
bool Metasound::Editor::FMetaSoundDetailCustomizationBase::IsGraphEditable() const
```

Возвращает результат IsEditable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает IsEditable()
```

<a id="sym-676710"></a>

## Metasound::Editor::FMetaSoundDetailCustomizationBase::IsEditable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 97 · function

```
bool Metasound::Editor::FMetaSoundDetailCustomizationBase::IsEditable() const
```

AST · строки 97–111

```
99 Объявляет — using namespace Engine;
101 Если (Builder.IsValid())
103   Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetConstBuilder();
104   Если (DocBuilder.IsValid())
106     Возвращает DocBuilder.FindConstBuildGraphChecked().Style.bIsGraphEditable
110 Возвращает false
```

<a id="sym-676711"></a>

## Metasound::Editor::FMetasoundDetailCustomization::FMetasoundDetailCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 113 · function

```
Metasound::Editor::FMetasoundDetailCustomization::FMetasoundDetailCustomization(FName InDocumentPropertyName)
```

AST · строки 113–116

```
114 Инициализирует — : DocumentPropertyName(InDocumentPropertyName)
115 Пустое тело функции.
```

<a id="sym-676712"></a>

## Metasound::Editor::FMetasoundDetailCustomization::GetTemplatePropertyPath

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 118 · function

```
FName Metasound::Editor::FMetasoundDetailCustomization::GetTemplatePropertyPath() const
```

AST · строки 118–121

```
120 Возвращает BuildChildPath(DocumentPropertyName, GET_MEMBER_NAME_CHECKED(FMetasoundFrontendDocument, Template))
```

<a id="sym-676713"></a>

## Metasound::Editor::FMetasoundDetailCustomization::GetInterfaceVersionsPropertyPath

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 123 · function

```
FName Metasound::Editor::FMetasoundDetailCustomization::GetInterfaceVersionsPropertyPath() const
```

AST · строки 123–126

```
125 Возвращает BuildChildPath(DocumentPropertyName, GET_MEMBER_NAME_CHECKED(FMetasoundFrontendDocument, Interfaces))
```

<a id="sym-676714"></a>

## Metasound::Editor::FMetasoundDetailCustomization::GetRootClassPropertyPath

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 128 · function

```
FName Metasound::Editor::FMetasoundDetailCustomization::GetRootClassPropertyPath() const
```

AST · строки 128–131

```
130 Возвращает BuildChildPath(DocumentPropertyName, GET_MEMBER_NAME_CHECKED(FMetasoundFrontendDocument, RootGraph))
```

<a id="sym-676715"></a>

## Metasound::Editor::FMetasoundDetailCustomization::GetMetadataPropertyPath

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 133 · function

```
FName Metasound::Editor::FMetasoundDetailCustomization::GetMetadataPropertyPath() const
```

AST · строки 133–137

```
135 Объявляет — const FName RootClass = FName(GetRootClassPropertyPath());
136 Возвращает BuildChildPath(RootClass, GET_MEMBER_NAME_CHECKED(FMetasoundFrontendClass, Metadata))
```

<a id="sym-676716"></a>

## Metasound::Editor::IsExperimentalPluginEnabled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 139 · function

```
bool Metasound::Editor::IsExperimentalPluginEnabled()
```

AST · строки 139–143

```
141 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindEnabledPlugin(TEXT("MetasoundExperimental"));
142 Возвращает Plugin.IsValid()
```

<a id="sym-676717"></a>

## Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 145 · function

```
void Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 145–638

```
147 Объявляет — using namespace Frontend;
149 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
150 Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
154 Если (Objects.Num() != 1 || !Objects.Last().IsValid())
156   Завершает вызов без значения
159 Объявляет — UObject& MetaSound = *Objects.Last().Get();
160 Вызывает InitBuilder(MetaSound)
161 Объявляет — TWeakObjectPtr<UMetaSoundSource> MetaSoundSource = Cast<UMetaSoundSource>(&MetaSound);
164 Объявляет — EMetasoundActiveDetailView DetailsView = EMetasoundActiveDetailView::Metasound;
165 Если (MetaSoundSource.IsValid())
168   Записывает в DetailsView значение EMetasoundActiveDetailView::General
169   Если (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>())
171     Записывает в DetailsView значение EditorSettings->DetailView
175 Выбор ветви — switch (DetailsView)
177   Ветка EMetasoundActiveDetailView::Metasound
179     Объявляет — IDetailCategoryBuilder& GeneralCategoryBuilder = DetailLayout.EditCategory("MetaSound");
180     Объявляет — const FName AccessFlagsPropertyPath = BuildChildPath(GetMetadataPropertyPath(), FMetasoundFrontendClassMetadata::GetAccessFlagsPropertyName());
181     Объявляет — const FName AuthorPropertyPath = BuildChildPath(GetMetadataPropertyPath(), FMetasoundFrontendClassMetadata::GetAuthorPropertyName());
182     Объявляет — const FName CategoryHierarchyPropertyPath = BuildChildPath(GetMetadataPropertyPath(), FMetasoundFrontendClassMetadata::GetCategoryHierarchyPropertyName());
183     Объявляет — const FName ClassNamePropertyPath = BuildChildPath(GetMetadataPropertyPath(), FMetasoundFrontendClassMetadata::GetClassNamePropertyName());
184     Объявляет — const FName DescPropertyPath = BuildChildPath(GetMetadataPropertyPath(), FMetasoundFrontendClassMetadata::GetDescriptionPropertyName());
185     Объявляет — const FName DisplayNamePropertyPath = BuildChildPath(GetMetadataPropertyPath(), FMetasoundFrontendClassMetadata::GetDisplayNamePropertyName());
186     Объявляет — const FName KeywordsPropertyPath = BuildChildPath(GetMetadataPropertyPath(), FMetasoundFrontendClassMetadata::GetKeywordsPropertyName());
187     Объявляет — const FName VersionPropertyPath = BuildChildPath(GetMetadataPropertyPath(), FMetasoundFrontendClassMetadata::GetVersionPropertyName());
189     Объявляет — const FName ClassNameNamePropertyPath = BuildChildPath(ClassNamePropertyPath, GET_MEMBER_NAME_CHECKED(FMetasoundFrontendClassName, Name));
191     Объявляет — const FName MajorVersionPropertyPath = BuildChildPath(VersionPropertyPath, GET_MEMBER_NAME_CHECKED(FMetasoundFrontendVersionNumber, Major));
192     Объявляет — const FName MinorVersionPropertyPath = BuildChildPath(VersionPropertyPath, GET_MEMBER_NAME_CHECKED(FMetasoundFrontendVersionNumber, Minor));
194     Объявляет — TSharedPtr<IPropertyHandle> AccessFlagsHandle = DetailLayout.GetProperty(AccessFlagsPropertyPath);
195     Объявляет — TSharedPtr<IPropertyHandle> AuthorHandle = DetailLayout.GetProperty(AuthorPropertyPath);
196     Объявляет — TSharedPtr<IPropertyHandle> CategoryHierarchyHandle = DetailLayout.GetProperty(CategoryHierarchyPropertyPath);
197     Объявляет — TSharedPtr<IPropertyHandle> ClassNameHandle = DetailLayout.GetProperty(ClassNameNamePropertyPath);
198     Объявляет — TSharedPtr<IPropertyHandle> DisplayNameHandle = DetailLayout.GetProperty(DisplayNamePropertyPath);
199     Объявляет — TSharedPtr<IPropertyHandle> DescHandle = DetailLayout.GetProperty(DescPropertyPath);
200     Объявляет — TSharedPtr<IPropertyHandle> KeywordsHandle = DetailLayout.GetProperty(KeywordsPropertyPath);
201     Объявляет — TSharedPtr<IPropertyHandle> InterfaceVersionsHandle = DetailLayout.GetProperty(GetInterfaceVersionsPropertyPath());
202     Объявляет — TSharedPtr<IPropertyHandle> MajorVersionHandle = DetailLayout.GetProperty(MajorVersionPropertyPath);
203     Объявляет — TSharedPtr<IPropertyHandle> MinorVersionHandle = DetailLayout.GetProperty(MinorVersionPropertyPath);
206     Объявляет — TSharedPtr<IPropertyHandle> TemplateHandle = DetailLayout.GetProperty(GetTemplatePropertyPath());
207     Если (TemplateHandle.IsValid())
209       Объявляет — FSimpleDelegate OnConfigChanged = FSimpleDelegate::CreateSPLambda(AsShared(), [this]() { if (Builder.IsValid()) { FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder(); if (DocBuilder.IsValid()) { DocBuilder.ConfigureDocument(); DocBuilder.GetDocumentDelegates().OnDocumentTemplateChanged.Broadcast({ EDocumentTemplateChangeType::Struct }); } } });
221       Вызывает TemplateHandle->SetOnPropertyValueChanged(OnConfigChanged)
223       Объявляет — const auto OnConfigPropChanged = TDelegate<void(const FPropertyChangedEvent&)>::CreateSPLambda(AsShared(), [this](const FPropertyChangedEvent& InEvent) { if (Builder.IsValid()) { FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder(); if (DocBuilder.IsValid()) { if (FMetaSoundTemplate* Template = DocBuilder.GetDocumentTemplate().GetPtr()) { Template->OnPropertyChanged(InEvent, DocBuilder); DocBuilder.ConfigureDocument(); DocBuilder.GetDocumentDelegates().OnDocumentTemplateChanged.Broadcast({ EDocumentTemplateChangeType::Property }); } } } });
239       Вызывает TemplateHandle->SetOnChildPropertyValueChangedWithData(OnConfigPropChanged)
240       Вызывает GeneralCategoryBuilder.AddProperty(TemplateHandle) .Visibility(TAttribute<EVisibility>::CreateSPLambda(this, [this]() { if (Builder.IsValid() && !FEditor::IgnoreDocTemplateVisibilitySettings()) { FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder(); if (DocBuilder.IsValid()) { if (const FMetaSoundTemplate* Template = DocBuilder.GetConstDocumentTemplate().GetPtr()) { return Template->GetEditorOptions().bTemplatePropertiesVisible ? EVisibility::Visible : EVisibility::Collapsed; } } } return EVisibility::Visible; } ))
265     Объявляет — TSharedPtr<IPropertyHandle> OutputFormat = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaSoundSource, OutputFormat));
266     Если (OutputFormat.IsValid() && OutputFormat->IsValidHandle())
268       Объявляет — const UEnum* OutputFormatEnum = StaticEnum<EMetaSoundOutputAudioFormat>();
269       Вызывает check(OutputFormatEnum)
271       Объявляет — const bool bAllowExperimental = IsExperimentalPluginEnabled();
274       Вызывает OutputFormatOptions.Reset()
275       Вызывает OutputFormatOptions.Reserve(OutputFormatEnum->NumEnums())
277       Цикл — for (int32 Index = 0; Index < OutputFormatEnum->NumEnums(); ++Index)
279         Объявляет — const bool bIsHidden = OutputFormatEnum->HasMetaData(TEXT("Hidden"), Index);
280         Объявляет — const FName Name = OutputFormatEnum->GetNameByIndex(Index);
283         Объявляет — const FString NameStr = Name.ToString();
284         Объявляет — const bool bIsCount = NameStr.EndsWith(TEXT("Count"), ESearchCase::IgnoreCase) || NameStr.EndsWith(TEXT("MAX"), ESearchCase::IgnoreCase);
286         Если (bIsCount)
288           Переходит к следующей итерации — continue;
291         Если (bIsHidden && !bAllowExperimental)
293           Переходит к следующей итерации — continue;
296         Объявляет — const int64 Value = OutputFormatEnum->GetValueByIndex(Index);
297         Вызывает OutputFormatOptions.Add(MakeShared<int64>(Value))
300       Объявляет — auto GetCurrentValue = [OutputFormat]() -> int64 { uint8 Raw = 0; if (OutputFormat->GetValue(Raw) == FPropertyAccess::Success) { return (int64)Raw; } return 0; };
310       Объявляет — TSharedPtr<int64> InitiallySelected;
312       Объявляет — const int64 Current = GetCurrentValue();
313       Перебор — for (const TSharedPtr<int64>& Opt : OutputFormatOptions)
315         Если (Opt.IsValid() && *Opt == Current)
317           Записывает в InitiallySelected значение Opt
318           Выходит из ближайшего цикла или switch — break;
321       Если (!InitiallySelected.IsValid() && OutputFormatOptions.Num() > 0)
323         Записывает в InitiallySelected значение OutputFormatOptions[0]
327       Объявляет — TSharedRef<SWidget> OutputFormatValueWidget = SNew(SComboBox<TSharedPtr<int64>>) .OptionsSource(&OutputFormatOptions) .InitiallySelectedItem(InitiallySelected) .IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FMetaSoundDetailCustomizationBase::IsFormatEditable))) .OnGenerateWidget_Lambda([OutputFormatEnum](TSharedPtr<int64> InItem) { if (!InItem.IsValid()) { return SNew(STextBlock).Text(FText::GetEmpty()); } const int32 EnumIndex = OutputFormatEnum->GetIndexByValue(*InItem); const FText Display = (EnumIndex != INDEX_NONE) ? OutputFormatEnum->GetDisplayNameTextByIndex(EnumIndex) : FText::FromString(TEXT("<Invalid>")); return SNew(STextBlock).Text(Display); }) .OnSelectionChanged_Lambda([OutputFormat](TSharedPtr<int64> NewValue, ESelectInfo::Type) { if (NewValue.IsValid()) { OutputFormat->SetValue((uint8)*NewValue); } }) [ SNew(STextBlock) .Text_Lambda([OutputFormatEnum, OutputFormat]() { uint8 Raw = 0; if (OutputFormat->GetValue(Raw) != FPropertyAccess::Success) { return FText::GetEmpty(); } const int32 EnumIndex = OutputFormatEnum->GetIndexByValue((int64)Raw); return (EnumIndex != INDEX_NONE) ? OutputFormatEnum->GetDisplayNameTextByIndex(EnumIndex) : FText::FromString(TEXT("<Invalid>")); }) ];
370       Если (MetaSoundSource.IsValid())
372         Вызывает OutputFormat->SetOnPropertyValuePreChange(FSimpleDelegate::CreateLambda([Source = MetaSoundSource]() { if (Source.IsValid()) { TSharedPtr<FEditor> ParentEditor = FGraphBuilder::GetEditorForMetasound(*Source.Get()); if (ParentEditor.IsValid()) { ParentEditor->Stop(); }; } }))
384         Вызывает OutputFormat->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([Source = MetaSoundSource]() { if (Source.IsValid()) { TSharedPtr<FEditor> ParentEditor = FGraphBuilder::GetEditorForMetasound(*Source.Get()); if (ParentEditor.IsValid()) { ParentEditor->CreateAnalyzers(*Source.Get()); }; } }))
397       Вызывает OutputFormatValueWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FMetaSoundDetailCustomizationBase::IsEditable)))
398       Объявляет — static const FText OutputFormatName = LOCTEXT("MetasoundOutputFormatPropertyName", "Output Format");
399       Вызывает GeneralCategoryBuilder.AddCustomRow(OutputFormatName) .NameContent() [ OutputFormat->CreatePropertyNameWidget() ] .ValueContent() [ OutputFormatValueWidget ] .RowTag("OutputFormat")
410       Вызывает OutputFormat->MarkHiddenByCustomization()
413     Объявляет — TSharedPtr<IPropertyHandle> OutputFormatChooser = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaSoundSource, ChannelAgnosticFormatChooser));
414     Если (OutputFormatChooser.IsValid() && OutputFormatChooser->IsValidHandle() && IsExperimentalPluginEnabled())
416       Если (MetaSoundSource.IsValid())
418         Вызывает OutputFormatChooser->SetOnPropertyValuePreChange(FSimpleDelegate::CreateLambda([Source = MetaSoundSource]() { if (Source.IsValid()) { TSharedPtr<FEditor> ParentEditor = FGraphBuilder::GetEditorForMetasound(*Source.Get()); if (ParentEditor.IsValid()) { ParentEditor->Stop(); }; } }))
430         Вызывает OutputFormatChooser->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([Source = MetaSoundSource]() { if (Source.IsValid()) { TSharedPtr<FEditor> ParentEditor = FGraphBuilder::GetEditorForMetasound(*Source.Get()); if (ParentEditor.IsValid()) { ParentEditor->CreateAnalyzers(*Source.Get()); }; } }))
443       Объявляет — TSharedRef<SWidget> OutputFormatValueWidget = OutputFormatChooser->CreatePropertyValueWidget();
444       Вызывает OutputFormatValueWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FMetaSoundDetailCustomizationBase::IsFormatEditable)))
446       Объявляет — static const FText OutputFormatName = LOCTEXT("MetasoundOutputFormatChooserPropertyName", "Output Format Chooser");
447       Вызывает GeneralCategoryBuilder.AddCustomRow(OutputFormatName) .NameContent() [ OutputFormatChooser->CreatePropertyNameWidget() ] .ValueContent() [ OutputFormatValueWidget ] .RowTag("OutputFormatChooser")
458       Вызывает OutputFormatChooser->MarkHiddenByCustomization()
462     Объявляет — TSharedPtr<IPropertyHandle> CustomFormatName = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaSoundSource, ChannelAgnosticCustomFormat));
463     Если (CustomFormatName.IsValid() && CustomFormatName->IsValidHandle() && IsExperimentalPluginEnabled())
467       Если (MetaSoundSource.IsValid())
469         Вызывает CustomFormatName->SetOnPropertyValuePreChange(FSimpleDelegate::CreateLambda([Source = MetaSoundSource]() { if (Source.IsValid()) { TSharedPtr<FEditor> ParentEditor = FGraphBuilder::GetEditorForMetasound(*Source.Get()); if (ParentEditor.IsValid()) { ParentEditor->Stop(); }; } }))
481         Вызывает CustomFormatName->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([Source = MetaSoundSource]() { if (Source.IsValid()) { TSharedPtr<FEditor> ParentEditor = FGraphBuilder::GetEditorForMetasound(*Source.Get()); if (ParentEditor.IsValid()) { ParentEditor->CreateAnalyzers(*Source.Get()); }; } }))
494       Объявляет — TSharedRef<SWidget> CustomFormatWidget = CustomFormatName->CreatePropertyValueWidget();
495       Вызывает CustomFormatWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FMetaSoundDetailCustomizationBase::IsEditable)))
497       Объявляет — static const FText CustomFormatLabel = LOCTEXT("MetasoundCustomFormatPropertyName", "Custom Format Name");
498       Вызывает GeneralCategoryBuilder.AddCustomRow(CustomFormatLabel) .NameContent() [ CustomFormatName->CreatePropertyNameWidget() ] .ValueContent() [ CustomFormatWidget ] .Visibility(TAttribute<EVisibility>::CreateLambda([MetaSoundSource]() { if (MetaSoundSource.IsValid() && MetaSoundSource->OutputFormat == EMetaSoundOutputAudioFormat::ChannelAgnostic && MetaSoundSource->ChannelAgnosticFormatChooser == EMetasoundChannelAgnosticSourceFormatChooser::Custom) { return EVisibility::Visible; } return EVisibility::Collapsed; })) .RowTag("CustomFormatName")
519       Вызывает CustomFormatName->MarkHiddenByCustomization()
524     Объявляет — FSimpleDelegate RegisterOnChange = FSimpleDelegate::CreateLambda([this]() { if (Builder.IsValid()) { FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder(); if (DocBuilder.IsValid()) { DocBuilder.GetConstDocumentChecked().RootGraph.Style.UpdateChangeID(); const FDocumentModifyDelegates& DocumentDelegates = DocBuilder.GetDocumentDelegates(); DocumentDelegates.OnDocumentMetadataChanged.Broadcast(); } { FMetaSoundAssetRegistrationOptions RegOptions = FGraphBuilder::GetDefaultRegistrationOptions(); RegOptions.bForceViewSynchronization = true; FGraphBuilder::RegisterGraphWithFrontend(DocBuilder.CastDocumentObjectChecked<UObject>(), MoveTemp(RegOptions)); } } });
544     Вызывает AccessFlagsHandle->SetOnPropertyValueChanged(RegisterOnChange)
545     Вызывает AuthorHandle->SetOnPropertyValueChanged(RegisterOnChange)
546     Вызывает DescHandle->SetOnPropertyValueChanged(RegisterOnChange)
547     Вызывает DisplayNameHandle->SetOnPropertyValueChanged(RegisterOnChange)
548     Вызывает KeywordsHandle->SetOnPropertyValueChanged(RegisterOnChange)
549     Вызывает KeywordsHandle->SetOnChildPropertyValueChanged(RegisterOnChange)
550     Вызывает CategoryHierarchyHandle->SetOnPropertyValueChanged(RegisterOnChange)
551     Вызывает CategoryHierarchyHandle->SetOnChildPropertyValueChanged(RegisterOnChange)
554     Вызывает GeneralCategoryBuilder.AddProperty(DisplayNameHandle)
555     Вызывает GeneralCategoryBuilder.AddProperty(DescHandle)
556     Вызывает GeneralCategoryBuilder.AddProperty(AuthorHandle)
557     Вызывает GeneralCategoryBuilder.AddProperty(AccessFlagsHandle)
558     Вызывает GeneralCategoryBuilder.AddProperty(MajorVersionHandle)
559     Вызывает GeneralCategoryBuilder.AddProperty(MinorVersionHandle)
561     Объявляет — static const FText ClassGuidName = LOCTEXT("MetasoundClassGuidPropertyName", "Class Guid");
562     Операция — GeneralCategoryBuilder.AddCustomRow(ClassGuidName).NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(ClassGuidName) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] .ValueContent() [ ClassNameHandle->CreatePropertyValueWidget() ]
577     Вызывает GeneralCategoryBuilder.AddProperty(CategoryHierarchyHandle)
578     Вызывает GeneralCategoryBuilder.AddProperty(KeywordsHandle)
580     Вызывает DetailLayout.HideCategory("Sound")
581     Вызывает DetailLayout.HideCategory("Voice Management")
582     Вызывает DetailLayout.HideCategory("Routing")
583     Вызывает DetailLayout.HideCategory("Modulation")
584     Вызывает DetailLayout.HideCategory("Memory")
585     Вызывает DetailLayout.HideCategory("Developer")
586     Вызывает DetailLayout.HideCategory("Advanced")
588     Выходит из ближайшего цикла или switch — break;
590   Ветка EMetasoundActiveDetailView::General
591   Ветка default
592     Вызывает DetailLayout.HideCategory("MetaSound")
594     Объявляет — TArray<TSharedRef<IPropertyHandle>>DeveloperProperties;
595     Объявляет — TArray<TSharedRef<IPropertyHandle>>SoundProperties;
597     Вызывает DetailLayout.EditCategory("Sound") .GetDefaultProperties(SoundProperties)
599     Вызывает DetailLayout.EditCategory("Developer") .GetDefaultProperties(DeveloperProperties)
602     Объявляет — auto HideProperties = [](const TSet<FName>& PropsToHide, const TArray<TSharedRef<IPropertyHandle>>& Properties) { for (TSharedRef<IPropertyHandle> Property : Properties) { if (PropsToHide.Contains(Property->GetProperty()->GetFName())) { Property->MarkHiddenByCustomization(); } } };
613     Объявляет — static const TSet<FName> SoundPropsToHide = { GET_MEMBER_NAME_CHECKED(USoundWave, bLooping), GET_MEMBER_NAME_CHECKED(USoundWave, SoundGroup) };
618     Вызывает HideProperties(SoundPropsToHide, SoundProperties)
620     Объявляет — static const TSet<FName> DeveloperPropsToHide = { GET_MEMBER_NAME_CHECKED(USoundBase, Duration), GET_MEMBER_NAME_CHECKED(USoundBase, MaxDistance), GET_MEMBER_NAME_CHECKED(USoundBase, TotalSamples) };
626     Вызывает HideProperties(DeveloperPropsToHide, DeveloperProperties)
628     Выходит из ближайшего цикла или switch — break;
632 Вызывает DetailLayout.HideCategory("CustomView")
634 Вызывает DetailLayout.HideCategory("Curves")
635 Вызывает DetailLayout.HideCategory("File Path")
636 Вызывает DetailLayout.HideCategory("Info")
637 Вызывает DetailLayout.HideCategory("Waveform Processing")
```

<a id="sym-676718"></a>

## Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 210 · function

```
Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650102()
```

Лямбда AST · строки 210–220

```
209 Захват лямбды — [this]
211 Если (Builder.IsValid())
213   Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder();
214   Если (DocBuilder.IsValid())
216     Вызывает DocBuilder.ConfigureDocument()
217     Вызывает DocBuilder.GetDocumentDelegates().OnDocumentTemplateChanged.Broadcast({ EDocumentTemplateChangeType::Struct })
```

<a id="sym-676719"></a>

## Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 224 · function

```
Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650202(const FPropertyChangedEvent& InEvent)
```

Лямбда AST · строки 224–238

```
223 Захват лямбды — [this]
225 Если (Builder.IsValid())
227   Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder();
228   Если (DocBuilder.IsValid())
230     Если (FMetaSoundTemplate* Template = DocBuilder.GetDocumentTemplate().GetPtr())
232       Вызывает Template->OnPropertyChanged(InEvent, DocBuilder)
233       Вызывает DocBuilder.ConfigureDocument()
234       Вызывает DocBuilder.GetDocumentDelegates().OnDocumentTemplateChanged.Broadcast({ EDocumentTemplateChangeType::Property })
```

<a id="sym-676720"></a>

## Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 242 · function

```
Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650302()
```

Лямбда AST · строки 242–258

```
241 Захват лямбды — [this]
243 Если (Builder.IsValid() && !FEditor::IgnoreDocTemplateVisibilitySettings())
245   Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder();
246   Если (DocBuilder.IsValid())
248     Если (const FMetaSoundTemplate* Template = DocBuilder.GetConstDocumentTemplate().GetPtr())
250       Возвращает Template->GetEditorOptions().bTemplatePropertiesVisible ? EVisibility::Visible : EVisibility::Collapsed
257 Возвращает EVisibility::Visible
```

<a id="sym-676721"></a>

## Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 301 · function

```
int64 Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650402()
```

Лямбда AST · строки 301–308

```
300 Захват лямбды — [OutputFormat]
302 Объявляет — uint8 Raw = 0;
303 Если (OutputFormat->GetValue(Raw) == FPropertyAccess::Success)
305   Возвращает (int64)Raw
307 Возвращает 0
```

<a id="sym-676722"></a>

## Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 334 · function

```
Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650502(TSharedPtr<int64> InItem)
```

Лямбда AST · строки 334–346

```
333 Захват лямбды — [OutputFormatEnum]
335 Если (!InItem.IsValid())
337   Возвращает SNew(STextBlock).Text(FText::GetEmpty())
340 Объявляет — const int32 EnumIndex = OutputFormatEnum->GetIndexByValue(*InItem);
341 Объявляет — const FText Display = (EnumIndex != INDEX_NONE) ? OutputFormatEnum->GetDisplayNameTextByIndex(EnumIndex) : FText::FromString(TEXT("<Invalid>"));
345 Возвращает SNew(STextBlock).Text(Display)
```

<a id="sym-676723"></a>

## Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 348 · function

```
Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650602(TSharedPtr<int64> NewValue, ESelectInfo::Type)
```

Лямбда AST · строки 348–353

```
347 Захват лямбды — [OutputFormat]
349 Если (NewValue.IsValid())
351   Вызывает OutputFormat->SetValue((uint8)*NewValue)
```

<a id="sym-676724"></a>

## Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 357 · function

```
Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650702()
```

Лямбда AST · строки 357–368

```
356 Захват лямбды — [OutputFormatEnum, OutputFormat]
358 Объявляет — uint8 Raw = 0;
359 Если (OutputFormat->GetValue(Raw) != FPropertyAccess::Success)
361   Возвращает FText::GetEmpty()
364 Объявляет — const int32 EnumIndex = OutputFormatEnum->GetIndexByValue((int64)Raw);
365 Возвращает (EnumIndex != INDEX_NONE) ? OutputFormatEnum->GetDisplayNameTextByIndex(EnumIndex) : FText::FromString(TEXT("<Invalid>"))
```

<a id="sym-676725"></a>

## Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 373 · function

```
Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650802()
```

Лямбда AST · строки 373–382

```
372 Захват лямбды — [Source = MetaSoundSource]
374 Если (Source.IsValid())
376   Объявляет — TSharedPtr<FEditor> ParentEditor = FGraphBuilder::GetEditorForMetasound(*Source.Get());
377   Если (ParentEditor.IsValid())
379     Вызывает ParentEditor->Stop()
380   Операция — ;
```

<a id="sym-676726"></a>

## Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 385 · function

```
Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650902()
```

Лямбда AST · строки 385–394

```
384 Захват лямбды — [Source = MetaSoundSource]
386 Если (Source.IsValid())
388   Объявляет — TSharedPtr<FEditor> ParentEditor = FGraphBuilder::GetEditorForMetasound(*Source.Get());
389   Если (ParentEditor.IsValid())
391     Вызывает ParentEditor->CreateAnalyzers(*Source.Get())
392   Операция — ;
```

<a id="sym-676727"></a>

## Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 419 · function

```
Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650a02()
```

Лямбда AST · строки 419–428

```
418 Захват лямбды — [Source = MetaSoundSource]
420 Если (Source.IsValid())
422   Объявляет — TSharedPtr<FEditor> ParentEditor = FGraphBuilder::GetEditorForMetasound(*Source.Get());
423   Если (ParentEditor.IsValid())
425     Вызывает ParentEditor->Stop()
426   Операция — ;
```

<a id="sym-676728"></a>

## Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 431 · function

```
Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650b02()
```

Лямбда AST · строки 431–440

```
430 Захват лямбды — [Source = MetaSoundSource]
432 Если (Source.IsValid())
434   Объявляет — TSharedPtr<FEditor> ParentEditor = FGraphBuilder::GetEditorForMetasound(*Source.Get());
435   Если (ParentEditor.IsValid())
437     Вызывает ParentEditor->CreateAnalyzers(*Source.Get())
438   Операция — ;
```

<a id="sym-676729"></a>

## Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 470 · function

```
Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650c02()
```

Лямбда AST · строки 470–479

```
469 Захват лямбды — [Source = MetaSoundSource]
471 Если (Source.IsValid())
473   Объявляет — TSharedPtr<FEditor> ParentEditor = FGraphBuilder::GetEditorForMetasound(*Source.Get());
474   Если (ParentEditor.IsValid())
476     Вызывает ParentEditor->Stop()
477   Операция — ;
```

<a id="sym-676730"></a>

## Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 482 · function

```
Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650d02()
```

Лямбда AST · строки 482–491

```
481 Захват лямбды — [Source = MetaSoundSource]
483 Если (Source.IsValid())
485   Объявляет — TSharedPtr<FEditor> ParentEditor = FGraphBuilder::GetEditorForMetasound(*Source.Get());
486   Если (ParentEditor.IsValid())
488     Вызывает ParentEditor->CreateAnalyzers(*Source.Get())
489   Операция — ;
```

<a id="sym-676731"></a>

## Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650e02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 508 · function

```
Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650e02()
```

Лямбда AST · строки 508–516

```
507 Захват лямбды — [MetaSoundSource]
509 Если (MetaSoundSource.IsValid() && MetaSoundSource->OutputFormat == EMetaSoundOutputAudioFormat::ChannelAgnostic && MetaSoundSource->ChannelAgnosticFormatChooser == EMetasoundChannelAgnosticSourceFormatChooser::Custom)
513   Возвращает EVisibility::Visible
515 Возвращает EVisibility::Collapsed
```

<a id="sym-676732"></a>

## Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650f02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 525 · function

```
Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5650f02()
```

Лямбда AST · строки 525–542

```
524 Захват лямбды — [this]
526 Если (Builder.IsValid())
528   Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder();
529   Если (DocBuilder.IsValid())
531     Вызывает DocBuilder.GetConstDocumentChecked().RootGraph.Style.UpdateChangeID()
532     Объявляет — const FDocumentModifyDelegates& DocumentDelegates = DocBuilder.GetDocumentDelegates();
533     Вызывает DocumentDelegates.OnDocumentMetadataChanged.Broadcast()
537   Объявляет — FMetaSoundAssetRegistrationOptions RegOptions = FGraphBuilder::GetDefaultRegistrationOptions();
538   Записывает в RegOptions.bForceViewSynchronization значение true
539   Вызывает FGraphBuilder::RegisterGraphWithFrontend(DocBuilder.CastDocumentObjectChecked<UObject>(), MoveTemp(RegOptions))
```

<a id="sym-676733"></a>

## Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5651002

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 603 · function

```
Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails::__anon9dd2d5651002(const TSet<FName>& PropsToHide, const TArray<TSharedRef<IPropertyHandle>>& Properties)
```

Лямбда AST · строки 603–611

```
602 Захват лямбды — []
604 Перебор — for (TSharedRef<IPropertyHandle> Property : Properties)
606   Если (PropsToHide.Contains(Property->GetProperty()->GetFName()))
608     Вызывает Property->MarkHiddenByCustomization()
```

<a id="sym-676734"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::FMetasoundPagesDetailCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 640 · function

```
Metasound::Editor::FMetasoundPagesDetailCustomization::FMetasoundPagesDetailCustomization()
```

AST · строки 640–642

```
641 Пустое тело функции.
```

<a id="sym-676735"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::IsEditable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 644 · function

```
bool Metasound::Editor::FMetasoundPagesDetailCustomization::IsEditable() const
```

AST · строки 644–661

```
646 Объявляет — using namespace Metasound::Frontend;
648 Если (Builder.IsValid())
650   Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder();
651   Если (DocBuilder.IsValid())
653     Если (const FMetaSoundTemplate* Template = DocBuilder.GetDocumentTemplate().GetPtr())
655       Возвращает Template->GetEditorOptions().bPageGraphEditingEnabled
660 Возвращает FMetaSoundDetailCustomizationBase::IsEditable()
```

<a id="sym-676736"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::CustomizeDetails

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 663 · function

```
void Metasound::Editor::FMetasoundPagesDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 663–788

```
665 Объявляет — using namespace Engine;
666 Объявляет — using namespace Frontend;
668 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
669 Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
673 Если (Objects.Num() != 1 || !Objects.Last().IsValid())
675   Завершает вызов без значения
678 Если (UMetaSoundSettings* Settings = GetMutableDefault<UMetaSoundSettings>())
680   Вызывает Settings->GetOnPageSettingsUpdatedDelegate().AddSPLambda(this, [this]() { UpdateItemNames(); if (ComboBox.IsValid()) { ComboBox->RefreshOptions(); } })
690 Операция — SAssignNew(ComboBox, SSearchableComboBox) .OptionsSource(&AddableItems) .OnGenerateWidget_Lambda([](TSharedPtr<FString> InItem) { return SNew(STextBlock).Text(FText::FromString(*InItem)); }) .OnSelectionChanged_Lambda([this](TSharedPtr<FString> NameToAdd, ESelectInfo::Type InSelectInfo) { using namespace Engine; using namespace Frontend; if (InSelectInfo != ESelectInfo::OnNavigation && IsBuilderValid()) { UObject& MetaSound = GetMetaSoundChecked(); const FScopedTransaction Transaction(FText::Format(LOCTEXT("AddPageTransactionFormat", "Add MetaSound Page Graph '{0}'"), FText::FromString(*NameToAdd))); MetaSound.Modify(); // Underlying DocBuilder's pageID is a property that is tracked by transaction stack, so signal as modifying behavior Builder->Modify(); constexpr bool bDuplicateLastGraph = true; constexpr bool bSetAsBuildGraph = true; EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed; Builder->AddGraphPage(FName(*NameToAdd.Get()), bDuplicateLastGraph, bSetAsBuildGraph, Result); if (UAssetEditorSubsystem* AssetSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()) { IAssetEditorInstance* AssetEditor = AssetSubsystem->FindEditorForAsset(&MetaSound, /*bFocusIfOpen=*/false); if (FEditor* MetaSoundEditor = static_cast<FEditor*>(AssetEditor)) { MetaSoundEditor->RefreshDetails(); } } } }) .Content() [ SNew(STextBlock) .Text(LOCTEXT("AddPageGraphAction", "Add Page Graph...")) .IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FMetasoundPagesDetailCustomization::IsEditable))) ]
734 Объявляет — TSharedRef<SWidget> Utilities = SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ ComboBox->AsShared() ] + SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ PropertyCustomizationHelpers::MakeDeleteButton(FSimpleDelegate::CreateLambda([this]() { using namespace Frontend; UObject& MetaSound = GetMetaSoundChecked(); const FScopedTransaction Transaction(LOCTEXT("ResetGraphPagesTransaction", "Reset MetaSound Graph Pages")); MetaSound.Modify(); constexpr bool bClearDefaultGraph = false; // Underlying DocBuilder's pageID is a property that is tracked by transaction stack, so signal as modifying behavior
					Builder->Modify();
					Builder->ResetGraphPages(bClearDefaultGraph);

					UpdateItemNames();
					ComboBox->RefreshOptions();
					FGraphBuilder::RegisterGraphWithFrontend(MetaSound);
				}), LOCTEXT("ResetGraphPagesTooltip", "Removes all page graphs from the given MetaSound defined in the MetaSound project settings (does not remove the required 'Default' graph).")) ];
769 Вызывает Utilities->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FMetaSoundDetailCustomizationBase::IsEditable)))
772 Объявляет — const FText HeaderName = LOCTEXT("PageGraphsDisplayName", "Graphs");
773 Объявляет — IDetailCategoryBuilder& Category = DetailLayout.EditCategory("Graphs", HeaderName);
774 Операция — Category.AddCustomRow(HeaderName)[Utilities]
775 Операция — Category.AddCustomRow(LOCTEXT("ImplementedPagesLabel", "Graphs")) [ SAssignNew(EntryWidgets, SVerticalBox) ]
779 Если (UMetasoundEditorViewBase* View = CastChecked<UMetasoundEditorViewBase>(Objects.Last()))
781   Если (UObject* MetaSound = View->GetMetasound())
783     Вызывает InitBuilder(*MetaSound)
784     Записывает в PageListener значение MakeShared<FPageListener>(StaticCastSharedRef<FMetasoundPagesDetailCustomization>(AsShared()))
785     Вызывает Builder->AddTransactionListener(PageListener->AsShared())
```

<a id="sym-676737"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::CustomizeDetails::__anon9dd2d5651102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 681 · function

```
Metasound::Editor::FMetasoundPagesDetailCustomization::CustomizeDetails::__anon9dd2d5651102()
```

Лямбда AST · строки 681–687

```
680 Захват лямбды — [this]
682 Вызывает UpdateItemNames()
683 Если (ComboBox.IsValid())
685   Вызывает ComboBox->RefreshOptions()
```

<a id="sym-676738"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::CustomizeDetails::__anon9dd2d5651202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 693 · function

```
Metasound::Editor::FMetasoundPagesDetailCustomization::CustomizeDetails::__anon9dd2d5651202(TSharedPtr<FString> InItem)
```

Лямбда AST · строки 693–695

```
692 Захват лямбды — []
694 Возвращает SNew(STextBlock).Text(FText::FromString(*InItem))
```

<a id="sym-676739"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::CustomizeDetails::__anon9dd2d5651302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 697 · function

```
Metasound::Editor::FMetasoundPagesDetailCustomization::CustomizeDetails::__anon9dd2d5651302(TSharedPtr<FString> NameToAdd, ESelectInfo::Type InSelectInfo)
```

Лямбда AST · строки 697–726

```
696 Захват лямбды — [this]
698 Объявляет — using namespace Engine;
699 Объявляет — using namespace Frontend;
701 Если (InSelectInfo != ESelectInfo::OnNavigation && IsBuilderValid())
703   Объявляет — UObject& MetaSound = GetMetaSoundChecked();
705   Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("AddPageTransactionFormat", "Add MetaSound Page Graph '{0}'"), FText::FromString(*NameToAdd)));
706   Вызывает MetaSound.Modify()
709   Вызывает Builder->Modify()
711   Объявляет — constexpr bool bDuplicateLastGraph = true;
712   Объявляет — constexpr bool bSetAsBuildGraph = true;
714   Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
715   Вызывает Builder->AddGraphPage(FName(*NameToAdd.Get()), bDuplicateLastGraph, bSetAsBuildGraph, Result)
717   Если (UAssetEditorSubsystem* AssetSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
719     Объявляет — IAssetEditorInstance* AssetEditor = AssetSubsystem->FindEditorForAsset(&MetaSound, /*bFocusIfOpen=*/false);
720     Если (FEditor* MetaSoundEditor = static_cast<FEditor*>(AssetEditor))
722       Вызывает MetaSoundEditor->RefreshDetails()
```

<a id="sym-676740"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::CustomizeDetails::__anon9dd2d5651402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 750 · function

```
Metasound::Editor::FMetasoundPagesDetailCustomization::CustomizeDetails::__anon9dd2d5651402()
```

Лямбда AST · строки 750–766

```
749 Захват лямбды — [this]
751 Объявляет — using namespace Frontend;
752 Объявляет — UObject& MetaSound = GetMetaSoundChecked();
754 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ResetGraphPagesTransaction", "Reset MetaSound Graph Pages"));
755 Вызывает MetaSound.Modify()
757 Объявляет — constexpr bool bClearDefaultGraph = false;
760 Вызывает Builder->Modify()
761 Вызывает Builder->ResetGraphPages(bClearDefaultGraph)
763 Вызывает UpdateItemNames()
764 Вызывает ComboBox->RefreshOptions()
765 Вызывает FGraphBuilder::RegisterGraphWithFrontend(MetaSound)
```

<a id="sym-676741"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::GetConstDocumentChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 790 · function

```
const FMetasoundFrontendDocument & Metasound::Editor::FMetasoundPagesDetailCustomization::GetConstDocumentChecked() const
```

Границы Ctags · строки 790–794

```
792 Вызывает check(IsBuilderValid())
793 Возвращает Builder->GetBuilder().GetConstDocumentChecked()
```

<a id="sym-676742"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::GetMetaSoundChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 796 · function

```
UObject & Metasound::Editor::FMetasoundPagesDetailCustomization::GetMetaSoundChecked() const
```

Границы Ctags · строки 796–800

```
798 Вызывает check(IsBuilderValid())
799 Возвращает Builder->GetBuilder().CastDocumentObjectChecked<UObject>()
```

<a id="sym-676743"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::IsBuilderValid

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 802 · function

```
bool Metasound::Editor::FMetasoundPagesDetailCustomization::IsBuilderValid() const
```

AST · строки 802–805

```
804 Возвращает Builder.IsValid() && Builder->GetBuilder().IsValid()
```

<a id="sym-676744"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::RebuildImplemented

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 807 · function

```
void Metasound::Editor::FMetasoundPagesDetailCustomization::RebuildImplemented()
```

AST · строки 807–961

```
809 Вызывает EntryWidgets->ClearChildren()
811 Если (!IsBuilderValid())
813   Завершает вызов без значения
816 Объявляет — TSet<FGuid> ImplementedGuids;
817 Вызывает GetConstDocumentChecked().RootGraph.IterateGraphPages([&ImplementedGuids](const FMetasoundFrontendGraph& Graph) { ImplementedGuids.Add(Graph.PageID); })
822 Объявляет — auto CreateEntryWidget = [this](bool bIsDefault, const FGuid& InEntryPageID, FName InName) -> TSharedRef<SWidget> { using namespace Frontend; TSharedRef<SHorizontalBox> EntryWidget = SNew(SHorizontalBox); // Page Focus { TSharedRef<SWidget> SelectButtonWidget = PropertyCustomizationHelpers::MakeUseSelectedButton( FSimpleDelegate::CreateLambda([this, PageID = InEntryPageID, InName]() { constexpr bool bOpenEditor = false; // Already focused by user action UMetaSoundEditorSubsystem::GetConstChecked().SetFocusedPage(*Builder.Get(), PageID, bOpenEditor); IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(&GetMetaSoundChecked(), /*bFocusIfOpen=*/false); FEditor* MetaSoundEditor = static_cast<FEditor*>(AssetEditor); if (MetaSoundEditor) { MetaSoundEditor->RefreshDetails(); } BuildPageName = InName; }), TAttribute<FText>::Create([this, InName]() { return BuildPageName == InName ? LOCTEXT("FocusedPageTooltip", "Currently focused page.") : LOCTEXT("SetFocusedPageTooltip", "Sets the actively focused graph page of the MetaSound."); }), TAttribute<bool>::Create([this, InName]() { return BuildPageName != InName; })); EntryWidget->AddSlot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth()[ SelectButtonWidget ]; } // Page Name { EntryWidget->AddSlot() .Padding(2.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(FText::FromName(InName)) ]; } // Page Remove if (!bIsDefault) { TSharedRef<SWidget> RemoveButtonWidget = PropertyCustomizationHelpers::MakeDeleteButton( FSimpleDelegate::CreateLambda([this, InName, InEntryPageID]() { using namespace Frontend; const FScopedTransaction Transaction(FText::Format(LOCTEXT("RemovePageTransactionFormat", "Remove MetaSound Page '{0}'"), FText::FromName(InName))); UObject& MetaSound = GetMetaSoundChecked(); MetaSound.Modify(); // Removal may modify the builder's build page ID if it is the currently set value Builder->Modify(); const bool bGraphRemoved = Builder->GetBuilder().RemoveGraphPage(InEntryPageID); if (bGraphRemoved) { UpdateItemNames(); ComboBox->RefreshOptions(); RebuildImplemented(); } }), LOCTEXT("RemovePageGraphTooltip", "Removes the associated page graph from the MetaSound.")); EntryWidget->AddSlot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth()[ RemoveButtonWidget ]; } // Page Playing Icon { TAttribute<FText> ToolTip = LOCTEXT("MetaSound_ExecutingPageGraphTooltip", "Currently executing graph."); TAttribute<EVisibility> Visibility = TAttribute<EVisibility>::CreateSPLambda(AsShared(), [this, PageID = InEntryPageID]() { if (Builder.IsValid()) { const bool bIsPreviewing = IsPreviewingPageGraph(Builder->GetConstBuilder(), PageID); return bIsPreviewing ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }); TSharedRef<SWidget> ExecImageWidget = SNew(SImage) .Image(Style::CreateSlateIcon("MetasoundEditor.Page.Executing").GetIcon()) .ColorAndOpacity(Style::GetPageExecutingColor()) .Visibility(MoveTemp(Visibility)); EntryWidget->AddSlot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth()[ ExecImageWidget ]; } EntryWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FMetasoundPagesDetailCustomization::IsEditable))); return EntryWidget; };
932 Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
933 Вызывает check(Settings)
934 Вызывает Settings->IteratePageSettings([&](const FMetaSoundPageSettings& PageSettings) { if (ImplementedGuids.Remove(PageSettings.UniqueId) > 0) { const bool bIsDefault = PageSettings.UniqueId == Frontend::DefaultPageID; EntryWidgets->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoHeight() [ CreateEntryWidget(bIsDefault, PageSettings.UniqueId, PageSettings.Name) ]; } })
949 Перебор — for (const FGuid& MissingPageID : ImplementedGuids)
951   Объявляет — constexpr bool bIsDefault = false;
952   Объявляет — const FName MissingName = Editor::GetMissingPageName(MissingPageID);
953   Операция — EntryWidgets->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoHeight() [ CreateEntryWidget(bIsDefault, MissingPageID, MissingName) ]
```

<a id="sym-676745"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::RebuildImplemented::__anon9dd2d5651502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 818 · function

```
Metasound::Editor::FMetasoundPagesDetailCustomization::RebuildImplemented::__anon9dd2d5651502(const FMetasoundFrontendGraph& Graph)
```

Лямбда AST · строки 818–820

```
817 Захват лямбды — [&ImplementedGuids]
819 Вызывает ImplementedGuids.Add(Graph.PageID)
```

<a id="sym-676746"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::RebuildImplemented::__anon9dd2d5651602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 823 · function

```
TSharedRef<SWidget> Metasound::Editor::FMetasoundPagesDetailCustomization::RebuildImplemented::__anon9dd2d5651602(bool bIsDefault, const FGuid& InEntryPageID, FName InName)
```

Лямбда AST · строки 823–930

```
822 Захват лямбды — [this]
824 Объявляет — using namespace Frontend;
826 Объявляет — TSharedRef<SHorizontalBox> EntryWidget = SNew(SHorizontalBox);
830 Объявляет — TSharedRef<SWidget> SelectButtonWidget = PropertyCustomizationHelpers::MakeUseSelectedButton( FSimpleDelegate::CreateLambda([this, PageID = InEntryPageID, InName]() { constexpr bool bOpenEditor = false; // Already focused by user action UMetaSoundEditorSubsystem::GetConstChecked().SetFocusedPage(*Builder.Get(), PageID, bOpenEditor); IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(&GetMetaSoundChecked(), /*bFocusIfOpen=*/false); FEditor* MetaSoundEditor = static_cast<FEditor*>(AssetEditor); if (MetaSoundEditor) { MetaSoundEditor->RefreshDetails(); } BuildPageName = InName; }), TAttribute<FText>::Create([this, InName]() { return BuildPageName == InName ? LOCTEXT("FocusedPageTooltip", "Currently focused page.") : LOCTEXT("SetFocusedPageTooltip", "Sets the actively focused graph page of the MetaSound."); }), TAttribute<bool>::Create([this, InName]() { return BuildPageName != InName; }));
854 Операция — EntryWidget->AddSlot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth()[ SelectButtonWidget ]
863 Операция — EntryWidget->AddSlot() .Padding(2.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(FText::FromName(InName)) ]
875 Если (!bIsDefault)
877   Объявляет — TSharedRef<SWidget> RemoveButtonWidget = PropertyCustomizationHelpers::MakeDeleteButton( FSimpleDelegate::CreateLambda([this, InName, InEntryPageID]() { using namespace Frontend; const FScopedTransaction Transaction(FText::Format(LOCTEXT("RemovePageTransactionFormat", "Remove MetaSound Page '{0}'"), FText::FromName(InName))); UObject& MetaSound = GetMetaSoundChecked(); MetaSound.Modify(); // Removal may modify the builder's build page ID if it is the currently set value Builder->Modify(); const bool bGraphRemoved = Builder->GetBuilder().RemoveGraphPage(InEntryPageID); if (bGraphRemoved) { UpdateItemNames(); ComboBox->RefreshOptions(); RebuildImplemented(); } }), LOCTEXT("RemovePageGraphTooltip", "Removes the associated page graph from the MetaSound."));
896   Операция — EntryWidget->AddSlot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth()[ RemoveButtonWidget ]
905 Объявляет — TAttribute<FText> ToolTip = LOCTEXT("MetaSound_ExecutingPageGraphTooltip", "Currently executing graph.");
906 Объявляет — TAttribute<EVisibility> Visibility = TAttribute<EVisibility>::CreateSPLambda(AsShared(), [this, PageID = InEntryPageID]() { if (Builder.IsValid()) { const bool bIsPreviewing = IsPreviewingPageGraph(Builder->GetConstBuilder(), PageID); return bIsPreviewing ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; });
916 Объявляет — TSharedRef<SWidget> ExecImageWidget = SNew(SImage) .Image(Style::CreateSlateIcon("MetasoundEditor.Page.Executing").GetIcon()) .ColorAndOpacity(Style::GetPageExecutingColor()) .Visibility(MoveTemp(Visibility));
921 Операция — EntryWidget->AddSlot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth()[ ExecImageWidget ]
928 Вызывает EntryWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FMetasoundPagesDetailCustomization::IsEditable)))
929 Возвращает EntryWidget
```

<a id="sym-676747"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::RebuildImplemented::__anon9dd2d5651602::__anon9dd2d5651702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 832 · function

```
Metasound::Editor::FMetasoundPagesDetailCustomization::RebuildImplemented::__anon9dd2d5651602::__anon9dd2d5651702()
```

Лямбда AST · строки 832–842

```
831 Захват лямбды — [this, PageID = InEntryPageID, InName]
833 Объявляет — constexpr bool bOpenEditor = false;
834 Вызывает UMetaSoundEditorSubsystem::GetConstChecked().SetFocusedPage(*Builder.Get(), PageID, bOpenEditor)
835 Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(&GetMetaSoundChecked(), /*bFocusIfOpen=*/false);
836 Объявляет — FEditor* MetaSoundEditor = static_cast<FEditor*>(AssetEditor);
837 Если (MetaSoundEditor)
839   Вызывает MetaSoundEditor->RefreshDetails()
841 Записывает в BuildPageName значение InName
```

<a id="sym-676748"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::RebuildImplemented::__anon9dd2d5651602::__anon9dd2d5651802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 844 · function

```
Metasound::Editor::FMetasoundPagesDetailCustomization::RebuildImplemented::__anon9dd2d5651602::__anon9dd2d5651802()
```

Лямбда AST · строки 844–848

```
843 Захват лямбды — [this, InName]
845 Возвращает BuildPageName == InName ? LOCTEXT("FocusedPageTooltip", "Currently focused page.") : LOCTEXT("SetFocusedPageTooltip", "Sets the actively focused graph page of the MetaSound.")
```

<a id="sym-676749"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::RebuildImplemented::__anon9dd2d5651602::__anon9dd2d5651902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 850 · function

```
Metasound::Editor::FMetasoundPagesDetailCustomization::RebuildImplemented::__anon9dd2d5651602::__anon9dd2d5651902()
```

Лямбда AST · строки 850–852

```
849 Захват лямбды — [this, InName]
851 Возвращает BuildPageName != InName
```

<a id="sym-676750"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::RebuildImplemented::__anon9dd2d5651602::__anon9dd2d5651a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 879 · function

```
Metasound::Editor::FMetasoundPagesDetailCustomization::RebuildImplemented::__anon9dd2d5651602::__anon9dd2d5651a02()
```

Лямбда AST · строки 879–895

```
878 Захват лямбды — [this, InName, InEntryPageID]
880 Объявляет — using namespace Frontend;
881 Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("RemovePageTransactionFormat", "Remove MetaSound Page '{0}'"), FText::FromName(InName)));
882 Объявляет — UObject& MetaSound = GetMetaSoundChecked();
883 Вызывает MetaSound.Modify()
886 Вызывает Builder->Modify()
888 Объявляет — const bool bGraphRemoved = Builder->GetBuilder().RemoveGraphPage(InEntryPageID);
889 Если (bGraphRemoved)
891   Вызывает UpdateItemNames()
892   Вызывает ComboBox->RefreshOptions()
893   Вызывает RebuildImplemented()
```

<a id="sym-676751"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::RebuildImplemented::__anon9dd2d5651602::__anon9dd2d5651b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 907 · function

```
Metasound::Editor::FMetasoundPagesDetailCustomization::RebuildImplemented::__anon9dd2d5651602::__anon9dd2d5651b02()
```

Лямбда AST · строки 907–915

```
906 Захват лямбды — [this, PageID = InEntryPageID]
908 Если (Builder.IsValid())
910   Объявляет — const bool bIsPreviewing = IsPreviewingPageGraph(Builder->GetConstBuilder(), PageID);
911   Возвращает bIsPreviewing ? EVisibility::Visible : EVisibility::Collapsed
914 Возвращает EVisibility::Collapsed
```

<a id="sym-676752"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::RebuildImplemented::__anon9dd2d5651c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 935 · function

```
Metasound::Editor::FMetasoundPagesDetailCustomization::RebuildImplemented::__anon9dd2d5651c02(const FMetaSoundPageSettings& PageSettings)
```

Лямбда AST · строки 935–947

```
934 Захват лямбды — [&]
936 Если (ImplementedGuids.Remove(PageSettings.UniqueId) > 0)
938   Объявляет — const bool bIsDefault = PageSettings.UniqueId == Frontend::DefaultPageID;
939   Операция — EntryWidgets->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoHeight() [ CreateEntryWidget(bIsDefault, PageSettings.UniqueId, PageSettings.Name) ]
```

<a id="sym-676753"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::RefreshView

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 963 · function

```
void Metasound::Editor::FMetasoundPagesDetailCustomization::RefreshView()
```

AST · строки 963–991

```
965 Если (Builder.IsValid())
967   Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder();
968   Объявляет — const FGuid& PageID = DocBuilder.GetBuildPageID();
970   Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
971   Вызывает check(Settings)
972   Если (const FMetaSoundPageSettings* PageSettings = Settings->FindPageSettings(PageID))
974     Записывает в BuildPageName значение PageSettings->Name
976   Иначе
978     Объявляет — constexpr bool bOpenEditor = false;
979     Вызывает UMetaSoundEditorSubsystem::GetConstChecked().SetFocusedPage(*Builder.Get(), PageID, bOpenEditor)
980     Записывает в BuildPageName значение GetMissingPageName(PageID)
983 Иначе
985   Записывает в BuildPageName значение Frontend::DefaultPageName
988 Вызывает UpdateItemNames()
989 Вызывает ComboBox->RefreshOptions()
990 Вызывает RebuildImplemented()
```

<a id="sym-676754"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::UpdateItemNames

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 993 · function

```
void Metasound::Editor::FMetasoundPagesDetailCustomization::UpdateItemNames()
```

AST · строки 993–1033

```
995 Вызывает AddableItems.Reset()
996 Вызывает ImplementedNames.Reset()
998 Если (!IsBuilderValid())
1000   Завершает вызов без значения
1003 Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
1004 Вызывает check(Settings)
1006 Объявляет — TSet<FGuid> ImplementedGuids;
1007 Объявляет — const FMetasoundFrontendDocument& Document = GetConstDocumentChecked();
1008 Вызывает Document.RootGraph.IterateGraphPages([&ImplementedGuids](const FMetasoundFrontendGraph& Graph) { ImplementedGuids.Add(Graph.PageID); })
1013 Вызывает Settings->IteratePageSettings([this, &ImplementedGuids](const FMetaSoundPageSettings& Page) { if (!ImplementedGuids.Contains(Page.UniqueId)) { AddableItems.Add(MakeShared<FString>(Page.Name.ToString())); } })
1021 Объявляет — auto GetPageName = [&Settings](const FGuid& PageID) { const FMetaSoundPageSettings* Page = Settings->FindPageSettings(PageID); if (Page) { return Page->Name; } return GetMissingPageName(PageID); };
1032 Вызывает Algo::Transform(ImplementedGuids, ImplementedNames, GetPageName)
```

<a id="sym-676755"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::UpdateItemNames::__anon9dd2d5651d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1009 · function

```
Metasound::Editor::FMetasoundPagesDetailCustomization::UpdateItemNames::__anon9dd2d5651d02(const FMetasoundFrontendGraph& Graph)
```

Лямбда AST · строки 1009–1011

```
1008 Захват лямбды — [&ImplementedGuids]
1010 Вызывает ImplementedGuids.Add(Graph.PageID)
```

<a id="sym-676756"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::UpdateItemNames::__anon9dd2d5651e02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1014 · function

```
Metasound::Editor::FMetasoundPagesDetailCustomization::UpdateItemNames::__anon9dd2d5651e02(const FMetaSoundPageSettings& Page)
```

Лямбда AST · строки 1014–1019

```
1013 Захват лямбды — [this, &ImplementedGuids]
1015 Если (!ImplementedGuids.Contains(Page.UniqueId))
1017   Вызывает AddableItems.Add(MakeShared<FString>(Page.Name.ToString()))
```

<a id="sym-676757"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::UpdateItemNames::__anon9dd2d5651f02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1022 · function

```
Metasound::Editor::FMetasoundPagesDetailCustomization::UpdateItemNames::__anon9dd2d5651f02(const FGuid& PageID)
```

Лямбда AST · строки 1022–1030

```
1021 Захват лямбды — [&Settings]
1023 Объявляет — const FMetaSoundPageSettings* Page = Settings->FindPageSettings(PageID);
1024 Если (Page)
1026   Возвращает Page->Name
1029 Возвращает GetMissingPageName(PageID)
```

<a id="sym-676758"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::OnBuilderReloaded

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1035 · function

```
void Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::OnBuilderReloaded(Frontend::FDocumentModifyDelegates & OutDelegates)
```

Границы Ctags · строки 1035–1045

```
1037 Если (TSharedPtr<FMetasoundPagesDetailCustomization> ParentPtr = Parent.Pin())
1039   Вызывает ParentPtr->RefreshView()
1042 Вызывает OutDelegates.PageDelegates.OnPageAdded.AddSP(this, &FPageListener::OnPageAdded)
1043 Вызывает OutDelegates.PageDelegates.OnPageSet.AddSP(this, &FPageListener::OnPageSet)
1044 Вызывает OutDelegates.PageDelegates.OnRemovingPage.AddSP(this, &FPageListener::OnRemovingPage)
```

<a id="sym-676759"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::OnPageAdded

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1047 · function

```
void Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::OnPageAdded(const Frontend::FDocumentMutatePageArgs & Args)
```

Границы Ctags · строки 1047–1067

```
1049 Если (TSharedPtr<FMetasoundPagesDetailCustomization> ParentPtr = Parent.Pin())
1051   Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
1052   Вызывает check(Settings)
1053   Если (const FMetaSoundPageSettings* PageSettings = Settings->FindPageSettings(Args.PageID))
1055     Если (PageSettings->Name != ParentPtr->BuildPageName)
1057       Записывает в ParentPtr->BuildPageName значение PageSettings->Name
1058       Вызывает FGraphBuilder::RegisterGraphWithFrontend(ParentPtr->GetMetaSoundChecked())
1061     Вызывает ParentPtr->AddableItems.RemoveAll([&PageSettings](const TSharedPtr<FString>& Item) { return Item->Compare(PageSettings->Name.ToString()) == 0; })
1062     Вызывает ParentPtr->ImplementedNames.Add(PageSettings->Name)
1063     Вызывает ParentPtr->ComboBox->RefreshOptions()
1064     Вызывает ParentPtr->RebuildImplemented()
```

<a id="sym-676760"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::OnPageAdded::__anon9dd2d5652002

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1061 · function

```
Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::OnPageAdded::__anon9dd2d5652002(const TSharedPtr<FString>& Item)
```

Лямбда AST · строки 1061–1061

```
1061 Захват лямбды — [&PageSettings]
1061 Возвращает Item->Compare(PageSettings->Name.ToString()) == 0
```

<a id="sym-676761"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::OnPageSet

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1069 · function

```
void Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::OnPageSet(const Frontend::FDocumentMutatePageArgs & Args)
```

Границы Ctags · строки 1069–1082

```
1071 Если (TSharedPtr<FMetasoundPagesDetailCustomization> ParentPtr = Parent.Pin())
1073   Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
1074   Вызывает check(Settings)
1075   Если (const FMetaSoundPageSettings* PageSettings = Settings->FindPageSettings(Args.PageID))
1077     Записывает в ParentPtr->BuildPageName значение PageSettings->Name
1078     Вызывает ParentPtr->ComboBox->RefreshOptions()
1079     Вызывает ParentPtr->RebuildImplemented()
```

<a id="sym-676762"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::OnRemovingPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1084 · function

```
void Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::OnRemovingPage(const Frontend::FDocumentMutatePageArgs & Args)
```

Границы Ctags · строки 1084–1104

```
1086 Если (TSharedPtr<FMetasoundPagesDetailCustomization> ParentPtr = Parent.Pin())
1088   Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
1089   Вызывает check(Settings)
1090   Если (const FMetaSoundPageSettings* PageSettings = Settings->FindPageSettings(Args.PageID))
1092     Если (PageSettings->Name != ParentPtr->BuildPageName)
1094       Записывает в ParentPtr->BuildPageName значение PageSettings->Name
1095       Вызывает FGraphBuilder::RegisterGraphWithFrontend(ParentPtr->GetMetaSoundChecked())
1098     Вызывает ParentPtr->AddableItems.Add(MakeShared<FString>(PageSettings->Name.ToString()))
1099     Вызывает ParentPtr->ImplementedNames.Remove(PageSettings->Name)
1100     Вызывает ParentPtr->ComboBox->RefreshOptions()
1101     Вызывает ParentPtr->RebuildImplemented()
```

<a id="sym-676763"></a>

## Metasound::Editor::FMetasoundInterfacesDetailCustomization::IsEditable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1106 · function

```
bool Metasound::Editor::FMetasoundInterfacesDetailCustomization::IsEditable() const
```

AST · строки 1106–1123

```
1108 Объявляет — using namespace Metasound::Frontend;
1110 Если (Builder.IsValid())
1112   Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder();
1113   Если (DocBuilder.IsValid())
1115     Если (const FMetaSoundTemplate* Template = DocBuilder.GetDocumentTemplate().GetPtr())
1117       Возвращает Template->GetEditorOptions().bInterfaceEditingEnabled
1122 Возвращает FMetaSoundDetailCustomizationBase::IsEditable()
```

<a id="sym-676764"></a>

## Metasound::Editor::FMetasoundInterfacesDetailCustomization::CustomizeDetails

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1125 · function

```
void Metasound::Editor::FMetasoundInterfacesDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 1125–1411

```
1127 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
1128 Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
1132 Если (Objects.Num() != 1 || !Objects.Last().IsValid())
1134   Завершает вызов без значения
1137 Если (UMetasoundInterfacesView* InterfacesView = CastChecked<UMetasoundInterfacesView>(Objects.Last()))
1139   Если (UObject* MetaSound = InterfacesView->GetMetasound())
1141     Вызывает InitBuilder(*MetaSound)
1145 Объявляет — TAttribute<bool> IsEditableAttribute = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP ( this, &FMetasoundInterfacesDetailCustomization::IsEditable ));
1150 Вызывает UpdateInterfaceNames()
1152 Объявляет — const UMetasoundEditorSettings* MetasoundEditorSettings = GetDefault<UMetasoundEditorSettings>();
1153 Операция — SAssignNew(InterfaceComboBox, SSearchableComboBox) .OptionsSource(&AddableInterfaceNames) .OnGenerateWidget_Lambda([&InputColor = MetasoundEditorSettings->InputNodeTitleColor, &OutputColor = MetasoundEditorSettings->OutputNodeTitleColor](TSharedPtr<FString> InItem) { using namespace Metasound::Frontend; FText* InterfaceDescription = nullptr; FMetasoundFrontendVersion InterfaceVersion; FMetasoundFrontendInterface InterfaceToAdd; if (ensure(ISearchEngine::Get().FindHighestInterfaceVersion(FName{ *InItem.Get() }, InterfaceVersion))) { if (ensure(IInterfaceRegistry::Get().FindInterface(InterfaceVersion, InterfaceToAdd))) { InterfaceDescription = InterfaceToAdd.Metadata.Description.IsEmpty() ? nullptr : &InterfaceToAdd.Metadata.Description; } } return SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.f) [ SNew(STextBlock) .Text(FText::FromString(*InItem)) .ToolTipText(InterfaceDescription ? *InterfaceDescription : FText::FromStringView(*InItem)) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(8.f, 0.f)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBorder) .BorderImage(&Style::GetSlateBrushSafe("MetasoundEditor.InterfacesInOut.Background")) .ToolTipText(FText::Format(LOCTEXT("InterfaceInputsOutputsTooltip", "{0} {0}|plural(one=input,other=inputs), {1} {1}|plural(one=output,other=outputs)"), TArray<FFormatArgumentValue>{ {InterfaceToAdd.Inputs.Num()}, {InterfaceToAdd.Outputs.Num()} })) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(InputColor) .Font(FCoreStyle::GetDefaultFontStyle(FName("Bold"), 10)) .Text(FText::AsNumber(InterfaceToAdd.Inputs.Num())) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle(FName("Bold"), 10)) .Text(FText::AsCultureInvariant(" | ")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(OutputColor) .Font(FCoreStyle::GetDefaultFontStyle(FName("Bold"), 10)) .Text(FText::AsNumber(InterfaceToAdd.Outputs.Num())) ] ] // SBorder ]; // SHorizontalBox }) .OnSelectionChanged_Lambda([this](TSharedPtr<FString> NameToAdd, ESelectInfo::Type InSelectInfo) { using namespace Metasound; using namespace Metasound::Frontend; if (Builder.IsValid() && InSelectInfo != ESelectInfo::OnNavigation) { FMetasoundFrontendVersion InterfaceVersion; if (ensure(ISearchEngine::Get().FindHighestInterfaceVersion(FName{ *NameToAdd.Get() }, InterfaceVersion))) { FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder(); UObject& MetaSound = DocBuilder.CastDocumentObjectChecked<UObject>(); FMetasoundFrontendInterface InterfaceToAdd; if (ensure(IInterfaceRegistry::Get().FindInterface(InterfaceVersion, InterfaceToAdd))) { const FScopedTransaction Transaction(FText::Format( LOCTEXT("AddInterfaceTransactionFormat", "Add MetaSound Interface '{0}'"), FText::FromString(InterfaceToAdd.Metadata.Version.ToString()))); MetaSound.Modify(); FModifyInterfaceOptions Options({ }, { InterfaceToAdd }); Options.bSetDefaultNodeLocations = false; // Don't automatically add nodes to ed graph DocBuilder.ModifyInterfaces(MoveTemp(Options)); } UpdateInterfaceNames(); InterfaceComboBox->RefreshOptions(); FMetaSoundAssetRegistrationOptions Options = FGraphBuilder::GetDefaultRegistrationOptions(); Options.bIgnoreIfLiveAuditioning = true; FGraphBuilder::RegisterGraphWithFrontend(MetaSound, MoveTemp(Options)); } } }) .Content() [ SNew(STextBlock) .Text(LOCTEXT("UpdateInterfaceAction", "Add Interface...")) .IsEnabled(IsEditableAttribute) ]
1262 Объявляет — TSharedRef<SWidget> InterfaceUtilities = SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ InterfaceComboBox->AsShared() ] + SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ PropertyCustomizationHelpers::MakeDeleteButton(FSimpleDelegate::CreateLambda([this]() { using namespace Frontend; if (!Builder.IsValid()) { return; } FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder(); if (!DocBuilder.IsValid()) { return; } FMetasoundFrontendVersion OutVersion; TArray<FMetasoundFrontendInterface> InheritedInterfaces; Algo::TransformIf(ImplementedInterfaceNames, InheritedInterfaces, [&](const FName& Name) { return ISearchEngine::Get().FindHighestInterfaceVersion(Name, OutVersion); }, [&](const FName& Name) { FMetasoundFrontendInterface Interface; const bool bFoundInterface = IInterfaceRegistry::Get().FindInterface(OutVersion, Interface); checkf(bFoundInterface, TEXT("Interface not found in registry, indicating SearchEngine has entry and unregistration was not evaluated.")); return Interface; }); UObject& MetaSound = DocBuilder.CastDocumentObjectChecked<UObject>(); { const FScopedTransaction Transaction(LOCTEXT("RemoveAllInterfacesTransaction", "Remove All MetaSound Interfaces")); MetaSound.Modify(); FModifyInterfaceOptions Options(InheritedInterfaces, { }); Options.bSetDefaultNodeLocations = false; // Don't automatically add nodes to ed graph DocBuilder.ModifyInterfaces(MoveTemp(Options)); } UpdateInterfaceNames(); InterfaceComboBox->RefreshOptions(); FGraphBuilder::RegisterGraphWithFrontend(MetaSound); }), LOCTEXT("RemoveInterfaceTooltip1", "Removes all interfaces from the given MetaSound.")) ];
1322 Вызывает InterfaceUtilities->SetEnabled(IsEditableAttribute)
1324 Объявляет — const FText HeaderName = LOCTEXT("InterfacesGroupDisplayName", "Interfaces");
1325 Объявляет — IDetailCategoryBuilder& InterfaceCategory = DetailLayout.EditCategory("Interfaces", HeaderName);
1327 Операция — InterfaceCategory.AddCustomRow(HeaderName) [ InterfaceUtilities ]
1332 Объявляет — auto CreateInterfaceEntryWidget = [&](FName InInterfaceName) -> TSharedRef<SWidget> { using namespace Frontend; FMetasoundFrontendVersion InterfaceVersion; if (!ensure(ISearchEngine::Get().FindHighestInterfaceVersion(InInterfaceName, InterfaceVersion))) { return SNullWidget::NullWidget; } FMetasoundFrontendInterface InterfaceToAdd; const bool bFoundInterface = IInterfaceRegistry::Get().FindInterface(InterfaceVersion, InterfaceToAdd); TSharedRef<SWidget> RemoveButtonWidget = PropertyCustomizationHelpers::MakeDeleteButton(FSimpleDelegate::CreateLambda([this, InInterfaceName, InterfaceVersion, bFoundInterface, InterfaceToAdd]() { using namespace Frontend; if (!Builder.IsValid()) { return; } FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder(); if (!DocBuilder.IsValid()) { return; } UObject& MetaSound = DocBuilder.CastDocumentObjectChecked<UObject>(); { if (ensure(bFoundInterface)) { const FScopedTransaction Transaction(FText::Format(LOCTEXT("RemoveInterfaceTransactionFormat", "Remove MetaSound Interface '{0}'"), FText::FromString(InterfaceVersion.ToString()))); MetaSound.Modify(); FModifyInterfaceOptions Options({ InterfaceToAdd }, { }); Options.bSetDefaultNodeLocations = false; // Don't automatically add nodes to ed graph DocBuilder.ModifyInterfaces(MoveTemp(Options)); } } UpdateInterfaceNames(); InterfaceComboBox->RefreshOptions(); FGraphBuilder::RegisterGraphWithFrontend(MetaSound); }), LOCTEXT("RemoveInterfaceTooltip2", "Removes the associated interface from the MetaSound.")); TSharedRef<SWidget> EntryWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(FText::FromName(InterfaceVersion.Name)) .ToolTipText(bFoundInterface && !InterfaceToAdd.Metadata.Description.IsEmpty() ? InterfaceToAdd.Metadata.Description : FText::FromName(InterfaceVersion.Name)) ] + SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ RemoveButtonWidget ]; EntryWidget->SetEnabled(IsEditableAttribute); return EntryWidget; };
1402 Объявляет — TArray<FName> InterfaceNames = ImplementedInterfaceNames.Array();
1403 Вызывает InterfaceNames.Sort([](const FName& A, const FName& B) { return A.LexicalLess(B); })
1404 Перебор — for (const FName& InterfaceName : InterfaceNames)
1406   Операция — InterfaceCategory.AddCustomRow(FText::FromName(InterfaceName)) [ CreateInterfaceEntryWidget(InterfaceName) ]
```

<a id="sym-676765"></a>

## Metasound::Editor::FMetasoundInterfacesDetailCustomization::CustomizeDetails::__anon9dd2d5652102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1156 · function

```
Metasound::Editor::FMetasoundInterfacesDetailCustomization::CustomizeDetails::__anon9dd2d5652102(TSharedPtr<FString> InItem)
```

Лямбда AST · строки 1156–1219

```
1155 Захват лямбды — [&InputColor = MetasoundEditorSettings->InputNodeTitleColor, &OutputColor = MetasoundEditorSettings->OutputNodeTitleColor]
1157 Объявляет — using namespace Metasound::Frontend;
1159 Объявляет — FText* InterfaceDescription = nullptr;
1160 Объявляет — FMetasoundFrontendVersion InterfaceVersion;
1161 Объявляет — FMetasoundFrontendInterface InterfaceToAdd;
1162 Если (ensure(ISearchEngine::Get().FindHighestInterfaceVersion(FName{ *InItem.Get() }, InterfaceVersion)))
1164   Если (ensure(IInterfaceRegistry::Get().FindInterface(InterfaceVersion, InterfaceToAdd)))
1166     Записывает в InterfaceDescription значение InterfaceToAdd.Metadata.Description.IsEmpty() ? nullptr : &InterfaceToAdd.Metadata.Description
1170 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.f) [ SNew(STextBlock) .Text(FText::FromString(*InItem)) .ToolTipText(InterfaceDescription ? *InterfaceDescription : FText::FromStringView(*InItem)) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(8.f, 0.f)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBorder) .BorderImage(&Style::GetSlateBrushSafe("MetasoundEditor.InterfacesInOut.Background")) .ToolTipText(FText::Format(LOCTEXT("InterfaceInputsOutputsTooltip", "{0} {0}|plural(one=input,other=inputs), {1} {1}|plural(one=output,other=outputs)"), TArray<FFormatArgumentValue>{ {InterfaceToAdd.Inputs.Num()}, {InterfaceToAdd.Outputs.Num()} })) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(InputColor) .Font(FCoreStyle::GetDefaultFontStyle(FName("Bold"), 10)) .Text(FText::AsNumber(InterfaceToAdd.Inputs.Num())) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle(FName("Bold"), 10)) .Text(FText::AsCultureInvariant(" | ")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(OutputColor) .Font(FCoreStyle::GetDefaultFontStyle(FName("Bold"), 10)) .Text(FText::AsNumber(InterfaceToAdd.Outputs.Num())) ] ] // SBorder ]
```

<a id="sym-676766"></a>

## Metasound::Editor::FMetasoundInterfacesDetailCustomization::CustomizeDetails::__anon9dd2d5652202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1221 · function

```
Metasound::Editor::FMetasoundInterfacesDetailCustomization::CustomizeDetails::__anon9dd2d5652202(TSharedPtr<FString> NameToAdd, ESelectInfo::Type InSelectInfo)
```

Лямбда AST · строки 1221–1254

```
1220 Захват лямбды — [this]
1222 Объявляет — using namespace Metasound;
1223 Объявляет — using namespace Metasound::Frontend;
1225 Если (Builder.IsValid() && InSelectInfo != ESelectInfo::OnNavigation)
1227   Объявляет — FMetasoundFrontendVersion InterfaceVersion;
1228   Если (ensure(ISearchEngine::Get().FindHighestInterfaceVersion(FName{ *NameToAdd.Get() }, InterfaceVersion)))
1230     Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder();
1231     Объявляет — UObject& MetaSound = DocBuilder.CastDocumentObjectChecked<UObject>();
1233     Объявляет — FMetasoundFrontendInterface InterfaceToAdd;
1234     Если (ensure(IInterfaceRegistry::Get().FindInterface(InterfaceVersion, InterfaceToAdd)))
1236       Объявляет — const FScopedTransaction Transaction(FText::Format( LOCTEXT("AddInterfaceTransactionFormat", "Add MetaSound Interface '{0}'"), FText::FromString(InterfaceToAdd.Metadata.Version.ToString())));
1240       Вызывает MetaSound.Modify()
1241       Объявляет — FModifyInterfaceOptions Options({ }, { InterfaceToAdd });
1242       Записывает в Options.bSetDefaultNodeLocations значение false
1243       Вызывает DocBuilder.ModifyInterfaces(MoveTemp(Options))
1246     Вызывает UpdateInterfaceNames()
1247     Вызывает InterfaceComboBox->RefreshOptions()
1249     Объявляет — FMetaSoundAssetRegistrationOptions Options = FGraphBuilder::GetDefaultRegistrationOptions();
1250     Записывает в Options.bIgnoreIfLiveAuditioning значение true
1251     Вызывает FGraphBuilder::RegisterGraphWithFrontend(MetaSound, MoveTemp(Options))
```

<a id="sym-676767"></a>

## Metasound::Editor::FMetasoundInterfacesDetailCustomization::CustomizeDetails::__anon9dd2d5652302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1278 · function

```
Metasound::Editor::FMetasoundInterfacesDetailCustomization::CustomizeDetails::__anon9dd2d5652302()
```

Лямбда AST · строки 1278–1320

```
1277 Захват лямбды — [this]
1279 Объявляет — using namespace Frontend;
1281 Если (!Builder.IsValid())
1283   Завершает вызов без значения
1286 Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder();
1287 Если (!DocBuilder.IsValid())
1289   Завершает вызов без значения
1292 Объявляет — FMetasoundFrontendVersion OutVersion;
1293 Объявляет — TArray<FMetasoundFrontendInterface> InheritedInterfaces;
1294 Вызывает Algo::TransformIf(ImplementedInterfaceNames, InheritedInterfaces, [&](const FName& Name) { return ISearchEngine::Get().FindHighestInterfaceVersion(Name, OutVersion); }, [&](const FName& Name) { FMetasoundFrontendInterface Interface; const bool bFoundInterface = IInterfaceRegistry::Get().FindInterface(OutVersion, Interface); checkf(bFoundInterface, TEXT("Interface not found in registry, indicating SearchEngine has entry and unregistration was not evaluated.")); return Interface; })
1307 Объявляет — UObject& MetaSound = DocBuilder.CastDocumentObjectChecked<UObject>();
1309 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveAllInterfacesTransaction", "Remove All MetaSound Interfaces"));
1310 Вызывает MetaSound.Modify()
1311 Объявляет — FModifyInterfaceOptions Options(InheritedInterfaces, { });
1312 Записывает в Options.bSetDefaultNodeLocations значение false
1313 Вызывает DocBuilder.ModifyInterfaces(MoveTemp(Options))
1316 Вызывает UpdateInterfaceNames()
1317 Вызывает InterfaceComboBox->RefreshOptions()
1318 Вызывает FGraphBuilder::RegisterGraphWithFrontend(MetaSound)
```

<a id="sym-676768"></a>

## Metasound::Editor::FMetasoundInterfacesDetailCustomization::CustomizeDetails::__anon9dd2d5652302::__anon9dd2d5652402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1296 · function

```
Metasound::Editor::FMetasoundInterfacesDetailCustomization::CustomizeDetails::__anon9dd2d5652302::__anon9dd2d5652402(const FName& Name)
```

Лямбда AST · строки 1296–1298

```
1295 Захват лямбды — [&]
1297 Возвращает ISearchEngine::Get().FindHighestInterfaceVersion(Name, OutVersion)
```

<a id="sym-676769"></a>

## Metasound::Editor::FMetasoundInterfacesDetailCustomization::CustomizeDetails::__anon9dd2d5652302::__anon9dd2d5652502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1300 · function

```
Metasound::Editor::FMetasoundInterfacesDetailCustomization::CustomizeDetails::__anon9dd2d5652302::__anon9dd2d5652502(const FName& Name)
```

Лямбда AST · строки 1300–1305

```
1299 Захват лямбды — [&]
1301 Объявляет — FMetasoundFrontendInterface Interface;
1302 Объявляет — const bool bFoundInterface = IInterfaceRegistry::Get().FindInterface(OutVersion, Interface);
1303 Вызывает checkf(bFoundInterface, TEXT("Interface not found in registry, indicating SearchEngine has entry and unregistration was not evaluated."))
1304 Возвращает Interface
```

<a id="sym-676770"></a>

## Metasound::Editor::FMetasoundInterfacesDetailCustomization::CustomizeDetails::__anon9dd2d5652602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1333 · function

```
TSharedRef<SWidget> Metasound::Editor::FMetasoundInterfacesDetailCustomization::CustomizeDetails::__anon9dd2d5652602(FName InInterfaceName)
```

Лямбда AST · строки 1333–1400

```
1332 Захват лямбды — [&]
1334 Объявляет — using namespace Frontend;
1336 Объявляет — FMetasoundFrontendVersion InterfaceVersion;
1337 Если (!ensure(ISearchEngine::Get().FindHighestInterfaceVersion(InInterfaceName, InterfaceVersion)))
1339   Возвращает SNullWidget::NullWidget
1342 Объявляет — FMetasoundFrontendInterface InterfaceToAdd;
1343 Объявляет — const bool bFoundInterface = IInterfaceRegistry::Get().FindInterface(InterfaceVersion, InterfaceToAdd);
1345 Объявляет — TSharedRef<SWidget> RemoveButtonWidget = PropertyCustomizationHelpers::MakeDeleteButton(FSimpleDelegate::CreateLambda([this, InInterfaceName, InterfaceVersion, bFoundInterface, InterfaceToAdd]() { using namespace Frontend; if (!Builder.IsValid()) { return; } FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder(); if (!DocBuilder.IsValid()) { return; } UObject& MetaSound = DocBuilder.CastDocumentObjectChecked<UObject>(); { if (ensure(bFoundInterface)) { const FScopedTransaction Transaction(FText::Format(LOCTEXT("RemoveInterfaceTransactionFormat", "Remove MetaSound Interface '{0}'"), FText::FromString(InterfaceVersion.ToString()))); MetaSound.Modify(); FModifyInterfaceOptions Options({ InterfaceToAdd }, { }); Options.bSetDefaultNodeLocations = false; // Don't automatically add nodes to ed graph DocBuilder.ModifyInterfaces(MoveTemp(Options)); } } UpdateInterfaceNames(); InterfaceComboBox->RefreshOptions(); FGraphBuilder::RegisterGraphWithFrontend(MetaSound); }), LOCTEXT("RemoveInterfaceTooltip2", "Removes the associated interface from the MetaSound."));
1378 Объявляет — TSharedRef<SWidget> EntryWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(FText::FromName(InterfaceVersion.Name)) .ToolTipText(bFoundInterface && !InterfaceToAdd.Metadata.Description.IsEmpty() ? InterfaceToAdd.Metadata.Description : FText::FromName(InterfaceVersion.Name)) ] + SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ RemoveButtonWidget ];
1398 Вызывает EntryWidget->SetEnabled(IsEditableAttribute)
1399 Возвращает EntryWidget
```

<a id="sym-676771"></a>

## Metasound::Editor::FMetasoundInterfacesDetailCustomization::CustomizeDetails::__anon9dd2d5652602::__anon9dd2d5652702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1346 · function

```
Metasound::Editor::FMetasoundInterfacesDetailCustomization::CustomizeDetails::__anon9dd2d5652602::__anon9dd2d5652702()
```

Лямбда AST · строки 1346–1376

```
1345 Захват лямбды — [this, InInterfaceName, InterfaceVersion, bFoundInterface, InterfaceToAdd]
1347 Объявляет — using namespace Frontend;
1349 Если (!Builder.IsValid())
1351   Завершает вызов без значения
1354 Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder();
1355 Если (!DocBuilder.IsValid())
1357   Завершает вызов без значения
1360 Объявляет — UObject& MetaSound = DocBuilder.CastDocumentObjectChecked<UObject>();
1362 Если (ensure(bFoundInterface))
1364   Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("RemoveInterfaceTransactionFormat", "Remove MetaSound Interface '{0}'"), FText::FromString(InterfaceVersion.ToString())));
1365   Вызывает MetaSound.Modify()
1366   Объявляет — FModifyInterfaceOptions Options({ InterfaceToAdd }, { });
1367   Записывает в Options.bSetDefaultNodeLocations значение false
1368   Вызывает DocBuilder.ModifyInterfaces(MoveTemp(Options))
1372 Вызывает UpdateInterfaceNames()
1373 Вызывает InterfaceComboBox->RefreshOptions()
1374 Вызывает FGraphBuilder::RegisterGraphWithFrontend(MetaSound)
```

<a id="sym-676772"></a>

## Metasound::Editor::FMetasoundInterfacesDetailCustomization::CustomizeDetails::__anon9dd2d5652802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1403 · function

```
Metasound::Editor::FMetasoundInterfacesDetailCustomization::CustomizeDetails::__anon9dd2d5652802(const FName& A, const FName& B)
```

Лямбда AST · строки 1403–1403

```
1403 Захват лямбды — []
1403 Возвращает A.LexicalLess(B)
```

<a id="sym-676773"></a>

## Metasound::Editor::FMetasoundInterfacesDetailCustomization::UpdateInterfaceNames

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1413 · function

```
void Metasound::Editor::FMetasoundInterfacesDetailCustomization::UpdateInterfaceNames()
```

AST · строки 1413–1460

```
1415 Вызывает AddableInterfaceNames.Reset()
1416 Вызывает ImplementedInterfaceNames.Reset()
1418 Если (const UObject* MetaSoundObject = GetMetaSound())
1420   Объявляет — auto GetVersionName = [](const FMetasoundFrontendVersion& Version) { return Version.Name; };
1421   Объявляет — const UClass* MetaSoundClass = MetaSoundObject->GetClass();
1422   Объявляет — auto CanAddOrRemoveInterface = [ClassName = MetaSoundClass->GetClassPathName()](const FMetasoundFrontendVersion& Version) { using namespace Frontend; FMetasoundFrontendInterface Interface; if (IInterfaceRegistry::Get().FindInterface(Version, Interface)) { auto FindClassOptionsPredicate = [&ClassName](const FMetasoundFrontendInterfaceUClassOptions& Options) { return Options.ClassPath == ClassName; }; if (const FMetasoundFrontendInterfaceUClassOptions* Options = Interface.Metadata.UClassOptions.FindByPredicate(FindClassOptionsPredicate)) { return Options->bIsModifiable; } // If no options are found for the given class, interface is modifiable by default. return true; } return false; };
1442   Объявляет — const TSet<FMetasoundFrontendVersion>& InheritedInterfaces = Builder->GetBuilder().GetConstDocumentChecked().Interfaces;
1443   Вызывает Algo::TransformIf(InheritedInterfaces, ImplementedInterfaceNames, CanAddOrRemoveInterface, GetVersionName)
1445   Объявляет — TArray<FMetasoundFrontendVersion> InterfaceVersions = Frontend::ISearchEngine::Get().FindAllInterfaceVersions();
1446   Перебор — for (const FMetasoundFrontendVersion& Version : InterfaceVersions)
1448     Если (!ImplementedInterfaceNames.Contains(Version.Name))
1450       Если (CanAddOrRemoveInterface(Version))
1452         Объявляет — FString Name = Version.Name.ToString();
1453         Вызывает AddableInterfaceNames.Add(MakeShared<FString>(MoveTemp(Name)))
1458   Вызывает AddableInterfaceNames.Sort([](const TSharedPtr<FString>& A, const TSharedPtr<FString>& B) { return A->Compare(*B) < 0; })
```

<a id="sym-676774"></a>

## Metasound::Editor::FMetasoundInterfacesDetailCustomization::UpdateInterfaceNames::__anon9dd2d5652902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1420 · function

```
Metasound::Editor::FMetasoundInterfacesDetailCustomization::UpdateInterfaceNames::__anon9dd2d5652902(const FMetasoundFrontendVersion& Version)
```

Лямбда AST · строки 1420–1420

```
1420 Захват лямбды — []
1420 Возвращает Version.Name
```

<a id="sym-676775"></a>

## Metasound::Editor::FMetasoundInterfacesDetailCustomization::UpdateInterfaceNames::__anon9dd2d5652a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1423 · function

```
Metasound::Editor::FMetasoundInterfacesDetailCustomization::UpdateInterfaceNames::__anon9dd2d5652a02(const FMetasoundFrontendVersion& Version)
```

Лямбда AST · строки 1423–1440

```
1422 Захват лямбды — [ClassName = MetaSoundClass->GetClassPathName()]
1424 Объявляет — using namespace Frontend;
1426 Объявляет — FMetasoundFrontendInterface Interface;
1427 Если (IInterfaceRegistry::Get().FindInterface(Version, Interface))
1429   Объявляет — auto FindClassOptionsPredicate = [&ClassName](const FMetasoundFrontendInterfaceUClassOptions& Options) { return Options.ClassPath == ClassName; };
1430   Если (const FMetasoundFrontendInterfaceUClassOptions* Options = Interface.Metadata.UClassOptions.FindByPredicate(FindClassOptionsPredicate))
1432     Возвращает Options->bIsModifiable
1436   Возвращает true
1439 Возвращает false
```

<a id="sym-676776"></a>

## Metasound::Editor::FMetasoundInterfacesDetailCustomization::UpdateInterfaceNames::__anon9dd2d5652a02::__anon9dd2d5652b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1429 · function

```
Metasound::Editor::FMetasoundInterfacesDetailCustomization::UpdateInterfaceNames::__anon9dd2d5652a02::__anon9dd2d5652b02(const FMetasoundFrontendInterfaceUClassOptions& Options)
```

Лямбда AST · строки 1429–1429

```
1429 Захват лямбды — [&ClassName]
1429 Возвращает Options.ClassPath == ClassName
```

<a id="sym-676777"></a>

## Metasound::Editor::FMetasoundInterfacesDetailCustomization::UpdateInterfaceNames::__anon9dd2d5652c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.cpp, строка 1458 · function

```
Metasound::Editor::FMetasoundInterfacesDetailCustomization::UpdateInterfaceNames::__anon9dd2d5652c02(const TSharedPtr<FString>& A, const TSharedPtr<FString>& B)
```

Лямбда AST · строки 1458–1458

```
1458 Захват лямбды — []
1458 Возвращает A->Compare(*B) < 0
```

<a id="sym-676778"></a>

## Metasound::Editor::GetMissingPageName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 24 · prototype

```
const FName Metasound::Editor::GetMissingPageName(const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0677.md#sym-676704)

<a id="sym-676779"></a>

## Metasound::Editor::FMetaSoundDetailCustomizationBase::~FMetaSoundDetailCustomizationBase

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 29 · prototype

```
Metasound::Editor::FMetaSoundDetailCustomizationBase::~FMetaSoundDetailCustomizationBase()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676780"></a>

## Metasound::Editor::FMetaSoundDetailCustomizationBase::IsGraphEditable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 32 · prototype

```
bool Metasound::Editor::FMetaSoundDetailCustomizationBase::IsGraphEditable() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676709)

<a id="sym-676781"></a>

## Metasound::Editor::FMetaSoundDetailCustomizationBase::IsFormatEditable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 33 · function

```
bool Metasound::Editor::FMetaSoundDetailCustomizationBase::IsFormatEditable() const
```

Возвращает результат IsEditable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает IsEditable()
```

<a id="sym-676782"></a>

## Metasound::Editor::FMetaSoundDetailCustomizationBase::IsEditable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 35 · prototype

```
bool Metasound::Editor::FMetaSoundDetailCustomizationBase::IsEditable() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676710)

<a id="sym-676783"></a>

## Metasound::Editor::FMetaSoundDetailCustomizationBase::GetMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 38 · prototype

```
UObject * Metasound::Editor::FMetaSoundDetailCustomizationBase::GetMetaSound() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676707)

<a id="sym-676784"></a>

## Metasound::Editor::FMetaSoundDetailCustomizationBase::InitBuilder

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 39 · prototype

```
void Metasound::Editor::FMetaSoundDetailCustomizationBase::InitBuilder(UObject & MetaSound)
```

[Разбор связанной реализации](symbols-0677.md#sym-676708)

<a id="sym-676785"></a>

## Metasound::Editor::FMetasoundDetailCustomization::FMetasoundDetailCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 47 · prototype

```
Metasound::Editor::FMetasoundDetailCustomization::FMetasoundDetailCustomization(FName InDocumentPropertyName)
```

[Разбор связанной реализации](symbols-0677.md#sym-676711)

<a id="sym-676786"></a>

## Metasound::Editor::FMetasoundDetailCustomization::~FMetasoundDetailCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 48 · prototype

```
Metasound::Editor::FMetasoundDetailCustomization::~FMetasoundDetailCustomization()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676787"></a>

## Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 51 · prototype

```
void Metasound::Editor::FMetasoundDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0677.md#sym-676717)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-676788"></a>

## Metasound::Editor::FMetasoundDetailCustomization::GetTemplatePropertyPath

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 55 · prototype

```
FName Metasound::Editor::FMetasoundDetailCustomization::GetTemplatePropertyPath() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676712)

<a id="sym-676789"></a>

## Metasound::Editor::FMetasoundDetailCustomization::GetInterfaceVersionsPropertyPath

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 56 · prototype

```
FName Metasound::Editor::FMetasoundDetailCustomization::GetInterfaceVersionsPropertyPath() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676713)

<a id="sym-676790"></a>

## Metasound::Editor::FMetasoundDetailCustomization::GetRootClassPropertyPath

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 57 · prototype

```
FName Metasound::Editor::FMetasoundDetailCustomization::GetRootClassPropertyPath() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676714)

<a id="sym-676791"></a>

## Metasound::Editor::FMetasoundDetailCustomization::GetMetadataPropertyPath

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 58 · prototype

```
FName Metasound::Editor::FMetasoundDetailCustomization::GetMetadataPropertyPath() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676715)

<a id="sym-676792"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::FMetasoundPagesDetailCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 68 · prototype

```
Metasound::Editor::FMetasoundPagesDetailCustomization::FMetasoundPagesDetailCustomization()
```

[Разбор связанной реализации](symbols-0677.md#sym-676734)

<a id="sym-676793"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::CustomizeDetails

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 71 · prototype

```
void Metasound::Editor::FMetasoundPagesDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0677.md#sym-676736)

Комментарий исходника

```
FMetaSoundDetailCustomizationBase interface
```

<a id="sym-676794"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::IsEditable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 72 · prototype

```
bool Metasound::Editor::FMetasoundPagesDetailCustomization::IsEditable() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676735)

<a id="sym-676795"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::GetConstDocumentChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 76 · prototype

```
const FMetasoundFrontendDocument & Metasound::Editor::FMetasoundPagesDetailCustomization::GetConstDocumentChecked() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676741)

<a id="sym-676796"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::GetMetaSoundChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 77 · prototype

```
UObject & Metasound::Editor::FMetasoundPagesDetailCustomization::GetMetaSoundChecked() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676742)

<a id="sym-676797"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::IsBuilderValid

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 78 · prototype

```
bool Metasound::Editor::FMetasoundPagesDetailCustomization::IsBuilderValid() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676743)

<a id="sym-676798"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::RebuildImplemented

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 79 · prototype

```
void Metasound::Editor::FMetasoundPagesDetailCustomization::RebuildImplemented()
```

[Разбор связанной реализации](symbols-0677.md#sym-676744)

<a id="sym-676799"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::RefreshView

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 80 · prototype

```
void Metasound::Editor::FMetasoundPagesDetailCustomization::RefreshView()
```

[Разбор связанной реализации](symbols-0677.md#sym-676753)

<a id="sym-676800"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::UpdateItemNames

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 81 · prototype

```
void Metasound::Editor::FMetasoundPagesDetailCustomization::UpdateItemNames()
```

[Разбор связанной реализации](symbols-0677.md#sym-676754)

<a id="sym-676801"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::FPageListener

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 95 · prototype

```
Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::FPageListener()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676802"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::FPageListener

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 96 · function

```
Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::FPageListener(TSharedRef<FMetasoundPagesDetailCustomization> InParent)
```

AST · строки 96–99

```
97 Инициализирует — : Parent(InParent)
98 Пустое тело функции.
```

<a id="sym-676803"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::~FPageListener

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 101 · prototype

```
Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::~FPageListener()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-676804"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::OnBuilderReloaded

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 104 · prototype

```
void Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::OnBuilderReloaded(Frontend::FDocumentModifyDelegates & OutDelegates)
```

[Разбор связанной реализации](symbols-0677.md#sym-676758)

<a id="sym-676805"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::OnPageAdded

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 105 · prototype

```
void Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::OnPageAdded(const Frontend::FDocumentMutatePageArgs & Args)
```

[Разбор связанной реализации](symbols-0677.md#sym-676759)

<a id="sym-676806"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::OnPageSet

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 106 · prototype

```
void Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::OnPageSet(const Frontend::FDocumentMutatePageArgs & Args)
```

[Разбор связанной реализации](symbols-0677.md#sym-676761)

<a id="sym-676807"></a>

## Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::OnRemovingPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 107 · prototype

```
void Metasound::Editor::FMetasoundPagesDetailCustomization::FPageListener::OnRemovingPage(const Frontend::FDocumentMutatePageArgs & Args)
```

[Разбор связанной реализации](symbols-0677.md#sym-676762)

<a id="sym-676808"></a>

## Metasound::Editor::FMetasoundInterfacesDetailCustomization::CustomizeDetails

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 116 · prototype

```
void Metasound::Editor::FMetasoundInterfacesDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0677.md#sym-676764)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-676809"></a>

## Metasound::Editor::FMetasoundInterfacesDetailCustomization::IsEditable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 119 · prototype

```
bool Metasound::Editor::FMetasoundInterfacesDetailCustomization::IsEditable() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676763)

<a id="sym-676810"></a>

## Metasound::Editor::FMetasoundInterfacesDetailCustomization::UpdateInterfaceNames

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDetailCustomization.h, строка 122 · prototype

```
void Metasound::Editor::FMetasoundInterfacesDetailCustomization::UpdateInterfaceNames()
```

[Разбор связанной реализации](symbols-0677.md#sym-676773)

<a id="sym-676811"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::FDynamicInterfaceNodeConfigurationCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.cpp, строка 23 · function

```
Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::FDynamicInterfaceNodeConfigurationCustomization(TSharedPtr<IPropertyHandle> InStructProperty,TWeakObjectPtr<UMetasoundEditorGraphNode> InNode)
```

AST · строки 23–29

```
26 Инициализирует — : FMetaSoundNodeConfigurationCustomization(InStructProperty, InNode)
28 Вызывает CacheClassInterfaceDescriptions()
```

<a id="sym-676812"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::CacheClassInterfaceDescriptions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.cpp, строка 31 · function

```
bool Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::CacheClassInterfaceDescriptions()
```

AST · строки 31–62

```
33 Если (!GraphNode.IsValid())
35   Возвращает false
38 Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = GraphNode->GetBuilderChecked().GetConstBuilder();
39 Объявляет — const FGuid& NodeID = GraphNode->GetNodeID();
40 Объявляет — const FMetasoundFrontendNode* Node = DocBuilder.FindNode(NodeID);
41 Если (!Node)
43   Возвращает false
46 Объявляет — const FMetasoundFrontendClass* NodeClass = DocBuilder.FindDependency(Node->ClassID);
47 Если (!NodeClass)
49   Возвращает false
52 Объявляет — const Frontend::FNodeClassRegistryKey RegistryKey(NodeClass->Metadata);
53 Объявляет — FClassInterface ClassInterface;
54 Если (!Frontend::INodeClassRegistry::GetChecked().FindClassInterface(RegistryKey, ClassInterface))
56   Возвращает false
59 Записывает в SubInterfaceDescriptions значение ClassInterface.GetSubInterfaceDescriptions()
60 Записывает в VariantDescriptions значение ClassInterface.GetVariantDescriptions()
61 Возвращает SubInterfaceDescriptions.Num() > 0 || VariantDescriptions.Num() > 0
```

<a id="sym-676813"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GetSubInterfaceCount

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.cpp, строка 64 · function

```
uint32 Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GetSubInterfaceCount(FName SubInterfaceName,uint32 InDefault) const
```

AST · строки 64–87

```
66 Если (!StructProperty || !StructProperty->IsValidHandle())
68   Возвращает InDefault
71 Объявляет — uint32 Result = InDefault;
72 Вызывает StructProperty->EnumerateRawData([&Result, SubInterfaceName](void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(RawData)) { if (const FMetaSoundDynamicInterfaceNodeConfiguration* Config = InstancedStruct->GetPtr<FMetaSoundDynamicInterfaceNodeConfiguration>()) { if (const uint32* Count = Config->SubInterfaceCounts.Find(SubInterfaceName)) { Result = *Count; } } } return true; })
86 Возвращает Result
```

<a id="sym-676814"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GetSubInterfaceCount::__anon702b94660102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.cpp, строка 73 · function

```
Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GetSubInterfaceCount::__anon702b94660102(void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 73–85

```
72 Захват лямбды — [&Result, SubInterfaceName]
74 Если (FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(RawData))
76   Если (const FMetaSoundDynamicInterfaceNodeConfiguration* Config = InstancedStruct->GetPtr<FMetaSoundDynamicInterfaceNodeConfiguration>())
78     Если (const uint32* Count = Config->SubInterfaceCounts.Find(SubInterfaceName))
80       Записывает в Result значение *Count
84 Возвращает true
```

<a id="sym-676815"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GetVariantSelection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.cpp, строка 89 · function

```
FName Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GetVariantSelection(FName VariantName) const
```

AST · строки 89–112

```
91 Если (!StructProperty || !StructProperty->IsValidHandle())
93   Возвращает NAME_None
96 Объявляет — FName Result = NAME_None;
97 Вызывает StructProperty->EnumerateRawData([&Result, VariantName](void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(RawData)) { if (const FMetaSoundDynamicInterfaceNodeConfiguration* Config = InstancedStruct->GetPtr<FMetaSoundDynamicInterfaceNodeConfiguration>()) { if (const FName* Selection = Config->VariantSelections.Find(VariantName)) { Result = *Selection; } } } return true; })
111 Возвращает Result
```

<a id="sym-676816"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GetVariantSelection::__anon702b94660202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.cpp, строка 98 · function

```
Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GetVariantSelection::__anon702b94660202(void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 98–110

```
97 Захват лямбды — [&Result, VariantName]
99 Если (FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(RawData))
101   Если (const FMetaSoundDynamicInterfaceNodeConfiguration* Config = InstancedStruct->GetPtr<FMetaSoundDynamicInterfaceNodeConfiguration>())
103     Если (const FName* Selection = Config->VariantSelections.Find(VariantName))
105       Записывает в Result значение *Selection
109 Возвращает true
```

<a id="sym-676817"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::SetSubInterfaceCount

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.cpp, строка 114 · function

```
void Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::SetSubInterfaceCount(FName SubInterfaceName,uint32 NewCount)
```

AST · строки 114–154

```
116 Если (!StructProperty || !StructProperty->IsValidHandle())
118   Завершает вызов без значения
121 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("ChangeSubInterfaceCount", "Change {0} Count"), FText::FromName(SubInterfaceName)));
125 Вызывает StructProperty->NotifyPreChange()
127 Вызывает StructProperty->EnumerateRawData([SubInterfaceName, NewCount](void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(RawData)) { if (FMetaSoundDynamicInterfaceNodeConfiguration* Config = InstancedStruct->GetMutablePtr<FMetaSoundDynamicInterfaceNodeConfiguration>()) { Config->SubInterfaceCounts.FindOrAdd(SubInterfaceName) = NewCount; } } return true; })
139 Вызывает StructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
149 Если (GraphNode.IsValid())
151   Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = GraphNode->GetBuilderChecked().GetBuilder();
152   Вызывает DocBuilder.UpdateNodeInterfaceFromConfiguration(GraphNode->GetNodeID())
```

<a id="sym-676818"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::SetSubInterfaceCount::__anon702b94660302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.cpp, строка 128 · function

```
Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::SetSubInterfaceCount::__anon702b94660302(void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 128–137

```
127 Захват лямбды — [SubInterfaceName, NewCount]
129 Если (FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(RawData))
131   Если (FMetaSoundDynamicInterfaceNodeConfiguration* Config = InstancedStruct->GetMutablePtr<FMetaSoundDynamicInterfaceNodeConfiguration>())
133     Записывает в Config->SubInterfaceCounts.FindOrAdd(SubInterfaceName) значение NewCount
136 Возвращает true
```

<a id="sym-676819"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::SetVariantSelection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.cpp, строка 156 · function

```
void Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::SetVariantSelection(FName VariantName,FName NewDataType)
```

AST · строки 156–190

```
158 Если (!StructProperty || !StructProperty->IsValidHandle())
160   Завершает вызов без значения
163 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("ChangeVariantSelection", "Change {0} Type"), FText::FromName(VariantName)));
167 Вызывает StructProperty->NotifyPreChange()
169 Вызывает StructProperty->EnumerateRawData([VariantName, NewDataType](void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(RawData)) { if (FMetaSoundDynamicInterfaceNodeConfiguration* Config = InstancedStruct->GetMutablePtr<FMetaSoundDynamicInterfaceNodeConfiguration>()) { Config->VariantSelections.FindOrAdd(VariantName) = NewDataType; } } return true; })
181 Вызывает StructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
185 Если (GraphNode.IsValid())
187   Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = GraphNode->GetBuilderChecked().GetBuilder();
188   Вызывает DocBuilder.UpdateNodeInterfaceFromConfiguration(GraphNode->GetNodeID())
```

<a id="sym-676820"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::SetVariantSelection::__anon702b94660402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.cpp, строка 170 · function

```
Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::SetVariantSelection::__anon702b94660402(void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 170–179

```
169 Захват лямбды — [VariantName, NewDataType]
171 Если (FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(RawData))
173   Если (FMetaSoundDynamicInterfaceNodeConfiguration* Config = InstancedStruct->GetMutablePtr<FMetaSoundDynamicInterfaceNodeConfiguration>())
175     Записывает в Config->VariantSelections.FindOrAdd(VariantName) значение NewDataType
178 Возвращает true
```

<a id="sym-676821"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GenerateChildContent

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.cpp, строка 192 · function

```
void Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GenerateChildContent(IDetailChildrenBuilder & ChildBuilder)
```

AST · строки 192–319

```
195 Если (SubInterfaceDescriptions.IsEmpty() && VariantDescriptions.IsEmpty())
197   Вызывает FInstancedStructDataDetails::GenerateChildContent(ChildBuilder)
198   Завершает вызов без значения
202 Перебор — for (const FSubInterfaceDescription& Desc : SubInterfaceDescriptions)
204   Объявляет — const FName SubInterfaceName = Desc.SubInterfaceName;
207   Объявляет — const FName SpinBoxDriverId = *FString::Printf(TEXT("SubInterface.%s"), *SubInterfaceName.ToString());
209   Объявляет — TSharedPtr<SSpinBox<uint32>> SpinBoxWidget;
210   Операция — ChildBuilder.AddCustomRow(FText::FromName(SubInterfaceName)) .NameContent() [ SNew(STextBlock) .Text(FText::FromName(SubInterfaceName)) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SAssignNew(SpinBoxWidget, SSpinBox<uint32>) .MinValue(Desc.Min) .MaxValue(Desc.Max) .Value_Lambda([this, SubInterfaceName, DefaultCount = Desc.NumDefault]() -> uint32 { return GetSubInterfaceCount(SubInterfaceName, DefaultCount); }) .OnValueCommitted_Lambda([this, SubInterfaceName](uint32 NewValue, ETextCommit::Type /*CommitType*/) { SetSubInterfaceCount(SubInterfaceName, NewValue); }) .Font(IDetailLayoutBuilder::GetDetailFont()) .AddMetaData<FTagMetaData>(FTagMetaData(SpinBoxDriverId)) ]
233   Если (SpinBoxWidget)
235     Вызывает SpinBoxWidget->SetTag(SpinBoxDriverId)
243 Вызывает VariantOptionArrays.SetNum(VariantDescriptions.Num())
244 Перебор — for (auto& Arr : VariantOptionArrays)
246   Вызывает Arr.Empty()
249 Цикл — for (int32 VariantIndex = 0; VariantIndex < VariantDescriptions.Num(); ++VariantIndex)
251   Объявляет — const FVariantDescription& Desc = VariantDescriptions[VariantIndex];
252   Объявляет — const FName VariantName = Desc.VariantName;
255   Объявляет — TArray<TSharedPtr<FName>>& Options = VariantOptionArrays[VariantIndex];
256   Перебор — for (const FName& DataType : Desc.DataTypes)
258     Вызывает Options.Add(MakeShared<FName>(DataType))
262   Объявляет — const FName CurrentSelection = GetVariantSelection(VariantName);
263   Объявляет — TSharedPtr<FName> CurrentOption;
264   Перебор — for (const TSharedPtr<FName>& Option : Options)
266     Если (*Option == CurrentSelection)
268       Записывает в CurrentOption значение Option
269       Выходит из ближайшего цикла или switch — break;
274   Объявляет — const FName ComboBoxDriverId = *FString::Printf(TEXT("Variant.%s"), *VariantName.ToString());
276   Объявляет — TSharedPtr<SComboBox<TSharedPtr<FName>>> ComboBoxWidget;
277   Операция — ChildBuilder.AddCustomRow(FText::FromName(VariantName)) .NameContent() [ SNew(STextBlock) .Text(FText::FromName(VariantName)) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SAssignNew(ComboBoxWidget, SComboBox<TSharedPtr<FName>>) .OptionsSource(&Options) .InitiallySelectedItem(CurrentOption) .AddMetaData<FTagMetaData>(FTagMetaData(ComboBoxDriverId)) .OnGenerateWidget_Lambda([](TSharedPtr<FName> InItem) { return SNew(STextBlock) .Text(FText::FromName(*InItem)) .Font(IDetailLayoutBuilder::GetDetailFont()); }) .OnSelectionChanged_Lambda([this, VariantName](TSharedPtr<FName> InItem, ESelectInfo::Type /*SelectInfo*/) { if (InItem.IsValid()) { SetVariantSelection(VariantName, *InItem); } }) .Content() [ SNew(STextBlock) .Text_Lambda([this, VariantName]() { const FName Selection = GetVariantSelection(VariantName); return Selection.IsNone() ? LOCTEXT("NoTypeSelected", "None") : FText::FromName(Selection); }) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
314   Если (ComboBoxWidget)
316     Вызывает ComboBoxWidget->SetTag(ComboBoxDriverId)
```

<a id="sym-676822"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GenerateChildContent::__anon702b94660502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.cpp, строка 223 · function

```
uint32 Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GenerateChildContent::__anon702b94660502()
```

Лямбда AST · строки 223–225

```
222 Захват лямбды — [this, SubInterfaceName, DefaultCount = Desc.NumDefault]
224 Возвращает GetSubInterfaceCount(SubInterfaceName, DefaultCount)
```

<a id="sym-676823"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GenerateChildContent::__anon702b94660602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.cpp, строка 227 · function

```
Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GenerateChildContent::__anon702b94660602(uint32 NewValue, ETextCommit::Type )
```

Лямбда AST · строки 227–229

```
226 Захват лямбды — [this, SubInterfaceName]
228 Вызывает SetSubInterfaceCount(SubInterfaceName, NewValue)
```

<a id="sym-676824"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GenerateChildContent::__anon702b94660702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.cpp, строка 291 · function

```
Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GenerateChildContent::__anon702b94660702(TSharedPtr<FName> InItem)
```

Лямбда AST · строки 291–295

```
290 Захват лямбды — []
292 Возвращает SNew(STextBlock) .Text(FText::FromName(*InItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-676825"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GenerateChildContent::__anon702b94660802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.cpp, строка 297 · function

```
Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GenerateChildContent::__anon702b94660802(TSharedPtr<FName> InItem, ESelectInfo::Type )
```

Лямбда AST · строки 297–302

```
296 Захват лямбды — [this, VariantName]
298 Если (InItem.IsValid())
300   Вызывает SetVariantSelection(VariantName, *InItem)
```

<a id="sym-676826"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GenerateChildContent::__anon702b94660902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.cpp, строка 307 · function

```
Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GenerateChildContent::__anon702b94660902()
```

Лямбда AST · строки 307–310

```
306 Захват лямбды — [this, VariantName]
308 Объявляет — const FName Selection = GetVariantSelection(VariantName);
309 Возвращает Selection.IsNone() ? LOCTEXT("NoTypeSelected", "None") : FText::FromName(Selection)
```

<a id="sym-676827"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::FDynamicInterfaceNodeConfigurationCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.h, строка 16 · prototype

```
Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::FDynamicInterfaceNodeConfigurationCustomization(TSharedPtr<IPropertyHandle> InStructProperty,TWeakObjectPtr<UMetasoundEditorGraphNode> InNode)
```

[Разбор связанной реализации](symbols-0677.md#sym-676811)

<a id="sym-676828"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GenerateChildContent

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.h, строка 19 · prototype

```
void Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GenerateChildContent(IDetailChildrenBuilder & ChildBuilder)
```

[Разбор связанной реализации](symbols-0677.md#sym-676821)

Комментарий исходника

```
~ Begin IDetailCustomNodeBuilder interface
```

<a id="sym-676829"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::RequiresTick

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.h, строка 26 · function

```
bool Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-676830"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::CacheClassInterfaceDescriptions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.h, строка 31 · prototype

```
bool Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::CacheClassInterfaceDescriptions()
```

[Разбор связанной реализации](symbols-0677.md#sym-676812)

Комментарий исходника

```
Look up the FClassInterface from the node registry for the graph node's underlying class.
```

<a id="sym-676831"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::SetSubInterfaceCount

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.h, строка 34 · prototype

```
void Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::SetSubInterfaceCount(FName SubInterfaceName,uint32 NewCount)
```

[Разбор связанной реализации](symbols-0677.md#sym-676817)

Комментарий исходника

```
Modify the configuration's TMap and trigger a node interface update.
```

<a id="sym-676832"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::SetVariantSelection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.h, строка 35 · prototype

```
void Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::SetVariantSelection(FName VariantName,FName NewDataType)
```

[Разбор связанной реализации](symbols-0677.md#sym-676819)

<a id="sym-676833"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GetSubInterfaceCount

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.h, строка 38 · prototype

```
uint32 Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GetSubInterfaceCount(FName SubInterfaceName,uint32 InDefault) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676813)

Комментарий исходника

```
Read current value from the configuration's TMap.
```

<a id="sym-676834"></a>

## Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GetVariantSelection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundDynamicInterfaceNodeConfigurationCustomization.h, строка 39 · prototype

```
FName Metasound::Editor::FDynamicInterfaceNodeConfigurationCustomization::GetVariantSelection(FName VariantName) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676815)

<a id="sym-676835"></a>

## Metasound::Editor::AssetEditorPrivate::GetPresetWidgetFilterFunction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 143 · function

```
TFunction<bool (UUserWidget *)> Metasound::Editor::AssetEditorPrivate::GetPresetWidgetFilterFunction(const FMetaSoundFrontendDocumentBuilder & DocBuilder)
```

AST · строки 143–233

```
145 Объявляет — using namespace Frontend;
147 Если (!DocBuilder.IsValid() || DocBuilder.GetIsGraphEditable())
149   Возвращает { }
152 Объявляет — UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr;
153 Объявляет — UAudioWidgetSubsystem* WidgetSubsystem = GEngine ? GEngine->GetEngineSubsystem<UAudioWidgetSubsystem>() : nullptr;
154 Если (!World || !WidgetSubsystem)
156   Возвращает { }
160 Объявляет — FMetasoundAssetBase& ThisAsset = DocBuilder.GetMetasoundAsset();
161 Объявляет — TArray<FMetasoundAssetBase*> ReferencedAssets;
162 Объявляет — const bool bIsValidPreset = IMetaSoundAssetManager::GetChecked().GetReferencedPresetHierarchy(ThisAsset, ReferencedAssets);
163 Если (!bIsValidPreset)
165   Возвращает { }
168 Объявляет — TSet<FNodeClassRegistryKey> ReferencedRegistryKeys;
169 Вызывает Algo::Transform(ReferencedAssets, ReferencedRegistryKeys, [](const FMetasoundAssetBase* ReferencedAsset) { if (ensure(ReferencedAsset)) { TScriptInterface<const IMetaSoundDocumentInterface> RefDocInterface = ReferencedAsset->GetOwningAsset(); const FMetasoundFrontendDocument& ReferencedDocument = RefDocInterface->GetConstDocument(); const FMetasoundFrontendGraphClass& ReferencedGraphClass = ReferencedDocument.RootGraph; return FNodeClassRegistryKey(ReferencedGraphClass); } return FNodeClassRegistryKey(); })
182 Возвращает [ThisRegistryKey = FNodeRegistryKey(DocBuilder.GetConstDocumentChecked().RootGraph), ReferencedRegistryKeys](UUserWidget* UserWidget) { bool bSupportAllPresets = false; TArray<TScriptInterface<IMetaSoundDocumentInterface>> ExcludedMetaSounds; TArray<TScriptInterface<IMetaSoundDocumentInterface>> IncludedMetaSounds; IMetaSoundPresetWidgetInterface::Execute_GetSupportedMetaSounds(UserWidget, bSupportAllPresets, ExcludedMetaSounds, IncludedMetaSounds); // Show if all presets supported and this MetaSound is not excluded if (bSupportAllPresets) { if (!ExcludedMetaSounds.IsEmpty()) { for (TScriptInterface<IMetaSoundDocumentInterface> ExcludedMetaSound : ExcludedMetaSounds) { if (!ExcludedMetaSound) { continue; } // This MetaSound or the referenced MetaSound is excluded const FMetasoundFrontendGraphClass& ExcludedGraphClass = ExcludedMetaSound->GetConstDocument().RootGraph; const FNodeRegistryKey ExcludedRegistryKey(ExcludedGraphClass); if (ThisRegistryKey == ExcludedRegistryKey || ReferencedRegistryKeys.Contains(ExcludedRegistryKey)) { return false; } } } return true; } // This MetaSound is in the inclusion list for (TScriptInterface<IMetaSoundDocumentInterface> IncludedMetaSound : IncludedMetaSounds) { if (!IncludedMetaSound) { continue; } // This MetaSound or the referenced MetaSound is included const FMetasoundFrontendGraphClass& IncludedGraphClass = IncludedMetaSound->GetConstDocument().RootGraph; const FNodeRegistryKey IncludedRegistryKey(IncludedGraphClass); if (ThisRegistryKey == IncludedRegistryKey || ReferencedRegistryKeys.Contains(IncludedRegistryKey)) { return true; } } return false; }
```

<a id="sym-676836"></a>

## Metasound::Editor::AssetEditorPrivate::GetPresetWidgetFilterFunction::__anone2013e000102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 170 · function

```
Metasound::Editor::AssetEditorPrivate::GetPresetWidgetFilterFunction::__anone2013e000102(const FMetasoundAssetBase* ReferencedAsset)
```

Лямбда AST · строки 170–179

```
169 Захват лямбды — []
171 Если (ensure(ReferencedAsset))
173   Объявляет — TScriptInterface<const IMetaSoundDocumentInterface> RefDocInterface = ReferencedAsset->GetOwningAsset();
174   Объявляет — const FMetasoundFrontendDocument& ReferencedDocument = RefDocInterface->GetConstDocument();
175   Объявляет — const FMetasoundFrontendGraphClass& ReferencedGraphClass = ReferencedDocument.RootGraph;
176   Возвращает FNodeClassRegistryKey(ReferencedGraphClass)
178 Возвращает FNodeClassRegistryKey()
```

<a id="sym-676837"></a>

## Metasound::Editor::AssetEditorPrivate::GetPresetWidgetFilterFunction::__anone2013e000202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 183 · function

```
Metasound::Editor::AssetEditorPrivate::GetPresetWidgetFilterFunction::__anone2013e000202(UUserWidget* UserWidget)
```

Лямбда AST · строки 183–232

```
182 Захват лямбды — [ThisRegistryKey = FNodeRegistryKey(DocBuilder.GetConstDocumentChecked().RootGraph), ReferencedRegistryKeys]
184 Объявляет — bool bSupportAllPresets = false;
185 Объявляет — TArray<TScriptInterface<IMetaSoundDocumentInterface>> ExcludedMetaSounds;
186 Объявляет — TArray<TScriptInterface<IMetaSoundDocumentInterface>> IncludedMetaSounds;
187 Вызывает IMetaSoundPresetWidgetInterface::Execute_GetSupportedMetaSounds(UserWidget, bSupportAllPresets, ExcludedMetaSounds, IncludedMetaSounds)
190 Если (bSupportAllPresets)
192   Если (!ExcludedMetaSounds.IsEmpty())
194     Перебор — for (TScriptInterface<IMetaSoundDocumentInterface> ExcludedMetaSound : ExcludedMetaSounds)
196       Если (!ExcludedMetaSound)
198         Переходит к следующей итерации — continue;
202       Объявляет — const FMetasoundFrontendGraphClass& ExcludedGraphClass = ExcludedMetaSound->GetConstDocument().RootGraph;
203       Объявляет — const FNodeRegistryKey ExcludedRegistryKey(ExcludedGraphClass);
205       Если (ThisRegistryKey == ExcludedRegistryKey || ReferencedRegistryKeys.Contains(ExcludedRegistryKey))
207         Возвращает false
211   Возвращает true
215 Перебор — for (TScriptInterface<IMetaSoundDocumentInterface> IncludedMetaSound : IncludedMetaSounds)
217   Если (!IncludedMetaSound)
219     Переходит к следующей итерации — continue;
223   Объявляет — const FMetasoundFrontendGraphClass& IncludedGraphClass = IncludedMetaSound->GetConstDocument().RootGraph;
224   Объявляет — const FNodeRegistryKey IncludedRegistryKey(IncludedGraphClass);
226   Если (ThisRegistryKey == IncludedRegistryKey || ReferencedRegistryKeys.Contains(IncludedRegistryKey))
228     Возвращает true
231 Возвращает false
```

<a id="sym-676838"></a>

## Metasound::Editor::AssetEditorPrivate::SanitizeTabInfo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 235 · function

```
void Metasound::Editor::AssetEditorPrivate::SanitizeTabInfo(const UScriptStruct & TemplateStruct,FMetaSoundTemplateWidgetTabInfo & InOutTabInfo)
```

AST · строки 235–264

```
237 Если (InOutTabInfo.TabName.IsNone())
239   Объявляет — FNameBuilder NameBuilder;
240   Вызывает NameBuilder.Appendf(TEXT("MetasoundEditor_%s"), *TemplateStruct.GetName())
241   Записывает в InOutTabInfo.TabName значение *NameBuilder
242   Если (InOutTabInfo.TabDisplayName.IsEmpty())
244     Записывает в InOutTabInfo.TabDisplayName значение TemplateStruct.GetDisplayNameText()
248 Если (InOutTabInfo.TabIcon.IsNone())
250   Записывает в InOutTabInfo.TabIcon значение "MetasoundEditor.MetasoundPatch.Thumbnail"
253 Если (InOutTabInfo.ToolTip.IsEmpty())
255   Записывает в InOutTabInfo.ToolTip значение FText::Format( LOCTEXT("TemplateWidgetTab_DefaultToolTipFormat", "Custom control for MetaSound '{0}' configuration"), TemplateStruct.GetDisplayNameText())
260 Если (InOutTabInfo.StyleName.IsNone())
262   Записывает в InOutTabInfo.StyleName значение "MetaSoundStyle"
```

<a id="sym-676839"></a>

## Metasound::Editor::IsPreviewingPageInputDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 267 · function

```
bool Metasound::Editor::IsPreviewingPageInputDefault(const FMetaSoundFrontendDocumentBuilder & Builder,const FMetasoundFrontendClassInput & InClassInput,const FGuid & InPageID)
```

AST · строки 267–282

```
269 Объявляет — using namespace Engine;
270 Объявляет — using namespace Frontend;
272 Объявляет — const UObject& MetaSound = Builder.CastDocumentObjectChecked<const UObject>();
273 Если (FGraphBuilder::IsPreviewingMetaSound(MetaSound))
275   Если (const FMetasoundFrontendClassInputDefault* InputDefault = FindPreferredPage(InClassInput.GetDefaults(), UMetaSoundSettings::GetPageOrder()))
277     Возвращает InputDefault->PageID == InPageID
281 Возвращает false
```

<a id="sym-676840"></a>

## Metasound::Editor::IsPreviewingPageGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 284 · function

```
bool Metasound::Editor::IsPreviewingPageGraph(const FMetaSoundFrontendDocumentBuilder & Builder,const FGuid & InPageID)
```

AST · строки 284–300

```
286 Объявляет — using namespace Engine;
287 Объявляет — using namespace Frontend;
289 Объявляет — const UObject& MetaSound = Builder.CastDocumentObjectChecked<const UObject>();
290 Если (FGraphBuilder::IsPreviewingMetaSound(MetaSound))
292   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = Builder.GetConstDocumentChecked().RootGraph;
293   Если (const FMetasoundFrontendGraph* GraphPage = FindPreferredPage(GraphClass.GetConstGraphPages(), UMetaSoundSettings::GetPageOrder()))
295     Возвращает GraphPage->PageID == InPageID
299 Возвращает false
```

<a id="sym-676841"></a>

## Metasound::Editor::IsPageAuditioningEnabled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 302 · function

```
bool Metasound::Editor::IsPageAuditioningEnabled()
```

AST · строки 302–306

```
304 Объявляет — IMetasoundEditorModule& MetaSoundEditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
305 Возвращает !MetaSoundEditorModule.IsRestrictedMode()
```

<a id="sym-676842"></a>

## Metasound::Editor::IsPageGraphEditingEnabled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 308 · function

```
bool Metasound::Editor::IsPageGraphEditingEnabled(const FMetaSoundFrontendDocumentBuilder & Builder,bool bHasLocalPageValues)
```

AST · строки 308–342

```
310 Объявляет — IMetasoundEditorModule& MetaSoundEditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
311 Если (MetaSoundEditorModule.IsRestrictedMode())
313   Возвращает false
316 Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
317 Если (!Settings)
319   Возвращает false
322 Если (Settings->GetProjectPageSettings().IsEmpty())
324   Если (!bHasLocalPageValues)
326     Возвращает false
330 Если (!Builder.IsValid())
332   Возвращает false
335 Объявляет — TConstStructView<FMetaSoundFrontendDocumentTemplate> TemplateView = Builder.GetConstDocumentTemplate();
336 Если (TemplateView.IsValid())
338   Возвращает TemplateView.GetPtr()->GetEditorOptions().bPageGraphEditingEnabled
341 Возвращает true
```

<a id="sym-676843"></a>

## Metasound::Editor::IsInputPageEditingEnabled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 344 · function

```
bool Metasound::Editor::IsInputPageEditingEnabled(const FMetaSoundFrontendDocumentBuilder & Builder,bool bHasProjectPageValues)
```

AST · строки 344–372

```
346 Если (!Builder.IsValid())
348   Возвращает false
351 Объявляет — IMetasoundEditorModule& MetaSoundEditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
352 Если (MetaSoundEditorModule.IsRestrictedMode())
354   Возвращает false
357 Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
358 Если (!Settings)
360   Возвращает false
363 Если (Settings->GetProjectPageSettings().IsEmpty())
365   Если (!bHasProjectPageValues)
367     Возвращает false
371 Возвращает true
```

<a id="sym-676844"></a>

## Metasound::Editor::FMetasoundGraphMemberSchemaAction::SetMemberID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 404 · function

```
void Metasound::Editor::FMetasoundGraphMemberSchemaAction::SetMemberID(const FGuid & InID)
```

Выполняет присваивание MemberID из InID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 404–407

```
406 Записывает в MemberID значение InID
```

<a id="sym-676845"></a>

## Metasound::Editor::FMetasoundGraphMemberSchemaAction::SetBuilder

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 409 · function

```
void Metasound::Editor::FMetasoundGraphMemberSchemaAction::SetBuilder(UMetaSoundBuilderBase & InBuilder)
```

AST · строки 409–412

```
411 Записывает в Builder значение &InBuilder
```

<a id="sym-676846"></a>

## Metasound::Editor::FMetasoundGraphMemberSchemaAction::FMetasoundGraphMemberSchemaAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 414 · function

```
Metasound::Editor::FMetasoundGraphMemberSchemaAction::FMetasoundGraphMemberSchemaAction()
```

AST · строки 414–417

```
415 Инициализирует — : FEdGraphSchemaAction()
416 Пустое тело функции.
```

<a id="sym-676847"></a>

## Metasound::Editor::FMetasoundGraphMemberSchemaAction::FMetasoundGraphMemberSchemaAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 419 · function

```
Metasound::Editor::FMetasoundGraphMemberSchemaAction::FMetasoundGraphMemberSchemaAction(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,const ENodeSection InSectionID)
```

AST · строки 419–422

```
420 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping, FText(), static_cast<int32>(InSectionID))
421 Пустое тело функции.
```

<a id="sym-676848"></a>

## Metasound::Editor::FMetasoundGraphMemberSchemaAction::GetGraphMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 424 · function

```
UMetasoundEditorGraphMember * Metasound::Editor::FMetasoundGraphMemberSchemaAction::GetGraphMember() const
```

AST · строки 424–428

```
426 Объявляет — UMetasoundEditorGraph* MetasoundGraph = CastChecked<UMetasoundEditorGraph>(Graph);
427 Возвращает MetasoundGraph->FindMember(MemberID)
```

<a id="sym-676849"></a>

## Metasound::Editor::FMetasoundGraphMemberSchemaAction::GetMemberName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 430 · function

```
FName Metasound::Editor::FMetasoundGraphMemberSchemaAction::GetMemberName() const
```

AST · строки 430–437

```
432 Если (UMetasoundEditorGraphMember* Member = GetGraphMember())
434   Возвращает Member->GetMemberName()
436 Возвращает NAME_None
```

<a id="sym-676850"></a>

## Metasound::Editor::FMetasoundGraphMemberSchemaAction::IsParentable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 440 · function

```
bool Metasound::Editor::FMetasoundGraphMemberSchemaAction::IsParentable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 440–443

```
442 Возвращает true
```

<a id="sym-676851"></a>

## Metasound::Editor::FMetasoundGraphMemberSchemaAction::MovePersistentItemToCategory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 445 · function

```
void Metasound::Editor::FMetasoundGraphMemberSchemaAction::MovePersistentItemToCategory(const FText & NewCategoryName)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 445–448

```
447 Вызывает checkNoEntry()
```

<a id="sym-676852"></a>

## Metasound::Editor::FMetasoundGraphMemberSchemaAction::GetReorderIndexInContainer

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 450 · function

```
int32 Metasound::Editor::FMetasoundGraphMemberSchemaAction::GetReorderIndexInContainer() const
```

AST · строки 450–486

```
452 Если (Builder.IsValid())
454   Если (UMetasoundEditorGraphMember* Member = GetGraphMember())
456     Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder();
457     Если (Member->IsA<UMetasoundEditorGraphVertex>())
459       Объявляет — auto FindVertexWithID = ([this](const FMetasoundFrontendClassVertex& Vertex) { return Vertex.NodeID == MemberID; });
463       Объявляет — const FMetasoundFrontendDocument& Document = DocBuilder.GetConstDocumentChecked();
464       Объявляет — const FMetasoundFrontendClassInterface& Interface = Document.RootGraph.GetDefaultInterface();
465       Если (Member->IsA<UMetasoundEditorGraphInput>())
467         Возвращает Interface.Inputs.IndexOfByPredicate(FindVertexWithID)
470       Если (Member->IsA<UMetasoundEditorGraphOutput>())
472         Возвращает Interface.Outputs.IndexOfByPredicate(FindVertexWithID)
475     Иначе
475       Если (Member->IsA<UMetasoundEditorGraphVariable>())
477         Объявляет — auto FindVariableWithID = [this](const FMetasoundFrontendVariable& Variable) { return Variable.ID == MemberID; };
481         Возвращает DocBuilder.FindConstBuildGraphChecked().Variables.IndexOfByPredicate(FindVariableWithID)
485 Возвращает INDEX_NONE
```

<a id="sym-676853"></a>

## Metasound::Editor::FMetasoundGraphMemberSchemaAction::GetReorderIndexInContainer::__anone2013e000302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 460 · function

```
Metasound::Editor::FMetasoundGraphMemberSchemaAction::GetReorderIndexInContainer::__anone2013e000302(const FMetasoundFrontendClassVertex& Vertex)
```

Лямбда AST · строки 460–462

```
459 Захват лямбды — [this]
461 Возвращает Vertex.NodeID == MemberID
```

<a id="sym-676854"></a>

## Metasound::Editor::FMetasoundGraphMemberSchemaAction::GetReorderIndexInContainer::__anone2013e000402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 478 · function

```
Metasound::Editor::FMetasoundGraphMemberSchemaAction::GetReorderIndexInContainer::__anone2013e000402(const FMetasoundFrontendVariable& Variable)
```

Лямбда AST · строки 478–480

```
477 Захват лямбды — [this]
479 Возвращает Variable.ID == MemberID
```

<a id="sym-676855"></a>

## Metasound::Editor::FMetasoundGraphMemberSchemaAction::ReorderToBeforeAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 488 · function

```
bool Metasound::Editor::FMetasoundGraphMemberSchemaAction::ReorderToBeforeAction(TSharedRef<FEdGraphSchemaAction> OtherAction)
```

AST · строки 488–494

```
491 Вызывает checkNoEntry()
493 Возвращает false
```

<a id="sym-676856"></a>

## Metasound::Editor::FMetaSoundDragDropMemberAction::FMetaSoundDragDropMemberAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 503 · function

```
Metasound::Editor::FMetaSoundDragDropMemberAction::FMetaSoundDragDropMemberAction(TSharedPtr<FEditor> InEditor,UMetasoundEditorGraphMember * InGraphMember)
```

AST · строки 503–510

```
504 Инициализирует — : Editor(InEditor) , GraphMember(InGraphMember)
507 Записывает в CursorDecoratorWindow значение SWindow::MakeCursorDecorator()
508 Объявляет — constexpr bool bShowImmediately = false;
509 Вызывает FSlateApplication::Get().AddWindow(CursorDecoratorWindow.ToSharedRef(), bShowImmediately)
```

<a id="sym-676857"></a>

## Metasound::Editor::FMetaSoundDragDropMemberAction::DRAG_DROP_OPERATOR_TYPE

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 512 · function

```
Metasound::Editor::FMetaSoundDragDropMemberAction::DRAG_DROP_OPERATOR_TYPE(FMetaSoundDragDropMemberAction,FGraphSchemaActionDragDropAction)
```

Границы Ctags · строки 512–522

```
516 Если (!GraphMember.IsValid() || &InGraph != GraphMember->GetOwningGraph())
518   Возвращает FReply::Unhandled()
521 Возвращает DroppedOnPin(InScreenPosition, InGraphPosition)
```

<a id="sym-676858"></a>

## Metasound::Editor::FMetaSoundDragDropMemberAction::DroppedOnNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 523 · function

```
FReply Metasound::Editor::FMetaSoundDragDropMemberAction::DroppedOnNode(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–523

```
523 Возвращает FReply::Unhandled()
```

<a id="sym-676859"></a>

## Metasound::Editor::FMetaSoundDragDropMemberAction::DroppedOnPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 524 · function

```
FReply Metasound::Editor::FMetaSoundDragDropMemberAction::DroppedOnPin(const FVector2f & InScreenPosition,const FVector2f & InGraphPosition)
```

AST · строки 524–692

```
526 Объявляет — using namespace Engine;
527 Объявляет — using namespace Frontend;
529 Если (!GraphMember.IsValid())
531   Возвращает FReply::Unhandled()
534 Если (!Editor.IsValid())
536   Возвращает FReply::Unhandled()
539 Объявляет — UMetasoundEditorGraph* MetasoundGraph = GraphMember->GetOwningGraph();
540 Вызывает check(MetasoundGraph)
541 Объявляет — UObject& ParentMetaSound = MetasoundGraph->GetMetasoundChecked();
542 Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(&ParentMetaSound);
544 Если (UMetasoundEditorGraphInput* Input = Cast<UMetasoundEditorGraphInput>(GraphMember.Get()))
546   Вызывает GetMutableDefault<UMetasoundEditorSettings>()->AddRecentlyUsedMetaSoundsGraphAction(GraphMember->GetMemberID().ToString())
548   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DropAddNewInputNode", "Drop New MetaSound Input Node"));
549   Вызывает ParentMetaSound.Modify()
550   Вызывает MetasoundGraph->Modify()
551   Вызывает Input->Modify()
553   Объявляет — const FMetasoundFrontendNode* TemplateNode = FInputNodeTemplate::CreateNode(DocBuilder, Input->GetMemberName());
554   Если (UMetasoundEditorGraphNode* NewGraphNode = FGraphBuilder::AddInputNode(ParentMetaSound, TemplateNode->GetID()))
556     Вызывает NewGraphNode->Modify()
557     Вызывает NewGraphNode->UpdateFrontendNodeLocation(FDeprecateSlateVector2D(InGraphPosition))
558     Вызывает NewGraphNode->SyncLocationFromFrontendNode()
560     Вызывает TryConnectToHoveredPin(NewGraphNode)
562     Вызывает FGraphBuilder::RegisterGraphWithFrontend(ParentMetaSound)
563     Вызывает Editor->ClearSelectionAndSelectNode(NewGraphNode)
564     Возвращает FReply::Handled()
568 Если (UMetasoundEditorGraphOutput* Output = Cast<UMetasoundEditorGraphOutput>(GraphMember.Get()))
574   Объявляет — TArray<UMetasoundEditorGraphMemberNode*> Nodes = Output->GetNodes();
575   Если (Nodes.IsEmpty())
577     Объявляет — const FScopedTransaction Transaction(LOCTEXT("DropAddNewOutputNode", "Drop New MetaSound Output Node"));
578     Вызывает ParentMetaSound.Modify()
579     Вызывает MetasoundGraph->Modify()
580     Вызывает Output->Modify()
582     Если (UMetasoundEditorGraphOutputNode* NewGraphNode = FGraphBuilder::AddOutputNode(ParentMetaSound, Output->NodeID))
584       Вызывает NewGraphNode->Modify()
585       Вызывает NewGraphNode->UpdateFrontendNodeLocation(FDeprecateSlateVector2D(InGraphPosition))
586       Вызывает NewGraphNode->SyncLocationFromFrontendNode()
588       Вызывает TryConnectToHoveredPin(NewGraphNode)
590       Вызывает FGraphBuilder::RegisterGraphWithFrontend(ParentMetaSound)
591       Объявляет — TSharedPtr<FEditor> MetasoundEditor = FGraphBuilder::GetEditorForGraph(*MetasoundGraph);
592       Если (MetasoundEditor.IsValid())
594         Вызывает MetasoundEditor->ClearSelectionAndSelectNode(NewGraphNode)
596       Возвращает FReply::Handled()
599   Иначе
601     Если (Editor.IsValid())
603       Вызывает Editor->JumpToNodes(Nodes)
604       Возвращает FReply::Handled()
609 Если (UMetasoundEditorGraphVariable* Variable = Cast<UMetasoundEditorGraphVariable>(GraphMember.Get()))
611   Вызывает GetMutableDefault<UMetasoundEditorSettings>()->AddRecentlyUsedMetaSoundsGraphAction(GraphMember->GetMemberID().ToString())
613   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DropAddNewVariableNode", "Drop New MetaSound Variable Node"));
614   Вызывает ParentMetaSound.Modify()
615   Вызывает MetasoundGraph->Modify()
616   Вызывает Variable->Modify()
618   Объявляет — FMetasoundFrontendClass VariableClass;
619   Объявляет — const bool bMakeOrJumpToMutator = FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Shift);
620   Если (bMakeOrJumpToMutator)
622     Если (const FMetasoundFrontendVariable* FrontendVariable = DocBuilder.FindGraphVariable(Variable->GetMemberName()); FrontendVariable && FrontendVariable->MutatorNodeID.IsValid())
624       Объявляет — auto IsMutatorNode = [&FrontendVariable](const UMetasoundEditorGraphMemberNode* Node) { return Node->GetNodeID() == FrontendVariable->MutatorNodeID; };
628       Объявляет — TArray<UMetasoundEditorGraphMemberNode*> Nodes = Variable->GetNodes();
629       Если (UMetasoundEditorGraphMemberNode** MutatorNode = Nodes.FindByPredicate(IsMutatorNode))
631         Вызывает check(*MutatorNode)
632         Вызывает Editor->JumpToNodes<UMetasoundEditorGraphMemberNode>({ *MutatorNode })
633         Возвращает FReply::Handled()
636     Иначе
638       Вызывает ensure(IDataTypeRegistry::Get().GetFrontendVariableMutatorClass(Variable->GetDataType(), VariableClass))
641   Иначе
643     Объявляет — const bool bJumpToGetters = FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Control);
644     Если (bJumpToGetters)
646       Объявляет — TArray<UMetasoundEditorGraphMemberNode*> Nodes = Variable->GetNodes();
647       Цикл — for (int32 i = Nodes.Num() - 1; i >= 0; --i)
649         Объявляет — const UMetasoundEditorGraphVariableNode* VariableNode = CastChecked<UMetasoundEditorGraphVariableNode>(Nodes[i]);
650         Объявляет — const EMetasoundFrontendClassType ClassType = VariableNode->GetClassType();
651         Если (ClassType != EMetasoundFrontendClassType::VariableAccessor && ClassType != EMetasoundFrontendClassType::VariableDeferredAccessor)
654           Вызывает Nodes.RemoveAtSwap(i, EAllowShrinking::No)
657       Вызывает Editor->JumpToNodes(Nodes)
658       Возвращает FReply::Handled()
660     Иначе
662       Объявляет — const bool bMakeGetDeferred = FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Alt);
663       Если (bMakeGetDeferred)
665         Вызывает ensure(IDataTypeRegistry::Get().GetFrontendVariableDeferredAccessorClass(Variable->GetDataType(), VariableClass))
667       Иначе
669         Вызывает ensure(IDataTypeRegistry::Get().GetFrontendVariableAccessorClass(Variable->GetDataType(), VariableClass))
674   Объявляет — const FMetasoundFrontendNode* NewVariableNode = DocBuilder.AddGraphVariableNode(Variable->GetMemberName(), VariableClass.Metadata.GetType());
675   Если (ensure(NewVariableNode))
677     Если (UMetasoundEditorGraphVariableNode* NewGraphNode = FGraphBuilder::AddVariableNode(ParentMetaSound, NewVariableNode->GetID()))
679       Вызывает NewGraphNode->UpdateFrontendNodeLocation(FDeprecateSlateVector2D(InGraphPosition))
680       Вызывает NewGraphNode->SyncLocationFromFrontendNode()
682       Вызывает TryConnectToHoveredPin(NewGraphNode)
684       Вызывает FGraphBuilder::RegisterGraphWithFrontend(ParentMetaSound)
685       Вызывает Editor->ClearSelectionAndSelectNode(NewGraphNode)
686       Возвращает FReply::Handled()
691 Возвращает FReply::Unhandled()
```

<a id="sym-676860"></a>

## Metasound::Editor::FMetaSoundDragDropMemberAction::DroppedOnPin::__anone2013e000502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 625 · function

```
Metasound::Editor::FMetaSoundDragDropMemberAction::DroppedOnPin::__anone2013e000502(const UMetasoundEditorGraphMemberNode* Node)
```

Лямбда AST · строки 625–627

```
624 Захват лямбды — [&FrontendVariable]
626 Возвращает Node->GetNodeID() == FrontendVariable->MutatorNodeID
```

<a id="sym-676861"></a>

## Metasound::Editor::FMetaSoundDragDropMemberAction::DroppedOnAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 693 · function

```
FReply Metasound::Editor::FMetaSoundDragDropMemberAction::DroppedOnAction(TSharedRef<FEdGraphSchemaAction> Action)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 693–693

```
693 Возвращает FReply::Unhandled()
```

<a id="sym-676862"></a>

## Metasound::Editor::FMetaSoundDragDropMemberAction::DroppedOnCategory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 694 · function

```
FReply Metasound::Editor::FMetaSoundDragDropMemberAction::DroppedOnCategory(FText Category)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–694

```
694 Возвращает FReply::Unhandled()
```

<a id="sym-676863"></a>

## Metasound::Editor::FMetaSoundDragDropMemberAction::TryConnectToHoveredPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 696 · function

```
bool Metasound::Editor::FMetaSoundDragDropMemberAction::TryConnectToHoveredPin(UMetasoundEditorGraphNode * InNewGraphNode)
```

AST · строки 696–718

```
698 Если (!GetHoveredPin())
700   Возвращает false
703 Объявляет — FEdGraphPinHandle FromPin = InNewGraphNode->GetPinAt(0);
704 Объявляет — FEdGraphPinHandle ToPin = GetHoveredPin();
706 Если ((FromPin.GetPin() != nullptr) && (ToPin.GetPin() != nullptr))
708   Объявляет — const UEdGraph* MyGraphObj = FromPin.GetGraph();
711   Если (const UEdGraphSchema* GraphSchema = MyGraphObj->GetSchema())
713     Возвращает GraphSchema->TryCreateConnection(FromPin.GetPin(), ToPin.GetPin())
717 Возвращает false
```

<a id="sym-676864"></a>

## Metasound::Editor::FMetaSoundDragDropMemberAction::CanBeConnected

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 720 · function

```
Frontend::FConnectability Metasound::Editor::FMetaSoundDragDropMemberAction::CanBeConnected(const FName & DataType0,const FName & DataType1)
```

AST · строки 720–749

```
722 Объявляет — using namespace Frontend;
724 Объявляет — FConnectability OutConnectability;
725 Записывает в OutConnectability.Connectable значение FConnectability::EConnectable::No
726 Записывает в OutConnectability.Reason значение FConnectability::EReason::None
728 Если (DataType0 == FName())
730   Записывает в OutConnectability.Connectable значение FConnectability::EConnectable::No
731   Записывает в OutConnectability.Reason значение FConnectability::EReason::IncompatibleDataTypes
733 Иначе
733   Если (IsCastable(DataType0, DataType1))
735     Записывает в OutConnectability.Connectable значение FConnectability::EConnectable::Yes
736     Записывает в OutConnectability.Reason значение FConnectability::EReason::None
738   Иначе
740     Записывает в OutConnectability.PossibleConverterNodeClasses значение FMetasoundFrontendRegistryContainer::Get()->GetPossibleConverterNodes(DataType0, DataType1)
742     Если (OutConnectability.PossibleConverterNodeClasses.Num() > 0)
744       Записывает в OutConnectability.Connectable значение FConnectability::EConnectable::YesWithConverterNode
748 Возвращает OutConnectability
```

<a id="sym-676865"></a>

## Metasound::Editor::FMetaSoundDragDropMemberAction::HoverTargetChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 751 · function

```
void Metasound::Editor::FMetaSoundDragDropMemberAction::HoverTargetChanged()
```

AST · строки 751–923

```
753 Объявляет — using namespace Frontend;
755 Записывает в bDropTargetValid значение false
757 Объявляет — const FSlateBrush* PrimarySymbol = nullptr;
758 Объявляет — const FSlateBrush* SecondarySymbol = nullptr;
759 Объявляет — FSlateColor PrimaryColor;
760 Объявляет — FSlateColor SecondaryColor;
761 Вызывает GetDefaultStatusSymbol(PrimarySymbol, PrimaryColor, SecondarySymbol, SecondaryColor)
763 Объявляет — const FText IncompatibleText = LOCTEXT("MetasoundHoverNotCompatibleText", "'{0}' is not compatible with '{1}'");
764 Объявляет — const FText CompatibleText = LOCTEXT("MetasoundHoverCompatibleText", "Convert {0} to {1}.");
766 Объявляет — FText Message;
767 Если (GraphMember.IsValid())
769   Объявляет — const UMetasoundEditorGraph* OwningGraph = GraphMember->GetOwningGraph();
770   Записывает в Message значение GraphMember->GetDisplayName()
771   Если (GetHoveredGraph() && OwningGraph)
773     Если (GetHoveredGraph() == OwningGraph)
775       Объявляет — const UMetaSoundBuilderBase& Builder = OwningGraph->GetBuilderChecked();
776       Объявляет — const bool bIsEditable = Builder.GetConstBuilder().GetIsGraphEditable();
777       Если (!bIsEditable)
779         Записывает в Message значение FText::Format(LOCTEXT("DropTargetFailIsPreset", "'{0}': Graph is not editable"), GraphMember->GetDisplayName())
781       Иначе
781         Если (UMetasoundEditorGraphInput* Input = Cast<UMetasoundEditorGraphInput>(GraphMember.Get()))
783           Записывает в bDropTargetValid значение true
785           Записывает в PrimarySymbol значение &Style::GetSlateBrushSafe("MetasoundEditor.Graph.Node.Class.Input")
786           Записывает в SecondarySymbol значение nullptr
788           Объявляет — UEdGraphPin* PinUnderCursor = GetHoveredPin();
790           Если (PinUnderCursor != nullptr && PinUnderCursor->Direction == EGPD_Input)
792             Объявляет — Frontend::FConstInputHandle InputHandle = Editor::FGraphBuilder::GetConstInputHandleFromPin(PinUnderCursor);
793             Объявляет — const FName& DataType = InputHandle->GetDataType();
794             Объявляет — const FName& OtherDataType = GraphMember->GetDataType();
796             Объявляет — FConnectability Connectability = CanBeConnected(OtherDataType, DataType);
798             Записывает в PrimarySymbol значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
799             Записывает в Message значение FText()
800             Если (Connectability.Connectable == Frontend::FConnectability::EConnectable::No)
802               Записывает в PrimarySymbol значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
803               Записывает в Message значение FText::Format(IncompatibleText, FText::FromName(OtherDataType), FText::FromName(DataType))
805             Иначе
805               Если (Connectability.Connectable == Frontend::FConnectability::EConnectable::YesWithConverterNode)
807                 Записывает в PrimarySymbol значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.ViaCast"))
808                 Записывает в Message значение FText::Format(CompatibleText, FText::FromName(OtherDataType), FText::FromName(DataType))
812         Иначе
812           Если (UMetasoundEditorGraphOutput* Output = Cast<UMetasoundEditorGraphOutput>(GraphMember.Get()))
814             Записывает в bDropTargetValid значение true
816             Если (!Output->GetNodes().IsEmpty())
818               Записывает в PrimarySymbol значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.ShowNode"))
819               Записывает в SecondarySymbol значение nullptr
820               Записывает в Message значение FText::Format(LOCTEXT("DropTargetShowOutput", "Show '{0}' (One per graph)"), GraphMember->GetDisplayName())
822             Иначе
824               Если (const ISlateStyle* MetasoundStyle = FSlateStyleRegistry::FindSlateStyle("MetaSoundStyle"))
826                 Записывает в PrimarySymbol значение MetasoundStyle->GetBrush("MetasoundEditor.Graph.Node.Class.Output")
827                 Записывает в SecondarySymbol значение nullptr
830               Объявляет — UEdGraphPin* PinUnderCursor = GetHoveredPin();
832               Если (PinUnderCursor != nullptr && PinUnderCursor->Direction == EGPD_Output)
834                 Объявляет — Frontend::FConstOutputHandle OutputHandle = Editor::FGraphBuilder::GetConstOutputHandleFromPin(PinUnderCursor);
835                 Объявляет — const FName& DataType = OutputHandle->GetDataType();
836                 Объявляет — const FName& OtherDataType = GraphMember->GetDataType();
838                 Объявляет — FConnectability Connectability = CanBeConnected(OtherDataType, DataType);
840                 Записывает в PrimarySymbol значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
841                 Записывает в Message значение FText()
842                 Если (Connectability.Connectable == Frontend::FConnectability::EConnectable::No)
844                   Записывает в PrimarySymbol значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
845                   Записывает в Message значение FText::Format(IncompatibleText, FText::FromName(DataType), FText::FromName(OtherDataType))
847                 Иначе
847                   Если (Connectability.Connectable == Frontend::FConnectability::EConnectable::YesWithConverterNode)
849                     Записывает в PrimarySymbol значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.ViaCast"))
850                     Записывает в Message значение FText::Format(CompatibleText, FText::FromName(DataType), FText::FromName(OtherDataType))
855           Иначе
855             Если (UMetasoundEditorGraphVariable* Variable = Cast<UMetasoundEditorGraphVariable>(GraphMember.Get()))
857               Записывает в bDropTargetValid значение true
859               Записывает в PrimarySymbol значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.ShowNode"))
861               Если (const ISlateStyle* MetasoundStyle = FSlateStyleRegistry::FindSlateStyle("MetaSoundStyle"))
863                 Записывает в PrimarySymbol значение MetasoundStyle->GetBrush("MetasoundEditor.Graph.Node.Class.Variable")
864                 Записывает в SecondarySymbol значение nullptr
867               Объявляет — const FText DisplayName = GraphMember->GetDisplayName();
868               Объявляет — const FText GetterToolTip = FText::Format(LOCTEXT("DropTargetGetterVariableToolTipFormat", "{0}\nAdd:\n* Get (Drop)\n* Get Delayed (Alt+Drop)\n"), DisplayName);
869               Объявляет — static const FText GetJumpToToolTip = LOCTEXT("JumpToGettersToolTip", "Get (Ctrl+Drop)");
870               Объявляет — static const FText AddOrJumpToSetToolTip;
871               Объявляет — FConstNodeHandle MutatorNodeHandle = Variable->GetConstVariableHandle()->FindMutatorNode();
872               Если (MutatorNodeHandle->IsValid())
874                 Записывает в Message значение FText::Format(LOCTEXT("DropTargetVariableJumpToFormat", "{0}\nJump To:\n* {1}\n* Set (Shift+Drop, One per graph)"), GetterToolTip, GetJumpToToolTip)
876               Иначе
878                 Объявляет — TArray<FConstNodeHandle> AccessorNodeHandles = Variable->GetConstVariableHandle()->FindAccessorNodes();
880                 Если (AccessorNodeHandles.IsEmpty())
882                   Записывает в Message значение FText::Format(LOCTEXT("DropTargetVariableAddSetGetFormat", "{0}* Set (Shift+Drop)"), GetterToolTip)
884                 Иначе
886                   Записывает в Message значение FText::Format(LOCTEXT("DropTargetVariableAddSetJumpToGetFormat", "{0}* Set (Shift+Drop)\n\nJump To:\n* {1}"), GetterToolTip, GetJumpToToolTip)
890               Объявляет — UEdGraphPin* PinUnderCursor = GetHoveredPin();
892               Если (PinUnderCursor != nullptr && PinUnderCursor->Direction == EGPD_Input)
894                 Объявляет — Frontend::FConstInputHandle InputHandle = Editor::FGraphBuilder::GetConstInputHandleFromPin(PinUnderCursor);
895                 Объявляет — const FName& DataType = InputHandle->GetDataType();
896                 Объявляет — const FName& OtherDataType = GraphMember->GetDataType();
898                 Объявляет — FConnectability Connectability = CanBeConnected(OtherDataType, DataType);
900                 Записывает в PrimarySymbol значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
901                 Записывает в Message значение FText()
902                 Если (Connectability.Connectable == Frontend::FConnectability::EConnectable::No)
904                   Записывает в PrimarySymbol значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
905                   Записывает в Message значение FText::Format(IncompatibleText, FText::FromName(OtherDataType), FText::FromName(DataType))
907                 Иначе
907                   Если (Connectability.Connectable == Frontend::FConnectability::EConnectable::YesWithConverterNode)
909                     Записывает в PrimarySymbol значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.ViaCast"))
910                     Записывает в Message значение FText::Format(CompatibleText, FText::FromName(OtherDataType), FText::FromName(DataType))
915     Иначе
917       Записывает в Message значение FText::Format(LOCTEXT("DropTargetFailNotParentGraph", "'{0}': Graph is not parent of member."), GraphMember->GetDisplayName())
922 Вызывает SetSimpleFeedbackMessage(PrimarySymbol, PrimaryColor, Message, SecondarySymbol, SecondaryColor)
```

<a id="sym-676866"></a>

## Metasound::Editor::SMetaSoundGraphPaletteItem::SLATE_BEGIN_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 933 · function

```
Metasound::Editor::SMetaSoundGraphPaletteItem::SLATE_BEGIN_ARGS(SMetaSoundGraphPaletteItem)
```

AST · строки 933–935

```
934 Пустое тело функции.
```

<a id="sym-676867"></a>

## Metasound::Editor::SMetaSoundGraphPaletteItem::SLATE_END_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 937 · function

```
Metasound::Editor::SMetaSoundGraphPaletteItem::SLATE_END_ARGS()
```

Границы Ctags · строки 937–950

```
941 Объявляет — TSharedPtr<FEdGraphSchemaAction> Action = InCreateData->Action;
942 Записывает в MetasoundAction значение StaticCastSharedPtr<FMetasoundGraphMemberSchemaAction>(Action)
944 Если (UMetasoundEditorGraphVertex* GraphVertex = Cast<UMetasoundEditorGraphVertex>(MetasoundAction->GetGraphMember()))
946   Записывает в InterfaceVersion значение GraphVertex->GetInterfaceVersion()
949 Вызывает SGraphPaletteItem::Construct(SGraphPaletteItem::FArguments(), InCreateData)
```

<a id="sym-676868"></a>

## Metasound::Editor::SMetaSoundGraphPaletteItem::OnNameTextCommitted

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 953 · function

```
void Metasound::Editor::SMetaSoundGraphPaletteItem::OnNameTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 953–996

```
955 Объявляет — using namespace Frontend;
957 Если (InterfaceVersion.IsValid())
959   Завершает вызов без значения
962 Если (MetasoundAction.IsValid())
964   Если (UMetasoundEditorGraphMember* GraphMember = MetasoundAction->GetGraphMember())
970     Объявляет — FName Namespace;
971     Объявляет — FName Name;
972     Вызывает Audio::FParameterPath::SplitName(GraphMember->GetMemberName(), Namespace, Name)
974     Если (Name == InNewText.ToString())
976       Завершает вызов без значения
979     Объявляет — const FText TransactionLabel = FText::Format(LOCTEXT("Rename Graph Member", "Set MetaSound {0}'s Name"), GraphMember->GetGraphMemberLabel());
980     Объявляет — const FScopedTransaction Transaction(TransactionLabel);
982     Объявляет — constexpr bool bPostTransaction = false;
983     Вызывает GraphMember->SetDisplayName(FText::GetEmpty(), bPostTransaction)
986     Объявляет — FString NewName = InNewText.ToString();
987     Если (!Namespace.IsNone())
989       Записывает в NewName значение Namespace.ToString() + Audio::FParameterPath::NamespaceDelimiter + NewName
991     Вызывает GraphMember->SetMemberName(FName(NewName), bPostTransaction)
```

<a id="sym-676869"></a>

## Metasound::Editor::SMetaSoundGraphPaletteItem::CreateTextSlotWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 998 · function

```
TSharedRef<SWidget> Metasound::Editor::SMetaSoundGraphPaletteItem::CreateTextSlotWidget(FCreateWidgetForActionData * const InCreateData,TAttribute<bool> bIsReadOnly)
```

AST · строки 998–1073

```
1000 Объявляет — TSharedRef<SWidget> TextWidget = SGraphPaletteItem::CreateTextSlotWidget(InCreateData, bIsReadOnly);
1002 Объявляет — bool bIsConstructorPin = false;
1004 Объявляет — const FSlateBrush* IconBrush = nullptr;
1005 Объявляет — const FVector2D IconSize16 = FVector2D(16.0f, 16.0f);
1006 Объявляет — FSlateColor IconColor = FSlateColor::UseForeground();
1008 Объявляет — const bool bIsInterfaceMember = InterfaceVersion.IsValid();
1009 Объявляет — const FSlateBrush* InterfaceIconBrush = bIsInterfaceMember ? FAppStyle::GetBrush("Icons.Lock") : FStyleDefaults::GetNoBrush();
1011 Если (TSharedPtr<FMetasoundGraphMemberSchemaAction> GraphMemberAction = StaticCastSharedPtr<FMetasoundGraphMemberSchemaAction>(InCreateData->Action))
1014   Если (UMetasoundEditorGraphMember* GraphMember = GraphMemberAction->GetGraphMember())
1016     Если (const UMetasoundEditorGraphVertex* Vertex = Cast<UMetasoundEditorGraphVertex>(GraphMember))
1018       Объявляет — EMetasoundFrontendVertexAccessType AccessType = Vertex->GetVertexAccessType();
1019       Записывает в bIsConstructorPin значение AccessType == EMetasoundFrontendVertexAccessType::Value
1021     Объявляет — FName DataTypeName = GraphMember->GetDataType();
1023     Если (const FEdGraphPinType* PinType = FMetaSoundGraphPanelPinFactory::GetChecked()->FindPinType(DataTypeName))
1025       Если (const UMetasoundEditorGraphSchema* Schema = GetDefault<UMetasoundEditorGraphSchema>())
1027         Записывает в IconColor значение Schema->GetPinTypeColor(*PinType)
1031     Объявляет — const IMetasoundEditorModule& EditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
1032     Записывает в IconBrush значение EditorModule.GetIconBrush(DataTypeName, bIsConstructorPin)
1036 Объявляет — TSharedRef<SHorizontalBox> LayoutWidget = SNew(SHorizontalBox);
1037 Операция — LayoutWidget->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SImage) .Image(IconBrush) .ColorAndOpacity(IconColor) .DesiredSizeOverride(IconSize16) ]
1048 Если (bIsInterfaceMember)
1050   Операция — LayoutWidget->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SImage) .Image(InterfaceIconBrush) .ToolTipText(bIsInterfaceMember ? FText::Format(LOCTEXT("InterfaceMemberToolTipFormat", "Cannot Add/Remove: Member of interface '{0}'"), FText::FromName(InterfaceVersion.Name)) : FText()) .ColorAndOpacity(FSlateColor::UseForeground()) .DesiredSizeOverride(IconSize16) ]
1063 Операция — LayoutWidget->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2, 0, 0, 0) [ TextWidget ]
1072 Возвращает LayoutWidget
```

<a id="sym-676870"></a>

## Metasound::Editor::SMetaSoundGraphPaletteItem::OnNameTextVerifyChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1075 · function

```
bool Metasound::Editor::SMetaSoundGraphPaletteItem::OnNameTextVerifyChanged(const FText & InNewText,FText & OutErrorMessage)
```

AST · строки 1075–1086

```
1077 Если (MetasoundAction.IsValid())
1079   Если (UMetasoundEditorGraphMember* GraphMember = MetasoundAction->GetGraphMember())
1081     Возвращает GraphMember->CanRename(InNewText, OutErrorMessage)
1085 Возвращает false
```

<a id="sym-676871"></a>

## Metasound::Editor::FEditor::FTemplateWidgetSummoner::FTemplateWidgetSummoner

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1089 · function

```
Metasound::Editor::FEditor::FTemplateWidgetSummoner::FTemplateWidgetSummoner(FName FactoryName,FEditor::FBlueprintId InBlueprintId,TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

Границы Ctags · строки 1089–1119

```
1093 Объявляет — using namespace Frontend;
1095 Записывает в bIsSingleton значение false
1097 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")
1099 Записывает в TabLabel значение LOCTEXT("MetaSoundTemplateView_MenuTitle", "Template")
1100 Записывает в TabIdentifier значение "Template"
1101 Записывает в ViewMenuTooltip значение LOCTEXT("MetaSoundTemplateView_ToolTip", "Custom view for the current MetaSound Template")
1103 Объявляет — TSharedPtr<FEditor> Parent = GetParentEditor();
1104 Если (ensure(Parent.IsValid()))
1106   Если (FEditor::FUserWidgetData* WidgetData = Parent->DocTemplateWidgetData.Find(BlueprintId))
1108     Записывает в TabLabel значение WidgetData->TabInfo.TabDisplayName
1109     Записывает в TabIdentifier значение WidgetData->TabInfo.TabName
1110     Записывает в TabIcon значение FSlateIcon(WidgetData->TabInfo.StyleName, WidgetData->TabInfo.TabIcon)
1111     Если (const FMetaSoundTemplate* Template = Parent->GetDocumentTemplate())
1113       Записывает в ViewMenuTooltip значение Template->GetEditorOptions().ToolTip
1118 Записывает в ViewMenuDescription значение TabLabel
```

<a id="sym-676872"></a>

## Metasound::Editor::FEditor::FTemplateWidgetSummoner::CreateTabBody

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1121 · function

```
TSharedRef<SWidget> Metasound::Editor::FEditor::FTemplateWidgetSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Границы Ctags · строки 1121–1132

```
1123 Если (const FUserWidgetData* WidgetData = GetWidgetData())
1125   Если (UUserWidget* UserWidget = WidgetData->Widget.Get())
1127     Возвращает UserWidget->TakeWidget()
1131 Возвращает SNullWidget::NullWidget
```

<a id="sym-676873"></a>

## Metasound::Editor::FEditor::FTemplateWidgetSummoner::SpawnTab

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1134 · function

```
TSharedRef<SDockTab> Metasound::Editor::FEditor::FTemplateWidgetSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

Границы Ctags · строки 1134–1149

```
1136 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab);
1138 Вызывает DockTab->SetLabel(TabLabel)
1140 Если (const FUserWidgetData* WidgetData = GetWidgetData())
1142   Если (UUserWidget* UserWidget = WidgetData->Widget.Get())
1144     Вызывает DockTab->SetContent(UserWidget->TakeWidget())
1148 Возвращает DockTab
```

<a id="sym-676874"></a>

## Metasound::Editor::FEditor::FTemplateWidgetSummoner::GetParentEditor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1151 · function

```
TSharedPtr<FEditor> Metasound::Editor::FEditor::FTemplateWidgetSummoner::GetParentEditor() const
```

Границы Ctags · строки 1151–1154

```
1153 Возвращает StaticCastWeakPtr<FEditor>(HostingApp).Pin()
```

<a id="sym-676875"></a>

## Metasound::Editor::FEditor::FTemplateWidgetSummoner::GetWidgetData

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1156 · function

```
const FEditor::FUserWidgetData * Metasound::Editor::FEditor::FTemplateWidgetSummoner::GetWidgetData() const
```

Границы Ctags · строки 1156–1165

```
1158 Объявляет — TSharedPtr<FEditor> Parent = GetParentEditor();
1159 Если (ensure(Parent.IsValid()))
1161   Возвращает Parent->DocTemplateWidgetData.Find(BlueprintId)
1164 Возвращает nullptr
```

<a id="sym-676876"></a>

## Metasound::Editor::FEditor::FTemplateWidgetSummoner::GetTabToolTipText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1167 · function

```
FText Metasound::Editor::FEditor::FTemplateWidgetSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Границы Ctags · строки 1167–1180

```
1169 Объявляет — using namespace Frontend;
1171 Объявляет — TSharedPtr<FEditor> Parent = GetParentEditor();
1172 Если (Parent.IsValid())
1174   Если (const FMetaSoundTemplate* Template = Parent->GetDocumentTemplate())
1176     Возвращает Template->GetEditorOptions().ToolTip
1179 Возвращает { }
```

<a id="sym-676877"></a>

## Metasound::Editor::FEditor::FEditor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1184 · function

```
Metasound::Editor::FEditor::FEditor()
```

AST · строки 1184–1187

```
1185 Инициализирует — : GraphConnectionManager(MakeUnique<FGraphConnectionManager>())
1186 Пустое тело функции.
```

<a id="sym-676878"></a>

## Metasound::Editor::FEditor::RegisterTabSpawners

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1189 · function

```
void Metasound::Editor::FEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 1189–1311

```
1191 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_MetasoundEditor", "MetaSound Editor"))
1192 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
1194 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
1196 Вызывает InTabManager->RegisterTabSpawner(TabNamesPrivate::GraphCanvas, FOnSpawnTab::CreateLambda( [ InPageStatsWidget = PageStatsWidget, InMetasoundGraphEditor = MetasoundGraphEditor, InRenderStatsWidget = RenderStatsWidget ] (const FSpawnTabArgs& Args) { TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab).Label( FText::Format(LOCTEXT("GraphCanvasTabLabel", "Graph Page: {0}"), InPageStatsWidget.IsValid() ? FText::FromName(InPageStatsWidget->GetDisplayedPageName()) : LOCTEXT("MetasoundGraphCanvasTitle", "MetaSound Graph"))); TSharedRef<SOverlay> Overlay = SNew(SOverlay) + SOverlay::Slot() [ InMetasoundGraphEditor.ToSharedRef() ] + SOverlay::Slot() .VAlign(VAlign_Top) [ InRenderStatsWidget.ToSharedRef() ] .Padding(5.0f, 5.0f); if (InPageStatsWidget.IsValid()) { TSharedRef<SVerticalBox> GraphStatsWidget = SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoHeight() [ InPageStatsWidget.ToSharedRef() ]; Overlay->AddSlot() .VAlign(VAlign_Bottom) [ GraphStatsWidget ]; } SpawnedTab->SetContent(Overlay); return SpawnedTab; })) .SetDisplayName(LOCTEXT("GraphCanvasTab", "Viewport")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x"))
1243 Вызывает InTabManager->RegisterTabSpawner(TabNamesPrivate::Details, FOnSpawnTab::CreateLambda([InMetasoundDetails = MetasoundDetails](const FSpawnTabArgs& Args) { return SNew(SDockTab).Label(LOCTEXT("MetaSoundDetailsTitle", "Details"))[ InMetasoundDetails.ToSharedRef() ]; })) .SetDisplayName(LOCTEXT("DetailsTab", "Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
1251 Вызывает InTabManager->RegisterTabSpawner(TabNamesPrivate::Members, FOnSpawnTab::CreateLambda([InGraphMembersMenu = GraphMembersMenu](const FSpawnTabArgs& Args) { TSharedRef<SDockTab> NewTab = SNew(SDockTab) .Label(LOCTEXT("GraphMembersMenulTitle", "Members")) [ InGraphMembersMenu.ToSharedRef() ]; if (const ISlateStyle* MetasoundStyle = FSlateStyleRegistry::FindSlateStyle("MetaSoundStyle")) { NewTab->SetTabIcon(MetasoundStyle->GetBrush("MetasoundEditor.Metasound.Icon")); } return NewTab; })) .SetDisplayName(LOCTEXT("MembersTab", "Members")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon("MetaSoundStyle", "MetasoundEditor.Metasound.Icon"))
1270 Вызывает InTabManager->RegisterTabSpawner(TabNamesPrivate::Analyzers, FOnSpawnTab::CreateLambda([InAnalyzerRack = AnalyzerRack.ToWeakPtr()](const FSpawnTabArgs& Args) { TSharedRef<SDockTab> DockTab = SNew(SDockTab).Label(LOCTEXT("MetasoundAnalyzersTitle", "Analyzers")); if (TSharedPtr<AudioWidgets::FAudioAnalyzerRack> PinnedAnalyzerRack = InAnalyzerRack.Pin()) // AnalyzerRack only created for MetaSoundSource, not MetaSoundPatch. { TSharedRef<SWidget> AnalyzerRackWidget = PinnedAnalyzerRack->CreateWidget(DockTab, Args); DockTab->SetContent(AnalyzerRackWidget); } return DockTab; })) .SetDisplayName(LOCTEXT("AnalyzersTab", "Analyzers")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.Palette"))
1284 Вызывает InTabManager->RegisterTabSpawner(TabNamesPrivate::Pages, FOnSpawnTab::CreateLambda([this, InPagesDetails = PagesDetails](const FSpawnTabArgs&) { return SNew(SDockTab) .Label(LOCTEXT("MetasoundPagesDetailsTitle", "Pages")) [ InPagesDetails.ToSharedRef() ]; })) .SetDisplayName(LOCTEXT("PagesTab", "Pages")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.Palette"))
1296 Вызывает InTabManager->RegisterTabSpawner(TabNamesPrivate::Interfaces, FOnSpawnTab::CreateLambda([InInterfacesDetails = InterfacesDetails](const FSpawnTabArgs&) { return SNew(SDockTab).Label(LOCTEXT("MetasoundInterfacesDetailsTitle", "Interfaces")) [ InInterfacesDetails.ToSharedRef() ]; })) .SetDisplayName(LOCTEXT("InterfacesTab", "Interfaces")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Interface"))
1304 Вызывает InTabManager->RegisterTabSpawner(TabNamesPrivate::Find, FOnSpawnTab::CreateLambda([InFindWidget = FindWidget](const FSpawnTabArgs&) { return SNew(SDockTab).Label(LOCTEXT("MetasoundFindTitle", "Find Results")) [ InFindWidget.ToSharedRef() ]; })) .SetDisplayName(LOCTEXT("FindTab", "Find in MetaSound")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.FindResults"))
```

<a id="sym-676879"></a>

## Metasound::Editor::FEditor::RegisterTabSpawners::__anone2013e000602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1202 · function

```
Metasound::Editor::FEditor::RegisterTabSpawners::__anone2013e000602(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 1202–1238

```
1197 Захват лямбды — [ InPageStatsWidget = PageStatsWidget, InMetasoundGraphEditor = MetasoundGraphEditor, InRenderStatsWidget = RenderStatsWidget ]
1203 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab).Label( FText::Format(LOCTEXT("GraphCanvasTabLabel", "Graph Page: {0}"), InPageStatsWidget.IsValid() ? FText::FromName(InPageStatsWidget->GetDisplayedPageName()) : LOCTEXT("MetasoundGraphCanvasTitle", "MetaSound Graph")));
1207 Объявляет — TSharedRef<SOverlay> Overlay = SNew(SOverlay) + SOverlay::Slot() [ InMetasoundGraphEditor.ToSharedRef() ] + SOverlay::Slot() .VAlign(VAlign_Top) [ InRenderStatsWidget.ToSharedRef() ] .Padding(5.0f, 5.0f);
1219 Если (InPageStatsWidget.IsValid())
1221   Объявляет — TSharedRef<SVerticalBox> GraphStatsWidget = SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoHeight() [ InPageStatsWidget.ToSharedRef() ];
1229   Операция — Overlay->AddSlot() .VAlign(VAlign_Bottom) [ GraphStatsWidget ]
1236 Вызывает SpawnedTab->SetContent(Overlay)
1237 Возвращает SpawnedTab
```

<a id="sym-676880"></a>

## Metasound::Editor::FEditor::RegisterTabSpawners::__anone2013e000702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1244 · function

```
Metasound::Editor::FEditor::RegisterTabSpawners::__anone2013e000702(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 1244–1246

```
1243 Захват лямбды — [InMetasoundDetails = MetasoundDetails]
1245 Возвращает SNew(SDockTab).Label(LOCTEXT("MetaSoundDetailsTitle", "Details"))[ InMetasoundDetails.ToSharedRef() ]
```

<a id="sym-676881"></a>

## Metasound::Editor::FEditor::RegisterTabSpawners::__anone2013e000802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1252 · function

```
Metasound::Editor::FEditor::RegisterTabSpawners::__anone2013e000802(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 1252–1265

```
1251 Захват лямбды — [InGraphMembersMenu = GraphMembersMenu]
1253 Объявляет — TSharedRef<SDockTab> NewTab = SNew(SDockTab) .Label(LOCTEXT("GraphMembersMenulTitle", "Members")) [ InGraphMembersMenu.ToSharedRef() ];
1259 Если (const ISlateStyle* MetasoundStyle = FSlateStyleRegistry::FindSlateStyle("MetaSoundStyle"))
1261   Вызывает NewTab->SetTabIcon(MetasoundStyle->GetBrush("MetasoundEditor.Metasound.Icon"))
1264 Возвращает NewTab
```

<a id="sym-676882"></a>

## Metasound::Editor::FEditor::RegisterTabSpawners::__anone2013e000902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1271 · function

```
Metasound::Editor::FEditor::RegisterTabSpawners::__anone2013e000902(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 1271–1279

```
1270 Захват лямбды — [InAnalyzerRack = AnalyzerRack.ToWeakPtr()]
1272 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab).Label(LOCTEXT("MetasoundAnalyzersTitle", "Analyzers"));
1273 Если (TSharedPtr<AudioWidgets::FAudioAnalyzerRack> PinnedAnalyzerRack = InAnalyzerRack.Pin())
1275   Объявляет — TSharedRef<SWidget> AnalyzerRackWidget = PinnedAnalyzerRack->CreateWidget(DockTab, Args);
1276   Вызывает DockTab->SetContent(AnalyzerRackWidget)
1278 Возвращает DockTab
```

<a id="sym-676883"></a>

## Metasound::Editor::FEditor::RegisterTabSpawners::__anone2013e000a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1285 · function

```
Metasound::Editor::FEditor::RegisterTabSpawners::__anone2013e000a02(const FSpawnTabArgs&)
```

Лямбда AST · строки 1285–1291

```
1284 Захват лямбды — [this, InPagesDetails = PagesDetails]
1286 Возвращает SNew(SDockTab) .Label(LOCTEXT("MetasoundPagesDetailsTitle", "Pages")) [ InPagesDetails.ToSharedRef() ]
```

<a id="sym-676884"></a>

## Metasound::Editor::FEditor::RegisterTabSpawners::__anone2013e000b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1297 · function

```
Metasound::Editor::FEditor::RegisterTabSpawners::__anone2013e000b02(const FSpawnTabArgs&)
```

Лямбда AST · строки 1297–1299

```
1296 Захват лямбды — [InInterfacesDetails = InterfacesDetails]
1298 Возвращает SNew(SDockTab).Label(LOCTEXT("MetasoundInterfacesDetailsTitle", "Interfaces")) [ InInterfacesDetails.ToSharedRef() ]
```

<a id="sym-676885"></a>

## Metasound::Editor::FEditor::RegisterTabSpawners::__anone2013e000c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1305 · function

```
Metasound::Editor::FEditor::RegisterTabSpawners::__anone2013e000c02(const FSpawnTabArgs&)
```

Лямбда AST · строки 1305–1307

```
1304 Захват лямбды — [InFindWidget = FindWidget]
1306 Возвращает SNew(SDockTab).Label(LOCTEXT("MetasoundFindTitle", "Find Results")) [ InFindWidget.ToSharedRef() ]
```

<a id="sym-676886"></a>

## Metasound::Editor::FEditor::UnregisterTabSpawners

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1313 · function

```
void Metasound::Editor::FEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 1313–1333

```
1315 Объявляет — using namespace Metasound::Editor;
1317 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
1319 Вызывает InTabManager->UnregisterTabSpawner(TabNamesPrivate::Analyzers)
1320 Вызывает InTabManager->UnregisterTabSpawner(TabNamesPrivate::GraphCanvas)
1321 Вызывает InTabManager->UnregisterTabSpawner(TabNamesPrivate::Details)
1322 Вызывает InTabManager->UnregisterTabSpawner(TabNamesPrivate::Members)
1323 Вызывает InTabManager->UnregisterTabSpawner(TabNamesPrivate::Pages)
1324 Вызывает InTabManager->UnregisterTabSpawner(TabNamesPrivate::Interfaces)
1325 Вызывает InTabManager->UnregisterTabSpawner(TabNamesPrivate::Find)
1327 Цикл — for (auto FactoryIt = DocTemplateTabSet.CreateConstIterator(); FactoryIt; ++FactoryIt)
1329   Объявляет — const FName TabId = FactoryIt.Value()->GetIdentifier();
1330   Вызывает InTabManager->UnregisterTabSpawner(TabId)
1332 Вызывает DocTemplateTabSet.Clear()
```

<a id="sym-676887"></a>

## Metasound::Editor::FEditor::IgnoreDocTemplateVisibilitySettings

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1335 · function

```
bool Metasound::Editor::FEditor::IgnoreDocTemplateVisibilitySettings()
```

AST · строки 1335–1338

```
1337 Возвращает AssetEditorPrivate::bIgnoreDocTemplateVisibilitySettings
```

<a id="sym-676888"></a>

## Metasound::Editor::FEditor::IsLiveAuditionEnabled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1340 · function

```
bool Metasound::Editor::FEditor::IsLiveAuditionEnabled()
```

AST · строки 1340–1343

```
1342 Возвращает AssetEditorPrivate::bEnableLiveAudition
```

<a id="sym-676889"></a>

## Metasound::Editor::FEditor::IsPlaying

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1345 · function

```
bool Metasound::Editor::FEditor::IsPlaying() const
```

AST · строки 1345–1362

```
1347 Если (UObject* MetaSound = GetMetasoundObject())
1349   Если (const UAudioComponent* PreviewComponent = GEditor->GetPreviewAudioComponent())
1351     Если (PreviewComponent->IsPlaying())
1353       Если (const USoundBase* Sound = PreviewComponent->Sound)
1355         Возвращает Sound->GetUniqueID() == MetaSound->GetUniqueID()
1361 Возвращает false
```

<a id="sym-676890"></a>

## Metasound::Editor::FEditor::~FEditor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1364 · function

```
Metasound::Editor::FEditor::~FEditor()
```

AST · строки 1364–1393

```
1366 Если (IsPlaying())
1368   Вызывает Stop()
1371 Вызывает GraphConnectionManager.Reset()
1372 Вызывает PagesView.Reset()
1373 Вызывает InterfacesView.Reset()
1374 Вызывает DestroyAnalyzers()
1376 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
1377 Вызывает LevelEditor.OnMapChanged().RemoveAll(this)
1379 Перебор — for (FBPIdWidgetDataPair& Pair : DocTemplateWidgetData)
1381   Если (UUserWidget* UserWidget = Pair.Value.Widget.Get())
1383     Если (UBlueprint* OwningBlueprint = UBlueprint::GetBlueprintFromClass(UserWidget->GetClass()))
1385       Вызывает OwningBlueprint->OnCompiled().RemoveAll(this)
1389 Вызывает DocTemplateWidgetData.Reset()
1391 Вызывает check(GEditor)
1392 Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-676891"></a>

## Metasound::Editor::FEditor::InitMetasoundEditor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1395 · function

```
void Metasound::Editor::FEditor::InitMetasoundEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

AST · строки 1395–1574

```
1397 Объявляет — using namespace Metasound::Frontend;
1398 Объявляет — using namespace Metasound::Engine;
1400 Вызывает check(ObjectToEdit)
1401 Вызывает checkf(IMetasoundUObjectRegistry::Get().IsRegisteredClass(ObjectToEdit), TEXT("Object passed in was not registered as a valid metasound interface!"))
1403 Объявляет — IMetasoundEditorModule& MetaSoundEditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
1404 Если (!MetaSoundEditorModule.IsRestrictedMode())
1406   Объявляет — IMetasoundEngineModule& MetaSoundEngineModule = FModuleManager::GetModuleChecked<IMetasoundEngineModule>("MetaSoundEngine");
1407   Вызывает MetaSoundEngineModule.PrimeAssetManager()
1411 Вызывает ObjectToEdit->SetFlags(RF_Transactional)
1416 Вызывает Builder.Reset(&Engine::FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(*ObjectToEdit))
1417 Записывает в DocListener значение MakeShared<FDocumentListener>(StaticCastSharedRef<FEditor>(AsShared()))
1418 Вызывает Builder->AddTransactionListener(DocListener->AsShared())
1421 Вызывает SAssignNew(PageStatsWidget, SPageStats) .Visibility(EVisibility::HitTestInvisible)
1424 Вызывает SAssignNew(RenderStatsWidget, SRenderStats) .Visibility(EVisibility::HitTestInvisible)
1427 Если (FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(ObjectToEdit))
1429   Объявляет — constexpr bool bForceNodeCreation = false;
1430   Вызывает FInputNodeTemplate::GetChecked().Inject(Builder->GetBuilder(), bForceNodeCreation)
1435   Вызывает MetaSoundAsset->GetModifyContext().SetForceRefreshViews()
1438 Вызывает GEditor->RegisterForUndo(this)
1440 Вызывает FGraphEditorCommands::Register()
1441 Вызывает FEditorCommands::Register()
1442 Вызывает BindGraphCommands()
1448 Объявляет — const bool bRestartSound = IsPlaying();
1449 Если (!bRestartSound)
1451   Вызывает FGraphBuilder::RegisterGraphWithFrontend(*ObjectToEdit)
1454 Вызывает RefreshEditorContext(*ObjectToEdit)
1455 Вызывает CreateInternalWidgets(*ObjectToEdit)
1457 Если (UMetaSoundSource* MetaSoundSource = Cast<UMetaSoundSource>(ObjectToEdit))
1459   Вызывает CreateAnalyzers(*MetaSoundSource)
1462 Объявляет — TSharedRef<FTabManager::FStack> DetailsStack = FTabManager::NewStack() ->SetSizeCoefficient(0.50f) ->SetHideTabWell(false) ->AddTab(TabNamesPrivate::Details, ETabState::OpenedTab) ->AddTab(TabNamesPrivate::Pages, ETabState::OpenedTab);
1468 Записывает в GraphCanvasTabStack значение FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->SetHideTabWell(true) ->SetExtensionId(TabNamesPrivate::GraphCanvas) ->AddTab(TabNamesPrivate::GraphCanvas, ETabState::OpenedTab)
1474 Перебор — for (const FBPIdWidgetDataPair& Pair : DocTemplateWidgetData)
1476   Вызывает GraphCanvasTabStack->AddTab(Pair.Value.TabInfo.TabName, ETabState::ClosedTab)
1479 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_MetasoundEditor_Layout_v17") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split(FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.15f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.25f) ->SetHideTabWell(false) ->AddTab(TabNamesPrivate::Members, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.1f) ->SetHideTabWell(true) ->AddTab(TabNamesPrivate::Interfaces, ETabState::OpenedTab) ) ->Split ( DetailsStack ) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.77f) ->SetOrientation(Orient_Vertical) ->Split ( GraphCanvasTabStack.ToSharedRef() ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->SetHideTabWell(true) ->AddTab(TabNamesPrivate::Find, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.08f) ->SetHideTabWell(true) ->AddTab(TabNamesPrivate::Analyzers, ETabState::OpenedTab) ) ) );
1538 Объявляет — constexpr bool bCreateDefaultStandaloneMenu = true;
1539 Объявляет — constexpr bool bCreateDefaultToolbar = true;
1540 Объявляет — constexpr bool bToolbarFocusable = false;
1541 Объявляет — constexpr bool bUseSmallToolbarIcons = true;
1543 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, TEXT("MetasoundEditorApp"), StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, ObjectToEdit, bToolbarFocusable, bUseSmallToolbarIcons)
1545 Вызывает ExtendToolbarInternal()
1546 Вызывает RegenerateMenusAndToolbars()
1548 Вызывает ReloadAllDocTemplateTabs()
1550 Вызывает NotifyDocumentVersioned()
1552 Если (bRestartSound)
1554   Вызывает Play()
1556 Иначе
1558   Объявляет — constexpr bool bIsPlaying = false;
1559   Вызывает UpdatePageInfo(bIsPlaying)
1560   Вызывает UpdateRenderInfo(bIsPlaying)
1563 Вызывает RefreshExecVisibility(Builder->GetConstBuilder().GetBuildPageID())
1565 Объявляет — FMetaSoundAssetManager& AssetManager = FMetaSoundAssetManager::GetChecked();
1566 Объявляет — const bool bAssetScanComplete = AssetManager.IsInitialAssetScanComplete();
1567 Объявляет — const int32 NumProcessingAssets = AssetManager.GetActiveAsyncLoadRequestCount();
1568 Если (!bAssetScanComplete || NumProcessingAssets > 0)
1570   Вызывает NotifyAssetLoadingInProgress(NumProcessingAssets)
1573 Вызывает UpdateEnabledTabs()
```

<a id="sym-676892"></a>

## Metasound::Editor::FEditor::GetMetasoundObject

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1576 · function

```
UObject * Metasound::Editor::FEditor::GetMetasoundObject() const
```

AST · строки 1576–1596

```
1578 Если (HasEditingObject())
1580   Возвращает GetEditingObject()
1586 Если (Builder.IsValid())
1588   Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder();
1589   Если (DocBuilder.IsValid())
1591     Возвращает &DocBuilder.CastDocumentObjectChecked<UObject>()
1595 Возвращает nullptr
```

<a id="sym-676893"></a>

## Metasound::Editor::FEditor::SetSelection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1598 · function

```
void Metasound::Editor::FEditor::SetSelection(const TArray<UObject * > & SelectedObjects,bool bInvokeTabOnSelectionSet)
```

AST · строки 1598–1635

```
1600 Если (GraphMembersMenu.IsValid())
1603   Если (SelectedObjects.Num() == 1)
1605     Если (UMetasoundEditorGraphMember* Member = Cast<UMetasoundEditorGraphMember>(SelectedObjects[0]))
1607       Объявляет — const FName ActionName = Member->GetMemberName();
1608       Вызывает GraphMembersMenu->SelectItemByName(ActionName, ESelectInfo::Direct, static_cast<int32>(Member->GetSectionID()))
1613 Если (MetasoundDetails.IsValid())
1615   Если (SelectedObjects.IsEmpty())
1617     Если (bInvokeTabOnSelectionSet && TabManager.IsValid())
1619       Если (ShowPageGraphDetails())
1621         Вызывает TabManager->TryInvokeTab(TabNamesPrivate::Pages)
1625   Иначе
1627     Вызывает MetasoundDetails->SetObjects(SelectedObjects)
1628     Вызывает MetasoundDetails->HideFilterArea(false)
1629     Если (bInvokeTabOnSelectionSet && TabManager.IsValid())
1631       Вызывает TabManager->TryInvokeTab(TabNamesPrivate::Details)
```

<a id="sym-676894"></a>

## Metasound::Editor::FEditor::ShowPageGraphDetails

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1637 · function

```
bool Metasound::Editor::FEditor::ShowPageGraphDetails() const
```

AST · строки 1637–1660

```
1639 Если (Builder.IsValid())
1641   Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetConstBuilder();
1642   Если (DocBuilder.IsValid())
1644     Объявляет — const FMetasoundFrontendDocument& Document = DocBuilder.GetConstDocumentChecked();
1645     Если (const FMetaSoundFrontendDocumentTemplate* DocTemplate = Document.Template.GetPtr())
1647       Если (!DocTemplate->GetEditorOptions().bPageGraphEditingEnabled)
1649         Возвращает false
1653     Объявляет — const bool bLastGraph = Document.RootGraph.GetConstGraphPages().Num() == 1;
1654     Объявляет — const bool bHasLocalPageValues = !bLastGraph && Document.RootGraph.FindConstGraph(Frontend::DefaultPageID) != nullptr;
1655     Возвращает Editor::IsPageGraphEditingEnabled(DocBuilder, bHasLocalPageValues)
1659 Возвращает false
```

<a id="sym-676895"></a>

## Metasound::Editor::FEditor::GetBoundsForSelectedNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1662 · function

```
bool Metasound::Editor::FEditor::GetBoundsForSelectedNodes(FSlateRect & Rect,float Padding)
```

Возвращает результат MetasoundGraphEditor->GetBoundsForSelectedNodes с аргументами Rect, Padding. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1662–1665

```
1664 Возвращает MetasoundGraphEditor->GetBoundsForSelectedNodes(Rect, Padding)
```

<a id="sym-676896"></a>

## Metasound::Editor::FEditor::GetToolkitFName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1667 · function

```
FName Metasound::Editor::FEditor::GetToolkitFName() const
```

AST · строки 1667–1670

```
1669 Возвращает FEditor::EditorName
```

<a id="sym-676897"></a>

## Metasound::Editor::FEditor::GetBaseToolkitName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1672 · function

```
FText Metasound::Editor::FEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "MetaSound Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1672–1675

```
1674 Возвращает LOCTEXT("AppLabel", "MetaSound Editor")
```

<a id="sym-676898"></a>

## Metasound::Editor::FEditor::GetWorldCentricTabPrefix

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1677 · function

```
FString Metasound::Editor::FEditor::GetWorldCentricTabPrefix() const
```

AST · строки 1677–1680

```
1679 Возвращает LOCTEXT("WorldCentricTabPrefix", "MetaSound ").ToString()
```

<a id="sym-676899"></a>

## Metasound::Editor::FEditor::GetWorldCentricTabColorScale

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1682 · function

```
FLinearColor Metasound::Editor::FEditor::GetWorldCentricTabColorScale() const
```

AST · строки 1682–1699

```
1684 Если (const ISlateStyle* MetaSoundStyle = FSlateStyleRegistry::FindSlateStyle("MetaSoundStyle"))
1686   Объявляет — UObject* MetaSound = GetMetasoundObject();
1687   Если (UMetaSoundSource* MetaSoundSource = Cast<UMetaSoundSource>(MetaSound))
1689     Возвращает MetaSoundStyle->GetColor("MetaSoundSource.Color")
1692   Если (UMetaSoundPatch* MetaSoundPatch = Cast<UMetaSoundPatch>(MetaSound))
1694     Возвращает MetaSoundStyle->GetColor("MetaSoundPatch.Color")
1698 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-676900"></a>

## Metasound::Editor::FEditor::GetDefaultTabIcon

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1701 · function

```
const FSlateBrush * Metasound::Editor::FEditor::GetDefaultTabIcon() const
```

AST · строки 1701–1736

```
1703 Объявляет — using namespace Frontend;
1705 Объявляет — FString IconName = TEXT("MetasoundEditor");
1706 Если (IsPlaying())
1708   Обновляет IconName операцией += с TEXT(".Play")
1710 Иначе
1712   Объявляет — UObject* MetaSound = GetMetasoundObject();
1713   Если (UMetaSoundSource* MetaSoundSource = Cast<UMetaSoundSource>(MetaSound))
1715     Обновляет IconName операцией += с TEXT(".MetasoundSource")
1717   Иначе
1717     Если (UMetaSoundPatch* MetaSoundPatch = Cast<UMetaSoundPatch>(MetaSound))
1719       Обновляет IconName операцией += с TEXT(".MetasoundPatch")
1722   Объявляет — TScriptInterface<const IMetaSoundDocumentInterface> DocInterface = MetaSound;
1723   Если (DocInterface.GetObject() != nullptr)
1725     Объявляет — const UStruct* Struct = DocInterface->GetConstDocument().Template.GetScriptStruct();
1726     Если (Struct && Struct->IsChildOf(FPresetTemplate::StaticStruct()))
1728       Обновляет IconName операцией += с TEXT(".Preset")
1732   Обновляет IconName операцией += с TEXT(".Icon")
1735 Возвращает &Style::GetSlateBrushSafe(FName(*IconName))
```

<a id="sym-676901"></a>

## Metasound::Editor::FEditor::GetDefaultTabColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1738 · function

```
FLinearColor Metasound::Editor::FEditor::GetDefaultTabColor() const
```

AST · строки 1738–1760

```
1740 Если (UObject* MetaSound = GetMetasoundObject())
1742   Если (IsPlaying())
1744     Если (const ISlateStyle* MetasoundStyle = FSlateStyleRegistry::FindSlateStyle("MetaSoundStyle"))
1746       Если (UMetaSoundSource* MetaSoundSource = Cast<UMetaSoundSource>(MetaSound))
1748         Возвращает MetasoundStyle->GetColor("MetaSoundSource.Color")
1751       Если (UMetaSoundPatch* MetaSoundPatch = Cast<UMetaSoundPatch>(MetaSound))
1753         Возвращает MetasoundStyle->GetColor("MetaSoundPatch.Color")
1759 Возвращает FAssetEditorToolkit::GetDefaultTabColor()
```

<a id="sym-676902"></a>

## Metasound::Editor::FEditor::GetEditorName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1762 · function

```
FName Metasound::Editor::FEditor::GetEditorName() const
```

AST · строки 1762–1765

```
1764 Возвращает FEditor::EditorName
```

<a id="sym-676903"></a>

## Metasound::Editor::FEditor::PostUndo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1767 · function

```
void Metasound::Editor::FEditor::PostUndo(bool bSuccess)
```

AST · строки 1767–1800

```
1769 Если (MetasoundGraphEditor.IsValid())
1771   Вызывает MetasoundGraphEditor->ClearSelectionSet()
1772   Вызывает MetasoundGraphEditor->NotifyGraphChanged()
1775 Вызывает FSlateApplication::Get().DismissAllMenus()
1778 Если (UToolMenus* ToolMenus = UToolMenus::Get())
1780   Вызывает ToolMenus->RefreshAllWidgets()
1784 Объявляет — bool bStopPlayback = !Builder.IsValid() || !PageStatsWidget.IsValid();
1785 Если (!bStopPlayback)
1787   Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetConstBuilder();
1788   Записывает в bStopPlayback значение DocBuilder.GetBuildPageID() != PageStatsWidget->GetDisplayedPageID()
1791 Вызывает SyncAuditionState()
1793 Если (bStopPlayback)
1795   Вызывает Stop()
1798 Вызывает UpdatePageInfo(IsPlaying())
1799 Записывает в bRefreshGraph значение true
```

<a id="sym-676904"></a>

## Metasound::Editor::FEditor::NotifyAssetLoadingInProgress

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1802 · function

```
void Metasound::Editor::FEditor::NotifyAssetLoadingInProgress(int32 NumProcessing)
```

AST · строки 1802–1836

```
1804 Если (MetasoundGraphEditor.IsValid())
1806   Объявляет — const FText CloseNotificationText = LOCTEXT("MetaSoundScanInProgressNotificationButtonText", "Close");
1808   Объявляет — FSimpleDelegate OnCloseNotification = FSimpleDelegate::CreateLambda([this]() { if (LoadingNotificationPtr) { LoadingNotificationPtr->Fadeout(); LoadingNotificationPtr.Reset(); } });
1817   Объявляет — const FText InitialText = NumProcessing > 0 ? FText::Format(AssetEditorPrivate::LoadingAssetsFormat, NumProcessing) : LOCTEXT("AssetScanOrTagRetrievelInProgress", "Waiting for Asset Scan/AssetTag Registration to Finish...");
1821   Объявляет — FNotificationInfo Info(InitialText);
1822   Записывает в Info.SubText значение LOCTEXT("MetaSoundScanInProgressNotificationSubText", "Class selector results may be incomplete")
1823   Записывает в Info.bUseThrobber значение true
1824   Записывает в Info.bFireAndForget значение false
1825   Записывает в Info.bUseSuccessFailIcons значение false
1826   Записывает в Info.FadeOutDuration значение 1.0f
1827   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(CloseNotificationText, FText(), OnCloseNotification))
1829   Записывает в LoadingNotificationPtr значение MetasoundGraphEditor->AddNotification(Info)
1830   Если (LoadingNotificationPtr.IsValid())
1832     Вызывает LoadingNotificationPtr->SetVisibility(EVisibility::Visible)
1833     Вызывает LoadingNotificationPtr->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-676905"></a>

## Metasound::Editor::FEditor::NotifyAssetLoadingInProgress::__anone2013e000d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1809 · function

```
Metasound::Editor::FEditor::NotifyAssetLoadingInProgress::__anone2013e000d02()
```

Лямбда AST · строки 1809–1815

```
1808 Захват лямбды — [this]
1810 Если (LoadingNotificationPtr)
1812   Вызывает LoadingNotificationPtr->Fadeout()
1813   Вызывает LoadingNotificationPtr.Reset()
```

<a id="sym-676906"></a>

## Metasound::Editor::FEditor::NotifyAssetLoadingComplete

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1838 · function

```
void Metasound::Editor::FEditor::NotifyAssetLoadingComplete()
```

AST · строки 1838–1856

```
1840 Если (MetasoundGraphEditor.IsValid())
1842   Если (LoadingNotificationPtr.IsValid())
1844     Вызывает LoadingNotificationPtr->Fadeout()
1845     Вызывает LoadingNotificationPtr.Reset()
1848   Объявляет — FNotificationInfo Info(LOCTEXT("MetaSoundScanInProgressNotification", "MetaSound Asset Registration Complete"));
1849   Записывает в Info.bFireAndForget значение true
1850   Записывает в Info.bUseSuccessFailIcons значение true
1851   Записывает в Info.ExpireDuration значение 3.0f
1852   Записывает в Info.FadeOutDuration значение 1.0f
1854   Вызывает MetasoundGraphEditor->AddNotification(Info, true /* bSuccess */)
```

<a id="sym-676907"></a>

## Metasound::Editor::FEditor::NotifyDocumentVersioned

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1858 · function

```
void Metasound::Editor::FEditor::NotifyDocumentVersioned()
```

AST · строки 1858–1887

```
1860 Если (MetasoundGraphEditor.IsValid())
1862   Объявляет — UMetasoundEditorGraph& MetaSoundGraph = GetMetaSoundGraphChecked();
1863   Объявляет — UObject* MetaSoundObject = GetMetasoundObject();
1864   Если (FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(MetaSoundObject))
1866     Если (MetaSoundAsset->GetVersionedOnLoad())
1868       Вызывает MetaSoundAsset->ClearVersionedOnLoad()
1870       Объявляет — TScriptInterface<IMetaSoundDocumentInterface> DocInterface = MetaSoundAsset->GetOwningAsset();
1871       Вызывает check(DocInterface.GetObject())
1873       Объявляет — const FString VersionString = DocInterface->GetConstDocument().Metadata.Version.Number.ToString();
1874       Объявляет — FText Msg = FText::Format(LOCTEXT("MetaSoundDocumentVersioned", "Document data migrated, interfaces updated, and/or properties versioned on " "load. (Current document version: '{0}'). See log for more details."), FText::FromString(VersionString));
1877       Объявляет — FNotificationInfo Info(Msg);
1878       Записывает в Info.bFireAndForget значение true
1879       Записывает в Info.bUseSuccessFailIcons значение false
1880       Записывает в Info.ExpireDuration значение 5.0f
1882       Вызывает MetasoundGraphEditor->AddNotification(Info, false /* bSuccess */)
1883       Вызывает MetaSoundObject->MarkPackageDirty()
```

<a id="sym-676908"></a>

## Metasound::Editor::FEditor::NotifyNodePasteFailure_MultipleVariableSetters

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1889 · function

```
void Metasound::Editor::FEditor::NotifyNodePasteFailure_MultipleVariableSetters()
```

AST · строки 1889–1897

```
1891 Объявляет — FNotificationInfo Info(LOCTEXT("NodePasteFailed_MultipleVariableSetters", "Node(s) not pasted: Only one variable setter node possible per graph."));
1892 Записывает в Info.bFireAndForget значение true
1893 Записывает в Info.bUseSuccessFailIcons значение false
1894 Записывает в Info.ExpireDuration значение 5.0f
1896 Вызывает MetasoundGraphEditor->AddNotification(Info, false /* bSuccess */)
```

<a id="sym-676909"></a>

## Metasound::Editor::FEditor::NotifyNodePasteFailure_MultipleOutputs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1899 · function

```
void Metasound::Editor::FEditor::NotifyNodePasteFailure_MultipleOutputs()
```

AST · строки 1899–1907

```
1901 Объявляет — FNotificationInfo Info(LOCTEXT("NodePasteFailed_MultipleOutputs", "Node(s) not pasted: Only one output node possible per graph."));
1902 Записывает в Info.bFireAndForget значение true
1903 Записывает в Info.bUseSuccessFailIcons значение false
1904 Записывает в Info.ExpireDuration значение 5.0f
1906 Вызывает MetasoundGraphEditor->AddNotification(Info, false /* bSuccess */)
```

<a id="sym-676910"></a>

## Metasound::Editor::FEditor::NotifyNodePasteFailure_ReferenceLoop

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1909 · function

```
void Metasound::Editor::FEditor::NotifyNodePasteFailure_ReferenceLoop()
```

AST · строки 1909–1917

```
1911 Объявляет — FNotificationInfo Info(LOCTEXT("NodePasteFailed_ReferenceLoop", "Node(s) not pasted: Nodes would create asset reference cycle."));
1912 Записывает в Info.bFireAndForget значение true
1913 Записывает в Info.bUseSuccessFailIcons значение false
1914 Записывает в Info.ExpireDuration значение 5.0f
1916 Вызывает MetasoundGraphEditor->AddNotification(Info, false /* bSuccess */)
```

<a id="sym-676911"></a>

## Metasound::Editor::FEditor::NotifyPostChange

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1919 · function

```
void Metasound::Editor::FEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 1919–1934

```
1921 Если (MetasoundGraphEditor.IsValid() && PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
1926   Если (UObject* MetaSound = GetMetasoundObject())
1928     Если (FMetasoundAssetBase* Asset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(MetaSound))
1930       Вызывает Asset->GetModifyContext().SetDocumentModified()
```

<a id="sym-676912"></a>

## Metasound::Editor::FEditor::CreateInternalWidgets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1936 · function

```
void Metasound::Editor::FEditor::CreateInternalWidgets(UObject & MetaSound)
```

AST · строки 1936–2017

```
1938 Вызывает CreateGraphEditorWidget(MetaSound)
1940 Объявляет — FDetailsViewArgs Args;
1941 Записывает в Args.bHideSelectionTip значение true
1942 Записывает в Args.NotifyHook значение this
1944 Вызывает SAssignNew(GraphMembersMenu, SGraphActionMenu, false) .AlphaSortItems(true) .AutoExpandActionMenu(true) .OnActionDoubleClicked(this, &FEditor::OnMemberActionDoubleClicked) .OnActionDragged(this, &FEditor::OnActionDragged) .OnActionMatchesName(this, &FEditor::HandleActionMatchesName) .OnActionSelected(this, &FEditor::OnActionSelected) .OnCollectAllActions(this, &FEditor::CollectAllActions) .OnCollectStaticSections(this, &FEditor::CollectStaticSections) .OnContextMenuOpening(this, &FEditor::OnContextMenuOpening) .OnCreateWidgetForAction(this, &FEditor::OnCreateWidgetForAction) .OnCanRenameSelectedAction(this, &FEditor::CanRenameOnActionNode) .OnGetFilterText(this, &FEditor::GetFilterText) .OnGetSectionTitle(this, &FEditor::OnGetSectionTitle) .OnGetSectionWidget(this, &FEditor::OnGetMenuSectionWidget) .OnCreateCustomRowExpander_Lambda([](const FCustomExpanderData& InCustomExpanderData) { return SNew(SMetasoundActionMenuExpanderArrow, InCustomExpanderData); }) .UseSectionStyling(true)
1965 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
1966 Записывает в MetasoundDetails значение PropertyModule.CreateDetailView(Args)
1967 Вызывает MetasoundDetails->SetExtensionHandler(MakeShared<FMetaSoundNodeExtensionHandler>())
1973 Объявляет — constexpr bool bInvokeTabOnSelectionSet = false;
1974 Вызывает SetSelection({ &MetaSound }, bInvokeTabOnSelectionSet)
1975 Записывает в InterfacesDetails значение PropertyModule.CreateDetailView(Args)
1976 Если (InterfacesDetails.IsValid())
1978   Записывает в InterfacesView значение TStrongObjectPtr(NewObject<UMetasoundInterfacesView>())
1979   Вызывает InterfacesView->SetMetasound(&MetaSound)
1980   Объявляет — const TArray<UObject*> InterfacesViewObj{ InterfacesView.Get() };
1982   Вызывает InterfacesDetails->SetObjects(InterfacesViewObj)
1983   Вызывает InterfacesDetails->HideFilterArea(true)
1986 Записывает в PagesDetails значение PropertyModule.CreateDetailView(Args)
1987 Если (PagesDetails.IsValid())
1989   Записывает в PagesView значение TStrongObjectPtr(NewObject<UMetasoundPagesView>())
1990   Вызывает PagesView->SetMetasound(&MetaSound)
1991   Объявляет — const TArray<UObject*> PagesViewObj{ PagesView.Get() };
1993   Вызывает PagesDetails->SetObjects(PagesViewObj)
1994   Вызывает PagesDetails->HideFilterArea(true)
1996   Объявляет — TAttribute<bool> EnabledAttr = TAttribute<bool>::CreateSPLambda(AsShared(), [this]() { return ShowPageGraphDetails(); });
2000   Объявляет — TAttribute<EVisibility> VisibilityAttr = TAttribute<EVisibility>::CreateSPLambda(AsShared(), [this]() { return ShowPageGraphDetails() ? EVisibility::Visible : EVisibility::Hidden; });
2004   Вызывает PagesDetails->SetEnabled(EnabledAttr)
2005   Вызывает PagesDetails->SetVisibility(VisibilityAttr)
2008 Если (Builder.IsValid() && !Builder->GetConstBuilder().GetIsGraphEditable())
2010   Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
2011   Вызывает LevelEditor.OnMapChanged().AddSP(this, &FEditor::ChangeDocTemplateWidgetWorld)
2014 Записывает в Palette значение SNew(SMetasoundPalette)
2016 Записывает в FindWidget значение SNew(SFindInMetasound, SharedThis(this))
```

<a id="sym-676913"></a>

## Metasound::Editor::FEditor::CreateInternalWidgets::__anone2013e000e02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1960 · function

```
Metasound::Editor::FEditor::CreateInternalWidgets::__anone2013e000e02(const FCustomExpanderData& InCustomExpanderData)
```

Лямбда AST · строки 1960–1962

```
1959 Захват лямбды — []
1961 Возвращает SNew(SMetasoundActionMenuExpanderArrow, InCustomExpanderData)
```

<a id="sym-676914"></a>

## Metasound::Editor::FEditor::CreateInternalWidgets::__anone2013e000f02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 1997 · function

```
Metasound::Editor::FEditor::CreateInternalWidgets::__anone2013e000f02()
```

Лямбда AST · строки 1997–1999

```
1996 Захват лямбды — [this]
1998 Возвращает ShowPageGraphDetails()
```

<a id="sym-676915"></a>

## Metasound::Editor::FEditor::CreateInternalWidgets::__anone2013e001002

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2001 · function

```
Metasound::Editor::FEditor::CreateInternalWidgets::__anone2013e001002()
```

Лямбда AST · строки 2001–2003

```
2000 Захват лямбды — [this]
2002 Возвращает ShowPageGraphDetails() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-676916"></a>

## Metasound::Editor::FEditor::CanRenameOnActionNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2020 · function

```
bool Metasound::Editor::FEditor::CanRenameOnActionNode(TWeakPtr<FGraphActionNode> InSelectedNode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2020–2023

```
2022 Возвращает false
```

<a id="sym-676917"></a>

## Metasound::Editor::FEditor::CreateAnalyzers

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2025 · function

```
void Metasound::Editor::FEditor::CreateAnalyzers(UMetaSoundSource & MetaSoundSource)
```

AST · строки 2025–2050

```
2027 Если (!AnalyzerRack.IsValid())
2029   Объявляет — using namespace AudioWidgets;
2032   Объявляет — const FAudioAnalyzerRack::FRackConstructParams Params { .TabManagerLayoutName = TEXT("MetasoundEditor_FAudioAnalyzerRack_v0"), .StyleSet = FSlateStyleRegistry::FindSlateStyle("MetaSoundStyle"), .EditorSettingsClass = UMetasoundEditorSettings::StaticClass(), };
2038   Записывает в AnalyzerRack значение MakeShared<FAudioAnalyzerRack>(Params)
2041 Если (ensure(GEditor))
2044   Вызывает AnalyzerRack->Init(MetaSoundSource.NumChannels, GEditor->GetMainAudioDeviceID())
2046 Иначе
2048   Вызывает AnalyzerRack->DestroyAnalyzers()
```

<a id="sym-676918"></a>

## Metasound::Editor::FEditor::ReloadAllDocTemplateTabs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2052 · function

```
void Metasound::Editor::FEditor::ReloadAllDocTemplateTabs()
```

AST · строки 2052–2113

```
2054 Объявляет — using namespace Frontend;
2056 Если (TabManager.IsValid())
2058   Цикл — for (auto FactoryIt = DocTemplateTabSet.CreateConstIterator(); FactoryIt; ++FactoryIt)
2060     Объявляет — const FName TabId = FactoryIt.Value()->GetIdentifier();
2061     Если (TSharedPtr<SDockTab> Tab = TabManager->FindExistingLiveTab(TabId))
2063       Вызывает Tab->RequestCloseTab()
2065     Вызывает TabManager->UnregisterTabSpawner(TabId)
2069 Вызывает DocTemplateTabSet.Clear()
2071 Перебор — for (TPair<FBlueprintId, FUserWidgetData>& WidgetData : DocTemplateWidgetData)
2073   Если (UUserWidget* Widget = WidgetData.Value.Widget.Get())
2075     Если (UBlueprint* OwningBlueprint = UBlueprint::GetBlueprintFromClass(Widget->GetClass()))
2077       Вызывает OwningBlueprint->OnCompiled().RemoveAll(this)
2081 Вызывает DocTemplateWidgetData.Reset()
2083 Вызывает RebuildDocTemplateUserWidgets()
2085 Объявляет — TMap<FName, FSlateIcon> TabIcons;
2086 Перебор — for (const FBPIdWidgetDataPair& Pair : DocTemplateWidgetData)
2088   Объявляет — const FName TabName = Pair.Value.TabInfo.TabName;
2089   Объявляет — FNameBuilder FactoryName(TabNamesPrivate::DocTemplateWidgets_Factory);
2090   Если (!TabName.IsNone())
2092     Вызывает FactoryName.Appendf(TEXT("_%s"), *TabName.ToString())
2094   Вызывает DocTemplateTabSet.RegisterFactory(MakeShared<FTemplateWidgetSummoner>(*FactoryName, Pair.Key, AsShared()))
2095   Вызывает TabIcons.Add(TabName, FSlateIcon(Pair.Value.TabInfo.StyleName, Pair.Value.TabInfo.TabIcon))
2098 Если (TabManager.IsValid())
2100   Цикл — for (auto FactoryIt = DocTemplateTabSet.CreateConstIterator(); FactoryIt; ++FactoryIt)
2102     Объявляет — FTabSpawnerEntry& SpawnerEntry = FactoryIt.Value()->RegisterTabSpawner(TabManager.ToSharedRef(), nullptr) .SetGroup(WorkspaceMenuCategory.ToSharedRef());
2105     Объявляет — const FName TabId = FactoryIt.Value()->GetIdentifier();
2106     Если (const FSlateIcon* TabIcon = TabIcons.Find(TabId))
2108       Вызывает SpawnerEntry.SetIcon(*TabIcon)
```

<a id="sym-676919"></a>

## Metasound::Editor::FEditor::RebuildDocTemplateUserWidgets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2115 · function

```
void Metasound::Editor::FEditor::RebuildDocTemplateUserWidgets(const FGuid & TargetBlueprintId)
```

AST · строки 2115–2205

```
2117 Объявляет — using namespace AssetEditorPrivate;
2118 Объявляет — using namespace Frontend;
2120 Объявляет — UMetaSoundBuilderBase* BuilderBase = Builder.Get();
2121 Если (!BuilderBase)
2123   Завершает вызов без значения
2126 Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = BuilderBase->GetConstBuilder();
2127 Если (!DocBuilder.IsValid())
2129   Завершает вызов без значения
2132 Объявляет — TConstStructView<FMetaSoundTemplate> DocTemplate = DocBuilder.GetConstDocumentTemplate();
2133 Если (!DocTemplate.IsValid() || !DocTemplate.GetPtr()->GetEditorOptions().bCustomTabEnabled)
2135   Завершает вызов без значения
2138 Если (!GEditor || !GEngine)
2140   Завершает вызов без значения
2143 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
2144 Объявляет — UAudioWidgetSubsystem* WidgetSubsystem = GEngine->GetEngineSubsystem<UAudioWidgetSubsystem>();
2145 Если (!World || !WidgetSubsystem)
2147   Завершает вызов без значения
2151 Если (TFunction<bool(UUserWidget*)> PresetFilterFunction = GetPresetWidgetFilterFunction(DocBuilder); PresetFilterFunction.IsSet())
2153   Объявляет — TFunction<FMetaSoundTemplateWidgetTabInfo(UUserWidget*)> OnPresetConstruct = [&DocTemplate, &BuilderBase, &TargetBlueprintId](UUserWidget* UserWidget) { IMetaSoundPresetWidgetInterface::Execute_OnConstructed(UserWidget, BuilderBase); FMetaSoundTemplateWidgetTabInfo TabInfo; IMetaSoundPresetWidgetInterface::Execute_OnInitializingTab(UserWidget, TabInfo); return TabInfo; };
2161   Вызывает RebuildUserWidgets(*World, *WidgetSubsystem, UMetaSoundPresetWidgetInterface::StaticClass(), MoveTemp(PresetFilterFunction), MoveTemp(OnPresetConstruct), TargetBlueprintId)
2166   Завершает вызов без значения
2169 Объявляет — TFunction<bool(UUserWidget*)> DocTemplateFilterFunction = [&DocTemplate, BuilderBase](UUserWidget* UserWidget) { bool bIsSupportedTemplate = true; if (const UScriptStruct* ScriptStruct = DocTemplate.GetScriptStruct()) { IMetaSoundTemplateWidgetInterface::Execute_IsSupportedTemplate( UserWidget, ScriptStruct->GetFName(), BuilderBase, bIsSupportedTemplate); } return bIsSupportedTemplate; };
2183 Объявляет — TFunction<FMetaSoundTemplateWidgetTabInfo(UUserWidget*)> OnDocTemplateTabConstruct = [&DocTemplate, BuilderBase](UUserWidget* UserWidget) { TScriptInterface<IMetaSoundTemplateWidgetInterface> WidgetInterface(UserWidget); if (ensure(WidgetInterface.GetObject())) { IMetaSoundTemplateWidgetInterface::Execute_OnBuilderSet(UserWidget, BuilderBase); } TSubclassOf<UMetaSoundTemplateViewModelBase> VMClass; IMetaSoundTemplateWidgetInterface::Execute_OnInitializingViewModel(UserWidget, VMClass); UMetaSoundTemplateViewModelBase::ConstructWidgetViewModel(UserWidget, *BuilderBase, DocTemplate, VMClass); FMetaSoundTemplateWidgetTabInfo TabInfo; IMetaSoundTemplateWidgetInterface::Execute_OnInitializingTab(UserWidget, TabInfo); return TabInfo; };
2200 Вызывает RebuildUserWidgets(*World, *WidgetSubsystem, UMetaSoundTemplateWidgetInterface::StaticClass(), MoveTemp(DocTemplateFilterFunction), MoveTemp(OnDocTemplateTabConstruct), TargetBlueprintId)
```

<a id="sym-676920"></a>

## Metasound::Editor::FEditor::RebuildDocTemplateUserWidgets::__anone2013e001102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2154 · function

```
Metasound::Editor::FEditor::RebuildDocTemplateUserWidgets::__anone2013e001102(UUserWidget* UserWidget)
```

Лямбда AST · строки 2154–2160

```
2153 Захват лямбды — [&DocTemplate, &BuilderBase, &TargetBlueprintId]
2155 Вызывает IMetaSoundPresetWidgetInterface::Execute_OnConstructed(UserWidget, BuilderBase)
2157 Объявляет — FMetaSoundTemplateWidgetTabInfo TabInfo;
2158 Вызывает IMetaSoundPresetWidgetInterface::Execute_OnInitializingTab(UserWidget, TabInfo)
2159 Возвращает TabInfo
```

<a id="sym-676921"></a>

## Metasound::Editor::FEditor::RebuildDocTemplateUserWidgets::__anone2013e001202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2170 · function

```
Metasound::Editor::FEditor::RebuildDocTemplateUserWidgets::__anone2013e001202(UUserWidget* UserWidget)
```

Лямбда AST · строки 2170–2181

```
2169 Захват лямбды — [&DocTemplate, BuilderBase]
2171 Объявляет — bool bIsSupportedTemplate = true;
2172 Если (const UScriptStruct* ScriptStruct = DocTemplate.GetScriptStruct())
2174   Вызывает IMetaSoundTemplateWidgetInterface::Execute_IsSupportedTemplate( UserWidget, ScriptStruct->GetFName(), BuilderBase, bIsSupportedTemplate)
2180 Возвращает bIsSupportedTemplate
```

<a id="sym-676922"></a>

## Metasound::Editor::FEditor::RebuildDocTemplateUserWidgets::__anone2013e001302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2184 · function

```
Metasound::Editor::FEditor::RebuildDocTemplateUserWidgets::__anone2013e001302(UUserWidget* UserWidget)
```

Лямбда AST · строки 2184–2198

```
2183 Захват лямбды — [&DocTemplate, BuilderBase]
2185 Объявляет — TScriptInterface<IMetaSoundTemplateWidgetInterface> WidgetInterface(UserWidget);
2186 Если (ensure(WidgetInterface.GetObject()))
2188   Вызывает IMetaSoundTemplateWidgetInterface::Execute_OnBuilderSet(UserWidget, BuilderBase)
2191 Объявляет — TSubclassOf<UMetaSoundTemplateViewModelBase> VMClass;
2192 Вызывает IMetaSoundTemplateWidgetInterface::Execute_OnInitializingViewModel(UserWidget, VMClass)
2193 Вызывает UMetaSoundTemplateViewModelBase::ConstructWidgetViewModel(UserWidget, *BuilderBase, DocTemplate, VMClass)
2195 Объявляет — FMetaSoundTemplateWidgetTabInfo TabInfo;
2196 Вызывает IMetaSoundTemplateWidgetInterface::Execute_OnInitializingTab(UserWidget, TabInfo)
2197 Возвращает TabInfo
```

<a id="sym-676923"></a>

## Metasound::Editor::FEditor::OnDocTemplateWidgetBlueprintCompiled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2207 · function

```
void Metasound::Editor::FEditor::OnDocTemplateWidgetBlueprintCompiled(UBlueprint * Blueprint)
```

AST · строки 2207–2241

```
2209 Объявляет — using namespace AssetEditorPrivate;
2211 Если (Blueprint)
2213   Объявляет — const FGuid BlueprintId = Blueprint->GetBlueprintGuid();
2214   Если (const FUserWidgetData* WidgetData = DocTemplateWidgetData.Find(BlueprintId))
2216     Если (TabManager.IsValid())
2218       Если (TSharedPtr<SDockTab> DockTab = TabManager->FindExistingLiveTab(WidgetData->TabInfo.TabName))
2220         Вызывает DockTab->SetContent(SNullWidget::NullWidget)
2225   Вызывает RebuildDocTemplateUserWidgets(BlueprintId)
2227   Если (const FUserWidgetData* WidgetData = DocTemplateWidgetData.Find(BlueprintId))
2229     Если (TabManager.IsValid())
2231       Если (TSharedPtr<SDockTab> DockTab = TabManager->FindExistingLiveTab(WidgetData->TabInfo.TabName))
2233         Если (UUserWidget* UserWidget = WidgetData->Widget.Get())
2235           Вызывает DockTab->SetContent(UserWidget->TakeWidget())
```

<a id="sym-676924"></a>

## Metasound::Editor::FEditor::ChangeDocTemplateWidgetWorld

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2243 · function

```
void Metasound::Editor::FEditor::ChangeDocTemplateWidgetWorld(UWorld * World,EMapChangeType MapChangeType)
```

AST · строки 2243–2273

```
2245 Выбор ветви — switch (MapChangeType)
2247   Ветка EMapChangeType::TearDownWorld
2251     Перебор — for (FBPIdWidgetDataPair& Pair : DocTemplateWidgetData)
2253       Объявляет — UUserWidget* DocTemplateWidget = Pair.Value.Widget.Get();
2254       Если (DocTemplateWidget && World == DocTemplateWidget->GetWorld())
2256         Вызывает DocTemplateWidget->Rename(nullptr, GetTransientPackage())
2260     Выходит из ближайшего цикла или switch — break;
2262   Ветка EMapChangeType::LoadMap
2263   Ветка EMapChangeType::NewMap
2265     Вызывает ReloadAllDocTemplateTabs()
2267     Выходит из ближайшего цикла или switch — break;
2269   Ветка EMapChangeType::SaveMap
2270   Ветка default
2271     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-676925"></a>

## Metasound::Editor::FEditor::CreateAuditionMenuOptions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2275 · function

```
TSharedRef<SWidget> Metasound::Editor::FEditor::CreateAuditionMenuOptions()
```

AST · строки 2275–2288

```
2277 Объявляет — TSharedPtr<FUICommandList> Commands = MakeShared<FUICommandList>();
2278 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = false;
2279 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, Commands);
2280 Вызывает CreateAuditionPageSubMenuOptions(MenuBuilder)
2281 Объявляет — TSharedRef<SWidget> MenuWidget = MenuBuilder.MakeWidget();
2282 Объявляет — TWeakObjectPtr<UMetaSoundBuilderBase> WeakBuilderPtr(Builder.Get());
2283 Вызывает MenuWidget->SetVisibility(TAttribute<EVisibility>::Create([WeakBuilderPtr]() { return IsPageAuditioningEnabled() ? EVisibility::Visible : EVisibility::Collapsed; }))
2287 Возвращает MenuWidget
```

<a id="sym-676926"></a>

## Metasound::Editor::FEditor::CreateAuditionMenuOptions::__anone2013e001402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2284 · function

```
Metasound::Editor::FEditor::CreateAuditionMenuOptions::__anone2013e001402()
```

Лямбда AST · строки 2284–2286

```
2283 Захват лямбды — [WeakBuilderPtr]
2285 Возвращает IsPageAuditioningEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-676927"></a>

## Metasound::Editor::FEditor::CreateTemplateMenuOptions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2290 · function

```
TSharedRef<SWidget> Metasound::Editor::FEditor::CreateTemplateMenuOptions()
```

AST · строки 2290–2299

```
2292 Объявляет — TSharedPtr<FUICommandList> Commands = MakeShared<FUICommandList>();
2293 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
2294 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, Commands);
2295 Вызывает CreateTemplateSubMenuOptions(MenuBuilder)
2296 Объявляет — TSharedRef<SWidget> MenuWidget = MenuBuilder.MakeWidget();
2297 Объявляет — TWeakObjectPtr<UMetaSoundBuilderBase> WeakBuilderPtr(Builder.Get());
2298 Возвращает MenuWidget
```

<a id="sym-676928"></a>

## Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2301 · function

```
void Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions(FMenuBuilder & MenuBuilder)
```

AST · строки 2301–2517

```
2303 Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
2304 Если (!Settings)
2306   Завершает вызов без значения
2309 Вызывает MenuBuilder.BeginSection("SetAuditionPlatformSectionHeader", LOCTEXT("AuditionPlatformSectionName", "Audition Platform"))
2311 Объявляет — auto CreatePlatformEntry = [this, &MenuBuilder](FName PlatformName, const FText& PlatformText, const FText& Tooltip) { FUIAction SetPlatformAction; SetPlatformAction.ExecuteAction = FExecuteAction::CreateLambda([this, PlatformName]() { if (UMetasoundEditorSettings* EditorSettings = GetMutableDefault<UMetasoundEditorSettings>()) { EditorSettings->SetAuditionPlatform(PlatformName); Stop(); SyncAuditionState(); } }); SetPlatformAction.GetActionCheckState = FGetActionCheckState::CreateLambda([this, PlatformName]() { if (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>()) { if (EditorSettings->GetAuditionPlatform() == PlatformName) { return ECheckBoxState::Checked; } } return ECheckBoxState::Unchecked; }); MenuBuilder.AddMenuEntry(PlatformText, Tooltip, FSlateIcon(), SetPlatformAction, { }, EUserInterfaceActionType::RadioButton); };
2339 Объявляет — TArray<FName> AuditionPlatforms = UMetasoundEditorSettings::GetAuditionPlatformNames();
2342 Если (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>())
2344   Вызывает AuditionPlatforms.AddUnique(EditorSettings->GetAuditionPlatform())
2347 Перебор — for (const FName& PlatformName : AuditionPlatforms)
2349   Объявляет — const FText PlatformText = FText::FromName(PlatformName);
2350   Объявляет — FText Tooltip;
2351   Если (PlatformName == UMetasoundEditorSettings::DefaultAuditionPlatform)
2353     Записывает в Tooltip значение LOCTEXT("SetDefaultPlatformToolTip", "Sets the page audition platform to 'Default', which follows target/cook settings for unspecified platforms.")
2355   Иначе
2355     Если (PlatformName == UMetasoundEditorSettings::EditorAuditionPlatform)
2357       Записывает в Tooltip значение LOCTEXT("SetEditorPlatformToolTip", "Sets the page audition platform to 'Editor', which ignores any explicit target/cook settings.")
2359     Иначе
2361       Записывает в Tooltip значение FText::Format(LOCTEXT("SetAuditionPlatformToolTip", "Sets the page audition platform to '{0}'."), PlatformText)
2364   Вызывает CreatePlatformEntry(PlatformName, PlatformText, Tooltip)
2367 Вызывает MenuBuilder.EndSection()
2369 Вызывает MenuBuilder.BeginSection("SetAuditionPageSectionHeader", LOCTEXT("SetAuditionPageDescription", "Audition Page"))
2371 Объявляет — TSharedRef<FEditor> ThisShared = StaticCastSharedRef<FEditor>(AsShared());
2372 Объявляет — const FText FocusPageTooltip = LOCTEXT("EnableAuditionFocusPageTooltip", "Synchronizes audition page to currently focused graph page.\r\n" "If focused graph page is non-targetable for the selected audition\r\n" "platform, will issue warning behavior is not reflected at runtime\r\n" "(see 'MetaSound Editor' user settings).");
2377 Вызывает MenuBuilder.AddWidget( SNew(SCheckBox) .OnCheckStateChanged_Lambda([EditorPtr = TWeakPtr<FEditor>(ThisShared)](ECheckBoxState State) { TSharedPtr<FEditor> ThisEditor = EditorPtr.Pin(); if (!ThisEditor.IsValid()) { return; } if (UMetasoundEditorSettings* EdSettings = GetMutableDefault<UMetasoundEditorSettings>()) { switch (State) { case ECheckBoxState::Checked: { EdSettings->SetAuditionPageMode(EAuditionPageMode::Focused); ThisEditor->Stop(); ThisEditor->SyncAuditionState(); break; } case ECheckBoxState::Unchecked: case ECheckBoxState::Undetermined: default: { EdSettings->SetAuditionPageMode(EAuditionPageMode::User); } break; } } }) .IsChecked_Lambda([]() { if (const UMetasoundEditorSettings* EdSettings = GetDefault<UMetasoundEditorSettings>()) { if (EdSettings->GetAuditionPageMode() == EAuditionPageMode::Focused) { return ECheckBoxState::Checked; } } return ECheckBoxState::Unchecked; }) .ToolTipText(FocusPageTooltip), LOCTEXT("EnableAuditionAndFocusGraphPageSync", "Sync With Graph Page"), true, true, FocusPageTooltip )
2427 Объявляет — auto TryAddPageEntry = [EditorPtr = TWeakPtr<FEditor>(ThisShared), &MenuBuilder](const FMetaSoundPageSettings& PageSettings) { const FName AuditionPage = PageSettings.Name; const FText PageText = FText::FromName(PageSettings.Name); FUIAction SetTargetPageAction; SetTargetPageAction.ExecuteAction = FExecuteAction::CreateLambda([EditorPtr, AuditionPage]() { if (UMetasoundEditorSettings* EditorSettings = GetMutableDefault<UMetasoundEditorSettings>()) { if (EditorSettings->GetAuditionPage() != AuditionPage) { EditorSettings->SetAuditionPage(AuditionPage); if (TSharedPtr<FEditor> ThisEditor = EditorPtr.Pin()) { ThisEditor->Stop(); ThisEditor->SyncAuditionState(); } } } }); SetTargetPageAction.GetActionCheckState = FGetActionCheckState::CreateLambda([AuditionPage]() { if (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>()) { if (EditorSettings->GetAuditionPage() == AuditionPage) { return ECheckBoxState::Checked; } } return ECheckBoxState::Unchecked; }); SetTargetPageAction.CanExecuteAction = FCanExecuteAction::CreateLambda([AuditionPage]() { if (const UMetasoundEditorSettings* EdSettings = GetDefault<UMetasoundEditorSettings>()) { return EdSettings->GetAuditionPageMode() == EAuditionPageMode::User; } if (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>()) { return Settings->FindPageSettings(AuditionPage) != nullptr; } return false; }); TAttribute<FText> TooltipAttribute = TAttribute<FText>::CreateLambda([AuditionPage, PageText]() { if (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>()) { if (EditorSettings->GetAuditionPlatform() != UMetasoundEditorSettings::EditorAuditionPlatform) { if (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>()) { if (const FMetaSoundPageSettings* PageSetting = Settings->FindPageSettings(AuditionPage)) { if (!PageSetting->PlatformCanTargetPage(EditorSettings->GetAuditionPlatform())) { return FText::Format(LOCTEXT("AuditionPageInvalidForPlatformToolTip", "Platform '{0}' does not target page '{1}'. See 'MetaSound' Project Settings"), FText::FromName(EditorSettings->GetAuditionPlatform()), PageText); } } } } const bool bUserAuditionMode = EditorSettings->GetAuditionPageMode() == EAuditionPageMode::User; if (bUserAuditionMode) { if (EditorSettings->GetAuditionPage() != AuditionPage) { return FText::Format(LOCTEXT("SetAuditionPageToolTip", "Sets the user's editor AuditionPage setting to '{0}'."), PageText); } } } return FText(); }); MenuBuilder.AddMenuEntry(PageText, MoveTemp(TooltipAttribute), FSlateIcon(), SetTargetPageAction, { }, EUserInterfaceActionType::RadioButton); };
2514 Вызывает Settings->IteratePageSettings(TryAddPageEntry)
2516 Вызывает MenuBuilder.EndSection()
```

<a id="sym-676929"></a>

## Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions::__anone2013e001502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2312 · function

```
Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions::__anone2013e001502(FName PlatformName, const FText& PlatformText, const FText& Tooltip)
```

Лямбда AST · строки 2312–2337

```
2311 Захват лямбды — [this, &MenuBuilder]
2313 Объявляет — FUIAction SetPlatformAction;
2314 Записывает в SetPlatformAction.ExecuteAction значение FExecuteAction::CreateLambda([this, PlatformName]() { if (UMetasoundEditorSettings* EditorSettings = GetMutableDefault<UMetasoundEditorSettings>()) { EditorSettings->SetAuditionPlatform(PlatformName); Stop(); SyncAuditionState(); } })
2323 Записывает в SetPlatformAction.GetActionCheckState значение FGetActionCheckState::CreateLambda([this, PlatformName]() { if (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>()) { if (EditorSettings->GetAuditionPlatform() == PlatformName) { return ECheckBoxState::Checked; } } return ECheckBoxState::Unchecked; })
2336 Вызывает MenuBuilder.AddMenuEntry(PlatformText, Tooltip, FSlateIcon(), SetPlatformAction, { }, EUserInterfaceActionType::RadioButton)
```

<a id="sym-676930"></a>

## Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions::__anone2013e001502::__anone2013e001602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2315 · function

```
Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions::__anone2013e001502::__anone2013e001602()
```

Лямбда AST · строки 2315–2322

```
2314 Захват лямбды — [this, PlatformName]
2316 Если (UMetasoundEditorSettings* EditorSettings = GetMutableDefault<UMetasoundEditorSettings>())
2318   Вызывает EditorSettings->SetAuditionPlatform(PlatformName)
2319   Вызывает Stop()
2320   Вызывает SyncAuditionState()
```

<a id="sym-676931"></a>

## Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions::__anone2013e001502::__anone2013e001702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2324 · function

```
Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions::__anone2013e001502::__anone2013e001702()
```

Лямбда AST · строки 2324–2334

```
2323 Захват лямбды — [this, PlatformName]
2325 Если (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>())
2327   Если (EditorSettings->GetAuditionPlatform() == PlatformName)
2329     Возвращает ECheckBoxState::Checked
2333 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-676932"></a>

## Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions::__anone2013e001802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2380 · function

```
Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions::__anone2013e001802(ECheckBoxState State)
```

Лямбда AST · строки 2380–2407

```
2379 Захват лямбды — [EditorPtr = TWeakPtr<FEditor>(ThisShared)]
2381 Объявляет — TSharedPtr<FEditor> ThisEditor = EditorPtr.Pin();
2382 Если (!ThisEditor.IsValid())
2384   Завершает вызов без значения
2386 Если (UMetasoundEditorSettings* EdSettings = GetMutableDefault<UMetasoundEditorSettings>())
2388   Выбор ветви — switch (State)
2390     Ветка ECheckBoxState::Checked
2392       Вызывает EdSettings->SetAuditionPageMode(EAuditionPageMode::Focused)
2393       Вызывает ThisEditor->Stop()
2394       Вызывает ThisEditor->SyncAuditionState()
2395       Выходит из ближайшего цикла или switch — break;
2398     Ветка ECheckBoxState::Unchecked
2399     Ветка ECheckBoxState::Undetermined
2400     Ветка default
2402       Вызывает EdSettings->SetAuditionPageMode(EAuditionPageMode::User)
2404       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-676933"></a>

## Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions::__anone2013e001902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2409 · function

```
Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions::__anone2013e001902()
```

Лямбда AST · строки 2409–2419

```
2408 Захват лямбды — []
2410 Если (const UMetasoundEditorSettings* EdSettings = GetDefault<UMetasoundEditorSettings>())
2412   Если (EdSettings->GetAuditionPageMode() == EAuditionPageMode::Focused)
2414     Возвращает ECheckBoxState::Checked
2418 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-676934"></a>

## Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions::__anone2013e001a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2428 · function

```
Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions::__anone2013e001a02(const FMetaSoundPageSettings& PageSettings)
```

Лямбда AST · строки 2428–2512

```
2427 Захват лямбды — [EditorPtr = TWeakPtr<FEditor>(ThisShared), &MenuBuilder]
2429 Объявляет — const FName AuditionPage = PageSettings.Name;
2430 Объявляет — const FText PageText = FText::FromName(PageSettings.Name);
2431 Объявляет — FUIAction SetTargetPageAction;
2433 Записывает в SetTargetPageAction.ExecuteAction значение FExecuteAction::CreateLambda([EditorPtr, AuditionPage]() { if (UMetasoundEditorSettings* EditorSettings = GetMutableDefault<UMetasoundEditorSettings>()) { if (EditorSettings->GetAuditionPage() != AuditionPage) { EditorSettings->SetAuditionPage(AuditionPage); if (TSharedPtr<FEditor> ThisEditor = EditorPtr.Pin()) { ThisEditor->Stop(); ThisEditor->SyncAuditionState(); } } } })
2449 Записывает в SetTargetPageAction.GetActionCheckState значение FGetActionCheckState::CreateLambda([AuditionPage]() { if (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>()) { if (EditorSettings->GetAuditionPage() == AuditionPage) { return ECheckBoxState::Checked; } } return ECheckBoxState::Unchecked; })
2461 Записывает в SetTargetPageAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([AuditionPage]() { if (const UMetasoundEditorSettings* EdSettings = GetDefault<UMetasoundEditorSettings>()) { return EdSettings->GetAuditionPageMode() == EAuditionPageMode::User; } if (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>()) { return Settings->FindPageSettings(AuditionPage) != nullptr; } return false; })
2475 Объявляет — TAttribute<FText> TooltipAttribute = TAttribute<FText>::CreateLambda([AuditionPage, PageText]() { if (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>()) { if (EditorSettings->GetAuditionPlatform() != UMetasoundEditorSettings::EditorAuditionPlatform) { if (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>()) { if (const FMetaSoundPageSettings* PageSetting = Settings->FindPageSettings(AuditionPage)) { if (!PageSetting->PlatformCanTargetPage(EditorSettings->GetAuditionPlatform())) { return FText::Format(LOCTEXT("AuditionPageInvalidForPlatformToolTip", "Platform '{0}' does not target page '{1}'. See 'MetaSound' Project Settings"), FText::FromName(EditorSettings->GetAuditionPlatform()), PageText); } } } } const bool bUserAuditionMode = EditorSettings->GetAuditionPageMode() == EAuditionPageMode::User; if (bUserAuditionMode) { if (EditorSettings->GetAuditionPage() != AuditionPage) { return FText::Format(LOCTEXT("SetAuditionPageToolTip", "Sets the user's editor AuditionPage setting to '{0}'."), PageText); } } } return FText(); });
2506 Вызывает MenuBuilder.AddMenuEntry(PageText, MoveTemp(TooltipAttribute), FSlateIcon(), SetTargetPageAction, { }, EUserInterfaceActionType::RadioButton)
```

<a id="sym-676935"></a>

## Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions::__anone2013e001a02::__anone2013e001b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2434 · function

```
Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions::__anone2013e001a02::__anone2013e001b02()
```

Лямбда AST · строки 2434–2447

```
2433 Захват лямбды — [EditorPtr, AuditionPage]
2435 Если (UMetasoundEditorSettings* EditorSettings = GetMutableDefault<UMetasoundEditorSettings>())
2437   Если (EditorSettings->GetAuditionPage() != AuditionPage)
2439     Вызывает EditorSettings->SetAuditionPage(AuditionPage)
2440     Если (TSharedPtr<FEditor> ThisEditor = EditorPtr.Pin())
2442       Вызывает ThisEditor->Stop()
2443       Вызывает ThisEditor->SyncAuditionState()
```

<a id="sym-676936"></a>

## Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions::__anone2013e001a02::__anone2013e001c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2450 · function

```
Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions::__anone2013e001a02::__anone2013e001c02()
```

Лямбда AST · строки 2450–2460

```
2449 Захват лямбды — [AuditionPage]
2451 Если (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>())
2453   Если (EditorSettings->GetAuditionPage() == AuditionPage)
2455     Возвращает ECheckBoxState::Checked
2459 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-676937"></a>

## Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions::__anone2013e001a02::__anone2013e001d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2462 · function

```
Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions::__anone2013e001a02::__anone2013e001d02()
```

Лямбда AST · строки 2462–2473

```
2461 Захват лямбды — [AuditionPage]
2463 Если (const UMetasoundEditorSettings* EdSettings = GetDefault<UMetasoundEditorSettings>())
2465   Возвращает EdSettings->GetAuditionPageMode() == EAuditionPageMode::User
2468 Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
2470   Возвращает Settings->FindPageSettings(AuditionPage) != nullptr
2472 Возвращает false
```

<a id="sym-676938"></a>

## Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions::__anone2013e001a02::__anone2013e001e02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2476 · function

```
Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions::__anone2013e001a02::__anone2013e001e02()
```

Лямбда AST · строки 2476–2504

```
2475 Захват лямбды — [AuditionPage, PageText]
2477 Если (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>())
2479   Если (EditorSettings->GetAuditionPlatform() != UMetasoundEditorSettings::EditorAuditionPlatform)
2481     Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
2483       Если (const FMetaSoundPageSettings* PageSetting = Settings->FindPageSettings(AuditionPage))
2485         Если (!PageSetting->PlatformCanTargetPage(EditorSettings->GetAuditionPlatform()))
2487           Возвращает FText::Format(LOCTEXT("AuditionPageInvalidForPlatformToolTip", "Platform '{0}' does not target page '{1}'. See 'MetaSound' Project Settings"), FText::FromName(EditorSettings->GetAuditionPlatform()), PageText)
2493   Объявляет — const bool bUserAuditionMode = EditorSettings->GetAuditionPageMode() == EAuditionPageMode::User;
2494   Если (bUserAuditionMode)
2496     Если (EditorSettings->GetAuditionPage() != AuditionPage)
2498       Возвращает FText::Format(LOCTEXT("SetAuditionPageToolTip", "Sets the user's editor AuditionPage setting to '{0}'."), PageText)
2503 Возвращает FText()
```

<a id="sym-676939"></a>

## Metasound::Editor::FEditor::CreateTemplateSubMenuOptions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2519 · function

```
void Metasound::Editor::FEditor::CreateTemplateSubMenuOptions(FMenuBuilder & MenuBuilder)
```

AST · строки 2519–2613

```
2521 Объявляет — TAttribute<EVisibility> ClearVisibility = TAttribute<EVisibility>::CreateSPLambda(this, [this]() { const IMetasoundEditorModule & MetaSoundEditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName); if (!MetaSoundEditorModule.IsRestrictedMode()) { return GetDocumentTemplate() ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; });
2533 Объявляет — IMetasoundEditorModule& MetaSoundEditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
2534 Если (!MetaSoundEditorModule.IsRestrictedMode())
2536   Вызывает MenuBuilder.BeginSection("ConvertTemplateHeader", LOCTEXT("ConvertTemplateDisplayName", "Convert Template"), ClearVisibility)
2538   Если (const FMetaSoundFrontendDocumentBuilder* DocBuilder = GetFrontendBuilder())
2540     Если (const UScriptStruct* ConfigStruct = DocBuilder->GetConstDocumentTemplate().GetScriptStruct())
2542       Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("ClearTemplateButtonText", "Convert From '{0}' ..."), ConfigStruct->GetDisplayNameText()), LOCTEXT("ConvertFromTemplateTooltip", "Removes the MetaSound's configuration, leaving the MetaSound state intact and enabling editing of configuration-managed MetaSound functionality."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FEditor::ShowConvertFromConfigDialog)), { }, EUserInterfaceActionType::Button )
2553   Вызывает MenuBuilder.EndSection()
2556 Вызывает MenuBuilder.BeginSection("SetTemplateSectionHeader", LOCTEXT("SelectTemplateSectionName", "Set Template"))
2558 Объявляет — auto CreateConfigEntry = [this, &MenuBuilder](UScriptStruct* ConfigStruct) { FUIAction SetConfigAction; SetConfigAction.ExecuteAction = FExecuteAction::CreateSPLambda(this, [this, ConfigStruct]() { if (FMetaSoundFrontendDocumentBuilder* DocBuilder = GetFrontendBuilder()) { TInstancedStruct<FMetaSoundFrontendDocumentTemplate> ConfigInstance; check(ConfigStruct); ConfigInstance.InitializeAsScriptStruct(ConfigStruct); DocBuilder->SetTemplate(MoveTemp(ConfigInstance)); DocBuilder->ConfigureDocument(); ReloadAllDocTemplateTabs(); UpdateEnabledTabs(); } }); SetConfigAction.GetActionCheckState = FGetActionCheckState::CreateSPLambda(this, [this, ConfigStruct]() { if (const FMetaSoundFrontendDocumentBuilder* DocBuilder = GetFrontendBuilder()) { if (ConfigStruct == DocBuilder->GetConstDocumentTemplate().GetScriptStruct()) { return ECheckBoxState::Checked; } } return ECheckBoxState::Unchecked; }); MenuBuilder.AddMenuEntry( ConfigStruct->GetDisplayNameText(), ConfigStruct->GetToolTipText(), FSlateIcon(), SetConfigAction, { }, EUserInterfaceActionType::RadioButton ); };
2600 Цикл — for (TObjectIterator<UStruct> It; It; ++It)
2602   Если (UScriptStruct* Struct = Cast<UScriptStruct>(*It))
2604     Если (Struct->IsChildOf(FMetaSoundFrontendDocumentTemplate::StaticStruct()) && !Struct->HasMetaData("Hidden"))
2607       Вызывает CreateConfigEntry(Struct)
2612 Вызывает MenuBuilder.EndSection()
```

<a id="sym-676940"></a>

## Metasound::Editor::FEditor::CreateTemplateSubMenuOptions::__anone2013e001f02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2522 · function

```
Metasound::Editor::FEditor::CreateTemplateSubMenuOptions::__anone2013e001f02()
```

Лямбда AST · строки 2522–2530

```
2521 Захват лямбды — [this]
2523 Объявляет — const IMetasoundEditorModule & MetaSoundEditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
2524 Если (!MetaSoundEditorModule.IsRestrictedMode())
2526   Возвращает GetDocumentTemplate() ? EVisibility::Visible : EVisibility::Collapsed
2529 Возвращает EVisibility::Collapsed
```

<a id="sym-676941"></a>

## Metasound::Editor::FEditor::CreateTemplateSubMenuOptions::__anone2013e002002

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2559 · function

```
Metasound::Editor::FEditor::CreateTemplateSubMenuOptions::__anone2013e002002(UScriptStruct* ConfigStruct)
```

Лямбда AST · строки 2559–2598

```
2558 Захват лямбды — [this, &MenuBuilder]
2560 Объявляет — FUIAction SetConfigAction;
2561 Записывает в SetConfigAction.ExecuteAction значение FExecuteAction::CreateSPLambda(this, [this, ConfigStruct]() { if (FMetaSoundFrontendDocumentBuilder* DocBuilder = GetFrontendBuilder()) { TInstancedStruct<FMetaSoundFrontendDocumentTemplate> ConfigInstance; check(ConfigStruct); ConfigInstance.InitializeAsScriptStruct(ConfigStruct); DocBuilder->SetTemplate(MoveTemp(ConfigInstance)); DocBuilder->ConfigureDocument(); ReloadAllDocTemplateTabs(); UpdateEnabledTabs(); } })
2577 Записывает в SetConfigAction.GetActionCheckState значение FGetActionCheckState::CreateSPLambda(this, [this, ConfigStruct]() { if (const FMetaSoundFrontendDocumentBuilder* DocBuilder = GetFrontendBuilder()) { if (ConfigStruct == DocBuilder->GetConstDocumentTemplate().GetScriptStruct()) { return ECheckBoxState::Checked; } } return ECheckBoxState::Unchecked; })
2590 Вызывает MenuBuilder.AddMenuEntry( ConfigStruct->GetDisplayNameText(), ConfigStruct->GetToolTipText(), FSlateIcon(), SetConfigAction, { }, EUserInterfaceActionType::RadioButton )
```

<a id="sym-676942"></a>

## Metasound::Editor::FEditor::CreateTemplateSubMenuOptions::__anone2013e002002::__anone2013e002102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2562 · function

```
Metasound::Editor::FEditor::CreateTemplateSubMenuOptions::__anone2013e002002::__anone2013e002102()
```

Лямбда AST · строки 2562–2576

```
2561 Захват лямбды — [this, ConfigStruct]
2563 Если (FMetaSoundFrontendDocumentBuilder* DocBuilder = GetFrontendBuilder())
2565   Объявляет — TInstancedStruct<FMetaSoundFrontendDocumentTemplate> ConfigInstance;
2567   Вызывает check(ConfigStruct)
2568   Вызывает ConfigInstance.InitializeAsScriptStruct(ConfigStruct)
2570   Вызывает DocBuilder->SetTemplate(MoveTemp(ConfigInstance))
2571   Вызывает DocBuilder->ConfigureDocument()
2573   Вызывает ReloadAllDocTemplateTabs()
2574   Вызывает UpdateEnabledTabs()
```

<a id="sym-676943"></a>

## Metasound::Editor::FEditor::CreateTemplateSubMenuOptions::__anone2013e002002::__anone2013e002202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2578 · function

```
Metasound::Editor::FEditor::CreateTemplateSubMenuOptions::__anone2013e002002::__anone2013e002202()
```

Лямбда AST · строки 2578–2588

```
2577 Захват лямбды — [this, ConfigStruct]
2579 Если (const FMetaSoundFrontendDocumentBuilder* DocBuilder = GetFrontendBuilder())
2581   Если (ConfigStruct == DocBuilder->GetConstDocumentTemplate().GetScriptStruct())
2583     Возвращает ECheckBoxState::Checked
2587 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-676944"></a>

## Metasound::Editor::FEditor::DestroyAnalyzers

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2615 · function

```
void Metasound::Editor::FEditor::DestroyAnalyzers()
```

AST · строки 2615–2621

```
2617 Если (AnalyzerRack.IsValid())
2619   Вызывает AnalyzerRack->DestroyAnalyzers()
```

<a id="sym-676945"></a>

## Metasound::Editor::FEditor::ExtendToolbarInternal

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2623 · function

```
void Metasound::Editor::FEditor::ExtendToolbarInternal()
```

AST · строки 2623–2739

```
2625 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShared<FExtender>();
2626 Вызывает ToolbarExtender->AddToolBarExtension ( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda([this](FToolBarBuilder& ToolbarBuilder) { ToolbarBuilder.BeginSection("Utilities"); { ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &FEditor::CreateTemplateMenuOptions), LOCTEXT("TemplateSettingsMenu", "Template"), LOCTEXT("TemplateSettingsMenu_Tooltip", "Settings related to procedurally-generated MetaSound Templates"), GetExportStatusImage() ); } ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("Settings"); { if (IsAuditionable()) { ToolbarBuilder.AddToolBarButton( FEditorCommands::Get().EditSourceSettings, NAME_None, TAttribute<FText>(), TAttribute<FText>(), Style::CreateSlateIcon("MetasoundEditor.Settings"), "EditSourceSettings" ); } ToolbarBuilder.AddToolBarButton( FEditorCommands::Get().EditMetasoundSettings, NAME_None, TAttribute<FText>(), TAttribute<FText>(), Style::CreateSlateIcon("MetasoundEditor.MetasoundSource.Thumbnail"), "EditMetasoundSettings" ); } ToolbarBuilder.EndSection(); if (IsAuditionable()) { ToolbarBuilder.BeginSection("Audition"); { ToolbarBuilder.BeginStyleOverride("Toolbar.BackplateLeft"); { ToolbarBuilder.AddToolBarButton( FEditorCommands::Get().Play, NAME_None, TAttribute<FText>(), TAttribute<FText>::Create([this] { return GetGraphStatusDescription(); }), TAttribute<FSlateIcon>::Create([this]() { return GetPlayIcon(); }) ); } ToolbarBuilder.EndStyleOverride(); ToolbarBuilder.BeginStyleOverride("Toolbar.BackplateRight"); { ToolbarBuilder.AddToolBarButton( FEditorCommands::Get().Stop, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>::Create([this]() { return GetStopIcon(); }) ); } ToolbarBuilder.EndStyleOverride(); const bool bShowAuditionSettings = IsPageAuditioningEnabled(); if (bShowAuditionSettings) { ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &FEditor::CreateAuditionMenuOptions), LOCTEXT("AuditionSettingsMenu", "Audition"), LOCTEXT("AuditionSettingsMenu_Tooltip", "Settings related to auditioning MetaSound (Target page, platform etc.)"), Style::CreateSlateIcon("MetasoundEditor.Audition"), false ); } ToolbarBuilder.AddToolBarButton( FEditorCommands::Get().ToggleShowGraph, NAME_None, TAttribute<FText>::CreateSPLambda(this, [this]() { return AssetEditorPrivate::bShowGraphOverride ? LOCTEXT("HideGraphLabel", "Hide Graph") : LOCTEXT("ShowGraphLabel", "Show Graph"); }), TAttribute<FText>(), Style::CreateSlateIcon("MetasoundEditor.Settings") ); } ToolbarBuilder.EndSection(); } }) )
2727 Вызывает AddToolbarExtender(ToolbarExtender)
2729 Если (GEditor)
2731   Если (UMetaSoundEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMetaSoundEditorSubsystem>())
2733     Перебор — for (const TSharedRef<FExtender>& Extender : Subsystem->GetToolbarExtenders())
2735       Вызывает AddToolbarExtender(Extender)
```

<a id="sym-676946"></a>

## Metasound::Editor::FEditor::ExtendToolbarInternal::__anone2013e002302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2632 · function

```
Metasound::Editor::FEditor::ExtendToolbarInternal::__anone2013e002302(FToolBarBuilder& ToolbarBuilder)
```

Лямбда AST · строки 2632–2724

```
2631 Захват лямбды — [this]
2633 Вызывает ToolbarBuilder.BeginSection("Utilities")
2635 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &FEditor::CreateTemplateMenuOptions), LOCTEXT("TemplateSettingsMenu", "Template"), LOCTEXT("TemplateSettingsMenu_Tooltip", "Settings related to procedurally-generated MetaSound Templates"), GetExportStatusImage() )
2643 Вызывает ToolbarBuilder.EndSection()
2645 Вызывает ToolbarBuilder.BeginSection("Settings")
2647 Если (IsAuditionable())
2649   Вызывает ToolbarBuilder.AddToolBarButton( FEditorCommands::Get().EditSourceSettings, NAME_None, TAttribute<FText>(), TAttribute<FText>(), Style::CreateSlateIcon("MetasoundEditor.Settings"), "EditSourceSettings" )
2659 Вызывает ToolbarBuilder.AddToolBarButton( FEditorCommands::Get().EditMetasoundSettings, NAME_None, TAttribute<FText>(), TAttribute<FText>(), Style::CreateSlateIcon("MetasoundEditor.MetasoundSource.Thumbnail"), "EditMetasoundSettings" )
2668 Вызывает ToolbarBuilder.EndSection()
2670 Если (IsAuditionable())
2672   Вызывает ToolbarBuilder.BeginSection("Audition")
2674   Вызывает ToolbarBuilder.BeginStyleOverride("Toolbar.BackplateLeft")
2676   Вызывает ToolbarBuilder.AddToolBarButton( FEditorCommands::Get().Play, NAME_None, TAttribute<FText>(), TAttribute<FText>::Create([this] { return GetGraphStatusDescription(); }), TAttribute<FSlateIcon>::Create([this]() { return GetPlayIcon(); }) )
2684   Вызывает ToolbarBuilder.EndStyleOverride()
2686   Вызывает ToolbarBuilder.BeginStyleOverride("Toolbar.BackplateRight")
2688   Вызывает ToolbarBuilder.AddToolBarButton( FEditorCommands::Get().Stop, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>::Create([this]() { return GetStopIcon(); }) )
2696   Вызывает ToolbarBuilder.EndStyleOverride()
2698   Объявляет — const bool bShowAuditionSettings = IsPageAuditioningEnabled();
2699   Если (bShowAuditionSettings)
2701     Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &FEditor::CreateAuditionMenuOptions), LOCTEXT("AuditionSettingsMenu", "Audition"), LOCTEXT("AuditionSettingsMenu_Tooltip", "Settings related to auditioning MetaSound (Target page, platform etc.)"), Style::CreateSlateIcon("MetasoundEditor.Audition"), false )
2711   Вызывает ToolbarBuilder.AddToolBarButton( FEditorCommands::Get().ToggleShowGraph, NAME_None, TAttribute<FText>::CreateSPLambda(this, [this]() { return AssetEditorPrivate::bShowGraphOverride ? LOCTEXT("HideGraphLabel", "Hide Graph") : LOCTEXT("ShowGraphLabel", "Show Graph"); }), TAttribute<FText>(), Style::CreateSlateIcon("MetasoundEditor.Settings") )
2722   Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-676947"></a>

## Metasound::Editor::FEditor::ExtendToolbarInternal::__anone2013e002302::__anone2013e002402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2680 · function

```
Metasound::Editor::FEditor::ExtendToolbarInternal::__anone2013e002302::__anone2013e002402
```

Лямбда AST · строки 2680–2680

```
2680 Захват лямбды — [this]
2680 Возвращает GetGraphStatusDescription()
```

<a id="sym-676948"></a>

## Metasound::Editor::FEditor::ExtendToolbarInternal::__anone2013e002302::__anone2013e002502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2681 · function

```
Metasound::Editor::FEditor::ExtendToolbarInternal::__anone2013e002302::__anone2013e002502()
```

Лямбда AST · строки 2681–2681

```
2681 Захват лямбды — [this]
2681 Возвращает GetPlayIcon()
```

<a id="sym-676949"></a>

## Metasound::Editor::FEditor::ExtendToolbarInternal::__anone2013e002302::__anone2013e002602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2693 · function

```
Metasound::Editor::FEditor::ExtendToolbarInternal::__anone2013e002302::__anone2013e002602()
```

Лямбда AST · строки 2693–2693

```
2693 Захват лямбды — [this]
2693 Возвращает GetStopIcon()
```

<a id="sym-676950"></a>

## Metasound::Editor::FEditor::ExtendToolbarInternal::__anone2013e002302::__anone2013e002702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2714 · function

```
Metasound::Editor::FEditor::ExtendToolbarInternal::__anone2013e002302::__anone2013e002702()
```

Лямбда AST · строки 2714–2717

```
2714 Захват лямбды — [this]
2714 Возвращает AssetEditorPrivate::bShowGraphOverride ? LOCTEXT("HideGraphLabel", "Hide Graph") : LOCTEXT("ShowGraphLabel", "Show Graph")
```

<a id="sym-676951"></a>

## Metasound::Editor::FEditor::GetImportStatusImage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2741 · function

```
FSlateIcon Metasound::Editor::FEditor::GetImportStatusImage() const
```

AST · строки 2741–2745

```
2743 Объявляет — const FName IconName = "MetasoundEditor.Import";
2744 Возвращает FSlateIcon("MetaSoundStyle", IconName)
```

<a id="sym-676952"></a>

## Metasound::Editor::FEditor::GetExportStatusImage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2747 · function

```
FSlateIcon Metasound::Editor::FEditor::GetExportStatusImage() const
```

AST · строки 2747–2756

```
2749 Объявляет — FName IconName = "MetasoundEditor.Export";
2750 Если (!bPassedValidation)
2752   Записывает в IconName значение "MetasoundEditor.ExportError"
2755 Возвращает FSlateIcon("MetaSoundStyle", IconName)
```

<a id="sym-676953"></a>

## Metasound::Editor::FEditor::BindGraphCommands

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2758 · function

```
void Metasound::Editor::FEditor::BindGraphCommands()
```

AST · строки 2758–2838

```
2760 Объявляет — const FEditorCommands& Commands = FEditorCommands::Get();
2762 Вызывает ToolkitCommands->MapAction( Commands.Play, FExecuteAction::CreateSP(this, &FEditor::Play))
2766 Вызывает ToolkitCommands->MapAction( Commands.Stop, FExecuteAction::CreateSP(this, &FEditor::Stop))
2770 Вызывает ToolkitCommands->MapAction( Commands.Import, FExecuteAction::CreateSP(this, &FEditor::Import))
2774 Вызывает ToolkitCommands->MapAction( Commands.Export, FExecuteAction::CreateSP(this, &FEditor::Export))
2778 Вызывает ToolkitCommands->MapAction( Commands.TogglePlayback, FExecuteAction::CreateSP(this, &FEditor::TogglePlayback))
2782 Вызывает ToolkitCommands->MapAction( FGenericCommands::Get().Undo, FExecuteAction::CreateSP(this, &FEditor::UndoGraphAction))
2786 Вызывает ToolkitCommands->MapAction( FGenericCommands::Get().Redo, FExecuteAction::CreateSP(this, &FEditor::RedoGraphAction))
2790 Вызывает ToolkitCommands->MapAction( Commands.EditMetasoundSettings, FExecuteAction::CreateSP(this, &FEditor::EditMetasoundSettings))
2794 Вызывает ToolkitCommands->MapAction( Commands.EditSourceSettings, FExecuteAction::CreateSP(this, &FEditor::EditSourceSettings))
2798 Вызывает ToolkitCommands->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &FEditor::DeleteSelectedInterfaceItems), FCanExecuteAction::CreateSP(this, &FEditor::CanDeleteInterfaceItems))
2802 Вызывает ToolkitCommands->MapAction(FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &FEditor::RenameSelectedInterfaceItem), FCanExecuteAction::CreateSP(this, &FEditor::CanRenameSelectedInterfaceItems))
2806 Вызывает ToolkitCommands->MapAction(FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &FEditor::DuplicateSelectedMemberItems), FCanExecuteAction::CreateSP(this, &FEditor::CanDuplicateSelectedMemberItems))
2810 Вызывает ToolkitCommands->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &FEditor::CopySelectedMemberItems), FCanExecuteAction::CreateSP(this, &FEditor::CanCopySelectedMemberItems))
2814 Вызывает ToolkitCommands->MapAction(FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &FEditor::CutSelectedMemberItems), FCanExecuteAction::CreateSP(this, &FEditor::CanCutSelectedMemberItems))
2818 Вызывает ToolkitCommands->MapAction(FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &FEditor::PasteSelectedMemberItems), FCanExecuteAction::CreateSP(this, &FEditor::CanPasteSelectedMemberItems))
2822 Вызывает ToolkitCommands->MapAction( FEditorCommands::Get().UpdateNodeClass, FExecuteAction::CreateSP(this, &FEditor::UpdateSelectedNodeClasses))
2826 Вызывает ToolkitCommands->MapAction( FEditorCommands::Get().FindInMetaSound, FExecuteAction::CreateSP(this, &FEditor::ShowFindInMetaSound))
2830 Вызывает ToolkitCommands->MapAction( FEditorCommands::Get().CopySelectionAsConfiguratorCodeToClipboard, FExecuteAction::CreateSP(this, &FEditor::CopySelectionAsConfiguratorCodeToClipboard))
2834 Вызывает ToolkitCommands->MapAction( FEditorCommands::Get().ToggleShowGraph, FExecuteAction::CreateSP(this, &FEditor::ToggleShowHideGraph), FCanExecuteAction::CreateSP(this, &FEditor::CanToggleShowHideGraph))
```

<a id="sym-676954"></a>

## Metasound::Editor::FEditor::Import

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2840 · function

```
void Metasound::Editor::FEditor::Import()
```

AST с фрагментами · строки 2840–2892

```
2843 Объявляет — UObject* MetaSound = GetMetasoundObject();
2844 Если (!MetaSound)
2846   Завершает вызов без значения
2849 Объявляет — const FString InputPath = FPaths::ProjectIntermediateDir() / TEXT("MetaSounds") + FPaths::ChangeExtension(MetaSound->GetPathName(), FMetasoundAssetBase::FileExtension);
2852 Объявляет — const FString OutputPath = FString("/Game/ImportedMetaSound/GeneratedMetaSound");
2854 Объявляет — FMetasoundFrontendDocument MetasoundDoc;
2856 Если (Frontend::ImportJSONAssetToMetasound(InputPath, MetasoundDoc))
2864   Объявляет — TArray<FString> InterfaceNames;
2865   Вызывает Algo::Transform(MetasoundDoc.Interfaces, InterfaceNames, [] (const FMetasoundFrontendVersion& InterfaceVersion) { return InterfaceVersion.ToString(); })
2866   Вызывает UE_LOGF(LogMetaSound, Warning, "Cannot create UObject from MetaSound document. No UClass supports interface(s) \"%ls\"", *FString::Join(InterfaceNames, TEXT(",")))
2868   Ветка препроцессора — #if 0
2869     Операция — else { UClass* AnyClass = nullptr
2872     Перебор — for (UClass* ImportClass : ImportClasses)
2874       Записывает в AnyClass значение ImportClass
2875       Если (ImportClasses.Num() > 1)
2878         Объявляет — TArray<FString> InterfaceNames;
2879         Вызывает Algo::Transform(MetasoundDoc.Interfaces, InterfaceNames, [](const FMetasoundFrontendVersion& InterfaceVersion) { return InterfaceVersion.ToString(); })
2880         Вызывает UE_LOGF(LogMetaSound, Warning, "Duplicate UClass support interface(s) \"%ls\" with UClass \"%ls\"", *FString::Join(InterfaceNames, TEXT(",")), *ImportClass->GetName())
2885     Фрагмент с неоднозначным синтаксисом — }
2888 Иначе
2890   Вызывает UE_LOGF(LogMetaSound, Warning, "Could not import MetaSound at path: %ls", *InputPath)
```

<a id="sym-676955"></a>

## Metasound::Editor::FEditor::Import::__anone2013e002802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2865 · function

```
Metasound::Editor::FEditor::Import::__anone2013e002802(const FMetasoundFrontendVersion& InterfaceVersion)
```

Лямбда AST · строки 2865–2865

```
2865 Захват лямбды — []
2865 Возвращает InterfaceVersion.ToString()
```

<a id="sym-676956"></a>

## Metasound::Editor::FEditor::Export

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2894 · function

```
void Metasound::Editor::FEditor::Export()
```

AST · строки 2894–2907

```
2896 Если (UObject* MetaSound = GetMetasoundObject())
2898   Объявляет — FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(MetaSound);
2899   Вызывает check(MetaSoundAsset)
2901   Объявляет — static const FString MetasoundExtension(TEXT(".metasound"));
2904   Объявляет — const FString Path = FPaths::ProjectSavedDir() / TEXT("MetaSounds") + FPaths::ChangeExtension(MetaSound->GetPathName(), MetasoundExtension);
2905   Вызывает MetaSoundAsset->GetDocumentHandle()->ExportToJSONAsset(Path)
```

<a id="sym-676957"></a>

## Metasound::Editor::FEditor::GetGraphStatusDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2909 · function

```
FText Metasound::Editor::FEditor::GetGraphStatusDescription() const
```

AST · строки 2909–2935

```
2911 Если (!GraphStatusDescriptionOverride.IsEmpty())
2913   Возвращает GraphStatusDescriptionOverride
2916 Выбор ветви — switch (HighestMessageSeverity)
2918   Ветка EMessageSeverity::Error
2920     Возвращает LOCTEXT("MetaSoundPlayStateTooltip_Error", "MetaSound contains errors and cannot be played.")
2923   Ветка EMessageSeverity::PerformanceWarning
2924   Ветка EMessageSeverity::Warning
2926     Возвращает LOCTEXT("MetaSoundPlayStateTooltip_Warning", "MetaSound contains warnings and playback behavior may be undesired.")
2929   Ветка EMessageSeverity::Info
2930   Ветка default
2932     Возвращает FEditorCommands::Get().Play->GetDescription()
```

<a id="sym-676958"></a>

## Metasound::Editor::FEditor::GetPlayIcon

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2937 · function

```
const FSlateIcon & Metasound::Editor::FEditor::GetPlayIcon() const
```

Границы Ctags · строки 2937–2977

```
2939 Выбор ветви — switch (HighestMessageSeverity)
2941   Ветка EMessageSeverity::Error
2943     Объявляет — static const FSlateIcon Icon = Style::CreateSlateIcon("MetasoundEditor.Play.Error");
2944     Возвращает Icon
2947   Ветка EMessageSeverity::PerformanceWarning
2948   Ветка EMessageSeverity::Warning
2950     Если (IsPlaying())
2952       Объявляет — static const FSlateIcon Icon = Style::CreateSlateIcon("MetasoundEditor.Play.Active.Warning");
2953       Возвращает Icon
2955     Иначе
2957       Объявляет — static const FSlateIcon Icon = Style::CreateSlateIcon("MetasoundEditor.Play.Inactive.Warning");
2958       Возвращает Icon
2962   Ветка EMessageSeverity::Info
2963   Ветка default
2965     Если (IsPlaying())
2967       Объявляет — static const FSlateIcon Icon = Style::CreateSlateIcon("MetasoundEditor.Play.Active.Valid");
2968       Возвращает Icon
2970     Иначе
2972       Объявляет — static const FSlateIcon Icon = Style::CreateSlateIcon("MetasoundEditor.Play.Inactive.Valid");
2973       Возвращает Icon
```

<a id="sym-676959"></a>

## Metasound::Editor::FEditor::GetStopIcon

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 2979 · function

```
const FSlateIcon & Metasound::Editor::FEditor::GetStopIcon() const
```

Границы Ctags · строки 2979–3006

```
2981 Выбор ветви — switch (HighestMessageSeverity)
2983   Ветка EMessageSeverity::Error
2985     Объявляет — static const FSlateIcon Icon = Style::CreateSlateIcon("MetasoundEditor.Stop.Disabled");
2986     Возвращает Icon
2989   Ветка EMessageSeverity::PerformanceWarning
2990   Ветка EMessageSeverity::Warning
2991   Ветка EMessageSeverity::Info
2992   Ветка default
2994     Если (IsPlaying())
2996       Объявляет — static const FSlateIcon Icon = Style::CreateSlateIcon("MetasoundEditor.Stop.Active");
2997       Возвращает Icon
2999     Иначе
3001       Объявляет — static const FSlateIcon Icon = Style::CreateSlateIcon("MetasoundEditor.Stop.Inactive");
3002       Возвращает Icon
```

<a id="sym-676960"></a>

## Metasound::Editor::FEditor::FUserWidgetData::SetAuditionState

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3008 · function

```
void Metasound::Editor::FEditor::FUserWidgetData::SetAuditionState(UAudioComponent * AudioComponent,bool bIsAuditioning) const
```

Границы Ctags · строки 3008–3021

```
3010 Если (UUserWidget* UserWidget = Widget.Get())
3012   Если (UMetaSoundPresetWidgetInterface::StaticClass() == Class)
3014     Вызывает IMetaSoundPresetWidgetInterface::Execute_OnAuditionStateChanged(UserWidget, AudioComponent, bIsAuditioning)
3016   Иначе
3016     Если (ensure(UMetaSoundTemplateWidgetInterface::StaticClass() == Class))
3018       Вызывает IMetaSoundTemplateWidgetInterface::Execute_OnAuditionStateChanged(UserWidget, AudioComponent, bIsAuditioning)
```

<a id="sym-676961"></a>

## Metasound::Editor::FEditor::Play

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3023 · function

```
void Metasound::Editor::FEditor::Play()
```

AST · строки 3023–3103

```
3025 Объявляет — using namespace Engine;
3027 Если (USoundBase* MetaSoundToPlay = Cast<USoundBase>(GetMetasoundObject()))
3029   Вызывает SyncAuditionState()
3031   Если (HighestMessageSeverity == EMessageSeverity::Error)
3033     Завершает вызов без значения
3039   Вызывает FGraphBuilder::RegisterGraphWithFrontend(*MetaSoundToPlay)
3041   Вызывает UpdateRenderInfo(true /* bIsPlaying */)
3042   Вызывает UpdatePageInfo(true)
3044   Если (UMetaSoundSource* Source = Cast<UMetaSoundSource>(GetMetasoundObject()))
3046     Вызывает check(GEditor)
3047     Если (UAudioComponent* PreviewComp = GEditor->ResetPreviewAudioComponent())
3049       Если (Builder.IsValid())
3051         Объявляет — FOnCreateAuditionGeneratorHandleDelegate GeneratorHandleDelegate;
3052         Вызывает CastChecked<UMetaSoundSourceBuilder>(Builder.Get())->Audition(nullptr, PreviewComp, GeneratorHandleDelegate, AssetEditorPrivate::bEnableLiveAudition)
3055       Если (IsPlaying())
3057         Объявляет — constexpr bool bIsAuditioning = true;
3058         Перебор — for (FBPIdWidgetDataPair& Pair : DocTemplateWidgetData)
3060           Вызывает Pair.Value.SetAuditionState(PreviewComp, bIsAuditioning)
3064       Вызывает SetPreviewID(PreviewComp->GetUniqueID())
3066       Если (UAudioBus* AudioBus = AnalyzerRack->GetAudioBus())
3068         Вызывает PreviewComp->SetAudioBusSendPostEffect(AudioBus, 1.0f)
3071       Записывает в GraphConnectionManager значение RebuildConnectionManager(PreviewComp)
3075   Вызывает MetasoundGraphEditor->RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateLambda([this](double InCurrentTime, float InDeltaTime) { const bool bIsPlaying = IsPlaying(); UpdateRenderInfo(bIsPlaying, InDeltaTime); if (bIsPlaying) { return EActiveTimerReturnType::Continue; } else { UpdatePageInfo(bIsPlaying); GraphConnectionManager = RebuildConnectionManager(); constexpr bool bIsAuditioning = false; for (FBPIdWidgetDataPair& Pair : DocTemplateWidgetData) { Pair.Value.SetAuditionState(nullptr, bIsAuditioning); } return EActiveTimerReturnType::Stop; } }) )
3101   Вызывает AnalyzerRack->StartProcessing()
```

<a id="sym-676962"></a>

## Metasound::Editor::FEditor::Play::__anone2013e002902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3077 · function

```
Metasound::Editor::FEditor::Play::__anone2013e002902(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 3077–3098

```
3076 Захват лямбды — [this]
3078 Объявляет — const bool bIsPlaying = IsPlaying();
3079 Вызывает UpdateRenderInfo(bIsPlaying, InDeltaTime)
3081 Если (bIsPlaying)
3083   Возвращает EActiveTimerReturnType::Continue
3085 Иначе
3087   Вызывает UpdatePageInfo(bIsPlaying)
3088   Записывает в GraphConnectionManager значение RebuildConnectionManager()
3090   Объявляет — constexpr bool bIsAuditioning = false;
3091   Перебор — for (FBPIdWidgetDataPair& Pair : DocTemplateWidgetData)
3093     Вызывает Pair.Value.SetAuditionState(nullptr, bIsAuditioning)
3096   Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-676963"></a>

## Metasound::Editor::FEditor::SetPreviewID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3105 · function

```
void Metasound::Editor::FEditor::SetPreviewID(uint32 InPreviewID)
```

AST · строки 3105–3111

```
3107 Если (HasEditingObject())
3109   Вызывает GetMetaSoundGraphChecked().SetPreviewID(InPreviewID)
```

<a id="sym-676964"></a>

## Metasound::Editor::FEditor::GetMetaSoundGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3113 · function

```
UMetasoundEditorGraph * Metasound::Editor::FEditor::GetMetaSoundGraph()
```

AST · строки 3113–3123

```
3115 Объявляет — FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(GetMetasoundObject());
3116 Если (MetaSoundAsset)
3118   Объявляет — UEdGraph* Graph = MetaSoundAsset->GetGraph();
3119   Возвращает Cast<UMetasoundEditorGraph>(Graph)
3122 Возвращает nullptr
```

<a id="sym-676965"></a>

## Metasound::Editor::FEditor::GetMetaSoundGraphChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3125 · function

```
UMetasoundEditorGraph & Metasound::Editor::FEditor::GetMetaSoundGraphChecked()
```

Границы Ctags · строки 3125–3134

```
3127 Объявляет — FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(GetMetasoundObject());
3128 Вызывает check(MetaSoundAsset)
3130 Объявляет — UEdGraph* Graph = MetaSoundAsset->GetGraph();
3131 Вызывает check(Graph)
3133 Возвращает *CastChecked<UMetasoundEditorGraph>(Graph)
```

<a id="sym-676966"></a>

## Metasound::Editor::FEditor::ExecuteNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3136 · function

```
void Metasound::Editor::FEditor::ExecuteNode()
```

AST · строки 3136–3143

```
3138 Объявляет — const FGraphPanelSelectionSet SelectedNodes = MetasoundGraphEditor->GetSelectedNodes();
3139 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
3141   Вызывает ExecuteNode(CastChecked<UEdGraphNode>(*NodeIt))
```

<a id="sym-676967"></a>

## Metasound::Editor::FEditor::CanExecuteNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3145 · function

```
bool Metasound::Editor::FEditor::CanExecuteNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3145–3148

```
3147 Возвращает true
```

<a id="sym-676968"></a>

## Metasound::Editor::FEditor::GetGraphEditor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3150 · function

```
TSharedPtr<SGraphEditor> Metasound::Editor::FEditor::GetGraphEditor() const
```

AST · строки 3150–3153

```
3152 Возвращает MetasoundGraphEditor
```

<a id="sym-676969"></a>

## Metasound::Editor::FEditor::Stop

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3155 · function

```
void Metasound::Editor::FEditor::Stop()
```

AST · строки 3155–3160

```
3157 Вызывает check(GEditor)
3158 Вызывает GEditor->ResetPreviewAudioComponent()
3159 Вызывает SetPreviewID(INDEX_NONE)
```

<a id="sym-676970"></a>

## Metasound::Editor::FEditor::SyncAuditionState

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3162 · function

```
void Metasound::Editor::FEditor::SyncAuditionState(bool bSetAuditionFocus)
```

AST · строки 3162–3195

```
3164 Записывает в GraphStatusDescriptionOverride значение { }
3165 Записывает в HighestMessageSeverity значение GetMetaSoundGraphChecked().GetHighestMessageSeverity()
3167 Если (Builder.IsValid())
3169   Если (bSetAuditionFocus)
3171     Объявляет — constexpr bool bOpenEditor = false;
3172     Объявляет — constexpr bool bPostTransaction = false;
3173     Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetConstBuilder();
3174     Объявляет — const FGuid BuildPageID = DocBuilder.GetBuildPageID();
3175     Вызывает UMetaSoundEditorSubsystem::GetChecked().SetFocusedPage(*Builder.Get(), BuildPageID, bOpenEditor, bPostTransaction)
3178   Если (const UMetasoundEditorSettings* EdSettings = GetDefault<UMetasoundEditorSettings>())
3180     Если (EdSettings->GetAuditionPlatform() != UMetasoundEditorSettings::EditorAuditionPlatform)
3182       Если (!UMetaSoundEditorSubsystem::GetChecked().IsPageAuditionPlatformCookTarget(EdSettings->GetAuditionPage()))
3184         Записывает в GraphStatusDescriptionOverride значение LOCTEXT("InvalidAuditionPageWarning", "Selected Audition Page in MetaSound Editor Settings is not a target page for the selected 'Audition Platform'. " "Execution may result in behavior that does not exhibit runtime behavior.")
3187         Если (HighestMessageSeverity > EMessageSeverity::Warning)
3189           Записывает в HighestMessageSeverity значение EMessageSeverity::Warning
```

<a id="sym-676971"></a>

## Metasound::Editor::FEditor::TogglePlayback

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3197 · function

```
void Metasound::Editor::FEditor::TogglePlayback()
```

AST · строки 3197–3209

```
3199 Вызывает check(GEditor)
3201 Если (IsPlaying())
3203   Вызывает Stop()
3205 Иначе
3207   Вызывает Play()
```

<a id="sym-676972"></a>

## Metasound::Editor::FEditor::CanToggleShowHideGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3211 · function

```
bool Metasound::Editor::FEditor::CanToggleShowHideGraph() const
```

AST · строки 3211–3223

```
3213 Если (Builder.IsValid())
3215   Если (const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder(); DocBuilder.IsValid())
3217     Объявляет — TConstStructView<FMetaSoundFrontendDocumentTemplate> Template = DocBuilder.GetConstDocumentTemplate();
3218     Возвращает Template.IsValid() && !Template.GetPtr()->GetEditorOptions().bGraphEditorVisible
3222 Возвращает false
```

<a id="sym-676973"></a>

## Metasound::Editor::FEditor::ToggleShowHideGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3225 · function

```
void Metasound::Editor::FEditor::ToggleShowHideGraph()
```

AST · строки 3225–3229

```
3227 Записывает в AssetEditorPrivate::bShowGraphOverride значение !AssetEditorPrivate::bShowGraphOverride
3228 Вызывает UpdateEnabledTabs()
```

<a id="sym-676974"></a>

## Metasound::Editor::FEditor::ExecuteNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3231 · function

```
void Metasound::Editor::FEditor::ExecuteNode(UEdGraphNode * InNode)
```

AST · строки 3231–3265

```
3233 Объявляет — using namespace Metasound;
3234 Объявляет — using namespace Metasound::Frontend;
3236 Если (!GEditor)
3238   Завершает вызов без значения
3241 Если (UAssetEditorSubsystem* AssetSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
3243   Если (UMetasoundEditorGraphExternalNode* ExternalNode = Cast<UMetasoundEditorGraphExternalNode>(InNode))
3245     Если (const FMetasoundFrontendClass* Class = ExternalNode->GetFrontendClass())
3250       Если (Class->Metadata.GetType() == EMetasoundFrontendClassType::External)
3252         Объявляет — IMetasoundEditorModule& MetaSoundEditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
3253         Если (!MetaSoundEditorModule.IsRestrictedMode())
3255           Объявляет — const FMetaSoundAssetKey AssetKey(Class->Metadata);
3256           Если (const FMetasoundAssetBase* Asset = IMetaSoundAssetManager::GetChecked().FindAsset(AssetKey))
3258             Вызывает AssetSubsystem->OpenEditorForAsset(Asset->GetOwningAsset())
```

<a id="sym-676975"></a>

## Metasound::Editor::FEditor::EditObjectSettings

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3267 · function

```
void Metasound::Editor::FEditor::EditObjectSettings()
```

AST · строки 3267–3286

```
3269 Если (GraphMembersMenu.IsValid())
3271   Вызывает GraphMembersMenu->SelectItemByName(FName())
3274 Если (MetasoundGraphEditor.IsValid())
3276   Записывает в bManuallyClearingGraphSelection значение true
3277   Вызывает MetasoundGraphEditor->ClearSelectionSet()
3278   Записывает в bManuallyClearingGraphSelection значение false
3284 Вызывает SetSelection({ })
3285 Вызывает SetSelection({ GetMetasoundObject() })
```

<a id="sym-676976"></a>

## Metasound::Editor::FEditor::ShowConvertFromConfigDialog

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3288 · function

```
void Metasound::Editor::FEditor::ShowConvertFromConfigDialog()
```

AST · строки 3288–3366

```
3290 Объявляет — using namespace Frontend;
3292 Вызывает check(GEditor)
3294 Если (Builder.IsValid())
3296   Объявляет — TSharedPtr<SWindow> DialogWindow = SNew(SWindow) .Title(LOCTEXT("ConvertMetaSoundTemplatePrompt", "Convert From MetaSound Template?")) .SupportsMinimize(false) .SupportsMaximize(false) .SizingRule(ESizingRule::Autosized) .AutoCenter(EAutoCenter::PreferredWorkArea);
3304   Объявляет — TSharedPtr<SBox> DialogContent = SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) [ SNew(SButton) .Text(LOCTEXT("MetasoundConvertFromConfigDialogAccept", "Accept")) .OnClicked_Lambda([this, &DialogWindow]() { if (FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder(); DocBuilder.IsValid()) { const UScriptStruct* ScriptStruct = DocBuilder.GetConstDocumentTemplate().GetScriptStruct(); const FText DisplayName = ScriptStruct ? ScriptStruct->GetDisplayNameText() : LOCTEXT("EmptyConfigName", "Unset"); const FScopedTransaction Transaction(FText::Format(LOCTEXT("ConvertFromTemplateFormat", "Convert From '{0}' Template"), DisplayName)); GetMetasoundObject()->Modify(); EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed; DocBuilder.SetTemplate({ }); DocBuilder.ConfigureDocument(); ReloadAllDocTemplateTabs(); UpdateEnabledTabs(); } if (UToolMenus* ToolMenus = UToolMenus::Get()) { ToolMenus->RefreshAllWidgets(); } RefreshGraphMemberMenu(); RefreshDetails(); DialogWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SButton) .Text(LOCTEXT("MetasoundConvertFromConfigDialogCancel", "Cancel")) .OnClicked_Lambda([&DialogWindow]() { DialogWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] ];
3362   Вызывает DialogWindow->SetContent(DialogContent.ToSharedRef())
3364   Вызывает FSlateApplication::Get().AddModalWindow(DialogWindow.ToSharedRef(), GetGraphEditor())
```

<a id="sym-676977"></a>

## Metasound::Editor::FEditor::ShowConvertFromConfigDialog::__anone2013e002a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3318 · function

```
Metasound::Editor::FEditor::ShowConvertFromConfigDialog::__anone2013e002a02()
```

Лямбда AST · строки 3318–3344

```
3317 Захват лямбды — [this, &DialogWindow]
3319 Если (FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder(); DocBuilder.IsValid())
3321   Объявляет — const UScriptStruct* ScriptStruct = DocBuilder.GetConstDocumentTemplate().GetScriptStruct();
3322   Объявляет — const FText DisplayName = ScriptStruct ? ScriptStruct->GetDisplayNameText() : LOCTEXT("EmptyConfigName", "Unset");
3323   Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("ConvertFromTemplateFormat", "Convert From '{0}' Template"), DisplayName));
3325   Вызывает GetMetasoundObject()->Modify()
3326   Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
3327   Вызывает DocBuilder.SetTemplate({ })
3328   Вызывает DocBuilder.ConfigureDocument()
3329   Вызывает ReloadAllDocTemplateTabs()
3330   Вызывает UpdateEnabledTabs()
3333 Если (UToolMenus* ToolMenus = UToolMenus::Get())
3335   Вызывает ToolMenus->RefreshAllWidgets()
3338 Вызывает RefreshGraphMemberMenu()
3339 Вызывает RefreshDetails()
3341 Вызывает DialogWindow->RequestDestroyWindow()
3343 Возвращает FReply::Handled()
```

<a id="sym-676978"></a>

## Metasound::Editor::FEditor::ShowConvertFromConfigDialog::__anone2013e002b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3354 · function

```
Metasound::Editor::FEditor::ShowConvertFromConfigDialog::__anone2013e002b02()
```

Лямбда AST · строки 3354–3358

```
3353 Захват лямбды — [&DialogWindow]
3355 Вызывает DialogWindow->RequestDestroyWindow()
3357 Возвращает FReply::Handled()
```

<a id="sym-676979"></a>

## Metasound::Editor::FEditor::EditSourceSettings

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3368 · function

```
void Metasound::Editor::FEditor::EditSourceSettings()
```

AST · строки 3368–3377

```
3370 Если (UMetasoundEditorSettings* EditorSettings = GetMutableDefault<UMetasoundEditorSettings>())
3372   Записывает в EditorSettings->DetailView значение EMetasoundActiveDetailView::General
3375 Вызывает EditObjectSettings()
3376 Вызывает RefreshDetails()
```

<a id="sym-676980"></a>

## Metasound::Editor::FEditor::EditMetasoundSettings

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3379 · function

```
void Metasound::Editor::FEditor::EditMetasoundSettings()
```

AST · строки 3379–3388

```
3381 Если (UMetasoundEditorSettings* EditorSettings = GetMutableDefault<UMetasoundEditorSettings>())
3383   Записывает в EditorSettings->DetailView значение EMetasoundActiveDetailView::Metasound
3386 Вызывает EditObjectSettings()
3387 Вызывает RefreshDetails()
```

<a id="sym-676981"></a>

## Metasound::Editor::FEditor::SyncInBrowser

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3390 · function

```
void Metasound::Editor::FEditor::SyncInBrowser()
```

AST · строки 3390–3407

```
3392 Объявляет — TArray<UObject*> ObjectsToSync;
3394 Объявляет — const FGraphPanelSelectionSet SelectedNodes = MetasoundGraphEditor->GetSelectedNodes();
3395 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
3400 Если (!ObjectsToSync.Num())
3402   Вызывает ObjectsToSync.Add(GetMetasoundObject())
3405 Вызывает check(GEditor)
3406 Вызывает GEditor->SyncBrowserToObjects(ObjectsToSync)
```

<a id="sym-676982"></a>

## Metasound::Editor::FEditor::AddInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3409 · function

```
void Metasound::Editor::FEditor::AddInput()
```

AST · строки 3409–3411

```
3410 Пустое тело функции.
```

<a id="sym-676983"></a>

## Metasound::Editor::FEditor::CanAddInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3413 · function

```
bool Metasound::Editor::FEditor::CanAddInput() const
```

AST · строки 3413–3416

```
3415 Возвращает MetasoundGraphEditor->GetSelectedNodes().Num() == 1
```

<a id="sym-676984"></a>

## Metasound::Editor::FEditor::OnCreateComment

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3418 · function

```
void Metasound::Editor::FEditor::OnCreateComment()
```

AST · строки 3418–3429

```
3420 Если (MetasoundGraphEditor.IsValid())
3422   Объявляет — UEdGraph* Graph = MetasoundGraphEditor->GetCurrentGraph();
3423   Если (Graph && IsGraphEditable())
3425     Объявляет — FMetasoundGraphSchemaAction_NewComment CommentAction;
3426     Вызывает CommentAction.PerformAction(Graph, nullptr, MetasoundGraphEditor->GetPasteLocation2f())
```

<a id="sym-676985"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3431 · function

```
void Metasound::Editor::FEditor::CreateGraphEditorWidget(UObject & MetaSound)
```

AST · строки 3431–3573

```
3433 Если (!GraphEditorCommands.IsValid())
3435   Записывает в GraphEditorCommands значение MakeShared<FUICommandList>()
3437   Вызывает GraphEditorCommands->MapAction(FEditorCommands::Get().BrowserSync, FExecuteAction::CreateSP(this, &FEditor::SyncInBrowser))
3440   Вызывает GraphEditorCommands->MapAction(FEditorCommands::Get().EditMetasoundSettings, FExecuteAction::CreateSP(this, &FEditor::EditMetasoundSettings))
3443   Если (MetaSound.IsA<UMetaSoundSource>())
3445     Вызывает GraphEditorCommands->MapAction(FEditorCommands::Get().EditSourceSettings, FExecuteAction::CreateSP(this, &FEditor::EditSourceSettings))
3449   Вызывает GraphEditorCommands->MapAction(FEditorCommands::Get().AddInput, FExecuteAction::CreateSP(this, &FEditor::AddInput), FCanExecuteAction::CreateSP(this, &FEditor::CanAddInput))
3453   Вызывает GraphEditorCommands->MapAction(FEditorCommands::Get().PromoteAllToCommonInputs, FExecuteAction::CreateSP(this, &FEditor::PromoteAllToCommonInputs), FCanExecuteAction::CreateSP(this, &FEditor::CanPromoteAllToCommonInputs))
3457   Вызывает GraphEditorCommands->MapAction(FEditorCommands::Get().PromoteAllToInput, FExecuteAction::CreateSP(this, &FEditor::PromoteAllToInputs), FCanExecuteAction::CreateSP(this, &FEditor::CanPromoteAllToInputs))
3462   Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().SelectAll, FExecuteAction::CreateLambda([this]() { MetasoundGraphEditor->SelectAllNodes(); }))
3465   Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &FEditor::CopySelectedNodes))
3468   Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &FEditor::CutSelectedNodes), FCanExecuteAction::CreateLambda([this]() { return CanDeleteNodes(); }))
3472   Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Paste, FExecuteAction::CreateLambda([this]() { PasteNodes(); }), FCanExecuteAction::CreateSP(this, &FEditor::CanPasteNodes))
3476   Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &FEditor::DeleteSelectedNodes), FCanExecuteAction::CreateLambda([this]() { return CanDeleteNodes(); }))
3480   Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Duplicate, FExecuteAction::CreateLambda([this] { DuplicateNodes(); }), FCanExecuteAction::CreateLambda([this]() { return CanDuplicateNodes(); }))
3484   Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Rename, FExecuteAction::CreateLambda([this] { RenameSelectedNode(); }), FCanExecuteAction::CreateLambda([this]() { return CanRenameSelectedNodes(); }))
3488   Вызывает GraphEditorCommands->MapAction(FEditorCommands::Get().PromoteToInput, FExecuteAction::CreateLambda([this] { PromoteToInput(); }), FCanExecuteAction::CreateLambda([this]() { return CanPromoteToInput(); }))
3492   Вызывает GraphEditorCommands->MapAction(FEditorCommands::Get().PromoteToOutput, FExecuteAction::CreateLambda([this] { PromoteToOutput(); }), FCanExecuteAction::CreateLambda([this]() { return CanPromoteToOutput(); }))
3496   Вызывает GraphEditorCommands->MapAction(FEditorCommands::Get().PromoteToVariable, FExecuteAction::CreateLambda([this] { PromoteToVariable(); }), FCanExecuteAction::CreateLambda([this]() { return CanPromoteToVariable(); }))
3500   Вызывает GraphEditorCommands->MapAction(FEditorCommands::Get().PromoteToDeferredVariable, FExecuteAction::CreateLambda([this] { PromoteToDeferredVariable(); }), FCanExecuteAction::CreateLambda([this]() { return CanPromoteToDeferredVariable(); }))
3504   Вызывает GraphEditorCommands->MapAction(FEditorCommands::Get().CopySelectionAsConfiguratorCodeToClipboard, FExecuteAction::CreateSP(this, &FEditor::CopySelectionAsConfiguratorCodeToClipboard))
3507   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().HideNoConnectionPins, FExecuteAction::CreateSP(this, &FEditor::HideUnconnectedPins))
3510   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().ShowAllPins, FExecuteAction::CreateSP(this, &FEditor::ShowUnconnectedPins))
3514   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesTop, FExecuteAction::CreateLambda([this]() { MetasoundGraphEditor->OnAlignTop(); }))
3517   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesMiddle, FExecuteAction::CreateLambda([this]() { MetasoundGraphEditor->OnAlignMiddle(); }))
3520   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesBottom, FExecuteAction::CreateLambda([this]() { MetasoundGraphEditor->OnAlignBottom(); }))
3523   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesLeft, FExecuteAction::CreateLambda([this]() { MetasoundGraphEditor->OnAlignLeft(); }))
3526   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesCenter, FExecuteAction::CreateLambda([this]() { MetasoundGraphEditor->OnAlignCenter(); }))
3529   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesRight, FExecuteAction::CreateLambda([this]() { MetasoundGraphEditor->OnAlignRight(); }))
3532   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().StraightenConnections, FExecuteAction::CreateLambda([this]() { MetasoundGraphEditor->OnStraightenConnections(); }))
3536   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().DistributeNodesHorizontally, FExecuteAction::CreateLambda([this]() { MetasoundGraphEditor->OnDistributeNodesH(); }))
3539   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().DistributeNodesVertically, FExecuteAction::CreateLambda([this]() { MetasoundGraphEditor->OnDistributeNodesV(); }))
3543   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().CreateComment, FExecuteAction::CreateSP(this, &FEditor::OnCreateComment))
3546   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().FindReferences, FExecuteAction::CreateSP(this, &FEditor::FindSelectedNodeInGraph))
3549   Вызывает GraphEditorCommands->MapAction(FEditorCommands::Get().UpdateNodeClass, FExecuteAction::CreateSP(this, &FEditor::UpdateSelectedNodeClasses))
3552   Вызывает GraphEditorCommands->MapAction(FEditorCommands::Get().CopySelectionAsConfiguratorCodeToClipboard, FExecuteAction::CreateSP(this, &FEditor::CopySelectionAsConfiguratorCodeToClipboard))
3556 Объявляет — SGraphEditor::FGraphEditorEvents GraphEvents;
3557 Записывает в GraphEvents.OnCreateActionMenuAtLocation значение SGraphEditor::FOnCreateActionMenuAtLocation::CreateSP(this, &FEditor::OnCreateGraphActionMenu)
3558 Записывает в GraphEvents.OnNodeDoubleClicked значение FSingleNodeEvent::CreateSP(this, &FEditor::ExecuteNode)
3559 Записывает в GraphEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &FEditor::OnSelectedNodesChanged)
3560 Записывает в GraphEvents.OnTextCommitted значение FOnNodeTextCommitted::CreateSP(this, &FEditor::OnNodeTitleCommitted)
3562 Объявляет — FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&MetaSound);
3563 Вызывает check(MetaSoundAsset)
3565 Вызывает SAssignNew(MetasoundGraphEditor, SGraphEditor) .AdditionalCommands(GraphEditorCommands) .Appearance(this, &FEditor::GetGraphAppearance) .AutoExpandActionMenu(true) .GraphEvents(GraphEvents) .GraphToEdit(MetaSoundAsset->GetGraph()) .IsEditable(this, &FEditor::IsGraphEditable) .ShowGraphStateOverlay(false)
```

<a id="sym-676986"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e002c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3463 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e002c02()
```

Лямбда AST · строки 3463–3463

```
3463 Захват лямбды — [this]
3463 Вызывает MetasoundGraphEditor->SelectAllNodes()
```

<a id="sym-676987"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e002d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3470 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e002d02()
```

Лямбда AST · строки 3470–3470

```
3470 Захват лямбды — [this]
3470 Возвращает CanDeleteNodes()
```

<a id="sym-676988"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e002e02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3473 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e002e02()
```

Лямбда AST · строки 3473–3473

```
3473 Захват лямбды — [this]
3473 Вызывает PasteNodes()
```

<a id="sym-676989"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e002f02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3478 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e002f02()
```

Лямбда AST · строки 3478–3478

```
3478 Захват лямбды — [this]
3478 Возвращает CanDeleteNodes()
```

<a id="sym-676990"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003002

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3481 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003002
```

Лямбда AST · строки 3481–3481

```
3481 Захват лямбды — [this]
3481 Вызывает DuplicateNodes()
```

<a id="sym-676991"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3482 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003102()
```

Лямбда AST · строки 3482–3482

```
3482 Захват лямбды — [this]
3482 Возвращает CanDuplicateNodes()
```

<a id="sym-676992"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3485 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003202
```

Лямбда AST · строки 3485–3485

```
3485 Захват лямбды — [this]
3485 Вызывает RenameSelectedNode()
```

<a id="sym-676993"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3486 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003302()
```

Лямбда AST · строки 3486–3486

```
3486 Захват лямбды — [this]
3486 Возвращает CanRenameSelectedNodes()
```

<a id="sym-676994"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3489 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003402
```

Лямбда AST · строки 3489–3489

```
3489 Захват лямбды — [this]
3489 Вызывает PromoteToInput()
```

<a id="sym-676995"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3490 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003502()
```

Лямбда AST · строки 3490–3490

```
3490 Захват лямбды — [this]
3490 Возвращает CanPromoteToInput()
```

<a id="sym-676996"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3493 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003602
```

Лямбда AST · строки 3493–3493

```
3493 Захват лямбды — [this]
3493 Вызывает PromoteToOutput()
```

<a id="sym-676997"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3494 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003702()
```

Лямбда AST · строки 3494–3494

```
3494 Захват лямбды — [this]
3494 Возвращает CanPromoteToOutput()
```

<a id="sym-676998"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3497 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003802
```

Лямбда AST · строки 3497–3497

```
3497 Захват лямбды — [this]
3497 Вызывает PromoteToVariable()
```

<a id="sym-676999"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3498 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003902()
```

Лямбда AST · строки 3498–3498

```
3498 Захват лямбды — [this]
3498 Возвращает CanPromoteToVariable()
```

<a id="sym-677000"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3501 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003a02
```

Лямбда AST · строки 3501–3501

```
3501 Захват лямбды — [this]
3501 Вызывает PromoteToDeferredVariable()
```

