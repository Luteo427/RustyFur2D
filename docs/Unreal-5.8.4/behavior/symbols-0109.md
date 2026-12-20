# Записи 108001–109000

[По модулям](README.md) · [Предыдущий том](symbols-0108.md) · [Следующий том](symbols-0110.md)

<a id="sym-108001"></a>

## UE::Cameras::FPostProcessSettingsDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/PostProcessSettingsDebugBlock.h, строка 30 · prototype

```
void UE::Cameras::FPostProcessSettingsDebugBlock::OnSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104960)

<a id="sym-108002"></a>

## UE::Cameras::FRootCameraDebugBlock::BuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/RootCameraDebugBlock.h, строка 47 · prototype

```
void UE::Cameras::FRootCameraDebugBlock::BuildDebugBlocks(const FCameraSystemEvaluator & CameraSystem,const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

Комментарий исходника

```
Build all debug blocks for the last evaluation frame.
```

<a id="sym-108003"></a>

## UE::Cameras::FRootCameraDebugBlock::RootDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/RootCameraDebugBlock.h, строка 50 · prototype

```
void UE::Cameras::FRootCameraDebugBlock::RootDebugDraw(const FRootCameraDebugDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0105.md#sym-104962)

Комментарий исходника

```
Initiate the debug drawing.
```

<a id="sym-108004"></a>

## UE::Cameras::FRootCameraDebugBlock::GetDebugID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/RootCameraDebugBlock.h, строка 53 · function

```
const FCameraSystemDebugID & UE::Cameras::FRootCameraDebugBlock::GetDebugID() const
```

Границы Ctags · строки 53–53

```
53 Возвращает DebugID
```

<a id="sym-108005"></a>

## UE::Cameras::FRootCameraDebugBlock::ShouldDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/RootCameraDebugBlock.h, строка 58 · prototype

```
bool UE::Cameras::FRootCameraDebugBlock::ShouldDebugDraw(FCameraSystemDebugID InDebugID,bool bIsDefaultCameraSystem)
```

[Разбор связанной реализации](symbols-0105.md#sym-104964)

Комментарий исходника

```
Checks whether the debug data with the given ID would be drawn on screen.
```

<a id="sym-108006"></a>

## UE::Cameras::FRootCameraDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/RootCameraDebugBlock.h, строка 63 · prototype

```
void UE::Cameras::FRootCameraDebugBlock::OnSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104963)

Комментарий исходника

```
FCameraDebugBlock interface.
```

<a id="sym-108007"></a>

## UE::Cameras::FVariableTableDebugBlock::FVariableTableDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/VariableTableDebugBlock.h, строка 24 · prototype

```
UE::Cameras::FVariableTableDebugBlock::FVariableTableDebugBlock()
```

Комментарий исходника

```
Creates a new variable table debug block.
```

<a id="sym-108008"></a>

## UE::Cameras::FVariableTableDebugBlock::FVariableTableDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/VariableTableDebugBlock.h, строка 26 · prototype

```
UE::Cameras::FVariableTableDebugBlock::FVariableTableDebugBlock(const FCameraVariableTable & InVariableTable)
```

[Разбор связанной реализации](symbols-0105.md#sym-104966)

Комментарий исходника

```
Creates a new variable table debug block.
```

<a id="sym-108009"></a>

## UE::Cameras::FVariableTableDebugBlock::WithShowVariableIDsCVar

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/VariableTableDebugBlock.h, строка 29 · function

```
FVariableTableDebugBlock & UE::Cameras::FVariableTableDebugBlock::WithShowVariableIDsCVar(const TCHAR * InShowVariableIDsCVarName)
```

Границы Ctags · строки 29–33

```
31 Записывает в ShowVariableIDsCVarName значение InShowVariableIDsCVarName
32 Возвращает *this
```

<a id="sym-108010"></a>

## UE::Cameras::FVariableTableDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/VariableTableDebugBlock.h, строка 37 · prototype

```
void UE::Cameras::FVariableTableDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0105.md#sym-104969)

<a id="sym-108011"></a>

## UE::Cameras::FVariableTableDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/VariableTableDebugBlock.h, строка 38 · prototype

```
void UE::Cameras::FVariableTableDebugBlock::OnSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104970)

<a id="sym-108012"></a>

## UE::Cameras::FVariableTableDebugBlock::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/VariableTableDebugBlock.h, строка 40 · prototype

```
void UE::Cameras::FVariableTableDebugBlock::Initialize(const FCameraVariableTable & InVariableTable)
```

[Разбор связанной реализации](symbols-0105.md#sym-104967)

<a id="sym-108013"></a>

## UE::Cameras::FViewfinderDebugBlock::FViewfinderDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/ViewfinderDebugBlock.h, строка 18 · prototype

```
UE::Cameras::FViewfinderDebugBlock::FViewfinderDebugBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-108014"></a>

## UE::Cameras::FViewfinderDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Debug/ViewfinderDebugBlock.h, строка 22 · prototype

```
void UE::Cameras::FViewfinderDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0105.md#sym-104973)

<a id="sym-108015"></a>

## UBlueprintCameraDirectorEvaluator::ActivateCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 67 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UBlueprintCameraDirectorEvaluator::ActivateCameraDirector(UObject * EvaluationContextOwner,const FBlueprintCameraDirectorActivateParams & Params)
```

Явное объявление · строки 67–67

```
67 Объявляет событие UBlueprintCameraDirectorEvaluator::ActivateCameraDirector для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-108016"></a>

## UBlueprintCameraDirectorEvaluator::DeactivateCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 76 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS void UBlueprintCameraDirectorEvaluator::DeactivateCameraDirector(UObject * EvaluationContextOwner,const FBlueprintCameraDirectorDeactivateParams & Params)
```

Явное объявление · строки 76–76

```
76 Объявляет событие UBlueprintCameraDirectorEvaluator::DeactivateCameraDirector для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-108017"></a>

## UBlueprintCameraDirectorEvaluator::RunCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 85 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS void UBlueprintCameraDirectorEvaluator::RunCameraDirector(float DeltaTime,UObject * EvaluationContextOwner,const FBlueprintCameraDirectorEvaluationParams & Params)
```

Явное объявление · строки 85–85

```
85 Объявляет событие UBlueprintCameraDirectorEvaluator::RunCameraDirector для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-108018"></a>

## UBlueprintCameraDirectorEvaluator::AddChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 91 · prototype

```
FName UBlueprintCameraDirectorEvaluator::AddChildEvaluationContext(UObject * ChildEvaluationContextOwner)
```

Явное объявление · строки 91–91

```
91 Объявляет событие UBlueprintCameraDirectorEvaluator::AddChildEvaluationContext для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-108019"></a>

## UBlueprintCameraDirectorEvaluator::RemoveChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 94 · prototype

```
bool UBlueprintCameraDirectorEvaluator::RemoveChildEvaluationContext(UObject * ChildEvaluationContextOwner,FName ChildSlotName)
```

Явное объявление · строки 94–94

```
94 Объявляет событие UBlueprintCameraDirectorEvaluator::RemoveChildEvaluationContext для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-108020"></a>

## UBlueprintCameraDirectorEvaluator::RunChildCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 97 · prototype

```
bool UBlueprintCameraDirectorEvaluator::RunChildCameraDirector(float DeltaTime,FName ChildSlotName)
```

[Разбор связанной реализации](symbols-0105.md#sym-104992)

<a id="sym-108021"></a>

## UBlueprintCameraDirectorEvaluator::ActivatePersistentBaseCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 103 · prototype

```
void UBlueprintCameraDirectorEvaluator::ActivatePersistentBaseCameraRig(UCameraRigAsset * CameraRigPrefab)
```

[Разбор связанной реализации](symbols-0105.md#sym-104993)

Комментарий исходника

```
Activates the given camera rig prefab in the base layer.
```

<a id="sym-108022"></a>

## UBlueprintCameraDirectorEvaluator::ActivatePersistentGlobalCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 107 · prototype

```
void UBlueprintCameraDirectorEvaluator::ActivatePersistentGlobalCameraRig(UCameraRigAsset * CameraRigPrefab)
```

[Разбор связанной реализации](symbols-0105.md#sym-104994)

Комментарий исходника

```
Activates the given camera rig prefab in the global layer.
```

<a id="sym-108023"></a>

## UBlueprintCameraDirectorEvaluator::ActivatePersistentVisualCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 111 · prototype

```
void UBlueprintCameraDirectorEvaluator::ActivatePersistentVisualCameraRig(UCameraRigAsset * CameraRigPrefab)
```

[Разбор связанной реализации](symbols-0105.md#sym-104995)

Комментарий исходника

```
Activates the given camera rig prefab in the visual layer.
```

<a id="sym-108024"></a>

## UBlueprintCameraDirectorEvaluator::DeactivatePersistentBaseCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 115 · prototype

```
void UBlueprintCameraDirectorEvaluator::DeactivatePersistentBaseCameraRig(UCameraRigAsset * CameraRigPrefab)
```

[Разбор связанной реализации](symbols-0105.md#sym-104996)

Комментарий исходника

```
Deactivates the given camera rig prefab in the base layer.
```

<a id="sym-108025"></a>

## UBlueprintCameraDirectorEvaluator::DeactivatePersistentGlobalCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 119 · prototype

```
void UBlueprintCameraDirectorEvaluator::DeactivatePersistentGlobalCameraRig(UCameraRigAsset * CameraRigPrefab)
```

[Разбор связанной реализации](symbols-0105.md#sym-104997)

Комментарий исходника

```
Deactivates the given camera rig prefab in the global layer.
```

<a id="sym-108026"></a>

## UBlueprintCameraDirectorEvaluator::DeactivatePersistentVisualCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 123 · prototype

```
void UBlueprintCameraDirectorEvaluator::DeactivatePersistentVisualCameraRig(UCameraRigAsset * CameraRigPrefab)
```

[Разбор связанной реализации](symbols-0105.md#sym-104998)

Комментарий исходника

```
Deactivates the given camera rig prefab in the visual layer.
```

<a id="sym-108027"></a>

## UBlueprintCameraDirectorEvaluator::ActivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 129 · prototype

```
void UBlueprintCameraDirectorEvaluator::ActivateCameraRig(UCameraRigAsset * CameraRig,bool bForceNewInstance=false)
```

[Разбор связанной реализации](symbols-0105.md#sym-104999)

Комментарий исходника

```
Specifies a camera rig to be active this frame.
```

<a id="sym-108028"></a>

## UBlueprintCameraDirectorEvaluator::ActivateCameraRigViaProxy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 136 · prototype

```
void UBlueprintCameraDirectorEvaluator::ActivateCameraRigViaProxy(UCameraRigProxyAsset * CameraRigProxy,bool bForceNewInstance=false)
```

[Разбор связанной реализации](symbols-0105.md#sym-105000)

Комментарий исходника

```
Specifies a camera rig to be active this frame, via a proxy which is later resolved
via the proxy table of the Blueprint camera director.
```

<a id="sym-108029"></a>

## UBlueprintCameraDirectorEvaluator::ResolveCameraRigProxy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 142 · prototype

```
UCameraRigAsset * UBlueprintCameraDirectorEvaluator::ResolveCameraRigProxy(const UCameraRigProxyAsset * CameraRigProxy) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105001)

Комментарий исходника

```
Resolves the camera rig proxy using the camera director's proxy table.
```

<a id="sym-108030"></a>

## UBlueprintCameraDirectorEvaluator::FindEvaluationContextOwnerActor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 152 · prototype

```
AActor * UBlueprintCameraDirectorEvaluator::FindEvaluationContextOwnerActor(TSubclassOf<AActor> ActorClass) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105002)

Комментарий исходника

```
A utility function that tries to find if an actor owns the evaluation context.
Handles the situation where the evaluation context is an actor component (like a
UGameplayCameraComponent) or an actor itself.
```

<a id="sym-108031"></a>

## UBlueprintCameraDirectorEvaluator::GetInitialContextResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 156 · prototype

```
FBlueprintCameraEvaluationDataRef UBlueprintCameraDirectorEvaluator::GetInitialContextResult() const
```

[Разбор связанной реализации](symbols-0106.md#sym-105003)

Комментарий исходника

```
Gets the shared evaluation context data.
```

<a id="sym-108032"></a>

## UBlueprintCameraDirectorEvaluator::GetConditionalContextResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 160 · prototype

```
FBlueprintCameraEvaluationDataRef UBlueprintCameraDirectorEvaluator::GetConditionalContextResult(ECameraEvaluationDataCondition Condition) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105004)

Комментарий исходника

```
Gets the evaluation context data for a sub-set of camera rigs.
```

<a id="sym-108033"></a>

## UBlueprintCameraDirectorEvaluator::GetWorld

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 165 · prototype

```
UWorld * UBlueprintCameraDirectorEvaluator::GetWorld() const
```

[Разбор связанной реализации](symbols-0106.md#sym-105005)

Комментарий исходника

```
UObject interface.
```

<a id="sym-108034"></a>

## UBlueprintCameraDirectorEvaluator::ImplementsGetWorld

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 167 · function

```
bool UBlueprintCameraDirectorEvaluator::ImplementsGetWorld() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 167–167

```
167 Возвращает true
```

<a id="sym-108035"></a>

## UBlueprintCameraDirectorEvaluator::GetEvaluationResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 177 · function

```
const FCameraDirectorEvaluationResult & UBlueprintCameraDirectorEvaluator::GetEvaluationResult() const
```

Границы Ctags · строки 177–177

```
177 Возвращает EvaluationResult
```

<a id="sym-108036"></a>

## UBlueprintCameraDirectorEvaluator::NativeInitializeCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 182 · prototype

```
void UBlueprintCameraDirectorEvaluator::NativeInitializeCameraDirector(UE::Cameras::FCameraDirectorEvaluator * InOwningDirectorEvaluator,const UE::Cameras::FCameraDirectorInitializeParams & Params)
```

[Разбор связанной реализации](symbols-0106.md#sym-105006)

Комментарий исходника

```
Initialize this camera director evaluator.
```

<a id="sym-108037"></a>

## UBlueprintCameraDirectorEvaluator::NativeAbandonCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 185 · prototype

```
void UBlueprintCameraDirectorEvaluator::NativeAbandonCameraDirector()
```

[Разбор связанной реализации](symbols-0106.md#sym-105007)

Комментарий исходника

```
Abandon this camera director evalutor.
```

<a id="sym-108038"></a>

## UBlueprintCameraDirectorEvaluator::NativeActivateCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 190 · prototype

```
void UBlueprintCameraDirectorEvaluator::NativeActivateCameraDirector(const UE::Cameras::FCameraDirectorActivateParams & Params)
```

[Разбор связанной реализации](symbols-0106.md#sym-105008)

Комментарий исходника

```
Native wrapper for ActivateCameraDirector.
```

<a id="sym-108039"></a>

## UBlueprintCameraDirectorEvaluator::NativeDeactivateCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 193 · prototype

```
void UBlueprintCameraDirectorEvaluator::NativeDeactivateCameraDirector(const UE::Cameras::FCameraDirectorDeactivateParams & Params)
```

[Разбор связанной реализации](symbols-0106.md#sym-105009)

Комментарий исходника

```
Native wrapper for DeactivateCameraDirector.
```

<a id="sym-108040"></a>

## UBlueprintCameraDirectorEvaluator::NativeRunCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 196 · prototype

```
void UBlueprintCameraDirectorEvaluator::NativeRunCameraDirector(const UE::Cameras::FCameraDirectorEvaluationParams & Params)
```

[Разбор связанной реализации](symbols-0106.md#sym-105010)

Комментарий исходника

```
Native wrapper for RunCameraDirector.
```

<a id="sym-108041"></a>

## UBlueprintCameraDirectorEvaluator::NativeAddChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 198 · prototype

```
bool UBlueprintCameraDirectorEvaluator::NativeAddChildEvaluationContext(UObject * ChildEvaluationContextOwner)
```

[Разбор связанной реализации](symbols-0106.md#sym-105011)

<a id="sym-108042"></a>

## UBlueprintCameraDirectorEvaluator::NativeRemoveChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 200 · prototype

```
bool UBlueprintCameraDirectorEvaluator::NativeRemoveChildEvaluationContext(UObject * ChildEvaluationContextOwner)
```

[Разбор связанной реализации](symbols-0106.md#sym-105012)

<a id="sym-108043"></a>

## UBlueprintCameraDirector::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 237 · prototype

```
FCameraDirectorEvaluatorPtr UBlueprintCameraDirector::OnBuildEvaluator(FCameraDirectorEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105014)

Комментарий исходника

```
UCameraDirector interface.
```

<a id="sym-108044"></a>

## UBlueprintCameraDirector::OnBuildCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 238 · prototype

```
void UBlueprintCameraDirector::OnBuildCameraDirector(UE::Cameras::FCameraBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-0106.md#sym-105015)

<a id="sym-108045"></a>

## UBlueprintCameraDirector::OnGatherRigUsageInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 239 · prototype

```
void UBlueprintCameraDirector::OnGatherRigUsageInfo(FCameraDirectorRigUsageInfo & UsageInfo) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105016)

<a id="sym-108046"></a>

## UBlueprintCameraDirector::OnExtendAssetRegistryTags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/BlueprintCameraDirector.h, строка 240 · prototype

```
void UBlueprintCameraDirector::OnExtendAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105017)

<a id="sym-108047"></a>

## UCameraDirectorStateTreeSchema::UCameraDirectorStateTreeSchema

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/CameraDirectorStateTreeSchema.h, строка 41 · prototype

```
UE_API UCameraDirectorStateTreeSchema::UCameraDirectorStateTreeSchema()
```

[Разбор связанной реализации](symbols-0106.md#sym-105018)

<a id="sym-108048"></a>

## UCameraDirectorStateTreeSchema::IsStructAllowed

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/CameraDirectorStateTreeSchema.h, строка 46 · prototype

```
UE_API bool UCameraDirectorStateTreeSchema::IsStructAllowed(const UScriptStruct * InScriptStruct) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105019)

Комментарий исходника

```
UStateTreeSchema interface.
```

<a id="sym-108049"></a>

## UCameraDirectorStateTreeSchema::IsClassAllowed

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/CameraDirectorStateTreeSchema.h, строка 47 · prototype

```
UE_API bool UCameraDirectorStateTreeSchema::IsClassAllowed(const UClass * InScriptStruct) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105020)

<a id="sym-108050"></a>

## UCameraDirectorStateTreeSchema::IsExternalItemAllowed

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/CameraDirectorStateTreeSchema.h, строка 48 · prototype

```
UE_API bool UCameraDirectorStateTreeSchema::IsExternalItemAllowed(const UStruct & InStruct) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105021)

<a id="sym-108051"></a>

## UCameraDirectorStateTreeSchema::GetContextDataDescs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/CameraDirectorStateTreeSchema.h, строка 49 · function

```
TConstArrayView<FStateTreeExternalDataDesc> UCameraDirectorStateTreeSchema::GetContextDataDescs() const
```

AST · строки 49–49

```
49 Возвращает ContextDataDescs
```

<a id="sym-108052"></a>

## FCameraDirectorStateTreeEvaluationData::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/CameraDirectorStateTreeSchema.h, строка 74 · prototype

```
UE_API void FCameraDirectorStateTreeEvaluationData::Reset()
```

[Разбор связанной реализации](symbols-0106.md#sym-105022)

Комментарий исходника

```
Reset this evaluation data for a new frame.
```

<a id="sym-108053"></a>

## UPriorityQueueCameraDirector::UPriorityQueueCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/PriorityQueueCameraDirector.h, строка 21 · prototype

```
UPriorityQueueCameraDirector::UPriorityQueueCameraDirector(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105029)

<a id="sym-108054"></a>

## UPriorityQueueCameraDirector::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/PriorityQueueCameraDirector.h, строка 26 · prototype

```
FCameraDirectorEvaluatorPtr UPriorityQueueCameraDirector::OnBuildEvaluator(FCameraDirectorEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105030)

Комментарий исходника

```
UCameraDirector interface.
```

<a id="sym-108055"></a>

## UE::Cameras::IPriorityQueueEntry::~IPriorityQueueEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/PriorityQueueCameraDirector.h, строка 39 · prototype

```
UE::Cameras::IPriorityQueueEntry::~IPriorityQueueEntry()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-108056"></a>

## UE::Cameras::IPriorityQueueEntry::GetPriority

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/PriorityQueueCameraDirector.h, строка 42 · prototype

```
int32 UE::Cameras::IPriorityQueueEntry::GetPriority()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-108057"></a>

## UE::Cameras::FPriorityQueueCameraDirectorEvaluator::AddChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/PriorityQueueCameraDirector.h, строка 62 · prototype

```
void UE::Cameras::FPriorityQueueCameraDirectorEvaluator::AddChildEvaluationContext(TSharedRef<FCameraEvaluationContext> InContext,int32 Priority)
```

Комментарий исходника

```
Adds a sub-director with the given fixed priority.
```

<a id="sym-108058"></a>

## UE::Cameras::FPriorityQueueCameraDirectorEvaluator::AddChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/PriorityQueueCameraDirector.h, строка 69 · prototype

```
void UE::Cameras::FPriorityQueueCameraDirectorEvaluator::AddChildEvaluationContext(TSharedRef<FCameraEvaluationContext> InContext,IPriorityQueueEntry * PriorityEntry)
```

[Разбор связанной реализации](symbols-0106.md#sym-105025)

Комментарий исходника

```
Adds a sub-director with the given dynamic priority.
It's customary to have the evaluation context itself implement the IPriorityQueueEntry interface, and therefore passing
the pointer twice to the function.
```

<a id="sym-108059"></a>

## UE::Cameras::FPriorityQueueCameraDirectorEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/PriorityQueueCameraDirector.h, строка 73 · prototype

```
void UE::Cameras::FPriorityQueueCameraDirectorEvaluator::OnRun(const FCameraDirectorEvaluationParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105028)

<a id="sym-108060"></a>

## UE::Cameras::FPriorityQueueCameraDirectorEvaluator::OnAddChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/PriorityQueueCameraDirector.h, строка 75 · prototype

```
void UE::Cameras::FPriorityQueueCameraDirectorEvaluator::OnAddChildEvaluationContext(const FChildContextManulationParams & Params,FChildContextManulationResult & Result)
```

[Разбор связанной реализации](symbols-0106.md#sym-105026)

<a id="sym-108061"></a>

## UE::Cameras::FPriorityQueueCameraDirectorEvaluator::OnRemoveChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/PriorityQueueCameraDirector.h, строка 76 · prototype

```
void UE::Cameras::FPriorityQueueCameraDirectorEvaluator::OnRemoveChildEvaluationContext(const FChildContextManulationParams & Params,FChildContextManulationResult & Result)
```

[Разбор связанной реализации](symbols-0106.md#sym-105027)

<a id="sym-108062"></a>

## UE::Cameras::FPriorityQueueCameraDirectorEvaluator::FEntry::GetPriority

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/PriorityQueueCameraDirector.h, строка 86 · prototype

```
int32 UE::Cameras::FPriorityQueueCameraDirectorEvaluator::FEntry::GetPriority() const
```

[Разбор связанной реализации](symbols-0106.md#sym-105023)

<a id="sym-108063"></a>

## USingleCameraDirector::USingleCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/SingleCameraDirector.h, строка 19 · prototype

```
USingleCameraDirector::USingleCameraDirector(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105032)

<a id="sym-108064"></a>

## USingleCameraDirector::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/SingleCameraDirector.h, строка 24 · prototype

```
FCameraDirectorEvaluatorPtr USingleCameraDirector::OnBuildEvaluator(FCameraDirectorEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105033)

Комментарий исходника

```
UCameraDirector interface.
```

<a id="sym-108065"></a>

## USingleCameraDirector::OnBuildCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/SingleCameraDirector.h, строка 25 · prototype

```
void USingleCameraDirector::OnBuildCameraDirector(UE::Cameras::FCameraBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-0106.md#sym-105034)

<a id="sym-108066"></a>

## USingleCameraDirector::OnGatherRigUsageInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/SingleCameraDirector.h, строка 26 · prototype

```
void USingleCameraDirector::OnGatherRigUsageInfo(FCameraDirectorRigUsageInfo & UsageInfo) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105035)

<a id="sym-108067"></a>

## UStateTreeCameraDirector::UStateTreeCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/StateTreeCameraDirector.h, строка 21 · prototype

```
UStateTreeCameraDirector::UStateTreeCameraDirector(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105047)

<a id="sym-108068"></a>

## UStateTreeCameraDirector::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/StateTreeCameraDirector.h, строка 26 · prototype

```
FCameraDirectorEvaluatorPtr UStateTreeCameraDirector::OnBuildEvaluator(FCameraDirectorEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105048)

Комментарий исходника

```
UCameraDirector interface.
```

<a id="sym-108069"></a>

## UStateTreeCameraDirector::OnBuildCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/StateTreeCameraDirector.h, строка 27 · prototype

```
void UStateTreeCameraDirector::OnBuildCameraDirector(UE::Cameras::FCameraBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-0106.md#sym-105049)

<a id="sym-108070"></a>

## UStateTreeCameraDirector::OnGatherRigUsageInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/StateTreeCameraDirector.h, строка 28 · prototype

```
void UStateTreeCameraDirector::OnGatherRigUsageInfo(FCameraDirectorRigUsageInfo & UsageInfo) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105050)

<a id="sym-108071"></a>

## UStateTreeCameraDirector::OnExtendAssetRegistryTags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/StateTreeCameraDirector.h, строка 29 · prototype

```
void UStateTreeCameraDirector::OnExtendAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105051)

<a id="sym-108072"></a>

## FGameplayCamerasActivateCameraRigTask::GetInstanceDataType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/StateTreeCameraDirectorTasks.h, строка 34 · function

```
const UStruct * FGameplayCamerasActivateCameraRigTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-108073"></a>

## FGameplayCamerasActivateCameraRigTask::Link

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/StateTreeCameraDirectorTasks.h, строка 35 · prototype

```
bool FGameplayCamerasActivateCameraRigTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0106.md#sym-105052)

<a id="sym-108074"></a>

## FGameplayCamerasActivateCameraRigTask::EnterState

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/StateTreeCameraDirectorTasks.h, строка 36 · prototype

```
EStateTreeRunStatus FGameplayCamerasActivateCameraRigTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105053)

<a id="sym-108075"></a>

## FGameplayCamerasActivateCameraRigTask::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/StateTreeCameraDirectorTasks.h, строка 37 · prototype

```
EStateTreeRunStatus FGameplayCamerasActivateCameraRigTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105054)

<a id="sym-108076"></a>

## FGameplayCamerasActivateCameraRigTask::UpdateResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/StateTreeCameraDirectorTasks.h, строка 41 · prototype

```
bool FGameplayCamerasActivateCameraRigTask::UpdateResult(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105055)

<a id="sym-108077"></a>

## FGameplayCamerasActivateCameraRigViaProxyTask::GetInstanceDataType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/StateTreeCameraDirectorTasks.h, строка 80 · function

```
const UStruct * FGameplayCamerasActivateCameraRigViaProxyTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-108078"></a>

## FGameplayCamerasActivateCameraRigViaProxyTask::Link

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/StateTreeCameraDirectorTasks.h, строка 81 · prototype

```
bool FGameplayCamerasActivateCameraRigViaProxyTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0106.md#sym-105056)

<a id="sym-108079"></a>

## FGameplayCamerasActivateCameraRigViaProxyTask::EnterState

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/StateTreeCameraDirectorTasks.h, строка 82 · prototype

```
EStateTreeRunStatus FGameplayCamerasActivateCameraRigViaProxyTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105057)

<a id="sym-108080"></a>

## FGameplayCamerasActivateCameraRigViaProxyTask::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/StateTreeCameraDirectorTasks.h, строка 83 · prototype

```
EStateTreeRunStatus FGameplayCamerasActivateCameraRigViaProxyTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105058)

<a id="sym-108081"></a>

## FGameplayCamerasActivateCameraRigViaProxyTask::UpdateResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Directors/StateTreeCameraDirectorTasks.h, строка 87 · prototype

```
bool FGameplayCamerasActivateCameraRigViaProxyTask::UpdateResult(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105059)

<a id="sym-108082"></a>

## UActivateCameraRigFunctions::ActivatePersistentBaseCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/ActivateCameraRigFunctions.h, строка 32 · prototype

```
void UActivateCameraRigFunctions::ActivatePersistentBaseCameraRig(UObject * WorldContextObject,APlayerController * PlayerController,UCameraRigAsset * CameraRig)
```

[Разбор связанной реализации](symbols-0106.md#sym-105060)

Комментарий исходника

```
Activates the given camera rig prefab in the base layer.
```

<a id="sym-108083"></a>

## UActivateCameraRigFunctions::ActivatePersistentGlobalCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/ActivateCameraRigFunctions.h, строка 36 · prototype

```
void UActivateCameraRigFunctions::ActivatePersistentGlobalCameraRig(UObject * WorldContextObject,APlayerController * PlayerController,UCameraRigAsset * CameraRig)
```

[Разбор связанной реализации](symbols-0106.md#sym-105061)

Комментарий исходника

```
Activates the given camera rig prefab in the global layer.
```

<a id="sym-108084"></a>

## UActivateCameraRigFunctions::ActivatePersistentVisualCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/ActivateCameraRigFunctions.h, строка 40 · prototype

```
void UActivateCameraRigFunctions::ActivatePersistentVisualCameraRig(UObject * WorldContextObject,APlayerController * PlayerController,UCameraRigAsset * CameraRig)
```

[Разбор связанной реализации](symbols-0106.md#sym-105062)

Комментарий исходника

```
Activates the given camera rig prefab in the visual layer.
```

<a id="sym-108085"></a>

## UActivateCameraRigFunctions::ActivateCameraRigImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/ActivateCameraRigFunctions.h, строка 45 · prototype

```
void UActivateCameraRigFunctions::ActivateCameraRigImpl(UObject * WorldContextObject,APlayerController * PlayerController,UCameraRigAsset * CameraRig,ECameraRigLayer EvaluationLayer)
```

[Разбор связанной реализации](symbols-0106.md#sym-105063)

Комментарий исходника

```
Activates the given camera rig in the given layer. Should not be used with Main layer.
```

<a id="sym-108086"></a>

## UE::Cameras::FActorCameraEvaluationContext::FActorCameraEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/ActorCameraEvaluationContext.h, строка 28 · prototype

```
UE::Cameras::FActorCameraEvaluationContext::FActorCameraEvaluationContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-108087"></a>

## UE::Cameras::FActorCameraEvaluationContext::FActorCameraEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/ActorCameraEvaluationContext.h, строка 29 · prototype

```
UE::Cameras::FActorCameraEvaluationContext::FActorCameraEvaluationContext(UCameraComponent * InCameraComponent)
```

[Разбор связанной реализации](symbols-0106.md#sym-105065)

<a id="sym-108088"></a>

## UE::Cameras::FActorCameraEvaluationContext::FActorCameraEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/ActorCameraEvaluationContext.h, строка 30 · prototype

```
UE::Cameras::FActorCameraEvaluationContext::FActorCameraEvaluationContext(AActor * InActor)
```

[Разбор связанной реализации](symbols-0106.md#sym-105066)

<a id="sym-108089"></a>

## UE::Cameras::FActorCameraEvaluationContext::ApplyMinimalViewInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/ActorCameraEvaluationContext.h, строка 34 · prototype

```
void UE::Cameras::FActorCameraEvaluationContext::ApplyMinimalViewInfo(const FMinimalViewInfo & ViewInfo,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105070)

<a id="sym-108090"></a>

## UE::Cameras::FActorCameraEvaluationContext::MakeCameraComponentCameraAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/ActorCameraEvaluationContext.h, строка 38 · prototype

```
UCameraAsset * UE::Cameras::FActorCameraEvaluationContext::MakeCameraComponentCameraAsset(UObject * OuterObject)
```

[Разбор связанной реализации](symbols-0106.md#sym-105067)

<a id="sym-108091"></a>

## UE::Cameras::FActorCameraEvaluationContext::MakeCalcCameraActorCameraAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/ActorCameraEvaluationContext.h, строка 39 · prototype

```
UCameraAsset * UE::Cameras::FActorCameraEvaluationContext::MakeCalcCameraActorCameraAsset(UObject * OuterObject)
```

[Разбор связанной реализации](symbols-0106.md#sym-105068)

<a id="sym-108092"></a>

## UE::Cameras::FActorCameraEvaluationContext::MakeSimpleCameraAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/ActorCameraEvaluationContext.h, строка 40 · prototype

```
UCameraAsset * UE::Cameras::FActorCameraEvaluationContext::MakeSimpleCameraAsset(UObject * OuterObject,UCameraNode * RootNode)
```

[Разбор связанной реализации](symbols-0106.md#sym-105069)

<a id="sym-108093"></a>

## UCameraComponentCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/ActorCameraEvaluationContext.h, строка 59 · prototype

```
FCameraNodeEvaluatorPtr UCameraComponentCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105075)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108094"></a>

## UCalcCameraActorCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/ActorCameraEvaluationContext.h, строка 75 · prototype

```
FCameraNodeEvaluatorPtr UCalcCameraActorCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105076)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108095"></a>

## FBlueprintCameraEvaluationDataRef::FBlueprintCameraEvaluationDataRef

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 36 · prototype

```
UE_API FBlueprintCameraEvaluationDataRef::FBlueprintCameraEvaluationDataRef()
```

[Разбор связанной реализации](symbols-0106.md#sym-105079)

<a id="sym-108096"></a>

## FBlueprintCameraEvaluationDataRef::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 38 · function

```
bool FBlueprintCameraEvaluationDataRef::IsValid() const
```

Результат определяет оператор != для левого операнда Result и правого операнда nullptr.

AST · строки 38–38

```
38 Возвращает Result != nullptr
```

<a id="sym-108097"></a>

## FBlueprintCameraEvaluationDataRef::GetResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 40 · function

```
FCameraNodeEvaluationResult * FBlueprintCameraEvaluationDataRef::GetResult() const
```

AST · строки 40–40

```
40 Возвращает Result
```

<a id="sym-108098"></a>

## FBlueprintCameraEvaluationDataRef::MakeExternalRef

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 44 · prototype

```
UE_API FBlueprintCameraEvaluationDataRef FBlueprintCameraEvaluationDataRef::MakeExternalRef(FCameraNodeEvaluationResult * InResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105077)

<a id="sym-108099"></a>

## FBlueprintCameraEvaluationDataRef::MakeOwningRef

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 45 · prototype

```
UE_API FBlueprintCameraEvaluationDataRef FBlueprintCameraEvaluationDataRef::MakeOwningRef()
```

[Разбор связанной реализации](symbols-0106.md#sym-105078)

<a id="sym-108100"></a>

## UBlueprintCameraEvaluationDataFunctionLibrary::MakeCameraEvaluationData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 68 · prototype

```
FBlueprintCameraEvaluationDataRef UBlueprintCameraEvaluationDataFunctionLibrary::MakeCameraEvaluationData()
```

[Разбор связанной реализации](symbols-0106.md#sym-105080)

Комментарий исходника

```
Creates a camera evaluation data.
```

<a id="sym-108101"></a>

## UBlueprintCameraEvaluationDataFunctionLibrary::GetCameraPose

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 74 · prototype

```
FBlueprintCameraPose UBlueprintCameraEvaluationDataFunctionLibrary::GetCameraPose(const FBlueprintCameraEvaluationDataRef & CameraData)
```

[Разбор связанной реализации](symbols-0106.md#sym-105081)

Комментарий исходника

```
Gets the camera pose.
```

<a id="sym-108102"></a>

## UBlueprintCameraEvaluationDataFunctionLibrary::SetCameraPose

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 78 · prototype

```
void UBlueprintCameraEvaluationDataFunctionLibrary::SetCameraPose(const FBlueprintCameraEvaluationDataRef & CameraData,const FBlueprintCameraPose & CameraPose)
```

[Разбор связанной реализации](symbols-0106.md#sym-105082)

Комментарий исходника

```
Sets the camera pose.
```

<a id="sym-108103"></a>

## UBlueprintCameraEvaluationDataFunctionLibrary::BlendCameraEvaluationData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 84 · prototype

```
void UBlueprintCameraEvaluationDataFunctionLibrary::BlendCameraEvaluationData(const FBlueprintCameraEvaluationDataRef & FromCameraData,const FBlueprintCameraEvaluationDataRef & ToCameraData,float Factor)
```

[Разбор связанной реализации](symbols-0106.md#sym-105083)

Комментарий исходника

```
Interpolates one camera data towards another.
```

<a id="sym-108104"></a>

## UBlueprintCameraEvaluationDataFunctionLibrary::SetDefaultCameraRigParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 88 · prototype

```
void UBlueprintCameraEvaluationDataFunctionLibrary::SetDefaultCameraRigParameters(const FBlueprintCameraEvaluationDataRef & CameraData,const UCameraRigAsset * CameraRig)
```

[Разбор связанной реализации](symbols-0106.md#sym-105084)

Комментарий исходника

```
Sets the default values for all parameters in the given camera rig.
```

<a id="sym-108105"></a>

## UBlueprintCameraVariableTableFunctionLibrary::GetBooleanCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 103 · prototype

```
bool UBlueprintCameraVariableTableFunctionLibrary::GetBooleanCameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UBooleanCameraVariable * Variable)
```

[Разбор связанной реализации](symbols-0106.md#sym-105085)

Комментарий исходника

```
Gets a camera variable's value from the given table.
```

<a id="sym-108106"></a>

## UBlueprintCameraVariableTableFunctionLibrary::GetInteger32CameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 107 · prototype

```
int32 UBlueprintCameraVariableTableFunctionLibrary::GetInteger32CameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UInteger32CameraVariable * Variable)
```

[Разбор связанной реализации](symbols-0106.md#sym-105086)

Комментарий исходника

```
Gets a camera variable's value from the given table.
```

<a id="sym-108107"></a>

## UBlueprintCameraVariableTableFunctionLibrary::GetFloatCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 111 · prototype

```
float UBlueprintCameraVariableTableFunctionLibrary::GetFloatCameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UFloatCameraVariable * Variable)
```

[Разбор связанной реализации](symbols-0106.md#sym-105087)

Комментарий исходника

```
Gets a camera variable's value from the given table.
```

<a id="sym-108108"></a>

## UBlueprintCameraVariableTableFunctionLibrary::GetDoubleCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 115 · prototype

```
double UBlueprintCameraVariableTableFunctionLibrary::GetDoubleCameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UDoubleCameraVariable * Variable)
```

[Разбор связанной реализации](symbols-0106.md#sym-105088)

Комментарий исходника

```
Gets a camera variable's value from the given table.
```

<a id="sym-108109"></a>

## UBlueprintCameraVariableTableFunctionLibrary::GetVector2CameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 119 · prototype

```
FVector2D UBlueprintCameraVariableTableFunctionLibrary::GetVector2CameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UVector2dCameraVariable * Variable)
```

[Разбор связанной реализации](symbols-0106.md#sym-105089)

Комментарий исходника

```
Gets a camera variable's value from the given table.
```

<a id="sym-108110"></a>

## UBlueprintCameraVariableTableFunctionLibrary::GetVector3CameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 123 · prototype

```
FVector UBlueprintCameraVariableTableFunctionLibrary::GetVector3CameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UVector3dCameraVariable * Variable)
```

[Разбор связанной реализации](symbols-0106.md#sym-105090)

Комментарий исходника

```
Gets a camera variable's value from the given table.
```

<a id="sym-108111"></a>

## UBlueprintCameraVariableTableFunctionLibrary::GetVector4CameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 127 · prototype

```
FVector4 UBlueprintCameraVariableTableFunctionLibrary::GetVector4CameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UVector4dCameraVariable * Variable)
```

[Разбор связанной реализации](symbols-0106.md#sym-105091)

Комментарий исходника

```
Gets a camera variable's value from the given table.
```

<a id="sym-108112"></a>

## UBlueprintCameraVariableTableFunctionLibrary::GetRotatorCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 131 · prototype

```
FRotator UBlueprintCameraVariableTableFunctionLibrary::GetRotatorCameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,URotator3dCameraVariable * Variable)
```

[Разбор связанной реализации](symbols-0106.md#sym-105092)

Комментарий исходника

```
Gets a camera variable's value from the given table.
```

<a id="sym-108113"></a>

## UBlueprintCameraVariableTableFunctionLibrary::GetTransformCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 135 · prototype

```
FTransform UBlueprintCameraVariableTableFunctionLibrary::GetTransformCameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UTransform3dCameraVariable * Variable)
```

[Разбор связанной реализации](symbols-0106.md#sym-105093)

Комментарий исходника

```
Gets a camera variable's value from the given table.
```

<a id="sym-108114"></a>

## UBlueprintCameraVariableTableFunctionLibrary::SetBooleanCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 141 · prototype

```
void UBlueprintCameraVariableTableFunctionLibrary::SetBooleanCameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UBooleanCameraVariable * Variable,bool Value)
```

[Разбор связанной реализации](symbols-0106.md#sym-105094)

Комментарий исходника

```
Sets a camera variable's value in the given table.
```

<a id="sym-108115"></a>

## UBlueprintCameraVariableTableFunctionLibrary::SetInteger32CameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 145 · prototype

```
void UBlueprintCameraVariableTableFunctionLibrary::SetInteger32CameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UInteger32CameraVariable * Variable,int32 Value)
```

[Разбор связанной реализации](symbols-0106.md#sym-105095)

Комментарий исходника

```
Sets a camera variable's value in the given table.
```

<a id="sym-108116"></a>

## UBlueprintCameraVariableTableFunctionLibrary::SetFloatCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 149 · prototype

```
void UBlueprintCameraVariableTableFunctionLibrary::SetFloatCameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UFloatCameraVariable * Variable,float Value)
```

[Разбор связанной реализации](symbols-0106.md#sym-105096)

Комментарий исходника

```
Sets a camera variable's value in the given table.
```

<a id="sym-108117"></a>

## UBlueprintCameraVariableTableFunctionLibrary::SetDoubleCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 153 · prototype

```
void UBlueprintCameraVariableTableFunctionLibrary::SetDoubleCameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UDoubleCameraVariable * Variable,double Value)
```

[Разбор связанной реализации](symbols-0106.md#sym-105097)

Комментарий исходника

```
Sets a camera variable's value in the given table.
```

<a id="sym-108118"></a>

## UBlueprintCameraVariableTableFunctionLibrary::SetVector2CameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 157 · prototype

```
void UBlueprintCameraVariableTableFunctionLibrary::SetVector2CameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UVector2dCameraVariable * Variable,const FVector2D & Value)
```

[Разбор связанной реализации](symbols-0106.md#sym-105098)

Комментарий исходника

```
Sets a camera variable's value in the given table.
```

<a id="sym-108119"></a>

## UBlueprintCameraVariableTableFunctionLibrary::SetVector3CameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 161 · prototype

```
void UBlueprintCameraVariableTableFunctionLibrary::SetVector3CameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UVector3dCameraVariable * Variable,const FVector & Value)
```

[Разбор связанной реализации](symbols-0106.md#sym-105099)

Комментарий исходника

```
Sets a camera variable's value in the given table.
```

<a id="sym-108120"></a>

## UBlueprintCameraVariableTableFunctionLibrary::SetVector4CameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 165 · prototype

```
void UBlueprintCameraVariableTableFunctionLibrary::SetVector4CameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UVector4dCameraVariable * Variable,const FVector4 & Value)
```

[Разбор связанной реализации](symbols-0106.md#sym-105100)

Комментарий исходника

```
Sets a camera variable's value in the given table.
```

<a id="sym-108121"></a>

## UBlueprintCameraVariableTableFunctionLibrary::SetRotatorCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 169 · prototype

```
void UBlueprintCameraVariableTableFunctionLibrary::SetRotatorCameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,URotator3dCameraVariable * Variable,const FRotator & Value)
```

[Разбор связанной реализации](symbols-0106.md#sym-105101)

Комментарий исходника

```
Sets a camera variable's value in the given table.
```

<a id="sym-108122"></a>

## UBlueprintCameraVariableTableFunctionLibrary::SetTransformCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 173 · prototype

```
void UBlueprintCameraVariableTableFunctionLibrary::SetTransformCameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UTransform3dCameraVariable * Variable,const FTransform & Value)
```

[Разбор связанной реализации](symbols-0106.md#sym-105102)

Комментарий исходника

```
Sets a camera variable's value in the given table.
```

<a id="sym-108123"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::GetNameData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 188 · prototype

```
FName UBlueprintCameraContextDataTableFunctionLibrary::GetNameData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID)
```

[Разбор связанной реализации](symbols-0106.md#sym-105103)

Комментарий исходника

```
Gets a value from the given camera context data table.
```

<a id="sym-108124"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::GetStringData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 192 · prototype

```
FString UBlueprintCameraContextDataTableFunctionLibrary::GetStringData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID)
```

[Разбор связанной реализации](symbols-0106.md#sym-105104)

Комментарий исходника

```
Gets a value from the given camera context data table.
```

<a id="sym-108125"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::GetEnumData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 196 · prototype

```
uint8 UBlueprintCameraContextDataTableFunctionLibrary::GetEnumData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID,const UEnum * EnumType)
```

[Разбор связанной реализации](symbols-0106.md#sym-105105)

Комментарий исходника

```
Gets a value from the given camera context data table.
```

<a id="sym-108126"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::GetStructData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 200 · prototype

```
FInstancedStruct UBlueprintCameraContextDataTableFunctionLibrary::GetStructData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID,const UScriptStruct * DataStructType)
```

[Разбор связанной реализации](symbols-0106.md#sym-105106)

Комментарий исходника

```
Gets a value from the given camera context data table.
```

<a id="sym-108127"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::GetObjectData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 204 · prototype

```
UObject * UBlueprintCameraContextDataTableFunctionLibrary::GetObjectData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID)
```

[Разбор связанной реализации](symbols-0106.md#sym-105107)

Комментарий исходника

```
Gets a value from the given camera context data table.
```

<a id="sym-108128"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::GetClassData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 208 · prototype

```
UClass * UBlueprintCameraContextDataTableFunctionLibrary::GetClassData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID)
```

[Разбор связанной реализации](symbols-0106.md#sym-105108)

Комментарий исходника

```
Gets a value from the given camera context data table.
```

<a id="sym-108129"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::SetNameData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 214 · prototype

```
bool UBlueprintCameraContextDataTableFunctionLibrary::SetNameData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID,const FName & Data)
```

[Разбор связанной реализации](symbols-0106.md#sym-105109)

Комментарий исходника

```
Sets a value in the given camera context data table.
```

<a id="sym-108130"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::SetStringData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 218 · prototype

```
bool UBlueprintCameraContextDataTableFunctionLibrary::SetStringData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID,const FString & Data)
```

[Разбор связанной реализации](symbols-0106.md#sym-105110)

Комментарий исходника

```
Sets a value in the given camera context data table.
```

<a id="sym-108131"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::SetEnumData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 222 · prototype

```
bool UBlueprintCameraContextDataTableFunctionLibrary::SetEnumData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID,const UEnum * EnumType,uint8 Data)
```

[Разбор связанной реализации](symbols-0106.md#sym-105111)

Комментарий исходника

```
Sets a value in the given camera context data table.
```

<a id="sym-108132"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::SetStructData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 226 · prototype

```
bool UBlueprintCameraContextDataTableFunctionLibrary::SetStructData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID,const FInstancedStruct & Data)
```

[Разбор связанной реализации](symbols-0106.md#sym-105112)

Комментарий исходника

```
Sets a value in the given camera context data table.
```

<a id="sym-108133"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::SetObjectData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 230 · prototype

```
bool UBlueprintCameraContextDataTableFunctionLibrary::SetObjectData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID,UObject * Data)
```

[Разбор связанной реализации](symbols-0106.md#sym-105113)

Комментарий исходника

```
Sets a value in the given camera context data table.
```

<a id="sym-108134"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::SetClassData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 234 · prototype

```
bool UBlueprintCameraContextDataTableFunctionLibrary::SetClassData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID,UClass * Data)
```

[Разбор связанной реализации](symbols-0106.md#sym-105114)

Комментарий исходника

```
Sets a value in the given camera context data table.
```

<a id="sym-108135"></a>

## UBlueprintPostProcessSettingsCollectionFunctionLibrary::GetPostProcessSettings

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 249 · prototype

```
void UBlueprintPostProcessSettingsCollectionFunctionLibrary::GetPostProcessSettings(const FBlueprintCameraEvaluationDataRef & CameraData,FPostProcessSettings & OutPostProcessSettings)
```

[Разбор связанной реализации](symbols-0106.md#sym-105115)

Комментарий исходника

```
Gets the post-process settings.
```

<a id="sym-108136"></a>

## UBlueprintPostProcessSettingsCollectionFunctionLibrary::SetPostProcessSettings

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 253 · prototype

```
void UBlueprintPostProcessSettingsCollectionFunctionLibrary::SetPostProcessSettings(const FBlueprintCameraEvaluationDataRef & CameraData,const FPostProcessSettings & PostProcessSettings)
```

[Разбор связанной реализации](symbols-0106.md#sym-105116)

Комментарий исходника

```
Sets the post-process settings.
```

<a id="sym-108137"></a>

## UBlueprintPostProcessSettingsCollectionFunctionLibrary::OverrideChangedPostProcessSettings

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 257 · prototype

```
void UBlueprintPostProcessSettingsCollectionFunctionLibrary::OverrideChangedPostProcessSettings(const FBlueprintCameraEvaluationDataRef & CameraData,const FPostProcessSettings & PostProcessSettings)
```

[Разбор связанной реализации](symbols-0106.md#sym-105117)

Комментарий исходника

```
Overrides the post-process settings with the given ones. Only set properties are written.
```

<a id="sym-108138"></a>

## UBlueprintPostProcessSettingsCollectionFunctionLibrary::LerpPostProcessSettings

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraEvaluationDataRef.h, строка 261 · prototype

```
void UBlueprintPostProcessSettingsCollectionFunctionLibrary::LerpPostProcessSettings(const FBlueprintCameraEvaluationDataRef & CameraData,const FPostProcessSettings & PostProcessSettings,float BlendFactor)
```

[Разбор связанной реализации](symbols-0106.md#sym-105118)

Комментарий исходника

```
Interpolate the post-process settings towards the given ones. Only set properties are interpolated.
```

<a id="sym-108139"></a>

## FBlueprintCameraPose::FromCameraPose

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 151 · prototype

```
UE_API FBlueprintCameraPose FBlueprintCameraPose::FromCameraPose(const FCameraPose & InCameraPose)
```

[Разбор связанной реализации](symbols-0106.md#sym-105119)

Комментарий исходника

```
Creates a new BP camera pose from a raw camera pose structure.
```

<a id="sym-108140"></a>

## FBlueprintCameraPose::ApplyTo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 154 · prototype

```
UE_API void FBlueprintCameraPose::ApplyTo(FCameraPose & OutCameraPose) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105120)

Комментарий исходника

```
Applies this BP camera pose's values to the given raw camera pose.
```

<a id="sym-108141"></a>

## UBlueprintCameraPoseFunctionLibrary::GetTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 169 · prototype

```
FTransform UBlueprintCameraPoseFunctionLibrary::GetTransform(const FBlueprintCameraPose & CameraPose)
```

[Разбор связанной реализации](symbols-0106.md#sym-105121)

Комментарий исходника

```
Gets the transform matrix of the camera pose.
```

<a id="sym-108142"></a>

## UBlueprintCameraPoseFunctionLibrary::GetEffectiveFieldOfView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 173 · prototype

```
double UBlueprintCameraPoseFunctionLibrary::GetEffectiveFieldOfView(const FBlueprintCameraPose & CameraPose)
```

[Разбор связанной реализации](symbols-0106.md#sym-105122)

Комментарий исходника

```
Gets the effective field of view of the camera pose, possibly computed from focal length.
```

<a id="sym-108143"></a>

## UBlueprintCameraPoseFunctionLibrary::GetSensorAspectRatio

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 177 · prototype

```
double UBlueprintCameraPoseFunctionLibrary::GetSensorAspectRatio(const FBlueprintCameraPose & CameraPose)
```

[Разбор связанной реализации](symbols-0106.md#sym-105123)

Комментарий исходника

```
Gets the effective aspect ratio of the camera pose, computed from the sensor size.
```

<a id="sym-108144"></a>

## UBlueprintCameraPoseFunctionLibrary::GetAimRay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 181 · prototype

```
FRay UBlueprintCameraPoseFunctionLibrary::GetAimRay(const FBlueprintCameraPose & CameraPose)
```

[Разбор связанной реализации](symbols-0106.md#sym-105124)

Комментарий исходника

```
Gets the aim ray of the camera pose.
```

<a id="sym-108145"></a>

## UBlueprintCameraPoseFunctionLibrary::GetAimDir

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 185 · prototype

```
FVector UBlueprintCameraPoseFunctionLibrary::GetAimDir(const FBlueprintCameraPose & CameraPose)
```

[Разбор связанной реализации](symbols-0106.md#sym-105125)

Комментарий исходника

```
Gets the facing direction of the camera pose.
```

<a id="sym-108146"></a>

## UBlueprintCameraPoseFunctionLibrary::GetTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 189 · prototype

```
FVector UBlueprintCameraPoseFunctionLibrary::GetTarget(const FBlueprintCameraPose & CameraPose)
```

[Разбор связанной реализации](symbols-0106.md#sym-105126)

Комментарий исходника

```
Gets the target of the camera pose.
```

<a id="sym-108147"></a>

## UBlueprintCameraPoseFunctionLibrary::GetTargetAtDistance

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 193 · prototype

```
FVector UBlueprintCameraPoseFunctionLibrary::GetTargetAtDistance(const FBlueprintCameraPose & CameraPose,double TargetDistance)
```

[Разбор связанной реализации](symbols-0106.md#sym-105127)

Комментарий исходника

```
Gets the target of the camera pose given a specific target distance.
```

<a id="sym-108148"></a>

## UBlueprintCameraPoseFunctionLibrary::SetTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 199 · prototype

```
FBlueprintCameraPose UBlueprintCameraPoseFunctionLibrary::SetTransform(const FBlueprintCameraPose & CameraPose,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0106.md#sym-105128)

Комментарий исходника

```
Creates a copy of the given camera pose with the given location and rotation.
```

<a id="sym-108149"></a>

## UBlueprintCameraPoseFunctionLibrary::MakeCameraPoseFromCameraComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 205 · prototype

```
FBlueprintCameraPose UBlueprintCameraPoseFunctionLibrary::MakeCameraPoseFromCameraComponent(const UCameraComponent * CameraComponent)
```

[Разбор связанной реализации](symbols-0106.md#sym-105129)

Комментарий исходника

```
Creates a new camera pose given a camera component.
```

<a id="sym-108150"></a>

## UBlueprintCameraPoseFunctionLibrary::MakeCameraPoseFromCineCameraComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 209 · prototype

```
FBlueprintCameraPose UBlueprintCameraPoseFunctionLibrary::MakeCameraPoseFromCineCameraComponent(const UCineCameraComponent * CameraComponent)
```

[Разбор связанной реализации](symbols-0106.md#sym-105130)

Комментарий исходника

```
Creates a new camera pose given a cine-camera component.
```

<a id="sym-108151"></a>

## UBlueprintCameraPoseFunctionLibrary::GetLocation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 214 · function

```
FVector UBlueprintCameraPoseFunctionLibrary::GetLocation(const FBlueprintCameraPose & CameraPose)
```

AST · строки 214–214

```
214 Возвращает CameraPose.Location
```

<a id="sym-108152"></a>

## UBlueprintCameraPoseFunctionLibrary::GetRotation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 217 · function

```
FRotator UBlueprintCameraPoseFunctionLibrary::GetRotation(const FBlueprintCameraPose & CameraPose)
```

AST · строки 217–217

```
217 Возвращает CameraPose.Rotation
```

<a id="sym-108153"></a>

## UBlueprintCameraPoseFunctionLibrary::GetTargetDistance

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 220 · function

```
double UBlueprintCameraPoseFunctionLibrary::GetTargetDistance(const FBlueprintCameraPose & CameraPose)
```

AST · строки 220–220

```
220 Возвращает CameraPose.TargetDistance
```

<a id="sym-108154"></a>

## UBlueprintCameraPoseFunctionLibrary::GetFieldOfView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 223 · function

```
double UBlueprintCameraPoseFunctionLibrary::GetFieldOfView(const FBlueprintCameraPose & CameraPose)
```

AST · строки 223–223

```
223 Возвращает CameraPose.FieldOfView
```

<a id="sym-108155"></a>

## UBlueprintCameraPoseFunctionLibrary::GetFocalLength

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 226 · function

```
double UBlueprintCameraPoseFunctionLibrary::GetFocalLength(const FBlueprintCameraPose & CameraPose)
```

AST · строки 226–226

```
226 Возвращает CameraPose.FocalLength
```

<a id="sym-108156"></a>

## UBlueprintCameraPoseFunctionLibrary::SetLocation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 229 · prototype

```
FBlueprintCameraPose UBlueprintCameraPoseFunctionLibrary::SetLocation(const FBlueprintCameraPose & CameraPose,const FVector & Location)
```

[Разбор связанной реализации](symbols-0106.md#sym-105131)

<a id="sym-108157"></a>

## UBlueprintCameraPoseFunctionLibrary::SetRotation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 232 · prototype

```
FBlueprintCameraPose UBlueprintCameraPoseFunctionLibrary::SetRotation(const FBlueprintCameraPose & CameraPose,const FRotator & Rotation)
```

[Разбор связанной реализации](symbols-0106.md#sym-105132)

<a id="sym-108158"></a>

## UBlueprintCameraPoseFunctionLibrary::SetTargetDistance

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 235 · prototype

```
FBlueprintCameraPose UBlueprintCameraPoseFunctionLibrary::SetTargetDistance(const FBlueprintCameraPose & CameraPose,double TargetDistance)
```

[Разбор связанной реализации](symbols-0106.md#sym-105133)

<a id="sym-108159"></a>

## UBlueprintCameraPoseFunctionLibrary::SetFieldOfView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 238 · prototype

```
FBlueprintCameraPose UBlueprintCameraPoseFunctionLibrary::SetFieldOfView(const FBlueprintCameraPose & CameraPose,float FieldOfView)
```

[Разбор связанной реализации](symbols-0106.md#sym-105134)

<a id="sym-108160"></a>

## UBlueprintCameraPoseFunctionLibrary::SetFocalLength

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/BlueprintCameraPose.h, строка 241 · prototype

```
FBlueprintCameraPose UBlueprintCameraPoseFunctionLibrary::SetFocalLength(const FBlueprintCameraPose & CameraPose,float FocalLength)
```

[Разбор связанной реализации](symbols-0106.md#sym-105135)

<a id="sym-108161"></a>

## UCameraRigParameterInterop::UCameraRigParameterInterop

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/CameraRigParameterInterop.h, строка 29 · prototype

```
UCameraRigParameterInterop::UCameraRigParameterInterop(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105136)

<a id="sym-108162"></a>

## UCameraRigParameterInterop::GetCameraParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/CameraRigParameterInterop.h, строка 34 · prototype

```
void UCameraRigParameterInterop::GetCameraParameter(const FBlueprintCameraEvaluationDataRef & CameraData,UCameraRigAsset * CameraRig,FName ParameterName,int32 & ReturnValue)
```

[Разбор связанной реализации](symbols-0106.md#sym-105137)

<a id="sym-108163"></a>

## UCameraRigParameterInterop::SetCameraParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/CameraRigParameterInterop.h, строка 37 · prototype

```
void UCameraRigParameterInterop::SetCameraParameter(const FBlueprintCameraEvaluationDataRef & CameraData,UCameraRigAsset * CameraRig,FName ParameterName,const int32 & NewValue)
```

[Разбор связанной реализации](symbols-0106.md#sym-105138)

<a id="sym-108164"></a>

## UCameraRigParameterInterop::DECLARE_FUNCTION

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/CameraRigParameterInterop.h, строка 41 · prototype

```
UCameraRigParameterInterop::DECLARE_FUNCTION(execGetCameraParameter)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-108165"></a>

## UCameraRigParameterInterop::DECLARE_FUNCTION

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/CameraRigParameterInterop.h, строка 42 · prototype

```
UCameraRigParameterInterop::DECLARE_FUNCTION(execSetCameraParameter)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-108166"></a>

## UCameraRigParameterInteropLibrary::MakeLiteralVector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/CameraRigParameterInterop.h, строка 56 · prototype

```
FVector UCameraRigParameterInteropLibrary::MakeLiteralVector(FVector Value)
```

[Разбор связанной реализации](symbols-0106.md#sym-105143)

<a id="sym-108167"></a>

## UCameraRigParameterInteropLibrary::MakeLiteralVector3f

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/CameraRigParameterInterop.h, строка 59 · prototype

```
FVector3f UCameraRigParameterInteropLibrary::MakeLiteralVector3f(FVector3f Value)
```

[Разбор связанной реализации](symbols-0106.md#sym-105144)

<a id="sym-108168"></a>

## UCameraRigParameterInteropLibrary::MakeLiteralVector2D

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/CameraRigParameterInterop.h, строка 62 · prototype

```
FVector2D UCameraRigParameterInteropLibrary::MakeLiteralVector2D(FVector2D Value)
```

[Разбор связанной реализации](symbols-0106.md#sym-105145)

<a id="sym-108169"></a>

## UCameraRigParameterInteropLibrary::MakeLiteralRotator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/CameraRigParameterInterop.h, строка 65 · prototype

```
FRotator UCameraRigParameterInteropLibrary::MakeLiteralRotator(FRotator Value)
```

[Разбор связанной реализации](symbols-0106.md#sym-105146)

<a id="sym-108170"></a>

## UCameraRigParameterInteropLibrary::MakeLiteralLinearColor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/CameraRigParameterInterop.h, строка 68 · prototype

```
FLinearColor UCameraRigParameterInteropLibrary::MakeLiteralLinearColor(FLinearColor Value)
```

[Разбор связанной реализации](symbols-0106.md#sym-105147)

<a id="sym-108171"></a>

## UControllerGameplayCameraEvaluationComponent::UControllerGameplayCameraEvaluationComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/ControllerGameplayCameraEvaluationComponent.h, строка 31 · prototype

```
UControllerGameplayCameraEvaluationComponent::UControllerGameplayCameraEvaluationComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0106.md#sym-105148)

<a id="sym-108172"></a>

## UControllerGameplayCameraEvaluationComponent::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/ControllerGameplayCameraEvaluationComponent.h, строка 34 · prototype

```
void UControllerGameplayCameraEvaluationComponent::Initialize(TScriptInterface<IGameplayCameraSystemHost> InCameraSystemHost,APlayerController * InPlayerController=nullptr)
```

[Разбор связанной реализации](symbols-0106.md#sym-105149)

Комментарий исходника

```
Initializes this component's evaluation context.
```

<a id="sym-108173"></a>

## UControllerGameplayCameraEvaluationComponent::ActivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/ControllerGameplayCameraEvaluationComponent.h, строка 37 · prototype

```
void UControllerGameplayCameraEvaluationComponent::ActivateCameraRig(UCameraRigAsset * CameraRig,ECameraRigLayer EvaluationLayer)
```

[Разбор связанной реализации](symbols-0106.md#sym-105150)

Комментарий исходника

```
Activates a new camera rig.
```

<a id="sym-108174"></a>

## UControllerGameplayCameraEvaluationComponent::FindComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/ControllerGameplayCameraEvaluationComponent.h, строка 41 · prototype

```
UControllerGameplayCameraEvaluationComponent * UControllerGameplayCameraEvaluationComponent::FindComponent(AActor * OwnerActor)
```

[Разбор связанной реализации](symbols-0106.md#sym-105154)

<a id="sym-108175"></a>

## UControllerGameplayCameraEvaluationComponent::FindOrAddComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/ControllerGameplayCameraEvaluationComponent.h, строка 42 · prototype

```
UControllerGameplayCameraEvaluationComponent * UControllerGameplayCameraEvaluationComponent::FindOrAddComponent(AActor * OwnerActor,bool * bOutCreated=nullptr)
```

[Разбор связанной реализации](symbols-0106.md#sym-105155)

<a id="sym-108176"></a>

## UControllerGameplayCameraEvaluationComponent::BeginPlay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/ControllerGameplayCameraEvaluationComponent.h, строка 47 · prototype

```
void UControllerGameplayCameraEvaluationComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0106.md#sym-105151)

Комментарий исходника

```
UActorComponent interface.
```

<a id="sym-108177"></a>

## UControllerGameplayCameraEvaluationComponent::EndPlay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/ControllerGameplayCameraEvaluationComponent.h, строка 48 · prototype

```
void UControllerGameplayCameraEvaluationComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0106.md#sym-105152)

<a id="sym-108178"></a>

## UControllerGameplayCameraEvaluationComponent::ActivateCameraRigs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/ControllerGameplayCameraEvaluationComponent.h, строка 52 · prototype

```
void UControllerGameplayCameraEvaluationComponent::ActivateCameraRigs()
```

[Разбор связанной реализации](symbols-0106.md#sym-105153)

<a id="sym-108179"></a>

## AGameplayCameraActor::AGameplayCameraActor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraActor.h, строка 22 · prototype

```
AGameplayCameraActor::AGameplayCameraActor(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105156)

<a id="sym-108180"></a>

## AGameplayCameraActor::GetCameraComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraActor.h, строка 28 · function

```
UGameplayCameraComponent * AGameplayCameraActor::GetCameraComponent() const
```

AST · строки 28–28

```
28 Возвращает CameraComponent
```

<a id="sym-108181"></a>

## AGameplayCameraActor::GetOutputCameraComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraActor.h, строка 32 · function

```
UCineCameraComponent * AGameplayCameraActor::GetOutputCameraComponent() const
```

AST · строки 32–32

```
32 Возвращает OutputCameraComponent
```

<a id="sym-108182"></a>

## AGameplayCameraActor::GetDefaultAttachComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraActor.h, строка 37 · prototype

```
USceneComponent * AGameplayCameraActor::GetDefaultAttachComponent() const
```

[Разбор связанной реализации](symbols-0106.md#sym-105157)

Комментарий исходника

```
AActor interface.
```

<a id="sym-108183"></a>

## AGameplayCameraActor::GetCameraComponentBase

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraActor.h, строка 42 · prototype

```
UGameplayCameraComponentBase * AGameplayCameraActor::GetCameraComponentBase() const
```

[Разбор связанной реализации](symbols-0106.md#sym-105158)

Комментарий исходника

```
AGameplayCameraActorBase interface.
```

<a id="sym-108184"></a>

## AGameplayCameraActorBase::AGameplayCameraActorBase

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraActorBase.h, строка 27 · prototype

```
AGameplayCameraActorBase::AGameplayCameraActorBase(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105159)

<a id="sym-108185"></a>

## AGameplayCameraActorBase::CalcCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraActorBase.h, строка 32 · prototype

```
void AGameplayCameraActorBase::CalcCamera(float DeltaTime,FMinimalViewInfo & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105160)

Комментарий исходника

```
AActor interface.
```

<a id="sym-108186"></a>

## AGameplayCameraActorBase::GetCameraComponentBase

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraActorBase.h, строка 36 · function

```
UGameplayCameraComponentBase * AGameplayCameraActorBase::GetCameraComponentBase() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 36–36

```
36 Возвращает nullptr
```

<a id="sym-108187"></a>

## UGameplayCameraComponent::UGameplayCameraComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponent.h, строка 23 · prototype

```
UGameplayCameraComponent::UGameplayCameraComponent(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105161)

Комментарий исходника

```
Create a new camera component.
```

<a id="sym-108188"></a>

## UGameplayCameraComponent::OnRegister

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponent.h, строка 28 · prototype

```
void UGameplayCameraComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0106.md#sym-105164)

Комментарий исходника

```
UActorComponent interface.
```

<a id="sym-108189"></a>

## UGameplayCameraComponent::OnUnregister

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponent.h, строка 29 · prototype

```
void UGameplayCameraComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0106.md#sym-105165)

<a id="sym-108190"></a>

## UGameplayCameraComponent::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponent.h, строка 32 · prototype

```
void UGameplayCameraComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0106.md#sym-105162)

Комментарий исходника

```
UObject interface.
```

<a id="sym-108191"></a>

## UGameplayCameraComponent::PreSave

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponent.h, строка 33 · prototype

```
void UGameplayCameraComponent::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0106.md#sym-105163)

<a id="sym-108192"></a>

## UGameplayCameraComponent::PostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponent.h, строка 35 · prototype

```
void UGameplayCameraComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0106.md#sym-105172)

<a id="sym-108193"></a>

## UGameplayCameraComponent::NotifyChangeCameraReference

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponent.h, строка 47 · prototype

```
void UGameplayCameraComponent::NotifyChangeCameraReference()
```

[Разбор связанной реализации](symbols-0106.md#sym-105168)

<a id="sym-108194"></a>

## UGameplayCameraComponent::OnCreateEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponent.h, строка 50 · prototype

```
UCameraAsset * UGameplayCameraComponent::OnCreateEvaluationContext()
```

[Разбор связанной реализации](symbols-0106.md#sym-105166)

Комментарий исходника

```
UGameplayCameraComponentBase interface.
```

<a id="sym-108195"></a>

## UGameplayCameraComponent::OnUpdateEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponent.h, строка 51 · prototype

```
void UGameplayCameraComponent::OnUpdateEvaluationContext(bool bForceApplyParameterOverrides)
```

[Разбор связанной реализации](symbols-0106.md#sym-105167)

<a id="sym-108196"></a>

## UGameplayCameraComponent::ApplyChangedParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponent.h, строка 55 · prototype

```
void UGameplayCameraComponent::ApplyChangedParameterOverrides()
```

[Разбор связанной реализации](symbols-0106.md#sym-105169)

<a id="sym-108197"></a>

## UGameplayCameraComponent::OnCameraAssetBuilt

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponent.h, строка 58 · prototype

```
void UGameplayCameraComponent::OnCameraAssetBuilt(const UCameraAsset * InCameraAsset)
```

[Разбор связанной реализации](symbols-0106.md#sym-105171)

<a id="sym-108198"></a>

## UGameplayCameraComponentBase::UGameplayCameraComponentBase

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 54 · prototype

```
UGameplayCameraComponentBase::UGameplayCameraComponentBase(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105173)

Комментарий исходника

```
Create a new camera component.
```

<a id="sym-108199"></a>

## UGameplayCameraComponentBase::GetEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 59 · prototype

```
TSharedPtr<const UE::Cameras::FCameraEvaluationContext> UGameplayCameraComponentBase::GetEvaluationContext() const
```

[Разбор связанной реализации](symbols-0106.md#sym-105176)

Комментарий исходника

```
Get the camera evaluation context used by this component.
```

<a id="sym-108200"></a>

## UGameplayCameraComponentBase::GetEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 62 · prototype

```
TSharedPtr<UE::Cameras::FCameraEvaluationContext> UGameplayCameraComponentBase::GetEvaluationContext()
```

[Разбор связанной реализации](symbols-0106.md#sym-105177)

Комментарий исходника

```
Get the camera evaluation context used by this component.
```

<a id="sym-108201"></a>

## UGameplayCameraComponentBase::HasEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 65 · function

```
bool UGameplayCameraComponentBase::HasEvaluationContext() const
```

Возвращает результат EvaluationContext.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает EvaluationContext.IsValid()
```

<a id="sym-108202"></a>

## UGameplayCameraComponentBase::GetOutputCameraComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 71 · function

```
UCineCameraComponent * UGameplayCameraComponentBase::GetOutputCameraComponent() const
```

AST · строки 71–71

```
71 Возвращает OutputCameraComponent
```

<a id="sym-108203"></a>

## UGameplayCameraComponentBase::ActivateCameraForPlayerIndex

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 80 · prototype

```
void UGameplayCameraComponentBase::ActivateCameraForPlayerIndex(int32 PlayerIndex,bool bSetAsViewTarget=true)
```

[Разбор связанной реализации](symbols-0106.md#sym-105178)

Комментарий исходника

```
Activates the camera for the given player.

@param PlayerIndex        The player to activate the camera for.
@param bSetAsViewTarget   Whether to set this component's actor as the view target for the player.
```

<a id="sym-108204"></a>

## UGameplayCameraComponentBase::ActivateCameraForPlayerController

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 89 · prototype

```
void UGameplayCameraComponentBase::ActivateCameraForPlayerController(APlayerController * PlayerController,bool bSetAsViewTarget=true)
```

[Разбор связанной реализации](symbols-0106.md#sym-105179)

Комментарий исходника

```
Activates the camera for the given player.

@param PlayerController   The player to activate the camera for.
@param bSetAsViewTarget   Whether to set this component's actor as the view target for the player.
```

<a id="sym-108205"></a>

## UGameplayCameraComponentBase::GetInitialResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 93 · prototype

```
FBlueprintCameraEvaluationDataRef UGameplayCameraComponentBase::GetInitialResult() const
```

[Разбор связанной реализации](symbols-0106.md#sym-105185)

Комментарий исходника

```
Gets the shared camera evaluation data for this component's evaluation context.
```

<a id="sym-108206"></a>

## UGameplayCameraComponentBase::GetConditionalResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 97 · prototype

```
FBlueprintCameraEvaluationDataRef UGameplayCameraComponentBase::GetConditionalResult(ECameraEvaluationDataCondition Condition) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105186)

Комментарий исходника

```
Gets the camera evaluation data for a given sub-set of camera rigs in this component's evaluation context.
```

<a id="sym-108207"></a>

## UGameplayCameraComponentBase::GetEvaluatedCameraRotation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 101 · prototype

```
FRotator UGameplayCameraComponentBase::GetEvaluatedCameraRotation() const
```

[Разбор связанной реализации](symbols-0106.md#sym-105201)

Комментарий исходника

```
Gets the last evaluated orientation of the camera.
```

<a id="sym-108208"></a>

## UGameplayCameraComponentBase::ActivatePersistentBaseCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 107 · prototype

```
FCameraRigInstanceID UGameplayCameraComponentBase::ActivatePersistentBaseCameraRig(UCameraRigAsset * CameraRig)
```

[Разбор связанной реализации](symbols-0106.md#sym-105187)

Комментарий исходника

```
Activates the given camera rig prefab in the base layer.
```

<a id="sym-108209"></a>

## UGameplayCameraComponentBase::ActivatePersistentGlobalCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 111 · prototype

```
FCameraRigInstanceID UGameplayCameraComponentBase::ActivatePersistentGlobalCameraRig(UCameraRigAsset * CameraRig)
```

[Разбор связанной реализации](symbols-0106.md#sym-105188)

Комментарий исходника

```
Activates the given camera rig prefab in the global layer.
```

<a id="sym-108210"></a>

## UGameplayCameraComponentBase::ActivatePersistentVisualCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 115 · prototype

```
FCameraRigInstanceID UGameplayCameraComponentBase::ActivatePersistentVisualCameraRig(UCameraRigAsset * CameraRig)
```

[Разбор связанной реализации](symbols-0106.md#sym-105189)

Комментарий исходника

```
Activates the given camera rig prefab in the visual layer.
```

<a id="sym-108211"></a>

## UGameplayCameraComponentBase::DeactivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 119 · prototype

```
void UGameplayCameraComponentBase::DeactivateCameraRig(FCameraRigInstanceID InstanceID,bool bImmediately=false)
```

[Разбор связанной реализации](symbols-0106.md#sym-105190)

Комментарий исходника

```
Deactivates a previously activated base, global, or visual camera rig.
```

<a id="sym-108212"></a>

## UGameplayCameraComponentBase::StartGlobalCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 125 · prototype

```
FCameraRigInstanceID UGameplayCameraComponentBase::StartGlobalCameraModifierRig(const UCameraRigAsset * CameraRig,int32 OrderKey=0)
```

[Разбор связанной реализации](symbols-0106.md#sym-105191)

Комментарий исходника

```
Starts a camera modifier rig on the global layer.
```

<a id="sym-108213"></a>

## UGameplayCameraComponentBase::StartVisualCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 129 · prototype

```
FCameraRigInstanceID UGameplayCameraComponentBase::StartVisualCameraModifierRig(const UCameraRigAsset * CameraRig,int32 OrderKey=0)
```

[Разбор связанной реализации](symbols-0106.md#sym-105192)

Комментарий исходника

```
Starts a camera modifier rig on the visual layer.
```

<a id="sym-108214"></a>

## UGameplayCameraComponentBase::StopCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 133 · prototype

```
void UGameplayCameraComponentBase::StopCameraModifierRig(FCameraRigInstanceID InstanceID,bool bImmediately=false)
```

[Разбор связанной реализации](symbols-0106.md#sym-105193)

Комментарий исходника

```
Stops a camera modifier rig on previously started on the global or visual layer.
```

<a id="sym-108215"></a>

## UGameplayCameraComponentBase::StartCameraShakeAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 139 · prototype

```
FCameraShakeInstanceID UGameplayCameraComponentBase::StartCameraShakeAsset(const UCameraShakeAsset * CameraShake,float ShakeScale=1.f,ECameraShakePlaySpace PlaySpace=ECameraShakePlaySpace::CameraLocal,FRotator UserPlaySpaceRotation=FRotator::ZeroRotator)
```

[Разбор связанной реализации](symbols-0106.md#sym-105194)

Комментарий исходника

```
Starts a new camera shake.
```

<a id="sym-108216"></a>

## UGameplayCameraComponentBase::IsCameraShakeAssetPlaying

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 147 · prototype

```
bool UGameplayCameraComponentBase::IsCameraShakeAssetPlaying(FCameraShakeInstanceID InInstanceID) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105195)

Комментарий исходника

```
Checks if a camera shake is running.
```

<a id="sym-108217"></a>

## UGameplayCameraComponentBase::StopCameraShakeAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 151 · prototype

```
bool UGameplayCameraComponentBase::StopCameraShakeAsset(FCameraShakeInstanceID InInstanceID,bool bImmediately=false)
```

[Разбор связанной реализации](symbols-0106.md#sym-105196)

Комментарий исходника

```
Stops a running camera shake.
```

<a id="sym-108218"></a>

## UGameplayCameraComponentBase::StartAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 157 · prototype

```
FCameraActionInstanceID UGameplayCameraComponentBase::StartAction(const UCameraAction * CameraAction)
```

[Разбор связанной реализации](symbols-0106.md#sym-105197)

Комментарий исходника

```
Starts the given camera action.
```

<a id="sym-108219"></a>

## UGameplayCameraComponentBase::IsActionRunning

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 161 · prototype

```
bool UGameplayCameraComponentBase::IsActionRunning(FCameraActionInstanceID InInstanceID)
```

[Разбор связанной реализации](symbols-0106.md#sym-105198)

Комментарий исходника

```
Returns whether the given camera action instance is still running.
```

<a id="sym-108220"></a>

## UGameplayCameraComponentBase::StopAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 165 · prototype

```
bool UGameplayCameraComponentBase::StopAction(FCameraActionInstanceID InInstanceID)
```

[Разбор связанной реализации](symbols-0106.md#sym-105199)

Комментарий исходника

```
Stops the given camera action instance.
```

<a id="sym-108221"></a>

## UGameplayCameraComponentBase::StopAllActionsOfClass

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 169 · prototype

```
bool UGameplayCameraComponentBase::StopAllActionsOfClass(TSubclassOf<UCameraAction> InActionClass)
```

[Разбор связанной реализации](symbols-0106.md#sym-105200)

Комментарий исходника

```
Stops all camera actions of a given class.
```

<a id="sym-108222"></a>

## UGameplayCameraComponentBase::OnRegister

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 174 · prototype

```
void UGameplayCameraComponentBase::OnRegister()
```

[Разбор связанной реализации](symbols-0106.md#sym-105202)

Комментарий исходника

```
UActorComponent interface
```

<a id="sym-108223"></a>

## UGameplayCameraComponentBase::BeginPlay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 175 · prototype

```
void UGameplayCameraComponentBase::BeginPlay()
```

[Разбор связанной реализации](symbols-0106.md#sym-105204)

<a id="sym-108224"></a>

## UGameplayCameraComponentBase::EndPlay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 176 · prototype

```
void UGameplayCameraComponentBase::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0106.md#sym-105205)

<a id="sym-108225"></a>

## UGameplayCameraComponentBase::OnComponentDestroyed

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 177 · prototype

```
void UGameplayCameraComponentBase::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0106.md#sym-105206)

<a id="sym-108226"></a>

## UGameplayCameraComponentBase::Activate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 178 · prototype

```
void UGameplayCameraComponentBase::Activate(bool bReset=false)
```

[Разбор связанной реализации](symbols-0106.md#sym-105207)

<a id="sym-108227"></a>

## UGameplayCameraComponentBase::Deactivate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 179 · prototype

```
void UGameplayCameraComponentBase::Deactivate()
```

[Разбор связанной реализации](symbols-0106.md#sym-105208)

<a id="sym-108228"></a>

## UGameplayCameraComponentBase::TickComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 180 · prototype

```
void UGameplayCameraComponentBase::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0106.md#sym-105209)

<a id="sym-108229"></a>

## UGameplayCameraComponentBase::GetEditorPreviewInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 182 · prototype

```
bool UGameplayCameraComponentBase::GetEditorPreviewInfo(float DeltaTime,FMinimalViewInfo & ViewOut)
```

[Разбор связанной реализации](symbols-0106.md#sym-105222)

<a id="sym-108230"></a>

## UGameplayCameraComponentBase::OnUpdateTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 186 · prototype

```
void UGameplayCameraComponentBase::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-0106.md#sym-105219)

Комментарий исходника

```
USceneComponent interface.
```

<a id="sym-108231"></a>

## UGameplayCameraComponentBase::BeginDestroy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 189 · prototype

```
void UGameplayCameraComponentBase::BeginDestroy()
```

[Разбор связанной реализации](symbols-0106.md#sym-105174)

Комментарий исходника

```
UObject interface.
```

<a id="sym-108232"></a>

## UGameplayCameraComponentBase::PostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 191 · prototype

```
void UGameplayCameraComponentBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0106.md#sym-105224)

<a id="sym-108233"></a>

## UGameplayCameraComponentBase::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 194 · prototype

```
void UGameplayCameraComponentBase::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0106.md#sym-105175)

<a id="sym-108234"></a>

## UGameplayCameraComponentBase::GetAsObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 197 · function

```
UObject * UGameplayCameraComponentBase::GetAsObject()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 197–197

```
197 Возвращает this
```

<a id="sym-108235"></a>

## UGameplayCameraComponentBase::OnDrawVisualizationHUD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 204 · prototype

```
void UGameplayCameraComponentBase::OnDrawVisualizationHUD(const FViewport * Viewport,const FSceneView * SceneView,FCanvas * Canvas) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105223)

<a id="sym-108236"></a>

## UGameplayCameraComponentBase::DeactivateCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 212 · function

```
void UGameplayCameraComponentBase::DeactivateCamera(bool bImmediately=false)
```

Передаёт управление Deactivate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 212–212

```
212 Вызывает Deactivate()
```

<a id="sym-108237"></a>

## UGameplayCameraComponentBase::OnCreateEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 217 · function

```
UCameraAsset * UGameplayCameraComponentBase::OnCreateEvaluationContext()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 217–217

```
217 Возвращает nullptr
```

<a id="sym-108238"></a>

## UGameplayCameraComponentBase::OnUpdateEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 218 · function

```
void UGameplayCameraComponentBase::OnUpdateEvaluationContext(bool bForceApplyParameterOverrides)
```

AST · строки 218–218

```
218 Пустое тело функции.
```

<a id="sym-108239"></a>

## UGameplayCameraComponentBase::UpdateEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 220 · prototype

```
void UGameplayCameraComponentBase::UpdateEvaluationContext(bool bForceApplyParameterOverrides)
```

[Разбор связанной реализации](symbols-0106.md#sym-105210)

<a id="sym-108240"></a>

## UGameplayCameraComponentBase::GetChangedParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 222 · prototype

```
void UGameplayCameraComponentBase::GetChangedParameterOverrides(const FInstancedPropertyBag & InParameterOverrides,FInstancedPropertyBag & InOutCachedParameterOverrides,TArray<FGuid> & OutChangedParameterGuids)
```

[Разбор связанной реализации](symbols-0106.md#sym-105211)

<a id="sym-108241"></a>

## UGameplayCameraComponentBase::IsEditorWorld

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 227 · prototype

```
bool UGameplayCameraComponentBase::IsEditorWorld() const
```

[Разбор связанной реализации](symbols-0106.md#sym-105213)

<a id="sym-108242"></a>

## UGameplayCameraComponentBase::UpdateControlRotationIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 228 · prototype

```
void UGameplayCameraComponentBase::UpdateControlRotationIfNeeded()
```

[Разбор связанной реализации](symbols-0106.md#sym-105212)

<a id="sym-108243"></a>

## UGameplayCameraComponentBase::ReinitializeEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 231 · prototype

```
void UGameplayCameraComponentBase::ReinitializeEvaluationContext(const FCameraVariableTableAllocationInfo & VariableTableAllocationInfo,const FCameraContextDataTableAllocationInfo & ContextDataTableAllocationInfo)
```

[Разбор связанной реализации](symbols-0106.md#sym-105214)

<a id="sym-108244"></a>

## UGameplayCameraComponentBase::RecreateEditorWorldEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 234 · prototype

```
void UGameplayCameraComponentBase::RecreateEditorWorldEvaluationContext()
```

[Разбор связанной реализации](symbols-0106.md#sym-105215)

<a id="sym-108245"></a>

## UGameplayCameraComponentBase::CreateCameraSpriteComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 236 · prototype

```
void UGameplayCameraComponentBase::CreateCameraSpriteComponent(const FString & SpriteTexturePath)
```

[Разбор связанной реализации](symbols-0106.md#sym-105203)

<a id="sym-108246"></a>

## UGameplayCameraComponentBase::CanRunCameraSystem

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 241 · prototype

```
bool UGameplayCameraComponentBase::CanRunCameraSystem() const
```

[Разбор связанной реализации](symbols-0106.md#sym-105180)

<a id="sym-108247"></a>

## UGameplayCameraComponentBase::EnsureCameraSystemHostIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 242 · prototype

```
bool UGameplayCameraComponentBase::EnsureCameraSystemHostIfNeeded()
```

[Разбор связанной реализации](symbols-0106.md#sym-105181)

<a id="sym-108248"></a>

## UGameplayCameraComponentBase::DestroyCameraSystemHost

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 243 · prototype

```
void UGameplayCameraComponentBase::DestroyCameraSystemHost()
```

[Разбор связанной реализации](symbols-0106.md#sym-105182)

<a id="sym-108249"></a>

## UGameplayCameraComponentBase::EnsureEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 245 · prototype

```
void UGameplayCameraComponentBase::EnsureEvaluationContext(APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0106.md#sym-105183)

<a id="sym-108250"></a>

## UGameplayCameraComponentBase::DestroyEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 246 · prototype

```
void UGameplayCameraComponentBase::DestroyEvaluationContext()
```

[Разбор связанной реализации](symbols-0106.md#sym-105184)

<a id="sym-108251"></a>

## UGameplayCameraComponentBase::EnsureOutputCameraComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 248 · prototype

```
void UGameplayCameraComponentBase::EnsureOutputCameraComponent()
```

[Разбор связанной реализации](symbols-0106.md#sym-105216)

<a id="sym-108252"></a>

## UGameplayCameraComponentBase::UpdateOutputCameraComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 249 · prototype

```
void UGameplayCameraComponentBase::UpdateOutputCameraComponent()
```

[Разбор связанной реализации](symbols-0106.md#sym-105217)

<a id="sym-108253"></a>

## UGameplayCameraComponentBase::AutoManageEditorPreviewEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 252 · prototype

```
void UGameplayCameraComponentBase::AutoManageEditorPreviewEvaluator()
```

[Разбор связанной реализации](symbols-0106.md#sym-105220)

<a id="sym-108254"></a>

## UGameplayCameraComponentBase::OnEditorPreviewCameraRigIndexChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 253 · prototype

```
void UGameplayCameraComponentBase::OnEditorPreviewCameraRigIndexChanged()
```

[Разбор связанной реализации](symbols-0106.md#sym-105221)

<a id="sym-108255"></a>

## UGameplayCameraComponentBase::UpdateCameraSpriteComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 254 · prototype

```
void UGameplayCameraComponentBase::UpdateCameraSpriteComponent()
```

[Разбор связанной реализации](symbols-0106.md#sym-105218)

<a id="sym-108256"></a>

## UE::Cameras::FGameplayCameraComponentEvaluationContext::UpdateForEditorPreview

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraComponentBase.h, строка 363 · prototype

```
void UE::Cameras::FGameplayCameraComponentEvaluationContext::UpdateForEditorPreview()
```

Реализация для этой записи пока не установлена.

<a id="sym-108257"></a>

## UGameplayCameraParameterSetterComponent::UGameplayCameraParameterSetterComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraParameterSetterComponent.h, строка 24 · prototype

```
UGameplayCameraParameterSetterComponent::UGameplayCameraParameterSetterComponent(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105226)

<a id="sym-108258"></a>

## UGameplayCameraParameterSetterComponent::StartParameterSetters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraParameterSetterComponent.h, строка 48 · prototype

```
void UGameplayCameraParameterSetterComponent::StartParameterSetters()
```

[Разбор связанной реализации](symbols-0106.md#sym-105232)

Комментарий исходника

```
Start setting parameters.
```

<a id="sym-108259"></a>

## UGameplayCameraParameterSetterComponent::StopParameterSetters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraParameterSetterComponent.h, строка 56 · prototype

```
void UGameplayCameraParameterSetterComponent::StopParameterSetters(bool bImmediately=false)
```

[Разбор связанной реализации](symbols-0106.md#sym-105234)

Комментарий исходника

```
Stop setting parameters.

@param bImmediately  If false, blend out the parameter overrides. If true, stop overrides immediately.
```

<a id="sym-108260"></a>

## UGameplayCameraParameterSetterComponent::BeginPlay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraParameterSetterComponent.h, строка 61 · prototype

```
void UGameplayCameraParameterSetterComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0106.md#sym-105227)

Комментарий исходника

```
UActorComponent interface.
```

<a id="sym-108261"></a>

## UGameplayCameraParameterSetterComponent::EndPlay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraParameterSetterComponent.h, строка 62 · prototype

```
void UGameplayCameraParameterSetterComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0106.md#sym-105228)

<a id="sym-108262"></a>

## UGameplayCameraParameterSetterComponent::OnActorBeginOverlap

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraParameterSetterComponent.h, строка 67 · prototype

```
void UGameplayCameraParameterSetterComponent::OnActorBeginOverlap(AActor * OverlappedActor,AActor * OtherActor)
```

[Разбор связанной реализации](symbols-0106.md#sym-105229)

<a id="sym-108263"></a>

## UGameplayCameraParameterSetterComponent::OnActorEndOverlap

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraParameterSetterComponent.h, строка 70 · prototype

```
void UGameplayCameraParameterSetterComponent::OnActorEndOverlap(AActor * OverlappedActor,AActor * OtherActor)
```

[Разбор связанной реализации](symbols-0106.md#sym-105230)

<a id="sym-108264"></a>

## UGameplayCameraParameterSetterComponent::GetParameterSetterService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraParameterSetterComponent.h, строка 74 · prototype

```
TSharedPtr<UE::Cameras::FCameraParameterSetterService> UGameplayCameraParameterSetterComponent::GetParameterSetterService()
```

[Разбор связанной реализации](symbols-0106.md#sym-105231)

<a id="sym-108265"></a>

## UGameplayCameraParameterSetterComponent::InitializeParameterSetter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraParameterSetterComponent.h, строка 76 · prototype

```
void UGameplayCameraParameterSetterComponent::InitializeParameterSetter(UE::Cameras::FCameraVariableSetter & VariableSetter)
```

[Разбор связанной реализации](symbols-0106.md#sym-105233)

<a id="sym-108266"></a>

## AGameplayCameraRigActor::AGameplayCameraRigActor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraRigActor.h, строка 22 · prototype

```
AGameplayCameraRigActor::AGameplayCameraRigActor(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105235)

<a id="sym-108267"></a>

## AGameplayCameraRigActor::GetCameraRigComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraRigActor.h, строка 28 · function

```
UGameplayCameraRigComponent * AGameplayCameraRigActor::GetCameraRigComponent() const
```

AST · строки 28–28

```
28 Возвращает CameraRigComponent
```

<a id="sym-108268"></a>

## AGameplayCameraRigActor::GetOutputCameraComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraRigActor.h, строка 32 · function

```
UCineCameraComponent * AGameplayCameraRigActor::GetOutputCameraComponent() const
```

AST · строки 32–32

```
32 Возвращает OutputCameraComponent
```

<a id="sym-108269"></a>

## AGameplayCameraRigActor::GetDefaultAttachComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraRigActor.h, строка 37 · prototype

```
USceneComponent * AGameplayCameraRigActor::GetDefaultAttachComponent() const
```

[Разбор связанной реализации](symbols-0106.md#sym-105236)

Комментарий исходника

```
AActor interface.
```

<a id="sym-108270"></a>

## AGameplayCameraRigActor::GetCameraComponentBase

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraRigActor.h, строка 42 · prototype

```
UGameplayCameraComponentBase * AGameplayCameraRigActor::GetCameraComponentBase() const
```

[Разбор связанной реализации](symbols-0106.md#sym-105237)

Комментарий исходника

```
AGameplayCameraActorBase interface.
```

<a id="sym-108271"></a>

## UGameplayCameraRigComponent::UGameplayCameraRigComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraRigComponent.h, строка 23 · prototype

```
UGameplayCameraRigComponent::UGameplayCameraRigComponent(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105238)

Комментарий исходника

```
Create a new camera component.
```

<a id="sym-108272"></a>

## UGameplayCameraRigComponent::OnRegister

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraRigComponent.h, строка 28 · prototype

```
void UGameplayCameraRigComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0106.md#sym-105240)

Комментарий исходника

```
UActorComponent interface.
```

<a id="sym-108273"></a>

## UGameplayCameraRigComponent::OnUnregister

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraRigComponent.h, строка 29 · prototype

```
void UGameplayCameraRigComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0106.md#sym-105241)

<a id="sym-108274"></a>

## UGameplayCameraRigComponent::PreSave

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraRigComponent.h, строка 32 · prototype

```
void UGameplayCameraRigComponent::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0106.md#sym-105239)

Комментарий исходника

```
UObject interface.
```

<a id="sym-108275"></a>

## UGameplayCameraRigComponent::PostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraRigComponent.h, строка 34 · prototype

```
void UGameplayCameraRigComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0106.md#sym-105250)

<a id="sym-108276"></a>

## UGameplayCameraRigComponent::NotifyChangeCameraRigReference

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraRigComponent.h, строка 46 · prototype

```
void UGameplayCameraRigComponent::NotifyChangeCameraRigReference()
```

[Разбор связанной реализации](symbols-0106.md#sym-105246)

<a id="sym-108277"></a>

## UGameplayCameraRigComponent::OnCreateEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraRigComponent.h, строка 49 · prototype

```
UCameraAsset * UGameplayCameraRigComponent::OnCreateEvaluationContext()
```

[Разбор связанной реализации](symbols-0106.md#sym-105242)

Комментарий исходника

```
UGameplayCameraComponentBase interface.
```

<a id="sym-108278"></a>

## UGameplayCameraRigComponent::OnUpdateEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraRigComponent.h, строка 50 · prototype

```
void UGameplayCameraRigComponent::OnUpdateEvaluationContext(bool bForceApplyParameterOverrides)
```

[Разбор связанной реализации](symbols-0106.md#sym-105245)

<a id="sym-108279"></a>

## UGameplayCameraRigComponent::BuildGeneratedCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraRigComponent.h, строка 54 · prototype

```
void UGameplayCameraRigComponent::BuildGeneratedCamera()
```

[Разбор связанной реализации](symbols-0106.md#sym-105243)

<a id="sym-108280"></a>

## UGameplayCameraRigComponent::OnCameraRigAssetBuiltImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraRigComponent.h, строка 55 · prototype

```
void UGameplayCameraRigComponent::OnCameraRigAssetBuiltImpl()
```

[Разбор связанной реализации](symbols-0106.md#sym-105244)

<a id="sym-108281"></a>

## UGameplayCameraRigComponent::ApplyChangedParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraRigComponent.h, строка 57 · prototype

```
void UGameplayCameraRigComponent::ApplyChangedParameterOverrides()
```

[Разбор связанной реализации](symbols-0106.md#sym-105247)

<a id="sym-108282"></a>

## UGameplayCameraRigComponent::OnCameraRigAssetBuilt

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraRigComponent.h, строка 60 · prototype

```
void UGameplayCameraRigComponent::OnCameraRigAssetBuilt(const UCameraRigAsset * InCameraRigAsset)
```

[Разбор связанной реализации](symbols-0106.md#sym-105249)

<a id="sym-108283"></a>

## AGameplayCameraSystemActor::AGameplayCameraSystemActor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraSystemActor.h, строка 27 · prototype

```
AGameplayCameraSystemActor::AGameplayCameraSystemActor(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105251)

<a id="sym-108284"></a>

## AGameplayCameraSystemActor::GetCameraSystemComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraSystemActor.h, строка 33 · function

```
UGameplayCameraSystemComponent * AGameplayCameraSystemActor::GetCameraSystemComponent() const
```

AST · строки 33–33

```
33 Возвращает CameraSystemComponent
```

<a id="sym-108285"></a>

## AGameplayCameraSystemActor::CalcCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraSystemActor.h, строка 38 · prototype

```
void AGameplayCameraSystemActor::CalcCamera(float DeltaTime,struct FMinimalViewInfo & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105252)

Комментарий исходника

```
AActor interface.
```

<a id="sym-108286"></a>

## AGameplayCameraSystemActor::GetAutoSpawnedCameraSystemActor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraSystemActor.h, строка 42 · prototype

```
AGameplayCameraSystemActor * AGameplayCameraSystemActor::GetAutoSpawnedCameraSystemActor(APlayerController * PlayerController,bool bSpawnIfMissing,bool * bOutSpawned)
```

Реализация для этой записи пока не установлена.

<a id="sym-108287"></a>

## UGameplayCameraSystemComponent::UGameplayCameraSystemComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraSystemComponent.h, строка 36 · prototype

```
UGameplayCameraSystemComponent::UGameplayCameraSystemComponent(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105253)

<a id="sym-108288"></a>

## UGameplayCameraSystemComponent::GetCameraView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraSystemComponent.h, строка 39 · prototype

```
void UGameplayCameraSystemComponent::GetCameraView(float DeltaTime,FMinimalViewInfo & DesiredView)
```

[Разбор связанной реализации](symbols-0106.md#sym-105254)

Комментарий исходника

```
Updates the camera system and returns the computed view.
```

<a id="sym-108289"></a>

## UGameplayCameraSystemComponent::ActivateCameraSystemForPlayerIndex

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraSystemComponent.h, строка 43 · prototype

```
void UGameplayCameraSystemComponent::ActivateCameraSystemForPlayerIndex(int32 PlayerIndex)
```

[Разбор связанной реализации](symbols-0106.md#sym-105257)

Комментарий исходника

```
Sets this component's actor as the view target for the given player.
```

<a id="sym-108290"></a>

## UGameplayCameraSystemComponent::ActivateCameraSystemForPlayerController

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraSystemComponent.h, строка 47 · prototype

```
void UGameplayCameraSystemComponent::ActivateCameraSystemForPlayerController(APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0106.md#sym-105258)

Комментарий исходника

```
Sets this component's actor as the view target for the given player.
```

<a id="sym-108291"></a>

## UGameplayCameraSystemComponent::IsCameraSystemActiveForPlayController

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraSystemComponent.h, строка 51 · prototype

```
bool UGameplayCameraSystemComponent::IsCameraSystemActiveForPlayController(APlayerController * PlayerController) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105259)

Комментарий исходника

```
Returns whether this component's actor is set as the view target for the given player.
```

<a id="sym-108292"></a>

## UGameplayCameraSystemComponent::DeactivateCameraSystem

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraSystemComponent.h, строка 55 · prototype

```
void UGameplayCameraSystemComponent::DeactivateCameraSystem(AActor * NextViewTarget=nullptr)
```

[Разбор связанной реализации](symbols-0106.md#sym-105260)

Комментарий исходника

```
Removes this component's actor from being the view target.
```

<a id="sym-108293"></a>

## UGameplayCameraSystemComponent::StartGlobalCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraSystemComponent.h, строка 60 · prototype

```
FCameraRigInstanceID UGameplayCameraSystemComponent::StartGlobalCameraModifierRig(const UCameraRigAsset * CameraRig,int32 OrderKey=0)
```

[Разбор связанной реализации](symbols-0106.md#sym-105263)

<a id="sym-108294"></a>

## UGameplayCameraSystemComponent::StartVisualCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraSystemComponent.h, строка 63 · prototype

```
FCameraRigInstanceID UGameplayCameraSystemComponent::StartVisualCameraModifierRig(const UCameraRigAsset * CameraRig,int32 OrderKey=0)
```

[Разбор связанной реализации](symbols-0106.md#sym-105264)

<a id="sym-108295"></a>

## UGameplayCameraSystemComponent::StopCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraSystemComponent.h, строка 66 · prototype

```
void UGameplayCameraSystemComponent::StopCameraModifierRig(FCameraRigInstanceID InstanceID,bool bImmediately=false)
```

[Разбор связанной реализации](symbols-0106.md#sym-105265)

<a id="sym-108296"></a>

## UGameplayCameraSystemComponent::OnRegister

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraSystemComponent.h, строка 71 · prototype

```
void UGameplayCameraSystemComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0106.md#sym-105255)

Комментарий исходника

```
UActorComponent interface.
```

<a id="sym-108297"></a>

## UGameplayCameraSystemComponent::BeginPlay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraSystemComponent.h, строка 72 · prototype

```
void UGameplayCameraSystemComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0106.md#sym-105261)

<a id="sym-108298"></a>

## UGameplayCameraSystemComponent::EndPlay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraSystemComponent.h, строка 73 · prototype

```
void UGameplayCameraSystemComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0106.md#sym-105262)

<a id="sym-108299"></a>

## UGameplayCameraSystemComponent::GetAsObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraSystemComponent.h, строка 76 · function

```
UObject * UGameplayCameraSystemComponent::GetAsObject()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 76–76

```
76 Возвращает this
```

<a id="sym-108300"></a>

## UGameplayCameraSystemComponent::CreateCameraSystemSpriteComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCameraSystemComponent.h, строка 81 · prototype

```
void UGameplayCameraSystemComponent::CreateCameraSystemSpriteComponent()
```

[Разбор связанной реализации](symbols-0106.md#sym-105256)

<a id="sym-108301"></a>

## AGameplayCamerasPlayerCameraManager::AGameplayCamerasPlayerCameraManager

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 85 · prototype

```
UE_API AGameplayCamerasPlayerCameraManager::AGameplayCamerasPlayerCameraManager(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0106.md#sym-105266)

<a id="sym-108302"></a>

## AGameplayCamerasPlayerCameraManager::StealPlayerController

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 91 · prototype

```
void AGameplayCamerasPlayerCameraManager::StealPlayerController(APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0106.md#sym-105269)

Комментарий исходника

```
Replace the camera manager currently set on the provided controller with this camera manager.
```

<a id="sym-108303"></a>

## AGameplayCamerasPlayerCameraManager::ReleasePlayerController

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 95 · prototype

```
void AGameplayCamerasPlayerCameraManager::ReleasePlayerController()
```

[Разбор связанной реализации](symbols-0106.md#sym-105270)

Комментарий исходника

```
Restore an originally stolen camera manager (see StealPlayerController).
```

<a id="sym-108304"></a>

## AGameplayCamerasPlayerCameraManager::ActivateGameplayCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 101 · prototype

```
UE_API void AGameplayCamerasPlayerCameraManager::ActivateGameplayCamera(UGameplayCameraComponentBase * GameplayCamera,EGameplayCameraComponentActivationMode ActivationMode=EGameplayCameraComponentActivationMode::Push)
```

[Разбор связанной реализации](symbols-0106.md#sym-105271)

Комментарий исходника

```
Activates the given component inside the manager's camera system.
```

<a id="sym-108305"></a>

## AGameplayCamerasPlayerCameraManager::DeactivateGameplayCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 105 · prototype

```
UE_API void AGameplayCamerasPlayerCameraManager::DeactivateGameplayCamera(UGameplayCameraComponentBase * GameplayCamera,bool bDeactivateAllCameraRigs=false)
```

[Разбор связанной реализации](symbols-0106.md#sym-105272)

Комментарий исходника

```
Deactivates a previously activated component.
```

<a id="sym-108306"></a>

## AGameplayCamerasPlayerCameraManager::ActivatePersistentBaseCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 111 · prototype

```
UE_API FCameraRigInstanceID AGameplayCamerasPlayerCameraManager::ActivatePersistentBaseCameraRig(UCameraRigAsset * CameraRig)
```

[Разбор связанной реализации](symbols-0106.md#sym-105273)

Комментарий исходника

```
Activates the given camera rig prefab in the base layer.
```

<a id="sym-108307"></a>

## AGameplayCamerasPlayerCameraManager::ActivatePersistentGlobalCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 115 · prototype

```
UE_API FCameraRigInstanceID AGameplayCamerasPlayerCameraManager::ActivatePersistentGlobalCameraRig(UCameraRigAsset * CameraRig)
```

[Разбор связанной реализации](symbols-0106.md#sym-105274)

Комментарий исходника

```
Activates the given camera rig prefab in the global layer.
```

<a id="sym-108308"></a>

## AGameplayCamerasPlayerCameraManager::ActivatePersistentVisualCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 119 · prototype

```
UE_API FCameraRigInstanceID AGameplayCamerasPlayerCameraManager::ActivatePersistentVisualCameraRig(UCameraRigAsset * CameraRig)
```

[Разбор связанной реализации](symbols-0106.md#sym-105275)

Комментарий исходника

```
Activates the given camera rig prefab in the visual layer.
```

<a id="sym-108309"></a>

## AGameplayCamerasPlayerCameraManager::DeactivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 123 · prototype

```
UE_API void AGameplayCamerasPlayerCameraManager::DeactivateCameraRig(FCameraRigInstanceID InstanceID,bool bImmediately=false)
```

[Разбор связанной реализации](symbols-0106.md#sym-105276)

Комментарий исходника

```
Deactivates a previously activated base, global, or visual camera rig.
```

<a id="sym-108310"></a>

## AGameplayCamerasPlayerCameraManager::StartGlobalCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 129 · prototype

```
UE_API FCameraRigInstanceID AGameplayCamerasPlayerCameraManager::StartGlobalCameraModifierRig(const UCameraRigAsset * CameraRig,int32 OrderKey=0)
```

[Разбор связанной реализации](symbols-0106.md#sym-105277)

Комментарий исходника

```
Starts a camera modifier rig on the global layer.
```

<a id="sym-108311"></a>

## AGameplayCamerasPlayerCameraManager::StartVisualCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 133 · prototype

```
UE_API FCameraRigInstanceID AGameplayCamerasPlayerCameraManager::StartVisualCameraModifierRig(const UCameraRigAsset * CameraRig,int32 OrderKey=0)
```

[Разбор связанной реализации](symbols-0106.md#sym-105278)

Комментарий исходника

```
Starts a camera modifier rig on the visual layer.
```

<a id="sym-108312"></a>

## AGameplayCamerasPlayerCameraManager::StopCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 137 · prototype

```
UE_API void AGameplayCamerasPlayerCameraManager::StopCameraModifierRig(FCameraRigInstanceID InstanceID,bool bImmediately=false)
```

[Разбор связанной реализации](symbols-0106.md#sym-105279)

Комментарий исходника

```
Stops a camera modifier rig on previously started on the global or visual layer.
```

<a id="sym-108313"></a>

## AGameplayCamerasPlayerCameraManager::StartCameraShakeAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 143 · prototype

```
UE_API FCameraShakeInstanceID AGameplayCamerasPlayerCameraManager::StartCameraShakeAsset(const UCameraShakeAsset * CameraShake,float ShakeScale=1.f,ECameraShakePlaySpace PlaySpace=ECameraShakePlaySpace::CameraLocal,FRotator UserPlaySpaceRotation=FRotator::ZeroRotator)
```

[Разбор связанной реализации](symbols-0106.md#sym-105280)

Комментарий исходника

```
Starts a new camera shake.
```

<a id="sym-108314"></a>

## AGameplayCamerasPlayerCameraManager::IsCameraShakeAssetPlaying

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 151 · prototype

```
UE_API bool AGameplayCamerasPlayerCameraManager::IsCameraShakeAssetPlaying(FCameraShakeInstanceID InInstanceID) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105281)

Комментарий исходника

```
Checks if a camera shake is running.
```

<a id="sym-108315"></a>

## AGameplayCamerasPlayerCameraManager::StopCameraShakeAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 155 · prototype

```
UE_API bool AGameplayCamerasPlayerCameraManager::StopCameraShakeAsset(FCameraShakeInstanceID InInstanceID,bool bImmediately=false)
```

[Разбор связанной реализации](symbols-0106.md#sym-105282)

Комментарий исходника

```
Stops a running camera shake.
```

<a id="sym-108316"></a>

## AGameplayCamerasPlayerCameraManager::InitializeFor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 160 · prototype

```
UE_API void AGameplayCamerasPlayerCameraManager::InitializeFor(APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0106.md#sym-105284)

Комментарий исходника

```
APlayerCameraManager interface.
```

<a id="sym-108317"></a>

## AGameplayCamerasPlayerCameraManager::SetViewTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 161 · prototype

```
UE_API void AGameplayCamerasPlayerCameraManager::SetViewTarget(AActor * NewViewTarget,FViewTargetTransitionParams TransitionParams=FViewTargetTransitionParams ())
```

[Разбор связанной реализации](symbols-0106.md#sym-105285)

<a id="sym-108318"></a>

## AGameplayCamerasPlayerCameraManager::ProcessViewRotation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 162 · prototype

```
UE_API void AGameplayCamerasPlayerCameraManager::ProcessViewRotation(float DeltaTime,FRotator & OutViewRotation,FRotator & OutDeltaRot)
```

[Разбор связанной реализации](symbols-0106.md#sym-105287)

<a id="sym-108319"></a>

## AGameplayCamerasPlayerCameraManager::DisplayDebug

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 165 · prototype

```
UE_API void AGameplayCamerasPlayerCameraManager::DisplayDebug(UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-0106.md#sym-105292)

Комментарий исходника

```
AActor interface.
```

<a id="sym-108320"></a>

## AGameplayCamerasPlayerCameraManager::BeginDestroy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 168 · prototype

```
UE_API void AGameplayCamerasPlayerCameraManager::BeginDestroy()
```

[Разбор связанной реализации](symbols-0106.md#sym-105267)

Комментарий исходника

```
UObject interface.
```

<a id="sym-108321"></a>

## AGameplayCamerasPlayerCameraManager::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 169 · prototype

```
UE_API void AGameplayCamerasPlayerCameraManager::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0106.md#sym-105268)

<a id="sym-108322"></a>

## AGameplayCamerasPlayerCameraManager::GetAsObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 172 · function

```
UObject * AGameplayCamerasPlayerCameraManager::GetAsObject()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 172–172

```
172 Возвращает this
```

<a id="sym-108323"></a>

## AGameplayCamerasPlayerCameraManager::DoUpdateCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 177 · prototype

```
UE_API void AGameplayCamerasPlayerCameraManager::DoUpdateCamera(float DeltaTime)
```

[Разбор связанной реализации](symbols-0106.md#sym-105289)

Комментарий исходника

```
APlayerCameraManager interface.
```

<a id="sym-108324"></a>

## AGameplayCamerasPlayerCameraManager::RunViewRotationPreviewUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 181 · prototype

```
void AGameplayCamerasPlayerCameraManager::RunViewRotationPreviewUpdate(float DeltaTime,FRotator & OutViewRotation,FRotator & OutDeltaRot)
```

[Разбор связанной реализации](symbols-0106.md#sym-105288)

<a id="sym-108325"></a>

## AGameplayCamerasPlayerCameraManager::EnsureNullContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 183 · prototype

```
void AGameplayCamerasPlayerCameraManager::EnsureNullContext()
```

[Разбор связанной реализации](symbols-0106.md#sym-105283)

<a id="sym-108326"></a>

## AGameplayCamerasPlayerCameraManager::OnContextStackChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 185 · prototype

```
void AGameplayCamerasPlayerCameraManager::OnContextStackChanged()
```

[Разбор связанной реализации](symbols-0106.md#sym-105290)

<a id="sym-108327"></a>

## AGameplayCamerasPlayerCameraManager::CleanUpViewTargetContexts

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayCamerasPlayerCameraManager.h, строка 186 · prototype

```
void AGameplayCamerasPlayerCameraManager::CleanUpViewTargetContexts()
```

[Разбор связанной реализации](symbols-0106.md#sym-105291)

<a id="sym-108328"></a>

## UGameplayControlRotationComponent::UGameplayControlRotationComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayControlRotationComponent.h, строка 33 · prototype

```
UGameplayControlRotationComponent::UGameplayControlRotationComponent(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105293)

Комментарий исходника

```
Create a new control rotation component.
```

<a id="sym-108329"></a>

## UGameplayControlRotationComponent::ActivateControlRotationManagementForPlayerIndex

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayControlRotationComponent.h, строка 40 · prototype

```
void UGameplayControlRotationComponent::ActivateControlRotationManagementForPlayerIndex(int32 PlayerIndex)
```

[Разбор связанной реализации](symbols-0106.md#sym-105297)

Комментарий исходника

```
Activates management of a player controller's control rotation. The component will set
the control rotation every frame based on the latest camera system update.
```

<a id="sym-108330"></a>

## UGameplayControlRotationComponent::ActivateControlRotationManagementForPlayerController

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayControlRotationComponent.h, строка 47 · prototype

```
void UGameplayControlRotationComponent::ActivateControlRotationManagementForPlayerController(APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0106.md#sym-105298)

Комментарий исходника

```
Activates management of a player controller's control rotation. The component will set
the control rotation every frame based on the latest camera system update.
```

<a id="sym-108331"></a>

## UGameplayControlRotationComponent::DeactivateControlRotationManagement

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayControlRotationComponent.h, строка 53 · prototype

```
void UGameplayControlRotationComponent::DeactivateControlRotationManagement()
```

[Разбор связанной реализации](symbols-0106.md#sym-105299)

Комментарий исходника

```
Deactivates management of a player controller's control rotation.
```

<a id="sym-108332"></a>

## UGameplayControlRotationComponent::BeginPlay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayControlRotationComponent.h, строка 58 · prototype

```
void UGameplayControlRotationComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0106.md#sym-105294)

Комментарий исходника

```
UActorComponent interface
```

<a id="sym-108333"></a>

## UGameplayControlRotationComponent::EndPlay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayControlRotationComponent.h, строка 59 · prototype

```
void UGameplayControlRotationComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0106.md#sym-105295)

<a id="sym-108334"></a>

## UGameplayControlRotationComponent::TickComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayControlRotationComponent.h, строка 60 · prototype

```
void UGameplayControlRotationComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0106.md#sym-105296)

<a id="sym-108335"></a>

## UGameplayControlRotationComponent::InitializeControlRotationService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayControlRotationComponent.h, строка 90 · prototype

```
void UGameplayControlRotationComponent::InitializeControlRotationService(APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0106.md#sym-105300)

<a id="sym-108336"></a>

## UGameplayControlRotationComponent::TeardownControlRotationService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/GameplayControlRotationComponent.h, строка 91 · prototype

```
void UGameplayControlRotationComponent::TeardownControlRotationService(bool bAllowUninitialized)
```

[Разбор связанной реализации](symbols-0106.md#sym-105301)

<a id="sym-108337"></a>

## IGameplayCameraSystemHost::GetCameraSystemEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 52 · prototype

```
UE_API TSharedPtr<FCameraSystemEvaluator> IGameplayCameraSystemHost::GetCameraSystemEvaluator()
```

Комментарий исходника

```
Gets the camera system evaluator.
```

<a id="sym-108338"></a>

## IGameplayCameraSystemHost::HasCameraSystem

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 55 · function

```
bool IGameplayCameraSystemHost::HasCameraSystem() const
```

Возвращает результат CameraSystemEvaluator.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает CameraSystemEvaluator.IsValid()
```

<a id="sym-108339"></a>

## IGameplayCameraSystemHost::GetAsObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 58 · function

```
UObject * IGameplayCameraSystemHost::GetAsObject()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 58–58

```
58 Возвращает nullptr
```

<a id="sym-108340"></a>

## IGameplayCameraSystemHost::GetAsScriptInterface

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 61 · prototype

```
UE_API TScriptInterface<IGameplayCameraSystemHost> IGameplayCameraSystemHost::GetAsScriptInterface()
```

[Разбор связанной реализации](symbols-0106.md#sym-105304)

Комментарий исходника

```
Returns this object as a script interface.
```

<a id="sym-108341"></a>

## IGameplayCameraSystemHost::FindActiveHost

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 66 · prototype

```
UE_API IGameplayCameraSystemHost * IGameplayCameraSystemHost::FindActiveHost(APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0106.md#sym-105316)

Комментарий исходника

```
Finds a valid host on the player controller's camera manager, or its view target.
```

<a id="sym-108342"></a>

## IGameplayCameraSystemHost::InitializeCameraSystem

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 71 · prototype

```
UE_API void IGameplayCameraSystemHost::InitializeCameraSystem()
```

[Разбор связанной реализации](symbols-0106.md#sym-105302)

Комментарий исходника

```
Creates a new camera system. Asserts if there is already one.
```

<a id="sym-108343"></a>

## IGameplayCameraSystemHost::InitializeCameraSystem

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 73 · prototype

```
UE_API void IGameplayCameraSystemHost::InitializeCameraSystem(const UE::Cameras::FCameraSystemEvaluatorCreateParams & Params)
```

[Разбор связанной реализации](symbols-0106.md#sym-105303)

Комментарий исходника

```
Creates a new camera system. Asserts if there is already one.
```

<a id="sym-108344"></a>

## IGameplayCameraSystemHost::EnsureCameraSystemInitialized

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 75 · prototype

```
UE_API void IGameplayCameraSystemHost::EnsureCameraSystemInitialized()
```

[Разбор связанной реализации](symbols-0106.md#sym-105317)

Комментарий исходника

```
Ensures that the camera system is created.
```

<a id="sym-108345"></a>

## IGameplayCameraSystemHost::DestroyCameraSystem

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 77 · prototype

```
UE_API void IGameplayCameraSystemHost::DestroyCameraSystem()
```

[Разбор связанной реализации](symbols-0106.md#sym-105318)

Комментарий исходника

```
Destroys the camera system.
```

<a id="sym-108346"></a>

## IGameplayCameraSystemHost::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 80 · prototype

```
UE_API void IGameplayCameraSystemHost::OnAddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0106.md#sym-105319)

Комментарий исходника

```
Should be called by the underlying object for garbage collection.
```

<a id="sym-108347"></a>

## IGameplayCameraSystemHost::UpdateCameraSystem

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 83 · prototype

```
UE_API void IGameplayCameraSystemHost::UpdateCameraSystem(float DeltaTime)
```

[Разбор связанной реализации](symbols-0106.md#sym-105320)

Комментарий исходника

```
Updates the camera system, if it exists.
```

<a id="sym-108348"></a>

## IGameplayCameraSystemHost::UpdateCameraSystemForEditorPreview

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 87 · prototype

```
UE_API void IGameplayCameraSystemHost::UpdateCameraSystemForEditorPreview(float DeltaTime)
```

[Разбор связанной реализации](symbols-0106.md#sym-105321)

Комментарий исходника

```
Updates the camera system, if it exists, for an editor world preview.
```

<a id="sym-108349"></a>

## IGameplayCameraSystemHost::ActivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 93 · prototype

```
UE_API FCameraRigInstanceID IGameplayCameraSystemHost::ActivateCameraRig(const UCameraRigAsset * CameraRig,TSharedPtr<FCameraEvaluationContext> EvaluationContext,ECameraRigLayer EvaluationLayer)
```

[Разбор связанной реализации](symbols-0106.md#sym-105305)

Комментарий исходника

```
Activates the given camera rig in the given layer. Should not be used with Main layer.
```

<a id="sym-108350"></a>

## IGameplayCameraSystemHost::DeactivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 99 · prototype

```
UE_API void IGameplayCameraSystemHost::DeactivateCameraRig(FCameraRigInstanceID InInstanceID,bool bImmediately=false)
```

[Разбор связанной реализации](symbols-0106.md#sym-105306)

Комментарий исходника

```
Deactivates a previously activated camera rig.
```

<a id="sym-108351"></a>

## IGameplayCameraSystemHost::StartCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 102 · prototype

```
UE_API FCameraRigInstanceID IGameplayCameraSystemHost::StartCameraModifierRig(const UCameraRigAsset * CameraRig,TSharedPtr<FCameraEvaluationContext> EvaluationContext,ECameraRigLayer EvaluationLayer,int32 OrderKey=0)
```

[Разбор связанной реализации](symbols-0106.md#sym-105307)

Комментарий исходника

```
Starts a camera modifier rig on the given layer.
```

<a id="sym-108352"></a>

## IGameplayCameraSystemHost::StopCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 109 · prototype

```
UE_API void IGameplayCameraSystemHost::StopCameraModifierRig(FCameraRigInstanceID InstanceID,bool bImmediately=false)
```

[Разбор связанной реализации](symbols-0106.md#sym-105308)

Комментарий исходника

```
Stops a camera modifier rig on previously started on the global or visual layer.
```

<a id="sym-108353"></a>

## IGameplayCameraSystemHost::StartCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 112 · prototype

```
UE_API FCameraShakeInstanceID IGameplayCameraSystemHost::StartCameraShake(const UCameraShakeAsset * CameraShake,float ShakeScale=1.f,ECameraShakePlaySpace PlaySpace=ECameraShakePlaySpace::CameraLocal,FRotator UserPlaySpaceRotation=FRotator::ZeroRotator)
```

[Разбор связанной реализации](symbols-0106.md#sym-105309)

Комментарий исходника

```
Starts a new camera shake.
```

<a id="sym-108354"></a>

## IGameplayCameraSystemHost::IsCameraShakePlaying

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 119 · prototype

```
UE_API bool IGameplayCameraSystemHost::IsCameraShakePlaying(FCameraShakeInstanceID InInstanceID) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105310)

Комментарий исходника

```
Checks if a camera shake is running.
```

<a id="sym-108355"></a>

## IGameplayCameraSystemHost::StopCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 122 · prototype

```
UE_API bool IGameplayCameraSystemHost::StopCameraShake(FCameraShakeInstanceID InInstanceID,bool bImmediately=false)
```

[Разбор связанной реализации](symbols-0106.md#sym-105311)

Комментарий исходника

```
Stops a running camera shake.
```

<a id="sym-108356"></a>

## IGameplayCameraSystemHost::StartAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 125 · prototype

```
FCameraActionInstanceID IGameplayCameraSystemHost::StartAction(const UCameraAction * CameraAction)
```

[Разбор связанной реализации](symbols-0106.md#sym-105312)

Комментарий исходника

```
Starts a new camera action.
```

<a id="sym-108357"></a>

## IGameplayCameraSystemHost::IsActionRunning

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 128 · prototype

```
bool IGameplayCameraSystemHost::IsActionRunning(const FCameraActionInstanceID InInstanceID) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105313)

Комментарий исходника

```
Returns whether a given camera action instance is running.
```

<a id="sym-108358"></a>

## IGameplayCameraSystemHost::StopAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 131 · prototype

```
bool IGameplayCameraSystemHost::StopAction(const FCameraActionInstanceID InInstanceID)
```

[Разбор связанной реализации](symbols-0106.md#sym-105314)

Комментарий исходника

```
Stops a given camera action instance.
```

<a id="sym-108359"></a>

## IGameplayCameraSystemHost::StopAllActionsOfClass

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 134 · prototype

```
bool IGameplayCameraSystemHost::StopAllActionsOfClass(TSubclassOf<UCameraAction> InActionClass)
```

[Разбор связанной реализации](symbols-0106.md#sym-105315)

Комментарий исходника

```
Stops all camera action instances of a given class.
```

<a id="sym-108360"></a>

## IGameplayCameraSystemHost::DebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameFramework/IGameplayCameraSystemHost.h, строка 144 · prototype

```
void IGameplayCameraSystemHost::DebugDraw(UCanvas * Canvas,APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0106.md#sym-105323)

<a id="sym-108361"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameplayCameras.h, строка 30 · prototype

```
TEXT ("Camera System Evaluation"),STATGROUP_CameraSystem,STATCAT_Advanced DECLARE_LOG_CATEGORY_EXTERN(LogCameraSystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-108362"></a>

## UE::Cameras::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameplayCamerasDelegates.h, строка 20 · prototype

```
UE::Cameras::DECLARE_MULTICAST_DELEGATE_OneParam(FOnCameraAssetBuilt,const UCameraAsset *)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCameraAssetBuilt,const UCameraAsset *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-108363"></a>

## UE::Cameras::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameplayCamerasDelegates.h, строка 21 · prototype

```
UE::Cameras::DECLARE_MULTICAST_DELEGATE_OneParam(FOnCameraRigAssetBuilt,const UCameraRigAsset *)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCameraRigAssetBuilt,const UCameraRigAsset *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-108364"></a>

## UE::Cameras::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameplayCamerasDelegates.h, строка 22 · prototype

```
UE::Cameras::DECLARE_MULTICAST_DELEGATE_OneParam(FOnCameraShakeAssetBuilt,const UCameraShakeAsset *)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCameraShakeAssetBuilt,const UCameraShakeAsset *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-108365"></a>

## UE::Cameras::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameplayCamerasDelegates.h, строка 23 · prototype

```
UE::Cameras::DECLARE_MULTICAST_DELEGATE_OneParam(FOnCameraNodeChanged,const UCameraNode *)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCameraNodeChanged,const UCameraNode *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-108366"></a>

## UE::Cameras::FGameplayCamerasDelegates::OnCameraAssetBuilt

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameplayCamerasDelegates.h, строка 33 · function

```
FOnCameraAssetBuilt & UE::Cameras::FGameplayCamerasDelegates::OnCameraAssetBuilt()
```

Границы Ctags · строки 33–36

```
35 Возвращает OnCameraAssetBuiltDelegate
```

<a id="sym-108367"></a>

## UE::Cameras::FGameplayCamerasDelegates::OnCameraRigAssetBuilt

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameplayCamerasDelegates.h, строка 39 · function

```
FOnCameraRigAssetBuilt & UE::Cameras::FGameplayCamerasDelegates::OnCameraRigAssetBuilt()
```

Границы Ctags · строки 39–42

```
41 Возвращает OnCameraRigAssetBuiltDelegate
```

<a id="sym-108368"></a>

## UE::Cameras::FGameplayCamerasDelegates::OnCameraShakeAssetBuilt

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameplayCamerasDelegates.h, строка 45 · function

```
FOnCameraShakeAssetBuilt & UE::Cameras::FGameplayCamerasDelegates::OnCameraShakeAssetBuilt()
```

Границы Ctags · строки 45–48

```
47 Возвращает OnCameraShakeAssetBuiltDelegate
```

<a id="sym-108369"></a>

## UE::Cameras::FGameplayCamerasDelegates::OnCustomCameraNodeParametersChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameplayCamerasDelegates.h, строка 51 · function

```
FOnCameraNodeChanged & UE::Cameras::FGameplayCamerasDelegates::OnCustomCameraNodeParametersChanged()
```

Границы Ctags · строки 51–54

```
53 Возвращает OnCustomCameraNodeParametersChangedDelegate
```

<a id="sym-108370"></a>

## UGameplayCamerasSettings::UGameplayCamerasSettings

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/GameplayCamerasSettings.h, строка 23 · prototype

```
UGameplayCamerasSettings::UGameplayCamerasSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0106.md#sym-105348)

<a id="sym-108371"></a>

## UE::Cameras::FObjectReferenceFinder::FObjectReferenceFinder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Helpers/ObjectReferenceFinder.h, строка 24 · prototype

```
UE_API UE::Cameras::FObjectReferenceFinder::FObjectReferenceFinder(UObject * InRootObject,TArrayView<UObject * > InReferencedObjects)
```

[Разбор связанной реализации](symbols-0106.md#sym-105379)

Комментарий исходника

```
Creates a new instance of the reference finder.
```

<a id="sym-108372"></a>

## UE::Cameras::FObjectReferenceFinder::CollectReferences

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Helpers/ObjectReferenceFinder.h, строка 27 · prototype

```
UE_API void UE::Cameras::FObjectReferenceFinder::CollectReferences()
```

[Разбор связанной реализации](symbols-0106.md#sym-105381)

Комментарий исходника

```
Runs the reference finding.
```

<a id="sym-108373"></a>

## UE::Cameras::FObjectReferenceFinder::HasAnyObjectReference

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Helpers/ObjectReferenceFinder.h, строка 30 · prototype

```
UE_API bool UE::Cameras::FObjectReferenceFinder::HasAnyObjectReference() const
```

[Разбор связанной реализации](symbols-0106.md#sym-105382)

Комментарий исходника

```
Whether any object was found in the package that references any of the target objects.
```

<a id="sym-108374"></a>

## UE::Cameras::FObjectReferenceFinder::GetObjectReferenceCount

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Helpers/ObjectReferenceFinder.h, строка 33 · prototype

```
UE_API int32 UE::Cameras::FObjectReferenceFinder::GetObjectReferenceCount(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105383)

Комментарий исходника

```
Returns the number of found references to the given target object.
```

<a id="sym-108375"></a>

## UE::Cameras::FObjectReferenceFinder::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Helpers/ObjectReferenceFinder.h, строка 38 · prototype

```
UE_API FArchive & UE::Cameras::FObjectReferenceFinder::operator <<(UObject * & ObjRef)
```

[Разбор связанной реализации](symbols-0106.md#sym-105384)

Комментарий исходника

```
FArchive interface.
```

<a id="sym-108376"></a>

## UE::Cameras::FObjectReferenceFinder::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Helpers/ObjectReferenceFinder.h, строка 42 · prototype

```
void UE::Cameras::FObjectReferenceFinder::Initialize(UObject * InRootObject)
```

[Разбор связанной реализации](symbols-0106.md#sym-105380)

<a id="sym-108377"></a>

## UE::Cameras::FOutgoingReferenceFinder::FOutgoingReferenceFinder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Helpers/OutgoingReferenceFinder.h, строка 47 · prototype

```
UE_API UE::Cameras::FOutgoingReferenceFinder::FOutgoingReferenceFinder(UObject * InRootObject,UClass * InReferencedObjectClass)
```

[Разбор связанной реализации](symbols-0106.md#sym-105385)

Комментарий исходника

```
Creates a new instance of the reference finder.
```

<a id="sym-108378"></a>

## UE::Cameras::FOutgoingReferenceFinder::FOutgoingReferenceFinder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Helpers/OutgoingReferenceFinder.h, строка 50 · prototype

```
UE_API UE::Cameras::FOutgoingReferenceFinder::FOutgoingReferenceFinder(UObject * InRootObject,TArrayView<UClass * > InReferencedObjectClasses)
```

[Разбор связанной реализации](symbols-0106.md#sym-105386)

Комментарий исходника

```
Creates a new instance of the reference finder.
```

<a id="sym-108379"></a>

## UE::Cameras::FOutgoingReferenceFinder::CollectReferences

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Helpers/OutgoingReferenceFinder.h, строка 53 · prototype

```
UE_API void UE::Cameras::FOutgoingReferenceFinder::CollectReferences()
```

[Разбор связанной реализации](symbols-0106.md#sym-105388)

Комментарий исходника

```
Runs the reference finding.
```

<a id="sym-108380"></a>

## UE::Cameras::FOutgoingReferenceFinder::GetReferencesOfClass

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Helpers/OutgoingReferenceFinder.h, строка 57 · prototype

```
bool UE::Cameras::FOutgoingReferenceFinder::GetReferencesOfClass(TArray<ObjectClass * > & OutReferencedObjects) const
```

[Разбор связанной реализации](symbols-0109.md#sym-108386)

Комментарий исходника

```
Gets the references of a given class.
```

<a id="sym-108381"></a>

## UE::Cameras::FOutgoingReferenceFinder::GetAllReferences

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Helpers/OutgoingReferenceFinder.h, строка 60 · prototype

```
UE_API bool UE::Cameras::FOutgoingReferenceFinder::GetAllReferences(TArray<UObject * > & OutReferencedObjects) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105389)

Комментарий исходника

```
Gets all referenced objects.
```

<a id="sym-108382"></a>

## UE::Cameras::FOutgoingReferenceFinder::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Helpers/OutgoingReferenceFinder.h, строка 65 · prototype

```
UE_API FArchive & UE::Cameras::FOutgoingReferenceFinder::operator <<(UObject * & ObjRef)
```

[Разбор связанной реализации](symbols-0106.md#sym-105390)

Комментарий исходника

```
FArchive interface.
```

<a id="sym-108383"></a>

## UE::Cameras::FOutgoingReferenceFinder::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Helpers/OutgoingReferenceFinder.h, строка 69 · prototype

```
void UE::Cameras::FOutgoingReferenceFinder::Initialize(UObject * InRootObject)
```

[Разбор связанной реализации](symbols-0106.md#sym-105387)

<a id="sym-108384"></a>

## UE::Cameras::FOutgoingReferenceFinder::MatchesAnyTargetClass

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Helpers/OutgoingReferenceFinder.h, строка 71 · prototype

```
bool UE::Cameras::FOutgoingReferenceFinder::MatchesAnyTargetClass(UClass * InObjClass) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105391)

<a id="sym-108385"></a>

## UE::Cameras::FOutgoingReferenceFinder::IsIgnoredClass

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Helpers/OutgoingReferenceFinder.h, строка 72 · prototype

```
bool UE::Cameras::FOutgoingReferenceFinder::IsIgnoredClass(UClass * InObjClass) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105392)

<a id="sym-108386"></a>

## UE::Cameras::FOutgoingReferenceFinder::GetReferencesOfClass

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Helpers/OutgoingReferenceFinder.h, строка 104 · function

```
bool UE::Cameras::FOutgoingReferenceFinder::GetReferencesOfClass(TArray<ObjectClass * > & OutReferencedObjects) const
```

AST · строки 104–120

```
106 Объявляет — bool bHadAny = false;
107 Объявляет — UClass* ObjectClassClass = ObjectClass::StaticClass();
108 Перебор — for (const auto& Pair : ReferencedObjects)
110   Если (Pair.Key->IsChildOf(ObjectClassClass))
112     Обновляет bHadAny операцией |= с (Pair.Value.Num() > 0)
113     Перебор — for (UObject* Obj : Pair.Value)
115       Вызывает OutReferencedObjects.Add(CastChecked<ObjectClass>(Obj))
119 Возвращает bHadAny
```

<a id="sym-108387"></a>

## UE::Cameras::IGameplayCamerasLiveEditListener::~IGameplayCamerasLiveEditListener

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/IGameplayCamerasLiveEditListener.h, строка 30 · prototype

```
UE::Cameras::IGameplayCamerasLiveEditListener::~IGameplayCamerasLiveEditListener()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-108388"></a>

## UE::Cameras::IGameplayCamerasLiveEditListener::PostBuildAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/IGameplayCamerasLiveEditListener.h, строка 33 · function

```
void UE::Cameras::IGameplayCamerasLiveEditListener::PostBuildAsset(const FGameplayCameraAssetBuildEvent & BuildEvent)
```

Передаёт управление OnPostBuildAsset с аргументами BuildEvent. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает OnPostBuildAsset(BuildEvent)
```

<a id="sym-108389"></a>

## UE::Cameras::IGameplayCamerasLiveEditListener::PostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/IGameplayCamerasLiveEditListener.h, строка 35 · function

```
void UE::Cameras::IGameplayCamerasLiveEditListener::PostEditChangeProperty(const UCameraNode * InCameraNode,const FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление OnPostEditChangeProperty с аргументами InCameraNode, PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает OnPostEditChangeProperty(InCameraNode, PropertyChangedEvent)
```

<a id="sym-108390"></a>

## UE::Cameras::IGameplayCamerasLiveEditListener::OnPostBuildAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/IGameplayCamerasLiveEditListener.h, строка 40 · function

```
void UE::Cameras::IGameplayCamerasLiveEditListener::OnPostBuildAsset(const FGameplayCameraAssetBuildEvent & BuildEvent)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-108391"></a>

## UE::Cameras::IGameplayCamerasLiveEditListener::OnPostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/IGameplayCamerasLiveEditListener.h, строка 42 · function

```
void UE::Cameras::IGameplayCamerasLiveEditListener::OnPostEditChangeProperty(const UCameraNode * InCameraNode,const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-108392"></a>

## UE::Cameras::IGameplayCamerasLiveEditManager::~IGameplayCamerasLiveEditManager

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/IGameplayCamerasLiveEditManager.h, строка 27 · prototype

```
UE::Cameras::IGameplayCamerasLiveEditManager::~IGameplayCamerasLiveEditManager()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-108393"></a>

## UE::Cameras::IGameplayCamerasLiveEditManager::CanRunInEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/IGameplayCamerasLiveEditManager.h, строка 30 · prototype

```
bool UE::Cameras::IGameplayCamerasLiveEditManager::CanRunInEditor() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-108394"></a>

## UE::Cameras::IGameplayCamerasLiveEditManager::NotifyPostBuildAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/IGameplayCamerasLiveEditManager.h, строка 33 · prototype

```
void UE::Cameras::IGameplayCamerasLiveEditManager::NotifyPostBuildAsset(const UPackage * InAssetPackage) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-108395"></a>

## UE::Cameras::IGameplayCamerasLiveEditManager::AddListener

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/IGameplayCamerasLiveEditManager.h, строка 36 · prototype

```
void UE::Cameras::IGameplayCamerasLiveEditManager::AddListener(const UPackage * InAssetPackage,IGameplayCamerasLiveEditListener * Listener)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-108396"></a>

## UE::Cameras::IGameplayCamerasLiveEditManager::RemoveListener

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/IGameplayCamerasLiveEditManager.h, строка 38 · prototype

```
void UE::Cameras::IGameplayCamerasLiveEditManager::RemoveListener(const UPackage * InAssetPackage,IGameplayCamerasLiveEditListener * Listener)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-108397"></a>

## UE::Cameras::IGameplayCamerasLiveEditManager::NotifyPostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/IGameplayCamerasLiveEditManager.h, строка 41 · prototype

```
void UE::Cameras::IGameplayCamerasLiveEditManager::NotifyPostEditChangeProperty(const UCameraNode * InCameraNode,const FPropertyChangedEvent & PropertyChangedEvent) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-108398"></a>

## UE::Cameras::IGameplayCamerasLiveEditManager::AddListener

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/IGameplayCamerasLiveEditManager.h, строка 44 · prototype

```
void UE::Cameras::IGameplayCamerasLiveEditManager::AddListener(const UCameraNode * InCameraNode,IGameplayCamerasLiveEditListener * Listener)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-108399"></a>

## UE::Cameras::IGameplayCamerasLiveEditManager::RemoveListener

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/IGameplayCamerasLiveEditManager.h, строка 46 · prototype

```
void UE::Cameras::IGameplayCamerasLiveEditManager::RemoveListener(const UCameraNode * InCameraNode,IGameplayCamerasLiveEditListener * Listener)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-108400"></a>

## UE::Cameras::IGameplayCamerasLiveEditManager::RemoveListener

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/IGameplayCamerasLiveEditManager.h, строка 49 · prototype

```
void UE::Cameras::IGameplayCamerasLiveEditManager::RemoveListener(IGameplayCamerasLiveEditListener * Listener)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-108401"></a>

## IGameplayCamerasModule::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/IGameplayCamerasModule.h, строка 28 · prototype

```
IGameplayCamerasModule & IGameplayCamerasModule::Get()
```

[Разбор связанной реализации](symbols-0106.md#sym-105335)

Комментарий исходника

```
Singleton-like access to ICameraModule

@return The ICameraModule instance, loading the module on demand if needed
```

<a id="sym-108402"></a>

## IGameplayCamerasModule::RegisterBlendableStruct

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/IGameplayCamerasModule.h, строка 31 · prototype

```
void IGameplayCamerasModule::RegisterBlendableStruct(const UScriptStruct * StructType,UE::Cameras::FBlendableStructTypeErasedInterpolator Interpolator)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-108403"></a>

## IGameplayCamerasModule::GetBlendableStructs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/IGameplayCamerasModule.h, строка 33 · prototype

```
TConstArrayView<UE::Cameras::FBlendableStructInfo> IGameplayCamerasModule::GetBlendableStructs() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-108404"></a>

## IGameplayCamerasModule::UnregisterBlendableStruct

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/IGameplayCamerasModule.h, строка 35 · prototype

```
void IGameplayCamerasModule::UnregisterBlendableStruct(const UScriptStruct * StructType)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-108405"></a>

## IGameplayCamerasModule::GetLiveEditManager

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/IGameplayCamerasModule.h, строка 43 · prototype

```
TSharedPtr<IGameplayCamerasLiveEditManager> IGameplayCamerasModule::GetLiveEditManager() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-108406"></a>

## IGameplayCamerasModule::SetLiveEditManager

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/IGameplayCamerasModule.h, строка 48 · prototype

```
void IGameplayCamerasModule::SetLiveEditManager(TSharedPtr<IGameplayCamerasLiveEditManager> InLiveEditManager)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-108407"></a>

## UE::Cameras::FCameraAimingMath::ComputeCorrection

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraAimingMath.h, строка 35 · prototype

```
ECameraAimingResult UE::Cameras::FCameraAimingMath::ComputeCorrection(const FCameraNodeEvaluationResult & Result,const FVector3d & DesiredTarget,FRotator3d & OutCorrection)
```

[Разбор связанной реализации](symbols-0106.md#sym-105394)

Комментарий исходника

```
Computes the rotation correction needed for the given camera to be aimed at the given target.
```

<a id="sym-108408"></a>

## UE::Cameras::FCameraAimingMath::FindPivotJoint

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraAimingMath.h, строка 38 · prototype

```
const FCameraRigJoint * UE::Cameras::FCameraAimingMath::FindPivotJoint(const FCameraNodeEvaluationResult & Result)
```

[Разбор связанной реализации](symbols-0106.md#sym-105398)

Комментарий исходника

```
Finds the pivot joint in the given evaluation result.
```

<a id="sym-108409"></a>

## UE::Cameras::FCameraAimingMath::FindPivotJoint

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraAimingMath.h, строка 40 · prototype

```
const FCameraRigJoint * UE::Cameras::FCameraAimingMath::FindPivotJoint(const FCameraRigJoints & CameraRigJoints)
```

[Разбор связанной реализации](symbols-0106.md#sym-105399)

Комментарий исходника

```
Finds the pivot joint in the given camera rig joints.
```

<a id="sym-108410"></a>

## UE::Cameras::FCameraAimingMath::ComputeTwoBonesCorrection

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraAimingMath.h, строка 43 · prototype

```
bool UE::Cameras::FCameraAimingMath::ComputeTwoBonesCorrection(const FCameraPose & CurrentPose,const FVector3d & PivotLocation,const FVector3d & DesiredTarget,FRotator3d & OutCorrection)
```

[Разбор связанной реализации](symbols-0106.md#sym-105395)

Комментарий исходника

```
Computes the rotation correction needed for the given camera to be aimed at the given target.
```

<a id="sym-108411"></a>

## UE::Cameras::FCameraAimingMath::ComputeTwoBonesCorrection

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraAimingMath.h, строка 49 · prototype

```
bool UE::Cameras::FCameraAimingMath::ComputeTwoBonesCorrection(const FCameraPose & CurrentPose,const FRotator3d & AimOffsetAngles,const FVector3d & PivotLocation,const FVector3d & DesiredTarget,FRotator3d & OutCorrection)
```

[Разбор связанной реализации](symbols-0106.md#sym-105396)

Комментарий исходника

```
As per the other ComputeTwoBonesCorrection function, but take into account an additional angular offset for the
camera's line of sight. These angles should be expressed in the pivot's coordinate system.
```

<a id="sym-108412"></a>

## UE::Cameras::FCameraAimingMath::ComputeTwoBonesCorrection

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraAimingMath.h, строка 50 · prototype

```
bool UE::Cameras::FCameraAimingMath::ComputeTwoBonesCorrection(const FCameraPose & CurrentPose,const FVector3d & CustomAim,const FVector3d & PivotLocation,const FVector3d & DesiredTarget,FRotator3d & OutCorrection)
```

[Разбор связанной реализации](symbols-0106.md#sym-105397)

<a id="sym-108413"></a>

## UE::Cameras::FCameraAimingMath::GetAngleBetween

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraAimingMath.h, строка 53 · prototype

```
double UE::Cameras::FCameraAimingMath::GetAngleBetween(const FVector3d & AimA,const FVector3d & AimB)
```

[Разбор связанной реализации](symbols-0106.md#sym-105403)

Комментарий исходника

```
Computes the difference between two aim vectors.
```

<a id="sym-108414"></a>

## UE::Cameras::FCameraAimingMath::GetRotationBetween

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraAimingMath.h, строка 56 · prototype

```
FRotator3d UE::Cameras::FCameraAimingMath::GetRotationBetween(const FVector3d & AimA,const FVector3d & AimB)
```

[Разбор связанной реализации](symbols-0106.md#sym-105404)

Комментарий исходника

```
Computes the rotation between two aim vectors.
```

<a id="sym-108415"></a>

## UE::Cameras::FCameraAimingMath::GetNoRollRotationBetween

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraAimingMath.h, строка 59 · prototype

```
FRotator3d UE::Cameras::FCameraAimingMath::GetNoRollRotationBetween(const FVector3d & AimA,const FVector3d & AimB)
```

[Разбор связанной реализации](symbols-0106.md#sym-105405)

Комментарий исходника

```
Computes the rotation between two aim vectors, using only yaw and pitch.
```

<a id="sym-108416"></a>

## UE::Cameras::FCameraAimingMath::RaySphereIntersectExit

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraAimingMath.h, строка 63 · prototype

```
bool UE::Cameras::FCameraAimingMath::RaySphereIntersectExit(const FRay3d & Ray,const FVector3d & SphereOrigin,double SphereRadius,double & OutRayIntersectDistance)
```

[Разбор связанной реализации](symbols-0106.md#sym-105401)

<a id="sym-108417"></a>

## UE::Cameras::FCameraAimingMath::RaySphereIntersectExit

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraAimingMath.h, строка 64 · prototype

```
bool UE::Cameras::FCameraAimingMath::RaySphereIntersectExit(const FVector3d & RayStart,const FVector3d & RayDir,const FVector3d & SphereOrigin,double SphereRadius,double & OutRayIntersectDistance)
```

[Разбор связанной реализации](symbols-0106.md#sym-105402)

<a id="sym-108418"></a>

## UE::Cameras::FFramingZone::FFramingZone

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraFramingZoneMath.h, строка 32 · prototype

```
UE_API UE::Cameras::FFramingZone::FFramingZone()
```

[Разбор связанной реализации](symbols-0106.md#sym-105409)

Комментарий исходника

```
Builds an empty framing zone.
```

<a id="sym-108419"></a>

## UE::Cameras::FFramingZone::Width

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraFramingZoneMath.h, строка 35 · function

```
double UE::Cameras::FFramingZone::Width() const
```

Возвращает результат FMath::Max с аргументами 0.0, RightBound - LeftBound. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FMath::Max(0.0, RightBound - LeftBound)
```

<a id="sym-108420"></a>

## UE::Cameras::FFramingZone::Height

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraFramingZoneMath.h, строка 38 · function

```
double UE::Cameras::FFramingZone::Height() const
```

Возвращает результат FMath::Max с аргументами 0.0, BottomBound - TopBound. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает FMath::Max(0.0, BottomBound - TopBound)
```

<a id="sym-108421"></a>

## UE::Cameras::FFramingZone::Center

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraFramingZoneMath.h, строка 41 · function

```
FVector2d UE::Cameras::FFramingZone::Center() const
```

AST · строки 41–41

```
41 Возвращает FVector2d((LeftBound + RightBound) / 2.0, (TopBound + BottomBound) / 2.0)
```

<a id="sym-108422"></a>

## UE::Cameras::FFramingZone::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraFramingZoneMath.h, строка 47 · prototype

```
UE_API bool UE::Cameras::FFramingZone::IsValid() const
```

[Разбор связанной реализации](symbols-0106.md#sym-105410)

Комментарий исходника

```
Returns whether this framing zone is well-formed (bounds in 0..1 UI space, 
with left/top bounds lesser than or equal to right/bottom bounds).
```

<a id="sym-108423"></a>

## UE::Cameras::FFramingZone::ClampBounds

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraFramingZoneMath.h, строка 50 · prototype

```
UE_API void UE::Cameras::FFramingZone::ClampBounds()
```

[Разбор связанной реализации](symbols-0106.md#sym-105411)

Комментарий исходника

```
Makes sure all the bounds have valid values between 0 and 1.
```

<a id="sym-108424"></a>

## UE::Cameras::FFramingZone::ClampBounds

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraFramingZoneMath.h, строка 56 · prototype

```
UE_API void UE::Cameras::FFramingZone::ClampBounds(const FVector2d & MustContain)
```

[Разбор связанной реализации](symbols-0106.md#sym-105412)

Комментарий исходника

```
Makes sure all the bounds have valid values between 0 and 1, and that the
enclosed rectangle contains the given target point.
```

<a id="sym-108425"></a>

## UE::Cameras::FFramingZone::ClampBounds

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraFramingZoneMath.h, строка 62 · prototype

```
UE_API void UE::Cameras::FFramingZone::ClampBounds(const FVector2d & MustContain,double Margin)
```

[Разбор связанной реализации](symbols-0106.md#sym-105413)

Комментарий исходника

```
Makes sure all the bounds have valid values between 0 and 1, and that the
enclosed rectangle contains the given target point, with a uniform margin.
```

<a id="sym-108426"></a>

## UE::Cameras::FFramingZone::ClampBounds

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraFramingZoneMath.h, строка 68 · prototype

```
UE_API void UE::Cameras::FFramingZone::ClampBounds(const FFramingZone & MustContain)
```

[Разбор связанной реализации](symbols-0106.md#sym-105414)

Комментарий исходника

```
Makes sure all the bounds have valid values between 0 and 1, and that the
enclosed rectangle contains the given inner rectangle.
```

<a id="sym-108427"></a>

## UE::Cameras::FFramingZone::Add

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraFramingZoneMath.h, строка 73 · prototype

```
UE_API void UE::Cameras::FFramingZone::Add(const FFramingZone & Other)
```

[Разбор связанной реализации](symbols-0106.md#sym-105415)

Комментарий исходника

```
Expands this framing zone to include the other framing zone.
```

<a id="sym-108428"></a>

## UE::Cameras::FFramingZone::Contains

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraFramingZoneMath.h, строка 76 · prototype

```
UE_API bool UE::Cameras::FFramingZone::Contains(const FVector2d & Point) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105416)

Комментарий исходника

```
Checks whether the given point (in 0..1 UI space) is inside this zone.
```

<a id="sym-108429"></a>

## UE::Cameras::FFramingZone::ComputeClosestIntersection

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraFramingZoneMath.h, строка 82 · prototype

```
UE_API FVector2d UE::Cameras::FFramingZone::ComputeClosestIntersection(const FVector2d & Origin,const FVector2d & LineDir,bool bLineDirIsNormalized=false) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105417)

Комментарий исходника

```
Computes intersections between a line and the zone's box, and returns the one closest
to the line's origin point.
```

<a id="sym-108430"></a>

## UE::Cameras::FFramingZone::GetNormalizedBounds

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraFramingZoneMath.h, строка 85 · prototype

```
UE_API FVector4d UE::Cameras::FFramingZone::GetNormalizedBounds() const
```

[Разбор связанной реализации](symbols-0106.md#sym-105419)

Комментарий исходника

```
Gets the inner margins of this zone compared to the screen's center.
```

<a id="sym-108431"></a>

## UE::Cameras::FFramingZone::GetCanvasPosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraFramingZoneMath.h, строка 88 · prototype

```
UE_API FVector2d UE::Cameras::FFramingZone::GetCanvasPosition(const FVector2d & CanvasSize) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105421)

Комментарий исходника

```
Gets the coordinates of the top-left corner of the zone, in 0..Width/Height canvas units.
```

<a id="sym-108432"></a>

## UE::Cameras::FFramingZone::GetCanvasSize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraFramingZoneMath.h, строка 90 · prototype

```
UE_API FVector2d UE::Cameras::FFramingZone::GetCanvasSize(const FVector2d & CanvasSize) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105422)

Комментарий исходника

```
Gets the size of the zone, in 0..Width/Height canvas units.
```

<a id="sym-108433"></a>

## UE::Cameras::FFramingZone::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraFramingZoneMath.h, строка 92 · prototype

```
UE_API void UE::Cameras::FFramingZone::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0106.md#sym-105423)

<a id="sym-108434"></a>

## UE::Cameras::FFramingZone::FromScreenMargins

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraFramingZoneMath.h, строка 97 · prototype

```
UE_API FFramingZone UE::Cameras::FFramingZone::FromScreenMargins(const FCameraFramingZone & Margins)
```

[Разбор связанной реализации](symbols-0106.md#sym-105406)

Комментарий исходника

```
Build a framing zone from a set of margins relative to the screen edge.
```

<a id="sym-108435"></a>

## UE::Cameras::FFramingZone::FromRelativeMargins

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraFramingZoneMath.h, строка 100 · prototype

```
UE_API FFramingZone UE::Cameras::FFramingZone::FromRelativeMargins(const FVector2d & ScreenLocation,const FCameraFramingZone & Margins)
```

[Разбор связанной реализации](symbols-0106.md#sym-105407)

Комментарий исходника

```
Build a framing zone from a set of margins relative to a screen location.
```

<a id="sym-108436"></a>

## UE::Cameras::FFramingZone::FromPoints

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraFramingZoneMath.h, строка 103 · prototype

```
UE_API FFramingZone UE::Cameras::FFramingZone::FromPoints(TConstArrayView<FVector2d> ScreenPoints)
```

[Разбор связанной реализации](symbols-0106.md#sym-105408)

Комментарий исходника

```
Build a framing zone that encompasses all the given points (in 0..1 UI space).
```

<a id="sym-108437"></a>

## UE::Cameras::FFramingZone::GetNormalizedBound

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraFramingZoneMath.h, строка 107 · prototype

```
double UE::Cameras::FFramingZone::GetNormalizedBound(double Bound)
```

[Разбор связанной реализации](symbols-0106.md#sym-105420)

<a id="sym-108438"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraFramingZoneMath.h, строка 110 · prototype

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FFramingZone & FramingZone)
```

[Разбор связанной реализации](symbols-0106.md#sym-105424)

<a id="sym-108439"></a>

## UE::Cameras::FCameraNodeSpaceParams::FCameraNodeSpaceParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraNodeSpaceMath.h, строка 23 · prototype

```
UE::Cameras::FCameraNodeSpaceParams::FCameraNodeSpaceParams(const FCameraNodeEvaluationParams & InEvaluationParams,const FCameraNodeEvaluationResult & InEvaluationResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105425)

Комментарий исходника

```
Creates a new FCameraNodeSpaceParams.
```

<a id="sym-108440"></a>

## UE::Cameras::FCameraNodeSpaceParams::GetActiveContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraNodeSpaceMath.h, строка 26 · prototype

```
TSharedPtr<const FCameraEvaluationContext> UE::Cameras::FCameraNodeSpaceParams::GetActiveContext() const
```

[Разбор связанной реализации](symbols-0106.md#sym-105426)

Комментарий исходника

```
Gets the active context on the root node's main stack.
```

<a id="sym-108441"></a>

## UE::Cameras::FCameraNodeSpaceParams::GetOwningContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraNodeSpaceMath.h, строка 28 · prototype

```
TSharedPtr<const FCameraEvaluationContext> UE::Cameras::FCameraNodeSpaceParams::GetOwningContext() const
```

[Разбор связанной реализации](symbols-0106.md#sym-105427)

Комментарий исходника

```
Gets the context owning the caller camera node.
```

<a id="sym-108442"></a>

## UE::Cameras::FCameraNodeSpaceParams::FindPivotTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraNodeSpaceMath.h, строка 30 · prototype

```
bool UE::Cameras::FCameraNodeSpaceParams::FindPivotTransform(FTransform3d & OutPivotTransform) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105428)

Комментарий исходника

```
Finds a pivot in the evaluation result.
```

<a id="sym-108443"></a>

## UE::Cameras::FCameraNodeSpaceMath::GetCameraNodeOriginPosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraNodeSpaceMath.h, строка 43 · prototype

```
bool UE::Cameras::FCameraNodeSpaceMath::GetCameraNodeOriginPosition(const FCameraNodeEvaluationParams & Params,const FCameraNodeEvaluationResult & Result,ECameraNodeOriginPosition InOriginPosition,FVector3d & OutOrigin)
```

[Разбор связанной реализации](symbols-0106.md#sym-105430)

Комментарий исходника

```
Gets the location of the specified camera node origin.
```

<a id="sym-108444"></a>

## UE::Cameras::FCameraNodeSpaceMath::GetCameraNodeOriginPosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraNodeSpaceMath.h, строка 46 · prototype

```
bool UE::Cameras::FCameraNodeSpaceMath::GetCameraNodeOriginPosition(const FCameraNodeSpaceParams & Params,ECameraNodeOriginPosition InOriginPosition,FVector3d & OutOrigin)
```

[Разбор связанной реализации](symbols-0106.md#sym-105431)

Комментарий исходника

```
Gets the location of the specified camera node origin.
```

<a id="sym-108445"></a>

## UE::Cameras::FCameraNodeSpaceMath::GetCameraNodeSpaceTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraNodeSpaceMath.h, строка 49 · prototype

```
bool UE::Cameras::FCameraNodeSpaceMath::GetCameraNodeSpaceTransform(const FCameraNodeEvaluationParams & Params,const FCameraNodeEvaluationResult & Result,ECameraNodeSpace InSpace,FTransform3d & OutTransform)
```

[Разбор связанной реализации](symbols-0106.md#sym-105432)

Комментарий исходника

```
Gets the transform of the specified camera node space.
```

<a id="sym-108446"></a>

## UE::Cameras::FCameraNodeSpaceMath::GetCameraNodeSpaceTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraNodeSpaceMath.h, строка 52 · prototype

```
bool UE::Cameras::FCameraNodeSpaceMath::GetCameraNodeSpaceTransform(const FCameraNodeSpaceParams & Params,ECameraNodeSpace InSpace,FTransform3d & OutTransform)
```

[Разбор связанной реализации](symbols-0106.md#sym-105433)

Комментарий исходника

```
Gets the transform of the specified camera node space.
```

<a id="sym-108447"></a>

## UE::Cameras::FCameraNodeSpaceMath::OffsetCameraNodeSpacePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraNodeSpaceMath.h, строка 55 · prototype

```
bool UE::Cameras::FCameraNodeSpaceMath::OffsetCameraNodeSpacePosition(const FCameraNodeEvaluationParams & Params,const FCameraNodeEvaluationResult & Result,const FVector3d & InPosition,const FVector3d & InOffset,ECameraNodeSpace InSpace,FVector3d & OutPosition)
```

[Разбор связанной реализации](symbols-0106.md#sym-105434)

Комментарий исходника

```
Offsets a given world position in the specified camera node space.
```

<a id="sym-108448"></a>

## UE::Cameras::FCameraNodeSpaceMath::OffsetCameraNodeSpacePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraNodeSpaceMath.h, строка 58 · prototype

```
bool UE::Cameras::FCameraNodeSpaceMath::OffsetCameraNodeSpacePosition(const FCameraNodeSpaceParams & Params,const FVector3d & InPosition,const FVector3d & InOffset,ECameraNodeSpace InSpace,FVector3d & OutPosition)
```

[Разбор связанной реализации](symbols-0106.md#sym-105435)

Комментарий исходника

```
Offsets a given world position in the specified camera node space.
```

<a id="sym-108449"></a>

## UE::Cameras::FCameraNodeSpaceMath::OffsetCameraNodeSpaceTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraNodeSpaceMath.h, строка 61 · prototype

```
bool UE::Cameras::FCameraNodeSpaceMath::OffsetCameraNodeSpaceTransform(const FCameraNodeSpaceParams & Params,const FTransform3d & InTransform,const FVector3d & InLocationOffset,const FRotator3d & InRotationOffset,ECameraNodeSpace InSpace,FTransform3d & OutTransform)
```

[Разбор связанной реализации](symbols-0106.md#sym-105436)

Комментарий исходника

```
Offsets a given world transform in the specified camera node space.
```

<a id="sym-108450"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraPoseMath.h, строка 30 · prototype

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FCameraFieldsOfView & FieldsOfView)
```

[Разбор связанной реализации](symbols-0106.md#sym-105437)

<a id="sym-108451"></a>

## UE::Cameras::FCameraPoseMath::GetEffectiveFieldsOfView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraPoseMath.h, строка 40 · prototype

```
UE_API FCameraFieldsOfView UE::Cameras::FCameraPoseMath::GetEffectiveFieldsOfView(const FCameraPose & CameraPose)
```

[Разбор связанной реализации](symbols-0106.md#sym-105438)

Комментарий исходника

```
Gets both horizontal and vertical effective fields of view, using the sensor aspect ratio.
```

<a id="sym-108452"></a>

## UE::Cameras::FCameraPoseMath::GetEffectiveFieldsOfView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraPoseMath.h, строка 43 · prototype

```
UE_API FCameraFieldsOfView UE::Cameras::FCameraPoseMath::GetEffectiveFieldsOfView(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext)
```

[Разбор связанной реализации](symbols-0106.md#sym-105439)

Комментарий исходника

```
Gets both horizontal and vertical effective fields of view, using the given player controller's viewport aspect ratio.
```

<a id="sym-108453"></a>

## UE::Cameras::FCameraPoseMath::GetEffectiveFieldsOfView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraPoseMath.h, строка 46 · prototype

```
UE_API FCameraFieldsOfView UE::Cameras::FCameraPoseMath::GetEffectiveFieldsOfView(const FCameraPose & CameraPose,double ActualAspectRatio,EAspectRatioAxisConstraint DefaultAspectRatioAxisConstraint)
```

[Разбор связанной реализации](symbols-0106.md#sym-105440)

Комментарий исходника

```
Gets both horizontal and vertical effective fields of view, using the given aspect ratio.
```

<a id="sym-108454"></a>

## UE::Cameras::FCameraPoseMath::GetEffectiveAspectRatio

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraPoseMath.h, строка 49 · prototype

```
UE_API double UE::Cameras::FCameraPoseMath::GetEffectiveAspectRatio(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext)
```

[Разбор связанной реализации](symbols-0106.md#sym-105441)

Комментарий исходника

```
Gets the aspect ratio of the viewport associated with the given player controller.
```

<a id="sym-108455"></a>

## UE::Cameras::FCameraPoseMath::GetDefaultAspectRatioAxisConstraint

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraPoseMath.h, строка 52 · prototype

```
UE_API EAspectRatioAxisConstraint UE::Cameras::FCameraPoseMath::GetDefaultAspectRatioAxisConstraint(TSharedPtr<const FCameraEvaluationContext> EvaluationContext)
```

[Разбор связанной реализации](symbols-0106.md#sym-105442)

Комментарий исходника

```
Gets the default aspect ratio axis constraint associated with the given player controller.
```

<a id="sym-108456"></a>

## UE::Cameras::FCameraPoseMath::BuildProjectionData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraPoseMath.h, строка 57 · prototype

```
UE_API void UE::Cameras::FCameraPoseMath::BuildProjectionData(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext,FSceneViewProjectionData & OutProjectionData)
```

[Разбор связанной реализации](symbols-0106.md#sym-105443)

Комментарий исходника

```
Builds the projection matrices of the given camera pose.
```

<a id="sym-108457"></a>

## UE::Cameras::FCameraPoseMath::BuildProjectionData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraPoseMath.h, строка 64 · prototype

```
UE_API void UE::Cameras::FCameraPoseMath::BuildProjectionData(const FCameraPose & CameraPose,const FIntPoint & ViewportSize,EAspectRatioAxisConstraint DefaultAspectRatioAxisConstraint,FSceneViewProjectionData & OutProjectionData)
```

[Разбор связанной реализации](symbols-0106.md#sym-105444)

Комментарий исходника

```
Builds the projection matrices of the given camera pose.
```

<a id="sym-108458"></a>

## UE::Cameras::FCameraPoseMath::BuildProjectionMatrix

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraPoseMath.h, строка 73 · prototype

```
UE_API FMatrix UE::Cameras::FCameraPoseMath::BuildProjectionMatrix(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext)
```

[Разбор связанной реализации](symbols-0106.md#sym-105445)

Комментарий исходника

```
Builds the projection matrix of the given camera pose. 
This matrix is suitable for projecting camera-space points onto screen-space.
```

<a id="sym-108459"></a>

## UE::Cameras::FCameraPoseMath::BuildViewProjectionMatrix

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraPoseMath.h, строка 81 · prototype

```
UE_API FMatrix UE::Cameras::FCameraPoseMath::BuildViewProjectionMatrix(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext)
```

[Разбор связанной реализации](symbols-0106.md#sym-105446)

Комментарий исходника

```
Builds the view-projection matrix of the given camera pose.
This matrix combines the camera transform and the projection matrix, making it
suitable for projecting world-space points onto screen-space.
```

<a id="sym-108460"></a>

## UE::Cameras::FCameraPoseMath::BuildLocalViewProjectionMatrix

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraPoseMath.h, строка 88 · prototype

```
UE_API FMatrix UE::Cameras::FCameraPoseMath::BuildLocalViewProjectionMatrix(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext)
```

[Разбор связанной реализации](symbols-0106.md#sym-105447)

Комментарий исходника

```
Builds a view-projection matrix using an identity view, so that using for unprojecting 
yields camera-local positions.
```

<a id="sym-108461"></a>

## UE::Cameras::FCameraPoseMath::ProjectWorldToScreen

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraPoseMath.h, строка 93 · prototype

```
UE_API TOptional<FVector2d> UE::Cameras::FCameraPoseMath::ProjectWorldToScreen(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext,const FVector3d & WorldLocation,bool bForceLocationInsideFrustum=false)
```

[Разбор связанной реализации](symbols-0106.md#sym-105448)

Комментарий исходника

```
Projects the given world point onto screen-space.
```

<a id="sym-108462"></a>

## UE::Cameras::FCameraPoseMath::ProjectCameraToScreen

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraPoseMath.h, строка 98 · prototype

```
UE_API TOptional<FVector2d> UE::Cameras::FCameraPoseMath::ProjectCameraToScreen(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext,const FVector3d & CameraSpaceLocation,bool bForceLocationInsideFrustum=false)
```

[Разбор связанной реализации](symbols-0106.md#sym-105449)

Комментарий исходника

```
Projects the given camera-local point onto screen-space.
```

<a id="sym-108463"></a>

## UE::Cameras::FCameraPoseMath::ProjectToScreen

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraPoseMath.h, строка 108 · prototype

```
UE_API TOptional<FVector2d> UE::Cameras::FCameraPoseMath::ProjectToScreen(const FMatrix & ViewProjectionMatrix,const FVector3d & Location,bool bForceLocationInsideFrustum=false)
```

[Разбор связанной реализации](symbols-0106.md#sym-105450)

Комментарий исходника

```
Projects the given point onto screen-space.
The caller is responsible for making sure the view-projection matrix and coordinate system 
for the given point are compatible.
```

<a id="sym-108464"></a>

## UE::Cameras::FCameraPoseMath::UnprojectScreenToCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraPoseMath.h, строка 112 · prototype

```
UE_API FRay3d UE::Cameras::FCameraPoseMath::UnprojectScreenToCamera(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext,const FVector2D & ScreenSpacePoint)
```

[Разбор связанной реализации](symbols-0106.md#sym-105451)

Комментарий исходника

```
Unproject a screen-space point into a camera-local ray.
```

<a id="sym-108465"></a>

## UE::Cameras::FCameraPoseMath::UnprojectScreenToCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraPoseMath.h, строка 117 · prototype

```
UE_API FVector3d UE::Cameras::FCameraPoseMath::UnprojectScreenToCamera(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext,const FVector2D & ScreenSpacePoint,double PredictedDistance)
```

[Разбор связанной реализации](symbols-0106.md#sym-105452)

Комментарий исходника

```
Unproject a screen-space point into a camera-local point given an expected distance.
```

<a id="sym-108466"></a>

## UE::Cameras::FCameraPoseMath::UnprojectScreenToWorld

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraPoseMath.h, строка 123 · prototype

```
UE_API FRay3d UE::Cameras::FCameraPoseMath::UnprojectScreenToWorld(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext,const FVector2D & ScreenSpacePoint)
```

[Разбор связанной реализации](symbols-0106.md#sym-105453)

Комментарий исходника

```
Unproject a screen-space point into a world-space ray.
```

<a id="sym-108467"></a>

## UE::Cameras::FCameraPoseMath::UnprojectScreenToWorld

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraPoseMath.h, строка 128 · prototype

```
UE_API FVector3d UE::Cameras::FCameraPoseMath::UnprojectScreenToWorld(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext,const FVector2D & ScreenSpacePoint,double PredictedDistance)
```

[Разбор связанной реализации](symbols-0106.md#sym-105454)

Комментарий исходника

```
Unproject a screen-space point into a world-space point given an expected distance.
```

<a id="sym-108468"></a>

## UE::Cameras::FCameraPoseMath::UnprojectFromScreen

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraPoseMath.h, строка 135 · prototype

```
UE_API FRay3d UE::Cameras::FCameraPoseMath::UnprojectFromScreen(const FMatrix & InverseViewProjectionMatrix,const FVector2D & ScreenSpacePoint)
```

[Разбор связанной реализации](symbols-0106.md#sym-105455)

Комментарий исходника

```
Unprojects the given screen-space point into a ray.
```

<a id="sym-108469"></a>

## UE::Cameras::FCameraPoseMath::UnprojectFromScreen

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraPoseMath.h, строка 138 · prototype

```
UE_API FVector3d UE::Cameras::FCameraPoseMath::UnprojectFromScreen(const FMatrix & InverseViewProjectionMatrix,const FVector2D & ScreenSpacePoint,double PredictedDistance)
```

[Разбор связанной реализации](symbols-0106.md#sym-105456)

Комментарий исходника

```
Unprojects the given screen-space point into a point given an expected distance.
```

<a id="sym-108470"></a>

## UE::Cameras::FCameraPoseMath::InverseProjectionMatrix

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CameraPoseMath.h, строка 143 · prototype

```
FMatrix UE::Cameras::FCameraPoseMath::InverseProjectionMatrix(const FMatrix & ProjectionMatrix)
```

[Разбор связанной реализации](symbols-0106.md#sym-105457)

<a id="sym-108471"></a>

## UE::Cameras::TConsumableValue::Absolute

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/ConsumableValue.h, строка 21 · function

```
TConsumableValue<ValueType> UE::Cameras::TConsumableValue::Absolute(ValueType InValue)
```

AST · строки 21–24

```
23 Возвращает TConsumableValue<ValueType>(InValue, false)
```

<a id="sym-108472"></a>

## UE::Cameras::TConsumableValue::Delta

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/ConsumableValue.h, строка 27 · function

```
TConsumableValue<ValueType> UE::Cameras::TConsumableValue::Delta(ValueType InValue)
```

AST · строки 27–30

```
29 Возвращает TConsumableValue<ValueType>(InValue, true)
```

<a id="sym-108473"></a>

## UE::Cameras::TConsumableValue::TConsumableValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/ConsumableValue.h, строка 33 · function

```
UE::Cameras::TConsumableValue::TConsumableValue()
```

AST · строки 33–35

```
34 Инициализирует — : bHasValue(false)
35 Пустое тело функции.
```

<a id="sym-108474"></a>

## UE::Cameras::TConsumableValue::TConsumableValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/ConsumableValue.h, строка 38 · function

```
UE::Cameras::TConsumableValue::TConsumableValue(ValueType InValue,bool bInIsDelta)
```

AST · строки 38–42

```
39 Инициализирует — : Value(InValue) , bHasValue(true) , bIsDelta(bInIsDelta)
42 Пустое тело функции.
```

<a id="sym-108475"></a>

## UE::Cameras::TConsumableValue::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/ConsumableValue.h, строка 47 · function

```
ValueType UE::Cameras::TConsumableValue::Get() const
```

AST · строки 47–51

```
49 Вызывает check(bHasValue)
50 Возвращает Value
```

<a id="sym-108476"></a>

## UE::Cameras::TConsumableValue::GetOrDefault

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/ConsumableValue.h, строка 54 · function

```
ValueType UE::Cameras::TConsumableValue::GetOrDefault(ValueType DefaultValue) const
```

Выбирает возвращаемое выражение по условию bHasValue. При истинном условии вычисляется Value, при ложном — DefaultValue.

AST · строки 54–57

```
56 Возвращает bHasValue ? Value : DefaultValue
```

<a id="sym-108477"></a>

## UE::Cameras::TConsumableValue::HasValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/ConsumableValue.h, строка 60 · function

```
bool UE::Cameras::TConsumableValue::HasValue() const
```

AST · строки 60–63

```
62 Возвращает bHasValue
```

<a id="sym-108478"></a>

## UE::Cameras::TConsumableValue::IsDelta

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/ConsumableValue.h, строка 66 · function

```
bool UE::Cameras::TConsumableValue::IsDelta() const
```

AST · строки 66–69

```
68 Возвращает bIsDelta
```

<a id="sym-108479"></a>

## UE::Cameras::TConsumableValue::Apply

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/ConsumableValue.h, строка 84 · function

```
ValueType UE::Cameras::TConsumableValue::Apply(const ValueType InTarget)
```

AST · строки 84–104

```
86 Если (bHasValue)
88   Если (bIsDelta)
90     Объявляет — ValueType Result = InTarget + Value;
91     Записывает в Value значение ValueType()
92     Записывает в bHasValue значение false
93     Возвращает Result
95   Иначе
97     Объявляет — ValueType Result = Value;
98     Записывает в Value значение ValueType()
99     Записывает в bHasValue значение false
100     Возвращает Result
103 Возвращает InTarget
```

<a id="sym-108480"></a>

## UE::Cameras::TConsumableValue::Apply

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/ConsumableValue.h, строка 118 · function

```
ValueType UE::Cameras::TConsumableValue::Apply(const ValueType InTarget,const ValueType InMinTarget,const ValueType InMaxTarget)
```

AST · строки 118–171

```
120 Вызывает check(InMinTarget <= InMaxTarget)
121 Если (bHasValue)
123   Если (bIsDelta)
125     Объявляет — ValueType Result = InTarget + Value;
126     Если (Result < InMinTarget)
128       Объявляет — ValueType ActuallyConsumable = InMinTarget - InTarget;
129       Обновляет Value операцией -= с ActuallyConsumable
130       Возвращает InMinTarget
132     Иначе
132       Если (Result > InMaxTarget)
134         Объявляет — ValueType ActuallyConsumable = InMaxTarget - InTarget;
135         Обновляет Value операцией -= с ActuallyConsumable
136         Возвращает InMaxTarget
138       Иначе
140         Записывает в Value значение ValueType()
141         Записывает в bHasValue значение false
142         Возвращает Result
145   Иначе
147     Если (Value < InMinTarget)
149       Объявляет — ValueType Remaining = Value - InMinTarget;
150       Записывает в Value значение Remaining
151       Записывает в bIsDelta значение true
152       Возвращает InMinTarget
154     Иначе
154       Если (Value > InMaxTarget)
156         Объявляет — ValueType Remaining = Value - InMaxTarget;
157         Записывает в Value значение Remaining
158         Записывает в bIsDelta значение true
159         Возвращает InMaxTarget
161       Иначе
163         Объявляет — ValueType Result = Value;
164         Записывает в Value значение ValueType()
165         Записывает в bHasValue значение false
166         Возвращает Result
170 Возвращает InTarget
```

<a id="sym-108481"></a>

## UE::Cameras::FCriticalDamper::FCriticalDamper

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CriticalDamper.h, строка 40 · prototype

```
UE::Cameras::FCriticalDamper::FCriticalDamper()
```

[Разбор связанной реализации](symbols-0106.md#sym-105458)

<a id="sym-108482"></a>

## UE::Cameras::FCriticalDamper::FCriticalDamper

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CriticalDamper.h, строка 41 · prototype

```
UE::Cameras::FCriticalDamper::FCriticalDamper(float InW0)
```

[Разбор связанной реализации](symbols-0106.md#sym-105459)

<a id="sym-108483"></a>

## UE::Cameras::FCriticalDamper::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CriticalDamper.h, строка 47 · prototype

```
void UE::Cameras::FCriticalDamper::Reset(float InX0,float InX0Derivative)
```

[Разбор связанной реализации](symbols-0106.md#sym-105460)

Комментарий исходника

```
Resets the initial conditions (aka the previous frame's state) of the
spring-mass system.
```

<a id="sym-108484"></a>

## UE::Cameras::FCriticalDamper::GetW0

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CriticalDamper.h, строка 54 · function

```
float UE::Cameras::FCriticalDamper::GetW0() const
```

AST · строки 54–54

```
54 Возвращает W0
```

<a id="sym-108485"></a>

## UE::Cameras::FCriticalDamper::SetW0

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CriticalDamper.h, строка 60 · function

```
void UE::Cameras::FCriticalDamper::SetW0(float InW0)
```

Выполняет присваивание W0 из InW0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в W0 значение InW0
```

<a id="sym-108486"></a>

## UE::Cameras::FCriticalDamper::GetX0

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CriticalDamper.h, строка 63 · function

```
float UE::Cameras::FCriticalDamper::GetX0() const
```

AST · строки 63–63

```
63 Возвращает X0
```

<a id="sym-108487"></a>

## UE::Cameras::FCriticalDamper::GetX0Derivative

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CriticalDamper.h, строка 65 · function

```
float UE::Cameras::FCriticalDamper::GetX0Derivative() const
```

AST · строки 65–65

```
65 Возвращает X0Derivative
```

<a id="sym-108488"></a>

## UE::Cameras::FCriticalDamper::Update

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CriticalDamper.h, строка 72 · prototype

```
float UE::Cameras::FCriticalDamper::Update(float DeltaTime)
```

[Разбор связанной реализации](symbols-0106.md#sym-105461)

Комментарий исходника

```
Updates the system to make it converge towards 0.

@param DeltaTime  The elapsed time.
```

<a id="sym-108489"></a>

## UE::Cameras::FCriticalDamper::Update

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CriticalDamper.h, строка 83 · prototype

```
float UE::Cameras::FCriticalDamper::Update(float X,float DeltaTime)
```

[Разбор связанной реализации](symbols-0106.md#sym-105462)

Комментарий исходника

```
Updates the system, given a possibly forced position the system was moved to.
The forced position should be last frame's result (also available with GetX0())
if the target wasn't moved.
The system will converge towards 0.

@param X          The forced position of the system.
@param DeltaTime  The elapsed time.
@return           The new position of the system.
```

<a id="sym-108490"></a>

## UE::Cameras::FCriticalDamper::Update

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CriticalDamper.h, строка 96 · prototype

```
float UE::Cameras::FCriticalDamper::Update(float PreviousDamped,float NextTarget,float DeltaTime)
```

[Разбор связанной реализации](symbols-0106.md#sym-105463)

Комментарий исходника

```
Updates the system for damping towards arbitrary non-zero values.
This call takes last frame's target and this frame's target. The difference 
between the two indicates by how much the target was forcibly moved, if at all.
The result (also available with GetX0()) is returned relative to the current
frame's target (i.e. the second parameter).

@param PreviousDamped  The previous value returned by this function.
@param NextTarget      The new target for the system.
@param DeltaTime       The elapsed time.
@return			      The new damped value.
```

<a id="sym-108491"></a>

## UE::Cameras::FCriticalDamper::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CriticalDamper.h, строка 99 · prototype

```
void UE::Cameras::FCriticalDamper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0106.md#sym-105465)

Комментарий исходника

```
Saves or loads the state of this critical damper.
```

<a id="sym-108492"></a>

## UE::Cameras::FCriticalDamper::InternalUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CriticalDamper.h, строка 103 · prototype

```
void UE::Cameras::FCriticalDamper::InternalUpdate(float ForcedMovement,float DeltaTime)
```

[Разбор связанной реализации](symbols-0106.md#sym-105464)

<a id="sym-108493"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/CriticalDamper.h, строка 117 · prototype

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FCriticalDamper & Damper)
```

[Разбор связанной реализации](symbols-0106.md#sym-105466)

<a id="sym-108494"></a>

## UE::Cameras::SmoothStep

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/Interpolation.h, строка 13 · function

```
float UE::Cameras::SmoothStep(float Value)
```

AST · строки 13–16

```
15 Возвращает (Value * Value * (3.f - 2.f * Value))
```

<a id="sym-108495"></a>

## UE::Cameras::SmootherStep

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/Interpolation.h, строка 23 · function

```
float UE::Cameras::SmootherStep(float Value)
```

AST · строки 23–26

```
25 Возвращает (Value * Value * Value * (Value * (Value * 6.f - 15.f) + 10.f))
```

<a id="sym-108496"></a>

## UE::Cameras::FPerlinNoise::FPerlinNoise

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/PerlinNoise.h, строка 46 · prototype

```
UE_API UE::Cameras::FPerlinNoise::FPerlinNoise()
```

[Разбор связанной реализации](symbols-0106.md#sym-105467)

<a id="sym-108497"></a>

## UE::Cameras::FPerlinNoise::FPerlinNoise

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/PerlinNoise.h, строка 47 · prototype

```
UE_API UE::Cameras::FPerlinNoise::FPerlinNoise(const FPerlinNoiseData & InData,uint8 InOctaves=1)
```

[Разбор связанной реализации](symbols-0106.md#sym-105468)

<a id="sym-108498"></a>

## UE::Cameras::FPerlinNoise::FPerlinNoise

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/PerlinNoise.h, строка 48 · prototype

```
UE_API UE::Cameras::FPerlinNoise::FPerlinNoise(float InAmplitude,float InFrequency,uint8 InOctaves=1)
```

[Разбор связанной реализации](symbols-0106.md#sym-105469)

<a id="sym-108499"></a>

## UE::Cameras::FPerlinNoise::GetAmplitude

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/PerlinNoise.h, строка 50 · function

```
float UE::Cameras::FPerlinNoise::GetAmplitude() const
```

AST · строки 50–50

```
50 Возвращает Amplitude
```

<a id="sym-108500"></a>

## UE::Cameras::FPerlinNoise::SetAmplitude

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/PerlinNoise.h, строка 51 · function

```
void UE::Cameras::FPerlinNoise::SetAmplitude(float InAmplitude)
```

Выполняет присваивание Amplitude из InAmplitude. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в Amplitude значение InAmplitude
```

<a id="sym-108501"></a>

## UE::Cameras::FPerlinNoise::GetFrequency

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/PerlinNoise.h, строка 53 · function

```
float UE::Cameras::FPerlinNoise::GetFrequency() const
```

AST · строки 53–53

```
53 Возвращает Octaves[0].Frequency
```

<a id="sym-108502"></a>

## UE::Cameras::FPerlinNoise::SetFrequency

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/PerlinNoise.h, строка 54 · prototype

```
UE_API void UE::Cameras::FPerlinNoise::SetFrequency(float InFrequency)
```

[Разбор связанной реализации](symbols-0106.md#sym-105472)

<a id="sym-108503"></a>

## UE::Cameras::FPerlinNoise::GetLacunarity

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/PerlinNoise.h, строка 56 · function

```
float UE::Cameras::FPerlinNoise::GetLacunarity() const
```

AST · строки 56–56

```
56 Возвращает Lacunarity
```

<a id="sym-108504"></a>

## UE::Cameras::FPerlinNoise::SetLacunarity

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/PerlinNoise.h, строка 57 · function

```
void UE::Cameras::FPerlinNoise::SetLacunarity(float InLacunarity)
```

Выполняет присваивание Lacunarity из InLacunarity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–57

```
57 Записывает в Lacunarity значение InLacunarity
```

<a id="sym-108505"></a>

## UE::Cameras::FPerlinNoise::GetOctaveGain

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/PerlinNoise.h, строка 59 · function

```
float UE::Cameras::FPerlinNoise::GetOctaveGain() const
```

AST · строки 59–59

```
59 Возвращает OctaveGain
```

<a id="sym-108506"></a>

## UE::Cameras::FPerlinNoise::SetOctaveGain

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/PerlinNoise.h, строка 60 · function

```
void UE::Cameras::FPerlinNoise::SetOctaveGain(float InOctaveGain)
```

Выполняет присваивание OctaveGain из InOctaveGain. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в OctaveGain значение InOctaveGain
```

<a id="sym-108507"></a>

## UE::Cameras::FPerlinNoise::GetNumOctaves

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/PerlinNoise.h, строка 62 · function

```
uint8 UE::Cameras::FPerlinNoise::GetNumOctaves() const
```

AST · строки 62–62

```
62 Возвращает NumOctaves
```

<a id="sym-108508"></a>

## UE::Cameras::FPerlinNoise::SetNumOctaves

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/PerlinNoise.h, строка 63 · prototype

```
UE_API void UE::Cameras::FPerlinNoise::SetNumOctaves(uint8 InNumOctaves)
```

[Разбор связанной реализации](symbols-0106.md#sym-105473)

<a id="sym-108509"></a>

## UE::Cameras::FPerlinNoise::GenerateValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/PerlinNoise.h, строка 65 · prototype

```
UE_API float UE::Cameras::FPerlinNoise::GenerateValue(float DeltaTime)
```

[Разбор связанной реализации](symbols-0106.md#sym-105474)

<a id="sym-108510"></a>

## UE::Cameras::FPerlinNoise::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/PerlinNoise.h, строка 67 · prototype

```
UE_API void UE::Cameras::FPerlinNoise::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0106.md#sym-105475)

<a id="sym-108511"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/PerlinNoise.h, строка 69 · function

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FPerlinNoise & This)
```

Границы Ctags · строки 69–73

```
71 Вызывает This.Serialize(Ar)
72 Возвращает Ar
```

<a id="sym-108512"></a>

## UE::Cameras::FPerlinNoise::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/PerlinNoise.h, строка 77 · prototype

```
UE_API void UE::Cameras::FPerlinNoise::Initialize(float InFrequency)
```

[Разбор связанной реализации](symbols-0106.md#sym-105470)

<a id="sym-108513"></a>

## UE::Cameras::FPerlinNoise::ComputeTangent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Math/PerlinNoise.h, строка 79 · prototype

```
FVector2f UE::Cameras::FPerlinNoise::ComputeTangent(float InPrev,float InNext,float Interval,float Tension)
```

[Разбор связанной реализации](symbols-0106.md#sym-105471)

<a id="sym-108514"></a>

## UMovieSceneCameraFramingZoneSection::PopulateEvaluationFieldImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/MovieScene/MovieSceneCameraFramingZoneSection.h, строка 37 · prototype

```
bool UMovieSceneCameraFramingZoneSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-0106.md#sym-105487)

<a id="sym-108515"></a>

## UMovieSceneCameraFramingZoneSection::ImportEntityImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/MovieScene/MovieSceneCameraFramingZoneSection.h, строка 38 · prototype

```
void UMovieSceneCameraFramingZoneSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-0106.md#sym-105488)

<a id="sym-108516"></a>

## UMovieSceneCameraFramingZoneTrack::UMovieSceneCameraFramingZoneTrack

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/MovieScene/MovieSceneCameraFramingZoneTrack.h, строка 16 · prototype

```
UMovieSceneCameraFramingZoneTrack::UMovieSceneCameraFramingZoneTrack(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0106.md#sym-105489)

<a id="sym-108517"></a>

## UMovieSceneCameraFramingZoneTrack::SupportsType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/MovieScene/MovieSceneCameraFramingZoneTrack.h, строка 19 · prototype

```
bool UMovieSceneCameraFramingZoneTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105490)

Комментарий исходника

```
UMovieSceneTrack interface.
```

<a id="sym-108518"></a>

## UMovieSceneCameraFramingZoneTrack::CreateNewSection

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/MovieScene/MovieSceneCameraFramingZoneTrack.h, строка 20 · prototype

```
UMovieSceneSection * UMovieSceneCameraFramingZoneTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0106.md#sym-105491)

<a id="sym-108519"></a>

## UAttachToActorCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Attach/AttachToActorCameraNode.h, строка 23 · prototype

```
FCameraNodeEvaluatorPtr UAttachToActorCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105513)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108520"></a>

## UAttachToActorGroupCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Attach/AttachToActorGroupCameraNode.h, строка 22 · prototype

```
FCameraNodeEvaluatorPtr UAttachToActorGroupCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105520)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108521"></a>

## UAttachToPlayerPawnCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Attach/AttachToPlayerPawnCameraNode.h, строка 21 · prototype

```
FCameraNodeEvaluatorPtr UAttachToPlayerPawnCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105525)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108522"></a>

## FCameraActorAttachmentInfo::operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Attach/CameraActorAttachmentInfo.h, строка 36 · prototype

```
bool FCameraActorAttachmentInfo::operator ==(const FCameraActorAttachmentInfo & Other) const
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-108523"></a>

## UE::Cameras::FCameraActorAttachmentInfoReader::FCameraActorAttachmentInfoReader

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Attach/CameraActorAttachmentInfo.h, строка 45 · function

```
UE::Cameras::FCameraActorAttachmentInfoReader::FCameraActorAttachmentInfoReader()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-108524"></a>

## UE::Cameras::FCameraActorAttachmentInfoReader::FCameraActorAttachmentInfoReader

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Attach/CameraActorAttachmentInfo.h, строка 46 · prototype

```
UE::Cameras::FCameraActorAttachmentInfoReader::FCameraActorAttachmentInfoReader(const FCameraActorAttachmentInfo & InAttachmentInfo,FCameraContextDataID InDataID)
```

[Разбор связанной реализации](symbols-0106.md#sym-105526)

<a id="sym-108525"></a>

## UE::Cameras::FCameraActorAttachmentInfoReader::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Attach/CameraActorAttachmentInfo.h, строка 48 · prototype

```
void UE::Cameras::FCameraActorAttachmentInfoReader::Initialize(const FCameraActorAttachmentInfo & InAttachmentInfo,FCameraContextDataID InDataID)
```

[Разбор связанной реализации](symbols-0106.md#sym-105527)

<a id="sym-108526"></a>

## UE::Cameras::FCameraActorAttachmentInfoReader::GetAttachmentTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Attach/CameraActorAttachmentInfo.h, строка 50 · prototype

```
bool UE::Cameras::FCameraActorAttachmentInfoReader::GetAttachmentTransform(const FCameraContextDataTable & ContextDataTable,FTransform3d & OutTransform)
```

[Разбор связанной реализации](symbols-0106.md#sym-105529)

<a id="sym-108527"></a>

## UE::Cameras::FCameraActorAttachmentInfoReader::RenderAttachmentInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Attach/CameraActorAttachmentInfo.h, строка 53 · prototype

```
FString UE::Cameras::FCameraActorAttachmentInfoReader::RenderAttachmentInfo() const
```

[Разбор связанной реализации](symbols-0106.md#sym-105535)

<a id="sym-108528"></a>

## UE::Cameras::FCameraActorAttachmentInfoReader::CacheAttachmentInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Attach/CameraActorAttachmentInfo.h, строка 58 · prototype

```
void UE::Cameras::FCameraActorAttachmentInfoReader::CacheAttachmentInfo(const FCameraActorAttachmentInfo & InAttachmentInfo)
```

[Разбор связанной реализации](symbols-0106.md#sym-105528)

<a id="sym-108529"></a>

## UE::Cameras::FCameraActorAttachmentInfoArrayReader::FCameraActorAttachmentInfoArrayReader

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Attach/CameraActorAttachmentInfo.h, строка 75 · function

```
UE::Cameras::FCameraActorAttachmentInfoArrayReader::FCameraActorAttachmentInfoArrayReader()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-108530"></a>

## UE::Cameras::FCameraActorAttachmentInfoArrayReader::FCameraActorAttachmentInfoArrayReader

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Attach/CameraActorAttachmentInfo.h, строка 76 · prototype

```
UE::Cameras::FCameraActorAttachmentInfoArrayReader::FCameraActorAttachmentInfoArrayReader(TConstArrayView<FCameraActorAttachmentInfo> InAttachmentInfos,FCameraContextDataID InDataID)
```

[Разбор связанной реализации](symbols-0106.md#sym-105530)

<a id="sym-108531"></a>

## UE::Cameras::FCameraActorAttachmentInfoArrayReader::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Attach/CameraActorAttachmentInfo.h, строка 78 · prototype

```
void UE::Cameras::FCameraActorAttachmentInfoArrayReader::Initialize(TConstArrayView<FCameraActorAttachmentInfo> InAttachmentInfos,FCameraContextDataID InDataID)
```

[Разбор связанной реализации](symbols-0106.md#sym-105531)

<a id="sym-108532"></a>

## UE::Cameras::FCameraActorAttachmentInfoArrayReader::GetAttachmentTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Attach/CameraActorAttachmentInfo.h, строка 80 · prototype

```
bool UE::Cameras::FCameraActorAttachmentInfoArrayReader::GetAttachmentTransform(const FCameraContextDataTable & ContextDataTable,FTransform3d & OutTransform)
```

[Разбор связанной реализации](symbols-0106.md#sym-105533)

<a id="sym-108533"></a>

## UE::Cameras::FCameraActorAttachmentInfoArrayReader::CacheAttachmentInfos

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Attach/CameraActorAttachmentInfo.h, строка 84 · prototype

```
void UE::Cameras::FCameraActorAttachmentInfoArrayReader::CacheAttachmentInfos(TConstArrayView<FCameraActorAttachmentInfo> InAttachmentInfos)
```

[Разбор связанной реализации](symbols-0106.md#sym-105532)

<a id="sym-108534"></a>

## UEasingBlendCameraNode::SetCameraBlendType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/EasingBlendCameraNode.h, строка 62 · function

```
void UEasingBlendCameraNode::SetCameraBlendType(EEasingCameraBlendType BlendTypeIn)
```

Выполняет присваивание BlendType из BlendTypeIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–62

```
62 Записывает в BlendType значение BlendTypeIn
```

<a id="sym-108535"></a>

## UEasingBlendCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/EasingBlendCameraNode.h, строка 66 · prototype

```
FCameraNodeEvaluatorPtr UEasingBlendCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105549)

<a id="sym-108536"></a>

## UE::Cameras::FInterruptedBlendCameraNodeEvaluator::FInterruptedBlendCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/InterruptedBlendCameraNode.h, строка 24 · prototype

```
UE::Cameras::FInterruptedBlendCameraNodeEvaluator::FInterruptedBlendCameraNodeEvaluator()
```

Реализация для этой записи пока не установлена.

<a id="sym-108537"></a>

## UE::Cameras::FInterruptedBlendCameraNodeEvaluator::FInterruptedBlendCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/InterruptedBlendCameraNode.h, строка 25 · prototype

```
UE::Cameras::FInterruptedBlendCameraNodeEvaluator::FInterruptedBlendCameraNodeEvaluator(FBlendCameraNodeEvaluator * InChildBlend,FBlendCameraNodeEvaluator * InFrozenBlend)
```

[Разбор связанной реализации](symbols-0106.md#sym-105551)

<a id="sym-108538"></a>

## UE::Cameras::FInterruptedBlendCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/InterruptedBlendCameraNode.h, строка 30 · prototype

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FInterruptedBlendCameraNodeEvaluator::OnGetChildren()
```

[Разбор связанной реализации](symbols-0106.md#sym-105552)

Комментарий исходника

```
FBlendCameraNodeEvaluator interface.
```

<a id="sym-108539"></a>

## UE::Cameras::FInterruptedBlendCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/InterruptedBlendCameraNode.h, строка 31 · prototype

```
void UE::Cameras::FInterruptedBlendCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105553)

<a id="sym-108540"></a>

## UE::Cameras::FInterruptedBlendCameraNodeEvaluator::OnBlendParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/InterruptedBlendCameraNode.h, строка 32 · prototype

```
void UE::Cameras::FInterruptedBlendCameraNodeEvaluator::OnBlendParameters(const FCameraNodePreBlendParams & Params,FCameraNodePreBlendResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105554)

<a id="sym-108541"></a>

## UE::Cameras::FInterruptedBlendCameraNodeEvaluator::OnBlendResults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/InterruptedBlendCameraNode.h, строка 33 · prototype

```
void UE::Cameras::FInterruptedBlendCameraNodeEvaluator::OnBlendResults(const FCameraNodeBlendParams & Params,FCameraNodeBlendResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105555)

<a id="sym-108542"></a>

## ULinearBlendCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/LinearBlendCameraNode.h, строка 19 · prototype

```
FCameraNodeEvaluatorPtr ULinearBlendCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105558)

<a id="sym-108543"></a>

## ULocationRotationBlendCameraNode::ULocationRotationBlendCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/LocationRotationBlendCameraNode.h, строка 20 · prototype

```
ULocationRotationBlendCameraNode::ULocationRotationBlendCameraNode(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105576)

<a id="sym-108544"></a>

## ULocationRotationBlendCameraNode::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/LocationRotationBlendCameraNode.h, строка 39 · prototype

```
FCameraNodeChildrenView ULocationRotationBlendCameraNode::OnGetChildren()
```

[Разбор связанной реализации](symbols-0106.md#sym-105577)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108545"></a>

## ULocationRotationBlendCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/LocationRotationBlendCameraNode.h, строка 40 · prototype

```
FCameraNodeEvaluatorPtr ULocationRotationBlendCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105578)

<a id="sym-108546"></a>

## UOrbitBlendCameraNode::UOrbitBlendCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/OrbitBlendCameraNode.h, строка 20 · prototype

```
UOrbitBlendCameraNode::UOrbitBlendCameraNode(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105601)

<a id="sym-108547"></a>

## UOrbitBlendCameraNode::SetDrivingBlend

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/OrbitBlendCameraNode.h, строка 22 · function

```
void UOrbitBlendCameraNode::SetDrivingBlend(USimpleBlendCameraNode * DrivingBlendIn)
```

Выполняет присваивание DrivingBlend из DrivingBlendIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–22

```
22 Записывает в DrivingBlend значение DrivingBlendIn
```

<a id="sym-108548"></a>

## UOrbitBlendCameraNode::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/OrbitBlendCameraNode.h, строка 32 · prototype

```
FCameraNodeChildrenView UOrbitBlendCameraNode::OnGetChildren()
```

[Разбор связанной реализации](symbols-0106.md#sym-105602)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108549"></a>

## UOrbitBlendCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/OrbitBlendCameraNode.h, строка 33 · prototype

```
FCameraNodeEvaluatorPtr UOrbitBlendCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105603)

<a id="sym-108550"></a>

## UE::Cameras::FPopBlendCameraNodeHelper::PopParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/PopBlendCameraNode.h, строка 22 · prototype

```
void UE::Cameras::FPopBlendCameraNodeHelper::PopParameters(const UE::Cameras::FCameraNodePreBlendParams & Params,FCameraNodePreBlendResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105611)

<a id="sym-108551"></a>

## UE::Cameras::FPopBlendCameraNodeHelper::PopResults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/PopBlendCameraNode.h, строка 23 · prototype

```
void UE::Cameras::FPopBlendCameraNodeHelper::PopResults(const UE::Cameras::FCameraNodeBlendParams & Params,FCameraNodeBlendResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105612)

<a id="sym-108552"></a>

## UPopBlendCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/PopBlendCameraNode.h, строка 38 · prototype

```
FCameraNodeEvaluatorPtr UPopBlendCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105613)

<a id="sym-108553"></a>

## UE::Cameras::FReverseBlendCameraNodeEvaluator::FReverseBlendCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/ReverseBlendCameraNode.h, строка 23 · prototype

```
UE::Cameras::FReverseBlendCameraNodeEvaluator::FReverseBlendCameraNodeEvaluator()
```

Реализация для этой записи пока не установлена.

<a id="sym-108554"></a>

## UE::Cameras::FReverseBlendCameraNodeEvaluator::FReverseBlendCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/ReverseBlendCameraNode.h, строка 24 · prototype

```
UE::Cameras::FReverseBlendCameraNodeEvaluator::FReverseBlendCameraNodeEvaluator(FBlendCameraNodeEvaluator * InChildBlend)
```

[Разбор связанной реализации](symbols-0106.md#sym-105615)

<a id="sym-108555"></a>

## UE::Cameras::FReverseBlendCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/ReverseBlendCameraNode.h, строка 29 · prototype

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FReverseBlendCameraNodeEvaluator::OnGetChildren()
```

[Разбор связанной реализации](symbols-0106.md#sym-105616)

Комментарий исходника

```
FBlendCameraNodeEvaluator interface.
```

<a id="sym-108556"></a>

## UE::Cameras::FReverseBlendCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/ReverseBlendCameraNode.h, строка 30 · prototype

```
void UE::Cameras::FReverseBlendCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105617)

<a id="sym-108557"></a>

## UE::Cameras::FReverseBlendCameraNodeEvaluator::OnBlendParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/ReverseBlendCameraNode.h, строка 31 · prototype

```
void UE::Cameras::FReverseBlendCameraNodeEvaluator::OnBlendParameters(const FCameraNodePreBlendParams & Params,FCameraNodePreBlendResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105618)

<a id="sym-108558"></a>

## UE::Cameras::FReverseBlendCameraNodeEvaluator::OnBlendResults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/ReverseBlendCameraNode.h, строка 32 · prototype

```
void UE::Cameras::FReverseBlendCameraNodeEvaluator::OnBlendResults(const FCameraNodeBlendParams & Params,FCameraNodeBlendResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105619)

<a id="sym-108559"></a>

## UE::Cameras::FReverseBlendCameraNodeEvaluator::OnInitializeFromInterruption

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/ReverseBlendCameraNode.h, строка 33 · prototype

```
bool UE::Cameras::FReverseBlendCameraNodeEvaluator::OnInitializeFromInterruption(const FCameraNodeBlendInterruptionParams & Params)
```

[Разбор связанной реализации](symbols-0106.md#sym-105620)

<a id="sym-108560"></a>

## USimpleFixedTimeBlendCameraNode::SetBlendTime

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SimpleBlendCameraNode.h, строка 30 · function

```
void USimpleFixedTimeBlendCameraNode::SetBlendTime(float BlendTimeIn)
```

Выполняет присваивание BlendTime.Value из BlendTimeIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в BlendTime.Value значение BlendTimeIn
```

<a id="sym-108561"></a>

## USimpleFixedTimeBlendCameraNode::SetDefaultBlendTime

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SimpleBlendCameraNode.h, строка 32 · function

```
void USimpleFixedTimeBlendCameraNode::SetDefaultBlendTime(float BlendTimeIn)
```

Выполняет присваивание BlendTime.Value из BlendTimeIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в BlendTime.Value значение BlendTimeIn
```

<a id="sym-108562"></a>

## USimpleFixedTimeBlendCameraNode::GetDefaultBlendTime

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SimpleBlendCameraNode.h, строка 34 · function

```
float USimpleFixedTimeBlendCameraNode::GetDefaultBlendTime()
```

AST · строки 34–34

```
34 Возвращает BlendTime.Value
```

<a id="sym-108563"></a>

## UE::Cameras::FSimpleBlendCameraNodeEvaluator::FSimpleBlendCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SimpleBlendCameraNode.h, строка 59 · prototype

```
UE::Cameras::FSimpleBlendCameraNodeEvaluator::FSimpleBlendCameraNodeEvaluator()
```

Реализация для этой записи пока не установлена.

<a id="sym-108564"></a>

## UE::Cameras::FSimpleBlendCameraNodeEvaluator::GetBlendFactor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SimpleBlendCameraNode.h, строка 62 · function

```
float UE::Cameras::FSimpleBlendCameraNodeEvaluator::GetBlendFactor() const
```

AST · строки 62–62

```
62 Возвращает BlendFactor
```

<a id="sym-108565"></a>

## UE::Cameras::FSimpleBlendCameraNodeEvaluator::IsBlendFull

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SimpleBlendCameraNode.h, строка 65 · function

```
bool UE::Cameras::FSimpleBlendCameraNodeEvaluator::IsBlendFull() const
```

AST · строки 65–65

```
65 Возвращает BlendFactor >= 1.f
```

<a id="sym-108566"></a>

## UE::Cameras::FSimpleBlendCameraNodeEvaluator::IsBlendFinished

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SimpleBlendCameraNode.h, строка 73 · function

```
bool UE::Cameras::FSimpleBlendCameraNodeEvaluator::IsBlendFinished() const
```

AST · строки 73–73

```
73 Возвращает bIsBlendFinished
```

<a id="sym-108567"></a>

## UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SimpleBlendCameraNode.h, строка 78 · prototype

```
void UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105622)

Комментарий исходника

```
FBlendCameraNodeEvaluator interface.
```

<a id="sym-108568"></a>

## UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnBlendParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SimpleBlendCameraNode.h, строка 79 · prototype

```
void UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnBlendParameters(const FCameraNodePreBlendParams & Params,FCameraNodePreBlendResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105623)

<a id="sym-108569"></a>

## UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnBlendResults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SimpleBlendCameraNode.h, строка 80 · prototype

```
void UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnBlendResults(const FCameraNodeBlendParams & Params,FCameraNodeBlendResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105624)

<a id="sym-108570"></a>

## UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SimpleBlendCameraNode.h, строка 81 · prototype

```
void UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0106.md#sym-105625)

<a id="sym-108571"></a>

## UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnSetReversed

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SimpleBlendCameraNode.h, строка 82 · prototype

```
bool UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnSetReversed(bool bInReverse)
```

[Разбор связанной реализации](symbols-0106.md#sym-105626)

<a id="sym-108572"></a>

## UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnComputeBlendFactor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SimpleBlendCameraNode.h, строка 84 · function

```
void UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnComputeBlendFactor(const FCameraNodeEvaluationParams & Params,FSimpleBlendCameraNodeEvaluationResult & OutResult)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-108573"></a>

## UE::Cameras::FSimpleBlendCameraNodeEvaluator::SetBlendFinished

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SimpleBlendCameraNode.h, строка 86 · function

```
void UE::Cameras::FSimpleBlendCameraNodeEvaluator::SetBlendFinished()
```

Выполняет присваивание bIsBlendFinished из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в bIsBlendFinished значение true
```

<a id="sym-108574"></a>

## UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SimpleBlendCameraNode.h, строка 89 · prototype

```
void UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0106.md#sym-105627)

<a id="sym-108575"></a>

## UE::Cameras::FSimpleFixedTimeBlendCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SimpleBlendCameraNode.h, строка 108 · prototype

```
void UE::Cameras::FSimpleFixedTimeBlendCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FBlendCameraNodeEvaluator interface.
```

<a id="sym-108576"></a>

## UE::Cameras::FSimpleFixedTimeBlendCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SimpleBlendCameraNode.h, строка 109 · prototype

```
void UE::Cameras::FSimpleFixedTimeBlendCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105630)

<a id="sym-108577"></a>

## UE::Cameras::FSimpleFixedTimeBlendCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SimpleBlendCameraNode.h, строка 110 · prototype

```
void UE::Cameras::FSimpleFixedTimeBlendCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0106.md#sym-105631)

<a id="sym-108578"></a>

## UE::Cameras::FSimpleFixedTimeBlendCameraNodeEvaluator::OnInitializeFromInterruption

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SimpleBlendCameraNode.h, строка 111 · prototype

```
bool UE::Cameras::FSimpleFixedTimeBlendCameraNodeEvaluator::OnInitializeFromInterruption(const FCameraNodeBlendInterruptionParams & Params)
```

[Разбор связанной реализации](symbols-0106.md#sym-105632)

<a id="sym-108579"></a>

## UE::Cameras::FSimpleFixedTimeBlendCameraNodeEvaluator::GetTimeFactor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SimpleBlendCameraNode.h, строка 113 · prototype

```
float UE::Cameras::FSimpleFixedTimeBlendCameraNodeEvaluator::GetTimeFactor() const
```

[Разбор связанной реализации](symbols-0106.md#sym-105633)

<a id="sym-108580"></a>

## USmoothBlendCameraNode::SetCameraBlendType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SmoothBlendCameraNode.h, строка 29 · function

```
void USmoothBlendCameraNode::SetCameraBlendType(ESmoothCameraBlendType BlendTypeIn)
```

Выполняет присваивание BlendType из BlendTypeIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в BlendType значение BlendTypeIn
```

<a id="sym-108581"></a>

## USmoothBlendCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Blends/SmoothBlendCameraNode.h, строка 33 · prototype

```
FCameraNodeEvaluatorPtr USmoothBlendCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105636)

<a id="sym-108582"></a>

## UE::Cameras::FCollisionPushCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Collision/CollisionPushCameraNode.h, строка 76 · prototype

```
UE_API void UE::Cameras::FCollisionPushCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-108583"></a>

## UE::Cameras::FCollisionPushCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Collision/CollisionPushCameraNode.h, строка 77 · prototype

```
UE_API void UE::Cameras::FCollisionPushCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105640)

<a id="sym-108584"></a>

## UE::Cameras::FCollisionPushCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Collision/CollisionPushCameraNode.h, строка 79 · prototype

```
UE_API void UE::Cameras::FCollisionPushCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0106.md#sym-105649)

<a id="sym-108585"></a>

## UE::Cameras::FCollisionPushCameraNodeEvaluator::RunCollisionTrace

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Collision/CollisionPushCameraNode.h, строка 112 · prototype

```
UE_API void UE::Cameras::FCollisionPushCameraNodeEvaluator::RunCollisionTrace(const FCameraNodeEvaluationParams & Params,const FCollisionTraceParams & TraceParams,FCameraNodeEvaluationResult & OutResult,FCollisionTraceResult & OutTraceResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105644)

Комментарий исходника

```
Run the collision trace using the given parameters.

@param Params  The parameters for the current node evaluation
@param TraceParams  The parameters for the collision trace
@param OutResult   The result for the current node evaluation
@param OutTraceResult  The result with either the handle to the asynchronous trace, if bRequestedAsyncCollision 
					  was true and it was possible to honor it, or the list of hit results to be processed 
					  synchronously
```

<a id="sym-108586"></a>

## UE::Cameras::FCollisionPushCameraNodeEvaluator::GetFinalSafePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Collision/CollisionPushCameraNode.h, строка 116 · prototype

```
TOptional<FVector3d> UE::Cameras::FCollisionPushCameraNodeEvaluator::GetFinalSafePosition(const FCameraNodeEvaluationParams & Params,const FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105641)

<a id="sym-108587"></a>

## UE::Cameras::FCollisionPushCameraNodeEvaluator::GetSafePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Collision/CollisionPushCameraNode.h, строка 117 · prototype

```
TOptional<FVector3d> UE::Cameras::FCollisionPushCameraNodeEvaluator::GetSafePosition(const FCameraNodeEvaluationParams & Params,const FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105642)

<a id="sym-108588"></a>

## UE::Cameras::FCollisionPushCameraNodeEvaluator::RunCollisionTrace

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Collision/CollisionPushCameraNode.h, строка 119 · prototype

```
void UE::Cameras::FCollisionPushCameraNodeEvaluator::RunCollisionTrace(UWorld * World,APlayerController * PlayerController,const FVector3d & SafePosition,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105643)

<a id="sym-108589"></a>

## UE::Cameras::FCollisionPushCameraNodeEvaluator::HandleAsyncCollisionTraceResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Collision/CollisionPushCameraNode.h, строка 120 · prototype

```
void UE::Cameras::FCollisionPushCameraNodeEvaluator::HandleAsyncCollisionTraceResult(UWorld * World,const FVector3d & SafePosition,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105645)

<a id="sym-108590"></a>

## UE::Cameras::FCollisionPushCameraNodeEvaluator::HandleCollisionTraceResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Collision/CollisionPushCameraNode.h, строка 121 · prototype

```
void UE::Cameras::FCollisionPushCameraNodeEvaluator::HandleCollisionTraceResult(UWorld * World,TArrayView<const FHitResult> HitResults,const FVector3d & SafePosition,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105646)

<a id="sym-108591"></a>

## UE::Cameras::FCollisionPushCameraNodeEvaluator::HandleDisabledCollision

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Collision/CollisionPushCameraNode.h, строка 122 · prototype

```
void UE::Cameras::FCollisionPushCameraNodeEvaluator::HandleDisabledCollision(const FVector3d & SafePosition,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105647)

<a id="sym-108592"></a>

## UE::Cameras::FCollisionPushCameraNodeEvaluator::UpdatePushFactor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Collision/CollisionPushCameraNode.h, строка 123 · prototype

```
void UE::Cameras::FCollisionPushCameraNodeEvaluator::UpdatePushFactor(bool bFoundHit,float CurrentPushFactor,const FVector3d & SafePosition,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105648)

<a id="sym-108593"></a>

## UCollisionPushCameraNode::UCollisionPushCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Collision/CollisionPushCameraNode.h, строка 220 · prototype

```
UE_API UCollisionPushCameraNode::UCollisionPushCameraNode(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105651)

<a id="sym-108594"></a>

## UCollisionPushCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Collision/CollisionPushCameraNode.h, строка 225 · prototype

```
UE_API FCameraNodeEvaluatorPtr UCollisionPushCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105652)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108595"></a>

## UOcclusionMaterialCameraNode::UOcclusionMaterialCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Collision/OcclusionMaterialCameraNode.h, строка 51 · prototype

```
UOcclusionMaterialCameraNode::UOcclusionMaterialCameraNode(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105673)

<a id="sym-108596"></a>

## UOcclusionMaterialCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Collision/OcclusionMaterialCameraNode.h, строка 56 · prototype

```
FCameraNodeEvaluatorPtr UOcclusionMaterialCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105674)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108597"></a>

## UArrayCameraNode::UArrayCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/ArrayCameraNode.h, строка 20 · prototype

```
UArrayCameraNode::UArrayCameraNode(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105682)

<a id="sym-108598"></a>

## UArrayCameraNode::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/ArrayCameraNode.h, строка 25 · prototype

```
FCameraNodeChildrenView UArrayCameraNode::OnGetChildren()
```

[Разбор связанной реализации](symbols-0106.md#sym-105683)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108599"></a>

## UArrayCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/ArrayCameraNode.h, строка 26 · prototype

```
FCameraNodeEvaluatorPtr UArrayCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105684)

<a id="sym-108600"></a>

## UArrayCameraNode::GetEvaluatorAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/ArrayCameraNode.h, строка 37 · prototype

```
TTuple<int32,int32> UArrayCameraNode::GetEvaluatorAllocationInfo()
```

[Разбор связанной реализации](symbols-0106.md#sym-105685)

Комментарий исходника

```
For unit tests.
```

<a id="sym-108601"></a>

## UAutoFocusCameraNode::UAutoFocusCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/AutoFocusCameraNode.h, строка 21 · prototype

```
UAutoFocusCameraNode::UAutoFocusCameraNode(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105699)

<a id="sym-108602"></a>

## UAutoFocusCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/AutoFocusCameraNode.h, строка 26 · prototype

```
FCameraNodeEvaluatorPtr UAutoFocusCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105700)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108603"></a>

## UBodyParametersCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/BodyParametersCameraNode.h, строка 21 · prototype

```
FCameraNodeEvaluatorPtr UBodyParametersCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105705)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108604"></a>

## UE::Cameras::FBoomArmCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/BoomArmCameraNode.h, строка 33 · prototype

```
UE_API void UE::Cameras::FBoomArmCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-108605"></a>

## UE::Cameras::FBoomArmCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/BoomArmCameraNode.h, строка 34 · prototype

```
UE_API void UE::Cameras::FBoomArmCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105707)

<a id="sym-108606"></a>

## UE::Cameras::FBoomArmCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/BoomArmCameraNode.h, строка 35 · prototype

```
UE_API FCameraNodeEvaluatorChildrenView UE::Cameras::FBoomArmCameraNodeEvaluator::OnGetChildren()
```

[Разбор связанной реализации](symbols-0106.md#sym-105708)

<a id="sym-108607"></a>

## UE::Cameras::FBoomArmCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/BoomArmCameraNode.h, строка 36 · prototype

```
UE_API void UE::Cameras::FBoomArmCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105710)

<a id="sym-108608"></a>

## UE::Cameras::FBoomArmCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/BoomArmCameraNode.h, строка 37 · prototype

```
UE_API void UE::Cameras::FBoomArmCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0106.md#sym-105711)

<a id="sym-108609"></a>

## UE::Cameras::FBoomArmCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/BoomArmCameraNode.h, строка 40 · prototype

```
UE_API void UE::Cameras::FBoomArmCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0106.md#sym-105712)

<a id="sym-108610"></a>

## UE::Cameras::FBoomArmCameraNodeEvaluator::ComputeBoomRotation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/BoomArmCameraNode.h, строка 44 · prototype

```
UE_API FRotator UE::Cameras::FBoomArmCameraNodeEvaluator::ComputeBoomRotation(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105709)

Комментарий исходника

```
FBoomArmCameraNodeEvaluator interface.
```

<a id="sym-108611"></a>

## UBoomArmCameraNode::UBoomArmCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/BoomArmCameraNode.h, строка 75 · prototype

```
UE_API UBoomArmCameraNode::UBoomArmCameraNode(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105714)

<a id="sym-108612"></a>

## UBoomArmCameraNode::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/BoomArmCameraNode.h, строка 80 · prototype

```
UE_API FCameraNodeChildrenView UBoomArmCameraNode::OnGetChildren()
```

[Разбор связанной реализации](symbols-0106.md#sym-105715)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108613"></a>

## UBoomArmCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/BoomArmCameraNode.h, строка 81 · prototype

```
UE_API FCameraNodeEvaluatorPtr UBoomArmCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105716)

<a id="sym-108614"></a>

## UCameraRigCameraNode::OnPreBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/CameraRigCameraNode.h, строка 27 · prototype

```
void UCameraRigCameraNode::OnPreBuild(FCameraBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-0106.md#sym-105723)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108615"></a>

## UCameraRigCameraNode::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/CameraRigCameraNode.h, строка 28 · prototype

```
void UCameraRigCameraNode::OnBuild(FCameraObjectBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-0106.md#sym-105724)

<a id="sym-108616"></a>

## UCameraRigCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/CameraRigCameraNode.h, строка 29 · prototype

```
FCameraNodeEvaluatorPtr UCameraRigCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105727)

<a id="sym-108617"></a>

## UCameraRigCameraNode::GatherPackages

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/CameraRigCameraNode.h, строка 32 · prototype

```
void UCameraRigCameraNode::GatherPackages(FCameraRigPackages & OutPackages) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105725)

Комментарий исходника

```
IAssetReferenceCameraNode interface.
```

<a id="sym-108618"></a>

## UCameraRigCameraNode::GetCustomCameraNodeParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/CameraRigCameraNode.h, строка 35 · prototype

```
void UCameraRigCameraNode::GetCustomCameraNodeParameters(FCameraNodeParameterInfos & OutParameterInfos)
```

[Разбор связанной реализации](symbols-0106.md#sym-105726)

Комментарий исходника

```
ICustomCameraNodeParameterProvider interface.
```

<a id="sym-108619"></a>

## UCameraRigCameraNode::GetSupportFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/CameraRigCameraNode.h, строка 39 · prototype

```
EObjectTreeGraphObjectSupportFlags UCameraRigCameraNode::GetSupportFlags(FName InGraphName) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105729)

<a id="sym-108620"></a>

## UCameraRigCameraNode::GetGraphNodeName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/CameraRigCameraNode.h, строка 40 · prototype

```
void UCameraRigCameraNode::GetGraphNodeName(FName InGraphName,FText & OutName) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105730)

<a id="sym-108621"></a>

## UCameraRigCameraNode::PostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/CameraRigCameraNode.h, строка 45 · prototype

```
void UCameraRigCameraNode::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0106.md#sym-105728)

<a id="sym-108622"></a>

## UE::Cameras::FCameraRigCameraNodeEvaluator::FCameraRigCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/CameraRigCameraNode.h, строка 64 · prototype

```
UE::Cameras::FCameraRigCameraNodeEvaluator::FCameraRigCameraNodeEvaluator()
```

Реализация для этой записи пока не установлена.

<a id="sym-108623"></a>

## UE::Cameras::FCameraRigCameraNodeEvaluator::GetCameraRigRootEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/CameraRigCameraNode.h, строка 66 · function

```
FCameraNodeEvaluator * UE::Cameras::FCameraRigCameraNodeEvaluator::GetCameraRigRootEvaluator() const
```

AST · строки 66–66

```
66 Возвращает CameraRigRootEvaluator
```

<a id="sym-108624"></a>

## UE::Cameras::FCameraRigCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/CameraRigCameraNode.h, строка 71 · prototype

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FCameraRigCameraNodeEvaluator::OnGetChildren()
```

[Разбор связанной реализации](symbols-0106.md#sym-105718)

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-108625"></a>

## UE::Cameras::FCameraRigCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/CameraRigCameraNode.h, строка 72 · prototype

```
void UE::Cameras::FCameraRigCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105720)

<a id="sym-108626"></a>

## UE::Cameras::FCameraRigCameraNodeEvaluator::OnUpdateParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/CameraRigCameraNode.h, строка 73 · prototype

```
void UE::Cameras::FCameraRigCameraNodeEvaluator::OnUpdateParameters(const FCameraBlendedParameterUpdateParams & Params,FCameraBlendedParameterUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105721)

<a id="sym-108627"></a>

## UE::Cameras::FCameraRigCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/CameraRigCameraNode.h, строка 74 · prototype

```
void UE::Cameras::FCameraRigCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

[Разбор связанной реализации](symbols-0106.md#sym-105719)

<a id="sym-108628"></a>

## UE::Cameras::FCameraRigCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/CameraRigCameraNode.h, строка 75 · prototype

```
void UE::Cameras::FCameraRigCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105722)

<a id="sym-108629"></a>

## UClippingPlanesCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/ClippingPlanesCameraNode.h, строка 21 · prototype

```
FCameraNodeEvaluatorPtr UClippingPlanesCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105735)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108630"></a>

## UDampenPositionCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/DampenPositionCameraNode.h, строка 22 · prototype

```
FCameraNodeEvaluatorPtr UDampenPositionCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105756)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108631"></a>

## UDampenRotationCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/DampenRotationCameraNode.h, строка 22 · prototype

```
FCameraNodeEvaluatorPtr UDampenRotationCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105774)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108632"></a>

## UFieldOfViewCameraNode::UFieldOfViewCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/FieldOfViewCameraNode.h, строка 32 · prototype

```
UFieldOfViewCameraNode::UFieldOfViewCameraNode(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105779)

<a id="sym-108633"></a>

## UFieldOfViewCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/FieldOfViewCameraNode.h, строка 37 · prototype

```
FCameraNodeEvaluatorPtr UFieldOfViewCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105780)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108634"></a>

## UFilmbackCameraNode::UFilmbackCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/FilmbackCameraNode.h, строка 20 · prototype

```
UFilmbackCameraNode::UFilmbackCameraNode(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0106.md#sym-105785)

<a id="sym-108635"></a>

## UFilmbackCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/FilmbackCameraNode.h, строка 25 · prototype

```
FCameraNodeEvaluatorPtr UFilmbackCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105786)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108636"></a>

## UFirstPersonCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/FirstPersonCameraNode.h, строка 21 · prototype

```
FCameraNodeEvaluatorPtr UFirstPersonCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105791)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108637"></a>

## ULensParametersCameraNode::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/LensParametersCameraNode.h, строка 22 · prototype

```
void ULensParametersCameraNode::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0106.md#sym-105796)

Комментарий исходника

```
UObject interface.
```

<a id="sym-108638"></a>

## ULensParametersCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/LensParametersCameraNode.h, строка 27 · prototype

```
FCameraNodeEvaluatorPtr ULensParametersCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105797)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108639"></a>

## UOffsetCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/OffsetCameraNode.h, строка 22 · prototype

```
FCameraNodeEvaluatorPtr UOffsetCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105802)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108640"></a>

## UOffsetCameraNode::GetEvaluatorAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/OffsetCameraNode.h, строка 41 · prototype

```
TTuple<int32,int32> UOffsetCameraNode::GetEvaluatorAllocationInfo()
```

[Разбор связанной реализации](symbols-0106.md#sym-105803)

Комментарий исходника

```
For unit tests.
```

<a id="sym-108641"></a>

## UOrthographicCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/OrthographicCameraNode.h, строка 22 · prototype

```
FCameraNodeEvaluatorPtr UOrthographicCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105808)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108642"></a>

## UPostProcessCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/PostProcessCameraNode.h, строка 22 · prototype

```
FCameraNodeEvaluatorPtr UPostProcessCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105814)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108643"></a>

## USetLocationCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/SetLocationCameraNode.h, строка 22 · prototype

```
FCameraNodeEvaluatorPtr USetLocationCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105819)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108644"></a>

## USetRotationCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/SetRotationCameraNode.h, строка 22 · prototype

```
FCameraNodeEvaluatorPtr USetRotationCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105824)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108645"></a>

## USplineFieldOfViewCameraNode::USplineFieldOfViewCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/SplineFieldOfViewCameraNode.h, строка 32 · prototype

```
USplineFieldOfViewCameraNode::USplineFieldOfViewCameraNode(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105833)

<a id="sym-108646"></a>

## USplineFieldOfViewCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/SplineFieldOfViewCameraNode.h, строка 37 · prototype

```
FCameraNodeEvaluatorPtr USplineFieldOfViewCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105834)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108647"></a>

## USplineOffsetCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/SplineOffsetCameraNode.h, строка 24 · prototype

```
FCameraNodeEvaluatorPtr USplineOffsetCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105845)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108648"></a>

## USplineOrbitCameraNode::USplineOrbitCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/SplineOrbitCameraNode.h, строка 65 · prototype

```
USplineOrbitCameraNode::USplineOrbitCameraNode(const FObjectInitializer & ObjInit)
```

Реализация для этой записи пока не установлена.

<a id="sym-108649"></a>

## USplineOrbitCameraNode::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/SplineOrbitCameraNode.h, строка 70 · prototype

```
FCameraNodeChildrenView USplineOrbitCameraNode::OnGetChildren()
```

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108650"></a>

## USplineOrbitCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/SplineOrbitCameraNode.h, строка 71 · prototype

```
FCameraNodeEvaluatorPtr USplineOrbitCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

Реализация для этой записи пока не установлена.

<a id="sym-108651"></a>

## UTargetRayCastCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Common/TargetRayCastCameraNode.h, строка 32 · prototype

```
FCameraNodeEvaluatorPtr UTargetRayCastCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105872)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108652"></a>

## UBaseFramingCameraNode::UBaseFramingCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 119 · prototype

```
UBaseFramingCameraNode::UBaseFramingCameraNode(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105899)

<a id="sym-108653"></a>

## UBaseFramingCameraNode::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 124 · prototype

```
void UBaseFramingCameraNode::PostLoad()
```

[Разбор связанной реализации](symbols-0106.md#sym-105900)

Комментарий исходника

```
UObject interface.
```

<a id="sym-108654"></a>

## UBaseFramingCameraNode::GetCustomCameraNodeParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 127 · prototype

```
void UBaseFramingCameraNode::GetCustomCameraNodeParameters(FCameraNodeParameterInfos & OutParameterInfos)
```

[Разбор связанной реализации](symbols-0106.md#sym-105901)

Комментарий исходника

```
ICustomCameraNodeParameterProvider interface.
```

<a id="sym-108655"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 163 · prototype

```
void UE::Cameras::FBaseFramingCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-108656"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::OnDrawEditorPreview

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 166 · prototype

```
void UE::Cameras::FBaseFramingCameraNodeEvaluator::OnDrawEditorPreview(const FCameraEditorPreviewDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0106.md#sym-105890)

<a id="sym-108657"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 170 · prototype

```
void UE::Cameras::FBaseFramingCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0106.md#sym-105891)

<a id="sym-108658"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::GetInitialDesiredWorldTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 179 · prototype

```
TOptional<FVector3d> UE::Cameras::FBaseFramingCameraNodeEvaluator::GetInitialDesiredWorldTarget(const FCameraNodeEvaluationParams & Params,const FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105877)

Комментарий исходника

```
The first frame aiming direction we need for proper initialization.
```

<a id="sym-108659"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::UpdateFramingState

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 181 · prototype

```
void UE::Cameras::FBaseFramingCameraNodeEvaluator::UpdateFramingState(const FCameraNodeEvaluationParams & Params,const FCameraNodeEvaluationResult & OutResult,const FTransform3d & LastFraming)
```

[Разбор связанной реализации](symbols-0106.md#sym-105878)

Комментарий исходника

```
Updates the framing state for the current tick, see State member field.
```

<a id="sym-108660"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::EndFramingUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 183 · prototype

```
void UE::Cameras::FBaseFramingCameraNodeEvaluator::EndFramingUpdate(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105879)

Комментарий исходника

```
Wraps-up the update with optional operations.
```

<a id="sym-108661"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::DrawFramingState

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 188 · prototype

```
void UE::Cameras::FBaseFramingCameraNodeEvaluator::DrawFramingState(const FState & State,const FDesired & Desired,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0106.md#sym-105889)

<a id="sym-108662"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::GetHardReframeCoords

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 191 · prototype

```
FVector2d UE::Cameras::FBaseFramingCameraNodeEvaluator::GetHardReframeCoords() const
```

[Разбор связанной реализации](symbols-0106.md#sym-105888)

<a id="sym-108663"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeCurrentState

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 193 · prototype

```
void UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeCurrentState(const FCameraNodeEvaluationParams & Params,const FCameraNodeEvaluationResult & OutResult,const FTransform3d & LastFraming)
```

[Разбор связанной реализации](symbols-0106.md#sym-105881)

<a id="sym-108664"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeDesiredState

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 194 · prototype

```
void UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeDesiredState(const FCameraNodeEvaluationParams & Params,const FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105887)

<a id="sym-108665"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::AcquireTargetInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 196 · prototype

```
bool UE::Cameras::FBaseFramingCameraNodeEvaluator::AcquireTargetInfo(TSharedPtr<const FCameraEvaluationContext> EvaluationContext,const FCameraNodeEvaluationResult & InResult,TArray<FCameraActorComputedTargetInfo> & OutInfos)
```

[Разбор связанной реализации](symbols-0106.md#sym-105880)

<a id="sym-108666"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeFinalTargetInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 197 · prototype

```
bool UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeFinalTargetInfo(const FCameraPose & CameraPose,const FMatrix & ViewProjectionMatrix,FVector3d & OutWorldTarget,FVector2d & OutScreenTarget,FFramingZone & OutScreenBounds)
```

[Разбор связанной реализации](symbols-0106.md#sym-105882)

<a id="sym-108667"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeScreenTargetSpeed

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 198 · prototype

```
float UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeScreenTargetSpeed(float DeltaTime,const FMatrix & ViewProjectionMatrix,const FVector3d & OldWorldTarget,const FVector3d & NewWorldTarget)
```

[Разбор связанной реализации](symbols-0106.md#sym-105883)

<a id="sym-108668"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeAnticipatedScreenTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 199 · prototype

```
FVector2d UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeAnticipatedScreenTarget(float DeltaTime,const FVector2d & InPreviousAnticipatedScreenTarget,const FVector2d & InScreenTarget)
```

[Разбор связанной реализации](symbols-0106.md#sym-105884)

<a id="sym-108669"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeEffectiveDeadZone

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 200 · prototype

```
FFramingZone UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeEffectiveDeadZone()
```

[Разбор связанной реализации](symbols-0106.md#sym-105885)

<a id="sym-108670"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeScreenTargetBounds

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 202 · prototype

```
FFramingZone UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeScreenTargetBounds(const FMatrix & ViewProjectionMatrix,const FTransform3d & TargetTransform,const FBoxSphereBounds3d & LocalBounds)
```

[Разбор связанной реализации](symbols-0106.md#sym-105886)

<a id="sym-108671"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::FState::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 300 · prototype

```
void UE::Cameras::FBaseFramingCameraNodeEvaluator::FState::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0106.md#sym-105893)

<a id="sym-108672"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::FDesired::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 323 · prototype

```
void UE::Cameras::FBaseFramingCameraNodeEvaluator::FDesired::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0106.md#sym-105894)

<a id="sym-108673"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::FWorldTargetInfos::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 331 · prototype

```
void UE::Cameras::FBaseFramingCameraNodeEvaluator::FWorldTargetInfos::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0106.md#sym-105895)

<a id="sym-108674"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 348 · prototype

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FBaseFramingCameraNodeEvaluator::FState & State)
```

[Разбор связанной реализации](symbols-0106.md#sym-105896)

<a id="sym-108675"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/BaseFramingCameraNode.h, строка 349 · prototype

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FBaseFramingCameraNodeEvaluator::FDesired & Desired)
```

[Разбор связанной реализации](symbols-0106.md#sym-105897)

<a id="sym-108676"></a>

## FCameraActorTargetInfo::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraActorTargetInfo.h, строка 62 · function

```
bool FCameraActorTargetInfo::IsValid() const
```

Результат определяет оператор != для левого операнда Actor и правого операнда nullptr.

AST · строки 62–62

```
62 Возвращает Actor != nullptr
```

<a id="sym-108677"></a>

## FCameraActorTargetInfo::operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraActorTargetInfo.h, строка 64 · prototype

```
bool FCameraActorTargetInfo::operator ==(const FCameraActorTargetInfo & Other) const
```

Явное объявление · строки 64–64

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-108678"></a>

## UE::Cameras::FCameraActorTargetInfoReader::FCameraActorTargetInfoReader

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraActorTargetInfo.h, строка 73 · function

```
UE::Cameras::FCameraActorTargetInfoReader::FCameraActorTargetInfoReader()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-108679"></a>

## UE::Cameras::FCameraActorTargetInfoReader::FCameraActorTargetInfoReader

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraActorTargetInfo.h, строка 74 · prototype

```
UE::Cameras::FCameraActorTargetInfoReader::FCameraActorTargetInfoReader(const FCameraActorTargetInfo & InTargetInfo,FCameraContextDataID InDataID)
```

[Разбор связанной реализации](symbols-0106.md#sym-105902)

<a id="sym-108680"></a>

## UE::Cameras::FCameraActorTargetInfoReader::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraActorTargetInfo.h, строка 76 · prototype

```
void UE::Cameras::FCameraActorTargetInfoReader::Initialize(const FCameraActorTargetInfo & InTargetInfo,FCameraContextDataID InDataID)
```

[Разбор связанной реализации](symbols-0106.md#sym-105903)

<a id="sym-108681"></a>

## UE::Cameras::FCameraActorTargetInfoReader::GetTargetInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraActorTargetInfo.h, строка 78 · prototype

```
bool UE::Cameras::FCameraActorTargetInfoReader::GetTargetInfo(const FCameraContextDataTable & ContextDataTable,FTransform3d & OutTransform,FBoxSphereBounds3d & OutBounds)
```

[Разбор связанной реализации](symbols-0106.md#sym-105905)

<a id="sym-108682"></a>

## UE::Cameras::FCameraActorTargetInfoReader::CacheTargetInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraActorTargetInfo.h, строка 82 · prototype

```
void UE::Cameras::FCameraActorTargetInfoReader::CacheTargetInfo(const FCameraActorTargetInfo & InTargetInfo)
```

[Разбор связанной реализации](symbols-0106.md#sym-105904)

<a id="sym-108683"></a>

## UE::Cameras::FCameraActorTargetInfoReader::ComputeTargetBounds

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraActorTargetInfo.h, строка 83 · prototype

```
void UE::Cameras::FCameraActorTargetInfoReader::ComputeTargetBounds(const FVector3d & TargetLocation,FBoxSphereBounds3d & OutBounds)
```

[Разбор связанной реализации](symbols-0106.md#sym-105906)

<a id="sym-108684"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraActorTargetInfo.h, строка 105 · prototype

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FCameraActorComputedTargetInfo & TargetInfo)
```

[Разбор связанной реализации](symbols-0106.md#sym-105913)

<a id="sym-108685"></a>

## UE::Cameras::FCameraActorTargetInfoArrayReader::FCameraActorTargetInfoArrayReader

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraActorTargetInfo.h, строка 110 · function

```
UE::Cameras::FCameraActorTargetInfoArrayReader::FCameraActorTargetInfoArrayReader()
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-108686"></a>

## UE::Cameras::FCameraActorTargetInfoArrayReader::FCameraActorTargetInfoArrayReader

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraActorTargetInfo.h, строка 111 · prototype

```
UE::Cameras::FCameraActorTargetInfoArrayReader::FCameraActorTargetInfoArrayReader(TConstArrayView<FCameraActorTargetInfo> InTargetInfos,FCameraContextDataID InDataID)
```

[Разбор связанной реализации](symbols-0106.md#sym-105907)

<a id="sym-108687"></a>

## UE::Cameras::FCameraActorTargetInfoArrayReader::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraActorTargetInfo.h, строка 113 · prototype

```
void UE::Cameras::FCameraActorTargetInfoArrayReader::Initialize(TConstArrayView<FCameraActorTargetInfo> InTargetInfos,FCameraContextDataID InDataID)
```

[Разбор связанной реализации](symbols-0106.md#sym-105908)

<a id="sym-108688"></a>

## UE::Cameras::FCameraActorTargetInfoArrayReader::ComputeTargetInfos

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraActorTargetInfo.h, строка 115 · prototype

```
bool UE::Cameras::FCameraActorTargetInfoArrayReader::ComputeTargetInfos(const FCameraContextDataTable & ContextDataTable,TArray<FCameraActorComputedTargetInfo> & ComputedTargets)
```

[Разбор связанной реализации](symbols-0106.md#sym-105910)

<a id="sym-108689"></a>

## UE::Cameras::FCameraActorTargetInfoArrayReader::Refresh

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraActorTargetInfo.h, строка 118 · prototype

```
void UE::Cameras::FCameraActorTargetInfoArrayReader::Refresh(TConstArrayView<FCameraActorTargetInfo> InTargetInfos)
```

[Разбор связанной реализации](symbols-0106.md#sym-105912)

<a id="sym-108690"></a>

## UE::Cameras::FCameraActorTargetInfoArrayReader::CacheTargetInfos

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraActorTargetInfo.h, строка 123 · prototype

```
void UE::Cameras::FCameraActorTargetInfoArrayReader::CacheTargetInfos(TConstArrayView<FCameraActorTargetInfo> InTargetInfos)
```

[Разбор связанной реализации](symbols-0106.md#sym-105909)

<a id="sym-108691"></a>

## FCameraFramingZone::FCameraFramingZone

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraFramingZone.h, строка 38 · function

```
FCameraFramingZone::FCameraFramingZone()
```

AST · строки 38–44

```
40 Записывает в Left значение 0
41 Записывает в Top значение 0
42 Записывает в Right значение 0
43 Записывает в Bottom значение 0
```

<a id="sym-108692"></a>

## FCameraFramingZone::FCameraFramingZone

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraFramingZone.h, строка 46 · function

```
FCameraFramingZone::FCameraFramingZone(double UniformValue)
```

AST · строки 46–52

```
48 Записывает в Left значение UniformValue
49 Записывает в Top значение UniformValue
50 Записывает в Right значение UniformValue
51 Записывает в Bottom значение UniformValue
```

<a id="sym-108693"></a>

## FCameraFramingZone::FCameraFramingZone

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraFramingZone.h, строка 54 · function

```
FCameraFramingZone::FCameraFramingZone(double Horizontal,double Vertical)
```

AST · строки 54–60

```
56 Записывает в Left значение Horizontal
57 Записывает в Top значение Vertical
58 Записывает в Right значение Horizontal
59 Записывает в Bottom значение Vertical
```

<a id="sym-108694"></a>

## FCameraFramingZone::FCameraFramingZone

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraFramingZone.h, строка 62 · function

```
FCameraFramingZone::FCameraFramingZone(double InLeft,double InTop,double InRight,double InBottom)
```

AST · строки 62–68

```
64 Записывает в Left значение InLeft
65 Записывает в Top значение InTop
66 Записывает в Right значение InRight
67 Записывает в Bottom значение InBottom
```

<a id="sym-108695"></a>

## FCameraFramingZone::operator *

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraFramingZone.h, строка 72 · function

```
FCameraFramingZone FCameraFramingZone::operator *(float Scale) const
```

Возвращает результат FCameraFramingZone с аргументами Left * Scale, Top * Scale, Right * Scale, Bottom * Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает FCameraFramingZone(Left * Scale, Top * Scale, Right * Scale, Bottom * Scale)
```

<a id="sym-108696"></a>

## FCameraFramingZone::operator *

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraFramingZone.h, строка 77 · function

```
FCameraFramingZone FCameraFramingZone::operator *(const FCameraFramingZone & Scale) const
```

Возвращает результат FCameraFramingZone с аргументами  Left * Scale.Left, Top * Scale.Top, Right * Scale.Right, Bottom * Scale.Bottom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–84

```
79 Возвращает FCameraFramingZone( Left * Scale.Left, Top * Scale.Top, Right * Scale.Right, Bottom * Scale.Bottom)
```

<a id="sym-108697"></a>

## FCameraFramingZone::operator +

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraFramingZone.h, строка 86 · function

```
FCameraFramingZone FCameraFramingZone::operator +(const FCameraFramingZone & Other) const
```

Возвращает результат FCameraFramingZone с аргументами  Left + Other.Left, Top + Other.Top, Right + Other.Right, Bottom + Other.Bottom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–93

```
88 Возвращает FCameraFramingZone( Left + Other.Left, Top + Other.Top, Right + Other.Right, Bottom + Other.Bottom)
```

<a id="sym-108698"></a>

## FCameraFramingZone::operator -

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraFramingZone.h, строка 95 · function

```
FCameraFramingZone FCameraFramingZone::operator -(const FCameraFramingZone & Other) const
```

Возвращает результат FCameraFramingZone с аргументами  Left - Other.Left, Top - Other.Top, Right - Other.Right, Bottom - Other.Bottom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–102

```
97 Возвращает FCameraFramingZone( Left - Other.Left, Top - Other.Top, Right - Other.Right, Bottom - Other.Bottom)
```

<a id="sym-108699"></a>

## FCameraFramingZone::operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraFramingZone.h, строка 104 · prototype

```
bool FCameraFramingZone::operator ==(const FCameraFramingZone & Other) const
```

Явное объявление · строки 104–104

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-108700"></a>

## FCameraFramingZone::operator !=

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraFramingZone.h, строка 105 · prototype

```
bool FCameraFramingZone::operator !=(const FCameraFramingZone & Other) const
```

Явное объявление · строки 105–105

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-108701"></a>

## FCameraFramingZone::TypeErasedInterpolate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraFramingZone.h, строка 109 · prototype

```
void FCameraFramingZone::TypeErasedInterpolate(uint8 * From,const uint8 * To,float Alpha)
```

[Разбор связанной реализации](symbols-0106.md#sym-105914)

<a id="sym-108702"></a>

## FCameraFramingZone::ToString

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraFramingZone.h, строка 111 · prototype

```
FString FCameraFramingZone::ToString() const
```

[Разбор связанной реализации](symbols-0106.md#sym-105915)

<a id="sym-108703"></a>

## FCameraFramingZoneParameter::FCameraFramingZoneParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraFramingZone.h, строка 133 · function

```
FCameraFramingZoneParameter::FCameraFramingZoneParameter()
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-108704"></a>

## FCameraFramingZoneParameter::FCameraFramingZoneParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/CameraFramingZone.h, строка 134 · function

```
FCameraFramingZoneParameter::FCameraFramingZoneParameter(const FCameraFramingZone & InValue)
```

AST · строки 134–136

```
135 Инициализирует — : Value(InValue)
136 Пустое тело функции.
```

<a id="sym-108705"></a>

## UDollyFramingCameraNode::UDollyFramingCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/DollyFramingCameraNode.h, строка 30 · prototype

```
UDollyFramingCameraNode::UDollyFramingCameraNode(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105931)

<a id="sym-108706"></a>

## UDollyFramingCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/DollyFramingCameraNode.h, строка 35 · prototype

```
FCameraNodeEvaluatorPtr UDollyFramingCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105932)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108707"></a>

## UPanningFramingCameraNode::UPanningFramingCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/PanningFramingCameraNode.h, строка 29 · prototype

```
UPanningFramingCameraNode::UPanningFramingCameraNode(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105944)

<a id="sym-108708"></a>

## UPanningFramingCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Framing/PanningFramingCameraNode.h, строка 34 · prototype

```
FCameraNodeEvaluatorPtr UPanningFramingCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105945)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108709"></a>

## UAutoRotateInput2DCameraNode::UAutoRotateInput2DCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/AutoRotateInput2DCameraNode.h, строка 89 · prototype

```
UAutoRotateInput2DCameraNode::UAutoRotateInput2DCameraNode(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105967)

<a id="sym-108710"></a>

## UAutoRotateInput2DCameraNode::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/AutoRotateInput2DCameraNode.h, строка 94 · prototype

```
FCameraNodeChildrenView UAutoRotateInput2DCameraNode::OnGetChildren()
```

[Разбор связанной реализации](symbols-0106.md#sym-105968)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108711"></a>

## UAutoRotateInput2DCameraNode::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/AutoRotateInput2DCameraNode.h, строка 95 · prototype

```
void UAutoRotateInput2DCameraNode::OnBuild(FCameraObjectBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-0106.md#sym-105969)

<a id="sym-108712"></a>

## UAutoRotateInput2DCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/AutoRotateInput2DCameraNode.h, строка 96 · prototype

```
FCameraNodeEvaluatorPtr UAutoRotateInput2DCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105970)

<a id="sym-108713"></a>

## UCameraRigInput1DSlot::GetVariableID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput1DSlot.h, строка 64 · function

```
FCameraVariableID UCameraRigInput1DSlot::GetVariableID() const
```

AST · строки 64–64

```
64 Возвращает VariableID
```

<a id="sym-108714"></a>

## UCameraRigInput1DSlot::GetSpeedVariableID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput1DSlot.h, строка 65 · function

```
FCameraVariableID UCameraRigInput1DSlot::GetSpeedVariableID() const
```

AST · строки 65–65

```
65 Возвращает SpeedVariableID
```

<a id="sym-108715"></a>

## UCameraRigInput1DSlot::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput1DSlot.h, строка 70 · prototype

```
void UCameraRigInput1DSlot::PostLoad()
```

[Разбор связанной реализации](symbols-0106.md#sym-105977)

Комментарий исходника

```
UObject interface.
```

<a id="sym-108716"></a>

## UCameraRigInput1DSlot::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput1DSlot.h, строка 75 · prototype

```
void UCameraRigInput1DSlot::OnBuild(FCameraObjectBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-0106.md#sym-105978)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108717"></a>

## UCameraRigInput1DSlot::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput1DSlot.h, строка 76 · prototype

```
FCameraNodeEvaluatorPtr UCameraRigInput1DSlot::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105979)

<a id="sym-108718"></a>

## UE::Cameras::FCameraRigInput1DSlotEvaluator::FCameraRigInput1DSlotEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput1DSlot.h, строка 97 · prototype

```
UE::Cameras::FCameraRigInput1DSlotEvaluator::FCameraRigInput1DSlotEvaluator()
```

Реализация для этой записи пока не установлена.

<a id="sym-108719"></a>

## UE::Cameras::FCameraRigInput1DSlotEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput1DSlot.h, строка 102 · prototype

```
void UE::Cameras::FCameraRigInput1DSlotEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105972)

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-108720"></a>

## UE::Cameras::FCameraRigInput1DSlotEvaluator::OnUpdateParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput1DSlot.h, строка 103 · prototype

```
void UE::Cameras::FCameraRigInput1DSlotEvaluator::OnUpdateParameters(const FCameraBlendedParameterUpdateParams & Params,FCameraBlendedParameterUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105973)

<a id="sym-108721"></a>

## UE::Cameras::FCameraRigInput1DSlotEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput1DSlot.h, строка 104 · prototype

```
void UE::Cameras::FCameraRigInput1DSlotEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105974)

<a id="sym-108722"></a>

## UE::Cameras::FCameraRigInput1DSlotEvaluator::OnExecuteOperation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput1DSlot.h, строка 105 · prototype

```
void UE::Cameras::FCameraRigInput1DSlotEvaluator::OnExecuteOperation(const FCameraOperationParams & Params,FCameraOperation & Operation)
```

[Разбор связанной реализации](symbols-0106.md#sym-105975)

<a id="sym-108723"></a>

## UE::Cameras::FCameraRigInput1DSlotEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput1DSlot.h, строка 106 · prototype

```
void UE::Cameras::FCameraRigInput1DSlotEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0106.md#sym-105976)

<a id="sym-108724"></a>

## UCameraRigInput2DSlot::GetVariableID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput2DSlot.h, строка 78 · function

```
FCameraVariableID UCameraRigInput2DSlot::GetVariableID() const
```

AST · строки 78–78

```
78 Возвращает VariableID
```

<a id="sym-108725"></a>

## UCameraRigInput2DSlot::GetSpeedVariableID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput2DSlot.h, строка 79 · function

```
FCameraVariableID UCameraRigInput2DSlot::GetSpeedVariableID() const
```

AST · строки 79–79

```
79 Возвращает SpeedVariableID
```

<a id="sym-108726"></a>

## UCameraRigInput2DSlot::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput2DSlot.h, строка 84 · prototype

```
UE_API void UCameraRigInput2DSlot::PostLoad()
```

[Разбор связанной реализации](symbols-0106.md#sym-105986)

Комментарий исходника

```
UObject interface.
```

<a id="sym-108727"></a>

## UCameraRigInput2DSlot::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput2DSlot.h, строка 89 · prototype

```
UE_API void UCameraRigInput2DSlot::OnBuild(FCameraObjectBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-0106.md#sym-105987)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108728"></a>

## UCameraRigInput2DSlot::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput2DSlot.h, строка 90 · prototype

```
UE_API FCameraNodeEvaluatorPtr UCameraRigInput2DSlot::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105988)

<a id="sym-108729"></a>

## UE::Cameras::FCameraRigInput2DSlotEvaluator::FCameraRigInput2DSlotEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput2DSlot.h, строка 111 · prototype

```
UE_API UE::Cameras::FCameraRigInput2DSlotEvaluator::FCameraRigInput2DSlotEvaluator()
```

Реализация для этой записи пока не установлена.

<a id="sym-108730"></a>

## UE::Cameras::FCameraRigInput2DSlotEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput2DSlot.h, строка 116 · prototype

```
UE_API void UE::Cameras::FCameraRigInput2DSlotEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105981)

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-108731"></a>

## UE::Cameras::FCameraRigInput2DSlotEvaluator::OnUpdateParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput2DSlot.h, строка 117 · prototype

```
UE_API void UE::Cameras::FCameraRigInput2DSlotEvaluator::OnUpdateParameters(const FCameraBlendedParameterUpdateParams & Params,FCameraBlendedParameterUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105982)

<a id="sym-108732"></a>

## UE::Cameras::FCameraRigInput2DSlotEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput2DSlot.h, строка 118 · prototype

```
UE_API void UE::Cameras::FCameraRigInput2DSlotEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105983)

<a id="sym-108733"></a>

## UE::Cameras::FCameraRigInput2DSlotEvaluator::OnExecuteOperation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput2DSlot.h, строка 119 · prototype

```
UE_API void UE::Cameras::FCameraRigInput2DSlotEvaluator::OnExecuteOperation(const FCameraOperationParams & Params,FCameraOperation & Operation)
```

[Разбор связанной реализации](symbols-0106.md#sym-105984)

<a id="sym-108734"></a>

## UE::Cameras::FCameraRigInput2DSlotEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInput2DSlot.h, строка 120 · prototype

```
UE_API void UE::Cameras::FCameraRigInput2DSlotEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0106.md#sym-105985)

<a id="sym-108735"></a>

## FCameraParameterClamping::ClampValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInputSlotTypes.h, строка 49 · prototype

```
UE_API double FCameraParameterClamping::ClampValue(double Value) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105989)

Комментарий исходника

```
Clamps the given value.
```

<a id="sym-108736"></a>

## FCameraParameterClamping::GetEffectiveClamping

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInputSlotTypes.h, строка 56 · prototype

```
UE_API void FCameraParameterClamping::GetEffectiveClamping(double & OutMinValue,double & OutMaxValue) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105990)

Комментарий исходника

```
Gets the effective min/max values for this struct.
If a bound is disabled, the effective value will be lowest or max
double precision values.
```

<a id="sym-108737"></a>

## FCameraParameterNormalization::NormalizeValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/CameraRigInputSlotTypes.h, строка 76 · prototype

```
UE_API double FCameraParameterNormalization::NormalizeValue(double Value) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105991)

Комментарий исходника

```
Normalizes the given value.
```

<a id="sym-108738"></a>

## UDrivenControlRotationCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/DrivenControlRotationCameraNode.h, строка 22 · prototype

```
FCameraNodeEvaluatorPtr UDrivenControlRotationCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106022)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108739"></a>

## UE::Cameras::FInput1DCameraNodeEvaluator::GetInputValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/Input1DCameraNode.h, строка 35 · function

```
double UE::Cameras::FInput1DCameraNodeEvaluator::GetInputValue() const
```

AST · строки 35–35

```
35 Возвращает InputValue
```

<a id="sym-108740"></a>

## UE::Cameras::FInput1DCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/Input1DCameraNode.h, строка 40 · prototype

```
void UE::Cameras::FInput1DCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-108741"></a>

## UE::Cameras::FInput2DCameraNodeEvaluator::GetInputValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/Input2DCameraNode.h, строка 36 · function

```
FVector2d UE::Cameras::FInput2DCameraNodeEvaluator::GetInputValue() const
```

AST · строки 36–36

```
36 Возвращает InputValue
```

<a id="sym-108742"></a>

## UE::Cameras::FInput2DCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/Input2DCameraNode.h, строка 41 · prototype

```
void UE::Cameras::FInput2DCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-108743"></a>

## UInputAccumulator2DCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/InputAccumulator2DCameraNode.h, строка 31 · prototype

```
FCameraNodeEvaluatorPtr UInputAccumulator2DCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106033)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108744"></a>

## UInputAxisBinding2DCameraNode::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/InputAxisBinding2DCameraNode.h, строка 40 · prototype

```
void UInputAxisBinding2DCameraNode::PostLoad()
```

[Разбор связанной реализации](symbols-0107.md#sym-106038)

Комментарий исходника

```
UObject interface.
```

<a id="sym-108745"></a>

## UInputAxisBinding2DCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/InputAxisBinding2DCameraNode.h, строка 45 · prototype

```
FCameraNodeEvaluatorPtr UInputAxisBinding2DCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106039)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108746"></a>

## URawInputAxisBinding2DCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Input/RawInputAxisBinding2DCameraNode.h, строка 35 · prototype

```
FCameraNodeEvaluatorPtr URawInputAxisBinding2DCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106050)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108747"></a>

## UCameraShakeCameraNode::OnPreBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Shakes/CameraShakeCameraNode.h, строка 32 · prototype

```
void UCameraShakeCameraNode::OnPreBuild(FCameraBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-0107.md#sym-106063)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108748"></a>

## UCameraShakeCameraNode::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Shakes/CameraShakeCameraNode.h, строка 33 · prototype

```
void UCameraShakeCameraNode::OnBuild(FCameraObjectBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-0107.md#sym-106064)

<a id="sym-108749"></a>

## UCameraShakeCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Shakes/CameraShakeCameraNode.h, строка 34 · prototype

```
FCameraNodeEvaluatorPtr UCameraShakeCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106066)

<a id="sym-108750"></a>

## UCameraShakeCameraNode::GetCustomCameraNodeParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Shakes/CameraShakeCameraNode.h, строка 37 · prototype

```
void UCameraShakeCameraNode::GetCustomCameraNodeParameters(FCameraNodeParameterInfos & OutParameterInfos)
```

[Разбор связанной реализации](symbols-0107.md#sym-106065)

Комментарий исходника

```
ICustomCameraNodeParameterProvider interface.
```

<a id="sym-108751"></a>

## UCameraShakeCameraNode::PostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Shakes/CameraShakeCameraNode.h, строка 41 · prototype

```
void UCameraShakeCameraNode::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0107.md#sym-106067)

<a id="sym-108752"></a>

## UCompositeShakeCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Shakes/CompositeShakeCameraNode.h, строка 19 · prototype

```
FCameraNodeEvaluatorPtr UCompositeShakeCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106079)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108753"></a>

## UEnvelopeShakeCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Shakes/EnvelopeShakeCameraNode.h, строка 19 · prototype

```
FCameraNodeEvaluatorPtr UEnvelopeShakeCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106094)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108754"></a>

## UPerlinNoiseLocationShakeCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Shakes/PerlinNoiseLocationShakeCameraNode.h, строка 19 · prototype

```
FCameraNodeEvaluatorPtr UPerlinNoiseLocationShakeCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106106)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108755"></a>

## UPerlinNoiseRotationShakeCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Shakes/PerlinNoiseRotationShakeCameraNode.h, строка 19 · prototype

```
FCameraNodeEvaluatorPtr UPerlinNoiseRotationShakeCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106118)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108756"></a>

## UBlueprintCameraNodeEvaluator::InitializeCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 35 · prototype

```
void UBlueprintCameraNodeEvaluator::InitializeCameraNode()
```

Явное объявление · строки 35–35

```
35 Объявляет событие UBlueprintCameraNodeEvaluator::InitializeCameraNode для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-108757"></a>

## UBlueprintCameraNodeEvaluator::TickCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 39 · prototype

```
void UBlueprintCameraNodeEvaluator::TickCameraNode(float DeltaTime)
```

Явное объявление · строки 39–39

```
39 Объявляет событие UBlueprintCameraNodeEvaluator::TickCameraNode для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-108758"></a>

## UBlueprintCameraNodeEvaluator::FindEvaluationContextOwnerActor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 49 · prototype

```
AActor * UBlueprintCameraNodeEvaluator::FindEvaluationContextOwnerActor(TSubclassOf<AActor> ActorClass=nullptr) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106135)

Комментарий исходника

```
A utility function that tries to find if an actor owns the evaluation context.
Handles the situation where the evaluation context is an actor component (like a
UGameplayCameraComponent) or an actor itself.
```

<a id="sym-108759"></a>

## UBlueprintCameraNodeEvaluator::GetCurrentCameraPose

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 53 · prototype

```
FBlueprintCameraPose UBlueprintCameraNodeEvaluator::GetCurrentCameraPose() const
```

[Разбор связанной реализации](symbols-0107.md#sym-106136)

Комментарий исходника

```
A utility function to get the current camera pose from this node's camera data.
```

<a id="sym-108760"></a>

## UBlueprintCameraNodeEvaluator::SetCurrentCameraPose

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 57 · prototype

```
void UBlueprintCameraNodeEvaluator::SetCurrentCameraPose(const FBlueprintCameraPose & CameraPose)
```

[Разбор связанной реализации](symbols-0107.md#sym-106137)

Комментарий исходника

```
A utility function to set the current camera pose on this node's camera data.
```

<a id="sym-108761"></a>

## UBlueprintCameraNodeEvaluator::SetDefaultOwningCameraRigParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 61 · prototype

```
void UBlueprintCameraNodeEvaluator::SetDefaultOwningCameraRigParameters(FBlueprintCameraEvaluationDataRef TargetCameraData) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106138)

Комментарий исходника

```
Assigns the default parameter values of the owning camera rig to the given camera evaluation data.
```

<a id="sym-108762"></a>

## UBlueprintCameraNodeEvaluator::GetCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 65 · prototype

```
UCameraRigAsset * UBlueprintCameraNodeEvaluator::GetCameraRig() const
```

[Разбор связанной реализации](symbols-0107.md#sym-106139)

Комментарий исходника

```
Gets the owning camera rig for this node.
```

<a id="sym-108763"></a>

## UBlueprintCameraNodeEvaluator::GetPlayerController

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 69 · prototype

```
APlayerController * UBlueprintCameraNodeEvaluator::GetPlayerController() const
```

[Разбор связанной реализации](symbols-0107.md#sym-106140)

Комментарий исходника

```
Gets the player controller that the node is running for, if any.
```

<a id="sym-108764"></a>

## UBlueprintCameraNodeEvaluator::NativeInitializeCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 79 · prototype

```
void UBlueprintCameraNodeEvaluator::NativeInitializeCameraNode(const UBlueprintCameraNode * InBlueprintNode,const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106131)

Комментарий исходника

```
Initialize this camera node.
```

<a id="sym-108765"></a>

## UBlueprintCameraNodeEvaluator::NativeRunCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 82 · prototype

```
void UBlueprintCameraNodeEvaluator::NativeRunCameraNode(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106132)

Комментарий исходника

```
Runs this camera node.
```

<a id="sym-108766"></a>

## UBlueprintCameraNodeEvaluator::GetWorld

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 87 · prototype

```
UWorld * UBlueprintCameraNodeEvaluator::GetWorld() const
```

[Разбор связанной реализации](symbols-0107.md#sym-106141)

Комментарий исходника

```
UObject interface.
```

<a id="sym-108767"></a>

## UBlueprintCameraNodeEvaluator::ImplementsGetWorld

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 89 · function

```
bool UBlueprintCameraNodeEvaluator::ImplementsGetWorld() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 89–89

```
89 Возвращает true
```

<a id="sym-108768"></a>

## UBlueprintCameraNodeEvaluator::SetupExecution

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 94 · prototype

```
void UBlueprintCameraNodeEvaluator::SetupExecution(TSharedPtr<const FCameraEvaluationContext> EvaluationContext,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106133)

<a id="sym-108769"></a>

## UBlueprintCameraNodeEvaluator::TeardownExecution

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 95 · prototype

```
void UBlueprintCameraNodeEvaluator::TeardownExecution()
```

[Разбор связанной реализации](symbols-0107.md#sym-106134)

<a id="sym-108770"></a>

## UBlueprintCameraNodeEvaluator::GetCameraPose

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 120 · function

```
FBlueprintCameraPose UBlueprintCameraNodeEvaluator::GetCameraPose() const
```

Возвращает результат GetCurrentCameraPose без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает GetCurrentCameraPose()
```

<a id="sym-108771"></a>

## UBlueprintCameraNodeEvaluator::SetCameraPose

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 123 · function

```
void UBlueprintCameraNodeEvaluator::SetCameraPose(const FBlueprintCameraPose & InCameraPose)
```

Передаёт управление SetCurrentCameraPose с аргументами InCameraPose. Сам вызов записан как отдельная инструкция.

AST · строки 123–123

```
123 Вызывает SetCurrentCameraPose(InCameraPose)
```

<a id="sym-108772"></a>

## UBlueprintCameraNode::UBlueprintCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 156 · prototype

```
UBlueprintCameraNode::UBlueprintCameraNode(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0107.md#sym-106142)

<a id="sym-108773"></a>

## UBlueprintCameraNode::OnPreBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 161 · prototype

```
void UBlueprintCameraNode::OnPreBuild(FCameraBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-0107.md#sym-106146)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108774"></a>

## UBlueprintCameraNode::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 162 · prototype

```
void UBlueprintCameraNode::OnBuild(FCameraObjectBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-0107.md#sym-106147)

<a id="sym-108775"></a>

## UBlueprintCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 163 · prototype

```
FCameraNodeEvaluatorPtr UBlueprintCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106149)

<a id="sym-108776"></a>

## UBlueprintCameraNode::GetSupportFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 167 · prototype

```
EObjectTreeGraphObjectSupportFlags UBlueprintCameraNode::GetSupportFlags(FName InGraphName) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106152)

<a id="sym-108777"></a>

## UBlueprintCameraNode::GetGraphNodeName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 168 · prototype

```
void UBlueprintCameraNode::GetGraphNodeName(FName InGraphName,FText & OutName) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106153)

<a id="sym-108778"></a>

## UBlueprintCameraNode::GetCustomCameraNodeParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 172 · prototype

```
void UBlueprintCameraNode::GetCustomCameraNodeParameters(FCameraNodeParameterInfos & OutParameterInfos)
```

[Разбор связанной реализации](symbols-0107.md#sym-106148)

Комментарий исходника

```
ICustomCameraNodeParameterProvider interface.
```

<a id="sym-108779"></a>

## UBlueprintCameraNode::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 175 · prototype

```
void UBlueprintCameraNode::PostLoad()
```

[Разбор связанной реализации](symbols-0107.md#sym-106143)

Комментарий исходника

```
UObject interface.
```

<a id="sym-108780"></a>

## UBlueprintCameraNode::BeginDestroy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 176 · prototype

```
void UBlueprintCameraNode::BeginDestroy()
```

[Разбор связанной реализации](symbols-0107.md#sym-106144)

<a id="sym-108781"></a>

## UBlueprintCameraNode::PostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 178 · prototype

```
void UBlueprintCameraNode::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0107.md#sym-106151)

<a id="sym-108782"></a>

## UBlueprintCameraNode::GetCameraNodeEvaluatorTemplate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 183 · function

```
const UBlueprintCameraNodeEvaluator * UBlueprintCameraNode::GetCameraNodeEvaluatorTemplate() const
```

AST · строки 183–183

```
183 Возвращает CameraNodeEvaluatorTemplate
```

<a id="sym-108783"></a>

## UBlueprintCameraNode::RebuildOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 187 · prototype

```
void UBlueprintCameraNode::RebuildOverrides()
```

[Разбор связанной реализации](symbols-0107.md#sym-106145)

<a id="sym-108784"></a>

## UBlueprintCameraNode::OnObjectsReplaced

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Nodes/Utility/BlueprintCameraNode.h, строка 190 · prototype

```
void UBlueprintCameraNode::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-0107.md#sym-106150)

<a id="sym-108785"></a>

## UCameraAction::BuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraAction.h, строка 49 · prototype

```
UE_API FCameraActionEvaluatorPtr UCameraAction::BuildEvaluator(FCameraActionEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106154)

Комментарий исходника

```
Builds the evaluator for this action.
```

<a id="sym-108786"></a>

## UCameraAction::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraAction.h, строка 54 · function

```
FCameraActionEvaluatorPtr UCameraAction::OnBuildEvaluator(FCameraActionEvaluatorBuilder & Builder) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 54–54

```
54 Возвращает nullptr
```

<a id="sym-108787"></a>

## UE::Cameras::FCameraActionEvaluationParams::FCameraActionEvaluationParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 62 · function

```
UE::Cameras::FCameraActionEvaluationParams::FCameraActionEvaluationParams(const FCameraNodeEvaluationParams & InParams)
```

AST · строки 62–64

```
63 Инициализирует — : EvaluationParams(InParams)
64 Пустое тело функции.
```

<a id="sym-108788"></a>

## UE::Cameras::FCameraActionEvaluationResult::FCameraActionEvaluationResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 77 · function

```
UE::Cameras::FCameraActionEvaluationResult::FCameraActionEvaluationResult(FCameraNodeEvaluationResult & InResult)
```

AST · строки 77–79

```
78 Инициализирует — : Result(InResult)
79 Пустое тело функции.
```

<a id="sym-108789"></a>

## UE::Cameras::FCameraActionEvaluatorBuilder::FCameraActionEvaluatorBuilder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 100 · function

```
UE::Cameras::FCameraActionEvaluatorBuilder::FCameraActionEvaluatorBuilder()
```

AST · строки 100–101

```
101 Пустое тело функции.
```

<a id="sym-108790"></a>

## UE::Cameras::FCameraActionEvaluatorBuilder::BuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 104 · prototype

```
EvaluatorType * UE::Cameras::FCameraActionEvaluatorBuilder::BuildEvaluator(ArgTypes &&...InArgs)
```

[Разбор связанной реализации](symbols-0109.md#sym-108813)

<a id="sym-108791"></a>

## UE::Cameras::FCameraActionEvaluator::FCameraActionEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 122 · prototype

```
UE::Cameras::FCameraActionEvaluator::FCameraActionEvaluator()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-108792"></a>

## UE::Cameras::FCameraActionEvaluator::~FCameraActionEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 123 · prototype

```
UE::Cameras::FCameraActionEvaluator::~FCameraActionEvaluator()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-108793"></a>

## UE::Cameras::FCameraActionEvaluator::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 126 · prototype

```
void UE::Cameras::FCameraActionEvaluator::Initialize(const FCameraActionEvaluatorInitializeParams & Params,FCameraActionEvaluationResult & OutResult)
```

Комментарий исходника

```
Initialize this action.
```

<a id="sym-108794"></a>

## UE::Cameras::FCameraActionEvaluator::Teardown

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 129 · prototype

```
void UE::Cameras::FCameraActionEvaluator::Teardown(const FCameraActionEvaluatorTeardownParams & Params)
```

[Разбор связанной реализации](symbols-0107.md#sym-106156)

Комментарий исходника

```
Tear down this action.
```

<a id="sym-108795"></a>

## UE::Cameras::FCameraActionEvaluator::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 132 · prototype

```
void UE::Cameras::FCameraActionEvaluator::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0107.md#sym-106157)

Комментарий исходника

```
Collect referenced UObjects for this action.
```

<a id="sym-108796"></a>

## UE::Cameras::FCameraActionEvaluator::PreScopeRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 135 · prototype

```
void UE::Cameras::FCameraActionEvaluator::PreScopeRun(const FCameraActionEvaluationParams & Params,FCameraActionEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106158)

Комментарий исходника

```
Run this action before its scope evaluates.
```

<a id="sym-108797"></a>

## UE::Cameras::FCameraActionEvaluator::PostScopeRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 138 · prototype

```
void UE::Cameras::FCameraActionEvaluator::PostScopeRun(const FCameraActionEvaluationParams & Params,FCameraActionEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106159)

Комментарий исходника

```
Run this action after its scope has evaluated.
```

<a id="sym-108798"></a>

## UE::Cameras::FCameraActionEvaluator::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 141 · prototype

```
void UE::Cameras::FCameraActionEvaluator::Serialize(const FCameraActionEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0107.md#sym-106160)

Комментарий исходника

```
Serializes the state of this action.
```

<a id="sym-108799"></a>

## UE::Cameras::FCameraActionEvaluator::GetActionEvaluatorFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 144 · function

```
ECameraActionEvaluatorFlags UE::Cameras::FCameraActionEvaluator::GetActionEvaluatorFlags() const
```

AST · строки 144–144

```
144 Возвращает PrivateFlags
```

<a id="sym-108800"></a>

## UE::Cameras::FCameraActionEvaluator::GetCameraAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 147 · function

```
const UCameraAction * UE::Cameras::FCameraActionEvaluator::GetCameraAction() const
```

AST · строки 147–147

```
147 Возвращает PrivateCameraAction
```

<a id="sym-108801"></a>

## UE::Cameras::FCameraActionEvaluator::GetCameraActionAs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 151 · function

```
const CameraAction * UE::Cameras::FCameraActionEvaluator::GetCameraActionAs() const
```

AST · строки 151–154

```
153 Возвращает Cast<CameraAction>(PrivateCameraAction)
```

<a id="sym-108802"></a>

## UE::Cameras::FCameraActionEvaluator::BuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 158 · prototype

```
void UE::Cameras::FCameraActionEvaluator::BuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0107.md#sym-106164)

Комментарий исходника

```
Called to create debug blocks for this action evaluator.
```

<a id="sym-108803"></a>

## UE::Cameras::FCameraActionEvaluator::SetPrivateCameraAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 164 · prototype

```
void UE::Cameras::FCameraActionEvaluator::SetPrivateCameraAction(TObjectPtr<const UCameraAction> InCameraAction)
```

[Разбор связанной реализации](symbols-0107.md#sym-106161)

Комментарий исходника

```
Internal API.
```

<a id="sym-108804"></a>

## UE::Cameras::FCameraActionEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 169 · function

```
void UE::Cameras::FCameraActionEvaluator::OnInitialize(const FCameraActionEvaluatorInitializeParams & Params,FCameraActionEvaluationResult & OutResult)
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-108805"></a>

## UE::Cameras::FCameraActionEvaluator::OnTeardown

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 172 · function

```
void UE::Cameras::FCameraActionEvaluator::OnTeardown(const FCameraActionEvaluatorTeardownParams & Params)
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-108806"></a>

## UE::Cameras::FCameraActionEvaluator::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 175 · function

```
void UE::Cameras::FCameraActionEvaluator::OnAddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-108807"></a>

## UE::Cameras::FCameraActionEvaluator::OnPreScopeRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 178 · function

```
void UE::Cameras::FCameraActionEvaluator::OnPreScopeRun(const FCameraActionEvaluationParams & Params,FCameraActionEvaluationResult & OutResult)
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-108808"></a>

## UE::Cameras::FCameraActionEvaluator::OnPostScopeRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 181 · function

```
void UE::Cameras::FCameraActionEvaluator::OnPostScopeRun(const FCameraActionEvaluationParams & Params,FCameraActionEvaluationResult & OutResult)
```

AST · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-108809"></a>

## UE::Cameras::FCameraActionEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 184 · function

```
void UE::Cameras::FCameraActionEvaluator::OnSerialize(const FCameraActionEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 184–184

```
184 Пустое тело функции.
```

<a id="sym-108810"></a>

## UE::Cameras::FCameraActionEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 188 · function

```
void UE::Cameras::FCameraActionEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-108811"></a>

## UE::Cameras::FCameraActionEvaluator::SetActionEvaluatorFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 197 · prototype

```
UE_API void UE::Cameras::FCameraActionEvaluator::SetActionEvaluatorFlags(ECameraActionEvaluatorFlags InFlags)
```

[Разбор связанной реализации](symbols-0107.md#sym-106162)

Комментарий исходника

```
Sets the flags for this evaluator.
Can be called from the constructor, or during OnInitialize().
```

<a id="sym-108812"></a>

## UE::Cameras::FCameraActionEvaluator::AddActionEvaluatorFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 203 · prototype

```
UE_API void UE::Cameras::FCameraActionEvaluator::AddActionEvaluatorFlags(ECameraActionEvaluatorFlags InFlags)
```

[Разбор связанной реализации](symbols-0107.md#sym-106163)

Комментарий исходника

```
Adds flags for this evaluator.
Can be called from the constructor, or during OnInitialize().
```

<a id="sym-108813"></a>

## UE::Cameras::FCameraActionEvaluatorBuilder::BuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionEvaluator.h, строка 215 · function

```
EvaluatorType * UE::Cameras::FCameraActionEvaluatorBuilder::BuildEvaluator(ArgTypes &&...InArgs)
```

AST · строки 215–221

```
217 Вызывает ensure(!BuiltEvaluator.IsValid())
218 Объявляет — TSharedRef<FCameraActionEvaluator> Evaluator = MakeShared<EvaluatorType>(Forward<ArgTypes>(InArgs)...);
219 Записывает в BuiltEvaluator значение Evaluator
220 Возвращает Evaluator->CastThisChecked<EvaluatorType>()
```

<a id="sym-108814"></a>

## FCameraActionInstanceID::FCameraActionInstanceID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionInstanceID.h, строка 26 · function

```
FCameraActionInstanceID::FCameraActionInstanceID()
```

AST · строки 26–26

```
26 Инициализирует — : Value(INVALID)
26 Пустое тело функции.
```

<a id="sym-108815"></a>

## FCameraActionInstanceID::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionInstanceID.h, строка 28 · function

```
bool FCameraActionInstanceID::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда INVALID.

AST · строки 28–28

```
28 Возвращает Value != INVALID
```

<a id="sym-108816"></a>

## FCameraActionInstanceID::operator bool

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionInstanceID.h, строка 30 · function

```
FCameraActionInstanceID::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 30–30

```
30 Возвращает IsValid()
```

<a id="sym-108817"></a>

## operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionInstanceID.h, строка 34 · function

```
bool operator ==(FCameraActionInstanceID A,FCameraActionInstanceID B)
```

Результат определяет оператор == для левого операнда A.Value и правого операнда B.Value.

AST · строки 34–37

```
36 Возвращает A.Value == B.Value
```

<a id="sym-108818"></a>

## operator !=

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionInstanceID.h, строка 39 · function

```
bool operator !=(FCameraActionInstanceID A,FCameraActionInstanceID B)
```

AST · строки 39–42

```
41 Возвращает !(A == B)
```

<a id="sym-108819"></a>

## GetTypeHash

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionInstanceID.h, строка 44 · function

```
uint32 GetTypeHash(FCameraActionInstanceID In)
```

AST · строки 44–47

```
46 Возвращает In.Value
```

<a id="sym-108820"></a>

## operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionInstanceID.h, строка 49 · function

```
FArchive & operator <<(FArchive & Ar,FCameraActionInstanceID & In)
```

Границы Ctags · строки 49–53

```
51 Операция — Ar << In.Value
52 Возвращает Ar
```

<a id="sym-108821"></a>

## FCameraActionInstanceID::FCameraActionInstanceID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionInstanceID.h, строка 57 · function

```
FCameraActionInstanceID::FCameraActionInstanceID(uint32 InValue)
```

AST · строки 57–59

```
58 Инициализирует — : Value(InValue)
59 Пустое тело функции.
```

<a id="sym-108822"></a>

## UCameraActionInstanceFunctions::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionInstanceID.h, строка 85 · function

```
bool UCameraActionInstanceFunctions::IsValid(FCameraActionInstanceID InstanceID)
```

Возвращает результат InstanceID.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает InstanceID.IsValid()
```

<a id="sym-108823"></a>

## UE::Cameras::FCameraActionScope::StartAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionScope.h, строка 44 · prototype

```
FCameraActionInstanceID UE::Cameras::FCameraActionScope::StartAction(const UCameraAction * InCameraAction)
```

[Разбор связанной реализации](symbols-0107.md#sym-106165)

Комментарий исходника

```
Adds a new camera action.
```

<a id="sym-108824"></a>

## UE::Cameras::FCameraActionScope::IsActionRunning

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionScope.h, строка 47 · prototype

```
bool UE::Cameras::FCameraActionScope::IsActionRunning(const FCameraActionInstanceID InInstanceID) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106166)

Комментарий исходника

```
Returns whether the given action instance is running.
```

<a id="sym-108825"></a>

## UE::Cameras::FCameraActionScope::GetAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionScope.h, строка 50 · prototype

```
FCameraActionEvaluator * UE::Cameras::FCameraActionScope::GetAction(const FCameraActionInstanceID InInstanceID) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106168)

Комментарий исходника

```
Gets a running action.
```

<a id="sym-108826"></a>

## UE::Cameras::FCameraActionScope::StopAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionScope.h, строка 53 · prototype

```
bool UE::Cameras::FCameraActionScope::StopAction(const FCameraActionInstanceID InInstanceID)
```

[Разбор связанной реализации](symbols-0107.md#sym-106170)

Комментарий исходника

```
Stops a running camera action.
```

<a id="sym-108827"></a>

## UE::Cameras::FCameraActionScope::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionScope.h, строка 58 · prototype

```
void UE::Cameras::FCameraActionScope::Initialize(const FCameraRigEvaluationInfo & CameraRigInfo)
```

[Разбор связанной реализации](symbols-0107.md#sym-106173)

Комментарий исходника

```
Initialize this scope and associate it with the given camera rig.
```

<a id="sym-108828"></a>

## UE::Cameras::FCameraActionScope::GetEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionScope.h, строка 61 · function

```
TSharedPtr<const FCameraEvaluationContext> UE::Cameras::FCameraActionScope::GetEvaluationContext() const
```

Возвращает результат EvaluationContext.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает EvaluationContext.Pin()
```

<a id="sym-108829"></a>

## UE::Cameras::FCameraActionScope::GetCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionScope.h, строка 64 · function

```
const UCameraRigAsset * UE::Cameras::FCameraActionScope::GetCameraRig() const
```

AST · строки 64–64

```
64 Возвращает CameraRig
```

<a id="sym-108830"></a>

## UE::Cameras::FCameraActionScope::GetChildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionScope.h, строка 67 · function

```
FCameraNodeEvaluator * UE::Cameras::FCameraActionScope::GetChildEvaluator() const
```

AST · строки 67–67

```
67 Возвращает ChildEvaluator
```

<a id="sym-108831"></a>

## UE::Cameras::FCameraActionScope::GetCameraRigEvaluationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionScope.h, строка 70 · prototype

```
FCameraRigEvaluationInfo UE::Cameras::FCameraActionScope::GetCameraRigEvaluationInfo() const
```

[Разбор связанной реализации](symbols-0107.md#sym-106174)

Комментарий исходника

```
Gets the evaluation info of the camera rig instance that this action acts upon.
```

<a id="sym-108832"></a>

## UE::Cameras::FCameraActionScope::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionScope.h, строка 75 · prototype

```
void UE::Cameras::FCameraActionScope::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0107.md#sym-106175)

Комментарий исходника

```
Collect referenced UObjects for all actions in the scope.
```

<a id="sym-108833"></a>

## UE::Cameras::FCameraActionScope::PreScopeRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionScope.h, строка 78 · prototype

```
void UE::Cameras::FCameraActionScope::PreScopeRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106176)

Комментарий исходника

```
Runs the pre-scope evaluation for all actions in the scope.
```

<a id="sym-108834"></a>

## UE::Cameras::FCameraActionScope::PostScopeRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionScope.h, строка 81 · prototype

```
void UE::Cameras::FCameraActionScope::PostScopeRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106177)

Комментарий исходника

```
Runs the post-scope evaluation for all actions in the scope.
```

<a id="sym-108835"></a>

## UE::Cameras::FCameraActionScope::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionScope.h, строка 84 · prototype

```
void UE::Cameras::FCameraActionScope::Serialize(const FCameraActionEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0107.md#sym-106180)

Комментарий исходника

```
Serializes the state of all actions in the scope.
```

<a id="sym-108836"></a>

## UE::Cameras::FCameraActionScope::BuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionScope.h, строка 88 · prototype

```
void UE::Cameras::FCameraActionScope::BuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0107.md#sym-106189)

Комментарий исходника

```
Called to create debug blocks for this action scope.
```

<a id="sym-108837"></a>

## UE::Cameras::FCameraActionScope::PrepareActionForRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionScope.h, строка 95 · prototype

```
bool UE::Cameras::FCameraActionScope::PrepareActionForRun(FActionInfo & ActionInfo,FCameraActionEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106178)

<a id="sym-108838"></a>

## UE::Cameras::FCameraActionScope::HasActionTimedOut

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionScope.h, строка 96 · prototype

```
bool UE::Cameras::FCameraActionScope::HasActionTimedOut(float DeltaTime,FActionInfo & ActionInfo)
```

[Разбор связанной реализации](symbols-0107.md#sym-106179)

<a id="sym-108839"></a>

## UE::Cameras::FCameraActionScope::StopAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionScope.h, строка 97 · prototype

```
void UE::Cameras::FCameraActionScope::StopAction(FActionInfo & ActionInfo)
```

[Разбор связанной реализации](symbols-0107.md#sym-106172)

<a id="sym-108840"></a>

## UE::Cameras::FCameraActionService::~FCameraActionService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionService.h, строка 35 · prototype

```
UE::Cameras::FCameraActionService::~FCameraActionService()
```

Реализация для этой записи пока не установлена.

<a id="sym-108841"></a>

## UE::Cameras::FCameraActionService::StartAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionService.h, строка 38 · prototype

```
FCameraActionInstanceID UE::Cameras::FCameraActionService::StartAction(const UCameraAction * CameraAction)
```

[Разбор связанной реализации](symbols-0107.md#sym-106202)

Комментарий исходника

```
Starts a new camera action.
```

<a id="sym-108842"></a>

## UE::Cameras::FCameraActionService::IsActionRunning

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionService.h, строка 41 · prototype

```
bool UE::Cameras::FCameraActionService::IsActionRunning(const FCameraActionInstanceID InInstanceID) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106203)

Комментарий исходника

```
Returns whether a given camera action instance is running.
```

<a id="sym-108843"></a>

## UE::Cameras::FCameraActionService::StopAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionService.h, строка 44 · prototype

```
bool UE::Cameras::FCameraActionService::StopAction(const FCameraActionInstanceID InInstanceID)
```

[Разбор связанной реализации](symbols-0107.md#sym-106205)

Комментарий исходника

```
Stops a given camera action instance.
```

<a id="sym-108844"></a>

## UE::Cameras::FCameraActionService::StopAllActionsOfClass

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionService.h, строка 47 · prototype

```
bool UE::Cameras::FCameraActionService::StopAllActionsOfClass(TSubclassOf<UCameraAction> InActionClass)
```

[Разбор связанной реализации](symbols-0107.md#sym-106207)

Комментарий исходника

```
Stops all camera action instances of a given class.
```

<a id="sym-108845"></a>

## UE::Cameras::FCameraActionService::GetNumScopeActions

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionService.h, строка 60 · prototype

```
int32 UE::Cameras::FCameraActionService::GetNumScopeActions(const FCameraActionInstanceID InInstanceID) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106208)

Комментарий исходника

```
Returns how many actual actions are running for the given instance ID.

This returns 1 for a running non-propagating action.
For a propagating action, this returns the number of running camera rig instances that the action is currently
affecting, i.e. the number of running clones.
If an action has been started but the camera system hasn't updated yet, it returns 0 since action evaluators
are created only on the first update.
```

<a id="sym-108846"></a>

## UE::Cameras::FCameraActionService::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionService.h, строка 65 · prototype

```
void UE::Cameras::FCameraActionService::OnInitialize(const FCameraEvaluationServiceInitializeParams & Params)
```

[Разбор связанной реализации](symbols-0107.md#sym-106197)

Комментарий исходника

```
FCameraEvaluationService interface.
```

<a id="sym-108847"></a>

## UE::Cameras::FCameraActionService::OnPostCameraDirectorUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionService.h, строка 66 · prototype

```
void UE::Cameras::FCameraActionService::OnPostCameraDirectorUpdate(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106198)

<a id="sym-108848"></a>

## UE::Cameras::FCameraActionService::OnPostUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionService.h, строка 67 · prototype

```
void UE::Cameras::FCameraActionService::OnPostUpdate(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106199)

<a id="sym-108849"></a>

## UE::Cameras::FCameraActionService::OnTeardown

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionService.h, строка 68 · prototype

```
void UE::Cameras::FCameraActionService::OnTeardown(const FCameraEvaluationServiceTeardownParams & Params)
```

[Разбор связанной реализации](symbols-0107.md#sym-106200)

<a id="sym-108850"></a>

## UE::Cameras::FCameraActionService::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionService.h, строка 70 · prototype

```
void UE::Cameras::FCameraActionService::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0107.md#sym-106221)

<a id="sym-108851"></a>

## UE::Cameras::FCameraActionService::OnRootNodeCameraRigEvent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionService.h, строка 77 · prototype

```
void UE::Cameras::FCameraActionService::OnRootNodeCameraRigEvent(const FRootCameraNodeCameraRigEvent & InEvent)
```

[Разбор связанной реализации](symbols-0107.md#sym-106201)

<a id="sym-108852"></a>

## UE::Cameras::FCameraActionService::CloneAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionService.h, строка 79 · prototype

```
void UE::Cameras::FCameraActionService::CloneAction(FActionSetInfo & ActionSet,TSharedRef<FCameraActionScope> NewActionScope)
```

[Разбор связанной реализации](symbols-0107.md#sym-106210)

<a id="sym-108853"></a>

## UE::Cameras::FCameraActionService::CleanUpActions

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraActionService.h, строка 81 · prototype

```
void UE::Cameras::FCameraActionService::CleanUpActions()
```

[Разбор связанной реализации](symbols-0107.md#sym-106211)

<a id="sym-108854"></a>

## UE::Cameras::FCameraModifierService::GetFirstBlendStackOrderKey

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraModifierService.h, строка 26 · function

```
int32 UE::Cameras::FCameraModifierService::GetFirstBlendStackOrderKey()
```

AST · строки 26–26

```
26 Возвращает FirstBlendStackOrderKey
```

<a id="sym-108855"></a>

## UE::Cameras::FCameraModifierService::StartCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraModifierService.h, строка 29 · prototype

```
FCameraRigInstanceID UE::Cameras::FCameraModifierService::StartCameraModifierRig(const UCameraRigAsset * CameraRig,ECameraRigLayer Layer,int32 OrderKey=0)
```

[Разбор связанной реализации](symbols-0107.md#sym-106224)

Комментарий исходника

```
Starts a new instance of the given camera rig, using a "null" context.
```

<a id="sym-108856"></a>

## UE::Cameras::FCameraModifierService::StartCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraModifierService.h, строка 32 · prototype

```
FCameraRigInstanceID UE::Cameras::FCameraModifierService::StartCameraModifierRig(const UCameraRigAsset * CameraRig,TSharedRef<FCameraEvaluationContext> EvaluationContext,ECameraRigLayer Layer,int32 OrderKey=0)
```

[Разбор связанной реализации](symbols-0107.md#sym-106225)

Комментарий исходника

```
Starts a new instance of the given camera rig, using the given context.
```

<a id="sym-108857"></a>

## UE::Cameras::FCameraModifierService::StopCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraModifierService.h, строка 35 · prototype

```
void UE::Cameras::FCameraModifierService::StopCameraModifierRig(FCameraRigInstanceID CameraRigID,bool bImmediately=false)
```

[Разбор связанной реализации](symbols-0107.md#sym-106226)

Комментарий исходника

```
Stops a running instance of a camera rig.
```

<a id="sym-108858"></a>

## UE::Cameras::FCameraModifierService::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraModifierService.h, строка 40 · prototype

```
void UE::Cameras::FCameraModifierService::OnInitialize(const FCameraEvaluationServiceInitializeParams & Params)
```

Комментарий исходника

```
FCameraEvaluationService interface.
```

<a id="sym-108859"></a>

## UE::Cameras::FCameraModifierService::OnTeardown

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraModifierService.h, строка 41 · prototype

```
void UE::Cameras::FCameraModifierService::OnTeardown(const FCameraEvaluationServiceTeardownParams & Params)
```

[Разбор связанной реализации](symbols-0107.md#sym-106223)

<a id="sym-108860"></a>

## UE::Cameras::FCameraModifierService::EnsureModifierContextCreated

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraModifierService.h, строка 45 · prototype

```
void UE::Cameras::FCameraModifierService::EnsureModifierContextCreated()
```

[Разбор связанной реализации](symbols-0107.md#sym-106227)

<a id="sym-108861"></a>

## UE::Cameras::FCameraParameterSetterService::FCameraParameterSetterService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraParameterSetterService.h, строка 20 · prototype

```
UE::Cameras::FCameraParameterSetterService::FCameraParameterSetterService()
```

Реализация для этой записи пока не установлена.

<a id="sym-108862"></a>

## UE::Cameras::FCameraParameterSetterService::AddCameraVariableSetter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraParameterSetterService.h, строка 23 · prototype

```
FCameraVariableSetterHandle UE::Cameras::FCameraParameterSetterService::AddCameraVariableSetter(const TCameraVariableSetter<ValueType> & InSetter)
```

[Разбор связанной реализации](symbols-0109.md#sym-108867)

<a id="sym-108863"></a>

## UE::Cameras::FCameraParameterSetterService::StopCameraVariableSetter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraParameterSetterService.h, строка 25 · prototype

```
void UE::Cameras::FCameraParameterSetterService::StopCameraVariableSetter(const FCameraVariableSetterHandle & InHandle,bool bImmediately=false)
```

[Разбор связанной реализации](symbols-0107.md#sym-106230)

<a id="sym-108864"></a>

## UE::Cameras::FCameraParameterSetterService::ApplyCameraVariableSetters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraParameterSetterService.h, строка 27 · prototype

```
void UE::Cameras::FCameraParameterSetterService::ApplyCameraVariableSetters(FCameraVariableTable & OutVariableTable)
```

[Разбор связанной реализации](symbols-0107.md#sym-106232)

<a id="sym-108865"></a>

## UE::Cameras::FCameraParameterSetterService::OnPreUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraParameterSetterService.h, строка 33 · prototype

```
void UE::Cameras::FCameraParameterSetterService::OnPreUpdate(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106229)

Комментарий исходника

```
FCameraEvaluationService interface.
```

<a id="sym-108866"></a>

## UE::Cameras::FCameraParameterSetterService::UpdateCameraVariableSetters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraParameterSetterService.h, строка 37 · prototype

```
void UE::Cameras::FCameraParameterSetterService::UpdateCameraVariableSetters(float DeltaTime)
```

[Разбор связанной реализации](symbols-0107.md#sym-106231)

<a id="sym-108867"></a>

## UE::Cameras::FCameraParameterSetterService::AddCameraVariableSetter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraParameterSetterService.h, строка 55 · function

```
FCameraVariableSetterHandle UE::Cameras::FCameraParameterSetterService::AddCameraVariableSetter(const TCameraVariableSetter<ValueType> & InSetter)
```

AST · строки 55–61

```
57 Объявляет — FSparseArrayAllocationInfo NewAllocation = VariableSetters.AddUninitialized();
58 Объявляет — FCameraVariableSetterHandle NewHandle(NewAllocation.Index, NextVariableSetterSerial++);
59 Операция — new(NewAllocation.Pointer) FVariableSetterEntry{ InSetter, NewHandle }
60 Возвращает NewHandle
```

<a id="sym-108868"></a>

## UE::Cameras::FCameraShakeService::StartCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraShakeService.h, строка 46 · prototype

```
FCameraShakeInstanceID UE::Cameras::FCameraShakeService::StartCameraShake(const FStartCameraShakeParams & Params)
```

[Разбор связанной реализации](symbols-0107.md#sym-106259)

Комментарий исходника

```
Starts a new camera shake.
```

<a id="sym-108869"></a>

## UE::Cameras::FCameraShakeService::IsCameraShakePlaying

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraShakeService.h, строка 49 · prototype

```
bool UE::Cameras::FCameraShakeService::IsCameraShakePlaying(FCameraShakeInstanceID InInstanceID) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106260)

Комментарий исходника

```
Checks if a camera shake is running.
```

<a id="sym-108870"></a>

## UE::Cameras::FCameraShakeService::StopCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraShakeService.h, строка 52 · prototype

```
bool UE::Cameras::FCameraShakeService::StopCameraShake(FCameraShakeInstanceID InInstanceID,bool bImmediately=false)
```

[Разбор связанной реализации](symbols-0107.md#sym-106261)

Комментарий исходника

```
Stops a running camera shake.
```

<a id="sym-108871"></a>

## UE::Cameras::FCameraShakeService::RequestCameraShakeThisFrame

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraShakeService.h, строка 59 · prototype

```
void UE::Cameras::FCameraShakeService::RequestCameraShakeThisFrame(const FStartCameraShakeParams & Params)
```

[Разбор связанной реализации](symbols-0107.md#sym-106262)

Комментарий исходника

```
Requests that a given camera shake runs. Multiple requests for the same
camera shake are combined, and the camera shake keeps running as long as
there are requests active. Requests are cleared every frame.
```

<a id="sym-108872"></a>

## UE::Cameras::FCameraShakeService::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraShakeService.h, строка 64 · prototype

```
void UE::Cameras::FCameraShakeService::OnInitialize(const FCameraEvaluationServiceInitializeParams & Params)
```

Комментарий исходника

```
FCameraEvaluationService interface.
```

<a id="sym-108873"></a>

## UE::Cameras::FCameraShakeService::OnTeardown

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraShakeService.h, строка 65 · prototype

```
void UE::Cameras::FCameraShakeService::OnTeardown(const FCameraEvaluationServiceTeardownParams & Params)
```

[Разбор связанной реализации](symbols-0107.md#sym-106258)

<a id="sym-108874"></a>

## UE::Cameras::FCameraShakeService::EnsureShakeContextCreated

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraShakeService.h, строка 69 · prototype

```
void UE::Cameras::FCameraShakeService::EnsureShakeContextCreated()
```

[Разбор связанной реализации](symbols-0107.md#sym-106263)

<a id="sym-108875"></a>

## UCameraShakeServiceCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/CameraShakeService.h, строка 96 · prototype

```
FCameraNodeEvaluatorPtr UCameraShakeServiceCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106264)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-108876"></a>

## UE::Cameras::FOrientationInitializationService::SetYawPitchPreservationOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/OrientationInitializationService.h, строка 28 · prototype

```
void UE::Cameras::FOrientationInitializationService::SetYawPitchPreservationOverride(const FRotator3d & InOrientation)
```

Комментарий исходника

```
Override the yaw/pitch to preserve on any camera rig activated this frame. This will affect camera rigs
who have the "Preserve Yaw/Pitch" policy.
```

<a id="sym-108877"></a>

## UE::Cameras::FOrientationInitializationService::SetTargetPreservationOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/OrientationInitializationService.h, строка 34 · prototype

```
void UE::Cameras::FOrientationInitializationService::SetTargetPreservationOverride(const FVector3d & InTarget)
```

[Разбор связанной реализации](symbols-0107.md#sym-106266)

Комментарий исходника

```
Override the target location to preserve on any camera rig activated this frame. This will affect camera rigs
who have the "Preserve Absolute/Relative Target" policies.
```

<a id="sym-108878"></a>

## UE::Cameras::FOrientationInitializationService::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/OrientationInitializationService.h, строка 39 · prototype

```
void UE::Cameras::FOrientationInitializationService::OnInitialize(const FCameraEvaluationServiceInitializeParams & Params)
```

[Разбор связанной реализации](symbols-0107.md#sym-106267)

Комментарий исходника

```
FCameraEvaluationService interface.
```

<a id="sym-108879"></a>

## UE::Cameras::FOrientationInitializationService::OnPostUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/OrientationInitializationService.h, строка 40 · prototype

```
void UE::Cameras::FOrientationInitializationService::OnPostUpdate(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106268)

<a id="sym-108880"></a>

## UE::Cameras::FOrientationInitializationService::OnRootCameraNodeEvent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/OrientationInitializationService.h, строка 41 · prototype

```
void UE::Cameras::FOrientationInitializationService::OnRootCameraNodeEvent(const FRootCameraNodeCameraRigEvent & InEvent)
```

[Разбор связанной реализации](symbols-0107.md#sym-106269)

<a id="sym-108881"></a>

## UE::Cameras::FOrientationInitializationService::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/OrientationInitializationService.h, строка 44 · prototype

```
void UE::Cameras::FOrientationInitializationService::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-108882"></a>

## UE::Cameras::FOrientationInitializationService::TryInitializeContextYawPitch

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/OrientationInitializationService.h, строка 49 · prototype

```
void UE::Cameras::FOrientationInitializationService::TryInitializeContextYawPitch(const FCameraRigEvaluationInfo & CameraRigInfo)
```

[Разбор связанной реализации](symbols-0107.md#sym-106270)

<a id="sym-108883"></a>

## UE::Cameras::FOrientationInitializationService::TryPreserveYawPitch

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/OrientationInitializationService.h, строка 50 · prototype

```
void UE::Cameras::FOrientationInitializationService::TryPreserveYawPitch(const FCameraRigEvaluationInfo & CameraRigInfo)
```

[Разбор связанной реализации](symbols-0107.md#sym-106271)

<a id="sym-108884"></a>

## UE::Cameras::FOrientationInitializationService::TryInitializeYawPitch

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/OrientationInitializationService.h, строка 51 · prototype

```
void UE::Cameras::FOrientationInitializationService::TryInitializeYawPitch(const FCameraRigEvaluationInfo & CameraRigInfo,TOptional<double> Yaw,TOptional<double> Pitch)
```

[Разбор связанной реализации](symbols-0107.md#sym-106272)

<a id="sym-108885"></a>

## UE::Cameras::FOrientationInitializationService::TryPreserveTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/OrientationInitializationService.h, строка 52 · prototype

```
void UE::Cameras::FOrientationInitializationService::TryPreserveTarget(const FCameraRigEvaluationInfo & CameraRigInfo,bool bUseRelativeTarget)
```

[Разбор связанной реализации](symbols-0107.md#sym-106273)

<a id="sym-108886"></a>

## UE::Cameras::FPlayerControlRotationEvaluationService::FPlayerControlRotationEvaluationService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/PlayerControlRotationService.h, строка 51 · prototype

```
UE::Cameras::FPlayerControlRotationEvaluationService::FPlayerControlRotationEvaluationService()
```

Комментарий исходника

```
Create a new player control rotation service.
```

<a id="sym-108887"></a>

## UE::Cameras::FPlayerControlRotationEvaluationService::FPlayerControlRotationEvaluationService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/PlayerControlRotationService.h, строка 54 · prototype

```
UE::Cameras::FPlayerControlRotationEvaluationService::FPlayerControlRotationEvaluationService(const FPlayerControlRotationParams & InParams)
```

[Разбор связанной реализации](symbols-0107.md#sym-106283)

Комментарий исходника

```
Create a new player control rotation service, setting its parameters immediately.
```

<a id="sym-108888"></a>

## UE::Cameras::FPlayerControlRotationEvaluationService::GetParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/PlayerControlRotationService.h, строка 59 · function

```
const FPlayerControlRotationParams & UE::Cameras::FPlayerControlRotationEvaluationService::GetParameters() const
```

Границы Ctags · строки 59–59

```
59 Возвращает ServiceParams
```

<a id="sym-108889"></a>

## UE::Cameras::FPlayerControlRotationEvaluationService::SetParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/PlayerControlRotationService.h, строка 61 · function

```
void UE::Cameras::FPlayerControlRotationEvaluationService::SetParameters(const FPlayerControlRotationParams & InParams)
```

Выполняет присваивание ServiceParams из InParams. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в ServiceParams значение InParams
```

<a id="sym-108890"></a>

## UE::Cameras::FPlayerControlRotationEvaluationService::GetCurrentControlRotation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/PlayerControlRotationService.h, строка 64 · function

```
const FRotator3d & UE::Cameras::FPlayerControlRotationEvaluationService::GetCurrentControlRotation() const
```

Границы Ctags · строки 64–64

```
64 Возвращает CurrentControlRotation
```

<a id="sym-108891"></a>

## UE::Cameras::FPlayerControlRotationEvaluationService::IsControlRotationFrozen

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/PlayerControlRotationService.h, строка 66 · function

```
bool UE::Cameras::FPlayerControlRotationEvaluationService::IsControlRotationFrozen() const
```

AST · строки 66–66

```
66 Возвращает bIsFrozen
```

<a id="sym-108892"></a>

## UE::Cameras::FPlayerControlRotationEvaluationService::OnPostUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/PlayerControlRotationService.h, строка 70 · prototype

```
void UE::Cameras::FPlayerControlRotationEvaluationService::OnPostUpdate(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106288)

<a id="sym-108893"></a>

## UE::Cameras::FPlayerControlRotationEvaluationService::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/PlayerControlRotationService.h, строка 71 · prototype

```
void UE::Cameras::FPlayerControlRotationEvaluationService::OnAddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0107.md#sym-106284)

<a id="sym-108894"></a>

## UE::Cameras::FPlayerControlRotationEvaluationService::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/PlayerControlRotationService.h, строка 74 · prototype

```
void UE::Cameras::FPlayerControlRotationEvaluationService::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0107.md#sym-106290)

<a id="sym-108895"></a>

## UE::Cameras::FPlayerControlRotationEvaluationService::MonitorActiveContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/PlayerControlRotationService.h, строка 79 · prototype

```
void UE::Cameras::FPlayerControlRotationEvaluationService::MonitorActiveContext(TSharedPtr<const FCameraEvaluationContext> ActiveContext)
```

[Разбор связанной реализации](symbols-0107.md#sym-106285)

<a id="sym-108896"></a>

## UE::Cameras::FPlayerControlRotationEvaluationService::BindActionValues

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/PlayerControlRotationService.h, строка 80 · prototype

```
void UE::Cameras::FPlayerControlRotationEvaluationService::BindActionValues(UEnhancedInputComponent * InputComponent)
```

[Разбор связанной реализации](symbols-0107.md#sym-106286)

<a id="sym-108897"></a>

## UE::Cameras::FPlayerControlRotationEvaluationService::UnbindActionValues

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/PlayerControlRotationService.h, строка 81 · prototype

```
void UE::Cameras::FPlayerControlRotationEvaluationService::UnbindActionValues()
```

[Разбор связанной реализации](symbols-0107.md#sym-106287)

<a id="sym-108898"></a>

## UE::Cameras::FPlayerControlRotationEvaluationService::UpdateControlRotation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Services/PlayerControlRotationService.h, строка 83 · prototype

```
void UE::Cameras::FPlayerControlRotationEvaluationService::UpdateControlRotation(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106289)

<a id="sym-108899"></a>

## FInstancedOverridablePropertyBag::GetOverridenPropertyIDs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/StructUtils/OverridablePropertyBag.h, строка 26 · prototype

```
void FInstancedOverridablePropertyBag::GetOverridenPropertyIDs(ContainerType & OutPropertyIDs) const
```

[Разбор связанной реализации](symbols-0109.md#sym-108908)

Комментарий исходника

```
Gets the IDs of overriden properties, i.e. properties that have override values.
```

<a id="sym-108900"></a>

## FInstancedOverridablePropertyBag::GetOverridenPropertyIDs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/StructUtils/OverridablePropertyBag.h, строка 31 · function

```
TConstArrayView<FGuid> FInstancedOverridablePropertyBag::GetOverridenPropertyIDs() const
```

AST · строки 31–31

```
31 Возвращает OverridenPropertyIDs
```

<a id="sym-108901"></a>

## FInstancedOverridablePropertyBag::IsPropertyOverriden

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/StructUtils/OverridablePropertyBag.h, строка 36 · prototype

```
bool FInstancedOverridablePropertyBag::IsPropertyOverriden(const FGuid & InPropertyID) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106292)

Комментарий исходника

```
Returns whether the given property is overriden.
```

<a id="sym-108902"></a>

## FInstancedOverridablePropertyBag::SetPropertyOverriden

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/StructUtils/OverridablePropertyBag.h, строка 41 · prototype

```
void FInstancedOverridablePropertyBag::SetPropertyOverriden(const FGuid & InPropertyID,bool bIsOverriden)
```

[Разбор связанной реализации](symbols-0107.md#sym-106293)

Комментарий исходника

```
Sets whether the given property is overriden by setting the matching override property's value.
```

<a id="sym-108903"></a>

## FInstancedOverridablePropertyBag::IsPropertyOverriden

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/StructUtils/OverridablePropertyBag.h, строка 46 · prototype

```
bool FInstancedOverridablePropertyBag::IsPropertyOverriden(const FName InPropertyName) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106294)

Комментарий исходника

```
Returns whether the given property is overriden.
```

<a id="sym-108904"></a>

## FInstancedOverridablePropertyBag::SetPropertyOverriden

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/StructUtils/OverridablePropertyBag.h, строка 51 · prototype

```
void FInstancedOverridablePropertyBag::SetPropertyOverriden(const FName InPropertyName,bool bIsOverriden)
```

[Разбор связанной реализации](symbols-0107.md#sym-106295)

Комментарий исходника

```
Sets whether the given property is overriden by setting the matching override property's value.
```

<a id="sym-108905"></a>

## FInstancedOverridablePropertyBag::MigrateToNewBagInstanceWithOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/StructUtils/OverridablePropertyBag.h, строка 59 · prototype

```
void FInstancedOverridablePropertyBag::MigrateToNewBagInstanceWithOverrides(const FInstancedPropertyBag & NewBagInstance)
```

[Разбор связанной реализации](symbols-0107.md#sym-106296)

Комментарий исходника

```
Migrate this property bag to the layout of the given one. Overriden values in this property bag
will be preserved. Other values will adopt the values of the given new bag.
```

<a id="sym-108906"></a>

## FInstancedOverridablePropertyBag::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/StructUtils/OverridablePropertyBag.h, строка 65 · prototype

```
bool FInstancedOverridablePropertyBag::SerializeFromMismatchedTag(FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0107.md#sym-106297)

<a id="sym-108907"></a>

## FInstancedOverridablePropertyBag::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/StructUtils/OverridablePropertyBag.h, строка 66 · prototype

```
bool FInstancedOverridablePropertyBag::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0107.md#sym-106298)

<a id="sym-108908"></a>

## FInstancedOverridablePropertyBag::GetOverridenPropertyIDs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/StructUtils/OverridablePropertyBag.h, строка 76 · function

```
void FInstancedOverridablePropertyBag::GetOverridenPropertyIDs(ContainerType & OutPropertyIDs) const
```

AST · строки 76–84

```
78 Вызывает OutPropertyIDs.Reserve(OutPropertyIDs.Num() + OverridenPropertyIDs.Num())
80 Перебор — for (const FGuid& PropertyID : OverridenPropertyIDs)
82   Вызывает OutPropertyIDs.Add(PropertyID)
```

<a id="sym-108909"></a>

## UIsCameraRigTransitionCondition::OnTransitionMatches

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Transitions/DefaultTransitionConditions.h, строка 32 · prototype

```
bool UIsCameraRigTransitionCondition::OnTransitionMatches(const FCameraRigTransitionConditionMatchParams & Params) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106357)

Комментарий исходника

```
UCameraRigTransitionCondition interface.
```

<a id="sym-108910"></a>

## UGameplayTagTransitionCondition::OnTransitionMatches

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Transitions/GameplayTagTransitionConditions.h, строка 33 · prototype

```
bool UGameplayTagTransitionCondition::OnTransitionMatches(const FCameraRigTransitionConditionMatchParams & Params) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106358)

Комментарий исходника

```
UCameraRigTransitionCondition interface.
```

<a id="sym-108911"></a>

## UE::Cameras::TIIRValueInterpolator::TIIRValueInterpolator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/ValueInterpolators/IIRValueInterpolator.h, строка 49 · function

```
UE::Cameras::TIIRValueInterpolator::TIIRValueInterpolator(const UIIRValueInterpolator * InParameters)
```

AST · строки 49–53

```
50 Инициализирует — : TCameraValueInterpolator<ValueType>(nullptr) , Speed(InParameters->Speed) , bUseFixedStep(InParameters->bUseFixedStep)
53 Пустое тело функции.
```

<a id="sym-108912"></a>

## UE::Cameras::TIIRValueInterpolator::TIIRValueInterpolator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/ValueInterpolators/IIRValueInterpolator.h, строка 55 · function

```
UE::Cameras::TIIRValueInterpolator::TIIRValueInterpolator(float InSpeed,bool bInUseFixedStep)
```

AST · строки 55–59

```
56 Инициализирует — : TCameraValueInterpolator<ValueType>(nullptr) , Speed(InSpeed) , bUseFixedStep(bInUseFixedStep)
59 Пустое тело функции.
```

<a id="sym-108913"></a>

## UE::Cameras::TIIRValueInterpolator::OnReset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/ValueInterpolators/IIRValueInterpolator.h, строка 65 · function

```
void UE::Cameras::TIIRValueInterpolator::OnReset(ValueTypeParam OldCurrentValue,ValueTypeParam OldTargetValue)
```

AST · строки 65–70

```
67 Записывает в LastTargetValue значение this->TargetValue
69 Записывает в LastUpdateLeftoverTime значение 0.f
```

<a id="sym-108914"></a>

## UE::Cameras::TIIRValueInterpolator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/ValueInterpolators/IIRValueInterpolator.h, строка 72 · function

```
void UE::Cameras::TIIRValueInterpolator::OnRun(const FCameraValueInterpolationParams & Params,FCameraValueInterpolationResult & OutResult)
```

AST · строки 72–122

```
74 Если (bUseFixedStep)
76   Объявляет — float RemainingTime = Params.DeltaTime;
79   Если (bDoLeftoverRewind && (LastUpdateLeftoverTime > 0.f))
82     Обновляет RemainingTime операцией += с LastUpdateLeftoverTime
83     Записывает в this->CurrentValue значение ValueAfterLastFullStep
84     Записывает в LastUpdateLeftoverTime значение 0.f
88   Объявляет — ValueType LastToTargetValue(this->TargetValue - LastTargetValue);
89   Если (std::is_same_v<FRotator3d, ValueType>)
91     Записывает в LastToTargetValue значение LastToTargetValue.GetNormalized()
93   Объявляет — const ValueType EquilibriumStepRate = LastToTargetValue * (1.f / RemainingTime);
95   Объявляет — ValueType LerpedTargetValue = LastTargetValue;
97   Цикл с условием — while (RemainingTime > KINDA_SMALL_NUMBER)
99     Объявляет — const float StepTime = FMath::Min(MaxSubstepTime, RemainingTime);
101     Если (bDoLeftoverRewind && (StepTime < MaxSubstepTime))
105       Записывает в LastUpdateLeftoverTime значение StepTime
106       Записывает в ValueAfterLastFullStep значение this->CurrentValue
109     Обновляет LerpedTargetValue операцией += с EquilibriumStepRate * StepTime
110     Обновляет RemainingTime операцией -= с StepTime
112     Записывает в this->CurrentValue значение RunSubstep(LerpedTargetValue, StepTime)
115   Записывает в LastTargetValue значение this->TargetValue
117 Иначе
119   Записывает в this->CurrentValue значение RunSubstep(this->TargetValue, Params.DeltaTime)
120   Записывает в LastUpdateLeftoverTime значение 0.f
```

<a id="sym-108915"></a>

## UE::Cameras::TIIRValueInterpolator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/ValueInterpolators/IIRValueInterpolator.h, строка 124 · function

```
void UE::Cameras::TIIRValueInterpolator::OnSerialize(const FCameraValueInterpolatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 124–130

```
126 Операция — Ar << ValueAfterLastFullStep
127 Операция — Ar << LastTargetValue
128 Операция — Ar << LastUpdateLeftoverTime
129 Операция — Ar << bDoLeftoverRewind
```

<a id="sym-108916"></a>

## UE::Cameras::TIIRValueInterpolator::RunSubstep

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/ValueInterpolators/IIRValueInterpolator.h, строка 134 · function

```
ValueType UE::Cameras::TIIRValueInterpolator::RunSubstep(ValueType SubstepTargetValue,float SubstepDeltaTime)
```

AST · строки 134–137

```
136 Возвращает TIIRValueInterpolatorTraits<ValueType>::InterpTo(this->CurrentValue, SubstepTargetValue, SubstepDeltaTime, Speed)
```

<a id="sym-108917"></a>

## UE::Cameras::TIIRValueInterpolatorTraits::InterpTo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/ValueInterpolators/IIRValueInterpolator.h, строка 154 · function

```
double UE::Cameras::TIIRValueInterpolatorTraits::InterpTo(double CurrentValue,double TargetValue,float DeltaTime,double Speed)
```

Возвращает результат FMath::FInterpTo с аргументами CurrentValue, TargetValue, DeltaTime, Speed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает FMath::FInterpTo(CurrentValue, TargetValue, DeltaTime, Speed)
```

<a id="sym-108918"></a>

## UE::Cameras::TIIRValueInterpolatorTraits::InterpTo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/ValueInterpolators/IIRValueInterpolator.h, строка 163 · function

```
FVector2d UE::Cameras::TIIRValueInterpolatorTraits::InterpTo(FVector2d CurrentValue,FVector2d TargetValue,float DeltaTime,double Speed)
```

Возвращает результат FMath::Vector2DInterpTo с аргументами CurrentValue, TargetValue, DeltaTime, Speed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает FMath::Vector2DInterpTo(CurrentValue, TargetValue, DeltaTime, Speed)
```

<a id="sym-108919"></a>

## UE::Cameras::TIIRValueInterpolatorTraits::InterpTo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/ValueInterpolators/IIRValueInterpolator.h, строка 172 · function

```
FVector3d UE::Cameras::TIIRValueInterpolatorTraits::InterpTo(FVector3d CurrentValue,FVector3d TargetValue,float DeltaTime,double Speed)
```

Возвращает результат FMath::VInterpTo с аргументами CurrentValue, TargetValue, DeltaTime, Speed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает FMath::VInterpTo(CurrentValue, TargetValue, DeltaTime, Speed)
```

<a id="sym-108920"></a>

## UE::Cameras::TIIRValueInterpolatorTraits::InterpTo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/ValueInterpolators/IIRValueInterpolator.h, строка 181 · function

```
FRotator UE::Cameras::TIIRValueInterpolatorTraits::InterpTo(FRotator CurrentValue,FRotator TargetValue,float DeltaTime,double Speed)
```

Возвращает результат FMath::RInterpTo с аргументами CurrentValue, TargetValue, DeltaTime, Speed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает FMath::RInterpTo(CurrentValue, TargetValue, DeltaTime, Speed)
```

<a id="sym-108921"></a>

## UE::Cameras::TIIRValueInterpolatorTraits::InterpTo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/ValueInterpolators/IIRValueInterpolator.h, строка 190 · function

```
FQuat UE::Cameras::TIIRValueInterpolatorTraits::InterpTo(FQuat CurrentValue,FQuat TargetValue,float DeltaTime,double Speed)
```

Возвращает результат FMath::QInterpTo с аргументами CurrentValue, TargetValue, DeltaTime, Speed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает FMath::QInterpTo(CurrentValue, TargetValue, DeltaTime, Speed)
```

<a id="sym-108922"></a>

## UGameplayCameraActorFactory::UGameplayCameraActorFactory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/ActorFactories/GameplayCameraActorFactory.cpp, строка 13 · function

```
UGameplayCameraActorFactory::UGameplayCameraActorFactory(const FObjectInitializer & ObjInit)
```

AST · строки 13–18

```
14 Инициализирует — : Super(ObjInit)
16 Записывает в DisplayName значение LOCTEXT("DisplayName", "Gameplay Camera Actor")
17 Записывает в NewActorClass значение AGameplayCameraActor::StaticClass()
```

<a id="sym-108923"></a>

## UGameplayCameraActorFactory::SpawnActor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/ActorFactories/GameplayCameraActorFactory.cpp, строка 20 · function

```
AActor * UGameplayCameraActorFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

AST · строки 20–32

```
22 Объявляет — AGameplayCameraActor* NewActor = Cast<AGameplayCameraActor>(Super::SpawnActor(InAsset, InLevel, InTransform, InSpawnParams));
23 Если (NewActor)
25   Если (UCameraAsset* CameraAsset = Cast<UCameraAsset>(InAsset))
27     Объявляет — UGameplayCameraComponent* NewComponent = NewActor->GetCameraComponent();
28     Вызывает NewComponent->CameraReference.SetCameraAsset(CameraAsset)
31 Возвращает NewActor
```

<a id="sym-108924"></a>

## UGameplayCameraActorFactory::CanCreateActorFrom

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/ActorFactories/GameplayCameraActorFactory.cpp, строка 34 · function

```
bool UGameplayCameraActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 34–48

```
36 Если (Super::CanCreateActorFrom(AssetData, OutErrorMsg))
38   Возвращает true
41 Если (AssetData.IsValid() && AssetData.IsInstanceOf(UCameraAsset::StaticClass()))
43   Возвращает true
46 Записывает в OutErrorMsg значение LOCTEXT("NoCameraAsset", "A valid Gameplay Camera asset must be specified.")
47 Возвращает false
```

<a id="sym-108925"></a>

## UGameplayCameraActorFactory::GetAssetFromActorInstance

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/ActorFactories/GameplayCameraActorFactory.cpp, строка 50 · function

```
UObject * UGameplayCameraActorFactory::GetAssetFromActorInstance(AActor * ActorInstance)
```

AST · строки 50–57

```
52 Если (AGameplayCameraActor* CameraActor = Cast<AGameplayCameraActor>(ActorInstance))
54   Возвращает CameraActor->GetCameraComponent()->CameraReference.GetCameraAsset()
56 Возвращает nullptr
```

<a id="sym-108926"></a>

## UGameplayCameraActorFactory::UGameplayCameraActorFactory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/ActorFactories/GameplayCameraActorFactory.h, строка 17 · prototype

```
UGameplayCameraActorFactory::UGameplayCameraActorFactory(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0109.md#sym-108922)

<a id="sym-108927"></a>

## UGameplayCameraActorFactory::SpawnActor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/ActorFactories/GameplayCameraActorFactory.h, строка 22 · prototype

```
AActor * UGameplayCameraActorFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

[Разбор связанной реализации](symbols-0109.md#sym-108923)

Комментарий исходника

```
UActorFactory interface.
```

<a id="sym-108928"></a>

## UGameplayCameraActorFactory::CanCreateActorFrom

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/ActorFactories/GameplayCameraActorFactory.h, строка 23 · prototype

```
bool UGameplayCameraActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0109.md#sym-108924)

<a id="sym-108929"></a>

## UGameplayCameraActorFactory::GetAssetFromActorInstance

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/ActorFactories/GameplayCameraActorFactory.h, строка 24 · prototype

```
UObject * UGameplayCameraActorFactory::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-0109.md#sym-108925)

<a id="sym-108930"></a>

## UGameplayCameraRigActorFactory::UGameplayCameraRigActorFactory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/ActorFactories/GameplayCameraRigActorFactory.cpp, строка 13 · function

```
UGameplayCameraRigActorFactory::UGameplayCameraRigActorFactory(const FObjectInitializer & ObjInit)
```

AST · строки 13–18

```
14 Инициализирует — : Super(ObjInit)
16 Записывает в DisplayName значение LOCTEXT("DisplayName", "Gameplay Camera Rig Actor")
17 Записывает в NewActorClass значение AGameplayCameraRigActor::StaticClass()
```

<a id="sym-108931"></a>

## UGameplayCameraRigActorFactory::SpawnActor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/ActorFactories/GameplayCameraRigActorFactory.cpp, строка 20 · function

```
AActor * UGameplayCameraRigActorFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

AST · строки 20–32

```
22 Объявляет — AGameplayCameraRigActor* NewActor = Cast<AGameplayCameraRigActor>(Super::SpawnActor(InAsset, InLevel, InTransform, InSpawnParams));
23 Если (NewActor)
25   Если (UCameraRigAsset* CameraRig = Cast<UCameraRigAsset>(InAsset))
27     Объявляет — UGameplayCameraRigComponent* NewComponent = NewActor->GetCameraRigComponent();
28     Вызывает NewComponent->CameraRigReference.SetCameraRig(CameraRig)
31 Возвращает NewActor
```

<a id="sym-108932"></a>

## UGameplayCameraRigActorFactory::CanCreateActorFrom

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/ActorFactories/GameplayCameraRigActorFactory.cpp, строка 34 · function

```
bool UGameplayCameraRigActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 34–48

```
36 Если (Super::CanCreateActorFrom(AssetData, OutErrorMsg))
38   Возвращает true
41 Если (AssetData.IsValid() && AssetData.IsInstanceOf(UCameraRigAsset::StaticClass()))
43   Возвращает true
46 Записывает в OutErrorMsg значение LOCTEXT("NoCameraRigAsset", "A valid Gameplay Camera Rig asset must be specified.")
47 Возвращает false
```

<a id="sym-108933"></a>

## UGameplayCameraRigActorFactory::GetAssetFromActorInstance

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/ActorFactories/GameplayCameraRigActorFactory.cpp, строка 50 · function

```
UObject * UGameplayCameraRigActorFactory::GetAssetFromActorInstance(AActor * ActorInstance)
```

AST · строки 50–57

```
52 Если (AGameplayCameraRigActor* CameraRigActor = Cast<AGameplayCameraRigActor>(ActorInstance))
54   Возвращает CameraRigActor->GetCameraRigComponent()->CameraRigReference.GetCameraRig()
56 Возвращает nullptr
```

<a id="sym-108934"></a>

## UGameplayCameraRigActorFactory::UGameplayCameraRigActorFactory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/ActorFactories/GameplayCameraRigActorFactory.h, строка 17 · prototype

```
UGameplayCameraRigActorFactory::UGameplayCameraRigActorFactory(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0109.md#sym-108930)

<a id="sym-108935"></a>

## UGameplayCameraRigActorFactory::SpawnActor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/ActorFactories/GameplayCameraRigActorFactory.h, строка 22 · prototype

```
AActor * UGameplayCameraRigActorFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

[Разбор связанной реализации](symbols-0109.md#sym-108931)

Комментарий исходника

```
UActorFactory interface.
```

<a id="sym-108936"></a>

## UGameplayCameraRigActorFactory::CanCreateActorFrom

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/ActorFactories/GameplayCameraRigActorFactory.h, строка 23 · prototype

```
bool UGameplayCameraRigActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0109.md#sym-108932)

<a id="sym-108937"></a>

## UGameplayCameraRigActorFactory::GetAssetFromActorInstance

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/ActorFactories/GameplayCameraRigActorFactory.h, строка 24 · prototype

```
UObject * UGameplayCameraRigActorFactory::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-0109.md#sym-108933)

<a id="sym-108938"></a>

## UAssetDefinition_CameraAsset::GetAssetDisplayName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraAsset.cpp, строка 15 · function

```
FText UAssetDefinition_CameraAsset::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetDisplayName", "Camera Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает LOCTEXT("AssetDisplayName", "Camera Asset")
```

<a id="sym-108939"></a>

## UAssetDefinition_CameraAsset::GetAssetColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraAsset.cpp, строка 20 · function

```
FLinearColor UAssetDefinition_CameraAsset::GetAssetColor() const
```

AST · строки 20–23

```
22 Возвращает FLinearColor(FColor(200, 80, 80))
```

<a id="sym-108940"></a>

## UAssetDefinition_CameraAsset::GetAssetClass

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraAsset.cpp, строка 25 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CameraAsset::GetAssetClass() const
```

Возвращает результат UCameraAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает UCameraAsset::StaticClass()
```

<a id="sym-108941"></a>

## UAssetDefinition_CameraAsset::GetAssetCategories

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraAsset.cpp, строка 30 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CameraAsset::GetAssetCategories() const
```

AST · строки 30–34

```
32 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Gameplay, LOCTEXT("CameraAsset_SubMenu", "Camera"), ECategoryMenuType::Section) };
33 Возвращает Categories
```

<a id="sym-108942"></a>

## UAssetDefinition_CameraAsset::GetAssetOpenSupport

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraAsset.cpp, строка 36 · function

```
FAssetOpenSupport UAssetDefinition_CameraAsset::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

Возвращает результат FAssetOpenSupport с аргументами  OpenSupportArgs.OpenMethod, OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit, EToolkitMode::Standalone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–42

```
38 Возвращает FAssetOpenSupport( OpenSupportArgs.OpenMethod, OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit, EToolkitMode::Standalone)
```

<a id="sym-108943"></a>

## UAssetDefinition_CameraAsset::OpenAssets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraAsset.cpp, строка 44 · function

```
EAssetCommandResult UAssetDefinition_CameraAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 44–53

```
46 Объявляет — IGameplayCamerasEditorModule& GameplayCamerasEditorModule = FModuleManager::LoadModuleChecked<IGameplayCamerasEditorModule>("GameplayCamerasEditor");
47 Перебор — for (UCameraAsset* CameraAsset : OpenArgs.LoadObjects<UCameraAsset>())
49   Вызывает GameplayCamerasEditorModule.CreateCameraAssetEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, CameraAsset)
52 Возвращает EAssetCommandResult::Handled
```

<a id="sym-108944"></a>

## UAssetDefinition_CameraAsset::GetAssetDisplayName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraAsset.h, строка 18 · prototype

```
FText UAssetDefinition_CameraAsset::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0109.md#sym-108938)

Комментарий исходника

```
UAssetDefinition interface
```

<a id="sym-108945"></a>

## UAssetDefinition_CameraAsset::GetAssetColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraAsset.h, строка 19 · prototype

```
FLinearColor UAssetDefinition_CameraAsset::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0109.md#sym-108939)

<a id="sym-108946"></a>

## UAssetDefinition_CameraAsset::GetAssetClass

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraAsset.h, строка 20 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_CameraAsset::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0109.md#sym-108940)

<a id="sym-108947"></a>

## UAssetDefinition_CameraAsset::GetAssetCategories

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraAsset.h, строка 21 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CameraAsset::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0109.md#sym-108941)

<a id="sym-108948"></a>

## UAssetDefinition_CameraAsset::GetAssetOpenSupport

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraAsset.h, строка 22 · prototype

```
FAssetOpenSupport UAssetDefinition_CameraAsset::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0109.md#sym-108942)

<a id="sym-108949"></a>

## UAssetDefinition_CameraAsset::OpenAssets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraAsset.h, строка 23 · prototype

```
EAssetCommandResult UAssetDefinition_CameraAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0109.md#sym-108943)

<a id="sym-108950"></a>

## UAssetDefinition_CameraRigAsset::GetAssetDisplayName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigAsset.cpp, строка 14 · function

```
FText UAssetDefinition_CameraRigAsset::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "CameraRigAsset_DisplayName", "Camera Rig Prefab". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает LOCTEXT("CameraRigAsset_DisplayName", "Camera Rig Prefab")
```

<a id="sym-108951"></a>

## UAssetDefinition_CameraRigAsset::GetAssetColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigAsset.cpp, строка 19 · function

```
FLinearColor UAssetDefinition_CameraRigAsset::GetAssetColor() const
```

AST · строки 19–22

```
21 Возвращает FLinearColor(FColor(200, 80, 80))
```

<a id="sym-108952"></a>

## UAssetDefinition_CameraRigAsset::GetAssetClass

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigAsset.cpp, строка 24 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CameraRigAsset::GetAssetClass() const
```

Возвращает результат UCameraRigAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает UCameraRigAsset::StaticClass()
```

<a id="sym-108953"></a>

## UAssetDefinition_CameraRigAsset::GetAssetCategories

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigAsset.cpp, строка 29 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CameraRigAsset::GetAssetCategories() const
```

AST · строки 29–33

```
31 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Gameplay, LOCTEXT("CameraRigAsset_SubMenu", "Camera"), ECategoryMenuType::Section) };
32 Возвращает Categories
```

<a id="sym-108954"></a>

## UAssetDefinition_CameraRigAsset::GetAssetOpenSupport

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigAsset.cpp, строка 35 · function

```
FAssetOpenSupport UAssetDefinition_CameraRigAsset::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

Возвращает результат FAssetOpenSupport с аргументами  OpenSupportArgs.OpenMethod, OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit, EToolkitMode::Standalone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–41

```
37 Возвращает FAssetOpenSupport( OpenSupportArgs.OpenMethod, OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit, EToolkitMode::Standalone)
```

<a id="sym-108955"></a>

## UAssetDefinition_CameraRigAsset::OpenAssets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigAsset.cpp, строка 43 · function

```
EAssetCommandResult UAssetDefinition_CameraRigAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 43–52

```
45 Объявляет — IGameplayCamerasEditorModule& GameplayCamerasEditorModule = FModuleManager::LoadModuleChecked<IGameplayCamerasEditorModule>("GameplayCamerasEditor");
46 Перебор — for (UCameraRigAsset* CameraRig : OpenArgs.LoadObjects<UCameraRigAsset>())
48   Вызывает GameplayCamerasEditorModule.CreateCameraRigEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, CameraRig)
51 Возвращает EAssetCommandResult::Handled
```

<a id="sym-108956"></a>

## UAssetDefinition_CameraRigAsset::GetAssetDisplayName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigAsset.h, строка 18 · prototype

```
FText UAssetDefinition_CameraRigAsset::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0109.md#sym-108950)

Комментарий исходника

```
UAssetDefinition interface
```

<a id="sym-108957"></a>

## UAssetDefinition_CameraRigAsset::GetAssetColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigAsset.h, строка 19 · prototype

```
FLinearColor UAssetDefinition_CameraRigAsset::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0109.md#sym-108951)

<a id="sym-108958"></a>

## UAssetDefinition_CameraRigAsset::GetAssetClass

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigAsset.h, строка 20 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_CameraRigAsset::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0109.md#sym-108952)

<a id="sym-108959"></a>

## UAssetDefinition_CameraRigAsset::GetAssetCategories

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigAsset.h, строка 21 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CameraRigAsset::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0109.md#sym-108953)

<a id="sym-108960"></a>

## UAssetDefinition_CameraRigAsset::GetAssetOpenSupport

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigAsset.h, строка 22 · prototype

```
FAssetOpenSupport UAssetDefinition_CameraRigAsset::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0109.md#sym-108954)

<a id="sym-108961"></a>

## UAssetDefinition_CameraRigAsset::OpenAssets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigAsset.h, строка 23 · prototype

```
EAssetCommandResult UAssetDefinition_CameraRigAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0109.md#sym-108955)

<a id="sym-108962"></a>

## UAssetDefinition_CameraRigProxyAsset::GetAssetDisplayName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigProxyAsset.cpp, строка 13 · function

```
FText UAssetDefinition_CameraRigProxyAsset::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetDisplayName", "Camera Rig Proxy". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("AssetDisplayName", "Camera Rig Proxy")
```

<a id="sym-108963"></a>

## UAssetDefinition_CameraRigProxyAsset::GetAssetColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigProxyAsset.cpp, строка 18 · function

```
FLinearColor UAssetDefinition_CameraRigProxyAsset::GetAssetColor() const
```

AST · строки 18–21

```
20 Возвращает FLinearColor(FColor(200, 80, 80))
```

<a id="sym-108964"></a>

## UAssetDefinition_CameraRigProxyAsset::GetAssetClass

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigProxyAsset.cpp, строка 23 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CameraRigProxyAsset::GetAssetClass() const
```

Возвращает результат UCameraRigProxyAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает UCameraRigProxyAsset::StaticClass()
```

<a id="sym-108965"></a>

## UAssetDefinition_CameraRigProxyAsset::GetAssetCategories

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigProxyAsset.cpp, строка 28 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CameraRigProxyAsset::GetAssetCategories() const
```

AST · строки 28–32

```
30 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Gameplay, LOCTEXT("CameraRigProxyAsset_SubMenu", "Camera"), ECategoryMenuType::Section) };
31 Возвращает Categories
```

<a id="sym-108966"></a>

## UAssetDefinition_CameraRigProxyAsset::GetAssetOpenSupport

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigProxyAsset.cpp, строка 34 · function

```
FAssetOpenSupport UAssetDefinition_CameraRigProxyAsset::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

Возвращает результат FAssetOpenSupport с аргументами  OpenSupportArgs.OpenMethod, OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit, EToolkitMode::Standalone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–40

```
36 Возвращает FAssetOpenSupport( OpenSupportArgs.OpenMethod, OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit, EToolkitMode::Standalone)
```

<a id="sym-108967"></a>

## UAssetDefinition_CameraRigProxyAsset::OpenAssets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigProxyAsset.cpp, строка 42 · function

```
EAssetCommandResult UAssetDefinition_CameraRigProxyAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 42–50

```
44 Объявляет — IGameplayCamerasEditorModule& GameplayCamerasEditorModule = FModuleManager::LoadModuleChecked<IGameplayCamerasEditorModule>("GameplayCamerasEditor");
45 Перебор — for (UCameraRigProxyAsset* CameraRigProxyAsset : OpenArgs.LoadObjects<UCameraRigProxyAsset>())
47   Вызывает GameplayCamerasEditorModule.CreateCameraRigProxyEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, CameraRigProxyAsset)
49 Возвращает EAssetCommandResult::Handled
```

<a id="sym-108968"></a>

## UAssetDefinition_CameraRigProxyAsset::GetAssetDisplayName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigProxyAsset.h, строка 18 · prototype

```
FText UAssetDefinition_CameraRigProxyAsset::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0109.md#sym-108962)

Комментарий исходника

```
UAssetDefinition interface
```

<a id="sym-108969"></a>

## UAssetDefinition_CameraRigProxyAsset::GetAssetColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigProxyAsset.h, строка 19 · prototype

```
FLinearColor UAssetDefinition_CameraRigProxyAsset::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0109.md#sym-108963)

<a id="sym-108970"></a>

## UAssetDefinition_CameraRigProxyAsset::GetAssetClass

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigProxyAsset.h, строка 20 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_CameraRigProxyAsset::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0109.md#sym-108964)

<a id="sym-108971"></a>

## UAssetDefinition_CameraRigProxyAsset::GetAssetCategories

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigProxyAsset.h, строка 21 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CameraRigProxyAsset::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0109.md#sym-108965)

<a id="sym-108972"></a>

## UAssetDefinition_CameraRigProxyAsset::GetAssetOpenSupport

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigProxyAsset.h, строка 22 · prototype

```
FAssetOpenSupport UAssetDefinition_CameraRigProxyAsset::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0109.md#sym-108966)

<a id="sym-108973"></a>

## UAssetDefinition_CameraRigProxyAsset::OpenAssets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraRigProxyAsset.h, строка 23 · prototype

```
EAssetCommandResult UAssetDefinition_CameraRigProxyAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0109.md#sym-108967)

<a id="sym-108974"></a>

## UAssetDefinition_CameraShakeAsset::GetAssetDisplayName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraShakeAsset.cpp, строка 14 · function

```
FText UAssetDefinition_CameraShakeAsset::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetDisplayName", "Camera Shake". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает LOCTEXT("AssetDisplayName", "Camera Shake")
```

<a id="sym-108975"></a>

## UAssetDefinition_CameraShakeAsset::GetAssetColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraShakeAsset.cpp, строка 19 · function

```
FLinearColor UAssetDefinition_CameraShakeAsset::GetAssetColor() const
```

AST · строки 19–22

```
21 Возвращает FLinearColor(FColor(200, 80, 80))
```

<a id="sym-108976"></a>

## UAssetDefinition_CameraShakeAsset::GetAssetClass

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraShakeAsset.cpp, строка 24 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CameraShakeAsset::GetAssetClass() const
```

Возвращает результат UCameraShakeAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает UCameraShakeAsset::StaticClass()
```

<a id="sym-108977"></a>

## UAssetDefinition_CameraShakeAsset::GetAssetCategories

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraShakeAsset.cpp, строка 29 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CameraShakeAsset::GetAssetCategories() const
```

AST · строки 29–33

```
31 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Gameplay, LOCTEXT("CameraAsset_SubMenu", "Camera"), ECategoryMenuType::Section) };
32 Возвращает Categories
```

<a id="sym-108978"></a>

## UAssetDefinition_CameraShakeAsset::GetAssetOpenSupport

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraShakeAsset.cpp, строка 35 · function

```
FAssetOpenSupport UAssetDefinition_CameraShakeAsset::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

Возвращает результат FAssetOpenSupport с аргументами  OpenSupportArgs.OpenMethod, OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit, EToolkitMode::Standalone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–41

```
37 Возвращает FAssetOpenSupport( OpenSupportArgs.OpenMethod, OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit, EToolkitMode::Standalone)
```

<a id="sym-108979"></a>

## UAssetDefinition_CameraShakeAsset::OpenAssets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraShakeAsset.cpp, строка 43 · function

```
EAssetCommandResult UAssetDefinition_CameraShakeAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 43–52

```
45 Объявляет — IGameplayCamerasEditorModule& GameplayCamerasEditorModule = FModuleManager::LoadModuleChecked<IGameplayCamerasEditorModule>("GameplayCamerasEditor");
46 Перебор — for (UCameraShakeAsset* CameraShake : OpenArgs.LoadObjects<UCameraShakeAsset>())
48   Вызывает GameplayCamerasEditorModule.CreateCameraShakeEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, CameraShake)
51 Возвращает EAssetCommandResult::Handled
```

<a id="sym-108980"></a>

## UAssetDefinition_CameraShakeAsset::GetAssetDisplayName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraShakeAsset.h, строка 18 · prototype

```
FText UAssetDefinition_CameraShakeAsset::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0109.md#sym-108974)

Комментарий исходника

```
UAssetDefinition interface
```

<a id="sym-108981"></a>

## UAssetDefinition_CameraShakeAsset::GetAssetColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraShakeAsset.h, строка 19 · prototype

```
FLinearColor UAssetDefinition_CameraShakeAsset::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0109.md#sym-108975)

<a id="sym-108982"></a>

## UAssetDefinition_CameraShakeAsset::GetAssetClass

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraShakeAsset.h, строка 20 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_CameraShakeAsset::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0109.md#sym-108976)

<a id="sym-108983"></a>

## UAssetDefinition_CameraShakeAsset::GetAssetCategories

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraShakeAsset.h, строка 21 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CameraShakeAsset::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0109.md#sym-108977)

<a id="sym-108984"></a>

## UAssetDefinition_CameraShakeAsset::GetAssetOpenSupport

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraShakeAsset.h, строка 22 · prototype

```
FAssetOpenSupport UAssetDefinition_CameraShakeAsset::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0109.md#sym-108978)

<a id="sym-108985"></a>

## UAssetDefinition_CameraShakeAsset::OpenAssets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraShakeAsset.h, строка 23 · prototype

```
EAssetCommandResult UAssetDefinition_CameraShakeAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0109.md#sym-108979)

<a id="sym-108986"></a>

## UAssetDefinition_CameraVariableCollection::StaticMenuCategories

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraVariableCollection.cpp, строка 14 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CameraVariableCollection::StaticMenuCategories()
```

AST · строки 14–18

```
16 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Gameplay, LOCTEXT("CameraVariableCollection_SubMenu", "Camera"), ECategoryMenuType::Section) };
17 Возвращает Categories
```

<a id="sym-108987"></a>

## UAssetDefinition_CameraVariableCollection::GetAssetDisplayName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraVariableCollection.cpp, строка 20 · function

```
FText UAssetDefinition_CameraVariableCollection::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetDisplayName", "Camera Variable Collection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает LOCTEXT("AssetDisplayName", "Camera Variable Collection")
```

<a id="sym-108988"></a>

## UAssetDefinition_CameraVariableCollection::GetAssetColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraVariableCollection.cpp, строка 25 · function

```
FLinearColor UAssetDefinition_CameraVariableCollection::GetAssetColor() const
```

AST · строки 25–28

```
27 Возвращает FLinearColor(FColor(200, 80, 80))
```

<a id="sym-108989"></a>

## UAssetDefinition_CameraVariableCollection::GetAssetClass

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraVariableCollection.cpp, строка 30 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CameraVariableCollection::GetAssetClass() const
```

Возвращает результат UCameraVariableCollection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает UCameraVariableCollection::StaticClass()
```

<a id="sym-108990"></a>

## UAssetDefinition_CameraVariableCollection::GetAssetCategories

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraVariableCollection.cpp, строка 35 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CameraVariableCollection::GetAssetCategories() const
```

Возвращает результат StaticMenuCategories без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает StaticMenuCategories()
```

<a id="sym-108991"></a>

## UAssetDefinition_CameraVariableCollection::GetAssetOpenSupport

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraVariableCollection.cpp, строка 40 · function

```
FAssetOpenSupport UAssetDefinition_CameraVariableCollection::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

Возвращает результат FAssetOpenSupport с аргументами  OpenSupportArgs.OpenMethod, OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit, EToolkitMode::Standalone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–46

```
42 Возвращает FAssetOpenSupport( OpenSupportArgs.OpenMethod, OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit, EToolkitMode::Standalone)
```

<a id="sym-108992"></a>

## UAssetDefinition_CameraVariableCollection::OpenAssets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraVariableCollection.cpp, строка 48 · function

```
EAssetCommandResult UAssetDefinition_CameraVariableCollection::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 48–57

```
50 Объявляет — IGameplayCamerasEditorModule& GameplayCamerasEditorModule = FModuleManager::LoadModuleChecked<IGameplayCamerasEditorModule>("GameplayCamerasEditor");
51 Перебор — for (UCameraVariableCollection* VariableCollection : OpenArgs.LoadObjects<UCameraVariableCollection>())
53   Вызывает GameplayCamerasEditorModule.CreateCameraVariableCollectionEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, VariableCollection)
56 Возвращает EAssetCommandResult::Handled
```

<a id="sym-108993"></a>

## UAssetDefinition_CameraVariableCollection::StaticMenuCategories

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraVariableCollection.h, строка 16 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CameraVariableCollection::StaticMenuCategories()
```

[Разбор связанной реализации](symbols-0109.md#sym-108986)

<a id="sym-108994"></a>

## UAssetDefinition_CameraVariableCollection::GetAssetDisplayName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraVariableCollection.h, строка 19 · prototype

```
FText UAssetDefinition_CameraVariableCollection::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0109.md#sym-108987)

Комментарий исходника

```
UAssetDefinition interface
```

<a id="sym-108995"></a>

## UAssetDefinition_CameraVariableCollection::GetAssetColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraVariableCollection.h, строка 20 · prototype

```
FLinearColor UAssetDefinition_CameraVariableCollection::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0109.md#sym-108988)

<a id="sym-108996"></a>

## UAssetDefinition_CameraVariableCollection::GetAssetClass

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraVariableCollection.h, строка 21 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_CameraVariableCollection::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0109.md#sym-108989)

<a id="sym-108997"></a>

## UAssetDefinition_CameraVariableCollection::GetAssetCategories

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraVariableCollection.h, строка 22 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CameraVariableCollection::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0109.md#sym-108990)

<a id="sym-108998"></a>

## UAssetDefinition_CameraVariableCollection::GetAssetOpenSupport

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraVariableCollection.h, строка 23 · prototype

```
FAssetOpenSupport UAssetDefinition_CameraVariableCollection::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0109.md#sym-108991)

<a id="sym-108999"></a>

## UAssetDefinition_CameraVariableCollection::OpenAssets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/AssetDefinition_CameraVariableCollection.h, строка 24 · prototype

```
EAssetCommandResult UAssetDefinition_CameraVariableCollection::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0109.md#sym-108992)

<a id="sym-109000"></a>

## UCameraAssetEditor::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/CameraAssetEditor.cpp, строка 11 · function

```
void UCameraAssetEditor::Initialize(TObjectPtr<UCameraAsset> InCameraAsset)
```

AST · строки 11–16

```
13 Записывает в CameraAsset значение InCameraAsset
15 Вызывает Super::Initialize()
```

