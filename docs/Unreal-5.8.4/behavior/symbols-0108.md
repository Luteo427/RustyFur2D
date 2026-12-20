# Записи 107001–108000

[По модулям](README.md) · [Предыдущий том](symbols-0107.md) · [Следующий том](symbols-0109.md)

<a id="sym-107001"></a>

## UE::Cameras::FCameraNodeEvaluator::~FCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 299 · prototype

```
UE::Cameras::FCameraNodeEvaluator::~FCameraNodeEvaluator()
```

Явное объявление · строки 299–299

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-107002"></a>

## UE::Cameras::FCameraNodeEvaluator::Build

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 302 · prototype

```
void UE::Cameras::FCameraNodeEvaluator::Build(const FCameraNodeEvaluatorBuildParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104329)

Комментарий исходника

```
Called to build any children evaluators.
```

<a id="sym-107003"></a>

## UE::Cameras::FCameraNodeEvaluator::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 305 · prototype

```
void UE::Cameras::FCameraNodeEvaluator::Initialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104330)

Комментарий исходника

```
Initialize this evaluator and all its descendants.
```

<a id="sym-107004"></a>

## UE::Cameras::FCameraNodeEvaluator::Teardown

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 308 · prototype

```
void UE::Cameras::FCameraNodeEvaluator::Teardown(const FCameraNodeEvaluatorTeardownParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104331)

Комментарий исходника

```
Tear down this evaluator and all its descendants.
```

<a id="sym-107005"></a>

## UE::Cameras::FCameraNodeEvaluator::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 311 · prototype

```
void UE::Cameras::FCameraNodeEvaluator::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0105.md#sym-104332)

Комментарий исходника

```
Collect referenced UObjects for this node and all its descendants.
```

<a id="sym-107006"></a>

## UE::Cameras::FCameraNodeEvaluator::GetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 314 · prototype

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FCameraNodeEvaluator::GetChildren()
```

[Разбор связанной реализации](symbols-0105.md#sym-104333)

Комментарий исходника

```
Get the list of children under this evaluator.
```

<a id="sym-107007"></a>

## UE::Cameras::FCameraNodeEvaluator::UpdateParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 317 · prototype

```
void UE::Cameras::FCameraNodeEvaluator::UpdateParameters(const FCameraBlendedParameterUpdateParams & Params,FCameraBlendedParameterUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104334)

Комментарий исходника

```
Called to update and store the blended parameters for this node.
```

<a id="sym-107008"></a>

## UE::Cameras::FCameraNodeEvaluator::Run

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 320 · prototype

```
void UE::Cameras::FCameraNodeEvaluator::Run(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104335)

Комментарий исходника

```
Run this evaluator.
```

<a id="sym-107009"></a>

## UE::Cameras::FCameraNodeEvaluator::ExecuteOperation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 323 · prototype

```
void UE::Cameras::FCameraNodeEvaluator::ExecuteOperation(const FCameraOperationParams & Params,FCameraOperation & Operation)
```

[Разбор связанной реализации](symbols-0105.md#sym-104336)

Комментарий исходника

```
Execute an IK operation.
```

<a id="sym-107010"></a>

## UE::Cameras::FCameraNodeEvaluator::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 326 · prototype

```
void UE::Cameras::FCameraNodeEvaluator::Serialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104337)

Комментарий исходника

```
Serializes the state of this evaluator.
```

<a id="sym-107011"></a>

## UE::Cameras::FCameraNodeEvaluator::GetNodeEvaluatorFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 329 · function

```
ECameraNodeEvaluatorFlags UE::Cameras::FCameraNodeEvaluator::GetNodeEvaluatorFlags() const
```

AST · строки 329–329

```
329 Возвращает PrivateFlags
```

<a id="sym-107012"></a>

## UE::Cameras::FCameraNodeEvaluator::GetCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 332 · function

```
const UCameraNode * UE::Cameras::FCameraNodeEvaluator::GetCameraNode() const
```

AST · строки 332–332

```
332 Возвращает PrivateCameraNode
```

<a id="sym-107013"></a>

## UE::Cameras::FCameraNodeEvaluator::GetCameraNodeAs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 336 · function

```
const CameraNodeType * UE::Cameras::FCameraNodeEvaluator::GetCameraNodeAs() const
```

AST · строки 336–339

```
338 Возвращает Cast<CameraNodeType>(PrivateCameraNode)
```

<a id="sym-107014"></a>

## UE::Cameras::FCameraNodeEvaluator::DrawEditorPreview

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 342 · prototype

```
void UE::Cameras::FCameraNodeEvaluator::DrawEditorPreview(const FCameraEditorPreviewDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0105.md#sym-104338)

<a id="sym-107015"></a>

## UE::Cameras::FCameraNodeEvaluator::BuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 347 · prototype

```
void UE::Cameras::FCameraNodeEvaluator::BuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0105.md#sym-104339)

Комментарий исходника

```
Called to create debug blocks for this node evaluator.
```

<a id="sym-107016"></a>

## UE::Cameras::FCameraNodeEvaluator::SetPrivateCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 353 · prototype

```
void UE::Cameras::FCameraNodeEvaluator::SetPrivateCameraNode(TObjectPtr<const UCameraNode> InCameraNode)
```

[Разбор связанной реализации](symbols-0105.md#sym-104326)

Комментарий исходника

```
Internal API.
```

<a id="sym-107017"></a>

## UE::Cameras::FCameraNodeEvaluator::SetNodeEvaluatorFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 361 · prototype

```
void UE::Cameras::FCameraNodeEvaluator::SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags InFlags)
```

[Разбор связанной реализации](symbols-0105.md#sym-104328)

Комментарий исходника

```
Sets the flags for this evaluator.
Can be called from the constructor, or during OnInitialize().
```

<a id="sym-107018"></a>

## UE::Cameras::FCameraNodeEvaluator::AddNodeEvaluatorFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 368 · prototype

```
void UE::Cameras::FCameraNodeEvaluator::AddNodeEvaluatorFlags(ECameraNodeEvaluatorFlags InFlags)
```

[Разбор связанной реализации](symbols-0105.md#sym-104327)

Комментарий исходника

```
Adds flags for this evaluator.
Evaluators default to having all flags enabled, so this is mostly only for re-adding a
flag that was removed by a base class.
```

<a id="sym-107019"></a>

## UE::Cameras::FCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 373 · function

```
void UE::Cameras::FCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

AST · строки 373–373

```
373 Пустое тело функции.
```

<a id="sym-107020"></a>

## UE::Cameras::FCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 376 · function

```
void UE::Cameras::FCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 376–376

```
376 Пустое тело функции.
```

<a id="sym-107021"></a>

## UE::Cameras::FCameraNodeEvaluator::OnTeardown

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 379 · function

```
void UE::Cameras::FCameraNodeEvaluator::OnTeardown(const FCameraNodeEvaluatorTeardownParams & Params)
```

AST · строки 379–379

```
379 Пустое тело функции.
```

<a id="sym-107022"></a>

## UE::Cameras::FCameraNodeEvaluator::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 382 · function

```
void UE::Cameras::FCameraNodeEvaluator::OnAddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 382–382

```
382 Пустое тело функции.
```

<a id="sym-107023"></a>

## UE::Cameras::FCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 385 · function

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FCameraNodeEvaluator::OnGetChildren()
```

Возвращает результат FCameraNodeEvaluatorChildrenView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–385

```
385 Возвращает FCameraNodeEvaluatorChildrenView()
```

<a id="sym-107024"></a>

## UE::Cameras::FCameraNodeEvaluator::OnUpdateParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 391 · function

```
void UE::Cameras::FCameraNodeEvaluator::OnUpdateParameters(const FCameraBlendedParameterUpdateParams & Params,FCameraBlendedParameterUpdateResult & OutResult)
```

AST · строки 391–391

```
391 Пустое тело функции.
```

<a id="sym-107025"></a>

## UE::Cameras::FCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 396 · function

```
void UE::Cameras::FCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 396–396

```
396 Пустое тело функции.
```

<a id="sym-107026"></a>

## UE::Cameras::FCameraNodeEvaluator::OnExecuteOperation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 402 · function

```
void UE::Cameras::FCameraNodeEvaluator::OnExecuteOperation(const FCameraOperationParams & Params,FCameraOperation & Operation)
```

AST · строки 402–402

```
402 Пустое тело функции.
```

<a id="sym-107027"></a>

## UE::Cameras::FCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 408 · function

```
void UE::Cameras::FCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 408–408

```
408 Пустое тело функции.
```

<a id="sym-107028"></a>

## UE::Cameras::FCameraNodeEvaluator::OnDrawEditorPreview

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 411 · function

```
void UE::Cameras::FCameraNodeEvaluator::OnDrawEditorPreview(const FCameraEditorPreviewDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 411–411

```
411 Пустое тело функции.
```

<a id="sym-107029"></a>

## UE::Cameras::FCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 416 · prototype

```
void UE::Cameras::FCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0105.md#sym-104340)

Комментарий исходника

```
Called to create debug blocks for this node evaluator.
```

<a id="sym-107030"></a>

## UE::Cameras::TCameraNodeEvaluator::GetCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 444 · function

```
const CameraNodeType * UE::Cameras::TCameraNodeEvaluator::GetCameraNode() const
```

AST · строки 444–447

```
446 Возвращает GetCameraNodeAs<CameraNodeType>()
```

<a id="sym-107031"></a>

## UE::Cameras::FCameraNodeEvaluatorBuildParams::BuildEvaluatorAs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 453 · function

```
EvaluatorType * UE::Cameras::FCameraNodeEvaluatorBuildParams::BuildEvaluatorAs(const UCameraNode * InNode) const
```

AST · строки 453–460

```
455 Если (FCameraNodeEvaluator* NewEvaluator = BuildEvaluator(InNode))
457   Возвращает NewEvaluator->CastThisChecked<EvaluatorType>()
459 Возвращает nullptr
```

<a id="sym-107032"></a>

## UE::Cameras::FCameraNodeEvaluatorBuilder::FCameraNodeEvaluatorBuilder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorBuilder.h, строка 13 · function

```
UE::Cameras::FCameraNodeEvaluatorBuilder::FCameraNodeEvaluatorBuilder(FCameraNodeEvaluatorStorage & InStorage)
```

AST · строки 13–15

```
14 Инициализирует — : Storage(InStorage)
15 Пустое тело функции.
```

<a id="sym-107033"></a>

## UE::Cameras::FCameraNodeEvaluatorBuilder::BuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorBuilder.h, строка 19 · prototype

```
EvaluatorType * UE::Cameras::FCameraNodeEvaluatorBuilder::BuildEvaluator(ArgTypes &&...InArgs)
```

[Разбор связанной реализации](symbols-0108.md#sym-107034)

Комментарий исходника

```
Builds a camera node evaluator of a given type.
```

<a id="sym-107034"></a>

## UE::Cameras::FCameraNodeEvaluatorBuilder::BuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorBuilder.h, строка 27 · function

```
EvaluatorType * UE::Cameras::FCameraNodeEvaluatorBuilder::BuildEvaluator(ArgTypes &&...InArgs)
```

AST · строки 27–30

```
29 Возвращает Storage.BuildEvaluator<EvaluatorType>(Forward<ArgTypes>(InArgs)...)
```

<a id="sym-107035"></a>

## operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorFwd.h, строка 37 · function

```
bool operator ==(const FCameraNodeEvaluatorAllocationInfo & A,const FCameraNodeEvaluatorAllocationInfo & B)
```

AST · строки 37–41

```
39 Возвращает A.TotalSizeof == B.TotalSizeof && A.MaxAlignof == B.MaxAlignof
```

<a id="sym-107036"></a>

## TCameraNodeEvaluatorAllocationInfo::TCameraNodeEvaluatorAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorFwd.h, строка 58 · function

```
TCameraNodeEvaluatorAllocationInfo::TCameraNodeEvaluatorAllocationInfo()
```

AST · строки 58–62

```
60 Записывает в TotalSizeof значение sizeof(EvaluatorType)
61 Записывает в MaxAlignof значение alignof(EvaluatorType)
```

<a id="sym-107037"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::FCameraNodeEvaluatorHierarchy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorHierarchy.h, строка 21 · prototype

```
UE_API UE::Cameras::FCameraNodeEvaluatorHierarchy::FCameraNodeEvaluatorHierarchy()
```

[Разбор связанной реализации](symbols-0105.md#sym-104341)

Комментарий исходника

```
Builds an empty hierarchy.
```

<a id="sym-107038"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::FCameraNodeEvaluatorHierarchy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorHierarchy.h, строка 23 · prototype

```
UE_API UE::Cameras::FCameraNodeEvaluatorHierarchy::FCameraNodeEvaluatorHierarchy(FCameraNodeEvaluator * InRootEvaluator)
```

[Разбор связанной реализации](symbols-0105.md#sym-104342)

Комментарий исходника

```
Builds a hierarchy starting from the given root evaluator.
```

<a id="sym-107039"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::GetFlattenedHierarchy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorHierarchy.h, строка 26 · prototype

```
UE_API TArrayView<FCameraNodeEvaluator * const> UE::Cameras::FCameraNodeEvaluatorHierarchy::GetFlattenedHierarchy() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104343)

Комментарий исходника

```
Get the list of evaluators in depth-first order.
```

<a id="sym-107040"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::GetFlattenedHierarchy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorHierarchy.h, строка 29 · prototype

```
UE_API void UE::Cameras::FCameraNodeEvaluatorHierarchy::GetFlattenedHierarchy(ECameraNodeEvaluatorFlags FilterFlags,TArray<FCameraNodeEvaluator * > OutEvaluators) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104344)

Комментарий исходника

```
Get the list of evaluators matching the given evaluator flags, in depth-first order.
```

<a id="sym-107041"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::Build

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorHierarchy.h, строка 34 · prototype

```
UE_API void UE::Cameras::FCameraNodeEvaluatorHierarchy::Build(FCameraNodeEvaluator * InRootEvaluator)
```

[Разбор связанной реализации](symbols-0105.md#sym-104345)

Комментарий исходника

```
Builds a hierarchy starting from the given root evaluator.
```

<a id="sym-107042"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::Append

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorHierarchy.h, строка 36 · prototype

```
UE_API void UE::Cameras::FCameraNodeEvaluatorHierarchy::Append(FCameraNodeEvaluator * InRootEvaluator)
```

[Разбор связанной реализации](symbols-0105.md#sym-104346)

Комментарий исходника

```
Append another hierarchy to the existing hierarchy, starting from the given root evaluator.
```

<a id="sym-107043"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::AppendTagged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorHierarchy.h, строка 38 · prototype

```
UE_API void UE::Cameras::FCameraNodeEvaluatorHierarchy::AppendTagged(const FName TaggedRangeName,FCameraNodeEvaluator * InRootEvaluator)
```

[Разбор связанной реализации](symbols-0105.md#sym-104347)

Комментарий исходника

```
Append and tag another hierarchy to the existing hierarchy, starting from the given root evaluator.
```

<a id="sym-107044"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::AddEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorHierarchy.h, строка 40 · prototype

```
UE_API void UE::Cameras::FCameraNodeEvaluatorHierarchy::AddEvaluator(FCameraNodeEvaluator * Evaluator)
```

[Разбор связанной реализации](symbols-0105.md#sym-104348)

Комментарий исходника

```
Add an evaluator to the existing hierarchy.
```

<a id="sym-107045"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorHierarchy.h, строка 42 · prototype

```
UE_API void UE::Cameras::FCameraNodeEvaluatorHierarchy::Reset()
```

[Разбор связанной реализации](symbols-0105.md#sym-104349)

Комментарий исходника

```
Resets this object to an emtpy hierarchy.
```

<a id="sym-107046"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::ForEachEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorHierarchy.h, строка 48 · function

```
void UE::Cameras::FCameraNodeEvaluatorHierarchy::ForEachEvaluator(PredicateClass && Predicate) const
```

AST · строки 48–54

```
50 Перебор — for (FCameraNodeEvaluator* Evaluator : FlattenedHierarchy)
52   Вызывает Predicate(Evaluator)
```

<a id="sym-107047"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::ForEachEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorHierarchy.h, строка 58 · function

```
void UE::Cameras::FCameraNodeEvaluatorHierarchy::ForEachEvaluator(const FName TaggedRangeName,PredicateClass && Predicate) const
```

AST · строки 58–66

```
60 Объявляет — const FTaggedRange& TaggedRange = TaggedRanges.FindChecked(TaggedRangeName);
61 Цикл — for (int32 Index = TaggedRange.StartIndex; Index < TaggedRange.EndIndex; ++Index)
63   Объявляет — FCameraNodeEvaluator* Evaluator(FlattenedHierarchy[Index]);
64   Вызывает Predicate(Evaluator)
```

<a id="sym-107048"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::ForEachEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorHierarchy.h, строка 73 · function

```
void UE::Cameras::FCameraNodeEvaluatorHierarchy::ForEachEvaluator(ECameraNodeEvaluatorFlags FilterFlags,PredicateClass && Predicate) const
```

AST · строки 73–82

```
75 Перебор — for (FCameraNodeEvaluator* Evaluator : FlattenedHierarchy)
77   Если (EnumHasAllFlags(Evaluator->GetNodeEvaluatorFlags(), FilterFlags))
79     Вызывает Predicate(Evaluator)
```

<a id="sym-107049"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::ForEachEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorHierarchy.h, строка 89 · function

```
void UE::Cameras::FCameraNodeEvaluatorHierarchy::ForEachEvaluator(const FName TaggedRangeName,ECameraNodeEvaluatorFlags FilterFlags,PredicateClass && Predicate) const
```

AST · строки 89–100

```
91 Объявляет — const FTaggedRange& TaggedRange = TaggedRanges.FindChecked(TaggedRangeName);
92 Цикл — for (int32 Index = TaggedRange.StartIndex; Index < TaggedRange.EndIndex; ++Index)
94   Объявляет — FCameraNodeEvaluator* Evaluator(FlattenedHierarchy[Index]);
95   Если (EnumHasAllFlags(Evaluator->GetNodeEvaluatorFlags(), FilterFlags))
97     Вызывает Predicate(Evaluator)
```

<a id="sym-107050"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::CallUpdateParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorHierarchy.h, строка 105 · prototype

```
UE_API void UE::Cameras::FCameraNodeEvaluatorHierarchy::CallUpdateParameters(const FCameraBlendedParameterUpdateParams & Params,FCameraBlendedParameterUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104350)

Комментарий исходника

```
Helper method to call UpdateParameters on the appropriate nodes in the hierarchy.
```

<a id="sym-107051"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::CallExecuteOperation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorHierarchy.h, строка 107 · prototype

```
UE_API void UE::Cameras::FCameraNodeEvaluatorHierarchy::CallExecuteOperation(const FCameraOperationParams & Params,FCameraOperation & Operation)
```

[Разбор связанной реализации](symbols-0105.md#sym-104352)

Комментарий исходника

```
Helper method to call ExecuteOperation on the appropriate nodes in the hierarchy.
```

<a id="sym-107052"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::CallSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorHierarchy.h, строка 109 · prototype

```
UE_API void UE::Cameras::FCameraNodeEvaluatorHierarchy::CallSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104354)

Комментарий исходника

```
Helper method to call Serialize on the appropriate nodes in the hierarchy.
```

<a id="sym-107053"></a>

## UE::Cameras::FCameraNodeEvaluatorStorage::BuildEvaluatorTree

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorStorage.h, строка 41 · prototype

```
FCameraNodeEvaluatorPtr UE::Cameras::FCameraNodeEvaluatorStorage::BuildEvaluatorTree(const FCameraNodeEvaluatorTreeBuildParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104356)

Комментарий исходника

```
Build the tree of evaluators for the given tree of camera nodes.
```

<a id="sym-107054"></a>

## UE::Cameras::FCameraNodeEvaluatorStorage::DestroyEvaluatorTree

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorStorage.h, строка 44 · prototype

```
void UE::Cameras::FCameraNodeEvaluatorStorage::DestroyEvaluatorTree(bool bFreeAllocations=false)
```

[Разбор связанной реализации](symbols-0105.md#sym-104357)

Комментарий исходника

```
Destroy any allocated evaluators.
```

<a id="sym-107055"></a>

## UE::Cameras::FCameraNodeEvaluatorStorage::DestroyEvaluatorTree

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorStorage.h, строка 47 · prototype

```
void UE::Cameras::FCameraNodeEvaluatorStorage::DestroyEvaluatorTree(FCameraNodeEvaluator * InRootEvaluator,bool bResetMemory=true)
```

[Разбор связанной реализации](symbols-0105.md#sym-104358)

Комментарий исходника

```
Destroy a sub-tree of allocated evaluators.
```

<a id="sym-107056"></a>

## UE::Cameras::FCameraNodeEvaluatorStorage::GetAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorStorage.h, строка 50 · prototype

```
void UE::Cameras::FCameraNodeEvaluatorStorage::GetAllocationInfo(FCameraNodeEvaluatorAllocationInfo & OutAllocationInfo)
```

[Разбор связанной реализации](symbols-0105.md#sym-104359)

Комментарий исходника

```
Computes the currently allocated totals.
```

<a id="sym-107057"></a>

## UE::Cameras::FCameraNodeEvaluatorStorage::BuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorStorage.h, строка 54 · prototype

```
EvaluatorType * UE::Cameras::FCameraNodeEvaluatorStorage::BuildEvaluator(ArgTypes &&...InArgs)
```

[Разбор связанной реализации](symbols-0108.md#sym-107058)

Комментарий исходника

```
Build a new evaluator inside this storage.
```

<a id="sym-107058"></a>

## UE::Cameras::FCameraNodeEvaluatorStorage::BuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluatorStorage.h, строка 58 · function

```
EvaluatorType * UE::Cameras::FCameraNodeEvaluatorStorage::BuildEvaluator(ArgTypes &&...InArgs)
```

AST · строки 58–61

```
60 Возвращает Super::BuildObject<EvaluatorType>(Forward<ArgTypes>(InArgs)...)
```

<a id="sym-107059"></a>

## UE::Cameras::FCameraNodeHierarchy::FCameraNodeHierarchy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeHierarchy.h, строка 24 · prototype

```
UE_API UE::Cameras::FCameraNodeHierarchy::FCameraNodeHierarchy()
```

[Разбор связанной реализации](symbols-0105.md#sym-104360)

Комментарий исходника

```
Build an empty hierarchy.
```

<a id="sym-107060"></a>

## UE::Cameras::FCameraNodeHierarchy::FCameraNodeHierarchy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeHierarchy.h, строка 26 · prototype

```
UE_API UE::Cameras::FCameraNodeHierarchy::FCameraNodeHierarchy(UBaseCameraObject * InCameraObject)
```

[Разбор связанной реализации](symbols-0105.md#sym-104361)

Комментарий исходника

```
Build a hierarchy starting from the given camera object's root node.
```

<a id="sym-107061"></a>

## UE::Cameras::FCameraNodeHierarchy::FCameraNodeHierarchy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeHierarchy.h, строка 28 · prototype

```
UE_API UE::Cameras::FCameraNodeHierarchy::FCameraNodeHierarchy(UCameraNode * InRootCameraNode)
```

Комментарий исходника

```
Build a hierarchy starting from the given root node.
```

<a id="sym-107062"></a>

## UE::Cameras::FCameraNodeHierarchy::GetFlattenedHierarchy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeHierarchy.h, строка 31 · prototype

```
UE_API TArrayView<UCameraNode * const> UE::Cameras::FCameraNodeHierarchy::GetFlattenedHierarchy() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104362)

Комментарий исходника

```
Get the list of camera nodes in depth-first order.
```

<a id="sym-107063"></a>

## UE::Cameras::FCameraNodeHierarchy::Num

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeHierarchy.h, строка 34 · prototype

```
UE_API int32 UE::Cameras::FCameraNodeHierarchy::Num() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104363)

Комментарий исходника

```
Returns the number of camera nodes in this hierarchy.
```

<a id="sym-107064"></a>

## UE::Cameras::FCameraNodeHierarchy::Build

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeHierarchy.h, строка 39 · prototype

```
UE_API void UE::Cameras::FCameraNodeHierarchy::Build(UBaseCameraObject * InCameraObject)
```

[Разбор связанной реализации](symbols-0105.md#sym-104364)

Комментарий исходника

```
Build a hierarchy starting from the given camera object's root node.
```

<a id="sym-107065"></a>

## UE::Cameras::FCameraNodeHierarchy::Build

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeHierarchy.h, строка 41 · prototype

```
UE_API void UE::Cameras::FCameraNodeHierarchy::Build(UCameraNode * InRootCameraNode)
```

[Разбор связанной реализации](symbols-0105.md#sym-104365)

Комментарий исходника

```
Build a hierarchy starting from the given root node.
```

<a id="sym-107066"></a>

## UE::Cameras::FCameraNodeHierarchy::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeHierarchy.h, строка 43 · prototype

```
UE_API void UE::Cameras::FCameraNodeHierarchy::Reset()
```

[Разбор связанной реализации](symbols-0105.md#sym-104366)

Комментарий исходника

```
Resets this object to an empty hierarchy.
```

<a id="sym-107067"></a>

## UE::Cameras::FCameraNodeHierarchy::ForEach

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeHierarchy.h, строка 49 · function

```
void UE::Cameras::FCameraNodeHierarchy::ForEach(PredicateClass && Predicate)
```

AST · строки 49–55

```
51 Перебор — for (UCameraNode* Node : FlattenedHierarchy)
53   Вызывает Predicate(Node)
```

<a id="sym-107068"></a>

## UE::Cameras::FCameraNodeHierarchy::FindMissingConnectableObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeHierarchy.h, строка 62 · prototype

```
UE_API bool UE::Cameras::FCameraNodeHierarchy::FindMissingConnectableObjects(TArrayView<UObject * const> ConnectableObjects,TSet<UObject * > & OutMissingObjects)
```

[Разбор связанной реализации](symbols-0105.md#sym-104367)

<a id="sym-107069"></a>

## UE::Cameras::FCameraNodeHierarchy::FindMissingConnectableObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeHierarchy.h, строка 63 · prototype

```
UE_API bool UE::Cameras::FCameraNodeHierarchy::FindMissingConnectableObjects(const TSet<UObject * > ConnectableObjectsSet,TSet<UObject * > & OutMissingObjects)
```

[Разбор связанной реализации](symbols-0105.md#sym-104368)

<a id="sym-107070"></a>

## UCameraObjectInterfaceParameterBase::GetGuid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterface.h, строка 42 · function

```
const FGuid & UCameraObjectInterfaceParameterBase::GetGuid() const
```

Границы Ctags · строки 42–42

```
42 Возвращает Guid
```

<a id="sym-107071"></a>

## UCameraObjectInterfaceParameterBase::GetParameterDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterface.h, строка 45 · function

```
void UCameraObjectInterfaceParameterBase::GetParameterDefinition(FCameraObjectInterfaceParameterDefinition & OutParameterDefinition) const
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-107072"></a>

## UCameraObjectInterfaceParameterBase::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterface.h, строка 56 · prototype

```
void UCameraObjectInterfaceParameterBase::PostLoad()
```

[Разбор связанной реализации](symbols-0105.md#sym-104369)

Комментарий исходника

```
UObject interface.
```

<a id="sym-107073"></a>

## UCameraObjectInterfaceParameterBase::PostInitProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterface.h, строка 57 · prototype

```
void UCameraObjectInterfaceParameterBase::PostInitProperties()
```

[Разбор связанной реализации](symbols-0105.md#sym-104370)

<a id="sym-107074"></a>

## UCameraObjectInterfaceParameterBase::PostDuplicate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterface.h, строка 58 · prototype

```
void UCameraObjectInterfaceParameterBase::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0105.md#sym-104371)

<a id="sym-107075"></a>

## UCameraObjectInterfaceBlendableParameter::GetVariableDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterface.h, строка 125 · prototype

```
FCameraVariableDefinition UCameraObjectInterfaceBlendableParameter::GetVariableDefinition() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104372)

Комментарий исходника

```
Gets the camera variable definition for this parameter.
```

<a id="sym-107076"></a>

## UCameraObjectInterfaceBlendableParameter::GetVariableName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterface.h, строка 128 · prototype

```
FString UCameraObjectInterfaceBlendableParameter::GetVariableName() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104376)

<a id="sym-107077"></a>

## UCameraObjectInterfaceBlendableParameter::GetParameterDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterface.h, строка 132 · prototype

```
void UCameraObjectInterfaceBlendableParameter::GetParameterDefinition(FCameraObjectInterfaceParameterDefinition & OutParameterDefinition) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104373)

Комментарий исходника

```
UCameraObjectInterfaceParameterBase interface.
```

<a id="sym-107078"></a>

## UCameraObjectInterfaceDataParameter::GetDataDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterface.h, строка 163 · prototype

```
FCameraContextDataDefinition UCameraObjectInterfaceDataParameter::GetDataDefinition() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104374)

Комментарий исходника

```
Gets the camera context data definition for this parameter.
```

<a id="sym-107079"></a>

## UCameraObjectInterfaceDataParameter::GetDataName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterface.h, строка 166 · prototype

```
FString UCameraObjectInterfaceDataParameter::GetDataName() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104377)

<a id="sym-107080"></a>

## UCameraObjectInterfaceDataParameter::GetParameterDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterface.h, строка 170 · prototype

```
void UCameraObjectInterfaceDataParameter::GetParameterDefinition(FCameraObjectInterfaceParameterDefinition & OutParameterDefinition) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104375)

Комментарий исходника

```
UCameraObjectInterfaceParameterBase interface.
```

<a id="sym-107081"></a>

## FCameraObjectInterface::FindBlendableParameterByName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterface.h, строка 194 · prototype

```
UCameraObjectInterfaceBlendableParameter * FCameraObjectInterface::FindBlendableParameterByName(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104378)

Комментарий исходника

```
Finds an exposed parameter by name.
```

<a id="sym-107082"></a>

## FCameraObjectInterface::FindDataParameterByName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterface.h, строка 195 · prototype

```
UCameraObjectInterfaceDataParameter * FCameraObjectInterface::FindDataParameterByName(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104380)

<a id="sym-107083"></a>

## FCameraObjectInterface::FindBlendableParameterByGuid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterface.h, строка 198 · prototype

```
UCameraObjectInterfaceBlendableParameter * FCameraObjectInterface::FindBlendableParameterByGuid(const FGuid & ParameterGuid) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104382)

Комментарий исходника

```
Finds an exposed parameter by Guid.
```

<a id="sym-107084"></a>

## FCameraObjectInterface::FindDataParameterByGuid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterface.h, строка 199 · prototype

```
UCameraObjectInterfaceDataParameter * FCameraObjectInterface::FindDataParameterByGuid(const FGuid & ParameterGuid) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104384)

<a id="sym-107085"></a>

## FCameraObjectInterface::HasBlendableParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterface.h, строка 202 · prototype

```
bool FCameraObjectInterface::HasBlendableParameter(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104386)

Комментарий исходника

```
Returns whether an exposed parameter with the given name exists.
```

<a id="sym-107086"></a>

## FCameraObjectInterface::GetDisplayName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterface.h, строка 208 · function

```
FString FCameraObjectInterface::GetDisplayName() const
```

AST · строки 208–208

```
208 Возвращает DisplayName_DEPRECATED
```

<a id="sym-107087"></a>

## UCameraObjectInterfaceParameterGetter::GetInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterface.h, строка 240 · prototype

```
UE_API UCameraObjectInterfaceParameterBase * UCameraObjectInterfaceParameterGetter::GetInterfaceParameter() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104387)

<a id="sym-107088"></a>

## UCameraObjectInterfaceParameterGetter::GetInterfaceParameterName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterface.h, строка 242 · prototype

```
UE_API FString UCameraObjectInterfaceParameterGetter::GetInterfaceParameterName() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104388)

<a id="sym-107089"></a>

## UCameraObjectInterfaceParameterGetter::GetGraphNodePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterface.h, строка 248 · prototype

```
void UCameraObjectInterfaceParameterGetter::GetGraphNodePosition(FName InGraphName,int32 & NodePosX,int32 & NodePosY) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104389)

<a id="sym-107090"></a>

## UCameraObjectInterfaceParameterGetter::OnGraphNodeMoved

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterface.h, строка 249 · prototype

```
void UCameraObjectInterfaceParameterGetter::OnGraphNodeMoved(FName InGraphName,int32 NodePosX,int32 NodePosY,bool bMarkDirty)
```

[Разбор связанной реализации](symbols-0105.md#sym-104390)

<a id="sym-107091"></a>

## FCameraObjectInterfaceParameterDefinition::operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectInterfaceParameterDefinition.h, строка 86 · prototype

```
bool FCameraObjectInterfaceParameterDefinition::operator ==(const FCameraObjectInterfaceParameterDefinition & Other) const
```

Явное объявление · строки 86–86

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-107092"></a>

## UE::Cameras::GetTypeHash

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectRtti.h, строка 18 · function

```
uint32 UE::Cameras::GetTypeHash(FCameraObjectTypeID In)
```

AST · строки 18–21

```
20 Возвращает In.ID
```

<a id="sym-107093"></a>

## UE::Cameras::operator <

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectRtti.h, строка 23 · function

```
bool UE::Cameras::operator <(FCameraObjectTypeID A,FCameraObjectTypeID B)
```

Результат определяет оператор < для левого операнда A.ID и правого операнда B.ID.

AST · строки 23–26

```
25 Возвращает A.ID < B.ID
```

<a id="sym-107094"></a>

## UE::Cameras::operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectRtti.h, строка 28 · function

```
bool UE::Cameras::operator ==(FCameraObjectTypeID A,FCameraObjectTypeID B)
```

Результат определяет оператор == для левого операнда A.ID и правого операнда B.ID.

AST · строки 28–31

```
30 Возвращает A.ID == B.ID
```

<a id="sym-107095"></a>

## UE::Cameras::FCameraObjectTypeID::GetTypeID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectRtti.h, строка 33 · function

```
uint32 UE::Cameras::FCameraObjectTypeID::GetTypeID() const
```

AST · строки 33–36

```
35 Возвращает ID
```

<a id="sym-107096"></a>

## UE::Cameras::FCameraObjectTypeID::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectRtti.h, строка 38 · function

```
bool UE::Cameras::FCameraObjectTypeID::IsValid() const
```

Результат определяет оператор != для левого операнда ID и правого операнда MAX_uint32.

AST · строки 38–41

```
40 Возвращает ID != MAX_uint32
```

<a id="sym-107097"></a>

## UE::Cameras::FCameraObjectTypeID::FCameraObjectTypeID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectRtti.h, строка 43 · function

```
UE::Cameras::FCameraObjectTypeID::FCameraObjectTypeID(uint32 InID)
```

AST · строки 43–45

```
44 Инициализирует — : ID(InID)
45 Пустое тело функции.
```

<a id="sym-107098"></a>

## UE::Cameras::FCameraObjectTypeID::Invalid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectRtti.h, строка 47 · function

```
FCameraObjectTypeID UE::Cameras::FCameraObjectTypeID::Invalid()
```

Возвращает результат FCameraObjectTypeID с аргументами MAX_uint32. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает FCameraObjectTypeID(MAX_uint32)
```

<a id="sym-107099"></a>

## UE::Cameras::FCameraObjectTypeID::RegisterNewID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectRtti.h, строка 54 · prototype

```
uint32 UE::Cameras::FCameraObjectTypeID::RegisterNewID()
```

[Разбор связанной реализации](symbols-0105.md#sym-104391)

<a id="sym-107100"></a>

## UE::Cameras::FCameraObjectTypeRegistry::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectRtti.h, строка 85 · prototype

```
FCameraObjectTypeRegistry & UE::Cameras::FCameraObjectTypeRegistry::Get()
```

[Разбор связанной реализации](symbols-0105.md#sym-104392)

<a id="sym-107101"></a>

## UE::Cameras::FCameraObjectTypeRegistry::RegisterType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectRtti.h, строка 87 · prototype

```
void UE::Cameras::FCameraObjectTypeRegistry::RegisterType(FCameraObjectTypeID TypeID,FCameraObjectTypeInfo && TypeInfo)
```

[Разбор связанной реализации](symbols-0105.md#sym-104393)

<a id="sym-107102"></a>

## UE::Cameras::FCameraObjectTypeRegistry::FindTypeByName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectRtti.h, строка 88 · prototype

```
FCameraObjectTypeID UE::Cameras::FCameraObjectTypeRegistry::FindTypeByName(const FName & TypeName) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104394)

<a id="sym-107103"></a>

## UE::Cameras::FCameraObjectTypeRegistry::GetTypeInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectRtti.h, строка 89 · prototype

```
const FCameraObjectTypeInfo * UE::Cameras::FCameraObjectTypeRegistry::GetTypeInfo(FCameraObjectTypeID TypeID) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104395)

<a id="sym-107104"></a>

## UE::Cameras::FCameraObjectTypeRegistry::GetTypeNameSafe

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectRtti.h, строка 90 · prototype

```
FName UE::Cameras::FCameraObjectTypeRegistry::GetTypeNameSafe(FCameraObjectTypeID TypeID) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104396)

<a id="sym-107105"></a>

## UE::Cameras::FCameraObjectTypeRegistry::ConstructObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectRtti.h, строка 92 · prototype

```
void UE::Cameras::FCameraObjectTypeRegistry::ConstructObject(FCameraObjectTypeID TypeID,void * Ptr)
```

[Разбор связанной реализации](symbols-0105.md#sym-104397)

<a id="sym-107106"></a>

## UE::Cameras::TCameraObjectTypeID::TCameraObjectTypeID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectRtti.h, строка 108 · function

```
UE::Cameras::TCameraObjectTypeID::TCameraObjectTypeID(uint32 InID)
```

AST · строки 108–108

```
108 Инициализирует — : FCameraObjectTypeID(InID)
108 Пустое тело функции.
```

<a id="sym-107107"></a>

## UE::Cameras::TCameraObjectTypeID::RegisterType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectRtti.h, строка 110 · function

```
TCameraObjectTypeID UE::Cameras::TCameraObjectTypeID::RegisterType(const FName & InClassName)
```

AST · строки 110–121

```
112 Объявляет — TCameraObjectTypeID NewTypeID(FCameraObjectTypeID::RegisterNewID());
113 Объявляет — FCameraObjectTypeInfo NewTypeInfo { InClassName, sizeof(T), alignof(T), &TCameraObjectTypeID<T>::StaticConstructor, &TCameraObjectTypeID<T>::StaticDestructor };
119 Вызывает FCameraObjectTypeRegistry::Get().RegisterType(NewTypeID, MoveTemp(NewTypeInfo))
120 Возвращает NewTypeID
```

<a id="sym-107108"></a>

## UE::Cameras::TCameraObjectTypeID::StaticConstructor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectRtti.h, строка 123 · function

```
void UE::Cameras::TCameraObjectTypeID::StaticConstructor(void * Ptr)
```

AST · строки 123–126

```
125 Операция — new(Ptr) T()
```

<a id="sym-107109"></a>

## UE::Cameras::TCameraObjectTypeID::StaticDestructor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectRtti.h, строка 128 · function

```
void UE::Cameras::TCameraObjectTypeID::StaticDestructor(void * Ptr)
```

AST · строки 128–131

```
130 Вызывает reinterpret_cast<T*>(Ptr)->~T()
```

<a id="sym-107110"></a>

## UE::Cameras::TCameraObjectStorage::TCameraObjectStorage

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 38 · prototype

```
UE::Cameras::TCameraObjectStorage::TCameraObjectStorage()
```

[Разбор связанной реализации](symbols-0108.md#sym-107123)

<a id="sym-107111"></a>

## UE::Cameras::TCameraObjectStorage::TCameraObjectStorage

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 39 · prototype

```
UE::Cameras::TCameraObjectStorage::TCameraObjectStorage(TCameraObjectStorage && Other)
```

[Разбор связанной реализации](symbols-0108.md#sym-107124)

<a id="sym-107112"></a>

## UE::Cameras::TCameraObjectStorage::operator =

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 40 · prototype

```
TCameraObjectStorage & UE::Cameras::TCameraObjectStorage::operator =(TCameraObjectStorage && Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-107113"></a>

## UE::Cameras::TCameraObjectStorage::~TCameraObjectStorage

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 41 · prototype

```
UE::Cameras::TCameraObjectStorage::~TCameraObjectStorage()
```

[Разбор связанной реализации](symbols-0108.md#sym-107126)

<a id="sym-107114"></a>

## UE::Cameras::TCameraObjectStorage::TCameraObjectStorage

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 43 · prototype

```
UE::Cameras::TCameraObjectStorage::TCameraObjectStorage(const TCameraObjectStorage &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-107115"></a>

## UE::Cameras::TCameraObjectStorage::operator =

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 44 · prototype

```
TCameraObjectStorage & UE::Cameras::TCameraObjectStorage::operator =(const TCameraObjectStorage &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-107116"></a>

## UE::Cameras::TCameraObjectStorage::BuildObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 57 · prototype

```
TEnableIf<TPointerIsConvertibleFromTo<ObjectType,BaseObjectType>::Value,ObjectType * >::Type UE::Cameras::TCameraObjectStorage::BuildObject(ArgTypes &&...InArgs)
```

[Разбор связанной реализации](symbols-0108.md#sym-107127)

<a id="sym-107117"></a>

## UE::Cameras::TCameraObjectStorage::BuildObjectUninitialized

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 67 · prototype

```
void * UE::Cameras::TCameraObjectStorage::BuildObjectUninitialized(uint32 Sizeof,uint32 Alignof)
```

[Разбор связанной реализации](symbols-0108.md#sym-107128)

Комментарий исходника

```
Allocates memory for an object of the given size and alignment, but
doesn't initialize anything in that memory block.

After the caller has constructed the object in-place, they MUST call
RegisterInitializedObject() with the actual object pointer, otherwise 
the storage won't call its destructor.
```

<a id="sym-107118"></a>

## UE::Cameras::TCameraObjectStorage::RegisterInitializedObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 72 · prototype

```
void UE::Cameras::TCameraObjectStorage::RegisterInitializedObject(BaseObjectType * BaseObjectPtr)
```

[Разбор связанной реализации](symbols-0108.md#sym-107129)

Комментарий исходника

```
Called to register an object after it has been constructed.
```

<a id="sym-107119"></a>

## UE::Cameras::TCameraObjectStorage::DestroyObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 77 · prototype

```
void UE::Cameras::TCameraObjectStorage::DestroyObject(BaseObjectType * BaseObjectPtr,uint32 MemoryResetSize=0)
```

[Разбор связанной реализации](symbols-0108.md#sym-107130)

Комментарий исходника

```
Destroys a given object.
```

<a id="sym-107120"></a>

## UE::Cameras::TCameraObjectStorage::DestroyObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 84 · prototype

```
void UE::Cameras::TCameraObjectStorage::DestroyObjects(bool bFreeAllocations=false)
```

[Разбор связанной реализации](symbols-0108.md#sym-107133)

Комментарий исходника

```
Destroys all objects in the storage.

@param bFreeAllocations Whether to also free the memory buffers
```

<a id="sym-107121"></a>

## UE::Cameras::TCameraObjectStorage::GetAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 89 · prototype

```
void UE::Cameras::TCameraObjectStorage::GetAllocationInfo(uint32 & OutTotalUsed,uint32 & OutFirstAlignment) const
```

[Разбор связанной реализации](symbols-0108.md#sym-107134)

Комментарий исходника

```
Computes information about the overall allocated memory.
```

<a id="sym-107122"></a>

## UE::Cameras::TCameraObjectStorage::AllocatePage

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 94 · prototype

```
void UE::Cameras::TCameraObjectStorage::AllocatePage(uint32 InCapacity,uint32 InAlignment)
```

[Разбор связанной реализации](symbols-0108.md#sym-107135)

Комментарий исходника

```
Allocates a new page buffer.
```

<a id="sym-107123"></a>

## UE::Cameras::TCameraObjectStorage::TCameraObjectStorage

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 119 · function

```
UE::Cameras::TCameraObjectStorage::TCameraObjectStorage()
```

AST · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-107124"></a>

## UE::Cameras::TCameraObjectStorage::TCameraObjectStorage

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 124 · function

```
UE::Cameras::TCameraObjectStorage::TCameraObjectStorage(TCameraObjectStorage && Other)
```

AST · строки 124–128

```
126 Записывает в Allocations значение MoveTemp(Other.Allocations)
127 Записывает в ObjectInfos значение MoveTemp(Other.ObjectInfos)
```

<a id="sym-107125"></a>

## UE::Cameras::TCameraObjectStorage::operator =

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 131 · function

```
TCameraObjectStorage<BaseObjectType> & UE::Cameras::TCameraObjectStorage::operator =(TCameraObjectStorage && Other)
```

Границы Ctags · строки 131–139

```
133 Если (ensure(this != &Other))
135   Записывает в Allocations значение MoveTemp(Other.Allocations)
136   Записывает в ObjectInfos значение MoveTemp(Other.ObjectInfos)
138 Возвращает *this
```

<a id="sym-107126"></a>

## UE::Cameras::TCameraObjectStorage::~TCameraObjectStorage

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 142 · function

```
UE::Cameras::TCameraObjectStorage::~TCameraObjectStorage()
```

Передаёт управление DestroyObjects с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает DestroyObjects(true)
```

<a id="sym-107127"></a>

## UE::Cameras::TCameraObjectStorage::BuildObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 150 · function

```
TEnableIf<TPointerIsConvertibleFromTo<ObjectType,BaseObjectType>::Value,ObjectType * >::Type UE::Cameras::TCameraObjectStorage::BuildObject(ArgTypes &&...InArgs)
```

AST · строки 150–161

```
152 Объявляет — const uint32 Sizeof = sizeof(ObjectType);
153 Объявляет — const uint32 Alignof = alignof(ObjectType);
154 Объявляет — void* TargetPtr = BuildObjectUninitialized(Sizeof, Alignof);
156 Объявляет — ObjectType* NewObject = new(TargetPtr) ObjectType(Forward<ArgTypes>(InArgs)...);
158 Вызывает RegisterInitializedObject(NewObject)
160 Возвращает NewObject
```

<a id="sym-107128"></a>

## UE::Cameras::TCameraObjectStorage::BuildObjectUninitialized

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 164 · function

```
void * UE::Cameras::TCameraObjectStorage::BuildObjectUninitialized(uint32 Sizeof,uint32 Alignof)
```

AST · строки 164–205

```
168 Объявляет — uint8* TargetPtr = nullptr;
169 Объявляет — FAllocation* TargetAllocation = nullptr;
170 Перебор — for (FAllocation& Allocation : Allocations)
172   Объявляет — uint8* PossiblePtr = Align(Allocation.Memory + Allocation.Used, Alignof);
173   Объявляет — uint32 NewUsed = (PossiblePtr + Sizeof) - Allocation.Memory;
174   Если (NewUsed <= Allocation.Capacity)
176     Записывает в TargetPtr значение PossiblePtr
177     Записывает в TargetAllocation значение &Allocation
178     Записывает в TargetAllocation->Used значение NewUsed
179     Выходит из ближайшего цикла или switch — break;
184 Если (TargetPtr == nullptr)
186   Операция — using FStorageTraits = TCameraObjectStorageTraits<BaseObjectType>;
187   Объявляет — const uint32 DefaultCapacity = FStorageTraits::DefaultPageCapacity;
188   Объявляет — const uint32 DefaultAlignment = FStorageTraits::DefaultPageAlignment;
190   Объявляет — const uint32 NewCapacity = FMath::Max(DefaultCapacity, Sizeof);
191   Объявляет — const uint32 NewAlignment = FMath::Max(DefaultAlignment, Alignof);
193   Объявляет — FAllocation& NewAllocation = Allocations.Emplace_GetRef();
194   Записывает в NewAllocation.Memory значение reinterpret_cast<uint8*>(FMemory::Malloc(NewCapacity, NewAlignment))
195   Записывает в NewAllocation.Alignment значение NewAlignment
196   Записывает в NewAllocation.Capacity значение NewCapacity
197   Записывает в NewAllocation.Used значение Sizeof
199   Записывает в TargetPtr значение NewAllocation.Memory
200   Записывает в TargetAllocation значение &NewAllocation
202 Вызывает check(TargetPtr && TargetAllocation)
204 Возвращает TargetPtr
```

<a id="sym-107129"></a>

## UE::Cameras::TCameraObjectStorage::RegisterInitializedObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 208 · function

```
void UE::Cameras::TCameraObjectStorage::RegisterInitializedObject(BaseObjectType * BaseObjectPtr)
```

Передаёт управление ObjectInfos.Add с аргументами { BaseObjectPtr }. Сам вызов записан как отдельная инструкция.

AST · строки 208–211

```
210 Вызывает ObjectInfos.Add({ BaseObjectPtr })
```

<a id="sym-107130"></a>

## UE::Cameras::TCameraObjectStorage::DestroyObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 214 · function

```
void UE::Cameras::TCameraObjectStorage::DestroyObject(BaseObjectType * BaseObjectPtr,uint32 MemoryResetSize)
```

AST · строки 214–244

```
217 Объявляет — const int32 NumRemoved = ObjectInfos.RemoveAll([BaseObjectPtr](FObjectInfo& ObjectInfo) { return ObjectInfo.Ptr == BaseObjectPtr; });
221 Вызывает ensureMsgf(NumRemoved == 1, TEXT("Given object pointer isn't in this storage, or was found multiple times."))
222 Если (NumRemoved > 0)
225   Вызывает BaseObjectPtr->~BaseObjectType()
229   Если (MemoryResetSize > 0)
231     Объявляет — const FAllocation* FoundAllocation = Allocations.FindByPredicate( [BaseObjectPtr](const FAllocation& Allocation) { return ( Allocation.Memory <= (uint8*)BaseObjectPtr && Allocation.Memory + Allocation.Used > (uint8*)BaseObjectPtr); });
238     Если (ensure(FoundAllocation && (uint8*)BaseObjectPtr + MemoryResetSize <= FoundAllocation->Memory + FoundAllocation->Used))
240       Вызывает FMemory::Memzero((void*)BaseObjectPtr, MemoryResetSize)
```

<a id="sym-107131"></a>

## UE::Cameras::TCameraObjectStorage::DestroyObject::__anon514471680102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 218 · function

```
UE::Cameras::TCameraObjectStorage::DestroyObject::__anon514471680102(FObjectInfo& ObjectInfo)
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [BaseObjectPtr]
219 Возвращает ObjectInfo.Ptr == BaseObjectPtr
```

<a id="sym-107132"></a>

## UE::Cameras::TCameraObjectStorage::DestroyObject::__anon514471680202

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 233 · function

```
UE::Cameras::TCameraObjectStorage::DestroyObject::__anon514471680202(const FAllocation& Allocation)
```

Лямбда AST · строки 233–237

```
232 Захват лямбды — [BaseObjectPtr]
234 Возвращает ( Allocation.Memory <= (uint8*)BaseObjectPtr && Allocation.Memory + Allocation.Used > (uint8*)BaseObjectPtr)
```

<a id="sym-107133"></a>

## UE::Cameras::TCameraObjectStorage::DestroyObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 247 · function

```
void UE::Cameras::TCameraObjectStorage::DestroyObjects(bool bFreeAllocations)
```

AST · строки 247–273

```
250 Перебор — for (FObjectInfo& ObjectInfo : ObjectInfos)
252   Операция — BaseObjectType* ObjectPtr(ObjectInfo.Ptr)
253   Вызывает ObjectPtr->~BaseObjectType()
255 Вызывает ObjectInfos.Reset()
258 Если (bFreeAllocations)
260   Перебор — for (FAllocation& Allocation : Allocations)
262     Вызывает FMemory::Free(Allocation.Memory)
264   Вызывает Allocations.Reset()
266 Иначе
268   Перебор — for (FAllocation& Allocation : Allocations)
270     Записывает в Allocation.Used значение 0
```

<a id="sym-107134"></a>

## UE::Cameras::TCameraObjectStorage::GetAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 276 · function

```
void UE::Cameras::TCameraObjectStorage::GetAllocationInfo(uint32 & OutTotalUsed,uint32 & OutFirstAlignment) const
```

AST · строки 276–294

```
278 Записывает в OutTotalUsed значение 0
279 Записывает в OutFirstAlignment значение 0
281 Если (!Allocations.IsEmpty())
283   Записывает в OutFirstAlignment значение Allocations[0].Alignment
285   Перебор — for (const FAllocation& Allocation : Allocations)
287     Если (OutTotalUsed > 0)
289       Записывает в OutTotalUsed значение Align(OutTotalUsed, Allocation.Alignment)
291     Обновляет OutTotalUsed операцией += с Allocation.Used
```

<a id="sym-107135"></a>

## UE::Cameras::TCameraObjectStorage::AllocatePage

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraObjectStorage.h, строка 297 · function

```
void UE::Cameras::TCameraObjectStorage::AllocatePage(uint32 InCapacity,uint32 InAlignment)
```

AST · строки 297–305

```
299 Вызывает check(InCapacity > 0 && InAlignment > 0)
300 Объявляет — FAllocation& NewAllocation = Allocations.Emplace_GetRef();
301 Записывает в NewAllocation.Memory значение reinterpret_cast<uint8*>(FMemory::Malloc(InCapacity, InAlignment))
302 Записывает в NewAllocation.Alignment значение InAlignment
303 Записывает в NewAllocation.Capacity значение InCapacity
304 Записывает в NewAllocation.Used значение 0
```

<a id="sym-107136"></a>

## UE::Cameras::FCameraOperationTypeID::FCameraOperationTypeID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraOperation.h, строка 28 · function

```
UE::Cameras::FCameraOperationTypeID::FCameraOperationTypeID()
```

AST · строки 28–28

```
28 Инициализирует — : Value(INVALID)
28 Пустое тело функции.
```

<a id="sym-107137"></a>

## UE::Cameras::FCameraOperationTypeID::FCameraOperationTypeID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraOperation.h, строка 30 · function

```
UE::Cameras::FCameraOperationTypeID::FCameraOperationTypeID(uint32 InValue)
```

AST · строки 30–30

```
30 Инициализирует — : Value(InValue)
30 Пустое тело функции.
```

<a id="sym-107138"></a>

## UE::Cameras::FCameraOperationTypeID::RegisterNew

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraOperation.h, строка 35 · prototype

```
FCameraOperationTypeID UE::Cameras::FCameraOperationTypeID::RegisterNew()
```

[Разбор связанной реализации](symbols-0105.md#sym-104398)

Комментарий исходника

```
Generate a new operation type ID.
```

<a id="sym-107139"></a>

## UE::Cameras::FCameraOperationTypeID::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraOperation.h, строка 38 · function

```
bool UE::Cameras::FCameraOperationTypeID::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда INVALID.

AST · строки 38–38

```
38 Возвращает Value != INVALID
```

<a id="sym-107140"></a>

## UE::Cameras::operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraOperation.h, строка 40 · function

```
bool UE::Cameras::operator ==(FCameraOperationTypeID A,FCameraOperationTypeID B)
```

Результат определяет оператор == для левого операнда A.Value и правого операнда B.Value.

AST · строки 40–43

```
42 Возвращает A.Value == B.Value
```

<a id="sym-107141"></a>

## UE::Cameras::FCameraOperation::CastOperation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraOperation.h, строка 61 · function

```
OperationType * UE::Cameras::FCameraOperation::CastOperation()
```

AST · строки 61–68

```
63 Если (OperationTypeID == OperationType::GetOperationTypeID())
65   Возвращает static_cast<OperationType*>(this)
67 Возвращает nullptr
```

<a id="sym-107142"></a>

## UE::Cameras::FCameraOperation::FCameraOperation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraOperation.h, строка 72 · function

```
UE::Cameras::FCameraOperation::FCameraOperation(FCameraOperationTypeID InOperationTypeID)
```

AST · строки 72–74

```
73 Инициализирует — : OperationTypeID(InOperationTypeID)
74 Пустое тело функции.
```

<a id="sym-107143"></a>

## UE::Cameras::FYawPitchCameraOperation::UE_DECLARE_BUILT_IN_CAMERA_OPERATION

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraOperation.h, строка 95 · prototype

```
UE::Cameras::FYawPitchCameraOperation::UE_DECLARE_BUILT_IN_CAMERA_OPERATION(FYawPitchCameraOperation,EBuiltInCameraOperationTypes::YawPitch)
```

[Одноимённые определения макроса](macros.md#macro-1918)

<a id="sym-107144"></a>

## UE::Cameras::FSingleValueCameraOperation::UE_DECLARE_BUILT_IN_CAMERA_OPERATION

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraOperation.h, строка 109 · prototype

```
UE::Cameras::FSingleValueCameraOperation::UE_DECLARE_BUILT_IN_CAMERA_OPERATION(FSingleValueCameraOperation,EBuiltInCameraOperationTypes::SingleValue)
```

[Одноимённые определения макроса](macros.md#macro-1918)

<a id="sym-107145"></a>

## UE::Cameras::FLockUserInputCameraOperation::UE_DECLARE_BUILT_IN_CAMERA_OPERATION

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraOperation.h, строка 119 · prototype

```
UE::Cameras::FLockUserInputCameraOperation::UE_DECLARE_BUILT_IN_CAMERA_OPERATION(FLockUserInputCameraOperation,EBuiltInCameraOperationTypes::LockUserInput)
```

[Одноимённые определения макроса](macros.md#macro-1918)

<a id="sym-107146"></a>

## UE::Cameras::TCameraParameterReader::TCameraParameterReader

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameterReader.h, строка 20 · function

```
UE::Cameras::TCameraParameterReader::TCameraParameterReader()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-107147"></a>

## UE::Cameras::TCameraParameterReader::TCameraParameterReader

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameterReader.h, строка 23 · function

```
UE::Cameras::TCameraParameterReader::TCameraParameterReader(const ParameterType & Parameter)
```

Передаёт управление Initialize с аргументами Parameter. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Initialize(Parameter)
```

<a id="sym-107148"></a>

## UE::Cameras::TCameraParameterReader::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameterReader.h, строка 32 · function

```
void UE::Cameras::TCameraParameterReader::Initialize(const ParameterType & Parameter)
```

AST · строки 32–42

```
34 Операция — static_assert( std::is_same<ValueType, typename ParameterType::ValueType>(), "The given parameter is of the wrong type for this reader! Value types must be the same.");
38 Записывает в DefaultValuePtr значение &Parameter.Value
39 Записывает в VariableID значение Parameter.VariableID
41 Вызывает ensureMsgf(DefaultValuePtr, TEXT("The given parameter doesn't have a value!"))
```

<a id="sym-107149"></a>

## UE::Cameras::TCameraParameterReader::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameterReader.h, строка 47 · function

```
const ValueType & UE::Cameras::TCameraParameterReader::Get(const FCameraVariableTable & VariableTable) const
```

Границы Ctags · строки 47–64

```
49 Вызывает checkf(DefaultValuePtr, TEXT("Parameter reader has no value pointer!"))
50 Если (!VariableID.IsValid())
53   Возвращает *DefaultValuePtr
55 Иначе
58   Если (const ValueType* ActualValue = VariableTable.FindValue<ValueType>(VariableID))
60     Возвращает *ActualValue
62   Возвращает *DefaultValuePtr
```

<a id="sym-107150"></a>

## UE::Cameras::TCameraParameterReader::IsDriven

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameterReader.h, строка 69 · function

```
bool UE::Cameras::TCameraParameterReader::IsDriven() const
```

Возвращает результат VariableID.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает VariableID.IsValid()
```

<a id="sym-107151"></a>

## FBooleanCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 60 · prototype

```
UE_API bool FBooleanCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0105.md#sym-104399)

<a id="sym-107152"></a>

## FInteger32CameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 83 · prototype

```
UE_API bool FInteger32CameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0105.md#sym-104400)

<a id="sym-107153"></a>

## FFloatCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 106 · prototype

```
bool FFloatCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0105.md#sym-104401)

<a id="sym-107154"></a>

## FDoubleCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 129 · prototype

```
UE_API bool FDoubleCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0105.md#sym-104402)

<a id="sym-107155"></a>

## FVector2fCameraParameter::FVector2fCameraParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 152 · prototype

```
UE_API FVector2fCameraParameter::FVector2fCameraParameter()
```

[Разбор связанной реализации](symbols-0105.md#sym-104403)

<a id="sym-107156"></a>

## FVector2fCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 153 · prototype

```
UE_API bool FVector2fCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0105.md#sym-104404)

<a id="sym-107157"></a>

## FVector2dCameraParameter::FVector2dCameraParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 176 · prototype

```
UE_API FVector2dCameraParameter::FVector2dCameraParameter()
```

[Разбор связанной реализации](symbols-0105.md#sym-104405)

<a id="sym-107158"></a>

## FVector2dCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 177 · prototype

```
UE_API bool FVector2dCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0105.md#sym-104406)

<a id="sym-107159"></a>

## FVector3fCameraParameter::FVector3fCameraParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 200 · prototype

```
UE_API FVector3fCameraParameter::FVector3fCameraParameter()
```

[Разбор связанной реализации](symbols-0105.md#sym-104407)

<a id="sym-107160"></a>

## FVector3fCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 201 · prototype

```
UE_API bool FVector3fCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0105.md#sym-104408)

<a id="sym-107161"></a>

## FVector3dCameraParameter::FVector3dCameraParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 224 · prototype

```
UE_API FVector3dCameraParameter::FVector3dCameraParameter()
```

[Разбор связанной реализации](symbols-0105.md#sym-104409)

<a id="sym-107162"></a>

## FVector3dCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 225 · prototype

```
UE_API bool FVector3dCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0105.md#sym-104410)

<a id="sym-107163"></a>

## FVector4fCameraParameter::FVector4fCameraParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 248 · prototype

```
UE_API FVector4fCameraParameter::FVector4fCameraParameter()
```

[Разбор связанной реализации](symbols-0105.md#sym-104411)

<a id="sym-107164"></a>

## FVector4fCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 249 · prototype

```
UE_API bool FVector4fCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0105.md#sym-104412)

<a id="sym-107165"></a>

## FVector4dCameraParameter::FVector4dCameraParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 272 · prototype

```
UE_API FVector4dCameraParameter::FVector4dCameraParameter()
```

[Разбор связанной реализации](symbols-0105.md#sym-104413)

<a id="sym-107166"></a>

## FVector4dCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 273 · prototype

```
UE_API bool FVector4dCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0105.md#sym-104414)

<a id="sym-107167"></a>

## FRotator3fCameraParameter::FRotator3fCameraParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 296 · prototype

```
UE_API FRotator3fCameraParameter::FRotator3fCameraParameter()
```

[Разбор связанной реализации](symbols-0105.md#sym-104415)

<a id="sym-107168"></a>

## FRotator3fCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 297 · prototype

```
UE_API bool FRotator3fCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0105.md#sym-104416)

<a id="sym-107169"></a>

## FRotator3dCameraParameter::FRotator3dCameraParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 320 · prototype

```
UE_API FRotator3dCameraParameter::FRotator3dCameraParameter()
```

[Разбор связанной реализации](symbols-0105.md#sym-104417)

<a id="sym-107170"></a>

## FRotator3dCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 321 · prototype

```
UE_API bool FRotator3dCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0105.md#sym-104418)

<a id="sym-107171"></a>

## FTransform3fCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 344 · prototype

```
UE_API bool FTransform3fCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0105.md#sym-104419)

<a id="sym-107172"></a>

## FTransform3dCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 367 · prototype

```
UE_API bool FTransform3dCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0105.md#sym-104420)

<a id="sym-107173"></a>

## CameraParameterValueEquals

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 376 · function

```
bool CameraParameterValueEquals(typename TCallTraits<ValueType>::ParamType A,typename TCallTraits<ValueType>::ParamType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 376–379

```
378 Возвращает A == B
```

<a id="sym-107174"></a>

## CameraParameterValueEquals

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 382 · function

```
bool CameraParameterValueEquals(const FTransform3f & A,const FTransform3f & B)
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает A.Equals(B)
```

<a id="sym-107175"></a>

## CameraParameterValueEquals

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraParameters.h, строка 388 · function

```
bool CameraParameterValueEquals(const FTransform3d & A,const FTransform3d & B)
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–391

```
390 Возвращает A.Equals(B)
```

<a id="sym-107176"></a>

## FCameraPoseFlags::UE_CAMERA_POSE_FOR_ALL_PROPERTIES

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 70 · prototype

```
FCameraPoseFlags::UE_CAMERA_POSE_FOR_ALL_PROPERTIES()
```

[Одноимённые определения макроса](macros.md#macro-1902)

Употребления имени в той же области · [строка 39](symbols-0105.md#sym-104424) · [строка 55](symbols-0105.md#sym-104425) · [строка 67](symbols-0105.md#sym-104426) · [строка 79](symbols-0105.md#sym-104427)

<a id="sym-107177"></a>

## FCameraPoseFlags::FCameraPoseFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 80 · prototype

```
UE_API FCameraPoseFlags::FCameraPoseFlags()
```

[Разбор связанной реализации](symbols-0105.md#sym-104422)

Комментарий исходника

```
Creates a new flags structure.
```

<a id="sym-107178"></a>

## FCameraPoseFlags::FCameraPoseFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 82 · prototype

```
UE_API FCameraPoseFlags::FCameraPoseFlags(bool bInValue)
```

[Разбор связанной реализации](symbols-0105.md#sym-104423)

Комментарий исходника

```
Creates a new flags structure with all flags set to the given value.
```

<a id="sym-107179"></a>

## FCameraPoseFlags::SetAllFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 85 · prototype

```
UE_API FCameraPoseFlags & FCameraPoseFlags::SetAllFlags(bool bInValue)
```

[Разбор связанной реализации](symbols-0105.md#sym-104424)

Комментарий исходника

```
Sets all flags to the given value.
```

<a id="sym-107180"></a>

## FCameraPoseFlags::ExclusiveCombine

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 87 · prototype

```
UE_API FCameraPoseFlags & FCameraPoseFlags::ExclusiveCombine(const FCameraPoseFlags & OtherFlags)
```

[Разбор связанной реализации](symbols-0105.md#sym-104425)

Комментарий исходника

```
Sets the flags that are set in OtherFlags, but checks that no flag is set on both structures.
```

<a id="sym-107181"></a>

## FCameraPoseFlags::AND

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 90 · prototype

```
UE_API FCameraPoseFlags & FCameraPoseFlags::AND(const FCameraPoseFlags & OtherFlags)
```

[Разбор связанной реализации](symbols-0105.md#sym-104426)

Комментарий исходника

```
Combines the flags with an AND logical operation.
```

<a id="sym-107182"></a>

## FCameraPoseFlags::OR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 92 · prototype

```
UE_API FCameraPoseFlags & FCameraPoseFlags::OR(const FCameraPoseFlags & OtherFlags)
```

[Разбор связанной реализации](symbols-0105.md#sym-104427)

Комментарий исходника

```
Combines the flags with an OR logical operation.
```

<a id="sym-107183"></a>

## FCameraPose::FCameraPose

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 108 · prototype

```
UE_API FCameraPose::FCameraPose()
```

[Разбор связанной реализации](symbols-0105.md#sym-104428)

<a id="sym-107184"></a>

## FCameraPose::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 111 · prototype

```
UE_API void FCameraPose::Reset()
```

[Разбор связанной реализации](symbols-0105.md#sym-104429)

Комментарий исходника

```
Resets this camera pose to its default values, with all changed flags off.
```

<a id="sym-107185"></a>

## FCameraPose::GetChangedFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 140 · function

```
FCameraPoseFlags & FCameraPose::GetChangedFlags()
```

Границы Ctags · строки 140–140

```
140 Возвращает ChangedFlags
```

<a id="sym-107186"></a>

## FCameraPose::GetChangedFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 142 · function

```
const FCameraPoseFlags & FCameraPose::GetChangedFlags() const
```

Границы Ctags · строки 142–142

```
142 Возвращает ChangedFlags
```

<a id="sym-107187"></a>

## FCameraPose::SetChangedFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 145 · function

```
void FCameraPose::SetChangedFlags(const FCameraPoseFlags & InChangedFlags)
```

Выполняет присваивание ChangedFlags из InChangedFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 145–145

```
145 Записывает в ChangedFlags значение InChangedFlags
```

<a id="sym-107188"></a>

## FCameraPose::SetAllChangedFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 147 · prototype

```
UE_API void FCameraPose::SetAllChangedFlags()
```

[Разбор связанной реализации](symbols-0105.md#sym-104430)

Комментарий исходника

```
Set all fields as changed.
```

<a id="sym-107189"></a>

## FCameraPose::ClearAllChangedFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 149 · prototype

```
UE_API void FCameraPose::ClearAllChangedFlags()
```

[Разбор связанной реализации](symbols-0105.md#sym-104431)

Комментарий исходника

```
Set all fields as clean.
```

<a id="sym-107190"></a>

## FCameraPose::GetTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 156 · prototype

```
UE_API FTransform3d FCameraPose::GetTransform() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104432)

Комментарий исходника

```
Gets the transform of the camera.
```

<a id="sym-107191"></a>

## FCameraPose::SetTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 159 · prototype

```
UE_API void FCameraPose::SetTransform(FTransform3d Transform,bool bForceSet=false)
```

[Разбор связанной реализации](symbols-0105.md#sym-104433)

Комментарий исходника

```
Sets the transform of the camera.
```

<a id="sym-107192"></a>

## FCameraPose::GetEffectiveFieldOfView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 166 · prototype

```
UE_API double FCameraPose::GetEffectiveFieldOfView(bool bIncludeOverscan=true) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104434)

Комментарий исходника

```
Computes the horizontal field of view of the camera.
The effective field of view can be driven by the FieldOfView property, or
the FocalLength property in combination with the sensor size.
```

<a id="sym-107193"></a>

## FCameraPose::GetSensorAspectRatio

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 169 · prototype

```
UE_API double FCameraPose::GetSensorAspectRatio() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104436)

Комментарий исходника

```
Gets the aspect ratio of the camera sensor.
```

<a id="sym-107194"></a>

## FCameraPose::GetEffectiveAspectRatioAxisConstraint

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 172 · prototype

```
UE_API EAspectRatioAxisConstraint FCameraPose::GetEffectiveAspectRatioAxisConstraint() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104439)

Комментарий исходника

```
Gets the aspect ratio axis constraint if overriden, otherwise a default one.
```

<a id="sym-107195"></a>

## FCameraPose::GetEffectiveAspectRatioAxisConstraint

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 175 · prototype

```
UE_API EAspectRatioAxisConstraint FCameraPose::GetEffectiveAspectRatioAxisConstraint(EAspectRatioAxisConstraint DefaultAspectRatioAxisConstraint) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104440)

Комментарий исходника

```
Gets the aspect ratio axis constraint if overriden, otherwise the provided default one.
```

<a id="sym-107196"></a>

## FCameraPose::GetHorizontalProjectionOffset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 178 · prototype

```
UE_API double FCameraPose::GetHorizontalProjectionOffset() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104441)

Комментарий исходника

```
Gets the horizontal projection offset.
```

<a id="sym-107197"></a>

## FCameraPose::GetVerticalProjectionOffset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 181 · prototype

```
UE_API double FCameraPose::GetVerticalProjectionOffset() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104442)

Комментарий исходника

```
Gets the vertical projection offset.
```

<a id="sym-107198"></a>

## FCameraPose::GetAimRay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 184 · prototype

```
UE_API FRay3d FCameraPose::GetAimRay() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104445)

Комментарий исходника

```
Gets the aiming ray of the camera.
```

<a id="sym-107199"></a>

## FCameraPose::GetAimDir

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 187 · prototype

```
UE_API FVector3d FCameraPose::GetAimDir() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104446)

Комментарий исходника

```
Gets the aiming direction of the camera.
```

<a id="sym-107200"></a>

## FCameraPose::GetTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 190 · prototype

```
UE_API FVector3d FCameraPose::GetTarget() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104447)

Комментарий исходника

```
Gets the location of the camera's target.
```

<a id="sym-107201"></a>

## FCameraPose::GetTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 193 · prototype

```
UE_API FVector3d FCameraPose::GetTarget(double InTargetDistance) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104448)

Комментарий исходника

```
Gets the location of the camera's target given a specific distance.
```

<a id="sym-107202"></a>

## FCameraPose::GetEffectiveFieldOfView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 198 · prototype

```
UE_API double FCameraPose::GetEffectiveFieldOfView(float FocalLength,float FieldOfView,float SensorWidth,float SensorHeight,float SqueezeFactor=1.f,float Overscan=1.f)
```

[Разбор связанной реализации](symbols-0105.md#sym-104435)

Комментарий исходника

```
Computes the horizontal field of view of a camera.
```

<a id="sym-107203"></a>

## FCameraPose::GetSensorAspectRatio

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 201 · prototype

```
UE_API double FCameraPose::GetSensorAspectRatio(float SensorWidth,float SensorHeight)
```

[Разбор связанной реализации](symbols-0105.md#sym-104437)

Комментарий исходника

```
Computes the aspect ratio of a camera sensor.
```

<a id="sym-107204"></a>

## FCameraPose::GetDefaultSensorSize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 204 · prototype

```
UE_API void FCameraPose::GetDefaultSensorSize(float & OutSensorWidth,float & OutSensorHeight)
```

[Разбор связанной реализации](symbols-0105.md#sym-104438)

Комментарий исходника

```
Gets the default sensor size.
```

<a id="sym-107205"></a>

## FCameraPose::GetViewInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 209 · prototype

```
UE_API void FCameraPose::GetViewInfo(FMinimalViewInfo & OutViewInfo) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104443)

Комментарий исходника

```
Exports the current camera pose to the given view info.
```

<a id="sym-107206"></a>

## FCameraPose::ApplyPhysicalCameraSettings

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 222 · prototype

```
UE_API bool FCameraPose::ApplyPhysicalCameraSettings(FPostProcessSettings & PostProcessSettings,bool bOverwriteSettings=false) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104444)

Комментарий исходника

```
Applies the necessary post-process settings given the current values
on this camera pose.

This function doesn't do anything if EnablePhysicalCamera is false, or if
PhysicalCameraBlendWeight is zero or less.

@param PostProcessSettings  The post-process settings to modify
@param bOverwriteSettings   Whether to overwrite values found to already be set
@return  Whether post-process settings were created.
```

<a id="sym-107207"></a>

## FCameraPose::OverrideAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 229 · prototype

```
UE_API void FCameraPose::OverrideAll(const FCameraPose & OtherPose)
```

[Разбор связанной реализации](symbols-0105.md#sym-104449)

Комментарий исходника

```
Takes all properties from OtherPose and sets them on this camera pose.
```

<a id="sym-107208"></a>

## FCameraPose::OverrideChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 231 · prototype

```
UE_API void FCameraPose::OverrideChanged(const FCameraPose & OtherPose)
```

[Разбор связанной реализации](symbols-0105.md#sym-104450)

Комментарий исходника

```
Takes all changed properties from OtherPose and sets them on this camera pose.
```

<a id="sym-107209"></a>

## FCameraPose::LerpAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 233 · prototype

```
UE_API void FCameraPose::LerpAll(const FCameraPose & ToPose,float Factor)
```

[Разбор связанной реализации](symbols-0105.md#sym-104452)

Комментарий исходника

```
Interpolates all properties from ToPose using the given factor.
```

<a id="sym-107210"></a>

## FCameraPose::LerpChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 235 · prototype

```
UE_API void FCameraPose::LerpChanged(const FCameraPose & ToPose,float Factor)
```

[Разбор связанной реализации](symbols-0105.md#sym-104453)

Комментарий исходника

```
Interpolates all changed properties from ToPose using the given factor.
```

<a id="sym-107211"></a>

## FCameraPose::LerpChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 237 · prototype

```
UE_API void FCameraPose::LerpChanged(const FCameraPose & ToPose,float Factor,const FCameraPoseFlags & InMask,bool bInvertMask,FCameraPoseFlags & OutMask)
```

[Разбор связанной реализации](symbols-0105.md#sym-104454)

Комментарий исходника

```
Interpolates changed properties from ToPose using the given factor. Only properties defined by InMask are taken into account.
```

<a id="sym-107212"></a>

## FCameraPose::SerializeWithFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 242 · prototype

```
UE_API void FCameraPose::SerializeWithFlags(FArchive & Ar,FCameraPose & CameraPose)
```

[Разбор связанной реализации](symbols-0105.md#sym-104456)

Комментарий исходника

```
Serializes the given camera pose including the written-property flags.
```

<a id="sym-107213"></a>

## FCameraPose::SerializeWithFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 245 · prototype

```
UE_API void FCameraPose::SerializeWithFlags(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104457)

Комментарий исходника

```
Serializes this camera pose including the written-property flags.
```

<a id="sym-107214"></a>

## FCameraPose::InternalOverrideChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 249 · prototype

```
UE_API void FCameraPose::InternalOverrideChanged(const FCameraPose & OtherPose,bool bChangedOnly)
```

[Разбор связанной реализации](symbols-0105.md#sym-104451)

<a id="sym-107215"></a>

## FCameraPose::InternalLerpChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraPose.h, строка 250 · prototype

```
UE_API void FCameraPose::InternalLerpChanged(const FCameraPose & ToPose,float Factor,const FCameraPoseFlags & InMask,bool bInvertMask,FCameraPoseFlags & OutMask,bool bChangedOnly)
```

[Разбор связанной реализации](symbols-0105.md#sym-104455)

<a id="sym-107216"></a>

## UE::Cameras::ICameraRigAssetEventHandler::~ICameraRigAssetEventHandler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 34 · prototype

```
UE::Cameras::ICameraRigAssetEventHandler::~ICameraRigAssetEventHandler()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-107217"></a>

## UE::Cameras::ICameraRigAssetEventHandler::OnCameraRigBuilt

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 37 · function

```
void UE::Cameras::ICameraRigAssetEventHandler::OnCameraRigBuilt(const UCameraRigAsset * CameraRigAsset)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-107218"></a>

## UE::Cameras::ICameraRigAssetEventHandler::OnObjectAddedToGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 40 · function

```
void UE::Cameras::ICameraRigAssetEventHandler::OnObjectAddedToGraph(const FName GraphName,UObject * Object)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-107219"></a>

## UE::Cameras::ICameraRigAssetEventHandler::OnObjectRemovedFromGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 41 · function

```
void UE::Cameras::ICameraRigAssetEventHandler::OnObjectRemovedFromGraph(const FName GraphName,UObject * Object)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-107220"></a>

## UCameraRigAsset::GatherPackages

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 69 · prototype

```
void UCameraRigAsset::GatherPackages(FCameraRigPackages & OutPackages) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104464)

<a id="sym-107221"></a>

## UCameraRigAsset::BuildCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 105 · prototype

```
void UCameraRigAsset::BuildCameraRig()
```

[Разбор связанной реализации](symbols-0105.md#sym-104460)

Комментарий исходника

```
Builds this camera rig.
This will validate the data, build the allocation info, and create internal
camera variables for any exposed parameters.
```

<a id="sym-107222"></a>

## UCameraRigAsset::BuildCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 110 · prototype

```
void UCameraRigAsset::BuildCameraRig(UE::Cameras::FCameraBuildContext & InBuildContext)
```

[Разбор связанной реализации](symbols-0105.md#sym-104461)

Комментарий исходника

```
Builds this camera rig, similar to BuildCameraRig() but using a given build context.
```

<a id="sym-107223"></a>

## UCameraRigAsset::GetRootNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 115 · function

```
UCameraNode * UCameraRigAsset::GetRootNode()
```

AST · строки 115–115

```
115 Возвращает RootNode
```

<a id="sym-107224"></a>

## UCameraRigAsset::GetOwnedGameplayTags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 118 · prototype

```
void UCameraRigAsset::GetOwnedGameplayTags(FGameplayTagContainer & TagContainer) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104459)

Комментарий исходника

```
IGameplayTagAssetInterface interface.
```

<a id="sym-107225"></a>

## UCameraRigAsset::GetBuildStatus

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 121 · function

```
ECameraBuildStatus UCameraRigAsset::GetBuildStatus() const
```

AST · строки 121–121

```
121 Возвращает BuildStatus
```

<a id="sym-107226"></a>

## UCameraRigAsset::DirtyBuildStatus

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 122 · prototype

```
void UCameraRigAsset::DirtyBuildStatus()
```

[Разбор связанной реализации](symbols-0105.md#sym-104462)

<a id="sym-107227"></a>

## UCameraRigAsset::GetGraphNodePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 137 · prototype

```
void UCameraRigAsset::GetGraphNodePosition(FName InGraphName,int32 & NodePosX,int32 & NodePosY) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104465)

<a id="sym-107228"></a>

## UCameraRigAsset::OnGraphNodeMoved

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 138 · prototype

```
void UCameraRigAsset::OnGraphNodeMoved(FName InGraphName,int32 NodePosX,int32 NodePosY,bool bMarkDirty)
```

[Разбор связанной реализации](symbols-0105.md#sym-104466)

<a id="sym-107229"></a>

## UCameraRigAsset::GetSupportFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 139 · prototype

```
EObjectTreeGraphObjectSupportFlags UCameraRigAsset::GetSupportFlags(FName InGraphName) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104467)

<a id="sym-107230"></a>

## UCameraRigAsset::GetGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 140 · prototype

```
const FString & UCameraRigAsset::GetGraphNodeCommentText(FName InGraphName) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104468)

<a id="sym-107231"></a>

## UCameraRigAsset::OnUpdateGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 141 · prototype

```
void UCameraRigAsset::OnUpdateGraphNodeCommentText(FName InGraphName,const FString & NewComment)
```

[Разбор связанной реализации](symbols-0105.md#sym-104469)

<a id="sym-107232"></a>

## UCameraRigAsset::GetGraphNodeName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 142 · prototype

```
void UCameraRigAsset::GetGraphNodeName(FName InGraphName,FText & OutName) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104470)

<a id="sym-107233"></a>

## UCameraRigAsset::GetConnectableObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 147 · prototype

```
void UCameraRigAsset::GetConnectableObjects(FName InGraphName,TSet<UObject * > & OutObjects) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104471)

<a id="sym-107234"></a>

## UCameraRigAsset::AddConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 148 · prototype

```
void UCameraRigAsset::AddConnectableObject(FName InGraphName,UObject * InObject)
```

[Разбор связанной реализации](symbols-0105.md#sym-104472)

<a id="sym-107235"></a>

## UCameraRigAsset::RemoveConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 149 · prototype

```
void UCameraRigAsset::RemoveConnectableObject(FName InGraphName,UObject * InObject)
```

[Разбор связанной реализации](symbols-0105.md#sym-104473)

<a id="sym-107236"></a>

## UCameraRigAsset::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 153 · prototype

```
void UCameraRigAsset::PostLoad()
```

[Разбор связанной реализации](symbols-0105.md#sym-104458)

Комментарий исходника

```
UObject interface
```

<a id="sym-107237"></a>

## UCameraRigAsset::PreSave

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 154 · prototype

```
void UCameraRigAsset::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0105.md#sym-104463)

<a id="sym-107238"></a>

## UCameraRigAsset::GetAssetRegistryTags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 155 · prototype

```
void UCameraRigAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104474)

<a id="sym-107239"></a>

## UCameraRigAsset::GetAssetRegistryTagMetadata

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAsset.h, строка 157 · prototype

```
void UCameraRigAsset::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104475)

<a id="sym-107240"></a>

## FCameraRigAssetReference::FCameraRigAssetReference

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAssetReference.h, строка 251 · prototype

```
FCameraRigAssetReference::FCameraRigAssetReference()
```

[Разбор связанной реализации](symbols-0105.md#sym-104476)

<a id="sym-107241"></a>

## FCameraRigAssetReference::FCameraRigAssetReference

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAssetReference.h, строка 252 · prototype

```
FCameraRigAssetReference::FCameraRigAssetReference(UCameraRigAsset * InCameraRig)
```

[Разбор связанной реализации](symbols-0105.md#sym-104477)

<a id="sym-107242"></a>

## FCameraRigAssetReference::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAssetReference.h, строка 255 · function

```
bool FCameraRigAssetReference::IsValid() const
```

Результат определяет оператор != для левого операнда CameraRig и правого операнда nullptr.

AST · строки 255–258

```
257 Возвращает CameraRig != nullptr
```

<a id="sym-107243"></a>

## FCameraRigAssetReference::GetCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAssetReference.h, строка 261 · function

```
UCameraRigAsset * FCameraRigAssetReference::GetCameraRig()
```

AST · строки 261–264

```
263 Возвращает CameraRig
```

<a id="sym-107244"></a>

## FCameraRigAssetReference::GetCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAssetReference.h, строка 267 · function

```
const UCameraRigAsset * FCameraRigAssetReference::GetCameraRig() const
```

AST · строки 267–270

```
269 Возвращает CameraRig
```

<a id="sym-107245"></a>

## FCameraRigAssetReference::SetCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAssetReference.h, строка 273 · function

```
void FCameraRigAssetReference::SetCameraRig(UCameraRigAsset * InCameraRig)
```

AST · строки 273–280

```
275 Если (CameraRig != InCameraRig)
277   Записывает в CameraRig значение InCameraRig
278   Вызывает RebuildParameters()
```

<a id="sym-107246"></a>

## FCameraRigAssetReference::EnsureAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAssetReference.h, строка 285 · prototype

```
void FCameraRigAssetReference::EnsureAllocationInfo(UE::Cameras::FCameraNodeEvaluationResult & OutResult) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104479)

Комментарий исходника

```
Ensure the variable and data tables have the allocations for our referenced camera rig.
```

<a id="sym-107247"></a>

## FCameraRigAssetReference::ApplyParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAssetReference.h, строка 288 · prototype

```
void FCameraRigAssetReference::ApplyParameterOverrides(UE::Cameras::FCameraVariableTable & OutVariableTable,bool bDrivenOnly) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104480)

Комментарий исходника

```
Applies the parameter override values to the given variable table.
```

<a id="sym-107248"></a>

## FCameraRigAssetReference::ApplyParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAssetReference.h, строка 291 · prototype

```
void FCameraRigAssetReference::ApplyParameterOverrides(UE::Cameras::FCameraVariableTable & OutVariableTable,UE::Cameras::FCameraContextDataTable & OutContextDataTable,bool bDrivenOnly) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104481)

Комментарий исходника

```
Applies the parameter override values to the given variable and context data tables.
```

<a id="sym-107249"></a>

## FCameraRigAssetReference::ApplyParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAssetReference.h, строка 294 · prototype

```
void FCameraRigAssetReference::ApplyParameterOverrides(UE::Cameras::FCameraNodeEvaluationResult & OutResult,bool bDrivenOnly) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104482)

Комментарий исходника

```
Applies the parameter override values to the given evaluation result.
```

<a id="sym-107250"></a>

## FCameraRigAssetReference::ApplyParameterOverridesAndDefaults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAssetReference.h, строка 297 · prototype

```
void FCameraRigAssetReference::ApplyParameterOverridesAndDefaults(UE::Cameras::FCameraNodeEvaluationResult & OutResult) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104483)

Комментарий исходника

```
Applies the parameter override values, or the default value if not overriden, to the given evaluation result.
```

<a id="sym-107251"></a>

## FCameraRigAssetReference::ApplyParameterOverridesImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAssetReference.h, строка 301 · prototype

```
void FCameraRigAssetReference::ApplyParameterOverridesImpl(UE::Cameras::FCameraVariableTable * OutVariableTable,UE::Cameras::FCameraContextDataTable * OutContextDataTable,bool bDrivenOnly,bool bApplyUnwrittenDefaults) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104484)

<a id="sym-107252"></a>

## FCameraRigAssetReference::GetCameraObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAssetReference.h, строка 306 · prototype

```
const UBaseCameraObject * FCameraRigAssetReference::GetCameraObject() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104478)

Комментарий исходника

```
FBaseCameraObjectReference interface.
```

<a id="sym-107253"></a>

## FCameraRigAssetReference::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAssetReference.h, строка 310 · prototype

```
bool FCameraRigAssetReference::SerializeFromMismatchedTag(FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0105.md#sym-104485)

<a id="sym-107254"></a>

## FCameraRigAssetReference::PostSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigAssetReference.h, строка 311 · prototype

```
void FCameraRigAssetReference::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104486)

<a id="sym-107255"></a>

## UE::Cameras::FCameraRigEvaluationInfo::FCameraRigEvaluationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigEvaluationInfo.h, строка 37 · function

```
UE::Cameras::FCameraRigEvaluationInfo::FCameraRigEvaluationInfo()
```

AST · строки 37–38

```
38 Пустое тело функции.
```

<a id="sym-107256"></a>

## UE::Cameras::FCameraRigEvaluationInfo::FCameraRigEvaluationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigEvaluationInfo.h, строка 40 · function

```
UE::Cameras::FCameraRigEvaluationInfo::FCameraRigEvaluationInfo(FCameraRigInstanceID InInstanceID,TSharedPtr<const FCameraEvaluationContext> InEvaluationContext,TObjectPtr<const UCameraRigAsset> InCameraRig,const FCameraNodeEvaluationResult * InLastResult,FCameraNodeEvaluator * InRootEvaluator)
```

AST · строки 40–51

```
46 Инициализирует — : InstanceID(InInstanceID) , EvaluationContext(InEvaluationContext) , CameraRig(InCameraRig) , LastResult(InLastResult) , RootEvaluator(InRootEvaluator)
51 Пустое тело функции.
```

<a id="sym-107257"></a>

## FCameraRigInstanceID::FCameraRigInstanceID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigInstanceID.h, строка 35 · function

```
FCameraRigInstanceID::FCameraRigInstanceID()
```

AST · строки 35–35

```
35 Инициализирует — : Value(INVALID), Layer(ECameraRigLayer::None)
35 Пустое тело функции.
```

<a id="sym-107258"></a>

## FCameraRigInstanceID::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigInstanceID.h, строка 37 · function

```
bool FCameraRigInstanceID::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда INVALID.

AST · строки 37–37

```
37 Возвращает Value != INVALID
```

<a id="sym-107259"></a>

## FCameraRigInstanceID::operator bool

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigInstanceID.h, строка 39 · function

```
FCameraRigInstanceID::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 39–39

```
39 Возвращает IsValid()
```

<a id="sym-107260"></a>

## operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigInstanceID.h, строка 43 · function

```
bool operator ==(FCameraRigInstanceID A,FCameraRigInstanceID B)
```

AST · строки 43–46

```
45 Возвращает A.Value == B.Value && A.Layer == B.Layer
```

<a id="sym-107261"></a>

## operator !=

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigInstanceID.h, строка 48 · function

```
bool operator !=(FCameraRigInstanceID A,FCameraRigInstanceID B)
```

AST · строки 48–51

```
50 Возвращает !(A == B)
```

<a id="sym-107262"></a>

## GetTypeHash

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigInstanceID.h, строка 53 · function

```
uint32 GetTypeHash(FCameraRigInstanceID In)
```

AST · строки 53–56

```
55 Возвращает HashCombineFast(In.Value, (uint32)In.Layer)
```

<a id="sym-107263"></a>

## operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigInstanceID.h, строка 58 · function

```
FArchive & operator <<(FArchive & Ar,FCameraRigInstanceID & In)
```

Границы Ctags · строки 58–63

```
60 Операция — Ar << In.Value
61 Операция — Ar << In.Layer
62 Возвращает Ar
```

<a id="sym-107264"></a>

## FCameraRigInstanceID::GetLayer

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigInstanceID.h, строка 68 · function

```
ECameraRigLayer FCameraRigInstanceID::GetLayer() const
```

AST · строки 68–68

```
68 Возвращает Layer
```

<a id="sym-107265"></a>

## FCameraRigInstanceID::ToBlendStackEntryID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigInstanceID.h, строка 71 · function

```
UE::Cameras::FBlendStackEntryID FCameraRigInstanceID::ToBlendStackEntryID() const
```

Возвращает результат UE::Cameras::FBlendStackEntryID с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает UE::Cameras::FBlendStackEntryID(Value)
```

<a id="sym-107266"></a>

## FCameraRigInstanceID::FromBlendStackEntryID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigInstanceID.h, строка 74 · function

```
FCameraRigInstanceID FCameraRigInstanceID::FromBlendStackEntryID(UE::Cameras::FBlendStackEntryID EntryID,ECameraRigLayer Layer)
```

Возвращает результат FCameraRigInstanceID с аргументами EntryID, Layer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает FCameraRigInstanceID(EntryID, Layer)
```

<a id="sym-107267"></a>

## FCameraRigInstanceID::FCameraRigInstanceID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigInstanceID.h, строка 81 · function

```
FCameraRigInstanceID::FCameraRigInstanceID(uint32 InValue,ECameraRigLayer InLayer)
```

AST · строки 81–84

```
82 Инициализирует — : Value(InValue) , Layer(InLayer)
84 Пустое тело функции.
```

<a id="sym-107268"></a>

## FCameraRigInstanceID::FCameraRigInstanceID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigInstanceID.h, строка 86 · function

```
FCameraRigInstanceID::FCameraRigInstanceID(const UE::Cameras::FBlendStackEntryID InBlendStackID,ECameraRigLayer InLayer)
```

AST · строки 86–89

```
87 Инициализирует — : Value(InBlendStackID.Value) , Layer(InLayer)
89 Пустое тело функции.
```

<a id="sym-107269"></a>

## UCameraRigInstanceFunctions::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigInstanceID.h, строка 117 · function

```
bool UCameraRigInstanceFunctions::IsValid(FCameraRigInstanceID InstanceID)
```

Возвращает результат InstanceID.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает InstanceID.IsValid()
```

<a id="sym-107270"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigJoints.h, строка 26 · prototype

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FCameraRigJoint & RigJoint)
```

[Разбор связанной реализации](symbols-0105.md#sym-104514)

<a id="sym-107271"></a>

## UE::Cameras::FCameraRigJoints::AddJoint

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigJoints.h, строка 38 · prototype

```
UE_API void UE::Cameras::FCameraRigJoints::AddJoint(const FCameraRigJoint & InJoint)
```

[Разбор связанной реализации](symbols-0105.md#sym-104515)

Комментарий исходника

```
Add a joint.
```

<a id="sym-107272"></a>

## UE::Cameras::FCameraRigJoints::AddJoint

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigJoints.h, строка 40 · prototype

```
UE_API void UE::Cameras::FCameraRigJoints::AddJoint(const FCameraVariableDefinition & InVariableDefinition,const FTransform3d & InTransform)
```

[Разбор связанной реализации](symbols-0105.md#sym-104516)

Комментарий исходника

```
Add a joint.
```

<a id="sym-107273"></a>

## UE::Cameras::FCameraRigJoints::AddYawPitchJoint

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigJoints.h, строка 42 · prototype

```
UE_API void UE::Cameras::FCameraRigJoints::AddYawPitchJoint(const FTransform3d & InTransform)
```

[Разбор связанной реализации](symbols-0105.md#sym-104517)

Комментарий исходника

```
Add a joint related to the yaw/pitch built-in variable.
```

<a id="sym-107274"></a>

## UE::Cameras::FCameraRigJoints::GetJoints

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigJoints.h, строка 45 · function

```
TArrayView<const FCameraRigJoint> UE::Cameras::FCameraRigJoints::GetJoints() const
```

AST · строки 45–45

```
45 Возвращает Joints
```

<a id="sym-107275"></a>

## UE::Cameras::FCameraRigJoints::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigJoints.h, строка 48 · prototype

```
UE_API void UE::Cameras::FCameraRigJoints::Reset()
```

[Разбор связанной реализации](symbols-0105.md#sym-104518)

Комментарий исходника

```
Removes all previously added joints.
```

<a id="sym-107276"></a>

## UE::Cameras::FCameraRigJoints::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigJoints.h, строка 50 · prototype

```
UE_API void UE::Cameras::FCameraRigJoints::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104519)

<a id="sym-107277"></a>

## UE::Cameras::FCameraRigJoints::OverrideAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigJoints.h, строка 55 · prototype

```
UE_API void UE::Cameras::FCameraRigJoints::OverrideAll(const FCameraRigJoints & OtherJoints)
```

[Разбор связанной реализации](symbols-0105.md#sym-104520)

Комментарий исходника

```
Override the joints with another set of joints.
```

<a id="sym-107278"></a>

## UE::Cameras::FCameraRigJoints::LerpAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigJoints.h, строка 58 · prototype

```
UE_API void UE::Cameras::FCameraRigJoints::LerpAll(const FCameraRigJoints & ToJoints,float BlendFactor)
```

[Разбор связанной реализации](symbols-0105.md#sym-104521)

Комментарий исходника

```
Interpolate the joints towards anoter set of joints.
```

<a id="sym-107279"></a>

## UCameraRigProxyAsset::GetGuid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigProxyAsset.h, строка 25 · function

```
const FGuid & UCameraRigProxyAsset::GetGuid() const
```

Границы Ctags · строки 25–25

```
25 Возвращает Guid
```

<a id="sym-107280"></a>

## UCameraRigProxyAsset::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigProxyAsset.h, строка 28 · prototype

```
void UCameraRigProxyAsset::PostLoad()
```

[Разбор связанной реализации](symbols-0105.md#sym-104522)

Комментарий исходника

```
UObject interface.
```

<a id="sym-107281"></a>

## UCameraRigProxyAsset::PostInitProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigProxyAsset.h, строка 29 · prototype

```
void UCameraRigProxyAsset::PostInitProperties()
```

[Разбор связанной реализации](symbols-0105.md#sym-104523)

<a id="sym-107282"></a>

## UCameraRigProxyAsset::PostDuplicate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigProxyAsset.h, строка 30 · prototype

```
void UCameraRigProxyAsset::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0105.md#sym-104524)

<a id="sym-107283"></a>

## FCameraRigProxyRedirectTable::ResolveProxy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigProxyRedirectTable.h, строка 53 · prototype

```
UCameraRigAsset * FCameraRigProxyRedirectTable::ResolveProxy(const FCameraRigProxyResolveParams & InParams) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104525)

Комментарий исходника

```
Resolves a given proxy to an actual camera rig.
Returns nullptr if the given proxy wasn't found, or not mapped to anything in the table.
```

<a id="sym-107284"></a>

## FCameraRigProxyRedirectTable::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigProxyRedirectTable.h, строка 59 · prototype

```
bool FCameraRigProxyRedirectTable::SerializeFromMismatchedTag(FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

Реализация для этой записи пока не установлена.

<a id="sym-107285"></a>

## UCameraRigTransitionCondition::TransitionMatches

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigTransition.h, строка 63 · prototype

```
UE_API bool UCameraRigTransitionCondition::TransitionMatches(const FCameraRigTransitionConditionMatchParams & Params) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104527)

Комментарий исходника

```
Evaluates whether this transition should be used.
```

<a id="sym-107286"></a>

## UCameraRigTransitionCondition::Build

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigTransition.h, строка 66 · prototype

```
UE_API void UCameraRigTransitionCondition::Build(FCameraObjectBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-0105.md#sym-104528)

Комментарий исходника

```
Build process callback for this transition.
```

<a id="sym-107287"></a>

## UCameraRigTransitionCondition::OnTransitionMatches

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigTransition.h, строка 71 · function

```
bool UCameraRigTransitionCondition::OnTransitionMatches(const FCameraRigTransitionConditionMatchParams & Params) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–71

```
71 Возвращает false
```

<a id="sym-107288"></a>

## UCameraRigTransitionCondition::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigTransition.h, строка 74 · function

```
void UCameraRigTransitionCondition::OnBuild(FCameraObjectBuildContext & BuildContext)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-107289"></a>

## UCameraRigTransitionCondition::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigTransition.h, строка 79 · prototype

```
UE_API void UCameraRigTransitionCondition::PostLoad()
```

[Разбор связанной реализации](symbols-0105.md#sym-104526)

Комментарий исходника

```
UObject interface.
```

<a id="sym-107290"></a>

## UCameraRigTransitionCondition::GetGraphNodePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigTransition.h, строка 83 · prototype

```
UE_API void UCameraRigTransitionCondition::GetGraphNodePosition(FName InGraphName,int32 & NodePosX,int32 & NodePosY) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104529)

<a id="sym-107291"></a>

## UCameraRigTransitionCondition::OnGraphNodeMoved

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigTransition.h, строка 84 · prototype

```
UE_API void UCameraRigTransitionCondition::OnGraphNodeMoved(FName InGraphName,int32 NodePosX,int32 NodePosY,bool bMarkDirty)
```

[Разбор связанной реализации](symbols-0105.md#sym-104530)

<a id="sym-107292"></a>

## UCameraRigTransitionCondition::GetSupportFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigTransition.h, строка 85 · function

```
EObjectTreeGraphObjectSupportFlags UCameraRigTransitionCondition::GetSupportFlags(FName InGraphName) const
```

AST · строки 85–85

```
85 Возвращает EObjectTreeGraphObjectSupportFlags::CommentText
```

<a id="sym-107293"></a>

## UCameraRigTransitionCondition::GetGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigTransition.h, строка 86 · prototype

```
UE_API const FString & UCameraRigTransitionCondition::GetGraphNodeCommentText(FName InGraphName) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104531)

<a id="sym-107294"></a>

## UCameraRigTransitionCondition::OnUpdateGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigTransition.h, строка 87 · prototype

```
UE_API void UCameraRigTransitionCondition::OnUpdateGraphNodeCommentText(FName InGraphName,const FString & NewComment)
```

[Разбор связанной реализации](symbols-0105.md#sym-104532)

<a id="sym-107295"></a>

## UCameraRigTransition::AllConditionsMatch

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigTransition.h, строка 185 · prototype

```
UE_API bool UCameraRigTransition::AllConditionsMatch(const FCameraRigTransitionConditionMatchParams & Params) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104534)

Комментарий исходника

```
Returns whether all transition condition matches the given parameters.
```

<a id="sym-107296"></a>

## UCameraRigTransition::Build

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigTransition.h, строка 188 · prototype

```
UE_API void UCameraRigTransition::Build(FCameraObjectBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-0105.md#sym-104535)

Комментарий исходника

```
Build process callback for this transition.
```

<a id="sym-107297"></a>

## UCameraRigTransition::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigTransition.h, строка 193 · prototype

```
UE_API void UCameraRigTransition::PostLoad()
```

[Разбор связанной реализации](symbols-0105.md#sym-104533)

Комментарий исходника

```
UObject interface.
```

<a id="sym-107298"></a>

## UCameraRigTransition::GetGraphNodePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigTransition.h, строка 197 · prototype

```
UE_API void UCameraRigTransition::GetGraphNodePosition(FName InGraphName,int32 & NodePosX,int32 & NodePosY) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104536)

<a id="sym-107299"></a>

## UCameraRigTransition::OnGraphNodeMoved

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigTransition.h, строка 198 · prototype

```
UE_API void UCameraRigTransition::OnGraphNodeMoved(FName InGraphName,int32 NodePosX,int32 NodePosY,bool bMarkDirty)
```

[Разбор связанной реализации](symbols-0105.md#sym-104537)

<a id="sym-107300"></a>

## UCameraRigTransition::GetSupportFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigTransition.h, строка 199 · function

```
EObjectTreeGraphObjectSupportFlags UCameraRigTransition::GetSupportFlags(FName InGraphName) const
```

AST · строки 199–199

```
199 Возвращает EObjectTreeGraphObjectSupportFlags::CommentText
```

<a id="sym-107301"></a>

## UCameraRigTransition::GetGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigTransition.h, строка 200 · prototype

```
UE_API const FString & UCameraRigTransition::GetGraphNodeCommentText(FName InGraphName) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104538)

<a id="sym-107302"></a>

## UCameraRigTransition::OnUpdateGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraRigTransition.h, строка 201 · prototype

```
UE_API void UCameraRigTransition::OnUpdateGraphNodeCommentText(FName InGraphName,const FString & NewComment)
```

[Разбор связанной реализации](symbols-0105.md#sym-104539)

<a id="sym-107303"></a>

## UCameraShakeAsset::BuildCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAsset.h, строка 59 · prototype

```
void UCameraShakeAsset::BuildCameraShake()
```

[Разбор связанной реализации](symbols-0105.md#sym-104540)

Комментарий исходника

```
Builds this camera shake asset.
```

<a id="sym-107304"></a>

## UCameraShakeAsset::BuildCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAsset.h, строка 62 · prototype

```
void UCameraShakeAsset::BuildCameraShake(UE::Cameras::FCameraBuildContext & InBuildContext)
```

[Разбор связанной реализации](symbols-0105.md#sym-104541)

Комментарий исходника

```
Builds this camera shake asset.
```

<a id="sym-107305"></a>

## UCameraShakeAsset::GetRootNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAsset.h, строка 67 · prototype

```
UCameraNode * UCameraShakeAsset::GetRootNode()
```

[Разбор связанной реализации](symbols-0105.md#sym-104542)

Комментарий исходника

```
BaseCameraObject interface.
```

<a id="sym-107306"></a>

## UCameraShakeAsset::GetBuildStatus

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAsset.h, строка 70 · function

```
ECameraBuildStatus UCameraShakeAsset::GetBuildStatus() const
```

AST · строки 70–70

```
70 Возвращает BuildStatus
```

<a id="sym-107307"></a>

## UCameraShakeAsset::DirtyBuildStatus

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAsset.h, строка 71 · prototype

```
void UCameraShakeAsset::DirtyBuildStatus()
```

[Разбор связанной реализации](symbols-0105.md#sym-104543)

<a id="sym-107308"></a>

## UCameraShakeAsset::GetGraphNodePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAsset.h, строка 77 · prototype

```
void UCameraShakeAsset::GetGraphNodePosition(FName InGraphName,int32 & NodePosX,int32 & NodePosY) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104546)

<a id="sym-107309"></a>

## UCameraShakeAsset::OnGraphNodeMoved

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAsset.h, строка 78 · prototype

```
void UCameraShakeAsset::OnGraphNodeMoved(FName InGraphName,int32 NodePosX,int32 NodePosY,bool bMarkDirty)
```

[Разбор связанной реализации](symbols-0105.md#sym-104547)

<a id="sym-107310"></a>

## UCameraShakeAsset::GetSupportFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAsset.h, строка 79 · prototype

```
EObjectTreeGraphObjectSupportFlags UCameraShakeAsset::GetSupportFlags(FName InGraphName) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104548)

<a id="sym-107311"></a>

## UCameraShakeAsset::GetGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAsset.h, строка 80 · prototype

```
const FString & UCameraShakeAsset::GetGraphNodeCommentText(FName InGraphName) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104549)

<a id="sym-107312"></a>

## UCameraShakeAsset::OnUpdateGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAsset.h, строка 81 · prototype

```
void UCameraShakeAsset::OnUpdateGraphNodeCommentText(FName InGraphName,const FString & NewComment)
```

[Разбор связанной реализации](symbols-0105.md#sym-104550)

<a id="sym-107313"></a>

## UCameraShakeAsset::GetGraphNodeName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAsset.h, строка 82 · prototype

```
void UCameraShakeAsset::GetGraphNodeName(FName InGraphName,FText & OutName) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104551)

<a id="sym-107314"></a>

## UCameraShakeAsset::GetConnectableObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAsset.h, строка 87 · prototype

```
void UCameraShakeAsset::GetConnectableObjects(FName InGraphName,TSet<UObject * > & OutObjects) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104552)

<a id="sym-107315"></a>

## UCameraShakeAsset::AddConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAsset.h, строка 88 · prototype

```
void UCameraShakeAsset::AddConnectableObject(FName InGraphName,UObject * InObject)
```

[Разбор связанной реализации](symbols-0105.md#sym-104553)

<a id="sym-107316"></a>

## UCameraShakeAsset::RemoveConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAsset.h, строка 89 · prototype

```
void UCameraShakeAsset::RemoveConnectableObject(FName InGraphName,UObject * InObject)
```

[Разбор связанной реализации](symbols-0105.md#sym-104554)

<a id="sym-107317"></a>

## UCameraShakeAsset::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAsset.h, строка 93 · prototype

```
void UCameraShakeAsset::PostLoad()
```

[Разбор связанной реализации](symbols-0105.md#sym-104544)

Комментарий исходника

```
UObject interface.
```

<a id="sym-107318"></a>

## UCameraShakeAsset::PreSave

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAsset.h, строка 94 · prototype

```
void UCameraShakeAsset::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0105.md#sym-104545)

<a id="sym-107319"></a>

## FCameraShakeAssetReference::FCameraShakeAssetReference

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAssetReference.h, строка 33 · prototype

```
FCameraShakeAssetReference::FCameraShakeAssetReference()
```

[Разбор связанной реализации](symbols-0105.md#sym-104555)

<a id="sym-107320"></a>

## FCameraShakeAssetReference::FCameraShakeAssetReference

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAssetReference.h, строка 34 · prototype

```
FCameraShakeAssetReference::FCameraShakeAssetReference(UCameraShakeAsset * InCameraShake)
```

[Разбор связанной реализации](symbols-0105.md#sym-104556)

<a id="sym-107321"></a>

## FCameraShakeAssetReference::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAssetReference.h, строка 37 · function

```
bool FCameraShakeAssetReference::IsValid() const
```

Результат определяет оператор != для левого операнда CameraShake и правого операнда nullptr.

AST · строки 37–40

```
39 Возвращает CameraShake != nullptr
```

<a id="sym-107322"></a>

## FCameraShakeAssetReference::GetCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAssetReference.h, строка 43 · function

```
UCameraShakeAsset * FCameraShakeAssetReference::GetCameraShake()
```

AST · строки 43–46

```
45 Возвращает CameraShake
```

<a id="sym-107323"></a>

## FCameraShakeAssetReference::GetCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAssetReference.h, строка 49 · function

```
const UCameraShakeAsset * FCameraShakeAssetReference::GetCameraShake() const
```

AST · строки 49–52

```
51 Возвращает CameraShake
```

<a id="sym-107324"></a>

## FCameraShakeAssetReference::SetCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAssetReference.h, строка 55 · function

```
void FCameraShakeAssetReference::SetCameraShake(UCameraShakeAsset * InCameraShake)
```

AST · строки 55–62

```
57 Если (CameraShake != InCameraShake)
59   Записывает в CameraShake значение InCameraShake
60   Вызывает RebuildParameters()
```

<a id="sym-107325"></a>

## FCameraShakeAssetReference::EnsureAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAssetReference.h, строка 67 · prototype

```
void FCameraShakeAssetReference::EnsureAllocationInfo(UE::Cameras::FCameraNodeEvaluationResult & OutResult) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104558)

Комментарий исходника

```
Ensure the variable and data tables have the allocations for our referenced camera shake.
```

<a id="sym-107326"></a>

## FCameraShakeAssetReference::ApplyParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAssetReference.h, строка 70 · prototype

```
void FCameraShakeAssetReference::ApplyParameterOverrides(UE::Cameras::FCameraVariableTable & OutVariableTable,bool bDrivenOnly) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104559)

Комментарий исходника

```
Applies the parameter override values to the given variable table.
```

<a id="sym-107327"></a>

## FCameraShakeAssetReference::ApplyParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAssetReference.h, строка 73 · prototype

```
void FCameraShakeAssetReference::ApplyParameterOverrides(UE::Cameras::FCameraVariableTable & OutVariableTable,UE::Cameras::FCameraContextDataTable & OutContextDataTable,bool bDrivenOnly) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104560)

Комментарий исходника

```
Applies the parameter override values to the given variable and context data tables..
```

<a id="sym-107328"></a>

## FCameraShakeAssetReference::ApplyParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAssetReference.h, строка 76 · prototype

```
void FCameraShakeAssetReference::ApplyParameterOverrides(UE::Cameras::FCameraNodeEvaluationResult & OutResult,bool bDrivenOnly) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104561)

Комментарий исходника

```
Applies the parameter override values to the given evaluation result.
```

<a id="sym-107329"></a>

## FCameraShakeAssetReference::ApplyParameterOverridesAndDefaults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAssetReference.h, строка 79 · prototype

```
void FCameraShakeAssetReference::ApplyParameterOverridesAndDefaults(UE::Cameras::FCameraNodeEvaluationResult & OutResult) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104562)

Комментарий исходника

```
Applies the parameter override values, or the default value if not overriden, to the given evaluation result.
```

<a id="sym-107330"></a>

## FCameraShakeAssetReference::ApplyParameterOverridesImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAssetReference.h, строка 83 · prototype

```
void FCameraShakeAssetReference::ApplyParameterOverridesImpl(UE::Cameras::FCameraVariableTable * OutVariableTable,UE::Cameras::FCameraContextDataTable * OutContextDataTable,bool bDrivenOnly,bool bApplyUnwrittenDefaults) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104563)

<a id="sym-107331"></a>

## FCameraShakeAssetReference::GetCameraObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeAssetReference.h, строка 88 · prototype

```
const UBaseCameraObject * FCameraShakeAssetReference::GetCameraObject() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104557)

Комментарий исходника

```
FBaseCameraObjectReference interface.
```

<a id="sym-107332"></a>

## FCameraShakeInstanceID::FCameraShakeInstanceID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeInstanceID.h, строка 20 · function

```
FCameraShakeInstanceID::FCameraShakeInstanceID()
```

AST · строки 20–20

```
20 Инициализирует — : Value(INVALID)
20 Пустое тело функции.
```

<a id="sym-107333"></a>

## FCameraShakeInstanceID::FCameraShakeInstanceID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeInstanceID.h, строка 22 · function

```
FCameraShakeInstanceID::FCameraShakeInstanceID(uint32 InValue)
```

AST · строки 22–24

```
23 Инициализирует — : Value(InValue)
24 Пустое тело функции.
```

<a id="sym-107334"></a>

## FCameraShakeInstanceID::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeInstanceID.h, строка 26 · function

```
bool FCameraShakeInstanceID::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда INVALID.

AST · строки 26–26

```
26 Возвращает Value != INVALID
```

<a id="sym-107335"></a>

## FCameraShakeInstanceID::operator bool

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeInstanceID.h, строка 28 · function

```
FCameraShakeInstanceID::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 28–28

```
28 Возвращает IsValid()
```

<a id="sym-107336"></a>

## operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeInstanceID.h, строка 32 · function

```
bool operator ==(FCameraShakeInstanceID A,FCameraShakeInstanceID B)
```

Результат определяет оператор == для левого операнда A.Value и правого операнда B.Value.

AST · строки 32–35

```
34 Возвращает A.Value == B.Value
```

<a id="sym-107337"></a>

## operator !=

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeInstanceID.h, строка 37 · function

```
bool operator !=(FCameraShakeInstanceID A,FCameraShakeInstanceID B)
```

AST · строки 37–40

```
39 Возвращает !(A == B)
```

<a id="sym-107338"></a>

## GetTypeHash

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeInstanceID.h, строка 42 · function

```
uint32 GetTypeHash(FCameraShakeInstanceID In)
```

AST · строки 42–45

```
44 Возвращает In.Value
```

<a id="sym-107339"></a>

## operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeInstanceID.h, строка 47 · function

```
FArchive & operator <<(FArchive & Ar,FCameraShakeInstanceID & In)
```

Границы Ctags · строки 47–51

```
49 Операция — Ar << In.Value
50 Возвращает Ar
```

<a id="sym-107340"></a>

## UCameraShakeInstanceFunctionLibrary::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraShakeInstanceID.h, строка 77 · function

```
bool UCameraShakeInstanceFunctionLibrary::IsValid(const FCameraShakeInstanceID CameraShakeInstanceID)
```

Возвращает результат CameraShakeInstanceID.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает CameraShakeInstanceID.IsValid()
```

<a id="sym-107341"></a>

## UE::Cameras::FCameraSystemEvaluationResult::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 106 · prototype

```
void UE::Cameras::FCameraSystemEvaluationResult::Reset()
```

[Разбор связанной реализации](symbols-0105.md#sym-104564)

Комментарий исходника

```
Reset this result to its default (non-valid) state.
```

<a id="sym-107342"></a>

## UE::Cameras::FCameraSystemEvaluationResult::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 109 · prototype

```
void UE::Cameras::FCameraSystemEvaluationResult::Reset(const FCameraNodeEvaluationResult & NodeResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104565)

Комментарий исходника

```
Set this result to be equivalent to the given evaluation result.
```

<a id="sym-107343"></a>

## UE::Cameras::FCameraSystemEvaluator::FCameraSystemEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 186 · prototype

```
UE::Cameras::FCameraSystemEvaluator::FCameraSystemEvaluator()
```

[Разбор связанной реализации](symbols-0105.md#sym-104566)

Комментарий исходника

```
Builds a new camera system. Initialize must be called before the system is used.
```

<a id="sym-107344"></a>

## UE::Cameras::FCameraSystemEvaluator::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 189 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::Initialize(TObjectPtr<UObject> InOwner=nullptr)
```

[Разбор связанной реализации](symbols-0105.md#sym-104567)

Комментарий исходника

```
Initializes the camera system.
```

<a id="sym-107345"></a>

## UE::Cameras::FCameraSystemEvaluator::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 191 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::Initialize(const FCameraSystemEvaluatorCreateParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104568)

Комментарий исходника

```
Initializes the camera system.
```

<a id="sym-107346"></a>

## UE::Cameras::FCameraSystemEvaluator::~FCameraSystemEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 193 · prototype

```
UE::Cameras::FCameraSystemEvaluator::~FCameraSystemEvaluator()
```

[Разбор связанной реализации](symbols-0105.md#sym-104569)

<a id="sym-107347"></a>

## UE::Cameras::FCameraSystemEvaluator::GetOwner

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 198 · function

```
UObject * UE::Cameras::FCameraSystemEvaluator::GetOwner() const
```

Возвращает результат WeakOwner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает WeakOwner.Get()
```

<a id="sym-107348"></a>

## UE::Cameras::FCameraSystemEvaluator::GetRole

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 201 · function

```
ECameraSystemEvaluatorRole UE::Cameras::FCameraSystemEvaluator::GetRole() const
```

AST · строки 201–201

```
201 Возвращает Role
```

<a id="sym-107349"></a>

## UE::Cameras::FCameraSystemEvaluator::GetDebugID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 205 · function

```
FCameraSystemDebugID UE::Cameras::FCameraSystemEvaluator::GetDebugID() const
```

AST · строки 205–205

```
205 Возвращает DebugID
```

<a id="sym-107350"></a>

## UE::Cameras::FCameraSystemEvaluator::PushEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 211 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::PushEvaluationContext(TSharedRef<FCameraEvaluationContext> EvaluationContext)
```

[Разбор связанной реализации](symbols-0105.md#sym-104571)

Комментарий исходника

```
Push a new evaluation context on the stack.
```

<a id="sym-107351"></a>

## UE::Cameras::FCameraSystemEvaluator::RemoveEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 213 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::RemoveEvaluationContext(TSharedRef<FCameraEvaluationContext> EvaluationContext)
```

[Разбор связанной реализации](symbols-0105.md#sym-104572)

Комментарий исходника

```
Remove an existing evaluation context from the stack.
```

<a id="sym-107352"></a>

## UE::Cameras::FCameraSystemEvaluator::PopEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 215 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::PopEvaluationContext()
```

[Разбор связанной реализации](symbols-0105.md#sym-104573)

Комментарий исходника

```
Pop the active (top) evaluation context from the stack.
```

<a id="sym-107353"></a>

## UE::Cameras::FCameraSystemEvaluator::GetEvaluationContextStack

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 218 · function

```
FCameraEvaluationContextStack & UE::Cameras::FCameraSystemEvaluator::GetEvaluationContextStack()
```

Границы Ctags · строки 218–218

```
218 Возвращает ContextStack
```

<a id="sym-107354"></a>

## UE::Cameras::FCameraSystemEvaluator::GetEvaluationContextStack

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 220 · function

```
const FCameraEvaluationContextStack & UE::Cameras::FCameraSystemEvaluator::GetEvaluationContextStack() const
```

Границы Ctags · строки 220–220

```
220 Возвращает ContextStack
```

<a id="sym-107355"></a>

## UE::Cameras::FCameraSystemEvaluator::RegisterEvaluationService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 225 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::RegisterEvaluationService(TSharedRef<FCameraEvaluationService> EvaluationService)
```

[Разбор связанной реализации](symbols-0105.md#sym-104574)

Комментарий исходника

```
Registers an evaluation service on this camera system.
```

<a id="sym-107356"></a>

## UE::Cameras::FCameraSystemEvaluator::UnregisterEvaluationService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 227 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::UnregisterEvaluationService(TSharedRef<FCameraEvaluationService> EvaluationService)
```

[Разбор связанной реализации](symbols-0105.md#sym-104575)

Комментарий исходника

```
Unregisters an evaluation service from this camera system.
```

<a id="sym-107357"></a>

## UE::Cameras::FCameraSystemEvaluator::GetEvaluationServices

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 229 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::GetEvaluationServices(TArray<TSharedPtr<FCameraEvaluationService>> & OutEvaluationServices) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104576)

Комментарий исходника

```
Get currently registered evaluation services.
```

<a id="sym-107358"></a>

## UE::Cameras::FCameraSystemEvaluator::FindEvaluationService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 232 · prototype

```
TSharedPtr<FCameraEvaluationService> UE::Cameras::FCameraSystemEvaluator::FindEvaluationService(const FCameraObjectTypeID & TypeID) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104577)

Комментарий исходника

```
Finds an evaluation service of the given type.
```

<a id="sym-107359"></a>

## UE::Cameras::FCameraSystemEvaluator::FindEvaluationService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 236 · function

```
TSharedPtr<EvaluationServiceType> UE::Cameras::FCameraSystemEvaluator::FindEvaluationService() const
```

AST · строки 236–244

```
238 Объявляет — TSharedPtr<FCameraEvaluationService> EvaluationService = FindEvaluationService(EvaluationServiceType::StaticTypeID());
239 Если (EvaluationService)
241   Возвращает StaticCastSharedPtr<EvaluationServiceType>(EvaluationService)
243 Возвращает nullptr
```

<a id="sym-107360"></a>

## UE::Cameras::FCameraSystemEvaluator::FindOrRegisterEvaluationService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 248 · function

```
TSharedRef<EvaluationServiceType> UE::Cameras::FCameraSystemEvaluator::FindOrRegisterEvaluationService()
```

AST · строки 248–257

```
250 Объявляет — TSharedPtr<EvaluationServiceType> EvaluationService = FindEvaluationService<EvaluationServiceType>();
251 Если (!EvaluationService)
253   Записывает в EvaluationService значение MakeShared<EvaluationServiceType>()
254   Вызывает RegisterEvaluationService(EvaluationService.ToSharedRef())
256 Возвращает EvaluationService.ToSharedRef()
```

<a id="sym-107361"></a>

## UE::Cameras::FCameraSystemEvaluator::Update

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 262 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::Update(const FCameraSystemEvaluationParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104578)

Комментарий исходника

```
Run an update of the camera system.
```

<a id="sym-107362"></a>

## UE::Cameras::FCameraSystemEvaluator::ViewRotationPreviewUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 265 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::ViewRotationPreviewUpdate(const FCameraSystemEvaluationParams & Params,FCameraSystemViewRotationEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104585)

Комментарий исходника

```
Run a view rotation preview update of the camera system.
```

<a id="sym-107363"></a>

## UE::Cameras::FCameraSystemEvaluator::GetRootNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 268 · function

```
FRootCameraNodeEvaluator * UE::Cameras::FCameraSystemEvaluator::GetRootNodeEvaluator() const
```

AST · строки 268–268

```
268 Возвращает RootEvaluator
```

<a id="sym-107364"></a>

## UE::Cameras::FCameraSystemEvaluator::GetEvaluatedResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 271 · function

```
const FCameraSystemEvaluationResult & UE::Cameras::FCameraSystemEvaluator::GetEvaluatedResult() const
```

Границы Ctags · строки 271–271

```
271 Возвращает Result
```

<a id="sym-107365"></a>

## UE::Cameras::FCameraSystemEvaluator::GetPreVisualLayerEvaluatedResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 274 · function

```
const FCameraSystemEvaluationResult & UE::Cameras::FCameraSystemEvaluator::GetPreVisualLayerEvaluatedResult() const
```

Границы Ctags · строки 274–274

```
274 Возвращает PreVisualResult
```

<a id="sym-107366"></a>

## UE::Cameras::FCameraSystemEvaluator::GetEvaluatedCameraView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 277 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::GetEvaluatedCameraView(FMinimalViewInfo & DesiredView)
```

[Разбор связанной реализации](symbols-0105.md#sym-104586)

Комментарий исходника

```
Get the last evaluated camera.
```

<a id="sym-107367"></a>

## UE::Cameras::FCameraSystemEvaluator::ExecuteOperation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 280 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::ExecuteOperation(FCameraOperation & Operation)
```

[Разбор связанной реализации](symbols-0105.md#sym-104587)

Комментарий исходника

```
Executes an operation, to be dispatched by the root node evaluator.
```

<a id="sym-107368"></a>

## UE::Cameras::FCameraSystemEvaluator::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 283 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0105.md#sym-104570)

Комментарий исходника

```
Collect reference objects for the garbage collector.
```

<a id="sym-107369"></a>

## UE::Cameras::FCameraSystemEvaluator::EditorPreviewUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 287 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::EditorPreviewUpdate(const FCameraSystemEvaluationParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104588)

Комментарий исходника

```
Run an update suitable for an in-editor preview.
```

<a id="sym-107370"></a>

## UE::Cameras::FCameraSystemEvaluator::DrawEditorPreview

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 290 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::DrawEditorPreview(const FCameraSystemEditorPreviewParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104589)

Комментарий исходника

```
Render information about the state of the camera system in-editor.
```

<a id="sym-107371"></a>

## UE::Cameras::FCameraSystemEvaluator::DebugUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 294 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::DebugUpdate(const FCameraSystemDebugUpdateParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104593)

<a id="sym-107372"></a>

## UE::Cameras::FCameraSystemEvaluator::UpdateImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 299 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::UpdateImpl(float DeltaTime,ECameraNodeEvaluationType EvaluationType)
```

[Разбор связанной реализации](symbols-0105.md#sym-104579)

<a id="sym-107373"></a>

## UE::Cameras::FCameraSystemEvaluator::UpdateCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 301 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::UpdateCameraDirector(float DeltaTime,FCameraDirectorEvaluator * CameraDirectorEvaluator)
```

[Разбор связанной реализации](symbols-0105.md#sym-104580)

<a id="sym-107374"></a>

## UE::Cameras::FCameraSystemEvaluator::GetCombinedCameraRigRequest

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 302 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::GetCombinedCameraRigRequest(TConstArrayView<FCameraRigActivationDeactivationRequest> Requests,FCameraRigActivationDeactivationRequest & OutCombinedRequest)
```

[Разбор связанной реализации](symbols-0105.md#sym-104581)

<a id="sym-107375"></a>

## UE::Cameras::FCameraSystemEvaluator::PreUpdateServices

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 304 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::PreUpdateServices(float DeltaTime,ECameraNodeEvaluationType EvaluationType)
```

[Разбор связанной реализации](symbols-0105.md#sym-104582)

<a id="sym-107376"></a>

## UE::Cameras::FCameraSystemEvaluator::PostCameraDirectorUpdateServices

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 305 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::PostCameraDirectorUpdateServices(float DeltaTime,ECameraNodeEvaluationType EvaluationType)
```

[Разбор связанной реализации](symbols-0105.md#sym-104583)

<a id="sym-107377"></a>

## UE::Cameras::FCameraSystemEvaluator::PostUpdateServices

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 306 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::PostUpdateServices(float DeltaTime,ECameraNodeEvaluationType EvaluationType)
```

[Разбор связанной реализации](symbols-0105.md#sym-104584)

<a id="sym-107378"></a>

## UE::Cameras::FCameraSystemEvaluator::IsDebugTraceEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 309 · prototype

```
bool UE::Cameras::FCameraSystemEvaluator::IsDebugTraceEnabled()
```

[Разбор связанной реализации](symbols-0105.md#sym-104590)

<a id="sym-107379"></a>

## UE::Cameras::FCameraSystemEvaluator::ShouldBuildOrDrawDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 310 · prototype

```
bool UE::Cameras::FCameraSystemEvaluator::ShouldBuildOrDrawDebugBlocks()
```

[Разбор связанной реализации](symbols-0105.md#sym-104591)

<a id="sym-107380"></a>

## UE::Cameras::FCameraSystemEvaluator::BuildDebugBlocksIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraSystemEvaluator.h, строка 311 · prototype

```
void UE::Cameras::FCameraSystemEvaluator::BuildDebugBlocksIfNeeded()
```

[Разбор связанной реализации](symbols-0105.md#sym-104592)

<a id="sym-107381"></a>

## UE::Cameras::FCameraValueInterpolationResult::FCameraValueInterpolationResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 34 · function

```
UE::Cameras::FCameraValueInterpolationResult::FCameraValueInterpolationResult(FCameraVariableTable & InVariableTable)
```

AST · строки 34–36

```
35 Инициализирует — : VariableTable(InVariableTable)
36 Пустое тело функции.
```

<a id="sym-107382"></a>

## UE::Cameras::TCameraValueInterpolator::TCameraValueInterpolator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 64 · function

```
UE::Cameras::TCameraValueInterpolator::TCameraValueInterpolator(const UCameraValueInterpolator * InParameters)
```

AST · строки 64–69

```
65 Инициализирует — : Parameters(InParameters) , CurrentValue(ValueType()) , TargetValue(ValueType()) , bIsFinished(false)
69 Пустое тело функции.
```

<a id="sym-107383"></a>

## UE::Cameras::TCameraValueInterpolator::~TCameraValueInterpolator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 72 · prototype

```
UE::Cameras::TCameraValueInterpolator::~TCameraValueInterpolator()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-107384"></a>

## UE::Cameras::TCameraValueInterpolator::GetParametersAs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 76 · function

```
const TInterpolatorClass * UE::Cameras::TCameraValueInterpolator::GetParametersAs() const
```

AST · строки 76–76

```
76 Возвращает Cast<TInterpolatorClass>(Parameters)
```

<a id="sym-107385"></a>

## UE::Cameras::TCameraValueInterpolator::GetCurrentValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 79 · function

```
ValueType UE::Cameras::TCameraValueInterpolator::GetCurrentValue() const
```

AST · строки 79–79

```
79 Возвращает CurrentValue
```

<a id="sym-107386"></a>

## UE::Cameras::TCameraValueInterpolator::GetTargetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 82 · function

```
ValueType UE::Cameras::TCameraValueInterpolator::GetTargetValue() const
```

AST · строки 82–82

```
82 Возвращает TargetValue
```

<a id="sym-107387"></a>

## UE::Cameras::TCameraValueInterpolator::IsFinished

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 89 · function

```
bool UE::Cameras::TCameraValueInterpolator::IsFinished() const
```

AST · строки 89–89

```
89 Возвращает bIsFinished
```

<a id="sym-107388"></a>

## UE::Cameras::TCameraValueInterpolator::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 92 · function

```
void UE::Cameras::TCameraValueInterpolator::Reset(ValueTypeParam NewCurrentValue,ValueTypeParam NewTargetValue)
```

AST · строки 92–101

```
94 Объявляет — ValueType OldCurrentValue = CurrentValue;
95 Объявляет — ValueType OldTargetValue = TargetValue;
97 Записывает в CurrentValue значение NewCurrentValue
98 Записывает в TargetValue значение NewTargetValue
100 Вызывает OnReset(OldCurrentValue, OldTargetValue)
```

<a id="sym-107389"></a>

## UE::Cameras::TCameraValueInterpolator::Run

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 104 · function

```
ValueType UE::Cameras::TCameraValueInterpolator::Run(const FCameraValueInterpolationParams & Params,FCameraValueInterpolationResult & OutResult)
```

AST · строки 104–111

```
106 Если (Params.DeltaTime != 0.f)
108   Вызывает OnRun(Params, OutResult)
110 Возвращает CurrentValue
```

<a id="sym-107390"></a>

## UE::Cameras::TCameraValueInterpolator::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 114 · function

```
void UE::Cameras::TCameraValueInterpolator::Serialize(const FCameraValueInterpolatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 114–121

```
116 Операция — Ar << CurrentValue
117 Операция — Ar << TargetValue
118 Операция — Ar << bIsFinished
120 Вызывает OnSerialize(Params, Ar)
```

<a id="sym-107391"></a>

## UE::Cameras::TCameraValueInterpolator::OnReset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 126 · function

```
void UE::Cameras::TCameraValueInterpolator::OnReset(ValueTypeParam OldCurrentValue,ValueTypeParam OldTargetValue)
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-107392"></a>

## UE::Cameras::TCameraValueInterpolator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 128 · function

```
void UE::Cameras::TCameraValueInterpolator::OnRun(const FCameraValueInterpolationParams & Params,FCameraValueInterpolationResult & OutResult)
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-107393"></a>

## UE::Cameras::TCameraValueInterpolator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 130 · function

```
void UE::Cameras::TCameraValueInterpolator::OnSerialize(const FCameraValueInterpolatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-107394"></a>

## UE::Cameras::TCameraValueInterpolationTraits::Distance

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 151 · function

```
double UE::Cameras::TCameraValueInterpolationTraits::Distance(double A,double B)
```

Возвращает результат FMath::Abs с аргументами B - A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает FMath::Abs(B - A)
```

<a id="sym-107395"></a>

## UE::Cameras::TCameraValueInterpolationTraits::Direction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 156 · function

```
double UE::Cameras::TCameraValueInterpolationTraits::Direction(double A,double B)
```

AST · строки 156–159

```
158 Возвращает A < B ? 1 : -1
```

<a id="sym-107396"></a>

## UE::Cameras::TCameraValueInterpolationTraits::Distance

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 165 · function

```
double UE::Cameras::TCameraValueInterpolationTraits::Distance(const FVector2d & A,const FVector2d & B)
```

Возвращает результат FVector2d::Distance с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает FVector2d::Distance(A, B)
```

<a id="sym-107397"></a>

## UE::Cameras::TCameraValueInterpolationTraits::Direction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 170 · function

```
FVector2d UE::Cameras::TCameraValueInterpolationTraits::Direction(const FVector2d & A,const FVector2d & B)
```

AST · строки 170–173

```
172 Возвращает (B - A).GetSafeNormal()
```

<a id="sym-107398"></a>

## UE::Cameras::TCameraValueInterpolationTraits::Distance

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 179 · function

```
double UE::Cameras::TCameraValueInterpolationTraits::Distance(const FVector3d & A,const FVector3d & B)
```

Возвращает результат FVector3d::Distance с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает FVector3d::Distance(A, B)
```

<a id="sym-107399"></a>

## UE::Cameras::TCameraValueInterpolationTraits::Direction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 184 · function

```
FVector3d UE::Cameras::TCameraValueInterpolationTraits::Direction(const FVector3d & A,const FVector3d & B)
```

AST · строки 184–187

```
186 Возвращает (B - A).GetSafeNormal()
```

<a id="sym-107400"></a>

## UE::Cameras::TPopValueInterpolator::TPopValueInterpolator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 200 · function

```
UE::Cameras::TPopValueInterpolator::TPopValueInterpolator()
```

AST · строки 200–202

```
201 Инициализирует — : TCameraValueInterpolator<ValueType>(nullptr)
202 Пустое тело функции.
```

<a id="sym-107401"></a>

## UE::Cameras::TPopValueInterpolator::TPopValueInterpolator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 204 · function

```
UE::Cameras::TPopValueInterpolator::TPopValueInterpolator(const UPopValueInterpolator * InInterpolator)
```

AST · строки 204–206

```
205 Инициализирует — : TCameraValueInterpolator<ValueType>(InInterpolator)
206 Пустое тело функции.
```

<a id="sym-107402"></a>

## UE::Cameras::TPopValueInterpolator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 210 · function

```
void UE::Cameras::TPopValueInterpolator::OnRun(const FCameraValueInterpolationParams & Params,FCameraValueInterpolationResult & OutResult)
```

AST · строки 210–214

```
212 Записывает в this->CurrentValue значение this->TargetValue
213 Записывает в this->bIsFinished значение true
```

<a id="sym-107403"></a>

## UCameraValueInterpolator::BuildDoubleInterpolator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 233 · prototype

```
TUniquePtr<TCameraValueInterpolator<double>> UCameraValueInterpolator::BuildDoubleInterpolator() const
```

Комментарий исходника

```
Creates a value interpolator for double precision floating point numbers.
```

<a id="sym-107404"></a>

## UCameraValueInterpolator::BuildVector2dInterpolator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 235 · prototype

```
TUniquePtr<TCameraValueInterpolator<FVector2d>> UCameraValueInterpolator::BuildVector2dInterpolator() const
```

Комментарий исходника

```
Creates a value interpolator for 2D vectors.
```

<a id="sym-107405"></a>

## UCameraValueInterpolator::BuildVector3dInterpolator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 237 · prototype

```
TUniquePtr<TCameraValueInterpolator<FVector3d>> UCameraValueInterpolator::BuildVector3dInterpolator() const
```

Комментарий исходника

```
Creates a value interpolator for 3D vectors.
```

<a id="sym-107406"></a>

## UCameraValueInterpolator::OnBuildDoubleInterpolator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 242 · function

```
TUniquePtr<TCameraValueInterpolator<double>> UCameraValueInterpolator::OnBuildDoubleInterpolator() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 242–242

```
242 Возвращает nullptr
```

<a id="sym-107407"></a>

## UCameraValueInterpolator::OnBuildVector2dInterpolator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 244 · function

```
TUniquePtr<TCameraValueInterpolator<FVector2d>> UCameraValueInterpolator::OnBuildVector2dInterpolator() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 244–244

```
244 Возвращает nullptr
```

<a id="sym-107408"></a>

## UCameraValueInterpolator::OnBuildVector3dInterpolator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraValueInterpolator.h, строка 246 · function

```
TUniquePtr<TCameraValueInterpolator<FVector3d>> UCameraValueInterpolator::OnBuildVector3dInterpolator() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 246–246

```
246 Возвращает nullptr
```

<a id="sym-107409"></a>

## UCameraVariableAsset::UCameraVariableAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 24 · prototype

```
UE_API UCameraVariableAsset::UCameraVariableAsset(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0105.md#sym-104597)

<a id="sym-107410"></a>

## UCameraVariableAsset::GetVariableID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 26 · prototype

```
UE_API FCameraVariableID UCameraVariableAsset::GetVariableID() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104598)

<a id="sym-107411"></a>

## UCameraVariableAsset::GetVariableDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 28 · prototype

```
UE_API FCameraVariableDefinition UCameraVariableAsset::GetVariableDefinition() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104599)

<a id="sym-107412"></a>

## UCameraVariableAsset::GetGuid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 30 · function

```
const FGuid & UCameraVariableAsset::GetGuid() const
```

Границы Ctags · строки 30–30

```
30 Возвращает Guid
```

<a id="sym-107413"></a>

## UCameraVariableAsset::GetVariableType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 32 · prototype

```
ECameraVariableType UCameraVariableAsset::GetVariableType() const
```

Явное объявление · строки 32–32

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-107414"></a>

## UCameraVariableAsset::GetDefaultValuePtr

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 33 · prototype

```
const uint8 * UCameraVariableAsset::GetDefaultValuePtr() const
```

Явное объявление · строки 33–33

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-107415"></a>

## UCameraVariableAsset::GetDisplayName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 36 · prototype

```
UE_API FString UCameraVariableAsset::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104603)

<a id="sym-107416"></a>

## UCameraVariableAsset::GetDisplayText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 40 · prototype

```
UE_API FText UCameraVariableAsset::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104604)

<a id="sym-107417"></a>

## UCameraVariableAsset::FormatDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 42 · prototype

```
FString UCameraVariableAsset::FormatDefaultValue() const
```

Явное объявление · строки 42–42

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-107418"></a>

## UCameraVariableAsset::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 48 · prototype

```
UE_API void UCameraVariableAsset::PostLoad()
```

[Разбор связанной реализации](symbols-0105.md#sym-104600)

Комментарий исходника

```
UObject interface
```

<a id="sym-107419"></a>

## UCameraVariableAsset::PostInitProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 49 · prototype

```
UE_API void UCameraVariableAsset::PostInitProperties()
```

[Разбор связанной реализации](symbols-0105.md#sym-104601)

<a id="sym-107420"></a>

## UCameraVariableAsset::PostDuplicate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 50 · prototype

```
UE_API void UCameraVariableAsset::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0105.md#sym-104602)

<a id="sym-107421"></a>

## UBooleanCameraVariable::GetDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 94 · function

```
bool UBooleanCameraVariable::GetDefaultValue() const
```

AST · строки 94–94

```
94 Возвращает bDefaultValue
```

<a id="sym-107422"></a>

## UBooleanCameraVariable::GetVariableType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 96 · function

```
ECameraVariableType UBooleanCameraVariable::GetVariableType() const
```

AST · строки 96–96

```
96 Возвращает ECameraVariableType::Boolean
```

<a id="sym-107423"></a>

## UBooleanCameraVariable::GetDefaultValuePtr

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 97 · function

```
const uint8 * UBooleanCameraVariable::GetDefaultValuePtr() const
```

AST · строки 97–97

```
97 Возвращает reinterpret_cast<const uint8*>(&bDefaultValue)
```

<a id="sym-107424"></a>

## UBooleanCameraVariable::FormatDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 100 · function

```
FString UBooleanCameraVariable::FormatDefaultValue() const
```

Возвращает результат LexToString с аргументами bDefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает LexToString(bDefaultValue)
```

<a id="sym-107425"></a>

## UInteger32CameraVariable::GetDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 120 · function

```
int32 UInteger32CameraVariable::GetDefaultValue() const
```

AST · строки 120–120

```
120 Возвращает DefaultValue
```

<a id="sym-107426"></a>

## UInteger32CameraVariable::GetVariableType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 122 · function

```
ECameraVariableType UInteger32CameraVariable::GetVariableType() const
```

AST · строки 122–122

```
122 Возвращает ECameraVariableType::Integer32
```

<a id="sym-107427"></a>

## UInteger32CameraVariable::GetDefaultValuePtr

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 123 · function

```
const uint8 * UInteger32CameraVariable::GetDefaultValuePtr() const
```

AST · строки 123–123

```
123 Возвращает reinterpret_cast<const uint8*>(&DefaultValue)
```

<a id="sym-107428"></a>

## UInteger32CameraVariable::FormatDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 126 · function

```
FString UInteger32CameraVariable::FormatDefaultValue() const
```

Возвращает результат LexToString с аргументами DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает LexToString(DefaultValue)
```

<a id="sym-107429"></a>

## UFloatCameraVariable::GetDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 146 · function

```
float UFloatCameraVariable::GetDefaultValue() const
```

AST · строки 146–146

```
146 Возвращает DefaultValue
```

<a id="sym-107430"></a>

## UFloatCameraVariable::GetVariableType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 148 · function

```
ECameraVariableType UFloatCameraVariable::GetVariableType() const
```

AST · строки 148–148

```
148 Возвращает ECameraVariableType::Float
```

<a id="sym-107431"></a>

## UFloatCameraVariable::GetDefaultValuePtr

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 149 · function

```
const uint8 * UFloatCameraVariable::GetDefaultValuePtr() const
```

AST · строки 149–149

```
149 Возвращает reinterpret_cast<const uint8*>(&DefaultValue)
```

<a id="sym-107432"></a>

## UFloatCameraVariable::FormatDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 152 · function

```
FString UFloatCameraVariable::FormatDefaultValue() const
```

Возвращает результат LexToString с аргументами DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает LexToString(DefaultValue)
```

<a id="sym-107433"></a>

## UDoubleCameraVariable::GetDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 172 · function

```
double UDoubleCameraVariable::GetDefaultValue() const
```

AST · строки 172–172

```
172 Возвращает DefaultValue
```

<a id="sym-107434"></a>

## UDoubleCameraVariable::GetVariableType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 174 · function

```
ECameraVariableType UDoubleCameraVariable::GetVariableType() const
```

AST · строки 174–174

```
174 Возвращает ECameraVariableType::Double
```

<a id="sym-107435"></a>

## UDoubleCameraVariable::GetDefaultValuePtr

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 175 · function

```
const uint8 * UDoubleCameraVariable::GetDefaultValuePtr() const
```

AST · строки 175–175

```
175 Возвращает reinterpret_cast<const uint8*>(&DefaultValue)
```

<a id="sym-107436"></a>

## UDoubleCameraVariable::FormatDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 178 · function

```
FString UDoubleCameraVariable::FormatDefaultValue() const
```

Возвращает результат LexToString с аргументами DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает LexToString(DefaultValue)
```

<a id="sym-107437"></a>

## UVector2fCameraVariable::GetDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 198 · function

```
const ValueType & UVector2fCameraVariable::GetDefaultValue() const
```

Границы Ctags · строки 198–198

```
198 Возвращает DefaultValue
```

<a id="sym-107438"></a>

## UVector2fCameraVariable::GetVariableType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 200 · function

```
ECameraVariableType UVector2fCameraVariable::GetVariableType() const
```

AST · строки 200–200

```
200 Возвращает ECameraVariableType::Vector2f
```

<a id="sym-107439"></a>

## UVector2fCameraVariable::GetDefaultValuePtr

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 201 · function

```
const uint8 * UVector2fCameraVariable::GetDefaultValuePtr() const
```

AST · строки 201–201

```
201 Возвращает reinterpret_cast<const uint8*>(&DefaultValue)
```

<a id="sym-107440"></a>

## UVector2fCameraVariable::FormatDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 204 · function

```
FString UVector2fCameraVariable::FormatDefaultValue() const
```

Возвращает результат DefaultValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает DefaultValue.ToString()
```

<a id="sym-107441"></a>

## UVector2dCameraVariable::GetDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 224 · function

```
const ValueType & UVector2dCameraVariable::GetDefaultValue() const
```

Границы Ctags · строки 224–224

```
224 Возвращает DefaultValue
```

<a id="sym-107442"></a>

## UVector2dCameraVariable::GetVariableType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 226 · function

```
ECameraVariableType UVector2dCameraVariable::GetVariableType() const
```

AST · строки 226–226

```
226 Возвращает ECameraVariableType::Vector2d
```

<a id="sym-107443"></a>

## UVector2dCameraVariable::GetDefaultValuePtr

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 227 · function

```
const uint8 * UVector2dCameraVariable::GetDefaultValuePtr() const
```

AST · строки 227–227

```
227 Возвращает reinterpret_cast<const uint8*>(&DefaultValue)
```

<a id="sym-107444"></a>

## UVector2dCameraVariable::FormatDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 230 · function

```
FString UVector2dCameraVariable::FormatDefaultValue() const
```

Возвращает результат DefaultValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает DefaultValue.ToString()
```

<a id="sym-107445"></a>

## UVector3fCameraVariable::GetDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 250 · function

```
const ValueType & UVector3fCameraVariable::GetDefaultValue() const
```

Границы Ctags · строки 250–250

```
250 Возвращает DefaultValue
```

<a id="sym-107446"></a>

## UVector3fCameraVariable::GetVariableType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 252 · function

```
ECameraVariableType UVector3fCameraVariable::GetVariableType() const
```

AST · строки 252–252

```
252 Возвращает ECameraVariableType::Vector3f
```

<a id="sym-107447"></a>

## UVector3fCameraVariable::GetDefaultValuePtr

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 253 · function

```
const uint8 * UVector3fCameraVariable::GetDefaultValuePtr() const
```

AST · строки 253–253

```
253 Возвращает reinterpret_cast<const uint8*>(&DefaultValue)
```

<a id="sym-107448"></a>

## UVector3fCameraVariable::FormatDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 256 · function

```
FString UVector3fCameraVariable::FormatDefaultValue() const
```

Возвращает результат DefaultValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–256

```
256 Возвращает DefaultValue.ToString()
```

<a id="sym-107449"></a>

## UVector3dCameraVariable::GetDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 276 · function

```
const ValueType & UVector3dCameraVariable::GetDefaultValue() const
```

Границы Ctags · строки 276–276

```
276 Возвращает DefaultValue
```

<a id="sym-107450"></a>

## UVector3dCameraVariable::GetVariableType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 278 · function

```
ECameraVariableType UVector3dCameraVariable::GetVariableType() const
```

AST · строки 278–278

```
278 Возвращает ECameraVariableType::Vector3d
```

<a id="sym-107451"></a>

## UVector3dCameraVariable::GetDefaultValuePtr

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 279 · function

```
const uint8 * UVector3dCameraVariable::GetDefaultValuePtr() const
```

AST · строки 279–279

```
279 Возвращает reinterpret_cast<const uint8*>(&DefaultValue)
```

<a id="sym-107452"></a>

## UVector3dCameraVariable::FormatDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 282 · function

```
FString UVector3dCameraVariable::FormatDefaultValue() const
```

Возвращает результат DefaultValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–282

```
282 Возвращает DefaultValue.ToString()
```

<a id="sym-107453"></a>

## UVector4fCameraVariable::GetDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 302 · function

```
const ValueType & UVector4fCameraVariable::GetDefaultValue() const
```

Границы Ctags · строки 302–302

```
302 Возвращает DefaultValue
```

<a id="sym-107454"></a>

## UVector4fCameraVariable::GetVariableType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 304 · function

```
ECameraVariableType UVector4fCameraVariable::GetVariableType() const
```

AST · строки 304–304

```
304 Возвращает ECameraVariableType::Vector4f
```

<a id="sym-107455"></a>

## UVector4fCameraVariable::GetDefaultValuePtr

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 305 · function

```
const uint8 * UVector4fCameraVariable::GetDefaultValuePtr() const
```

AST · строки 305–305

```
305 Возвращает reinterpret_cast<const uint8*>(&DefaultValue)
```

<a id="sym-107456"></a>

## UVector4fCameraVariable::FormatDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 308 · function

```
FString UVector4fCameraVariable::FormatDefaultValue() const
```

Возвращает результат DefaultValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–308

```
308 Возвращает DefaultValue.ToString()
```

<a id="sym-107457"></a>

## UVector4dCameraVariable::GetDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 328 · function

```
const ValueType & UVector4dCameraVariable::GetDefaultValue() const
```

Границы Ctags · строки 328–328

```
328 Возвращает DefaultValue
```

<a id="sym-107458"></a>

## UVector4dCameraVariable::GetVariableType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 330 · function

```
ECameraVariableType UVector4dCameraVariable::GetVariableType() const
```

AST · строки 330–330

```
330 Возвращает ECameraVariableType::Vector4d
```

<a id="sym-107459"></a>

## UVector4dCameraVariable::GetDefaultValuePtr

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 331 · function

```
const uint8 * UVector4dCameraVariable::GetDefaultValuePtr() const
```

AST · строки 331–331

```
331 Возвращает reinterpret_cast<const uint8*>(&DefaultValue)
```

<a id="sym-107460"></a>

## UVector4dCameraVariable::FormatDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 334 · function

```
FString UVector4dCameraVariable::FormatDefaultValue() const
```

Возвращает результат DefaultValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–334

```
334 Возвращает DefaultValue.ToString()
```

<a id="sym-107461"></a>

## URotator3fCameraVariable::GetDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 354 · function

```
const ValueType & URotator3fCameraVariable::GetDefaultValue() const
```

Границы Ctags · строки 354–354

```
354 Возвращает DefaultValue
```

<a id="sym-107462"></a>

## URotator3fCameraVariable::GetVariableType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 356 · function

```
ECameraVariableType URotator3fCameraVariable::GetVariableType() const
```

AST · строки 356–356

```
356 Возвращает ECameraVariableType::Rotator3f
```

<a id="sym-107463"></a>

## URotator3fCameraVariable::GetDefaultValuePtr

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 357 · function

```
const uint8 * URotator3fCameraVariable::GetDefaultValuePtr() const
```

AST · строки 357–357

```
357 Возвращает reinterpret_cast<const uint8*>(&DefaultValue)
```

<a id="sym-107464"></a>

## URotator3fCameraVariable::FormatDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 360 · function

```
FString URotator3fCameraVariable::FormatDefaultValue() const
```

Возвращает результат DefaultValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–360

```
360 Возвращает DefaultValue.ToString()
```

<a id="sym-107465"></a>

## URotator3dCameraVariable::GetDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 380 · function

```
const ValueType & URotator3dCameraVariable::GetDefaultValue() const
```

Границы Ctags · строки 380–380

```
380 Возвращает DefaultValue
```

<a id="sym-107466"></a>

## URotator3dCameraVariable::GetVariableType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 382 · function

```
ECameraVariableType URotator3dCameraVariable::GetVariableType() const
```

AST · строки 382–382

```
382 Возвращает ECameraVariableType::Rotator3d
```

<a id="sym-107467"></a>

## URotator3dCameraVariable::GetDefaultValuePtr

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 383 · function

```
const uint8 * URotator3dCameraVariable::GetDefaultValuePtr() const
```

AST · строки 383–383

```
383 Возвращает reinterpret_cast<const uint8*>(&DefaultValue)
```

<a id="sym-107468"></a>

## URotator3dCameraVariable::FormatDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 386 · function

```
FString URotator3dCameraVariable::FormatDefaultValue() const
```

Возвращает результат DefaultValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–386

```
386 Возвращает DefaultValue.ToString()
```

<a id="sym-107469"></a>

## UTransform3fCameraVariable::GetDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 406 · function

```
const ValueType & UTransform3fCameraVariable::GetDefaultValue() const
```

Границы Ctags · строки 406–406

```
406 Возвращает DefaultValue
```

<a id="sym-107470"></a>

## UTransform3fCameraVariable::GetVariableType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 408 · function

```
ECameraVariableType UTransform3fCameraVariable::GetVariableType() const
```

AST · строки 408–408

```
408 Возвращает ECameraVariableType::Transform3f
```

<a id="sym-107471"></a>

## UTransform3fCameraVariable::GetDefaultValuePtr

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 409 · function

```
const uint8 * UTransform3fCameraVariable::GetDefaultValuePtr() const
```

AST · строки 409–409

```
409 Возвращает reinterpret_cast<const uint8*>(&DefaultValue)
```

<a id="sym-107472"></a>

## UTransform3fCameraVariable::FormatDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 412 · function

```
FString UTransform3fCameraVariable::FormatDefaultValue() const
```

Возвращает результат DefaultValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–412

```
412 Возвращает DefaultValue.ToString()
```

<a id="sym-107473"></a>

## UTransform3dCameraVariable::GetDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 432 · function

```
const ValueType & UTransform3dCameraVariable::GetDefaultValue() const
```

Границы Ctags · строки 432–432

```
432 Возвращает DefaultValue
```

<a id="sym-107474"></a>

## UTransform3dCameraVariable::GetVariableType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 434 · function

```
ECameraVariableType UTransform3dCameraVariable::GetVariableType() const
```

AST · строки 434–434

```
434 Возвращает ECameraVariableType::Transform3d
```

<a id="sym-107475"></a>

## UTransform3dCameraVariable::GetDefaultValuePtr

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 435 · function

```
const uint8 * UTransform3dCameraVariable::GetDefaultValuePtr() const
```

AST · строки 435–435

```
435 Возвращает reinterpret_cast<const uint8*>(&DefaultValue)
```

<a id="sym-107476"></a>

## UTransform3dCameraVariable::FormatDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableAssets.h, строка 438 · function

```
FString UTransform3dCameraVariable::FormatDefaultValue() const
```

Возвращает результат DefaultValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–438

```
438 Возвращает DefaultValue.ToString()
```

<a id="sym-107477"></a>

## UCameraVariableCollection::UCameraVariableCollection

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableCollection.h, строка 21 · prototype

```
UCameraVariableCollection::UCameraVariableCollection(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0105.md#sym-104605)

<a id="sym-107478"></a>

## UCameraVariableCollection::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableCollection.h, строка 26 · prototype

```
void UCameraVariableCollection::PostLoad()
```

[Разбор связанной реализации](symbols-0105.md#sym-104606)

Комментарий исходника

```
UObject interface
```

<a id="sym-107479"></a>

## UCameraVariableCollection::CleanUpStrayObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableCollection.h, строка 31 · prototype

```
void UCameraVariableCollection::CleanUpStrayObjects()
```

[Разбор связанной реализации](symbols-0105.md#sym-104607)

<a id="sym-107480"></a>

## UE::Cameras::TCameraVariableReferenceReader::TCameraVariableReferenceReader

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableReferenceReader.h, строка 20 · function

```
UE::Cameras::TCameraVariableReferenceReader::TCameraVariableReferenceReader()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-107481"></a>

## UE::Cameras::TCameraVariableReferenceReader::TCameraVariableReferenceReader

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableReferenceReader.h, строка 23 · function

```
UE::Cameras::TCameraVariableReferenceReader::TCameraVariableReferenceReader(const VariableReferenceType & Reference)
```

Передаёт управление Initialize с аргументами Reference. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Initialize(Reference)
```

<a id="sym-107482"></a>

## UE::Cameras::TCameraVariableReferenceReader::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableReferenceReader.h, строка 32 · function

```
void UE::Cameras::TCameraVariableReferenceReader::Initialize(const VariableReferenceType & Reference)
```

AST · строки 32–35

```
34 Вызывает Initialize(Reference, ValueType())
```

<a id="sym-107483"></a>

## UE::Cameras::TCameraVariableReferenceReader::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableReferenceReader.h, строка 41 · function

```
void UE::Cameras::TCameraVariableReferenceReader::Initialize(const VariableReferenceType & Reference,typename TCallTraits<ValueType>::ParamType DefaultValueIfNoReference)
```

AST · строки 41–57

```
43 Операция — static_assert( std::is_same<ValueType, typename VariableReferenceType::VariableAssetType::ValueType>(), "The given variable reference is of the wrong type for this reader! Value types must be the same.");
47 Если (Reference.Variable)
49   Записывает в DefaultValue значение Reference.Variable->GetDefaultValue()
50   Записывает в VariableID значение Reference.Variable->GetVariableID()
52 Иначе
54   Записывает в DefaultValue значение DefaultValueIfNoReference
55   Записывает в VariableID значение Reference.VariableID
```

<a id="sym-107484"></a>

## UE::Cameras::TCameraVariableReferenceReader::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableReferenceReader.h, строка 62 · function

```
const ValueType & UE::Cameras::TCameraVariableReferenceReader::Get(const FCameraVariableTable & VariableTable) const
```

Границы Ctags · строки 62–76

```
64 Если (!VariableID.IsValid())
66   Возвращает DefaultValue
68 Иначе
70   Если (const ValueType* ActualValue = VariableTable.FindValue<ValueType>(VariableID))
72     Возвращает *ActualValue
74   Возвращает DefaultValue
```

<a id="sym-107485"></a>

## UE::Cameras::TCameraVariableReferenceReader::TryGet

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableReferenceReader.h, строка 82 · function

```
bool UE::Cameras::TCameraVariableReferenceReader::TryGet(const FCameraVariableTable & VariableTable,ValueType & OutValue) const
```

AST · строки 82–89

```
84 Если (VariableID.IsValid())
86   Возвращает VariableTable.TryGetValue(VariableID, OutValue)
88 Возвращает false
```

<a id="sym-107486"></a>

## UE::Cameras::TCameraVariableReferenceReader::IsDriven

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableReferenceReader.h, строка 94 · function

```
bool UE::Cameras::TCameraVariableReferenceReader::IsDriven() const
```

Возвращает результат VariableID.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает VariableID.IsValid()
```

<a id="sym-107487"></a>

## FCameraVariableSetterHandle::FCameraVariableSetterHandle

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 39 · function

```
FCameraVariableSetterHandle::FCameraVariableSetterHandle()
```

AST · строки 39–39

```
39 Инициализирует — : Value(INVALID), SerialNumber(0)
39 Пустое тело функции.
```

<a id="sym-107488"></a>

## FCameraVariableSetterHandle::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 41 · function

```
bool FCameraVariableSetterHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда INVALID.

AST · строки 41–41

```
41 Возвращает Value != INVALID
```

<a id="sym-107489"></a>

## FCameraVariableSetterHandle::operator bool

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 43 · function

```
FCameraVariableSetterHandle::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 43–43

```
43 Возвращает IsValid()
```

<a id="sym-107490"></a>

## operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 47 · function

```
bool operator ==(FCameraVariableSetterHandle A,FCameraVariableSetterHandle B)
```

AST · строки 47–50

```
49 Возвращает A.Value == B.Value && A.SerialNumber == B.SerialNumber
```

<a id="sym-107491"></a>

## operator !=

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 52 · function

```
bool operator !=(FCameraVariableSetterHandle A,FCameraVariableSetterHandle B)
```

AST · строки 52–55

```
54 Возвращает !(A == B)
```

<a id="sym-107492"></a>

## GetTypeHash

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 57 · function

```
uint32 GetTypeHash(FCameraVariableSetterHandle In)
```

Возвращает результат HashCombineFast с аргументами In.Value, In.SerialNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает HashCombineFast(In.Value, In.SerialNumber)
```

<a id="sym-107493"></a>

## operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 62 · function

```
FArchive & operator <<(FArchive & Ar,FCameraVariableSetterHandle & In)
```

Границы Ctags · строки 62–67

```
64 Операция — Ar << In.Value
65 Операция — Ar << In.SerialNumber
66 Возвращает Ar
```

<a id="sym-107494"></a>

## FCameraVariableSetterHandle::FCameraVariableSetterHandle

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 71 · function

```
FCameraVariableSetterHandle::FCameraVariableSetterHandle(uint32 InValue,uint32 InSerialNumber)
```

AST · строки 71–74

```
72 Инициализирует — : Value(InValue) , SerialNumber(InSerialNumber)
74 Пустое тело функции.
```

<a id="sym-107495"></a>

## UE::Cameras::FCameraVariableSetter::~FCameraVariableSetter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 102 · prototype

```
UE::Cameras::FCameraVariableSetter::~FCameraVariableSetter()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-107496"></a>

## UE::Cameras::FCameraVariableSetter::Apply

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 104 · function

```
void UE::Cameras::FCameraVariableSetter::Apply(FCameraVariableTable & VariableTable)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-107497"></a>

## UE::Cameras::FCameraVariableSetter::Update

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 106 · prototype

```
void UE::Cameras::FCameraVariableSetter::Update(float DeltaTime)
```

[Разбор связанной реализации](symbols-0105.md#sym-104608)

<a id="sym-107498"></a>

## UE::Cameras::FCameraVariableSetter::Stop

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 107 · prototype

```
void UE::Cameras::FCameraVariableSetter::Stop(bool bImmediately)
```

[Разбор связанной реализации](symbols-0105.md#sym-104609)

<a id="sym-107499"></a>

## UE::Cameras::FCameraVariableSetter::IsActive

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 108 · function

```
bool UE::Cameras::FCameraVariableSetter::IsActive() const
```

Результат определяет оператор != для левого операнда State и правого операнда EState::Inactive.

AST · строки 108–108

```
108 Возвращает State != EState::Inactive
```

<a id="sym-107500"></a>

## UE::Cameras::FCameraVariableSetter::FCameraVariableSetter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 112 · function

```
UE::Cameras::FCameraVariableSetter::FCameraVariableSetter()
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-107501"></a>

## UE::Cameras::FCameraVariableSetter::FCameraVariableSetter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 113 · function

```
UE::Cameras::FCameraVariableSetter::FCameraVariableSetter(FCameraVariableID InVariableID)
```

AST · строки 113–113

```
113 Инициализирует — : VariableID(InVariableID)
113 Пустое тело функции.
```

<a id="sym-107502"></a>

## UE::Cameras::FCameraVariableSetter::UpdateState

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 115 · prototype

```
void UE::Cameras::FCameraVariableSetter::UpdateState(float DeltaTime)
```

[Разбор связанной реализации](symbols-0105.md#sym-104610)

<a id="sym-107503"></a>

## UE::Cameras::FCameraVariableSetter::GetBlendFactor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 116 · prototype

```
float UE::Cameras::FCameraVariableSetter::GetBlendFactor()
```

[Разбор связанной реализации](symbols-0105.md#sym-104611)

<a id="sym-107504"></a>

## UE::Cameras::Internal::TVariableSetterValueInterpolator::Lerp

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 135 · function

```
ValueType UE::Cameras::Internal::TVariableSetterValueInterpolator::Lerp(typename TCallTraits<ValueType>::ParamType FromValue,typename TCallTraits<ValueType>::ParamType ToValue,float BlendFactor)
```

Возвращает результат FMath::Lerp с аргументами FromValue, ToValue, BlendFactor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает FMath::Lerp(FromValue, ToValue, BlendFactor)
```

<a id="sym-107505"></a>

## UE::Cameras::Internal::TVariableSetterValueInterpolator::Lerp

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 144 · function

```
bool UE::Cameras::Internal::TVariableSetterValueInterpolator::Lerp(bool FromValue,bool ToValue,float BlendFactor)
```

AST · строки 144–147

```
146 Возвращает (BlendFactor >= 0.5f) ? ToValue : FromValue
```

<a id="sym-107506"></a>

## UE::Cameras::Internal::TVariableSetterValueInterpolator::Lerp

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 153 · function

```
UE::Math::TTransform<T> UE::Cameras::Internal::TVariableSetterValueInterpolator::Lerp(const UE::Math::TTransform<T> & FromValue,const UE::Math::TTransform<T> & ToValue,float BlendFactor)
```

AST · строки 153–158

```
155 Объявляет — UE::Math::TTransform<T> CurrentValue(FromValue);
156 Вызывает CurrentValue.BlendWith(ToValue, BlendFactor)
157 Возвращает CurrentValue
```

<a id="sym-107507"></a>

## UE::Cameras::TCameraVariableSetter::TCameraVariableSetter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 171 · prototype

```
UE::Cameras::TCameraVariableSetter::TCameraVariableSetter()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-107508"></a>

## UE::Cameras::TCameraVariableSetter::TCameraVariableSetter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 172 · function

```
UE::Cameras::TCameraVariableSetter::TCameraVariableSetter(FCameraVariableID InVariableID,typename TCallTraits<ValueType>::ParamType InToValue)
```

AST · строки 172–175

```
173 Инициализирует — : FCameraVariableSetter(InVariableID) , ToValue(InToValue)
175 Пустое тело функции.
```

<a id="sym-107509"></a>

## UE::Cameras::TCameraVariableSetter::Apply

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableSetter.h, строка 177 · function

```
void UE::Cameras::TCameraVariableSetter::Apply(FCameraVariableTable & VariableTable)
```

AST · строки 177–187

```
179 Объявляет — ValueType FromValue;
180 Объявляет — const bool bIsValid = VariableTable.TryGetValue<ValueType>(VariableID, FromValue);
181 Если (bIsValid)
183   Объявляет — const float Factor = GetBlendFactor();
184   Объявляет — const ValueType CurrentValue = Internal::TVariableSetterValueInterpolator<ValueType>::Lerp(FromValue, ToValue, Factor);
185   Вызывает VariableTable.SetValue<ValueType>(VariableID, CurrentValue)
```

<a id="sym-107510"></a>

## UE::Cameras::FCameraVariableTable::FCameraVariableTable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 75 · prototype

```
UE_API UE::Cameras::FCameraVariableTable::FCameraVariableTable()
```

[Разбор связанной реализации](symbols-0105.md#sym-104614)

<a id="sym-107511"></a>

## UE::Cameras::FCameraVariableTable::FCameraVariableTable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 76 · prototype

```
UE_API UE::Cameras::FCameraVariableTable::FCameraVariableTable(FCameraVariableTable && Other)
```

[Разбор связанной реализации](symbols-0105.md#sym-104615)

<a id="sym-107512"></a>

## UE::Cameras::FCameraVariableTable::operator =

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 77 · prototype

```
UE_API FCameraVariableTable & UE::Cameras::FCameraVariableTable::operator =(FCameraVariableTable && Other)
```

[Разбор связанной реализации](symbols-0105.md#sym-104616)

<a id="sym-107513"></a>

## UE::Cameras::FCameraVariableTable::~FCameraVariableTable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 78 · prototype

```
UE_API UE::Cameras::FCameraVariableTable::~FCameraVariableTable()
```

[Разбор связанной реализации](symbols-0105.md#sym-104617)

<a id="sym-107514"></a>

## UE::Cameras::FCameraVariableTable::FCameraVariableTable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 80 · prototype

```
UE::Cameras::FCameraVariableTable::FCameraVariableTable(const FCameraVariableTable &)
```

Явное объявление · строки 80–80

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-107515"></a>

## UE::Cameras::FCameraVariableTable::operator =

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 81 · prototype

```
FCameraVariableTable & UE::Cameras::FCameraVariableTable::operator =(const FCameraVariableTable &)
```

Явное объявление · строки 81–81

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-107516"></a>

## UE::Cameras::FCameraVariableTable::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 84 · prototype

```
UE_API void UE::Cameras::FCameraVariableTable::Initialize(const FCameraVariableTableAllocationInfo & AllocationInfo)
```

[Разбор связанной реализации](symbols-0105.md#sym-104618)

Комментарий исходника

```
Initializes the variable table so that it fits the provided allocation info.
```

<a id="sym-107517"></a>

## UE::Cameras::FCameraVariableTable::EnsureVariables

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 90 · prototype

```
UE_API bool UE::Cameras::FCameraVariableTable::EnsureVariables(const FCameraVariableTableAllocationInfo & AllocationInfo)
```

[Разбор связанной реализации](symbols-0105.md#sym-104621)

Комментарий исходника

```
Ensure that all the variables referenced in the given allocation info exist in the table.
Returns false if some variables had to be added.
```

<a id="sym-107518"></a>

## UE::Cameras::FCameraVariableTable::AddVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 97 · prototype

```
UE_API void UE::Cameras::FCameraVariableTable::AddVariable(const FCameraVariableDefinition & VariableDefinition)
```

[Разбор связанной реализации](symbols-0105.md#sym-104624)

Комментарий исходника

```
Adds a variable to the table.

This may re-allocate the internal memory buffer. It's recommended to pre-compute
the allocation information needed for a table, and initialize it once.
```

<a id="sym-107519"></a>

## UE::Cameras::FCameraVariableTable::FindValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 104 · prototype

```
const ValueType * UE::Cameras::FCameraVariableTable::FindValue(FCameraVariableID VariableID) const
```

Реализация для этой записи пока не установлена.

<a id="sym-107520"></a>

## UE::Cameras::FCameraVariableTable::GetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 107 · prototype

```
const ValueType & UE::Cameras::FCameraVariableTable::GetValue(FCameraVariableID VariableID) const
```

[Разбор связанной реализации](symbols-0108.md#sym-107561)

<a id="sym-107521"></a>

## UE::Cameras::FCameraVariableTable::GetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 110 · prototype

```
ValueType UE::Cameras::FCameraVariableTable::GetValue(FCameraVariableID VariableID,typename TCallTraits<ValueType>::ParamType DefaultValue) const
```

[Разбор связанной реализации](symbols-0108.md#sym-107562)

<a id="sym-107522"></a>

## UE::Cameras::FCameraVariableTable::GetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 113 · prototype

```
VariableAssetType::ValueType UE::Cameras::FCameraVariableTable::GetValue(const VariableAssetType * VariableAsset) const
```

[Разбор связанной реализации](symbols-0108.md#sym-107563)

<a id="sym-107523"></a>

## UE::Cameras::FCameraVariableTable::TryGetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 116 · prototype

```
bool UE::Cameras::FCameraVariableTable::TryGetValue(FCameraVariableID VariableID,ValueType & OutValue) const
```

[Разбор связанной реализации](symbols-0108.md#sym-107564)

<a id="sym-107524"></a>

## UE::Cameras::FCameraVariableTable::TryGetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 119 · prototype

```
bool UE::Cameras::FCameraVariableTable::TryGetValue(const VariableAssetType * VariableAsset,typename VariableAssetType::ValueType & OutValue) const
```

[Разбор связанной реализации](symbols-0108.md#sym-107565)

<a id="sym-107525"></a>

## UE::Cameras::FCameraVariableTable::ContainsValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 121 · prototype

```
UE_API bool UE::Cameras::FCameraVariableTable::ContainsValue(FCameraVariableID VariableID) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104629)

<a id="sym-107526"></a>

## UE::Cameras::FCameraVariableTable::SetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 128 · prototype

```
void UE::Cameras::FCameraVariableTable::SetValue(FCameraVariableID VariableID,typename TCallTraits<ValueType>::ParamType Value)
```

[Разбор связанной реализации](symbols-0108.md#sym-107566)

<a id="sym-107527"></a>

## UE::Cameras::FCameraVariableTable::TrySetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 131 · prototype

```
bool UE::Cameras::FCameraVariableTable::TrySetValue(FCameraVariableID VariableID,typename TCallTraits<ValueType>::ParamType Value)
```

[Разбор связанной реализации](symbols-0108.md#sym-107567)

<a id="sym-107528"></a>

## UE::Cameras::FCameraVariableTable::SetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 134 · prototype

```
void UE::Cameras::FCameraVariableTable::SetValue(const FCameraVariableDefinition & VariableDefinition,typename TCallTraits<ValueType>::ParamType Value,bool bCreateIfMissing=false)
```

[Разбор связанной реализации](symbols-0108.md#sym-107568)

<a id="sym-107529"></a>

## UE::Cameras::FCameraVariableTable::SetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 140 · prototype

```
void UE::Cameras::FCameraVariableTable::SetValue(const VariableAssetType * VariableAsset,typename TCallTraits<typename VariableAssetType::ValueType>::ParamType Value,bool bCreateIfMissing=false)
```

[Разбор связанной реализации](symbols-0108.md#sym-107569)

<a id="sym-107530"></a>

## UE::Cameras::FCameraVariableTable::OverrideAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 149 · prototype

```
UE_API void UE::Cameras::FCameraVariableTable::OverrideAll(const FCameraVariableTable & OtherTable,bool bIncludePrivateValues=false)
```

[Разбор связанной реализации](symbols-0105.md#sym-104643)

<a id="sym-107531"></a>

## UE::Cameras::FCameraVariableTable::Override

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 150 · prototype

```
UE_API void UE::Cameras::FCameraVariableTable::Override(const FCameraVariableTable & OtherTable,ECameraVariableTableFilter Filter)
```

[Разбор связанной реализации](symbols-0105.md#sym-104644)

<a id="sym-107532"></a>

## UE::Cameras::FCameraVariableTable::Override

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 151 · prototype

```
UE_API void UE::Cameras::FCameraVariableTable::Override(const FCameraVariableTable & OtherTable,ECameraVariableTableFilter Filter,const FCameraVariableTableFlags & InMask,bool bInvertMask,FCameraVariableTableFlags & OutMask)
```

[Разбор связанной реализации](symbols-0105.md#sym-104645)

<a id="sym-107533"></a>

## UE::Cameras::FCameraVariableTable::LerpAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 153 · prototype

```
UE_API void UE::Cameras::FCameraVariableTable::LerpAll(const FCameraVariableTable & ToTable,float Factor,bool bIncludePrivateValues=false)
```

[Разбор связанной реализации](symbols-0105.md#sym-104647)

<a id="sym-107534"></a>

## UE::Cameras::FCameraVariableTable::Lerp

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 154 · prototype

```
UE_API void UE::Cameras::FCameraVariableTable::Lerp(const FCameraVariableTable & ToTable,ECameraVariableTableFilter Filter,float Factor)
```

[Разбор связанной реализации](symbols-0105.md#sym-104648)

<a id="sym-107535"></a>

## UE::Cameras::FCameraVariableTable::Lerp

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 155 · prototype

```
UE_API void UE::Cameras::FCameraVariableTable::Lerp(const FCameraVariableTable & ToTable,ECameraVariableTableFilter Filter,float Factor,const FCameraVariableTableFlags & InMask,bool bInvertMask,FCameraVariableTableFlags & OutMask)
```

[Разбор связанной реализации](symbols-0105.md#sym-104649)

<a id="sym-107536"></a>

## UE::Cameras::FCameraVariableTable::GetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 161 · prototype

```
UE_API const uint8 * UE::Cameras::FCameraVariableTable::GetValue(FCameraVariableID VariableID,ECameraVariableType ExpectedVariableType,const UScriptStruct * ExpectedBlendableStructType,bool bOnlyIfWritten=true) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104630)

<a id="sym-107537"></a>

## UE::Cameras::FCameraVariableTable::TryGetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 167 · prototype

```
UE_API const uint8 * UE::Cameras::FCameraVariableTable::TryGetValue(FCameraVariableID VariableID,ECameraVariableType ExpectedVariableType,const UScriptStruct * ExpectedBlendableStructType,bool bOnlyIfWritten=true) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104631)

<a id="sym-107538"></a>

## UE::Cameras::FCameraVariableTable::TryGetMutableValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 173 · prototype

```
UE_API uint8 * UE::Cameras::FCameraVariableTable::TryGetMutableValue(FCameraVariableID VariableID,ECameraVariableType ExpectedVariableType,const UScriptStruct * ExpectedBlendableStructType,bool bOnlyIfWritten=true)
```

[Разбор связанной реализации](symbols-0105.md#sym-104632)

<a id="sym-107539"></a>

## UE::Cameras::FCameraVariableTable::SetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 179 · prototype

```
UE_API void UE::Cameras::FCameraVariableTable::SetValue(FCameraVariableID VariableID,ECameraVariableType ExpectedVariableType,const UScriptStruct * ExpectedBlendableStructType,const uint8 * InRawValuePtr,bool bMarkAsWrittenThisFrame=true)
```

[Разбор связанной реализации](symbols-0105.md#sym-104633)

<a id="sym-107540"></a>

## UE::Cameras::FCameraVariableTable::TrySetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 186 · prototype

```
UE_API bool UE::Cameras::FCameraVariableTable::TrySetValue(FCameraVariableID VariableID,ECameraVariableType ExpectedVariableType,const UScriptStruct * ExpectedBlendableStructType,const uint8 * InRawValuePtr,bool bMarkAsWrittenThisFrame=true)
```

[Разбор связанной реализации](symbols-0105.md#sym-104634)

<a id="sym-107541"></a>

## UE::Cameras::FCameraVariableTable::IsValueWritten

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 193 · prototype

```
UE_API bool UE::Cameras::FCameraVariableTable::IsValueWritten(FCameraVariableID VariableID) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104635)

<a id="sym-107542"></a>

## UE::Cameras::FCameraVariableTable::UnsetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 194 · prototype

```
UE_API void UE::Cameras::FCameraVariableTable::UnsetValue(FCameraVariableID VariableID)
```

[Разбор связанной реализации](symbols-0105.md#sym-104636)

<a id="sym-107543"></a>

## UE::Cameras::FCameraVariableTable::UnsetAllValues

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 195 · prototype

```
UE_API void UE::Cameras::FCameraVariableTable::UnsetAllValues()
```

[Разбор связанной реализации](symbols-0105.md#sym-104637)

<a id="sym-107544"></a>

## UE::Cameras::FCameraVariableTable::IsValueWrittenThisFrame

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 197 · prototype

```
UE_API bool UE::Cameras::FCameraVariableTable::IsValueWrittenThisFrame(FCameraVariableID VariableID) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104638)

<a id="sym-107545"></a>

## UE::Cameras::FCameraVariableTable::ClearAllWrittenThisFrameFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 198 · prototype

```
UE_API void UE::Cameras::FCameraVariableTable::ClearAllWrittenThisFrameFlags()
```

[Разбор связанной реализации](symbols-0105.md#sym-104639)

<a id="sym-107546"></a>

## UE::Cameras::FCameraVariableTable::AutoResetValues

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 200 · prototype

```
UE_API void UE::Cameras::FCameraVariableTable::AutoResetValues()
```

[Разбор связанной реализации](symbols-0105.md#sym-104640)

<a id="sym-107547"></a>

## UE::Cameras::FCameraVariableTable::TryGetVariableDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 202 · prototype

```
UE_API bool UE::Cameras::FCameraVariableTable::TryGetVariableDefinition(FCameraVariableID VariableID,FCameraVariableDefinition & OutVariableDefinition) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104641)

<a id="sym-107548"></a>

## UE::Cameras::FCameraVariableTable::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 204 · prototype

```
UE_API void UE::Cameras::FCameraVariableTable::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104642)

<a id="sym-107549"></a>

## UE::Cameras::FCameraVariableTable::CacheBlendableStructs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 210 · prototype

```
UE_API void UE::Cameras::FCameraVariableTable::CacheBlendableStructs()
```

[Разбор связанной реализации](symbols-0105.md#sym-104622)

<a id="sym-107550"></a>

## UE::Cameras::FCameraVariableTable::GetBlendableStructInterpolator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 211 · prototype

```
UE_API FBlendableStructTypeErasedInterpolator UE::Cameras::FCameraVariableTable::GetBlendableStructInterpolator(const UScriptStruct * StructType)
```

[Разбор связанной реализации](symbols-0105.md#sym-104623)

<a id="sym-107551"></a>

## UE::Cameras::FCameraVariableTable::GetVariableTypeAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 213 · prototype

```
UE_API bool UE::Cameras::FCameraVariableTable::GetVariableTypeAllocationInfo(ECameraVariableType VariableType,const UScriptStruct * StructType,uint32 & OutSizeOf,uint32 & OutAlignOf)
```

[Разбор связанной реализации](symbols-0105.md#sym-104628)

<a id="sym-107552"></a>

## UE::Cameras::FCameraVariableTable::CreateEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 215 · prototype

```
void UE::Cameras::FCameraVariableTable::CreateEntry(const FCameraVariableDefinition & VariableDefinition,FEntry & OutEntry)
```

[Разбор связанной реализации](symbols-0105.md#sym-104619)

<a id="sym-107553"></a>

## UE::Cameras::FCameraVariableTable::CheckVariableType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 218 · function

```
bool UE::Cameras::FCameraVariableTable::CheckVariableType(ECameraVariableType InType)
```

Возвращает результат ensure с аргументами TCameraVariableTraits<ValueType>::Type == InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает ensure(TCameraVariableTraits<ValueType>::Type == InType)
```

<a id="sym-107554"></a>

## UE::Cameras::FCameraVariableTable::ReallocateBuffer

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 223 · prototype

```
UE_API void UE::Cameras::FCameraVariableTable::ReallocateBuffer(uint32 MinRequired=0)
```

[Разбор связанной реализации](symbols-0105.md#sym-104625)

<a id="sym-107555"></a>

## UE::Cameras::FCameraVariableTable::FindEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 225 · prototype

```
UE_API FEntry * UE::Cameras::FCameraVariableTable::FindEntry(FCameraVariableID VariableID)
```

[Разбор связанной реализации](symbols-0105.md#sym-104626)

<a id="sym-107556"></a>

## UE::Cameras::FCameraVariableTable::FindEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 226 · prototype

```
UE_API const FEntry * UE::Cameras::FCameraVariableTable::FindEntry(FCameraVariableID VariableID) const
```

Реализация для этой записи пока не установлена.

<a id="sym-107557"></a>

## UE::Cameras::FCameraVariableTable::InternalOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 228 · prototype

```
UE_API void UE::Cameras::FCameraVariableTable::InternalOverride(const FCameraVariableTable & OtherTable,ECameraVariableTableFilter Filter,const FCameraVariableTableFlags * InMask,bool bInvertMask,FCameraVariableTableFlags * OutMask)
```

[Разбор связанной реализации](symbols-0105.md#sym-104646)

<a id="sym-107558"></a>

## UE::Cameras::FCameraVariableTable::InternalLerp

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 229 · prototype

```
UE_API void UE::Cameras::FCameraVariableTable::InternalLerp(const FCameraVariableTable & ToTable,ECameraVariableTableFilter Filter,float Factor,const FCameraVariableTableFlags * InMask,bool bInvertMask,FCameraVariableTableFlags * OutMask)
```

[Разбор связанной реализации](symbols-0105.md#sym-104650)

<a id="sym-107559"></a>

## UE::Cameras::FCameraVariableTable::InitializeEntries

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 231 · prototype

```
void UE::Cameras::FCameraVariableTable::InitializeEntries(int32 StartIndex=0,int32 EndIndex=-1)
```

[Разбор связанной реализации](symbols-0105.md#sym-104620)

<a id="sym-107560"></a>

## UE::Cameras::ENUM_CLASS_FLAGS

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 280 · function

```
UE::Cameras::ENUM_CLASS_FLAGS(FCameraVariableTable::EEntryFlags) const
```

Границы Ctags · строки 280–294

```
285 Если (const FEntry* Entry = FindEntry(VariableID))
287   Вызывает CheckVariableType<ValueType>(Entry->Type)
288   Если (EnumHasAnyFlags(Entry->Flags, EEntryFlags::Written))
290     Возвращает reinterpret_cast<ValueType*>(Memory + Entry->Offset)
293 Возвращает nullptr
```

<a id="sym-107561"></a>

## UE::Cameras::FCameraVariableTable::GetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 297 · function

```
const ValueType & UE::Cameras::FCameraVariableTable::GetValue(FCameraVariableID VariableID) const
```

Границы Ctags · строки 297–319

```
299 Объявляет — const FEntry* Entry = FindEntry(VariableID);
300 Если (ensureMsgf(Entry, TEXT("Can't get camera variable (ID '%d') because it doesn't exist in the table."), VariableID.GetValue()))
302   Вызывает CheckVariableType<ValueType>(Entry->Type)
303   Ветка препроцессора — #if WITH_EDITORONLY_DATA
304     Вызывает checkf( EnumHasAnyFlags(Entry->Flags, EEntryFlags::Written), TEXT("Variable '%s' has never been written to. GetValue() will return uninitialized memory!"), *Entry->DebugName)
308     Ветка препроцессора — #else
309       Вызывает checkf( EnumHasAnyFlags(Entry->Flags, EEntryFlags::Written), TEXT("Variable '%s' has never been written to. GetValue() will return uninitialized memory!"), *LexToString(VariableID.GetValue()))
314   Возвращает *reinterpret_cast<ValueType*>(Memory + Entry->Offset)
317 Объявляет — static ValueType DefaultValue = ValueType();
318 Возвращает DefaultValue
```

<a id="sym-107562"></a>

## UE::Cameras::FCameraVariableTable::GetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 322 · function

```
ValueType UE::Cameras::FCameraVariableTable::GetValue(FCameraVariableID VariableID,typename TCallTraits<ValueType>::ParamType DefaultValue) const
```

AST · строки 322–329

```
324 Если (const ValueType* Value = FindValue<ValueType>(VariableID))
326   Возвращает *Value
328 Возвращает DefaultValue
```

<a id="sym-107563"></a>

## UE::Cameras::FCameraVariableTable::GetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 332 · function

```
VariableAssetType::ValueType UE::Cameras::FCameraVariableTable::GetValue(const VariableAssetType * VariableAsset) const
```

AST · строки 332–335

```
334 Возвращает GetValue<typename VariableAssetType::ValueType>(VariableAsset->GetVariableID(), VariableAsset->GetDefaultValue())
```

<a id="sym-107564"></a>

## UE::Cameras::FCameraVariableTable::TryGetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 338 · function

```
bool UE::Cameras::FCameraVariableTable::TryGetValue(FCameraVariableID VariableID,ValueType & OutValue) const
```

AST · строки 338–346

```
340 Если (const ValueType* Value = FindValue<ValueType>(VariableID))
342   Записывает в OutValue значение *Value
343   Возвращает true
345 Возвращает false
```

<a id="sym-107565"></a>

## UE::Cameras::FCameraVariableTable::TryGetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 349 · function

```
bool UE::Cameras::FCameraVariableTable::TryGetValue(const VariableAssetType * VariableAsset,typename VariableAssetType::ValueType & OutValue) const
```

AST · строки 349–352

```
351 Возвращает TryGetValue(VariableAsset->GetVariableID(), OutValue)
```

<a id="sym-107566"></a>

## UE::Cameras::FCameraVariableTable::SetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 355 · function

```
void UE::Cameras::FCameraVariableTable::SetValue(FCameraVariableID VariableID,typename TCallTraits<ValueType>::ParamType Value)
```

AST · строки 355–365

```
357 Объявляет — FEntry* Entry = FindEntry(VariableID);
358 Если (ensureMsgf(Entry, TEXT("Can't set camera variable (ID '%d') because it doesn't exist in the table."), VariableID.GetValue()))
360   Вызывает CheckVariableType<ValueType>(Entry->Type)
361   Объявляет — ValueType* ValuePtr = reinterpret_cast<ValueType*>(Memory + Entry->Offset);
362   Записывает в *ValuePtr значение Value
363   Обновляет Entry->Flags операцией |= с EEntryFlags::Written | EEntryFlags::WrittenThisFrame
```

<a id="sym-107567"></a>

## UE::Cameras::FCameraVariableTable::TrySetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 368 · function

```
bool UE::Cameras::FCameraVariableTable::TrySetValue(FCameraVariableID VariableID,typename TCallTraits<ValueType>::ParamType Value)
```

AST · строки 368–379

```
370 Если (FEntry* Entry = FindEntry(VariableID))
372   Вызывает CheckVariableType<ValueType>(Entry->Type)
373   Объявляет — ValueType* ValuePtr = reinterpret_cast<ValueType*>(Memory + Entry->Offset);
374   Записывает в *ValuePtr значение Value
375   Обновляет Entry->Flags операцией |= с EEntryFlags::Written | EEntryFlags::WrittenThisFrame
376   Возвращает true
378 Возвращает false
```

<a id="sym-107568"></a>

## UE::Cameras::FCameraVariableTable::SetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 382 · function

```
void UE::Cameras::FCameraVariableTable::SetValue(const FCameraVariableDefinition & VariableDefinition,typename TCallTraits<ValueType>::ParamType Value,bool bCreateIfMissing)
```

AST · строки 382–409

```
387 Объявляет — const bool bDidSet = TrySetValue<ValueType>(VariableDefinition.VariableID, Value);
388 Ветка препроцессора — #if WITH_EDITORONLY_DATA
389   Вызывает ensureMsgf( bDidSet || bCreateIfMissing, TEXT("Can't set camera variable '%s' (ID '%d') because it doesn't exist in the table."), *VariableDefinition.VariableName, VariableDefinition.VariableID.GetValue())
393   Ветка препроцессора — #else
394     Вызывает ensureMsgf( bDidSet || bCreateIfMissing, TEXT("Can't set camera variable '%s' (ID '%d') because it doesn't exist in the table."), *LexToString(VariableDefinition.VariableID.GetValue()), VariableDefinition.VariableID.GetValue())
399 Если (bDidSet)
401   Завершает вызов без значения
404 Если (bCreateIfMissing)
406   Вызывает AddVariable(VariableDefinition)
407   Вызывает SetValue<ValueType>(VariableDefinition.VariableID, Value)
```

<a id="sym-107569"></a>

## UE::Cameras::FCameraVariableTable::SetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 412 · function

```
void UE::Cameras::FCameraVariableTable::SetValue(const VariableAssetType * VariableAsset,typename TCallTraits<typename VariableAssetType::ValueType>::ParamType Value,bool bCreateIfMissing)
```

AST · строки 412–436

```
417 Если (ensure(VariableAsset))
419   Объявляет — const bool bDidSet = TrySetValue<typename VariableAssetType::ValueType>(VariableAsset->GetVariableID(), Value);
420   Вызывает ensureMsgf( bDidSet || bCreateIfMissing, TEXT("Can't set camera variable '%s' (ID '%d') because it doesn't exist in the table."), *GetNameSafe(VariableAsset), VariableAsset->GetVariableID().GetValue())
424   Если (bDidSet)
426     Завершает вызов без значения
429   Если (bCreateIfMissing)
431     Объявляет — FCameraVariableDefinition VariableDefinition = VariableAsset->GetVariableDefinition();
432     Вызывает AddVariable(VariableDefinition)
433     Вызывает SetValue<typename VariableAssetType::ValueType>(VariableDefinition.VariableID, Value)
```

<a id="sym-107570"></a>

## UE::Cameras::TCameraVariableInterpolation::Interpolate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 451 · function

```
ValueType UE::Cameras::TCameraVariableInterpolation::Interpolate(const FCameraVariableTable::FEntry & TableEntry,ValueParam From,ValueParam To,float Factor)
```

Возвращает результат FMath::LerpStable с аргументами From, To, Factor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает FMath::LerpStable(From, To, Factor)
```

<a id="sym-107571"></a>

## UE::Cameras::TCameraVariableInterpolation::Interpolate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTable.h, строка 462 · function

```
ValueType UE::Cameras::TCameraVariableInterpolation::Interpolate(const FCameraVariableTable::FEntry & TableEntry,ValueParam From,ValueParam To,float Factor)
```

AST · строки 462–467

```
464 Объявляет — ValueType Result(From);
465 Вызывает Result.BlendWith(To, Factor)
466 Возвращает Result
```

<a id="sym-107572"></a>

## FCameraVariableDefinition::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTableAllocationInfo.h, строка 58 · function

```
bool FCameraVariableDefinition::IsValid() const
```

Возвращает результат VariableID.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает VariableID.IsValid()
```

<a id="sym-107573"></a>

## FCameraVariableDefinition::operator FCameraVariableID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTableAllocationInfo.h, строка 64 · function

```
FCameraVariableDefinition::operator FCameraVariableID() const
```

Границы Ctags · строки 64–67

```
66 Возвращает VariableID
```

<a id="sym-107574"></a>

## FCameraVariableDefinition::CreateVariant

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTableAllocationInfo.h, строка 70 · function

```
FCameraVariableDefinition FCameraVariableDefinition::CreateVariant(const FString & VariantID) const
```

AST · строки 70–82

```
72 Объявляет — FCameraVariableDefinition VariantDefinition(*this);
73 Записывает в VariantDefinition.VariableID значение FCameraVariableID::FromHashValue( HashCombineFast(VariableID.GetValue(), GetTypeHash(VariantID)))
75 Ветка препроцессора — #if WITH_EDITORONLY_DATA
76   Если (!VariableName.IsEmpty())
78     Обновляет VariantDefinition.VariableName операцией += с FString::Format(TEXT("_{0}Variant"), { VariantID })
81 Возвращает VariantDefinition
```

<a id="sym-107575"></a>

## FCameraVariableDefinition::operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTableAllocationInfo.h, строка 84 · prototype

```
bool FCameraVariableDefinition::operator ==(const FCameraVariableDefinition & Other) const
```

Явное объявление · строки 84–84

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-107576"></a>

## FCameraVariableTableAllocationInfo::Combine

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTableAllocationInfo.h, строка 110 · prototype

```
void FCameraVariableTableAllocationInfo::Combine(const FCameraVariableTableAllocationInfo & OtherInfo)
```

[Разбор связанной реализации](symbols-0105.md#sym-104652)

Комментарий исходника

```
Combines the given allocation info with this one.
```

<a id="sym-107577"></a>

## FCameraVariableTableAllocationInfo::Contains

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTableAllocationInfo.h, строка 113 · prototype

```
bool FCameraVariableTableAllocationInfo::Contains(const FCameraVariableTableAllocationInfo & OtherInfo) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104653)

Комментарий исходника

```
Returns whether the given variable definitions already exist in our list.
```

<a id="sym-107578"></a>

## FCameraVariableTableAllocationInfo::operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTableAllocationInfo.h, строка 115 · prototype

```
bool FCameraVariableTableAllocationInfo::operator ==(const FCameraVariableTableAllocationInfo & Other) const
```

Явное объявление · строки 115–115

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-107579"></a>

## FCameraVariableID::FCameraVariableID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTableFwd.h, строка 65 · function

```
FCameraVariableID::FCameraVariableID()
```

AST · строки 65–65

```
65 Инициализирует — : Value(INVALID)
65 Пустое тело функции.
```

<a id="sym-107580"></a>

## FCameraVariableID::GetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTableFwd.h, строка 67 · function

```
uint32 FCameraVariableID::GetValue() const
```

AST · строки 67–67

```
67 Возвращает Value
```

<a id="sym-107581"></a>

## FCameraVariableID::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTableFwd.h, строка 69 · function

```
bool FCameraVariableID::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда INVALID.

AST · строки 69–69

```
69 Возвращает Value != INVALID
```

<a id="sym-107582"></a>

## FCameraVariableID::operator bool

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTableFwd.h, строка 71 · function

```
FCameraVariableID::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 71–71

```
71 Возвращает IsValid()
```

<a id="sym-107583"></a>

## FCameraVariableID::FromHashValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTableFwd.h, строка 73 · function

```
FCameraVariableID FCameraVariableID::FromHashValue(uint32 InValue)
```

Возвращает результат FCameraVariableID с аргументами InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает FCameraVariableID(InValue)
```

<a id="sym-107584"></a>

## operator <

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTableFwd.h, строка 80 · function

```
bool operator <(FCameraVariableID A,FCameraVariableID B)
```

Результат определяет оператор < для левого операнда A.Value и правого операнда B.Value.

AST · строки 80–83

```
82 Возвращает A.Value < B.Value
```

<a id="sym-107585"></a>

## operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTableFwd.h, строка 85 · function

```
bool operator ==(FCameraVariableID A,FCameraVariableID B)
```

Результат определяет оператор == для левого операнда A.Value и правого операнда B.Value.

AST · строки 85–88

```
87 Возвращает A.Value == B.Value
```

<a id="sym-107586"></a>

## operator !=

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTableFwd.h, строка 90 · function

```
bool operator !=(FCameraVariableID A,FCameraVariableID B)
```

Результат определяет оператор != для левого операнда A.Value и правого операнда B.Value.

AST · строки 90–93

```
92 Возвращает A.Value != B.Value
```

<a id="sym-107587"></a>

## GetTypeHash

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTableFwd.h, строка 95 · function

```
uint32 GetTypeHash(FCameraVariableID In)
```

AST · строки 95–98

```
97 Возвращает In.Value
```

<a id="sym-107588"></a>

## operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTableFwd.h, строка 100 · function

```
FArchive & operator <<(FArchive & Ar,FCameraVariableID & In)
```

Границы Ctags · строки 100–104

```
102 Операция — Ar << In.Value
103 Возвращает Ar
```

<a id="sym-107589"></a>

## FCameraVariableID::FCameraVariableID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraVariableTableFwd.h, строка 108 · function

```
FCameraVariableID::FCameraVariableID(uint32 InValue)
```

AST · строки 108–108

```
108 Инициализирует — : Value(InValue)
108 Пустое тело функции.
```

<a id="sym-107590"></a>

## UDefaultRootCameraNode::UDefaultRootCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/DefaultRootCameraNode.h, строка 23 · prototype

```
UDefaultRootCameraNode::UDefaultRootCameraNode(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0105.md#sym-104655)

<a id="sym-107591"></a>

## UDefaultRootCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/DefaultRootCameraNode.h, строка 27 · prototype

```
FCameraNodeEvaluatorPtr UDefaultRootCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104656)

<a id="sym-107592"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/DefaultRootCameraNode.h, строка 61 · prototype

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FDefaultRootCameraNodeEvaluator::OnGetChildren()
```

[Разбор связанной реализации](symbols-0105.md#sym-104659)

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-107593"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/DefaultRootCameraNode.h, строка 62 · prototype

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

Реализация для этой записи пока не установлена.

<a id="sym-107594"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/DefaultRootCameraNode.h, строка 63 · prototype

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104660)

<a id="sym-107595"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/DefaultRootCameraNode.h, строка 64 · prototype

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104661)

<a id="sym-107596"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnExecuteOperation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/DefaultRootCameraNode.h, строка 65 · prototype

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnExecuteOperation(const FCameraOperationParams & Params,FCameraOperation & Operation)
```

[Разбор связанной реализации](symbols-0105.md#sym-104662)

<a id="sym-107597"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/DefaultRootCameraNode.h, строка 68 · prototype

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-107598"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnActivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/DefaultRootCameraNode.h, строка 72 · prototype

```
FCameraRigInstanceID UE::Cameras::FDefaultRootCameraNodeEvaluator::OnActivateCameraRig(const FActivateCameraRigParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104663)

Комментарий исходника

```
FRootCameraNodeEvaluator interface.
```

<a id="sym-107599"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnDeactivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/DefaultRootCameraNode.h, строка 73 · prototype

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnDeactivateCameraRig(const FDeactivateCameraRigParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104664)

<a id="sym-107600"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnDeactivateAllCameraRigs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/DefaultRootCameraNode.h, строка 74 · prototype

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnDeactivateAllCameraRigs(TSharedPtr<const FCameraEvaluationContext> InContext,bool bImmediately)
```

[Разбор связанной реализации](symbols-0105.md#sym-104665)

<a id="sym-107601"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnGetActiveCameraRigInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/DefaultRootCameraNode.h, строка 75 · prototype

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnGetActiveCameraRigInfo(FCameraRigEvaluationInfo & OutCameraRigInfo) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104666)

<a id="sym-107602"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnHasAnyRunningCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/DefaultRootCameraNode.h, строка 76 · prototype

```
bool UE::Cameras::FDefaultRootCameraNodeEvaluator::OnHasAnyRunningCameraRig(TSharedPtr<const FCameraEvaluationContext> InContext) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104667)

<a id="sym-107603"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnGetCameraRigInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/DefaultRootCameraNode.h, строка 77 · prototype

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnGetCameraRigInfo(const FCameraRigInstanceID InstanceID,FCameraRigEvaluationInfo & OutCameraRigInfo) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104668)

<a id="sym-107604"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnGetBlendedParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/DefaultRootCameraNode.h, строка 78 · prototype

```
const FCameraVariableTable * UE::Cameras::FDefaultRootCameraNodeEvaluator::OnGetBlendedParameters() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104669)

<a id="sym-107605"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnBuildSingleCameraRigHierarchy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/DefaultRootCameraNode.h, строка 79 · prototype

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnBuildSingleCameraRigHierarchy(const FSingleCameraRigHierarchyBuildParams & Params,FCameraNodeEvaluatorHierarchy & OutHierarchy)
```

[Разбор связанной реализации](symbols-0105.md#sym-104670)

<a id="sym-107606"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnRunSingleCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/DefaultRootCameraNode.h, строка 80 · prototype

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnRunSingleCameraRig(const FSingleCameraRigEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104671)

<a id="sym-107607"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnGetActiveCameraRigActionScope

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/DefaultRootCameraNode.h, строка 81 · prototype

```
TSharedPtr<FCameraActionScope> UE::Cameras::FDefaultRootCameraNodeEvaluator::OnGetActiveCameraRigActionScope(bool bCreateIfNeeded)
```

[Разбор связанной реализации](symbols-0105.md#sym-104672)

<a id="sym-107608"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::BuildBlendStackEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/DefaultRootCameraNode.h, строка 86 · prototype

```
EvaluatorType * UE::Cameras::FDefaultRootCameraNodeEvaluator::BuildBlendStackEvaluator(const FCameraNodeEvaluatorBuildParams & Params,UBlendStackCameraNode * BlendStackNode)
```

[Разбор связанной реализации](symbols-0105.md#sym-104658)

<a id="sym-107609"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnBlendStackEvent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/DefaultRootCameraNode.h, строка 88 · prototype

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnBlendStackEvent(const FBlendStackCameraRigEvent & InEvent)
```

[Разбор связанной реализации](symbols-0105.md#sym-104673)

<a id="sym-107610"></a>

## IAssetReferenceCameraNode::GatherPackages

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/IAssetReferenceCameraNode.h, строка 25 · prototype

```
void IAssetReferenceCameraNode::GatherPackages(FCameraRigPackages & OutPackages) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-107611"></a>

## UE::Cameras::FCameraNodeParameterInfos::AddBlendableParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ICustomCameraNodeParameterProvider.h, строка 59 · prototype

```
void UE::Cameras::FCameraNodeParameterInfos::AddBlendableParameter(FName ParameterName,ECameraVariableType VariableType,const UScriptStruct * BlendableStructType,const uint8 * DefaultValue,FCameraVariableID * OverrideVariableID,UCameraVariableAsset * OverrideVariable=nullptr)
```

[Разбор связанной реализации](symbols-0105.md#sym-104676)

Комментарий исходника

```
Declares a blendable parameter. 
Pass a null pointer for OverrideVariableID if this parameter should not be overridable
by a camera rig parameter.
```

<a id="sym-107612"></a>

## UE::Cameras::FCameraNodeParameterInfos::AddBlendableParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ICustomCameraNodeParameterProvider.h, строка 67 · prototype

```
void UE::Cameras::FCameraNodeParameterInfos::AddBlendableParameter(FCustomCameraNodeBlendableParameter & Parameter,const uint8 * DefaultValue)
```

[Разбор связанной реализации](symbols-0105.md#sym-104677)

<a id="sym-107613"></a>

## UE::Cameras::FCameraNodeParameterInfos::AddDataParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ICustomCameraNodeParameterProvider.h, строка 74 · prototype

```
void UE::Cameras::FCameraNodeParameterInfos::AddDataParameter(FName ParameterName,ECameraContextDataType DataType,ECameraContextDataContainerType DataContainerType,const UObject * DataTypeObject,const uint8 * DefaultValue,FCameraContextDataID * OverrideDataID)
```

[Разбор связанной реализации](symbols-0105.md#sym-104678)

Комментарий исходника

```
Declares a data parameter.
Pass a null pointer for OverrideDataID if this parameter should not be overridable
by a camera rig parameter.
```

<a id="sym-107614"></a>

## UE::Cameras::FCameraNodeParameterInfos::AddDataParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ICustomCameraNodeParameterProvider.h, строка 82 · prototype

```
void UE::Cameras::FCameraNodeParameterInfos::AddDataParameter(FCustomCameraNodeDataParameter & Parameter,const uint8 * DefaultValue)
```

[Разбор связанной реализации](symbols-0105.md#sym-104679)

<a id="sym-107615"></a>

## UE::Cameras::FCameraNodeParameterInfos::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ICustomCameraNodeParameterProvider.h, строка 85 · prototype

```
void UE::Cameras::FCameraNodeParameterInfos::Reset()
```

[Разбор связанной реализации](symbols-0105.md#sym-104680)

Комментарий исходника

```
Clears the list of parameters in this structure.
```

<a id="sym-107616"></a>

## UE::Cameras::FCameraNodeParameterInfos::HasAnyParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ICustomCameraNodeParameterProvider.h, строка 90 · function

```
bool UE::Cameras::FCameraNodeParameterInfos::HasAnyParameters() const
```

AST · строки 90–90

```
90 Возвращает !BlendableParameters.IsEmpty() || !DataParameters.IsEmpty()
```

<a id="sym-107617"></a>

## UE::Cameras::FCameraNodeParameterInfos::GetBlendableParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ICustomCameraNodeParameterProvider.h, строка 93 · function

```
TConstArrayView<FBlendableParameterInfo> UE::Cameras::FCameraNodeParameterInfos::GetBlendableParameters() const
```

AST · строки 93–93

```
93 Возвращает BlendableParameters
```

<a id="sym-107618"></a>

## UE::Cameras::FCameraNodeParameterInfos::GetDataParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ICustomCameraNodeParameterProvider.h, строка 95 · function

```
TConstArrayView<FDataParameterInfo> UE::Cameras::FCameraNodeParameterInfos::GetDataParameters() const
```

AST · строки 95–95

```
95 Возвращает DataParameters
```

<a id="sym-107619"></a>

## UE::Cameras::FCameraNodeParameterInfos::FindBlendableParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ICustomCameraNodeParameterProvider.h, строка 98 · prototype

```
const FBlendableParameterInfo * UE::Cameras::FCameraNodeParameterInfos::FindBlendableParameter(FName ParameterName) const
```

Комментарий исходника

```
Finds a blendable parameter of the given name.
```

<a id="sym-107620"></a>

## UE::Cameras::FCameraNodeParameterInfos::FindDataParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ICustomCameraNodeParameterProvider.h, строка 100 · prototype

```
const FDataParameterInfo * UE::Cameras::FCameraNodeParameterInfos::FindDataParameter(FName ParameterName) const
```

Комментарий исходника

```
Finds a data parameter of the given name.
```

<a id="sym-107621"></a>

## UE::Cameras::FCameraNodeParameterInfos::BuildFrom

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ICustomCameraNodeParameterProvider.h, строка 105 · prototype

```
void UE::Cameras::FCameraNodeParameterInfos::BuildFrom(UCameraNode * InCameraNode)
```

[Разбор связанной реализации](symbols-0105.md#sym-104683)

Комментарий исходника

```
Build this structure from the given camera node.
```

<a id="sym-107622"></a>

## FCustomCameraNodeBlendableParameter::operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ICustomCameraNodeParameterProvider.h, строка 146 · prototype

```
bool FCustomCameraNodeBlendableParameter::operator ==(const FCustomCameraNodeBlendableParameter & Other) const
```

Явное объявление · строки 146–146

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-107623"></a>

## FCustomCameraNodeDataParameter::operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ICustomCameraNodeParameterProvider.h, строка 175 · prototype

```
bool FCustomCameraNodeDataParameter::operator ==(const FCustomCameraNodeDataParameter & Other) const
```

Явное объявление · строки 175–175

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-107624"></a>

## FCustomCameraNodeParameters::HasAnyParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ICustomCameraNodeParameterProvider.h, строка 196 · function

```
bool FCustomCameraNodeParameters::HasAnyParameters() const
```

AST · строки 196–196

```
196 Возвращает !BlendableParameters.IsEmpty() || !DataParameters.IsEmpty()
```

<a id="sym-107625"></a>

## FCustomCameraNodeParameters::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ICustomCameraNodeParameterProvider.h, строка 199 · function

```
void FCustomCameraNodeParameters::Reset()
```

AST · строки 199–199

```
199 Вызывает BlendableParameters.Reset()
199 Вызывает DataParameters.Reset()
```

<a id="sym-107626"></a>

## FCustomCameraNodeParameters::operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ICustomCameraNodeParameterProvider.h, строка 201 · prototype

```
bool FCustomCameraNodeParameters::operator ==(const FCustomCameraNodeParameters & Other) const
```

Явное объявление · строки 201–201

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-107627"></a>

## ICustomCameraNodeParameterProvider::GetCustomCameraNodeParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ICustomCameraNodeParameterProvider.h, строка 223 · function

```
void ICustomCameraNodeParameterProvider::GetCustomCameraNodeParameters(FCameraNodeParameterInfos & OutParameterInfos)
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-107628"></a>

## ICustomCameraNodeParameterProvider::OnCustomCameraNodeParametersChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ICustomCameraNodeParameterProvider.h, строка 226 · prototype

```
void ICustomCameraNodeParameterProvider::OnCustomCameraNodeParametersChanged(const UCameraNode * ThisAsCameraNode) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104684)

Комментарий исходника

```
Utility function for sub-classes to broadcast when the custom parameters have changed.
```

<a id="sym-107629"></a>

## UE::Cameras::TObjectChildrenView::TObjectChildrenView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectChildrenView.h, строка 32 · function

```
UE::Cameras::TObjectChildrenView::TObjectChildrenView()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-107630"></a>

## UE::Cameras::TObjectChildrenView::TObjectChildrenView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectChildrenView.h, строка 37 · function

```
UE::Cameras::TObjectChildrenView::TObjectChildrenView(FArrayView && InArrayView)
```

AST · строки 37–40

```
39 Вызывает Storage.template Set<FArrayView>(MoveTemp(InArrayView))
```

<a id="sym-107631"></a>

## UE::Cameras::TObjectChildrenView::TObjectChildrenView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectChildrenView.h, строка 43 · function

```
UE::Cameras::TObjectChildrenView::TObjectChildrenView(std::initializer_list<ChildType> InChildren)
```

AST · строки 43–46

```
45 Вызывает Storage.template Set<FArray>(FArray(InChildren))
```

<a id="sym-107632"></a>

## UE::Cameras::TObjectChildrenView::TObjectChildrenView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectChildrenView.h, строка 50 · function

```
UE::Cameras::TObjectChildrenView::TObjectChildrenView(TArrayView<OtherType> InRange)
```

AST · строки 50–53

```
52 Вызывает Storage.template Set<FArray>(FArray(InRange))
```

<a id="sym-107633"></a>

## UE::Cameras::TObjectChildrenView::Add

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectChildrenView.h, строка 59 · function

```
void UE::Cameras::TObjectChildrenView::Add(typename TCallTraits<ChildType>::ParamType InChild)
```

AST · строки 59–67

```
61 Если (Storage.GetIndex() != FStorage::template IndexOfType<FArray>())
63   Вызывает Storage.template Set<FArray>(FArray())
65 Объявляет — FArray& Array = Storage.template Get<FArray>();
66 Вызывает Array.Add(InChild)
```

<a id="sym-107634"></a>

## UE::Cameras::TObjectChildrenView::IsEmpty

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectChildrenView.h, строка 70 · function

```
bool UE::Cameras::TObjectChildrenView::IsEmpty() const
```

AST · строки 70–81

```
72 Выбор ветви — switch (Storage.GetIndex())
74   Ветка FStorage::template IndexOfType<FArrayView>()
75     Возвращает Storage.template Get<FArrayView>().IsEmpty()
76   Ветка FStorage::template IndexOfType<FArray>()
77     Возвращает Storage.template Get<FArray>().IsEmpty()
78   Ветка default
79     Возвращает true
```

<a id="sym-107635"></a>

## UE::Cameras::TObjectChildrenView::Num

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectChildrenView.h, строка 84 · function

```
int32 UE::Cameras::TObjectChildrenView::Num() const
```

AST · строки 84–95

```
86 Выбор ветви — switch (Storage.GetIndex())
88   Ветка FStorage::template IndexOfType<FArrayView>()
89     Возвращает Storage.template Get<FArrayView>().Num()
90   Ветка FStorage::template IndexOfType<FArray>()
91     Возвращает Storage.template Get<FArray>().Num()
92   Ветка default
93     Возвращает 0
```

<a id="sym-107636"></a>

## UE::Cameras::TObjectChildrenView::operator []

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectChildrenView.h, строка 98 · function

```
ChildType UE::Cameras::TObjectChildrenView::operator [](int32 Index) const
```

AST · строки 98–109

```
100 Выбор ветви — switch (Storage.GetIndex())
102   Ветка FStorage::template IndexOfType<FArrayView>()
103     Возвращает Storage.template Get<FArrayView>()[Index]
104   Ветка FStorage::template IndexOfType<FArray>()
105     Возвращает Storage.template Get<FArray>()[Index]
106   Ветка default
107     Возвращает nullptr
```

<a id="sym-107637"></a>

## UE::Cameras::TObjectChildrenView::FBaseIterator::operator *

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectChildrenView.h, строка 120 · function

```
ChildType UE::Cameras::TObjectChildrenView::FBaseIterator::operator *()
```

AST · строки 120–123

```
122 Возвращает (*Owner)[Index]
```

<a id="sym-107638"></a>

## UE::Cameras::TObjectChildrenView::FBaseIterator::operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectChildrenView.h, строка 125 · function

```
bool UE::Cameras::TObjectChildrenView::FBaseIterator::operator ==(const FBaseIterator & Other) const
```

AST · строки 125–129

```
127 Возвращает Owner == Other.Owner && Index == Other.Index
```

<a id="sym-107639"></a>

## UE::Cameras::TObjectChildrenView::FBaseIterator::operator !=

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectChildrenView.h, строка 131 · function

```
bool UE::Cameras::TObjectChildrenView::FBaseIterator::operator !=(const FBaseIterator & Other) const
```

AST · строки 131–134

```
133 Возвращает !(*this == Other)
```

<a id="sym-107640"></a>

## UE::Cameras::TObjectChildrenView::FIterator::operator ++

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectChildrenView.h, строка 139 · function

```
FIterator & UE::Cameras::TObjectChildrenView::FIterator::operator ++()
```

Границы Ctags · строки 139–143

```
141 Операция — ++FBaseIterator::Index
142 Возвращает *this
```

<a id="sym-107641"></a>

## UE::Cameras::TObjectChildrenView::begin

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectChildrenView.h, строка 146 · function

```
FIterator UE::Cameras::TObjectChildrenView::begin() const
```

AST · строки 146–146

```
146 Возвращает FIterator{ this, 0 }
```

<a id="sym-107642"></a>

## UE::Cameras::TObjectChildrenView::end

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectChildrenView.h, строка 147 · function

```
FIterator UE::Cameras::TObjectChildrenView::end() const
```

AST · строки 147–147

```
147 Возвращает FIterator{ this, Num() }
```

<a id="sym-107643"></a>

## UE::Cameras::TObjectChildrenView::FReverseIterator::operator ++

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectChildrenView.h, строка 151 · function

```
FReverseIterator & UE::Cameras::TObjectChildrenView::FReverseIterator::operator ++()
```

Границы Ctags · строки 151–155

```
153 Операция — --FBaseIterator::Index
154 Возвращает *this
```

<a id="sym-107644"></a>

## UE::Cameras::TObjectChildrenView::rbegin

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectChildrenView.h, строка 158 · function

```
FReverseIterator UE::Cameras::TObjectChildrenView::rbegin() const
```

AST · строки 158–158

```
158 Возвращает FReverseIterator{ this, Num() - 1 }
```

<a id="sym-107645"></a>

## UE::Cameras::TObjectChildrenView::rend

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectChildrenView.h, строка 159 · function

```
FReverseIterator UE::Cameras::TObjectChildrenView::rend() const
```

AST · строки 159–159

```
159 Возвращает FReverseIterator{ this, -1 }
```

<a id="sym-107646"></a>

## UObjectTreeGraphComment::UObjectTreeGraphComment

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectTreeGraphComment.h, строка 22 · prototype

```
UObjectTreeGraphComment::UObjectTreeGraphComment(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0105.md#sym-104685)

<a id="sym-107647"></a>

## UObjectTreeGraphComment::GetGraphNodePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectTreeGraphComment.h, строка 29 · prototype

```
void UObjectTreeGraphComment::GetGraphNodePosition(FName InGraphName,int32 & NodePosX,int32 & NodePosY) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104686)

Комментарий исходника

```
IObjectTreeGraphObject interface.
```

<a id="sym-107648"></a>

## UObjectTreeGraphComment::OnGraphNodeMoved

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectTreeGraphComment.h, строка 30 · prototype

```
void UObjectTreeGraphComment::OnGraphNodeMoved(FName InGraphName,int32 NodePosX,int32 NodePosY,bool bMarkDirty)
```

[Разбор связанной реализации](symbols-0105.md#sym-104687)

<a id="sym-107649"></a>

## UObjectTreeGraphComment::GetGraphNodeName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectTreeGraphComment.h, строка 31 · prototype

```
void UObjectTreeGraphComment::GetGraphNodeName(FName InGraphName,FText & OutName) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104688)

<a id="sym-107650"></a>

## UObjectTreeGraphComment::OnRenameGraphNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectTreeGraphComment.h, строка 32 · prototype

```
void UObjectTreeGraphComment::OnRenameGraphNode(FName InGraphName,const FString & NewName)
```

[Разбор связанной реализации](symbols-0105.md#sym-104689)

<a id="sym-107651"></a>

## ENUM_CLASS_FLAGS

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectTreeGraphObject.h, строка 31 · prototype

```
ENUM_CLASS_FLAGS(EObjectTreeGraphObjectSupportFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-107652"></a>

## IObjectTreeGraphObject::GetGraphNodePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectTreeGraphObject.h, строка 50 · function

```
void IObjectTreeGraphObject::GetGraphNodePosition(FName InGraphName,int32 & NodePosX,int32 & NodePosY) const
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-107653"></a>

## IObjectTreeGraphObject::OnGraphNodeMoved

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectTreeGraphObject.h, строка 52 · function

```
void IObjectTreeGraphObject::OnGraphNodeMoved(FName InGraphName,int32 NodePosX,int32 NodePosY,bool bMarkDirty)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-107654"></a>

## IObjectTreeGraphObject::GetSupportFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectTreeGraphObject.h, строка 57 · function

```
EObjectTreeGraphObjectSupportFlags IObjectTreeGraphObject::GetSupportFlags(FName InGraphName) const
```

AST · строки 57–57

```
57 Возвращает EObjectTreeGraphObjectSupportFlags::None
```

<a id="sym-107655"></a>

## IObjectTreeGraphObject::HasAnySupportFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectTreeGraphObject.h, строка 59 · function

```
bool IObjectTreeGraphObject::HasAnySupportFlags(FName InGraphName,EObjectTreeGraphObjectSupportFlags InFlags) const
```

AST · строки 59–59

```
59 Возвращает EnumHasAnyFlags(GetSupportFlags(InGraphName), InFlags)
```

<a id="sym-107656"></a>

## IObjectTreeGraphObject::GetGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectTreeGraphObject.h, строка 62 · function

```
const FString & IObjectTreeGraphObject::GetGraphNodeCommentText(FName InGraphName) const
```

Границы Ctags · строки 62–62

```
62 Объявляет — static const FString EmptyString;
62 Возвращает EmptyString
```

<a id="sym-107657"></a>

## IObjectTreeGraphObject::OnUpdateGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectTreeGraphObject.h, строка 64 · function

```
void IObjectTreeGraphObject::OnUpdateGraphNodeCommentText(FName InGraphName,const FString & NewComment)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-107658"></a>

## IObjectTreeGraphObject::GetGraphNodeName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectTreeGraphObject.h, строка 67 · function

```
void IObjectTreeGraphObject::GetGraphNodeName(FName InGraphName,FText & OutName) const
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-107659"></a>

## IObjectTreeGraphObject::OnRenameGraphNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectTreeGraphObject.h, строка 69 · function

```
void IObjectTreeGraphObject::OnRenameGraphNode(FName InGraphName,const FString & NewName)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-107660"></a>

## IObjectTreeGraphRootObject::GetConnectableObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectTreeGraphRootObject.h, строка 24 · function

```
void IObjectTreeGraphRootObject::GetConnectableObjects(FName InGraphName,TSet<UObject * > & OutObjects) const
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-107661"></a>

## IObjectTreeGraphRootObject::AddConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectTreeGraphRootObject.h, строка 25 · function

```
void IObjectTreeGraphRootObject::AddConnectableObject(FName InGraphName,UObject * InObject)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-107662"></a>

## IObjectTreeGraphRootObject::RemoveConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ObjectTreeGraphRootObject.h, строка 26 · function

```
void IObjectTreeGraphRootObject::RemoveConnectableObject(FName InGraphName,UObject * InObject)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-107663"></a>

## UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::Insert

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/PersistentBlendStackCameraNode.h, строка 79 · prototype

```
FBlendStackEntryID UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::Insert(const FBlendStackCameraInsertParams & Params)
```

Комментарий исходника

```
Insert a new camera rig onto the blend stack.
```

<a id="sym-107664"></a>

## UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::Remove

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/PersistentBlendStackCameraNode.h, строка 82 · prototype

```
void UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::Remove(const FBlendStackCameraRemoveParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104691)

Комментарий исходника

```
Remove an existing camera rig from the blend stack.
```

<a id="sym-107665"></a>

## UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::RemoveAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/PersistentBlendStackCameraNode.h, строка 85 · prototype

```
void UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::RemoveAll(TSharedPtr<const FCameraEvaluationContext> InContext,bool bImmediately)
```

[Разбор связанной реализации](symbols-0105.md#sym-104692)

Комментарий исходника

```
Remove all existing camera rigs with the given context from the blend stack.
```

<a id="sym-107666"></a>

## UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/PersistentBlendStackCameraNode.h, строка 90 · prototype

```
void UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104694)

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-107667"></a>

## UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::OnEntryReinitialized

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/PersistentBlendStackCameraNode.h, строка 94 · prototype

```
void UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::OnEntryReinitialized(int32 EntryIndex)
```

[Разбор связанной реализации](symbols-0105.md#sym-104699)

Комментарий исходника

```
FBlendStackCameraNodeEvaluator interface.
```

<a id="sym-107668"></a>

## UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::InternalUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/PersistentBlendStackCameraNode.h, строка 99 · prototype

```
void UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::InternalUpdate(TArrayView<FResolvedEntry> ResolvedEntries,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104695)

<a id="sym-107669"></a>

## UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::RemoveEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/PersistentBlendStackCameraNode.h, строка 101 · prototype

```
void UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::RemoveEntry(int32 EntryIndex,const UCameraRigTransition * TransitionOverride,bool bImmediately)
```

[Разбор связанной реализации](symbols-0105.md#sym-104693)

<a id="sym-107670"></a>

## UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::FindEnterTransition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/PersistentBlendStackCameraNode.h, строка 103 · prototype

```
const UCameraRigTransition * UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::FindEnterTransition(const FBlendStackCameraInsertParams & Params) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104697)

<a id="sym-107671"></a>

## UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::FindExitTransition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/PersistentBlendStackCameraNode.h, строка 104 · prototype

```
const UCameraRigTransition * UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::FindExitTransition(const FCameraRigEntry & Entry,const UCameraRigTransition * TransitionOverride) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104698)

<a id="sym-107672"></a>

## UE::Cameras::FPostProcessSettingsCollection::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/PostProcessSettingsCollection.h, строка 19 · function

```
FPostProcessSettings & UE::Cameras::FPostProcessSettingsCollection::Get()
```

Границы Ctags · строки 19–19

```
19 Возвращает PostProcessSettings
```

<a id="sym-107673"></a>

## UE::Cameras::FPostProcessSettingsCollection::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/PostProcessSettingsCollection.h, строка 22 · function

```
const FPostProcessSettings & UE::Cameras::FPostProcessSettingsCollection::Get() const
```

Границы Ctags · строки 22–22

```
22 Возвращает PostProcessSettings
```

<a id="sym-107674"></a>

## UE::Cameras::FPostProcessSettingsCollection::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/PostProcessSettingsCollection.h, строка 25 · prototype

```
UE_API void UE::Cameras::FPostProcessSettingsCollection::Reset()
```

[Разбор связанной реализации](symbols-0105.md#sym-104700)

Комментарий исходника

```
Resets this collection to the default post-process settings.
```

<a id="sym-107675"></a>

## UE::Cameras::FPostProcessSettingsCollection::OverrideAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/PostProcessSettingsCollection.h, строка 30 · prototype

```
UE_API void UE::Cameras::FPostProcessSettingsCollection::OverrideAll(const FPostProcessSettingsCollection & OtherCollection)
```

[Разбор связанной реализации](symbols-0105.md#sym-104701)

Комментарий исходника

```
Overwrites the post-process settings in this collection with the values in the other.
```

<a id="sym-107676"></a>

## UE::Cameras::FPostProcessSettingsCollection::OverrideChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/PostProcessSettingsCollection.h, строка 37 · prototype

```
UE_API void UE::Cameras::FPostProcessSettingsCollection::OverrideChanged(const FPostProcessSettingsCollection & OtherCollection)
```

[Разбор связанной реализации](symbols-0105.md#sym-104702)

Комментарий исходника

```
Overwrites the post-process settings in this collection with any changed values in the other.
Changed values are those whose bOverride_Xxx flag is true. Functionally equivalent to
LerpAll with a blend factor of 100%.
```

<a id="sym-107677"></a>

## UE::Cameras::FPostProcessSettingsCollection::OverrideChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/PostProcessSettingsCollection.h, строка 38 · prototype

```
UE_API void UE::Cameras::FPostProcessSettingsCollection::OverrideChanged(const FPostProcessSettings & OtherPostProcessSettings)
```

[Разбор связанной реализации](symbols-0105.md#sym-104703)

<a id="sym-107678"></a>

## UE::Cameras::FPostProcessSettingsCollection::LerpAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/PostProcessSettingsCollection.h, строка 45 · prototype

```
UE_API void UE::Cameras::FPostProcessSettingsCollection::LerpAll(const FPostProcessSettingsCollection & ToCollection,float BlendFactor)
```

[Разбор связанной реализации](symbols-0105.md#sym-104704)

Комментарий исходника

```
Interpolates the post-process settings towards the values in the given other collection. All
values are interpolated if either post-process settings have the bOverride_Xxx flag set.
This means that some values will interpolate to and/or from default values.
```

<a id="sym-107679"></a>

## UE::Cameras::FPostProcessSettingsCollection::LerpAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/PostProcessSettingsCollection.h, строка 46 · prototype

```
UE_API void UE::Cameras::FPostProcessSettingsCollection::LerpAll(const FPostProcessSettings & ToPostProcessSettings,float BlendFactor)
```

[Разбор связанной реализации](symbols-0105.md#sym-104705)

<a id="sym-107680"></a>

## UE::Cameras::FPostProcessSettingsCollection::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/PostProcessSettingsCollection.h, строка 49 · prototype

```
UE_API void UE::Cameras::FPostProcessSettingsCollection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104707)

Комментарий исходника

```
Serializes this collection into the given archive.
```

<a id="sym-107681"></a>

## UE::Cameras::FPostProcessSettingsCollection::InternalLerp

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/PostProcessSettingsCollection.h, строка 53 · prototype

```
UE_API void UE::Cameras::FPostProcessSettingsCollection::InternalLerp(const FPostProcessSettings & ToPostProcessSettings,float BlendFactor)
```

[Разбор связанной реализации](symbols-0105.md#sym-104706)

<a id="sym-107682"></a>

## UE::Cameras::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 107 · prototype

```
UE::Cameras::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRootCameraNodeCameraRigEvent,const FRootCameraNodeCameraRigEvent &)
```

Явное объявление · строки 107–107

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRootCameraNodeCameraRigEvent,const FRootCameraNodeCameraRigEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-107683"></a>

## UE::Cameras::FRootCameraNodeEvaluator::ActivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 120 · prototype

```
FCameraRigInstanceID UE::Cameras::FRootCameraNodeEvaluator::ActivateCameraRig(const FActivateCameraRigParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104709)

Комментарий исходника

```
Activates a camera rig.
What it means to activate a camera rig may differ depending on the layer it runs on.
```

<a id="sym-107684"></a>

## UE::Cameras::FRootCameraNodeEvaluator::DeactivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 126 · prototype

```
void UE::Cameras::FRootCameraNodeEvaluator::DeactivateCameraRig(const FDeactivateCameraRigParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104710)

Комментарий исходника

```
Deactivates a camera rig. 
What it means to deactivate a camera rig may differ depending on the layer it runs on.
```

<a id="sym-107685"></a>

## UE::Cameras::FRootCameraNodeEvaluator::DeactivateAllCameraRigs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 129 · prototype

```
void UE::Cameras::FRootCameraNodeEvaluator::DeactivateAllCameraRigs(TSharedPtr<const FCameraEvaluationContext> InContext,bool bImmediately)
```

[Разбор связанной реализации](symbols-0105.md#sym-104711)

Комментарий исходника

```
Deactivates all camera rigs with the given evaluation context.
```

<a id="sym-107686"></a>

## UE::Cameras::FRootCameraNodeEvaluator::ExecuteCameraDirectorRequest

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 132 · prototype

```
void UE::Cameras::FRootCameraNodeEvaluator::ExecuteCameraDirectorRequest(const FCameraRigActivationDeactivationRequest & Request)
```

[Разбор связанной реализации](symbols-0105.md#sym-104712)

Комментарий исходника

```
Execute a request to activate or deactivate a camera rig.
```

<a id="sym-107687"></a>

## UE::Cameras::FRootCameraNodeEvaluator::GetActiveCameraRigInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 135 · prototype

```
void UE::Cameras::FRootCameraNodeEvaluator::GetActiveCameraRigInfo(FCameraRigEvaluationInfo & OutCameraRigInfo) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104713)

Комментарий исходника

```
Gets information about the active camera rig in the main layer.
```

<a id="sym-107688"></a>

## UE::Cameras::FRootCameraNodeEvaluator::GetCameraRigInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 138 · prototype

```
void UE::Cameras::FRootCameraNodeEvaluator::GetCameraRigInfo(const FCameraRigInstanceID InstanceID,FCameraRigEvaluationInfo & OutCameraRigInfo) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104714)

Комментарий исходника

```
Gets information about a specified camera rig.
```

<a id="sym-107689"></a>

## UE::Cameras::FRootCameraNodeEvaluator::HasAnyActiveCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 141 · prototype

```
bool UE::Cameras::FRootCameraNodeEvaluator::HasAnyActiveCameraRig() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104715)

Комментарий исходника

```
Gets whether any camera rig is running in the main layer.
```

<a id="sym-107690"></a>

## UE::Cameras::FRootCameraNodeEvaluator::HasAnyRunningCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 144 · prototype

```
bool UE::Cameras::FRootCameraNodeEvaluator::HasAnyRunningCameraRig(TSharedPtr<const FCameraEvaluationContext> InContext) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104716)

Комментарий исходника

```
Gets whether any camera rig is running with the given context in the main layer.
```

<a id="sym-107691"></a>

## UE::Cameras::FRootCameraNodeEvaluator::GetBlendedParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 147 · prototype

```
const FCameraVariableTable * UE::Cameras::FRootCameraNodeEvaluator::GetBlendedParameters() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104717)

Комментарий исходника

```
Gets the variable table containing the blended camera object interfaces parameters.
```

<a id="sym-107692"></a>

## UE::Cameras::FRootCameraNodeEvaluator::GetPreVisualLayerResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 150 · prototype

```
const FCameraNodeEvaluationResult & UE::Cameras::FRootCameraNodeEvaluator::GetPreVisualLayerResult() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104721)

Комментарий исходника

```
Returns the evaluation result without the contribution of the visual layer.
```

<a id="sym-107693"></a>

## UE::Cameras::FRootCameraNodeEvaluator::BuildSingleCameraRigHierarchy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 158 · prototype

```
void UE::Cameras::FRootCameraNodeEvaluator::BuildSingleCameraRigHierarchy(const FSingleCameraRigHierarchyBuildParams & Params,FCameraNodeEvaluatorHierarchy & OutHierarchy)
```

[Разбор связанной реализации](symbols-0105.md#sym-104718)

Комментарий исходника

```
Builds the hierarchy of the system for a given single camera rig.
This is expected to return the nodes of all the layers, except for the main layer which
should only have the nodes of the given camera rig (i.e. it shouldn't have nodes of
other currently active camera rigs).
```

<a id="sym-107694"></a>

## UE::Cameras::FRootCameraNodeEvaluator::RunSingleCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 165 · prototype

```
void UE::Cameras::FRootCameraNodeEvaluator::RunSingleCameraRig(const FSingleCameraRigEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104719)

Комментарий исходника

```
Evaluates a single camera rig.
This is expected to run all layers as usual, except for the main layer which should
only run the given camera rig instead.
```

<a id="sym-107695"></a>

## UE::Cameras::FRootCameraNodeEvaluator::GetActiveCameraRigActionScope

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 168 · prototype

```
TSharedPtr<FCameraActionScope> UE::Cameras::FRootCameraNodeEvaluator::GetActiveCameraRigActionScope(bool bCreateIfNeeded=false)
```

[Разбор связанной реализации](symbols-0105.md#sym-104720)

Комментарий исходника

```
Gets the action scope for the active camera rig in the main layer.
```

<a id="sym-107696"></a>

## UE::Cameras::FRootCameraNodeEvaluator::OnCameraRigEvent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 171 · function

```
FOnRootCameraNodeCameraRigEvent & UE::Cameras::FRootCameraNodeEvaluator::OnCameraRigEvent()
```

Границы Ctags · строки 171–171

```
171 Возвращает OnCameraRigEventDelegate
```

<a id="sym-107697"></a>

## UE::Cameras::FRootCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 176 · prototype

```
void UE::Cameras::FRootCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104708)

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-107698"></a>

## UE::Cameras::FRootCameraNodeEvaluator::OnActivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 181 · function

```
FCameraRigInstanceID UE::Cameras::FRootCameraNodeEvaluator::OnActivateCameraRig(const FActivateCameraRigParams & Params)
```

Возвращает результат FCameraRigInstanceID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает FCameraRigInstanceID()
```

<a id="sym-107699"></a>

## UE::Cameras::FRootCameraNodeEvaluator::OnDeactivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 184 · function

```
void UE::Cameras::FRootCameraNodeEvaluator::OnDeactivateCameraRig(const FDeactivateCameraRigParams & Params)
```

AST · строки 184–184

```
184 Пустое тело функции.
```

<a id="sym-107700"></a>

## UE::Cameras::FRootCameraNodeEvaluator::OnDeactivateAllCameraRigs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 187 · function

```
void UE::Cameras::FRootCameraNodeEvaluator::OnDeactivateAllCameraRigs(TSharedPtr<const FCameraEvaluationContext> InContext,bool bImmediately)
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-107701"></a>

## UE::Cameras::FRootCameraNodeEvaluator::OnGetActiveCameraRigInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 190 · function

```
void UE::Cameras::FRootCameraNodeEvaluator::OnGetActiveCameraRigInfo(FCameraRigEvaluationInfo & OutCameraRigInfo) const
```

AST · строки 190–190

```
190 Пустое тело функции.
```

<a id="sym-107702"></a>

## UE::Cameras::FRootCameraNodeEvaluator::OnHasAnyRunningCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 193 · function

```
bool UE::Cameras::FRootCameraNodeEvaluator::OnHasAnyRunningCameraRig(TSharedPtr<const FCameraEvaluationContext> InContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 193–193

```
193 Возвращает false
```

<a id="sym-107703"></a>

## UE::Cameras::FRootCameraNodeEvaluator::OnGetCameraRigInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 196 · function

```
void UE::Cameras::FRootCameraNodeEvaluator::OnGetCameraRigInfo(const FCameraRigInstanceID InstanceID,FCameraRigEvaluationInfo & OutCameraRigInfo) const
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-107704"></a>

## UE::Cameras::FRootCameraNodeEvaluator::OnGetBlendedParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 199 · function

```
const FCameraVariableTable * UE::Cameras::FRootCameraNodeEvaluator::OnGetBlendedParameters() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 199–199

```
199 Возвращает nullptr
```

<a id="sym-107705"></a>

## UE::Cameras::FRootCameraNodeEvaluator::OnBuildSingleCameraRigHierarchy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 202 · function

```
void UE::Cameras::FRootCameraNodeEvaluator::OnBuildSingleCameraRigHierarchy(const FSingleCameraRigHierarchyBuildParams & Params,FCameraNodeEvaluatorHierarchy & OutHierarchy)
```

AST · строки 202–202

```
202 Пустое тело функции.
```

<a id="sym-107706"></a>

## UE::Cameras::FRootCameraNodeEvaluator::OnRunSingleCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 205 · function

```
void UE::Cameras::FRootCameraNodeEvaluator::OnRunSingleCameraRig(const FSingleCameraRigEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-107707"></a>

## UE::Cameras::FRootCameraNodeEvaluator::OnGetActiveCameraRigActionScope

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 208 · function

```
TSharedPtr<FCameraActionScope> UE::Cameras::FRootCameraNodeEvaluator::OnGetActiveCameraRigActionScope(bool bCreateIfNeeded)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 208–208

```
208 Возвращает nullptr
```

<a id="sym-107708"></a>

## UE::Cameras::FRootCameraNodeEvaluator::SetPreVisualLayerResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 212 · prototype

```
void UE::Cameras::FRootCameraNodeEvaluator::SetPreVisualLayerResult(const FCameraNodeEvaluationResult & InResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104722)

<a id="sym-107709"></a>

## UE::Cameras::FRootCameraNodeEvaluator::BroadcastCameraRigEvent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/RootCameraNode.h, строка 214 · prototype

```
void UE::Cameras::FRootCameraNodeEvaluator::BroadcastCameraRigEvent(const FRootCameraNodeCameraRigEvent & InEvent) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104723)

<a id="sym-107710"></a>

## UE::Cameras::FCameraNodeShakeParams::FCameraNodeShakeParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ShakeCameraNode.h, строка 28 · function

```
UE::Cameras::FCameraNodeShakeParams::FCameraNodeShakeParams(const FCameraNodeEvaluationParams & InChildParams)
```

AST · строки 28–30

```
29 Инициализирует — : ChildParams(InChildParams)
30 Пустое тело функции.
```

<a id="sym-107711"></a>

## UE::Cameras::FCameraNodeShakeDelta::Combine

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ShakeCameraNode.h, строка 59 · prototype

```
void UE::Cameras::FCameraNodeShakeDelta::Combine(const FCameraNodeShakeDelta & Other,float OtherScale=1.f)
```

[Разбор связанной реализации](symbols-0105.md#sym-104724)

Комментарий исходника

```
Combines this shake delta with another, optionally scaled, shake delta.
```

<a id="sym-107712"></a>

## UE::Cameras::FCameraNodeShakeResult::FCameraNodeShakeResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ShakeCameraNode.h, строка 67 · function

```
UE::Cameras::FCameraNodeShakeResult::FCameraNodeShakeResult(FCameraNodeEvaluationResult & InShakenResult)
```

AST · строки 67–69

```
68 Инициализирует — : ShakenResult(InShakenResult)
69 Пустое тело функции.
```

<a id="sym-107713"></a>

## UE::Cameras::FCameraNodeShakeResult::ApplyDelta

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ShakeCameraNode.h, строка 90 · prototype

```
void UE::Cameras::FCameraNodeShakeResult::ApplyDelta(const FCameraNodeShakeParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104725)

Комментарий исходника

```
Apply the delta values to the shaken result.
```

<a id="sym-107714"></a>

## UE::Cameras::FShakeCameraNodeEvaluator::ShakeResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ShakeCameraNode.h, строка 107 · prototype

```
void UE::Cameras::FShakeCameraNodeEvaluator::ShakeResult(const FCameraNodeShakeParams & Params,FCameraNodeShakeResult & OutResult)
```

Комментарий исходника

```
Applies the shake to the given result.
```

<a id="sym-107715"></a>

## UE::Cameras::FShakeCameraNodeEvaluator::RestartShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ShakeCameraNode.h, строка 110 · prototype

```
void UE::Cameras::FShakeCameraNodeEvaluator::RestartShake(const FCameraNodeShakeRestartParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104727)

Комментарий исходника

```
Restart a running camera shake.
```

<a id="sym-107716"></a>

## UE::Cameras::FShakeCameraNodeEvaluator::OnShakeResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ShakeCameraNode.h, строка 115 · function

```
void UE::Cameras::FShakeCameraNodeEvaluator::OnShakeResult(const FCameraNodeShakeParams & Params,FCameraNodeShakeResult & OutResult)
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-107717"></a>

## UE::Cameras::FShakeCameraNodeEvaluator::OnSetShakeScale

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ShakeCameraNode.h, строка 118 · function

```
void UE::Cameras::FShakeCameraNodeEvaluator::OnSetShakeScale(float InShakeScale)
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-107718"></a>

## UE::Cameras::FShakeCameraNodeEvaluator::OnRestartShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/ShakeCameraNode.h, строка 121 · function

```
void UE::Cameras::FShakeCameraNodeEvaluator::OnRestartShake(const FCameraNodeShakeRestartParams & Params)
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-107719"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::Push

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/TransientBlendStackCameraNode.h, строка 64 · prototype

```
FBlendStackEntryID UE::Cameras::FTransientBlendStackCameraNodeEvaluator::Push(const FBlendStackCameraPushParams & Params)
```

Комментарий исходника

```
Push a new camera rig onto the blend stack.
```

<a id="sym-107720"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::Freeze

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/TransientBlendStackCameraNode.h, строка 67 · prototype

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::Freeze(const FBlendStackCameraFreezeParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104731)

Комментарий исходника

```
Freeze a camera rig.
```

<a id="sym-107721"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::FreezeAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/TransientBlendStackCameraNode.h, строка 70 · prototype

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::FreezeAll(TSharedPtr<const FCameraEvaluationContext> EvaluationContext)
```

[Разбор связанной реализации](symbols-0105.md#sym-104732)

Комментарий исходника

```
Freeze all camera rigs that belong to a given evaluation context.
```

<a id="sym-107722"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::GetBlendedParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/TransientBlendStackCameraNode.h, строка 73 · function

```
const FCameraVariableTable & UE::Cameras::FTransientBlendStackCameraNodeEvaluator::GetBlendedParameters() const
```

Границы Ctags · строки 73–73

```
73 Возвращает PreBlendVariableTable
```

<a id="sym-107723"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::GetActiveCameraRigActionScope

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/TransientBlendStackCameraNode.h, строка 76 · prototype

```
TSharedPtr<FCameraActionScope> UE::Cameras::FTransientBlendStackCameraNodeEvaluator::GetActiveCameraRigActionScope(bool bCreateIfNeeded=false)
```

[Разбор связанной реализации](symbols-0105.md#sym-104733)

Комментарий исходника

```
Gets the active camera rig's action scope, optionally creating one if needed.
```

<a id="sym-107724"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/TransientBlendStackCameraNode.h, строка 81 · prototype

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104734)

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-107725"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/TransientBlendStackCameraNode.h, строка 82 · prototype

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104735)

<a id="sym-107726"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/TransientBlendStackCameraNode.h, строка 83 · prototype

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104743)

<a id="sym-107727"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/TransientBlendStackCameraNode.h, строка 84 · prototype

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnAddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0105.md#sym-104744)

<a id="sym-107728"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/TransientBlendStackCameraNode.h, строка 87 · prototype

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0105.md#sym-104748)

<a id="sym-107729"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnEntryReinitialized

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/TransientBlendStackCameraNode.h, строка 92 · prototype

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnEntryReinitialized(int32 EntryIndex)
```

[Разбор связанной реализации](symbols-0105.md#sym-104750)

Комментарий исходника

```
FBlendStackCameraNodeEvaluator interface.
```

<a id="sym-107730"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalPreBlendPrepare

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/TransientBlendStackCameraNode.h, строка 98 · prototype

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalPreBlendPrepare(TArrayView<FResolvedEntry> ResolvedEntries,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104736)

Комментарий исходника

```
Update methods.
```

<a id="sym-107731"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalPreBlendExecute

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/TransientBlendStackCameraNode.h, строка 99 · prototype

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalPreBlendExecute(TArrayView<FResolvedEntry> ResolvedEntries,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104738)

<a id="sym-107732"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/TransientBlendStackCameraNode.h, строка 100 · prototype

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalUpdate(TArrayView<FResolvedEntry> ResolvedEntries,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104740)

<a id="sym-107733"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalPostBlendExecute

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/TransientBlendStackCameraNode.h, строка 101 · prototype

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalPostBlendExecute(TArrayView<FResolvedEntry> ResolvedEntries,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104741)

<a id="sym-107734"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalRunFinished

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/TransientBlendStackCameraNode.h, строка 102 · prototype

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalRunFinished(FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104742)

<a id="sym-107735"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::FindTransition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/TransientBlendStackCameraNode.h, строка 104 · prototype

```
const UCameraRigTransition * UE::Cameras::FTransientBlendStackCameraNodeEvaluator::FindTransition(const FBlendStackCameraPushParams & Params) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104745)

<a id="sym-107736"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::PushNewEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/TransientBlendStackCameraNode.h, строка 106 · prototype

```
FBlendStackEntryID UE::Cameras::FTransientBlendStackCameraNodeEvaluator::PushNewEntry(const FBlendStackCameraPushParams & Params,const UCameraRigTransition * Transition)
```

[Разбор связанной реализации](symbols-0105.md#sym-104729)

<a id="sym-107737"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::PushMergedEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/TransientBlendStackCameraNode.h, строка 107 · prototype

```
FBlendStackEntryID UE::Cameras::FTransientBlendStackCameraNodeEvaluator::PushMergedEntry(const FBlendStackCameraPushParams & Params,const UCameraRigTransition * Transition)
```

[Разбор связанной реализации](symbols-0105.md#sym-104730)

<a id="sym-107738"></a>

## FCameraRotatorCurve::GetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Curves/CameraRotatorCurve.h, строка 20 · prototype

```
UE_API FRotator FCameraRotatorCurve::GetValue(float InTime) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104751)

<a id="sym-107739"></a>

## FCameraRotatorCurve::HasAnyData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Curves/CameraRotatorCurve.h, строка 21 · prototype

```
UE_API bool FCameraRotatorCurve::HasAnyData() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104752)

<a id="sym-107740"></a>

## FCameraSingleCurve::GetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Curves/CameraSingleCurve.h, строка 20 · prototype

```
UE_API float FCameraSingleCurve::GetValue(float InTime) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104753)

<a id="sym-107741"></a>

## FCameraSingleCurve::HasAnyData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Curves/CameraSingleCurve.h, строка 21 · prototype

```
UE_API bool FCameraSingleCurve::HasAnyData() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104754)

<a id="sym-107742"></a>

## FCameraVectorCurve::GetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Curves/CameraVectorCurve.h, строка 20 · prototype

```
UE_API FVector FCameraVectorCurve::GetValue(float InTime) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104755)

<a id="sym-107743"></a>

## FCameraVectorCurve::HasAnyData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Curves/CameraVectorCurve.h, строка 21 · prototype

```
UE_API bool FCameraVectorCurve::HasAnyData() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104756)

<a id="sym-107744"></a>

## UE::Cameras::FBlendStacksCameraDebugBlock::FBlendStacksCameraDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/BlendStacksCameraDebugBlock.h, строка 23 · prototype

```
UE::Cameras::FBlendStacksCameraDebugBlock::FBlendStacksCameraDebugBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-107745"></a>

## UE::Cameras::FBlendStacksCameraDebugBlock::AddBlendStack

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/BlendStacksCameraDebugBlock.h, строка 29 · prototype

```
void UE::Cameras::FBlendStacksCameraDebugBlock::AddBlendStack(const FString & InBlendStackName,FBlendStackCameraDebugBlock * InDebugBlock)
```

[Разбор связанной реализации](symbols-0105.md#sym-104758)

Комментарий исходника

```
Adds the given blend stack block as a child, which will be rendered with the given title.
The blend stack block can be obtained from the blend stack evaluator.
```

<a id="sym-107746"></a>

## UE::Cameras::FBlendStacksCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/BlendStacksCameraDebugBlock.h, строка 33 · prototype

```
void UE::Cameras::FBlendStacksCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0105.md#sym-104759)

<a id="sym-107747"></a>

## UE::Cameras::FBlendStacksCameraDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/BlendStacksCameraDebugBlock.h, строка 34 · prototype

```
void UE::Cameras::FBlendStacksCameraDebugBlock::OnSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104760)

<a id="sym-107748"></a>

## UE::Cameras::FCameraDebugBlockDrawParams::IsCategoryActive

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlock.h, строка 27 · prototype

```
bool UE::Cameras::FCameraDebugBlockDrawParams::IsCategoryActive(const FString & InCategory) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104761)

<a id="sym-107749"></a>

## UE::Cameras::FCameraDebugBlockField::~FCameraDebugBlockField

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlock.h, строка 36 · prototype

```
UE::Cameras::FCameraDebugBlockField::~FCameraDebugBlockField()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-107750"></a>

## UE::Cameras::FCameraDebugBlockField::SerializeField

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlock.h, строка 37 · prototype

```
void UE::Cameras::FCameraDebugBlockField::SerializeField(FCameraDebugBlock * This,FArchive & Ar)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-107751"></a>

## UE::Cameras::TCameraDebugBlockField::TCameraDebugBlockField

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlock.h, строка 50 · function

```
UE::Cameras::TCameraDebugBlockField::TCameraDebugBlockField(const FName & InName,uint16 InOffset)
```

AST · строки 50–54

```
52 Записывает в FieldName значение InName
53 Записывает в FieldOffset значение InOffset
```

<a id="sym-107752"></a>

## UE::Cameras::TCameraDebugBlockField::SerializeField

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlock.h, строка 56 · function

```
void UE::Cameras::TCameraDebugBlockField::SerializeField(FCameraDebugBlock * This,FArchive & Ar)
```

AST · строки 56–60

```
58 Объявляет — FieldType* Value = reinterpret_cast<FieldType*>(reinterpret_cast<uint8*>(This) + FieldOffset);
59 Операция — Ar << (*Value)
```

<a id="sym-107753"></a>

## UE::Cameras::FCameraDebugBlock::~FCameraDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlock.h, строка 74 · prototype

```
UE::Cameras::FCameraDebugBlock::~FCameraDebugBlock()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-107754"></a>

## UE::Cameras::FCameraDebugBlock::Attach

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlock.h, строка 77 · prototype

```
void UE::Cameras::FCameraDebugBlock::Attach(FCameraDebugBlock * InAttachment)
```

Комментарий исходника

```
Attaches a block to this block.
```

<a id="sym-107755"></a>

## UE::Cameras::FCameraDebugBlock::GetAttachments

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlock.h, строка 79 · function

```
TArrayView<FCameraDebugBlock * > UE::Cameras::FCameraDebugBlock::GetAttachments()
```

AST · строки 79–79

```
79 Возвращает Attachments
```

<a id="sym-107756"></a>

## UE::Cameras::FCameraDebugBlock::AddChild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlock.h, строка 82 · prototype

```
void UE::Cameras::FCameraDebugBlock::AddChild(FCameraDebugBlock * InChild)
```

[Разбор связанной реализации](symbols-0105.md#sym-104763)

Комментарий исходника

```
Adds a child block to this block.
```

<a id="sym-107757"></a>

## UE::Cameras::FCameraDebugBlock::GetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlock.h, строка 84 · function

```
TArrayView<FCameraDebugBlock * > UE::Cameras::FCameraDebugBlock::GetChildren()
```

AST · строки 84–84

```
84 Возвращает Children
```

<a id="sym-107758"></a>

## UE::Cameras::FCameraDebugBlock::DebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlock.h, строка 87 · prototype

```
void UE::Cameras::FCameraDebugBlock::DebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0105.md#sym-104764)

Комментарий исходника

```
Called to let this block display its information on screen.
```

<a id="sym-107759"></a>

## UE::Cameras::FCameraDebugBlock::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlock.h, строка 90 · prototype

```
void UE::Cameras::FCameraDebugBlock::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104765)

Комментарий исходника

```
Serializes this debug block into a buffer, for recording/replaying purposes.
```

<a id="sym-107760"></a>

## UE::Cameras::FCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlock.h, строка 95 · function

```
void UE::Cameras::FCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-107761"></a>

## UE::Cameras::FCameraDebugBlock::OnPostDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlock.h, строка 97 · function

```
void UE::Cameras::FCameraDebugBlock::OnPostDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-107762"></a>

## UE::Cameras::FCameraDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlock.h, строка 100 · function

```
void UE::Cameras::FCameraDebugBlock::OnSerialize(FArchive & Ar)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-107763"></a>

## UE::Cameras::FCameraDebugBlock::CreateField

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlock.h, строка 107 · function

```
TCameraDebugBlockField<FieldType> UE::Cameras::FCameraDebugBlock::CreateField(const FName & FieldName,uint16 FieldOffset)
```

AST · строки 107–110

```
109 Возвращает TCameraDebugBlockField<FieldType>{ FieldName, FieldOffset }
```

<a id="sym-107764"></a>

## UE::Cameras::FCameraDebugBlock::RegisterField

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlock.h, строка 112 · function

```
int32 UE::Cameras::FCameraDebugBlock::RegisterField(FCameraDebugBlockField * InField,FStaticFieldArray & InStaticFields)
```

AST · строки 112–116

```
114 Вызывает InStaticFields.Add(InField)
115 Возвращает InStaticFields.Num() - 1
```

<a id="sym-107765"></a>

## UE::Cameras::ENUM_CLASS_FLAGS

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlockBuilder.h, строка 27 · prototype

```
UE::Cameras::ENUM_CLASS_FLAGS(ECameraDebugBlockBuildVisitFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-107766"></a>

## UE::Cameras::FCameraDebugBlockBuilder::FCameraDebugBlockBuilder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlockBuilder.h, строка 37 · prototype

```
UE::Cameras::FCameraDebugBlockBuilder::FCameraDebugBlockBuilder(FCameraDebugBlockStorage & InStorage,FRootCameraDebugBlock & InRootBlock)
```

[Разбор связанной реализации](symbols-0105.md#sym-104766)

Комментарий исходника

```
Creates a new builder structure.
```

<a id="sym-107767"></a>

## UE::Cameras::FCameraDebugBlockBuilder::GetStorage

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlockBuilder.h, строка 40 · function

```
FCameraDebugBlockStorage & UE::Cameras::FCameraDebugBlockBuilder::GetStorage() const
```

Границы Ctags · строки 40–40

```
40 Возвращает Storage
```

<a id="sym-107768"></a>

## UE::Cameras::FCameraDebugBlockBuilder::GetRootDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlockBuilder.h, строка 43 · function

```
FRootCameraDebugBlock & UE::Cameras::FCameraDebugBlockBuilder::GetRootDebugBlock() const
```

Границы Ctags · строки 43–43

```
43 Возвращает RootBlock
```

<a id="sym-107769"></a>

## UE::Cameras::FCameraDebugBlockBuilder::GetParentDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlockBuilder.h, строка 46 · function

```
FCameraDebugBlock & UE::Cameras::FCameraDebugBlockBuilder::GetParentDebugBlock() const
```

Границы Ctags · строки 46–46

```
46 Возвращает *CurrentHierarchy.Last()
```

<a id="sym-107770"></a>

## UE::Cameras::FCameraDebugBlockBuilder::BuildDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlockBuilder.h, строка 53 · function

```
BlockType & UE::Cameras::FCameraDebugBlockBuilder::BuildDebugBlock(ArgTypes &&...InArgs)
```

Границы Ctags · строки 53–56

```
55 Возвращает *Storage.BuildDebugBlock<BlockType>(Forward<ArgTypes>(InArgs)...)
```

<a id="sym-107771"></a>

## UE::Cameras::FCameraDebugBlockBuilder::AttachDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlockBuilder.h, строка 66 · function

```
BlockType & UE::Cameras::FCameraDebugBlockBuilder::AttachDebugBlock(ArgTypes &&...InArgs)
```

Границы Ctags · строки 66–71

```
68 Объявляет — BlockType* NewBlock = Storage.BuildDebugBlock<BlockType>(Forward<ArgTypes>(InArgs)...);
69 Вызывает OnAttachDebugBlock(NewBlock)
70 Возвращает *NewBlock
```

<a id="sym-107772"></a>

## UE::Cameras::FCameraDebugBlockBuilder::StartChildDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlockBuilder.h, строка 79 · function

```
BlockType & UE::Cameras::FCameraDebugBlockBuilder::StartChildDebugBlock(ArgTypes &&...InArgs)
```

Границы Ctags · строки 79–84

```
81 Объявляет — BlockType* NewBlock = Storage.BuildDebugBlock<BlockType>(Forward<ArgTypes>(InArgs)...);
82 Вызывает OnStartChildDebugBlock(NewBlock)
83 Возвращает *NewBlock
```

<a id="sym-107773"></a>

## UE::Cameras::FCameraDebugBlockBuilder::EndChildDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlockBuilder.h, строка 87 · prototype

```
void UE::Cameras::FCameraDebugBlockBuilder::EndChildDebugBlock()
```

[Разбор связанной реализации](symbols-0105.md#sym-104769)

Комментарий исходника

```
Ends the currently active debug drawing block.
```

<a id="sym-107774"></a>

## UE::Cameras::FCameraDebugBlockBuilder::GetHierarchyLevel

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlockBuilder.h, строка 90 · function

```
int32 UE::Cameras::FCameraDebugBlockBuilder::GetHierarchyLevel() const
```

Возвращает результат CurrentHierarchy.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает CurrentHierarchy.Num()
```

<a id="sym-107775"></a>

## UE::Cameras::FCameraDebugBlockBuilder::SkipChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlockBuilder.h, строка 98 · prototype

```
void UE::Cameras::FCameraDebugBlockBuilder::SkipChildren()
```

[Разбор связанной реализации](symbols-0105.md#sym-104770)

Комментарий исходника

```
Don't visit children node evaluators when building the hierarchy of debug blocks.

This implies that a node evaluator will visit its children "manually", otherwise these
children node evaluators won't have any debugging information available.
```

<a id="sym-107776"></a>

## UE::Cameras::FCameraDebugBlockBuilder::GetVisitFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlockBuilder.h, строка 100 · function

```
ECameraDebugBlockBuildVisitFlags UE::Cameras::FCameraDebugBlockBuilder::GetVisitFlags() const
```

AST · строки 100–100

```
100 Возвращает VisitFlags
```

<a id="sym-107777"></a>

## UE::Cameras::FCameraDebugBlockBuilder::ResetVisitFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlockBuilder.h, строка 102 · prototype

```
void UE::Cameras::FCameraDebugBlockBuilder::ResetVisitFlags()
```

[Разбор связанной реализации](symbols-0105.md#sym-104771)

Комментарий исходника

```
Resets visiting flags.
```

<a id="sym-107778"></a>

## UE::Cameras::FCameraDebugBlockBuilder::StartParentDebugBlockOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlockBuilder.h, строка 105 · prototype

```
void UE::Cameras::FCameraDebugBlockBuilder::StartParentDebugBlockOverride(FCameraDebugBlock & InNewParent)
```

[Разбор связанной реализации](symbols-0105.md#sym-104772)

Комментарий исходника

```
Temporarily overrides the attachment/children to work on the new parent.
```

<a id="sym-107779"></a>

## UE::Cameras::FCameraDebugBlockBuilder::EndParentDebugBlockOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlockBuilder.h, строка 107 · prototype

```
void UE::Cameras::FCameraDebugBlockBuilder::EndParentDebugBlockOverride()
```

[Разбор связанной реализации](symbols-0105.md#sym-104773)

Комментарий исходника

```
Ends a temporary attachment/children override.
```

<a id="sym-107780"></a>

## UE::Cameras::FCameraDebugBlockBuilder::OnAttachDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlockBuilder.h, строка 111 · prototype

```
void UE::Cameras::FCameraDebugBlockBuilder::OnAttachDebugBlock(FCameraDebugBlock * InNewBlock)
```

[Разбор связанной реализации](symbols-0105.md#sym-104767)

<a id="sym-107781"></a>

## UE::Cameras::FCameraDebugBlockBuilder::OnStartChildDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlockBuilder.h, строка 112 · prototype

```
void UE::Cameras::FCameraDebugBlockBuilder::OnStartChildDebugBlock(FCameraDebugBlock * InNewBlock)
```

[Разбор связанной реализации](symbols-0105.md#sym-104768)

<a id="sym-107782"></a>

## UE::Cameras::FCameraDebugBlockStorage::DestroyDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlockStorage.h, строка 25 · prototype

```
void UE::Cameras::FCameraDebugBlockStorage::DestroyDebugBlocks(bool bFreeAllocations=false)
```

[Разбор связанной реализации](symbols-0105.md#sym-104774)

Комментарий исходника

```
Destroy any allocated debug blocks.
```

<a id="sym-107783"></a>

## UE::Cameras::FCameraDebugBlockStorage::BuildDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlockStorage.h, строка 29 · prototype

```
BlockType * UE::Cameras::FCameraDebugBlockStorage::BuildDebugBlock(ArgTypes &&...InArgs)
```

[Разбор связанной реализации](symbols-0108.md#sym-107785)

Комментарий исходника

```
Build a new debug block inside this storage.
```

<a id="sym-107784"></a>

## UE::Cameras::FCameraDebugBlockStorage::BuildDebugBlockUninitialized

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlockStorage.h, строка 34 · function

```
void * UE::Cameras::FCameraDebugBlockStorage::BuildDebugBlockUninitialized(uint32 Sizeof,uint32 Alignof)
```

Возвращает результат BuildObjectUninitialized с аргументами Sizeof, Alignof. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает BuildObjectUninitialized(Sizeof, Alignof)
```

<a id="sym-107785"></a>

## UE::Cameras::FCameraDebugBlockStorage::BuildDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugBlockStorage.h, строка 41 · function

```
BlockType * UE::Cameras::FCameraDebugBlockStorage::BuildDebugBlock(ArgTypes &&...InArgs)
```

AST · строки 41–44

```
43 Возвращает Super::BuildObject<BlockType>(Forward<ArgTypes>(InArgs)...)
```

<a id="sym-107786"></a>

## UE::Cameras::FCameraDebugClockDrawParams::FCameraDebugClockDrawParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugClock.h, строка 28 · prototype

```
UE::Cameras::FCameraDebugClockDrawParams::FCameraDebugClockDrawParams()
```

[Разбор связанной реализации](symbols-0105.md#sym-104775)

<a id="sym-107787"></a>

## UE::Cameras::Internal::FCameraDebugClockRenderer::FCameraDebugClockRenderer

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugClock.h, строка 55 · prototype

```
UE::Cameras::Internal::FCameraDebugClockRenderer::FCameraDebugClockRenderer(FCanvas * InCanvas,const FCameraDebugClockDrawParams & InDrawParams)
```

[Разбор связанной реализации](symbols-0105.md#sym-104776)

<a id="sym-107788"></a>

## UE::Cameras::Internal::FCameraDebugClockRenderer::DrawVectorClock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugClock.h, строка 57 · prototype

```
void UE::Cameras::Internal::FCameraDebugClockRenderer::DrawVectorClock(const FVector2d & Value,double MaxLength) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104777)

<a id="sym-107789"></a>

## UE::Cameras::Internal::FCameraDebugClockRenderer::DrawAngleClock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugClock.h, строка 58 · prototype

```
void UE::Cameras::Internal::FCameraDebugClockRenderer::DrawAngleClock(double Angle) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104778)

<a id="sym-107790"></a>

## UE::Cameras::Internal::FCameraDebugClockRenderer::DrawFrame

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugClock.h, строка 62 · prototype

```
void UE::Cameras::Internal::FCameraDebugClockRenderer::DrawFrame() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104779)

<a id="sym-107791"></a>

## UE::Cameras::Internal::FCameraDebugClockRenderer::DrawCurrentValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugClock.h, строка 63 · prototype

```
void UE::Cameras::Internal::FCameraDebugClockRenderer::DrawCurrentValue(const FText & CurrentValueStr) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104780)

<a id="sym-107792"></a>

## UE::Cameras::Internal::FCameraDebugClockRenderer::GetClockFaceParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugClock.h, строка 64 · prototype

```
void UE::Cameras::Internal::FCameraDebugClockRenderer::GetClockFaceParams(FVector2f & OutClockCenter,double & OutClockRadius) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104781)

<a id="sym-107793"></a>

## UE::Cameras::FCameraDebugClock::Update

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugClock.h, строка 86 · prototype

```
UE_API void UE::Cameras::FCameraDebugClock::Update(double InAngle)
```

[Разбор связанной реализации](symbols-0105.md#sym-104782)

Комментарий исходника

```
Update the clock with the given angle. The clock's arrow will reach the
edge of the clock face and oriented according to this angle, relative to
the direction pointing straight upwards on the screen.
```

<a id="sym-107794"></a>

## UE::Cameras::FCameraDebugClock::Update

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugClock.h, строка 93 · prototype

```
UE_API void UE::Cameras::FCameraDebugClock::Update(const FVector2d & InValue)
```

[Разбор связанной реализации](symbols-0105.md#sym-104783)

Комментарий исходника

```
Update the clock with the given 2D vector. The clock's arrow will represent
this vector, relative to the direction pointing straight updwards on the
screen.
```

<a id="sym-107795"></a>

## UE::Cameras::FCameraDebugClock::Draw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugClock.h, строка 98 · prototype

```
UE_API void UE::Cameras::FCameraDebugClock::Draw(FCanvas * Canvas,const FCameraDebugClockDrawParams & DrawParams)
```

[Разбор связанной реализации](symbols-0105.md#sym-104784)

Комментарий исходника

```
Draw the debug clock onto the given canvas.
```

<a id="sym-107796"></a>

## UE::Cameras::FCameraDebugClock::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugClock.h, строка 102 · prototype

```
UE_API void UE::Cameras::FCameraDebugClock::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104785)

<a id="sym-107797"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugClock.h, строка 104 · function

```
FCameraDebugClock & UE::Cameras::operator <<(FArchive & Ar,FCameraDebugClock & This)
```

Границы Ctags · строки 104–108

```
106 Вызывает This.Serialize(Ar)
107 Возвращает This
```

<a id="sym-107798"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugClock.h, строка 128 · function

```
FCameraDebugClock::FVectorValue & UE::Cameras::operator <<(FArchive & Ar,FCameraDebugClock::FVectorValue & This)
```

Границы Ctags · строки 128–133

```
130 Операция — Ar << This.Vector
131 Операция — Ar << This.CurrentMaxLength
132 Возвращает This
```

<a id="sym-107799"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugClock.h, строка 135 · function

```
FCameraDebugClock::FAngleValue & UE::Cameras::operator <<(FArchive & Ar,FCameraDebugClock::FAngleValue & This)
```

Границы Ctags · строки 135–139

```
137 Операция — Ar << This.Angle
138 Возвращает This
```

<a id="sym-107800"></a>

## UE::Cameras::FCameraDebugColors::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugColors.h, строка 45 · prototype

```
const FCameraDebugColors & UE::Cameras::FCameraDebugColors::Get()
```

[Разбор связанной реализации](symbols-0105.md#sym-104786)

Комментарий исходника

```
Gets the current color scheme.
```

<a id="sym-107801"></a>

## UE::Cameras::FCameraDebugColors::GetFColorByName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugColors.h, строка 48 · prototype

```
TOptional<FColor> UE::Cameras::FCameraDebugColors::GetFColorByName(const FString & InColorName)
```

[Разбор связанной реализации](symbols-0105.md#sym-104793)

Комментарий исходника

```
Gets a specific color by name on the current scheme.
```

<a id="sym-107802"></a>

## UE::Cameras::FCameraDebugColors::GetName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugColors.h, строка 51 · prototype

```
const FString & UE::Cameras::FCameraDebugColors::GetName()
```

[Разбор связанной реализации](symbols-0105.md#sym-104787)

Комментарий исходника

```
Gets the current color scheme name.
```

<a id="sym-107803"></a>

## UE::Cameras::FCameraDebugColors::Set

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugColors.h, строка 53 · prototype

```
void UE::Cameras::FCameraDebugColors::Set(const FString & InColorSchemeName)
```

[Разбор связанной реализации](symbols-0105.md#sym-104788)

Комментарий исходника

```
Sets the current color scheme.
```

<a id="sym-107804"></a>

## UE::Cameras::FCameraDebugColors::Set

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugColors.h, строка 55 · prototype

```
void UE::Cameras::FCameraDebugColors::Set(const FCameraDebugColors & InColorScheme)
```

[Разбор связанной реализации](symbols-0105.md#sym-104789)

Комментарий исходника

```
Sets the current color scheme.
```

<a id="sym-107805"></a>

## UE::Cameras::FCameraDebugColors::RegisterColorScheme

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugColors.h, строка 58 · prototype

```
void UE::Cameras::FCameraDebugColors::RegisterColorScheme(const FString & InColorSchemeName,const FCameraDebugColors & InColorScheme)
```

[Разбор связанной реализации](symbols-0105.md#sym-104790)

Комментарий исходника

```
Registers a new color scheme.
```

<a id="sym-107806"></a>

## UE::Cameras::FCameraDebugColors::GetColorSchemeNames

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugColors.h, строка 60 · prototype

```
void UE::Cameras::FCameraDebugColors::GetColorSchemeNames(TArray<FString> & OutColorSchemeNames)
```

[Разбор связанной реализации](symbols-0105.md#sym-104791)

Комментарий исходника

```
Gets all registered color scheme names.
```

<a id="sym-107807"></a>

## UE::Cameras::FCameraDebugColors::RegisterBuiltinColorSchemes

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugColors.h, строка 65 · prototype

```
void UE::Cameras::FCameraDebugColors::RegisterBuiltinColorSchemes()
```

[Разбор связанной реализации](symbols-0105.md#sym-104794)

Комментарий исходника

```
Internal API.
```

<a id="sym-107808"></a>

## UE::Cameras::FCameraDebugColors::UpdateColorMap

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugColors.h, строка 69 · prototype

```
void UE::Cameras::FCameraDebugColors::UpdateColorMap(const FCameraDebugColors & Instance)
```

[Разбор связанной реализации](symbols-0105.md#sym-104792)

<a id="sym-107809"></a>

## UE::Cameras::LerpLinearColorUsingHSV

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugColors.h, строка 80 · prototype

```
FLinearColor UE::Cameras::LerpLinearColorUsingHSV(const FLinearColor & Start,const FLinearColor & End,int32 Increment,int32 TotalIncrements)
```

[Разбор связанной реализации](symbols-0105.md#sym-104795)

<a id="sym-107810"></a>

## UE::Cameras::FCameraDebugGraphDrawParams::GetDefaultMaxHistoryTime

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 28 · prototype

```
float UE::Cameras::FCameraDebugGraphDrawParams::GetDefaultMaxHistoryTime()
```

[Разбор связанной реализации](symbols-0105.md#sym-104797)

Комментарий исходника

```
Gets the default maximum time shown on the graph.
```

<a id="sym-107811"></a>

## UE::Cameras::FCameraDebugGraphDrawParams::FCameraDebugGraphDrawParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 30 · prototype

```
UE::Cameras::FCameraDebugGraphDrawParams::FCameraDebugGraphDrawParams()
```

[Разбор связанной реализации](symbols-0105.md#sym-104796)

<a id="sym-107812"></a>

## UE::Cameras::FCameraDebugGraphDrawParams::SetupDefaultLineColors

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 51 · prototype

```
void UE::Cameras::FCameraDebugGraphDrawParams::SetupDefaultLineColors()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0108.md#sym-107813) · [вариант 2](symbols-0108.md#sym-107814) · [вариант 3](symbols-0108.md#sym-107815)

Комментарий исходника

```
Setup line colors using the active color scheme.
```

<a id="sym-107813"></a>

## UE::Cameras::FCameraDebugGraphDrawParams::SetupDefaultLineColors

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 55 · function

```
void UE::Cameras::FCameraDebugGraphDrawParams::SetupDefaultLineColors()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_GAMEPLAY_CAMERAS_DEBUG
```

AST · строки 55–63

```
57 Объявляет — const FCameraDebugColors& ColorScheme = FCameraDebugColors::Get();
58 Вызывает GraphLineColors.Reset()
59 Вызывает GraphLineColors.Add(ColorScheme.Error)
60 Вызывает GraphLineColors.Add(ColorScheme.Good)
61 Вызывает GraphLineColors.Add(ColorScheme.Notice)
62 Вызывает GraphLineColors.Add(ColorScheme.Notice2)
```

<a id="sym-107814"></a>

## UE::Cameras::FCameraDebugGraphDrawParams::SetupDefaultLineColors

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 66 · function

```
void UE::Cameras::FCameraDebugGraphDrawParams::SetupDefaultLineColors()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_GAMEPLAY_CAMERAS_DEBUG
```

Границы Ctags · строки 66–72

```
68 Объявляет — const FCameraDebugColors& ColorScheme = FCameraDebugColors::Get();
69 Вызывает GraphLineColors.Reset()
70 Вызывает GraphLineColors.Add(ColorScheme.Good)
71 Вызывает GraphLineColors.Add(ColorScheme.Notice)
```

<a id="sym-107815"></a>

## UE::Cameras::FCameraDebugGraphDrawParams::SetupDefaultLineColors

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 75 · function

```
void UE::Cameras::FCameraDebugGraphDrawParams::SetupDefaultLineColors()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_GAMEPLAY_CAMERAS_DEBUG
```

Границы Ctags · строки 75–80

```
77 Объявляет — const FCameraDebugColors& ColorScheme = FCameraDebugColors::Get();
78 Вызывает GraphLineColors.Reset()
79 Вызывает GraphLineColors.Add(ColorScheme.Notice)
```

<a id="sym-107816"></a>

## UE::Cameras::Internal::FCameraDebugGraphRenderer::FCameraDebugGraphRenderer

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 96 · prototype

```
UE::Cameras::Internal::FCameraDebugGraphRenderer::FCameraDebugGraphRenderer(FCanvas * InCanvas,const FCameraDebugGraphDrawParams & InDrawParams)
```

[Разбор связанной реализации](symbols-0105.md#sym-104798)

<a id="sym-107817"></a>

## UE::Cameras::Internal::FCameraDebugGraphRenderer::DrawEmptyFrame

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 98 · prototype

```
void UE::Cameras::Internal::FCameraDebugGraphRenderer::DrawEmptyFrame() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104799)

<a id="sym-107818"></a>

## UE::Cameras::Internal::FCameraDebugGraphRenderer::DrawFrame

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 99 · prototype

```
void UE::Cameras::Internal::FCameraDebugGraphRenderer::DrawFrame(TArrayView<float> CurrentValues) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104800)

<a id="sym-107819"></a>

## UE::Cameras::Internal::FCameraDebugGraphRenderer::DrawGraphLine

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 100 · prototype

```
void UE::Cameras::Internal::FCameraDebugGraphRenderer::DrawGraphLine(const FLineDrawParams & LineDrawParams,TStridedView<float> Times,TStridedView<float> Values) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104802)

<a id="sym-107820"></a>

## UE::Cameras::Internal::FCameraDebugGraphRenderer::DrawFrameImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 104 · prototype

```
void UE::Cameras::Internal::FCameraDebugGraphRenderer::DrawFrameImpl() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104801)

<a id="sym-107821"></a>

## UE::Cameras::TCameraDebugGraphEntry::TCameraDebugGraphEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 126 · prototype

```
UE::Cameras::TCameraDebugGraphEntry::TCameraDebugGraphEntry()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-107822"></a>

## UE::Cameras::TCameraDebugGraphEntry::TCameraDebugGraphEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 129 · function

```
UE::Cameras::TCameraDebugGraphEntry::TCameraDebugGraphEntry(EForceInit)
```

AST · строки 129–136

```
130 Инициализирует — : Time(0)
132 Цикл — for (int32 Index = 0; Index < NumValues; ++Index)
134   Записывает в Values[Index] значение 0.f
```

<a id="sym-107823"></a>

## UE::Cameras::TCameraDebugGraphEntry::TCameraDebugGraphEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 140 · function

```
UE::Cameras::TCameraDebugGraphEntry::TCameraDebugGraphEntry(float InTime,float InFirstValue,InValueTypes...InOtherValues)
```

AST · строки 140–144

```
141 Инициализирует — : Time(InTime)
143 Вызывает SetValues<0u>(InFirstValue, InOtherValues...)
```

<a id="sym-107824"></a>

## UE::Cameras::TCameraDebugGraphEntry::SetValues

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 148 · function

```
void UE::Cameras::TCameraDebugGraphEntry::SetValues(float InFirstValue,InValueTypes...InOtherValues)
```

AST · строки 148–151

```
150 Вызывает SetValues<0u>(InFirstValue, InOtherValues...)
```

<a id="sym-107825"></a>

## UE::Cameras::TCameraDebugGraphEntry::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 155 · function

```
void UE::Cameras::TCameraDebugGraphEntry::Serialize(FArchive & Ar)
```

AST · строки 155–162

```
157 Операция — Ar << Time
158 Цикл — for (int32 Index = 0; Index < NumValues; ++Index)
160   Операция — Ar << Values[Index]
```

<a id="sym-107826"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 164 · function

```
TCameraDebugGraphEntry<NumValues> & UE::Cameras::operator <<(FArchive & Ar,TCameraDebugGraphEntry<NumValues> & This)
```

Границы Ctags · строки 164–168

```
166 Вызывает This.Serialize(Ar)
167 Возвращает This
```

<a id="sym-107827"></a>

## UE::Cameras::TCameraDebugGraphEntry::SetValues

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 173 · function

```
void UE::Cameras::TCameraDebugGraphEntry::SetValues(float InNextValue,InValueTypes...InOtherValues)
```

AST · строки 173–178

```
175 Операция — static_assert(InValueIndex < NumValues, "Incorrect number of values passed");
176 Записывает в Values[InValueIndex] значение InNextValue
177 Вызывает SetValues<InValueIndex + 1>(InOtherValues...)
```

<a id="sym-107828"></a>

## UE::Cameras::TCameraDebugGraphEntry::SetValues

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 181 · function

```
void UE::Cameras::TCameraDebugGraphEntry::SetValues()
```

AST · строки 181–184

```
183 Операция — static_assert(InEndIndex == NumValues, "Incorrect number of values passed");
```

<a id="sym-107829"></a>

## UE::Cameras::TCameraDebugGraph::TCameraDebugGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 200 · function

```
UE::Cameras::TCameraDebugGraph::TCameraDebugGraph()
```

Передаёт управление Entries.Reserve с аргументами 20. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает Entries.Reserve(20)
```

<a id="sym-107830"></a>

## UE::Cameras::TCameraDebugGraph::Add

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 212 · function

```
void UE::Cameras::TCameraDebugGraph::Add(float InDeltaTime,InValueTypes...InValues)
```

AST · строки 212–216

```
214 Объявляет — const float Time = GetNewEntryTime(InDeltaTime);
215 Вызывает Add(FGraphEntry(Time, InValues...))
```

<a id="sym-107831"></a>

## UE::Cameras::TCameraDebugGraph::Draw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 221 · function

```
void UE::Cameras::TCameraDebugGraph::Draw(FCanvas * InCanvas,const FCameraDebugGraphDrawParams & InDrawParams)
```

AST · строки 221–256

```
223 Объявляет — using namespace Internal;
225 Вызывает Update(InDrawParams.HistoryTime)
227 Объявляет — FCameraDebugGraphRenderer Renderer(InCanvas, InDrawParams);
228 Если (Entries.IsEmpty())
230   Вызывает Renderer.DrawEmptyFrame()
232 Иначе
234   Вызывает Renderer.DrawFrame(MakeArrayView(Entries.Last().Values))
236   Объявляет — const int32 NumLineColors = InDrawParams.GraphLineColors.Num();
237   Объявляет — TStridedView<float> TimesView = MakeStridedView(Entries, &FGraphEntry::Time);
238   Объявляет — const int32 StrideBetweenValues = sizeof(float) + NumValues * sizeof(float);
239   Цикл — for (int32 Index = 0; Index < NumValues; ++Index)
241     Объявляет — const int32 LineColorIndex = Index % NumLineColors;
242     Объявляет — const FLinearColor& LineColor = InDrawParams.GraphLineColors[LineColorIndex];
243     Объявляет — TStridedView<float> ValuesView = MakeStridedView( StrideBetweenValues, reinterpret_cast<float*>( reinterpret_cast<uint8*>(&Entries[0]) + sizeof(float) + Index * sizeof(float)), Entries.Num());
249     Объявляет — FCameraDebugGraphRenderer::FLineDrawParams LineDrawParams;
250     Записывает в LineDrawParams.LineColor значение LineColor
251     Записывает в LineDrawParams.MinValue значение CurrentMinValue
252     Записывает в LineDrawParams.MaxValue значение CurrentMaxValue
253     Вызывает Renderer.DrawGraphLine(LineDrawParams, TimesView, ValuesView)
```

<a id="sym-107832"></a>

## UE::Cameras::TCameraDebugGraph::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 260 · function

```
void UE::Cameras::TCameraDebugGraph::Serialize(FArchive & Ar)
```

AST · строки 260–265

```
262 Операция — Ar << CurrentMinValue
263 Операция — Ar << CurrentMaxValue
264 Операция — Ar << Entries
```

<a id="sym-107833"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 267 · function

```
TCameraDebugGraph<NumValues> & UE::Cameras::operator <<(FArchive & Ar,TCameraDebugGraph<NumValues> & This)
```

Границы Ctags · строки 267–271

```
269 Вызывает This.Serialize(Ar)
270 Возвращает This
```

<a id="sym-107834"></a>

## UE::Cameras::TCameraDebugGraph::Add

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 275 · function

```
void UE::Cameras::TCameraDebugGraph::Add(const FGraphEntry & InEntry)
```

Передаёт управление Entries.Add с аргументами InEntry. Сам вызов записан как отдельная инструкция.

AST · строки 275–278

```
277 Вызывает Entries.Add(InEntry)
```

<a id="sym-107835"></a>

## UE::Cameras::TCameraDebugGraph::GetNewEntryTime

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 280 · function

```
float UE::Cameras::TCameraDebugGraph::GetNewEntryTime(float InDeltaTime) const
```

AST · строки 280–287

```
282 Если (!Entries.IsEmpty())
284   Возвращает Entries.Last().Time + InDeltaTime
286 Возвращает 0.f
```

<a id="sym-107836"></a>

## UE::Cameras::TCameraDebugGraph::Update

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugGraph.h, строка 289 · function

```
void UE::Cameras::TCameraDebugGraph::Update(float InMaxHistoryTime)
```

AST · строки 289–332

```
291 Объявляет — float MaxHistoryTime = InMaxHistoryTime;
292 Если (InMaxHistoryTime <= 0.f)
294   Записывает в MaxHistoryTime значение FCameraDebugGraphDrawParams::GetDefaultMaxHistoryTime()
297 Если (!Entries.IsEmpty())
299   Объявляет — int32 TrimBeforeIndex = 0;
300   Объявляет — const float NewestTime = Entries.Last().Time;
302   Записывает в CurrentMinValue значение TNumericLimits<float>::Max()
303   Записывает в CurrentMaxValue значение TNumericLimits<float>::Lowest()
305   Объявляет — float HistoryTime = 0.f;
306   Цикл — for (int32 EntryIndex = Entries.Num() - 1; EntryIndex >= 0; --EntryIndex)
308     Объявляет — const FGraphEntry& Entry = Entries[EntryIndex];
309     Цикл — for (int32 ValueIndex = 0; ValueIndex < NumValues; ++ValueIndex)
311       Записывает в CurrentMinValue значение FMath::Min(CurrentMinValue, Entry.Values[ValueIndex])
312       Записывает в CurrentMaxValue значение FMath::Max(CurrentMaxValue, Entry.Values[ValueIndex])
315     Если (NewestTime - Entry.Time >= MaxHistoryTime)
317       Записывает в TrimBeforeIndex значение EntryIndex
318       Выходит из ближайшего цикла или switch — break;
322   Если (TrimBeforeIndex > 0)
324     Вызывает Entries.RemoveAt(0, TrimBeforeIndex, EAllowShrinking::No)
327 Иначе
329   Записывает в CurrentMinValue значение 0.f
330   Записывает в CurrentMaxValue значение 0.f
```

<a id="sym-107837"></a>

## UE::Cameras::FCameraDebugRenderer::FCameraDebugRenderer

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 46 · prototype

```
UE::Cameras::FCameraDebugRenderer::FCameraDebugRenderer(UWorld * InWorld,UCanvas * InCanvasObject,bool bInIsExternalRendering=false)
```

[Разбор связанной реализации](symbols-0105.md#sym-104803)

Комментарий исходника

```
Creates a new debug renderer.
```

<a id="sym-107838"></a>

## UE::Cameras::FCameraDebugRenderer::FCameraDebugRenderer

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 48 · prototype

```
UE::Cameras::FCameraDebugRenderer::FCameraDebugRenderer(UWorld * InWorld,const FSceneView * InSceneView,FCanvas * InCanvas,bool bInIsExternalRendering=false)
```

[Разбор связанной реализации](symbols-0105.md#sym-104804)

Комментарий исходника

```
Creates a new debug renderer.
```

<a id="sym-107839"></a>

## UE::Cameras::FCameraDebugRenderer::~FCameraDebugRenderer

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 50 · prototype

```
UE::Cameras::FCameraDebugRenderer::~FCameraDebugRenderer()
```

[Разбор связанной реализации](symbols-0105.md#sym-104806)

Комментарий исходника

```
Destroys the debug renderer.
```

<a id="sym-107840"></a>

## UE::Cameras::FCameraDebugRenderer::IsExternalRendering

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 53 · function

```
bool UE::Cameras::FCameraDebugRenderer::IsExternalRendering() const
```

AST · строки 53–53

```
53 Возвращает bIsExternalRendering
```

<a id="sym-107841"></a>

## UE::Cameras::FCameraDebugRenderer::BeginDrawing

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 55 · prototype

```
void UE::Cameras::FCameraDebugRenderer::BeginDrawing()
```

[Разбор связанной реализации](symbols-0105.md#sym-104807)

<a id="sym-107842"></a>

## UE::Cameras::FCameraDebugRenderer::EndDrawing

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 56 · prototype

```
void UE::Cameras::FCameraDebugRenderer::EndDrawing()
```

[Разбор связанной реализации](symbols-0105.md#sym-104808)

<a id="sym-107843"></a>

## UE::Cameras::FCameraDebugRenderer::AddText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 59 · prototype

```
void UE::Cameras::FCameraDebugRenderer::AddText(const FString & InString)
```

[Разбор связанной реализации](symbols-0105.md#sym-104809)

Комментарий исходника

```
Adds text to the text wall.
```

<a id="sym-107844"></a>

## UE::Cameras::FCameraDebugRenderer::AddText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 60 · prototype

```
void UE::Cameras::FCameraDebugRenderer::AddText(const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-0105.md#sym-104810)

<a id="sym-107845"></a>

## UE::Cameras::FCameraDebugRenderer::NewLine

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 67 · prototype

```
bool UE::Cameras::FCameraDebugRenderer::NewLine(bool bSkipIfEmptyLine=false)
```

[Разбор связанной реализации](symbols-0105.md#sym-104813)

Комментарий исходника

```
Move to a new line on the text wall.

@return Whether a new line was added.
```

<a id="sym-107846"></a>

## UE::Cameras::FCameraDebugRenderer::GetTextColor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 70 · prototype

```
FColor UE::Cameras::FCameraDebugRenderer::GetTextColor() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104814)

Комментарий исходника

```
Gets the current text color.
```

<a id="sym-107847"></a>

## UE::Cameras::FCameraDebugRenderer::SetTextColor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 72 · prototype

```
FColor UE::Cameras::FCameraDebugRenderer::SetTextColor(const FColor & Color)
```

[Разбор связанной реализации](symbols-0105.md#sym-104815)

Комментарий исходника

```
Sets the text color for further calls. Returns the previous color.
```

<a id="sym-107848"></a>

## UE::Cameras::FCameraDebugRenderer::AddIndent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 75 · prototype

```
void UE::Cameras::FCameraDebugRenderer::AddIndent()
```

[Разбор связанной реализации](symbols-0105.md#sym-104818)

Комментарий исходника

```
Increases the indent of the next text wall entry. This will make a new line.
```

<a id="sym-107849"></a>

## UE::Cameras::FCameraDebugRenderer::RemoveIndent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 77 · prototype

```
void UE::Cameras::FCameraDebugRenderer::RemoveIndent()
```

[Разбор связанной реализации](symbols-0105.md#sym-104819)

Комментарий исходника

```
Decreases the indent of the next text wall entry. This will make a new line.
```

<a id="sym-107850"></a>

## UE::Cameras::FCameraDebugRenderer::DrawClock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 85 · prototype

```
void UE::Cameras::FCameraDebugRenderer::DrawClock(FCameraDebugClock & InClock,const FText & InClockName)
```

[Разбор связанной реализации](symbols-0105.md#sym-104821)

Комментарий исходника

```
Draw a debug clock showing an angle or 2D vector at the next position available
for a "card" debug item.
```

<a id="sym-107851"></a>

## UE::Cameras::FCameraDebugRenderer::DrawGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 92 · prototype

```
void UE::Cameras::FCameraDebugRenderer::DrawGraph(TCameraDebugGraph<NumValues> & InGraph,const FText & InGraphName)
```

[Разбор связанной реализации](symbols-0108.md#sym-107888)

Комментарий исходника

```
Draw a debug graph showing one or more graph lines at the next position available
for a "card" debug item.
```

<a id="sym-107852"></a>

## UE::Cameras::FCameraDebugRenderer::DrawCameraPose

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 97 · prototype

```
void UE::Cameras::FCameraDebugRenderer::DrawCameraPose(const FCameraPose & InCameraPose,const FLinearColor & LineColor,float CameraSize=0.f)
```

[Разбор связанной реализации](symbols-0105.md#sym-104822)

Комментарий исходника

```
Draws the given camera pose using the DrawCamera method.
```

<a id="sym-107853"></a>

## UE::Cameras::FCameraDebugRenderer::Draw2DPointCross

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 102 · prototype

```
void UE::Cameras::FCameraDebugRenderer::Draw2DPointCross(const FVector2D & Location,float CrossSize,const FLinearColor & LineColor,float LineThickness=1.f)
```

[Разбор связанной реализации](symbols-0105.md#sym-104825)

Комментарий исходника

```
Draws a 2D cross at a point.
```

<a id="sym-107854"></a>

## UE::Cameras::FCameraDebugRenderer::Draw2DLine

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 104 · prototype

```
void UE::Cameras::FCameraDebugRenderer::Draw2DLine(const FVector2D & Start,const FVector2D & End,const FLinearColor & LineColor,float LineThickness=1.f)
```

[Разбор связанной реализации](symbols-0105.md#sym-104826)

Комментарий исходника

```
Draws a 2D line.
```

<a id="sym-107855"></a>

## UE::Cameras::FCameraDebugRenderer::Draw2DBox

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 106 · prototype

```
void UE::Cameras::FCameraDebugRenderer::Draw2DBox(const FBox2D & Box,const FLinearColor & LineColor,float LineThickness=1.f)
```

[Разбор связанной реализации](symbols-0105.md#sym-104827)

Комментарий исходника

```
Draws a 2D box.
```

<a id="sym-107856"></a>

## UE::Cameras::FCameraDebugRenderer::Draw2DBox

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 108 · prototype

```
void UE::Cameras::FCameraDebugRenderer::Draw2DBox(const FVector2D & BoxPosition,const FVector2D & BoxSize,const FLinearColor & LineColor,float LineThickness=1.f)
```

[Разбор связанной реализации](symbols-0105.md#sym-104828)

Комментарий исходника

```
Draws a 2D box.
```

<a id="sym-107857"></a>

## UE::Cameras::FCameraDebugRenderer::Draw2DCircle

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 110 · prototype

```
void UE::Cameras::FCameraDebugRenderer::Draw2DCircle(const FVector2D & Center,float Radius,const FLinearColor & LineColor,float LineThickness=1.f,int32 NumSides=0)
```

[Разбор связанной реализации](symbols-0105.md#sym-104829)

Комментарий исходника

```
Draws a 2D circle.
```

<a id="sym-107858"></a>

## UE::Cameras::FCameraDebugRenderer::DrawPoint

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 113 · prototype

```
void UE::Cameras::FCameraDebugRenderer::DrawPoint(const FVector3d & Location,float PointSize,const FLinearColor & LineColor,float LineThickness=1.f)
```

[Разбор связанной реализации](symbols-0105.md#sym-104830)

Комментарий исходника

```
Draws a 3D point.
```

<a id="sym-107859"></a>

## UE::Cameras::FCameraDebugRenderer::DrawLine

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 115 · prototype

```
void UE::Cameras::FCameraDebugRenderer::DrawLine(const FVector3d & Start,const FVector3d & End,const FLinearColor & LineColor,float LineThickness=1.f)
```

[Разбор связанной реализации](symbols-0105.md#sym-104831)

Комментарий исходника

```
Draws a 3D line.
```

<a id="sym-107860"></a>

## UE::Cameras::FCameraDebugRenderer::DrawBox

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 117 · prototype

```
void UE::Cameras::FCameraDebugRenderer::DrawBox(const FVector3d & Center,const FVector3d & Size,const FLinearColor & LineColor,float LineThickness=1.f)
```

[Разбор связанной реализации](symbols-0105.md#sym-104832)

Комментарий исходника

```
Draws a 3D box.
```

<a id="sym-107861"></a>

## UE::Cameras::FCameraDebugRenderer::DrawBox

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 119 · prototype

```
void UE::Cameras::FCameraDebugRenderer::DrawBox(const FTransform3d & Transform,const FVector3d & Size,const FLinearColor & LineColor,float LineThickness=1.f)
```

[Разбор связанной реализации](symbols-0105.md#sym-104833)

Комментарий исходника

```
Draws a 3D box.
```

<a id="sym-107862"></a>

## UE::Cameras::FCameraDebugRenderer::DrawSphere

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 121 · prototype

```
void UE::Cameras::FCameraDebugRenderer::DrawSphere(const FVector3d & Center,float Radius,int32 Segments,const FLinearColor & LineColor,float LineThickness=1.f)
```

[Разбор связанной реализации](symbols-0105.md#sym-104834)

Комментарий исходника

```
Draws a 3D sphere.
```

<a id="sym-107863"></a>

## UE::Cameras::FCameraDebugRenderer::DrawDirectionalArrow

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 123 · prototype

```
void UE::Cameras::FCameraDebugRenderer::DrawDirectionalArrow(const FVector3d & Start,const FVector3d & End,float ArrowSize,const FLinearColor & LineColor,float LineThickness=1.f)
```

[Разбор связанной реализации](symbols-0105.md#sym-104835)

Комментарий исходника

```
Draws a 3D arrow.
```

<a id="sym-107864"></a>

## UE::Cameras::FCameraDebugRenderer::DrawCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 125 · prototype

```
void UE::Cameras::FCameraDebugRenderer::DrawCamera(const FTransform3d & Transform,float HorizontalFieldOfView,float AspectRatio,float TargetDistance,const FLinearColor & LineColor,float CameraSize=0.f,float LineThickness=1.f)
```

[Разбор связанной реализации](symbols-0105.md#sym-104836)

Комментарий исходника

```
Draws a camera.
```

<a id="sym-107865"></a>

## UE::Cameras::FCameraDebugRenderer::DrawCoordinateSystem

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 127 · prototype

```
void UE::Cameras::FCameraDebugRenderer::DrawCoordinateSystem(const FVector3d & Location,const FRotator3d & Rotation,float AxesLength=0.f)
```

[Разбор связанной реализации](symbols-0105.md#sym-104837)

Комментарий исходника

```
Draws a 3D coordinate system.
```

<a id="sym-107866"></a>

## UE::Cameras::FCameraDebugRenderer::DrawCoordinateSystem

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 129 · prototype

```
void UE::Cameras::FCameraDebugRenderer::DrawCoordinateSystem(const FTransform3d & Transform,float AxesLength=0.f)
```

[Разбор связанной реализации](symbols-0105.md#sym-104838)

Комментарий исходника

```
Draws a 3D coordinate system.
```

<a id="sym-107867"></a>

## UE::Cameras::FCameraDebugRenderer::DrawText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 131 · prototype

```
void UE::Cameras::FCameraDebugRenderer::DrawText(const FVector3d & WorldPosition,const FString & Text,const FLinearColor & TextColor,UFont * TextFont=nullptr,float TextScale=1.f)
```

[Разбор связанной реализации](symbols-0105.md#sym-104839)

Комментарий исходника

```
Draws text at a projected 3D position.
```

<a id="sym-107868"></a>

## UE::Cameras::FCameraDebugRenderer::DrawTextView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 133 · prototype

```
void UE::Cameras::FCameraDebugRenderer::DrawTextView(const FVector3d & WorldPosition,FStringView Text,const FLinearColor & TextColor,UFont * TextFont=nullptr,float TextScale=1.f)
```

[Разбор связанной реализации](symbols-0105.md#sym-104840)

Комментарий исходника

```
Draws text at a projected 3D position.
```

<a id="sym-107869"></a>

## UE::Cameras::FCameraDebugRenderer::DrawText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 135 · prototype

```
void UE::Cameras::FCameraDebugRenderer::DrawText(const FVector3d & WorldPosition,const FVector2d & ScreenOffset,const FString & Text,const FLinearColor & TextColor,UFont * TextFont=nullptr,float TextScale=1.f)
```

[Разбор связанной реализации](symbols-0105.md#sym-104841)

Комментарий исходника

```
Draws text at a projected 3D position, with an added screen-space offset.
```

<a id="sym-107870"></a>

## UE::Cameras::FCameraDebugRenderer::DrawTextView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 137 · prototype

```
void UE::Cameras::FCameraDebugRenderer::DrawTextView(const FVector3d & WorldPosition,const FVector2d & ScreenOffset,FStringView Text,const FLinearColor & TextColor,UFont * TextFont=nullptr,float TextScale=1.f)
```

[Разбор связанной реализации](symbols-0105.md#sym-104842)

Комментарий исходника

```
Draws text at a projected 3D position, with an added screen-space offset.
```

<a id="sym-107871"></a>

## UE::Cameras::FCameraDebugRenderer::SkipAttachedBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 142 · prototype

```
void UE::Cameras::FCameraDebugRenderer::SkipAttachedBlocks()
```

[Разбор связанной реализации](symbols-0105.md#sym-104844)

Комментарий исходника

```
Request skipping drawing any blocks attached to the current block.
```

<a id="sym-107872"></a>

## UE::Cameras::FCameraDebugRenderer::SkipChildrenBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 144 · prototype

```
void UE::Cameras::FCameraDebugRenderer::SkipChildrenBlocks()
```

[Разбор связанной реализации](symbols-0105.md#sym-104845)

Комментарий исходника

```
Request skipping drawing any children blocks of the current block.
```

<a id="sym-107873"></a>

## UE::Cameras::FCameraDebugRenderer::SkipAllBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 146 · prototype

```
void UE::Cameras::FCameraDebugRenderer::SkipAllBlocks()
```

[Разбор связанной реализации](symbols-0105.md#sym-104846)

Комментарий исходника

```
Skip all related blocks (attached, children, etc.)
```

<a id="sym-107874"></a>

## UE::Cameras::FCameraDebugRenderer::GetVisitFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 148 · prototype

```
ECameraDebugDrawVisitFlags UE::Cameras::FCameraDebugRenderer::GetVisitFlags() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104847)

Комментарий исходника

```
Gets block visiting flags.
```

<a id="sym-107875"></a>

## UE::Cameras::FCameraDebugRenderer::ResetVisitFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 150 · prototype

```
void UE::Cameras::FCameraDebugRenderer::ResetVisitFlags()
```

[Разбор связанной реализации](symbols-0105.md#sym-104848)

Комментарий исходника

```
Resets block visiting flags.
```

<a id="sym-107876"></a>

## UE::Cameras::FCameraDebugRenderer::GetCanvas

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 155 · function

```
FCanvas * UE::Cameras::FCameraDebugRenderer::GetCanvas() const
```

AST · строки 155–155

```
155 Возвращает Canvas
```

<a id="sym-107877"></a>

## UE::Cameras::FCameraDebugRenderer::GetCanvasSize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 158 · function

```
FVector2D UE::Cameras::FCameraDebugRenderer::GetCanvasSize() const
```

AST · строки 158–158

```
158 Возвращает CanvasSize
```

<a id="sym-107878"></a>

## UE::Cameras::FCameraDebugRenderer::HasCanvas

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 161 · function

```
bool UE::Cameras::FCameraDebugRenderer::HasCanvas() const
```

Результат определяет оператор != для левого операнда Canvas и правого операнда nullptr.

AST · строки 161–161

```
161 Возвращает Canvas != nullptr
```

<a id="sym-107879"></a>

## UE::Cameras::FCameraDebugRenderer::DrawTextBackgroundTile

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 166 · prototype

```
void UE::Cameras::FCameraDebugRenderer::DrawTextBackgroundTile(float Opacity)
```

[Разбор связанной реализации](symbols-0105.md#sym-104820)

Комментарий исходника

```
Internal API.
```

<a id="sym-107880"></a>

## UE::Cameras::FCameraDebugRenderer::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 170 · prototype

```
void UE::Cameras::FCameraDebugRenderer::Initialize(UWorld * InWorld,const FSceneView * InSceneView,FCanvas * InCanvas,bool bInIsExternalRendering)
```

[Разбор связанной реализации](symbols-0105.md#sym-104805)

<a id="sym-107881"></a>

## UE::Cameras::FCameraDebugRenderer::AddTextFmtImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 172 · prototype

```
void UE::Cameras::FCameraDebugRenderer::AddTextFmtImpl(const TCHAR * Fmt,va_list Args)
```

[Разбор связанной реализации](symbols-0105.md#sym-104811)

<a id="sym-107882"></a>

## UE::Cameras::FCameraDebugRenderer::AddTextImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 173 · prototype

```
void UE::Cameras::FCameraDebugRenderer::AddTextImpl(const TCHAR * Buffer)
```

[Разбор связанной реализации](symbols-0105.md#sym-104812)

<a id="sym-107883"></a>

## UE::Cameras::FCameraDebugRenderer::GetIndentMargin

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 175 · prototype

```
float UE::Cameras::FCameraDebugRenderer::GetIndentMargin() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104816)

<a id="sym-107884"></a>

## UE::Cameras::FCameraDebugRenderer::FlushText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 176 · prototype

```
void UE::Cameras::FCameraDebugRenderer::FlushText()
```

[Разбор связанной реализации](symbols-0105.md#sym-104817)

<a id="sym-107885"></a>

## UE::Cameras::FCameraDebugRenderer::GetNextCardPosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 178 · prototype

```
FVector2f UE::Cameras::FCameraDebugRenderer::GetNextCardPosition()
```

[Разбор связанной реализации](symbols-0105.md#sym-104823)

<a id="sym-107886"></a>

## UE::Cameras::FCameraDebugRenderer::GetNextDrawGraphParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 179 · prototype

```
void UE::Cameras::FCameraDebugRenderer::GetNextDrawGraphParams(FCameraDebugGraphDrawParams & OutDrawParams,const FText & InGraphName)
```

[Разбор связанной реализации](symbols-0105.md#sym-104824)

<a id="sym-107887"></a>

## UE::Cameras::FCameraDebugRenderer::GetDebugLineBatcher

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 181 · prototype

```
ULineBatchComponent * UE::Cameras::FCameraDebugRenderer::GetDebugLineBatcher() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104843)

<a id="sym-107888"></a>

## UE::Cameras::FCameraDebugRenderer::DrawGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDebugRenderer.h, строка 226 · function

```
void UE::Cameras::FCameraDebugRenderer::DrawGraph(TCameraDebugGraph<NumValues> & InGraph,const FText & InGraphName)
```

AST · строки 226–232

```
228 Объявляет — FCameraDebugGraphDrawParams DrawParams;
229 Вызывает GetNextDrawGraphParams(DrawParams, InGraphName)
230 Вызывает DrawParams.SetupDefaultLineColors<NumValues>()
231 Вызывает InGraph.Draw(GetCanvas(), DrawParams)
```

<a id="sym-107889"></a>

## UE::Cameras::FCameraDirectorDebugBlock::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDirectorDebugBlock.h, строка 26 · prototype

```
void UE::Cameras::FCameraDirectorDebugBlock::Initialize(TSharedPtr<FCameraEvaluationContext> Context,FCameraDebugBlockBuilder & Builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-107890"></a>

## UE::Cameras::FCameraDirectorDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDirectorDebugBlock.h, строка 30 · prototype

```
void UE::Cameras::FCameraDirectorDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0105.md#sym-104850)

<a id="sym-107891"></a>

## UE::Cameras::FCameraDirectorDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDirectorDebugBlock.h, строка 31 · prototype

```
void UE::Cameras::FCameraDirectorDebugBlock::OnSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104851)

<a id="sym-107892"></a>

## UE::Cameras::FCameraDirectorTreeDebugBlock::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDirectorTreeDebugBlock.h, строка 25 · prototype

```
void UE::Cameras::FCameraDirectorTreeDebugBlock::Initialize(const FCameraEvaluationContextStack & ContextStack,FCameraDebugBlockBuilder & Builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-107893"></a>

## UE::Cameras::FCameraDirectorTreeDebugBlock::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDirectorTreeDebugBlock.h, строка 26 · prototype

```
void UE::Cameras::FCameraDirectorTreeDebugBlock::Initialize(TArrayView<const TSharedPtr<FCameraEvaluationContext>> Contexts,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0105.md#sym-104853)

<a id="sym-107894"></a>

## UE::Cameras::FCameraDirectorTreeDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraDirectorTreeDebugBlock.h, строка 30 · prototype

```
void UE::Cameras::FCameraDirectorTreeDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0105.md#sym-104854)

<a id="sym-107895"></a>

## UE::Cameras::FCameraEvaluationServiceDebugBlock::FCameraEvaluationServiceDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraEvaluationServiceDebugBlock.h, строка 26 · prototype

```
UE::Cameras::FCameraEvaluationServiceDebugBlock::FCameraEvaluationServiceDebugBlock()
```

Комментарий исходника

```
Constructs a new evaluation service debug block.
```

<a id="sym-107896"></a>

## UE::Cameras::FCameraEvaluationServiceDebugBlock::FCameraEvaluationServiceDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraEvaluationServiceDebugBlock.h, строка 28 · prototype

```
UE::Cameras::FCameraEvaluationServiceDebugBlock::FCameraEvaluationServiceDebugBlock(TSharedPtr<const FCameraEvaluationService> InEvaluationService)
```

[Разбор связанной реализации](symbols-0105.md#sym-104856)

Комментарий исходника

```
Constructs a new evaluation service debug block.
```

<a id="sym-107897"></a>

## UE::Cameras::FCameraEvaluationServiceDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraEvaluationServiceDebugBlock.h, строка 33 · prototype

```
void UE::Cameras::FCameraEvaluationServiceDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0105.md#sym-104857)

Комментарий исходника

```
FCameraDebugBlock interface.
```

<a id="sym-107898"></a>

## UE::Cameras::FCameraEvaluationServiceDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraEvaluationServiceDebugBlock.h, строка 34 · prototype

```
void UE::Cameras::FCameraEvaluationServiceDebugBlock::OnSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104858)

<a id="sym-107899"></a>

## UE::Cameras::FCameraNodeEvaluationResultDebugBlock::FCameraNodeEvaluationResultDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraNodeEvaluationResultDebugBlock.h, строка 32 · prototype

```
UE::Cameras::FCameraNodeEvaluationResultDebugBlock::FCameraNodeEvaluationResultDebugBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-107900"></a>

## UE::Cameras::FCameraNodeEvaluationResultDebugBlock::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraNodeEvaluationResultDebugBlock.h, строка 40 · prototype

```
void UE::Cameras::FCameraNodeEvaluationResultDebugBlock::Initialize(const FCameraNodeEvaluationResult & InResult,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0105.md#sym-104860)

Комментарий исходника

```
Initializes this block with the given camera node result.

@param InResult   The result to display
@param Builder    The builder to use to make the children debug blocks
```

<a id="sym-107901"></a>

## UE::Cameras::FCameraNodeEvaluationResultDebugBlock::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraNodeEvaluationResultDebugBlock.h, строка 48 · prototype

```
void UE::Cameras::FCameraNodeEvaluationResultDebugBlock::Initialize(const FCameraSystemEvaluationResult & InResult,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0105.md#sym-104861)

Комментарий исходника

```
Initializes this block with the given camera system result.

@param InResult   The result to display
@param Builder    The builder to use to make the children debug blocks
```

<a id="sym-107902"></a>

## UE::Cameras::FCameraNodeEvaluationResultDebugBlock::GetCameraPoseDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraNodeEvaluationResultDebugBlock.h, строка 51 · prototype

```
FCameraPoseDebugBlock * UE::Cameras::FCameraNodeEvaluationResultDebugBlock::GetCameraPoseDebugBlock()
```

[Разбор связанной реализации](symbols-0105.md#sym-104862)

Комментарий исходника

```
Gets the pose stats debug block.
```

<a id="sym-107903"></a>

## UE::Cameras::FCameraNodeEvaluationResultDebugBlock::GetVariableTableDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraNodeEvaluationResultDebugBlock.h, строка 53 · prototype

```
FVariableTableDebugBlock * UE::Cameras::FCameraNodeEvaluationResultDebugBlock::GetVariableTableDebugBlock()
```

[Разбор связанной реализации](symbols-0105.md#sym-104863)

Комментарий исходника

```
Gets the variable table debug block.
```

<a id="sym-107904"></a>

## UE::Cameras::FCameraNodeEvaluationResultDebugBlock::GetContextDataTableDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraNodeEvaluationResultDebugBlock.h, строка 55 · prototype

```
FContextDataTableDebugBlock * UE::Cameras::FCameraNodeEvaluationResultDebugBlock::GetContextDataTableDebugBlock()
```

[Разбор связанной реализации](symbols-0105.md#sym-104864)

Комментарий исходника

```
Gets the context data table debug block.
```

<a id="sym-107905"></a>

## UE::Cameras::FCameraNodeEvaluationResultDebugBlock::GetPostProcessSettingsDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraNodeEvaluationResultDebugBlock.h, строка 57 · prototype

```
FPostProcessSettingsDebugBlock * UE::Cameras::FCameraNodeEvaluationResultDebugBlock::GetPostProcessSettingsDebugBlock()
```

[Разбор связанной реализации](symbols-0105.md#sym-104865)

Комментарий исходника

```
Gets the pose stats debug block.
```

<a id="sym-107906"></a>

## UE::Cameras::FCameraNodeEvaluationResultDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraNodeEvaluationResultDebugBlock.h, строка 61 · prototype

```
void UE::Cameras::FCameraNodeEvaluationResultDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0105.md#sym-104866)

<a id="sym-107907"></a>

## UE::Cameras::FCameraNodeEvaluationResultDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraNodeEvaluationResultDebugBlock.h, строка 62 · prototype

```
void UE::Cameras::FCameraNodeEvaluationResultDebugBlock::OnSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104867)

<a id="sym-107908"></a>

## UE::Cameras::FCameraNodeEvaluatorDebugBlock::FCameraNodeEvaluatorDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraNodeEvaluatorDebugBlock.h, строка 27 · prototype

```
UE::Cameras::FCameraNodeEvaluatorDebugBlock::FCameraNodeEvaluatorDebugBlock()
```

Комментарий исходника

```
Constructs a new node evaluator debug block.
```

<a id="sym-107909"></a>

## UE::Cameras::FCameraNodeEvaluatorDebugBlock::FCameraNodeEvaluatorDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraNodeEvaluatorDebugBlock.h, строка 29 · prototype

```
UE::Cameras::FCameraNodeEvaluatorDebugBlock::FCameraNodeEvaluatorDebugBlock(TObjectPtr<const UCameraNode> InCameraNode)
```

[Разбор связанной реализации](symbols-0105.md#sym-104869)

Комментарий исходника

```
Constructs a new node evaluator debug block.
```

<a id="sym-107910"></a>

## UE::Cameras::FCameraNodeEvaluatorDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraNodeEvaluatorDebugBlock.h, строка 34 · prototype

```
void UE::Cameras::FCameraNodeEvaluatorDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0105.md#sym-104870)

Комментарий исходника

```
FCameraDebugBlock interface.
```

<a id="sym-107911"></a>

## UE::Cameras::FCameraNodeEvaluatorDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraNodeEvaluatorDebugBlock.h, строка 35 · prototype

```
void UE::Cameras::FCameraNodeEvaluatorDebugBlock::OnSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104871)

<a id="sym-107912"></a>

## UE::Cameras::FScopedGlobalCameraPoseRenderingParams::FScopedGlobalCameraPoseRenderingParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraPoseDebugBlock.h, строка 18 · prototype

```
UE::Cameras::FScopedGlobalCameraPoseRenderingParams::FScopedGlobalCameraPoseRenderingParams(const FString & Label)
```

[Разбор связанной реализации](symbols-0105.md#sym-104874)

<a id="sym-107913"></a>

## UE::Cameras::FScopedGlobalCameraPoseRenderingParams::FScopedGlobalCameraPoseRenderingParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraPoseDebugBlock.h, строка 19 · prototype

```
UE::Cameras::FScopedGlobalCameraPoseRenderingParams::FScopedGlobalCameraPoseRenderingParams(const FLinearColor & LineColor)
```

[Разбор связанной реализации](symbols-0105.md#sym-104875)

<a id="sym-107914"></a>

## UE::Cameras::FScopedGlobalCameraPoseRenderingParams::FScopedGlobalCameraPoseRenderingParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraPoseDebugBlock.h, строка 20 · prototype

```
UE::Cameras::FScopedGlobalCameraPoseRenderingParams::FScopedGlobalCameraPoseRenderingParams(const FString & Label,const FLinearColor & LineColor)
```

[Разбор связанной реализации](symbols-0105.md#sym-104876)

<a id="sym-107915"></a>

## UE::Cameras::FScopedGlobalCameraPoseRenderingParams::~FScopedGlobalCameraPoseRenderingParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraPoseDebugBlock.h, строка 21 · prototype

```
UE::Cameras::FScopedGlobalCameraPoseRenderingParams::~FScopedGlobalCameraPoseRenderingParams()
```

[Разбор связанной реализации](symbols-0105.md#sym-104877)

<a id="sym-107916"></a>

## UE::Cameras::FCameraPoseDebugBlock::FCameraPoseDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraPoseDebugBlock.h, строка 39 · prototype

```
UE::Cameras::FCameraPoseDebugBlock::FCameraPoseDebugBlock()
```

[Разбор связанной реализации](symbols-0105.md#sym-104878)

Комментарий исходника

```
Creates a new camera pose debug block.
```

<a id="sym-107917"></a>

## UE::Cameras::FCameraPoseDebugBlock::FCameraPoseDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraPoseDebugBlock.h, строка 41 · prototype

```
UE::Cameras::FCameraPoseDebugBlock::FCameraPoseDebugBlock(const FCameraPose & InCameraPose)
```

[Разбор связанной реализации](symbols-0105.md#sym-104879)

Комментарий исходника

```
Creates a new camera pose debug block.
```

<a id="sym-107918"></a>

## UE::Cameras::FCameraPoseDebugBlock::ShouldDrawText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraPoseDebugBlock.h, строка 44 · function

```
FCameraPoseDebugBlock & UE::Cameras::FCameraPoseDebugBlock::ShouldDrawText(bool bShouldDraw)
```

Границы Ctags · строки 44–48

```
46 Записывает в bDrawText значение bShouldDraw
47 Возвращает *this
```

<a id="sym-107919"></a>

## UE::Cameras::FCameraPoseDebugBlock::ShouldDrawInExternalRendering

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraPoseDebugBlock.h, строка 51 · function

```
FCameraPoseDebugBlock & UE::Cameras::FCameraPoseDebugBlock::ShouldDrawInExternalRendering(bool bShouldDraw)
```

Границы Ctags · строки 51–55

```
53 Записывает в bDrawInExternalRendering значение bShouldDraw
54 Возвращает *this
```

<a id="sym-107920"></a>

## UE::Cameras::FCameraPoseDebugBlock::WithShowUnchangedCVar

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraPoseDebugBlock.h, строка 61 · function

```
FCameraPoseDebugBlock & UE::Cameras::FCameraPoseDebugBlock::WithShowUnchangedCVar(const TCHAR * InShowUnchangedCVarName)
```

Границы Ctags · строки 61–65

```
63 Записывает в ShowUnchangedCVarName значение InShowUnchangedCVarName
64 Возвращает *this
```

<a id="sym-107921"></a>

## UE::Cameras::FCameraPoseDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraPoseDebugBlock.h, строка 69 · prototype

```
void UE::Cameras::FCameraPoseDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0105.md#sym-104880)

<a id="sym-107922"></a>

## UE::Cameras::FCameraPoseDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraPoseDebugBlock.h, строка 70 · prototype

```
void UE::Cameras::FCameraPoseDebugBlock::OnSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104881)

<a id="sym-107923"></a>

## UE::Cameras::FCameraPoseLocationTrailDebugBlock::FCameraPoseLocationTrailDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraPoseLocationTrailDebugBlock.h, строка 23 · prototype

```
UE::Cameras::FCameraPoseLocationTrailDebugBlock::FCameraPoseLocationTrailDebugBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-107924"></a>

## UE::Cameras::FCameraPoseLocationTrailDebugBlock::FCameraPoseLocationTrailDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraPoseLocationTrailDebugBlock.h, строка 24 · prototype

```
UE::Cameras::FCameraPoseLocationTrailDebugBlock::FCameraPoseLocationTrailDebugBlock(const FCameraNodeEvaluationResult & InResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104883)

<a id="sym-107925"></a>

## UE::Cameras::FCameraPoseLocationTrailDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraPoseLocationTrailDebugBlock.h, строка 29 · prototype

```
void UE::Cameras::FCameraPoseLocationTrailDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0105.md#sym-104884)

Комментарий исходника

```
FCameraDebugBlock interface.
```

<a id="sym-107926"></a>

## UE::Cameras::FCameraPoseLocationTrailDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraPoseLocationTrailDebugBlock.h, строка 30 · prototype

```
void UE::Cameras::FCameraPoseLocationTrailDebugBlock::OnSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104886)

<a id="sym-107927"></a>

## UE::Cameras::FCameraPoseLocationTrailDebugBlock::DrawCameraPoseLocationTrail

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraPoseLocationTrailDebugBlock.h, строка 34 · prototype

```
void UE::Cameras::FCameraPoseLocationTrailDebugBlock::DrawCameraPoseLocationTrail(FCameraDebugRenderer & Renderer) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104885)

<a id="sym-107928"></a>

## UE::Cameras::FCameraRigJointsDebugBlock::FCameraRigJointsDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraRigJointsDebugBlock.h, строка 25 · prototype

```
UE::Cameras::FCameraRigJointsDebugBlock::FCameraRigJointsDebugBlock()
```

Комментарий исходника

```
Creates a new camera rig joints debug block.
```

<a id="sym-107929"></a>

## UE::Cameras::FCameraRigJointsDebugBlock::FCameraRigJointsDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraRigJointsDebugBlock.h, строка 27 · prototype

```
UE::Cameras::FCameraRigJointsDebugBlock::FCameraRigJointsDebugBlock(const FCameraRigJoints & InCameraRigJoints,const FCameraVariableTable & InVariableTable)
```

[Разбор связанной реализации](symbols-0105.md#sym-104888)

Комментарий исходника

```
Creates a new camera rig joints debug block.
```

<a id="sym-107930"></a>

## UE::Cameras::FCameraRigJointsDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraRigJointsDebugBlock.h, строка 31 · prototype

```
void UE::Cameras::FCameraRigJointsDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0105.md#sym-104889)

<a id="sym-107931"></a>

## UE::Cameras::FCameraRigJointsDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraRigJointsDebugBlock.h, строка 32 · prototype

```
void UE::Cameras::FCameraRigJointsDebugBlock::OnSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104890)

<a id="sym-107932"></a>

## UE::Cameras::FCameraSystemDebugID::FCameraSystemDebugID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemDebugRegistry.h, строка 24 · function

```
UE::Cameras::FCameraSystemDebugID::FCameraSystemDebugID()
```

AST · строки 24–24

```
24 Инициализирует — : Value(INVALID)
24 Пустое тело функции.
```

<a id="sym-107933"></a>

## UE::Cameras::FCameraSystemDebugID::FCameraSystemDebugID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemDebugRegistry.h, строка 25 · function

```
UE::Cameras::FCameraSystemDebugID::FCameraSystemDebugID(int32 InValue)
```

AST · строки 25–25

```
25 Инициализирует — : Value(InValue)
25 Пустое тело функции.
```

<a id="sym-107934"></a>

## UE::Cameras::FCameraSystemDebugID::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemDebugRegistry.h, строка 27 · function

```
bool UE::Cameras::FCameraSystemDebugID::IsValid() const
```

Результат определяет оператор >= для левого операнда Value и правого операнда 0.

AST · строки 27–27

```
27 Возвращает Value >= 0
```

<a id="sym-107935"></a>

## UE::Cameras::FCameraSystemDebugID::IsAuto

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemDebugRegistry.h, строка 28 · function

```
bool UE::Cameras::FCameraSystemDebugID::IsAuto() const
```

Результат определяет оператор == для левого операнда Value и правого операнда AUTO.

AST · строки 28–28

```
28 Возвращает Value == AUTO
```

<a id="sym-107936"></a>

## UE::Cameras::FCameraSystemDebugID::IsAny

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemDebugRegistry.h, строка 29 · function

```
bool UE::Cameras::FCameraSystemDebugID::IsAny() const
```

Результат определяет оператор == для левого операнда Value и правого операнда ANY.

AST · строки 29–29

```
29 Возвращает Value == ANY
```

<a id="sym-107937"></a>

## UE::Cameras::FCameraSystemDebugID::operator bool

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemDebugRegistry.h, строка 30 · function

```
UE::Cameras::FCameraSystemDebugID::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 30–30

```
30 Возвращает IsValid()
```

<a id="sym-107938"></a>

## UE::Cameras::FCameraSystemDebugID::GetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemDebugRegistry.h, строка 32 · function

```
int32 UE::Cameras::FCameraSystemDebugID::GetValue() const
```

AST · строки 32–32

```
32 Возвращает Value
```

<a id="sym-107939"></a>

## UE::Cameras::FCameraSystemDebugID::Invalid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemDebugRegistry.h, строка 34 · function

```
FCameraSystemDebugID UE::Cameras::FCameraSystemDebugID::Invalid()
```

Возвращает результат FCameraSystemDebugID с аргументами INVALID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает FCameraSystemDebugID(INVALID)
```

<a id="sym-107940"></a>

## UE::Cameras::FCameraSystemDebugID::Auto

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemDebugRegistry.h, строка 35 · function

```
FCameraSystemDebugID UE::Cameras::FCameraSystemDebugID::Auto()
```

Возвращает результат FCameraSystemDebugID с аргументами AUTO. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FCameraSystemDebugID(AUTO)
```

<a id="sym-107941"></a>

## UE::Cameras::FCameraSystemDebugID::Any

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemDebugRegistry.h, строка 36 · function

```
FCameraSystemDebugID UE::Cameras::FCameraSystemDebugID::Any()
```

Возвращает результат FCameraSystemDebugID с аргументами ANY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает FCameraSystemDebugID(ANY)
```

<a id="sym-107942"></a>

## UE::Cameras::operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemDebugRegistry.h, строка 40 · function

```
bool UE::Cameras::operator ==(FCameraSystemDebugID A,FCameraSystemDebugID B)
```

Результат определяет оператор == для левого операнда A.Value и правого операнда B.Value.

AST · строки 40–43

```
42 Возвращает A.Value == B.Value
```

<a id="sym-107943"></a>

## UE::Cameras::operator !=

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemDebugRegistry.h, строка 45 · function

```
bool UE::Cameras::operator !=(FCameraSystemDebugID A,FCameraSystemDebugID B)
```

AST · строки 45–48

```
47 Возвращает !(A == B)
```

<a id="sym-107944"></a>

## UE::Cameras::GetTypeHash

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemDebugRegistry.h, строка 50 · function

```
uint32 UE::Cameras::GetTypeHash(FCameraSystemDebugID In)
```

AST · строки 50–53

```
52 Возвращает In.Value
```

<a id="sym-107945"></a>

## UE::Cameras::LexToString

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemDebugRegistry.h, строка 55 · function

```
FString UE::Cameras::LexToString(const FCameraSystemDebugID In)
```

Возвращает результат LexToString с аргументами In.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает LexToString(In.Value)
```

<a id="sym-107946"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemDebugRegistry.h, строка 74 · prototype

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FCameraSystemDebugID & InDebugID)
```

[Разбор связанной реализации](symbols-0105.md#sym-104892)

<a id="sym-107947"></a>

## UE::Cameras::FCameraSystemDebugRegistry::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemDebugRegistry.h, строка 83 · prototype

```
FCameraSystemDebugRegistry & UE::Cameras::FCameraSystemDebugRegistry::Get()
```

[Разбор связанной реализации](symbols-0105.md#sym-104893)

<a id="sym-107948"></a>

## UE::Cameras::FCameraSystemDebugRegistry::RegisterCameraSystemEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemDebugRegistry.h, строка 85 · prototype

```
FCameraSystemDebugID UE::Cameras::FCameraSystemDebugRegistry::RegisterCameraSystemEvaluator(TSharedRef<FCameraSystemEvaluator> InEvaluator)
```

[Разбор связанной реализации](symbols-0105.md#sym-104894)

<a id="sym-107949"></a>

## UE::Cameras::FCameraSystemDebugRegistry::UnregisterCameraSystemEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemDebugRegistry.h, строка 86 · prototype

```
void UE::Cameras::FCameraSystemDebugRegistry::UnregisterCameraSystemEvaluator(FCameraSystemDebugID InDebugID)
```

[Разбор связанной реализации](symbols-0105.md#sym-104895)

<a id="sym-107950"></a>

## UE::Cameras::FCameraSystemDebugRegistry::GetRegisteredCameraSystemEvaluators

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemDebugRegistry.h, строка 89 · prototype

```
void UE::Cameras::FCameraSystemDebugRegistry::GetRegisteredCameraSystemEvaluators(FRegisteredCameraSystems & OutEvaluators) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104896)

<a id="sym-107951"></a>

## UE::Cameras::FCameraSystemDebugRegistry::NumRegisteredCameraSystemEvaluators

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemDebugRegistry.h, строка 91 · prototype

```
int32 UE::Cameras::FCameraSystemDebugRegistry::NumRegisteredCameraSystemEvaluators() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104897)

<a id="sym-107952"></a>

## UE::Cameras::FCameraSystemTrace::IsTraceEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemTrace.h, строка 36 · prototype

```
bool UE::Cameras::FCameraSystemTrace::IsTraceEnabled()
```

[Разбор связанной реализации](symbols-0105.md#sym-104921)

Комментарий исходника

```
Returns whether tracing of camera system evaluation is enabled.
```

<a id="sym-107953"></a>

## UE::Cameras::FCameraSystemTrace::TraceEvaluation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemTrace.h, строка 38 · prototype

```
void UE::Cameras::FCameraSystemTrace::TraceEvaluation(UWorld * InWorld,const FCameraSystemEvaluationResult & InResult,FRootCameraDebugBlock & InRootDebugBlock)
```

[Разбор связанной реализации](symbols-0105.md#sym-104922)

Комментарий исходника

```
Records one frame of camera system evaluation.
```

<a id="sym-107954"></a>

## UE::Cameras::FCameraSystemTrace::ReadEvaluationTrace

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CameraSystemTrace.h, строка 40 · prototype

```
FCameraDebugBlock * UE::Cameras::FCameraSystemTrace::ReadEvaluationTrace(TArray<uint8> InSerializedBlocks,FCameraDebugBlockStorage & InStorage)
```

[Разбор связанной реализации](symbols-0105.md#sym-104923)

Комментарий исходника

```
Reads back one frame of camera system evaluation.
```

<a id="sym-107955"></a>

## UE::Cameras::FCategoryTitleDebugBlock::FCategoryTitleDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CategoryTitleDebugBlock.h, строка 24 · prototype

```
UE::Cameras::FCategoryTitleDebugBlock::FCategoryTitleDebugBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-107956"></a>

## UE::Cameras::FCategoryTitleDebugBlock::FCategoryTitleDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CategoryTitleDebugBlock.h, строка 25 · prototype

```
UE::Cameras::FCategoryTitleDebugBlock::FCategoryTitleDebugBlock(const FString & InCategory,const FString & InTitle)
```

[Разбор связанной реализации](symbols-0105.md#sym-104925)

<a id="sym-107957"></a>

## UE::Cameras::FCategoryTitleDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CategoryTitleDebugBlock.h, строка 29 · prototype

```
void UE::Cameras::FCategoryTitleDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0105.md#sym-104926)

<a id="sym-107958"></a>

## UE::Cameras::FCategoryTitleDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/CategoryTitleDebugBlock.h, строка 30 · prototype

```
void UE::Cameras::FCategoryTitleDebugBlock::OnSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104927)

<a id="sym-107959"></a>

## UE::Cameras::FContextDataTableDebugBlock::FContextDataTableDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/ContextDataTableDebugBlock.h, строка 25 · prototype

```
UE::Cameras::FContextDataTableDebugBlock::FContextDataTableDebugBlock()
```

Комментарий исходника

```
Creates a new context data table debug block.
```

<a id="sym-107960"></a>

## UE::Cameras::FContextDataTableDebugBlock::FContextDataTableDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/ContextDataTableDebugBlock.h, строка 27 · prototype

```
UE::Cameras::FContextDataTableDebugBlock::FContextDataTableDebugBlock(const FCameraContextDataTable & InContextDataTable)
```

[Разбор связанной реализации](symbols-0105.md#sym-104929)

Комментарий исходника

```
Creates a new context data table debug block.
```

<a id="sym-107961"></a>

## UE::Cameras::FContextDataTableDebugBlock::WithShowDataIDsCVar

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/ContextDataTableDebugBlock.h, строка 30 · function

```
FContextDataTableDebugBlock & UE::Cameras::FContextDataTableDebugBlock::WithShowDataIDsCVar(const TCHAR * InShowDataIDsCVarName)
```

Границы Ctags · строки 30–34

```
32 Записывает в ShowDataIDsCVarName значение InShowDataIDsCVarName
33 Возвращает *this
```

<a id="sym-107962"></a>

## UE::Cameras::FContextDataTableDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/ContextDataTableDebugBlock.h, строка 38 · prototype

```
void UE::Cameras::FContextDataTableDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0105.md#sym-104934)

<a id="sym-107963"></a>

## UE::Cameras::FContextDataTableDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/ContextDataTableDebugBlock.h, строка 39 · prototype

```
void UE::Cameras::FContextDataTableDebugBlock::OnSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104935)

<a id="sym-107964"></a>

## UE::Cameras::FContextDataTableDebugBlock::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/ContextDataTableDebugBlock.h, строка 41 · prototype

```
void UE::Cameras::FContextDataTableDebugBlock::Initialize(const FCameraContextDataTable & InContextDataTable)
```

[Разбор связанной реализации](symbols-0105.md#sym-104930)

<a id="sym-107965"></a>

## UE::Cameras::FContextDataTableDebugBlock::GetDebugValueString

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/ContextDataTableDebugBlock.h, строка 43 · prototype

```
FString UE::Cameras::FContextDataTableDebugBlock::GetDebugValueString(ECameraContextDataType DataType,ECameraContextDataContainerType DataContainerType,const UObject * DataTypeObject,const uint8 * DataPtr)
```

[Разбор связанной реализации](symbols-0105.md#sym-104932)

<a id="sym-107966"></a>

## UE::Cameras::FContextDataTableDebugBlock::GetDebugValueString

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/ContextDataTableDebugBlock.h, строка 49 · prototype

```
FString UE::Cameras::FContextDataTableDebugBlock::GetDebugValueString(ECameraContextDataType DataType,const UObject * DataTypeObject,const uint8 * DataPtr)
```

[Разбор связанной реализации](symbols-0105.md#sym-104933)

<a id="sym-107967"></a>

## UE::Cameras::ToDebugString

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 24 · function

```
FString UE::Cameras::ToDebugString(const FieldType & FieldValue)
```

AST · строки 24–35

```
26 Если (std::is_enum_v<FieldType>)
28   Объявляет — const UEnum* EnumClass = StaticEnum<FieldType>();
29   Возвращает EnumClass->GetValueAsString(FieldValue)
31 Иначе
33   Возвращает LexToString(FieldValue)
```

<a id="sym-107968"></a>

## UE::Cameras::ToDebugString

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 37 · function

```
FString UE::Cameras::ToDebugString(TEnumAsByte<EnumType> EnumValue)
```

AST · строки 37–41

```
39 Объявляет — const UEnum* EnumClass = StaticEnum<EnumType>();
40 Возвращает EnumClass->GetValueAsString(EnumValue)
```

<a id="sym-107969"></a>

## UE::Cameras::ToDebugString

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 43 · function

```
FString UE::Cameras::ToDebugString(const UE::Math::TVector<T> & FieldValue)
```

Возвращает результат FieldValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FieldValue.ToString()
```

<a id="sym-107970"></a>

## UE::Cameras::ToDebugString

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 48 · function

```
FString UE::Cameras::ToDebugString(const UE::Math::TVector2<T> & FieldValue)
```

Возвращает результат FieldValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает FieldValue.ToString()
```

<a id="sym-107971"></a>

## UE::Cameras::ToDebugString

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 53 · function

```
FString UE::Cameras::ToDebugString(const UE::Math::TVector4<T> & FieldValue)
```

Возвращает результат FieldValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает FieldValue.ToString()
```

<a id="sym-107972"></a>

## UE::Cameras::ToDebugString

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 58 · function

```
FString UE::Cameras::ToDebugString(const UE::Math::TRotator<T> & FieldValue)
```

Возвращает результат FieldValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает FieldValue.ToString()
```

<a id="sym-107973"></a>

## UE::Cameras::ToDebugString

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 63 · function

```
FString UE::Cameras::ToDebugString(const UE::Math::TTransform<T> & FieldValue)
```

Возвращает результат FieldValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает FieldValue.ToString()
```

<a id="sym-107974"></a>

## UE::Cameras::ToDebugString

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 68 · function

```
FString UE::Cameras::ToDebugString(const FLinearColor & FieldValue)
```

Возвращает результат FieldValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает FieldValue.ToString()
```

<a id="sym-107975"></a>

## UE::Cameras::ToDebugString

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 73 · function

```
FString UE::Cameras::ToDebugString(const EAspectRatioAxisConstraint & FieldValue)
```

AST · строки 73–82

```
75 Выбор ветви — switch (FieldValue)
77   Ветка AspectRatio_MaintainYFOV
77     Возвращает TEXT("Maintain Y-Axis FOV")
78   Ветка AspectRatio_MaintainXFOV
78     Возвращает TEXT("Maintain X-Axis FOV")
79   Ветка AspectRatio_MajorAxisFOV
79     Возвращает TEXT("Maintain Major Axis FOV")
81 Возвращает TEXT("Invalid")
```

<a id="sym-107976"></a>

## UE::Cameras::ToDebugString

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 84 · function

```
FString UE::Cameras::ToDebugString(const ECameraProjectionMode::Type & FieldValue)
```

AST · строки 84–92

```
86 Выбор ветви — switch (FieldValue)
88   Ветка ECameraProjectionMode::Perspective
88     Возвращает TEXT("Perspective")
89   Ветка ECameraProjectionMode::Orthographic
89     Возвращает TEXT("Orthographic")
91 Возвращает TEXT("Invalid")
```

<a id="sym-107977"></a>

## UE::Cameras::FDebugTextDrawCommand::Execute

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 99 · prototype

```
void UE::Cameras::FDebugTextDrawCommand::Execute(FCanvas * Canvas,const FColor & DrawColor,const UFont * Font,FVector2f & InOutDrawPosition) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104937)

<a id="sym-107978"></a>

## UE::Cameras::FDebugTextNewLineCommand::Execute

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 108 · prototype

```
void UE::Cameras::FDebugTextNewLineCommand::Execute(FVector2f & InOutDrawPosition) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104938)

<a id="sym-107979"></a>

## UE::Cameras::FDebugTextSetColorCommand::Execute

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 116 · prototype

```
void UE::Cameras::FDebugTextSetColorCommand::Execute(FColor * OutDrawColor) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104939)

<a id="sym-107980"></a>

## UE::Cameras::FDebugTextRenderer::FDebugTextRenderer

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 143 · prototype

```
UE::Cameras::FDebugTextRenderer::FDebugTextRenderer(FCanvas * InCanvas,const FColor & InDrawColor,const UFont * InFont)
```

[Разбор связанной реализации](symbols-0105.md#sym-104940)

Комментарий исходника

```
Creates a new debug text renderer.
```

<a id="sym-107981"></a>

## UE::Cameras::FDebugTextRenderer::RenderText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 146 · prototype

```
void UE::Cameras::FDebugTextRenderer::RenderText(float StartingDrawY,const TStringView<TCHAR> TextView)
```

[Разбор связанной реализации](symbols-0105.md#sym-104941)

Комментарий исходника

```
Renders the given text to the canvas.
```

<a id="sym-107982"></a>

## UE::Cameras::FDebugTextRenderer::RenderText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 147 · prototype

```
void UE::Cameras::FDebugTextRenderer::RenderText(FVector2f StartingDrawPosition,const TStringView<TCHAR> TextView)
```

[Разбор связанной реализации](symbols-0105.md#sym-104942)

<a id="sym-107983"></a>

## UE::Cameras::FDebugTextRenderer::ExecuteCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 150 · prototype

```
void UE::Cameras::FDebugTextRenderer::ExecuteCommands(float StartingDrawY,FDebugTextCommandArray & Commands)
```

[Разбор связанной реализации](symbols-0105.md#sym-104946)

Комментарий исходника

```
Executes the given command queue.
```

<a id="sym-107984"></a>

## UE::Cameras::FDebugTextRenderer::ExecuteCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 151 · prototype

```
void UE::Cameras::FDebugTextRenderer::ExecuteCommands(FVector2f StartingDrawPosition,FDebugTextCommandArray & Commands)
```

[Разбор связанной реализации](symbols-0105.md#sym-104947)

<a id="sym-107985"></a>

## UE::Cameras::FDebugTextRenderer::GetEndDrawPosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 154 · function

```
FVector2f UE::Cameras::FDebugTextRenderer::GetEndDrawPosition() const
```

AST · строки 154–154

```
154 Возвращает NextDrawPosition
```

<a id="sym-107986"></a>

## UE::Cameras::FDebugTextRenderer::GetRightMargin

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 157 · function

```
float UE::Cameras::FDebugTextRenderer::GetRightMargin() const
```

AST · строки 157–157

```
157 Возвращает RightMargin
```

<a id="sym-107987"></a>

## UE::Cameras::FDebugTextRenderer::GetStringViewSize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 161 · prototype

```
float UE::Cameras::FDebugTextRenderer::GetStringViewSize(const UFont * Font,TStringView<TCHAR> TextView)
```

[Разбор связанной реализации](symbols-0105.md#sym-104951)

<a id="sym-107988"></a>

## UE::Cameras::FDebugTextRenderer::ParseText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 165 · prototype

```
void UE::Cameras::FDebugTextRenderer::ParseText(const TStringView<TCHAR> TextView,FDebugTextCommandArray & OutCommands)
```

[Разбор связанной реализации](symbols-0105.md#sym-104943)

<a id="sym-107989"></a>

## UE::Cameras::FDebugTextRenderer::ExecuteCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 166 · prototype

```
void UE::Cameras::FDebugTextRenderer::ExecuteCommands(FDebugTextCommandArray & Commands)
```

[Разбор связанной реализации](symbols-0105.md#sym-104944)

<a id="sym-107990"></a>

## UE::Cameras::FDebugTextRenderer::UpdateRightMargin

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 167 · prototype

```
void UE::Cameras::FDebugTextRenderer::UpdateRightMargin()
```

[Разбор связанной реализации](symbols-0105.md#sym-104945)

<a id="sym-107991"></a>

## UE::Cameras::FDebugTextRenderer::AddDrawCommand

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 169 · prototype

```
void UE::Cameras::FDebugTextRenderer::AddDrawCommand(const TCHAR * RangeStart,const TCHAR * RangeEnd,bool bNewLine,FDebugTextCommandArray & OutCommands)
```

[Разбор связанной реализации](symbols-0105.md#sym-104948)

<a id="sym-107992"></a>

## UE::Cameras::FDebugTextRenderer::AddTokenCommand

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 170 · prototype

```
void UE::Cameras::FDebugTextRenderer::AddTokenCommand(const TCHAR * RangeStart,const TCHAR * RangeEnd,FDebugTextCommandArray & OutCommands)
```

[Разбор связанной реализации](symbols-0105.md#sym-104949)

<a id="sym-107993"></a>

## UE::Cameras::FDebugTextRenderer::InterpretColor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/DebugTextRenderer.h, строка 172 · prototype

```
FColor UE::Cameras::FDebugTextRenderer::InterpretColor(const FString & ColorName)
```

[Разбор связанной реализации](symbols-0105.md#sym-104950)

<a id="sym-107994"></a>

## UE::Cameras::FPlayerControllersDebugBlock::FPlayerControllersDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/PlayerControllersDebugBlock.h, строка 25 · prototype

```
UE::Cameras::FPlayerControllersDebugBlock::FPlayerControllersDebugBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-107995"></a>

## UE::Cameras::FPlayerControllersDebugBlock::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/PlayerControllersDebugBlock.h, строка 27 · prototype

```
void UE::Cameras::FPlayerControllersDebugBlock::Initialize(UWorld * World)
```

[Разбор связанной реализации](symbols-0105.md#sym-104953)

<a id="sym-107996"></a>

## UE::Cameras::FPlayerControllersDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/PlayerControllersDebugBlock.h, строка 32 · prototype

```
void UE::Cameras::FPlayerControllersDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0105.md#sym-104954)

Комментарий исходника

```
FCameraDebugBlock interface.
```

<a id="sym-107997"></a>

## UE::Cameras::FPlayerControllersDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/PlayerControllersDebugBlock.h, строка 33 · prototype

```
void UE::Cameras::FPlayerControllersDebugBlock::OnSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104955)

<a id="sym-107998"></a>

## UE::Cameras::FPostProcessSettingsDebugBlock::FPostProcessSettingsDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/PostProcessSettingsDebugBlock.h, строка 23 · prototype

```
UE::Cameras::FPostProcessSettingsDebugBlock::FPostProcessSettingsDebugBlock()
```

Комментарий исходника

```
Creates a new post-process settings debug block.
```

<a id="sym-107999"></a>

## UE::Cameras::FPostProcessSettingsDebugBlock::FPostProcessSettingsDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/PostProcessSettingsDebugBlock.h, строка 25 · prototype

```
UE::Cameras::FPostProcessSettingsDebugBlock::FPostProcessSettingsDebugBlock(const FPostProcessSettingsCollection & InPostProcessSettings)
```

[Разбор связанной реализации](symbols-0105.md#sym-104958)

Комментарий исходника

```
Creates a new post-process settings debug block.
```

<a id="sym-108000"></a>

## UE::Cameras::FPostProcessSettingsDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/PostProcessSettingsDebugBlock.h, строка 29 · prototype

```
void UE::Cameras::FPostProcessSettingsDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0105.md#sym-104959)

