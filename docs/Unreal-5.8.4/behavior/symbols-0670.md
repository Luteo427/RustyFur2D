# Записи 669001–670000

[По модулям](README.md) · [Предыдущий том](symbols-0669.md) · [Следующий том](symbols-0671.md)

<a id="sym-669001"></a>

## UProjectToTargetToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ProjectToTargetTool.h, строка 19 · prototype

```
UE_API bool UProjectToTargetToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667479)

<a id="sym-669002"></a>

## UProjectToTargetToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ProjectToTargetTool.h, строка 20 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UProjectToTargetToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667480)

<a id="sym-669003"></a>

## UProjectToTargetToolProperties::UProjectToTargetToolProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ProjectToTargetTool.h, строка 60 · function

```
UProjectToTargetToolProperties::UProjectToTargetToolProperties()
```

AST · строки 60–65

```
61 Инициализирует — : URemeshMeshToolProperties()
63 Записывает в bPreserveSharpEdges значение false
64 Записывает в RemeshType значение ERemeshType::NormalFlow
```

<a id="sym-669004"></a>

## UProjectToTargetTool::UProjectToTargetTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ProjectToTargetTool.h, строка 79 · function

```
UProjectToTargetTool::UProjectToTargetTool(const FObjectInitializer & ObjectInitializer)
```

AST · строки 79–81

```
79 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<UProjectToTargetToolProperties>(TEXT("RemeshProperties")))
81 Пустое тело функции.
```

<a id="sym-669005"></a>

## UProjectToTargetTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ProjectToTargetTool.h, строка 83 · prototype

```
UE_API void UProjectToTargetTool::Setup()
```

[Разбор связанной реализации](symbols-0668.md#sym-667481)

<a id="sym-669006"></a>

## UProjectToTargetTool::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ProjectToTargetTool.h, строка 85 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UProjectToTargetTool::MakeNewOperator()
```

Реализация для этой записи пока не установлена.

<a id="sym-669007"></a>

## UNewMeshMaterialProperties::UNewMeshMaterialProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshMaterialProperties.h, строка 24 · prototype

```
UE_API UNewMeshMaterialProperties::UNewMeshMaterialProperties()
```

[Разбор связанной реализации](symbols-0668.md#sym-667483)

<a id="sym-669008"></a>

## UExistingMeshMaterialProperties::GetUVChannelNamesFunc

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshMaterialProperties.h, строка 93 · prototype

```
UE_API const TArray<FString> & UExistingMeshMaterialProperties::GetUVChannelNamesFunc() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667484)

<a id="sym-669009"></a>

## UExistingMeshMaterialProperties::RestoreProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshMaterialProperties.h, строка 99 · prototype

```
UE_API void UExistingMeshMaterialProperties::RestoreProperties(UInteractiveTool * RestoreToTool,const FString & CacheIdentifier=TEXT (""))
```

[Разбор связанной реализации](symbols-0668.md#sym-667485)

Комментарий исходника

```
Needs custom restore in order to call setup
```

<a id="sym-669010"></a>

## UExistingMeshMaterialProperties::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshMaterialProperties.h, строка 101 · prototype

```
UE_API void UExistingMeshMaterialProperties::Setup()
```

[Разбор связанной реализации](symbols-0668.md#sym-667486)

<a id="sym-669011"></a>

## UExistingMeshMaterialProperties::UpdateMaterials

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshMaterialProperties.h, строка 103 · prototype

```
UE_API void UExistingMeshMaterialProperties::UpdateMaterials()
```

[Разбор связанной реализации](symbols-0668.md#sym-667487)

<a id="sym-669012"></a>

## UExistingMeshMaterialProperties::GetActiveOverrideMaterial

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshMaterialProperties.h, строка 104 · prototype

```
UE_API UMaterialInterface * UExistingMeshMaterialProperties::GetActiveOverrideMaterial() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667488)

<a id="sym-669013"></a>

## UExistingMeshMaterialProperties::UpdateUVChannels

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshMaterialProperties.h, строка 106 · prototype

```
UE_API void UExistingMeshMaterialProperties::UpdateUVChannels(int32 UVChannelIndex,const TArray<FString> & UVChannelNames,bool bUpdateSelection=true)
```

[Разбор связанной реализации](symbols-0668.md#sym-667489)

<a id="sym-669014"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshSculptLayerProperties.h, строка 10 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-669015"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshSculptLayerProperties.h, строка 11 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMeshSculptLayers)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-669016"></a>

## UMeshSculptLayerProperties::AddLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshSculptLayerProperties.h, строка 33 · prototype

```
void UMeshSculptLayerProperties::AddLayer()
```

[Разбор связанной реализации](symbols-0668.md#sym-667501)

Комментарий исходника

```
Add a sculpt layer
```

<a id="sym-669017"></a>

## UMeshSculptLayerProperties::RemoveLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshSculptLayerProperties.h, строка 36 · prototype

```
bool UMeshSculptLayerProperties::RemoveLayer()
```

[Разбор связанной реализации](symbols-0668.md#sym-667503)

Комментарий исходника

```
Remove the active sculpt layer
```

<a id="sym-669018"></a>

## UMeshSculptLayerProperties::RemoveLayerAtIndex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshSculptLayerProperties.h, строка 40 · prototype

```
bool UMeshSculptLayerProperties::RemoveLayerAtIndex(const int32 IndexOfLayerToRemove)
```

[Разбор связанной реализации](symbols-0668.md#sym-667505)

Комментарий исходника

```
Remove the sculpt layer at the provided index
```

<a id="sym-669019"></a>

## UMeshSculptLayerProperties::GetLayerName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshSculptLayerProperties.h, строка 44 · prototype

```
FName UMeshSculptLayerProperties::GetLayerName(const int32 InIndex)
```

[Разбор связанной реализации](symbols-0668.md#sym-667507)

Комментарий исходника

```
Return the name of the sculpt layer at the provided index
```

<a id="sym-669020"></a>

## UMeshSculptLayerProperties::SetLayerName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshSculptLayerProperties.h, строка 48 · prototype

```
void UMeshSculptLayerProperties::SetLayerName(const int32 InIndex,const FName InLayerName)
```

[Разбор связанной реализации](symbols-0668.md#sym-667511)

Комментарий исходника

```
Set the name of the layer at the provided index to the provided name
```

<a id="sym-669021"></a>

## UMeshSculptLayerProperties::MoveLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshSculptLayerProperties.h, строка 52 · prototype

```
void UMeshSculptLayerProperties::MoveLayer(const int32 InInitIndex,int32 InTargetIndex)
```

[Разбор связанной реализации](symbols-0668.md#sym-667513)

Комментарий исходника

```
Move the layer at the first provided index to the location provided by the second index
```

<a id="sym-669022"></a>

## UMeshSculptLayerProperties::SetActiveLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshSculptLayerProperties.h, строка 56 · prototype

```
void UMeshSculptLayerProperties::SetActiveLayer(const int32 InIndex)
```

[Разбор связанной реализации](symbols-0668.md#sym-667515)

Комментарий исходника

```
Sets the currently active sculpt layer to be the one at the provided index
```

<a id="sym-669023"></a>

## UMeshSculptLayerProperties::SetLayerWeight

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshSculptLayerProperties.h, строка 60 · prototype

```
void UMeshSculptLayerProperties::SetLayerWeight(const int32 InIndex,double InWeight,const uint32 ChangeType)
```

Комментарий исходника

```
Sets the weight of the layer at the provided index to the provided weight
```

<a id="sym-669024"></a>

## UMeshSculptLayerProperties::Init

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshSculptLayerProperties.h, строка 62 · prototype

```
void UMeshSculptLayerProperties::Init(IModelingToolExternalDynamicMeshUpdateAPI * InTool,int32 InNumLockedBaseLayers)
```

[Разбор связанной реализации](symbols-0668.md#sym-667491)

<a id="sym-669025"></a>

## UMeshSculptLayerProperties::RefreshFromMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshSculptLayerProperties.h, строка 65 · prototype

```
void UMeshSculptLayerProperties::RefreshFromMesh()
```

[Разбор связанной реализации](symbols-0668.md#sym-667509)

Комментарий исходника

```
Refresh properties from current mesh data
```

<a id="sym-669026"></a>

## UMeshSculptLayerProperties::PostEditChangeProperty

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshSculptLayerProperties.h, строка 68 · prototype

```
void UMeshSculptLayerProperties::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0668.md#sym-667499)

<a id="sym-669027"></a>

## UMeshSculptLayerProperties::GetNumLockedBaseLayers

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshSculptLayerProperties.h, строка 71 · function

```
int32 UMeshSculptLayerProperties::GetNumLockedBaseLayers() const
```

AST · строки 71–71

```
71 Возвращает NumLockedBaseLayers
```

<a id="sym-669028"></a>

## UMeshSculptLayerProperties::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshSculptLayerProperties.h, строка 74 · prototype

```
UMeshSculptLayerProperties::DECLARE_MULTICAST_DELEGATE(OnMeshLayersPropertiesPanelRequestRebuild)
```

Явное объявление · строки 74–74

```
Объявляет многоадресный делегат. Аргументы объявления — (OnMeshLayersPropertiesPanelRequestRebuild). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-669029"></a>

## UMeshSculptLayerProperties::SetLayerWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshSculptLayerProperties.h, строка 88 · prototype

```
void UMeshSculptLayerProperties::SetLayerWeights(FDynamicMeshSculptLayers * SculptLayers) const
```

Комментарий исходника

```
Helper to set sculpt layers from the current LayerWeights property (accounting for the NumLockedBaseLayers)
```

<a id="sym-669030"></a>

## UMeshSculptLayerProperties::UpdateSettingsFromMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshSculptLayerProperties.h, строка 91 · prototype

```
void UMeshSculptLayerProperties::UpdateSettingsFromMesh(const FDynamicMeshSculptLayers * SculptLayers)
```

Комментарий исходника

```
Update the ActiveLayer and LayerWeights settings from the current sculpt layers
```

<a id="sym-669031"></a>

## UMeshSculptLayerProperties::EditSculptLayers

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshSculptLayerProperties.h, строка 96 · prototype

```
void UMeshSculptLayerProperties::EditSculptLayers(TFunctionRef<void (UE::Geometry::FDynamicMesh3 & Mesh,UE::Geometry::FDynamicMeshSculptLayers * SculptLayers)> EditFn,bool bEmitChange)
```

[Разбор связанной реализации](symbols-0668.md#sym-667497)

Комментарий исходника

```
Helper to apply edits to the current sculpt layers if possible, with associated book keeping
@param EditFn The edit to apply if possible
@param bEmitChange Whether to emit a change object along with the edit
```

<a id="sym-669032"></a>

## UMeshSculptLayerProperties::ReadSculptLayers

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshSculptLayerProperties.h, строка 99 · prototype

```
bool UMeshSculptLayerProperties::ReadSculptLayers(TFunctionRef<void (const UE::Geometry::FDynamicMesh3 & Mesh,const UE::Geometry::FDynamicMeshSculptLayers * SculptLayers)> ReadFn)
```

[Разбор связанной реализации](symbols-0668.md#sym-667495)

Комментарий исходника

```
Helper to read current sculpt layers if possible
```

<a id="sym-669033"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshSculptLayerProperties.h, строка 102 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSculptLayerProps,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-669034"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshStatisticsProperties.h, строка 14 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

Комментарий исходника

```
predeclarations
```

<a id="sym-669035"></a>

## UMeshStatisticsProperties::Update

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshStatisticsProperties.h, строка 32 · prototype

```
UE_API void UMeshStatisticsProperties::Update(const FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0668.md#sym-667518)

<a id="sym-669036"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshUVChannelProperties.h, строка 13 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-669037"></a>

## UMeshUVChannelProperties::GetUVChannelNamesFunc

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshUVChannelProperties.h, строка 27 · prototype

```
UE_API const TArray<FString> & UMeshUVChannelProperties::GetUVChannelNamesFunc() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667520)

<a id="sym-669038"></a>

## UMeshUVChannelProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshUVChannelProperties.h, строка 32 · prototype

```
UE_API void UMeshUVChannelProperties::Initialize(int32 NumUVChannels,bool bInitializeSelection=true)
```

[Разбор связанной реализации](symbols-0668.md#sym-667519)

<a id="sym-669039"></a>

## UMeshUVChannelProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshUVChannelProperties.h, строка 33 · prototype

```
UE_API void UMeshUVChannelProperties::Initialize(const FMeshDescription * MeshDescription,bool bInitializeSelection=true)
```

[Разбор связанной реализации](symbols-0668.md#sym-667521)

<a id="sym-669040"></a>

## UMeshUVChannelProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshUVChannelProperties.h, строка 34 · prototype

```
UE_API void UMeshUVChannelProperties::Initialize(const FDynamicMesh3 * Mesh,bool bInitializeSelection=true)
```

[Разбор связанной реализации](symbols-0668.md#sym-667522)

<a id="sym-669041"></a>

## UMeshUVChannelProperties::ValidateSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshUVChannelProperties.h, строка 41 · prototype

```
UE_API bool UMeshUVChannelProperties::ValidateSelection(bool bUpdateIfInvalid)
```

[Разбор связанной реализации](symbols-0668.md#sym-667523)

Комментарий исходника

```
Verify that the UV channel selection is valid
@param bUpdateIfInvalid if selection is not valid, reset UVChannel to UV0 or empty if no UV channels exist
@return true if selection in UVChannel is an entry in UVChannelNamesList.
```

<a id="sym-669042"></a>

## UMeshUVChannelProperties::GetSelectedChannelIndex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshUVChannelProperties.h, строка 47 · prototype

```
UE_API int32 UMeshUVChannelProperties::GetSelectedChannelIndex(bool bForceToZeroOnFailure=false)
```

[Разбор связанной реализации](symbols-0668.md#sym-667524)

Комментарий исходника

```
@param bForceToZeroOnFailure if true, then instead of returning -1 we return 0 so calling code can fallback to default UV paths
@return selected UV channel index, or -1 if invalid selection, or 0 if invalid selection and bool bForceToZeroOnFailure = true
```

<a id="sym-669043"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshWeightChannelProperties.h, строка 12 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-669044"></a>

## UMeshWeightChannelDensityProperties::GetAttributeNames

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshWeightChannelProperties.h, строка 30 · function

```
const TArray<FName> & UMeshWeightChannelDensityProperties::GetAttributeNames()
```

Границы Ctags · строки 30–30

```
30 Возвращает AttributeNames
```

<a id="sym-669045"></a>

## UMeshWeightChannelDensityProperties::InitializeAttributes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshWeightChannelProperties.h, строка 41 · prototype

```
UE_API void UMeshWeightChannelDensityProperties::InitializeAttributes(const UE::Geometry::FDynamicMesh3 * const Mesh)
```

[Разбор связанной реализации](symbols-0668.md#sym-667525)

Комментарий исходника

```
Set up the list of available attributes
```

<a id="sym-669046"></a>

## UMeshWeightChannelDensityProperties::ValidateSelectedAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshWeightChannelProperties.h, строка 46 · prototype

```
UE_API void UMeshWeightChannelDensityProperties::ValidateSelectedAttribute()
```

[Разбор связанной реализации](symbols-0668.md#sym-667526)

Комментарий исходника

```
If the attribute selection is not valid, use the attribute at index 0 or empty if there are no attributes
```

<a id="sym-669047"></a>

## UMeshWeightChannelDensityProperties::GetSelectedWeightAttributeIndex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/MeshWeightChannelProperties.h, строка 49 · prototype

```
UE_API int32 UMeshWeightChannelDensityProperties::GetSelectedWeightAttributeIndex(const UE::Geometry::FDynamicMesh3 * const Mesh) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667527)

Комментарий исходника

```
@return the selected weight attribute on the given dynamic mesh or INDEX_NONE if not found
```

<a id="sym-669048"></a>

## UMeshConstraintProperties::IsPreventNormalFlipsEnabled

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/RemeshProperties.h, строка 73 · function

```
bool UMeshConstraintProperties::IsPreventNormalFlipsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–73

```
73 Возвращает true
```

<a id="sym-669049"></a>

## UMeshConstraintProperties::IsPreventTinyTrianglesEnabled

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/RemeshProperties.h, строка 76 · function

```
bool UMeshConstraintProperties::IsPreventTinyTrianglesEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–76

```
76 Возвращает true
```

<a id="sym-669050"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/RevolveProperties.h, строка 15 · prototype

```
PREDECLARE_GEOMETRY(class FCurveSweepOp)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-669051"></a>

## URevolveProperties::URevolveProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/RevolveProperties.h, строка 64 · function

```
URevolveProperties::URevolveProperties()
```

AST · строки 64–84

```
71 Записывает в ClampedRevolutionDegreesWatcherIndex значение WatchProperty(RevolveDegreesClamped, [this](const double& NewClamped) { RevolveDegrees = NewClamped; SilentUpdateWatcherAtIndex(RevolutionDegreesWatcherIndex); //avoid triggering that watcher })
78 Записывает в RevolutionDegreesWatcherIndex значение WatchProperty(RevolveDegrees, [this](const double& NewNonClamped) { RevolveDegreesClamped = FMath::Min(RevolveDegrees, 360.0); SilentUpdateWatcherAtIndex(ClampedRevolutionDegreesWatcherIndex); //avoid triggering that watcher })
```

<a id="sym-669052"></a>

## URevolveProperties::URevolveProperties::__anon14d7132a0102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/RevolveProperties.h, строка 73 · function

```
URevolveProperties::URevolveProperties::__anon14d7132a0102(const double& NewClamped)
```

Лямбда AST · строки 73–76

```
72 Захват лямбды — [this]
74 Записывает в RevolveDegrees значение NewClamped
75 Вызывает SilentUpdateWatcherAtIndex(RevolutionDegreesWatcherIndex)
```

<a id="sym-669053"></a>

## URevolveProperties::URevolveProperties::__anon14d7132a0202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/RevolveProperties.h, строка 80 · function

```
URevolveProperties::URevolveProperties::__anon14d7132a0202(const double& NewNonClamped)
```

Лямбда AST · строки 80–83

```
79 Захват лямбды — [this]
81 Записывает в RevolveDegreesClamped значение FMath::Min(RevolveDegrees, 360.0)
82 Вызывает SilentUpdateWatcherAtIndex(ClampedRevolutionDegreesWatcherIndex)
```

<a id="sym-669054"></a>

## URevolveProperties::ApplyToCurveSweepOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/RevolveProperties.h, строка 188 · prototype

```
UE_API void URevolveProperties::ApplyToCurveSweepOp(const UNewMeshMaterialProperties & MaterialProperties,const FVector3d & RevolutionAxisOrigin,const FVector3d & RevolutionAxisDirection,UE::Geometry::FCurveSweepOp & CurveSweepOpOut) const
```

Комментарий исходника

```
Sets most of the settings for a FCurveSweepOp except for the profile curve itself. Should be called
after setting the profile curve, as the function reverses it if necessary.

CurveSweepOpOut.ProfileCurve and CurveSweepOpOut.bProfileCurveIsClosed must be initialized in advance.
```

<a id="sym-669055"></a>

## URevolveProperties::GetCapFillMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Properties/RevolveProperties.h, строка 193 · function

```
ERevolvePropertiesCapFillMode URevolveProperties::GetCapFillMode() const
```

AST · строки 193–196

```
195 Возвращает ERevolvePropertiesCapFillMode::Delaunay
```

<a id="sym-669056"></a>

## URecomputeUVsToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RecomputeUVsTool.h, строка 38 · prototype

```
UE_API USingleSelectionMeshEditingTool * URecomputeUVsToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667529)

<a id="sym-669057"></a>

## URecomputeUVsToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RecomputeUVsTool.h, строка 39 · prototype

```
UE_API bool URecomputeUVsToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667530)

<a id="sym-669058"></a>

## URecomputeUVsTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RecomputeUVsTool.h, строка 52 · prototype

```
UE_API void URecomputeUVsTool::Setup()
```

[Разбор связанной реализации](symbols-0668.md#sym-667532)

<a id="sym-669059"></a>

## URecomputeUVsTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RecomputeUVsTool.h, строка 53 · prototype

```
UE_API void URecomputeUVsTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667538)

<a id="sym-669060"></a>

## URecomputeUVsTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RecomputeUVsTool.h, строка 55 · prototype

```
UE_API void URecomputeUVsTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0668.md#sym-667539)

<a id="sym-669061"></a>

## URecomputeUVsTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RecomputeUVsTool.h, строка 56 · prototype

```
UE_API void URecomputeUVsTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0668.md#sym-667540)

<a id="sym-669062"></a>

## URecomputeUVsTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RecomputeUVsTool.h, строка 58 · function

```
bool URecomputeUVsTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–58

```
58 Возвращает true
```

<a id="sym-669063"></a>

## URecomputeUVsTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RecomputeUVsTool.h, строка 59 · function

```
bool URecomputeUVsTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-669064"></a>

## URecomputeUVsTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RecomputeUVsTool.h, строка 60 · prototype

```
UE_API bool URecomputeUVsTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667541)

<a id="sym-669065"></a>

## URecomputeUVsTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RecomputeUVsTool.h, строка 62 · prototype

```
UE_API void URecomputeUVsTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0668.md#sym-667537)

<a id="sym-669066"></a>

## URecomputeUVsTool::IsInputSelectionValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RecomputeUVsTool.h, строка 65 · function

```
bool URecomputeUVsTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–68

```
67 Возвращает true
```

<a id="sym-669067"></a>

## URecomputeUVsTool::OnSelectedGroupLayerChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RecomputeUVsTool.h, строка 98 · prototype

```
UE_API void URecomputeUVsTool::OnSelectedGroupLayerChanged()
```

[Разбор связанной реализации](symbols-0668.md#sym-667543)

<a id="sym-669068"></a>

## URecomputeUVsTool::UpdateActiveGroupLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RecomputeUVsTool.h, строка 99 · prototype

```
UE_API void URecomputeUVsTool::UpdateActiveGroupLayer()
```

[Разбор связанной реализации](symbols-0668.md#sym-667544)

<a id="sym-669069"></a>

## URecomputeUVsTool::GetSelectedUVChannel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RecomputeUVsTool.h, строка 100 · prototype

```
UE_API int32 URecomputeUVsTool::GetSelectedUVChannel() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667542)

<a id="sym-669070"></a>

## URecomputeUVsTool::OnPreviewMeshUpdated

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RecomputeUVsTool.h, строка 101 · prototype

```
UE_API void URecomputeUVsTool::OnPreviewMeshUpdated()
```

[Разбор связанной реализации](symbols-0668.md#sym-667545)

<a id="sym-669071"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemeshMeshTool.h, строка 18 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-669072"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemeshMeshTool.h, строка 19 · prototype

```
PREDECLARE_GEOMETRY(typedef TMeshAABBTree3<FDynamicMesh3> FDynamicMeshAABBTree3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-669073"></a>

## URemeshMeshToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemeshMeshTool.h, строка 34 · prototype

```
UE_API bool URemeshMeshToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667547)

Комментарий исходника

```
Return true if we have one object selected. URemeshMeshTool is a UMultiSelectionTool, however we currently 
only ever apply it to a single mesh. (See comment at URemeshMeshTool definition below.)
```

<a id="sym-669074"></a>

## URemeshMeshToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemeshMeshTool.h, строка 36 · prototype

```
UE_API UMultiSelectionMeshEditingTool * URemeshMeshToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667548)

<a id="sym-669075"></a>

## URemeshMeshToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemeshMeshTool.h, строка 38 · prototype

```
UE_API const FToolTargetTypeRequirements & URemeshMeshToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667549)

<a id="sym-669076"></a>

## URemeshMeshToolProperties::URemeshMeshToolProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemeshMeshTool.h, строка 50 · prototype

```
UE_API URemeshMeshToolProperties::URemeshMeshToolProperties()
```

[Разбор связанной реализации](symbols-0668.md#sym-667550)

<a id="sym-669077"></a>

## URemeshMeshTool::URemeshMeshTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemeshMeshTool.h, строка 122 · prototype

```
UE_API URemeshMeshTool::URemeshMeshTool(const FObjectInitializer &)
```

[Разбор связанной реализации](symbols-0668.md#sym-667551)

<a id="sym-669078"></a>

## URemeshMeshTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemeshMeshTool.h, строка 124 · prototype

```
UE_API void URemeshMeshTool::Setup()
```

[Разбор связанной реализации](symbols-0668.md#sym-667552)

<a id="sym-669079"></a>

## URemeshMeshTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemeshMeshTool.h, строка 125 · prototype

```
UE_API void URemeshMeshTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667558)

<a id="sym-669080"></a>

## URemeshMeshTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemeshMeshTool.h, строка 127 · prototype

```
UE_API void URemeshMeshTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0668.md#sym-667559)

<a id="sym-669081"></a>

## URemeshMeshTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemeshMeshTool.h, строка 129 · function

```
bool URemeshMeshTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 129–129

```
129 Возвращает true
```

<a id="sym-669082"></a>

## URemeshMeshTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemeshMeshTool.h, строка 130 · function

```
bool URemeshMeshTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 130–130

```
130 Возвращает true
```

<a id="sym-669083"></a>

## URemeshMeshTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemeshMeshTool.h, строка 131 · prototype

```
UE_API bool URemeshMeshTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667565)

<a id="sym-669084"></a>

## URemeshMeshTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemeshMeshTool.h, строка 133 · prototype

```
UE_API void URemeshMeshTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0668.md#sym-667562)

<a id="sym-669085"></a>

## URemeshMeshTool::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemeshMeshTool.h, строка 136 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> URemeshMeshTool::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-669086"></a>

## URemeshMeshTool::UpdateVisualization

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemeshMeshTool.h, строка 158 · prototype

```
UE_API void URemeshMeshTool::UpdateVisualization()
```

[Разбор связанной реализации](symbols-0668.md#sym-667563)

<a id="sym-669087"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemoveOccludedTrianglesTool.h, строка 19 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-669088"></a>

## URemoveOccludedTrianglesToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemoveOccludedTrianglesTool.h, строка 31 · prototype

```
UE_API UMultiSelectionMeshEditingTool * URemoveOccludedTrianglesToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667566)

<a id="sym-669089"></a>

## URemoveOccludedTrianglesToolProperties::URemoveOccludedTrianglesToolProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemoveOccludedTrianglesTool.h, строка 73 · prototype

```
UE_API URemoveOccludedTrianglesToolProperties::URemoveOccludedTrianglesToolProperties()
```

[Разбор связанной реализации](symbols-0668.md#sym-667567)

<a id="sym-669090"></a>

## URemoveOccludedTrianglesAdvancedProperties::URemoveOccludedTrianglesAdvancedProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemoveOccludedTrianglesTool.h, строка 126 · prototype

```
UE_API URemoveOccludedTrianglesAdvancedProperties::URemoveOccludedTrianglesAdvancedProperties()
```

[Разбор связанной реализации](symbols-0668.md#sym-667568)

<a id="sym-669091"></a>

## URemoveOccludedTrianglesOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemoveOccludedTrianglesTool.h, строка 146 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> URemoveOccludedTrianglesOperatorFactory::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-669092"></a>

## URemoveOccludedTrianglesTool::URemoveOccludedTrianglesTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemoveOccludedTrianglesTool.h, строка 167 · prototype

```
UE_API URemoveOccludedTrianglesTool::URemoveOccludedTrianglesTool()
```

[Разбор связанной реализации](symbols-0668.md#sym-667569)

<a id="sym-669093"></a>

## URemoveOccludedTrianglesTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemoveOccludedTrianglesTool.h, строка 169 · prototype

```
UE_API void URemoveOccludedTrianglesTool::Setup()
```

[Разбор связанной реализации](symbols-0668.md#sym-667570)

<a id="sym-669094"></a>

## URemoveOccludedTrianglesTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemoveOccludedTrianglesTool.h, строка 170 · prototype

```
UE_API void URemoveOccludedTrianglesTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667580)

<a id="sym-669095"></a>

## URemoveOccludedTrianglesTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemoveOccludedTrianglesTool.h, строка 172 · prototype

```
UE_API void URemoveOccludedTrianglesTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0668.md#sym-667582)

<a id="sym-669096"></a>

## URemoveOccludedTrianglesTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemoveOccludedTrianglesTool.h, строка 174 · function

```
bool URemoveOccludedTrianglesTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 174–174

```
174 Возвращает true
```

<a id="sym-669097"></a>

## URemoveOccludedTrianglesTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemoveOccludedTrianglesTool.h, строка 175 · function

```
bool URemoveOccludedTrianglesTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 175–175

```
175 Возвращает true
```

<a id="sym-669098"></a>

## URemoveOccludedTrianglesTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemoveOccludedTrianglesTool.h, строка 176 · prototype

```
UE_API bool URemoveOccludedTrianglesTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667585)

<a id="sym-669099"></a>

## URemoveOccludedTrianglesTool::PostEditChangeProperty

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemoveOccludedTrianglesTool.h, строка 179 · prototype

```
UE_API void URemoveOccludedTrianglesTool::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0668.md#sym-667583)

<a id="sym-669100"></a>

## URemoveOccludedTrianglesTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemoveOccludedTrianglesTool.h, строка 182 · prototype

```
UE_API void URemoveOccludedTrianglesTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0668.md#sym-667584)

<a id="sym-669101"></a>

## URemoveOccludedTrianglesTool::SetupPreviews

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemoveOccludedTrianglesTool.h, строка 223 · prototype

```
UE_API void URemoveOccludedTrianglesTool::SetupPreviews()
```

[Разбор связанной реализации](symbols-0668.md#sym-667574)

<a id="sym-669102"></a>

## URemoveOccludedTrianglesTool::MakePolygroupLayerProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemoveOccludedTrianglesTool.h, строка 224 · prototype

```
UE_API void URemoveOccludedTrianglesTool::MakePolygroupLayerProperties()
```

[Разбор связанной реализации](symbols-0668.md#sym-667572)

<a id="sym-669103"></a>

## URemoveOccludedTrianglesTool::GenerateAsset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/RemoveOccludedTrianglesTool.h, строка 226 · prototype

```
UE_API void URemoveOccludedTrianglesTool::GenerateAsset(const TArray<FDynamicMeshOpResult> & Results)
```

[Разбор связанной реализации](symbols-0668.md#sym-667586)

<a id="sym-669104"></a>

## UBaseKelvinletBrushOpProps::GetStiffness

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 47 · function

```
float UBaseKelvinletBrushOpProps::GetStiffness()
```

AST · строки 47–47

```
47 Возвращает Stiffness
```

<a id="sym-669105"></a>

## UBaseKelvinletBrushOpProps::GetIncompressiblity

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 48 · function

```
float UBaseKelvinletBrushOpProps::GetIncompressiblity()
```

AST · строки 48–48

```
48 Возвращает Incompressiblity
```

<a id="sym-669106"></a>

## UBaseKelvinletBrushOpProps::GetNumSteps

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 49 · function

```
int32 UBaseKelvinletBrushOpProps::GetNumSteps()
```

AST · строки 49–49

```
49 Возвращает BrushSteps
```

<a id="sym-669107"></a>

## FBaseKelvinletBrushOp::SetBaseProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 61 · function

```
void FBaseKelvinletBrushOp::SetBaseProperties(const FDynamicMesh3 * SrcMesh,const FSculptBrushStamp & Stamp)
```

AST · строки 61–77

```
64 Записывает в Mesh значение SrcMesh
65 Объявляет — UBaseKelvinletBrushOpProps* BaseKelvinletBrushOpProps = GetPropertySetAs<UBaseKelvinletBrushOpProps>();
67 Объявляет — float Stiffness = BaseKelvinletBrushOpProps->GetStiffness();
68 Объявляет — float Incompressibility = BaseKelvinletBrushOpProps->GetIncompressiblity();
69 Объявляет — int NumIntSteps = BaseKelvinletBrushOpProps->GetNumSteps();
71 Записывает в Mu значение FMath::Max(Stiffness, 0.f)
72 Записывает в Nu значение FMath::Clamp(0.5f * (1.f - 2.f * Incompressibility), 0.f, 0.5f)
74 Записывает в Size значение FMath::Max(Stamp.Radius, 0.01)
76 Записывает в NumSteps значение NumIntSteps
```

<a id="sym-669108"></a>

## FBaseKelvinletBrushOp::ApplyKelvinlet

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 81 · function

```
void FBaseKelvinletBrushOp::ApplyKelvinlet(const KelvinletType & Kelvinlet,const FFrame3d & LocalFrame,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut) const
```

AST · строки 81–92

```
84 Если (NumSteps == 0)
86   Вызывает DisplaceKelvinlet(Kelvinlet, LocalFrame, Vertices, NewPositionsOut)
88 Иначе
90   Вызывает IntegrateKelvinlet(Kelvinlet, LocalFrame, Vertices, NewPositionsOut, IntegrationTime, NumSteps)
```

<a id="sym-669109"></a>

## FBaseKelvinletBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 96 · function

```
void FBaseKelvinletBrushOp::ApplyStamp(const FDynamicMesh3 * SrcMesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-669110"></a>

## FBaseKelvinletBrushOp::ApplyFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 100 · function

```
void FBaseKelvinletBrushOp::ApplyFalloff(const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut) const
```

AST · строки 100–115

```
102 Объявляет — int32 NumV = Vertices.Num();
103 Объявляет — bool bParallel = true;
104 Вызывает ParallelFor(NumV, [&Stamp, &Vertices, &NewPositionsOut, this](int32 k) { int32 VertIdx = Vertices[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); double Falloff = GetFalloff().Evaluate(Stamp, OrigPos); double Alpha = FMath::Clamp(Falloff, 0., 1.); NewPositionsOut[k] = Alpha * NewPositionsOut[k] + (1. - Alpha) * OrigPos; }, bParallel)
```

<a id="sym-669111"></a>

## FBaseKelvinletBrushOp::ApplyFalloff::__anon2c7e21b70102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 105 · function

```
FBaseKelvinletBrushOp::ApplyFalloff::__anon2c7e21b70102(int32 k)
```

Лямбда AST · строки 105–114

```
104 Захват лямбды — [&Stamp, &Vertices, &NewPositionsOut, this]
106 Объявляет — int32 VertIdx = Vertices[k];
107 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
109 Объявляет — double Falloff = GetFalloff().Evaluate(Stamp, OrigPos);
111 Объявляет — double Alpha = FMath::Clamp(Falloff, 0., 1.);
113 Записывает в NewPositionsOut[k] значение Alpha * NewPositionsOut[k] + (1. - Alpha) * OrigPos
```

<a id="sym-669112"></a>

## FBaseKelvinletBrushOp::DisplaceKelvinlet

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 121 · function

```
void FBaseKelvinletBrushOp::DisplaceKelvinlet(const KelvinletType & Kelvinlet,const FFrame3d & LocalFrame,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut) const
```

AST · строки 121–141

```
123 Объявляет — int32 NumV = Vertices.Num();
124 Вызывает NewPositionsOut.SetNum(NumV, EAllowShrinking::No)
126 Объявляет — const bool bForceSingleThread = false;
128 Вызывает ParallelFor(NumV, [&Kelvinlet, &Vertices, &NewPositionsOut, &LocalFrame, this](int32 k) { int VertIdx = Vertices[k]; FVector3d Pos = Mesh->GetVertex(VertIdx); Pos = LocalFrame.ToFramePoint(Pos); Pos = Kelvinlet.Evaluate(Pos) + Pos; // Update the position in the ROI Array NewPositionsOut[k] = LocalFrame.FromFramePoint(Pos); } , bForceSingleThread)
```

<a id="sym-669113"></a>

## FBaseKelvinletBrushOp::DisplaceKelvinlet::__anon2c7e21b70202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 129 · function

```
FBaseKelvinletBrushOp::DisplaceKelvinlet::__anon2c7e21b70202(int32 k)
```

Лямбда AST · строки 129–138

```
128 Захват лямбды — [&Kelvinlet, &Vertices, &NewPositionsOut, &LocalFrame, this]
130 Объявляет — int VertIdx = Vertices[k];
131 Объявляет — FVector3d Pos = Mesh->GetVertex(VertIdx);
132 Записывает в Pos значение LocalFrame.ToFramePoint(Pos)
134 Записывает в Pos значение Kelvinlet.Evaluate(Pos) + Pos
137 Записывает в NewPositionsOut[k] значение LocalFrame.FromFramePoint(Pos)
```

<a id="sym-669114"></a>

## FBaseKelvinletBrushOp::IntegrateKelvinlet

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 144 · function

```
void FBaseKelvinletBrushOp::IntegrateKelvinlet(const KelvinletType & Kelvinlet,const FFrame3d & LocalFrame,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut,const double Dt,const int32 Steps) const
```

AST · строки 144–168

```
146 Объявляет — int NumV = Vertices.Num();
147 Вызывает NewPositionsOut.SetNum(NumV, EAllowShrinking::No)
149 Объявляет — const bool bForceSingleThread = false;
151 Вызывает ParallelFor(NumV, [&Kelvinlet, &Vertices, &NewPositionsOut, &LocalFrame, Dt, Steps, this](int32 k) { int VertIdx = Vertices[k]; FVector3d Pos = LocalFrame.ToFramePoint(Mesh->GetVertex(VertIdx)); double TimeScale = 1. / (Steps); // move with several time steps for (int i = 0; i < Steps; ++i) { // the position after deformation Pos = Kelvinlet.IntegrateRK3(Pos, Dt * TimeScale); } // Update the position in the ROI Array NewPositionsOut[k] = LocalFrame.FromFramePoint(Pos); }, bForceSingleThread)
```

<a id="sym-669115"></a>

## FBaseKelvinletBrushOp::IntegrateKelvinlet::__anon2c7e21b70302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 152 · function

```
FBaseKelvinletBrushOp::IntegrateKelvinlet::__anon2c7e21b70302(int32 k)
```

Лямбда AST · строки 152–165

```
151 Захват лямбды — [&Kelvinlet, &Vertices, &NewPositionsOut, &LocalFrame, Dt, Steps, this]
153 Объявляет — int VertIdx = Vertices[k];
154 Объявляет — FVector3d Pos = LocalFrame.ToFramePoint(Mesh->GetVertex(VertIdx));
156 Объявляет — double TimeScale = 1. / (Steps);
158 Цикл — for (int i = 0; i < Steps; ++i)
161   Записывает в Pos значение Kelvinlet.IntegrateRK3(Pos, Dt * TimeScale)
164 Записывает в NewPositionsOut[k] значение LocalFrame.FromFramePoint(Pos)
```

<a id="sym-669116"></a>

## UScaleKelvinletBrushOpProps::GetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 205 · function

```
float UScaleKelvinletBrushOpProps::GetStrength()
```

AST · строки 205–205

```
205 Возвращает Strength
```

<a id="sym-669117"></a>

## UScaleKelvinletBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 206 · function

```
float UScaleKelvinletBrushOpProps::GetFalloff()
```

AST · строки 206–206

```
206 Возвращает Falloff
```

<a id="sym-669118"></a>

## UScaleKelvinletBrushOpProps::SupportsStrengthPressure

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 207 · function

```
bool UScaleKelvinletBrushOpProps::SupportsStrengthPressure()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 207–207

```
207 Возвращает true
```

<a id="sym-669119"></a>

## FScaleKelvinletBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 215 · function

```
void FScaleKelvinletBrushOp::ApplyStamp(const FDynamicMesh3 * SrcMesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 215–227

```
217 Вызывает SetBaseProperties(SrcMesh, Stamp)
219 Объявляет — float Strength = GetPropertySetAs<UScaleKelvinletBrushOpProps>()->GetStrength();
221 Объявляет — float Speed = Strength * 0.25 * FMath::Sqrt(Stamp.Radius) * Stamp.Direction;
222 Объявляет — FScaleKelvinlet ScaleKelvinlet(Speed, 0.35 * Size, Mu, Nu);
224 Вызывает ApplyKelvinlet(ScaleKelvinlet, Stamp.LocalFrame, Vertices, NewPositionsOut)
226 Вызывает ApplyFalloff(Stamp, Vertices, NewPositionsOut)
```

<a id="sym-669120"></a>

## UPullKelvinletBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 242 · function

```
float UPullKelvinletBrushOpProps::GetFalloff()
```

AST · строки 242–242

```
242 Возвращает Falloff
```

<a id="sym-669121"></a>

## FPullKelvinletBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 250 · function

```
void FPullKelvinletBrushOp::ApplyStamp(const FDynamicMesh3 * SrcMesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 250–267

```
252 Вызывает SetBaseProperties(SrcMesh, Stamp)
255 Объявляет — FVector3d Force = Stamp.LocalFrame.ToFrameVector(Stamp.LocalFrame.Origin - Stamp.PrevLocalFrame.Origin);
256 Обновляет Size операцией *= с 0.6f
258 Объявляет — FLaplacianPullKelvinlet LaplacianPullKelvinlet(Force, Size, Mu, Nu);
259 Объявляет — FBiLaplacianPullKelvinlet BiLaplacianPullKelvinlet(Force, Size, Mu, Nu);
261 Объявляет — const double Alpha = Stamp.Falloff;
263 Объявляет — FBlendPullKelvinlet BlendPullKelvinlet(BiLaplacianPullKelvinlet, LaplacianPullKelvinlet, Alpha);
264 Вызывает ApplyKelvinlet(BlendPullKelvinlet, Stamp.LocalFrame, Vertices, NewPositionsOut)
266 Вызывает ApplyFalloff(Stamp, Vertices, NewPositionsOut)
```

<a id="sym-669122"></a>

## FPullKelvinletBrushOp::GetBrushTargetType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 269 · function

```
ESculptBrushOpTargetType FPullKelvinletBrushOp::GetBrushTargetType() const
```

AST · строки 269–272

```
271 Возвращает ESculptBrushOpTargetType::ActivePlane
```

<a id="sym-669123"></a>

## FPullKelvinletBrushOp::IgnoreZeroMovements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 274 · function

```
bool FPullKelvinletBrushOp::IgnoreZeroMovements() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 274–277

```
276 Возвращает true
```

<a id="sym-669124"></a>

## USharpPullKelvinletBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 291 · function

```
float USharpPullKelvinletBrushOpProps::GetFalloff()
```

AST · строки 291–291

```
291 Возвращает Falloff
```

<a id="sym-669125"></a>

## FSharpPullKelvinletBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 299 · function

```
void FSharpPullKelvinletBrushOp::ApplyStamp(const FDynamicMesh3 * SrcMesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 299–316

```
301 Вызывает SetBaseProperties(SrcMesh, Stamp)
304 Объявляет — FVector3d Force = Stamp.LocalFrame.ToFrameVector(Stamp.LocalFrame.Origin - Stamp.PrevLocalFrame.Origin);
306 Объявляет — FSharpLaplacianPullKelvinlet SharpLaplacianPullKelvinlet(Force, Size, Mu, Nu);
307 Объявляет — FSharpBiLaplacianPullKelvinlet SharpBiLaplacianPullKelvinlet(Force, Size, Mu, Nu);
309 Объявляет — const double Alpha = Stamp.Falloff;
311 Объявляет — FBlendPullSharpKelvinlet BlendPullSharpKelvinlet(SharpBiLaplacianPullKelvinlet, SharpLaplacianPullKelvinlet, Alpha);
313 Вызывает ApplyKelvinlet(BlendPullSharpKelvinlet, Stamp.LocalFrame, Vertices, NewPositionsOut)
315 Вызывает ApplyFalloff(Stamp, Vertices, NewPositionsOut)
```

<a id="sym-669126"></a>

## FSharpPullKelvinletBrushOp::GetBrushTargetType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 318 · function

```
ESculptBrushOpTargetType FSharpPullKelvinletBrushOp::GetBrushTargetType() const
```

AST · строки 318–321

```
320 Возвращает ESculptBrushOpTargetType::ActivePlane
```

<a id="sym-669127"></a>

## FSharpPullKelvinletBrushOp::IgnoreZeroMovements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 323 · function

```
bool FSharpPullKelvinletBrushOp::IgnoreZeroMovements() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 323–326

```
325 Возвращает true
```

<a id="sym-669128"></a>

## FLaplacianPullKelvinletBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 334 · function

```
void FLaplacianPullKelvinletBrushOp::ApplyStamp(const FDynamicMesh3 * SrcMesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 334–345

```
336 Вызывает SetBaseProperties(SrcMesh, Stamp)
339 Объявляет — FVector3d Force = Stamp.LocalFrame.ToFrameVector(Stamp.LocalFrame.Origin - Stamp.PrevLocalFrame.Origin);
341 Объявляет — FLaplacianPullKelvinlet PullKelvinlet(Force, Size, Mu, Nu);
342 Вызывает ApplyKelvinlet(PullKelvinlet, Stamp.LocalFrame, Vertices, NewPositionsOut)
344 Вызывает ApplyFalloff(Stamp, Vertices, NewPositionsOut)
```

<a id="sym-669129"></a>

## FLaplacianPullKelvinletBrushOp::GetBrushTargetType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 347 · function

```
ESculptBrushOpTargetType FLaplacianPullKelvinletBrushOp::GetBrushTargetType() const
```

AST · строки 347–350

```
349 Возвращает ESculptBrushOpTargetType::ActivePlane
```

<a id="sym-669130"></a>

## FLaplacianPullKelvinletBrushOp::IgnoreZeroMovements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 352 · function

```
bool FLaplacianPullKelvinletBrushOp::IgnoreZeroMovements() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 352–355

```
354 Возвращает true
```

<a id="sym-669131"></a>

## FBiLaplacianPullKelvinletBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 362 · function

```
void FBiLaplacianPullKelvinletBrushOp::ApplyStamp(const FDynamicMesh3 * SrcMesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 362–373

```
364 Вызывает SetBaseProperties(SrcMesh, Stamp)
367 Объявляет — FVector3d Force = Stamp.LocalFrame.ToFrameVector(Stamp.LocalFrame.Origin - Stamp.PrevLocalFrame.Origin);
369 Объявляет — FBiLaplacianPullKelvinlet PullKelvinlet(Force, Size, Mu, Nu);
370 Вызывает ApplyKelvinlet(PullKelvinlet, Stamp.LocalFrame, Vertices, NewPositionsOut)
372 Вызывает ApplyFalloff(Stamp, Vertices, NewPositionsOut)
```

<a id="sym-669132"></a>

## FBiLaplacianPullKelvinletBrushOp::GetBrushTargetType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 375 · function

```
ESculptBrushOpTargetType FBiLaplacianPullKelvinletBrushOp::GetBrushTargetType() const
```

AST · строки 375–378

```
377 Возвращает ESculptBrushOpTargetType::ActivePlane
```

<a id="sym-669133"></a>

## FBiLaplacianPullKelvinletBrushOp::IgnoreZeroMovements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 380 · function

```
bool FBiLaplacianPullKelvinletBrushOp::IgnoreZeroMovements() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 380–383

```
382 Возвращает true
```

<a id="sym-669134"></a>

## UTwistKelvinletBrushOpProps::GetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 402 · function

```
float UTwistKelvinletBrushOpProps::GetStrength()
```

AST · строки 402–402

```
402 Возвращает Strength
```

<a id="sym-669135"></a>

## UTwistKelvinletBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 403 · function

```
float UTwistKelvinletBrushOpProps::GetFalloff()
```

AST · строки 403–403

```
403 Возвращает Falloff
```

<a id="sym-669136"></a>

## UTwistKelvinletBrushOpProps::SupportsStrengthPressure

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 404 · function

```
bool UTwistKelvinletBrushOpProps::SupportsStrengthPressure()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 404–404

```
404 Возвращает true
```

<a id="sym-669137"></a>

## FTwistKelvinletBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 412 · function

```
void FTwistKelvinletBrushOp::ApplyStamp(const FDynamicMesh3 * SrcMesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 412–427

```
414 Вызывает SetBaseProperties(SrcMesh, Stamp)
416 Объявляет — float Strength = GetPropertySetAs<UTwistKelvinletBrushOpProps>()->GetStrength();
418 Объявляет — float Speed = Strength * Stamp.Direction * 10;
421 Объявляет — FVector3d LocalTwistAxis = FVector3d(0., 0., Speed);
423 Объявляет — FTwistKelvinlet TwistKelvinlet(LocalTwistAxis, Size, Mu, Nu);
424 Вызывает ApplyKelvinlet(TwistKelvinlet, Stamp.LocalFrame, Vertices, NewPositionsOut)
426 Вызывает ApplyFalloff(Stamp, Vertices, NewPositionsOut)
```

<a id="sym-669138"></a>

## FTwistKelvinletBrushOp::GetBrushTargetType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 429 · function

```
ESculptBrushOpTargetType FTwistKelvinletBrushOp::GetBrushTargetType() const
```

AST · строки 429–432

```
431 Возвращает ESculptBrushOpTargetType::ActivePlane
```

<a id="sym-669139"></a>

## FPinchKelvinletBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 438 · function

```
void FPinchKelvinletBrushOp::ApplyStamp(const FDynamicMesh3 * SrcMesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 438–453

```
442 Объявляет — FVector3d Dir = Stamp.LocalFrame.ToFrameVector(Stamp.LocalFrame.Origin - Stamp.PrevLocalFrame.Origin);
444 Объявляет — FMatrix3d ForceMatrix = UE::Geometry::CrossProductMatrix(Dir);
446 Записывает в ForceMatrix.Row0[1] значение -ForceMatrix.Row0[1]
447 Записывает в ForceMatrix.Row0[2] значение -ForceMatrix.Row0[2]
448 Записывает в ForceMatrix.Row1[2] значение -ForceMatrix.Row1[2]
449 Объявляет — FPinchKelvinlet PinchKelvinlet(ForceMatrix, Size, Mu, Nu);
450 Вызывает ApplyKelvinlet(PinchKelvinlet, Stamp.LocalFrame, Vertices, NewPositionsOut)
452 Вызывает ApplyFalloff(Stamp, Vertices, NewPositionsOut)
```

<a id="sym-669140"></a>

## FKelvinletBrushOp::FKelvinletBrushOpProperties::FKelvinletBrushOpProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 482 · function

```
FKelvinletBrushOp::FKelvinletBrushOpProperties::FKelvinletBrushOpProperties(const EKelvinletBrushMode & BrushMode,const UKelvinBrushProperties & Properties,double BrushRadius,double BrushFalloff)
```

AST · строки 482–492

```
483 Инициализирует — : Mode(BrushMode) , Direction(1.0, 0.0, 0.0)
486 Записывает в Speed значение 0.
487 Записывает в FallOff значение BrushFalloff
488 Записывает в Mu значение FMath::Max(Properties.Stiffness, 0.f)
489 Записывает в Nu значение FMath::Clamp(0.5f * (1.f - 2.f * Properties.Incompressiblity), 0.f, 0.5f)
490 Записывает в Size значение FMath::Max(BrushRadius * Properties.FallOffDistance, 0.f)
491 Записывает в NumSteps значение Properties.BrushSteps
```

<a id="sym-669141"></a>

## FKelvinletBrushOp::FKelvinletBrushOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 510 · function

```
FKelvinletBrushOp::FKelvinletBrushOp(const FDynamicMesh3 & DynamicMesh)
```

AST · строки 510–512

```
510 Инициализирует — : Mesh(&DynamicMesh)
512 Пустое тело функции.
```

<a id="sym-669142"></a>

## FKelvinletBrushOp::ExtractTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 514 · function

```
void FKelvinletBrushOp::ExtractTransform(const FMatrix & WorldToBrush)
```

AST · строки 514–541

```
519 Записывает в WorldToBrushMat.Row0[0] значение WorldToBrush.M[0][0]
520 Записывает в WorldToBrushMat.Row0[1] значение WorldToBrush.M[0][1]
521 Записывает в WorldToBrushMat.Row0[2] значение WorldToBrush.M[0][2]
523 Записывает в WorldToBrushMat.Row1[0] значение WorldToBrush.M[1][0]
524 Записывает в WorldToBrushMat.Row1[1] значение WorldToBrush.M[1][1]
525 Записывает в WorldToBrushMat.Row1[2] значение WorldToBrush.M[1][2]
527 Записывает в WorldToBrushMat.Row2[0] значение WorldToBrush.M[2][0]
528 Записывает в WorldToBrushMat.Row2[1] значение WorldToBrush.M[2][1]
529 Записывает в WorldToBrushMat.Row2[2] значение WorldToBrush.M[2][2]
531 Записывает в Translation[0] значение WorldToBrush.M[3][0]
532 Записывает в Translation[1] значение WorldToBrush.M[3][1]
533 Записывает в Translation[2] значение WorldToBrush.M[3][2]
537 Вызывает check(FMath::Abs(WorldToBrush.Determinant()) > 1.e-4)
539 Записывает в BrushToWorldMat значение WorldToBrushMat.Inverse()
```

<a id="sym-669143"></a>

## FKelvinletBrushOp::~FKelvinletBrushOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 543 · prototype

```
FKelvinletBrushOp::~FKelvinletBrushOp()
```

Явное объявление · строки 543–543

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-669144"></a>

## FKelvinletBrushOp::ApplyBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 562 · function

```
void FKelvinletBrushOp::ApplyBrush(const FKelvinletBrushOpProperties & Properties,const FMatrix & WorldToBrush,const TArray<int> & VertRIO,TArray<FVector3d> & ROIPositionBuffer)
```

AST · строки 562–662

```
565 Вызывает ExtractTransform(WorldToBrush)
567 Записывает в NumSteps значение Properties.NumSteps
569 Выбор ветви — switch (Properties.Mode)
572   Ветка EKelvinletBrushMode::ScaleKelvinlet
574     Объявляет — double Scale = Properties.Direction.X;
575     Объявляет — FScaleKelvinlet ScaleKelvinlet(Scale, Properties.Size, Properties.Mu, Properties.Nu);
576     Вызывает ApplyKelvinlet(ScaleKelvinlet, VertRIO, ROIPositionBuffer, TimeStep, NumSteps)
577     Выходит из ближайшего цикла или switch — break;
579   Ветка EKelvinletBrushMode::PullKelvinlet
581     Объявляет — FVector Dir = Properties.Direction;
582     Объявляет — FVector3d Force(Dir.X, Dir.Y, Dir.Z);
584     Объявляет — FLaplacianPullKelvinlet LaplacianPullKelvinlet(Force, Properties.Size, Properties.Mu, Properties.Nu);
585     Объявляет — FBiLaplacianPullKelvinlet BiLaplacianPullKelvinlet(Force, Properties.Size, Properties.Mu, Properties.Nu);
587     Объявляет — const double Alpha = Properties.FallOff;
589     Объявляет — FBlendPullKelvinlet BlendPullKelvinlet(BiLaplacianPullKelvinlet, LaplacianPullKelvinlet, Alpha);
590     Вызывает ApplyKelvinlet(BlendPullKelvinlet, VertRIO, ROIPositionBuffer, TimeStep, NumSteps)
591     Выходит из ближайшего цикла или switch — break;
593   Ветка EKelvinletBrushMode::SharpPullKelvinlet
595     Объявляет — FVector Dir = Properties.Direction;
596     Объявляет — FVector3d Force(Dir.X, Dir.Y, Dir.Z);
598     Объявляет — FSharpLaplacianPullKelvinlet SharpLaplacianPullKelvinlet(Force, Properties.Size, Properties.Mu, Properties.Nu);
599     Объявляет — FSharpBiLaplacianPullKelvinlet SharpBiLaplacianPullKelvinlet(Force, Properties.Size, Properties.Mu, Properties.Nu);
601     Объявляет — const double Alpha = Properties.FallOff;
603     Объявляет — FBlendPullSharpKelvinlet BlendPullSharpKelvinlet(SharpBiLaplacianPullKelvinlet, SharpLaplacianPullKelvinlet, Alpha);
604     Вызывает ApplyKelvinlet(BlendPullSharpKelvinlet, VertRIO, ROIPositionBuffer, TimeStep, NumSteps)
605     Выходит из ближайшего цикла или switch — break;
607   Ветка EKelvinletBrushMode::LaplacianPullKelvinlet
609     Объявляет — FVector Dir = Properties.Direction;
610     Объявляет — FVector3d Force(Dir.X, Dir.Y, Dir.Z);
611     Объявляет — FLaplacianPullKelvinlet PullKelvinlet(Force, Properties.Size, Properties.Mu, Properties.Nu);
612     Вызывает ApplyKelvinlet(PullKelvinlet, VertRIO, ROIPositionBuffer, TimeStep, NumSteps)
613     Выходит из ближайшего цикла или switch — break;
615   Ветка EKelvinletBrushMode::BiLaplacianPullKelvinlet
617     Объявляет — FVector Dir = Properties.Direction;
618     Объявляет — FVector3d Force(Dir.X, Dir.Y, Dir.Z);
619     Объявляет — FBiLaplacianPullKelvinlet PullKelvinlet(Force, Properties.Size, Properties.Mu, Properties.Nu);
620     Вызывает ApplyKelvinlet(PullKelvinlet, VertRIO, ROIPositionBuffer, TimeStep, NumSteps)
621     Выходит из ближайшего цикла или switch — break;
623   Ветка EKelvinletBrushMode::TwistKelvinlet
625     Объявляет — FVector TwistAxis = Properties.Direction;
626     Объявляет — FTwistKelvinlet TwistKelvinlet((FVector3d)TwistAxis, Properties.Size, Properties.Mu, Properties.Nu);
627     Вызывает ApplyKelvinlet(TwistKelvinlet, VertRIO, ROIPositionBuffer, TimeStep, NumSteps)
628     Выходит из ближайшего цикла или switch — break;
630   Ветка EKelvinletBrushMode::PinchKelvinlet
632     Объявляет — FVector Dir = Properties.Direction;
634     Объявляет — FMatrix3d ForceMatrix = UE::Geometry::CrossProductMatrix(FVector3d(Dir.X, Dir.Y, Dir.Z));
636     Записывает в ForceMatrix.Row0[1] значение -ForceMatrix.Row0[1]
637     Записывает в ForceMatrix.Row0[2] значение -ForceMatrix.Row0[2]
638     Записывает в ForceMatrix.Row1[2] значение -ForceMatrix.Row1[2]
639     Объявляет — FPinchKelvinlet PinchKelvinlet(ForceMatrix, Properties.Size, Properties.Mu, Properties.Nu);
640     Вызывает ApplyKelvinlet(PinchKelvinlet, VertRIO, ROIPositionBuffer, TimeStep, NumSteps)
641     Выходит из ближайшего цикла или switch — break;
643   Ветка EKelvinletBrushMode::LaplacianTwistPullKelvinlet
645     Объявляет — FVector3d TwistAxis = (FVector3d)Properties.Direction;
646     Вызывает UE::Geometry::Normalize(TwistAxis)
647     Обновляет TwistAxis операцией *= с Properties.Speed
648     Объявляет — FTwistKelvinlet TwistKelvinlet(TwistAxis, Properties.Size, Properties.Mu, Properties.Nu);
650     Объявляет — FVector Dir = Properties.Direction;
651     Объявляет — FVector3d Force(Dir.X, Dir.Y, Dir.Z);
652     Объявляет — FLaplacianPullKelvinlet PullKelvinlet(Force, Properties.Size, Properties.Mu, Properties.Nu);
654     Объявляет — FLaplacianTwistPullKelvinlet TwistPullKelvinlet(TwistKelvinlet, PullKelvinlet, 0.5);
655     Вызывает ApplyKelvinlet(TwistPullKelvinlet, VertRIO, ROIPositionBuffer, TimeStep, NumSteps)
656     Выходит из ближайшего цикла или switch — break;
659   Ветка default
660     Вызывает check(0)
```

<a id="sym-669145"></a>

## FKelvinletBrushOp::DisplaceKelvinlet

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 668 · function

```
void FKelvinletBrushOp::DisplaceKelvinlet(const KelvinletType & Kelvinlet,const TArray<int> & VertexROI,TArray<FVector3d> & ROIPositionBuffer)
```

AST · строки 668–689

```
670 Объявляет — int NumV = VertexROI.Num();
671 Вызывает ROIPositionBuffer.SetNum(NumV, EAllowShrinking::No)
673 Объявляет — const bool bForceSingleThread = false;
675 Вызывает ParallelFor(NumV, [&Kelvinlet, &VertexROI, &ROIPositionBuffer, this](int k) { int VertIdx = VertexROI[k]; FVector3d Pos = Mesh->GetVertex(VertIdx); Pos = XForm(Pos); Pos = Kelvinlet.Evaluate(Pos) + Pos; // Update the position in the ROI Array ROIPositionBuffer[k] = InvXForm(Pos); } , bForceSingleThread)
```

<a id="sym-669146"></a>

## FKelvinletBrushOp::DisplaceKelvinlet::__anon2c7e21b70402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 677 · function

```
FKelvinletBrushOp::DisplaceKelvinlet::__anon2c7e21b70402(int k)
```

Лямбда AST · строки 677–686

```
675 Захват лямбды — [&Kelvinlet, &VertexROI, &ROIPositionBuffer, this]
678 Объявляет — int VertIdx = VertexROI[k];
679 Объявляет — FVector3d Pos = Mesh->GetVertex(VertIdx);
680 Записывает в Pos значение XForm(Pos)
682 Записывает в Pos значение Kelvinlet.Evaluate(Pos) + Pos
685 Записывает в ROIPositionBuffer[k] значение InvXForm(Pos)
```

<a id="sym-669147"></a>

## FKelvinletBrushOp::IntegrateKelvinlet

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 692 · function

```
void FKelvinletBrushOp::IntegrateKelvinlet(const KelvinletType & Kelvinlet,const TArray<int> & VertexROI,TArray<FVector3d> & ROIPositionBuffer,const double Dt,const int Steps)
```

AST · строки 692–716

```
694 Объявляет — int NumV = VertexROI.Num();
695 Вызывает ROIPositionBuffer.SetNum(NumV, EAllowShrinking::No)
697 Объявляет — const bool bForceSingleThread = false;
699 Вызывает ParallelFor(NumV, [&Kelvinlet, &VertexROI, &ROIPositionBuffer, Dt, Steps, this](int k) { int VertIdx = VertexROI[k]; FVector3d Pos = XForm(Mesh->GetVertex(VertIdx)); double TimeScale = 1. / (Steps); // move with several time steps for (int i = 0; i < Steps; ++i) { // the position after deformation Pos = Kelvinlet.IntegrateRK3(Pos, Dt * TimeScale); } // Update the position in the ROI Array ROIPositionBuffer[k] = InvXForm(Pos); }, bForceSingleThread)
```

<a id="sym-669148"></a>

## FKelvinletBrushOp::IntegrateKelvinlet::__anon2c7e21b70502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 700 · function

```
FKelvinletBrushOp::IntegrateKelvinlet::__anon2c7e21b70502(int k)
```

Лямбда AST · строки 700–713

```
699 Захват лямбды — [&Kelvinlet, &VertexROI, &ROIPositionBuffer, Dt, Steps, this]
701 Объявляет — int VertIdx = VertexROI[k];
702 Объявляет — FVector3d Pos = XForm(Mesh->GetVertex(VertIdx));
704 Объявляет — double TimeScale = 1. / (Steps);
706 Цикл — for (int i = 0; i < Steps; ++i)
709   Записывает в Pos значение Kelvinlet.IntegrateRK3(Pos, Dt * TimeScale)
712 Записывает в ROIPositionBuffer[k] значение InvXForm(Pos)
```

<a id="sym-669149"></a>

## FKelvinletBrushOp::ApplyKelvinlet

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 719 · function

```
void FKelvinletBrushOp::ApplyKelvinlet(const KelvinletType & Kelvinlet,const TArray<int> & VertexROI,TArray<FVector3d> & ROIPositionBuffer,const double Dt,const int NumIntegrationSteps)
```

AST · строки 719–730

```
722 Если (NumIntegrationSteps == 0)
724   Вызывает DisplaceKelvinlet(Kelvinlet, VertexROI, ROIPositionBuffer)
726 Иначе
728   Вызывает IntegrateKelvinlet(Kelvinlet, VertexROI, ROIPositionBuffer, Dt, NumIntegrationSteps)
```

<a id="sym-669150"></a>

## FKelvinletBrushOp::XForm

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 735 · function

```
FVector3d FKelvinletBrushOp::XForm(const FVector3d & Pos) const
```

AST · строки 735–738

```
737 Возвращает WorldToBrushMat * Pos + Translation
```

<a id="sym-669151"></a>

## FKelvinletBrushOp::InvXForm

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/KelvinletBrushOp.h, строка 741 · function

```
FVector3d FKelvinletBrushOp::InvXForm(const FVector3d & Pos) const
```

AST · строки 741–744

```
743 Возвращает BrushToWorldMat * (Pos - Translation)
```

<a id="sym-669152"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 11 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-669153"></a>

## FSculptBrushStamp::HasAlpha

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 55 · function

```
bool FSculptBrushStamp::HasAlpha() const
```

AST · строки 55–55

```
55 Возвращает !!StampAlphaFunc
```

<a id="sym-669154"></a>

## FSculptBrushStamp::FSculptBrushStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 57 · function

```
FSculptBrushStamp::FSculptBrushStamp()
```

AST · строки 57–60

```
59 Записывает в TimeStamp значение FDateTime::Now()
```

<a id="sym-669155"></a>

## FMeshSculptFallofFunc::Evaluate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 77 · function

```
double FMeshSculptFallofFunc::Evaluate(const FSculptBrushStamp & StampInfo,const FVector3d & Position) const
```

Возвращает результат FalloffFunc с аргументами StampInfo, Position. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает FalloffFunc(StampInfo, Position)
```

<a id="sym-669156"></a>

## UMeshSculptBrushOpProps::GetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 91 · function

```
float UMeshSculptBrushOpProps::GetStrength()
```

AST · строки 91–91

```
91 Возвращает 1.0f
```

<a id="sym-669157"></a>

## UMeshSculptBrushOpProps::GetDepth

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 92 · function

```
float UMeshSculptBrushOpProps::GetDepth()
```

AST · строки 92–92

```
92 Возвращает 0.0f
```

<a id="sym-669158"></a>

## UMeshSculptBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 93 · function

```
float UMeshSculptBrushOpProps::GetFalloff()
```

AST · строки 93–93

```
93 Возвращает 0.5f
```

<a id="sym-669159"></a>

## UMeshSculptBrushOpProps::SetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 96 · function

```
void UMeshSculptBrushOpProps::SetStrength(float NewStrength)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-669160"></a>

## UMeshSculptBrushOpProps::SetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 97 · function

```
void UMeshSculptBrushOpProps::SetFalloff(float NewFalloff)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-669161"></a>

## UMeshSculptBrushOpProps::GetStrengthPressureEnabled

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 100 · function

```
bool UMeshSculptBrushOpProps::GetStrengthPressureEnabled()
```

AST · строки 100–100

```
100 Возвращает SupportsStrengthPressure() && bIsStrengthPressureEnabled
```

<a id="sym-669162"></a>

## UMeshSculptBrushOpProps::SupportsStrengthPressure

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 103 · function

```
bool UMeshSculptBrushOpProps::SupportsStrengthPressure()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–103

```
103 Возвращает false
```

<a id="sym-669163"></a>

## FMeshSculptBrushOp::~FMeshSculptBrushOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 187 · prototype

```
FMeshSculptBrushOp::~FMeshSculptBrushOp()
```

Явное объявление · строки 187–187

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-669164"></a>

## FMeshSculptBrushOp::GetPropertySetAs

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 192 · function

```
PropType * FMeshSculptBrushOp::GetPropertySetAs()
```

AST · строки 192–198

```
194 Вызывает ensure(PropertySet.IsValid())
195 Объявляет — PropType* CastResult = Cast<PropType>(PropertySet.Get());
196 Вызывает ensure(CastResult)
197 Возвращает CastResult
```

<a id="sym-669165"></a>

## FMeshSculptBrushOp::GetPropertySetAs

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 201 · function

```
const PropType * FMeshSculptBrushOp::GetPropertySetAs() const
```

AST · строки 201–207

```
203 Вызывает ensure(PropertySet.IsValid())
204 Объявляет — PropType* CastResult = Cast<PropType>(PropertySet.Get());
205 Вызывает ensure(CastResult)
206 Возвращает CastResult
```

<a id="sym-669166"></a>

## FMeshSculptBrushOp::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 213 · function

```
const FMeshSculptFallofFunc & FMeshSculptBrushOp::GetFalloff() const
```

Границы Ctags · строки 213–213

```
213 Возвращает *Falloff
```

<a id="sym-669167"></a>

## FMeshSculptBrushOp::ConfigureOptions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 215 · function

```
void FMeshSculptBrushOp::ConfigureOptions(const FSculptBrushOptions & Options)
```

Выполняет присваивание CurrentOptions из Options. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 215–218

```
217 Записывает в CurrentOptions значение Options
```

<a id="sym-669168"></a>

## FMeshSculptBrushOp::BeginStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 220 · function

```
void FMeshSculptBrushOp::BeginStroke(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & InitialVertices)
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-669169"></a>

## FMeshSculptBrushOp::EndStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 221 · function

```
void FMeshSculptBrushOp::EndStroke(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & FinalVertices)
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-669170"></a>

## FMeshSculptBrushOp::CancelStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 222 · function

```
void FMeshSculptBrushOp::CancelStroke()
```

AST · строки 222–222

```
222 Пустое тело функции.
```

<a id="sym-669171"></a>

## FMeshSculptBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 223 · prototype

```
void FMeshSculptBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewValuesOut)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-669172"></a>

## FMeshSculptBrushOp::GetBrushTargetType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 231 · function

```
ESculptBrushOpTargetType FMeshSculptBrushOp::GetBrushTargetType() const
```

AST · строки 231–234

```
233 Возвращает ESculptBrushOpTargetType::SculptMesh
```

<a id="sym-669173"></a>

## FMeshSculptBrushOp::GetBrushRegionType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 237 · function

```
EBrushRegionType FMeshSculptBrushOp::GetBrushRegionType() const
```

AST · строки 237–240

```
239 Возвращает EBrushRegionType::LocalSphere
```

<a id="sym-669174"></a>

## FMeshSculptBrushOp::GetStampAlignmentType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 243 · function

```
EStampAlignmentType FMeshSculptBrushOp::GetStampAlignmentType() const
```

AST · строки 243–250

```
245 Если (GetAlignStampToView())
247   Возвращает EStampAlignmentType::Camera
249 Возвращает EStampAlignmentType::HitNormal
```

<a id="sym-669175"></a>

## FMeshSculptBrushOp::GetAlignStampToView

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 253 · function

```
bool FMeshSculptBrushOp::GetAlignStampToView() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 253–256

```
255 Возвращает false
```

<a id="sym-669176"></a>

## FMeshSculptBrushOp::IgnoreZeroMovements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 258 · function

```
bool FMeshSculptBrushOp::IgnoreZeroMovements() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 258–261

```
260 Возвращает false
```

<a id="sym-669177"></a>

## FMeshSculptBrushOp::UseLastStampFrameOnZeroMovement

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 268 · function

```
bool FMeshSculptBrushOp::UseLastStampFrameOnZeroMovement() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 268–271

```
270 Возвращает false
```

<a id="sym-669178"></a>

## FMeshSculptBrushOp::GetReferencePlaneType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 275 · function

```
EReferencePlaneType FMeshSculptBrushOp::GetReferencePlaneType() const
```

AST · строки 275–278

```
277 Возвращает EReferencePlaneType::None
```

<a id="sym-669179"></a>

## FMeshSculptBrushOp::WantsStampRegionPlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 282 · function

```
bool FMeshSculptBrushOp::WantsStampRegionPlane() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 282–285

```
284 Возвращает false
```

<a id="sym-669180"></a>

## FMeshSculptBrushOp::UsesAlpha

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 287 · function

```
bool FMeshSculptBrushOp::UsesAlpha() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 287–290

```
289 Возвращает false
```

<a id="sym-669181"></a>

## FMeshSculptBrushOp::SupportsVariableSpacing

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 293 · function

```
bool FMeshSculptBrushOp::SupportsVariableSpacing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 293–296

```
295 Возвращает false
```

<a id="sym-669182"></a>

## FMeshSculptBrushOp::SupportsStrokeType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 298 · function

```
bool FMeshSculptBrushOp::SupportsStrokeType(EMeshSculptStrokeType StrokeType) const
```

AST · строки 298–310

```
300 Выбор ветви — switch (StrokeType)
302   Ветка EMeshSculptStrokeType::Airbrush
303   Ветка EMeshSculptStrokeType::Dots
304     Возвращает true
305   Ветка EMeshSculptStrokeType::Spacing
306     Возвращает false
307   Ветка default
308     Возвращает false
```

<a id="sym-669183"></a>

## FMeshSculptBrushOp::GetROIUpdateType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 312 · function

```
EROIUpdateType FMeshSculptBrushOp::GetROIUpdateType() const
```

AST · строки 312–315

```
314 Возвращает EROIUpdateType::UpdatePerStamp
```

<a id="sym-669184"></a>

## FMeshSculptBrushOp::GetStampInputMeshType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 317 · function

```
EStampInputMeshType FMeshSculptBrushOp::GetStampInputMeshType() const
```

AST · строки 317–320

```
319 Возвращает EStampInputMeshType::SculptMesh
```

<a id="sym-669185"></a>

## FMeshSculptBrushOpFactory::~FMeshSculptBrushOpFactory

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 329 · prototype

```
FMeshSculptBrushOpFactory::~FMeshSculptBrushOpFactory()
```

Явное объявление · строки 329–329

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-669186"></a>

## FMeshSculptBrushOpFactory::Build

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 330 · prototype

```
TUniquePtr<FMeshSculptBrushOp> FMeshSculptBrushOpFactory::Build()
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-669187"></a>

## TBasicMeshSculptBrushOpFactory::Build

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 337 · function

```
TUniquePtr<FMeshSculptBrushOp> TBasicMeshSculptBrushOpFactory::Build()
```

AST · строки 337–340

```
339 Возвращает MakeUnique<OpType>()
```

<a id="sym-669188"></a>

## FLambdaMeshSculptBrushOpFactory::FLambdaMeshSculptBrushOpFactory

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 349 · function

```
FLambdaMeshSculptBrushOpFactory::FLambdaMeshSculptBrushOpFactory()
```

AST · строки 349–351

```
350 Пустое тело функции.
```

<a id="sym-669189"></a>

## FLambdaMeshSculptBrushOpFactory::FLambdaMeshSculptBrushOpFactory

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 353 · function

```
FLambdaMeshSculptBrushOpFactory::FLambdaMeshSculptBrushOpFactory(TUniqueFunction<TUniquePtr<FMeshSculptBrushOp> (void)> BuildFuncIn)
```

Границы Ctags · строки 353–356

```
355 Записывает в BuildFunc значение MoveTemp(BuildFuncIn)
```

<a id="sym-669190"></a>

## FLambdaMeshSculptBrushOpFactory::Build

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshBrushOpBase.h, строка 358 · function

```
TUniquePtr<FMeshSculptBrushOp> FLambdaMeshSculptBrushOpFactory::Build()
```

Возвращает результат BuildFunc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает BuildFunc()
```

<a id="sym-669191"></a>

## UEraseSculptLayerBrushOpProps::GetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshEraseSculptLayerBrushOps.h, строка 27 · function

```
float UEraseSculptLayerBrushOpProps::GetStrength()
```

AST · строки 27–27

```
27 Возвращает Strength
```

<a id="sym-669192"></a>

## UEraseSculptLayerBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshEraseSculptLayerBrushOps.h, строка 28 · function

```
float UEraseSculptLayerBrushOpProps::GetFalloff()
```

AST · строки 28–28

```
28 Возвращает Falloff
```

<a id="sym-669193"></a>

## UEraseSculptLayerBrushOpProps::SupportsStrengthPressure

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshEraseSculptLayerBrushOps.h, строка 29 · function

```
bool UEraseSculptLayerBrushOpProps::SupportsStrengthPressure()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-669194"></a>

## FEraseSculptLayerBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshEraseSculptLayerBrushOps.h, строка 37 · function

```
void FEraseSculptLayerBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 37–85

```
39 Объявляет — static const double BrushSpeedTuning = 1.0;
40 Объявляет — double UsePower = Stamp.Power * Stamp.Radius * Stamp.DeltaTime * BrushSpeedTuning;
41 Объявляет — double MaxOffset = Stamp.Radius;
42 Если (!Mesh->HasAttributes())
44   Завершает вызов без значения
47 Объявляет — const UE::Geometry::FDynamicMeshSculptLayers* SculptLayers = Mesh->Attributes()->GetSculptLayers();
48 Если (!SculptLayers)
50   Завершает вызов без значения
53 Объявляет — int32 ActiveLayer = SculptLayers->GetActiveLayer();
54 Объявляет — TConstArrayView<double> LayerWeights = SculptLayers->GetLayerWeights();
56 Вызывает ParallelFor(Vertices.Num(), [this, &Mesh, &Stamp, &Vertices, &NewPositionsOut, UsePower, MaxOffset, SculptLayers, ActiveLayer, LayerWeights](int32 k) { int32 VertIdx = Vertices[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); FVector3d BasePos(0); for (int32 LayerIdx = 0, NumLayers = SculptLayers->NumLayers(); LayerIdx < NumLayers; ++LayerIdx) { if (LayerIdx != ActiveLayer) { FVector3d Offset; SculptLayers->GetLayer(LayerIdx)->GetValue(VertIdx, Offset); BasePos += Offset * LayerWeights[LayerIdx]; } } FVector3d MoveVec = (BasePos - OrigPos); double Falloff = GetFalloff().Evaluate(Stamp, OrigPos); double MoveDist = Falloff * UsePower; if (MoveVec.SquaredLength() < MoveDist * MoveDist) { NewPositionsOut[k] = BasePos; } else { UE::Geometry::Normalize(MoveVec); NewPositionsOut[k] = OrigPos + MoveDist * MoveVec; } })
```

<a id="sym-669195"></a>

## FEraseSculptLayerBrushOp::ApplyStamp::__anon76ada7510102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshEraseSculptLayerBrushOps.h, строка 57 · function

```
FEraseSculptLayerBrushOp::ApplyStamp::__anon76ada7510102(int32 k)
```

Лямбда AST · строки 57–84

```
56 Захват лямбды — [this, &Mesh, &Stamp, &Vertices, &NewPositionsOut, UsePower, MaxOffset, SculptLayers, ActiveLayer, LayerWeights]
58 Объявляет — int32 VertIdx = Vertices[k];
59 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
61 Объявляет — FVector3d BasePos(0);
62 Цикл — for (int32 LayerIdx = 0, NumLayers = SculptLayers->NumLayers(); LayerIdx < NumLayers; ++LayerIdx)
64   Если (LayerIdx != ActiveLayer)
66     Объявляет — FVector3d Offset;
67     Вызывает SculptLayers->GetLayer(LayerIdx)->GetValue(VertIdx, Offset)
68     Обновляет BasePos операцией += с Offset * LayerWeights[LayerIdx]
72 Объявляет — FVector3d MoveVec = (BasePos - OrigPos);
73 Объявляет — double Falloff = GetFalloff().Evaluate(Stamp, OrigPos);
74 Объявляет — double MoveDist = Falloff * UsePower;
75 Если (MoveVec.SquaredLength() < MoveDist * MoveDist)
77   Записывает в NewPositionsOut[k] значение BasePos
79 Иначе
81   Вызывает UE::Geometry::Normalize(MoveVec)
82   Записывает в NewPositionsOut[k] значение OrigPos + MoveDist * MoveVec
```

<a id="sym-669196"></a>

## FEraseSculptLayerBrushOp::GetBrushTargetType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshEraseSculptLayerBrushOps.h, строка 88 · function

```
ESculptBrushOpTargetType FEraseSculptLayerBrushOp::GetBrushTargetType() const
```

AST · строки 88–91

```
90 Возвращает ESculptBrushOpTargetType::SculptMesh
```

<a id="sym-669197"></a>

## FEraseSculptLayerBrushOp::IgnoreZeroMovements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshEraseSculptLayerBrushOps.h, строка 94 · function

```
bool FEraseSculptLayerBrushOp::IgnoreZeroMovements() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 94–97

```
96 Возвращает false
```

<a id="sym-669198"></a>

## FMeshTriangleGroupEditBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshGroupPaintBrushOps.h, строка 19 · function

```
void FMeshTriangleGroupEditBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewColorsOut)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 19–26

```
25 Вызывает check(false)
```

<a id="sym-669199"></a>

## FMeshTriangleGroupEditBrushOp::ApplyStampByTriangles

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshGroupPaintBrushOps.h, строка 29 · prototype

```
void FMeshTriangleGroupEditBrushOp::ApplyStampByTriangles(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Triangles,TArray<int32> & NewGroupsOut)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-669200"></a>

## UGroupEraseBrushOpProps::GetGroup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshGroupPaintBrushOps.h, строка 55 · function

```
int32 UGroupEraseBrushOpProps::GetGroup()
```

AST · строки 55–55

```
55 Возвращает Group
```

<a id="sym-669201"></a>

## UGroupEraseBrushOpProps::__anon2e6fef520102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshGroupPaintBrushOps.h, строка 58 · function

```
UGroupEraseBrushOpProps::__anon2e6fef520102()
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — []
58 Возвращает -1
```

<a id="sym-669202"></a>

## FGroupEraseBrushOp::ApplyStampByTriangles

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshGroupPaintBrushOps.h, строка 67 · function

```
void FGroupEraseBrushOp::ApplyStampByTriangles(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Triangles,TArray<int32> & NewGroupsOut)
```

AST · строки 67–94

```
73 Объявляет — const FVector3d& StampPos = Stamp.LocalFrame.Origin;
75 Объявляет — UGroupEraseBrushOpProps* Props = GetPropertySetAs<UGroupEraseBrushOpProps>();
76 Объявляет — int32 EraseGroup = (int32)Props->GetGroup();
77 Объявляет — bool bOnlyEraseCurrent = Props->bOnlyEraseCurrent;
78 Объявляет — int32 EraseCurrentGroup = Props->GetCurrentGroupLambda();
80 Объявляет — int32 NumTriangles = Triangles.Num();
81 Цикл — for (int32 k = 0; k < NumTriangles; ++k)
83   Объявляет — int32 TriIdx = Triangles[k];
84   Объявляет — int32 CurGroupID = Mesh->GetTriangleGroup(TriIdx);
85   Если (bOnlyEraseCurrent)
87     Записывает в NewGroupsOut[k] значение (CurGroupID == EraseCurrentGroup) ? EraseGroup : CurGroupID
89   Иначе
91     Записывает в NewGroupsOut[k] значение EraseGroup
```

<a id="sym-669203"></a>

## UGroupPaintBrushOpProps::GetGroup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshGroupPaintBrushOps.h, строка 113 · function

```
int32 UGroupPaintBrushOpProps::GetGroup()
```

AST · строки 113–113

```
113 Возвращает Group
```

<a id="sym-669204"></a>

## FGroupPaintBrushOp::ApplyStampByTriangles

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshGroupPaintBrushOps.h, строка 122 · function

```
void FGroupPaintBrushOp::ApplyStampByTriangles(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Triangles,TArray<int32> & NewGroupsOut)
```

AST · строки 122–148

```
128 Объявляет — const FVector3d& StampPos = Stamp.LocalFrame.Origin;
130 Объявляет — UGroupPaintBrushOpProps* Props = GetPropertySetAs<UGroupPaintBrushOpProps>();
131 Объявляет — int32 SetToGroup = (int32)Props->GetGroup();
132 Объявляет — bool bOnlyUngrouped = Props->bOnlyPaintUngrouped;
134 Объявляет — int32 NumTriangles = Triangles.Num();
135 Цикл — for ( int32 k = 0; k < NumTriangles; ++k)
137   Объявляет — int32 TriIdx = Triangles[k];
138   Объявляет — int32 OrigGroupID = Mesh->GetTriangleGroup(TriIdx);
139   Если (bOnlyUngrouped == false || OrigGroupID == 0)
141     Записывает в NewGroupsOut[k] значение SetToGroup
143   Иначе
145     Записывает в NewGroupsOut[k] значение OrigGroupID
```

<a id="sym-669205"></a>

## UInflateBrushOpProps::GetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshInflateBrushOps.h, строка 26 · function

```
float UInflateBrushOpProps::GetStrength()
```

AST · строки 26–26

```
26 Возвращает Strength
```

<a id="sym-669206"></a>

## UInflateBrushOpProps::SetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshInflateBrushOps.h, строка 27 · function

```
void UInflateBrushOpProps::SetStrength(float NewStrength)
```

AST · строки 27–27

```
27 Записывает в Strength значение FMathf::Clamp(NewStrength, 0.0f, 1.0f)
```

<a id="sym-669207"></a>

## UInflateBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshInflateBrushOps.h, строка 28 · function

```
float UInflateBrushOpProps::GetFalloff()
```

AST · строки 28–28

```
28 Возвращает Falloff
```

<a id="sym-669208"></a>

## UInflateBrushOpProps::SupportsStrengthPressure

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshInflateBrushOps.h, строка 29 · function

```
bool UInflateBrushOpProps::SupportsStrengthPressure()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-669209"></a>

## FInflateBrushOp::GetBrushTargetType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshInflateBrushOps.h, строка 40 · function

```
ESculptBrushOpTargetType FInflateBrushOp::GetBrushTargetType() const
```

AST · строки 40–43

```
42 Возвращает ESculptBrushOpTargetType::SculptMesh
```

<a id="sym-669210"></a>

## FInflateBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshInflateBrushOps.h, строка 45 · function

```
void FInflateBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 45–63

```
47 Объявляет — const FVector3d& StampPos = Stamp.LocalFrame.Origin;
49 Объявляет — double UsePower = Stamp.Direction * Stamp.Power * Stamp.Radius * Stamp.DeltaTime * BrushSpeedTuning;
51 Вызывает ParallelFor(Vertices.Num(), [&](int32 k) { int32 VertIdx = Vertices[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); FVector3d Normal = UE::Geometry::FMeshNormals::ComputeVertexNormal(*Mesh, VertIdx); FVector3d MoveVec = UsePower * Normal; double Falloff = GetFalloff().Evaluate(Stamp, OrigPos); FVector3d NewPos = OrigPos + Falloff * MoveVec; NewPositionsOut[k] = NewPos; })
```

<a id="sym-669211"></a>

## FInflateBrushOp::ApplyStamp::__anon1e59084c0102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshInflateBrushOps.h, строка 52 · function

```
FInflateBrushOp::ApplyStamp::__anon1e59084c0102(int32 k)
```

Лямбда AST · строки 52–62

```
51 Захват лямбды — [&]
53 Объявляет — int32 VertIdx = Vertices[k];
54 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
55 Объявляет — FVector3d Normal = UE::Geometry::FMeshNormals::ComputeVertexNormal(*Mesh, VertIdx);
56 Объявляет — FVector3d MoveVec = UsePower * Normal;
58 Объявляет — double Falloff = GetFalloff().Evaluate(Stamp, OrigPos);
60 Объявляет — FVector3d NewPos = OrigPos + Falloff * MoveVec;
61 Записывает в NewPositionsOut[k] значение NewPos
```

<a id="sym-669212"></a>

## UMoveBrushOpProps::GetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshMoveBrushOps.h, строка 28 · function

```
float UMoveBrushOpProps::GetStrength()
```

AST · строки 28–28

```
28 Возвращает Strength
```

<a id="sym-669213"></a>

## UMoveBrushOpProps::SetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshMoveBrushOps.h, строка 29 · function

```
void UMoveBrushOpProps::SetStrength(float NewStrength)
```

AST · строки 29–29

```
29 Записывает в Strength значение FMathf::Clamp(NewStrength, 0.0f, 1.0f)
```

<a id="sym-669214"></a>

## UMoveBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshMoveBrushOps.h, строка 30 · function

```
float UMoveBrushOpProps::GetFalloff()
```

AST · строки 30–30

```
30 Возвращает Falloff
```

<a id="sym-669215"></a>

## UMoveBrushOpProps::SupportsStrengthPressure

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshMoveBrushOps.h, строка 31 · function

```
bool UMoveBrushOpProps::SupportsStrengthPressure()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-669216"></a>

## FMoveBrushOp::BeginStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshMoveBrushOps.h, строка 46 · function

```
void FMoveBrushOp::BeginStroke(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & InitialVertices)
```

Выполняет присваивание FirstStamp из Stamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в FirstStamp значение Stamp
```

<a id="sym-669217"></a>

## FMoveBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshMoveBrushOps.h, строка 51 · function

```
void FMoveBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 51–79

```
53 Объявляет — FVector3d MoveVec = Stamp.LocalFrame.Origin - FirstStamp.LocalFrame.Origin;
55 Объявляет — UMoveBrushOpProps* Props = GetPropertySetAs<UMoveBrushOpProps>();
59 Если (Props->AxisFilters.AnyAxisFiltered())
61   Объявляет — FVector3d WorldMoveVec = Stamp.WorldFrame.Origin - FirstStamp.WorldFrame.Origin;
62   Записывает в WorldMoveVec значение MoveVec.Length() * UE::Geometry::Normalized(WorldMoveVec)
63   Записывает в WorldMoveVec.X значение (Props->AxisFilters.bAxisX) ? WorldMoveVec.X : 0
64   Записывает в WorldMoveVec.Y значение (Props->AxisFilters.bAxisY) ? WorldMoveVec.Y : 0
65   Записывает в WorldMoveVec.Z значение (Props->AxisFilters.bAxisZ) ? WorldMoveVec.Z : 0
66   Записывает в MoveVec значение FirstStamp.LocalFrame.FromFrameVector(FirstStamp.WorldFrame.ToFrameVector(WorldMoveVec))
69 Вызывает ParallelFor(Vertices.Num(), [&](int32 k) { int32 VertIdx = Vertices[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); double Falloff = GetFalloff().Evaluate(FirstStamp, OrigPos); FVector3d NewPos = OrigPos + Falloff * MoveVec; NewPositionsOut[k] = NewPos; })
```

<a id="sym-669218"></a>

## FMoveBrushOp::ApplyStamp::__anon4acbaee00102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshMoveBrushOps.h, строка 70 · function

```
FMoveBrushOp::ApplyStamp::__anon4acbaee00102(int32 k)
```

Лямбда AST · строки 70–78

```
69 Захват лямбды — [&]
71 Объявляет — int32 VertIdx = Vertices[k];
72 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
74 Объявляет — double Falloff = GetFalloff().Evaluate(FirstStamp, OrigPos);
76 Объявляет — FVector3d NewPos = OrigPos + Falloff * MoveVec;
77 Записывает в NewPositionsOut[k] значение NewPos
```

<a id="sym-669219"></a>

## FMoveBrushOp::GetBrushTargetType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshMoveBrushOps.h, строка 82 · function

```
ESculptBrushOpTargetType FMoveBrushOp::GetBrushTargetType() const
```

AST · строки 82–85

```
84 Возвращает ESculptBrushOpTargetType::ActivePlane
```

<a id="sym-669220"></a>

## FMoveBrushOp::IgnoreZeroMovements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshMoveBrushOps.h, строка 87 · function

```
bool FMoveBrushOp::IgnoreZeroMovements() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–90

```
89 Возвращает true
```

<a id="sym-669221"></a>

## FMoveBrushOp::GetROIUpdateType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshMoveBrushOps.h, строка 92 · function

```
EROIUpdateType FMoveBrushOp::GetROIUpdateType() const
```

AST · строки 92–95

```
94 Возвращает EROIUpdateType::UseInitial
```

<a id="sym-669222"></a>

## FMoveBrushOp::GetStampInputMeshType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshMoveBrushOps.h, строка 97 · function

```
EStampInputMeshType FMoveBrushOp::GetStampInputMeshType() const
```

AST · строки 97–100

```
99 Возвращает EStampInputMeshType::BaseMesh
```

<a id="sym-669223"></a>

## UPinchBrushOpProps::GetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPinchBrushOps.h, строка 33 · function

```
float UPinchBrushOpProps::GetStrength()
```

AST · строки 33–33

```
33 Возвращает Strength
```

<a id="sym-669224"></a>

## UPinchBrushOpProps::SetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPinchBrushOps.h, строка 34 · function

```
void UPinchBrushOpProps::SetStrength(float NewStrength)
```

AST · строки 34–34

```
34 Записывает в Strength значение FMathf::Clamp(NewStrength, 0.0f, 1.0f)
```

<a id="sym-669225"></a>

## UPinchBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPinchBrushOps.h, строка 35 · function

```
float UPinchBrushOpProps::GetFalloff()
```

AST · строки 35–35

```
35 Возвращает Falloff
```

<a id="sym-669226"></a>

## UPinchBrushOpProps::GetDepth

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPinchBrushOps.h, строка 36 · function

```
float UPinchBrushOpProps::GetDepth()
```

AST · строки 36–36

```
36 Возвращает Depth
```

<a id="sym-669227"></a>

## UPinchBrushOpProps::SupportsStrengthPressure

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPinchBrushOps.h, строка 37 · function

```
bool UPinchBrushOpProps::SupportsStrengthPressure()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-669228"></a>

## FPinchBrushOp::BeginStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPinchBrushOps.h, строка 50 · function

```
void FPinchBrushOp::BeginStroke(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & InitialVertices)
```

AST · строки 50–54

```
52 Записывает в LastSmoothBrushPosLocal значение Stamp.LocalFrame.Origin
53 Записывает в LastSmoothBrushNormalLocal значение Stamp.LocalFrame.Z()
```

<a id="sym-669229"></a>

## FPinchBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPinchBrushOps.h, строка 57 · function

```
void FPinchBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 57–101

```
60 Объявляет — FVector3d NewSmoothBrushPosLocal = UE::Geometry::Lerp(LastSmoothBrushPosLocal, Stamp.LocalFrame.Origin, 0.75);
61 Объявляет — FVector3d NewSmoothBrushNormal = UE::Geometry::Lerp(LastSmoothBrushNormalLocal, Stamp.LocalFrame.Z(), 0.75);
62 Вызывает UE::Geometry::Normalize(NewSmoothBrushNormal)
64 Объявляет — FVector3d MotionVec = NewSmoothBrushPosLocal - LastSmoothBrushPosLocal;
65 Объявляет — bool bHaveMotion = (MotionVec.Length() > FMathd::ZeroTolerance);
66 Вызывает UE::Geometry::Normalize(MotionVec)
67 Объявляет — UE::Geometry::FLine3d MoveLine(LastSmoothBrushPosLocal, MotionVec);
69 Объявляет — FVector3d DepthPosLocal = NewSmoothBrushPosLocal - (Stamp.Depth * Stamp.Radius * NewSmoothBrushNormal);
70 Объявляет — double UseSpeed = Stamp.Direction * Stamp.Radius * Stamp.Power * Stamp.DeltaTime * BrushSpeedTuning;
72 Записывает в LastSmoothBrushPosLocal значение NewSmoothBrushPosLocal
74 Объявляет — bool bLimitDrag = GetPropertySetAs<UPinchBrushOpProps>()->bPerpDamping;
76 Вызывает ParallelFor(Vertices.Num(), [&](int32 k) { int32 VertIdx = Vertices[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); FVector3d Delta = DepthPosLocal - OrigPos; UE::Geometry::Normalize(Delta); FVector3d MoveVec = Delta; // pinch uses 1/x falloff double Dist = UE::Geometry::Distance(OrigPos, NewSmoothBrushPosLocal); double NormalizedDistance = (Dist / Stamp.Radius) + 0.0001; double LinearFalloff = FMathd::Clamp(1.0 - NormalizedDistance, 0.0, 1.0); double InvFalloff = LinearFalloff * LinearFalloff * LinearFalloff; double UseFalloff = FMathd::Lerp(LinearFalloff, InvFalloff, Stamp.Falloff); if (bLimitDrag && bHaveMotion && UseFalloff < 0.7f) { double AnglePower = 1.0 - FMathd::Abs( UE::Geometry::Normalized(MoveVec).Dot(MotionVec)); UseFalloff *= AnglePower; } FVector3d NewPos = OrigPos + UseFalloff * UseSpeed * MoveVec; NewPositionsOut[k] = NewPos; })
```

<a id="sym-669230"></a>

## FPinchBrushOp::ApplyStamp::__anon5949607b0102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPinchBrushOps.h, строка 77 · function

```
FPinchBrushOp::ApplyStamp::__anon5949607b0102(int32 k)
```

Лямбда AST · строки 77–100

```
76 Захват лямбды — [&]
78 Объявляет — int32 VertIdx = Vertices[k];
79 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
81 Объявляет — FVector3d Delta = DepthPosLocal - OrigPos;
82 Вызывает UE::Geometry::Normalize(Delta)
83 Объявляет — FVector3d MoveVec = Delta;
86 Объявляет — double Dist = UE::Geometry::Distance(OrigPos, NewSmoothBrushPosLocal);
87 Объявляет — double NormalizedDistance = (Dist / Stamp.Radius) + 0.0001;
88 Объявляет — double LinearFalloff = FMathd::Clamp(1.0 - NormalizedDistance, 0.0, 1.0);
89 Объявляет — double InvFalloff = LinearFalloff * LinearFalloff * LinearFalloff;
90 Объявляет — double UseFalloff = FMathd::Lerp(LinearFalloff, InvFalloff, Stamp.Falloff);
92 Если (bLimitDrag && bHaveMotion && UseFalloff < 0.7f)
94   Объявляет — double AnglePower = 1.0 - FMathd::Abs( UE::Geometry::Normalized(MoveVec).Dot(MotionVec));
95   Обновляет UseFalloff операцией *= с AnglePower
98 Объявляет — FVector3d NewPos = OrigPos + UseFalloff * UseSpeed * MoveVec;
99 Записывает в NewPositionsOut[k] значение NewPos
```

<a id="sym-669231"></a>

## FPinchBrushOp::GetBrushTargetType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPinchBrushOps.h, строка 104 · function

```
ESculptBrushOpTargetType FPinchBrushOp::GetBrushTargetType() const
```

AST · строки 104–107

```
106 Возвращает ESculptBrushOpTargetType::TargetMesh
```

<a id="sym-669232"></a>

## UBasePlaneBrushOpProps::GetWhichSide

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPlaneBrushOps.h, строка 19 · function

```
EPlaneBrushSideMode UBasePlaneBrushOpProps::GetWhichSide()
```

AST · строки 19–19

```
19 Возвращает EPlaneBrushSideMode::BothSides
```

<a id="sym-669233"></a>

## UBasePlaneBrushOpProps::SupportsStrengthPressure

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPlaneBrushOps.h, строка 20 · function

```
bool UBasePlaneBrushOpProps::SupportsStrengthPressure()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-669234"></a>

## UPlaneBrushOpProps::GetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPlaneBrushOps.h, строка 44 · function

```
float UPlaneBrushOpProps::GetStrength()
```

AST · строки 44–44

```
44 Возвращает Strength
```

<a id="sym-669235"></a>

## UPlaneBrushOpProps::SetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPlaneBrushOps.h, строка 45 · function

```
void UPlaneBrushOpProps::SetStrength(float NewStrength)
```

AST · строки 45–45

```
45 Записывает в Strength значение FMathf::Clamp(NewStrength, 0.0f, 1.0f)
```

<a id="sym-669236"></a>

## UPlaneBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPlaneBrushOps.h, строка 46 · function

```
float UPlaneBrushOpProps::GetFalloff()
```

AST · строки 46–46

```
46 Возвращает Falloff
```

<a id="sym-669237"></a>

## UPlaneBrushOpProps::GetDepth

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPlaneBrushOps.h, строка 47 · function

```
float UPlaneBrushOpProps::GetDepth()
```

AST · строки 47–47

```
47 Возвращает Depth
```

<a id="sym-669238"></a>

## UPlaneBrushOpProps::GetWhichSide

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPlaneBrushOps.h, строка 48 · function

```
EPlaneBrushSideMode UPlaneBrushOpProps::GetWhichSide()
```

AST · строки 48–48

```
48 Возвращает WhichSide
```

<a id="sym-669239"></a>

## UViewAlignedPlaneBrushOpProps::GetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPlaneBrushOps.h, строка 73 · function

```
float UViewAlignedPlaneBrushOpProps::GetStrength()
```

AST · строки 73–73

```
73 Возвращает Strength
```

<a id="sym-669240"></a>

## UViewAlignedPlaneBrushOpProps::SetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPlaneBrushOps.h, строка 74 · function

```
void UViewAlignedPlaneBrushOpProps::SetStrength(float NewStrength)
```

AST · строки 74–74

```
74 Записывает в Strength значение FMathf::Clamp(NewStrength, 0.0f, 1.0f)
```

<a id="sym-669241"></a>

## UViewAlignedPlaneBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPlaneBrushOps.h, строка 75 · function

```
float UViewAlignedPlaneBrushOpProps::GetFalloff()
```

AST · строки 75–75

```
75 Возвращает Falloff
```

<a id="sym-669242"></a>

## UViewAlignedPlaneBrushOpProps::GetDepth

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPlaneBrushOps.h, строка 76 · function

```
float UViewAlignedPlaneBrushOpProps::GetDepth()
```

AST · строки 76–76

```
76 Возвращает Depth
```

<a id="sym-669243"></a>

## UViewAlignedPlaneBrushOpProps::GetWhichSide

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPlaneBrushOps.h, строка 77 · function

```
EPlaneBrushSideMode UViewAlignedPlaneBrushOpProps::GetWhichSide()
```

AST · строки 77–77

```
77 Возвращает WhichSide
```

<a id="sym-669244"></a>

## UFixedPlaneBrushOpProps::GetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPlaneBrushOps.h, строка 98 · function

```
float UFixedPlaneBrushOpProps::GetStrength()
```

AST · строки 98–98

```
98 Возвращает Strength
```

<a id="sym-669245"></a>

## UFixedPlaneBrushOpProps::SetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPlaneBrushOps.h, строка 99 · function

```
void UFixedPlaneBrushOpProps::SetStrength(float NewStrength)
```

AST · строки 99–99

```
99 Записывает в Strength значение FMathf::Clamp(NewStrength, 0.0f, 1.0f)
```

<a id="sym-669246"></a>

## UFixedPlaneBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPlaneBrushOps.h, строка 100 · function

```
float UFixedPlaneBrushOpProps::GetFalloff()
```

AST · строки 100–100

```
100 Возвращает Falloff
```

<a id="sym-669247"></a>

## UFixedPlaneBrushOpProps::GetWhichSide

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPlaneBrushOps.h, строка 101 · function

```
EPlaneBrushSideMode UFixedPlaneBrushOpProps::GetWhichSide()
```

AST · строки 101–101

```
101 Возвращает WhichSide
```

<a id="sym-669248"></a>

## FPlaneBrushOp::GetReferencePlaneType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPlaneBrushOps.h, строка 114 · function

```
EReferencePlaneType FPlaneBrushOp::GetReferencePlaneType() const
```

AST · строки 114–137

```
125 Если (ExactCast<UViewAlignedPlaneBrushOpProps>(PropertySet.Get()))
127   Возвращает EReferencePlaneType::InitialROI_ViewAligned
129 Иначе
129   Если (ExactCast<UFixedPlaneBrushOpProps>(PropertySet.Get()))
131     Возвращает EReferencePlaneType::WorkPlane
133   Иначе
135     Возвращает EReferencePlaneType::InitialROI
```

<a id="sym-669249"></a>

## FPlaneBrushOp::BeginStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPlaneBrushOps.h, строка 139 · function

```
void FPlaneBrushOp::BeginStroke(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & InitialVertices)
```

Выполняет присваивание StrokePlane из CurrentOptions.ConstantReferencePlane. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–142

```
141 Записывает в StrokePlane значение CurrentOptions.ConstantReferencePlane
```

<a id="sym-669250"></a>

## FPlaneBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPlaneBrushOps.h, строка 144 · function

```
void FPlaneBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 144–174

```
146 Объявляет — static const double PlaneSigns[3] = { 0, -1, 1 };
147 Объявляет — UBasePlaneBrushOpProps* Props = GetPropertySetAs<UBasePlaneBrushOpProps>();
148 Объявляет — double PlaneSign = PlaneSigns[(int32)Props->GetWhichSide()];
150 Объявляет — const FVector3d& StampPos = Stamp.LocalFrame.Origin;
152 Объявляет — double UseSpeed = Stamp.Power * Stamp.Radius * Stamp.DeltaTime * BrushSpeedTuning;
154 Вызывает ParallelFor(Vertices.Num(), [&](int32 k) { int32 VertIdx = Vertices[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); FVector3d PlanePos = StrokePlane.ToPlane(OrigPos, 2); FVector3d Delta = PlanePos - OrigPos; double Dot = Delta.Dot(StrokePlane.Z()); FVector3d NewPos = OrigPos; if (Dot * PlaneSign >= 0) { double Falloff = GetFalloff().Evaluate(Stamp, OrigPos); FVector3d MoveVec = Falloff * UseSpeed * Delta; double MaxDist = UE::Geometry::Normalize(Delta); NewPos = (MoveVec.SquaredLength() > MaxDist * MaxDist) ? PlanePos : (OrigPos + Falloff * MoveVec); } NewPositionsOut[k] = NewPos; })
```

<a id="sym-669251"></a>

## FPlaneBrushOp::ApplyStamp::__anon8d9575390102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshPlaneBrushOps.h, строка 155 · function

```
FPlaneBrushOp::ApplyStamp::__anon8d9575390102(int32 k)
```

Лямбда AST · строки 155–173

```
154 Захват лямбды — [&]
156 Объявляет — int32 VertIdx = Vertices[k];
157 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
158 Объявляет — FVector3d PlanePos = StrokePlane.ToPlane(OrigPos, 2);
159 Объявляет — FVector3d Delta = PlanePos - OrigPos;
161 Объявляет — double Dot = Delta.Dot(StrokePlane.Z());
162 Объявляет — FVector3d NewPos = OrigPos;
163 Если (Dot * PlaneSign >= 0)
165   Объявляет — double Falloff = GetFalloff().Evaluate(Stamp, OrigPos);
166   Объявляет — FVector3d MoveVec = Falloff * UseSpeed * Delta;
167   Объявляет — double MaxDist = UE::Geometry::Normalize(Delta);
168   Записывает в NewPos значение (MoveVec.SquaredLength() > MaxDist * MaxDist) ? PlanePos : (OrigPos + Falloff * MoveVec)
172 Записывает в NewPositionsOut[k] значение NewPos
```

<a id="sym-669252"></a>

## UStandardSculptBrushOpProps::GetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 26 · function

```
float UStandardSculptBrushOpProps::GetStrength()
```

AST · строки 26–26

```
26 Возвращает Strength
```

<a id="sym-669253"></a>

## UStandardSculptBrushOpProps::SetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 27 · function

```
void UStandardSculptBrushOpProps::SetStrength(float NewStrength)
```

AST · строки 27–27

```
27 Записывает в Strength значение FMathf::Clamp(NewStrength, 0.0f, 1.0f)
```

<a id="sym-669254"></a>

## UStandardSculptBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 28 · function

```
float UStandardSculptBrushOpProps::GetFalloff()
```

AST · строки 28–28

```
28 Возвращает Falloff
```

<a id="sym-669255"></a>

## UStandardSculptBrushOpProps::SupportsStrengthPressure

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 29 · function

```
bool UStandardSculptBrushOpProps::SupportsStrengthPressure()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-669256"></a>

## UE::Geometry::FSingleNormalSculptBrushOp::GetBrushTargetType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 41 · function

```
ESculptBrushOpTargetType UE::Geometry::FSingleNormalSculptBrushOp::GetBrushTargetType() const
```

AST · строки 41–45

```
44 Возвращает ESculptBrushOpTargetType::TargetMesh
```

<a id="sym-669257"></a>

## UE::Geometry::FSingleNormalSculptBrushOp::SupportsVariableSpacing

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 46 · function

```
bool UE::Geometry::FSingleNormalSculptBrushOp::SupportsVariableSpacing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–49

```
48 Возвращает true
```

<a id="sym-669258"></a>

## UE::Geometry::FSingleNormalSculptBrushOp::SupportsStrokeType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 51 · function

```
bool UE::Geometry::FSingleNormalSculptBrushOp::SupportsStrokeType(EMeshSculptStrokeType StrokeType) const
```

AST · строки 51–62

```
53 Выбор ветви — switch (StrokeType)
55   Ветка EMeshSculptStrokeType::Airbrush
56   Ветка EMeshSculptStrokeType::Dots
57   Ветка EMeshSculptStrokeType::Spacing
58     Возвращает true
59   Ветка default
60     Возвращает false
```

<a id="sym-669259"></a>

## UE::Geometry::FSingleNormalSculptBrushOp::UsesAlpha

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 64 · function

```
bool UE::Geometry::FSingleNormalSculptBrushOp::UsesAlpha() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–67

```
66 Возвращает true
```

<a id="sym-669260"></a>

## UE::Geometry::FSingleNormalSculptBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 69 · function

```
void UE::Geometry::FSingleNormalSculptBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 69–88

```
71 Объявляет — double UsePower = Stamp.Direction * Stamp.Power * Stamp.Radius * Stamp.DeltaTime * BrushSpeedTuning;
73 Объявляет — bool bHaveAlpha = Stamp.HasAlpha();
74 Объявляет — FVector3d OffsetDirection = Stamp.LocalFrame.Z();
76 Вызывает ParallelFor(Vertices.Num(), [this, Mesh, &Stamp, &Vertices, &NewPositionsOut, UsePower, bHaveAlpha, &OffsetDirection](int32 k) { int32 VertIdx = Vertices[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); double Alpha = (bHaveAlpha) ? Stamp.StampAlphaFunc(Stamp, OrigPos) : 1.0; FVector3d MoveVec = UsePower * OffsetDirection; double Falloff = GetFalloff().Evaluate(Stamp, OrigPos) * Alpha; FVector3d NewPos = OrigPos + Falloff * MoveVec; NewPositionsOut[k] = NewPos; })
```

<a id="sym-669261"></a>

## UE::Geometry::FSingleNormalSculptBrushOp::ApplyStamp::__anon10068ee40102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 77 · function

```
UE::Geometry::FSingleNormalSculptBrushOp::ApplyStamp::__anon10068ee40102(int32 k)
```

Лямбда AST · строки 77–87

```
76 Захват лямбды — [this, Mesh, &Stamp, &Vertices, &NewPositionsOut, UsePower, bHaveAlpha, &OffsetDirection]
78 Объявляет — int32 VertIdx = Vertices[k];
79 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
81 Объявляет — double Alpha = (bHaveAlpha) ? Stamp.StampAlphaFunc(Stamp, OrigPos) : 1.0;
83 Объявляет — FVector3d MoveVec = UsePower * OffsetDirection;
84 Объявляет — double Falloff = GetFalloff().Evaluate(Stamp, OrigPos) * Alpha;
85 Объявляет — FVector3d NewPos = OrigPos + Falloff * MoveVec;
86 Записывает в NewPositionsOut[k] значение NewPos
```

<a id="sym-669262"></a>

## FSurfaceSculptBrushOp::FSurfaceSculptBrushOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 104 · function

```
FSurfaceSculptBrushOp::FSurfaceSculptBrushOp(NearestQueryFuncType QueryFunc)
```

AST · строки 104–107

```
106 Записывает в BaseMeshNearestQueryFunc значение MoveTemp(QueryFunc)
```

<a id="sym-669263"></a>

## FSurfaceSculptBrushOp::GetBrushTargetType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 109 · function

```
ESculptBrushOpTargetType FSurfaceSculptBrushOp::GetBrushTargetType() const
```

AST · строки 109–112

```
111 Возвращает ESculptBrushOpTargetType::TargetMesh
```

<a id="sym-669264"></a>

## FSurfaceSculptBrushOp::SupportsVariableSpacing

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 113 · function

```
bool FSurfaceSculptBrushOp::SupportsVariableSpacing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 113–116

```
115 Возвращает true
```

<a id="sym-669265"></a>

## FSurfaceSculptBrushOp::SupportsStrokeType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 118 · function

```
bool FSurfaceSculptBrushOp::SupportsStrokeType(EMeshSculptStrokeType StrokeType) const
```

AST · строки 118–129

```
120 Выбор ветви — switch (StrokeType)
122   Ветка EMeshSculptStrokeType::Airbrush
123   Ветка EMeshSculptStrokeType::Dots
124   Ветка EMeshSculptStrokeType::Spacing
125     Возвращает true
126   Ветка default
127     Возвращает false
```

<a id="sym-669266"></a>

## FSurfaceSculptBrushOp::UsesAlpha

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 131 · function

```
bool FSurfaceSculptBrushOp::UsesAlpha() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 131–134

```
133 Возвращает true
```

<a id="sym-669267"></a>

## FSurfaceSculptBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 136 · function

```
void FSurfaceSculptBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 136–163

```
138 Объявляет — double UsePower = Stamp.Direction * Stamp.Power * Stamp.Radius * Stamp.DeltaTime * BrushSpeedTuning;
140 Объявляет — bool bHaveAlpha = Stamp.HasAlpha();
142 Вызывает ParallelFor(Vertices.Num(), [&](int32 k) { int32 VertIdx = Vertices[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); FVector3d BasePos, BaseNormal; bool bFoundBasePos = BaseMeshNearestQueryFunc(VertIdx, OrigPos, 4.0 * Stamp.Radius, BasePos, BaseNormal); if (bFoundBasePos == false) { NewPositionsOut[k] = OrigPos; } else { double Alpha = (bHaveAlpha) ? Stamp.StampAlphaFunc(Stamp, OrigPos) : 1.0; FVector3d MoveVec = UsePower * BaseNormal; double Falloff = GetFalloff().Evaluate(Stamp, OrigPos) * Alpha; FVector3d NewPos = OrigPos + Falloff * MoveVec; NewPositionsOut[k] = NewPos; } })
```

<a id="sym-669268"></a>

## FSurfaceSculptBrushOp::ApplyStamp::__anon10068ee40202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 143 · function

```
FSurfaceSculptBrushOp::ApplyStamp::__anon10068ee40202(int32 k)
```

Лямбда AST · строки 143–162

```
142 Захват лямбды — [&]
144 Объявляет — int32 VertIdx = Vertices[k];
145 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
147 Объявляет — FVector3d BasePos, BaseNormal;
148 Объявляет — bool bFoundBasePos = BaseMeshNearestQueryFunc(VertIdx, OrigPos, 4.0 * Stamp.Radius, BasePos, BaseNormal);
149 Если (bFoundBasePos == false)
151   Записывает в NewPositionsOut[k] значение OrigPos
153 Иначе
155   Объявляет — double Alpha = (bHaveAlpha) ? Stamp.StampAlphaFunc(Stamp, OrigPos) : 1.0;
157   Объявляет — FVector3d MoveVec = UsePower * BaseNormal;
158   Объявляет — double Falloff = GetFalloff().Evaluate(Stamp, OrigPos) * Alpha;
159   Объявляет — FVector3d NewPos = OrigPos + Falloff * MoveVec;
160   Записывает в NewPositionsOut[k] значение NewPos
```

<a id="sym-669269"></a>

## UViewAlignedSculptBrushOpProps::GetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 184 · function

```
float UViewAlignedSculptBrushOpProps::GetStrength()
```

AST · строки 184–184

```
184 Возвращает Strength
```

<a id="sym-669270"></a>

## UViewAlignedSculptBrushOpProps::SetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 185 · function

```
void UViewAlignedSculptBrushOpProps::SetStrength(float NewStrength)
```

AST · строки 185–185

```
185 Записывает в Strength значение FMathf::Clamp(NewStrength, 0.0f, 1.0f)
```

<a id="sym-669271"></a>

## UViewAlignedSculptBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 186 · function

```
float UViewAlignedSculptBrushOpProps::GetFalloff()
```

AST · строки 186–186

```
186 Возвращает Falloff
```

<a id="sym-669272"></a>

## UViewAlignedSculptBrushOpProps::SupportsStrengthPressure

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 187 · function

```
bool UViewAlignedSculptBrushOpProps::SupportsStrengthPressure()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 187–187

```
187 Возвращает true
```

<a id="sym-669273"></a>

## FViewAlignedSculptBrushOp::FViewAlignedSculptBrushOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 202 · function

```
FViewAlignedSculptBrushOp::FViewAlignedSculptBrushOp(NearestQueryFuncType QueryFunc)
```

AST · строки 202–205

```
204 Записывает в BaseMeshNearestQueryFunc значение MoveTemp(QueryFunc)
```

<a id="sym-669274"></a>

## FViewAlignedSculptBrushOp::GetBrushTargetType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 207 · function

```
ESculptBrushOpTargetType FViewAlignedSculptBrushOp::GetBrushTargetType() const
```

AST · строки 207–210

```
209 Возвращает ESculptBrushOpTargetType::TargetMesh
```

<a id="sym-669275"></a>

## FViewAlignedSculptBrushOp::GetAlignStampToView

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 212 · function

```
bool FViewAlignedSculptBrushOp::GetAlignStampToView() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 212–215

```
214 Возвращает true
```

<a id="sym-669276"></a>

## FViewAlignedSculptBrushOp::SupportsVariableSpacing

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 216 · function

```
bool FViewAlignedSculptBrushOp::SupportsVariableSpacing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 216–219

```
218 Возвращает true
```

<a id="sym-669277"></a>

## FViewAlignedSculptBrushOp::SupportsStrokeType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 220 · function

```
bool FViewAlignedSculptBrushOp::SupportsStrokeType(EMeshSculptStrokeType StrokeType) const
```

AST · строки 220–231

```
222 Выбор ветви — switch (StrokeType)
224   Ветка EMeshSculptStrokeType::Airbrush
225   Ветка EMeshSculptStrokeType::Dots
226   Ветка EMeshSculptStrokeType::Spacing
227     Возвращает true
228   Ветка default
229     Возвращает false
```

<a id="sym-669278"></a>

## FViewAlignedSculptBrushOp::UsesAlpha

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 232 · function

```
bool FViewAlignedSculptBrushOp::UsesAlpha() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 232–235

```
234 Возвращает true
```

<a id="sym-669279"></a>

## FViewAlignedSculptBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 237 · function

```
void FViewAlignedSculptBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 237–266

```
239 Объявляет — FVector3d StampNormal = Stamp.LocalFrame.Z();
241 Объявляет — double UsePower = Stamp.Direction * Stamp.Power * Stamp.Radius * Stamp.DeltaTime * BrushSpeedTuning;
243 Объявляет — bool bHaveAlpha = Stamp.HasAlpha();
245 Вызывает ParallelFor(Vertices.Num(), [&](int32 k) { int32 VertIdx = Vertices[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); FVector3d BasePos, BaseNormal; bool bFoundBasePos = BaseMeshNearestQueryFunc(VertIdx, OrigPos, 4.0 * Stamp.Radius, BasePos, BaseNormal); if (bFoundBasePos == false) { NewPositionsOut[k] = OrigPos; } else { double Alpha = (bHaveAlpha) ? Stamp.StampAlphaFunc(Stamp, OrigPos) : 1.0; FVector3d MoveVec = UsePower * StampNormal; double Falloff = GetFalloff().Evaluate(Stamp, OrigPos) * Alpha; FVector3d NewPos = OrigPos + Falloff * MoveVec; NewPositionsOut[k] = NewPos; } })
```

<a id="sym-669280"></a>

## FViewAlignedSculptBrushOp::ApplyStamp::__anon10068ee40302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 246 · function

```
FViewAlignedSculptBrushOp::ApplyStamp::__anon10068ee40302(int32 k)
```

Лямбда AST · строки 246–265

```
245 Захват лямбды — [&]
247 Объявляет — int32 VertIdx = Vertices[k];
248 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
250 Объявляет — FVector3d BasePos, BaseNormal;
251 Объявляет — bool bFoundBasePos = BaseMeshNearestQueryFunc(VertIdx, OrigPos, 4.0 * Stamp.Radius, BasePos, BaseNormal);
252 Если (bFoundBasePos == false)
254   Записывает в NewPositionsOut[k] значение OrigPos
256 Иначе
258   Объявляет — double Alpha = (bHaveAlpha) ? Stamp.StampAlphaFunc(Stamp, OrigPos) : 1.0;
260   Объявляет — FVector3d MoveVec = UsePower * StampNormal;
261   Объявляет — double Falloff = GetFalloff().Evaluate(Stamp, OrigPos) * Alpha;
262   Объявляет — FVector3d NewPos = OrigPos + Falloff * MoveVec;
263   Записывает в NewPositionsOut[k] значение NewPos
```

<a id="sym-669281"></a>

## USculptMaxBrushOpProps::GetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 300 · function

```
float USculptMaxBrushOpProps::GetStrength()
```

AST · строки 300–300

```
300 Возвращает Strength
```

<a id="sym-669282"></a>

## USculptMaxBrushOpProps::SetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 301 · function

```
void USculptMaxBrushOpProps::SetStrength(float NewStrength)
```

AST · строки 301–301

```
301 Записывает в Strength значение FMathf::Clamp(NewStrength, 0.0f, 1.0f)
```

<a id="sym-669283"></a>

## USculptMaxBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 302 · function

```
float USculptMaxBrushOpProps::GetFalloff()
```

AST · строки 302–302

```
302 Возвращает Falloff
```

<a id="sym-669284"></a>

## USculptMaxBrushOpProps::SupportsStrengthPressure

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 303 · function

```
bool USculptMaxBrushOpProps::SupportsStrengthPressure()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 303–303

```
303 Возвращает true
```

<a id="sym-669285"></a>

## UE::Geometry::FSingleNormalMaxSculptBrushOp::FSingleNormalMaxSculptBrushOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 318 · function

```
UE::Geometry::FSingleNormalMaxSculptBrushOp::FSingleNormalMaxSculptBrushOp(NearestQueryFuncType QueryFunc)
```

AST · строки 318–321

```
320 Записывает в BaseMeshNearestQueryFunc значение MoveTemp(QueryFunc)
```

<a id="sym-669286"></a>

## UE::Geometry::FSingleNormalMaxSculptBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 323 · function

```
void UE::Geometry::FSingleNormalMaxSculptBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 323–362

```
325 Объявляет — double UsePower = Stamp.Direction * Stamp.Power * Stamp.Radius * Stamp.DeltaTime * BrushSpeedTuning;
327 Объявляет — USculptMaxBrushOpProps* Props = GetPropertySetAs<USculptMaxBrushOpProps>();
328 Объявляет — double MaxOffset = (Props->bUseFixedHeight) ? Props->FixedHeight : (Props->MaxHeight * Stamp.Radius);
330 Объявляет — bool bHaveAlpha = Stamp.HasAlpha();
331 Объявляет — FVector3d OffsetDirection = Stamp.LocalFrame.Z();
333 Вызывает ParallelFor(Vertices.Num(), [this, Mesh, &Stamp, &Vertices, &NewPositionsOut, UsePower, MaxOffset, bHaveAlpha, &OffsetDirection](int32 k) { int32 VertIdx = Vertices[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); FVector3d BasePos, BaseNormal; bool bFoundBasePos = BaseMeshNearestQueryFunc(VertIdx, OrigPos, 4.0 * Stamp.Radius, BasePos, BaseNormal); if (bFoundBasePos == false) { NewPositionsOut[k] = OrigPos; } else { double Alpha = (bHaveAlpha) ? Stamp.StampAlphaFunc(Stamp, OrigPos) : 1.0; FVector3d MoveVec = UsePower * OffsetDirection; double Falloff = GetFalloff().Evaluate(Stamp, OrigPos) * Alpha; FVector3d NewPos = OrigPos + Falloff * MoveVec; FVector3d DeltaPos = NewPos - BasePos; if (DeltaPos.SquaredLength() > MaxOffset * MaxOffset) { UE::Geometry::Normalize(DeltaPos); NewPos = BasePos + MaxOffset * DeltaPos; } NewPositionsOut[k] = NewPos; } })
```

<a id="sym-669287"></a>

## UE::Geometry::FSingleNormalMaxSculptBrushOp::ApplyStamp::__anon10068ee40402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 334 · function

```
UE::Geometry::FSingleNormalMaxSculptBrushOp::ApplyStamp::__anon10068ee40402(int32 k)
```

Лямбда AST · строки 334–361

```
333 Захват лямбды — [this, Mesh, &Stamp, &Vertices, &NewPositionsOut, UsePower, MaxOffset, bHaveAlpha, &OffsetDirection]
335 Объявляет — int32 VertIdx = Vertices[k];
336 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
338 Объявляет — FVector3d BasePos, BaseNormal;
339 Объявляет — bool bFoundBasePos = BaseMeshNearestQueryFunc(VertIdx, OrigPos, 4.0 * Stamp.Radius, BasePos, BaseNormal);
340 Если (bFoundBasePos == false)
342   Записывает в NewPositionsOut[k] значение OrigPos
344 Иначе
346   Объявляет — double Alpha = (bHaveAlpha) ? Stamp.StampAlphaFunc(Stamp, OrigPos) : 1.0;
348   Объявляет — FVector3d MoveVec = UsePower * OffsetDirection;
349   Объявляет — double Falloff = GetFalloff().Evaluate(Stamp, OrigPos) * Alpha;
350   Объявляет — FVector3d NewPos = OrigPos + Falloff * MoveVec;
352   Объявляет — FVector3d DeltaPos = NewPos - BasePos;
353   Если (DeltaPos.SquaredLength() > MaxOffset * MaxOffset)
355     Вызывает UE::Geometry::Normalize(DeltaPos)
356     Записывает в NewPos значение BasePos + MaxOffset * DeltaPos
359   Записывает в NewPositionsOut[k] значение NewPos
```

<a id="sym-669288"></a>

## FSurfaceMaxSculptBrushOp::FSurfaceMaxSculptBrushOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 378 · function

```
FSurfaceMaxSculptBrushOp::FSurfaceMaxSculptBrushOp(NearestQueryFuncType QueryFunc)
```

AST · строки 378–381

```
380 Записывает в BaseMeshNearestQueryFunc значение MoveTemp(QueryFunc)
```

<a id="sym-669289"></a>

## FSurfaceMaxSculptBrushOp::GetBrushTargetType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 383 · function

```
ESculptBrushOpTargetType FSurfaceMaxSculptBrushOp::GetBrushTargetType() const
```

AST · строки 383–386

```
385 Возвращает ESculptBrushOpTargetType::TargetMesh
```

<a id="sym-669290"></a>

## FSurfaceMaxSculptBrushOp::SupportsVariableSpacing

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 387 · function

```
bool FSurfaceMaxSculptBrushOp::SupportsVariableSpacing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 387–390

```
389 Возвращает true
```

<a id="sym-669291"></a>

## FSurfaceMaxSculptBrushOp::SupportsStrokeType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 391 · function

```
bool FSurfaceMaxSculptBrushOp::SupportsStrokeType(EMeshSculptStrokeType StrokeType) const
```

AST · строки 391–402

```
393 Выбор ветви — switch (StrokeType)
395   Ветка EMeshSculptStrokeType::Airbrush
396   Ветка EMeshSculptStrokeType::Dots
397   Ветка EMeshSculptStrokeType::Spacing
398     Возвращает true
399   Ветка default
400     Возвращает false
```

<a id="sym-669292"></a>

## FSurfaceMaxSculptBrushOp::UsesAlpha

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 403 · function

```
bool FSurfaceMaxSculptBrushOp::UsesAlpha() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 403–406

```
405 Возвращает true
```

<a id="sym-669293"></a>

## FSurfaceMaxSculptBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 408 · function

```
void FSurfaceMaxSculptBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 408–446

```
410 Объявляет — double UsePower = Stamp.Direction * Stamp.Power * Stamp.Radius * Stamp.DeltaTime * BrushSpeedTuning;
412 Объявляет — USculptMaxBrushOpProps* Props = GetPropertySetAs<USculptMaxBrushOpProps>();
413 Объявляет — double MaxOffset = (Props->bUseFixedHeight) ? Props->FixedHeight : (Props->MaxHeight * Stamp.Radius);
415 Объявляет — bool bHaveAlpha = Stamp.HasAlpha();
417 Вызывает ParallelFor(Vertices.Num(), [&](int32 k) { int32 VertIdx = Vertices[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); FVector3d BasePos, BaseNormal; bool bFoundBasePos = BaseMeshNearestQueryFunc(VertIdx, OrigPos, 4.0 * Stamp.Radius, BasePos, BaseNormal); if (bFoundBasePos == false) { NewPositionsOut[k] = OrigPos; } else { double Alpha = (bHaveAlpha) ? Stamp.StampAlphaFunc(Stamp, OrigPos) : 1.0; FVector3d MoveVec = UsePower * BaseNormal; double Falloff = GetFalloff().Evaluate(Stamp, OrigPos) * Alpha; FVector3d NewPos = OrigPos + Falloff * MoveVec; FVector3d DeltaPos = NewPos - BasePos; if (DeltaPos.SquaredLength() > MaxOffset * MaxOffset) { UE::Geometry::Normalize(DeltaPos); NewPos = BasePos + MaxOffset * DeltaPos; } NewPositionsOut[k] = NewPos; } })
```

<a id="sym-669294"></a>

## FSurfaceMaxSculptBrushOp::ApplyStamp::__anon10068ee40502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptBrushOps.h, строка 418 · function

```
FSurfaceMaxSculptBrushOp::ApplyStamp::__anon10068ee40502(int32 k)
```

Лямбда AST · строки 418–445

```
417 Захват лямбды — [&]
419 Объявляет — int32 VertIdx = Vertices[k];
420 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
422 Объявляет — FVector3d BasePos, BaseNormal;
423 Объявляет — bool bFoundBasePos = BaseMeshNearestQueryFunc(VertIdx, OrigPos, 4.0 * Stamp.Radius, BasePos, BaseNormal);
424 Если (bFoundBasePos == false)
426   Записывает в NewPositionsOut[k] значение OrigPos
428 Иначе
430   Объявляет — double Alpha = (bHaveAlpha) ? Stamp.StampAlphaFunc(Stamp, OrigPos) : 1.0;
432   Объявляет — FVector3d MoveVec = UsePower * BaseNormal;
433   Объявляет — double Falloff = GetFalloff().Evaluate(Stamp, OrigPos) * Alpha;
434   Объявляет — FVector3d NewPos = OrigPos + Falloff * MoveVec;
436   Объявляет — FVector3d DeltaPos = NewPos - BasePos;
437   Если (DeltaPos.SquaredLength() > MaxOffset * MaxOffset)
439     Вызывает UE::Geometry::Normalize(DeltaPos)
440     Записывает в NewPos значение BasePos + MaxOffset * DeltaPos
443   Записывает в NewPositionsOut[k] значение NewPos
```

<a id="sym-669295"></a>

## FBrushToolRadius::InitializeWorldSizeRange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 77 · prototype

```
UE_API void FBrushToolRadius::InitializeWorldSizeRange(TInterval<float> Range,bool bValidateWorldRadius=true)
```

[Разбор связанной реализации](symbols-0668.md#sym-667587)

Комментарий исходника

```
Set the WorldSizeRange value and optionally clamp the WorldRadius based on this new range
```

<a id="sym-669296"></a>

## FBrushToolRadius::GetWorldRadius

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 79 · prototype

```
UE_API float FBrushToolRadius::GetWorldRadius() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667588)

Комментарий исходника

```
Return the set/calculated world-space radius for the current settings
```

<a id="sym-669297"></a>

## FBrushToolRadius::IncreaseRadius

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 81 · prototype

```
UE_API void FBrushToolRadius::IncreaseRadius(bool bSmallStep)
```

[Разбор связанной реализации](symbols-0668.md#sym-667589)

Комментарий исходника

```
Increase the current radius dimension by a fixed step (or a smaller fixed step)
```

<a id="sym-669298"></a>

## FBrushToolRadius::DecreaseRadius

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 83 · prototype

```
UE_API void FBrushToolRadius::DecreaseRadius(bool bSmallStep)
```

[Разбор связанной реализации](symbols-0668.md#sym-667590)

Комментарий исходника

```
Decrease the current radius dimension by a fixed step (or a smaller fixed step)
```

<a id="sym-669299"></a>

## UWorkPlaneProperties::RecenterGizmoIfFar

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 221 · function

```
void UWorkPlaneProperties::RecenterGizmoIfFar(FVector CenterPosition,double BoundsMaxDim,double TooFarDistance=1000)
```

AST · строки 221–229

```
223 Объявляет — double DistanceTolSq = (BoundsMaxDim + TooFarDistance) * (BoundsMaxDim + TooFarDistance);
224 Если (FVector::DistSquared(CenterPosition, Position) > DistanceTolSq)
226   Объявляет — FVector Normal = Rotation.GetAxisZ();
227   Записывает в Position значение CenterPosition - (CenterPosition - Position).ProjectOnToNormal(Normal)
```

<a id="sym-669300"></a>

## UMeshSculptToolBase::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 263 · prototype

```
UE_API void UMeshSculptToolBase::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0668.md#sym-667702)

<a id="sym-669301"></a>

## UMeshSculptToolBase::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 265 · prototype

```
UE_API void UMeshSculptToolBase::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0668.md#sym-667591)

<a id="sym-669302"></a>

## UMeshSculptToolBase::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 267 · prototype

```
UE_API void UMeshSculptToolBase::Setup()
```

[Разбор связанной реализации](symbols-0668.md#sym-667592)

<a id="sym-669303"></a>

## UMeshSculptToolBase::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 268 · prototype

```
UE_API void UMeshSculptToolBase::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667613)

<a id="sym-669304"></a>

## UMeshSculptToolBase::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 269 · prototype

```
UE_API void UMeshSculptToolBase::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0668.md#sym-667617)

<a id="sym-669305"></a>

## UMeshSculptToolBase::HitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 272 · prototype

```
UE_API bool UMeshSculptToolBase::HitTest(const FRay & Ray,FHitResult & OutHit)
```

[Разбор связанной реализации](symbols-0668.md#sym-667630)

Комментарий исходника

```
UMeshSurfacePointTool API
```

<a id="sym-669306"></a>

## UMeshSculptToolBase::OnBeginDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 273 · prototype

```
UE_API void UMeshSculptToolBase::OnBeginDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0668.md#sym-667631)

<a id="sym-669307"></a>

## UMeshSculptToolBase::OnUpdateDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 274 · prototype

```
UE_API void UMeshSculptToolBase::OnUpdateDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0668.md#sym-667632)

<a id="sym-669308"></a>

## UMeshSculptToolBase::OnEndDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 275 · prototype

```
UE_API void UMeshSculptToolBase::OnEndDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0668.md#sym-667633)

<a id="sym-669309"></a>

## UMeshSculptToolBase::OnCancelDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 276 · prototype

```
UE_API void UMeshSculptToolBase::OnCancelDrag()
```

[Разбор связанной реализации](symbols-0668.md#sym-667634)

<a id="sym-669310"></a>

## UMeshSculptToolBase::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 280 · prototype

```
UE_API void UMeshSculptToolBase::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0668.md#sym-667616)

<a id="sym-669311"></a>

## UMeshSculptToolBase::OnCompleteSetup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 283 · prototype

```
UE_API void UMeshSculptToolBase::OnCompleteSetup()
```

[Разбор связанной реализации](symbols-0668.md#sym-667612)

<a id="sym-669312"></a>

## UMeshSculptToolBase::OnBeginStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 284 · function

```
void UMeshSculptToolBase::OnBeginStroke(const FRay & WorldRay)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 284–284

```
284 Вызывает check(false)
```

<a id="sym-669313"></a>

## UMeshSculptToolBase::OnEndStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 285 · function

```
void UMeshSculptToolBase::OnEndStroke()
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 285–285

```
285 Вызывает check(false)
```

<a id="sym-669314"></a>

## UMeshSculptToolBase::OnCancelStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 286 · function

```
void UMeshSculptToolBase::OnCancelStroke()
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 286–286

```
286 Вызывает check(false)
```

<a id="sym-669315"></a>

## UMeshSculptToolBase::GetLocalRay

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 307 · prototype

```
UE_API FRay3d UMeshSculptToolBase::GetLocalRay(const FRay & WorldRay) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667635)

<a id="sym-669316"></a>

## UMeshSculptToolBase::GetBrushSizePressureSensitivityEnabled

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 310 · prototype

```
UE_API bool UMeshSculptToolBase::GetBrushSizePressureSensitivityEnabled() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667636)

Комментарий исходника

```
Returns true if BrushSize Pressure Sensitivity is both supported by the tool and currently enabled.
```

<a id="sym-669317"></a>

## UMeshSculptToolBase::GetBrushStrengthPressureEnabled

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 314 · prototype

```
UE_API bool UMeshSculptToolBase::GetBrushStrengthPressureEnabled()
```

[Разбор связанной реализации](symbols-0668.md#sym-667637)

Комментарий исходника

```
Returns true if Pressure Sensitivity for Brush Strength is both supported by the tool and currently enabled.
```

<a id="sym-669318"></a>

## UMeshSculptToolBase::SetBrushStrengthPressureEnabled

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 316 · prototype

```
UE_API void UMeshSculptToolBase::SetBrushStrengthPressureEnabled(const bool bEnabled)
```

[Разбор связанной реализации](symbols-0668.md#sym-667638)

Комментарий исходника

```
Sets the Pressure Sensitivity for Brush Strength to be enabled/disabled
```

<a id="sym-669319"></a>

## UMeshSculptToolBase::GetSculptMeshComponent

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 322 · function

```
UBaseDynamicMeshComponent * UMeshSculptToolBase::GetSculptMeshComponent()
```

AST · строки 322–322

```
322 Вызывает check(false)
322 Возвращает nullptr
```

<a id="sym-669320"></a>

## UMeshSculptToolBase::GetSculptMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 324 · function

```
FDynamicMesh3 * UMeshSculptToolBase::GetSculptMesh()
```

AST · строки 324–324

```
324 Возвращает GetSculptMeshComponent()->GetMesh()
```

<a id="sym-669321"></a>

## UMeshSculptToolBase::GetSculptMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 325 · function

```
const FDynamicMesh3 * UMeshSculptToolBase::GetSculptMesh() const
```

AST · строки 325–325

```
325 Возвращает const_cast<UMeshSculptToolBase*>(this)->GetSculptMeshComponent()->GetMesh()
```

<a id="sym-669322"></a>

## UMeshSculptToolBase::GetBaseMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 327 · function

```
FDynamicMesh3 * UMeshSculptToolBase::GetBaseMesh()
```

AST · строки 327–327

```
327 Вызывает check(false)
327 Возвращает nullptr
```

<a id="sym-669323"></a>

## UMeshSculptToolBase::GetBaseMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 328 · function

```
const FDynamicMesh3 * UMeshSculptToolBase::GetBaseMesh() const
```

AST · строки 328–328

```
328 Вызывает check(false)
328 Возвращает nullptr
```

<a id="sym-669324"></a>

## UMeshSculptToolBase::SharesBrushPropertiesChanges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 331 · function

```
bool UMeshSculptToolBase::SharesBrushPropertiesChanges() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 331–331

```
331 Возвращает true
```

<a id="sym-669325"></a>

## UMeshSculptToolBase::GetPropertyCacheIdentifier

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 334 · prototype

```
UE_API FString UMeshSculptToolBase::GetPropertyCacheIdentifier() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667618)

Комментарий исходника

```
Should be overriden by subclasses so that settings are not shared across this tool and subclasses.
```

<a id="sym-669326"></a>

## UMeshSculptToolBase::InitializeSculptMeshComponent

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 340 · prototype

```
UE_API void UMeshSculptToolBase::InitializeSculptMeshComponent(UBaseDynamicMeshComponent * Component,AActor * Actor)
```

[Разбор связанной реализации](symbols-0668.md#sym-667619)

Комментарий исходника

```
Subclass calls this to set up editing component
```

<a id="sym-669327"></a>

## UMeshSculptToolBase::CommitResult

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 347 · prototype

```
UE_API void UMeshSculptToolBase::CommitResult(UBaseDynamicMeshComponent * Component,bool bModifiedTopology)
```

[Разбор связанной реализации](symbols-0668.md#sym-667614)

Комментарий исходника

```
Subclass can override this to change what results are written.
Default is to apply a default vertex positions update to the target object.
```

<a id="sym-669328"></a>

## UMeshSculptToolBase::FBrushTypeInfo::operator ==

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 359 · function

```
bool UMeshSculptToolBase::FBrushTypeInfo::operator ==(const FBrushTypeInfo & Other) const
```

AST · строки 359–363

```
361 Возвращает Other.Identifier == Identifier && Other.Name.EqualTo(Name)
```

<a id="sym-669329"></a>

## UMeshSculptToolBase::GetTypeHash

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 365 · function

```
uint32 UMeshSculptToolBase::GetTypeHash(const FBrushTypeInfo & Other)
```

AST · строки 365–368

```
367 Возвращает HashCombine(GetTypeHash(Other.Identifier), GetTypeHash(Other.Name.ToString()))
```

<a id="sym-669330"></a>

## UMeshSculptToolBase::GetRegisteredPrimaryBrushTypes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 370 · function

```
const TSet<FBrushTypeInfo> & UMeshSculptToolBase::GetRegisteredPrimaryBrushTypes() const
```

Границы Ctags · строки 370–370

```
370 Возвращает RegisteredPrimaryBrushTypes
```

<a id="sym-669331"></a>

## UMeshSculptToolBase::GetRegisteredSecondaryBrushTypes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 371 · function

```
const TSet<FBrushTypeInfo> & UMeshSculptToolBase::GetRegisteredSecondaryBrushTypes() const
```

Границы Ctags · строки 371–371

```
371 Возвращает RegisteredSecondaryBrushTypes
```

<a id="sym-669332"></a>

## UMeshSculptToolBase::RegisterBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 387 · prototype

```
UE_API void UMeshSculptToolBase::RegisterBrushType(int32 Identifier,FText Name,TUniquePtr<FMeshSculptBrushOpFactory> Factory,UMeshSculptBrushOpProps * PropSet)
```

[Разбор связанной реализации](symbols-0668.md#sym-667620)

<a id="sym-669333"></a>

## UMeshSculptToolBase::RegisterSecondaryBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 388 · prototype

```
UE_API void UMeshSculptToolBase::RegisterSecondaryBrushType(int32 Identifier,FText Name,TUniquePtr<FMeshSculptBrushOpFactory> Factory,UMeshSculptBrushOpProps * PropSet)
```

[Разбор связанной реализации](symbols-0668.md#sym-667621)

<a id="sym-669334"></a>

## UMeshSculptToolBase::SaveAllBrushTypeProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 390 · prototype

```
UE_API void UMeshSculptToolBase::SaveAllBrushTypeProperties(UInteractiveTool * SaveFromTool)
```

[Разбор связанной реализации](symbols-0668.md#sym-667622)

<a id="sym-669335"></a>

## UMeshSculptToolBase::RestoreAllBrushTypeProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 391 · prototype

```
UE_API void UMeshSculptToolBase::RestoreAllBrushTypeProperties(UInteractiveTool * RestoreToTool)
```

[Разбор связанной реализации](symbols-0668.md#sym-667623)

<a id="sym-669336"></a>

## UMeshSculptToolBase::SetActivePrimaryBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 402 · prototype

```
UE_API void UMeshSculptToolBase::SetActivePrimaryBrushType(int32 Identifier)
```

[Разбор связанной реализации](symbols-0668.md#sym-667624)

<a id="sym-669337"></a>

## UMeshSculptToolBase::SetActiveSecondaryBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 403 · prototype

```
UE_API void UMeshSculptToolBase::SetActiveSecondaryBrushType(int32 Identifier)
```

[Разбор связанной реализации](symbols-0668.md#sym-667625)

<a id="sym-669338"></a>

## UMeshSculptToolBase::GetActiveBrushOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 404 · prototype

```
UE_API TUniquePtr<FMeshSculptBrushOp> & UMeshSculptToolBase::GetActiveBrushOp()
```

[Разбор связанной реализации](symbols-0668.md#sym-667626)

<a id="sym-669339"></a>

## UMeshSculptToolBase::SetBrushOpPropsVisibility

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 405 · prototype

```
UE_API void UMeshSculptToolBase::SetBrushOpPropsVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-0668.md#sym-667627)

<a id="sym-669340"></a>

## UMeshSculptToolBase::GetRegisteredPrimaryFalloffTypes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 417 · function

```
const TArray<FFalloffTypeInfo> & UMeshSculptToolBase::GetRegisteredPrimaryFalloffTypes() const
```

Границы Ctags · строки 417–417

```
417 Возвращает RegisteredPrimaryFalloffTypes
```

<a id="sym-669341"></a>

## UMeshSculptToolBase::SetPrimaryFalloffType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 420 · prototype

```
UE_API void UMeshSculptToolBase::SetPrimaryFalloffType(EMeshSculptFalloffType Falloff)
```

[Разбор связанной реализации](symbols-0668.md#sym-667629)

Комментарий исходника

```
Set the active falloff type for the primary brush
```

<a id="sym-669342"></a>

## UMeshSculptToolBase::RegisterStandardFalloffTypes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 426 · prototype

```
UE_API void UMeshSculptToolBase::RegisterStandardFalloffTypes()
```

[Разбор связанной реализации](symbols-0668.md#sym-667628)

<a id="sym-669343"></a>

## UMeshSculptToolBase::InitializeBrushSizeRange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 435 · prototype

```
UE_API void UMeshSculptToolBase::InitializeBrushSizeRange(const UE::Geometry::FAxisAlignedBox3d & TargetBounds)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 154](symbols-0668.md#sym-667116) · [строка 259](symbols-0668.md#sym-667238) · [строка 271](symbols-0668.md#sym-667357)

<a id="sym-669344"></a>

## UMeshSculptToolBase::CalculateBrushRadius

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 436 · prototype

```
UE_API void UMeshSculptToolBase::CalculateBrushRadius()
```

[Разбор связанной реализации](symbols-0668.md#sym-667669)

<a id="sym-669345"></a>

## UMeshSculptToolBase::GetActiveBrushRadius

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 437 · prototype

```
UE_API double UMeshSculptToolBase::GetActiveBrushRadius()
```

[Разбор связанной реализации](symbols-0668.md#sym-667670)

<a id="sym-669346"></a>

## UMeshSculptToolBase::GetCurrentBrushRadius

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 438 · function

```
double UMeshSculptToolBase::GetCurrentBrushRadius() const
```

AST · строки 438–438

```
438 Возвращает CurrentBrushRadius
```

<a id="sym-669347"></a>

## UMeshSculptToolBase::GetCurrentBrushFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 441 · function

```
double UMeshSculptToolBase::GetCurrentBrushFalloff() const
```

AST · строки 441–441

```
441 Возвращает CurrentBrushFalloff
```

<a id="sym-669348"></a>

## UMeshSculptToolBase::GetActivePressure

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 444 · function

```
double UMeshSculptToolBase::GetActivePressure() const
```

AST · строки 444–444

```
444 Возвращает ActivePressure
```

<a id="sym-669349"></a>

## UMeshSculptToolBase::GetActiveBrushStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 447 · prototype

```
UE_API double UMeshSculptToolBase::GetActiveBrushStrength()
```

[Разбор связанной реализации](symbols-0668.md#sym-667671)

Комментарий исходника

```
returns brush strength, factoring in pressure sensitivity if applicable
```

<a id="sym-669350"></a>

## UMeshSculptToolBase::GetCurrentBrushStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 448 · prototype

```
UE_API double UMeshSculptToolBase::GetCurrentBrushStrength()
```

[Разбор связанной реализации](symbols-0668.md#sym-667672)

<a id="sym-669351"></a>

## UMeshSculptToolBase::GetCurrentBrushDepth

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 449 · prototype

```
UE_API double UMeshSculptToolBase::GetCurrentBrushDepth()
```

[Разбор связанной реализации](symbols-0668.md#sym-667673)

<a id="sym-669352"></a>

## UMeshSculptToolBase::IncreaseBrushRadiusAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 452 · prototype

```
UE_API void UMeshSculptToolBase::IncreaseBrushRadiusAction()
```

[Разбор связанной реализации](symbols-0668.md#sym-667674)

<a id="sym-669353"></a>

## UMeshSculptToolBase::DecreaseBrushRadiusAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 453 · prototype

```
UE_API void UMeshSculptToolBase::DecreaseBrushRadiusAction()
```

[Разбор связанной реализации](symbols-0668.md#sym-667675)

<a id="sym-669354"></a>

## UMeshSculptToolBase::IncreaseBrushRadiusSmallStepAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 454 · prototype

```
UE_API void UMeshSculptToolBase::IncreaseBrushRadiusSmallStepAction()
```

[Разбор связанной реализации](symbols-0668.md#sym-667676)

<a id="sym-669355"></a>

## UMeshSculptToolBase::DecreaseBrushRadiusSmallStepAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 455 · prototype

```
UE_API void UMeshSculptToolBase::DecreaseBrushRadiusSmallStepAction()
```

[Разбор связанной реализации](symbols-0668.md#sym-667677)

<a id="sym-669356"></a>

## UMeshSculptToolBase::IncreaseBrushSpeedAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 459 · function

```
void UMeshSculptToolBase::IncreaseBrushSpeedAction()
```

AST · строки 459–459

```
459 Пустое тело функции.
```

<a id="sym-669357"></a>

## UMeshSculptToolBase::DecreaseBrushSpeedAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 460 · function

```
void UMeshSculptToolBase::DecreaseBrushSpeedAction()
```

AST · строки 460–460

```
460 Пустое тело функции.
```

<a id="sym-669358"></a>

## UMeshSculptToolBase::NextBrushModeAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 461 · function

```
void UMeshSculptToolBase::NextBrushModeAction()
```

AST · строки 461–461

```
461 Пустое тело функции.
```

<a id="sym-669359"></a>

## UMeshSculptToolBase::PreviousBrushModeAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 462 · function

```
void UMeshSculptToolBase::PreviousBrushModeAction()
```

AST · строки 462–462

```
462 Пустое тело функции.
```

<a id="sym-669360"></a>

## UMeshSculptToolBase::GetWorldSpaceFocusBox

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 467 · prototype

```
UE_API FBox UMeshSculptToolBase::GetWorldSpaceFocusBox()
```

[Разбор связанной реализации](symbols-0668.md#sym-667678)

Комментарий исходника

```
IInteractiveToolCameraFocusAPI override to focus on brush w/ 'F'
```

<a id="sym-669361"></a>

## UMeshSculptToolBase::GetBrushFrameWorld

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 480 · function

```
const FFrame3d & UMeshSculptToolBase::GetBrushFrameWorld() const
```

Границы Ctags · строки 480–480

```
480 Возвращает LastBrushFrameWorld
```

<a id="sym-669362"></a>

## UMeshSculptToolBase::GetBrushFrameLocal

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 481 · function

```
const FFrame3d & UMeshSculptToolBase::GetBrushFrameLocal() const
```

Границы Ctags · строки 481–481

```
481 Возвращает LastBrushFrameLocal
```

<a id="sym-669363"></a>

## UMeshSculptToolBase::GetBrushTriangleID

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 482 · function

```
int32 UMeshSculptToolBase::GetBrushTriangleID() const
```

AST · строки 482–482

```
482 Возвращает LastBrushTriangleID
```

<a id="sym-669364"></a>

## UMeshSculptToolBase::UpdateBrushFrameWorld

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 483 · prototype

```
UE_API void UMeshSculptToolBase::UpdateBrushFrameWorld(const FVector3d & NewPosition,const FVector3d & NewNormal)
```

[Разбор связанной реализации](symbols-0668.md#sym-667639)

<a id="sym-669365"></a>

## UMeshSculptToolBase::AlignBrushToView

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 484 · prototype

```
UE_API void UMeshSculptToolBase::AlignBrushToView()
```

[Разбор связанной реализации](symbols-0668.md#sym-667640)

<a id="sym-669366"></a>

## UMeshSculptToolBase::GetBrushCanHitBackFaces

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 486 · function

```
bool UMeshSculptToolBase::GetBrushCanHitBackFaces() const
```

AST · строки 486–486

```
486 Возвращает BrushProperties->bHitBackFaces
```

<a id="sym-669367"></a>

## UMeshSculptToolBase::FindHitSculptMeshTriangle

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 495 · function

```
int32 UMeshSculptToolBase::FindHitSculptMeshTriangle(const FRay3d & LocalRay)
```

Возвращает результат FindHitSculptMeshTriangleConst с аргументами LocalRay. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–495

```
495 Возвращает FindHitSculptMeshTriangleConst(LocalRay)
```

<a id="sym-669368"></a>

## UMeshSculptToolBase::FindHitSculptMeshTriangleConst

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 497 · function

```
int32 UMeshSculptToolBase::FindHitSculptMeshTriangleConst(const FRay3d & LocalRay) const
```

AST · строки 497–497

```
497 Вызывает check(false)
497 Возвращает IndexConstants::InvalidID
```

<a id="sym-669369"></a>

## UMeshSculptToolBase::FindHitTargetMeshTriangle

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 499 · function

```
int32 UMeshSculptToolBase::FindHitTargetMeshTriangle(const FRay3d & LocalRay)
```

Возвращает результат FindHitTargetMeshTriangleConst с аргументами LocalRay. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–499

```
499 Возвращает FindHitTargetMeshTriangleConst(LocalRay)
```

<a id="sym-669370"></a>

## UMeshSculptToolBase::FindHitTargetMeshTriangleConst

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 501 · function

```
int32 UMeshSculptToolBase::FindHitTargetMeshTriangleConst(const FRay3d & LocalRay) const
```

AST · строки 501–501

```
501 Вызывает check(false)
501 Возвращает IndexConstants::InvalidID
```

<a id="sym-669371"></a>

## UMeshSculptToolBase::ProjectWorldRayOnActivePlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 503 · prototype

```
bool UMeshSculptToolBase::ProjectWorldRayOnActivePlane(const FRay & WorldRay,FVector3d & ProjectedPosition,FVector3d & ProjectedNormal) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667642)

<a id="sym-669372"></a>

## UMeshSculptToolBase::ProjectWorldRayOnTargetMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 504 · prototype

```
bool UMeshSculptToolBase::ProjectWorldRayOnTargetMesh(const FRay & WorldRay,bool bFallbackToViewPlane,FVector3d & ProjectedPosition,FVector3d & ProjectedNormal,int32 & HitTriangle) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667643)

<a id="sym-669373"></a>

## UMeshSculptToolBase::ProjectWorldRayOnSculptMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 505 · prototype

```
bool UMeshSculptToolBase::ProjectWorldRayOnSculptMesh(const FRay & WorldRay,bool bFallbackToViewPlane,FVector3d & ProjectedPosition,FVector3d & ProjectedNormal,int32 & HitTriangle) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667644)

<a id="sym-669374"></a>

## UMeshSculptToolBase::UpdateBrushPositionOnActivePlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 507 · prototype

```
UE_API bool UMeshSculptToolBase::UpdateBrushPositionOnActivePlane(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0668.md#sym-667645)

<a id="sym-669375"></a>

## UMeshSculptToolBase::UpdateBrushPositionOnTargetMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 508 · prototype

```
UE_API bool UMeshSculptToolBase::UpdateBrushPositionOnTargetMesh(const FRay & WorldRay,bool bFallbackToViewPlane)
```

[Разбор связанной реализации](symbols-0668.md#sym-667646)

<a id="sym-669376"></a>

## UMeshSculptToolBase::UpdateBrushPositionOnSculptMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 509 · prototype

```
UE_API bool UMeshSculptToolBase::UpdateBrushPositionOnSculptMesh(const FRay & WorldRay,bool bFallbackToViewPlane)
```

[Разбор связанной реализации](symbols-0668.md#sym-667647)

<a id="sym-669377"></a>

## UMeshSculptToolBase::UpdateHitSculptMeshTriangle

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 517 · function

```
void UMeshSculptToolBase::UpdateHitSculptMeshTriangle(int32 TriangleID,const FRay3d & LocalRay)
```

Границы Ctags · строки 517–517

```
517 Пустое тело функции.
```

<a id="sym-669378"></a>

## UMeshSculptToolBase::UpdateHitTargetMeshTriangle

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 525 · function

```
void UMeshSculptToolBase::UpdateHitTargetMeshTriangle(int32 TriangleID,const FRay3d & LocalRay)
```

Границы Ctags · строки 525–525

```
525 Пустое тело функции.
```

<a id="sym-669379"></a>

## UMeshSculptToolBase::UpdateBrushTargetPlaneFromHit

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 532 · prototype

```
UE_API void UMeshSculptToolBase::UpdateBrushTargetPlaneFromHit(const FRay & WorldRay,const FHitResult & Hit)
```

[Разбор связанной реализации](symbols-0668.md#sym-667641)

<a id="sym-669380"></a>

## UMeshSculptToolBase::SaveActiveStrokeModifiers

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 542 · prototype

```
UE_API void UMeshSculptToolBase::SaveActiveStrokeModifiers()
```

[Разбор связанной реализации](symbols-0668.md#sym-667648)

<a id="sym-669381"></a>

## UMeshSculptToolBase::InStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 543 · function

```
bool UMeshSculptToolBase::InStroke() const
```

AST · строки 543–543

```
543 Возвращает bInStroke
```

<a id="sym-669382"></a>

## UMeshSculptToolBase::GetInSmoothingStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 544 · function

```
bool UMeshSculptToolBase::GetInSmoothingStroke() const
```

AST · строки 544–544

```
544 Возвращает bSmoothing
```

<a id="sym-669383"></a>

## UMeshSculptToolBase::GetInInvertStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 545 · function

```
bool UMeshSculptToolBase::GetInInvertStroke() const
```

AST · строки 545–545

```
545 Возвращает bInvert
```

<a id="sym-669384"></a>

## UMeshSculptToolBase::UpdateStampPendingState

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 565 · prototype

```
UE_API void UMeshSculptToolBase::UpdateStampPendingState()
```

[Разбор связанной реализации](symbols-0668.md#sym-667655)

Комментарий исходника

```
when in a stroke, this function determines when a new stamp should be emitted, based on spacing and flow rate settings
```

<a id="sym-669385"></a>

## UMeshSculptToolBase::ResetStrokeTime

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 572 · prototype

```
UE_API void UMeshSculptToolBase::ResetStrokeTime()
```

[Разбор связанной реализации](symbols-0668.md#sym-667662)

<a id="sym-669386"></a>

## UMeshSculptToolBase::AccumulateStrokeTime

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 573 · prototype

```
UE_API void UMeshSculptToolBase::AccumulateStrokeTime(float DeltaTime)
```

[Разбор связанной реализации](symbols-0668.md#sym-667663)

<a id="sym-669387"></a>

## UMeshSculptToolBase::UpdateHoverStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 596 · prototype

```
UE_API void UMeshSculptToolBase::UpdateHoverStamp(const FFrame3d & StampFrameWorld)
```

[Разбор связанной реализации](symbols-0668.md#sym-667649)

<a id="sym-669388"></a>

## UMeshSculptToolBase::IsStampPending

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 597 · function

```
bool UMeshSculptToolBase::IsStampPending() const
```

AST · строки 597–597

```
597 Возвращает bIsStampPending
```

<a id="sym-669389"></a>

## UMeshSculptToolBase::GetPendingStampRayWorld

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 598 · function

```
const FRay & UMeshSculptToolBase::GetPendingStampRayWorld() const
```

Границы Ctags · строки 598–598

```
598 Возвращает PendingStampRay
```

<a id="sym-669390"></a>

## UMeshSculptToolBase::GetStampTemporalFlowRate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 600 · prototype

```
UE_API float UMeshSculptToolBase::GetStampTemporalFlowRate() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667650)

Комментарий исходника

```
Temporal Flow Rate defines the frequency of stamp placement. 1 is max rate, 0 is no stamps. Defaults to BrushProperties->FlowRate, but subclasses can re-use that setting for other things
```

<a id="sym-669391"></a>

## UMeshSculptToolBase::ProcessPerTickStamps

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 602 · prototype

```
UE_API void UMeshSculptToolBase::ProcessPerTickStamps(TFunction<bool (const FRay & StampRay)> UpdateStampPosition,TFunction<void (int StampIndex,const FRay & StampRay)> ExecuteStampOperation)
```

[Разбор связанной реализации](symbols-0668.md#sym-667651)

<a id="sym-669392"></a>

## UMeshSculptToolBase::ProcessPerTickStamps

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 603 · prototype

```
UE_API void UMeshSculptToolBase::ProcessPerTickStamps(TFunction<bool (const FRay & StampRay)> UpdateStampPosition,TFunction<void (int StampCount)> PreExecuteStampsOperation,TFunction<void (int StampIndex,const FRay & StampRay)> ExecuteStampOperation,TFunction<void ()> PostExecuteStampsOperation)
```

[Разбор связанной реализации](symbols-0668.md#sym-667654)

<a id="sym-669393"></a>

## UMeshSculptToolBase::ComputeStampRegionPlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 610 · prototype

```
UE_API FFrame3d UMeshSculptToolBase::ComputeStampRegionPlane(const FFrame3d & StampFrame,const TArray<int32> & StampTriangles,bool bIgnoreDepth,bool bViewAligned,bool bInvDistFalloff=true)
```

[Разбор связанной реализации](symbols-0668.md#sym-667665)

<a id="sym-669394"></a>

## UMeshSculptToolBase::ComputeStampRegionPlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 611 · prototype

```
UE_API FFrame3d UMeshSculptToolBase::ComputeStampRegionPlane(const FFrame3d & StampFrame,const TSet<int32> & StampTriangles,bool bIgnoreDepth,bool bViewAligned,bool bInvDistFalloff=true)
```

[Разбор связанной реализации](symbols-0668.md#sym-667664)

<a id="sym-669395"></a>

## UMeshSculptToolBase::GetCurrentStrokeReferencePlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 618 · function

```
const FFrame3d & UMeshSculptToolBase::GetCurrentStrokeReferencePlane() const
```

Границы Ctags · строки 618–618

```
618 Возвращает StrokePlane
```

<a id="sym-669396"></a>

## UMeshSculptToolBase::UpdateStrokeReferencePlaneForROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 620 · prototype

```
UE_API void UMeshSculptToolBase::UpdateStrokeReferencePlaneForROI(const FFrame3d & StampFrame,const TArray<int32> & TriangleROI,bool bViewAligned)
```

[Разбор связанной реализации](symbols-0668.md#sym-667666)

<a id="sym-669397"></a>

## UMeshSculptToolBase::UpdateStrokeReferencePlaneFromWorkPlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 621 · prototype

```
UE_API void UMeshSculptToolBase::UpdateStrokeReferencePlaneFromWorkPlane()
```

[Разбор связанной реализации](symbols-0668.md#sym-667667)

<a id="sym-669398"></a>

## UMeshSculptToolBase::SetViewPropertiesEnabled

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 635 · prototype

```
UE_API void UMeshSculptToolBase::SetViewPropertiesEnabled(bool bNewValue)
```

[Разбор связанной реализации](symbols-0668.md#sym-667679)

<a id="sym-669399"></a>

## UMeshSculptToolBase::UpdateWireframeVisibility

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 636 · prototype

```
UE_API void UMeshSculptToolBase::UpdateWireframeVisibility(bool bNewValue)
```

[Разбор связанной реализации](symbols-0668.md#sym-667680)

<a id="sym-669400"></a>

## UMeshSculptToolBase::UpdateMaterialMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 637 · prototype

```
UE_API void UMeshSculptToolBase::UpdateMaterialMode(EMeshEditingMaterialModes NewMode)
```

[Разбор связанной реализации](symbols-0668.md#sym-667688)

<a id="sym-669401"></a>

## UMeshSculptToolBase::UpdateFlatShadingSetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 638 · prototype

```
UE_API void UMeshSculptToolBase::UpdateFlatShadingSetting(bool bNewValue)
```

[Разбор связанной реализации](symbols-0668.md#sym-667681)

<a id="sym-669402"></a>

## UMeshSculptToolBase::UpdateColorSetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 639 · prototype

```
UE_API void UMeshSculptToolBase::UpdateColorSetting(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-0668.md#sym-667682)

<a id="sym-669403"></a>

## UMeshSculptToolBase::UpdateTransparentColorSetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 640 · prototype

```
UE_API void UMeshSculptToolBase::UpdateTransparentColorSetting(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-0668.md#sym-667683)

<a id="sym-669404"></a>

## UMeshSculptToolBase::UpdateOpacitySetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 641 · prototype

```
UE_API void UMeshSculptToolBase::UpdateOpacitySetting(double Opacity)
```

[Разбор связанной реализации](symbols-0668.md#sym-667685)

<a id="sym-669405"></a>

## UMeshSculptToolBase::UpdateTwoSidedSetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 642 · prototype

```
UE_API void UMeshSculptToolBase::UpdateTwoSidedSetting(bool bOn)
```

[Разбор связанной реализации](symbols-0668.md#sym-667686)

<a id="sym-669406"></a>

## UMeshSculptToolBase::UpdateCustomMaterial

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 643 · prototype

```
UE_API void UMeshSculptToolBase::UpdateCustomMaterial(TWeakObjectPtr<UMaterialInterface> NewMaterial)
```

[Разбор связанной реализации](symbols-0668.md#sym-667687)

<a id="sym-669407"></a>

## UMeshSculptToolBase::UpdateImageSetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 644 · prototype

```
UE_API void UMeshSculptToolBase::UpdateImageSetting(UTexture2D * NewImage)
```

[Разбор связанной реализации](symbols-0668.md#sym-667684)

<a id="sym-669408"></a>

## UMeshSculptToolBase::InitializeIndicator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 653 · prototype

```
UE_API void UMeshSculptToolBase::InitializeIndicator()
```

[Разбор связанной реализации](symbols-0668.md#sym-667689)

Комментарий исходника

```
subclasses should call this to create indicator in their ::Setup()
```

<a id="sym-669409"></a>

## UMeshSculptToolBase::MakeBrushIndicatorMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 656 · prototype

```
UE_API UPreviewMesh * UMeshSculptToolBase::MakeBrushIndicatorMesh(UObject * Parent,UWorld * World)
```

[Разбор связанной реализации](symbols-0668.md#sym-667694)

Комментарий исходника

```
Called by InitializeIndicator to create a mesh for the brush ROI indicator. Default is sphere.
```

<a id="sym-669410"></a>

## UMeshSculptToolBase::ConfigureIndicator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 658 · prototype

```
UE_API void UMeshSculptToolBase::ConfigureIndicator(bool bVolumetric)
```

[Разбор связанной реализации](symbols-0668.md#sym-667691)

<a id="sym-669411"></a>

## UMeshSculptToolBase::GetIsVolumetricIndicator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 659 · prototype

```
UE_API bool UMeshSculptToolBase::GetIsVolumetricIndicator()
```

[Разбор связанной реализации](symbols-0668.md#sym-667690)

<a id="sym-669412"></a>

## UMeshSculptToolBase::SetIndicatorVisibility

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 661 · prototype

```
UE_API void UMeshSculptToolBase::SetIndicatorVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-0668.md#sym-667692)

<a id="sym-669413"></a>

## UMeshSculptToolBase::GetIndicatorVisibility

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 662 · prototype

```
UE_API bool UMeshSculptToolBase::GetIndicatorVisibility() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667693)

<a id="sym-669414"></a>

## UMeshSculptToolBase::SetupBrushEditBehaviorSetup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 664 · prototype

```
UE_API void UMeshSculptToolBase::SetupBrushEditBehaviorSetup(ULocalTwoAxisPropertyEditInputBehavior & OutBehavior)
```

[Разбор связанной реализации](symbols-0668.md#sym-667607)

<a id="sym-669415"></a>

## UMeshSculptToolBase::MapHorizontalBrushEditBehaviorToBrushSize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 666 · prototype

```
UE_API void UMeshSculptToolBase::MapHorizontalBrushEditBehaviorToBrushSize(ULocalTwoAxisPropertyEditInputBehavior & OutBehavior)
```

[Разбор связанной реализации](symbols-0668.md#sym-667608)

<a id="sym-669416"></a>

## UMeshSculptToolBase::UpdateWorkPlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 698 · prototype

```
UE_API void UMeshSculptToolBase::UpdateWorkPlane()
```

[Разбор связанной реализации](symbols-0668.md#sym-667695)

<a id="sym-669417"></a>

## UMeshSculptToolBase::ShowWorkPlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 699 · function

```
bool UMeshSculptToolBase::ShowWorkPlane() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 699–699

```
699 Возвращает false
```

<a id="sym-669418"></a>

## UMeshSculptToolBase::UpdateGizmoFromProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 708 · prototype

```
UE_API void UMeshSculptToolBase::UpdateGizmoFromProperties()
```

[Разбор связанной реализации](symbols-0668.md#sym-667700)

<a id="sym-669419"></a>

## UMeshSculptToolBase::PlaneTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 709 · prototype

```
UE_API void UMeshSculptToolBase::PlaneTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0668.md#sym-667697)

<a id="sym-669420"></a>

## UMeshSculptToolBase::SetFixedSculptPlaneFromWorldPos

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 719 · prototype

```
UE_API void UMeshSculptToolBase::SetFixedSculptPlaneFromWorldPos(const FVector & Position,const FVector & Normal,EPendingWorkPlaneUpdate UpdateType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667696)

<a id="sym-669421"></a>

## UMeshSculptToolBase::UpdateFixedSculptPlanePosition

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 720 · prototype

```
UE_API void UMeshSculptToolBase::UpdateFixedSculptPlanePosition(const FVector & Position)
```

[Разбор связанной реализации](symbols-0668.md#sym-667698)

<a id="sym-669422"></a>

## UMeshSculptToolBase::UpdateFixedSculptPlaneRotation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 721 · prototype

```
UE_API void UMeshSculptToolBase::UpdateFixedSculptPlaneRotation(const FQuat & Rotation)
```

[Разбор связанной реализации](symbols-0668.md#sym-667699)

<a id="sym-669423"></a>

## UMeshSculptToolBase::UpdateFixedPlaneGizmoVisibility

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptToolBase.h, строка 722 · prototype

```
UE_API void UMeshSculptToolBase::UpdateFixedPlaneGizmoVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-0668.md#sym-667701)

<a id="sym-669424"></a>

## UE::SculptUtil::RecalculateNormals_Overlay

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptUtil.h, строка 22 · prototype

```
void UE::SculptUtil::RecalculateNormals_Overlay(FDynamicMesh3 * Mesh,const TSet<int32> & ModifiedTris,TSet<int32> & ElementSetBuffer,TArray<int32> & NormalsBuffer)
```

[Разбор связанной реализации](symbols-0668.md#sym-667711)

Комментарий исходника

```
Recompute overlay normals for the overlay elements belonging to all the ModifiedTris. 
ElementSetBuffer and NormalsBuffer will be populated with all the normal overlay element IDs (you provide to allow for re-use of allocated memory)
```

<a id="sym-669425"></a>

## UE::SculptUtil::RecalculateNormals_PerVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptUtil.h, строка 28 · prototype

```
void UE::SculptUtil::RecalculateNormals_PerVertex(FDynamicMesh3 * Mesh,const TSet<int32> & ModifiedTris,TSet<int32> & VertexSetBuffer,TArray<int32> & NormalsBuffer)
```

[Разбор связанной реализации](symbols-0668.md#sym-667713)

Комментарий исходника

```
Recompute mesh vertex normals for the vertices belonging to all the ModifiedTris.
VertexSetBuffer and NormalsBuffer will be populated with all the vertex IDs (you provide to allow for re-use of allocated memory)
```

<a id="sym-669426"></a>

## UE::SculptUtil::RecalculateROINormals

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptUtil.h, строка 34 · prototype

```
void UE::SculptUtil::RecalculateROINormals(FDynamicMesh3 * Mesh,const TSet<int32> & TriangleROI,TSet<int32> & TempSetBuffer,TArray<int32> & NormalsBuffer,bool bForceVertex=false)
```

[Разбор связанной реализации](symbols-0668.md#sym-667715)

Комментарий исходника

```
Recompute normals for either the normals overlay or vertex normals of the mesh that belong to all the ModifiedTris
TempSetBuffer and NormalsBuffer will be populated with either the recomputed overlay element IDs or vertex IDs
```

<a id="sym-669427"></a>

## UE::SculptUtil::RecalculateNormals_Overlay

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptUtil.h, строка 43 · prototype

```
void UE::SculptUtil::RecalculateNormals_Overlay(FDynamicMesh3 * Mesh,const TSet<int32> & ModifiedTris,FUniqueIndexSet & ElementSetTemp)
```

[Разбор связанной реализации](symbols-0668.md#sym-667716)

Комментарий исходника

```
Recompute overlay normals for the overlay elements belonging to all the ModifiedTris.
ElementSetTemp will be populated with all the normal overlay element IDs (you provide to allow for re-use of allocated memory)
```

<a id="sym-669428"></a>

## UE::SculptUtil::RecalculateNormals_PerVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptUtil.h, строка 49 · prototype

```
void UE::SculptUtil::RecalculateNormals_PerVertex(FDynamicMesh3 * Mesh,const TSet<int32> & ModifiedTris,FUniqueIndexSet & VertexSetTemp)
```

[Разбор связанной реализации](symbols-0668.md#sym-667718)

Комментарий исходника

```
Recompute mesh vertex normals for the vertices belonging to all the ModifiedTris.
VertexSetTemp will be populated with all the vertex IDs (you provide to allow for re-use of allocated memory)
```

<a id="sym-669429"></a>

## UE::SculptUtil::RecalculateROINormals

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptUtil.h, строка 55 · prototype

```
void UE::SculptUtil::RecalculateROINormals(FDynamicMesh3 * Mesh,const TSet<int32> & TriangleROI,FUniqueIndexSet & IndexSetTemp,bool bForceVertex=false)
```

[Разбор связанной реализации](symbols-0668.md#sym-667720)

Комментарий исходника

```
Recompute normals for either the normals overlay or vertex normals of the mesh that belong to all the ModifiedTris
IndexSetTemp will be populated with either the recomputed overlay element IDs or vertex IDs
```

<a id="sym-669430"></a>

## UE::SculptUtil::PrecalculateNormalsROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptUtil.h, строка 63 · prototype

```
void UE::SculptUtil::PrecalculateNormalsROI(const FDynamicMesh3 * Mesh,const TArray<int32> & TriangleROI,FUniqueIndexSet & IndexSetTemp,bool & bIsOverlayElementsOut,bool bForceVertex=false)
```

[Разбор связанной реализации](symbols-0668.md#sym-667722)

Комментарий исходника

```
Precalculate IndexSetTemp for the modified TriangleROI, the indices will either be overlay normal element IDs, or vertex IDs
@param bIsOverlayElementsOut will be returned as true for overlay normals, false for vertex normals
```

<a id="sym-669431"></a>

## UE::SculptUtil::RecalculateROINormals

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptUtil.h, строка 69 · prototype

```
void UE::SculptUtil::RecalculateROINormals(FDynamicMesh3 * Mesh,const TArray<int32> & Indices,bool bIsOverlayElements)
```

[Разбор связанной реализации](symbols-0668.md#sym-667726)

Комментарий исходника

```
Recalculate either overlay normals or vertex normals for the given Indices
@param bIsOverlayElements if true, Indices is interpreted as overlay element IDs, otherwise as vertex IDs
```

<a id="sym-669432"></a>

## UE::SculptUtil::PrecalculateNormalsROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptUtil.h, строка 78 · prototype

```
void UE::SculptUtil::PrecalculateNormalsROI(const FDynamicMesh3 * Mesh,const TArray<int32> & TriangleROI,TArray<std::atomic<bool>> & ROIFlags,bool & bIsOverlayElementsOut,bool bForceVertex=false)
```

[Разбор связанной реализации](symbols-0668.md#sym-667729)

Комментарий исходника

```
Precalculate ROIFlags for the modified TriangleROI, the indices will either be overlay normal element IDs, or vertex IDs.
ROIFlags will be resized to either the max overlay element ID, or the max vertex ID, and indices in the ROI will be set to true
@param bIsOverlayElementsOut will be returned as true for overlay normals, false for vertex normals
```

<a id="sym-669433"></a>

## UE::SculptUtil::RecalculateROINormals

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptUtil.h, строка 85 · prototype

```
void UE::SculptUtil::RecalculateROINormals(FDynamicMesh3 * Mesh,TArray<std::atomic<bool>> & ROIFlags,bool bIsOverlayElements)
```

[Разбор связанной реализации](symbols-0668.md#sym-667732)

Комментарий исходника

```
Recalculate either overlay normals or vertex normals for the given indices that are true in ROIFlags
@param bIsOverlayElements if true, ROIFlags is interpreted as overlay element ID flags, otherwise as vertex IDs
```

<a id="sym-669434"></a>

## UE::SculptUtil::RecalculateROINormalForTriangles

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSculptUtil.h, строка 91 · prototype

```
void UE::SculptUtil::RecalculateROINormalForTriangles(FDynamicMesh3 * Mesh,TArray<int> Triangles,bool bIsOverlayElements)
```

[Разбор связанной реализации](symbols-0668.md#sym-667735)

Комментарий исходника

```
Recalculate either overlay normals or vertex normals for the given indices defined by a set of triangles
@param bIsOverlayElements if true, normals are computed on the overlay. Otherwise, they are computed as vertex normals
```

<a id="sym-669435"></a>

## UBaseSmoothBrushOpProps::GetPreserveUVFlow

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 18 · function

```
bool UBaseSmoothBrushOpProps::GetPreserveUVFlow()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–18

```
18 Возвращает false
```

<a id="sym-669436"></a>

## UBaseSmoothBrushOpProps::GetPolyGroupEdgesWeight

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 20 · function

```
float UBaseSmoothBrushOpProps::GetPolyGroupEdgesWeight()
```

AST · строки 20–20

```
20 Возвращает 0.f
```

<a id="sym-669437"></a>

## UBaseSmoothBrushOpProps::SupportsStrengthPressure

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 21 · function

```
bool UBaseSmoothBrushOpProps::SupportsStrengthPressure()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-669438"></a>

## UBaseSmoothBrushOpProps::GetIterations

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 22 · function

```
int32 UBaseSmoothBrushOpProps::GetIterations()
```

AST · строки 22–22

```
22 Возвращает 1
```

<a id="sym-669439"></a>

## USmoothBrushOpProps::GetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 50 · function

```
float USmoothBrushOpProps::GetStrength()
```

AST · строки 50–50

```
50 Возвращает Strength
```

<a id="sym-669440"></a>

## USmoothBrushOpProps::SetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 51 · function

```
void USmoothBrushOpProps::SetStrength(float NewStrength)
```

AST · строки 51–51

```
51 Записывает в Strength значение FMathf::Clamp(NewStrength, 0.0f, 1.0f)
```

<a id="sym-669441"></a>

## USmoothBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 52 · function

```
float USmoothBrushOpProps::GetFalloff()
```

AST · строки 52–52

```
52 Возвращает Falloff
```

<a id="sym-669442"></a>

## USmoothBrushOpProps::GetPreserveUVFlow

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 53 · function

```
bool USmoothBrushOpProps::GetPreserveUVFlow()
```

AST · строки 53–53

```
53 Возвращает bPreserveUVFlow
```

<a id="sym-669443"></a>

## USmoothBrushOpProps::GetPolyGroupEdgesWeight

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 54 · function

```
float USmoothBrushOpProps::GetPolyGroupEdgesWeight()
```

AST · строки 54–54

```
54 Возвращает (float)bFavorPolyGroupEdges
```

<a id="sym-669444"></a>

## USmoothBrushOpProps::GetIterations

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 55 · function

```
int32 USmoothBrushOpProps::GetIterations()
```

AST · строки 55–55

```
55 Возвращает Iterations
```

<a id="sym-669445"></a>

## USecondarySmoothBrushOpProps::GetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 84 · function

```
float USecondarySmoothBrushOpProps::GetStrength()
```

AST · строки 84–84

```
84 Возвращает Strength
```

<a id="sym-669446"></a>

## USecondarySmoothBrushOpProps::SetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 85 · function

```
void USecondarySmoothBrushOpProps::SetStrength(float NewStrength)
```

AST · строки 85–85

```
85 Записывает в Strength значение FMathf::Clamp(NewStrength, 0.0f, 1.0f)
```

<a id="sym-669447"></a>

## USecondarySmoothBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 86 · function

```
float USecondarySmoothBrushOpProps::GetFalloff()
```

AST · строки 86–86

```
86 Возвращает Falloff
```

<a id="sym-669448"></a>

## USecondarySmoothBrushOpProps::GetPreserveUVFlow

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 87 · function

```
bool USecondarySmoothBrushOpProps::GetPreserveUVFlow()
```

AST · строки 87–87

```
87 Возвращает bPreserveUVFlow
```

<a id="sym-669449"></a>

## USecondarySmoothBrushOpProps::GetPolyGroupEdgesWeight

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 88 · function

```
float USecondarySmoothBrushOpProps::GetPolyGroupEdgesWeight()
```

AST · строки 88–88

```
88 Возвращает (float)bFavorPolyGroupEdges
```

<a id="sym-669450"></a>

## USecondarySmoothBrushOpProps::GetIterations

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 89 · function

```
int32 USecondarySmoothBrushOpProps::GetIterations()
```

AST · строки 89–89

```
89 Возвращает Iterations
```

<a id="sym-669451"></a>

## FSmoothBrushOp::ApplyIterativeStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 99 · function

```
void FSmoothBrushOp::ApplyIterativeStamp(const FDynamicMesh3 * Mesh,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut,int32 NumIters,TFunctionRef<FVector3d (int32 Iter,FVector3d OrigPos,int32 VID,TFunctionRef<FVector3d (int32)> GetVertexFn)> GetStampVertPos)
```

AST · строки 99–139

```
102 Объявляет — TMap<int32, int32> VIDToIdx;
103 Если (NumIters > 0)
107   Вызывает VIDToIdx.Reserve(Vertices.Num())
108   Цикл — for (int32 Idx = 0; Idx < Vertices.Num(); ++Idx)
110     Вызывает VIDToIdx.Add(Vertices[Idx], Idx)
114 Объявляет — auto MeshVertPos = [&Mesh](int32 VID) { return Mesh->GetVertex(VID); };
115 Объявляет — auto BufferVertPos = [&Mesh, &VIDToIdx, &NewPositionsOut](int32 VID) { if (int32* Idx = VIDToIdx.Find(VID)) { return NewPositionsOut[*Idx]; } else { return Mesh->GetVertex(VID); } };
126 Цикл — for (int32 Iter = 0; Iter < NumIters; ++Iter)
128   Вызывает ParallelFor(Vertices.Num(), [&](int32 k) { int32 VertIdx = Vertices[k]; FVector3d OrigPos = Iter > 0 ? NewPositionsOut[k] : Mesh->GetVertex(VertIdx); TFunctionRef<FVector3d(int32)> GetVertexFn = Iter == 0 ? TFunctionRef<FVector3d(int32)>(MeshVertPos) : TFunctionRef<FVector3d(int32)>(BufferVertPos); NewPositionsOut[k] = GetStampVertPos(Iter, OrigPos, VertIdx, GetVertexFn); })
```

<a id="sym-669452"></a>

## FSmoothBrushOp::ApplyIterativeStamp::__anon1ff615010102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 114 · function

```
FSmoothBrushOp::ApplyIterativeStamp::__anon1ff615010102(int32 VID)
```

Лямбда AST · строки 114–114

```
114 Захват лямбды — [&Mesh]
114 Возвращает Mesh->GetVertex(VID)
```

<a id="sym-669453"></a>

## FSmoothBrushOp::ApplyIterativeStamp::__anon1ff615010202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 116 · function

```
FSmoothBrushOp::ApplyIterativeStamp::__anon1ff615010202(int32 VID)
```

Лямбда AST · строки 116–125

```
115 Захват лямбды — [&Mesh, &VIDToIdx, &NewPositionsOut]
117 Если (int32* Idx = VIDToIdx.Find(VID))
119   Возвращает NewPositionsOut[*Idx]
121 Иначе
123   Возвращает Mesh->GetVertex(VID)
```

<a id="sym-669454"></a>

## FSmoothBrushOp::ApplyIterativeStamp::__anon1ff615010302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 129 · function

```
FSmoothBrushOp::ApplyIterativeStamp::__anon1ff615010302(int32 k)
```

Лямбда AST · строки 129–137

```
128 Захват лямбды — [&]
130 Объявляет — int32 VertIdx = Vertices[k];
132 Объявляет — FVector3d OrigPos = Iter > 0 ? NewPositionsOut[k] : Mesh->GetVertex(VertIdx);
133 Объявляет — TFunctionRef<FVector3d(int32)> GetVertexFn = Iter == 0 ? TFunctionRef<FVector3d(int32)>(MeshVertPos) : TFunctionRef<FVector3d(int32)>(BufferVertPos);
136 Записывает в NewPositionsOut[k] значение GetStampVertPos(Iter, OrigPos, VertIdx, GetVertexFn)
```

<a id="sym-669455"></a>

## FSmoothBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 141 · function

```
void FSmoothBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 141–182

```
143 Объявляет — const FVector3d& StampPos = Stamp.LocalFrame.Origin;
144 Объявляет — bool bPreserveUVFlow = GetPropertySetAs<UBaseSmoothBrushOpProps>()->GetPreserveUVFlow();
145 Объявляет — int32 NumIters = GetPropertySetAs<UBaseSmoothBrushOpProps>()->GetIterations();
146 Вызывает ApplyIterativeStamp(Mesh, Vertices, NewPositionsOut, NumIters, [&](int32 Iter, FVector3d OrigPos, int32 VID, TFunctionRef<FVector3d(int32)> GetVertexFn)->FVector3d { double Falloff = GetFalloff().Evaluate(Stamp, OrigPos); FVector3d SmoothedPos = OrigPos; if (bPreserveUVFlow) { SmoothedPos = UE::Geometry::FMeshWeights::CotanCentroidSafe(*Mesh, VID, GetVertexFn, 10.0); } else { SmoothedPos = UE::Geometry::FMeshWeights::UniformCentroid(*Mesh, VID, GetVertexFn); } double PolyGroupEdgesWeight = (double)GetPropertySetAs<UBaseSmoothBrushOpProps>()->GetPolyGroupEdgesWeight(); if (PolyGroupEdgesWeight > 0 && Mesh->HasTriangleGroups()) { FVector3d PolyGroupNbrSum = FVector3d::Zero(); int32 FoundGroupEdges = 0; Mesh->EnumerateVertexEdges(VID, [&PolyGroupNbrSum, &FoundGroupEdges, &Mesh, &GetVertexFn, VID](int32 EID) { const FDynamicMesh3::FEdge& Edge = Mesh->GetEdgeRef(EID); if (Mesh->GetTriangleGroup(Edge.Tri.A) != Mesh->GetTriangleGroup(Edge.Tri.B)) { FoundGroupEdges++; PolyGroupNbrSum += GetVertexFn(Edge.Vert.OtherElement(VID)); } }); if (FoundGroupEdges > 0) { double UseGroupEdgeWeight = FMath::Min(1., PolyGroupEdgesWeight); SmoothedPos = UE::Geometry::Lerp(SmoothedPos, PolyGroupNbrSum / (double)FoundGroupEdges, UseGroupEdgeWeight); } } return UE::Geometry::Lerp(OrigPos, SmoothedPos, Falloff * Stamp.Power); })
```

<a id="sym-669456"></a>

## FSmoothBrushOp::ApplyStamp::__anon1ff615010402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 148 · function

```
FVector3d FSmoothBrushOp::ApplyStamp::__anon1ff615010402(int32 Iter, FVector3d OrigPos, int32 VID, TFunctionRef<FVector3d(int32)> GetVertexFn)
```

Лямбда AST · строки 148–181

```
147 Захват лямбды — [&]
149 Объявляет — double Falloff = GetFalloff().Evaluate(Stamp, OrigPos);
150 Объявляет — FVector3d SmoothedPos = OrigPos;
151 Если (bPreserveUVFlow)
153   Записывает в SmoothedPos значение UE::Geometry::FMeshWeights::CotanCentroidSafe(*Mesh, VID, GetVertexFn, 10.0)
155 Иначе
157   Записывает в SmoothedPos значение UE::Geometry::FMeshWeights::UniformCentroid(*Mesh, VID, GetVertexFn)
159 Объявляет — double PolyGroupEdgesWeight = (double)GetPropertySetAs<UBaseSmoothBrushOpProps>()->GetPolyGroupEdgesWeight();
160 Если (PolyGroupEdgesWeight > 0 && Mesh->HasTriangleGroups())
162   Объявляет — FVector3d PolyGroupNbrSum = FVector3d::Zero();
163   Объявляет — int32 FoundGroupEdges = 0;
164   Вызывает Mesh->EnumerateVertexEdges(VID, [&PolyGroupNbrSum, &FoundGroupEdges, &Mesh, &GetVertexFn, VID](int32 EID) { const FDynamicMesh3::FEdge& Edge = Mesh->GetEdgeRef(EID); if (Mesh->GetTriangleGroup(Edge.Tri.A) != Mesh->GetTriangleGroup(Edge.Tri.B)) { FoundGroupEdges++; PolyGroupNbrSum += GetVertexFn(Edge.Vert.OtherElement(VID)); } })
173   Если (FoundGroupEdges > 0)
175     Объявляет — double UseGroupEdgeWeight = FMath::Min(1., PolyGroupEdgesWeight);
176     Записывает в SmoothedPos значение UE::Geometry::Lerp(SmoothedPos, PolyGroupNbrSum / (double)FoundGroupEdges, UseGroupEdgeWeight)
180 Возвращает UE::Geometry::Lerp(OrigPos, SmoothedPos, Falloff * Stamp.Power)
```

<a id="sym-669457"></a>

## FSmoothBrushOp::ApplyStamp::__anon1ff615010402::__anon1ff615010502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 165 · function

```
FSmoothBrushOp::ApplyStamp::__anon1ff615010402::__anon1ff615010502(int32 EID)
```

Лямбда AST · строки 165–172

```
164 Захват лямбды — [&PolyGroupNbrSum, &FoundGroupEdges, &Mesh, &GetVertexFn, VID]
166 Объявляет — const FDynamicMesh3::FEdge& Edge = Mesh->GetEdgeRef(EID);
167 Если (Mesh->GetTriangleGroup(Edge.Tri.A) != Mesh->GetTriangleGroup(Edge.Tri.B))
169   Операция — FoundGroupEdges++
170   Обновляет PolyGroupNbrSum операцией += с GetVertexFn(Edge.Vert.OtherElement(VID))
```

<a id="sym-669458"></a>

## USmoothFillBrushOpProps::GetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 206 · function

```
float USmoothFillBrushOpProps::GetStrength()
```

AST · строки 206–206

```
206 Возвращает Strength
```

<a id="sym-669459"></a>

## USmoothFillBrushOpProps::SetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 207 · function

```
void USmoothFillBrushOpProps::SetStrength(float NewStrength)
```

AST · строки 207–207

```
207 Записывает в Strength значение FMathf::Clamp(NewStrength, 0.0f, 1.0f)
```

<a id="sym-669460"></a>

## USmoothFillBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 208 · function

```
float USmoothFillBrushOpProps::GetFalloff()
```

AST · строки 208–208

```
208 Возвращает Falloff
```

<a id="sym-669461"></a>

## USmoothFillBrushOpProps::GetPreserveUVFlow

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 209 · function

```
bool USmoothFillBrushOpProps::GetPreserveUVFlow()
```

AST · строки 209–209

```
209 Возвращает bPreserveUVFlow
```

<a id="sym-669462"></a>

## FSmoothFillBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 219 · function

```
void FSmoothFillBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 219–256

```
221 Объявляет — const FVector3d& StampPos = Stamp.LocalFrame.Origin;
222 Объявляет — double Direction = Stamp.Direction;
223 Объявляет — bool bPreserveUVFlow = GetPropertySetAs<UBaseSmoothBrushOpProps>()->GetPreserveUVFlow();
225 Вызывает ParallelFor(Vertices.Num(), [&](int32 k) { int32 VertIdx = Vertices[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); // TODO: If adding Iterations option to this brush, need to also make a ComputeVertexNormals that takes a TFunctionRef for getting vertex positions FVector3d Normal = UE::Geometry::FMeshNormals::ComputeVertexNormal(*Mesh, VertIdx); double Falloff = GetFalloff().Evaluate(Stamp, OrigPos); FVector3d SmoothedPos = OrigPos; if (bPreserveUVFlow) { SmoothedPos = UE::Geometry::FMeshWeights::CotanCentroidSafe(*Mesh, VertIdx, 10.0); } else { SmoothedPos = UE::Geometry::FMeshWeights::UniformCentroid(*Mesh, VertIdx); } FVector3d NewPos = UE::Geometry::Lerp(OrigPos, SmoothedPos, Falloff * Stamp.Power); if ((NewPos - OrigPos).Dot(Normal) * Direction < 0) { NewPositionsOut[k] = OrigPos; } else { NewPositionsOut[k] = NewPos; } })
```

<a id="sym-669463"></a>

## FSmoothFillBrushOp::ApplyStamp::__anon1ff615010602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 226 · function

```
FSmoothFillBrushOp::ApplyStamp::__anon1ff615010602(int32 k)
```

Лямбда AST · строки 226–255

```
225 Захват лямбды — [&]
227 Объявляет — int32 VertIdx = Vertices[k];
229 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
231 Объявляет — FVector3d Normal = UE::Geometry::FMeshNormals::ComputeVertexNormal(*Mesh, VertIdx);
233 Объявляет — double Falloff = GetFalloff().Evaluate(Stamp, OrigPos);
235 Объявляет — FVector3d SmoothedPos = OrigPos;
236 Если (bPreserveUVFlow)
238   Записывает в SmoothedPos значение UE::Geometry::FMeshWeights::CotanCentroidSafe(*Mesh, VertIdx, 10.0)
240 Иначе
242   Записывает в SmoothedPos значение UE::Geometry::FMeshWeights::UniformCentroid(*Mesh, VertIdx)
245 Объявляет — FVector3d NewPos = UE::Geometry::Lerp(OrigPos, SmoothedPos, Falloff * Stamp.Power);
247 Если ((NewPos - OrigPos).Dot(Normal) * Direction < 0)
249   Записывает в NewPositionsOut[k] значение OrigPos
251 Иначе
253   Записывает в NewPositionsOut[k] значение NewPos
```

<a id="sym-669464"></a>

## UFlattenBrushOpProps::GetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 280 · function

```
float UFlattenBrushOpProps::GetStrength()
```

AST · строки 280–280

```
280 Возвращает Strength
```

<a id="sym-669465"></a>

## UFlattenBrushOpProps::SetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 281 · function

```
void UFlattenBrushOpProps::SetStrength(float NewStrength)
```

AST · строки 281–281

```
281 Записывает в Strength значение FMathf::Clamp(NewStrength, 0.0f, 1.0f)
```

<a id="sym-669466"></a>

## UFlattenBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 282 · function

```
float UFlattenBrushOpProps::GetFalloff()
```

AST · строки 282–282

```
282 Возвращает Falloff
```

<a id="sym-669467"></a>

## UFlattenBrushOpProps::SupportsStrengthPressure

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 283 · function

```
bool UFlattenBrushOpProps::SupportsStrengthPressure()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 283–283

```
283 Возвращает true
```

<a id="sym-669468"></a>

## FFlattenBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 293 · function

```
void FFlattenBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 293–328

```
295 Объявляет — static const double PlaneSigns[3] = { 0, -1, 1 };
296 Объявляет — double PlaneSign = PlaneSigns[(int32)GetPropertySetAs<UFlattenBrushOpProps>()->WhichSide];
298 Объявляет — const FVector3d& StampPos = Stamp.LocalFrame.Origin;
303 Объявляет — double UseSpeed = Stamp.Power * Stamp.DeltaTime * BrushSpeedTuning;
304 Объявляет — const FFrame3d& FlattenPlane = Stamp.RegionPlane;
305 Объявляет — FVector3d PlaneZ = FlattenPlane.Z();
307 Вызывает ParallelFor(Vertices.Num(), [&](int32 k) { int32 VertIdx = Vertices[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); FVector3d Normal = UE::Geometry::FMeshNormals::ComputeVertexNormal(*Mesh, VertIdx); FVector3d PlanePos = FlattenPlane.ToPlane(OrigPos, 2); FVector3d MoveDelta = PlanePos - OrigPos; double PlaneDot = MoveDelta.Dot(FlattenPlane.Z()); FVector3d NewPos = OrigPos; if (PlaneDot * PlaneSign >= 0) { double Falloff = GetFalloff().Evaluate(Stamp, OrigPos); FVector3d MoveVec = Falloff * UseSpeed * MoveDelta; double MaxDist = UE::Geometry::Normalize(MoveDelta); NewPos = (MoveVec.SquaredLength() > MaxDist * MaxDist) ? PlanePos : (OrigPos + Falloff * MoveVec); } NewPositionsOut[k] = NewPos; })
```

<a id="sym-669469"></a>

## FFlattenBrushOp::ApplyStamp::__anon1ff615010702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 308 · function

```
FFlattenBrushOp::ApplyStamp::__anon1ff615010702(int32 k)
```

Лямбда AST · строки 308–327

```
307 Захват лямбды — [&]
309 Объявляет — int32 VertIdx = Vertices[k];
310 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
311 Объявляет — FVector3d Normal = UE::Geometry::FMeshNormals::ComputeVertexNormal(*Mesh, VertIdx);
312 Объявляет — FVector3d PlanePos = FlattenPlane.ToPlane(OrigPos, 2);
313 Объявляет — FVector3d MoveDelta = PlanePos - OrigPos;
315 Объявляет — double PlaneDot = MoveDelta.Dot(FlattenPlane.Z());
316 Объявляет — FVector3d NewPos = OrigPos;
317 Если (PlaneDot * PlaneSign >= 0)
319   Объявляет — double Falloff = GetFalloff().Evaluate(Stamp, OrigPos);
320   Объявляет — FVector3d MoveVec = Falloff * UseSpeed * MoveDelta;
321   Объявляет — double MaxDist = UE::Geometry::Normalize(MoveDelta);
322   Записывает в NewPos значение (MoveVec.SquaredLength() > MaxDist * MaxDist) ? PlanePos : (OrigPos + Falloff * MoveVec)
326 Записывает в NewPositionsOut[k] значение NewPos
```

<a id="sym-669470"></a>

## FFlattenBrushOp::WantsStampRegionPlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 331 · function

```
bool FFlattenBrushOp::WantsStampRegionPlane() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 331–334

```
333 Возвращает true
```

<a id="sym-669471"></a>

## UEraseBrushOpProps::GetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 355 · function

```
float UEraseBrushOpProps::GetStrength()
```

AST · строки 355–355

```
355 Возвращает Strength
```

<a id="sym-669472"></a>

## UEraseBrushOpProps::SetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 356 · function

```
void UEraseBrushOpProps::SetStrength(float NewStrength)
```

AST · строки 356–356

```
356 Записывает в Strength значение FMathf::Clamp(NewStrength, 0.0f, 1.0f)
```

<a id="sym-669473"></a>

## UEraseBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 357 · function

```
float UEraseBrushOpProps::GetFalloff()
```

AST · строки 357–357

```
357 Возвращает Falloff
```

<a id="sym-669474"></a>

## UEraseBrushOpProps::SupportsStrengthPressure

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 358 · function

```
bool UEraseBrushOpProps::SupportsStrengthPressure()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 358–358

```
358 Возвращает true
```

<a id="sym-669475"></a>

## FEraseToBaseMeshBrushOp::FEraseToBaseMeshBrushOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 371 · function

```
FEraseToBaseMeshBrushOp::FEraseToBaseMeshBrushOp(NearestQueryFuncType QueryFunc)
```

AST · строки 371–374

```
373 Записывает в BaseMeshNearestQueryFunc значение MoveTemp(QueryFunc)
```

<a id="sym-669476"></a>

## FEraseToBaseMeshBrushOp::GetBrushTargetType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 376 · function

```
ESculptBrushOpTargetType FEraseToBaseMeshBrushOp::GetBrushTargetType() const
```

AST · строки 376–379

```
378 Возвращает ESculptBrushOpTargetType::TargetMesh
```

<a id="sym-669477"></a>

## FEraseToBaseMeshBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 381 · function

```
void FEraseToBaseMeshBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 381–413

```
383 Объявляет — double UsePower = Stamp.Power * Stamp.Radius * Stamp.DeltaTime * BrushSpeedTuning;
384 Объявляет — double MaxOffset = Stamp.Radius;
386 Вызывает ParallelFor(Vertices.Num(), [&](int32 k) { int32 VertIdx = Vertices[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); FVector3d BasePos, BaseNormal; bool bFoundBasePos = BaseMeshNearestQueryFunc(VertIdx, OrigPos, 4.0 * Stamp.Radius, BasePos, BaseNormal); if (bFoundBasePos == false) { NewPositionsOut[k] = OrigPos; } else { FVector3d MoveVec = (BasePos - OrigPos); double Falloff = GetFalloff().Evaluate(Stamp, OrigPos); double MoveDist = Falloff * UsePower; if (MoveVec.SquaredLength() < MoveDist * MoveDist) { NewPositionsOut[k] = BasePos; } else { UE::Geometry::Normalize(MoveVec); NewPositionsOut[k] = OrigPos + MoveDist * MoveVec; } } })
```

<a id="sym-669478"></a>

## FEraseToBaseMeshBrushOp::ApplyStamp::__anon1ff615010802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshSmoothingBrushOps.h, строка 387 · function

```
FEraseToBaseMeshBrushOp::ApplyStamp::__anon1ff615010802(int32 k)
```

Лямбда AST · строки 387–412

```
386 Захват лямбды — [&]
388 Объявляет — int32 VertIdx = Vertices[k];
389 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
391 Объявляет — FVector3d BasePos, BaseNormal;
392 Объявляет — bool bFoundBasePos = BaseMeshNearestQueryFunc(VertIdx, OrigPos, 4.0 * Stamp.Radius, BasePos, BaseNormal);
393 Если (bFoundBasePos == false)
395   Записывает в NewPositionsOut[k] значение OrigPos
397 Иначе
399   Объявляет — FVector3d MoveVec = (BasePos - OrigPos);
400   Объявляет — double Falloff = GetFalloff().Evaluate(Stamp, OrigPos);
401   Объявляет — double MoveDist = Falloff * UsePower;
402   Если (MoveVec.SquaredLength() < MoveDist * MoveDist)
404     Записывает в NewPositionsOut[k] значение BasePos
406   Иначе
408     Вызывает UE::Geometry::Normalize(MoveVec)
409     Записывает в NewPositionsOut[k] значение OrigPos + MoveDist * MoveVec
```

<a id="sym-669479"></a>

## UELocal::BlendColors_Mix

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 28 · function

```
UE::Math::TVector4<RealType> UELocal::BlendColors_Mix(const UE::Math::TVector4<RealType> & BackColor,const UE::Math::TVector4<RealType> & ForeColor,RealType Alpha)
```

AST · строки 28–62

```
33 Объявляет — UE::Math::TVector4<RealType> Result;
34 Объявляет — RealType OneMinusAlpha = (RealType)1 - Alpha;
45 Объявляет — RealType ForeAlpha = ForeColor.W * Alpha;
46 Записывает в Result.W значение ForeAlpha + BackColor.W * (1 - ForeAlpha)
47 Цикл — for (int32 k = 0; k < 3; ++k)
49   Записывает в Result[k] значение ForeColor[k]*ForeAlpha + BackColor[k]*BackColor.W*(1-ForeAlpha)
50   Если (Result.W > TMathUtil<RealType>::ZeroTolerance)
52     Обновляет Result[k] операцией /= с Result.W
56 Записывает в Result.X значение FMathf::Clamp(Result.X, (RealType)0, (RealType)1)
57 Записывает в Result.Y значение FMathf::Clamp(Result.Y, (RealType)0, (RealType)1)
58 Записывает в Result.Z значение FMathf::Clamp(Result.Z, (RealType)0, (RealType)1)
59 Записывает в Result.W значение FMathf::Clamp(Result.W, (RealType)0, (RealType)1)
61 Возвращает Result
```

<a id="sym-669480"></a>

## UELocal::BlendColors_Lerp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 66 · function

```
UE::Math::TVector4<RealType> UELocal::BlendColors_Lerp(const UE::Math::TVector4<RealType> & A,const UE::Math::TVector4<RealType> & B,RealType Alpha)
```

AST · строки 66–78

```
71 Объявляет — UE::Math::TVector4<RealType> Result;
72 Объявляет — RealType OneMinusAlpha = (RealType)1 - Alpha;
73 Цикл — for (int32 k = 0; k < 4; ++k)
75   Записывает в Result[k] значение TMathUtil<RealType>::Clamp(OneMinusAlpha*A[k] + Alpha*B[k], (RealType)0, (RealType)1)
77 Возвращает Result
```

<a id="sym-669481"></a>

## UELocal::BlendColors_Multiply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 81 · function

```
UE::Math::TVector4<RealType> UELocal::BlendColors_Multiply(const UE::Math::TVector4<RealType> & A,const UE::Math::TVector4<RealType> & B,RealType Alpha)
```

AST · строки 81–92

```
86 Объявляет — UE::Math::TVector4<RealType> Result;
87 Записывает в Result.X значение A.X * B.X
88 Записывает в Result.Y значение A.Y * B.Y
89 Записывает в Result.Z значение A.Z * B.Z
90 Записывает в Result.W значение A.W * B.W
91 Возвращает BlendColors_Lerp(A, Result, Alpha)
```

<a id="sym-669482"></a>

## UELocal::BlendColors

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 96 · function

```
UE::Math::TVector4<RealType> UELocal::BlendColors(const UE::Math::TVector4<RealType> & Background,const UE::Math::TVector4<RealType> & Foreground,RealType Alpha,EVertexColorPaintBrushOpBlendMode BlendMode)
```

AST · строки 96–114

```
102 Выбор ветви — switch (BlendMode)
104   Ветка EVertexColorPaintBrushOpBlendMode::Multiply
105     Возвращает BlendColors_Multiply(Background, Foreground, Alpha)
106     Выходит из ближайшего цикла или switch — break;
107   Ветка EVertexColorPaintBrushOpBlendMode::Mix
108     Возвращает BlendColors_Mix(Background, Foreground, Alpha)
109     Выходит из ближайшего цикла или switch — break;
110   Ветка EVertexColorPaintBrushOpBlendMode::Lerp
111   Ветка default
112     Возвращает BlendColors_Lerp(Background, Foreground, Alpha)
```

<a id="sym-669483"></a>

## UVertexColorBaseBrushOpProps::SupportsStrengthPressure

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 140 · function

```
bool UVertexColorBaseBrushOpProps::SupportsStrengthPressure()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 140–140

```
140 Возвращает true
```

<a id="sym-669484"></a>

## UVertexColorBaseBrushOpProps::GetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 141 · function

```
float UVertexColorBaseBrushOpProps::GetStrength()
```

AST · строки 141–141

```
141 Возвращает Strength
```

<a id="sym-669485"></a>

## UVertexColorBaseBrushOpProps::SetStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 142 · function

```
void UVertexColorBaseBrushOpProps::SetStrength(float NewStrength)
```

AST · строки 142–142

```
142 Записывает в Strength значение FMathf::Clamp(NewStrength, 0.0f, 1.0f)
```

<a id="sym-669486"></a>

## UVertexColorBaseBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 143 · function

```
float UVertexColorBaseBrushOpProps::GetFalloff()
```

AST · строки 143–143

```
143 Возвращает Falloff
```

<a id="sym-669487"></a>

## UVertexColorBaseBrushOpProps::SetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 144 · function

```
void UVertexColorBaseBrushOpProps::SetFalloff(float NewFalloff)
```

AST · строки 144–144

```
144 Записывает в Falloff значение FMathf::Clamp(NewFalloff, 0.0f, 1.0f)
```

<a id="sym-669488"></a>

## UVertexColorPaintBrushOpProps::GetColor

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 160 · function

```
FLinearColor UVertexColorPaintBrushOpProps::GetColor() const
```

AST · строки 160–160

```
160 Возвращает Color
```

<a id="sym-669489"></a>

## UVertexColorSoftenBrushOpProps::GetFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 170 · function

```
float UVertexColorSoftenBrushOpProps::GetFalloff()
```

AST · строки 170–170

```
170 Возвращает 1.0f
```

<a id="sym-669490"></a>

## UE::Geometry::FMeshVertexColorBrushOp::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 191 · function

```
void UE::Geometry::FMeshVertexColorBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewColorsOut)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 191–198

```
197 Вызывает check(false)
```

<a id="sym-669491"></a>

## UE::Geometry::FMeshVertexColorBrushOp::ApplyStampToVertexColors

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 201 · prototype

```
void UE::Geometry::FMeshVertexColorBrushOp::ApplyStampToVertexColors(const FDynamicMesh3 * Mesh,const FDynamicMeshColorOverlay * VertexColors,TArray<FVector4f> & InitialVertexColorBuffer,TArray<FVector4f> & StrokeVertexColorBuffer,const FSculptBrushStamp & Stamp,const TArray<int32> & ElementIDs,TArray<FVector4f> & NewColorsOut)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-669492"></a>

## UE::Geometry::FVertexPaintBrushOp::ApplyStampToVertexColors

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 220 · function

```
void UE::Geometry::FVertexPaintBrushOp::ApplyStampToVertexColors(const FDynamicMesh3 * Mesh,const FDynamicMeshColorOverlay * VertexColors,TArray<FVector4f> & InitialVertexColorBuffer,TArray<FVector4f> & StrokeVertexColorBuffer,const FSculptBrushStamp & Stamp,const TArray<int32> & ElementIDs,TArray<FVector4f> & NewColorsOut)
```

AST · строки 220–269

```
229 Объявляет — const FVector3d& StampPos = Stamp.LocalFrame.Origin;
232 Объявляет — double UsePower = Stamp.Power;
234 Объявляет — UVertexColorPaintBrushOpProps* Props = GetPropertySetAs<UVertexColorPaintBrushOpProps>();
235 Объявляет — FVector4f SetColor = (FVector4f)Props->GetColor();
236 Объявляет — float BlendStrokeAlpha = SetColor.W;
237 Если (Props->BlendMode == EVertexColorPaintBrushOpBlendMode::Mix)
239   Записывает в SetColor.W значение 1.0f
241 Объявляет — bool bApplyFalloff = Props->bApplyFalloff;
243 Объявляет — int32 NumElements = ElementIDs.Num();
244 Вызывает ensure(NewColorsOut.Num() == NumElements)
245 Вызывает ParallelFor(NumElements, [&](int32 k) { int32 ElementID = ElementIDs[k]; int32 VertexID = VertexColors->GetParentVertex(ElementID); FVector3d VertexPos = Mesh->GetVertex(VertexID); double PositionFalloff = (bApplyFalloff) ? GetFalloff().Evaluate(Stamp, VertexPos) : 1.0; double T = PositionFalloff * UsePower; if (Props->BlendMode == EVertexColorPaintBrushOpBlendMode::Mix) { FVector4f CurStrokeColor = StrokeVertexColorBuffer[ElementID]; StrokeVertexColorBuffer[ElementID] = UELocal::BlendColors_Mix(CurStrokeColor, SetColor, (float)T); FVector4f OverColor = StrokeVertexColorBuffer[ElementID]; FVector4f BaseColor = InitialVertexColorBuffer[ElementID]; NewColorsOut[k] = UELocal::BlendColors(BaseColor, OverColor, BlendStrokeAlpha, Props->BlendMode); } else { FVector4f CurColor = VertexColors->GetElement(ElementIDs[k]); NewColorsOut[k] = UELocal::BlendColors(CurColor, SetColor, (float)T, Props->BlendMode); } })
```

<a id="sym-669493"></a>

## UE::Geometry::FVertexPaintBrushOp::ApplyStampToVertexColors::__anon033867430102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 246 · function

```
UE::Geometry::FVertexPaintBrushOp::ApplyStampToVertexColors::__anon033867430102(int32 k)
```

Лямбда AST · строки 246–267

```
245 Захват лямбды — [&]
247 Объявляет — int32 ElementID = ElementIDs[k];
248 Объявляет — int32 VertexID = VertexColors->GetParentVertex(ElementID);
249 Объявляет — FVector3d VertexPos = Mesh->GetVertex(VertexID);
250 Объявляет — double PositionFalloff = (bApplyFalloff) ? GetFalloff().Evaluate(Stamp, VertexPos) : 1.0;
251 Объявляет — double T = PositionFalloff * UsePower;
253 Если (Props->BlendMode == EVertexColorPaintBrushOpBlendMode::Mix)
255   Объявляет — FVector4f CurStrokeColor = StrokeVertexColorBuffer[ElementID];
256   Записывает в StrokeVertexColorBuffer[ElementID] значение UELocal::BlendColors_Mix(CurStrokeColor, SetColor, (float)T)
257   Объявляет — FVector4f OverColor = StrokeVertexColorBuffer[ElementID];
259   Объявляет — FVector4f BaseColor = InitialVertexColorBuffer[ElementID];
260   Записывает в NewColorsOut[k] значение UELocal::BlendColors(BaseColor, OverColor, BlendStrokeAlpha, Props->BlendMode)
262 Иначе
264   Объявляет — FVector4f CurColor = VertexColors->GetElement(ElementIDs[k]);
265   Записывает в NewColorsOut[k] значение UELocal::BlendColors(CurColor, SetColor, (float)T, Props->BlendMode)
```

<a id="sym-669494"></a>

## UE::Geometry::FVertexPaintBrushOp::SupportsVariableSpacing

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 271 · function

```
bool UE::Geometry::FVertexPaintBrushOp::SupportsVariableSpacing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 271–274

```
273 Возвращает true
```

<a id="sym-669495"></a>

## UE::Geometry::FVertexPaintBrushOp::SupportsStrokeType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 276 · function

```
bool UE::Geometry::FVertexPaintBrushOp::SupportsStrokeType(EMeshSculptStrokeType StrokeType) const
```

AST · строки 276–287

```
278 Выбор ветви — switch (StrokeType)
280   Ветка EMeshSculptStrokeType::Airbrush
281   Ветка EMeshSculptStrokeType::Dots
282   Ветка EMeshSculptStrokeType::Spacing
283     Возвращает true
284   Ветка default
285     Возвращает false
```

<a id="sym-669496"></a>

## UE::Geometry::FVertexColorSoftenBrushOp::ApplyStampToVertexColors

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 301 · function

```
void UE::Geometry::FVertexColorSoftenBrushOp::ApplyStampToVertexColors(const FDynamicMesh3 * Mesh,const FDynamicMeshColorOverlay * VertexColors,TArray<FVector4f> & InitialVertexColorBuffer,TArray<FVector4f> & StrokeVertexColorBuffer,const FSculptBrushStamp & Stamp,const TArray<int32> & ElementIDs,TArray<FVector4f> & NewColorsOut)
```

AST · строки 301–335

```
310 Объявляет — const FVector3d& StampPos = Stamp.LocalFrame.Origin;
312 Объявляет — int32 NumElements = ElementIDs.Num();
313 Вызывает ensure(NewColorsOut.Num() == NumElements)
314 Цикл — for (int32 k = 0; k < NumElements; ++k)
316   Объявляет — int32 VertexID = VertexColors->GetParentVertex(ElementIDs[k]);
317   Вызывает TempElementIDs.Reset()
318   Вызывает VertexColors->GetVertexElements(VertexID, TempElementIDs)
319   Если (TempElementIDs.Num() > 1)
321     Объявляет — FVector4f SumColor = FVector4f::Zero();
322     Перебор — for (int32 ElementID : TempElementIDs)
324       Обновляет SumColor операцией += с VertexColors->GetElement(ElementID)
326     Обновляет SumColor операцией /= с (double)TempElementIDs.Num()
327     Записывает в NewColorsOut[k] значение SumColor
329   Иначе
331     Записывает в NewColorsOut[k] значение VertexColors->GetElement(ElementIDs[k])
```

<a id="sym-669497"></a>

## UE::Geometry::FVertexColorSmoothBrushOp::ApplyStampToVertexColors

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 353 · function

```
void UE::Geometry::FVertexColorSmoothBrushOp::ApplyStampToVertexColors(const FDynamicMesh3 * Mesh,const FDynamicMeshColorOverlay * VertexColors,TArray<FVector4f> & InitialVertexColorBuffer,TArray<FVector4f> & StrokeVertexColorBuffer,const FSculptBrushStamp & Stamp,const TArray<int32> & ElementIDs,TArray<FVector4f> & NewColorsOut)
```

AST · строки 353–448

```
362 Объявляет — const FVector3d& StampPos = Stamp.LocalFrame.Origin;
365 Объявляет — double UsePower = Stamp.Power;
367 Объявляет — UVertexColorSmoothBrushOpProps* Props = GetPropertySetAs<UVertexColorSmoothBrushOpProps>();
369 Объявляет — int32 NumElements = ElementIDs.Num();
370 Вызывает ElementIDVertices.SetNum(NumElements, EAllowShrinking::No)
371 Вызывает ElementIDVertexIndices.SetNum(NumElements, EAllowShrinking::No)
372 Вызывает ensure(NewColorsOut.Num() == NumElements)
373 Вызывает UniqueVertices.Reset()
374 Цикл — for (int32 k = 0; k < NumElements; ++k)
376   Объявляет — int32 VertexID = VertexColors->GetParentVertex(ElementIDs[k]);
377   Записывает в ElementIDVertices[k] значение VertexID
378   Объявляет — int32 VertexIndex = (int32)UniqueVertices.AddUnique(VertexID);
379   Записывает в ElementIDVertexIndices[k] значение VertexIndex
383 Объявляет — int32 NumVertices = UniqueVertices.Num();
384 Вызывает SoftenedVertexColors.SetNum(NumVertices, EAllowShrinking::No)
385 Вызывает ParallelFor(NumVertices, [&](int32 Index) { TArray<int32> Temp; Temp.Reserve(16); VertexColors->GetVertexElements(UniqueVertices[Index], Temp); SoftenedVertexColors[Index] = FVector4f::Zero(); int32 Count = 0; for (int32 ElementID : Temp) { if (ElementIDs.Contains(ElementID)) { SoftenedVertexColors[Index] += VertexColors->GetElement(ElementID); Count++; } } if (Count > 1) { SoftenedVertexColors[Index] /= (double)Count; } })
408 Вызывает SmoothedVertexColors.SetNum(NumVertices, EAllowShrinking::No)
409 Вызывает ParallelFor(NumVertices, [&](int32 Index) { FVector4f SmoothedColor = FVector4f::Zero(); int32 NbrCount = 0; int32 VertexID = UniqueVertices[Index]; for (int32 NbrVertexID : Mesh->VtxVerticesItr(VertexID)) { int32 NbrIndex = UniqueVertices.IndexOfByKey(NbrVertexID); if (NbrIndex != INDEX_NONE) { const float GeometryWeight = 1.0f; SmoothedColor += GeometryWeight * SoftenedVertexColors[NbrIndex]; NbrCount++; } } if (NbrCount > 1) { SmoothedColor /= (double)NbrCount; } SmoothedVertexColors[Index] = SmoothedColor; } )
432 Вызывает ParallelFor(NumElements, [&](int32 k) { int32 VertexID = ElementIDVertices[k]; FVector3d VertexPos = Mesh->GetVertex(VertexID); double PositionFalloff = GetFalloff().Evaluate(Stamp, VertexPos); double T = PositionFalloff * UsePower; FVector4f CurColor = VertexColors->GetElement(ElementIDs[k]); int32 VertIndex = ElementIDVertexIndices[k]; FVector4f SetColor = SmoothedVertexColors[VertIndex]; //NewColorsOut[k] = UELocal::BlendColors_Mix(CurColor, SetColor, (float)T); NewColorsOut[k] = UELocal::BlendColors_Lerp(CurColor, SetColor, (float)T); })
```

<a id="sym-669498"></a>

## UE::Geometry::FVertexColorSmoothBrushOp::ApplyStampToVertexColors::__anon033867430202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 386 · function

```
UE::Geometry::FVertexColorSmoothBrushOp::ApplyStampToVertexColors::__anon033867430202(int32 Index)
```

Лямбда AST · строки 386–404

```
385 Захват лямбды — [&]
387 Объявляет — TArray<int32> Temp;
388 Вызывает Temp.Reserve(16)
389 Вызывает VertexColors->GetVertexElements(UniqueVertices[Index], Temp)
390 Записывает в SoftenedVertexColors[Index] значение FVector4f::Zero()
391 Объявляет — int32 Count = 0;
392 Перебор — for (int32 ElementID : Temp)
394   Если (ElementIDs.Contains(ElementID))
396     Обновляет SoftenedVertexColors[Index] операцией += с VertexColors->GetElement(ElementID)
397     Операция — Count++
400 Если (Count > 1)
402   Обновляет SoftenedVertexColors[Index] операцией /= с (double)Count
```

<a id="sym-669499"></a>

## UE::Geometry::FVertexColorSmoothBrushOp::ApplyStampToVertexColors::__anon033867430302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 410 · function

```
UE::Geometry::FVertexColorSmoothBrushOp::ApplyStampToVertexColors::__anon033867430302(int32 Index)
```

Лямбда AST · строки 410–429

```
409 Захват лямбды — [&]
411 Объявляет — FVector4f SmoothedColor = FVector4f::Zero();
412 Объявляет — int32 NbrCount = 0;
413 Объявляет — int32 VertexID = UniqueVertices[Index];
414 Перебор — for (int32 NbrVertexID : Mesh->VtxVerticesItr(VertexID))
416   Объявляет — int32 NbrIndex = UniqueVertices.IndexOfByKey(NbrVertexID);
417   Если (NbrIndex != INDEX_NONE)
419     Объявляет — const float GeometryWeight = 1.0f;
420     Обновляет SmoothedColor операцией += с GeometryWeight * SoftenedVertexColors[NbrIndex]
421     Операция — NbrCount++
424 Если (NbrCount > 1)
426   Обновляет SmoothedColor операцией /= с (double)NbrCount
428 Записывает в SmoothedVertexColors[Index] значение SmoothedColor
```

<a id="sym-669500"></a>

## UE::Geometry::FVertexColorSmoothBrushOp::ApplyStampToVertexColors::__anon033867430402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/MeshVertexPaintBrushOps.h, строка 433 · function

```
UE::Geometry::FVertexColorSmoothBrushOp::ApplyStampToVertexColors::__anon033867430402(int32 k)
```

Лямбда AST · строки 433–446

```
432 Захват лямбды — [&]
434 Объявляет — int32 VertexID = ElementIDVertices[k];
436 Объявляет — FVector3d VertexPos = Mesh->GetVertex(VertexID);
437 Объявляет — double PositionFalloff = GetFalloff().Evaluate(Stamp, VertexPos);
438 Объявляет — double T = PositionFalloff * UsePower;
440 Объявляет — FVector4f CurColor = VertexColors->GetElement(ElementIDs[k]);
441 Объявляет — int32 VertIndex = ElementIDVertexIndices[k];
442 Объявляет — FVector4f SetColor = SmoothedVertexColors[VertIndex];
445 Записывает в NewColorsOut[k] значение UELocal::BlendColors_Lerp(CurColor, SetColor, (float)T)
```

<a id="sym-669501"></a>

## UE::SculptFalloffs::MakeStandardSmoothFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/StampFalloffs.h, строка 15 · function

```
TUniqueFunction<double (const FSculptBrushStamp &,const FVector3d &)> UE::SculptFalloffs::MakeStandardSmoothFalloff()
```

AST · строки 15–30

```
17 Возвращает [](const FSculptBrushStamp& Stamp, const FVector3d& Position) { double Dist = Distance(Position, Stamp.LocalFrame.Origin); double FalloffT = FMathd::Clamp(1.0 - Stamp.Falloff, 0.0, 1.0); double UnitDistance = Dist / Stamp.Radius; if (UnitDistance > FalloffT) { UnitDistance = FMathd::Clamp((UnitDistance - FalloffT) / (1.0 - FalloffT), 0.0, 1.0); double Weight = (1.0 - UnitDistance * UnitDistance); return Weight * Weight * Weight; } return 1.0; }
```

<a id="sym-669502"></a>

## UE::SculptFalloffs::MakeStandardSmoothFalloff::__anon4afc6ff80102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/StampFalloffs.h, строка 18 · function

```
UE::SculptFalloffs::MakeStandardSmoothFalloff::__anon4afc6ff80102(const FSculptBrushStamp& Stamp, const FVector3d& Position)
```

Лямбда AST · строки 18–29

```
17 Захват лямбды — []
19 Объявляет — double Dist = Distance(Position, Stamp.LocalFrame.Origin);
20 Объявляет — double FalloffT = FMathd::Clamp(1.0 - Stamp.Falloff, 0.0, 1.0);
21 Объявляет — double UnitDistance = Dist / Stamp.Radius;
22 Если (UnitDistance > FalloffT)
24   Записывает в UnitDistance значение FMathd::Clamp((UnitDistance - FalloffT) / (1.0 - FalloffT), 0.0, 1.0)
25   Объявляет — double Weight = (1.0 - UnitDistance * UnitDistance);
26   Возвращает Weight * Weight * Weight
28 Возвращает 1.0
```

<a id="sym-669503"></a>

## UE::SculptFalloffs::MakeLinearFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/StampFalloffs.h, строка 34 · function

```
TUniqueFunction<double (const FSculptBrushStamp &,const FVector3d &)> UE::SculptFalloffs::MakeLinearFalloff()
```

AST · строки 34–49

```
36 Возвращает [](const FSculptBrushStamp& Stamp, const FVector3d& Position) { double Dist = Distance(Position, Stamp.LocalFrame.Origin); double FalloffT = FMathd::Clamp(1.0 - Stamp.Falloff, 0.0, 1.0); double UnitDistance = Dist / Stamp.Radius; if (UnitDistance > FalloffT) { UnitDistance = FMathd::Clamp((UnitDistance - FalloffT) / (1.0 - FalloffT), 0.0, 1.0); double Weight = FMathd::Clamp(1.0 - UnitDistance, 0.0, 1.0); return Weight; } return 1.0; }
```

<a id="sym-669504"></a>

## UE::SculptFalloffs::MakeLinearFalloff::__anon4afc6ff80202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/StampFalloffs.h, строка 37 · function

```
UE::SculptFalloffs::MakeLinearFalloff::__anon4afc6ff80202(const FSculptBrushStamp& Stamp, const FVector3d& Position)
```

Лямбда AST · строки 37–48

```
36 Захват лямбды — []
38 Объявляет — double Dist = Distance(Position, Stamp.LocalFrame.Origin);
39 Объявляет — double FalloffT = FMathd::Clamp(1.0 - Stamp.Falloff, 0.0, 1.0);
40 Объявляет — double UnitDistance = Dist / Stamp.Radius;
41 Если (UnitDistance > FalloffT)
43   Записывает в UnitDistance значение FMathd::Clamp((UnitDistance - FalloffT) / (1.0 - FalloffT), 0.0, 1.0)
44   Объявляет — double Weight = FMathd::Clamp(1.0 - UnitDistance, 0.0, 1.0);
45   Возвращает Weight
47 Возвращает 1.0
```

<a id="sym-669505"></a>

## UE::SculptFalloffs::MakeInverseFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/StampFalloffs.h, строка 54 · function

```
TUniqueFunction<double (const FSculptBrushStamp &,const FVector3d &)> UE::SculptFalloffs::MakeInverseFalloff()
```

AST · строки 54–69

```
56 Возвращает [](const FSculptBrushStamp& Stamp, const FVector3d& Position) { double Dist = Distance(Position, Stamp.LocalFrame.Origin); double FalloffT = FMathd::Clamp(1.0 - Stamp.Falloff, 0.0, 1.0); double UnitDistance = Dist / Stamp.Radius; if (UnitDistance > FalloffT) { UnitDistance = FMathd::Clamp((UnitDistance - FalloffT) / (1.0 - FalloffT), 0.0, 1.0); double Weight = FMathd::Clamp(1.0 - UnitDistance, 0.0, 1.0); return Weight * Weight * Weight; } return 1.0; }
```

<a id="sym-669506"></a>

## UE::SculptFalloffs::MakeInverseFalloff::__anon4afc6ff80302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/StampFalloffs.h, строка 57 · function

```
UE::SculptFalloffs::MakeInverseFalloff::__anon4afc6ff80302(const FSculptBrushStamp& Stamp, const FVector3d& Position)
```

Лямбда AST · строки 57–68

```
56 Захват лямбды — []
58 Объявляет — double Dist = Distance(Position, Stamp.LocalFrame.Origin);
59 Объявляет — double FalloffT = FMathd::Clamp(1.0 - Stamp.Falloff, 0.0, 1.0);
60 Объявляет — double UnitDistance = Dist / Stamp.Radius;
61 Если (UnitDistance > FalloffT)
63   Записывает в UnitDistance значение FMathd::Clamp((UnitDistance - FalloffT) / (1.0 - FalloffT), 0.0, 1.0)
64   Объявляет — double Weight = FMathd::Clamp(1.0 - UnitDistance, 0.0, 1.0);
65   Возвращает Weight * Weight * Weight
67 Возвращает 1.0
```

<a id="sym-669507"></a>

## UE::SculptFalloffs::MakeRoundFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/StampFalloffs.h, строка 73 · function

```
TUniqueFunction<double (const FSculptBrushStamp &,const FVector3d &)> UE::SculptFalloffs::MakeRoundFalloff()
```

AST · строки 73–87

```
75 Возвращает [](const FSculptBrushStamp& Stamp, const FVector3d& Position) { double Dist = Distance(Position, Stamp.LocalFrame.Origin); double FalloffT = FMathd::Clamp(1.0 - Stamp.Falloff, 0.0, 1.0); double UnitDistance = Dist / Stamp.Radius; if (UnitDistance > FalloffT) { UnitDistance = FMathd::Clamp((UnitDistance - FalloffT) / (1.0 - FalloffT), 0.0, 1.0); return FMathd::Clamp(1.0 - UnitDistance * UnitDistance, 0.0, 1.0); } return 1.0; }
```

<a id="sym-669508"></a>

## UE::SculptFalloffs::MakeRoundFalloff::__anon4afc6ff80402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/StampFalloffs.h, строка 76 · function

```
UE::SculptFalloffs::MakeRoundFalloff::__anon4afc6ff80402(const FSculptBrushStamp& Stamp, const FVector3d& Position)
```

Лямбда AST · строки 76–86

```
75 Захват лямбды — []
77 Объявляет — double Dist = Distance(Position, Stamp.LocalFrame.Origin);
78 Объявляет — double FalloffT = FMathd::Clamp(1.0 - Stamp.Falloff, 0.0, 1.0);
79 Объявляет — double UnitDistance = Dist / Stamp.Radius;
80 Если (UnitDistance > FalloffT)
82   Записывает в UnitDistance значение FMathd::Clamp((UnitDistance - FalloffT) / (1.0 - FalloffT), 0.0, 1.0)
83   Возвращает FMathd::Clamp(1.0 - UnitDistance * UnitDistance, 0.0, 1.0)
85 Возвращает 1.0
```

<a id="sym-669509"></a>

## UE::SculptFalloffs::MakeSmoothBoxFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/StampFalloffs.h, строка 91 · function

```
TUniqueFunction<double (const FSculptBrushStamp &,const FVector3d &)> UE::SculptFalloffs::MakeSmoothBoxFalloff()
```

AST · строки 91–118

```
93 Возвращает [](const FSculptBrushStamp& Stamp, const FVector3d& Position) { double f = FMathd::Clamp(1.0 - Stamp.Falloff, 0.0, 1.0); double InnerRadius = f * Stamp.Radius; double FalloffWidth = Stamp.Radius - InnerRadius; double BoxHalfWidth = FMathd::InvSqrt2 * InnerRadius; FVector3d LocalPos = Stamp.LocalFrame.ToFramePoint(Position); FAxisAlignedBox3d Box(FVector3d::Zero(), BoxHalfWidth); if (Box.Contains(LocalPos)) { return 1.0; } else { double DistSqr = Box.DistanceSquared(LocalPos); if (DistSqr < FalloffWidth * FalloffWidth) { double t = FMathd::Clamp(FMathd::Sqrt(DistSqr) / FalloffWidth, 0.0, 1.0); double w = (1.0 - t * t); return w * w * w; } return 0.0; } }
```

<a id="sym-669510"></a>

## UE::SculptFalloffs::MakeSmoothBoxFalloff::__anon4afc6ff80502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/StampFalloffs.h, строка 94 · function

```
UE::SculptFalloffs::MakeSmoothBoxFalloff::__anon4afc6ff80502(const FSculptBrushStamp& Stamp, const FVector3d& Position)
```

Лямбда AST · строки 94–117

```
93 Захват лямбды — []
95 Объявляет — double f = FMathd::Clamp(1.0 - Stamp.Falloff, 0.0, 1.0);
96 Объявляет — double InnerRadius = f * Stamp.Radius;
97 Объявляет — double FalloffWidth = Stamp.Radius - InnerRadius;
98 Объявляет — double BoxHalfWidth = FMathd::InvSqrt2 * InnerRadius;
100 Объявляет — FVector3d LocalPos = Stamp.LocalFrame.ToFramePoint(Position);
101 Объявляет — FAxisAlignedBox3d Box(FVector3d::Zero(), BoxHalfWidth);
102 Если (Box.Contains(LocalPos))
104   Возвращает 1.0
106 Иначе
108   Объявляет — double DistSqr = Box.DistanceSquared(LocalPos);
109   Если (DistSqr < FalloffWidth * FalloffWidth)
111     Объявляет — double t = FMathd::Clamp(FMathd::Sqrt(DistSqr) / FalloffWidth, 0.0, 1.0);
112     Объявляет — double w = (1.0 - t * t);
113     Возвращает w * w * w
115   Возвращает 0.0
```

<a id="sym-669511"></a>

## UE::SculptFalloffs::MakeLinearBoxFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/StampFalloffs.h, строка 122 · function

```
TUniqueFunction<double (const FSculptBrushStamp &,const FVector3d &)> UE::SculptFalloffs::MakeLinearBoxFalloff()
```

AST · строки 122–148

```
124 Возвращает [](const FSculptBrushStamp& Stamp, const FVector3d& Position) { double f = FMathd::Clamp(1.0 - Stamp.Falloff, 0.0, 1.0); double InnerRadius = f * Stamp.Radius; double FalloffWidth = Stamp.Radius - InnerRadius; double BoxHalfWidth = FMathd::InvSqrt2 * InnerRadius; FVector3d LocalPos = Stamp.LocalFrame.ToFramePoint(Position); FAxisAlignedBox3d Box(FVector3d::Zero(), BoxHalfWidth); if (Box.Contains(LocalPos)) { return 1.0; } else { double DistSqr = Box.DistanceSquared(LocalPos); if (DistSqr < FalloffWidth * FalloffWidth) { double t = FMathd::Clamp(FMathd::Sqrt(DistSqr) / FalloffWidth, 0.0, 1.0); return (1.0 - t); } return 0.0; } }
```

<a id="sym-669512"></a>

## UE::SculptFalloffs::MakeLinearBoxFalloff::__anon4afc6ff80602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/StampFalloffs.h, строка 125 · function

```
UE::SculptFalloffs::MakeLinearBoxFalloff::__anon4afc6ff80602(const FSculptBrushStamp& Stamp, const FVector3d& Position)
```

Лямбда AST · строки 125–147

```
124 Захват лямбды — []
126 Объявляет — double f = FMathd::Clamp(1.0 - Stamp.Falloff, 0.0, 1.0);
127 Объявляет — double InnerRadius = f * Stamp.Radius;
128 Объявляет — double FalloffWidth = Stamp.Radius - InnerRadius;
129 Объявляет — double BoxHalfWidth = FMathd::InvSqrt2 * InnerRadius;
131 Объявляет — FVector3d LocalPos = Stamp.LocalFrame.ToFramePoint(Position);
132 Объявляет — FAxisAlignedBox3d Box(FVector3d::Zero(), BoxHalfWidth);
133 Если (Box.Contains(LocalPos))
135   Возвращает 1.0
137 Иначе
139   Объявляет — double DistSqr = Box.DistanceSquared(LocalPos);
140   Если (DistSqr < FalloffWidth * FalloffWidth)
142     Объявляет — double t = FMathd::Clamp(FMathd::Sqrt(DistSqr) / FalloffWidth, 0.0, 1.0);
143     Возвращает (1.0 - t)
145   Возвращает 0.0
```

<a id="sym-669513"></a>

## UE::SculptFalloffs::MakeRoundBoxFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/StampFalloffs.h, строка 152 · function

```
TUniqueFunction<double (const FSculptBrushStamp &,const FVector3d &)> UE::SculptFalloffs::MakeRoundBoxFalloff()
```

AST · строки 152–178

```
154 Возвращает [](const FSculptBrushStamp& Stamp, const FVector3d& Position) { double f = FMathd::Clamp(1.0 - Stamp.Falloff, 0.0, 1.0); double InnerRadius = f * Stamp.Radius; double FalloffWidth = Stamp.Radius - InnerRadius; double BoxHalfWidth = FMathd::InvSqrt2 * InnerRadius; FVector3d LocalPos = Stamp.LocalFrame.ToFramePoint(Position); FAxisAlignedBox3d Box(FVector3d::Zero(), BoxHalfWidth); if (Box.Contains(LocalPos)) { return 1.0; } else { double DistSqr = Box.DistanceSquared(LocalPos); if (DistSqr < FalloffWidth * FalloffWidth) { double t = FMathd::Clamp(FMathd::Sqrt(DistSqr) / FalloffWidth, 0.0, 1.0); return (1.0 - t*t); } return 0.0; } }
```

<a id="sym-669514"></a>

## UE::SculptFalloffs::MakeRoundBoxFalloff::__anon4afc6ff80702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/StampFalloffs.h, строка 155 · function

```
UE::SculptFalloffs::MakeRoundBoxFalloff::__anon4afc6ff80702(const FSculptBrushStamp& Stamp, const FVector3d& Position)
```

Лямбда AST · строки 155–177

```
154 Захват лямбды — []
156 Объявляет — double f = FMathd::Clamp(1.0 - Stamp.Falloff, 0.0, 1.0);
157 Объявляет — double InnerRadius = f * Stamp.Radius;
158 Объявляет — double FalloffWidth = Stamp.Radius - InnerRadius;
159 Объявляет — double BoxHalfWidth = FMathd::InvSqrt2 * InnerRadius;
161 Объявляет — FVector3d LocalPos = Stamp.LocalFrame.ToFramePoint(Position);
162 Объявляет — FAxisAlignedBox3d Box(FVector3d::Zero(), BoxHalfWidth);
163 Если (Box.Contains(LocalPos))
165   Возвращает 1.0
167 Иначе
169   Объявляет — double DistSqr = Box.DistanceSquared(LocalPos);
170   Если (DistSqr < FalloffWidth * FalloffWidth)
172     Объявляет — double t = FMathd::Clamp(FMathd::Sqrt(DistSqr) / FalloffWidth, 0.0, 1.0);
173     Возвращает (1.0 - t*t)
175   Возвращает 0.0
```

<a id="sym-669515"></a>

## UE::SculptFalloffs::MakeInverseBoxFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/StampFalloffs.h, строка 182 · function

```
TUniqueFunction<double (const FSculptBrushStamp &,const FVector3d &)> UE::SculptFalloffs::MakeInverseBoxFalloff()
```

AST · строки 182–209

```
184 Возвращает [](const FSculptBrushStamp& Stamp, const FVector3d& Position) { double f = FMathd::Clamp(1.0 - Stamp.Falloff, 0.0, 1.0); double InnerRadius = f * Stamp.Radius; double FalloffWidth = Stamp.Radius - InnerRadius; double BoxHalfWidth = FMathd::InvSqrt2 * InnerRadius; FVector3d LocalPos = Stamp.LocalFrame.ToFramePoint(Position); FAxisAlignedBox3d Box(FVector3d::Zero(), BoxHalfWidth); if (Box.Contains(LocalPos)) { return 1.0; } else { double DistSqr = Box.DistanceSquared(LocalPos); if (DistSqr < FalloffWidth * FalloffWidth) { double t = FMathd::Clamp(FMathd::Sqrt(DistSqr) / FalloffWidth, 0.0, 1.0); double w = (1.0 - t); return w * w * w; } return 0.0; } }
```

<a id="sym-669516"></a>

## UE::SculptFalloffs::MakeInverseBoxFalloff::__anon4afc6ff80802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Sculpting/StampFalloffs.h, строка 185 · function

```
UE::SculptFalloffs::MakeInverseBoxFalloff::__anon4afc6ff80802(const FSculptBrushStamp& Stamp, const FVector3d& Position)
```

Лямбда AST · строки 185–208

```
184 Захват лямбды — []
186 Объявляет — double f = FMathd::Clamp(1.0 - Stamp.Falloff, 0.0, 1.0);
187 Объявляет — double InnerRadius = f * Stamp.Radius;
188 Объявляет — double FalloffWidth = Stamp.Radius - InnerRadius;
189 Объявляет — double BoxHalfWidth = FMathd::InvSqrt2 * InnerRadius;
191 Объявляет — FVector3d LocalPos = Stamp.LocalFrame.ToFramePoint(Position);
192 Объявляет — FAxisAlignedBox3d Box(FVector3d::Zero(), BoxHalfWidth);
193 Если (Box.Contains(LocalPos))
195   Возвращает 1.0
197 Иначе
199   Объявляет — double DistSqr = Box.DistanceSquared(LocalPos);
200   Если (DistSqr < FalloffWidth * FalloffWidth)
202     Объявляет — double t = FMathd::Clamp(FMathd::Sqrt(DistSqr) / FalloffWidth, 0.0, 1.0);
203     Объявляет — double w = (1.0 - t);
204     Возвращает w * w * w
206   Возвращает 0.0
```

<a id="sym-669517"></a>

## USmoothMeshTool::USmoothMeshTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/SmoothMeshTool.h, строка 135 · prototype

```
UE_API USmoothMeshTool::USmoothMeshTool()
```

[Разбор связанной реализации](symbols-0668.md#sym-667737)

<a id="sym-669518"></a>

## USmoothMeshTool::InitializeProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/SmoothMeshTool.h, строка 137 · prototype

```
UE_API void USmoothMeshTool::InitializeProperties()
```

[Разбор связанной реализации](symbols-0668.md#sym-667738)

<a id="sym-669519"></a>

## USmoothMeshTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/SmoothMeshTool.h, строка 138 · prototype

```
UE_API void USmoothMeshTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667745)

<a id="sym-669520"></a>

## USmoothMeshTool::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/SmoothMeshTool.h, строка 140 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> USmoothMeshTool::MakeNewOperator()
```

Реализация для этой записи пока не установлена.

<a id="sym-669521"></a>

## USmoothMeshTool::RequiresInitialVtxNormals

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/SmoothMeshTool.h, строка 142 · function

```
bool USmoothMeshTool::RequiresInitialVtxNormals() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 142–142

```
142 Возвращает true
```

<a id="sym-669522"></a>

## USmoothMeshTool::HasMeshTopologyChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/SmoothMeshTool.h, строка 143 · prototype

```
UE_API bool USmoothMeshTool::HasMeshTopologyChanged() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667748)

<a id="sym-669523"></a>

## USmoothMeshTool::GetToolMessageString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/SmoothMeshTool.h, строка 145 · prototype

```
UE_API FText USmoothMeshTool::GetToolMessageString() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667746)

<a id="sym-669524"></a>

## USmoothMeshTool::GetAcceptTransactionName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/SmoothMeshTool.h, строка 146 · prototype

```
UE_API FText USmoothMeshTool::GetAcceptTransactionName() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667747)

<a id="sym-669525"></a>

## USmoothMeshTool::IsInputSelectionValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/SmoothMeshTool.h, строка 149 · function

```
bool USmoothMeshTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 149–152

```
151 Возвращает true
```

<a id="sym-669526"></a>

## USmoothMeshToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/SmoothMeshTool.h, строка 182 · prototype

```
UE_API USingleTargetWithSelectionTool * USmoothMeshToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667736)

<a id="sym-669527"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditActivityContext.h, строка 12 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-669528"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditActivityContext.h, строка 13 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMeshChange)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-669529"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditActivityContext.h, строка 14 · prototype

```
PREDECLARE_GEOMETRY(struct FGroupTopologySelection)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-669530"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditActivityContext.h, строка 15 · prototype

```
PREDECLARE_GEOMETRY(class FGroupTopology)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-669531"></a>

## UPolyEditActivityContext::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditActivityContext.h, строка 84 · prototype

```
UPolyEditActivityContext::DECLARE_MULTICAST_DELEGATE_OneParam(FOnUndoRedo,bool bGroupTopologyChanged)
```

Явное объявление · строки 84–84

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUndoRedo,bool bGroupTopologyChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-669532"></a>

## UE::Geometry::PolyEditActivityUtil::CreatePolyEditPreviewMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditActivityUtil.h, строка 20 · prototype

```
UPolyEditPreviewMesh * UE::Geometry::PolyEditActivityUtil::CreatePolyEditPreviewMesh(UInteractiveTool & Tool,const UPolyEditActivityContext & ActivityContext)
```

[Разбор связанной реализации](symbols-0668.md#sym-667759)

<a id="sym-669533"></a>

## UE::Geometry::PolyEditActivityUtil::UpdatePolyEditPreviewMaterials

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditActivityUtil.h, строка 22 · prototype

```
void UE::Geometry::PolyEditActivityUtil::UpdatePolyEditPreviewMaterials(UInteractiveTool & Tool,const UPolyEditActivityContext & ActivityContext,UPolyEditPreviewMesh & EditPreviewMesh,EPreviewMaterialType MaterialType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667760)

<a id="sym-669534"></a>

## UPolyEditCutFacesActivity::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 52 · prototype

```
UE_API void UPolyEditCutFacesActivity::Setup(UInteractiveTool * ParentTool)
```

[Разбор связанной реализации](symbols-0668.md#sym-667797)

Комментарий исходника

```
IInteractiveToolActivity
```

<a id="sym-669535"></a>

## UPolyEditCutFacesActivity::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 53 · prototype

```
UE_API void UPolyEditCutFacesActivity::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667798)

<a id="sym-669536"></a>

## UPolyEditCutFacesActivity::CanStart

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 54 · prototype

```
UE_API bool UPolyEditCutFacesActivity::CanStart() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667799)

<a id="sym-669537"></a>

## UPolyEditCutFacesActivity::Start

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 55 · prototype

```
UE_API EToolActivityStartResult UPolyEditCutFacesActivity::Start()
```

[Разбор связанной реализации](symbols-0668.md#sym-667800)

<a id="sym-669538"></a>

## UPolyEditCutFacesActivity::IsRunning

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 56 · function

```
bool UPolyEditCutFacesActivity::IsRunning() const
```

AST · строки 56–56

```
56 Возвращает bIsRunning
```

<a id="sym-669539"></a>

## UPolyEditCutFacesActivity::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 57 · prototype

```
UE_API bool UPolyEditCutFacesActivity::CanAccept() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667801)

<a id="sym-669540"></a>

## UPolyEditCutFacesActivity::End

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 58 · prototype

```
UE_API EToolActivityEndResult UPolyEditCutFacesActivity::End(EToolShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667802)

<a id="sym-669541"></a>

## UPolyEditCutFacesActivity::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 59 · prototype

```
UE_API void UPolyEditCutFacesActivity::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0668.md#sym-667808)

<a id="sym-669542"></a>

## UPolyEditCutFacesActivity::Tick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 60 · prototype

```
UE_API void UPolyEditCutFacesActivity::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0668.md#sym-667809)

<a id="sym-669543"></a>

## UPolyEditCutFacesActivity::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 63 · prototype

```
UE_API FInputRayHit UPolyEditCutFacesActivity::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667810)

Комментарий исходника

```
IClickBehaviorTarget API
```

<a id="sym-669544"></a>

## UPolyEditCutFacesActivity::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 64 · prototype

```
UE_API void UPolyEditCutFacesActivity::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667811)

<a id="sym-669545"></a>

## UPolyEditCutFacesActivity::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 67 · prototype

```
UE_API FInputRayHit UPolyEditCutFacesActivity::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667812)

Комментарий исходника

```
IHoverBehaviorTarget implementation
```

<a id="sym-669546"></a>

## UPolyEditCutFacesActivity::OnBeginHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 68 · function

```
void UPolyEditCutFacesActivity::OnBeginHover(const FInputDeviceRay & DevicePos)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-669547"></a>

## UPolyEditCutFacesActivity::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 69 · prototype

```
UE_API bool UPolyEditCutFacesActivity::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667813)

<a id="sym-669548"></a>

## UPolyEditCutFacesActivity::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 70 · function

```
void UPolyEditCutFacesActivity::OnEndHover()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-669549"></a>

## UPolyEditCutFacesActivity::Clear

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 73 · prototype

```
UE_API void UPolyEditCutFacesActivity::Clear()
```

[Разбор связанной реализации](symbols-0668.md#sym-667807)

<a id="sym-669550"></a>

## UPolyEditCutFacesActivity::BeginCutFaces

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 74 · prototype

```
UE_API void UPolyEditCutFacesActivity::BeginCutFaces()
```

[Разбор связанной реализации](symbols-0668.md#sym-667803)

<a id="sym-669551"></a>

## UPolyEditCutFacesActivity::ApplyCutFaces

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 75 · prototype

```
UE_API void UPolyEditCutFacesActivity::ApplyCutFaces()
```

[Разбор связанной реализации](symbols-0668.md#sym-667805)

<a id="sym-669552"></a>

## FPolyEditCutFacesActivityFirstPointChange::FPolyEditCutFacesActivityFirstPointChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 103 · function

```
FPolyEditCutFacesActivityFirstPointChange::FPolyEditCutFacesActivityFirstPointChange(int32 CurrentActivityStamp)
```

AST · строки 103–105

```
104 Инициализирует — : ActivityStamp(CurrentActivityStamp)
105 Пустое тело функции.
```

<a id="sym-669553"></a>

## FPolyEditCutFacesActivityFirstPointChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 107 · function

```
void FPolyEditCutFacesActivityFirstPointChange::Apply(UObject * Object)
```

Границы Ctags · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-669554"></a>

## FPolyEditCutFacesActivityFirstPointChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 108 · prototype

```
UE_API void FPolyEditCutFacesActivityFirstPointChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0668.md#sym-667814)

<a id="sym-669555"></a>

## FPolyEditCutFacesActivityFirstPointChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 109 · function

```
bool FPolyEditCutFacesActivityFirstPointChange::HasExpired(UObject * Object) const
```

AST · строки 109–112

```
111 Возвращает bHaveDoneUndo || Cast<UPolyEditCutFacesActivity>(Object)->ActivityStamp != ActivityStamp
```

<a id="sym-669556"></a>

## FPolyEditCutFacesActivityFirstPointChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditCutFacesActivity.h, строка 113 · function

```
FString FPolyEditCutFacesActivityFirstPointChange::ToString() const
```

Возвращает результат TEXT с аргументами "FPolyEditCutFacesActivityFirstPointChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает TEXT("FPolyEditCutFacesActivityFirstPointChange")
```

<a id="sym-669557"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 21 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-669558"></a>

## UPolyEditExtrudeActivity::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 276 · prototype

```
UE_API void UPolyEditExtrudeActivity::Setup(UInteractiveTool * ParentTool)
```

[Разбор связанной реализации](symbols-0668.md#sym-667820)

Комментарий исходника

```
IInteractiveToolActivity
```

<a id="sym-669559"></a>

## UPolyEditExtrudeActivity::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 277 · prototype

```
UE_API void UPolyEditExtrudeActivity::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667836)

<a id="sym-669560"></a>

## UPolyEditExtrudeActivity::CanStart

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 278 · prototype

```
UE_API bool UPolyEditExtrudeActivity::CanStart() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667837)

<a id="sym-669561"></a>

## UPolyEditExtrudeActivity::Start

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 279 · prototype

```
UE_API EToolActivityStartResult UPolyEditExtrudeActivity::Start()
```

[Разбор связанной реализации](symbols-0668.md#sym-667838)

<a id="sym-669562"></a>

## UPolyEditExtrudeActivity::IsRunning

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 280 · function

```
bool UPolyEditExtrudeActivity::IsRunning() const
```

AST · строки 280–280

```
280 Возвращает bIsRunning
```

<a id="sym-669563"></a>

## UPolyEditExtrudeActivity::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 281 · function

```
bool UPolyEditExtrudeActivity::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 281–281

```
281 Возвращает true
```

<a id="sym-669564"></a>

## UPolyEditExtrudeActivity::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 282 · prototype

```
UE_API bool UPolyEditExtrudeActivity::CanAccept() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667845)

<a id="sym-669565"></a>

## UPolyEditExtrudeActivity::End

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 283 · prototype

```
UE_API EToolActivityEndResult UPolyEditExtrudeActivity::End(EToolShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667846)

<a id="sym-669566"></a>

## UPolyEditExtrudeActivity::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 284 · prototype

```
UE_API void UPolyEditExtrudeActivity::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0668.md#sym-667850)

<a id="sym-669567"></a>

## UPolyEditExtrudeActivity::Tick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 285 · prototype

```
UE_API void UPolyEditExtrudeActivity::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0668.md#sym-667851)

<a id="sym-669568"></a>

## UPolyEditExtrudeActivity::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 288 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UPolyEditExtrudeActivity::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory
```

<a id="sym-669569"></a>

## UPolyEditExtrudeActivity::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 291 · prototype

```
UE_API FInputRayHit UPolyEditExtrudeActivity::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667852)

Комментарий исходника

```
IClickBehaviorTarget API
```

<a id="sym-669570"></a>

## UPolyEditExtrudeActivity::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 292 · prototype

```
UE_API void UPolyEditExtrudeActivity::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667853)

<a id="sym-669571"></a>

## UPolyEditExtrudeActivity::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 295 · prototype

```
UE_API FInputRayHit UPolyEditExtrudeActivity::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667854)

Комментарий исходника

```
IHoverBehaviorTarget implementation
```

<a id="sym-669572"></a>

## UPolyEditExtrudeActivity::OnBeginHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 296 · function

```
void UPolyEditExtrudeActivity::OnBeginHover(const FInputDeviceRay & DevicePos)
```

AST · строки 296–296

```
296 Пустое тело функции.
```

<a id="sym-669573"></a>

## UPolyEditExtrudeActivity::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 297 · prototype

```
UE_API bool UPolyEditExtrudeActivity::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667855)

<a id="sym-669574"></a>

## UPolyEditExtrudeActivity::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 298 · function

```
void UPolyEditExtrudeActivity::OnEndHover()
```

AST · строки 298–298

```
298 Пустое тело функции.
```

<a id="sym-669575"></a>

## UPolyEditExtrudeActivity::GetExtrudeDirection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 311 · prototype

```
UE_API FVector3d UPolyEditExtrudeActivity::GetExtrudeDirection() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667849)

<a id="sym-669576"></a>

## UPolyEditExtrudeActivity::BeginExtrude

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 312 · prototype

```
UE_API void UPolyEditExtrudeActivity::BeginExtrude()
```

[Разбор связанной реализации](symbols-0668.md#sym-667842)

<a id="sym-669577"></a>

## UPolyEditExtrudeActivity::ApplyExtrude

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 313 · prototype

```
UE_API void UPolyEditExtrudeActivity::ApplyExtrude()
```

[Разбор связанной реализации](symbols-0668.md#sym-667848)

<a id="sym-669578"></a>

## UPolyEditExtrudeActivity::ReinitializeExtrudeHeightMechanic

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 314 · prototype

```
UE_API void UPolyEditExtrudeActivity::ReinitializeExtrudeHeightMechanic()
```

[Разбор связанной реализации](symbols-0668.md#sym-667843)

<a id="sym-669579"></a>

## UPolyEditExtrudeActivity::EndInternal

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditExtrudeActivity.h, строка 315 · prototype

```
UE_API void UPolyEditExtrudeActivity::EndInternal()
```

[Разбор связанной реализации](symbols-0668.md#sym-667847)

<a id="sym-669580"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 23 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMeshChange)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-669581"></a>

## UPolyEditInsertEdgeActivity::UPolyEditInsertEdgeActivity

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 78 · function

```
UPolyEditInsertEdgeActivity::UPolyEditInsertEdgeActivity()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-669582"></a>

## UPolyEditInsertEdgeActivity::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 80 · prototype

```
UE_API void UPolyEditInsertEdgeActivity::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0668.md#sym-667929)

<a id="sym-669583"></a>

## UPolyEditInsertEdgeActivity::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 83 · prototype

```
UE_API void UPolyEditInsertEdgeActivity::Setup(UInteractiveTool * ParentTool)
```

[Разбор связанной реализации](symbols-0668.md#sym-667916)

Комментарий исходника

```
IInteractiveToolActivity
```

<a id="sym-669584"></a>

## UPolyEditInsertEdgeActivity::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 84 · prototype

```
UE_API void UPolyEditInsertEdgeActivity::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667919)

<a id="sym-669585"></a>

## UPolyEditInsertEdgeActivity::CanStart

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 85 · prototype

```
UE_API bool UPolyEditInsertEdgeActivity::CanStart() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667925)

<a id="sym-669586"></a>

## UPolyEditInsertEdgeActivity::Start

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 86 · prototype

```
UE_API EToolActivityStartResult UPolyEditInsertEdgeActivity::Start()
```

[Разбор связанной реализации](symbols-0668.md#sym-667920)

<a id="sym-669587"></a>

## UPolyEditInsertEdgeActivity::IsRunning

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 87 · function

```
bool UPolyEditInsertEdgeActivity::IsRunning() const
```

AST · строки 87–87

```
87 Возвращает bIsRunning
```

<a id="sym-669588"></a>

## UPolyEditInsertEdgeActivity::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 88 · prototype

```
UE_API bool UPolyEditInsertEdgeActivity::CanAccept() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667928)

<a id="sym-669589"></a>

## UPolyEditInsertEdgeActivity::End

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 89 · prototype

```
UE_API EToolActivityEndResult UPolyEditInsertEdgeActivity::End(EToolShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667921)

<a id="sym-669590"></a>

## UPolyEditInsertEdgeActivity::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 90 · prototype

```
UE_API void UPolyEditInsertEdgeActivity::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0668.md#sym-667927)

<a id="sym-669591"></a>

## UPolyEditInsertEdgeActivity::Tick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 91 · prototype

```
UE_API void UPolyEditInsertEdgeActivity::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0668.md#sym-667926)

<a id="sym-669592"></a>

## UPolyEditInsertEdgeActivity::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 94 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UPolyEditInsertEdgeActivity::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory
```

<a id="sym-669593"></a>

## UPolyEditInsertEdgeActivity::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 97 · prototype

```
UE_API FInputRayHit UPolyEditInsertEdgeActivity::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667935)

Комментарий исходника

```
IClickBehaviorTarget
```

<a id="sym-669594"></a>

## UPolyEditInsertEdgeActivity::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 98 · prototype

```
UE_API void UPolyEditInsertEdgeActivity::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667936)

<a id="sym-669595"></a>

## UPolyEditInsertEdgeActivity::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 101 · prototype

```
UE_API FInputRayHit UPolyEditInsertEdgeActivity::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667932)

Комментарий исходника

```
IHoverBehaviorTarget
```

<a id="sym-669596"></a>

## UPolyEditInsertEdgeActivity::OnBeginHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 102 · function

```
void UPolyEditInsertEdgeActivity::OnBeginHover(const FInputDeviceRay & DevicePos)
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-669597"></a>

## UPolyEditInsertEdgeActivity::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 103 · prototype

```
UE_API bool UPolyEditInsertEdgeActivity::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667933)

<a id="sym-669598"></a>

## UPolyEditInsertEdgeActivity::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 104 · prototype

```
UE_API void UPolyEditInsertEdgeActivity::OnEndHover()
```

[Разбор связанной реализации](symbols-0668.md#sym-667934)

<a id="sym-669599"></a>

## UPolyEditInsertEdgeActivity::UpdateComputeInputs

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 155 · prototype

```
UE_API void UPolyEditInsertEdgeActivity::UpdateComputeInputs()
```

[Разбор связанной реализации](symbols-0668.md#sym-667918)

<a id="sym-669600"></a>

## UPolyEditInsertEdgeActivity::SetupPreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 157 · prototype

```
UE_API void UPolyEditInsertEdgeActivity::SetupPreview()
```

[Разбор связанной реализации](symbols-0668.md#sym-667922)

<a id="sym-669601"></a>

## UPolyEditInsertEdgeActivity::TopologyHitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 159 · prototype

```
UE_API bool UPolyEditInsertEdgeActivity::TopologyHitTest(const FRay & WorldRay,FVector3d & RayPositionOut,FRay3d * LocalRayOut=nullptr)
```

[Разбор связанной реализации](symbols-0668.md#sym-667937)

<a id="sym-669602"></a>

## UPolyEditInsertEdgeActivity::GetHoveredItem

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 160 · prototype

```
UE_API bool UPolyEditInsertEdgeActivity::GetHoveredItem(const FRay & WorldRay,FGroupEdgeInserter::FGroupEdgeSplitPoint & PointOut,int32 & TopologyElementIDOut,bool & bIsCornerOut,FVector3d & PositionOut,FRay3d * LocalRayOut=nullptr)
```

[Разбор связанной реализации](symbols-0668.md#sym-667938)

<a id="sym-669603"></a>

## UPolyEditInsertEdgeActivity::ConditionallyUpdatePreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 163 · prototype

```
UE_API void UPolyEditInsertEdgeActivity::ConditionallyUpdatePreview(const FGroupEdgeInserter::FGroupEdgeSplitPoint & NewEndPoint,int32 NewEndTopologyID,bool bNewEndIsCorner,int32 NewCommonGroupID,int32 NewBoundaryIndex)
```

[Разбор связанной реализации](symbols-0668.md#sym-667931)

<a id="sym-669604"></a>

## UPolyEditInsertEdgeActivity::ClearPreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 166 · prototype

```
UE_API void UPolyEditInsertEdgeActivity::ClearPreview(bool bClearDrawnElements)
```

[Разбор связанной реализации](symbols-0668.md#sym-667930)

<a id="sym-669605"></a>

## UPolyEditInsertEdgeActivity::GetCornerTangent

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 168 · prototype

```
UE_API void UPolyEditInsertEdgeActivity::GetCornerTangent(int32 CornerID,int32 GroupID,int32 BoundaryIndex,FVector3d & TangentOut)
```

[Разбор связанной реализации](symbols-0668.md#sym-667939)

<a id="sym-669606"></a>

## UPolyEditInsertEdgeActivity::ExpireChanges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 174 · function

```
void UPolyEditInsertEdgeActivity::ExpireChanges()
```

AST · строки 174–177

```
176 Операция — ++CurrentChangeStamp
```

<a id="sym-669607"></a>

## FGroupEdgeInsertionFirstPointChange::FGroupEdgeInsertionFirstPointChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 186 · function

```
FGroupEdgeInsertionFirstPointChange::FGroupEdgeInsertionFirstPointChange(int32 CurrentChangeStamp)
```

AST · строки 186–188

```
187 Инициализирует — : ChangeStamp(CurrentChangeStamp)
188 Пустое тело функции.
```

<a id="sym-669608"></a>

## FGroupEdgeInsertionFirstPointChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 190 · function

```
void FGroupEdgeInsertionFirstPointChange::Apply(UObject * Object)
```

Границы Ctags · строки 190–190

```
190 Пустое тело функции.
```

<a id="sym-669609"></a>

## FGroupEdgeInsertionFirstPointChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 191 · prototype

```
UE_API void FGroupEdgeInsertionFirstPointChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0668.md#sym-667942)

<a id="sym-669610"></a>

## FGroupEdgeInsertionFirstPointChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 192 · function

```
bool FGroupEdgeInsertionFirstPointChange::HasExpired(UObject * Object) const
```

AST · строки 192–199

```
194 Объявляет — UPolyEditInsertEdgeActivity* Activity = Cast<UPolyEditInsertEdgeActivity>(Object);
195 Возвращает bHaveDoneUndo || Activity->CurrentChangeStamp != ChangeStamp // We only allow undo if we're looking for the next point or waiting for completion, i.e. when // we have a start point to undo. || Activity->ToolState == UPolyEditInsertEdgeActivity::EState::GettingStart
```

<a id="sym-669611"></a>

## FGroupEdgeInsertionFirstPointChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeActivity.h, строка 200 · function

```
FString FGroupEdgeInsertionFirstPointChange::ToString() const
```

Возвращает результат TEXT с аргументами "FGroupEdgeInsertionFirstPointChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает TEXT("FGroupEdgeInsertionFirstPointChange")
```

<a id="sym-669612"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 22 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMeshChange)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-669613"></a>

## UPolyEditInsertEdgeLoopActivity::UPolyEditInsertEdgeLoopActivity

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 107 · function

```
UPolyEditInsertEdgeLoopActivity::UPolyEditInsertEdgeLoopActivity()
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-669614"></a>

## UPolyEditInsertEdgeLoopActivity::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 109 · prototype

```
UE_API void UPolyEditInsertEdgeLoopActivity::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0668.md#sym-667957)

<a id="sym-669615"></a>

## UPolyEditInsertEdgeLoopActivity::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 112 · prototype

```
UE_API void UPolyEditInsertEdgeLoopActivity::Setup(UInteractiveTool * ParentTool)
```

[Разбор связанной реализации](symbols-0668.md#sym-667944)

Комментарий исходника

```
IInteractiveToolActivity
```

<a id="sym-669616"></a>

## UPolyEditInsertEdgeLoopActivity::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 113 · prototype

```
UE_API void UPolyEditInsertEdgeLoopActivity::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667947)

<a id="sym-669617"></a>

## UPolyEditInsertEdgeLoopActivity::CanStart

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 114 · prototype

```
UE_API bool UPolyEditInsertEdgeLoopActivity::CanStart() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667953)

<a id="sym-669618"></a>

## UPolyEditInsertEdgeLoopActivity::Start

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 115 · prototype

```
UE_API EToolActivityStartResult UPolyEditInsertEdgeLoopActivity::Start()
```

[Разбор связанной реализации](symbols-0668.md#sym-667948)

<a id="sym-669619"></a>

## UPolyEditInsertEdgeLoopActivity::IsRunning

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 116 · function

```
bool UPolyEditInsertEdgeLoopActivity::IsRunning() const
```

AST · строки 116–116

```
116 Возвращает bIsRunning
```

<a id="sym-669620"></a>

## UPolyEditInsertEdgeLoopActivity::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 117 · prototype

```
UE_API bool UPolyEditInsertEdgeLoopActivity::CanAccept() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667956)

<a id="sym-669621"></a>

## UPolyEditInsertEdgeLoopActivity::End

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 118 · prototype

```
UE_API EToolActivityEndResult UPolyEditInsertEdgeLoopActivity::End(EToolShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667949)

<a id="sym-669622"></a>

## UPolyEditInsertEdgeLoopActivity::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 119 · prototype

```
UE_API void UPolyEditInsertEdgeLoopActivity::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0668.md#sym-667955)

<a id="sym-669623"></a>

## UPolyEditInsertEdgeLoopActivity::Tick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 120 · prototype

```
UE_API void UPolyEditInsertEdgeLoopActivity::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0668.md#sym-667954)

<a id="sym-669624"></a>

## UPolyEditInsertEdgeLoopActivity::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 123 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UPolyEditInsertEdgeLoopActivity::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory
```

<a id="sym-669625"></a>

## UPolyEditInsertEdgeLoopActivity::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 126 · prototype

```
UE_API FInputRayHit UPolyEditInsertEdgeLoopActivity::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667965)

Комментарий исходника

```
IClickBehaviorTarget
```

<a id="sym-669626"></a>

## UPolyEditInsertEdgeLoopActivity::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 127 · prototype

```
UE_API void UPolyEditInsertEdgeLoopActivity::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667966)

<a id="sym-669627"></a>

## UPolyEditInsertEdgeLoopActivity::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 130 · prototype

```
UE_API FInputRayHit UPolyEditInsertEdgeLoopActivity::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667962)

Комментарий исходника

```
IHoverBehaviorTarget
```

<a id="sym-669628"></a>

## UPolyEditInsertEdgeLoopActivity::OnBeginHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 131 · function

```
void UPolyEditInsertEdgeLoopActivity::OnBeginHover(const FInputDeviceRay & DevicePos)
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-669629"></a>

## UPolyEditInsertEdgeLoopActivity::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 132 · prototype

```
UE_API bool UPolyEditInsertEdgeLoopActivity::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667963)

<a id="sym-669630"></a>

## UPolyEditInsertEdgeLoopActivity::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 133 · prototype

```
UE_API void UPolyEditInsertEdgeLoopActivity::OnEndHover()
```

[Разбор связанной реализации](symbols-0668.md#sym-667964)

<a id="sym-669631"></a>

## UPolyEditInsertEdgeLoopActivity::SetupPreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 160 · prototype

```
UE_API void UPolyEditInsertEdgeLoopActivity::SetupPreview()
```

[Разбор связанной реализации](symbols-0668.md#sym-667950)

<a id="sym-669632"></a>

## UPolyEditInsertEdgeLoopActivity::HitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 162 · prototype

```
UE_API FInputRayHit UPolyEditInsertEdgeLoopActivity::HitTest(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0668.md#sym-667958)

<a id="sym-669633"></a>

## UPolyEditInsertEdgeLoopActivity::UpdateHoveredItem

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 163 · prototype

```
UE_API bool UPolyEditInsertEdgeLoopActivity::UpdateHoveredItem(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0668.md#sym-667959)

<a id="sym-669634"></a>

## UPolyEditInsertEdgeLoopActivity::UpdateComputeInputs

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 168 · prototype

```
UE_API void UPolyEditInsertEdgeLoopActivity::UpdateComputeInputs()
```

[Разбор связанной реализации](symbols-0668.md#sym-667946)

<a id="sym-669635"></a>

## UPolyEditInsertEdgeLoopActivity::ConditionallyUpdatePreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 170 · prototype

```
UE_API void UPolyEditInsertEdgeLoopActivity::ConditionallyUpdatePreview(int32 NewGroupID,double * NewInputLength=nullptr)
```

[Разбор связанной реализации](symbols-0668.md#sym-667961)

<a id="sym-669636"></a>

## UPolyEditInsertEdgeLoopActivity::ClearPreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsertEdgeLoopActivity.h, строка 171 · prototype

```
UE_API void UPolyEditInsertEdgeLoopActivity::ClearPreview()
```

[Разбор связанной реализации](symbols-0668.md#sym-667960)

<a id="sym-669637"></a>

## UPolyEditInsetOutsetActivity::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsetOutsetActivity.h, строка 63 · prototype

```
UE_API void UPolyEditInsetOutsetActivity::Setup(UInteractiveTool * ParentTool)
```

[Разбор связанной реализации](symbols-0668.md#sym-667967)

Комментарий исходника

```
IInteractiveToolActivity
```

<a id="sym-669638"></a>

## UPolyEditInsetOutsetActivity::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsetOutsetActivity.h, строка 64 · prototype

```
UE_API void UPolyEditInsetOutsetActivity::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667968)

<a id="sym-669639"></a>

## UPolyEditInsetOutsetActivity::CanStart

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsetOutsetActivity.h, строка 65 · prototype

```
UE_API bool UPolyEditInsetOutsetActivity::CanStart() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667969)

<a id="sym-669640"></a>

## UPolyEditInsetOutsetActivity::Start

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsetOutsetActivity.h, строка 66 · prototype

```
UE_API EToolActivityStartResult UPolyEditInsetOutsetActivity::Start()
```

[Разбор связанной реализации](symbols-0668.md#sym-667970)

<a id="sym-669641"></a>

## UPolyEditInsetOutsetActivity::IsRunning

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsetOutsetActivity.h, строка 67 · function

```
bool UPolyEditInsetOutsetActivity::IsRunning() const
```

AST · строки 67–67

```
67 Возвращает bIsRunning
```

<a id="sym-669642"></a>

## UPolyEditInsetOutsetActivity::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsetOutsetActivity.h, строка 68 · prototype

```
UE_API bool UPolyEditInsetOutsetActivity::CanAccept() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667971)

<a id="sym-669643"></a>

## UPolyEditInsetOutsetActivity::End

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsetOutsetActivity.h, строка 69 · prototype

```
UE_API EToolActivityEndResult UPolyEditInsetOutsetActivity::End(EToolShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667972)

<a id="sym-669644"></a>

## UPolyEditInsetOutsetActivity::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsetOutsetActivity.h, строка 70 · prototype

```
UE_API void UPolyEditInsetOutsetActivity::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0668.md#sym-667977)

<a id="sym-669645"></a>

## UPolyEditInsetOutsetActivity::Tick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsetOutsetActivity.h, строка 71 · prototype

```
UE_API void UPolyEditInsetOutsetActivity::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0668.md#sym-667978)

<a id="sym-669646"></a>

## UPolyEditInsetOutsetActivity::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsetOutsetActivity.h, строка 74 · prototype

```
UE_API FInputRayHit UPolyEditInsetOutsetActivity::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667979)

Комментарий исходника

```
IClickBehaviorTarget API
```

<a id="sym-669647"></a>

## UPolyEditInsetOutsetActivity::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsetOutsetActivity.h, строка 75 · prototype

```
UE_API void UPolyEditInsetOutsetActivity::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667980)

<a id="sym-669648"></a>

## UPolyEditInsetOutsetActivity::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsetOutsetActivity.h, строка 78 · prototype

```
UE_API FInputRayHit UPolyEditInsetOutsetActivity::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667981)

Комментарий исходника

```
IHoverBehaviorTarget implementation
```

<a id="sym-669649"></a>

## UPolyEditInsetOutsetActivity::OnBeginHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsetOutsetActivity.h, строка 79 · function

```
void UPolyEditInsetOutsetActivity::OnBeginHover(const FInputDeviceRay & DevicePos)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-669650"></a>

## UPolyEditInsetOutsetActivity::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsetOutsetActivity.h, строка 80 · prototype

```
UE_API bool UPolyEditInsetOutsetActivity::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667982)

<a id="sym-669651"></a>

## UPolyEditInsetOutsetActivity::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsetOutsetActivity.h, строка 81 · function

```
void UPolyEditInsetOutsetActivity::OnEndHover()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-669652"></a>

## UPolyEditInsetOutsetActivity::Clear

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsetOutsetActivity.h, строка 87 · prototype

```
UE_API void UPolyEditInsetOutsetActivity::Clear()
```

[Разбор связанной реализации](symbols-0668.md#sym-667976)

<a id="sym-669653"></a>

## UPolyEditInsetOutsetActivity::BeginInset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsetOutsetActivity.h, строка 88 · prototype

```
UE_API bool UPolyEditInsetOutsetActivity::BeginInset()
```

[Разбор связанной реализации](symbols-0668.md#sym-667973)

<a id="sym-669654"></a>

## UPolyEditInsetOutsetActivity::ApplyInset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditInsetOutsetActivity.h, строка 89 · prototype

```
UE_API void UPolyEditInsetOutsetActivity::ApplyInset()
```

[Разбор связанной реализации](symbols-0668.md#sym-667975)

<a id="sym-669655"></a>

## UPolyEditPlanarProjectionUVActivity::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditPlanarProjectionUVActivity.h, строка 43 · prototype

```
UE_API void UPolyEditPlanarProjectionUVActivity::Setup(UInteractiveTool * ParentTool)
```

[Разбор связанной реализации](symbols-0668.md#sym-667983)

Комментарий исходника

```
IInteractiveToolActivity
```

<a id="sym-669656"></a>

## UPolyEditPlanarProjectionUVActivity::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditPlanarProjectionUVActivity.h, строка 44 · prototype

```
UE_API void UPolyEditPlanarProjectionUVActivity::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667984)

<a id="sym-669657"></a>

## UPolyEditPlanarProjectionUVActivity::CanStart

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditPlanarProjectionUVActivity.h, строка 45 · prototype

```
UE_API bool UPolyEditPlanarProjectionUVActivity::CanStart() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667985)

<a id="sym-669658"></a>

## UPolyEditPlanarProjectionUVActivity::Start

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditPlanarProjectionUVActivity.h, строка 46 · prototype

```
UE_API EToolActivityStartResult UPolyEditPlanarProjectionUVActivity::Start()
```

[Разбор связанной реализации](symbols-0668.md#sym-667986)

<a id="sym-669659"></a>

## UPolyEditPlanarProjectionUVActivity::IsRunning

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditPlanarProjectionUVActivity.h, строка 47 · function

```
bool UPolyEditPlanarProjectionUVActivity::IsRunning() const
```

AST · строки 47–47

```
47 Возвращает bIsRunning
```

<a id="sym-669660"></a>

## UPolyEditPlanarProjectionUVActivity::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditPlanarProjectionUVActivity.h, строка 48 · prototype

```
UE_API bool UPolyEditPlanarProjectionUVActivity::CanAccept() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667987)

<a id="sym-669661"></a>

## UPolyEditPlanarProjectionUVActivity::End

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditPlanarProjectionUVActivity.h, строка 49 · prototype

```
UE_API EToolActivityEndResult UPolyEditPlanarProjectionUVActivity::End(EToolShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667988)

<a id="sym-669662"></a>

## UPolyEditPlanarProjectionUVActivity::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditPlanarProjectionUVActivity.h, строка 50 · prototype

```
UE_API void UPolyEditPlanarProjectionUVActivity::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0668.md#sym-667995)

<a id="sym-669663"></a>

## UPolyEditPlanarProjectionUVActivity::Tick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditPlanarProjectionUVActivity.h, строка 51 · prototype

```
UE_API void UPolyEditPlanarProjectionUVActivity::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0668.md#sym-667996)

<a id="sym-669664"></a>

## UPolyEditPlanarProjectionUVActivity::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditPlanarProjectionUVActivity.h, строка 54 · prototype

```
UE_API FInputRayHit UPolyEditPlanarProjectionUVActivity::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667997)

Комментарий исходника

```
IClickBehaviorTarget API
```

<a id="sym-669665"></a>

## UPolyEditPlanarProjectionUVActivity::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditPlanarProjectionUVActivity.h, строка 55 · prototype

```
UE_API void UPolyEditPlanarProjectionUVActivity::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667998)

<a id="sym-669666"></a>

## UPolyEditPlanarProjectionUVActivity::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditPlanarProjectionUVActivity.h, строка 58 · prototype

```
UE_API FInputRayHit UPolyEditPlanarProjectionUVActivity::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667999)

Комментарий исходника

```
IHoverBehaviorTarget implementation
```

<a id="sym-669667"></a>

## UPolyEditPlanarProjectionUVActivity::OnBeginHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditPlanarProjectionUVActivity.h, строка 59 · function

```
void UPolyEditPlanarProjectionUVActivity::OnBeginHover(const FInputDeviceRay & DevicePos)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-669668"></a>

## UPolyEditPlanarProjectionUVActivity::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditPlanarProjectionUVActivity.h, строка 60 · prototype

```
UE_API bool UPolyEditPlanarProjectionUVActivity::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0668.md#sym-668000)

<a id="sym-669669"></a>

## UPolyEditPlanarProjectionUVActivity::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditPlanarProjectionUVActivity.h, строка 61 · function

```
void UPolyEditPlanarProjectionUVActivity::OnEndHover()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-669670"></a>

## UPolyEditPlanarProjectionUVActivity::Clear

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditPlanarProjectionUVActivity.h, строка 64 · prototype

```
UE_API void UPolyEditPlanarProjectionUVActivity::Clear()
```

[Разбор связанной реализации](symbols-0668.md#sym-667994)

<a id="sym-669671"></a>

## UPolyEditPlanarProjectionUVActivity::BeginSetUVs

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditPlanarProjectionUVActivity.h, строка 65 · prototype

```
UE_API void UPolyEditPlanarProjectionUVActivity::BeginSetUVs()
```

[Разбор связанной реализации](symbols-0668.md#sym-667989)

<a id="sym-669672"></a>

## UPolyEditPlanarProjectionUVActivity::UpdateSetUVS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditPlanarProjectionUVActivity.h, строка 66 · prototype

```
UE_API void UPolyEditPlanarProjectionUVActivity::UpdateSetUVS()
```

[Разбор связанной реализации](symbols-0668.md#sym-667991)

<a id="sym-669673"></a>

## UPolyEditPlanarProjectionUVActivity::ApplySetUVs

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ToolActivities/PolyEditPlanarProjectionUVActivity.h, строка 67 · prototype

```
UE_API void UPolyEditPlanarProjectionUVActivity::ApplySetUVs()
```

[Разбор связанной реализации](symbols-0668.md#sym-667993)

<a id="sym-669674"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVLayoutTool.h, строка 27 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-669675"></a>

## UUVLayoutToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVLayoutTool.h, строка 38 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UUVLayoutToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0669.md#sym-668001)

<a id="sym-669676"></a>

## UUVLayoutToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVLayoutTool.h, строка 39 · prototype

```
UE_API bool UUVLayoutToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0669.md#sym-668002)

<a id="sym-669677"></a>

## UUVLayoutToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVLayoutTool.h, строка 42 · prototype

```
UE_API const FToolTargetTypeRequirements & UUVLayoutToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0669.md#sym-668004)

<a id="sym-669678"></a>

## UUVLayoutTool::UUVLayoutTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVLayoutTool.h, строка 56 · prototype

```
UE_API UUVLayoutTool::UUVLayoutTool()
```

[Разбор связанной реализации](symbols-0669.md#sym-668005)

<a id="sym-669679"></a>

## UUVLayoutTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVLayoutTool.h, строка 58 · prototype

```
UE_API void UUVLayoutTool::Setup()
```

[Разбор связанной реализации](symbols-0669.md#sym-668006)

<a id="sym-669680"></a>

## UUVLayoutTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVLayoutTool.h, строка 59 · prototype

```
UE_API void UUVLayoutTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0669.md#sym-668011)

<a id="sym-669681"></a>

## UUVLayoutTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVLayoutTool.h, строка 61 · prototype

```
UE_API void UUVLayoutTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0669.md#sym-668014)

<a id="sym-669682"></a>

## UUVLayoutTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVLayoutTool.h, строка 62 · prototype

```
UE_API void UUVLayoutTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0669.md#sym-668013)

<a id="sym-669683"></a>

## UUVLayoutTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVLayoutTool.h, строка 64 · function

```
bool UUVLayoutTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–64

```
64 Возвращает true
```

<a id="sym-669684"></a>

## UUVLayoutTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVLayoutTool.h, строка 65 · function

```
bool UUVLayoutTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-669685"></a>

## UUVLayoutTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVLayoutTool.h, строка 66 · prototype

```
UE_API bool UUVLayoutTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0669.md#sym-668019)

<a id="sym-669686"></a>

## UUVLayoutTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVLayoutTool.h, строка 68 · prototype

```
UE_API void UUVLayoutTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0669.md#sym-668015)

<a id="sym-669687"></a>

## UUVLayoutTool::GetSelectedUVChannel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVLayoutTool.h, строка 70 · prototype

```
UE_API int32 UUVLayoutTool::GetSelectedUVChannel() const
```

[Разбор связанной реализации](symbols-0669.md#sym-668012)

<a id="sym-669688"></a>

## UUVLayoutTool::IsInputSelectionValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVLayoutTool.h, строка 73 · function

```
bool UUVLayoutTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–76

```
75 Возвращает true
```

<a id="sym-669689"></a>

## UUVLayoutTool::UpdateNumPreviews

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVLayoutTool.h, строка 99 · prototype

```
UE_API void UUVLayoutTool::UpdateNumPreviews()
```

[Разбор связанной реализации](symbols-0669.md#sym-668008)

<a id="sym-669690"></a>

## UUVLayoutTool::UpdateVisualization

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVLayoutTool.h, строка 101 · prototype

```
UE_API void UUVLayoutTool::UpdateVisualization()
```

[Разбор связанной реализации](symbols-0669.md#sym-668018)

<a id="sym-669691"></a>

## UUVLayoutTool::UpdatePreviewMaterial

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVLayoutTool.h, строка 103 · prototype

```
UE_API void UUVLayoutTool::UpdatePreviewMaterial()
```

[Разбор связанной реализации](symbols-0669.md#sym-668017)

<a id="sym-669692"></a>

## UUVLayoutTool::OnPreviewMeshUpdated

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVLayoutTool.h, строка 105 · prototype

```
UE_API void UUVLayoutTool::OnPreviewMeshUpdated(UMeshOpPreviewWithBackgroundCompute * Compute)
```

[Разбор связанной реализации](symbols-0669.md#sym-668016)

<a id="sym-669693"></a>

## UUVLayoutTool::GenerateAsset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVLayoutTool.h, строка 107 · prototype

```
UE_API void UUVLayoutTool::GenerateAsset(const TArray<FDynamicMeshOpResult> & Results)
```

[Разбор связанной реализации](symbols-0669.md#sym-668020)

<a id="sym-669694"></a>

## UUVProjectionToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 37 · prototype

```
UE_API USingleTargetWithSelectionTool * UUVProjectionToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0669.md#sym-668021)

<a id="sym-669695"></a>

## UUVProjectionToolBuilder::RequiresInputSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 39 · function

```
bool UUVProjectionToolBuilder::RequiresInputSelection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-669696"></a>

## UUVProjectionToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 40 · prototype

```
UE_API bool UUVProjectionToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0669.md#sym-668022)

<a id="sym-669697"></a>

## UUVProjectionToolEditActions::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 62 · function

```
void UUVProjectionToolEditActions::Initialize(UUVProjectionTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–62

```
62 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-669698"></a>

## UUVProjectionToolEditActions::PostAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 63 · prototype

```
UE_API void UUVProjectionToolEditActions::PostAction(EUVProjectionToolActions Action)
```

[Разбор связанной реализации](symbols-0669.md#sym-668024)

<a id="sym-669699"></a>

## UUVProjectionToolEditActions::AutoFit

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 67 · function

```
void UUVProjectionToolEditActions::AutoFit()
```

Передаёт управление PostAction с аргументами EUVProjectionToolActions::AutoFit. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает PostAction(EUVProjectionToolActions::AutoFit)
```

<a id="sym-669700"></a>

## UUVProjectionToolEditActions::AutoFitAlign

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 74 · function

```
void UUVProjectionToolEditActions::AutoFitAlign()
```

Передаёт управление PostAction с аргументами EUVProjectionToolActions::AutoFitAlign. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает PostAction(EUVProjectionToolActions::AutoFitAlign)
```

<a id="sym-669701"></a>

## UUVProjectionToolEditActions::Reset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 81 · function

```
void UUVProjectionToolEditActions::Reset()
```

Передаёт управление PostAction с аргументами EUVProjectionToolActions::Reset. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает PostAction(EUVProjectionToolActions::Reset)
```

<a id="sym-669702"></a>

## UUVProjectionOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 196 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UUVProjectionOperatorFactory::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-669703"></a>

## UUVProjectionTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 215 · prototype

```
UE_API void UUVProjectionTool::Setup()
```

[Разбор связанной реализации](symbols-0669.md#sym-668025)

<a id="sym-669704"></a>

## UUVProjectionTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 216 · prototype

```
UE_API void UUVProjectionTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0669.md#sym-668035)

<a id="sym-669705"></a>

## UUVProjectionTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 218 · prototype

```
UE_API void UUVProjectionTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0669.md#sym-668045)

<a id="sym-669706"></a>

## UUVProjectionTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 219 · prototype

```
UE_API void UUVProjectionTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0669.md#sym-668043)

<a id="sym-669707"></a>

## UUVProjectionTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 221 · prototype

```
UE_API void UUVProjectionTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0669.md#sym-668044)

<a id="sym-669708"></a>

## UUVProjectionTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 223 · function

```
bool UUVProjectionTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 223–223

```
223 Возвращает true
```

<a id="sym-669709"></a>

## UUVProjectionTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 224 · function

```
bool UUVProjectionTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 224–224

```
224 Возвращает true
```

<a id="sym-669710"></a>

## UUVProjectionTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 225 · prototype

```
UE_API bool UUVProjectionTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0669.md#sym-668053)

<a id="sym-669711"></a>

## UUVProjectionTool::RequestAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 227 · prototype

```
UE_API void UUVProjectionTool::RequestAction(EUVProjectionToolActions ActionType)
```

[Разбор связанной реализации](symbols-0669.md#sym-668036)

<a id="sym-669712"></a>

## UUVProjectionTool::OnInitializationModeChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 277 · prototype

```
UE_API void UUVProjectionTool::OnInitializationModeChanged()
```

[Разбор связанной реализации](symbols-0669.md#sym-668054)

<a id="sym-669713"></a>

## UUVProjectionTool::ApplyInitializationMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 278 · prototype

```
UE_API void UUVProjectionTool::ApplyInitializationMode()
```

[Разбор связанной реализации](symbols-0669.md#sym-668055)

<a id="sym-669714"></a>

## UUVProjectionTool::InitializeMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 284 · prototype

```
UE_API void UUVProjectionTool::InitializeMesh()
```

[Разбор связанной реализации](symbols-0669.md#sym-668038)

<a id="sym-669715"></a>

## UUVProjectionTool::UpdateNumPreviews

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 285 · prototype

```
UE_API void UUVProjectionTool::UpdateNumPreviews()
```

[Разбор связанной реализации](symbols-0669.md#sym-668034)

<a id="sym-669716"></a>

## UUVProjectionTool::TransformChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 287 · prototype

```
UE_API void UUVProjectionTool::TransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0669.md#sym-668052)

<a id="sym-669717"></a>

## UUVProjectionTool::OnMaterialSettingsChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 289 · prototype

```
UE_API void UUVProjectionTool::OnMaterialSettingsChanged()
```

[Разбор связанной реализации](symbols-0669.md#sym-668046)

<a id="sym-669718"></a>

## UUVProjectionTool::OnMeshUpdated

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 290 · prototype

```
UE_API void UUVProjectionTool::OnMeshUpdated(UMeshOpPreviewWithBackgroundCompute * PreviewCompute)
```

[Разбор связанной реализации](symbols-0669.md#sym-668047)

<a id="sym-669719"></a>

## UUVProjectionTool::GetProjectionBox

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 292 · prototype

```
UE_API UE::Geometry::FOrientedBox3d UUVProjectionTool::GetProjectionBox() const
```

[Разбор связанной реализации](symbols-0669.md#sym-668042)

<a id="sym-669720"></a>

## UUVProjectionTool::UpdatePlaneFromClick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 304 · prototype

```
UE_API void UUVProjectionTool::UpdatePlaneFromClick(const FVector3d & Position,const FVector3d & Normal,bool bTransitionOnly)
```

[Разбор связанной реализации](symbols-0669.md#sym-668051)

<a id="sym-669721"></a>

## UUVProjectionTool::ApplyAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 312 · prototype

```
UE_API void UUVProjectionTool::ApplyAction(EUVProjectionToolActions ActionType)
```

[Разбор связанной реализации](symbols-0669.md#sym-668056)

<a id="sym-669722"></a>

## UUVProjectionTool::ApplyAction_AutoFit

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 313 · prototype

```
UE_API void UUVProjectionTool::ApplyAction_AutoFit(bool bAlign)
```

[Разбор связанной реализации](symbols-0669.md#sym-668057)

<a id="sym-669723"></a>

## UUVProjectionTool::ApplyAction_Reset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/UVProjectionTool.h, строка 314 · prototype

```
UE_API void UUVProjectionTool::ApplyAction_Reset()
```

[Разбор связанной реализации](symbols-0669.md#sym-668060)

<a id="sym-669724"></a>

## UWeldMeshEdgesToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/WeldMeshEdgesTool.h, строка 32 · prototype

```
UE_API USingleTargetWithSelectionTool * UWeldMeshEdgesToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0669.md#sym-668061)

<a id="sym-669725"></a>

## UWeldMeshEdgesToolBuilder::RequiresInputSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/WeldMeshEdgesTool.h, строка 34 · function

```
bool UWeldMeshEdgesToolBuilder::RequiresInputSelection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-669726"></a>

## UWeldMeshEdgesOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/WeldMeshEdgesTool.h, строка 112 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UWeldMeshEdgesOperatorFactory::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-669727"></a>

## UWeldMeshEdgesTool::UWeldMeshEdgesTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/WeldMeshEdgesTool.h, строка 127 · prototype

```
UE_API UWeldMeshEdgesTool::UWeldMeshEdgesTool()
```

[Разбор связанной реализации](symbols-0669.md#sym-668067)

<a id="sym-669728"></a>

## UWeldMeshEdgesTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/WeldMeshEdgesTool.h, строка 129 · prototype

```
UE_API void UWeldMeshEdgesTool::Setup()
```

[Разбор связанной реализации](symbols-0669.md#sym-668068)

<a id="sym-669729"></a>

## UWeldMeshEdgesTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/WeldMeshEdgesTool.h, строка 130 · prototype

```
UE_API void UWeldMeshEdgesTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0669.md#sym-668083)

<a id="sym-669730"></a>

## UWeldMeshEdgesTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/WeldMeshEdgesTool.h, строка 132 · prototype

```
UE_API void UWeldMeshEdgesTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0669.md#sym-668085)

<a id="sym-669731"></a>

## UWeldMeshEdgesTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/WeldMeshEdgesTool.h, строка 134 · function

```
bool UWeldMeshEdgesTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 134–134

```
134 Возвращает true
```

<a id="sym-669732"></a>

## UWeldMeshEdgesTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/WeldMeshEdgesTool.h, строка 135 · function

```
bool UWeldMeshEdgesTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 135–135

```
135 Возвращает true
```

<a id="sym-669733"></a>

## UWeldMeshEdgesTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/WeldMeshEdgesTool.h, строка 136 · prototype

```
UE_API bool UWeldMeshEdgesTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0669.md#sym-668084)

<a id="sym-669734"></a>

## UWeldMeshEdgesTool::UpdateOpParameters

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/WeldMeshEdgesTool.h, строка 139 · prototype

```
UE_API void UWeldMeshEdgesTool::UpdateOpParameters(FWeldMeshEdgesOp & Op) const
```

[Разбор связанной реализации](symbols-0669.md#sym-668086)

Комментарий исходника

```
update parameters in FWeldMeshEdgesOp based on current Settings
```

<a id="sym-669735"></a>

## UAttributeEditorToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 38 · function

```
UMultiSelectionMeshEditingTool * UAttributeEditorToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 38–41

```
40 Возвращает NewObject<UAttributeEditorTool>(SceneState.ToolManager)
```

<a id="sym-669736"></a>

## UAttributeEditorToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 43 · function

```
bool UAttributeEditorToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 43–48

```
45 Возвращает UMultiSelectionMeshEditingToolBuilder::CanBuildTool(SceneState) && SceneState.TargetManager->CountSelectedAndTargetableWithPredicate(SceneState, GetTargetRequirements(), [](UActorComponent& Component) { return !ToolBuilderUtil::IsVolume(Component); }) >= 1
```

<a id="sym-669737"></a>

## UAttributeEditorToolBuilder::CanBuildTool::__anon7eb185170102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 47 · function

```
UAttributeEditorToolBuilder::CanBuildTool::__anon7eb185170102(UActorComponent& Component)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — []
47 Возвращает !ToolBuilderUtil::IsVolume(Component)
```

<a id="sym-669738"></a>

## UAttributeEditorToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 50 · function

```
const FToolTargetTypeRequirements & UAttributeEditorToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 50–59

```
52 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UMeshDescriptionProvider::StaticClass(), UMeshDescriptionCommitter::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass() });
58 Возвращает TypeRequirements
```

<a id="sym-669739"></a>

## UAttributeEditorActionPropertySet::PostAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 62 · function

```
void UAttributeEditorActionPropertySet::PostAction(EAttributeEditorToolActions Action)
```

AST · строки 62–68

```
64 Если (ParentTool.IsValid() && Cast<UAttributeEditorTool>(ParentTool))
66   Вызывает Cast<UAttributeEditorTool>(ParentTool)->RequestAction(Action)
```

<a id="sym-669740"></a>

## UAttributeEditorUVActions::GetUVLayerNamesFunc

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 79 · function

```
TArray<FString> UAttributeEditorUVActions::GetUVLayerNamesFunc()
```

AST · строки 79–82

```
81 Возвращает UVLayerNamesList
```

<a id="sym-669741"></a>

## UAttributeEditorModifyAttributeActions::GetAttributeNamesFunc

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 85 · function

```
TArray<FString> UAttributeEditorModifyAttributeActions::GetAttributeNamesFunc()
```

AST · строки 85–88

```
87 Возвращает AttributeNamesList
```

<a id="sym-669742"></a>

## UAttributeEditorTool::UAttributeEditorTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 93 · function

```
UAttributeEditorTool::UAttributeEditorTool()
```

AST · строки 93–95

```
94 Пустое тело функции.
```

<a id="sym-669743"></a>

## UAttributeEditorTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 98 · function

```
void UAttributeEditorTool::Setup()
```

AST · строки 98–146

```
100 Вызывает UInteractiveTool::Setup()
102 Записывает в NormalsActions значение NewObject<UAttributeEditorNormalsActions>(this)
103 Вызывает NormalsActions->Initialize(this)
104 Вызывает AddToolPropertySource(NormalsActions)
106 Если (Targets.Num() == 1)
108   Объявляет — UPrimitiveComponent* TargetComponent = UE::ToolTarget::GetTargetComponent(Targets[0]);
109   Записывает в bTargetIsStaticMesh значение Cast<UStaticMeshComponent>(TargetComponent) != nullptr
111   Записывает в UVActions значение NewObject<UAttributeEditorUVActions>(this)
112   Вызывает UVActions->Initialize(this)
113   Вызывает AddToolPropertySource(UVActions)
115   Если (bTargetIsStaticMesh)
117     Записывает в LightmapUVActions значение NewObject<UAttributeEditorLightmapUVActions>(this)
118     Вызывает LightmapUVActions->Initialize(this)
119     Вызывает AddToolPropertySource(LightmapUVActions)
122   Записывает в NewAttributeProps значение NewObject<UAttributeEditorNewAttributeActions>(this)
123   Вызывает NewAttributeProps->Initialize(this)
124   Вызывает AddToolPropertySource(NewAttributeProps)
126   Записывает в ModifyAttributeProps значение NewObject<UAttributeEditorModifyAttributeActions>(this)
127   Вызывает ModifyAttributeProps->Initialize(this)
128   Вызывает AddToolPropertySource(ModifyAttributeProps)
131   Записывает в CopyAttributeProps значение NewObject<UAttributeEditorCopyAttributeActions>(this)
132   Вызывает CopyAttributeProps->Initialize(this)
133   Вызывает AddToolPropertySource(CopyAttributeProps)
134   Вызывает SetToolPropertySourceEnabled(CopyAttributeProps, false)
136   Записывает в AttributeProps значение NewObject<UAttributeEditorAttribProperties>(this)
137   Вызывает AddToolPropertySource(AttributeProps)
139   Вызывает InitializeAttributeLists()
142 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Edit Attributes"))
143 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartAttribEditor", "Inspect and Modify Attributes of a StaticMesh Asset"), EToolMessageLevel::UserNotification)
```

<a id="sym-669744"></a>

## ExtractAttribList

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 158 · function

```
void ExtractAttribList(const FMeshDescription * Mesh,AttribSetType & AttribSet,EAttributeEditorElementType ElemType,TArray<FAttributeEditorAttribInfo> & AttribList,TArray<FString> & StringList)
```

AST · строки 158–216

```
160 Вызывает AttribList.Reset()
161 Вызывает StringList.Reset()
163 Объявляет — static FString EnumStrings[] = { "Int32", "Boolean", "Float", "Vector2", "Vector3", "Vector4", "String", "Unknown" };
167 Вызывает AttribSet.ForEach([&](const FName AttributeName, auto AttributesRef) { FAttributeEditorAttribInfo AttribInfo; AttribInfo.Name = AttributeName; AttribInfo.ElementType = ElemType; AttribInfo.DataType = EAttributeEditorAttribType::Unknown; AttribInfo.bIsAutoGenerated = (AttributesRef.GetFlags() & EMeshAttributeFlags::AutoGenerated) != EMeshAttributeFlags::None; if (AttribSet.template HasAttributeOfType<int32>(AttributeName)) { AttribInfo.DataType = EAttributeEditorAttribType::Int32; } else if (AttribSet.template HasAttributeOfType<float>(AttributeName)) { AttribInfo.DataType = EAttributeEditorAttribType::Float; } else if (AttribSet.template HasAttributeOfType<bool>(AttributeName)) { AttribInfo.DataType = EAttributeEditorAttribType::Boolean; } else if (AttribSet.template HasAttributeOfType<FVector2f>(AttributeName)) { AttribInfo.DataType = EAttributeEditorAttribType::Vector2; } else if (AttribSet.template HasAttributeOfType<FVector3f>(AttributeName)) { AttribInfo.DataType = EAttributeEditorAttribType::Vector3; } else if (AttribSet.template HasAttributeOfType<FVector4f>(AttributeName)) { AttribInfo.DataType = EAttributeEditorAttribType::Vector4; } else if (AttribSet.template HasAttributeOfType<FName>(AttributeName)) { AttribInfo.DataType = EAttributeEditorAttribType::String; } AttribList.Add(AttribInfo); })
204 Вызывает AttribList.Sort([](const FAttributeEditorAttribInfo& A, const FAttributeEditorAttribInfo& B) { return A.Name.LexicalLess(B.Name); })
209 Перебор — for (const FAttributeEditorAttribInfo& AttribInfo : AttribList)
211   Объявляет — FString UIString = (AttribInfo.bIsAutoGenerated) ? FString::Printf(TEXT("%s - %s (autogen)"), *(AttribInfo.Name.ToString()), *EnumStrings[(int32)AttribInfo.DataType]) : FString::Printf(TEXT("%s - %s"), *(AttribInfo.Name.ToString()), *EnumStrings[(int32)AttribInfo.DataType]);
214   Вызывает StringList.Add(UIString)
```

<a id="sym-669745"></a>

## ExtractAttribList::__anon7eb185170202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 168 · function

```
ExtractAttribList::__anon7eb185170202(const FName AttributeName, auto AttributesRef)
```

Лямбда AST · строки 168–203

```
167 Захват лямбды — [&]
169 Объявляет — FAttributeEditorAttribInfo AttribInfo;
170 Записывает в AttribInfo.Name значение AttributeName
171 Записывает в AttribInfo.ElementType значение ElemType
172 Записывает в AttribInfo.DataType значение EAttributeEditorAttribType::Unknown
173 Записывает в AttribInfo.bIsAutoGenerated значение (AttributesRef.GetFlags() & EMeshAttributeFlags::AutoGenerated) != EMeshAttributeFlags::None
174 Если (AttribSet.template HasAttributeOfType<int32>(AttributeName))
176   Записывает в AttribInfo.DataType значение EAttributeEditorAttribType::Int32
178 Иначе
178   Если (AttribSet.template HasAttributeOfType<float>(AttributeName))
180     Записывает в AttribInfo.DataType значение EAttributeEditorAttribType::Float
182   Иначе
182     Если (AttribSet.template HasAttributeOfType<bool>(AttributeName))
184       Записывает в AttribInfo.DataType значение EAttributeEditorAttribType::Boolean
186     Иначе
186       Если (AttribSet.template HasAttributeOfType<FVector2f>(AttributeName))
188         Записывает в AttribInfo.DataType значение EAttributeEditorAttribType::Vector2
190       Иначе
190         Если (AttribSet.template HasAttributeOfType<FVector3f>(AttributeName))
192           Записывает в AttribInfo.DataType значение EAttributeEditorAttribType::Vector3
194         Иначе
194           Если (AttribSet.template HasAttributeOfType<FVector4f>(AttributeName))
196             Записывает в AttribInfo.DataType значение EAttributeEditorAttribType::Vector4
198           Иначе
198             Если (AttribSet.template HasAttributeOfType<FName>(AttributeName))
200               Записывает в AttribInfo.DataType значение EAttributeEditorAttribType::String
202 Вызывает AttribList.Add(AttribInfo)
```

<a id="sym-669746"></a>

## ExtractAttribList::__anon7eb185170302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 205 · function

```
ExtractAttribList::__anon7eb185170302(const FAttributeEditorAttribInfo& A, const FAttributeEditorAttribInfo& B)
```

Лямбда AST · строки 205–207

```
204 Захват лямбды — []
206 Возвращает A.Name.LexicalLess(B.Name)
```

<a id="sym-669747"></a>

## GetAttributeSetByType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 220 · function

```
const FAttributesSetBase * GetAttributeSetByType(const FMeshDescription * Mesh,EAttributeEditorElementType ElemType)
```

AST · строки 220–239

```
222 Выбор ветви — switch (ElemType)
224   Ветка EAttributeEditorElementType::Vertex
225     Возвращает &Mesh->VertexAttributes()
226   Ветка EAttributeEditorElementType::VertexInstance
227     Возвращает &Mesh->VertexInstanceAttributes()
228   Ветка EAttributeEditorElementType::Triangle
229     Возвращает &Mesh->TriangleAttributes()
230   Ветка EAttributeEditorElementType::Polygon
231     Возвращает &Mesh->PolygonAttributes()
232   Ветка EAttributeEditorElementType::Edge
233     Возвращает &Mesh->EdgeAttributes()
234   Ветка EAttributeEditorElementType::PolygonGroup
235     Возвращает &Mesh->PolygonGroupAttributes()
237 Вызывает check(false)
238 Возвращает nullptr
```

<a id="sym-669748"></a>

## GetAttributeSetByType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 240 · function

```
FAttributesSetBase * GetAttributeSetByType(FMeshDescription * Mesh,EAttributeEditorElementType ElemType)
```

AST · строки 240–259

```
242 Выбор ветви — switch (ElemType)
244   Ветка EAttributeEditorElementType::Vertex
245     Возвращает &Mesh->VertexAttributes()
246   Ветка EAttributeEditorElementType::VertexInstance
247     Возвращает &Mesh->VertexInstanceAttributes()
248   Ветка EAttributeEditorElementType::Triangle
249     Возвращает &Mesh->TriangleAttributes()
250   Ветка EAttributeEditorElementType::Polygon
251     Возвращает &Mesh->PolygonAttributes()
252   Ветка EAttributeEditorElementType::Edge
253     Возвращает &Mesh->EdgeAttributes()
254   Ветка EAttributeEditorElementType::PolygonGroup
255     Возвращает &Mesh->PolygonGroupAttributes()
257 Вызывает check(false)
258 Возвращает nullptr
```

<a id="sym-669749"></a>

## HasAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 262 · function

```
bool HasAttribute(const FMeshDescription * Mesh,EAttributeEditorElementType ElemType,FName AttributeName)
```

AST · строки 262–266

```
264 Объявляет — const FAttributesSetBase* AttribSetBase = GetAttributeSetByType(Mesh, ElemType);
265 Возвращает (AttribSetBase) ? AttribSetBase->HasAttribute(AttributeName) : false
```

<a id="sym-669750"></a>

## AddAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 268 · function

```
bool AddAttribute(FMeshDescription * Mesh,EAttributeEditorElementType ElemType,EAttributeEditorAttribType AttribType,FName AttributeName)
```

AST · строки 268–296

```
270 Объявляет — FAttributesSetBase* AttribSetBase = GetAttributeSetByType(Mesh, ElemType);
271 Если (AttribSetBase != nullptr)
273   Выбор ветви — switch (AttribType)
275     Ветка EAttributeEditorAttribType::Int32
276       Вызывает AttribSetBase->RegisterAttribute<int32>(AttributeName, 1, 0, EMeshAttributeFlags::None)
277       Возвращает true
278     Ветка EAttributeEditorAttribType::Boolean
279       Вызывает AttribSetBase->RegisterAttribute<bool>(AttributeName, 1, false, EMeshAttributeFlags::None)
280       Возвращает true
281     Ветка EAttributeEditorAttribType::Float
282       Вызывает AttribSetBase->RegisterAttribute<float>(AttributeName, 1, 0.0f, EMeshAttributeFlags::Lerpable)
283       Возвращает true
284     Ветка EAttributeEditorAttribType::Vector2
285       Вызывает AttribSetBase->RegisterAttribute<FVector2f>(AttributeName, 1, FVector2f::ZeroVector, EMeshAttributeFlags::Lerpable)
286       Возвращает true
287     Ветка EAttributeEditorAttribType::Vector3
288       Вызывает AttribSetBase->RegisterAttribute<FVector3f>(AttributeName, 1, FVector3f::ZeroVector, EMeshAttributeFlags::Lerpable)
289       Возвращает true
290     Ветка EAttributeEditorAttribType::Vector4
291       Вызывает AttribSetBase->RegisterAttribute<FVector4f>(AttributeName, 1, FVector4f(0,0,0,1), EMeshAttributeFlags::Lerpable)
292       Возвращает true
295 Возвращает false
```

<a id="sym-669751"></a>

## RemoveAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 300 · function

```
bool RemoveAttribute(FMeshDescription * Mesh,EAttributeEditorElementType ElemType,FName AttributeName)
```

AST · строки 300–309

```
302 Объявляет — FAttributesSetBase* AttribSetBase = GetAttributeSetByType(Mesh, ElemType);
303 Если (AttribSetBase != nullptr)
305   Вызывает AttribSetBase->UnregisterAttribute(AttributeName)
306   Возвращает true
308 Возвращает false
```

<a id="sym-669752"></a>

## UAttributeEditorTool::InitializeAttributeLists

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 313 · function

```
void UAttributeEditorTool::InitializeAttributeLists()
```

AST · строки 313–395

```
315 Объявляет — const FMeshDescription* Mesh = UE::ToolTarget::GetMeshDescription(Targets[0]);
317 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> InstanceUVs = Mesh->VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
320 Вызывает UVActions->UVLayerNamesList.Reset()
321 Цикл — for ( int32 k = 0; k < InstanceUVs.GetNumChannels(); ++k )
323   Вызывает UVActions->UVLayerNamesList.Add(FString::Printf(TEXT("UV%d"), k))
325 Если (!UVActions->UVLayerNamesList.IsEmpty())
327   Записывает в UVActions->UVLayer значение UVActions->UVLayerNamesList[0]
330 Если (bTargetIsStaticMesh && LightmapUVActions != nullptr)
332   Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(UE::ToolTarget::GetTargetComponent(Targets[0]));
333   Если (StaticMeshComponent->GetStaticMesh() != nullptr)
335     Объявляет — const UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
336     Объявляет — const FMeshBuildSettings& BuildSettings = StaticMesh->GetSourceModel(0).BuildSettings;
337     Записывает в LightmapUVActions->bGenerateLightmapUVs значение BuildSettings.bGenerateLightmapUVs
338     Записывает в LightmapUVActions->SourceUVIndex значение BuildSettings.SrcLightmapIndex
339     Записывает в LightmapUVActions->DestinationUVIndex значение BuildSettings.DstLightmapIndex
341     Записывает в bHaveAutoGeneratedLightmapUVSet значение (LightmapUVActions->DestinationUVIndex >= InstanceUVs.GetNumChannels())
345 Объявляет — TArray<FAttributeEditorAttribInfo> VertexAttributes, InstanceAttributes, TriangleAttributes, PolygonAttributes, EdgeAttributes, GroupAttributes;
346 Вызывает ExtractAttribList(Mesh, Mesh->VertexAttributes(), EAttributeEditorElementType::Vertex, VertexAttributes, AttributeProps->VertexAttributes)
347 Вызывает ExtractAttribList(Mesh, Mesh->VertexInstanceAttributes(), EAttributeEditorElementType::VertexInstance, InstanceAttributes, AttributeProps->InstanceAttributes)
348 Вызывает ExtractAttribList(Mesh, Mesh->TriangleAttributes(), EAttributeEditorElementType::Triangle, TriangleAttributes, AttributeProps->TriangleAttributes)
349 Вызывает ExtractAttribList(Mesh, Mesh->PolygonAttributes(), EAttributeEditorElementType::Polygon, PolygonAttributes, AttributeProps->PolygonAttributes)
350 Вызывает ExtractAttribList(Mesh, Mesh->EdgeAttributes(), EAttributeEditorElementType::Edge, EdgeAttributes, AttributeProps->EdgeAttributes)
351 Вызывает ExtractAttribList(Mesh, Mesh->PolygonGroupAttributes(), EAttributeEditorElementType::PolygonGroup, GroupAttributes, AttributeProps->GroupAttributes)
353 Объявляет — TArray<FString> OldAttributeNames = ModifyAttributeProps->AttributeNamesList;
355 Вызывает ModifyAttributeProps->AttributeNamesList.Reset()
356 Вызывает CopyAttributeProps->FromAttribute.Reset()
357 Вызывает CopyAttributeProps->ToAttribute.Reset()
363 Объявляет — TArray<TArray<FAttributeEditorAttribInfo>*> AttribInfos = { &VertexAttributes, &PolygonAttributes, &TriangleAttributes };
366 Перебор — for (TArray<FAttributeEditorAttribInfo>* AttribInfoList : AttribInfos)
368   Перебор — for (FAttributeEditorAttribInfo& AttribInfo : *AttribInfoList)
370     Если (FSkeletalMeshAttributes::IsReservedAttributeName(AttribInfo.Name) == false)
372       Вызывает ModifyAttributeProps->AttributeNamesList.Add(AttribInfo.Name.ToString())
379 Если (!ModifyAttributeProps->AttributeNamesList.Contains(ModifyAttributeProps->Attribute))
381   Вызывает ModifyAttributeProps->Attribute.Reset()
385 Перебор — for (const FString& AttributeName : ModifyAttributeProps->AttributeNamesList)
387   Если (!OldAttributeNames.Contains(AttributeName))
389     Записывает в ModifyAttributeProps->Attribute значение AttributeName
390     Выходит из ближайшего цикла или switch — break;
394 Записывает в bAttributeListsValid значение true
```

<a id="sym-669753"></a>

## UAttributeEditorTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 399 · function

```
void UAttributeEditorTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 399–401

```
400 Пустое тело функции.
```

<a id="sym-669754"></a>

## UAttributeEditorTool::RequestAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 404 · function

```
void UAttributeEditorTool::RequestAction(EAttributeEditorToolActions ActionType)
```

AST · строки 404–410

```
406 Если (PendingAction == EAttributeEditorToolActions::NoAction)
408   Записывает в PendingAction значение ActionType
```

<a id="sym-669755"></a>

## UAttributeEditorTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 413 · function

```
void UAttributeEditorTool::OnTick(float DeltaTime)
```

AST · строки 413–464

```
415 Выбор ветви — switch (PendingAction)
417   Ветка EAttributeEditorToolActions::ClearNormals
418     Вызывает ClearNormals()
419     Выходит из ближайшего цикла или switch — break;
420   Ветка EAttributeEditorToolActions::DiscardTangents
421     Вызывает DiscardTangents()
422     Выходит из ближайшего цикла или switch — break;
423   Ветка EAttributeEditorToolActions::ClearAllUVs
424     Вызывает ClearUVs()
425     Выходит из ближайшего цикла или switch — break;
426   Ветка EAttributeEditorToolActions::AddUVSet
427     Вызывает AddUVSet()
428     Выходит из ближайшего цикла или switch — break;
429   Ветка EAttributeEditorToolActions::DeleteSelectedUVSet
430     Вызывает DeleteSelectedUVSet()
431     Выходит из ближайшего цикла или switch — break;
432   Ветка EAttributeEditorToolActions::DuplicateSelectedUVSet
433     Вызывает DuplicateSelectedUVSet()
434     Выходит из ближайшего цикла или switch — break;
435   Ветка EAttributeEditorToolActions::AddAttribute
436     Вызывает AddNewAttribute()
437     Выходит из ближайшего цикла или switch — break;
438   Ветка EAttributeEditorToolActions::AddWeightMapLayer
439     Вызывает AddNewWeightMap()
440     Выходит из ближайшего цикла или switch — break;
441   Ветка EAttributeEditorToolActions::AddPolyGroupLayer
442     Вызывает AddNewGroupsLayer()
443     Выходит из ближайшего цикла или switch — break;
444   Ветка EAttributeEditorToolActions::DeleteAttribute
445     Вызывает DeleteAttribute()
446     Выходит из ближайшего цикла или switch — break;
448   Ветка EAttributeEditorToolActions::EnableLightmapUVs
449     Вызывает SetLightmapUVsEnabled(true)
450     Выходит из ближайшего цикла или switch — break;
451   Ветка EAttributeEditorToolActions::DisableLightmapUVs
452     Вызывает SetLightmapUVsEnabled(false)
453     Выходит из ближайшего цикла или switch — break;
454   Ветка EAttributeEditorToolActions::ResetLightmapUVChannels
455     Вызывает ResetLightmapUVsChannels()
456     Выходит из ближайшего цикла или switch — break;
458 Записывает в PendingAction значение EAttributeEditorToolActions::NoAction
460 Если (bAttributeListsValid == false && Targets.Num() == 1)
462   Вызывает InitializeAttributeLists()
```

<a id="sym-669756"></a>

## UAttributeEditorTool::ClearNormals

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 471 · function

```
void UAttributeEditorTool::ClearNormals()
```

AST · строки 471–493

```
473 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("ClearNormalsTransactionMessage", "Reset Normals"))
475 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
477   Объявляет — FMeshDescription EditedMesh = UE::ToolTarget::GetMeshDescriptionCopy(Targets[ComponentIdx]);
479   Объявляет — TEdgeAttributesRef<bool> EdgeHardnesses = EditedMesh.EdgeAttributes().GetAttributesRef<bool>(MeshAttribute::Edge::IsHard);
480   Если (EdgeHardnesses.IsValid())
482     Перебор — for (FEdgeID ElID : EditedMesh.Edges().GetElementIDs())
484       Записывает в EdgeHardnesses[ElID] значение false
487   Вызывает FStaticMeshOperations::ComputeTriangleTangentsAndNormals(EditedMesh, FMathf::Epsilon)
488   Вызывает FStaticMeshOperations::RecomputeNormalsAndTangentsIfNeeded(EditedMesh, EComputeNTBsFlags::WeightedNTBs | EComputeNTBsFlags::Normals)
490   Вызывает UE::ToolTarget::CommitMeshDescriptionUpdate(Targets[ComponentIdx], MoveTemp(EditedMesh))
492 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-669757"></a>

## UAttributeEditorTool::DiscardTangents

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 497 · function

```
void UAttributeEditorTool::DiscardTangents()
```

AST · строки 497–526

```
499 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("DiscardTangentsTransactionMessage", "Discard Tangents"))
501 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
503   Объявляет — FMeshDescription EditedMesh = UE::ToolTarget::GetMeshDescriptionCopy(Targets[ComponentIdx]);
505   Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = EditedMesh.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Tangent);
506   Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = EditedMesh.VertexInstanceAttributes().GetAttributesRef<float>(MeshAttribute::VertexInstance::BinormalSign);
507   Объявляет — const FVertexInstanceArray& Instances = EditedMesh.VertexInstances();
508   Если (VertexInstanceTangents.IsValid())
510     Перебор — for (const FVertexInstanceID InstanceID : Instances.GetElementIDs())
512       Вызывает VertexInstanceTangents.Set(InstanceID, FVector3f::ZeroVector)
515   Если (VertexInstanceBinormalSigns.IsValid())
517     Перебор — for (const FVertexInstanceID InstanceID : Instances.GetElementIDs())
519       Вызывает VertexInstanceBinormalSigns.Set(InstanceID, 1.0f)
523   Вызывает UE::ToolTarget::CommitMeshDescriptionUpdate(Targets[ComponentIdx], MoveTemp(EditedMesh))
525 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-669758"></a>

## UAttributeEditorTool::ClearUVs

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 530 · function

```
void UAttributeEditorTool::ClearUVs()
```

AST · строки 530–566

```
532 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("ClearUVsTransactionMessage", "Clear Selected UVs"))
533 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
535   Объявляет — FMeshDescription EditedMesh = UE::ToolTarget::GetMeshDescriptionCopy(Targets[ComponentIdx]);
537   Объявляет — TVertexInstanceAttributesRef<FVector2f> InstanceUVs = EditedMesh.VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
539   Объявляет — int32 NumChannels = InstanceUVs.GetNumChannels();
540   Объявляет — const FVertexInstanceArray& Instances = EditedMesh.VertexInstances();
541   Цикл — for (int LayerIndex = NumChannels-1; LayerIndex >= 0; LayerIndex--)
543     Если (!FStaticMeshOperations::RemoveUVChannel(EditedMesh, LayerIndex))
545       Перебор — for (const FVertexInstanceID ElID : Instances.GetElementIDs())
547         Вызывает InstanceUVs.Set(ElID, LayerIndex, FVector2f::ZeroVector)
552   Вызывает UE::ToolTarget::CommitMeshDescriptionUpdate(Targets[ComponentIdx], MoveTemp(EditedMesh))
554   Если (bHaveAutoGeneratedLightmapUVSet)
556     Вызывает UpdateAutoGeneratedLightmapUVChannel(UE::ToolTarget::GetTargetComponent(Targets[ComponentIdx]), InstanceUVs.GetNumChannels())
560 Вызывает EmitAttributesChange()
562 Вызывает GetToolManager()->EndUndoTransaction()
565 Записывает в bAttributeListsValid значение false
```

<a id="sym-669759"></a>

## UAttributeEditorTool::DeleteSelectedUVSet

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 571 · function

```
void UAttributeEditorTool::DeleteSelectedUVSet()
```

AST · строки 571–613

```
573 Объявляет — int32 DeleteIndex = UVActions->UVLayerNamesList.IndexOfByKey(UVActions->UVLayer);
574 Если (DeleteIndex == INDEX_NONE)
576   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("CannotFindUVSet", "Selected UV Set Not Found"), EToolMessageLevel::UserWarning)
577   Завершает вызов без значения
579 Если (DeleteIndex == 0 && UVActions->UVLayerNamesList.Num() == 1)
581   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("CannotDeleteLastUVSet", "Cannot Delete Last UV Set. UVs will be cleared to Zero."), EToolMessageLevel::UserWarning)
584 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("ClearUVsTransactionMessage", "Clear Selected UVs"))
585 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
587   Объявляет — FMeshDescription EditedMesh = UE::ToolTarget::GetMeshDescriptionCopy(Targets[ComponentIdx]);
589   Объявляет — TVertexInstanceAttributesRef<FVector2f> InstanceUVs = EditedMesh.VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
591   Если (!FStaticMeshOperations::RemoveUVChannel(EditedMesh, DeleteIndex))
593     Объявляет — const FVertexInstanceArray& Instances = EditedMesh.VertexInstances();
594     Перебор — for (const FVertexInstanceID InstanceID : Instances.GetElementIDs())
596       Вызывает InstanceUVs.Set(InstanceID, DeleteIndex, FVector2f::ZeroVector)
600   Вызывает UE::ToolTarget::CommitMeshDescriptionUpdate(Targets[ComponentIdx], MoveTemp(EditedMesh))
602   Если (bHaveAutoGeneratedLightmapUVSet)
604     Вызывает UpdateAutoGeneratedLightmapUVChannel(UE::ToolTarget::GetTargetComponent(Targets[ComponentIdx]), InstanceUVs.GetNumChannels())
608 Вызывает EmitAttributesChange()
610 Вызывает GetToolManager()->EndUndoTransaction()
612 Записывает в bAttributeListsValid значение false
```

<a id="sym-669760"></a>

## UAttributeEditorTool::AddUVSet

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 616 · function

```
void UAttributeEditorTool::AddUVSet()
```

AST · строки 616–647

```
618 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("AddUVSetMessage", "Add UV Set"))
619 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
621   Объявляет — FMeshDescription EditedMesh = UE::ToolTarget::GetMeshDescriptionCopy(Targets[ComponentIdx]);
623   Объявляет — TVertexInstanceAttributesRef<FVector2f> InstanceUVs = EditedMesh.VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
625   Объявляет — int32 NewChannelIndex = InstanceUVs.GetNumChannels();
626   Если (FStaticMeshOperations::AddUVChannel(EditedMesh))
628     Вызывает GetToolManager()->DisplayMessage(FText::Format(LOCTEXT("AddedNewUVSet", "Added UV{0}"), FText::FromString(FString::FromInt(NewChannelIndex))), EToolMessageLevel::UserWarning)
629     Вызывает UE::ToolTarget::CommitMeshDescriptionUpdate(Targets[ComponentIdx], MoveTemp(EditedMesh))
631     Если (bHaveAutoGeneratedLightmapUVSet)
633       Вызывает UpdateAutoGeneratedLightmapUVChannel(UE::ToolTarget::GetTargetComponent(Targets[ComponentIdx]), InstanceUVs.GetNumChannels())
636   Иначе
638     Вызывает GetToolManager()->DisplayMessage(LOCTEXT("FailedToAddUVSet", "Adding UV Set Failed"), EToolMessageLevel::UserWarning)
642 Вызывает EmitAttributesChange()
644 Вызывает GetToolManager()->EndUndoTransaction()
646 Записывает в bAttributeListsValid значение false
```

<a id="sym-669761"></a>

## UAttributeEditorTool::DuplicateSelectedUVSet

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 651 · function

```
void UAttributeEditorTool::DuplicateSelectedUVSet()
```

AST · строки 651–698

```
653 Объявляет — int32 SourceIndex = UVActions->UVLayerNamesList.IndexOfByKey(UVActions->UVLayer);
654 Если (SourceIndex == INDEX_NONE)
656   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("CannotFindUVSet", "Selected UV Set Not Found"), EToolMessageLevel::UserWarning)
657   Завершает вызов без значения
660 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("DuplicateUVSetMessage", "Duplicate UV Set"))
661 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
663   Объявляет — FMeshDescription EditedMesh = UE::ToolTarget::GetMeshDescriptionCopy(Targets[ComponentIdx]);
665   Объявляет — TVertexInstanceAttributesRef<FVector2f> InstanceUVs = EditedMesh.VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
667   Объявляет — int32 NewChannelIndex = InstanceUVs.GetNumChannels();
668   Если (FStaticMeshOperations::AddUVChannel(EditedMesh))
670     Объявляет — const FVertexInstanceArray& Instances = EditedMesh.VertexInstances();
671     Перебор — for (const FVertexInstanceID InstanceID : Instances.GetElementIDs())
673       Объявляет — FVector2f SourceUV = InstanceUVs.Get(InstanceID, SourceIndex);
674       Вызывает InstanceUVs.Set(InstanceID, NewChannelIndex, SourceUV)
677     Вызывает UE::ToolTarget::CommitMeshDescriptionUpdate(Targets[ComponentIdx], MoveTemp(EditedMesh))
679     Если (bHaveAutoGeneratedLightmapUVSet)
681       Вызывает UpdateAutoGeneratedLightmapUVChannel(UE::ToolTarget::GetTargetComponent(Targets[ComponentIdx]), InstanceUVs.GetNumChannels())
684     Вызывает GetToolManager()->DisplayMessage(FText::Format(LOCTEXT("Copied UV Set", "Copied UV{0} to UV{1}"), FText::FromString(FString::FromInt(SourceIndex)), FText::FromString(FString::FromInt(NewChannelIndex))), EToolMessageLevel::UserWarning)
687   Иначе
689     Вызывает GetToolManager()->DisplayMessage(LOCTEXT("FailedToAddUVSet", "Adding UV Set Failed"), EToolMessageLevel::UserWarning)
693 Вызывает EmitAttributesChange()
695 Вызывает GetToolManager()->EndUndoTransaction()
697 Записывает в bAttributeListsValid значение false
```

<a id="sym-669762"></a>

## UAttributeEditorTool::AddNewAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 704 · function

```
void UAttributeEditorTool::AddNewAttribute(EAttributeEditorElementType ElemType,EAttributeEditorAttribType DataType,FName AttributeName)
```

AST · строки 704–734

```
706 Если (AttributeName.IsNone())
708   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("InvalidAttributeName", "Invalid attribute name"), EToolMessageLevel::UserWarning)
709   Завершает вызов без значения
712 Объявляет — const FMeshDescription* CurMesh = UE::ToolTarget::GetMeshDescription(Targets[0]);
713 Если (HasAttribute(CurMesh, ElemType, AttributeName))
715   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("ErrorAddingDuplicateNameMessage", "Attribute with this name already exists"), EToolMessageLevel::UserWarning)
716   Завершает вызов без значения
719 Объявляет — FMeshDescription NewMesh = *CurMesh;
720 Если (AddAttribute(&NewMesh, ElemType, DataType, AttributeName) == false)
722   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("FailedAddingNewMessage", "Unknown error adding new Attribute"), EToolMessageLevel::UserWarning)
723   Завершает вызов без значения
726 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("NewAttributeTransactionMessage", "Add Attribute"))
727 Вызывает UE::ToolTarget::CommitMeshDescriptionUpdate(Targets[0], &NewMesh)
729 Вызывает EmitAttributesChange()
731 Вызывает GetToolManager()->EndUndoTransaction()
733 Записывает в bAttributeListsValid значение false
```

<a id="sym-669763"></a>

## UAttributeEditorTool::AddNewAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 737 · function

```
void UAttributeEditorTool::AddNewAttribute()
```

AST · строки 737–746

```
739 Если (NewAttributeProps->DataType == EAttributeEditorAttribType::Unknown)
741   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("ErrorAddingTypeMessage", "Currently cannot add this attribute type"), EToolMessageLevel::UserWarning)
742   Завершает вызов без значения
745 Вызывает AddNewAttribute(NewAttributeProps->ElementType, NewAttributeProps->DataType, FName(NewAttributeProps->NewName))
```

<a id="sym-669764"></a>

## UAttributeEditorTool::AddNewWeightMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 748 · function

```
void UAttributeEditorTool::AddNewWeightMap()
```

AST · строки 748–751

```
750 Вызывает AddNewAttribute(EAttributeEditorElementType::Vertex, EAttributeEditorAttribType::Float, FName(NewAttributeProps->NewName))
```

<a id="sym-669765"></a>

## UAttributeEditorTool::AddNewGroupsLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 753 · function

```
void UAttributeEditorTool::AddNewGroupsLayer()
```

AST · строки 753–756

```
755 Вызывает AddNewAttribute(EAttributeEditorElementType::Triangle, EAttributeEditorAttribType::Int32, FName(NewAttributeProps->NewName))
```

<a id="sym-669766"></a>

## UAttributeEditorTool::ClearAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 759 · function

```
void UAttributeEditorTool::ClearAttribute()
```

AST · строки 759–761

```
760 Пустое тело функции.
```

<a id="sym-669767"></a>

## UAttributeEditorTool::DeleteAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 763 · function

```
void UAttributeEditorTool::DeleteAttribute()
```

AST · строки 763–815

```
765 Объявляет — const FMeshDescription* CurMesh = UE::ToolTarget::GetMeshDescription(Targets[0]);
766 Объявляет — FName SelectedName(ModifyAttributeProps->Attribute);
770 Если (FSkeletalMeshAttributes::IsReservedAttributeName(SelectedName))
772   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("CannotDeleteReservedNameError", "Cannot delete reserved mesh Attributes"), EToolMessageLevel::UserWarning)
773   Завершает вызов без значения
776 Объявляет — EAttributeEditorElementType ElemType = EAttributeEditorElementType::Vertex;
777 Объявляет — bool bIsDeletableAttribute = false;
778 Если (HasAttribute(CurMesh, EAttributeEditorElementType::Vertex, SelectedName))
780   Записывает в bIsDeletableAttribute значение true
781   Записывает в ElemType значение EAttributeEditorElementType::Vertex
783 Иначе
783   Если (HasAttribute(CurMesh, EAttributeEditorElementType::PolygonGroup, SelectedName))
785     Записывает в bIsDeletableAttribute значение true
786     Записывает в ElemType значение EAttributeEditorElementType::Polygon
788   Иначе
788     Если (HasAttribute(CurMesh, EAttributeEditorElementType::Triangle, SelectedName))
790       Записывает в bIsDeletableAttribute значение true
791       Записывает в ElemType значение EAttributeEditorElementType::Triangle
794 Если (!bIsDeletableAttribute)
796   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("CannotDeleteAttribError", "Cannot delete the selected attribute"), EToolMessageLevel::UserWarning)
797   Завершает вызов без значения
800 Объявляет — FMeshDescription NewMesh = *CurMesh;
801 Если (RemoveAttribute(&NewMesh, ElemType, SelectedName) == false)
803   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("FailedRemovingNewMessage", "Unknown error removing Attribute"), EToolMessageLevel::UserWarning)
804   Завершает вызов без значения
807 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("RemoveAttributeTransactionMessage", "Remove Attribute"))
808 Вызывает UE::ToolTarget::CommitMeshDescriptionUpdate(Targets[0], &NewMesh)
810 Вызывает EmitAttributesChange()
812 Вызывает GetToolManager()->EndUndoTransaction()
814 Записывает в bAttributeListsValid значение false
```

<a id="sym-669768"></a>

## UAttributeEditorTool::SetLightmapUVsEnabled

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 819 · function

```
void UAttributeEditorTool::SetLightmapUVsEnabled(bool bEnabled)
```

AST · строки 819–849

```
821 Если (bEnabled)
823   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("EnableLightmapVUs", "Enable Lightmap UVs"))
825 Иначе
827   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("DisableLightmapUVs", "Disable Lightmap UVs"))
829 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
831   Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(UE::ToolTarget::GetTargetComponent(Targets[ComponentIdx]));
832   Если (StaticMeshComponent && StaticMeshComponent->GetStaticMesh() != nullptr)
834     Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
835     Вызывает StaticMesh->Modify()
836     Объявляет — FMeshBuildSettings& BuildSettings = StaticMesh->GetSourceModel(0).BuildSettings;
837     Записывает в BuildSettings.bGenerateLightmapUVs значение bEnabled
839     Вызывает StaticMesh->PostEditChange()
843 Вызывает EmitAttributesChange()
845 Вызывает GetToolManager()->EndUndoTransaction()
848 Записывает в bAttributeListsValid значение false
```

<a id="sym-669769"></a>

## UAttributeEditorTool::ResetLightmapUVsChannels

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 853 · function

```
void UAttributeEditorTool::ResetLightmapUVsChannels()
```

AST · строки 853–881

```
855 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("ResetLightmapUVs", "Reset Lightmap UVs"))
856 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
858   Объявляет — const FMeshDescription* SourceMesh = UE::ToolTarget::GetMeshDescription(Targets[ComponentIdx]);
859   Объявляет — TVertexInstanceAttributesConstRef<FVector2f> InstanceUVs = SourceMesh->VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
861   Объявляет — int32 SetChannel = FMath::Max(InstanceUVs.GetNumChannels(), 1);
863   Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(UE::ToolTarget::GetTargetComponent(Targets[ComponentIdx]));
864   Если (StaticMeshComponent && StaticMeshComponent->GetStaticMesh() != nullptr)
866     Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
867     Вызывает StaticMesh->Modify()
868     Объявляет — FMeshBuildSettings& BuildSettings = StaticMesh->GetSourceModel(0).BuildSettings;
869     Записывает в BuildSettings.SrcLightmapIndex значение 0
870     Записывает в BuildSettings.DstLightmapIndex значение SetChannel
871     Вызывает StaticMesh->PostEditChange()
875 Вызывает EmitAttributesChange()
877 Вызывает GetToolManager()->EndUndoTransaction()
880 Записывает в bAttributeListsValid значение false
```

<a id="sym-669770"></a>

## UAttributeEditorTool::UpdateAutoGeneratedLightmapUVChannel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 885 · function

```
void UAttributeEditorTool::UpdateAutoGeneratedLightmapUVChannel(UPrimitiveComponent * TargetComponent,int32 NewMaxUVChannels)
```

AST · строки 885–896

```
887 Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(TargetComponent);
888 Если (StaticMeshComponent && StaticMeshComponent->GetStaticMesh() != nullptr)
890   Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
891   Вызывает StaticMesh->Modify()
893   Объявляет — FMeshBuildSettings& BuildSettings = StaticMesh->GetSourceModel(0).BuildSettings;
894   Записывает в BuildSettings.DstLightmapIndex значение NewMaxUVChannels
```

<a id="sym-669771"></a>

## UAttributeEditorTool::EmitAttributesChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 898 · function

```
void UAttributeEditorTool::EmitAttributesChange()
```

AST · строки 898–902

```
900 Объявляет — TUniquePtr<FAttributeEditor_AttributeListsChange> AttributesChange = MakeUnique<FAttributeEditor_AttributeListsChange>();
901 Вызывает GetToolManager()->EmitObjectChange(this, MoveTemp(AttributesChange), LOCTEXT("AttributesChange", "Attributes Change"))
```

<a id="sym-669772"></a>

## FAttributeEditor_AttributeListsChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 904 · function

```
void FAttributeEditor_AttributeListsChange::Apply(UObject * Object)
```

AST · строки 904–909

```
907 Объявляет — UAttributeEditorTool* Tool = CastChecked<UAttributeEditorTool>(Object);
908 Записывает в Tool->bAttributeListsValid значение false
```

<a id="sym-669773"></a>

## FAttributeEditor_AttributeListsChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 911 · function

```
void FAttributeEditor_AttributeListsChange::Revert(UObject * Object)
```

AST · строки 911–915

```
913 Объявляет — UAttributeEditorTool* Tool = CastChecked<UAttributeEditorTool>(Object);
914 Записывает в Tool->bAttributeListsValid значение false
```

<a id="sym-669774"></a>

## FAttributeEditor_AttributeListsChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/AttributeEditorTool.cpp, строка 917 · function

```
FString FAttributeEditor_AttributeListsChange::ToString() const
```

AST · строки 917–920

```
919 Возвращает FString(TEXT("AttributeLists Change"))
```

<a id="sym-669775"></a>

## UVUnwrapDetailsCustomizationLocal::GetPropertyValueAsEnum

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/DetailsCustomizations/UVUnwrapToolCustomizations.cpp, строка 26 · function

```
FPropertyAccess::Result UVUnwrapDetailsCustomizationLocal::GetPropertyValueAsEnum(const TSharedPtr<IPropertyHandle> Property,UENUM_TYPE & Value)
```

AST · строки 26–44

```
28 Если (Property.IsValid())
30   Объявляет — uint8 ValueAsByte;
31   Объявляет — FPropertyAccess::Result Result = Property->GetValue(/*out*/ ValueAsByte);
33   Если (Result == FPropertyAccess::Success)
35     Записывает в Value значение (UENUM_TYPE)ValueAsByte
36     Возвращает FPropertyAccess::Success
38   Иначе
40     Возвращает FPropertyAccess::Fail
43 Возвращает FPropertyAccess::Fail
```

<a id="sym-669776"></a>

## FRecomputeUVsToolDetails::MakeInstance

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/DetailsCustomizations/UVUnwrapToolCustomizations.cpp, строка 54 · function

```
TSharedRef<IDetailCustomization> FRecomputeUVsToolDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FRecomputeUVsToolDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает MakeShareable(new FRecomputeUVsToolDetails)
```

<a id="sym-669777"></a>

## FRecomputeUVsToolDetails::CustomizeDetails

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/DetailsCustomizations/UVUnwrapToolCustomizations.cpp, строка 60 · function

```
void FRecomputeUVsToolDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 60–74

```
62 Объявляет — TSharedRef<IPropertyHandle> IslandGenerationModeHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(URecomputeUVsToolProperties, IslandGeneration), URecomputeUVsToolProperties::StaticClass());
63 Объявляет — TSharedRef<IPropertyHandle> UnwrapTypeHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(URecomputeUVsToolProperties, UnwrapType), URecomputeUVsToolProperties::StaticClass());
64 Объявляет — TSharedRef<IPropertyHandle> LayoutTypeHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(URecomputeUVsToolProperties, LayoutType), URecomputeUVsToolProperties::StaticClass());
66 Вызывает IslandGenerationModeHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateRaw(this, &FRecomputeUVsToolDetails::EvaluateLayoutTypeRestrictions, IslandGenerationModeHandle, UnwrapTypeHandle, LayoutTypeHandle))
67 Вызывает UnwrapTypeHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateRaw(this, &FRecomputeUVsToolDetails::EvaluateLayoutTypeRestrictions, IslandGenerationModeHandle, UnwrapTypeHandle, LayoutTypeHandle))
69 Объявляет — static FText RestrictReason = LOCTEXT("LayoutTypeRestrictionText", "Requires existing UVs be used for IslandMode and Island Merging not selected as the unwrap strategy.");
70 Записывает в LayoutTypeEnumRestriction значение MakeShareable(new FPropertyRestriction(RestrictReason))
71 Вызывает LayoutTypeHandle->AddRestriction(LayoutTypeEnumRestriction.ToSharedRef())
73 Вызывает EvaluateLayoutTypeRestrictions(IslandGenerationModeHandle, UnwrapTypeHandle, LayoutTypeHandle)
```

<a id="sym-669778"></a>

## FRecomputeUVsToolDetails::EvaluateLayoutTypeRestrictions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/DetailsCustomizations/UVUnwrapToolCustomizations.cpp, строка 76 · function

```
void FRecomputeUVsToolDetails::EvaluateLayoutTypeRestrictions(TSharedRef<IPropertyHandle> IslandGenerationModeHandle,TSharedRef<IPropertyHandle> UnwrapTypeHandle,TSharedRef<IPropertyHandle> LayoutTypeHandle)
```

AST · строки 76–114

```
78 Объявляет — ERecomputeUVsPropertiesIslandMode IslandMode = ERecomputeUVsPropertiesIslandMode::PolyGroups;
79 Объявляет — ERecomputeUVsPropertiesUnwrapType UnwrapType = ERecomputeUVsPropertiesUnwrapType::Conformal;
80 Объявляет — FPropertyAccess::Result IslandModeResult = UVUnwrapDetailsCustomizationLocal::GetPropertyValueAsEnum(IslandGenerationModeHandle, IslandMode);
81 Объявляет — FPropertyAccess::Result UnwrapTypeResult = UVUnwrapDetailsCustomizationLocal::GetPropertyValueAsEnum(UnwrapTypeHandle, UnwrapType);
83 Объявляет — UEnum* ImportTypeEnum = StaticEnum<ERecomputeUVsPropertiesLayoutType>();
85 Вызывает LayoutTypeEnumRestriction->RemoveAll()
86 Если (IslandModeResult != FPropertyAccess::Fail && UnwrapTypeResult != FPropertyAccess::Fail && (IslandMode == ERecomputeUVsPropertiesIslandMode::PolyGroups || UnwrapType == ERecomputeUVsPropertiesUnwrapType::IslandMerging))
91   Объявляет — uint8 EnumValue = static_cast<uint8>(ImportTypeEnum->GetValueByName("EUVEditorRecomputeUVsPropertiesLayoutType::NormalizeToExistingBounds"));
92   Вызывает LayoutTypeEnumRestriction->AddDisabledValue("NormalizeToExistingBounds")
94   Объявляет — uint8 Value = 0;
95   Вызывает LayoutTypeHandle->GetValue(Value)
99   Если (Value == EnumValue)
101     Если (Value > 0)
103       Записывает в Value значение EnumValue - 1
105     Иначе
107       Записывает в Value значение EnumValue + 1
110   Вызывает LayoutTypeHandle->SetValue(Value, EPropertyValueSetFlags::NotTransactable | EPropertyValueSetFlags::InteractiveChange)
```

<a id="sym-669779"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/MeshModelingToolsEditorOnly.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogMeshModelingToolsEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-669780"></a>

## FMeshModelingToolsEditorOnlyModule::StartupModule

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/MeshModelingToolsEditorOnly.cpp, строка 17 · function

```
void FMeshModelingToolsEditorOnlyModule::StartupModule()
```

AST · строки 17–25

```
21 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FMeshModelingToolsEditorOnlyModule::OnPostEngineInit)
23 Вызывает FSkeletonEditingToolCommands::Register()
24 Вызывает FSkinWeightsPaintToolCommands::Register()
```

<a id="sym-669781"></a>

## FMeshModelingToolsEditorOnlyModule::ShutdownModule

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/MeshModelingToolsEditorOnly.cpp, строка 27 · function

```
void FMeshModelingToolsEditorOnlyModule::ShutdownModule()
```

AST · строки 27–47

```
32 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
35 Объявляет — FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
36 Если (PropertyEditorModule)
38   Перебор — for (const FName& ClassName : ClassesToUnregisterOnShutdown)
40     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(ClassName)
42   Перебор — for (const FName& PropertyName : PropertiesToUnregisterOnShutdown)
44     Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout(PropertyName)
```

<a id="sym-669782"></a>

## FMeshModelingToolsEditorOnlyModule::OnPostEngineInit

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/MeshModelingToolsEditorOnly.cpp, строка 49 · function

```
void FMeshModelingToolsEditorOnlyModule::OnPostEngineInit()
```

AST · строки 49–60

```
53 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
56 Вызывает PropertyModule.RegisterCustomClassLayout("RecomputeUVsToolProperties", FOnGetDetailCustomizationInstance::CreateStatic(&FRecomputeUVsToolDetails::MakeInstance))
57 Вызывает ClassesToUnregisterOnShutdown.Add(URecomputeUVsToolProperties::StaticClass()->GetFName())
```

<a id="sym-669783"></a>

## UParameterizeMeshToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ParameterizeMeshTool.cpp, строка 25 · function

```
USingleSelectionMeshEditingTool * UParameterizeMeshToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 25–29

```
27 Объявляет — UParameterizeMeshTool* NewTool = NewObject<UParameterizeMeshTool>(SceneState.ToolManager);
28 Возвращает NewTool
```

<a id="sym-669784"></a>

## UParameterizeMeshToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ParameterizeMeshTool.cpp, строка 31 · function

```
bool UParameterizeMeshToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 31–36

```
33 Возвращает USingleSelectionMeshEditingToolBuilder::CanBuildTool(SceneState) && SceneState.TargetManager->CountSelectedAndTargetableWithPredicate(SceneState, GetTargetRequirements(), [](UActorComponent& Component) { return ToolBuilderUtil::ComponentTypeCouldHaveUVs(Component); }) == 1
```

<a id="sym-669785"></a>

## UParameterizeMeshToolBuilder::CanBuildTool::__anon0ddc99d20102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ParameterizeMeshTool.cpp, строка 35 · function

```
UParameterizeMeshToolBuilder::CanBuildTool::__anon0ddc99d20102(UActorComponent& Component)
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — []
35 Возвращает ToolBuilderUtil::ComponentTypeCouldHaveUVs(Component)
```

<a id="sym-669786"></a>

## UParameterizeMeshTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ParameterizeMeshTool.cpp, строка 43 · function

```
void UParameterizeMeshTool::Setup()
```

AST · строки 43–173

```
45 Вызывает UInteractiveTool::Setup()
47 Записывает в InputMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>()
48 Записывает в *InputMesh значение UE::ToolTarget::GetDynamicMeshCopy(Target)
49 Объявляет — FTransform InputTransform = (FTransform)UE::ToolTarget::GetLocalToWorldTransform(Target);
50 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
52 Вызывает UE::ToolTarget::HideSourceObject(Target)
56 Записывает в UVChannelProperties значение NewObject<UMeshUVChannelProperties>(this)
57 Вызывает UVChannelProperties->RestoreProperties(this)
58 Вызывает UVChannelProperties->Initialize(InputMesh.Get(), false)
59 Вызывает UVChannelProperties->ValidateSelection(true)
60 Вызывает UVChannelProperties->WatchProperty(UVChannelProperties->UVChannel, [this](const FString& NewValue) { MaterialSettings->UpdateUVChannels(UVChannelProperties->UVChannelNamesList.IndexOfByKey(UVChannelProperties->UVChannel), UVChannelProperties->UVChannelNamesList); })
65 Вызывает AddToolPropertySource(UVChannelProperties)
67 Записывает в Settings значение NewObject<UParameterizeMeshToolProperties>(this)
68 Вызывает Settings->RestoreProperties(this)
69 Вызывает AddToolPropertySource(Settings)
70 Вызывает Settings->WatchProperty(Settings->Method, [&](EParameterizeMeshUVMethod) { OnMethodTypeChanged(); })
73 Записывает в UVAtlasProperties значение NewObject<UParameterizeMeshToolUVAtlasProperties>(this)
74 Вызывает UVAtlasProperties->RestoreProperties(this)
75 Вызывает AddToolPropertySource(UVAtlasProperties)
76 Вызывает SetToolPropertySourceEnabled(UVAtlasProperties, false)
78 Записывает в XAtlasProperties значение NewObject<UParameterizeMeshToolXAtlasProperties>(this)
79 Вызывает XAtlasProperties->RestoreProperties(this)
80 Вызывает AddToolPropertySource(XAtlasProperties)
81 Вызывает SetToolPropertySourceEnabled(XAtlasProperties, false)
83 Записывает в PatchBuilderProperties значение NewObject<UParameterizeMeshToolPatchBuilderProperties>(this)
84 Вызывает PatchBuilderProperties->RestoreProperties(this)
85 Вызывает AddToolPropertySource(PatchBuilderProperties)
86 Вызывает SetToolPropertySourceEnabled(PatchBuilderProperties, false)
88 Записывает в PolygroupLayerProperties значение NewObject<UPolygroupLayersProperties>(this)
89 Вызывает PolygroupLayerProperties->RestoreProperties(this, TEXT("ModelingUVTools"))
90 Вызывает PolygroupLayerProperties->InitializeGroupLayers(InputMesh.Get())
91 Вызывает AddToolPropertySource(PolygroupLayerProperties)
92 Записывает в PatchBuilderProperties->bPolygroupsEnabled значение true
93 Записывает в UVAtlasProperties->bPolygroupsEnabled значение true
94 Вызывает SetToolPropertySourceEnabled(PolygroupLayerProperties, (Settings->Method == EParameterizeMeshUVMethod::PatchBuilder && PatchBuilderProperties->bUsePolygroups) || (Settings->Method == EParameterizeMeshUVMethod::UVAtlas && UVAtlasProperties->bUsePolygroups))
99 Записывает в MaterialSettings значение NewObject<UExistingMeshMaterialProperties>(this)
100 Записывает в MaterialSettings->MaterialMode значение ESetMeshMaterialMode::Checkerboard
101 Вызывает MaterialSettings->RestoreProperties(this, TEXT("ModelingUVTools"))
102 Вызывает AddToolPropertySource(MaterialSettings)
104 Если (bCreateUVLayoutViewOnSetup)
106   Записывает в UVLayoutView значение NewObject<UUVLayoutPreview>(this)
107   Вызывает UVLayoutView->CreateInWorld(GetTargetWorld())
108   Вызывает UVLayoutView->SetSourceMaterials(MaterialSet)
109   Объявляет — FBox Bounds = UE::ToolTarget::GetTargetActor(Target)->GetComponentsBoundingBox(true /*bNonColliding*/);
110   Если (!Bounds.IsValid)
113     Записывает в Bounds значение (FBox)InputMesh->GetBounds()
114     Записывает в Bounds значение Bounds.TransformBy(InputTransform)
116     Если (!Bounds.IsValid)
118       Вызывает UE_LOGF(LogGeometry, Warning, "Auto UV Tool started on mesh with empty bounding box")
119       Объявляет — constexpr double SmallSize = FMathd::ZeroTolerance;
120       Записывает в Bounds значение FBox(FVector(-1, -1, -1) * SmallSize, FVector(1, 1, 1) * SmallSize)
123   Вызывает UVLayoutView->SetSourceWorldPosition(InputTransform, Bounds)
124   Записывает в UVLayoutView->Settings->bEnabled значение false
125   Записывает в UVLayoutView->Settings->bShowWireframe значение false
126   Вызывает UVLayoutView->Settings->RestoreProperties(this, TEXT("ParameterizeMeshTool"))
127   Вызывает AddToolPropertySource(UVLayoutView->Settings)
130 Записывает в Factory значение NewObject<UParameterizeMeshOperatorFactory>()
131 Записывает в Factory->TargetTransform значение InputTransform
132 Записывает в Factory->Settings значение Settings
133 Записывает в Factory->GetPolygroups значение [this]() { if (PolygroupLayerProperties->HasSelectedPolygroup() == false) { return MakeShared<UE::Geometry::FPolygroupSet, ESPMode::ThreadSafe>(InputMesh.Get()); } else { FName SelectedName = PolygroupLayerProperties->ActiveGroupLayer; FDynamicMeshPolygroupAttribute* FoundAttrib = UE::Geometry::FindPolygroupLayerByName(*InputMesh, SelectedName); ensureMsgf(FoundAttrib, TEXT("Selected attribute not found! Falling back to Default group layer.")); return MakeShared<UE::Geometry::FPolygroupSet, ESPMode::ThreadSafe>(InputMesh.Get(), FoundAttrib); } }
146 Записывает в Factory->UVAtlasProperties значение UVAtlasProperties
147 Записывает в Factory->XAtlasProperties значение XAtlasProperties
148 Записывает в Factory->PatchBuilderProperties значение PatchBuilderProperties
149 Записывает в Factory->OriginalMesh значение InputMesh
150 Записывает в Factory->GetSelectedUVChannel значение [this]() { return UVChannelProperties->UVChannelNamesList.IndexOfByKey(UVChannelProperties->UVChannel); }
152 Записывает в Preview значение NewObject<UMeshOpPreviewWithBackgroundCompute>(this)
153 Вызывает Preview->Setup(GetTargetWorld(), Factory)
154 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(Preview->PreviewMesh, nullptr)
155 Вызывает Preview->PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
156 Вызывает Preview->PreviewMesh->ReplaceMesh(*InputMesh)
157 Вызывает Preview->ConfigureMaterials(MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()))
158 Вызывает Preview->PreviewMesh->SetTransform(InputTransform)
160 Вызывает Preview->OnMeshUpdated.AddLambda([this](UMeshOpPreviewWithBackgroundCompute* Op) { OnPreviewMeshUpdated(); })
165 Вызывает MaterialSettings->UpdateMaterials()
166 Записывает в Preview->OverrideMaterial значение MaterialSettings->GetActiveOverrideMaterial()
167 Вызывает Preview->InvalidateResult()
169 Вызывает SetToolDisplayName(LOCTEXT("ToolNameGlobal", "AutoUV"))
170 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool_Global", "Automatically partition the selected Mesh into UV islands, flatten, and pack into a single UV chart"), EToolMessageLevel::UserNotification)
```

<a id="sym-669787"></a>

## UParameterizeMeshTool::Setup::__anon0ddc99d20202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ParameterizeMeshTool.cpp, строка 61 · function

```
UParameterizeMeshTool::Setup::__anon0ddc99d20202(const FString& NewValue)
```

Лямбда AST · строки 61–64

```
60 Захват лямбды — [this]
62 Вызывает MaterialSettings->UpdateUVChannels(UVChannelProperties->UVChannelNamesList.IndexOfByKey(UVChannelProperties->UVChannel), UVChannelProperties->UVChannelNamesList)
```

<a id="sym-669788"></a>

## UParameterizeMeshTool::Setup::__anon0ddc99d20302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ParameterizeMeshTool.cpp, строка 70 · function

```
UParameterizeMeshTool::Setup::__anon0ddc99d20302(EParameterizeMeshUVMethod)
```

Лямбда AST · строки 70–70

```
70 Захват лямбды — [&]
70 Вызывает OnMethodTypeChanged()
```

<a id="sym-669789"></a>

## UParameterizeMeshTool::Setup::__anon0ddc99d20402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ParameterizeMeshTool.cpp, строка 133 · function

```
UParameterizeMeshTool::Setup::__anon0ddc99d20402()
```

Лямбда AST · строки 133–145

```
133 Захват лямбды — [this]
134 Если (PolygroupLayerProperties->HasSelectedPolygroup() == false)
136   Возвращает MakeShared<UE::Geometry::FPolygroupSet, ESPMode::ThreadSafe>(InputMesh.Get())
138 Иначе
140   Объявляет — FName SelectedName = PolygroupLayerProperties->ActiveGroupLayer;
141   Объявляет — FDynamicMeshPolygroupAttribute* FoundAttrib = UE::Geometry::FindPolygroupLayerByName(*InputMesh, SelectedName);
142   Вызывает ensureMsgf(FoundAttrib, TEXT("Selected attribute not found! Falling back to Default group layer."))
143   Возвращает MakeShared<UE::Geometry::FPolygroupSet, ESPMode::ThreadSafe>(InputMesh.Get(), FoundAttrib)
```

<a id="sym-669790"></a>

## UParameterizeMeshTool::Setup::__anon0ddc99d20502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ParameterizeMeshTool.cpp, строка 150 · function

```
UParameterizeMeshTool::Setup::__anon0ddc99d20502()
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — [this]
150 Возвращает UVChannelProperties->UVChannelNamesList.IndexOfByKey(UVChannelProperties->UVChannel)
```

<a id="sym-669791"></a>

## UParameterizeMeshTool::Setup::__anon0ddc99d20602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ParameterizeMeshTool.cpp, строка 161 · function

```
UParameterizeMeshTool::Setup::__anon0ddc99d20602(UMeshOpPreviewWithBackgroundCompute* Op)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — [this]
162 Вызывает OnPreviewMeshUpdated()
```

<a id="sym-669792"></a>

## UParameterizeMeshTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ParameterizeMeshTool.cpp, строка 175 · function

```
void UParameterizeMeshTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 175–194

```
177 Вызывает SetToolPropertySourceEnabled(PolygroupLayerProperties, (Settings->Method == EParameterizeMeshUVMethod::PatchBuilder && PatchBuilderProperties->bUsePolygroups) || (Settings->Method == EParameterizeMeshUVMethod::UVAtlas && UVAtlasProperties->bUsePolygroups))
182 Если (PropertySet == UVChannelProperties || PropertySet == Settings || PropertySet == UVAtlasProperties || PropertySet == XAtlasProperties || PropertySet == PatchBuilderProperties || PropertySet == PolygroupLayerProperties)
189   Вызывает Preview->InvalidateResult()
192 Вызывает MaterialSettings->UpdateMaterials()
193 Записывает в Preview->OverrideMaterial значение MaterialSettings->GetActiveOverrideMaterial()
```

<a id="sym-669793"></a>

## UParameterizeMeshTool::OnMethodTypeChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ParameterizeMeshTool.cpp, строка 197 · function

```
void UParameterizeMeshTool::OnMethodTypeChanged()
```

AST · строки 197–204

```
199 Вызывает SetToolPropertySourceEnabled(UVAtlasProperties, Settings->Method == EParameterizeMeshUVMethod::UVAtlas)
200 Вызывает SetToolPropertySourceEnabled(XAtlasProperties, Settings->Method == EParameterizeMeshUVMethod::XAtlas)
201 Вызывает SetToolPropertySourceEnabled(PatchBuilderProperties, Settings->Method == EParameterizeMeshUVMethod::PatchBuilder)
203 Вызывает Preview->InvalidateResult()
```

<a id="sym-669794"></a>

## UParameterizeMeshTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ParameterizeMeshTool.cpp, строка 207 · function

```
void UParameterizeMeshTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 207–240

```
209 Если (UVLayoutView)
211   Вызывает UVLayoutView->Settings->SaveProperties(this, TEXT("ParameterizeMeshTool"))
212   Вызывает UVLayoutView->Disconnect()
215 Вызывает UVChannelProperties->SaveProperties(this)
216 Вызывает Settings->SaveProperties(this)
217 Вызывает MaterialSettings->SaveProperties(this, TEXT("ModelingUVTools"))
218 Вызывает UVAtlasProperties->SaveProperties(this)
219 Вызывает XAtlasProperties->SaveProperties(this)
220 Вызывает PatchBuilderProperties->SaveProperties(this)
221 Вызывает PolygroupLayerProperties->SaveProperties(this, TEXT("ModelingUVTools"))
223 Объявляет — FDynamicMeshOpResult Result = Preview->Shutdown();
226 Вызывает UE::ToolTarget::ShowSourceObject(Target)
228 Если (ShutdownType == EToolShutdownType::Accept)
230   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("ParameterizeMesh", "Auto UVs"))
231   Объявляет — FDynamicMesh3* NewDynamicMesh = Result.Mesh.Get();
232   Если (ensure(NewDynamicMesh))
234     Вызывает UE::ToolTarget::CommitDynamicMeshUVUpdate(Target, NewDynamicMesh)
236   Вызывает GetToolManager()->EndUndoTransaction()
239 Записывает в Factory значение nullptr
```

<a id="sym-669795"></a>

## UParameterizeMeshTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ParameterizeMeshTool.cpp, строка 242 · function

```
void UParameterizeMeshTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 242–248

```
244 Если (UVLayoutView)
246   Вызывает UVLayoutView->Render(RenderAPI)
```

<a id="sym-669796"></a>

## UParameterizeMeshTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ParameterizeMeshTool.cpp, строка 250 · function

```
void UParameterizeMeshTool::OnTick(float DeltaTime)
```

AST · строки 250–258

```
252 Вызывает Preview->Tick(DeltaTime)
254 Если (UVLayoutView)
256   Вызывает UVLayoutView->OnTick(DeltaTime)
```

<a id="sym-669797"></a>

## UParameterizeMeshTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ParameterizeMeshTool.cpp, строка 260 · function

```
bool UParameterizeMeshTool::CanAccept() const
```

AST · строки 260–263

```
262 Возвращает Super::CanAccept() && Preview->HaveValidResult()
```

<a id="sym-669798"></a>

## UParameterizeMeshTool::OnPreviewMeshUpdated

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ParameterizeMeshTool.cpp, строка 265 · function

```
void UParameterizeMeshTool::OnPreviewMeshUpdated()
```

AST · строки 265–280

```
267 Если (UVLayoutView)
269   Объявляет — int32 UVChannel = UVChannelProperties ? UVChannelProperties->GetSelectedChannelIndex(true) : 0;
270   Вызывает Preview->PreviewMesh->ProcessMesh([&](const FDynamicMesh3& NewMesh) { UVLayoutView->UpdateUVMesh(&NewMesh, UVChannel); })
276 Если (MaterialSettings)
278   Вызывает MaterialSettings->UpdateMaterials()
```

<a id="sym-669799"></a>

## UParameterizeMeshTool::OnPreviewMeshUpdated::__anon0ddc99d20702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ParameterizeMeshTool.cpp, строка 271 · function

```
UParameterizeMeshTool::OnPreviewMeshUpdated::__anon0ddc99d20702(const FDynamicMesh3& NewMesh)
```

Лямбда AST · строки 271–273

```
270 Захват лямбды — [&]
272 Вызывает UVLayoutView->UpdateUVMesh(&NewMesh, UVChannel)
```

<a id="sym-669800"></a>

## UPolygonOnMeshToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 33 · function

```
USingleSelectionMeshEditingTool * UPolygonOnMeshToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 33–36

```
35 Возвращает NewObject<UPolygonOnMeshTool>(SceneState.ToolManager)
```

<a id="sym-669801"></a>

## UPolygonOnMeshToolActionPropertySet::PostAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 45 · function

```
void UPolygonOnMeshToolActionPropertySet::PostAction(EPolygonOnMeshToolActions Action)
```

AST · строки 45–51

```
47 Если (ParentTool.IsValid())
49   Вызывает ParentTool->RequestAction(Action)
```

<a id="sym-669802"></a>

## UPolygonOnMeshTool::UPolygonOnMeshTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 56 · function

```
UPolygonOnMeshTool::UPolygonOnMeshTool()
```

AST · строки 56–59

```
58 Вызывает SetToolDisplayName(LOCTEXT("PolygonOnMeshToolName", "PolyCut"))
```

<a id="sym-669803"></a>

## UPolygonOnMeshTool::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 61 · function

```
void UPolygonOnMeshTool::SetWorld(UWorld * World)
```

Выполняет присваивание this->TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в this->TargetWorld значение World
```

<a id="sym-669804"></a>

## UPolygonOnMeshTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 66 · function

```
void UPolygonOnMeshTool::Setup()
```

AST · строки 66–160

```
68 Вызывает UInteractiveTool::Setup()
72 Объявляет — USingleClickInputBehavior* ClickBehavior = NewObject<USingleClickInputBehavior>(this);
73 Вызывает ClickBehavior->Initialize(this)
74 Вызывает AddInputBehavior(ClickBehavior)
75 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>(this);
76 Вызывает HoverBehavior->Initialize(this)
77 Вызывает AddInputBehavior(HoverBehavior)
79 Объявляет — IPrimitiveComponentBackedTarget* TargetComponent = Cast<IPrimitiveComponentBackedTarget>(Target);
80 Записывает в WorldTransform значение (FTransform3d)TargetComponent->GetWorldTransform()
83 Вызывает TargetComponent->SetOwnerVisibility(false)
85 Записывает в BasicProperties значение NewObject<UPolygonOnMeshToolProperties>(this)
86 Вызывает BasicProperties->RestoreProperties(this)
87 Вызывает AddToolPropertySource(BasicProperties)
89 Записывает в ActionProperties значение NewObject<UPolygonOnMeshToolActionPropertySet>(this)
90 Вызывает ActionProperties->Initialize(this)
91 Вызывает AddToolPropertySource(ActionProperties)
94 Вызывает SetupPreview()
96 Записывает в DrawnLineSet значение NewObject<ULineSetComponent>(Preview->PreviewMesh->GetRootComponent())
97 Вызывает DrawnLineSet->SetupAttachment(Preview->PreviewMesh->GetRootComponent())
98 Вызывает DrawnLineSet->SetLineMaterial(ToolSetupUtil::GetDefaultLineComponentMaterial(GetToolManager()))
99 Вызывает DrawnLineSet->RegisterComponent()
101 Вызывает Preview->OnOpCompleted.AddLambda( [this](const FDynamicMeshOperator* Op) { const FEmbedPolygonsOp* PolygonsOp = (const FEmbedPolygonsOp*)(Op); EdgesOnFailure = PolygonsOp->EdgesOnFailure; EmbeddedEdges = PolygonsOp->EmbeddedEdges; bOperationSucceeded = PolygonsOp->bOperationSucceeded; } )
110 Вызывает Preview->OnMeshUpdated.AddLambda( [this](const UMeshOpPreviewWithBackgroundCompute* UpdatedPreview) { GetToolManager()->PostInvalidation(); UpdateVisualization(); if (!bOperationSucceeded) { GetToolManager()->DisplayMessage(LOCTEXT("FailNotification", "Unable to complete cut."), EToolMessageLevel::UserWarning); } else if (EdgesOnFailure.Num() > 0) { GetToolManager()->DisplayMessage(LOCTEXT("BoundaryEdgesNotification", "Cut resulted in one or more boundary edges."), EToolMessageLevel::UserWarning); } else if (UpdatedPreview->HaveEmptyResult()) { UpdateAcceptWarnings(EAcceptWarning::EmptyForbidden); } else { GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserWarning); } } )
136 Записывает в DrawPlaneWorld значение FFrame3d(WorldTransform.GetTranslation())
138 Записывает в PlaneMechanic значение NewObject<UConstructionPlaneMechanic>(this)
139 Вызывает PlaneMechanic->Setup(this)
140 Вызывает PlaneMechanic->Initialize(TargetWorld, DrawPlaneWorld)
142 Вызывает PlaneMechanic->OnPlaneChanged.AddLambda([this]() { DrawPlaneWorld = PlaneMechanic->Plane; UpdateDrawPlane(); })
146 Вызывает PlaneMechanic->SetPlaneCtrlClickBehaviorTarget->InvisibleComponentsToHitTest.Add(TargetComponent->GetOwnerComponent())
149 Записывает в OriginalDynamicMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>()
150 Записывает в *OriginalDynamicMesh значение UE::ToolTarget::GetDynamicMeshCopy(Target)
153 Записывает в LastDrawnPolygon значение FPolygon2d()
154 Вызывает UpdatePolygonType()
155 Вызывает UpdateDrawPlane()
157 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("PolygonOnMeshToolDescription", "Cut the Mesh with a swept Polygon, creating a Hole or new Polygroup. Use the Draw Polygon button to draw a custom polygon on the work plane. Ctrl-click to reposition the work plane."), EToolMessageLevel::UserNotification)
```

<a id="sym-669805"></a>

## UPolygonOnMeshTool::Setup::__anonfbce3b0e0102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 103 · function

```
UPolygonOnMeshTool::Setup::__anonfbce3b0e0102(const FDynamicMeshOperator* Op)
```

Лямбда AST · строки 103–108

```
102 Захват лямбды — [this]
104 Объявляет — const FEmbedPolygonsOp* PolygonsOp = (const FEmbedPolygonsOp*)(Op);
105 Записывает в EdgesOnFailure значение PolygonsOp->EdgesOnFailure
106 Записывает в EmbeddedEdges значение PolygonsOp->EmbeddedEdges
107 Записывает в bOperationSucceeded значение PolygonsOp->bOperationSucceeded
```

<a id="sym-669806"></a>

## UPolygonOnMeshTool::Setup::__anonfbce3b0e0202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 112 · function

```
UPolygonOnMeshTool::Setup::__anonfbce3b0e0202(const UMeshOpPreviewWithBackgroundCompute* UpdatedPreview)
```

Лямбда AST · строки 112–133

```
111 Захват лямбды — [this]
113 Вызывает GetToolManager()->PostInvalidation()
114 Вызывает UpdateVisualization()
115 Если (!bOperationSucceeded)
117   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("FailNotification", "Unable to complete cut."), EToolMessageLevel::UserWarning)
120 Иначе
120   Если (EdgesOnFailure.Num() > 0)
122     Вызывает GetToolManager()->DisplayMessage(LOCTEXT("BoundaryEdgesNotification", "Cut resulted in one or more boundary edges."), EToolMessageLevel::UserWarning)
125   Иначе
125     Если (UpdatedPreview->HaveEmptyResult())
127       Вызывает UpdateAcceptWarnings(EAcceptWarning::EmptyForbidden)
129     Иначе
131       Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserWarning)
```

<a id="sym-669807"></a>

## UPolygonOnMeshTool::Setup::__anonfbce3b0e0302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 142 · function

```
UPolygonOnMeshTool::Setup::__anonfbce3b0e0302()
```

Лямбда AST · строки 142–145

```
142 Захват лямбды — [this]
143 Записывает в DrawPlaneWorld значение PlaneMechanic->Plane
144 Вызывает UpdateDrawPlane()
```

<a id="sym-669808"></a>

## UPolygonOnMeshTool::UpdateVisualization

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 163 · function

```
void UPolygonOnMeshTool::UpdateVisualization()
```

AST · строки 163–198

```
165 Объявляет — FColor PartialPathEdgeColor(240, 15, 15);
166 Объявляет — float PartialPathEdgeThickness = 2.0f;
167 Объявляет — float PartialPathEdgeDepthBias = 3.0f;
169 Объявляет — FColor EmbedEdgeColor(100, 240, 100);
170 Объявляет — float EmbedEdgeThickness = 1.0f;
171 Объявляет — float EmbedEdgeDepthBias = 1.0f;
173 Объявляет — const FDynamicMesh3* TargetMesh = Preview->PreviewMesh->GetPreviewDynamicMesh();
174 Объявляет — FVector3d A, B;
176 Вызывает DrawnLineSet->Clear()
177 Перебор — for (int EID : EmbeddedEdges)
179   Вызывает TargetMesh->GetEdgeV(EID, A, B)
180   Вызывает DrawnLineSet->AddLine((FVector)A, (FVector)B, EmbedEdgeColor, EmbedEdgeThickness, EmbedEdgeDepthBias)
185 Перебор — for (int EID : EdgesOnFailure)
187   Вызывает TargetMesh->GetEdgeV(EID, A, B)
188   Вызывает DrawnLineSet->AddLine((FVector)A, (FVector)B, PartialPathEdgeColor, PartialPathEdgeThickness, PartialPathEdgeDepthBias)
193 Если (!bOperationSucceeded && !BasicProperties->bCanAcceptFailedResult && !BasicProperties->bShowIntermediateResultOnFailure)
196   Вызывает Preview->PreviewMesh->UpdatePreview(OriginalDynamicMesh.Get())
```

<a id="sym-669809"></a>

## UPolygonOnMeshTool::UpdatePolygonType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 201 · function

```
void UPolygonOnMeshTool::UpdatePolygonType()
```

AST · строки 201–232

```
203 Если (BasicProperties->Shape == EPolygonType::Circle)
205   Записывает в ActivePolygon значение FPolygon2d::MakeCircle(BasicProperties->Width*0.5, BasicProperties->Subdivisions)
207 Иначе
207   Если (BasicProperties->Shape == EPolygonType::Square)
209     Записывает в ActivePolygon значение FPolygon2d::MakeRectangle(FVector2d::Zero(), BasicProperties->Width, BasicProperties->Width)
211   Иначе
211     Если (BasicProperties->Shape == EPolygonType::Rectangle)
213       Записывает в ActivePolygon значение FPolygon2d::MakeRectangle(FVector2d::Zero(), BasicProperties->Width, BasicProperties->Height)
215     Иначе
215       Если (BasicProperties->Shape == EPolygonType::RoundRect)
217         Объявляет — double Corner = BasicProperties->CornerRatio * FMath::Min(BasicProperties->Width, BasicProperties->Height) * 0.49;
218         Записывает в ActivePolygon значение FPolygon2d::MakeRoundedRectangle(FVector2d::Zero(), BasicProperties->Width, BasicProperties->Height, Corner, BasicProperties->Subdivisions)
220       Иначе
220         Если (BasicProperties->Shape == EPolygonType::Custom)
222           Если (LastDrawnPolygon.VertexCount() == 0)
224             Вызывает GetToolManager()->DisplayMessage(LOCTEXT("PolygonOnMeshDrawMessage", "Click the Draw Polygon button to draw a custom polygon"), EToolMessageLevel::UserWarning)
225             Записывает в ActivePolygon значение FPolygon2d::MakeCircle(BasicProperties->Width*0.5, BasicProperties->Subdivisions)
227           Иначе
229             Записывает в ActivePolygon значение LastDrawnPolygon
```

<a id="sym-669810"></a>

## UPolygonOnMeshTool::UpdateDrawPlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 234 · function

```
void UPolygonOnMeshTool::UpdateDrawPlane()
```

Передаёт управление Preview->InvalidateResult без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 234–237

```
236 Вызывает Preview->InvalidateResult()
```

<a id="sym-669811"></a>

## UPolygonOnMeshTool::SetupPreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 240 · function

```
void UPolygonOnMeshTool::SetupPreview()
```

AST · строки 240–254

```
242 Записывает в Preview значение NewObject<UMeshOpPreviewWithBackgroundCompute>(this)
243 Вызывает Preview->Setup(this->TargetWorld, this)
244 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(Preview->PreviewMesh, nullptr)
245 Вызывает Preview->PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
247 Объявляет — FComponentMaterialSet MaterialSet;
248 Вызывает Cast<IMaterialProvider>(Target)->GetMaterialSet(MaterialSet)
249 Вызывает Preview->ConfigureMaterials(MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()) )
253 Вызывает Preview->SetVisibility(true)
```

<a id="sym-669812"></a>

## UPolygonOnMeshTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 257 · function

```
void UPolygonOnMeshTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 257–275

```
259 Вызывает PlaneMechanic->Shutdown()
260 Если (DrawPolygonMechanic != nullptr)
262   Вызывает DrawPolygonMechanic->Shutdown()
264 Вызывает BasicProperties->SaveProperties(this)
267 Вызывает Cast<IPrimitiveComponentBackedTarget>(Target)->SetOwnerVisibility(true)
269 Объявляет — TArray<FDynamicMeshOpResult> Results;
270 Вызывает Results.Emplace(Preview->Shutdown())
271 Если (ShutdownType == EToolShutdownType::Accept)
273   Вызывает GenerateAsset(Results)
```

<a id="sym-669813"></a>

## UPolygonOnMeshTool::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 278 · function

```
TUniquePtr<FDynamicMeshOperator> UPolygonOnMeshTool::MakeNewOperator()
```

AST · строки 278–314

```
280 Объявляет — TUniquePtr<FEmbedPolygonsOp> EmbedOp = MakeUnique<FEmbedPolygonsOp>();
281 Записывает в EmbedOp->bDiscardAttributes значение false
282 Записывает в EmbedOp->Operation значение BasicProperties->Operation
283 Записывает в EmbedOp->bCutWithBoolean значение BasicProperties->bCutWithBoolean
284 Объявляет — bool bOpLeavesOpenBoundaries = BasicProperties->Operation == EEmbeddedPolygonOpMethod::TrimInside || BasicProperties->Operation == EEmbeddedPolygonOpMethod::TrimOutside;
287 Записывает в EmbedOp->bAttemptFixHolesOnBoolean значение !bOpLeavesOpenBoundaries && BasicProperties->bTryToFixHoles
290 Объявляет — FVector3d LocalOrigin = WorldTransform.InverseTransformPosition(DrawPlaneWorld.Origin);
291 Объявляет — FVector3d TempLocalX = WorldTransform.InverseTransformVector(DrawPlaneWorld.GetAxis(0));
292 Объявляет — FVector3d TempLocalY = WorldTransform.InverseTransformVector(DrawPlaneWorld.GetAxis(1));
293 Объявляет — FVector3d LocalZ = TempLocalX.Cross(TempLocalY);
294 Объявляет — FFrame3d LocalFrame(LocalOrigin, LocalZ);
295 Записывает в EmbedOp->PolygonFrame значение LocalFrame
298 Записывает в EmbedOp->EmbedPolygon значение ActivePolygon
299 Объявляет — const TArray<FVector2d>& Vertices = EmbedOp->EmbedPolygon.GetVertices();
300 Цикл — for (int32 Idx = 0; Idx < EmbedOp->EmbedPolygon.VertexCount(); ++Idx)
302   Объявляет — FVector2d World2d = Vertices[Idx] * BasicProperties->PolygonScale;
303   Объявляет — FVector2d LocalPos = LocalFrame.ToPlaneUV(WorldTransform.InverseTransformPosition(DrawPlaneWorld.FromPlaneUV(World2d)));
304   Вызывает EmbedOp->EmbedPolygon.Set(Idx, LocalPos)
310 Записывает в EmbedOp->OriginalMesh значение OriginalDynamicMesh
311 Вызывает EmbedOp->SetResultTransform(WorldTransform)
313 Возвращает EmbedOp
```

<a id="sym-669814"></a>

## UPolygonOnMeshTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 319 · function

```
void UPolygonOnMeshTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 319–342

```
321 Вызывает PlaneMechanic->Render(RenderAPI)
323 Если (DrawPolygonMechanic != nullptr)
325   Вызывает DrawPolygonMechanic->Render(RenderAPI)
327 Иначе
329   Объявляет — FToolDataVisualizer Visualizer;
330   Вызывает Visualizer.BeginFrame(RenderAPI)
331   Объявляет — double Scale = BasicProperties->PolygonScale;
332   Объявляет — const TArray<FVector2d>& Vertices = ActivePolygon.GetVertices();
333   Объявляет — int32 NumVertices = Vertices.Num();
334   Объявляет — FVector3d PrevPosition = DrawPlaneWorld.FromPlaneUV(Scale * Vertices[0]);
335   Цикл — for (int32 k = 1; k <= NumVertices; ++k)
337     Объявляет — FVector3d NextPosition = DrawPlaneWorld.FromPlaneUV(Scale * Vertices[k%NumVertices]);
338     Вызывает Visualizer.DrawLine(PrevPosition, NextPosition, LinearColors::VideoRed3f(), 3.0f, false)
339     Записывает в PrevPosition значение NextPosition
```

<a id="sym-669815"></a>

## UPolygonOnMeshTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 344 · function

```
void UPolygonOnMeshTool::OnTick(float DeltaTime)
```

AST · строки 344–359

```
346 Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(this->CameraState)
348 Вызывает PlaneMechanic->Tick(DeltaTime)
349 Вызывает Preview->Tick(DeltaTime)
351 Если (PendingAction != EPolygonOnMeshToolActions::NoAction)
353   Если (PendingAction == EPolygonOnMeshToolActions::DrawPolygon)
355     Вызывает BeginDrawPolygon()
357   Записывает в PendingAction значение EPolygonOnMeshToolActions::NoAction
```

<a id="sym-669816"></a>

## UPolygonOnMeshTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 363 · function

```
void UPolygonOnMeshTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 363–367

```
365 Вызывает UpdatePolygonType()
366 Вызывает Preview->InvalidateResult()
```

<a id="sym-669817"></a>

## UPolygonOnMeshTool::RequestAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 369 · function

```
void UPolygonOnMeshTool::RequestAction(EPolygonOnMeshToolActions ActionType)
```

AST · строки 369–376

```
371 Если (PendingAction != EPolygonOnMeshToolActions::NoAction || DrawPolygonMechanic != nullptr)
373   Завершает вызов без значения
375 Записывает в PendingAction значение ActionType
```

<a id="sym-669818"></a>

## UPolygonOnMeshTool::BeginDrawPolygon

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 380 · function

```
void UPolygonOnMeshTool::BeginDrawPolygon()
```

AST · строки 380–396

```
382 Вызывает check(DrawPolygonMechanic == nullptr)
384 Вызывает GetToolManager()->DisplayMessage(LOCTEXT("PolygonOnMeshBeginDrawMessage", "Click repeatedly on the plane to draw a polygon, and on start point to finish."), EToolMessageLevel::UserWarning)
386 Записывает в DrawPolygonMechanic значение NewObject<UCollectSurfacePathMechanic>(this)
387 Вызывает DrawPolygonMechanic->Setup(this)
388 Объявляет — double SnapTol = ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD();
389 Записывает в DrawPolygonMechanic->SpatialSnapPointsFunc значение [this, SnapTol](FVector3d Position1, FVector3d Position2) { return true && ToolSceneQueriesUtil::PointSnapQuery(this->CameraState, Position1, Position2, SnapTol); }
393 Вызывает DrawPolygonMechanic->SetDrawClosedLoopMode()
395 Вызывает DrawPolygonMechanic->InitializePlaneSurface(DrawPlaneWorld)
```

<a id="sym-669819"></a>

## UPolygonOnMeshTool::BeginDrawPolygon::__anonfbce3b0e0402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 390 · function

```
UPolygonOnMeshTool::BeginDrawPolygon::__anonfbce3b0e0402(FVector3d Position1, FVector3d Position2)
```

Лямбда AST · строки 390–392

```
389 Захват лямбды — [this, SnapTol]
391 Возвращает true && ToolSceneQueriesUtil::PointSnapQuery(this->CameraState, Position1, Position2, SnapTol)
```

<a id="sym-669820"></a>

## UPolygonOnMeshTool::CompleteDrawPolygon

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 399 · function

```
void UPolygonOnMeshTool::CompleteDrawPolygon()
```

AST · строки 399–426

```
401 Вызывает check(DrawPolygonMechanic != nullptr)
403 Вызывает GetToolManager()->DisplayMessage(FText::GetEmpty(), EToolMessageLevel::UserWarning)
405 Объявляет — FFrame3d DrawFrame = DrawPlaneWorld;
406 Объявляет — FPolygon2d TmpPolygon;
407 Перебор — for (const FFrame3d& Point : DrawPolygonMechanic->HitPath)
409   Вызывает TmpPolygon.AppendVertex(DrawFrame.ToPlaneUV(Point.Origin))
411 Если (TmpPolygon.IsClockwise() == true)
413   Вызывает TmpPolygon.Reverse()
418 Записывает в LastDrawnPolygon значение TmpPolygon
419 Записывает в BasicProperties->Shape значение EPolygonType::Custom
420 Записывает в BasicProperties->PolygonScale значение 1.0
421 Вызывает UpdatePolygonType()
422 Вызывает Preview->InvalidateResult()
424 Вызывает DrawPolygonMechanic->Shutdown()
425 Записывает в DrawPolygonMechanic значение nullptr
```

<a id="sym-669821"></a>

## UPolygonOnMeshTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 430 · function

```
bool UPolygonOnMeshTool::CanAccept() const
```

AST · строки 430–434

```
432 Возвращает Super::CanAccept() && Preview != nullptr && Preview->HaveValidNonEmptyResult() && (bOperationSucceeded || BasicProperties->bCanAcceptFailedResult)
```

<a id="sym-669822"></a>

## UPolygonOnMeshTool::GenerateAsset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 437 · function

```
void UPolygonOnMeshTool::GenerateAsset(const TArray<FDynamicMeshOpResult> & Results)
```

AST · строки 437–446

```
439 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("PolygonOnMeshToolTransactionName", "Cut Hole"))
441 Вызывает check(Results.Num() > 0)
442 Вызывает check(Results[0].Mesh.Get() != nullptr)
443 Вызывает UE::ToolTarget::CommitMeshDescriptionUpdateViaDynamicMesh(Target, *Results[0].Mesh.Get(), true)
445 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-669823"></a>

## UPolygonOnMeshTool::HitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 452 · function

```
bool UPolygonOnMeshTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

AST · строки 452–468

```
454 Если (DrawPolygonMechanic != nullptr)
456   Объявляет — FFrame3d HitPoint;
457   Если (DrawPolygonMechanic->IsHitByRay(FRay3d(Ray), HitPoint))
459     Записывает в OutHit.Distance значение FRay3d(Ray).GetParameter(HitPoint.Origin)
460     Записывает в OutHit.ImpactPoint значение (FVector)HitPoint.Origin
461     Записывает в OutHit.ImpactNormal значение (FVector)HitPoint.Z()
462     Возвращает true
464   Возвращает false
467 Возвращает false
```

<a id="sym-669824"></a>

## UPolygonOnMeshTool::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 471 · function

```
FInputRayHit UPolygonOnMeshTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 471–479

```
473 Объявляет — FHitResult OutHit;
474 Если (HitTest(ClickPos.WorldRay, OutHit))
476   Возвращает FInputRayHit(OutHit.Distance)
478 Возвращает (DrawPolygonMechanic != nullptr) ? FInputRayHit(TNumericLimits<float>::Max()) : FInputRayHit()
```

<a id="sym-669825"></a>

## UPolygonOnMeshTool::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 481 · function

```
void UPolygonOnMeshTool::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 481–500

```
483 Если (DrawPolygonMechanic != nullptr)
485   Если (DrawPolygonMechanic->TryAddPointFromRay((FRay3d)ClickPos.WorldRay))
487     Если (DrawPolygonMechanic->IsDone())
489       Вызывает CompleteDrawPolygon()
493     Иначе
```

<a id="sym-669826"></a>

## UPolygonOnMeshTool::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 504 · function

```
FInputRayHit UPolygonOnMeshTool::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 504–512

```
506 Объявляет — FHitResult OutHit;
507 Если (HitTest(PressPos.WorldRay, OutHit))
509   Возвращает FInputRayHit(OutHit.Distance)
511 Возвращает (DrawPolygonMechanic != nullptr) ? FInputRayHit(TNumericLimits<float>::Max()) : FInputRayHit()
```

<a id="sym-669827"></a>

## UPolygonOnMeshTool::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/PolygonOnMeshTool.cpp, строка 515 · function

```
bool UPolygonOnMeshTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 515–522

```
517 Если (DrawPolygonMechanic != nullptr)
519   Вызывает DrawPolygonMechanic->UpdatePreviewPoint((FRay3d)DevicePos.WorldRay)
521 Возвращает true
```

<a id="sym-669828"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SimplifyMeshTool.cpp, строка 36 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMeshSimplification,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-669829"></a>

## USimplifyMeshToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SimplifyMeshTool.cpp, строка 41 · function

```
USingleSelectionMeshEditingTool * USimplifyMeshToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 41–44

```
43 Возвращает NewObject<USimplifyMeshTool>(SceneState.ToolManager)
```

<a id="sym-669830"></a>

## USimplifyMeshToolProperties::USimplifyMeshToolProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SimplifyMeshTool.cpp, строка 49 · function

```
USimplifyMeshToolProperties::USimplifyMeshToolProperties()
```

AST · строки 49–65

```
51 Записывает в SimplifierType значение ESimplifyType::QEM
52 Записывает в TargetMode значение ESimplifyTargetType::Percentage
53 Записывает в TargetPercentage значение 50
54 Записывает в TargetTriangleCount значение 1000
55 Записывает в TargetVertexCount значение 1000
56 Записывает в MinimalAngleThreshold значение 0.01f
57 Записывает в TargetEdgeLength значение 5.0
58 Записывает в bReproject значение false
59 Записывает в bPreventNormalFlips значение true
60 Записывает в bDiscardAttributes значение false
61 Записывает в bGeometricConstraint значение false
62 Записывает в bShowGroupColors значение false
63 Записывает в GroupBoundaryConstraint значение EGroupBoundaryConstraint::Ignore
64 Записывает в MaterialBoundaryConstraint значение EMaterialBoundaryConstraint::Ignore
```

<a id="sym-669831"></a>

## USimplifyMeshTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SimplifyMeshTool.cpp, строка 67 · function

```
void USimplifyMeshTool::Setup()
```

AST · строки 67–171

```
69 Вызывает UInteractiveTool::Setup()
72 Вызывает UE::ToolTarget::HideSourceObject(Target)
74 Записывает в Preview значение NewObject<UMeshOpPreviewWithBackgroundCompute>(this)
75 Вызывает Preview->Setup(GetTargetWorld(), this)
76 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(Preview->PreviewMesh, nullptr)
77 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
78 Вызывает Preview->ConfigureMaterials( MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()) )
85 Ветка препроцессора — #if WITH_EDITOR
86   Объявляет — static const FText SlowTaskText = LOCTEXT("SimplifyMeshInit", "Building mesh simplification data...");
88   Объявляет — FScopedSlowTask SlowTask(3.0f, SlowTaskText);
89   Вызывает SlowTask.MakeDialog()
92   Объявляет — auto EnterProgressFrame = [&SlowTask](int Progress) { SlowTask.EnterProgressFrame((float)Progress); };
96   Ветка препроцессора — #else
97     Объявляет — auto EnterProgressFrame = [](int Progress) {};
99 Вызывает EnterProgressFrame(2)
104 Объявляет — static FGetMeshParameters GetMeshParams;
105 Записывает в GetMeshParams.bWantMeshTangents значение true
106 Записывает в OriginalMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(UE::ToolTarget::GetDynamicMeshCopy(Target, GetMeshParams))
108 Вызывает EnterProgressFrame(1)
109 Записывает в OriginalMeshSpatial значение MakeShared<FDynamicMeshAABBTree3, ESPMode::ThreadSafe>(OriginalMesh.Get(), true)
112 Вызывает Preview->PreviewMesh->SetTransform((FTransform)UE::ToolTarget::GetLocalToWorldTransform(Target))
113 Вызывает Preview->PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
114 Вызывает Preview->PreviewMesh->UpdatePreview(OriginalMesh.Get())
117 Записывает в SimplifyProperties значение NewObject<USimplifyMeshToolProperties>(this)
118 Вызывает SimplifyProperties->RestoreProperties(this)
119 Вызывает AddToolPropertySource(SimplifyProperties)
121 Вызывает SimplifyProperties->WatchProperty(SimplifyProperties->bShowGroupColors, [this](bool bNewValue) { UpdateVisualization(); })
124 Записывает в WeightMapProperties значение NewObject<UMeshWeightChannelDensityProperties>(this)
125 Вызывает WeightMapProperties->RestoreProperties(this)
126 Вызывает AddToolPropertySource(WeightMapProperties)
128 Вызывает WeightMapProperties->InitializeAttributes(OriginalMesh.Get())
129 Вызывает WeightMapProperties->ValidateSelectedAttribute()
132 Вызывает WeightMapProperties->WatchProperty(WeightMapProperties->SelectedAttribute, [this](const FName& NewName) { WeightMapProperties->ValidateSelectedAttribute(); })
139 Записывает в MeshStatisticsProperties значение NewObject<UMeshStatisticsProperties>(this)
140 Вызывает AddToolPropertySource(MeshStatisticsProperties)
142 Записывает в MeshElementsDisplay значение NewObject<UMeshElementsVisualizer>(this)
143 Вызывает MeshElementsDisplay->CreateInWorld(Preview->PreviewMesh->GetWorld(), Preview->PreviewMesh->GetTransform())
144 Если (ensure(MeshElementsDisplay->Settings))
146   Записывает в MeshElementsDisplay->Settings->bShowWireframe значение true
147   Вызывает MeshElementsDisplay->Settings->RestoreProperties(this, TEXT("Simplify"))
148   Вызывает AddToolPropertySource(MeshElementsDisplay->Settings)
150 Вызывает MeshElementsDisplay->SetMeshAccessFunction([this](UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc) { Preview->ProcessCurrentMesh(ProcessFunc); })
155 Вызывает Preview->OnMeshUpdated.AddLambda([this](UMeshOpPreviewWithBackgroundCompute* Compute) { Compute->ProcessCurrentMesh([&](const FDynamicMesh3& ReadMesh) { MeshStatisticsProperties->Update(ReadMesh); MeshElementsDisplay->NotifyMeshChanged(); }); })
164 Вызывает UpdateVisualization()
165 Вызывает Preview->InvalidateResult()
167 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Simplify"))
168 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Reduce the number of triangles in the selected Mesh using various strategies."), EToolMessageLevel::UserNotification)
```

<a id="sym-669832"></a>

## USimplifyMeshTool::Setup::__anon35af0bd60102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SimplifyMeshTool.cpp, строка 93 · function

```
USimplifyMeshTool::Setup::__anon35af0bd60102(int Progress)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [&SlowTask]
94 Вызывает SlowTask.EnterProgressFrame((float)Progress)
```

<a id="sym-669833"></a>

## USimplifyMeshTool::Setup::__anon35af0bd60202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SimplifyMeshTool.cpp, строка 122 · function

```
USimplifyMeshTool::Setup::__anon35af0bd60202(bool bNewValue)
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — [this]
122 Вызывает UpdateVisualization()
```

<a id="sym-669834"></a>

## USimplifyMeshTool::Setup::__anon35af0bd60302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SimplifyMeshTool.cpp, строка 134 · function

```
USimplifyMeshTool::Setup::__anon35af0bd60302(const FName& NewName)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [this]
135 Вызывает WeightMapProperties->ValidateSelectedAttribute()
```

<a id="sym-669835"></a>

## USimplifyMeshTool::Setup::__anon35af0bd60402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SimplifyMeshTool.cpp, строка 150 · function

```
USimplifyMeshTool::Setup::__anon35af0bd60402(UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc)
```

Лямбда AST · строки 150–152

```
150 Захват лямбды — [this]
151 Вызывает Preview->ProcessCurrentMesh(ProcessFunc)
```

<a id="sym-669836"></a>

## USimplifyMeshTool::Setup::__anon35af0bd60502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SimplifyMeshTool.cpp, строка 156 · function

```
USimplifyMeshTool::Setup::__anon35af0bd60502(UMeshOpPreviewWithBackgroundCompute* Compute)
```

Лямбда AST · строки 156–162

```
155 Захват лямбды — [this]
157 Вызывает Compute->ProcessCurrentMesh([&](const FDynamicMesh3& ReadMesh) { MeshStatisticsProperties->Update(ReadMesh); MeshElementsDisplay->NotifyMeshChanged(); })
```

<a id="sym-669837"></a>

## USimplifyMeshTool::Setup::__anon35af0bd60502::__anon35af0bd60602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SimplifyMeshTool.cpp, строка 158 · function

```
USimplifyMeshTool::Setup::__anon35af0bd60502::__anon35af0bd60602(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 158–161

```
157 Захват лямбды — [&]
159 Вызывает MeshStatisticsProperties->Update(ReadMesh)
160 Вызывает MeshElementsDisplay->NotifyMeshChanged()
```

<a id="sym-669838"></a>

## USimplifyMeshTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SimplifyMeshTool.cpp, строка 174 · function

```
bool USimplifyMeshTool::CanAccept() const
```

AST · строки 174–177

```
176 Возвращает Super::CanAccept() && Preview->HaveValidResult()
```

<a id="sym-669839"></a>

## USimplifyMeshTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SimplifyMeshTool.cpp, строка 180 · function

```
void USimplifyMeshTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 180–199

```
182 Вызывает SimplifyProperties->SaveProperties(this)
183 Вызывает WeightMapProperties->SaveProperties(this)
185 Если (ensure(MeshElementsDisplay->Settings))
187   Вызывает MeshElementsDisplay->Settings->SaveProperties(this, TEXT("Simplify"))
189 Вызывает MeshElementsDisplay->Disconnect()
191 Вызывает UE::ToolTarget::ShowSourceObject(Target)
192 Объявляет — FDynamicMeshOpResult Result = Preview->Shutdown();
193 Если (ShutdownType == EToolShutdownType::Accept)
195   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("SimplifyMeshToolTransactionName", "Simplify Mesh"))
196   Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, *Result.Mesh, true)
197   Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-669840"></a>

## USimplifyMeshTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SimplifyMeshTool.cpp, строка 202 · function

```
void USimplifyMeshTool::OnTick(float DeltaTime)
```

AST · строки 202–206

```
204 Вызывает Preview->Tick(DeltaTime)
205 Вызывает MeshElementsDisplay->OnTick(DeltaTime)
```

<a id="sym-669841"></a>

## USimplifyMeshTool::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SimplifyMeshTool.cpp, строка 208 · function

```
TUniquePtr<FDynamicMeshOperator> USimplifyMeshTool::MakeNewOperator()
```

AST · строки 208–355

```
210 Объявляет — TUniquePtr<FSimplifyMeshOp> Op = MakeUnique<FSimplifyMeshOp>();
212 Если (SimplifyProperties->SimplifierType == ESimplifyType::UEStandard && OriginalMeshDescription == nullptr)
216   Ветка препроцессора — #if WITH_EDITOR
217     Объявляет — static const FText SlowTaskText = LOCTEXT("SimplifyMeshInit", "Building mesh simplification data...");
219     Объявляет — FScopedSlowTask SlowTask(1.0f, SlowTaskText);
220     Вызывает SlowTask.MakeDialog()
224   Объявляет — FGetMeshParameters GetMeshParams;
225   Записывает в GetMeshParams.bWantMeshTangents значение true
227   Объявляет — IMeshDescriptionProvider* MeshDescriptionProvider = Cast<IMeshDescriptionProvider>(Target);
228   Если (MeshDescriptionProvider)
230     Записывает в OriginalMeshDescription значение MakeShared<FMeshDescription, ESPMode::ThreadSafe>( MeshDescriptionProvider->GetMeshDescriptionCopy(GetMeshParams))
233   Иначе
236     Записывает в OriginalMeshDescription значение MakeShared<FMeshDescription, ESPMode::ThreadSafe>()
237     Объявляет — FStaticMeshAttributes Attributes(*OriginalMeshDescription);
238     Вызывает Attributes.Register()
239     Объявляет — FDynamicMeshToMeshDescription Converter;
240     Вызывает Converter.Convert(OriginalMesh.Get(), *OriginalMeshDescription, GetMeshParams.bWantMeshTangents)
244 Записывает в Op->bDiscardAttributes значение SimplifyProperties->bDiscardAttributes
246 Записывает в Op->bResultMustHaveAttributesEnabled значение true
247 Записывает в Op->bPreventNormalFlips значение SimplifyProperties->bPreventNormalFlips
248 Записывает в Op->bPreserveSharpEdges значение SimplifyProperties->bPreserveSharpEdges
249 Записывает в Op->bAllowSeamCollapse значение !SimplifyProperties->bPreserveSharpEdges
250 Записывает в Op->bPreventTinyTriangles значение SimplifyProperties->bPreventTinyTriangles
251 Записывает в Op->bReproject значение SimplifyProperties->bReproject
252 Записывает в Op->SimplifierType значение SimplifyProperties->SimplifierType
253 Записывает в Op->TargetCount значение ( SimplifyProperties->TargetMode == ESimplifyTargetType::VertexCount) ? SimplifyProperties->TargetVertexCount : SimplifyProperties->TargetTriangleCount
254 Записывает в Op->MinimalPlanarAngleThresh значение SimplifyProperties->MinimalAngleThreshold
255 Записывает в Op->TargetEdgeLength значение SimplifyProperties->TargetEdgeLength
256 Записывает в Op->TargetMode значение SimplifyProperties->TargetMode
257 Записывает в Op->TargetPercentage значение SimplifyProperties->TargetPercentage
258 Записывает в Op->TargetQuadricError значение SimplifyProperties->TargetQuadricErrorRoot * SimplifyProperties->TargetQuadricErrorRoot
259 Записывает в Op->MeshBoundaryConstraint значение (EEdgeRefineFlags)SimplifyProperties->MeshBoundaryConstraint
260 Записывает в Op->GroupBoundaryConstraint значение (EEdgeRefineFlags)SimplifyProperties->GroupBoundaryConstraint
261 Записывает в Op->MaterialBoundaryConstraint значение (EEdgeRefineFlags)SimplifyProperties->MaterialBoundaryConstraint
262 Записывает в Op->bGeometricDeviationConstraint значение SimplifyProperties->bGeometricConstraint
263 Записывает в Op->GeometricTolerance значение SimplifyProperties->GeometricTolerance
264 Записывает в Op->RegularizeWeight значение SimplifyProperties->RegularizeWeight
265 Записывает в Op->PolyEdgeAngleTolerance значение SimplifyProperties->PolyEdgeAngleTolerance
266 Записывает в Op->BoundaryEdgeAngleTolerance значение SimplifyProperties->BoundaryEdgeAngleTolerance
267 Объявляет — FTransform LocalToWorld = (FTransform)UE::ToolTarget::GetLocalToWorldTransform(Target);
268 Вызывает Op->SetTransform(LocalToWorld)
270 Записывает в Op->OriginalMeshDescription значение OriginalMeshDescription
271 Записывает в Op->OriginalMesh значение OriginalMesh
272 Записывает в Op->OriginalMeshSpatial значение OriginalMeshSpatial
274 Объявляет — IMeshReductionManagerModule& MeshReductionModule = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface");
275 Записывает в Op->MeshReduction значение MeshReductionModule.GetStaticMeshReductionInterface()
277 Если (WeightMapProperties->bUseWeightMap)
279   Объявляет — int32 WeightMapAttributeLayerIndex = WeightMapProperties->GetSelectedWeightAttributeIndex(OriginalMesh.Get());
281   Если (WeightMapAttributeLayerIndex >= 0)
283     Объявляет — TFunction<double(const FDynamicMesh3& Mesh, int VertexA, int VertexB)> EdgeMetricScale = [WeightMapAttributeLayerIndex, RelativeDensity = WeightMapProperties->RelativeDensity](const FDynamicMesh3& Mesh, int VertexA, int VertexB) -> double { if (Mesh.HasAttributes() && Mesh.Attributes()->GetWeightLayer(WeightMapAttributeLayerIndex)) { const FDynamicMeshWeightAttribute* const AttributeLayer = Mesh.Attributes()->GetWeightLayer(WeightMapAttributeLayerIndex); float WeightValueA; AttributeLayer->GetValue(VertexA, &WeightValueA); WeightValueA = FMath::Clamp(WeightValueA, 0.0f, 1.0f); float WeightValueB; AttributeLayer->GetValue(VertexB, &WeightValueB); WeightValueB = FMath::Clamp(WeightValueB, 0.0f, 1.0f); // choose the weight that will lead to a larger measure, so we choose the more conservative of the two weights const float UseWeight = RelativeDensity < 0 ? FMath::Max(WeightValueA, WeightValueB) : FMath::Min(WeightValueA, WeightValueB); return FMath::Pow(0.5, -RelativeDensity * (double)UseWeight); } return 1.0; };
307     Объявляет — TFunction<double(const FDynamicMesh3& Mesh, int Vertex)> SquaredVertexMetricScale = [WeightMapAttributeLayerIndex, RelativeDensity = WeightMapProperties->RelativeDensity](const FDynamicMesh3& Mesh, int Vertex) -> double { if (Mesh.HasAttributes() && Mesh.Attributes()->GetWeightLayer(WeightMapAttributeLayerIndex)) { const FDynamicMeshWeightAttribute* const AttributeLayer = Mesh.Attributes()->GetWeightLayer(WeightMapAttributeLayerIndex); float WeightValue; AttributeLayer->GetValue(Vertex, &WeightValue); WeightValue = FMath::Clamp(WeightValue, 0.0f, 1.0f); // We use a squared error metric for the quadric error scale to get a similar scale in effect as the tolerance/edge-len scales, since it is a squared error term return FMath::Pow(0.5, -2. * RelativeDensity * (double)WeightValue); } return 1.0; };
325     Если (bool(SimplifyProperties->ApplyWeightMapTo & (uint32)EApplyWeightMapToSimplifyMeasure::GeometricTolerance))
327       Записывает в Op->CustomGeometricErrorScaleF значение EdgeMetricScale
329     Если (bool(SimplifyProperties->ApplyWeightMapTo & (uint32)EApplyWeightMapToSimplifyMeasure::QuadricError))
331       Записывает в Op->CustomQuadricErrorScaleF значение SquaredVertexMetricScale
334     Если (SimplifyProperties->TargetMode == ESimplifyTargetType::EdgeLength && bool(SimplifyProperties->ApplyWeightMapTo & (uint32)EApplyWeightMapToSimplifyMeasure::EdgeLengths))
336       Записывает в Op->CustomEdgeLengthScaleF значение EdgeMetricScale
339     Объявляет — TFunction<double(int Vertex)> ClusterEdgeTargetLengthScale = [AttributeLayer = OriginalMesh->Attributes()->GetWeightLayer(WeightMapAttributeLayerIndex), RelativeDensity = WeightMapProperties->RelativeDensity](int Vertex) -> double { float WeightValue; AttributeLayer->GetValue(Vertex, &WeightValue); WeightValue = FMath::Clamp(WeightValue, 0.0f, 1.0f); // Note: We use positive RelativeDensity here instead of negative, b/c cluster simplifier scales target length rather measured length return FMath::Pow(0.5, RelativeDensity * WeightValue); };
350     Записывает в Op->ClusterTargetEdgeLengthScaleF значение ClusterEdgeTargetLengthScale
354 Возвращает Op
```

<a id="sym-669842"></a>

## USimplifyMeshTool::MakeNewOperator::__anon35af0bd60702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SimplifyMeshTool.cpp, строка 285 · function

```
double USimplifyMeshTool::MakeNewOperator::__anon35af0bd60702(const FDynamicMesh3& Mesh, int VertexA, int VertexB)
```

Лямбда AST · строки 285–305

```
284 Захват лямбды — [WeightMapAttributeLayerIndex, RelativeDensity = WeightMapProperties->RelativeDensity]
286 Если (Mesh.HasAttributes() && Mesh.Attributes()->GetWeightLayer(WeightMapAttributeLayerIndex))
288   Объявляет — const FDynamicMeshWeightAttribute* const AttributeLayer = Mesh.Attributes()->GetWeightLayer(WeightMapAttributeLayerIndex);
290   Объявляет — float WeightValueA;
291   Вызывает AttributeLayer->GetValue(VertexA, &WeightValueA)
292   Записывает в WeightValueA значение FMath::Clamp(WeightValueA, 0.0f, 1.0f)
294   Объявляет — float WeightValueB;
295   Вызывает AttributeLayer->GetValue(VertexB, &WeightValueB)
296   Записывает в WeightValueB значение FMath::Clamp(WeightValueB, 0.0f, 1.0f)
299   Объявляет — const float UseWeight = RelativeDensity < 0 ? FMath::Max(WeightValueA, WeightValueB) : FMath::Min(WeightValueA, WeightValueB);
301   Возвращает FMath::Pow(0.5, -RelativeDensity * (double)UseWeight)
304 Возвращает 1.0
```

<a id="sym-669843"></a>

## USimplifyMeshTool::MakeNewOperator::__anon35af0bd60802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SimplifyMeshTool.cpp, строка 309 · function

```
double USimplifyMeshTool::MakeNewOperator::__anon35af0bd60802(const FDynamicMesh3& Mesh, int Vertex)
```

Лямбда AST · строки 309–323

```
308 Захват лямбды — [WeightMapAttributeLayerIndex, RelativeDensity = WeightMapProperties->RelativeDensity]
310 Если (Mesh.HasAttributes() && Mesh.Attributes()->GetWeightLayer(WeightMapAttributeLayerIndex))
312   Объявляет — const FDynamicMeshWeightAttribute* const AttributeLayer = Mesh.Attributes()->GetWeightLayer(WeightMapAttributeLayerIndex);
314   Объявляет — float WeightValue;
315   Вызывает AttributeLayer->GetValue(Vertex, &WeightValue)
316   Записывает в WeightValue значение FMath::Clamp(WeightValue, 0.0f, 1.0f)
319   Возвращает FMath::Pow(0.5, -2. * RelativeDensity * (double)WeightValue)
322 Возвращает 1.0
```

<a id="sym-669844"></a>

## USimplifyMeshTool::MakeNewOperator::__anon35af0bd60902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SimplifyMeshTool.cpp, строка 342 · function

```
double USimplifyMeshTool::MakeNewOperator::__anon35af0bd60902(int Vertex)
```

Лямбда AST · строки 342–349

```
340 Захват лямбды — [AttributeLayer = OriginalMesh->Attributes()->GetWeightLayer(WeightMapAttributeLayerIndex), RelativeDensity = WeightMapProperties->RelativeDensity]
343 Объявляет — float WeightValue;
344 Вызывает AttributeLayer->GetValue(Vertex, &WeightValue)
345 Записывает в WeightValue значение FMath::Clamp(WeightValue, 0.0f, 1.0f)
348 Возвращает FMath::Pow(0.5, RelativeDensity * WeightValue)
```

<a id="sym-669845"></a>

## USimplifyMeshTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SimplifyMeshTool.cpp, строка 358 · function

```
void USimplifyMeshTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 358–371

```
360 Если ( Property )
362   Если ( Property->GetFName() == GET_MEMBER_NAME_CHECKED(USimplifyMeshToolProperties, bShowGroupColors) )
364     Вызывает UpdateVisualization()
366   Иначе
368     Вызывает Preview->InvalidateResult()
```

<a id="sym-669846"></a>

## USimplifyMeshTool::UpdateVisualization

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SimplifyMeshTool.cpp, строка 373 · function

```
void USimplifyMeshTool::UpdateVisualization()
```

AST · строки 373–389

```
375 Если (SimplifyProperties->bShowGroupColors)
377   Записывает в Preview->OverrideMaterial значение ToolSetupUtil::GetVertexColorMaterial(GetToolManager())
378   Вызывает Preview->PreviewMesh->SetTriangleColorFunction([this](const FDynamicMesh3* Mesh, int TriangleID) { return LinearColors::SelectFColor(Mesh->GetTriangleGroup(TriangleID)); }, UPreviewMesh::ERenderUpdateMode::FastUpdate)
384 Иначе
386   Записывает в Preview->OverrideMaterial значение nullptr
387   Вызывает Preview->PreviewMesh->ClearTriangleColorFunction(UPreviewMesh::ERenderUpdateMode::FastUpdate)
```

<a id="sym-669847"></a>

## USimplifyMeshTool::UpdateVisualization::__anon35af0bd60a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SimplifyMeshTool.cpp, строка 379 · function

```
USimplifyMeshTool::UpdateVisualization::__anon35af0bd60a02(const FDynamicMesh3* Mesh, int TriangleID)
```

Лямбда AST · строки 379–381

```
378 Захват лямбды — [this]
380 Возвращает LinearColors::SelectFColor(Mesh->GetTriangleGroup(TriangleID))
```

<a id="sym-669848"></a>

## URefSkeletonPoser::FPoseChange::FPoseChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/RefSkeletonPoser.cpp, строка 14 · function

```
URefSkeletonPoser::FPoseChange::FPoseChange(URefSkeletonPoser * InPoser)
```

Границы Ctags · строки 14–18

```
16 Записывает в OldAdditiveTransforms значение InPoser->AdditiveTransforms
17 Записывает в NewAdditiveTransforms значение OldAdditiveTransforms
```

<a id="sym-669849"></a>

## URefSkeletonPoser::FPoseChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/RefSkeletonPoser.cpp, строка 20 · function

```
FString URefSkeletonPoser::FPoseChange::ToString() const
```

Границы Ctags · строки 20–23

```
22 Возвращает FString(TEXT("Pose Skeleton"))
```

<a id="sym-669850"></a>

## URefSkeletonPoser::FPoseChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/RefSkeletonPoser.cpp, строка 25 · function

```
void URefSkeletonPoser::FPoseChange::Apply(UObject * Object)
```

Границы Ctags · строки 25–32

```
27 Если (URefSkeletonPoser* Poser = Cast<URefSkeletonPoser>(Object))
29   Записывает в Poser->AdditiveTransforms значение NewAdditiveTransforms
30   Вызывает Poser->Invalidate()
```

<a id="sym-669851"></a>

## URefSkeletonPoser::FPoseChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/RefSkeletonPoser.cpp, строка 34 · function

```
void URefSkeletonPoser::FPoseChange::Revert(UObject * Object)
```

Границы Ctags · строки 34–41

```
36 Если (URefSkeletonPoser* Poser = CastChecked<URefSkeletonPoser>(Object))
38   Записывает в Poser->AdditiveTransforms значение OldAdditiveTransforms
39   Вызывает Poser->Invalidate()
```

<a id="sym-669852"></a>

## URefSkeletonPoser::FPoseChange::Close

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/RefSkeletonPoser.cpp, строка 43 · function

```
void URefSkeletonPoser::FPoseChange::Close(URefSkeletonPoser * InPoser)
```

Выполняет присваивание NewAdditiveTransforms из InPoser->AdditiveTransforms. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 43–46

```
45 Записывает в NewAdditiveTransforms значение InPoser->AdditiveTransforms
```

<a id="sym-669853"></a>

## URefSkeletonPoser::SetRefSkeleton

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/RefSkeletonPoser.cpp, строка 48 · function

```
void URefSkeletonPoser::SetRefSkeleton(const FReferenceSkeleton & InRefSkeleton)
```

AST · строки 48–58

```
50 Записывает в RefSkeleton значение InRefSkeleton
52 Записывает в Transforms значение RefSkeleton.GetRefBonePose()
53 Записывает в TransformCached значение TBitArray<>(false, RefSkeleton.GetNum())
55 Вызывает RefSkeleton.GetBoneAbsoluteTransforms(RefTransforms)
57 Вызывает AdditiveTransforms.Reset()
```

<a id="sym-669854"></a>

## URefSkeletonPoser::GetRefSkeleton

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/RefSkeletonPoser.cpp, строка 60 · function

```
const FReferenceSkeleton & URefSkeletonPoser::GetRefSkeleton() const
```

Границы Ctags · строки 60–63

```
62 Возвращает RefSkeleton
```

<a id="sym-669855"></a>

## URefSkeletonPoser::ModifyBoneAdditiveTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/RefSkeletonPoser.cpp, строка 65 · function

```
void URefSkeletonPoser::ModifyBoneAdditiveTransform(int32 BoneIndex,TFunctionRef<void (FTransform &)> InModifyFunc)
```

AST · строки 65–79

```
67 Объявляет — FTransform& TransformRef = AdditiveTransforms.FindOrAdd(BoneIndex);
69 Объявляет — FTransform NewTransform = TransformRef;
70 Вызывает InModifyFunc(NewTransform)
73 Если (!TransformRef.Equals(NewTransform))
75   Записывает в TransformRef значение NewTransform
76   Записывает в bPoseChanged значение true
78 Вызывает Invalidate(BoneIndex)
```

<a id="sym-669856"></a>

## URefSkeletonPoser::ClearBoneAdditiveTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/RefSkeletonPoser.cpp, строка 81 · function

```
void URefSkeletonPoser::ClearBoneAdditiveTransform(int32 BoneIndex)
```

AST · строки 81–89

```
83 Если (AdditiveTransforms.Contains(BoneIndex))
85   Вызывает AdditiveTransforms.Remove(BoneIndex)
86   Записывает в bPoseChanged значение true
87   Вызывает Invalidate(BoneIndex)
```

<a id="sym-669857"></a>

## URefSkeletonPoser::ClearAllBoneAdditiveTransforms

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/RefSkeletonPoser.cpp, строка 91 · function

```
void URefSkeletonPoser::ClearAllBoneAdditiveTransforms()
```

AST · строки 91–99

```
93 Если (!AdditiveTransforms.IsEmpty())
95   Вызывает AdditiveTransforms.Reset()
96   Записывает в bPoseChanged значение true
97   Вызывает Invalidate()
```

<a id="sym-669858"></a>

## URefSkeletonPoser::GetBoneAdditiveTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/RefSkeletonPoser.cpp, строка 101 · function

```
TOptional<FTransform> URefSkeletonPoser::GetBoneAdditiveTransform(int32 BoneIndex)
```

AST · строки 101–109

```
103 Если (FTransform* Transform = AdditiveTransforms.Find(BoneIndex))
105   Возвращает *Transform
108 Возвращает {}
```

<a id="sym-669859"></a>

## URefSkeletonPoser::GetComponentSpaceTransforms

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/RefSkeletonPoser.cpp, строка 111 · function

```
const TArray<FTransform> & URefSkeletonPoser::GetComponentSpaceTransforms()
```

Границы Ctags · строки 111–119

```
113 Цикл — for (int32 BoneIndex = 0; BoneIndex < RefSkeleton.GetNum(); ++BoneIndex)
115   Вызывает GetComponentSpaceTransform(BoneIndex)
118 Возвращает Transforms
```

<a id="sym-669860"></a>

## URefSkeletonPoser::GetComponentSpaceTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/RefSkeletonPoser.cpp, строка 121 · function

```
const FTransform & URefSkeletonPoser::GetComponentSpaceTransform(const uint32 Index)
```

Границы Ctags · строки 121–146

```
123 Если (!Transforms.IsValidIndex(Index))
125   Возвращает FTransform::Identity
128 Если (TransformCached[Index])
130   Возвращает Transforms[Index]
133 Если (FTransform* Transform = AdditiveTransforms.Find(Index))
135   Записывает в Transforms[Index] значение *Transform * Transforms[Index]
138 Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(Index);
139 Если (ParentIndex > INDEX_NONE)
141   Обновляет Transforms[Index] операцией *= с GetComponentSpaceTransform(ParentIndex)
144 Записывает в TransformCached[Index] значение true
145 Возвращает Transforms[Index]
```

<a id="sym-669861"></a>

## URefSkeletonPoser::Invalidate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/RefSkeletonPoser.cpp, строка 148 · function

```
void URefSkeletonPoser::Invalidate(const uint32 Index)
```

AST · строки 148–166

```
150 Если (!TransformCached.IsValidIndex(Index))
152   Записывает в Transforms значение RefSkeleton.GetRefBonePose()
153   Вызывает TransformCached.Init(false, Transforms.Num())
154   Завершает вызов без значения
157 Записывает в Transforms[Index] значение RefSkeleton.GetRefBonePose()[Index]
158 Записывает в TransformCached[Index] значение false
160 Объявляет — TArray<int32> Children;
160 Вызывает RefSkeleton.GetDirectChildBones(Index, Children)
162 Перебор — for (const int32 ChildIndex: Children)
164   Вызывает Invalidate(ChildIndex)
```

<a id="sym-669862"></a>

## URefSkeletonPoser::GetComponentSpaceTransformsRefPose

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/RefSkeletonPoser.cpp, строка 168 · function

```
const TArray<FTransform> & URefSkeletonPoser::GetComponentSpaceTransformsRefPose()
```

Границы Ctags · строки 168–171

```
170 Возвращает RefTransforms
```

<a id="sym-669863"></a>

## URefSkeletonPoser::BeginPoseChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/RefSkeletonPoser.cpp, строка 173 · function

```
void URefSkeletonPoser::BeginPoseChange()
```

AST · строки 173–178

```
175 Вызывает GEditor->BeginTransaction(LOCTEXT("ChangePose", "Change Pose"))
176 Вызывает ActivePoseChange.Reset(new FPoseChange(this))
177 Записывает в bPoseChanged значение false
```

<a id="sym-669864"></a>

## URefSkeletonPoser::EndPoseChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/RefSkeletonPoser.cpp, строка 180 · function

```
void URefSkeletonPoser::EndPoseChange()
```

AST · строки 180–189

```
182 Если (bPoseChanged)
184   Вызывает ActivePoseChange->Close(this)
185   Вызывает GUndo->StoreUndo(this, MoveTemp(ActivePoseChange))
187 Вызывает ActivePoseChange.Reset()
188 Вызывает GEditor->EndTransaction()
```

<a id="sym-669865"></a>

## URefSkeletonPoser::IsRecordingPoseChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/RefSkeletonPoser.cpp, строка 191 · function

```
bool URefSkeletonPoser::IsRecordingPoseChange()
```

Возвращает результат ActivePoseChange.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает ActivePoseChange.IsValid()
```

<a id="sym-669866"></a>

## ReferenceSkeletonTreeLocals::FSkeletonModifierChange::FSkeletonModifierChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 26 · function

```
ReferenceSkeletonTreeLocals::FSkeletonModifierChange::FSkeletonModifierChange(const USkeletonModifier * InModifier)
```

AST · строки 26–32

```
27 Инициализирует — : FCommandChange() , PreChangeSkeleton(InModifier->GetReferenceSkeleton()) , PreBoneTracker(InModifier->GetBoneIndexTracker()) , PostChangeSkeleton(InModifier->GetReferenceSkeleton()) , PostBoneTracker(InModifier->GetBoneIndexTracker())
32 Пустое тело функции.
```

<a id="sym-669867"></a>

## ReferenceSkeletonTreeLocals::FSkeletonModifierChange::StoreSkeleton

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 34 · function

```
void ReferenceSkeletonTreeLocals::FSkeletonModifierChange::StoreSkeleton(const USkeletonModifier * InModifier)
```

AST · строки 34–38

```
36 Записывает в PostChangeSkeleton значение InModifier->GetReferenceSkeleton()
37 Записывает в PostBoneTracker значение InModifier->GetBoneIndexTracker()
```

<a id="sym-669868"></a>

## ReferenceSkeletonTreeLocals::FSkeletonModifierChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 40 · function

```
void ReferenceSkeletonTreeLocals::FSkeletonModifierChange::Apply(UObject * Object)
```

AST · строки 40–44

```
42 Объявляет — USkeletonModifier* Modifier = CastChecked<USkeletonModifier>(Object);
43 Вызывает Modifier->ExternalUpdate(PostChangeSkeleton, PostBoneTracker)
```

<a id="sym-669869"></a>

## ReferenceSkeletonTreeLocals::FSkeletonModifierChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 46 · function

```
void ReferenceSkeletonTreeLocals::FSkeletonModifierChange::Revert(UObject * Object)
```

AST · строки 46–50

```
48 Объявляет — USkeletonModifier* Modifier = CastChecked<USkeletonModifier>(Object);
49 Вызывает Modifier->ExternalUpdate(PreChangeSkeleton, PreBoneTracker)
```

<a id="sym-669870"></a>

## ReferenceSkeletonTreeLocals::SReferenceSkeletonTreeView::StoreSparseItemInfos

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 58 · function

```
void ReferenceSkeletonTreeLocals::SReferenceSkeletonTreeView::StoreSparseItemInfos()
```

AST · строки 58–61

```
60 Записывает в CachedSparseItemInfos значение STreeView<TSharedPtr<FBoneElement>>::SparseItemInfos
```

<a id="sym-669871"></a>

## ReferenceSkeletonTreeLocals::SReferenceSkeletonTreeView::RestoreSparseItemInfos

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 64 · function

```
void ReferenceSkeletonTreeLocals::SReferenceSkeletonTreeView::RestoreSparseItemInfos(const TArray<TSharedPtr<FBoneElement>> TreeItems)
```

AST · строки 64–87

```
66 Цикл — for (auto It = STreeView<TSharedPtr<FBoneElement>>::SparseItemInfos.CreateIterator(); It; ++It)
68   Если (!TreeItems.Contains(It->Key))
70     Вызывает It.RemoveCurrent()
74 Цикл — for (auto It = CachedSparseItemInfos.CreateIterator(); It; ++It)
76   Объявляет — const TSharedPtr<FBoneElement>* TreeItemPtr = TreeItems.FindByPredicate( [It](const TSharedPtr<FBoneElement>& TreeItem) { return It->Key->BoneName == TreeItem->BoneName; });
82   Если (TreeItemPtr)
84     Вызывает STreeView<TSharedPtr<FBoneElement>>::SparseItemInfos.Add(*TreeItemPtr, It->Value)
```

<a id="sym-669872"></a>

## ReferenceSkeletonTreeLocals::SReferenceSkeletonTreeView::RestoreSparseItemInfos::__anond6f9f7c60102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 78 · function

```
ReferenceSkeletonTreeLocals::SReferenceSkeletonTreeView::RestoreSparseItemInfos::__anond6f9f7c60102(const TSharedPtr<FBoneElement>& TreeItem)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [It]
79 Возвращает It->Key->BoneName == TreeItem->BoneName
```

<a id="sym-669873"></a>

## FBoneElement::FBoneElement

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 95 · function

```
FBoneElement::FBoneElement(const FName & InBoneName,TWeakObjectPtr<USkeletonModifier> InModifier)
```

AST · строки 95–98

```
96 Инициализирует — : BoneName(InBoneName) , WeakModifier(InModifier)
98 Пустое тело функции.
```

<a id="sym-669874"></a>

## FBoneElement::RequestRename

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 100 · function

```
void FBoneElement::RequestRename(const ReferenceSkeletonTreeLocals::EBoneRenameType InRenameType) const
```

Передаёт управление OnRenameRequested.ExecuteIfBound с аргументами InRenameType. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает OnRenameRequested.ExecuteIfBound(InRenameType)
```

<a id="sym-669875"></a>

## SBoneItem::~SBoneItem

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 105 · function

```
SBoneItem::~SBoneItem()
```

AST · строки 105–111

```
107 Если (TSharedPtr<FBoneElement> BoneElement = WeakTreeElement.IsValid() ? WeakTreeElement.Pin() : nullptr)
109   Вызывает BoneElement->OnRenameRequested.Unbind()
```

<a id="sym-669876"></a>

## SBoneItem::Construct

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 113 · function

```
void SBoneItem::Construct(const FArguments & InArgs)
```

AST · строки 113–176

```
117 Записывает в WeakTreeElement значение InArgs._TreeElement
118 Записывает в WeakModifier значение InArgs._WeakModifier
119 Записывает в OnBoneElementNameCommitted значение InArgs._Delegates.OnBoneElementNameCommitted
121 Объявляет — const TSharedPtr<FBoneElement> TreeElement = WeakTreeElement.Pin();
123 Объявляет — const FSlateBrush* Brush = FAppStyle::Get().GetBrush("SkeletonTree.Bone");
125 Объявляет — TSharedPtr<SHorizontalBox> RowBox;
127 Операция — ChildSlot [ SAssignNew(RowBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0f, 2.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(Brush) .ColorAndOpacity_Static(&SBoneItem::GetTextColor, InArgs._IsSelected) ] ]
142 Операция — RowBox->AddSlot() .AutoWidth() .Padding(4, 0, 0, 0) .VAlign(VAlign_Center) [ SAssignNew(InlineWidget, SInlineEditableTextBlock) .Text(this, &SBoneItem::GetName) // .Font(TextFont) .IsReadOnly(InArgs._IsReadOnly) .ColorAndOpacity_Static(&SBoneItem::GetTextColor, InArgs._IsSelected) .MaximumLength(NAME_SIZE-1) .OnVerifyTextChanged(this, &SBoneItem::OnVerifyNameChanged) .OnTextCommitted(this, &SBoneItem::OnTextCommitted) .MultiLine(false) .OnEnterEditingMode(this, &SBoneItem::OnEnterEditingMode) .OnExitEditingMode(this, &SBoneItem::OnExitEditingMode) .ToolTipText_Lambda([this]() { if (bEditing) { return LOCTEXT("BoneItem_RenameTooltip", "use $name to add a prefix/suffix or /find/replace/ to replace a substring\n" " - \"spine_$name\" to add \"spine_\" as prefix.\n" " - \"$name_left\" to add \"_left\" as suffix.\n" " - \"/neck_/tail_/\" to replace \"neck_\" by \"tail_\".\n"); } return FText::GetEmpty(); }) ]
172 Если (InlineWidget)
174   Вызывает TreeElement->OnRenameRequested.BindRaw(this, &SBoneItem::HandleOnRenameRequested)
```

<a id="sym-669877"></a>

## SBoneItem::Construct::__anond6f9f7c60202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 159 · function

```
SBoneItem::Construct::__anond6f9f7c60202()
```

Лямбда AST · строки 159–169

```
158 Захват лямбды — [this]
160 Если (bEditing)
162   Возвращает LOCTEXT("BoneItem_RenameTooltip", "use $name to add a prefix/suffix or /find/replace/ to replace a substring\n" " - \"spine_$name\" to add \"spine_\" as prefix.\n" " - \"$name_left\" to add \"_left\" as suffix.\n" " - \"/neck_/tail_/\" to replace \"neck_\" by \"tail_\".\n")
168 Возвращает FText::GetEmpty()
```

<a id="sym-669878"></a>

## SBoneItem::GetTextColor

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 178 · function

```
FSlateColor SBoneItem::GetTextColor(FIsSelected InIsSelected)
```

AST · строки 178–187

```
180 Объявляет — const bool bIsSelected = InIsSelected.IsBound() ? InIsSelected.Execute() : false;
181 Если (bIsSelected)
183   Возвращает FAppStyle::Get().GetSlateColor("Colors.ForegroundInverted")
186 Возвращает FSlateColor::UseForeground()
```

<a id="sym-669879"></a>

## SBoneItem::HandleOnRenameRequested

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 189 · function

```
void SBoneItem::HandleOnRenameRequested(const ReferenceSkeletonTreeLocals::EBoneRenameType InRenameType)
```

AST · строки 189–196

```
191 Записывает в OptRenameType значение InRenameType
192 Если (InlineWidget)
194   Вызывает InlineWidget->EnterEditingMode()
```

<a id="sym-669880"></a>

## SBoneItem::OnVerifyNameChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 198 · function

```
bool SBoneItem::OnVerifyNameChanged(const FText & InText,FText & OutErrorMessage) const
```

AST · строки 198–220

```
200 Если (!WeakModifier.IsValid())
202   Возвращает false
205 Объявляет — const TSharedPtr<FBoneElement> BoneElementPtr = WeakTreeElement.Pin();
206 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = WeakModifier->GetReferenceSkeleton();
208 Объявляет — const FName NewName = FName(InText.ToString());
209 Объявляет — int32 BoneIndex = ReferenceSkeleton.FindRawBoneIndex(NewName);
210 Если (BoneIndex != INDEX_NONE)
213   Если (!ReferenceSkeleton.GetBoneName(BoneIndex).IsEqual(NewName, ENameCase::CaseSensitive))
215     Записывает в BoneIndex значение INDEX_NONE
219 Возвращает BoneIndex == INDEX_NONE
```

<a id="sym-669881"></a>

## SBoneItem::OnTextCommitted

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 222 · function

```
void SBoneItem::OnTextCommitted(const FText & Text,ETextCommit::Type TextCommitType)
```

AST · строки 222–228

```
224 Если (WeakTreeElement.IsValid())
226   Вызывает OnBoneElementNameCommitted.ExecuteIfBound(Text, TextCommitType, WeakTreeElement.Pin().ToSharedRef())
```

<a id="sym-669882"></a>

## SBoneItem::OnEnterEditingMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 230 · function

```
void SBoneItem::OnEnterEditingMode()
```

Выполняет присваивание bEditing из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 230–233

```
232 Записывает в bEditing значение true
```

<a id="sym-669883"></a>

## SBoneItem::OnExitEditingMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 235 · function

```
void SBoneItem::OnExitEditingMode()
```

AST · строки 235–239

```
237 Записывает в bEditing значение false
238 Вызывает OptRenameType.Reset()
```

<a id="sym-669884"></a>

## SBoneItem::GetName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 241 · function

```
FText SBoneItem::GetName() const
```

AST · строки 241–264

```
243 Объявляет — TSharedPtr<FBoneElement> BoneElement = WeakTreeElement.IsValid() ? WeakTreeElement.Pin() : nullptr;
244 Вызывает ensure(BoneElement)
246 Если (bEditing && OptRenameType)
248   Выбор ветви — switch (*OptRenameType)
250     Ветка ReferenceSkeletonTreeLocals::EBoneRenameType::Rename
251       Возвращает FText::FromName(BoneElement->BoneName)
252     Ветка ReferenceSkeletonTreeLocals::EBoneRenameType::SearchAndReplace
253       Возвращает FText::FromString(TEXT("/to_search/to_replace/"))
254     Ветка ReferenceSkeletonTreeLocals::EBoneRenameType::AddPrefix
255       Возвращает FText::FromString(TEXT("prefix_$name"))
256     Ветка ReferenceSkeletonTreeLocals::EBoneRenameType::AddSuffix
257       Возвращает FText::FromString(TEXT("$name_suffix"))
258     Ветка default
259       Возвращает FText::FromName(BoneElement->BoneName)
263 Возвращает FText::FromName(WeakTreeElement.Pin()->BoneName)
```

<a id="sym-669885"></a>

## SReferenceSkeletonRow::Construct

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 266 · function

```
void SReferenceSkeletonRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 266–280

```
268 Записывает в WeakTreeElement значение InArgs._TreeElement
269 Записывает в WeakModifier значение InArgs._WeakModifier
270 Записывает в Delegates значение InArgs._Delegates
271 Записывает в bIsReadOnly значение InArgs._IsReadOnly
273 Объявляет — const FSuperRowType::FArguments Args = FSuperRowType::FArguments() .OnDragDetected(InArgs._Delegates.OnDragDetected) .OnCanAcceptDrop(InArgs._Delegates.OnCanAcceptDrop) .OnAcceptDrop(InArgs._Delegates.OnAcceptDrop) .Style( FAppStyle::Get(), "TableView.AlternatingRow" );
279 Вызывает SMultiColumnTableRow::Construct(Args , InOwnerTable)
```

<a id="sym-669886"></a>

## SReferenceSkeletonRow::GenerateWidgetForColumn

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 282 · function

```
TSharedRef<SWidget> SReferenceSkeletonRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 282–314

```
284 Объявляет — TSharedRef<SHorizontalBox> Widget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew( SExpanderArrow, SharedThis(this) ) .ShouldDrawWires(true) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBoneItem) .WeakModifier(WeakModifier) .TreeElement(WeakTreeElement) .Delegates(Delegates) .IsSelected(this, &SReferenceSkeletonRow::IsSelected) .IsReadOnly(bIsReadOnly) ];
304 Если (Delegates.OnGetRowWidget.IsBound())
306   Операция — Widget->InsertSlot(0) .AutoWidth() [ Delegates.OnGetRowWidget.Execute(WeakTreeElement.Pin()->BoneName) ]
313 Возвращает Widget
```

<a id="sym-669887"></a>

## FBoneItemDragDropOp::New

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 316 · function

```
TSharedRef<FBoneItemDragDropOp> FBoneItemDragDropOp::New(TArrayView<const TSharedPtr<FBoneElement>> InElements)
```

AST · строки 316–331

```
318 Объявляет — TSharedRef<FBoneItemDragDropOp> Operation = MakeShared<FBoneItemDragDropOp>();
320 Перебор — for (const TSharedPtr<FBoneElement>& BoneElement: InElements)
322   Объявляет — const bool bContainsParent = InElements.Contains(BoneElement->Parent);
323   Если (!bContainsParent)
325     Вызывает Operation->Elements.Add(BoneElement)
329 Вызывает Operation->Construct()
330 Возвращает Operation
```

<a id="sym-669888"></a>

## FBoneItemDragDropOp::GetDefaultDecorator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 333 · function

```
TSharedPtr<SWidget> FBoneItemDragDropOp::GetDefaultDecorator() const
```

AST · строки 333–345

```
335 Возвращает SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(STextBlock) .Text_Lambda([this]() { return !Elements.IsEmpty() && Elements[0].IsValid() ? FText::FromName(Elements[0].Pin()->BoneName) : FText::GetEmpty(); }) ]
```

<a id="sym-669889"></a>

## FBoneItemDragDropOp::GetDefaultDecorator::__anond6f9f7c60302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 341 · function

```
FBoneItemDragDropOp::GetDefaultDecorator::__anond6f9f7c60302()
```

Лямбда AST · строки 341–343

```
340 Захват лямбды — [this]
342 Возвращает !Elements.IsEmpty() && Elements[0].IsValid() ? FText::FromName(Elements[0].Pin()->BoneName) : FText::GetEmpty()
```

<a id="sym-669890"></a>

## SReferenceSkeletonTree::SReferenceSkeletonTree

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 347 · function

```
SReferenceSkeletonTree::SReferenceSkeletonTree()
```

AST · строки 347–348

```
348 Пустое тело функции.
```

<a id="sym-669891"></a>

## SReferenceSkeletonTree::~SReferenceSkeletonTree

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 350 · function

```
SReferenceSkeletonTree::~SReferenceSkeletonTree()
```

AST · строки 350–356

```
352 Если (GEditor != nullptr)
354   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-669892"></a>

## SReferenceSkeletonTree::Construct

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 358 · function

```
void SReferenceSkeletonTree::Construct(const FArguments & InArgs)
```

AST · строки 358–457

```
360 Вызывает checkf(InArgs._Modifier.IsValid(), TEXT("Modifier is a required argument for SReferenceSkeletonTree"))
361 Записывает в Modifier значение InArgs._Modifier
362 Записывает в bIsReadOnly значение Modifier->IsReadOnly()
364 Записывает в Delegates значение InArgs._Delegates
365 Записывает в Delegates.OnCanAcceptDrop значение !Delegates.OnCanAcceptDrop.IsBound() ? FOnRefSkeletonTreeCanAcceptDrop::CreateSP(this, &SReferenceSkeletonTree::OnCanAcceptDrop) : Delegates.OnCanAcceptDrop
366 Записывает в Delegates.OnAcceptDrop значение !Delegates.OnAcceptDrop.IsBound() ? FOnRefSkeletonTreeAcceptDrop::CreateSP(this, &SReferenceSkeletonTree::OnAcceptDrop) : Delegates.OnAcceptDrop
367 Записывает в Delegates.OnDragDetected значение !Delegates.OnDragDetected.IsBound() ? FOnDragDetected::CreateSP(this, &SReferenceSkeletonTree::OnDragDetected) : Delegates.OnDragDetected
368 Записывает в Delegates.OnBoneRenamed значение !Delegates.OnBoneRenamed.IsBound() ? FOnBoneRenamed::CreateSP(this, &SReferenceSkeletonTree::OnBoneRenamed) : Delegates.OnBoneRenamed
369 Если (!Delegates.OnBoneElementNameCommitted.IsBound())
371   Записывает в Delegates.OnBoneElementNameCommitted значение FRefSkeletonTreeDelegates::FOnBoneElementNameCommitted::CreateSP(this, &SReferenceSkeletonTree::OnBoneElementNameCommitted)
374 Записывает в CommandList значение MakeShared<FUICommandList>()
375 Вызывает BindCommands()
378 Записывает в TextFilter значение MakeShareable(new FTextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::BasicString))
381 Операция — ChildSlot [ SNew( SOverlay ) +SOverlay::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.f, 2.f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(6.f, 0.0)) [ SNew(SPositiveActionButton) .OnGetMenuContent(this, &SReferenceSkeletonTree::CreateAddNewMenu) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Visibility(this, &SReferenceSkeletonTree::GetAddNewButtonVisibility) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSearchBox) .SelectAllTextWhenFocused(true) .OnTextChanged( this, &SReferenceSkeletonTree::OnFilterTextChanged ) .HintText(LOCTEXT( "SearchBoxHint", "Search Reference Skeleton Tree...")) ] ] +SVerticalBox::Slot() .Padding(0.0f, 0.0f) [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("SCSEditor.TreePanel")) [ SAssignNew(TreeView, SReferenceSkeletonTreeView) .TreeItemsSource(&RootElements) .SelectionMode(ESelectionMode::Multi) .AllowInvisibleItemSelection(true) .OnGenerateRow_Lambda( [this]( TSharedPtr<FBoneElement> InItem, const TSharedRef<STableViewBase>& OwnerTable) -> TSharedRef<ITableRow> { return SNew(SReferenceSkeletonRow, OwnerTable) .WeakModifier(Modifier) .TreeElement(InItem) .Delegates(Delegates) .IsReadOnly(bIsReadOnly); }) .OnGetChildren(this, &SReferenceSkeletonTree::HandleGetChildrenForTree) .OnSelectionChanged(this, &SReferenceSkeletonTree::OnSelectionChanged) .OnContextMenuOpening(this, &SReferenceSkeletonTree::CreateContextMenu) .OnMouseButtonDoubleClick(this, &SReferenceSkeletonTree::OnItemDoubleClicked) .OnSetExpansionRecursive(this, &SReferenceSkeletonTree::OnSetExpansionRecursive) .HighlightParentNodesForSelection(true) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Name") .ShouldGenerateWidget(true) .DefaultLabel(LOCTEXT("BoneNameLabel", "Name")) .FillWidth(0.5f) ) ] ] ] ]
453 Объявляет — static constexpr bool IsInitialSetup = true;
454 Вызывает RefreshTreeView(IsInitialSetup)
456 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-669893"></a>

## SReferenceSkeletonTree::Construct::__anond6f9f7c60402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 427 · function

```
TSharedRef<ITableRow> SReferenceSkeletonTree::Construct::__anond6f9f7c60402( TSharedPtr<FBoneElement> InItem, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 427–433

```
424 Захват лямбды — [this]
428 Возвращает SNew(SReferenceSkeletonRow, OwnerTable) .WeakModifier(Modifier) .TreeElement(InItem) .Delegates(Delegates) .IsReadOnly(bIsReadOnly)
```

<a id="sym-669894"></a>

## SReferenceSkeletonTree::PostUndo

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 459 · function

```
void SReferenceSkeletonTree::PostUndo(bool bSuccess)
```

Передаёт управление RefreshTreeView с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 459–462

```
461 Вызывает RefreshTreeView(true)
```

<a id="sym-669895"></a>

## SReferenceSkeletonTree::PostRedo

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 464 · function

```
void SReferenceSkeletonTree::PostRedo(bool bSuccess)
```

Передаёт управление RefreshTreeView с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 464–467

```
466 Вызывает RefreshTreeView(true)
```

<a id="sym-669896"></a>

## SReferenceSkeletonTree::AddItemToSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 469 · function

```
void SReferenceSkeletonTree::AddItemToSelection(const TSharedPtr<FBoneElement> & InItem)
```

AST · строки 469–473

```
471 Вызывает TreeView->SetItemSelection(InItem, true, ESelectInfo::Direct)
472 Вызывает TreeView->RequestScrollIntoView(InItem)
```

<a id="sym-669897"></a>

## SReferenceSkeletonTree::RemoveItemFromSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 475 · function

```
void SReferenceSkeletonTree::RemoveItemFromSelection(const TSharedPtr<FBoneElement> & InItem)
```

Передаёт управление TreeView->SetItemSelection с аргументами InItem, false, ESelectInfo::Direct. Сам вызов записан как отдельная инструкция.

AST · строки 475–478

```
477 Вызывает TreeView->SetItemSelection(InItem, false, ESelectInfo::Direct)
```

<a id="sym-669898"></a>

## SReferenceSkeletonTree::ReplaceItemInSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 480 · function

```
void SReferenceSkeletonTree::ReplaceItemInSelection(const FText & InOldName,const FText & InNewName)
```

AST · строки 480–498

```
482 Объявляет — const FName OldName(*InOldName.ToString());
483 Объявляет — const FName NewName(*InNewName.ToString());
485 Перебор — for (const TSharedPtr<FBoneElement>& Item : AllElements)
488   Если (Item->BoneName.IsEqual(OldName))
490     Вызывает TreeView->SetItemSelection(Item, false, ESelectInfo::Direct)
493   Если (Item->BoneName.IsEqual(NewName))
495     Вызывает TreeView->SetItemSelection(Item, true, ESelectInfo::Direct)
```

<a id="sym-669899"></a>

## SReferenceSkeletonTree::GetSelectedItems

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 500 · function

```
TArray<TSharedPtr<FBoneElement>> SReferenceSkeletonTree::GetSelectedItems() const
```

Возвращает результат TreeView->GetSelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–503

```
502 Возвращает TreeView->GetSelectedItems()
```

<a id="sym-669900"></a>

## SReferenceSkeletonTree::HasSelectedItems

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 505 · function

```
bool SReferenceSkeletonTree::HasSelectedItems() const
```

AST · строки 505–508

```
507 Возвращает TreeView->GetNumItemsSelected() > 0
```

<a id="sym-669901"></a>

## SReferenceSkeletonTree::BindCommands

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 510 · function

```
void SReferenceSkeletonTree::BindCommands()
```

AST · строки 510–567

```
512 Если (!bIsReadOnly)
514   Объявляет — const FSkeletonEditingToolCommands& Commands = FSkeletonEditingToolCommands::Get();
516   Вызывает CommandList->MapAction(Commands.NewBone, FExecuteAction::CreateSP(this, &SReferenceSkeletonTree::HandleNewBone), FCanExecuteAction::CreateSP(this, &SReferenceSkeletonTree::CanAddNewBone))
520   Вызывает CommandList->MapAction(Commands.RemoveBone, FExecuteAction::CreateSP(this, &SReferenceSkeletonTree::HandleDeleteBone), FCanExecuteAction::CreateSP(this, &SReferenceSkeletonTree::CanDeleteBone))
524   Вызывает CommandList->MapAction(Commands.RenameBone, FExecuteAction::CreateSP(this, &SReferenceSkeletonTree::HandleRenameBone, ReferenceSkeletonTreeLocals::EBoneRenameType::Rename), FCanExecuteAction::CreateSP(this, &SReferenceSkeletonTree::CanRenameBone))
528   Вызывает CommandList->MapAction(Commands.SearchAndReplace, FExecuteAction::CreateSP(this, &SReferenceSkeletonTree::HandleRenameBone, ReferenceSkeletonTreeLocals::EBoneRenameType::SearchAndReplace), FCanExecuteAction::CreateSP(this, &SReferenceSkeletonTree::CanRenameBone))
532   Вызывает CommandList->MapAction(Commands.AddPrefix, FExecuteAction::CreateSP(this, &SReferenceSkeletonTree::HandleRenameBone, ReferenceSkeletonTreeLocals::EBoneRenameType::AddPrefix), FCanExecuteAction::CreateSP(this, &SReferenceSkeletonTree::CanRenameBone))
536   Вызывает CommandList->MapAction(Commands.AddSuffix, FExecuteAction::CreateSP(this, &SReferenceSkeletonTree::HandleRenameBone, ReferenceSkeletonTreeLocals::EBoneRenameType::AddSuffix), FCanExecuteAction::CreateSP(this, &SReferenceSkeletonTree::CanRenameBone))
540   Вызывает CommandList->MapAction(Commands.UnParentBone, FExecuteAction::CreateSP(this, &SReferenceSkeletonTree::HandleUnParentBone), FCanExecuteAction::CreateSP(this, &SReferenceSkeletonTree::CanUnParentBone))
544   Вызывает CommandList->MapAction(Commands.CopyBones, FExecuteAction::CreateSP(this, &SReferenceSkeletonTree::HandleCopyBones), FCanExecuteAction::CreateSP(this, &SReferenceSkeletonTree::CanCopyBones))
548   Объявляет — constexpr bool bPasteUsingGlobalTransforms = true;
549   Вызывает CommandList->MapAction(Commands.PasteBonesLocal, FExecuteAction::CreateSP(this, &SReferenceSkeletonTree::HandlePasteBones, !bPasteUsingGlobalTransforms), FCanExecuteAction::CreateSP(this, &SReferenceSkeletonTree::CanPasteBones))
553   Вызывает CommandList->MapAction(Commands.PasteBonesGlobal, FExecuteAction::CreateSP(this, &SReferenceSkeletonTree::HandlePasteBones, bPasteUsingGlobalTransforms), FCanExecuteAction::CreateSP(this, &SReferenceSkeletonTree::CanPasteBones))
557   Вызывает CommandList->MapAction(Commands.DuplicateBones, FExecuteAction::CreateSP(this, &SReferenceSkeletonTree::HandleDuplicateBones), FCanExecuteAction::CreateSP(this, &SReferenceSkeletonTree::CanDuplicateBones))
563 Если (Delegates.OnExtendCommandList.IsBound())
565   Вызывает Delegates.OnExtendCommandList.Execute(CommandList)
```

<a id="sym-669902"></a>

## SReferenceSkeletonTree::HandleNewBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 569 · function

```
void SReferenceSkeletonTree::HandleNewBone()
```

AST · строки 569–599

```
571 Если (!Modifier.IsValid())
573   Завершает вызов без значения
576 Вызывает BeginChange()
578 Объявляет — TArray<FName> BoneNames;
579 Вызывает GetSelectedBoneNames(BoneNames)
581 Объявляет — const FName ParentName = BoneNames.IsEmpty() ? NAME_None : BoneNames[0];
583 Объявляет — static const FName DefaultName("joint");
584 Объявляет — const FName BoneName = Modifier->GetUniqueName(DefaultName);
585 Объявляет — const bool bAdded = Modifier->AddBone(BoneName, ParentName, FTransform::Identity);
586 Если (bAdded)
588   Вызывает RefreshTreeView(true)
589   Если (Notifier.IsValid())
591     Вызывает Notifier->Notify( {BoneName}, ESkeletalMeshNotifyType::BonesAdded)
593   Вызывает EndChange()
595 Иначе
597   Вызывает CancelChange()
```

<a id="sym-669903"></a>

## SReferenceSkeletonTree::CanAddNewBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 601 · function

```
bool SReferenceSkeletonTree::CanAddNewBone() const
```

AST · строки 601–609

```
603 Если (bIsReadOnly)
605   Возвращает false
608 Возвращает true
```

<a id="sym-669904"></a>

## SReferenceSkeletonTree::HandleDeleteBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 611 · function

```
void SReferenceSkeletonTree::HandleDeleteBone()
```

AST · строки 611–637

```
613 Если (!Modifier.IsValid())
615   Завершает вызов без значения
618 Вызывает BeginChange()
620 Объявляет — TArray<FName> BoneNames;
621 Вызывает GetSelectedBoneNames(BoneNames)
623 Объявляет — const bool bRemoved = Modifier->RemoveBones(BoneNames, true);
624 Если (bRemoved)
626   Вызывает RefreshTreeView(true)
627   Если (Notifier.IsValid())
629     Вызывает Notifier->Notify(BoneNames, ESkeletalMeshNotifyType::BonesRemoved)
631   Вызывает EndChange()
633 Иначе
635   Вызывает CancelChange()
```

<a id="sym-669905"></a>

## SReferenceSkeletonTree::CanDeleteBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 639 · function

```
bool SReferenceSkeletonTree::CanDeleteBone() const
```

AST · строки 639–647

```
641 Если (bIsReadOnly)
643   Возвращает false
646 Возвращает HasSelectedItems()
```

<a id="sym-669906"></a>

## SReferenceSkeletonTree::HandleUnParentBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 649 · function

```
void SReferenceSkeletonTree::HandleUnParentBone()
```

AST · строки 649–677

```
651 Если (!Modifier.IsValid())
653   Завершает вызов без значения
656 Вызывает BeginChange()
658 Объявляет — TArray<FName> BoneNames;
659 Вызывает GetSelectedBoneNames(BoneNames)
661 Объявляет — static const TArray<FName> Dummy;
662 Объявляет — const bool bUnParented = Modifier->ParentBones(BoneNames, Dummy);
663 Если (bUnParented)
665   Вызывает RefreshTreeView(true)
666   Вызывает SelectItemFromNames(BoneNames)
667   Если (Notifier.IsValid())
669     Вызывает Notifier->Notify(BoneNames, ESkeletalMeshNotifyType::HierarchyChanged)
671   Вызывает EndChange()
673 Иначе
675   Вызывает CancelChange()
```

<a id="sym-669907"></a>

## SReferenceSkeletonTree::CanUnParentBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 679 · function

```
bool SReferenceSkeletonTree::CanUnParentBone() const
```

AST · строки 679–687

```
681 Если (bIsReadOnly)
683   Возвращает false
686 Возвращает HasSelectedItems()
```

<a id="sym-669908"></a>

## SReferenceSkeletonTree::HandleCopyBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 689 · function

```
void SReferenceSkeletonTree::HandleCopyBones() const
```

AST · строки 689–703

```
691 Если (!ensure(Modifier.IsValid()))
693   Завершает вызов без значения
696 Объявляет — TArray<FName> SelectedBones;
697 Вызывает GetSelectedBoneNames(SelectedBones)
699 Если (!SelectedBones.IsEmpty())
701   Вызывает SkeletonClipboard::CopyBonesToClipboard(*Modifier.Get(), SelectedBones)
```

<a id="sym-669909"></a>

## SReferenceSkeletonTree::CanCopyBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 705 · function

```
bool SReferenceSkeletonTree::CanCopyBones() const
```

AST · строки 705–713

```
707 Если (bIsReadOnly)
709   Возвращает false
712 Возвращает Modifier.IsValid() && HasSelectedItems()
```

<a id="sym-669910"></a>

## SReferenceSkeletonTree::HandlePasteBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 715 · function

```
void SReferenceSkeletonTree::HandlePasteBones(const bool bUsingGlobalTransforms)
```

AST · строки 715–748

```
717 Если (!ensure(Modifier.IsValid()))
719   Завершает вызов без значения
722 Объявляет — TArray<FName> BoneNames;
723 Вызывает GetSelectedBoneNames(BoneNames)
725 Объявляет — const FName DefaultParent = BoneNames.IsEmpty() ? NAME_None : BoneNames[0];
727 Вызывает BeginChange()
729 Объявляет — const TArray<FName> NewBones = SkeletonClipboard::PasteBonesFromClipboard(*Modifier.Get(), DefaultParent, bUsingGlobalTransforms);
730 Если (NewBones.IsEmpty())
732   Вызывает CancelChange()
733   Завершает вызов без значения
736 Объявляет — static constexpr bool bRebuildAll = true;
737 Вызывает RefreshTreeView(bRebuildAll)
738 Объявляет — static constexpr bool bFrameSelection = true;
739 Вызывает SelectItemFromNames(NewBones, bFrameSelection)
741 Если (Notifier.IsValid())
743   Вызывает Notifier->Notify(NewBones, ESkeletalMeshNotifyType::HierarchyChanged)
744   Вызывает Notifier->Notify(NewBones, ESkeletalMeshNotifyType::BonesSelected)
747 Вызывает EndChange()
```

<a id="sym-669911"></a>

## SReferenceSkeletonTree::CanPasteBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 750 · function

```
bool SReferenceSkeletonTree::CanPasteBones() const
```

AST · строки 750–758

```
752 Если (bIsReadOnly)
754   Возвращает false
757 Возвращает Modifier.IsValid() && SkeletonClipboard::IsBoneClipboardValid()
```

<a id="sym-669912"></a>

## SReferenceSkeletonTree::HandleDuplicateBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 760 · function

```
void SReferenceSkeletonTree::HandleDuplicateBones()
```

AST · строки 760–792

```
762 Если (!ensure(Modifier.IsValid()))
764   Завершает вызов без значения
767 Вызывает BeginChange()
769 Объявляет — TArray<FName> SelectedBones;
770 Вызывает GetSelectedBoneNames(SelectedBones)
772 Объявляет — constexpr bool bUsingGlobalTransforms = false;
773 Объявляет — const TArray<FName> NewBones = SkeletonClipboard::ClipboardDuplicateBones(*Modifier.Get(), SelectedBones);
774 Если (NewBones.IsEmpty())
776   Вызывает CancelChange()
777   Завершает вызов без значения
780 Объявляет — static constexpr bool bRebuildAll = true;
781 Вызывает RefreshTreeView(bRebuildAll)
782 Объявляет — static constexpr bool bFrameSelection = true;
783 Вызывает SelectItemFromNames(NewBones, bFrameSelection)
785 Если (Notifier.IsValid())
787   Вызывает Notifier->Notify(NewBones, ESkeletalMeshNotifyType::HierarchyChanged)
788   Вызывает Notifier->Notify(NewBones, ESkeletalMeshNotifyType::BonesSelected)
791 Вызывает EndChange()
```

<a id="sym-669913"></a>

## SReferenceSkeletonTree::CanDuplicateBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 794 · function

```
bool SReferenceSkeletonTree::CanDuplicateBones() const
```

Возвращает результат CanCopyBones без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 794–797

```
796 Возвращает CanCopyBones()
```

<a id="sym-669914"></a>

## SReferenceSkeletonTree::GetSelectedBoneNames

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 799 · function

```
void SReferenceSkeletonTree::GetSelectedBoneNames(TArray<FName> & OutSelectedBoneNames) const
```

AST · строки 799–809

```
801 Вызывает OutSelectedBoneNames.Reset()
802 Объявляет — const TArray<TSharedPtr<FBoneElement>> BoneElements = TreeView->GetSelectedItems();
803 Вызывает OutSelectedBoneNames.Reserve(BoneElements.Num())
805 Вызывает Algo::Transform(BoneElements, OutSelectedBoneNames, [](const TSharedPtr<FBoneElement>& BoneElement) { return BoneElement->BoneName; })
```

<a id="sym-669915"></a>

## SReferenceSkeletonTree::GetSelectedBoneNames::__anond6f9f7c60502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 806 · function

```
SReferenceSkeletonTree::GetSelectedBoneNames::__anond6f9f7c60502(const TSharedPtr<FBoneElement>& BoneElement)
```

Лямбда AST · строки 806–808

```
805 Захват лямбды — []
807 Возвращает BoneElement->BoneName
```

<a id="sym-669916"></a>

## SReferenceSkeletonTree::SelectItemFromNames

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 811 · function

```
void SReferenceSkeletonTree::SelectItemFromNames(const TArray<FName> & InBoneNames,bool bFrameSelection)
```

AST · строки 811–824

```
813 Перебор — for (const TSharedPtr<FBoneElement>& Item : AllElements)
815   Объявляет — const bool bSelect = InBoneNames.Contains(Item->BoneName);
816   Вызывает TreeView->SetItemSelection(Item, bSelect, ESelectInfo::Direct)
818   Если (bFrameSelection && bSelect)
820     Вызывает TreeView->RequestScrollIntoView(Item)
821     Записывает в bFrameSelection значение false
```

<a id="sym-669917"></a>

## SReferenceSkeletonTree::GetNotifier

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 826 · function

```
TSharedPtr<ISkeletalMeshNotifier> SReferenceSkeletonTree::GetNotifier()
```

AST · строки 826–834

```
828 Если (!Notifier)
830   Записывает в Notifier значение MakeShared<FReferenceSkeletonWidgetNotifier>(SharedThis(this))
833 Возвращает Notifier
```

<a id="sym-669918"></a>

## SReferenceSkeletonTree::HandleRenameBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 836 · function

```
void SReferenceSkeletonTree::HandleRenameBone(const ReferenceSkeletonTreeLocals::EBoneRenameType InRenameType) const
```

AST · строки 836–844

```
838 Объявляет — TArray<TSharedPtr<FBoneElement>> BoneElements = TreeView->GetSelectedItems();
839 Если (BoneElements.IsEmpty())
841   Завершает вызов без значения
843 Вызывает BoneElements[0]->RequestRename(InRenameType)
```

<a id="sym-669919"></a>

## SReferenceSkeletonTree::CanRenameBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 846 · function

```
bool SReferenceSkeletonTree::CanRenameBone() const
```

AST · строки 846–854

```
848 Если (bIsReadOnly)
850   Возвращает false
853 Возвращает HasSelectedItems()
```

<a id="sym-669920"></a>

## SReferenceSkeletonTree::OnBoneRenamed

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 856 · function

```
void SReferenceSkeletonTree::OnBoneRenamed(const FName InOldName,const FName InNewName) const
```

AST · строки 856–867

```
858 Если (!Modifier.IsValid())
860   Завершает вызов без значения
863 Если (Notifier.IsValid())
865   Вызывает Notifier->Notify( {InNewName}, ESkeletalMeshNotifyType::BonesRenamed)
```

<a id="sym-669921"></a>

## SReferenceSkeletonTree::OnBoneElementNameCommitted

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 869 · function

```
void SReferenceSkeletonTree::OnBoneElementNameCommitted(const FText & InText,ETextCommit::Type InCommitType,TSharedRef<FBoneElement> BoneElement)
```

AST · строки 869–1004

```
871 Если (InCommitType == ETextCommit::OnCleared)
873   Завершает вызов без значения
876 Объявляет — TArray<FName> BoneNames;
877 Вызывает GetSelectedBoneNames(BoneNames)
881 Если (!BoneNames.Contains(BoneElement->BoneName))
883   Записывает в BoneNames значение { BoneElement->BoneName }
886 Объявляет — static const FString NamePattern(TEXT("$name"));
887 Объявляет — static constexpr TCHAR Slash(TEXT('/'));
889 Объявляет — const FString NameStr = InText.ToString();
890 Объявляет — const FName NewName = FName(NameStr);
893 Если (BoneNames.IsEmpty() || NewName == NAME_None || NameStr == NamePattern)
895   Завершает вызов без значения
899 Если (BoneNames[0].IsEqual(NewName, ENameCase::CaseSensitive))
901   Завершает вызов без значения
905 Объявляет — const bool bAddPrefixSuffix = NameStr.Contains(NamePattern);
908 Объявляет — int32 SlashIndex[3] = { INDEX_NONE, INDEX_NONE, INDEX_NONE };
909 Цикл — for (int32 CharIndex = 0, NumSlash = 0; NumSlash < 3 && CharIndex < NameStr.Len(); ++CharIndex)
911   Если (NameStr[CharIndex] == Slash)
913     Записывает в SlashIndex[NumSlash++] значение CharIndex
917 Объявляет — const bool bFindReplace = SlashIndex[0] == 0 && SlashIndex[2] == NameStr.Len()-1 && // starts and ends with / SlashIndex[0] != SlashIndex[1] && SlashIndex[0] != SlashIndex[2];
921 Если (bFindReplace)
923   Если (bAddPrefixSuffix || (SlashIndex[1] - SlashIndex[0]) < 2)
926     Завершает вызов без значения
930 Объявляет — TArray<int32> BoneIndices;
931 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = Modifier->GetReferenceSkeleton();
932 Вызывает Algo::Transform(BoneNames, BoneIndices, [&](const FName& BoneName) { return ReferenceSkeleton.FindRawBoneIndex(BoneName); })
937 Объявляет — TArray<FName> NewNames;
939 Если (bFindReplace)
941   Объявляет — const FString Find = FString::ConstructFromPtrSize(&NameStr[SlashIndex[0]+1], SlashIndex[1]-SlashIndex[0]-1);
942   Объявляет — const FString Replace = FString::ConstructFromPtrSize(&NameStr[SlashIndex[1]+1], SlashIndex[2]-SlashIndex[1]-1);
944   Вызывает NewNames.Reserve(BoneNames.Num())
945   Цикл — for (int32 Index = 0; Index < BoneNames.Num(); Index++)
947     Объявляет — FString NewBoneNameStr = BoneNames[Index].ToString().Replace(*Find, *Replace, ESearchCase::CaseSensitive);
948     Вызывает NewNames.Add(*NewBoneNameStr)
951 Иначе
953   Объявляет — FString Prefix, Suffix;
954   Если (bAddPrefixSuffix && NameStr.Split(NamePattern, &Prefix, &Suffix))
956     Вызывает NewNames.Reserve(BoneNames.Num())
957     Цикл — for (int32 Index = 0; Index < BoneNames.Num(); Index++)
959       Объявляет — FString NewBoneNameStr = FString::Printf( TEXT("%s%s%s"), *Prefix, *BoneNames[Index].ToString(), *Suffix);
960       Вызывает NewNames.Add(*NewBoneNameStr)
963   Иначе
965     Вызывает NewNames.Init(NewName, BoneNames.Num())
969 Вызывает BeginChange()
971 Объявляет — const bool bBoneRenamed = Modifier->RenameBones(BoneNames, NewNames);
972 Если (bBoneRenamed)
974   Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = ReferenceSkeleton.GetRawRefBoneInfo();
975   Цикл — for (int32 Index = 0; Index < BoneIndices.Num(); Index++)
977     Если (BoneIndices[Index] != INDEX_NONE)
979       Объявляет — const FName OldName = BoneNames[Index];
980       Записывает в BoneNames[Index] значение BoneInfos[BoneIndices[Index]].Name
981       Объявляет — const int32 ItemIndex = AllElements.IndexOfByPredicate([OldName](const TSharedPtr<FBoneElement>& Item) { return Item->BoneName == OldName; });
986       Если (ItemIndex != INDEX_NONE)
988         Записывает в AllElements[ItemIndex]->BoneName значение BoneNames[Index]
993   Если (Notifier.IsValid())
995     Вызывает Notifier->Notify(BoneNames, ESkeletalMeshNotifyType::BonesRenamed)
998   Вызывает EndChange()
1000 Иначе
1002   Вызывает CancelChange()
```

<a id="sym-669922"></a>

## SReferenceSkeletonTree::OnBoneElementNameCommitted::__anond6f9f7c60602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 933 · function

```
SReferenceSkeletonTree::OnBoneElementNameCommitted::__anond6f9f7c60602(const FName& BoneName)
```

Лямбда AST · строки 933–935

```
932 Захват лямбды — [&]
934 Возвращает ReferenceSkeleton.FindRawBoneIndex(BoneName)
```

<a id="sym-669923"></a>

## SReferenceSkeletonTree::OnBoneElementNameCommitted::__anond6f9f7c60702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 982 · function

```
SReferenceSkeletonTree::OnBoneElementNameCommitted::__anond6f9f7c60702(const TSharedPtr<FBoneElement>& Item)
```

Лямбда AST · строки 982–984

```
981 Захват лямбды — [OldName]
983 Возвращает Item->BoneName == OldName
```

<a id="sym-669924"></a>

## SReferenceSkeletonTree::OnFilterTextChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 1006 · function

```
void SReferenceSkeletonTree::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 1006–1010

```
1008 Вызывает TextFilter->SetFilterText(SearchText)
1009 Вызывает RefreshTreeView()
```

<a id="sym-669925"></a>

## SReferenceSkeletonTree::RefreshTreeView

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 1012 · function

```
void SReferenceSkeletonTree::RefreshTreeView(bool IsInitialSetup)
```

AST · строки 1012–1149

```
1014 Если (!Modifier.IsValid())
1016   Завершает вызов без значения
1019 Объявляет — TArray<FName> PreviouslySelectedBones;
1020 Вызывает GetSelectedBoneNames(PreviouslySelectedBones)
1022 Вызывает TreeView->StoreSparseItemInfos()
1024 Объявляет — const FReferenceSkeleton& RefSkeleton = Modifier->GetReferenceSkeleton();
1025 Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = RefSkeleton.GetRawRefBoneInfo();
1028 Вызывает RootElements.Reset()
1029 Вызывает AllElements.Reset()
1032 Если (BoneInfos.IsEmpty())
1034   Вызывает TreeView->RequestTreeRefresh()
1035   Завершает вызов без значения
1039 Объявляет — TMap<FName, int32> BoneTreeElementIndices;
1041 Объявляет — auto FilterString = [this](const FString& StringToTest) ->bool { return TextFilter->TestTextFilter(FBasicStringFilterExpressionContext(StringToTest)); };
1046 Объявляет — TMap<int32, int32> PostponedParent;
1049 Цикл — for (int32 BoneIndex=0; BoneIndex < BoneInfos.Num(); ++BoneIndex)
1051   Объявляет — const FName BoneName = BoneInfos[BoneIndex].Name;
1052   Объявляет — TSharedPtr<FBoneElement> BoneElement = MakeShared<FBoneElement>(BoneName, Modifier);
1053   Объявляет — const int32 BoneElementIndex = AllElements.Add(BoneElement);
1054   Вызывает BoneTreeElementIndices.Add(BoneName, BoneElementIndex)
1057   Объявляет — const int32 ParentIndex = BoneInfos[BoneIndex].ParentIndex;
1058   Если (ParentIndex != INDEX_NONE)
1061     Объявляет — const FName ParentBoneName = BoneInfos[ParentIndex].Name;
1063     Объявляет — const int32* FoundParent = BoneTreeElementIndices.Find(ParentBoneName);
1064     Если (FoundParent)
1066       Объявляет — const TSharedPtr<FBoneElement> ParentBoneTreeElement = AllElements[*FoundParent];
1067       Записывает в BoneElement->UnFilteredParent значение ParentBoneTreeElement
1069     Иначе
1071       Вызывает PostponedParent.Emplace(BoneElementIndex, ParentIndex)
1076   Если (!(TextFilter->GetFilterText().IsEmpty() || FilterString(BoneName.ToString())))
1078     Записывает в BoneElement->bIsHidden значение true
1083 Перебор — for (const auto & [BoneElementIndex, ParentIndex] : PostponedParent)
1085   Объявляет — const FName ParentBoneName = BoneInfos[ParentIndex].Name;
1086   Объявляет — const int32* FoundParent = BoneTreeElementIndices.Find(ParentBoneName);
1087   Если (ensure(FoundParent))
1089     Объявляет — const TSharedPtr<FBoneElement> BoneElement = AllElements[BoneElementIndex];
1090     Объявляет — const TSharedPtr<FBoneElement> ParentBoneTreeElement = AllElements[*FoundParent];
1091     Записывает в BoneElement->UnFilteredParent значение ParentBoneTreeElement
1097 Перебор — for (TSharedPtr<FBoneElement>& Element : AllElements)
1099   Если (Element->bIsHidden)
1101     Переходит к следующей итерации — continue;
1105   Объявляет — TSharedPtr<FBoneElement> ParentElement = Element->UnFilteredParent;
1106   Цикл с условием — while (true)
1108     Если (!ParentElement.IsValid())
1110       Выходит из ближайшего цикла или switch — break;
1113     Если (!ParentElement->bIsHidden)
1115       Выходит из ближайшего цикла или switch — break;
1118     Записывает в ParentElement значение ParentElement->UnFilteredParent
1121   Если (ParentElement.IsValid())
1124     Вызывает ParentElement->Children.Add(Element)
1126     Записывает в Element->Parent значение ParentElement
1128   Иначе
1131     Вызывает RootElements.Add(Element)
1136 Перебор — for (const TSharedPtr<FBoneElement>& RootElement : RootElements)
1138   Вызывает SetExpansionRecursive(RootElement, false, true)
1141 Вызывает TreeView->RequestTreeRefresh()
1143 Вызывает TreeView->RestoreSparseItemInfos(AllElements)
1145 Если (!PreviouslySelectedBones.IsEmpty())
1147   Вызывает SelectItemFromNames(PreviouslySelectedBones)
```

<a id="sym-669926"></a>

## SReferenceSkeletonTree::RefreshTreeView::__anond6f9f7c60802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 1042 · function

```
bool SReferenceSkeletonTree::RefreshTreeView::__anond6f9f7c60802(const FString& StringToTest)
```

Лямбда AST · строки 1042–1044

```
1041 Захват лямбды — [this]
1043 Возвращает TextFilter->TestTextFilter(FBasicStringFilterExpressionContext(StringToTest))
```

<a id="sym-669927"></a>

## SReferenceSkeletonTree::HandleGetChildrenForTree

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 1151 · function

```
void SReferenceSkeletonTree::HandleGetChildrenForTree(TSharedPtr<FBoneElement> InItem,TArray<TSharedPtr<FBoneElement>> & OutChildren)
```

AST · строки 1151–1156

```
1155 Записывает в OutChildren значение InItem.Get()->Children
```

<a id="sym-669928"></a>

## SReferenceSkeletonTree::OnSelectionChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 1158 · function

```
void SReferenceSkeletonTree::OnSelectionChanged(TSharedPtr<FBoneElement> InItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 1158–1181

```
1160 Если (InSelectInfo == ESelectInfo::Direct)
1162   Завершает вызов без значения
1165 Если (!InItem)
1167   Если (Notifier.IsValid())
1169     Вызывает Notifier->Notify({}, ESkeletalMeshNotifyType::BonesSelected)
1171   Завершает вызов без значения
1174 Объявляет — TArray<FName> BoneNames;
1175 Вызывает GetSelectedBoneNames(BoneNames)
1177 Если (Notifier.IsValid())
1179   Вызывает Notifier->Notify(BoneNames, ESkeletalMeshNotifyType::BonesSelected)
```

<a id="sym-669929"></a>

## SReferenceSkeletonTree::CreateAddNewMenu

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 1183 · function

```
TSharedRef<SWidget> SReferenceSkeletonTree::CreateAddNewMenu()
```

AST · строки 1183–1195

```
1185 Объявляет — const FSkeletonEditingToolCommands& Commands = FSkeletonEditingToolCommands::Get();
1187 Объявляет — static constexpr bool bCloseAfterSelection = true;
1188 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, CommandList);
1190 Вызывает MenuBuilder.BeginSection("NewBone", LOCTEXT("AddNewBoneOperations", "Bones"))
1191 Вызывает MenuBuilder.AddMenuEntry(Commands.NewBone)
1192 Вызывает MenuBuilder.EndSection()
1194 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-669930"></a>

## SReferenceSkeletonTree::GetAddNewButtonVisibility

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 1197 · function

```
EVisibility SReferenceSkeletonTree::GetAddNewButtonVisibility() const
```

Выбирает возвращаемое выражение по условию bIsReadOnly. При истинном условии вычисляется EVisibility::Collapsed, при ложном — EVisibility::Visible.

AST · строки 1197–1200

```
1199 Возвращает bIsReadOnly ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-669931"></a>

## SReferenceSkeletonTree::CreateContextMenu

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 1202 · function

```
TSharedPtr<SWidget> SReferenceSkeletonTree::CreateContextMenu()
```

AST · строки 1202–1276

```
1204 Объявляет — static constexpr bool bCloseAfterSelection = true;
1205 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, CommandList);
1208 Объявляет — const TArray<TSharedPtr<FBoneElement>> SelectedItems = GetSelectedItems();
1210 Объявляет — bool bHasValidMenuOptions = false;
1211 Если (!bIsReadOnly)
1213   Объявляет — const FSkeletonEditingToolCommands& Commands = FSkeletonEditingToolCommands::Get();
1214   Записывает в bHasValidMenuOptions значение true
1215   Если (SelectedItems.IsEmpty())
1218     Вызывает MenuBuilder.BeginSection("NewBone", LOCTEXT("AddNewBoneOperations", "Bones"))
1220     Вызывает MenuBuilder.AddMenuEntry(Commands.NewBone)
1222     Вызывает MenuBuilder.EndSection()
1224     Вызывает MenuBuilder.BeginSection("CopyPasteBones", LOCTEXT("CopyPasteBonesOperations", "Copy & Paste"))
1226     Вызывает MenuBuilder.AddMenuEntry(Commands.CopyBones)
1227     Вызывает MenuBuilder.AddMenuEntry(Commands.PasteBonesLocal)
1228     Вызывает MenuBuilder.AddMenuEntry(Commands.PasteBonesGlobal)
1230     Вызывает MenuBuilder.EndSection()
1232   Иначе
1234     Вызывает MenuBuilder.BeginSection("EditBones", LOCTEXT("EditBonesOperations", "Bones"))
1236     Вызывает MenuBuilder.AddMenuEntry(Commands.NewBone)
1237     Вызывает MenuBuilder.AddMenuEntry(Commands.RemoveBone)
1238     Вызывает MenuBuilder.AddMenuEntry(Commands.UnParentBone)
1240     Вызывает MenuBuilder.EndSection()
1242     Вызывает MenuBuilder.BeginSection("RenameBones", LOCTEXT("RenameBonesOperations", "Rename"))
1244     Вызывает MenuBuilder.AddMenuEntry(Commands.RenameBone)
1245     Вызывает MenuBuilder.AddMenuEntry(Commands.SearchAndReplace)
1246     Вызывает MenuBuilder.AddMenuEntry(Commands.AddPrefix)
1247     Вызывает MenuBuilder.AddMenuEntry(Commands.AddSuffix)
1249     Вызывает MenuBuilder.EndSection()
1251     Вызывает MenuBuilder.BeginSection("CopyPasteBones", LOCTEXT("CopyPasteBonesOperations", "Copy & Paste"))
1253     Вызывает MenuBuilder.AddMenuEntry(Commands.CopyBones)
1254     Вызывает MenuBuilder.AddMenuEntry(Commands.PasteBonesLocal)
1255     Вызывает MenuBuilder.AddMenuEntry(Commands.PasteBonesGlobal)
1256     Вызывает MenuBuilder.AddMenuEntry(Commands.DuplicateBones)
1258     Вызывает MenuBuilder.EndSection()
1262 Если (Delegates.OnExtendContextMenu.IsBound())
1264   Если (Delegates.OnExtendContextMenu.Execute( MenuBuilder))
1266     Записывает в bHasValidMenuOptions значение true
1270 Если (bHasValidMenuOptions)
1272   Возвращает MenuBuilder.MakeWidget()
1275 Возвращает nullptr
```

<a id="sym-669932"></a>

## SReferenceSkeletonTree::OnItemDoubleClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 1278 · function

```
void SReferenceSkeletonTree::OnItemDoubleClicked(TSharedPtr<FBoneElement> InItem)
```

Передаёт управление InItem->RequestRename с аргументами ReferenceSkeletonTreeLocals::EBoneRenameType::Rename. Сам вызов записан как отдельная инструкция.

AST · строки 1278–1281

```
1280 Вызывает InItem->RequestRename(ReferenceSkeletonTreeLocals::EBoneRenameType::Rename)
```

<a id="sym-669933"></a>

## SReferenceSkeletonTree::OnSetExpansionRecursive

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 1283 · function

```
void SReferenceSkeletonTree::OnSetExpansionRecursive(TSharedPtr<FBoneElement> InItem,bool bShouldBeExpanded)
```

Передаёт управление SetExpansionRecursive с аргументами InItem, false, bShouldBeExpanded. Сам вызов записан как отдельная инструкция.

AST · строки 1283–1286

```
1285 Вызывает SetExpansionRecursive(InItem, false, bShouldBeExpanded)
```

<a id="sym-669934"></a>

## SReferenceSkeletonTree::SetExpansionRecursive

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 1288 · function

```
void SReferenceSkeletonTree::SetExpansionRecursive(TSharedPtr<FBoneElement> InElement,bool bTowardsParent,bool bShouldBeExpanded)
```

AST · строки 1288–1309

```
1293 Вызывает TreeView->SetItemExpansion(InElement, bShouldBeExpanded)
1295 Если (bTowardsParent)
1297   Если (InElement->Parent.Get())
1299     Вызывает SetExpansionRecursive(InElement->Parent, bTowardsParent, bShouldBeExpanded)
1302 Иначе
1304   Цикл — for (int32 ChildIndex = 0; ChildIndex < InElement->Children.Num(); ++ChildIndex)
1306     Вызывает SetExpansionRecursive(InElement->Children[ChildIndex], bTowardsParent, bShouldBeExpanded)
```

<a id="sym-669935"></a>

## SReferenceSkeletonTree::OnKeyDown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 1311 · function

```
FReply SReferenceSkeletonTree::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1311–1324

```
1313 Если (!Modifier.IsValid())
1315   Возвращает FReply::Handled()
1318 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
1320   Возвращает FReply::Handled()
1323 Возвращает FReply::Unhandled()
```

<a id="sym-669936"></a>

## SReferenceSkeletonTree::OnDragDetected

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 1326 · function

```
FReply SReferenceSkeletonTree::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1326–1341

```
1328 Объявляет — const TArray<TSharedPtr<FBoneElement>> BoneElements = GetSelectedItems();
1329 Если (BoneElements.IsEmpty())
1331   Возвращает FReply::Unhandled()
1334 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
1336   Объявляет — const TSharedRef<FBoneItemDragDropOp> DragDropOp = FBoneItemDragDropOp::New(BoneElements);
1337   Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
1340 Возвращает FReply::Unhandled()
```

<a id="sym-669937"></a>

## SReferenceSkeletonTree::OnCanAcceptDrop

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 1343 · function

```
TOptional<EItemDropZone> SReferenceSkeletonTree::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FBoneElement> TargetItem)
```

AST · строки 1343–1359

```
1345 Если (bIsReadOnly)
1347   Возвращает TOptional<EItemDropZone>()
1350 Объявляет — TOptional<EItemDropZone> ReturnedDropZone;
1352 Объявляет — const TSharedPtr<FBoneItemDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FBoneItemDragDropOp>();
1353 Если (DragDropOp.IsValid())
1355   Записывает в ReturnedDropZone значение EItemDropZone::OntoItem
1358 Возвращает ReturnedDropZone
```

<a id="sym-669938"></a>

## SReferenceSkeletonTree::OnAcceptDrop

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 1361 · function

```
FReply SReferenceSkeletonTree::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FBoneElement> TargetItem)
```

AST · строки 1361–1405

```
1363 Объявляет — const TSharedPtr<FBoneItemDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FBoneItemDragDropOp>();
1364 Если (!DragDropOp.IsValid())
1366   Возвращает FReply::Unhandled()
1369 Если (!Modifier.IsValid())
1371   Возвращает FReply::Handled()
1374 Объявляет — TArray<FName> BoneNames;
1375 Вызывает BoneNames.Reserve(DragDropOp->Elements.Num())
1376 Перебор — for (const TWeakPtr<FBoneElement>& BoneElement: DragDropOp->Elements)
1378   Если (BoneElement.IsValid())
1380     Вызывает BoneNames.Add(BoneElement.Pin()->BoneName)
1383 Объявляет — const FName ParentName = TargetItem->BoneName;
1385 Вызывает BeginChange()
1387 Объявляет — const bool bParented = Modifier->ParentBones(BoneNames, {ParentName});
1388 Если (bParented)
1390   Вызывает RefreshTreeView(true)
1391   Вызывает SelectItemFromNames(BoneNames)
1392   Если (Notifier.IsValid())
1394     Вызывает Notifier->Notify( BoneNames, ESkeletalMeshNotifyType::HierarchyChanged)
1395     Вызывает Notifier->Notify( BoneNames, ESkeletalMeshNotifyType::BonesSelected)
1397   Вызывает EndChange()
1399 Иначе
1401   Вызывает CancelChange()
1404 Возвращает FReply::Handled()
```

<a id="sym-669939"></a>

## FReferenceSkeletonWidgetNotifier::FReferenceSkeletonWidgetNotifier

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 1407 · function

```
FReferenceSkeletonWidgetNotifier::FReferenceSkeletonWidgetNotifier(TSharedRef<SReferenceSkeletonTree> InWidget)
```

AST · строки 1407–1410

```
1408 Инициализирует — : ISkeletalMeshNotifier() , Tree(InWidget)
1410 Пустое тело функции.
```

<a id="sym-669940"></a>

## FReferenceSkeletonWidgetNotifier::HandleNotification

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 1412 · function

```
void FReferenceSkeletonWidgetNotifier::HandleNotification(const TArray<FName> & InBoneNames,const ESkeletalMeshNotifyType InNotifyType)
```

AST · строки 1412–1449

```
1414 Если (Notifying() || !Tree.IsValid())
1416   Завершает вызов без значения
1419 Объявляет — TSharedPtr<SReferenceSkeletonTree> TreePtr = Tree.Pin();
1420 Выбор ветви — switch (InNotifyType)
1422   Ветка ESkeletalMeshNotifyType::BonesAdded
1423     Вызывает TreePtr->RefreshTreeView()
1424     Выходит из ближайшего цикла или switch — break;
1425   Ветка ESkeletalMeshNotifyType::BonesRemoved
1426     Вызывает TreePtr->RefreshTreeView()
1427     Выходит из ближайшего цикла или switch — break;
1428   Ветка ESkeletalMeshNotifyType::BonesMoved
1429     Выходит из ближайшего цикла или switch — break;
1430   Ветка ESkeletalMeshNotifyType::BonesSelected
1432     Объявляет — static constexpr bool bFrameSelection = true;
1433     Вызывает TreePtr->SelectItemFromNames(InBoneNames, bFrameSelection)
1434     Выходит из ближайшего цикла или switch — break;
1436   Ветка ESkeletalMeshNotifyType::BonesRenamed
1437     Вызывает TreePtr->RefreshTreeView()
1438     Вызывает TreePtr->SelectItemFromNames(InBoneNames)
1439     Выходит из ближайшего цикла или switch — break;
1440   Ветка ESkeletalMeshNotifyType::HierarchyChanged
1442     Объявляет — TArray<FName> BoneNames;
1443     Вызывает TreePtr->GetSelectedBoneNames(BoneNames)
1444     Вызывает TreePtr->RefreshTreeView()
1445     Вызывает TreePtr->SelectItemFromNames(BoneNames)
1447     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-669941"></a>

## SReferenceSkeletonTree::BeginChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 1451 · function

```
void SReferenceSkeletonTree::BeginChange()
```

AST · строки 1451–1455

```
1453 Вызывает ensure( ActiveChange == nullptr )
1454 Записывает в ActiveChange значение MakeUnique<ReferenceSkeletonTreeLocals::FSkeletonModifierChange>(Modifier.Get())
```

<a id="sym-669942"></a>

## SReferenceSkeletonTree::EndChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 1457 · function

```
void SReferenceSkeletonTree::EndChange()
```

AST · строки 1457–1469

```
1459 Если (!ActiveChange.IsValid())
1461   Завершает вызов без значения
1464 Вызывает ActiveChange->StoreSkeleton(Modifier.Get())
1466 Вызывает GEditor->BeginTransaction(LOCTEXT("ModifyRefSkeleton", "Modify Reference Skeleton"))
1467 Вызывает GUndo->StoreUndo(Modifier.Get(), MoveTemp(ActiveChange))
1468 Вызывает GEditor->EndTransaction()
```

<a id="sym-669943"></a>

## SReferenceSkeletonTree::CancelChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SReferenceSkeletonTree.cpp, строка 1471 · function

```
void SReferenceSkeletonTree::CancelChange()
```

Передаёт управление ActiveChange.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1471–1474

```
1473 Вызывает ActiveChange.Reset()
```

<a id="sym-669944"></a>

## ISkeletalMeshEditingInterface::GetNotifier

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshEditingInterface.cpp, строка 7 · function

```
TSharedPtr<ISkeletalMeshNotifier> ISkeletalMeshEditingInterface::GetNotifier()
```

AST · строки 7–15

```
9 Если (!Notifier)
11   Записывает в Notifier значение MakeShared<FSkeletalMeshToolNotifier>(TWeakInterfacePtr<ISkeletalMeshEditingInterface>(this))
14 Возвращает Notifier
```

<a id="sym-669945"></a>

## ISkeletalMeshEditingInterface::NeedsNotification

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshEditingInterface.cpp, строка 19 · function

```
bool ISkeletalMeshEditingInterface::NeedsNotification() const
```

AST · строки 19–22

```
21 Возвращает Notifier && Notifier->Delegate().IsBound()
```

<a id="sym-669946"></a>

## ISkeletalMeshEditingInterface::CanModifySkeleton

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshEditingInterface.cpp, строка 24 · function

```
bool ISkeletalMeshEditingInterface::CanModifySkeleton() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–27

```
26 Возвращает false
```

<a id="sym-669947"></a>

## ISkeletalMeshEditingInterface::GetCustomSkeletonTreeWidget

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshEditingInterface.cpp, строка 29 · function

```
TSharedPtr<SWidget> ISkeletalMeshEditingInterface::GetCustomSkeletonTreeWidget(TSharedPtr<ISkeletalMeshEditorBinding> EditorBinding)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 29–32

```
31 Возвращает nullptr
```

<a id="sym-669948"></a>

## FSkeletalMeshToolNotifier::FSkeletalMeshToolNotifier

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshEditingInterface.cpp, строка 34 · function

```
FSkeletalMeshToolNotifier::FSkeletalMeshToolNotifier(TWeakInterfacePtr<ISkeletalMeshEditingInterface> InInterface)
```

AST · строки 34–37

```
35 Инициализирует — : ISkeletalMeshNotifier() , Interface(InInterface)
37 Пустое тело функции.
```

<a id="sym-669949"></a>

## FSkeletalMeshToolNotifier::HandleNotification

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshEditingInterface.cpp, строка 39 · function

```
void FSkeletalMeshToolNotifier::HandleNotification(const TArray<FName> & BoneNames,const ESkeletalMeshNotifyType InNotifyType)
```

AST · строки 39–45

```
41 Если (Interface.IsValid())
43   Вызывает Interface->HandleSkeletalMeshModified(BoneNames, InNotifyType)
```

<a id="sym-669950"></a>

## SkeletalMeshToolsHelper::SetupPreviewTangentMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshToolsHelper.cpp, строка 15 · function

```
void SkeletalMeshToolsHelper::SetupPreviewTangentMode(UDynamicMeshComponent * Component)
```

AST · строки 15–50

```
17 Объявляет — using namespace UE::Geometry;
19 Если (!Component)
21   Завершает вызов без значения
24 Объявляет — const FDynamicMesh3* Mesh = Component->GetMesh();
25 Если (Mesh && Mesh->Attributes() && Mesh->Attributes()->HasTangentSpace())
32   Объявляет — const FDynamicMeshNormalOverlay* TangentOverlay = Mesh->Attributes()->PrimaryTangents();
33   Если (TangentOverlay && TangentOverlay->ElementCount() > 0)
35     Цикл — for (int32 ElementID = 0; ElementID <= TangentOverlay->MaxElementID(); ++ElementID)
37       Если (TangentOverlay->IsElement(ElementID))
39         Если (!TangentOverlay->GetElement(ElementID).IsNearlyZero())
41           Завершает вызов без значения
43         Выходит из ближайшего цикла или switch — break;
49 Вызывает Component->SetTangentsType(EDynamicMeshComponentTangentsMode::AutoCalculated)
```

<a id="sym-669951"></a>

## SkeletalMeshToolsHelper::GetUnposedMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshToolsHelper.cpp, строка 52 · function

```
void SkeletalMeshToolsHelper::GetUnposedMesh(TFunctionRef<void (FVertInfo,const FVector &)> WriteFunc,TFunctionRef<FVector (int32)> GetPosedVertexFunc,const FDynamicMesh3 & SourceMesh,const TArray<FMatrix> & BoneMatrices,FName SkinWeightProfile,const TMap<FName,float> & MorphTargetWeights,const TArray<int32> & VertArray)
```

AST · строки 52–119

```
63 Объявляет — using namespace UE::Geometry;
64 Объявляет — using namespace UE::AnimationCore;
66 Записывает в SkinWeightProfile значение SkinWeightProfile == NAME_None ? FSkeletalMeshAttributes::DefaultSkinWeightProfileName : SkinWeightProfile
67 Объявляет — FDynamicMeshVertexSkinWeightsAttribute* SkinWeightAttribute = SourceMesh.Attributes()->GetSkinWeightsAttribute(SkinWeightProfile);
69 Объявляет — bool bHasVertSelection = VertArray.Num() > 0;
70 Объявляет — int32 NumToProcess = bHasVertSelection ? VertArray.Num() : SourceMesh.MaxVertexID();
72 Вызывает ParallelFor(NumToProcess, [&](int32 Index) { int32 VertID = bHasVertSelection ? VertArray[Index] : Index; if (!SourceMesh.IsVertex(VertID)) { return; } FBoneWeights BoneWeights; SkinWeightAttribute->GetValue(VertID, BoneWeights); FMatrix SkinMatrix = FMatrix(FVector::ZeroVector, FVector::ZeroVector, FVector::ZeroVector, FVector::ZeroVector); SkinMatrix.M[3][3] = 0.0f; for (const FBoneWeight& BW : BoneWeights) { SkinMatrix += BoneMatrices[BW.GetBoneIndex()] * BW.GetWeight(); } FVector PosedVertPos = GetPosedVertexFunc(VertID); FVector UnposedVertPos = SkinMatrix.Inverse().TransformPosition(PosedVertPos); for (const TPair<FName, float>& MorphTargetWeight : MorphTargetWeights) { if (!FMath::IsNearlyZero(MorphTargetWeight.Value)) { const FDynamicMeshMorphTargetAttribute* MorphTargetAttribute = SourceMesh.Attributes()->GetMorphTargetAttribute(MorphTargetWeight.Key); if (ensure(MorphTargetAttribute)) { FVector Delta; MorphTargetAttribute->GetValue(VertID, Delta); UnposedVertPos += MorphTargetWeight.Value * Delta * (-1.0f); } } } FVertInfo Info = { bHasVertSelection ? Index : INDEX_NONE, VertID, }; WriteFunc(Info, UnposedVertPos); })
```

<a id="sym-669952"></a>

## SkeletalMeshToolsHelper::GetUnposedMesh::__anona4ed08020102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshToolsHelper.cpp, строка 73 · function

```
SkeletalMeshToolsHelper::GetUnposedMesh::__anona4ed08020102(int32 Index)
```

Лямбда AST · строки 73–118

```
72 Захват лямбды — [&]
74 Объявляет — int32 VertID = bHasVertSelection ? VertArray[Index] : Index;
76 Если (!SourceMesh.IsVertex(VertID))
78   Завершает вызов без значения
81 Объявляет — FBoneWeights BoneWeights;
82 Вызывает SkinWeightAttribute->GetValue(VertID, BoneWeights)
84 Объявляет — FMatrix SkinMatrix = FMatrix(FVector::ZeroVector, FVector::ZeroVector, FVector::ZeroVector, FVector::ZeroVector);
85 Записывает в SkinMatrix.M[3][3] значение 0.0f
87 Перебор — for (const FBoneWeight& BW : BoneWeights)
89   Обновляет SkinMatrix операцией += с BoneMatrices[BW.GetBoneIndex()] * BW.GetWeight()
91 Объявляет — FVector PosedVertPos = GetPosedVertexFunc(VertID);
93 Объявляет — FVector UnposedVertPos = SkinMatrix.Inverse().TransformPosition(PosedVertPos);
95 Перебор — for (const TPair<FName, float>& MorphTargetWeight : MorphTargetWeights)
97   Если (!FMath::IsNearlyZero(MorphTargetWeight.Value))
99     Объявляет — const FDynamicMeshMorphTargetAttribute* MorphTargetAttribute = SourceMesh.Attributes()->GetMorphTargetAttribute(MorphTargetWeight.Key);
102     Если (ensure(MorphTargetAttribute))
104       Объявляет — FVector Delta;
105       Вызывает MorphTargetAttribute->GetValue(VertID, Delta)
107       Обновляет UnposedVertPos операцией += с MorphTargetWeight.Value * Delta * (-1.0f)
112 Объявляет — FVertInfo Info = { bHasVertSelection ? Index : INDEX_NONE, VertID, };
117 Вызывает WriteFunc(Info, UnposedVertPos)
```

<a id="sym-669953"></a>

## SkeletalMeshToolsHelper::GetPosedMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshToolsHelper.cpp, строка 121 · function

```
void SkeletalMeshToolsHelper::GetPosedMesh(TFunctionRef<void (FVertInfo,const FVector &)> WriteFunc,const FDynamicMesh3 & SourceMesh,const TArray<FMatrix> & BoneMatrices,FName SkinWeightProfile,const TMap<FName,float> & MorphTargetWeights,const TArray<int32> & VertArray)
```

AST · строки 121–218

```
130 Объявляет — using namespace UE::Geometry;
131 Объявляет — using namespace UE::AnimationCore;
133 Записывает в SkinWeightProfile значение SkinWeightProfile == NAME_None ? FSkeletalMeshAttributes::DefaultSkinWeightProfileName : SkinWeightProfile
144 Объявляет — const FDynamicMeshAttributeSet* AttributeSet = SourceMesh.Attributes();
145 Объявляет — FDynamicMeshVertexSkinWeightsAttribute* SkinWeightAttribute = AttributeSet ? AttributeSet->GetSkinWeightsAttribute(SkinWeightProfile) : nullptr;
149 Объявляет — const int32 NumBoneMatrices = BoneMatrices.Num();
150 Объявляет — const bool bHasVertSelection = VertArray.Num() > 0;
151 Объявляет — const int32 NumToProcess = bHasVertSelection ? VertArray.Num() : SourceMesh.MaxVertexID();
153 Вызывает ParallelFor(NumToProcess, [&](int32 Index) { const int32 VertID = bHasVertSelection ? VertArray[Index] : Index; if (!SourceMesh.IsVertex(VertID)) { return; } FVector PosedVertPos = SourceMesh.GetVertex(VertID); if (AttributeSet) { for (const TPair<FName, float>& MorphTargetWeight : MorphTargetWeights) { if (FMath::IsNearlyZero(MorphTargetWeight.Value)) { continue; } const FDynamicMeshMorphTargetAttribute* MorphTargetAttribute = AttributeSet->GetMorphTargetAttribute(MorphTargetWeight.Key); if (MorphTargetAttribute) { FVector Delta; MorphTargetAttribute->GetValue(VertID, Delta); PosedVertPos += MorphTargetWeight.Value * Delta; } } } if (SkinWeightAttribute) { FBoneWeights BoneWeights; SkinWeightAttribute->GetValue(VertID, BoneWeights); if (BoneWeights.Num() > 0) { FMatrix SkinMatrix(FVector::ZeroVector, FVector::ZeroVector, FVector::ZeroVector, FVector::ZeroVector); SkinMatrix.M[3][3] = 0.0f; float TotalAppliedWeight = 0.0f; for (const FBoneWeight& BoneWeight : BoneWeights) { const int32 BoneIndex = BoneWeight.GetBoneIndex(); if (BoneIndex >= 0 && BoneIndex < NumBoneMatrices) { const float Weight = BoneWeight.GetWeight(); SkinMatrix += BoneMatrices[BoneIndex] * Weight; TotalAppliedWeight += Weight; } } if (TotalAppliedWeight > UE_SMALL_NUMBER) { PosedVertPos = SkinMatrix.TransformPosition(PosedVertPos); } } } FVertInfo Info = { bHasVertSelection ? Index : INDEX_NONE, VertID, }; WriteFunc(Info, PosedVertPos); })
```

<a id="sym-669954"></a>

## SkeletalMeshToolsHelper::GetPosedMesh::__anona4ed08020202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshToolsHelper.cpp, строка 154 · function

```
SkeletalMeshToolsHelper::GetPosedMesh::__anona4ed08020202(int32 Index)
```

Лямбда AST · строки 154–217

```
153 Захват лямбды — [&]
155 Объявляет — const int32 VertID = bHasVertSelection ? VertArray[Index] : Index;
156 Если (!SourceMesh.IsVertex(VertID))
158   Завершает вызов без значения
161 Объявляет — FVector PosedVertPos = SourceMesh.GetVertex(VertID);
163 Если (AttributeSet)
165   Перебор — for (const TPair<FName, float>& MorphTargetWeight : MorphTargetWeights)
167     Если (FMath::IsNearlyZero(MorphTargetWeight.Value))
169       Переходит к следующей итерации — continue;
171     Объявляет — const FDynamicMeshMorphTargetAttribute* MorphTargetAttribute = AttributeSet->GetMorphTargetAttribute(MorphTargetWeight.Key);
173     Если (MorphTargetAttribute)
175       Объявляет — FVector Delta;
176       Вызывает MorphTargetAttribute->GetValue(VertID, Delta)
177       Обновляет PosedVertPos операцией += с MorphTargetWeight.Value * Delta
182 Если (SkinWeightAttribute)
184   Объявляет — FBoneWeights BoneWeights;
185   Вызывает SkinWeightAttribute->GetValue(VertID, BoneWeights)
187   Если (BoneWeights.Num() > 0)
189     Объявляет — FMatrix SkinMatrix(FVector::ZeroVector, FVector::ZeroVector, FVector::ZeroVector, FVector::ZeroVector);
191     Записывает в SkinMatrix.M[3][3] значение 0.0f
193     Объявляет — float TotalAppliedWeight = 0.0f;
194     Перебор — for (const FBoneWeight& BoneWeight : BoneWeights)
196       Объявляет — const int32 BoneIndex = BoneWeight.GetBoneIndex();
197       Если (BoneIndex >= 0 && BoneIndex < NumBoneMatrices)
199         Объявляет — const float Weight = BoneWeight.GetWeight();
200         Обновляет SkinMatrix операцией += с BoneMatrices[BoneIndex] * Weight
201         Обновляет TotalAppliedWeight операцией += с Weight
205     Если (TotalAppliedWeight > UE_SMALL_NUMBER)
207       Записывает в PosedVertPos значение SkinMatrix.TransformPosition(PosedVertPos)
212 Объявляет — FVertInfo Info = { bHasVertSelection ? Index : INDEX_NONE, VertID, };
216 Вызывает WriteFunc(Info, PosedVertPos)
```

<a id="sym-669955"></a>

## SkeletalMeshToolsHelper::ComputeBoneMatrices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshToolsHelper.cpp, строка 220 · function

```
TArray<FMatrix> SkeletalMeshToolsHelper::ComputeBoneMatrices(const TArray<FTransform> & ComponentSpaceTransformsRefPose,const TArray<FTransform> & ComponentSpaceTransforms)
```

AST · строки 220–235

```
223 Вызывает check(ComponentSpaceTransformsRefPose.Num() == ComponentSpaceTransforms.Num())
225 Объявляет — TArray<FMatrix> BoneMatrices;
226 Вызывает BoneMatrices.SetNumUninitialized(ComponentSpaceTransforms.Num())
227 Цикл — for (int32 BoneIndex = 0; BoneIndex < ComponentSpaceTransforms.Num(); ++BoneIndex)
229   Записывает в BoneMatrices[BoneIndex] значение ComponentSpaceTransformsRefPose[BoneIndex].ToMatrixWithScale().Inverse() * ComponentSpaceTransforms[BoneIndex].ToMatrixWithScale()
234 Возвращает BoneMatrices
```

<a id="sym-669956"></a>

## SkeletalMeshToolsHelper::FPoseChangeDetector::CheckPose

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshToolsHelper.cpp, строка 237 · function

```
void SkeletalMeshToolsHelper::FPoseChangeDetector::CheckPose(const TArray<FTransform> & ComponentSpaceTransforms,const TMap<FName,float> & MorphTargetWeights)
```

Границы Ctags · строки 237–311

```
240 Объявляет — auto HasPoseChanged = [&]() { if (ComponentSpaceTransforms.Num() != PreviousComponentSpaceTransforms.Num()) { return true; } for (int32 BoneIndex=0; BoneIndex< ComponentSpaceTransforms.Num(); ++BoneIndex) { const FTransform& CurrentBoneTransform = ComponentSpaceTransforms[BoneIndex]; const FTransform& PrevBoneTransform = PreviousComponentSpaceTransforms[BoneIndex]; if (!CurrentBoneTransform.Equals(PrevBoneTransform)) { return true; } } if (!MorphTargetWeights.OrderIndependentCompareEqual(PreviousMorphTargetWeights)) { return true; } return false; };
265 Объявляет — const bool bPoseChanged = HasPoseChanged();
266 Объявляет — bool bNotify = bPoseChanged;
267 Если (bPoseChanged)
269   Если (State == PoseStoppedChanging)
271     Записывает в State значение PoseJustChanged
273   Иначе
273     Если (State == PoseJustChanged)
275       Записывает в State значение PoseChanged
278 Иначе
280   Если (State != PoseStoppedChanging)
282     Записывает в State значение PoseStoppedChanging
283     Записывает в bNotify значение true
287 Если (bNotify)
289   Если (PreviousComponentSpaceTransforms.IsEmpty())
291     Записывает в PreviousComponentSpaceTransforms значение ComponentSpaceTransforms
292     Записывает в PreviousMorphTargetWeights значение MorphTargetWeights
295   Объявляет — FPayload Payload = { State, ComponentSpaceTransforms, MorphTargetWeights, PreviousComponentSpaceTransforms, PreviousMorphTargetWeights };
303   Вызывает Notifier.Broadcast(Payload)
306 Если (bPoseChanged)
308   Записывает в PreviousComponentSpaceTransforms значение ComponentSpaceTransforms
309   Записывает в PreviousMorphTargetWeights значение MorphTargetWeights
```

<a id="sym-669957"></a>

## SkeletalMeshToolsHelper::FPoseChangeDetector::CheckPose::__anona4ed08020302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshToolsHelper.cpp, строка 241 · function

```
SkeletalMeshToolsHelper::FPoseChangeDetector::CheckPose::__anona4ed08020302()
```

Лямбда AST · строки 241–263

```
240 Захват лямбды — [&]
242 Если (ComponentSpaceTransforms.Num() != PreviousComponentSpaceTransforms.Num())
244   Возвращает true
247 Цикл — for (int32 BoneIndex=0; BoneIndex< ComponentSpaceTransforms.Num(); ++BoneIndex)
249   Объявляет — const FTransform& CurrentBoneTransform = ComponentSpaceTransforms[BoneIndex];
250   Объявляет — const FTransform& PrevBoneTransform = PreviousComponentSpaceTransforms[BoneIndex];
251   Если (!CurrentBoneTransform.Equals(PrevBoneTransform))
253     Возвращает true
257 Если (!MorphTargetWeights.OrderIndependentCompareEqual(PreviousMorphTargetWeights))
259   Возвращает true
262 Возвращает false
```

<a id="sym-669958"></a>

## SkeletalMeshToolsHelper::FPoseChangeDetector::GetNotifier

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshToolsHelper.cpp, строка 313 · function

```
SkeletalMeshToolsHelper::FPoseChangeDetector::FNotifier & SkeletalMeshToolsHelper::FPoseChangeDetector::GetNotifier()
```

Границы Ctags · строки 313–313

```
313 Возвращает Notifier
```

<a id="sym-669959"></a>

## SkeletalMeshToolsHelper::FMeshMorphTargetChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshToolsHelper.cpp, строка 316 · function

```
FString SkeletalMeshToolsHelper::FMeshMorphTargetChange::ToString() const
```

Возвращает результат TEXT с аргументами "Edited Morph Target". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 316–319

```
318 Возвращает TEXT("Edited Morph Target")
```

<a id="sym-669960"></a>

## SkeletalMeshToolsHelper::FMeshMorphTargetChange::ApplyChangeToMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshToolsHelper.cpp, строка 321 · function

```
void SkeletalMeshToolsHelper::FMeshMorphTargetChange::ApplyChangeToMesh(UE::Geometry::FDynamicMesh3 * Mesh,bool bRevert) const
```

Границы Ctags · строки 321–336

```
323 Объявляет — using namespace UE::Geometry;
325 Объявляет — FDynamicMeshMorphTargetAttribute* MorphTargetAttribute = Mesh->Attributes()->GetMorphTargetAttribute(MorphTargetName);
326 Если (!MorphTargetAttribute)
328   Завершает вызов без значения
331 Объявляет — const TArray<FVector>& Deltas = bRevert ? OldDeltas : NewDeltas;
332 Вызывает ParallelFor(Vertices.Num(), [&](int32 Index) { MorphTargetAttribute->SetValue(Vertices[Index], Deltas[Index]); })
```

<a id="sym-669961"></a>

## SkeletalMeshToolsHelper::FMeshMorphTargetChange::ApplyChangeToMesh::__anona4ed08020402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshToolsHelper.cpp, строка 333 · function

```
SkeletalMeshToolsHelper::FMeshMorphTargetChange::ApplyChangeToMesh::__anona4ed08020402(int32 Index)
```

Лямбда AST · строки 333–335

```
332 Захват лямбды — [&]
334 Вызывает MorphTargetAttribute->SetValue(Vertices[Index], Deltas[Index])
```

<a id="sym-669962"></a>

## SkeletalMeshToolsHelper::Private::SnapshotMorphDeltas

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshToolsHelper.cpp, строка 341 · function

```
void SkeletalMeshToolsHelper::Private::SnapshotMorphDeltas(const UE::Geometry::FDynamicMesh3 & Mesh,const UE::Geometry::FDynamicMeshMorphTargetAttribute & Attr,TArray<FVector> & OutDeltas)
```

AST · строки 341–354

```
346 Вызывает OutDeltas.SetNumUninitialized(Mesh.MaxVertexID())
347 Вызывает ParallelFor(Mesh.MaxVertexID(), [&](int32 VID) { if (Mesh.IsVertex(VID)) { Attr.GetValue(VID, OutDeltas[VID]); } })
```

<a id="sym-669963"></a>

## SkeletalMeshToolsHelper::Private::SnapshotMorphDeltas::__anona4ed08020502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshToolsHelper.cpp, строка 348 · function

```
SkeletalMeshToolsHelper::Private::SnapshotMorphDeltas::__anona4ed08020502(int32 VID)
```

Лямбда AST · строки 348–353

```
347 Захват лямбды — [&]
349 Если (Mesh.IsVertex(VID))
351   Вызывает Attr.GetValue(VID, OutDeltas[VID])
```

<a id="sym-669964"></a>

## SkeletalMeshToolsHelper::Private::CollectChangedDeltas

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshToolsHelper.cpp, строка 358 · function

```
void SkeletalMeshToolsHelper::Private::CollectChangedDeltas(const UE::Geometry::FDynamicMesh3 & Mesh,const UE::Geometry::FDynamicMeshMorphTargetAttribute & Attr,const TArray<FVector> & OldDeltas,FName MorphTargetName,SkeletalMeshToolsHelper::FMeshMorphTargetChange & OutChange)
```

AST · строки 358–378

```
365 Записывает в OutChange.MorphTargetName значение MorphTargetName
367 Перебор — for (int32 VID : Mesh.VertexIndicesItr())
369   Объявляет — FVector NewDelta;
370   Вызывает Attr.GetValue(VID, NewDelta)
371   Если (!NewDelta.Equals(OldDeltas[VID]))
373     Вызывает OutChange.Vertices.Add(VID)
374     Вызывает OutChange.OldDeltas.Add(OldDeltas[VID])
375     Вызывает OutChange.NewDeltas.Add(NewDelta)
```

<a id="sym-669965"></a>

## SkeletalMeshToolsHelper::MirrorMorphTargetOnMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshToolsHelper.cpp, строка 381 · function

```
void SkeletalMeshToolsHelper::MirrorMorphTargetOnMesh(UE::Geometry::FDynamicMesh3 & Mesh,FName MorphTargetName,const UE::Geometry::FMeshPlanarSymmetry & Symmetry,FMeshMorphTargetChange * OutDeltaChange)
```

AST · строки 381–440

```
387 Объявляет — using namespace UE::Geometry;
389 Объявляет — FDynamicMeshMorphTargetAttribute* SourceMorphTargetAttribute = Mesh.Attributes()->GetMorphTargetAttribute(MorphTargetName);
390 Если (!SourceMorphTargetAttribute)
392   Завершает вызов без значения
395 Объявляет — TArray<FVector> OldDeltas;
396 Если (OutDeltaChange)
398   Вызывает Private::SnapshotMorphDeltas(Mesh, *SourceMorphTargetAttribute, OldDeltas)
401 Вызывает ParallelFor(Mesh.MaxVertexID(), [&](int32 VertID) { if (!Mesh.IsVertex(VertID)) { return; } FVector Position = Mesh.GetVertex(VertID); FVector Delta; SourceMorphTargetAttribute->GetValue(VertID, Delta); constexpr bool bForceSameSizeWithGaps = true; TArray<int32> MirroredVertID; Symmetry.GetMirrorVertexROI({VertID}, MirroredVertID, bForceSameSizeWithGaps); // INDEX_NONE means either an on-plane vert or an unmatched vert with no mirror pair. // On-plane gets its delta snapped to the plane; unmatched is left alone (the snap is a no-op). if (MirroredVertID[0] == INDEX_NONE) { TArray<FVector> ConstrainedPosition; ConstrainedPosition.Add(Position + Delta); Symmetry.ApplySymmetryPlaneConstraints({VertID}, ConstrainedPosition); Delta = ConstrainedPosition[0] - Position; SourceMorphTargetAttribute->SetValue(VertID, Delta); } else if (Position.X >= 0) { // Source side: write the reflected delta to the mirror vertex. FVector MirroredDelta = Symmetry.GetMirroredAxis(Delta); SourceMorphTargetAttribute->SetValue(MirroredVertID[0], MirroredDelta); } })
436 Если (OutDeltaChange)
438   Вызывает Private::CollectChangedDeltas(Mesh, *SourceMorphTargetAttribute, OldDeltas, MorphTargetName, *OutDeltaChange)
```

<a id="sym-669966"></a>

## SkeletalMeshToolsHelper::MirrorMorphTargetOnMesh::__anona4ed08020602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletalMeshToolsHelper.cpp, строка 402 · function

```
SkeletalMeshToolsHelper::MirrorMorphTargetOnMesh::__anona4ed08020602(int32 VertID)
```

Лямбда AST · строки 402–434

```
401 Захват лямбды — [&]
403 Если (!Mesh.IsVertex(VertID))
405   Завершает вызов без значения
408 Объявляет — FVector Position = Mesh.GetVertex(VertID);
410 Объявляет — FVector Delta;
411 Вызывает SourceMorphTargetAttribute->GetValue(VertID, Delta)
413 Объявляет — constexpr bool bForceSameSizeWithGaps = true;
414 Объявляет — TArray<int32> MirroredVertID;
415 Вызывает Symmetry.GetMirrorVertexROI({VertID}, MirroredVertID, bForceSameSizeWithGaps)
419 Если (MirroredVertID[0] == INDEX_NONE)
421   Объявляет — TArray<FVector> ConstrainedPosition;
422   Вызывает ConstrainedPosition.Add(Position + Delta)
423   Вызывает Symmetry.ApplySymmetryPlaneConstraints({VertID}, ConstrainedPosition)
425   Записывает в Delta значение ConstrainedPosition[0] - Position
426   Вызывает SourceMorphTargetAttribute->SetValue(VertID, Delta)
428 Иначе
428   Если (Position.X >= 0)
431     Объявляет — FVector MirroredDelta = Symmetry.GetMirroredAxis(Delta);
432     Вызывает SourceMorphTargetAttribute->SetValue(MirroredVertID[0], MirroredDelta)
```

<a id="sym-669967"></a>

## SkeletonEditingTool::FRefSkeletonChange::FRefSkeletonChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 46 · function

```
SkeletonEditingTool::FRefSkeletonChange::FRefSkeletonChange(const USkeletonEditingTool * InTool)
```

AST · строки 46–52

```
47 Инициализирует — : FToolCommandChange() , PreChangeSkeleton(InTool->Modifier->GetReferenceSkeleton()) , PreBoneTracker(InTool->Modifier->GetBoneIndexTracker()) , PostChangeSkeleton(InTool->Modifier->GetReferenceSkeleton()) , PostBoneTracker(InTool->Modifier->GetBoneIndexTracker())
52 Пустое тело функции.
```

<a id="sym-669968"></a>

## SkeletonEditingTool::FRefSkeletonChange::StoreSkeleton

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 54 · function

```
void SkeletonEditingTool::FRefSkeletonChange::StoreSkeleton(const USkeletonEditingTool * InTool)
```

AST · строки 54–58

```
56 Записывает в PostChangeSkeleton значение InTool->Modifier->GetReferenceSkeleton()
57 Записывает в PostBoneTracker значение InTool->Modifier->GetBoneIndexTracker()
```

<a id="sym-669969"></a>

## SkeletonEditingTool::FRefSkeletonChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 60 · function

```
void SkeletonEditingTool::FRefSkeletonChange::Apply(UObject * Object)
```

AST · строки 60–65

```
62 Объявляет — USkeletonEditingTool* Tool = CastChecked<USkeletonEditingTool>(Object);
63 Вызывает Tool->Modifier->ExternalUpdate(PostChangeSkeleton, PostBoneTracker)
64 Вызывает Tool->UpdateGizmo()
```

<a id="sym-669970"></a>

## SkeletonEditingTool::FRefSkeletonChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 67 · function

```
void SkeletonEditingTool::FRefSkeletonChange::Revert(UObject * Object)
```

AST · строки 67–72

```
69 Объявляет — USkeletonEditingTool* Tool = CastChecked<USkeletonEditingTool>(Object);
70 Вызывает Tool->Modifier->ExternalUpdate(PreChangeSkeleton, PreBoneTracker)
71 Вызывает Tool->UpdateGizmo()
```

<a id="sym-669971"></a>

## FSkeletonEditingToolCommands::FSkeletonEditingToolCommands

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 77 · function

```
FSkeletonEditingToolCommands::FSkeletonEditingToolCommands()
```

AST · строки 77–86

```
78 Инициализирует — : TCommands<FSkeletonEditingToolCommands> ( TEXT("SkeletonEditingTool"), NSLOCTEXT("Contexts", "SkeletonEditingToolCommands", "Skeleton Editing Tool Commands"), NAME_None, FAppStyle::GetAppStyleSetName() )
85 Пустое тело функции.
```

<a id="sym-669972"></a>

## FSkeletonEditingToolCommands::RegisterCommands

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 88 · function

```
void FSkeletonEditingToolCommands::RegisterCommands()
```

AST с фрагментами · строки 88–118

```
90 Вызывает UI_COMMAND(NewBone, "New Bone", "Add new Bone.", EUserInterfaceActionType::Button, FInputChord(EKeys::N, EModifierKey::Control))
91 Вызывает UI_COMMAND(RemoveBone, "Remove Bone", "Remove selected bone(s).", EUserInterfaceActionType::Button, FInputChord(EKeys::Delete), FInputChord(EKeys::BackSpace))
92 Вызывает UI_COMMAND(UnParentBone, "Unparent Bone", "Unparent selected bone(s).", EUserInterfaceActionType::Button, FInputChord(EKeys::P, EModifierKey::Shift))
94 Вызывает UI_COMMAND(RenameBone, "Rename Bone", "Rename the selected bone.", EUserInterfaceActionType::Button, FInputChord(EKeys::F2))
95 Вызывает UI_COMMAND(SearchAndReplace, "Search and Replace", "Search and Replace the selected bone(s) name(s).", EUserInterfaceActionType::Button, FInputChord())
96 Вызывает UI_COMMAND(AddPrefix, "Add Prefix", "Add a prefix to the selected bone(s) name(s).", EUserInterfaceActionType::Button, FInputChord())
97 Вызывает UI_COMMAND(AddSuffix, "Add Suffix", "Add a suffix to the selected bone(s) name(s).", EUserInterfaceActionType::Button, FInputChord())
99 Вызывает UI_COMMAND(CopyBones, "Copy Bone(s)", "Copy selected bone(s).", EUserInterfaceActionType::Button, FInputChord(EKeys::C, EModifierKey::Control))
100 Вызывает UI_COMMAND(PasteBonesLocal, "Paste Bone(s) Local", "Paste bone(s) using the local transform of the copied bones.", EUserInterfaceActionType::Button, FInputChord(EKeys::V, EModifierKey::Control))
101 Вызывает UI_COMMAND(PasteBonesGlobal, "Paste Bone(s) Global", "Paste bone(s) using the global transform of the copied bones.", EUserInterfaceActionType::Button, FInputChord(EKeys::V, EModifierKey::Control | EModifierKey::Shift))
103 Вызывает UI_COMMAND(CopyBoneTransforms, "Copy Bone Transform(s)", "Copy selected bone(s) transforms.", EUserInterfaceActionType::Button, FInputChord(EKeys::C, EModifierKey::Control | EModifierKey::Shift))
104 Вызывает UI_COMMAND(PasteBoneTransformsLocal, "Paste Bone Transform(s) Local", "Paste local bone transform(s) to the selected bones.", EUserInterfaceActionType::Button, FInputChord(EKeys::V, EModifierKey::Control | EModifierKey::Alt))
105 Вызывает UI_COMMAND(PasteBoneTransformsGlobal, "Paste Bone Transform(s) Global", "Paste global bone transfrom(s) to the selected bones.", EUserInterfaceActionType::Button, FInputChord(EKeys::V, EModifierKey::Control | EModifierKey::Shift | EModifierKey::Alt))
107 Вызывает UI_COMMAND(DuplicateBones, "Duplicate Bone(s)", "Duplicate selected bone(s).", EUserInterfaceActionType::Button, FInputChord(EKeys::D, EModifierKey::Control))
109 Вызывает UI_COMMAND(ImportBonesFromAssignedSkeleton, "Import Bones from Assigned Skeleton", "Adds bones present in the assigned Skeleton asset but missing in this mesh's skeleton, " "merging hierarchies with the assigned skeleton's root taking precedence.", EUserInterfaceActionType::Button, FInputChord())
115 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UI_COMMAND(PasteBones, "Paste Bone(s) DEPRECATED", "Paste selected bone(s) DEPRECATED, instead use PasteBonesLocal.", EUserInterfaceActionType::Button, FInputChord());
117 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-669973"></a>

## USkeletonEditingToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 125 · function

```
bool USkeletonEditingToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 125–128

```
127 Возвращает SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements()) == 1
```

<a id="sym-669974"></a>

## USkeletonEditingToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 130 · function

```
const FToolTargetTypeRequirements & USkeletonEditingToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 130–138

```
132 Объявляет — static const FToolTargetTypeRequirements TypeRequirements({ UPrimitiveComponentBackedTarget::StaticClass(), USkeletonProvider::StaticClass(), USkeletonCommitter::StaticClass() });
137 Возвращает TypeRequirements
```

<a id="sym-669975"></a>

## USkeletonEditingToolBuilder::BuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 140 · function

```
UInteractiveTool * USkeletonEditingToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 140–149

```
142 Объявляет — USkeletonEditingTool* NewTool = NewObject<USkeletonEditingTool>(SceneState.ToolManager);
144 Объявляет — UToolTarget* Target = SceneState.TargetManager->BuildFirstSelectedTargetable(SceneState, GetTargetRequirements());
145 Вызывает NewTool->SetTarget(Target)
146 Вызывает NewTool->Init(SceneState)
148 Возвращает NewTool
```

<a id="sym-669976"></a>

## USkeletonEditingTool::Init

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 155 · function

```
void USkeletonEditingTool::Init(const FToolBuilderState & InSceneState)
```

AST · строки 155–163

```
157 Записывает в TargetWorld значение InSceneState.World
159 Объявляет — const UContextObjectStore* ContextObjectStore = InSceneState.ToolManager->GetContextObjectStore();
160 Записывает в ViewContext значение ContextObjectStore->FindContext<UGizmoViewContext>()
161 Записывает в GizmoContext значение ContextObjectStore->FindContext<USkeletalMeshGizmoContextObjectBase>()
162 Записывает в EditorContext значение ContextObjectStore->FindContext<USkeletalMeshEditorContextObjectBase>()
```

<a id="sym-669977"></a>

## USkeletonEditingTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 165 · function

```
void USkeletonEditingTool::Setup()
```

AST · строки 165–192

```
167 Вызывает Super::Setup()
169 Объявляет — const IPrimitiveComponentBackedTarget* PrimitiveComponentTarget = Cast<IPrimitiveComponentBackedTarget>(Target);
170 Объявляет — ISkeletonCommitter* SkeletonCommitter = CastChecked<ISkeletonCommitter>(Target);
171 Объявляет — UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(PrimitiveComponentTarget->GetOwnerComponent());
173 Если (ISkeletalMeshBackedTarget* SkeletalMeshBackedTarget = Cast<ISkeletalMeshBackedTarget>(Target))
176   Записывает в WeakMesh значение SkeletalMeshBackedTarget->GetSkeletalMesh()
179 Вызывает SetupModifier(SkeletonCommitter)
180 Вызывает SetupPreviewMesh()
181 Вызывает SetupProperties()
182 Вызывает SetupBehaviors()
183 Вызывает SetupGizmo(Component)
184 Вызывает SetupWatchers()
185 Вызывает SetupComponentsSelection()
187 Если (EditorContext.IsValid())
189   Вызывает EditorContext->HideSkeleton()
190   Вызывает EditorContext->BindTo(this)
```

<a id="sym-669978"></a>

## USkeletonEditingTool::SetupModifier

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 194 · function

```
void USkeletonEditingTool::SetupModifier(ISkeletonCommitter * InCommitter)
```

AST · строки 194–198

```
196 Записывает в Modifier значение NewObject<USkeletonModifier>(this)
197 Вызывает InCommitter->SetupSkeletonModifier(Modifier)
```

<a id="sym-669979"></a>

## USkeletonEditingTool::SetupPreviewMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 200 · function

```
void USkeletonEditingTool::SetupPreviewMesh()
```

AST · строки 200–250

```
202 Записывает в PreviewMesh значение NewObject<UPreviewMesh>(this)
203 Записывает в PreviewMesh->bBuildSpatialDataStructure значение true
204 Вызывает PreviewMesh->CreateInWorld(TargetWorld.Get(), FTransform::Identity)
206 Вызывает PreviewMesh->SetTransform(UE::ToolTarget::GetLocalToWorldTransform(Target))
208 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(PreviewMesh, Target)
212 Объявляет — FDynamicMesh3 FullMesh = UE::ToolTarget::GetDynamicMeshCopy(Target);
213 Объявляет — bool bShouldUseFullMesh = true;
214 Если (EditorContext.IsValid())
216   Объявляет — const TArray<int32>& IsolatedTriangles = EditorContext->GetIsolatedTriangles();
217   Если (!IsolatedTriangles.IsEmpty())
219     Объявляет — UE::Geometry::FDynamicSubmesh3 Submesh(&FullMesh, IsolatedTriangles);
220     Вызывает PreviewMesh->ReplaceMesh(Submesh.GetSubmesh())
221     Записывает в bShouldUseFullMesh значение false
225 Если (bShouldUseFullMesh)
227   Вызывает PreviewMesh->ReplaceMesh(MoveTemp(FullMesh))
231 Вызывает SkeletalMeshToolsHelper::SetupPreviewTangentMode(Cast<UDynamicMeshComponent>(PreviewMesh->GetRootComponent()))
234 Объявляет — const FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
235 Вызывает PreviewMesh->SetMaterials(MaterialSet.Materials)
238 Объявляет — UMaterialInterface* SelectionMaterial = ToolSetupUtil::GetSelectionMaterial(FLinearColor::Yellow, GetToolManager());
239 Если (SelectionMaterial != nullptr)
241   Вызывает PreviewMesh->SetSecondaryRenderMaterial(SelectionMaterial)
245 Объявляет — UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(PreviewMesh->GetRootComponent());
246 Вызывает DynamicMeshComponent->SetVertexColorSpaceTransformMode(EDynamicMeshVertexColorTransformMode::LinearToSRGB)
249 Вызывает UE::ToolTarget::HideSourceObject(Target)
```

<a id="sym-669980"></a>

## USkeletonEditingTool::SetupProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 252 · function

```
void USkeletonEditingTool::SetupProperties()
```

AST · строки 252–276

```
254 Вызывает ToolPropertyObjects.Add(this)
256 Записывает в ProjectionProperties значение NewObject<UProjectionProperties>()
257 Вызывает ProjectionProperties->Initialize(this, PreviewMesh)
258 Вызывает ProjectionProperties->RestoreProperties(this)
259 Вызывает AddToolPropertySource(ProjectionProperties)
261 Записывает в MirroringProperties значение NewObject<UMirroringProperties>()
262 Вызывает MirroringProperties->Initialize(this)
263 Вызывает MirroringProperties->RestoreProperties(this)
264 Вызывает AddToolPropertySource(MirroringProperties)
266 Записывает в OrientingProperties значение NewObject<UOrientingProperties>()
267 Вызывает OrientingProperties->Initialize(this)
268 Вызывает OrientingProperties->RestoreProperties(this)
269 Вызывает AddToolPropertySource(OrientingProperties)
271 Записывает в Properties значение NewObject<USkeletonEditingProperties>()
272 Вызывает Properties->Initialize(this)
273 Записывает в Properties->Name значение GetCurrentBone()
274 Вызывает Properties->RestoreProperties(this)
275 Вызывает AddToolPropertySource(Properties)
```

<a id="sym-669981"></a>

## USkeletonEditingTool::SetupBehaviors

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 278 · function

```
void USkeletonEditingTool::SetupBehaviors()
```

AST · строки 278–290

```
280 Объявляет — UClickDragInputBehavior* ClickDragBehavior = NewObject<UClickDragInputBehavior>(this);
281 Вызывает ClickDragBehavior->Initialize(this)
282 Вызывает ClickDragBehavior->Modifiers.RegisterModifier(AddToSelectionModifier, FInputDeviceState::IsShiftKeyDown)
283 Вызывает ClickDragBehavior->Modifiers.RegisterModifier(ToggleSelectionModifier, FInputDeviceState::IsCtrlKeyDown)
285 Вызывает ClickDragBehavior->SetAllowsCaptureStealing(TAttribute<bool>::CreateLambda([this] { return Operation == EEditingOperation::Select; }))
289 Вызывает AddInputBehavior(ClickDragBehavior)
```

<a id="sym-669982"></a>

## USkeletonEditingTool::SetupBehaviors::__anonf9e9ff760102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 286 · function

```
USkeletonEditingTool::SetupBehaviors::__anonf9e9ff760102
```

Лямбда AST · строки 286–288

```
285 Захват лямбды — [this]
287 Возвращает Operation == EEditingOperation::Select
```

<a id="sym-669983"></a>

## USkeletonEditingTool::BuildTransformSource

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 292 · function

```
TScriptInterface<ITransformGizmoSource> USkeletonEditingTool::BuildTransformSource()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 292–295

```
294 Возвращает nullptr
```

<a id="sym-669984"></a>

## USkeletonEditingTool::SetupGizmo

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 297 · function

```
void USkeletonEditingTool::SetupGizmo(USceneComponent * InComponent)
```

AST · строки 297–352

```
299 Если (!GizmoContext.IsValid() || !InComponent)
301   Завершает вызов без значения
305 Объявляет — UGizmoLambdaStateTarget* NewTarget = NewObject<UGizmoLambdaStateTarget>(this);
306 Записывает в NewTarget->BeginUpdateFunction значение [this]() { if (GizmoWrapper && GizmoWrapper->CanInteract()) { TGuardValue OperationGuard(Operation, EEditingOperation::Transform); BeginChange(); } }
314 Записывает в NewTarget->EndUpdateFunction значение [this]() { if (GizmoWrapper && GizmoWrapper->CanInteract()) { TGuardValue OperationGuard(Operation, EEditingOperation::Transform); EndChange(); const IToolsContextQueriesAPI* ToolsContextQueries = GetToolManager()->GetPairedGizmoManager()->GetContextQueriesAPI(); check(ToolsContextQueries); if (ToolsContextQueries->GetCurrentCoordinateSystem() == EToolContextCoordinateSystem::World) { UpdateGizmo(); } } }
331 Записывает в GizmoWrapper значение GizmoContext->GetNewWrapper(GetToolManager(), this, NewTarget, BuildTransformSource())
332 Если (GizmoWrapper)
334   Записывает в GizmoWrapper->Component значение InComponent
335   Вызывает GizmoWrapper->Initialize()
339 Объявляет — IToolsContextQueriesAPI* ToolsContextQueries = GetToolManager()->GetPairedGizmoManager()->GetContextQueriesAPI();
340 Вызывает CoordinateSystemWatcher.Initialize( [ToolsContextQueries]() { check(ToolsContextQueries); return ToolsContextQueries->GetCurrentCoordinateSystem(); }, [this](EToolContextCoordinateSystem) { UpdateGizmo(); }, ToolsContextQueries->GetCurrentCoordinateSystem() )
```

<a id="sym-669985"></a>

## USkeletonEditingTool::SetupGizmo::__anonf9e9ff760202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 307 · function

```
USkeletonEditingTool::SetupGizmo::__anonf9e9ff760202()
```

Лямбда AST · строки 307–313

```
306 Захват лямбды — [this]
308 Если (GizmoWrapper && GizmoWrapper->CanInteract())
310   Объявляет — TGuardValue OperationGuard(Operation, EEditingOperation::Transform);
311   Вызывает BeginChange()
```

<a id="sym-669986"></a>

## USkeletonEditingTool::SetupGizmo::__anonf9e9ff760302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 315 · function

```
USkeletonEditingTool::SetupGizmo::__anonf9e9ff760302()
```

Лямбда AST · строки 315–328

```
314 Захват лямбды — [this]
316 Если (GizmoWrapper && GizmoWrapper->CanInteract())
318   Объявляет — TGuardValue OperationGuard(Operation, EEditingOperation::Transform);
319   Вызывает EndChange()
321   Объявляет — const IToolsContextQueriesAPI* ToolsContextQueries = GetToolManager()->GetPairedGizmoManager()->GetContextQueriesAPI();
322   Вызывает check(ToolsContextQueries)
323   Если (ToolsContextQueries->GetCurrentCoordinateSystem() == EToolContextCoordinateSystem::World)
325     Вызывает UpdateGizmo()
```

<a id="sym-669987"></a>

## USkeletonEditingTool::SetupGizmo::__anonf9e9ff760402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 342 · function

```
USkeletonEditingTool::SetupGizmo::__anonf9e9ff760402()
```

Лямбда AST · строки 342–345

```
341 Захват лямбды — [ToolsContextQueries]
343 Вызывает check(ToolsContextQueries)
344 Возвращает ToolsContextQueries->GetCurrentCoordinateSystem()
```

<a id="sym-669988"></a>

## USkeletonEditingTool::SetupGizmo::__anonf9e9ff760502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 347 · function

```
USkeletonEditingTool::SetupGizmo::__anonf9e9ff760502(EToolContextCoordinateSystem)
```

Лямбда AST · строки 347–349

```
346 Захват лямбды — [this]
348 Вызывает UpdateGizmo()
```

<a id="sym-669989"></a>

## USkeletonEditingTool::SetupWatchers

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 354 · function

```
void USkeletonEditingTool::SetupWatchers()
```

AST · строки 354–371

```
356 Вызывает SelectionWatcher.Initialize( [this]() { return this->Selection; }, [this](TArray<FName> InBoneNames) { UpdateGizmo(); if (NeedsNotification()) { GetNotifier()->Notify(InBoneNames, ESkeletalMeshNotifyType::BonesSelected); } }, this->Selection )
```

<a id="sym-669990"></a>

## USkeletonEditingTool::SetupWatchers::__anonf9e9ff760602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 358 · function

```
USkeletonEditingTool::SetupWatchers::__anonf9e9ff760602()
```

Лямбда AST · строки 358–360

```
357 Захват лямбды — [this]
359 Возвращает this->Selection
```

<a id="sym-669991"></a>

## USkeletonEditingTool::SetupWatchers::__anonf9e9ff760702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 362 · function

```
USkeletonEditingTool::SetupWatchers::__anonf9e9ff760702(TArray<FName> InBoneNames)
```

Лямбда AST · строки 362–368

```
361 Захват лямбды — [this]
363 Вызывает UpdateGizmo()
364 Если (NeedsNotification())
366   Вызывает GetNotifier()->Notify(InBoneNames, ESkeletalMeshNotifyType::BonesSelected)
```

<a id="sym-669992"></a>

## USkeletonEditingTool::SetupComponentsSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 373 · function

```
void USkeletonEditingTool::SetupComponentsSelection()
```

AST · строки 373–436

```
375 Объявляет — using namespace UE::Geometry;
377 Если (!PreviewMesh)
379   Завершает вызов без значения
383 Записывает в SelectionMechanic значение NewObject<UPolygonSelectionMechanic>(this)
384 Вызывает SelectionMechanic->Setup(this)
385 Вызывает SelectionMechanic->SetIsEnabled(false)
387 Вызывает SetToolPropertySourceEnabled(SelectionMechanic->Properties, false)
388 Вызывает SelectionMechanic->SetSelectionDragToolUpdateType(ESelectionDragToolUpdateType::OnRelease)
389 Записывает в SelectionMechanic->Properties->bDisplayPolygroupReliantControls значение false
391 Записывает в SelectionMechanic->Properties->bSelectVertices значение false
392 Записывает в SelectionMechanic->Properties->bSelectEdges значение false
393 Записывает в SelectionMechanic->Properties->bSelectFaces значение true
394 Вызывает SelectionMechanic->SetShowSelectableCorners(true)
397 Записывает в SelectionMechanic->PolyEdgesRenderer.PointColor значение FLinearColor(0.78f, 0.f, 0.78f)
398 Записывает в SelectionMechanic->PolyEdgesRenderer.PointSize значение 5.0f
399 Записывает в SelectionMechanic->PolyEdgesRenderer.DepthBias значение 0.01f
401 Записывает в SelectionMechanic->HilightRenderer.PointColor значение FLinearColor::Red
402 Записывает в SelectionMechanic->HilightRenderer.PointSize значение 10.0f
404 Записывает в SelectionMechanic->SelectionRenderer.LineThickness значение 0.0f
405 Записывает в SelectionMechanic->SelectionRenderer.DepthBias значение 0.01f
406 Записывает в SelectionMechanic->SelectionRenderer.PointColor значение FLinearColor::Yellow
407 Записывает в SelectionMechanic->SelectionRenderer.PointSize значение 5.0f
408 Вызывает SelectionMechanic->SetShowEdges(false)
411 Вызывает PreviewMesh->ProcessMesh([this](const FDynamicMesh3& Mesh) { Topology = MakeUnique<FTriangleGroupTopology>(&Mesh, true); SelectionMechanic->Initialize(&Mesh, FTransform::Identity, TargetWorld.Get(), Topology.Get(), [this]() { return PreviewMesh->GetSpatial(); }); })
422 Вызывает PreviewMesh->EnableSecondaryTriangleBuffers([this](const FDynamicMesh3* Mesh, int32 TriangleID) { return Properties->bEnableComponentSelection && SelectionMechanic->Properties->bSelectFaces && SelectionMechanic->GetActiveSelection().IsSelectedTriangle(Mesh, Topology.Get(), TriangleID); })
428 Вызывает SelectionMechanic->OnSelectionChanged.AddWeakLambda(this, [this]() { PreviewMesh->FastNotifySecondaryTrianglesChanged(); })
432 Вызывает SelectionMechanic->OnFaceSelectionPreviewChanged.AddWeakLambda(this, [this]() { PreviewMesh->FastNotifySecondaryTrianglesChanged(); })
```

<a id="sym-669993"></a>

## USkeletonEditingTool::SetupComponentsSelection::__anonf9e9ff760802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 412 · function

```
USkeletonEditingTool::SetupComponentsSelection::__anonf9e9ff760802(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 412–419

```
411 Захват лямбды — [this]
413 Записывает в Topology значение MakeUnique<FTriangleGroupTopology>(&Mesh, true)
414 Вызывает SelectionMechanic->Initialize(&Mesh, FTransform::Identity, TargetWorld.Get(), Topology.Get(), [this]() { return PreviewMesh->GetSpatial(); })
```

<a id="sym-669994"></a>

## USkeletonEditingTool::SetupComponentsSelection::__anonf9e9ff760802::__anonf9e9ff760902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 418 · function

```
USkeletonEditingTool::SetupComponentsSelection::__anonf9e9ff760802::__anonf9e9ff760902()
```

Лямбда AST · строки 418–418

```
418 Захват лямбды — [this]
418 Возвращает PreviewMesh->GetSpatial()
```

<a id="sym-669995"></a>

## USkeletonEditingTool::SetupComponentsSelection::__anonf9e9ff760a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 423 · function

```
USkeletonEditingTool::SetupComponentsSelection::__anonf9e9ff760a02(const FDynamicMesh3* Mesh, int32 TriangleID)
```

Лямбда AST · строки 423–427

```
422 Захват лямбды — [this]
424 Возвращает Properties->bEnableComponentSelection && SelectionMechanic->Properties->bSelectFaces && SelectionMechanic->GetActiveSelection().IsSelectedTriangle(Mesh, Topology.Get(), TriangleID)
```

<a id="sym-669996"></a>

## USkeletonEditingTool::SetupComponentsSelection::__anonf9e9ff760b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 429 · function

```
USkeletonEditingTool::SetupComponentsSelection::__anonf9e9ff760b02()
```

Лямбда AST · строки 429–431

```
428 Захват лямбды — [this]
430 Вызывает PreviewMesh->FastNotifySecondaryTrianglesChanged()
```

<a id="sym-669997"></a>

## USkeletonEditingTool::SetupComponentsSelection::__anonf9e9ff760c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 433 · function

```
USkeletonEditingTool::SetupComponentsSelection::__anonf9e9ff760c02()
```

Лямбда AST · строки 433–435

```
432 Захват лямбды — [this]
434 Вызывает PreviewMesh->FastNotifySecondaryTrianglesChanged()
```

<a id="sym-669998"></a>

## USkeletonEditingTool::UpdateGizmo

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 438 · function

```
void USkeletonEditingTool::UpdateGizmo() const
```

AST · строки 438–490

```
440 Если (!GizmoWrapper)
442   Завершает вызов без значения
445 Вызывает GizmoWrapper->Initialize()
447 Объявляет — const bool bUseGizmo = !Properties->bEnableComponentSelection && (Operation == EEditingOperation::Select || Operation == EEditingOperation::Transform);
448 Если (Selection.IsEmpty() || !bUseGizmo)
450   Завершает вызов без значения
453 Объявляет — const IToolsContextQueriesAPI* ToolsContextQueries = GetToolManager()->GetPairedGizmoManager()->GetContextQueriesAPI();
454 Объявляет — const bool bWorld = ToolsContextQueries->GetCurrentCoordinateSystem() == EToolContextCoordinateSystem::World;
456 Объявляет — const TArray<int32> BoneIndexes = GetSelectedBoneIndexes();
457 Объявляет — FTransform InitTransform = Modifier->GetTransform(BoneIndexes.Last(), true);
458 Если (bWorld)
460   Записывает в InitTransform значение FTransform(FQuat::Identity, InitTransform.GetTranslation(), InitTransform.GetScale3D())
462 Вызывает GizmoWrapper->Initialize(InitTransform, ToolsContextQueries->GetCurrentCoordinateSystem())
464 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = Modifier->GetReferenceSkeleton();
465 Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = ReferenceSkeleton.GetRawRefBoneInfo();
466 Перебор — for (const int32 BoneIndex: BoneIndexes)
468   Если (BoneInfos.IsValidIndex(BoneIndex))
470     Объявляет — const FName BoneName = BoneInfos[BoneIndex].Name;
471     Объявляет — const int32 ParentBoneIndex = BoneInfos[BoneIndex].ParentIndex;
472     Объявляет — const FTransform& ParentGlobal = Modifier->GetTransform(ParentBoneIndex, true);
474     Вызывает GizmoWrapper->HandleBoneTransform( [this, BoneIndex, bWorld]() { return Modifier->GetTransform(BoneIndex, bWorld); }, [this, BoneName, ParentGlobal, bWorld](const FTransform& InNewTransform) { if (bWorld) { const FTransform NewLocal = InNewTransform.GetRelativeTransform(ParentGlobal); return Modifier->SetBoneTransform(BoneName, NewLocal, Properties->bUpdateChildren); } return Modifier->SetBoneTransform(BoneName, InNewTransform, Properties->bUpdateChildren); })
```

<a id="sym-669999"></a>

## USkeletonEditingTool::UpdateGizmo::__anonf9e9ff760d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 476 · function

```
USkeletonEditingTool::UpdateGizmo::__anonf9e9ff760d02()
```

Лямбда AST · строки 476–478

```
475 Захват лямбды — [this, BoneIndex, bWorld]
477 Возвращает Modifier->GetTransform(BoneIndex, bWorld)
```

<a id="sym-670000"></a>

## USkeletonEditingTool::UpdateGizmo::__anonf9e9ff760e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 480 · function

```
USkeletonEditingTool::UpdateGizmo::__anonf9e9ff760e02(const FTransform& InNewTransform)
```

Лямбда AST · строки 480–487

```
479 Захват лямбды — [this, BoneName, ParentGlobal, bWorld]
481 Если (bWorld)
483   Объявляет — const FTransform NewLocal = InNewTransform.GetRelativeTransform(ParentGlobal);
484   Возвращает Modifier->SetBoneTransform(BoneName, NewLocal, Properties->bUpdateChildren)
486 Возвращает Modifier->SetBoneTransform(BoneName, InNewTransform, Properties->bUpdateChildren)
```

