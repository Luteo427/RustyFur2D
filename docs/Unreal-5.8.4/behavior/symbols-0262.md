# Записи 261001–262000

[По модулям](README.md) · [Предыдущий том](symbols-0261.md) · [Следующий том](symbols-0263.md)

<a id="sym-261001"></a>

## UOffsetMeshSelectionTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/OffsetMeshSelectionTool.h, строка 130 · function

```
bool UOffsetMeshSelectionTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 130–130

```
130 Возвращает true
```

<a id="sym-261002"></a>

## UOffsetMeshSelectionTool::GetWorldSpaceFocusBox

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/OffsetMeshSelectionTool.h, строка 133 · prototype

```
UE_API FBox UOffsetMeshSelectionTool::GetWorldSpaceFocusBox()
```

[Разбор связанной реализации](symbols-0261.md#sym-260010)

Комментарий исходника

```
IInteractiveToolCameraFocusAPI implementation
```

<a id="sym-261003"></a>

## UOffsetMeshSelectionTool::UpdateVisualizationSettings

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/OffsetMeshSelectionTool.h, строка 173 · prototype

```
UE_API void UOffsetMeshSelectionTool::UpdateVisualizationSettings()
```

[Разбор связанной реализации](symbols-0261.md#sym-260011)

<a id="sym-261004"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Properties/MeshAnalysisProperties.h, строка 14 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

Комментарий исходника

```
predeclarations
```

<a id="sym-261005"></a>

## UMeshAnalysisProperties::Update

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Properties/MeshAnalysisProperties.h, строка 32 · prototype

```
UE_API void UMeshAnalysisProperties::Update(const FDynamicMesh3 & Mesh,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0261.md#sym-260014)

<a id="sym-261006"></a>

## URevolveBoundaryToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveBoundaryTool.h, строка 30 · prototype

```
UE_API USingleSelectionMeshEditingTool * URevolveBoundaryToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0261.md#sym-260015)

<a id="sym-261007"></a>

## URevolveBoundaryToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveBoundaryTool.h, строка 31 · prototype

```
UE_API bool URevolveBoundaryToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0261.md#sym-260016)

<a id="sym-261008"></a>

## URevolveBoundaryOperatorFactory::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveBoundaryTool.h, строка 41 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> URevolveBoundaryOperatorFactory::MakeNewOperator()
```

Реализация для этой записи пока не установлена.

<a id="sym-261009"></a>

## URevolveBoundaryToolProperties::GetCapFillMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveBoundaryTool.h, строка 74 · function

```
ERevolvePropertiesCapFillMode URevolveBoundaryToolProperties::GetCapFillMode() const
```

AST · строки 74–77

```
76 Возвращает CapFillMode
```

<a id="sym-261010"></a>

## URevolveBoundaryTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveBoundaryTool.h, строка 91 · prototype

```
UE_API bool URevolveBoundaryTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260027)

<a id="sym-261011"></a>

## URevolveBoundaryTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveBoundaryTool.h, строка 93 · prototype

```
UE_API void URevolveBoundaryTool::Setup()
```

[Разбор связанной реализации](symbols-0261.md#sym-260019)

<a id="sym-261012"></a>

## URevolveBoundaryTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveBoundaryTool.h, строка 94 · prototype

```
UE_API void URevolveBoundaryTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0261.md#sym-260031)

<a id="sym-261013"></a>

## URevolveBoundaryTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveBoundaryTool.h, строка 96 · prototype

```
UE_API void URevolveBoundaryTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0261.md#sym-260034)

<a id="sym-261014"></a>

## URevolveBoundaryTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveBoundaryTool.h, строка 97 · prototype

```
UE_API void URevolveBoundaryTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0261.md#sym-260033)

<a id="sym-261015"></a>

## URevolveBoundaryTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveBoundaryTool.h, строка 98 · prototype

```
UE_API void URevolveBoundaryTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0261.md#sym-260035)

<a id="sym-261016"></a>

## URevolveBoundaryTool::OnUpdateModifierState

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveBoundaryTool.h, строка 100 · prototype

```
UE_API void URevolveBoundaryTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0261.md#sym-260024)

<a id="sym-261017"></a>

## URevolveBoundaryTool::GenerateAsset

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveBoundaryTool.h, строка 128 · prototype

```
UE_API void URevolveBoundaryTool::GenerateAsset(const FDynamicMeshOpResult & Result)
```

[Разбор связанной реализации](symbols-0261.md#sym-260032)

<a id="sym-261018"></a>

## URevolveBoundaryTool::UpdateRevolutionAxis

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveBoundaryTool.h, строка 129 · prototype

```
UE_API void URevolveBoundaryTool::UpdateRevolutionAxis()
```

[Разбор связанной реализации](symbols-0261.md#sym-260028)

<a id="sym-261019"></a>

## URevolveBoundaryTool::StartPreview

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveBoundaryTool.h, строка 130 · prototype

```
UE_API void URevolveBoundaryTool::StartPreview()
```

[Разбор связанной реализации](symbols-0261.md#sym-260029)

<a id="sym-261020"></a>

## URevolveBoundaryTool::IsHitByClick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveBoundaryTool.h, строка 133 · prototype

```
UE_API FInputRayHit URevolveBoundaryTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0261.md#sym-260025)

Комментарий исходника

```
IClickBehaviorTarget API
```

<a id="sym-261021"></a>

## URevolveBoundaryTool::OnClicked

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveBoundaryTool.h, строка 134 · prototype

```
UE_API void URevolveBoundaryTool::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0261.md#sym-260026)

<a id="sym-261022"></a>

## URevolveSplineToolProperties::GetCapFillMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveSplineTool.h, строка 85 · function

```
ERevolvePropertiesCapFillMode URevolveSplineToolProperties::GetCapFillMode() const
```

AST · строки 85–88

```
87 Возвращает CapFillMode
```

<a id="sym-261023"></a>

## URevolveSplineToolActionPropertySet::Initialize

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveSplineTool.h, строка 104 · function

```
void URevolveSplineToolActionPropertySet::Initialize(URevolveSplineTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–104

```
104 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-261024"></a>

## URevolveSplineToolActionPropertySet::PostAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveSplineTool.h, строка 105 · prototype

```
UE_API void URevolveSplineToolActionPropertySet::PostAction(ERevolveSplineToolAction Action)
```

[Разбор связанной реализации](symbols-0261.md#sym-260050)

<a id="sym-261025"></a>

## URevolveSplineToolActionPropertySet::ResetAxis

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveSplineTool.h, строка 109 · function

```
void URevolveSplineToolActionPropertySet::ResetAxis()
```

Передаёт управление PostAction с аргументами ERevolveSplineToolAction::ResetAxis. Сам вызов записан как отдельная инструкция.

AST · строки 109–109

```
109 Вызывает PostAction(ERevolveSplineToolAction::ResetAxis)
```

<a id="sym-261026"></a>

## URevolveSplineTool::RequestAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveSplineTool.h, строка 123 · prototype

```
UE_API void URevolveSplineTool::RequestAction(ERevolveSplineToolAction ActionType)
```

[Разбор связанной реализации](symbols-0261.md#sym-260048)

<a id="sym-261027"></a>

## URevolveSplineTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveSplineTool.h, строка 126 · prototype

```
UE_API void URevolveSplineTool::Setup()
```

[Разбор связанной реализации](symbols-0261.md#sym-260036)

Комментарий исходника

```
UInteractiveTool
```

<a id="sym-261028"></a>

## URevolveSplineTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveSplineTool.h, строка 127 · prototype

```
UE_API void URevolveSplineTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0261.md#sym-260043)

<a id="sym-261029"></a>

## URevolveSplineTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveSplineTool.h, строка 128 · prototype

```
UE_API void URevolveSplineTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0261.md#sym-260041)

<a id="sym-261030"></a>

## URevolveSplineTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveSplineTool.h, строка 129 · prototype

```
UE_API void URevolveSplineTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0261.md#sym-260042)

<a id="sym-261031"></a>

## URevolveSplineTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveSplineTool.h, строка 130 · prototype

```
UE_API void URevolveSplineTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0261.md#sym-260040)

<a id="sym-261032"></a>

## URevolveSplineTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveSplineTool.h, строка 133 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> URevolveSplineTool::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory
```

<a id="sym-261033"></a>

## URevolveSplineTool::GeneratedAssetBaseName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveSplineTool.h, строка 135 · prototype

```
UE_API FString URevolveSplineTool::GeneratedAssetBaseName() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260044)

<a id="sym-261034"></a>

## URevolveSplineTool::TransactionName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveSplineTool.h, строка 136 · prototype

```
UE_API FText URevolveSplineTool::TransactionName() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260045)

<a id="sym-261035"></a>

## URevolveSplineTool::OnSplineUpdate

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveSplineTool.h, строка 140 · prototype

```
UE_API void URevolveSplineTool::OnSplineUpdate()
```

[Разбор связанной реализации](symbols-0261.md#sym-260039)

Комментарий исходника

```
Update the profile curve and fit plane from spline
```

<a id="sym-261036"></a>

## URevolveSplineTool::HandleOperatorTransform

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveSplineTool.h, строка 143 · function

```
FTransform3d URevolveSplineTool::HandleOperatorTransform(const FDynamicMeshOpResult & OpResult)
```

AST · строки 143–146

```
145 Возвращает OpResult.Transform
```

<a id="sym-261037"></a>

## URevolveSplineTool::UpdateRevolutionAxis

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveSplineTool.h, строка 167 · prototype

```
UE_API void URevolveSplineTool::UpdateRevolutionAxis()
```

[Разбор связанной реализации](symbols-0261.md#sym-260047)

<a id="sym-261038"></a>

## URevolveSplineTool::ResetAxis

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveSplineTool.h, строка 169 · prototype

```
UE_API void URevolveSplineTool::ResetAxis()
```

[Разбор связанной реализации](symbols-0261.md#sym-260038)

<a id="sym-261039"></a>

## URevolveSplineToolBuilder::BuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveSplineTool.h, строка 184 · prototype

```
UE_API UInteractiveTool * URevolveSplineToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0261.md#sym-260049)

Комментарий исходника

```
@return new Tool instance initialized with selected spline source(s)
```

<a id="sym-261040"></a>

## URevolveSplineToolBuilder::GetSupportedSplineCountRange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/RevolveSplineTool.h, строка 186 · function

```
UE::Geometry::FIndex2i URevolveSplineToolBuilder::GetSupportedSplineCountRange() const
```

Возвращает результат UE::Geometry::FIndex2i с аргументами 1, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает UE::Geometry::FIndex2i(1, 1)
```

<a id="sym-261041"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 14 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-261042"></a>

## USeamSculptToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 25 · prototype

```
UE_API UMeshSurfacePointTool * USeamSculptToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0261.md#sym-260051)

<a id="sym-261043"></a>

## USeamSculptToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 26 · prototype

```
UE_API bool USeamSculptToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0261.md#sym-260052)

<a id="sym-261044"></a>

## USeamSculptTool::USeamSculptTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 68 · prototype

```
UE_API USeamSculptTool::USeamSculptTool()
```

[Разбор связанной реализации](symbols-0261.md#sym-260055)

<a id="sym-261045"></a>

## USeamSculptTool::SetWorld

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 70 · prototype

```
UE_API void USeamSculptTool::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0261.md#sym-260054)

<a id="sym-261046"></a>

## USeamSculptTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 72 · prototype

```
UE_API void USeamSculptTool::Setup()
```

[Разбор связанной реализации](symbols-0261.md#sym-260056)

<a id="sym-261047"></a>

## USeamSculptTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 73 · prototype

```
UE_API void USeamSculptTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0261.md#sym-260060)

<a id="sym-261048"></a>

## USeamSculptTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 74 · prototype

```
UE_API void USeamSculptTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0261.md#sym-260070)

<a id="sym-261049"></a>

## USeamSculptTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 76 · function

```
bool USeamSculptTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–76

```
76 Возвращает true
```

<a id="sym-261050"></a>

## USeamSculptTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 77 · function

```
bool USeamSculptTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–77

```
77 Возвращает true
```

<a id="sym-261051"></a>

## USeamSculptTool::OnBeginDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 80 · prototype

```
UE_API void USeamSculptTool::OnBeginDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0261.md#sym-260061)

Комментарий исходника

```
UBaseBrushTool overrides
```

<a id="sym-261052"></a>

## USeamSculptTool::OnUpdateDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 81 · prototype

```
UE_API void USeamSculptTool::OnUpdateDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0261.md#sym-260062)

<a id="sym-261053"></a>

## USeamSculptTool::OnEndDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 82 · prototype

```
UE_API void USeamSculptTool::OnEndDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0261.md#sym-260063)

<a id="sym-261054"></a>

## USeamSculptTool::OnUpdateHover

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 83 · prototype

```
UE_API bool USeamSculptTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0261.md#sym-260064)

<a id="sym-261055"></a>

## USeamSculptTool::SupportsBrushAdjustmentInput

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 84 · function

```
bool USeamSculptTool::SupportsBrushAdjustmentInput()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 84–84

```
84 Возвращает false
```

<a id="sym-261056"></a>

## USeamSculptTool::IsInputSelectionValidOnOutput

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 87 · function

```
bool USeamSculptTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–90

```
89 Возвращает true
```

<a id="sym-261057"></a>

## USeamSculptTool::ApplyStamp

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 94 · prototype

```
UE_API void USeamSculptTool::ApplyStamp(const FBrushStampData & Stamp)
```

[Разбор связанной реализации](symbols-0261.md#sym-260067)

<a id="sym-261058"></a>

## USeamSculptTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 96 · prototype

```
UE_API void USeamSculptTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0261.md#sym-260059)

<a id="sym-261059"></a>

## USeamSculptTool::InitPreviewGeometry

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 112 · prototype

```
UE_API void USeamSculptTool::InitPreviewGeometry()
```

[Разбор связанной реализации](symbols-0261.md#sym-260068)

<a id="sym-261060"></a>

## USeamSculptTool::UpdatePreviewGeometry

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 113 · prototype

```
UE_API void USeamSculptTool::UpdatePreviewGeometry()
```

[Разбор связанной реализации](symbols-0261.md#sym-260069)

<a id="sym-261061"></a>

## USeamSculptTool::UpdateCurrentDrawPath

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 123 · prototype

```
UE_API void USeamSculptTool::UpdateCurrentDrawPath()
```

[Разбор связанной реализации](symbols-0261.md#sym-260065)

<a id="sym-261062"></a>

## USeamSculptTool::CreateSeamAlongPath

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SeamSculptTool.h, строка 126 · prototype

```
UE_API void USeamSculptTool::CreateSeamAlongPath()
```

[Разбор связанной реализации](symbols-0261.md#sym-260071)

<a id="sym-261063"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SelfUnionMeshesTool.h, строка 17 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

Комментарий исходника

```
predeclarations
```

<a id="sym-261064"></a>

## USelfUnionMeshesTool::USelfUnionMeshesTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SelfUnionMeshesTool.h, строка 66 · function

```
USelfUnionMeshesTool::USelfUnionMeshesTool()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-261065"></a>

## USelfUnionMeshesTool::TransformChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SelfUnionMeshesTool.h, строка 70 · prototype

```
UE_API void USelfUnionMeshesTool::TransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0261.md#sym-260075)

<a id="sym-261066"></a>

## USelfUnionMeshesTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SelfUnionMeshesTool.h, строка 72 · prototype

```
UE_API void USelfUnionMeshesTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0261.md#sym-260084)

<a id="sym-261067"></a>

## USelfUnionMeshesTool::ConvertInputsAndSetPreviewMaterials

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SelfUnionMeshesTool.h, строка 74 · prototype

```
UE_API void USelfUnionMeshesTool::ConvertInputsAndSetPreviewMaterials(bool bSetPreviewMesh=true)
```

[Разбор связанной реализации](symbols-0261.md#sym-260076)

<a id="sym-261068"></a>

## USelfUnionMeshesTool::SetupProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SelfUnionMeshesTool.h, строка 76 · prototype

```
UE_API void USelfUnionMeshesTool::SetupProperties()
```

[Разбор связанной реализации](symbols-0261.md#sym-260073)

<a id="sym-261069"></a>

## USelfUnionMeshesTool::SaveProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SelfUnionMeshesTool.h, строка 77 · prototype

```
UE_API void USelfUnionMeshesTool::SaveProperties()
```

[Разбор связанной реализации](symbols-0261.md#sym-260074)

<a id="sym-261070"></a>

## USelfUnionMeshesTool::SetPreviewCallbacks

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SelfUnionMeshesTool.h, строка 78 · prototype

```
UE_API void USelfUnionMeshesTool::SetPreviewCallbacks()
```

[Разбор связанной реализации](symbols-0261.md#sym-260079)

<a id="sym-261071"></a>

## USelfUnionMeshesTool::GetCreatedAssetName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SelfUnionMeshesTool.h, строка 80 · prototype

```
UE_API FString USelfUnionMeshesTool::GetCreatedAssetName() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260085)

<a id="sym-261072"></a>

## USelfUnionMeshesTool::GetActionName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SelfUnionMeshesTool.h, строка 81 · prototype

```
UE_API FText USelfUnionMeshesTool::GetActionName() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260086)

<a id="sym-261073"></a>

## USelfUnionMeshesTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SelfUnionMeshesTool.h, строка 84 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> USelfUnionMeshesTool::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-261074"></a>

## USelfUnionMeshesTool::UpdateVisualization

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SelfUnionMeshesTool.h, строка 88 · prototype

```
UE_API void USelfUnionMeshesTool::UpdateVisualization()
```

[Разбор связанной реализации](symbols-0261.md#sym-260082)

<a id="sym-261075"></a>

## USelfUnionMeshesToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SelfUnionMeshesTool.h, строка 113 · function

```
UMultiSelectionMeshEditingTool * USelfUnionMeshesToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 113–116

```
115 Возвращает NewObject<USelfUnionMeshesTool>(SceneState.ToolManager)
```

<a id="sym-261076"></a>

## UBaseMeshFromSplinesTool::GetAllowStandardEditorGizmos

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 43 · function

```
bool UBaseMeshFromSplinesTool::GetAllowStandardEditorGizmos()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-261077"></a>

## UBaseMeshFromSplinesTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 49 · prototype

```
UE_API void UBaseMeshFromSplinesTool::Setup()
```

[Разбор связанной реализации](symbols-0261.md#sym-260087)

Комментарий исходника

```
InteractiveTool API
```

<a id="sym-261078"></a>

## UBaseMeshFromSplinesTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 50 · prototype

```
UE_API void UBaseMeshFromSplinesTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0261.md#sym-260102)

<a id="sym-261079"></a>

## UBaseMeshFromSplinesTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 51 · prototype

```
UE_API void UBaseMeshFromSplinesTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0261.md#sym-260096)

<a id="sym-261080"></a>

## UBaseMeshFromSplinesTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 52 · function

```
bool UBaseMeshFromSplinesTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-261081"></a>

## UBaseMeshFromSplinesTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 53 · function

```
bool UBaseMeshFromSplinesTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-261082"></a>

## UBaseMeshFromSplinesTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 54 · prototype

```
UE_API bool UBaseMeshFromSplinesTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260103)

<a id="sym-261083"></a>

## UBaseMeshFromSplinesTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 56 · prototype

```
UE_API void UBaseMeshFromSplinesTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0261.md#sym-260101)

<a id="sym-261084"></a>

## UBaseMeshFromSplinesTool::SetSplineActors

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 58 · function

```
void UBaseMeshFromSplinesTool::SetSplineActors(TArray<TWeakObjectPtr<AActor>> InSplineActors)
```

AST · строки 58–61

```
60 Записывает в ActorsWithSplines значение MoveTemp(InSplineActors)
```

<a id="sym-261085"></a>

## UBaseMeshFromSplinesTool::SetWorld

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 63 · prototype

```
UE_API void UBaseMeshFromSplinesTool::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0261.md#sym-260097)

<a id="sym-261086"></a>

## UBaseMeshFromSplinesTool::GetTargetWorld

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 64 · prototype

```
UE_API UWorld * UBaseMeshFromSplinesTool::GetTargetWorld()
```

[Разбор связанной реализации](symbols-0261.md#sym-260098)

<a id="sym-261087"></a>

## UBaseMeshFromSplinesTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 67 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UBaseMeshFromSplinesTool::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-261088"></a>

## UBaseMeshFromSplinesTool::OnSplineUpdate

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 72 · function

```
void UBaseMeshFromSplinesTool::OnSplineUpdate()
```

Границы Ctags · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-261089"></a>

## UBaseMeshFromSplinesTool::GenerateAsset

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 75 · prototype

```
UE_API void UBaseMeshFromSplinesTool::GenerateAsset(const FDynamicMeshOpResult & OpResult)
```

[Разбор связанной реализации](symbols-0261.md#sym-260100)

<a id="sym-261090"></a>

## UBaseMeshFromSplinesTool::HandleOperatorTransform

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 83 · prototype

```
UE_API FTransform3d UBaseMeshFromSplinesTool::HandleOperatorTransform(const FDynamicMeshOpResult & OpResult)
```

[Разбор связанной реализации](symbols-0261.md#sym-260099)

Комментарий исходника

```
Called by GenerateAsset to set the desired asset transform and if needed transform the result to the corresponding local space
@return The transform to use for the generated asset
```

<a id="sym-261091"></a>

## UBaseMeshFromSplinesTool::GeneratedAssetBaseName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 85 · function

```
FString UBaseMeshFromSplinesTool::GeneratedAssetBaseName() const
```

AST · строки 85–88

```
87 Возвращает FString(TEXT("SplineMesh"))
```

<a id="sym-261092"></a>

## UBaseMeshFromSplinesTool::TransactionName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 90 · function

```
FText UBaseMeshFromSplinesTool::TransactionName() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает FText()
```

<a id="sym-261093"></a>

## UBaseMeshFromSplinesTool::EnumerateSplines

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 100 · function

```
void UBaseMeshFromSplinesTool::EnumerateSplines(Func SplineComponentFunc) const
```

AST · строки 100–117

```
102 Если (bLostInputSpline)
104   Завершает вызов без значения
107 Цикл — for (int32 ActorIdx = 0; ActorIdx < ActorsWithSplines.Num(); ++ActorIdx)
109   Если (AActor* Actor = ActorsWithSplines[ActorIdx].Get())
111     Вызывает Actor->ForEachComponent<USplineComponent>(false, [&SplineComponentFunc](USplineComponent* SplineComponent) { SplineComponentFunc(SplineComponent); })
```

<a id="sym-261094"></a>

## UBaseMeshFromSplinesTool::EnumerateSplines::__anon8baee6b40102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 112 · function

```
UBaseMeshFromSplinesTool::EnumerateSplines::__anon8baee6b40102(USplineComponent* SplineComponent)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [&SplineComponentFunc]
113 Вызывает SplineComponentFunc(SplineComponent)
```

<a id="sym-261095"></a>

## UBaseMeshFromSplinesTool::NumSplines

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 119 · function

```
int32 UBaseMeshFromSplinesTool::NumSplines() const
```

AST · строки 119–127

```
121 Объявляет — int32 SplineCount = 0;
122 Вызывает EnumerateSplines([&](USplineComponent* Unused) -> void { SplineCount++; })
126 Возвращает SplineCount
```

<a id="sym-261096"></a>

## UBaseMeshFromSplinesTool::NumSplines::__anon8baee6b40202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 123 · function

```
void UBaseMeshFromSplinesTool::NumSplines::__anon8baee6b40202(USplineComponent* Unused)
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [&]
124 Операция — SplineCount++
```

<a id="sym-261097"></a>

## UBaseMeshFromSplinesTool::GetFirstSpline

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 129 · prototype

```
UE_API USplineComponent * UBaseMeshFromSplinesTool::GetFirstSpline() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260092)

<a id="sym-261098"></a>

## UBaseMeshFromSplinesTool::GetLastSpline

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 130 · prototype

```
UE_API USplineComponent * UBaseMeshFromSplinesTool::GetLastSpline() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260094)

<a id="sym-261099"></a>

## UBaseMeshFromSplinesTool::PollSplineUpdates

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 151 · prototype

```
UE_API void UBaseMeshFromSplinesTool::PollSplineUpdates()
```

[Разбор связанной реализации](symbols-0261.md#sym-260090)

Комментарий исходника

```
Helper to track the splines we are triangulating, so we can re-triangulate when they are moved or changed
```

<a id="sym-261100"></a>

## UBaseMeshFromSplinesToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 173 · prototype

```
UE_API bool UBaseMeshFromSplinesToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0261.md#sym-260105)

Комментарий исходника

```
@return true if spline component sources can be found in the active selection
```

<a id="sym-261101"></a>

## UBaseMeshFromSplinesToolBuilder::InitializeNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 176 · prototype

```
UE_API void UBaseMeshFromSplinesToolBuilder::InitializeNewTool(UBaseMeshFromSplinesTool * Tool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0261.md#sym-260107)

Комментарий исходника

```
Called by BuildTool to configure the Tool with the input spline source(s) based on the SceneState
```

<a id="sym-261102"></a>

## UBaseMeshFromSplinesToolBuilder::GetSupportedSplineCountRange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Spline/BaseMeshFromSplinesTool.h, строка 179 · function

```
UE::Geometry::FIndex2i UBaseMeshFromSplinesToolBuilder::GetSupportedSplineCountRange() const
```

Возвращает результат UE::Geometry::FIndex2i с аргументами 1, -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает UE::Geometry::FIndex2i(1, -1)
```

<a id="sym-261103"></a>

## USplitMeshesToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SplitMeshesTool.h, строка 21 · prototype

```
UE_API UMultiTargetWithSelectionTool * USplitMeshesToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0261.md#sym-260110)

<a id="sym-261104"></a>

## USplitMeshesToolBuilder::RequiresInputSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SplitMeshesTool.h, строка 23 · function

```
bool USplitMeshesToolBuilder::RequiresInputSelection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-261105"></a>

## USplitMeshesToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SplitMeshesTool.h, строка 26 · prototype

```
UE_API const FToolTargetTypeRequirements & USplitMeshesToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260109)

<a id="sym-261106"></a>

## USplitMeshesTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SplitMeshesTool.h, строка 77 · prototype

```
UE_API void USplitMeshesTool::Setup()
```

[Разбор связанной реализации](symbols-0261.md#sym-260111)

<a id="sym-261107"></a>

## USplitMeshesTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SplitMeshesTool.h, строка 78 · prototype

```
UE_API void USplitMeshesTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0261.md#sym-260118)

<a id="sym-261108"></a>

## USplitMeshesTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SplitMeshesTool.h, строка 80 · function

```
bool USplitMeshesTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 80–80

```
80 Возвращает true
```

<a id="sym-261109"></a>

## USplitMeshesTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SplitMeshesTool.h, строка 81 · function

```
bool USplitMeshesTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–81

```
81 Возвращает true
```

<a id="sym-261110"></a>

## USplitMeshesTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SplitMeshesTool.h, строка 82 · prototype

```
UE_API bool USplitMeshesTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260117)

<a id="sym-261111"></a>

## USplitMeshesTool::UpdateSplitMeshes

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SplitMeshesTool.h, строка 110 · prototype

```
UE_API void USplitMeshesTool::UpdateSplitMeshes()
```

[Разбор связанной реализации](symbols-0261.md#sym-260119)

<a id="sym-261112"></a>

## USplitMeshesTool::UpdatePreviewVisibility

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/SplitMeshesTool.h, строка 119 · prototype

```
UE_API void USplitMeshesTool::UpdatePreviewVisibility(bool bShowPreview)
```

[Разбор связанной реализации](symbols-0261.md#sym-260116)

<a id="sym-261113"></a>

## UTransferMeshToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransferMeshTool.h, строка 22 · prototype

```
UE_API bool UTransferMeshToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0261.md#sym-260126)

<a id="sym-261114"></a>

## UTransferMeshToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransferMeshTool.h, строка 23 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UTransferMeshToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0261.md#sym-260127)

<a id="sym-261115"></a>

## UTransferMeshToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransferMeshTool.h, строка 26 · prototype

```
UE_API const FToolTargetTypeRequirements & UTransferMeshToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260128)

<a id="sym-261116"></a>

## UTransferMeshToolProperties::GetSourceLODNamesFunc

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransferMeshTool.h, строка 61 · function

```
const TArray<FString> & UTransferMeshToolProperties::GetSourceLODNamesFunc() const
```

Границы Ctags · строки 61–61

```
61 Возвращает SourceLODNamesList
```

<a id="sym-261117"></a>

## UTransferMeshToolProperties::GetTargetLODNamesFunc

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransferMeshTool.h, строка 70 · function

```
const TArray<FString> & UTransferMeshToolProperties::GetTargetLODNamesFunc() const
```

Границы Ctags · строки 70–70

```
70 Возвращает TargetLODNamesList
```

<a id="sym-261118"></a>

## UTransferMeshTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransferMeshTool.h, строка 91 · prototype

```
UE_API void UTransferMeshTool::Setup()
```

[Разбор связанной реализации](symbols-0261.md#sym-260129)

<a id="sym-261119"></a>

## UTransferMeshTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransferMeshTool.h, строка 92 · prototype

```
UE_API void UTransferMeshTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0261.md#sym-260131)

<a id="sym-261120"></a>

## UTransferMeshTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransferMeshTool.h, строка 94 · function

```
bool UTransferMeshTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–94

```
94 Возвращает true
```

<a id="sym-261121"></a>

## UTransferMeshTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransferMeshTool.h, строка 95 · function

```
bool UTransferMeshTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–95

```
95 Возвращает true
```

<a id="sym-261122"></a>

## UTransferMeshTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransferMeshTool.h, строка 96 · prototype

```
UE_API bool UTransferMeshTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260130)

<a id="sym-261123"></a>

## UTransformMeshesToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 31 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UTransformMeshesToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0261.md#sym-260133)

<a id="sym-261124"></a>

## UTransformMeshesToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 34 · prototype

```
UE_API const FToolTargetTypeRequirements & UTransformMeshesToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260132)

<a id="sym-261125"></a>

## UTransformMeshesTool::UTransformMeshesTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 158 · prototype

```
UE_API UTransformMeshesTool::UTransformMeshesTool()
```

[Разбор связанной реализации](symbols-0261.md#sym-260134)

<a id="sym-261126"></a>

## UTransformMeshesTool::RegisterActions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 160 · prototype

```
UE_API void UTransformMeshesTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0261.md#sym-260142)

<a id="sym-261127"></a>

## UTransformMeshesTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 162 · prototype

```
UE_API void UTransformMeshesTool::Setup()
```

[Разбор связанной реализации](symbols-0261.md#sym-260135)

<a id="sym-261128"></a>

## UTransformMeshesTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 163 · prototype

```
UE_API void UTransformMeshesTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0261.md#sym-260139)

<a id="sym-261129"></a>

## UTransformMeshesTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 165 · prototype

```
UE_API void UTransformMeshesTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0261.md#sym-260140)

<a id="sym-261130"></a>

## UTransformMeshesTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 167 · function

```
bool UTransformMeshesTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 167–167

```
167 Возвращает false
```

<a id="sym-261131"></a>

## UTransformMeshesTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 168 · function

```
bool UTransformMeshesTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 168–168

```
168 Возвращает false
```

<a id="sym-261132"></a>

## UTransformMeshesTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 169 · function

```
bool UTransformMeshesTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 169–169

```
169 Возвращает false
```

<a id="sym-261133"></a>

## UTransformMeshesTool::CanBeginClickDragSequence

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 173 · prototype

```
UE_API FInputRayHit UTransformMeshesTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0261.md#sym-260155)

Комментарий исходника

```
ICLickDragBehaviorTarget interface
```

<a id="sym-261134"></a>

## UTransformMeshesTool::OnClickPress

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 174 · prototype

```
UE_API void UTransformMeshesTool::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0261.md#sym-260156)

<a id="sym-261135"></a>

## UTransformMeshesTool::OnClickDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 175 · prototype

```
UE_API void UTransformMeshesTool::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-0261.md#sym-260157)

<a id="sym-261136"></a>

## UTransformMeshesTool::OnClickRelease

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 176 · prototype

```
UE_API void UTransformMeshesTool::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-0261.md#sym-260158)

<a id="sym-261137"></a>

## UTransformMeshesTool::OnTerminateDragSequence

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 177 · prototype

```
UE_API void UTransformMeshesTool::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-0261.md#sym-260159)

<a id="sym-261138"></a>

## UTransformMeshesTool::IsInputSelectionValidOnOutput

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 180 · function

```
bool UTransformMeshesTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 180–183

```
182 Возвращает true
```

<a id="sym-261139"></a>

## UTransformMeshesTool::UpdateTransformMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 197 · prototype

```
UE_API void UTransformMeshesTool::UpdateTransformMode(ETransformMeshesTransformMode NewMode)
```

[Разбор связанной реализации](symbols-0261.md#sym-260148)

<a id="sym-261140"></a>

## UTransformMeshesTool::UpdateSetPivotModes

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 198 · prototype

```
UE_API void UTransformMeshesTool::UpdateSetPivotModes(bool bEnableSetPivot)
```

[Разбор связанной реализации](symbols-0261.md#sym-260141)

<a id="sym-261141"></a>

## UTransformMeshesTool::SetActiveGizmos_Single

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 200 · prototype

```
UE_API void UTransformMeshesTool::SetActiveGizmos_Single(bool bLocalRotations)
```

[Разбор связанной реализации](symbols-0261.md#sym-260152)

<a id="sym-261142"></a>

## UTransformMeshesTool::SetActiveGizmos_PerObject

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 201 · prototype

```
UE_API void UTransformMeshesTool::SetActiveGizmos_PerObject()
```

[Разбор связанной реализации](symbols-0261.md#sym-260153)

<a id="sym-261143"></a>

## UTransformMeshesTool::ResetActiveGizmos

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 202 · prototype

```
UE_API void UTransformMeshesTool::ResetActiveGizmos()
```

[Разбор связанной реализации](symbols-0261.md#sym-260154)

<a id="sym-261144"></a>

## UTransformMeshesTool::OnParametersUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TransformMeshesTool.h, строка 211 · prototype

```
UE_API void UTransformMeshesTool::OnParametersUpdated()
```

Реализация для этой записи пока не установлена.

<a id="sym-261145"></a>

## UTriangulateSplinesTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TriangulateSplinesTool.h, строка 83 · prototype

```
UE_API void UTriangulateSplinesTool::Setup()
```

[Разбор связанной реализации](symbols-0261.md#sym-260160)

<a id="sym-261146"></a>

## UTriangulateSplinesTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TriangulateSplinesTool.h, строка 84 · prototype

```
UE_API void UTriangulateSplinesTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0261.md#sym-260162)

<a id="sym-261147"></a>

## UTriangulateSplinesTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TriangulateSplinesTool.h, строка 87 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UTriangulateSplinesTool::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-261148"></a>

## UTriangulateSplinesTool::GeneratedAssetBaseName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TriangulateSplinesTool.h, строка 89 · prototype

```
UE_API FString UTriangulateSplinesTool::GeneratedAssetBaseName() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260166)

<a id="sym-261149"></a>

## UTriangulateSplinesTool::TransactionName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TriangulateSplinesTool.h, строка 90 · prototype

```
UE_API FText UTriangulateSplinesTool::TransactionName() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260167)

<a id="sym-261150"></a>

## UTriangulateSplinesTool::OnSplineUpdate

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TriangulateSplinesTool.h, строка 93 · prototype

```
UE_API void UTriangulateSplinesTool::OnSplineUpdate()
```

[Разбор связанной реализации](symbols-0261.md#sym-260164)

<a id="sym-261151"></a>

## UTriangulateSplinesToolBuilder::BuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/TriangulateSplinesTool.h, строка 119 · prototype

```
UE_API UInteractiveTool * UTriangulateSplinesToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0261.md#sym-260168)

Комментарий исходника

```
@return new Tool instance initialized with selected spline source(s)
```

<a id="sym-261152"></a>

## PREDECLARE_GEOMETRY

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 23 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-261153"></a>

## UUVTransferToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 32 · prototype

```
UE_API UMultiTargetWithSelectionTool * UUVTransferToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0261.md#sym-260199)

<a id="sym-261154"></a>

## UUVTransferToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 33 · prototype

```
UE_API bool UUVTransferToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0261.md#sym-260200)

<a id="sym-261155"></a>

## UUVTransferToolBuilder::RequiresInputSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 34 · function

```
bool UUVTransferToolBuilder::RequiresInputSelection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-261156"></a>

## UUVTransferToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 37 · prototype

```
UE_API const FToolTargetTypeRequirements & UUVTransferToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260201)

<a id="sym-261157"></a>

## UUVTransferToolProperties::GetSourceUVChannelNames

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 106 · function

```
const TArray<FString> & UUVTransferToolProperties::GetSourceUVChannelNames() const
```

Границы Ctags · строки 106–106

```
106 Возвращает SourceUVChannels
```

<a id="sym-261158"></a>

## UUVTransferToolProperties::GetDestUVChannelNames

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 109 · function

```
const TArray<FString> & UUVTransferToolProperties::GetDestUVChannelNames() const
```

Границы Ctags · строки 109–109

```
109 Возвращает DestUVChannels
```

<a id="sym-261159"></a>

## UUVTransferToolProperties::ReinitializeChannelOptions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 111 · prototype

```
void UUVTransferToolProperties::ReinitializeChannelOptions(int32 NumSourceChannels,int32 NumDestChannels)
```

[Разбор связанной реализации](symbols-0261.md#sym-260202)

<a id="sym-261160"></a>

## UUVTransferToolProperties::GetSourceUVChannel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 112 · prototype

```
int32 UUVTransferToolProperties::GetSourceUVChannel()
```

[Разбор связанной реализации](symbols-0261.md#sym-260205)

<a id="sym-261161"></a>

## UUVTransferToolProperties::GetDestUVChannel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 113 · prototype

```
int32 UUVTransferToolProperties::GetDestUVChannel()
```

[Разбор связанной реализации](symbols-0261.md#sym-260206)

<a id="sym-261162"></a>

## UUVTransferTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 137 · prototype

```
UE_API void UUVTransferTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0261.md#sym-260172)

Комментарий исходника

```
UMultiSelectionMeshEditingTool
```

<a id="sym-261163"></a>

## UUVTransferTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 140 · prototype

```
UE_API void UUVTransferTool::Setup()
```

[Разбор связанной реализации](symbols-0261.md#sym-260173)

Комментарий исходника

```
UInteractiveTool
```

<a id="sym-261164"></a>

## UUVTransferTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 141 · prototype

```
UE_API void UUVTransferTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0261.md#sym-260192)

<a id="sym-261165"></a>

## UUVTransferTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 142 · prototype

```
UE_API void UUVTransferTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0261.md#sym-260193)

<a id="sym-261166"></a>

## UUVTransferTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 143 · function

```
bool UUVTransferTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 143–143

```
143 Возвращает true
```

<a id="sym-261167"></a>

## UUVTransferTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 144 · function

```
bool UUVTransferTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 144–144

```
144 Возвращает true
```

<a id="sym-261168"></a>

## UUVTransferTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 145 · prototype

```
UE_API bool UUVTransferTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260194)

<a id="sym-261169"></a>

## UUVTransferTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 146 · prototype

```
UE_API void UUVTransferTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0261.md#sym-260195)

<a id="sym-261170"></a>

## UUVTransferTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 149 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UUVTransferTool::MakeNewOperator()
```

[Разбор связанной реализации](symbols-0261.md#sym-260196)

Комментарий исходника

```
IDynamicMeshOperatorFactory
```

<a id="sym-261171"></a>

## UUVTransferTool::IsInputSelectionValidOnOutput

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 152 · function

```
bool UUVTransferTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 152–155

```
154 Возвращает true
```

<a id="sym-261172"></a>

## UUVTransferTool::ReinitializePreviews

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 181 · prototype

```
void UUVTransferTool::ReinitializePreviews()
```

[Разбор связанной реализации](symbols-0261.md#sym-260189)

<a id="sym-261173"></a>

## UUVTransferTool::UpdateVisualizations

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 182 · prototype

```
void UUVTransferTool::UpdateVisualizations()
```

[Разбор связанной реализации](symbols-0261.md#sym-260190)

<a id="sym-261174"></a>

## UUVTransferTool::ReinitializeUVChannelOptions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 183 · prototype

```
void UUVTransferTool::ReinitializeUVChannelOptions()
```

[Разбор связанной реализации](symbols-0261.md#sym-260191)

<a id="sym-261175"></a>

## UUVTransferTool::InvalidatePreview

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 185 · prototype

```
void UUVTransferTool::InvalidatePreview()
```

[Разбор связанной реализации](symbols-0261.md#sym-260197)

<a id="sym-261176"></a>

## UUVTransferTool::GenerateAsset

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/UVTransferTool.h, строка 186 · prototype

```
void UUVTransferTool::GenerateAsset(const FDynamicMeshOpResult & Result)
```

[Разбор связанной реализации](symbols-0261.md#sym-260198)

<a id="sym-261177"></a>

## UVolumeToMeshToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VolumeToMeshTool.h, строка 24 · prototype

```
UE_API bool UVolumeToMeshToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0261.md#sym-260207)

<a id="sym-261178"></a>

## UVolumeToMeshToolBuilder::BuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VolumeToMeshTool.h, строка 25 · prototype

```
UE_API UInteractiveTool * UVolumeToMeshToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0261.md#sym-260208)

<a id="sym-261179"></a>

## UVolumeToMeshTool::UVolumeToMeshTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VolumeToMeshTool.h, строка 67 · prototype

```
UE_API UVolumeToMeshTool::UVolumeToMeshTool()
```

[Разбор связанной реализации](symbols-0261.md#sym-260209)

<a id="sym-261180"></a>

## UVolumeToMeshTool::SetWorld

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VolumeToMeshTool.h, строка 69 · function

```
void UVolumeToMeshTool::SetWorld(UWorld * World)
```

Выполняет присваивание this->TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в this->TargetWorld значение World
```

<a id="sym-261181"></a>

## UVolumeToMeshTool::SetSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VolumeToMeshTool.h, строка 70 · prototype

```
UE_API void UVolumeToMeshTool::SetSelection(AVolume * Volume)
```

[Разбор связанной реализации](symbols-0261.md#sym-260210)

<a id="sym-261182"></a>

## UVolumeToMeshTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VolumeToMeshTool.h, строка 72 · prototype

```
UE_API void UVolumeToMeshTool::Setup()
```

[Разбор связанной реализации](symbols-0261.md#sym-260211)

<a id="sym-261183"></a>

## UVolumeToMeshTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VolumeToMeshTool.h, строка 73 · prototype

```
UE_API void UVolumeToMeshTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0261.md#sym-260218)

<a id="sym-261184"></a>

## UVolumeToMeshTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VolumeToMeshTool.h, строка 75 · prototype

```
UE_API void UVolumeToMeshTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0261.md#sym-260220)

<a id="sym-261185"></a>

## UVolumeToMeshTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VolumeToMeshTool.h, строка 76 · prototype

```
UE_API void UVolumeToMeshTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0261.md#sym-260219)

<a id="sym-261186"></a>

## UVolumeToMeshTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VolumeToMeshTool.h, строка 78 · function

```
bool UVolumeToMeshTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-261187"></a>

## UVolumeToMeshTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VolumeToMeshTool.h, строка 79 · function

```
bool UVolumeToMeshTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–79

```
79 Возвращает true
```

<a id="sym-261188"></a>

## UVolumeToMeshTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VolumeToMeshTool.h, строка 80 · prototype

```
UE_API bool UVolumeToMeshTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260221)

<a id="sym-261189"></a>

## UVolumeToMeshTool::RecalculateMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VolumeToMeshTool.h, строка 104 · prototype

```
UE_API void UVolumeToMeshTool::RecalculateMesh()
```

[Разбор связанной реализации](symbols-0261.md#sym-260223)

<a id="sym-261190"></a>

## UVolumeToMeshTool::UpdateLineSet

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VolumeToMeshTool.h, строка 106 · prototype

```
UE_API void UVolumeToMeshTool::UpdateLineSet()
```

[Разбор связанной реализации](symbols-0261.md#sym-260222)

<a id="sym-261191"></a>

## UVoxelBlendMeshesTool::UVoxelBlendMeshesTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelBlendMeshesTool.h, строка 74 · function

```
UVoxelBlendMeshesTool::UVoxelBlendMeshesTool()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-261192"></a>

## UVoxelBlendMeshesTool::SetupProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelBlendMeshesTool.h, строка 78 · prototype

```
UE_API void UVoxelBlendMeshesTool::SetupProperties()
```

[Разбор связанной реализации](symbols-0261.md#sym-260224)

<a id="sym-261193"></a>

## UVoxelBlendMeshesTool::SaveProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelBlendMeshesTool.h, строка 79 · prototype

```
UE_API void UVoxelBlendMeshesTool::SaveProperties()
```

[Разбор связанной реализации](symbols-0261.md#sym-260225)

<a id="sym-261194"></a>

## UVoxelBlendMeshesTool::GetCreatedAssetName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelBlendMeshesTool.h, строка 81 · prototype

```
UE_API FString UVoxelBlendMeshesTool::GetCreatedAssetName() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260228)

<a id="sym-261195"></a>

## UVoxelBlendMeshesTool::GetActionName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelBlendMeshesTool.h, строка 82 · prototype

```
UE_API FText UVoxelBlendMeshesTool::GetActionName() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260229)

<a id="sym-261196"></a>

## UVoxelBlendMeshesTool::ConvertInputsAndSetPreviewMaterials

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelBlendMeshesTool.h, строка 84 · prototype

```
UE_API void UVoxelBlendMeshesTool::ConvertInputsAndSetPreviewMaterials(bool bSetPreviewMesh)
```

[Разбор связанной реализации](symbols-0261.md#sym-260226)

<a id="sym-261197"></a>

## UVoxelBlendMeshesTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelBlendMeshesTool.h, строка 89 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UVoxelBlendMeshesTool::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-261198"></a>

## UVoxelBlendMeshesTool::KeepCollisionFrom

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelBlendMeshesTool.h, строка 94 · function

```
bool UVoxelBlendMeshesTool::KeepCollisionFrom(int32 TargetIdx) const
```

AST · строки 94–101

```
96 Если (BlendProperties->Operation == EVoxelBlendOperation::Subtract)
98   Возвращает TargetIdx == 0
100 Возвращает true
```

<a id="sym-261199"></a>

## UVoxelBlendMeshesToolBuilder::MinComponentsSupported

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelBlendMeshesTool.h, строка 111 · function

```
int32 UVoxelBlendMeshesToolBuilder::MinComponentsSupported() const
```

AST · строки 111–111

```
111 Возвращает 2
```

<a id="sym-261200"></a>

## UVoxelBlendMeshesToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelBlendMeshesTool.h, строка 113 · function

```
UMultiSelectionMeshEditingTool * UVoxelBlendMeshesToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 113–116

```
115 Возвращает NewObject<UVoxelBlendMeshesTool>(SceneState.ToolManager)
```

<a id="sym-261201"></a>

## UVoxelMorphologyMeshesTool::UVoxelMorphologyMeshesTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelMorphologyMeshesTool.h, строка 59 · function

```
UVoxelMorphologyMeshesTool::UVoxelMorphologyMeshesTool()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-261202"></a>

## UVoxelMorphologyMeshesTool::SetupProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelMorphologyMeshesTool.h, строка 63 · prototype

```
UE_API void UVoxelMorphologyMeshesTool::SetupProperties()
```

[Разбор связанной реализации](symbols-0261.md#sym-260230)

<a id="sym-261203"></a>

## UVoxelMorphologyMeshesTool::SaveProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelMorphologyMeshesTool.h, строка 64 · prototype

```
UE_API void UVoxelMorphologyMeshesTool::SaveProperties()
```

[Разбор связанной реализации](symbols-0261.md#sym-260231)

<a id="sym-261204"></a>

## UVoxelMorphologyMeshesTool::GetCreatedAssetName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelMorphologyMeshesTool.h, строка 66 · prototype

```
UE_API FString UVoxelMorphologyMeshesTool::GetCreatedAssetName() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260234)

<a id="sym-261205"></a>

## UVoxelMorphologyMeshesTool::GetActionName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelMorphologyMeshesTool.h, строка 67 · prototype

```
UE_API FText UVoxelMorphologyMeshesTool::GetActionName() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260235)

<a id="sym-261206"></a>

## UVoxelMorphologyMeshesTool::ConvertInputsAndSetPreviewMaterials

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelMorphologyMeshesTool.h, строка 69 · prototype

```
UE_API void UVoxelMorphologyMeshesTool::ConvertInputsAndSetPreviewMaterials(bool bSetPreviewMesh)
```

[Разбор связанной реализации](symbols-0261.md#sym-260232)

<a id="sym-261207"></a>

## UVoxelMorphologyMeshesTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelMorphologyMeshesTool.h, строка 72 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UVoxelMorphologyMeshesTool::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-261208"></a>

## UVoxelMorphologyMeshesToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelMorphologyMeshesTool.h, строка 88 · function

```
UMultiSelectionMeshEditingTool * UVoxelMorphologyMeshesToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 88–91

```
90 Возвращает NewObject<UVoxelMorphologyMeshesTool>(SceneState.ToolManager)
```

<a id="sym-261209"></a>

## UVoxelSolidifyMeshesTool::UVoxelSolidifyMeshesTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelSolidifyMeshesTool.h, строка 63 · function

```
UVoxelSolidifyMeshesTool::UVoxelSolidifyMeshesTool()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-261210"></a>

## UVoxelSolidifyMeshesTool::SetupProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelSolidifyMeshesTool.h, строка 65 · prototype

```
UE_API void UVoxelSolidifyMeshesTool::SetupProperties()
```

[Разбор связанной реализации](symbols-0261.md#sym-260236)

<a id="sym-261211"></a>

## UVoxelSolidifyMeshesTool::SaveProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelSolidifyMeshesTool.h, строка 66 · prototype

```
UE_API void UVoxelSolidifyMeshesTool::SaveProperties()
```

[Разбор связанной реализации](symbols-0261.md#sym-260237)

<a id="sym-261212"></a>

## UVoxelSolidifyMeshesTool::GetCreatedAssetName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelSolidifyMeshesTool.h, строка 68 · prototype

```
UE_API FString UVoxelSolidifyMeshesTool::GetCreatedAssetName() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260239)

<a id="sym-261213"></a>

## UVoxelSolidifyMeshesTool::GetActionName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelSolidifyMeshesTool.h, строка 69 · prototype

```
UE_API FText UVoxelSolidifyMeshesTool::GetActionName() const
```

[Разбор связанной реализации](symbols-0261.md#sym-260240)

<a id="sym-261214"></a>

## UVoxelSolidifyMeshesTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelSolidifyMeshesTool.h, строка 72 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UVoxelSolidifyMeshesTool::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-261215"></a>

## UVoxelSolidifyMeshesToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/VoxelSolidifyMeshesTool.h, строка 88 · function

```
UMultiSelectionMeshEditingTool * UVoxelSolidifyMeshesToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 88–91

```
90 Возвращает NewObject<UVoxelSolidifyMeshesTool>(SceneState.ToolManager)
```

<a id="sym-261216"></a>

## FModelingEditorUIModule::StartupModule

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingEditorUIModule.cpp, строка 9 · function

```
void FModelingEditorUIModule::StartupModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-261217"></a>

## FModelingEditorUIModule::ShutdownModule

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingEditorUIModule.cpp, строка 13 · function

```
void FModelingEditorUIModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-261218"></a>

## FModelingEditorUIStyle::FModelingEditorUIStyle

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingEditorUIStyle.h, строка 16 · function

```
FModelingEditorUIStyle::FModelingEditorUIStyle()
```

AST · строки 16–56

```
16 Инициализирует — : FSlateStyleSet("ModelingEditorUIStyle")
18 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
19 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
20 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
21 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
23 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Experimental/MeshModelingToolsetExp/Content"))
25 Вызывает Set("MeshLayers.DragSolver", new IMAGE_BRUSH("Icons/DragSolver", FVector2D(6, 15)))
27 Объявляет — const FSlateColor LayerOutlineColor = FSlateColor(FLinearColor(0.1843f, 0.1843f, 0.1843f, 0.5f));
28 Объявляет — const FSlateColor LayerOutlineColorSelected = FSlateColor(FLinearColor(0.1843f, 0.1843f, 0.1843f, 1.0f));
29 Вызывает Set("MeshLayers.LayerBorder", new FSlateRoundedBoxBrush( FStyleColors::Header, 4.f, LayerOutlineColor, 1.f))
32 Вызывает Set("MeshLayers.SelectedLayerBorder", new FSlateRoundedBoxBrush( FStyleColors::Select, 4.f, LayerOutlineColorSelected, 1.f))
36 Объявляет — FCheckBoxStyle TransparentCheckBox = FCheckBoxStyle(FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("DetailsView.SectionButton")) .SetUncheckedImage(FSlateRoundedBoxBrush(FStyleColors::Transparent)) .SetUncheckedHoveredImage(FSlateRoundedBoxBrush(FStyleColors::Transparent)) .SetUncheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::Transparent)) .SetCheckedImage(FSlateRoundedBoxBrush(FStyleColors::Transparent)) .SetCheckedHoveredImage(FSlateRoundedBoxBrush(FStyleColors::Transparent)) .SetCheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::Transparent));
43 Вызывает Set("MeshLayers.TransparentCheckBox", TransparentCheckBox)
46 Объявляет — FButtonStyle TransparentButton = FButtonStyle() .SetNormal(FSlateRoundedBoxBrush(FStyleColors::Header, 4.0f, FStyleColors::Input, 1.0f)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::Input, 4.0f, FStyleColors::Input, 1.0f)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::Header, 4.0f, FStyleColors::Input, 1.0f)) .SetDisabled(FSlateRoundedBoxBrush(FStyleColors::Header, 4.0f, FStyleColors::Input, 1.0f)) .SetNormalPadding(FMargin(4.f, 4.f, 4.f, 4.f)) .SetPressedPadding(FMargin(4.f, 5.f, 4.f, 3.f));
53 Вызывает Set("MeshLayers.TransparentButton", TransparentButton)
55 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-261219"></a>

## FModelingEditorUIStyle::Get

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingEditorUIStyle.h, строка 58 · function

```
FModelingEditorUIStyle & FModelingEditorUIStyle::Get()
```

Границы Ctags · строки 58–62

```
60 Объявляет — static FModelingEditorUIStyle Inst;
61 Возвращает Inst
```

<a id="sym-261220"></a>

## FModelingEditorUIStyle::~FModelingEditorUIStyle

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingEditorUIStyle.h, строка 64 · function

```
FModelingEditorUIStyle::~FModelingEditorUIStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-261221"></a>

## UE::ModelingUI::WrapInFixedWidthBox

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/ModelingCustomizationUtil.cpp, строка 15 · function

```
TSharedRef<SBox> UE::ModelingUI::WrapInFixedWidthBox(TSharedRef<SWidget> SubWidget,int32 Width)
```

Границы Ctags · строки 15–22

```
17 Возвращает SNew(SBox) .WidthOverride(Width) [ SubWidget ]
```

<a id="sym-261222"></a>

## UE::ModelingUI::MakeFixedWidthLabelSliderHBox

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/ModelingCustomizationUtil.cpp, строка 26 · function

```
TSharedRef<SHorizontalBox> UE::ModelingUI::MakeFixedWidthLabelSliderHBox(TSharedPtr<IPropertyHandle> LabelHandle,TSharedPtr<SDynamicNumericEntry::FDataSource> SliderDataSource,int32 LabelFixedWidth)
```

Границы Ctags · строки 26–45

```
31 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ UE::ModelingUI::WrapInFixedWidthBox( LabelHandle->CreatePropertyNameWidget(), LabelFixedWidth ) ] + SHorizontalBox::Slot() .Padding(ModelingUIConstants::LabelWidgetMinPadding, 0,0,0) .FillWidth(3.0f) // seems arbitrary.... [ SNew(SDynamicNumericEntry) .Source(SliderDataSource) ]
```

<a id="sym-261223"></a>

## UE::ModelingUI::MakeToggleSliderHBox

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/ModelingCustomizationUtil.cpp, строка 50 · function

```
TSharedRef<SHorizontalBox> UE::ModelingUI::MakeToggleSliderHBox(TSharedPtr<IPropertyHandle> BoolToggleHandle,FText ToggleLabelText,TSharedPtr<SDynamicNumericEntry::FDataSource> SliderDataSource,int32 LabelFixedWidth)
```

Границы Ctags · строки 50–82

```
56 Объявляет — TSharedRef<SDynamicNumericEntry> SliderWidget = SNew(SDynamicNumericEntry) .Source(SliderDataSource);
59 Объявляет — TFunction<void(bool)> ToggledFunc = [SliderWidget](bool bToggled) { SliderWidget->SetEnabled(bToggled); };
64 Объявляет — TSharedRef<SCheckBox> ToggleWidget = MakeBoolToggleButton(BoolToggleHandle, ToggleLabelText, ToggledFunc);
66 Объявляет — bool bInitialValue = true;
67 Вызывает BoolToggleHandle->GetValue(bInitialValue)
68 Вызывает SliderWidget->SetEnabled(bInitialValue)
70 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ UE::ModelingUI::WrapInFixedWidthBox( ToggleWidget, LabelFixedWidth ) ] + SHorizontalBox::Slot() .Padding(ModelingUIConstants::LabelWidgetMinPadding, 0,0,0) .FillWidth(3.0f) // seems arbitrary.... [ SliderWidget ]
```

<a id="sym-261224"></a>

## UE::ModelingUI::MakeToggleSliderHBox::__anon4485a24e0102

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/ModelingCustomizationUtil.cpp, строка 60 · function

```
UE::ModelingUI::MakeToggleSliderHBox::__anon4485a24e0102(bool bToggled)
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [SliderWidget]
61 Вызывает SliderWidget->SetEnabled(bToggled)
```

<a id="sym-261225"></a>

## UE::ModelingUI::MakeTwoWidgetDetailRowHBox

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/ModelingCustomizationUtil.cpp, строка 86 · function

```
TSharedRef<SHorizontalBox> UE::ModelingUI::MakeTwoWidgetDetailRowHBox(TSharedRef<SWidget> Widget1,TSharedRef<SWidget> Widget2,float FillWidth1,float FillWidth2)
```

Границы Ctags · строки 86–105

```
91 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, ModelingUIConstants::DetailRowVertPadding)) .FillWidth(FillWidth1) [ Widget1 ] + SHorizontalBox::Slot() .Padding(FMargin(ModelingUIConstants::MultiWidgetRowHorzPadding, ModelingUIConstants::DetailRowVertPadding, 0, ModelingUIConstants::DetailRowVertPadding)) .FillWidth(FillWidth2) [ Widget2 ]
```

<a id="sym-261226"></a>

## UE::ModelingUI::MakeBoolToggleButton

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/ModelingCustomizationUtil.cpp, строка 109 · function

```
TSharedRef<SCheckBox> UE::ModelingUI::MakeBoolToggleButton(TSharedPtr<IPropertyHandle> BoolToggleHandle,FText ButtonLabelText,TFunction<void (bool)> OnToggledCallback,int HorzPadding)
```

Границы Ctags · строки 109–145

```
115 Возвращает SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .Padding(FMargin(HorzPadding, 2)) .ToolTipText(BoolToggleHandle->GetToolTipText()) .HAlign(HAlign_Center) .OnCheckStateChanged_Lambda([BoolToggleHandle, LocalToggledFunc=OnToggledCallback](ECheckBoxState NewState) { bool bSet = (NewState == ECheckBoxState::Checked) ? true : false; BoolToggleHandle->SetValue(bSet); LocalToggledFunc(bSet); }) .IsChecked_Lambda([BoolToggleHandle]() -> ECheckBoxState { bool bSet; BoolToggleHandle->GetValue(bSet); return bSet ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0)) .AutoWidth() [ SNew(STextBlock) .Justification(ETextJustify::Center) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Text(ButtonLabelText) ] ]
```

<a id="sym-261227"></a>

## UE::ModelingUI::MakeBoolToggleButton::__anon4485a24e0202

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/ModelingCustomizationUtil.cpp, строка 121 · function

```
UE::ModelingUI::MakeBoolToggleButton::__anon4485a24e0202(ECheckBoxState NewState)
```

Лямбда AST · строки 121–125

```
120 Захват лямбды — [BoolToggleHandle, LocalToggledFunc=OnToggledCallback]
122 Объявляет — bool bSet = (NewState == ECheckBoxState::Checked) ? true : false;
123 Вызывает BoolToggleHandle->SetValue(bSet)
124 Вызывает LocalToggledFunc(bSet)
```

<a id="sym-261228"></a>

## UE::ModelingUI::MakeBoolToggleButton::__anon4485a24e0302

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/ModelingCustomizationUtil.cpp, строка 127 · function

```
ECheckBoxState UE::ModelingUI::MakeBoolToggleButton::__anon4485a24e0302()
```

Лямбда AST · строки 127–131

```
126 Захват лямбды — [BoolToggleHandle]
128 Объявляет — bool bSet;
129 Вызывает BoolToggleHandle->GetValue(bSet)
130 Возвращает bSet ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-261229"></a>

## UE::ModelingUI::ProcessChildWidgetsByType

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/ModelingCustomizationUtil.cpp, строка 148 · function

```
void UE::ModelingUI::ProcessChildWidgetsByType(const TSharedRef<SWidget> & RootWidget,const FString & WidgetType,TFunction<bool (TSharedRef<SWidget> &)> ProcessFunc)
```

Границы Ctags · строки 148–168

```
153 Объявляет — auto ProcessChildWidgets = [ProcessFunc](const TSharedRef<SWidget>& Widget, const FString& WidgetType, auto& FindRef) -> void { FChildren* Children = Widget->GetChildren(); const int32 NumChild = Children ? Children->NumSlot() : 0; for (int32 ChildIdx = 0; ChildIdx < NumChild; ++ChildIdx) { TSharedRef<SWidget> ChildWidget = Children->GetChildAt(ChildIdx); if (ChildWidget->GetTypeAsString().Compare(WidgetType) == 0 && !ProcessFunc(ChildWidget)) { break; } FindRef(ChildWidget, WidgetType, FindRef); } };
167 Вызывает ProcessChildWidgets(RootWidget, WidgetType, ProcessChildWidgets)
```

<a id="sym-261230"></a>

## UE::ModelingUI::ProcessChildWidgetsByType::__anon4485a24e0402

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/ModelingCustomizationUtil.cpp, строка 154 · function

```
void UE::ModelingUI::ProcessChildWidgetsByType::__anon4485a24e0402(const TSharedRef<SWidget>& Widget, const FString& WidgetType, auto& FindRef)
```

Лямбда AST · строки 154–166

```
153 Захват лямбды — [ProcessFunc]
155 Объявляет — FChildren* Children = Widget->GetChildren();
156 Объявляет — const int32 NumChild = Children ? Children->NumSlot() : 0;
157 Цикл — for (int32 ChildIdx = 0; ChildIdx < NumChild; ++ChildIdx)
159   Объявляет — TSharedRef<SWidget> ChildWidget = Children->GetChildAt(ChildIdx);
160   Если (ChildWidget->GetTypeAsString().Compare(WidgetType) == 0 && !ProcessFunc(ChildWidget))
162     Выходит из ближайшего цикла или switch — break;
164   Вызывает FindRef(ChildWidget, WidgetType, FindRef)
```

<a id="sym-261231"></a>

## SComboPanelIconTile::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SComboPanel.cpp, строка 29 · function

```
SComboPanelIconTile::SLATE_BEGIN_ARGS(SComboPanelIconTile)
```

AST · строки 29–37

```
30 Инициализирует — : _ThumbnailSize(102, 102) , _ExteriorPadding(2.0f) , _ImagePadding(FMargin(0)) , _ThumbnailPadding(FMargin(5.0f, 0)) , _bShowLabel(true) , _IsSelected(false)
36 Пустое тело функции.
```

<a id="sym-261232"></a>

## SComboPanelIconTile::Construct

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SComboPanel.cpp, строка 58 · prototype

```
void SComboPanelIconTile::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0262.md#sym-261233)

Комментарий исходника

```
Construct this widget
```

<a id="sym-261233"></a>

## SComboPanelIconTile::Construct

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SComboPanel.cpp, строка 68 · function

```
void SComboPanelIconTile::Construct(const FArguments & InArgs)
```

AST · строки 68–177

```
70 Записывает в Image значение InArgs._Image
71 Записывает в Text значение InArgs._DisplayName
72 Записывает в IsSelected значение InArgs._IsSelected
75 Объявляет — TSharedPtr<SWidget> LabelContent;
76 Если (InArgs._bShowLabel)
78   Записывает в LabelContent значение SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SBorder) .Padding(InArgs._ThumbnailPadding) .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) .Padding(FMargin(3.0f, 3.0f)) //.BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.NameAreaBackground")) [ SNew(STextBlock) //.Font(FAppStyle::Get().GetFontStyle("ProjectBrowser.ProjectTile.Font")) .Font( DEFAULT_FONT("Regular", 8) ) .AutoWrapText(false) .LineBreakPolicy(FBreakIterator::CreateWordBreakIterator()) .Text(InArgs._DisplayName) .ColorAndOpacity( FAppStyle::Get().GetSlateColor("Colors.Foreground") ) ] ]
98 Иначе
100   Записывает в LabelContent значение SNew(SSpacer)
103 Операция — ChildSlot [ SNew(SBorder) .Padding(FMargin(InArgs._ExteriorPadding)) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.DropShadow")) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) // Thumbnail + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(InArgs._ThumbnailSize.X) .HeightOverride(InArgs._ThumbnailSize.Y) [ SNew(SBorder) .Padding(InArgs._ImagePadding) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.ThumbnailAreaBackground")) .HAlign(HAlign_Center) .VAlign(VAlign_Top) // TODO: Sort out the color transformation for BorderBackgroundColor to use FAppStyle // There is some color transformation beyond just SRGB that cause the colors to appear // darker than the actual color. //.BorderBackgroundColor(FAppStyle::Get().GetSlateColor("Colors.Recessed")) .BorderBackgroundColor(FLinearColor(0.16f, 0.16f, 0.16f)) [ SNew(SImage) .Image(Image) .DesiredSizeOverride(InArgs._ImageSize) ] ] ] ] + SOverlay::Slot() [ LabelContent->AsShared() ] + SOverlay::Slot() [ SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .Image_Lambda ( [this]() { const bool bSelected = IsSelected.Get(); const bool bHovered = IsHovered(); if (bSelected && bHovered) { static const FName SelectedHover("ProjectBrowser.ProjectTile.SelectedHoverBorder"); return FAppStyle::Get().GetBrush(SelectedHover); } else if (bSelected) { static const FName Selected("ProjectBrowser.ProjectTile.SelectedBorder"); return FAppStyle::Get().GetBrush(Selected); } else if (bHovered) { static const FName Hovered("ProjectBrowser.ProjectTile.HoverBorder"); return FAppStyle::Get().GetBrush(Hovered); } return FStyleDefaults::GetNoBrush(); } ) ] ] ]
```

<a id="sym-261234"></a>

## SComboPanelIconTile::Construct::__anonec362fbb0102

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SComboPanel.cpp, строка 151 · function

```
SComboPanelIconTile::Construct::__anonec362fbb0102()
```

Лямбда AST · строки 151–172

```
150 Захват лямбды — [this]
152 Объявляет — const bool bSelected = IsSelected.Get();
153 Объявляет — const bool bHovered = IsHovered();
155 Если (bSelected && bHovered)
157   Объявляет — static const FName SelectedHover("ProjectBrowser.ProjectTile.SelectedHoverBorder");
158   Возвращает FAppStyle::Get().GetBrush(SelectedHover)
160 Иначе
160   Если (bSelected)
162     Объявляет — static const FName Selected("ProjectBrowser.ProjectTile.SelectedBorder");
163     Возвращает FAppStyle::Get().GetBrush(Selected)
165   Иначе
165     Если (bHovered)
167       Объявляет — static const FName Hovered("ProjectBrowser.ProjectTile.HoverBorder");
168       Возвращает FAppStyle::Get().GetBrush(Hovered)
171 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-261235"></a>

## SComboPanel::Construct

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SComboPanel.cpp, строка 183 · function

```
void SComboPanel::Construct(const FArguments & InArgs)
```

AST · строки 183–270

```
185 Записывает в this->ComboButtonTileSize значение InArgs._ComboButtonTileSize
186 Записывает в this->FlyoutTileSize значение InArgs._FlyoutTileSize
187 Записывает в this->FlyoutSize значение InArgs._FlyoutSize
188 Записывает в this->Items значение InArgs._ListItems
189 Записывает в this->OnSelectionChanged значение InArgs._OnSelectionChanged
191 Записывает в MissingIcon значение MakeShared<FSlateBrush>()
194 Если ( Items.Num() == 0 )
196   Вызывает UE::ModelingUI::SetCustomWidgetErrorString(LOCTEXT("MissingListItemsError", "Please specify a ListItems with at least one Item."), this->ChildSlot)
197   Завершает вызов без значения
200 Записывает в TileView значение SNew(STileView<TSharedPtr<FComboPanelItem>>) .ListItemsSource( &Items ) .OnGenerateTile(this, &SComboPanel::CreateFlyoutIconTile) .OnSelectionChanged(this, &SComboPanel::FlyoutSelectionChanged) .ClearSelectionOnClick(false) .ItemAlignment(EListItemAlignment::LeftAligned) .ItemWidth(InArgs._FlyoutTileSize.X) .ItemHeight(InArgs._FlyoutTileSize.Y) .SelectionMode(ESelectionMode::Single)
210 Объявляет — TSharedPtr<SWidget> ComboButtonContent;
211 Если (InArgs._ComboDisplayType == EComboDisplayType::IconAndLabel)
213   Записывает в ComboButtonContent значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .MinAspectRatio(1.0f) .MaxAspectRatio(1.0f) [ SNew(SComboPanelIconTile) .Image_Lambda([this]() { return (SelectedItem->Icon != nullptr) ? SelectedItem->Icon : MissingIcon.Get(); }) .DisplayName_Lambda([this]() { return SelectedItem->Name; }) .bShowLabel(false) .ThumbnailSize(ComboButtonTileSize) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4,0,0,0) .FillWidth(1.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .AutoWrapText(false) .Text_Lambda([this]() { return SelectedItem->Name; }) ]
239 Иначе
241   Записывает в ComboButtonContent значение SNew(SComboPanelIconTile) .Image_Lambda([this]() { return (SelectedItem->Icon != nullptr) ? SelectedItem->Icon : MissingIcon.Get(); }) .DisplayName_Lambda([this]() { return SelectedItem->Name; }) .ExteriorPadding(0.0f) .ImagePadding(FMargin(0,2,0,0)) .ImageSize( FVector2D(ComboButtonTileSize.X-15, ComboButtonTileSize.Y-15) ) .ThumbnailSize(ComboButtonTileSize)
250 Записывает в ComboButton значение SNew(SComboButton) //.ToolTipText(BrushTypeHandle->GetToolTipText()) // how to do this? SWidget has TooltipText... .HasDownArrow(false) .OnGetMenuContent( this, &SComboPanel::OnGetMenuContent ) .OnMenuOpenChanged( this, &SComboPanel::OnMenuOpenChanged ) //.IsEnabled(IsEnabledAttribute) .ContentPadding(FMargin(0)) .ButtonContent() [ ComboButtonContent->AsShared() ]
262 Объявляет — int InitialSelectionIndex = FMath::Clamp(InArgs._InitialSelectionIndex, 0, Items.Num());
263 Записывает в SelectedItem значение Items[InitialSelectionIndex]
264 Вызывает TileView->SetSelection(SelectedItem)
266 Операция — ChildSlot [ ComboButton->AsShared() ]
```

<a id="sym-261236"></a>

## SComboPanel::Construct::__anonec362fbb0202

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SComboPanel.cpp, строка 222 · function

```
SComboPanel::Construct::__anonec362fbb0202()
```

Лямбда AST · строки 222–222

```
222 Захват лямбды — [this]
222 Возвращает (SelectedItem->Icon != nullptr) ? SelectedItem->Icon : MissingIcon.Get()
```

<a id="sym-261237"></a>

## SComboPanel::Construct::__anonec362fbb0302

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SComboPanel.cpp, строка 223 · function

```
SComboPanel::Construct::__anonec362fbb0302()
```

Лямбда AST · строки 223–223

```
223 Захват лямбды — [this]
223 Возвращает SelectedItem->Name
```

<a id="sym-261238"></a>

## SComboPanel::Construct::__anonec362fbb0402

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SComboPanel.cpp, строка 236 · function

```
SComboPanel::Construct::__anonec362fbb0402()
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — [this]
236 Возвращает SelectedItem->Name
```

<a id="sym-261239"></a>

## SComboPanel::Construct::__anonec362fbb0502

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SComboPanel.cpp, строка 242 · function

```
SComboPanel::Construct::__anonec362fbb0502()
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — [this]
242 Возвращает (SelectedItem->Icon != nullptr) ? SelectedItem->Icon : MissingIcon.Get()
```

<a id="sym-261240"></a>

## SComboPanel::Construct::__anonec362fbb0602

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SComboPanel.cpp, строка 243 · function

```
SComboPanel::Construct::__anonec362fbb0602()
```

Лямбда AST · строки 243–243

```
243 Захват лямбды — [this]
243 Возвращает SelectedItem->Name
```

<a id="sym-261241"></a>

## SComboPanel::SetSelectionIndex

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SComboPanel.cpp, строка 272 · function

```
void SComboPanel::SetSelectionIndex(int InSelectionIndex)
```

AST · строки 272–278

```
274 Объявляет — int SelectionIndex = FMath::Clamp(InSelectionIndex, 0, Items.Num());
276 Записывает в SelectedItem значение Items[SelectionIndex]
277 Вызывает TileView->SetSelection(SelectedItem)
```

<a id="sym-261242"></a>

## SComboPanel::OnGetMenuContent

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SComboPanel.cpp, строка 280 · function

```
TSharedRef<SWidget> SComboPanel::OnGetMenuContent()
```

AST · строки 280–305

```
282 Объявляет — bool bInShouldCloseWindowAfterMenuSelection = true;
283 Объявляет — bool bCloseSelfOnly = true;
284 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, nullptr, nullptr, bCloseSelfOnly);
285 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("BrushesHeader", "Brush Types"))
287 Объявляет — TSharedPtr<SWidget> MenuContent;
288 Записывает в MenuContent значение SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(TileViewContainer, SBox) .Padding(6.0f) .MinDesiredWidth( FlyoutSize.X ) ]
298 Вызывает TileViewContainer->SetContent(TileView->AsShared())
300 Вызывает MenuBuilder.AddWidget(MenuContent.ToSharedRef(), FText::GetEmpty(), true)
302 Вызывает MenuBuilder.EndSection()
304 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-261243"></a>

## SComboPanel::OnMenuOpenChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SComboPanel.cpp, строка 307 · function

```
void SComboPanel::OnMenuOpenChanged(bool bOpen)
```

AST · строки 307–313

```
309 Если (bOpen == false)
311   Вызывает ComboButton->SetMenuContent(SNullWidget::NullWidget)
```

<a id="sym-261244"></a>

## SComboPanel::CreateFlyoutIconTile

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SComboPanel.cpp, строка 316 · function

```
TSharedRef<ITableRow> SComboPanel::CreateFlyoutIconTile(TSharedPtr<FComboPanelItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 316–333

```
320 Возвращает SNew(STableRow< TSharedPtr<FComboPanelItem> >, OwnerTable) .Style(FAppStyle::Get(), "ProjectBrowser.TableRow") .ToolTipText( Item->Name ) .Padding(2.0f) [ SNew(SComboPanelIconTile) .Image( (Item->Icon != nullptr) ? Item->Icon : MissingIcon.Get() ) .DisplayName( Item->Name ) .ThumbnailSize( FlyoutTileSize ) .ImagePadding(FMargin(0,4,0,0)) .ImageSize( FVector2D(FlyoutTileSize.X-25, FlyoutTileSize.Y-25) ) .IsSelected_Lambda( [this, Item] { return Item.Get() == SelectedItem.Get(); }) ]
```

<a id="sym-261245"></a>

## SComboPanel::CreateFlyoutIconTile::__anonec362fbb0702

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SComboPanel.cpp, строка 331 · function

```
SComboPanel::CreateFlyoutIconTile::__anonec362fbb0702
```

Лямбда AST · строки 331–331

```
331 Захват лямбды — [this, Item]
331 Возвращает Item.Get() == SelectedItem.Get()
```

<a id="sym-261246"></a>

## SComboPanel::FlyoutSelectionChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SComboPanel.cpp, строка 336 · function

```
void SComboPanel::FlyoutSelectionChanged(TSharedPtr<FComboPanelItem> SelectedItemIn,ESelectInfo::Type SelectInfo)
```

AST · строки 336–351

```
340 Записывает в SelectedItem значение SelectedItemIn
342 Если (ComboButton.IsValid())
344   Вызывает ComboButton->SetIsOpen(false)
347 Если ( OnSelectionChanged.IsBound() )
349   Вызывает OnSelectionChanged.ExecuteIfBound(SelectedItem)
```

<a id="sym-261247"></a>

## SDynamicNumericEntry::Construct

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SDynamicNumericEntry.cpp, строка 18 · function

```
void SDynamicNumericEntry::Construct(const FArguments & InArgs)
```

AST · строки 18–50

```
20 Записывает в this->Source значение InArgs._Source
22 Записывает в this->TypeInterface значение MakeShared<TDefaultNumericTypeInterface<float>>()
24 Вызывает SAssignNew(NumericEntry, SNumericEntryBox<float>) .AllowSpin(true) .Value_Lambda([this]() { return this->Source->GetValue(); }) //.Font(InArgs._Font) .Font( FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont") ) ) // standard details panel font .MinValue_Lambda([this]() { return this->Source->GetValueRange().Min; }) .MaxValue_Lambda([this]() { return this->Source->GetValueRange().Max; }) .MinSliderValue_Lambda([this]() { return this->Source->GetUIRange().Min; }) .MaxSliderValue_Lambda([this]() { return this->Source->GetUIRange().Max; }) //.SliderExponent(SliderExponent) //.Delta(Delta) .UndeterminedString(LOCTEXT("MultipleValues", "Multiple Values")) .OnValueChanged(this, &SDynamicNumericEntry::OnValueChanged) .OnValueCommitted(this, &SDynamicNumericEntry::OnValueCommitted) //.OnUndeterminedValueCommitted(this, &SPropertyEditorNumeric<NumericType>::OnUndeterminedValueCommitted) .OnBeginSliderMovement(this, &SDynamicNumericEntry::OnBeginSliderMovement) .OnEndSliderMovement(this, &SDynamicNumericEntry::OnEndSliderMovement) .TypeInterface(this->TypeInterface)
44 Вызывает this->TypeInterface->SetMaxFractionalDigits(InArgs._MaxNumFloatDigits)
46 Операция — ChildSlot [ NumericEntry->AsShared() ]
```

<a id="sym-261248"></a>

## SDynamicNumericEntry::Construct::__anon91cb4d050102

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SDynamicNumericEntry.cpp, строка 26 · function

```
SDynamicNumericEntry::Construct::__anon91cb4d050102()
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — [this]
26 Возвращает this->Source->GetValue()
```

<a id="sym-261249"></a>

## SDynamicNumericEntry::Construct::__anon91cb4d050202

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SDynamicNumericEntry.cpp, строка 29 · function

```
SDynamicNumericEntry::Construct::__anon91cb4d050202()
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — [this]
29 Возвращает this->Source->GetValueRange().Min
```

<a id="sym-261250"></a>

## SDynamicNumericEntry::Construct::__anon91cb4d050302

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SDynamicNumericEntry.cpp, строка 30 · function

```
SDynamicNumericEntry::Construct::__anon91cb4d050302()
```

Лямбда AST · строки 30–30

```
30 Захват лямбды — [this]
30 Возвращает this->Source->GetValueRange().Max
```

<a id="sym-261251"></a>

## SDynamicNumericEntry::Construct::__anon91cb4d050402

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SDynamicNumericEntry.cpp, строка 31 · function

```
SDynamicNumericEntry::Construct::__anon91cb4d050402()
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — [this]
31 Возвращает this->Source->GetUIRange().Min
```

<a id="sym-261252"></a>

## SDynamicNumericEntry::Construct::__anon91cb4d050502

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SDynamicNumericEntry.cpp, строка 32 · function

```
SDynamicNumericEntry::Construct::__anon91cb4d050502()
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — [this]
32 Возвращает this->Source->GetUIRange().Max
```

<a id="sym-261253"></a>

## SDynamicNumericEntry::MakeSimpleDataSource

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SDynamicNumericEntry.cpp, строка 54 · function

```
TSharedPtr<SDynamicNumericEntry::FDataSource> SDynamicNumericEntry::MakeSimpleDataSource(TSharedPtr<IPropertyHandle> PropertyHandle,TInterval<float> ValueRange,TInterval<float> UIRange)
```

AST · строки 54–80

```
59 Объявляет — TSharedPtr<SDynamicNumericEntry::FDataSource> NumericSource = MakeShared<SDynamicNumericEntry::FDataSource>();
60 Записывает в NumericSource->SetValue значение [PropertyHandle](float NewSize, EPropertyValueSetFlags::Type Flags) { PropertyHandle->SetValue(NewSize, Flags); }
64 Записывает в NumericSource->GetValue значение [PropertyHandle]() -> float { float Size; PropertyHandle->GetValue(Size); return Size; }
70 Записывает в NumericSource->GetValueRange значение [ValueRange]() -> TInterval<float> { return ValueRange; }
74 Записывает в NumericSource->GetUIRange значение [UIRange]() -> TInterval<float> { return UIRange; }
79 Возвращает NumericSource
```

<a id="sym-261254"></a>

## SDynamicNumericEntry::MakeSimpleDataSource::__anon91cb4d050602

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SDynamicNumericEntry.cpp, строка 61 · function

```
SDynamicNumericEntry::MakeSimpleDataSource::__anon91cb4d050602(float NewSize, EPropertyValueSetFlags::Type Flags)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [PropertyHandle]
62 Вызывает PropertyHandle->SetValue(NewSize, Flags)
```

<a id="sym-261255"></a>

## SDynamicNumericEntry::MakeSimpleDataSource::__anon91cb4d050702

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SDynamicNumericEntry.cpp, строка 65 · function

```
float SDynamicNumericEntry::MakeSimpleDataSource::__anon91cb4d050702()
```

Лямбда AST · строки 65–69

```
64 Захват лямбды — [PropertyHandle]
66 Объявляет — float Size;
67 Вызывает PropertyHandle->GetValue(Size)
68 Возвращает Size
```

<a id="sym-261256"></a>

## SDynamicNumericEntry::MakeSimpleDataSource::__anon91cb4d050802

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SDynamicNumericEntry.cpp, строка 71 · function

```
TInterval<float> SDynamicNumericEntry::MakeSimpleDataSource::__anon91cb4d050802()
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — [ValueRange]
72 Возвращает ValueRange
```

<a id="sym-261257"></a>

## SDynamicNumericEntry::MakeSimpleDataSource::__anon91cb4d050902

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SDynamicNumericEntry.cpp, строка 75 · function

```
TInterval<float> SDynamicNumericEntry::MakeSimpleDataSource::__anon91cb4d050902()
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [UIRange]
76 Возвращает UIRange
```

<a id="sym-261258"></a>

## SDynamicNumericEntry::OnValueChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SDynamicNumericEntry.cpp, строка 84 · function

```
void SDynamicNumericEntry::OnValueChanged(float NewValue)
```

AST · строки 84–103

```
86 Если ( bIsUsingSlider )
89   Если (Source->GetValue() == NewValue)
91     Завершает вызов без значения
94   Объявляет — EPropertyValueSetFlags::Type Flags = (EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable);
95   Вызывает Source->SetValue(NewValue, Flags)
```

<a id="sym-261259"></a>

## SDynamicNumericEntry::OnValueCommitted

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SDynamicNumericEntry.cpp, строка 105 · function

```
void SDynamicNumericEntry::OnValueCommitted(float NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 105–119

```
107 Если (bIsUsingSlider || Source->GetValue() != NewValue)
109   Объявляет — EPropertyValueSetFlags::Type Flags = EPropertyValueSetFlags::DefaultFlags;
110   Вызывает Source->SetValue(NewValue, Flags)
111   Записывает в LastSliderCommittedValue значение NewValue
```

<a id="sym-261260"></a>

## SDynamicNumericEntry::OnBeginSliderMovement

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SDynamicNumericEntry.cpp, строка 125 · function

```
void SDynamicNumericEntry::OnBeginSliderMovement()
```

AST · строки 125–133

```
127 Записывает в bIsUsingSlider значение true
129 Записывает в LastSliderCommittedValue значение Source->GetValue()
132 Вызывает GEditor->BeginTransaction(LOCTEXT("EditNumericEntry", "Edit Number"))
```

<a id="sym-261261"></a>

## SDynamicNumericEntry::OnEndSliderMovement

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SDynamicNumericEntry.cpp, строка 139 · function

```
void SDynamicNumericEntry::OnEndSliderMovement(float NewValue)
```

AST · строки 139–155

```
141 Записывает в bIsUsingSlider значение false
145 Если (LastSliderCommittedValue != NewValue)
147   Объявляет — EPropertyValueSetFlags::Type Flags = EPropertyValueSetFlags::DefaultFlags;
148   Вызывает Source->SetValue(NewValue, Flags)
150 Иначе
152   Вызывает GEditor->EndTransaction()
```

<a id="sym-261262"></a>

## FMeshLayerElement::MakeListRowWidget

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 24 · function

```
TSharedRef<ITableRow> FMeshLayerElement::MakeListRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FMeshLayerElement> InMeshLayerElement,TSharedPtr<SMeshLayersList> InMeshLayersListWidget)
```

AST · строки 24–32

```
29 Возвращает SNew(SMeshLayerItem, InOwnerTable) .InMeshLayerElement(InMeshLayerElement) .InMeshLayersList(InMeshLayersListWidget)
```

<a id="sym-261263"></a>

## SMeshLayersList::Construct

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 38 · function

```
void SMeshLayersList::Construct(const FArguments & InArgs)
```

AST · строки 38–53

```
40 Записывает в Controller значение InArgs._InController
42 Объявляет — SListView::FArguments SuperArgs;
43 Вызывает SuperArgs.ListItemsSource(&Layers)
44 Вызывает SuperArgs.SelectionMode(ESelectionMode::Single)
45 Вызывает SuperArgs.OnGenerateRow(this, &SMeshLayersList::MakeListRowWidget)
46 Вызывает SuperArgs.OnSelectionChanged(this, &SMeshLayersList::OnSelectionChanged)
47 Вызывает SuperArgs.OnMouseButtonClick(this, &SMeshLayersList::OnItemClicked)
49 Вызывает SListView::Construct(SuperArgs)
51 Записывает в bAllowReordering значение InArgs._InAllowReordering
52 Записывает в bAllowAddRemove значение InArgs._InAllowAddRemove
```

<a id="sym-261264"></a>

## SMeshLayersList::MakeListRowWidget

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 55 · function

```
TSharedRef<ITableRow> SMeshLayersList::MakeListRowWidget(TSharedPtr<FMeshLayerElement> InLayerElement,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 55–59

```
58 Возвращает InLayerElement->MakeListRowWidget(OwnerTable,InLayerElement.ToSharedRef(),SharedThis(this))
```

<a id="sym-261265"></a>

## SMeshLayersList::OnKeyDown

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 61 · function

```
FReply SMeshLayersList::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 61–71

```
63 Объявляет — TArray<TSharedPtr<FMeshLayerElement>> SelectedLayers = GetSelectedItems();
64 Если (!SelectedLayers.IsEmpty() && InKeyEvent.GetKey() == EKeys::Delete)
66   Вызывает DeleteMeshLayer(SelectedLayers.Last())
67   Возвращает FReply::Handled()
70 Возвращает SListView::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-261266"></a>

## SMeshLayersList::DeleteMeshLayer

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 73 · function

```
void SMeshLayersList::DeleteMeshLayer(TSharedPtr<FMeshLayerElement> LayerToDelete)
```

AST · строки 73–88

```
75 Если (!Controller.IsValid() || !LayerToDelete.IsValid())
77   Завершает вызов без значения
81 Если (!Controller.Pin()->RemoveMeshLayer(LayerToDelete->GetIndexInStack()))
83   Завершает вызов без значения
```

<a id="sym-261267"></a>

## SMeshLayersList::RefreshAndRestore

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 90 · function

```
void SMeshLayersList::RefreshAndRestore()
```

AST · строки 90–98

```
92 Объявляет — IMeshLayersController* Ctrl = Controller.Pin().Get();
93 Если (!ensure(Ctrl))
95   Завершает вызов без значения
97 Вызывает RequestListRefresh()
```

<a id="sym-261268"></a>

## SMeshLayersList::OnSelectionChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 100 · function

```
void SMeshLayersList::OnSelectionChanged(TSharedPtr<FMeshLayerElement> InLayer,ESelectInfo::Type SelectInfo) const
```

AST · строки 100–117

```
103 Если (SelectInfo == ESelectInfo::OnNavigation || SelectInfo == ESelectInfo::Direct)
105   Если (Controller.IsValid() && InLayer.IsValid())
107     Вызывает Controller.Pin()->SetActiveLayer(InLayer->GetIndexInStack())
109   Завершает вызов без значения
113 Если (!InLayer.IsValid() && Controller.IsValid())
115   Вызывает Controller.Pin()->SetActiveLayer(0)
```

<a id="sym-261269"></a>

## SMeshLayersList::OnItemClicked

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 119 · function

```
void SMeshLayersList::OnItemClicked(TSharedPtr<FMeshLayerElement> InLayer)
```

AST · строки 119–139

```
122 Объявляет — const bool ClickedOnSameItem = LastSelectedLayer.Pin().Get() == InLayer.Get();
123 Если (ClickedOnSameItem)
125   Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda([this](double, float) { RequestRenameSelectedLayer(); return EActiveTimerReturnType::Stop; }))
133 Записывает в LastSelectedLayer значение InLayer
135 Если (Controller.IsValid() && InLayer.IsValid())
137   Вызывает Controller.Pin()->SetActiveLayer(InLayer->GetIndexInStack())
```

<a id="sym-261270"></a>

## SMeshLayersList::OnItemClicked::__anon27e5b8580102

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 127 · function

```
SMeshLayersList::OnItemClicked::__anon27e5b8580102(double, float)
```

Лямбда AST · строки 127–130

```
126 Захват лямбды — [this]
128 Вызывает RequestRenameSelectedLayer()
129 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-261271"></a>

## SMeshLayersList::RequestRenameSelectedLayer

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 141 · function

```
void SMeshLayersList::RequestRenameSelectedLayer() const
```

AST · строки 141–148

```
143 Если (!LastSelectedLayer.IsValid())
145   Завершает вызов без значения
147 Вызывает LastSelectedLayer.Pin()->OnRenameRequested.ExecuteIfBound()
```

<a id="sym-261272"></a>

## SMeshLayersList::OnDragDetected

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 150 · function

```
FReply SMeshLayersList::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 150–170

```
152 Если (!bAllowReordering)
154   Возвращает FReply::Unhandled()
156 Объявляет — const TArray<TSharedPtr<FMeshLayerElement>> CurrentSelectedItems = GetSelectedItems();
157 Если (CurrentSelectedItems.Num() != 1)
159   Возвращает FReply::Unhandled()
162 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
164   Объявляет — const TSharedPtr<FMeshLayerElement> DraggedElement = CurrentSelectedItems[0];
165   Объявляет — const TSharedRef<FMeshLayerStackDragDropOp> DragDropOp = FMeshLayerStackDragDropOp::New(DraggedElement);
166   Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
169 Возвращает FReply::Unhandled()
```

<a id="sym-261273"></a>

## SMeshLayersList::OnCanAcceptDrop

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 172 · function

```
TOptional<EItemDropZone> SMeshLayersList::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FMeshLayerElement> TargetLayer)
```

AST · строки 172–199

```
175 Объявляет — TOptional<EItemDropZone> ReturnedDropZone;
176 Объявляет — const TSharedPtr<FMeshLayerStackDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FMeshLayerStackDragDropOp>();
177 Если (!DragDropOp.IsValid())
179   Возвращает ReturnedDropZone
182 Объявляет — const TSharedPtr<FMeshLayerElement>& DraggedElement = DragDropOp.Get()->Element.Pin();
183 Если (!DraggedElement)
185   Возвращает ReturnedDropZone
189 Объявляет — const int32 IndexToMoveTo = FMeshLayerStackDragDropOp::GetIndexToMoveTo(DraggedElement, TargetLayer, DropZone);
192 Если (IndexToMoveTo == INDEX_NONE)
194   Возвращает ReturnedDropZone
197 Записывает в ReturnedDropZone значение DropZone
198 Возвращает ReturnedDropZone
```

<a id="sym-261274"></a>

## SMeshLayersList::OnAcceptDrop

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 201 · function

```
FReply SMeshLayersList::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FMeshLayerElement> TargetLayer)
```

AST · строки 201–260

```
203 Объявляет — const TSharedPtr<FMeshLayerStackDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FMeshLayerStackDragDropOp>();
204 Если (!DragDropOp.IsValid())
206   Возвращает FReply::Unhandled()
209 Объявляет — const TSharedPtr<IMeshLayersController> Ctrl = Controller.Pin();
210 Если (!Ctrl.IsValid())
212   Возвращает FReply::Handled()
215 Объявляет — const TSharedPtr<FMeshLayerElement>& DraggedElement = DragDropOp.Get()->Element.Pin();
217 Объявляет — const int32 IndexToMoveTo = FMeshLayerStackDragDropOp::GetIndexToMoveTo(DraggedElement, TargetLayer, DropZone);
218 Если (IndexToMoveTo == INDEX_NONE)
221   Возвращает FReply::Unhandled()
224 Объявляет — const int32 LayerToMoveIndex = DraggedElement->GetIndexInStack();
226 Вызывает Ctrl->MoveLayerInStack(LayerToMoveIndex, IndexToMoveTo)
229 Объявляет — const int Dir = IndexToMoveTo > LayerToMoveIndex ? 1 : -1;
230 Объявляет — int32 CurrentLayerIndex = LayerToMoveIndex;
232 Цикл с условием — while (CurrentLayerIndex != IndexToMoveTo)
234   Вызывает Layers.Swap(CurrentLayerIndex, CurrentLayerIndex + Dir)
236   Вызывает Layers[CurrentLayerIndex]->SetIndexInStack(CurrentLayerIndex)
237   Вызывает Layers[CurrentLayerIndex + Dir]->SetIndexInStack(CurrentLayerIndex + Dir)
238   Обновляет CurrentLayerIndex операцией += с Dir
242 Объявляет — const int32 ActiveLayer = Ctrl->GetActiveLayer();
243 Если (ActiveLayer == LayerToMoveIndex)
245   Вызывает Ctrl->SetActiveLayer(IndexToMoveTo)
248 Иначе
248   Если (ActiveLayer >= IndexToMoveTo && LayerToMoveIndex > ActiveLayer)
250     Вызывает Ctrl->SetActiveLayer(ActiveLayer + 1)
253   Иначе
253     Если (ActiveLayer > LayerToMoveIndex && ActiveLayer <= IndexToMoveTo)
255       Вызывает Ctrl->SetActiveLayer(ActiveLayer - 1)
257 Вызывает Ctrl->RefreshLayersStackView()
259 Возвращает FReply::Handled()
```

<a id="sym-261275"></a>

## SMeshLayerItem::Construct

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 266 · function

```
void SMeshLayerItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 266–477

```
268 Записывает в ListView значение InArgs._InMeshLayersList
269 Записывает в Element значение InArgs._InMeshLayerElement
271 Объявляет — SHorizontalBox::FArguments BoxArgs;
274 Если (ListView.Pin()->GetAllowReordering())
277   Операция — BoxArgs + SHorizontalBox::Slot() .MaxWidth(18.f) .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(LayersHorizontalPadding, LayersVerticalPadding) [ SNew(SImage) .Image(FModelingEditorUIStyle::Get().GetBrush("MeshLayers.DragSolver")) ]
293 Ветка препроцессора — #if 0
294   Операция — BoxArgs + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(LayersHorizontalPadding, LayersVerticalPadding)) [ SNew(SBox) [ SNew(SCheckBox) .Style(FModelingEditorUIStyle::Get().Get(), "MeshLayers.TransparentCheckBox") .Padding(FMargin(4, 2)) .HAlign(HAlign_Center) .IsEnabled(false) // TODO .ToolTipText( LOCTEXT("EnabledTooltip", "Enables/disables the mesh layer") ) .OnCheckStateChanged_Lambda([this](const ECheckBoxState NewState) { //IMeshLayersController* Ctrl = ListView.Pin()->Controller.Pin().Get(); //Ctrl->AssetController->SetMeshLayerEnabled( Element.Pin()->GetIndexInStack(), bIsChecked); }) .IsChecked_Lambda([this]() { //IMeshLayersController* Ctrl = ListView.Pin()->Controller.Pin().Get(); //bool bEnabled = Ctrl->AssetController->GetMeshLayerEnabled(Element.Pin()->GetIndexInStack()); //return bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; return ECheckBoxState::Checked; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0)) .AutoWidth() [ SNew(SImage) .Image_Lambda([this]() { return IsLayerEnabled() ? FAppStyle::Get().GetBrush(TEXT("Level.VisibleIcon16x")) : FAppStyle::Get().GetBrush(TEXT("Level.NotVisibleIcon16x")); }) ] ] ] ]
342 Операция — BoxArgs + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(LayersHorizontalPadding, LayersVerticalPadding)) [ SAssignNew(EditNameWidget, SInlineEditableTextBlock) .Text_Lambda([this]() { const IMeshLayersController* Ctrl = ListView.Pin()->GetController().Pin().Get(); const FName LayerName = Ctrl->GetLayerName(Element.Pin()->GetIndexInStack()); return FText::FromName(LayerName); }) .OnVerifyTextChanged_Lambda([](const FText& InText, FText& OutErrorMessage) { static FString IllegalNameCharacters = "^<>:\"/\\|?*"; return FName::IsValidXName(InText.ToString(), FString(IllegalNameCharacters), &OutErrorMessage); }) .OnTextCommitted(this, &SMeshLayerItem::OnNameCommitted) .MultiLine(false) ]
366 Операция — BoxArgs + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .FillWidth(1.0f) [ SNew(SSpacer) .Size(FVector2D(0.0f, 1.0f)) ]
376 Операция — BoxArgs + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(LayersHorizontalPadding, LayersVerticalPadding)) [ SNew(SSpinBox<double>) .Value_Lambda([this]() -> double { IMeshLayersController* Ctrl = ListView.Pin()->GetController().Pin().Get(); return Ctrl->GetLayerWeight(Element.Pin()->GetIndexInStack()); }) .OnBeginSliderMovement_Lambda([this]() { GEditor->BeginTransaction(LOCTEXT("MeshLayers_SetWeight_Slider", "Set Layer Weight")); }) .OnValueChanged_Lambda([this](const float NewValue) { // in the case of text entry, no transaction has been created yet const bool bIsTextEntry = !GEditor->IsTransactionActive(); if (bIsTextEntry) { GEditor->BeginTransaction(LOCTEXT("MeshLayers_SetWeight_ValueChange", "Set Layer Weight")); } IMeshLayersController* Ctrl = ListView.Pin()->GetController().Pin().Get(); Ctrl->SetLayerWeight(Element.Pin()->GetIndexInStack(), NewValue, EPropertyChangeType::Interactive); if (bIsTextEntry) { GEditor->EndTransaction(); } }) // only log the slider movement after its complete .OnEndSliderMovement_Lambda([this](float LastValue) { IMeshLayersController* Ctrl = ListView.Pin()->GetController().Pin().Get(); Ctrl->SetLayerWeight(Element.Pin()->GetIndexInStack(), LastValue, EPropertyChangeType::ValueSet); GEditor->EndTransaction(); }) .MinSliderValue(-1.0f) .MaxSliderValue(1.5f) .Style(&FAppStyle::Get().GetWidgetStyle<FSpinBoxStyle>("Sequencer.HyperlinkSpinBox")) ]
420 Если (ListView.Pin()->GetAllowAddRemove())
423   Операция — BoxArgs + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(LayersHorizontalPadding, LayersVerticalPadding)) [ SNew(SButton) .ContentPadding(FMargin(0,0)) .ToolTipText(LOCTEXT("DeleteLayer", "Delete mesh layer and remove from stack.")) .ButtonStyle(FModelingEditorUIStyle::Get().Get(), "MeshLayers.TransparentButton") .OnClicked_Lambda([this]() -> FReply { ListView.Pin()->DeleteMeshLayer(Element.Pin()); const IMeshLayersController* Ctrl = ListView.Pin()->GetController().Pin().Get(); Ctrl->RefreshLayersStackView(); return FReply::Handled(); }) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
450 Вызывает STableRow::Construct( STableRow::FArguments() .OnDragDetected(ListView.Pin().Get(), &SMeshLayersList::OnDragDetected) .OnCanAcceptDrop(ListView.Pin().Get(), &SMeshLayersList::OnCanAcceptDrop) .OnAcceptDrop(ListView.Pin().Get(), &SMeshLayersList::OnAcceptDrop) .ShowSelection(false) .Padding(FMargin(LayersHorizontalPadding, LayersVerticalPadding)) .Content() [ SNew(SBorder) .BorderImage_Lambda([this]() { // display highlight on selected layer only if (Element.Pin()->GetIndexInStack() == ListView.Pin()->GetController().Pin()->GetActiveLayer()) { return FModelingEditorUIStyle::Get().GetBrush("MeshLayers.SelectedLayerBorder"); } return FModelingEditorUIStyle::Get().GetBrush("MeshLayers.LayerBorder"); }) .Padding(FMargin(LayersHorizontalPadding, LayersVerticalPadding)) [ SArgumentNew(BoxArgs, SHorizontalBox) ] ], OwnerTable)
476 Вызывает Element.Pin()->OnRenameRequested.BindSP(EditNameWidget.Get(), &SInlineEditableTextBlock::EnterEditingMode)
```

<a id="sym-261276"></a>

## SMeshLayerItem::Construct::__anon27e5b8580202

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 351 · function

```
SMeshLayerItem::Construct::__anon27e5b8580202()
```

Лямбда AST · строки 351–355

```
350 Захват лямбды — [this]
352 Объявляет — const IMeshLayersController* Ctrl = ListView.Pin()->GetController().Pin().Get();
353 Объявляет — const FName LayerName = Ctrl->GetLayerName(Element.Pin()->GetIndexInStack());
354 Возвращает FText::FromName(LayerName)
```

<a id="sym-261277"></a>

## SMeshLayerItem::Construct::__anon27e5b8580302

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 357 · function

```
SMeshLayerItem::Construct::__anon27e5b8580302(const FText& InText, FText& OutErrorMessage)
```

Лямбда AST · строки 357–360

```
356 Захват лямбды — []
358 Объявляет — static FString IllegalNameCharacters = "^<>:\"/\\|?*";
359 Возвращает FName::IsValidXName(InText.ToString(), FString(IllegalNameCharacters), &OutErrorMessage)
```

<a id="sym-261278"></a>

## SMeshLayerItem::Construct::__anon27e5b8580402

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 385 · function

```
double SMeshLayerItem::Construct::__anon27e5b8580402()
```

Лямбда AST · строки 385–388

```
384 Захват лямбды — [this]
386 Объявляет — IMeshLayersController* Ctrl = ListView.Pin()->GetController().Pin().Get();
387 Возвращает Ctrl->GetLayerWeight(Element.Pin()->GetIndexInStack())
```

<a id="sym-261279"></a>

## SMeshLayerItem::Construct::__anon27e5b8580502

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 390 · function

```
SMeshLayerItem::Construct::__anon27e5b8580502()
```

Лямбда AST · строки 390–392

```
389 Захват лямбды — [this]
391 Вызывает GEditor->BeginTransaction(LOCTEXT("MeshLayers_SetWeight_Slider", "Set Layer Weight"))
```

<a id="sym-261280"></a>

## SMeshLayerItem::Construct::__anon27e5b8580602

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 394 · function

```
SMeshLayerItem::Construct::__anon27e5b8580602(const float NewValue)
```

Лямбда AST · строки 394–407

```
393 Захват лямбды — [this]
396 Объявляет — const bool bIsTextEntry = !GEditor->IsTransactionActive();
397 Если (bIsTextEntry)
399   Вызывает GEditor->BeginTransaction(LOCTEXT("MeshLayers_SetWeight_ValueChange", "Set Layer Weight"))
401 Объявляет — IMeshLayersController* Ctrl = ListView.Pin()->GetController().Pin().Get();
402 Вызывает Ctrl->SetLayerWeight(Element.Pin()->GetIndexInStack(), NewValue, EPropertyChangeType::Interactive)
403 Если (bIsTextEntry)
405   Вызывает GEditor->EndTransaction()
```

<a id="sym-261281"></a>

## SMeshLayerItem::Construct::__anon27e5b8580702

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 410 · function

```
SMeshLayerItem::Construct::__anon27e5b8580702(float LastValue)
```

Лямбда AST · строки 410–414

```
409 Захват лямбды — [this]
411 Объявляет — IMeshLayersController* Ctrl = ListView.Pin()->GetController().Pin().Get();
412 Вызывает Ctrl->SetLayerWeight(Element.Pin()->GetIndexInStack(), LastValue, EPropertyChangeType::ValueSet)
413 Вызывает GEditor->EndTransaction()
```

<a id="sym-261282"></a>

## SMeshLayerItem::Construct::__anon27e5b8580802

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 435 · function

```
FReply SMeshLayerItem::Construct::__anon27e5b8580802()
```

Лямбда AST · строки 435–440

```
434 Захват лямбды — [this]
436 Вызывает ListView.Pin()->DeleteMeshLayer(Element.Pin())
437 Объявляет — const IMeshLayersController* Ctrl = ListView.Pin()->GetController().Pin().Get();
438 Вызывает Ctrl->RefreshLayersStackView()
439 Возвращает FReply::Handled()
```

<a id="sym-261283"></a>

## SMeshLayerItem::Construct::__anon27e5b8580902

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 461 · function

```
SMeshLayerItem::Construct::__anon27e5b8580902()
```

Лямбда AST · строки 461–468

```
460 Захват лямбды — [this]
463 Если (Element.Pin()->GetIndexInStack() == ListView.Pin()->GetController().Pin()->GetActiveLayer())
465   Возвращает FModelingEditorUIStyle::Get().GetBrush("MeshLayers.SelectedLayerBorder")
467 Возвращает FModelingEditorUIStyle::Get().GetBrush("MeshLayers.LayerBorder")
```

<a id="sym-261284"></a>

## SMeshLayerItem::OnNameCommitted

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 479 · function

```
void SMeshLayerItem::OnNameCommitted(const FText & InText,ETextCommit::Type InCommitType) const
```

AST · строки 479–486

```
481 Вызывает GEditor->BeginTransaction(LOCTEXT("MeshLayers_ChangeName", "Change Mesh Layer Name"))
482 Объявляет — const FName NewName = FName(InText.ToString());
483 Объявляет — const IMeshLayersController* Ctrl = ListView.Pin()->GetController().Pin().Get();
484 Вызывает Ctrl->SetLayerName(Element.Pin()->GetIndexInStack(), NewName)
485 Вызывает GEditor->EndTransaction()
```

<a id="sym-261285"></a>

## SMeshLayerItem::GetName

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 488 · function

```
FText SMeshLayerItem::GetName() const
```

AST · строки 488–493

```
490 Объявляет — const IMeshLayersController* Ctrl = ListView.Pin()->GetController().Pin().Get();
491 Объявляет — const FName LayerName = Ctrl->GetLayerName(Element.Pin()->GetIndexInStack());
492 Возвращает FText::FromName(LayerName)
```

<a id="sym-261286"></a>

## SMeshLayerItem::IsLayerEnabled

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 495 · function

```
bool SMeshLayerItem::IsLayerEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 495–500

```
499 Возвращает true
```

<a id="sym-261287"></a>

## FMeshLayerStackDragDropOp::New

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 507 · function

```
TSharedRef<FMeshLayerStackDragDropOp> FMeshLayerStackDragDropOp::New(TWeakPtr<FMeshLayerElement> InElement)
```

AST · строки 507–513

```
509 Объявляет — TSharedRef<FMeshLayerStackDragDropOp> Operation = MakeShared<FMeshLayerStackDragDropOp>();
510 Записывает в Operation->Element значение InElement
511 Вызывает Operation->Construct()
512 Возвращает Operation
```

<a id="sym-261288"></a>

## FMeshLayerStackDragDropOp::GetDefaultDecorator

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 515 · function

```
TSharedPtr<SWidget> FMeshLayerStackDragDropOp::GetDefaultDecorator() const
```

AST · строки 515–525

```
517 Возвращает SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(STextBlock) .Text(FText::FromName(Element.Pin()->GetLayerList().Pin()->GetController().Pin()-> GetLayerName(Element.Pin()->GetIndexInStack()))) ]
```

<a id="sym-261289"></a>

## FMeshLayerStackDragDropOp::GetIndexToMoveTo

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.cpp, строка 527 · function

```
int32 FMeshLayerStackDragDropOp::GetIndexToMoveTo(const TSharedPtr<FMeshLayerElement> & InDraggedElement,const TSharedPtr<FMeshLayerElement> & InTargetElement,const EItemDropZone InDropZone)
```

AST · строки 527–564

```
533 Объявляет — const int32 DraggedItemIndex = InDraggedElement->GetIndexInStack();
534 Объявляет — const int32 TargetItemIndex = InTargetElement->GetIndexInStack();
535 Если (DraggedItemIndex == TargetItemIndex)
537   Возвращает INDEX_NONE
541 Объявляет — int32 IndexToMoveDragItemTo = INDEX_NONE;
542 Объявляет — bool bDraggingDown = DraggedItemIndex <= TargetItemIndex;
543 Выбор ветви — switch (InDropZone)
545   Ветка EItemDropZone::AboveItem
546     Записывает в IndexToMoveDragItemTo значение bDraggingDown ? TargetItemIndex - 1 : TargetItemIndex
547     Выходит из ближайшего цикла или switch — break;
548   Ветка EItemDropZone::BelowItem
549     Записывает в IndexToMoveDragItemTo значение bDraggingDown ? TargetItemIndex : TargetItemIndex + 1
550     Выходит из ближайшего цикла или switch — break;
551   Ветка EItemDropZone::OntoItem
552     Записывает в IndexToMoveDragItemTo значение TargetItemIndex
553     Выходит из ближайшего цикла или switch — break;
554   Ветка default
555     Вызывает checkNoEntry()
558 Если (DraggedItemIndex == IndexToMoveDragItemTo)
560   Возвращает INDEX_NONE
563 Возвращает IndexToMoveDragItemTo
```

<a id="sym-261290"></a>

## FMeshLayerElement::MakeListRowWidget

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 18 · prototype

```
TSharedRef<ITableRow> FMeshLayerElement::MakeListRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FMeshLayerElement> InMeshLayerElement,TSharedPtr<SMeshLayersList> InMeshLayerListWidget)
```

[Разбор связанной реализации](symbols-0262.md#sym-261262)

<a id="sym-261291"></a>

## FMeshLayerElement::Make

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 23 · function

```
TSharedRef<FMeshLayerElement> FMeshLayerElement::Make(const int32 InLayerIndex,const TSharedPtr<SMeshLayersList> & InLayerListWidget)
```

AST · строки 23–29

```
27 Объявляет — FMeshLayerElement* NewElement = new FMeshLayerElement(InLayerIndex, InLayerListWidget);
28 Возвращает MakeShareable(NewElement)
```

<a id="sym-261292"></a>

## FMeshLayerElement::GetIndexInStack

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 31 · function

```
int32 FMeshLayerElement::GetIndexInStack() const
```

AST · строки 31–31

```
31 Возвращает IndexInStack
```

<a id="sym-261293"></a>

## FMeshLayerElement::SetIndexInStack

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 32 · function

```
void FMeshLayerElement::SetIndexInStack(const int32 InIndex)
```

Выполняет присваивание IndexInStack из InIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в IndexInStack значение InIndex
```

<a id="sym-261294"></a>

## FMeshLayerElement::GetLayerList

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 34 · function

```
TWeakPtr<SMeshLayersList> FMeshLayerElement::GetLayerList() const
```

AST · строки 34–34

```
34 Возвращает LayerListWidget
```

<a id="sym-261295"></a>

## FMeshLayerElement::DECLARE_DELEGATE

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 36 · prototype

```
FMeshLayerElement::DECLARE_DELEGATE(FOnRenameRequested)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-261296"></a>

## FMeshLayerElement::FMeshLayerElement

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 44 · prototype

```
FMeshLayerElement::FMeshLayerElement()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-261297"></a>

## FMeshLayerElement::FMeshLayerElement

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 45 · function

```
FMeshLayerElement::FMeshLayerElement(const int32 InIndexInStack,const TSharedPtr<SMeshLayersList> & InLayerListWidget)
```

AST · строки 45–49

```
47 Инициализирует — : IndexInStack(InIndexInStack), LayerListWidget(InLayerListWidget)
49 Пустое тело функции.
```

<a id="sym-261298"></a>

## SMeshLayersList::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 58 · function

```
SMeshLayersList::SLATE_BEGIN_ARGS(SMeshLayersList)
```

AST · строки 58–60

```
59 Инициализирует — : _InAllowAddRemove(true) , _InAllowReordering(true)
60 Пустое тело функции.
```

<a id="sym-261299"></a>

## SMeshLayersList::SLATE_ARGUMENT

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 61 · prototype

```
SMeshLayersList::SLATE_ARGUMENT(TWeakPtr<IMeshLayersController>,InController)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-261300"></a>

## SMeshLayersList::Construct

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 69 · prototype

```
void SMeshLayersList::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0262.md#sym-261263)

<a id="sym-261301"></a>

## SMeshLayersList::MakeListRowWidget

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 71 · prototype

```
TSharedRef<ITableRow> SMeshLayersList::MakeListRowWidget(TSharedPtr<FMeshLayerElement> InLayerElement,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0262.md#sym-261264)

<a id="sym-261302"></a>

## SMeshLayersList::OnDragDetected

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 74 · prototype

```
FReply SMeshLayersList::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0262.md#sym-261272)

Комментарий исходника

```
drag and drop operations
```

<a id="sym-261303"></a>

## SMeshLayersList::OnCanAcceptDrop

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 77 · prototype

```
TOptional<EItemDropZone> SMeshLayersList::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FMeshLayerElement> TargetLayer)
```

[Разбор связанной реализации](symbols-0262.md#sym-261273)

<a id="sym-261304"></a>

## SMeshLayersList::OnAcceptDrop

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 81 · prototype

```
FReply SMeshLayersList::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FMeshLayerElement> TargetLayer)
```

[Разбор связанной реализации](symbols-0262.md#sym-261274)

<a id="sym-261305"></a>

## SMeshLayersList::OnSelectionChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 88 · prototype

```
void SMeshLayersList::OnSelectionChanged(TSharedPtr<FMeshLayerElement> InLayer,ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261268)

Комментарий исходника

```
renaming
```

<a id="sym-261306"></a>

## SMeshLayersList::OnItemClicked

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 89 · prototype

```
void SMeshLayersList::OnItemClicked(TSharedPtr<FMeshLayerElement> InLayer)
```

[Разбор связанной реализации](symbols-0262.md#sym-261269)

<a id="sym-261307"></a>

## SMeshLayersList::RequestRenameSelectedLayer

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 90 · prototype

```
void SMeshLayersList::RequestRenameSelectedLayer() const
```

[Разбор связанной реализации](symbols-0262.md#sym-261271)

<a id="sym-261308"></a>

## SMeshLayersList::OnKeyDown

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 94 · prototype

```
FReply SMeshLayersList::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0262.md#sym-261265)

Комментарий исходника

```
delete layer from stack
```

<a id="sym-261309"></a>

## SMeshLayersList::DeleteMeshLayer

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 95 · prototype

```
void SMeshLayersList::DeleteMeshLayer(TSharedPtr<FMeshLayerElement> LayerToDelete)
```

[Разбор связанной реализации](symbols-0262.md#sym-261266)

<a id="sym-261310"></a>

## SMeshLayersList::RefreshAndRestore

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 98 · prototype

```
void SMeshLayersList::RefreshAndRestore()
```

[Разбор связанной реализации](symbols-0262.md#sym-261267)

Комментарий исходника

```
must be called after refresh
```

<a id="sym-261311"></a>

## SMeshLayersList::GetLayers

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 100 · function

```
TArray<TSharedPtr<FMeshLayerElement>> & SMeshLayersList::GetLayers()
```

Границы Ctags · строки 100–100

```
100 Возвращает Layers
```

<a id="sym-261312"></a>

## SMeshLayersList::GetController

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 101 · function

```
TWeakPtr<IMeshLayersController> SMeshLayersList::GetController()
```

AST · строки 101–101

```
101 Возвращает Controller
```

<a id="sym-261313"></a>

## SMeshLayersList::GetAllowReordering

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 103 · function

```
bool SMeshLayersList::GetAllowReordering() const
```

AST · строки 103–103

```
103 Возвращает bAllowReordering
```

<a id="sym-261314"></a>

## SMeshLayersList::GetAllowAddRemove

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 104 · function

```
bool SMeshLayersList::GetAllowAddRemove() const
```

AST · строки 104–104

```
104 Возвращает bAllowAddRemove
```

<a id="sym-261315"></a>

## SMeshLayerItem::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 124 · function

```
SMeshLayerItem::SLATE_BEGIN_ARGS(SMeshLayerItem)
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-261316"></a>

## SMeshLayerItem::SLATE_ARGUMENT

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 125 · prototype

```
SMeshLayerItem::SLATE_ARGUMENT(TWeakPtr<SMeshLayersList>,InMeshLayersList)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-261317"></a>

## SMeshLayerItem::OnNameCommitted

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 132 · prototype

```
void SMeshLayerItem::OnNameCommitted(const FText & InText,ETextCommit::Type InCommitType) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261284)

Комментарий исходника

```
RENAMING op
```

<a id="sym-261318"></a>

## SMeshLayerItem::GetName

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 133 · prototype

```
FText SMeshLayerItem::GetName() const
```

[Разбор связанной реализации](symbols-0262.md#sym-261285)

<a id="sym-261319"></a>

## SMeshLayerItem::IsLayerEnabled

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 141 · prototype

```
bool SMeshLayerItem::IsLayerEnabled() const
```

[Разбор связанной реализации](symbols-0262.md#sym-261286)

<a id="sym-261320"></a>

## FMeshLayerStackDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 155 · prototype

```
FMeshLayerStackDragDropOp::DRAG_DROP_OPERATOR_TYPE(FMeshLayerStackDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-261321"></a>

## FMeshLayerStackDragDropOp::GetDefaultDecorator

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 159 · prototype

```
TSharedPtr<SWidget> FMeshLayerStackDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0262.md#sym-261288)

<a id="sym-261322"></a>

## FMeshLayerStackDragDropOp::GetIndexToMoveTo

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayers.h, строка 161 · prototype

```
int32 FMeshLayerStackDragDropOp::GetIndexToMoveTo(const TSharedPtr<FMeshLayerElement> & InDraggedElement,const TSharedPtr<FMeshLayerElement> & InTargetElement,const EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0262.md#sym-261289)

<a id="sym-261323"></a>

## SMeshLayersStack::Construct

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayersStack.cpp, строка 11 · function

```
void SMeshLayersStack::Construct(const FArguments & InArgs,const TWeakPtr<IMeshLayersController> & InController)
```

AST · строки 11–85

```
15 Записывает в Controller значение InController
16 Вызывает Controller.Pin()->SetLayerStackView(SharedThis(this))
18 Объявляет — SVerticalBox::FArguments BoxArgs;
20 Если (InArgs._InAllowAddRemove)
22   Операция — BoxArgs + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) .Padding(0.0f) [ SNew(SBorder) .Padding(0.0f) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .FillWidth(1.f) .Padding(6.0f, 4.0f) [ SNew(SPositiveActionButton) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddNewMeshLayerLabel", "Add Layer")) .ToolTipText(LOCTEXT("AddNewToolTip", "Add a new mesh layer")) .OnClicked_Lambda([this]() { IMeshLayersController* AssetController = Controller.Pin().Get(); if (!AssetController) { return FReply::Unhandled(); } // add a new layer to the stack AssetController->AddMeshLayer(); RefreshStackView(); return FReply::Handled(); }) ] ] ] ]
68 Операция — BoxArgs +SVerticalBox::Slot() .Padding(0.0f) .HAlign(HAlign_Fill) [ SAssignNew( ListView, SMeshLayersList ) .InController(Controller) .InAllowReordering(InArgs._InAllowReordering) .InAllowAddRemove(InArgs._InAllowAddRemove) ]
79 Операция — ChildSlot [ SArgumentNew(BoxArgs, SVerticalBox) ]
84 Вызывает RefreshStackView()
```

<a id="sym-261324"></a>

## SMeshLayersStack::Construct::__anonce88b34e0102

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayersStack.cpp, строка 50 · function

```
SMeshLayersStack::Construct::__anonce88b34e0102()
```

Лямбда AST · строки 50–61

```
49 Захват лямбды — [this]
51 Объявляет — IMeshLayersController* AssetController = Controller.Pin().Get();
52 Если (!AssetController)
54   Возвращает FReply::Unhandled()
58 Вызывает AssetController->AddMeshLayer()
59 Вызывает RefreshStackView()
60 Возвращает FReply::Handled()
```

<a id="sym-261325"></a>

## SMeshLayersStack::RefreshStackView

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SMeshLayersStack.cpp, строка 87 · function

```
void SMeshLayersStack::RefreshStackView() const
```

AST · строки 87–111

```
89 Объявляет — const TSharedPtr<IMeshLayersController> SLController = Controller.Pin();
90 Если (!SLController.IsValid())
92   Завершает вызов без значения
96 Объявляет — const int32 NumLayers = SLController->GetNumMeshLayers();
99 Вызывает ListView->GetLayers().Reset()
102 Цикл — for (int32 LayerIdx = 0; LayerIdx < NumLayers; ++LayerIdx)
105   Объявляет — TSharedPtr<FMeshLayerElement> StackElement = FMeshLayerElement::Make(LayerIdx, ListView);
106   Вызывает ListView->GetLayers().Add(StackElement)
110 Вызывает ListView->RefreshAndRestore()
```

<a id="sym-261326"></a>

## STickDelegateWidget::Construct

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/STickDelegateWidget.cpp, строка 5 · function

```
void STickDelegateWidget::Construct(const FArguments & InArgs)
```

AST · строки 5–13

```
7 Записывает в OnTickDelegate значение InArgs._OnTickDelegate
9 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-261327"></a>

## STickDelegateWidget::Tick

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/STickDelegateWidget.cpp, строка 15 · function

```
void STickDelegateWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 15–20

```
17 Вызывает OnTickDelegate.ExecuteIfBound(AllottedGeometry, InCurrentTime, InDeltaTime)
19 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-261328"></a>

## SToolInputAssetComboPanel::Construct

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetComboPanel.cpp, строка 27 · function

```
void SToolInputAssetComboPanel::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 27–280

```
29 Записывает в this->ComboButtonTileSize значение InArgs._ComboButtonTileSize
30 Записывает в this->FlyoutTileSize значение InArgs._FlyoutTileSize
31 Записывает в this->FlyoutSize значение InArgs._FlyoutSize
32 Записывает в this->Property значение InArgs._Property
33 Записывает в this->CollectionSets значение InArgs._CollectionSets
34 Записывает в this->OnSelectionChanged значение InArgs._OnSelectionChanged
35 Записывает в RecentAssetsProvider значение InArgs._RecentAssetsProvider
36 Записывает в this->ThumbnailDisplayMode значение InArgs._ThumbnailDisplayMode
38 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS for (FNamedCollectionList& CollectionSet : CollectionSets)
42 Если (CollectionSet.Collections.IsEmpty() && !CollectionSet.CollectionNames.IsEmpty())
44   Вызывает CollectionSet.Collections.Reserve(CollectionSet.CollectionNames.Num())
45   Перебор — for (const FCollectionNameType& CollectionName : CollectionSet.CollectionNames)
47     Вызывает CollectionSet.Collections.Emplace( FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), CollectionName)
51   Вызывает CollectionSet.CollectionNames.Empty()
54 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // validate arguments if ( InArgs._AssetClassType == nullptr )
59 Вызывает UE::ModelingUI::SetCustomWidgetErrorString(LOCTEXT("MissingAssetType", "Please specify an AssetClassType."), this->ChildSlot)
60 Завершает вызов без значения
62 Записывает в this->AssetClassType значение InArgs._AssetClassType
64 Объявляет — FText UseTooltipText = Property.IsValid() ? Property->GetToolTipText() : InArgs._ToolTipText;
67 Записывает в ThumbnailPool значение MakeShared<FAssetThumbnailPool>(20, 1.0 /** must be large or thumbnails will not render?? */ )
68 Вызывает ensure(ThumbnailPool.IsValid())
71 Объявляет — FAssetThumbnailConfig ThumbnailConfig;
72 Записывает в ThumbnailConfig.bAllowRealTimeOnHovered значение false
73 Записывает в this->AssetThumbnail значение MakeShared<FAssetThumbnail>(FAssetData(), ComboButtonTileSize.X, ComboButtonTileSize.Y, ThumbnailPool)
75 Объявляет — TSharedPtr<SWidget> AssetDisplay = nullptr;
77 Если (ThumbnailDisplayMode == EThumbnailDisplayMode::AssetThumbnail)
79   Записывает в AssetDisplay значение SNew(SBox) .WidthOverride(ComboButtonTileSize.X) .HeightOverride(ComboButtonTileSize.Y) [ SAssignNew(ThumbnailBorder, SBorder) .Padding(0) .BorderImage(FStyleDefaults::GetNoBrush()) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnMouseDoubleClick(this, &SToolInputAssetComboPanel::OnAssetThumbnailDoubleClick) [ SNew(SBox) .WidthOverride(ComboButtonTileSize.X) .HeightOverride(ComboButtonTileSize.Y) [ AssetThumbnail->MakeThumbnailWidget(ThumbnailConfig) ] ] ]
99 Иначе
99   Если (ThumbnailDisplayMode == EThumbnailDisplayMode::AssetName)
101     Записывает в AssetDisplay значение SNew(SBox) [ SAssignNew(ThumbnailBorder, SBorder) .Padding(0) .BorderImage(FStyleDefaults::GetNoBrush()) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnMouseDoubleClick(this, &SToolInputAssetComboPanel::OnAssetThumbnailDoubleClick) [ SNew(STextBlock) .Text_Lambda([this]() { return FText::FromName(AssetThumbnail->GetAssetData().AssetName); }) ] ]
119 Записывает в ComboButton значение SNew(SComboButton) .ToolTipText(UseTooltipText) .HasDownArrow(false) .ButtonContent() [ SNew(SAssetDropTarget) .OnAreAssetsAcceptableForDropWithReason_Lambda( [this](TArrayView<FAssetData> InAssets, FText& OutReason) { UObject* AssetObject = InAssets[0].GetAsset(); if ( (AssetObject != nullptr) && AssetObject->IsA(this->AssetClassType)) { return true; } return false; }) .OnAssetsDropped_Lambda( [this](const FDragDropEvent&, TArrayView<FAssetData> InAssets) { this->NewAssetSelected(InAssets[0].GetAsset()); }) [ SNew(SBorder) .Visibility(EVisibility::SelfHitTestInvisible) .Padding(FMargin(0.0f)) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.DropShadow")) [ SNew(SOverlay) +SOverlay::Slot() //.Padding(1) [ SNew(SBox) .WidthOverride(75.f) [ SNew(SVerticalBox) // Thumbnail or Label + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ AssetDisplay.ToSharedRef() ] ] ] ] ] ]
166 Объявляет — EThumbnailLabel::Type TileThumbnailLabel = InArgs._AssetThumbnailLabel;
167 Объявляет — bool bForceShowEngineContent = InArgs._bForceShowEngineContent;
168 Объявляет — bool bForceShowPluginContent = InArgs._bForceShowPluginContent;
169 Объявляет — EAssetViewType::Type AssetViewType = InArgs._AssetViewType;
171 Вызывает ComboButton->SetOnGetMenuContent(FOnGetContent::CreateLambda([this, TileThumbnailLabel,bForceShowEngineContent, bForceShowPluginContent, AssetViewType]() { // Configure filter for asset picker FAssetPickerConfig Config; Config.SelectionMode = ESelectionMode::Single; Config.Filter.bRecursiveClasses = true; Config.Filter.ClassPaths.Add( this->AssetClassType->GetClassPathName() ); Config.Filter.bRecursivePaths = true; //Config.Filter.bIncludeOnlyOnDiskAssets = true; Config.InitialAssetViewType = AssetViewType; Config.bFocusSearchBoxWhenOpened = true; Config.bAllowNullSelection = true; Config.bAllowDragging = false; Config.ThumbnailLabel = TileThumbnailLabel; Config.OnAssetSelected = FOnAssetSelected::CreateSP(this, &SToolInputAssetComboPanel::NewAssetSelected); Config.bForceShowEngineContent = bForceShowEngineContent; Config.bForceShowPluginContent = bForceShowPluginContent; // build asset picker UI TSharedRef<SToolInputAssetPicker> AssetPickerWidget = SNew( SToolInputAssetPicker ) .IsEnabled( true ) .AssetPickerConfig( Config ); TSharedRef<SVerticalBox> PopupContent = SNew(SVerticalBox); int32 FilterButtonBarVertPadding = 2; UpdateRecentAssets(); if ( RecentAssetsProvider.IsValid() && RecentAssetData.Num() > 0 ) { TSharedRef<SListView<TSharedPtr<FRecentAssetInfo>>> RecentsListView = SNew(SListView<TSharedPtr<FRecentAssetInfo>>) .Orientation(Orient_Horizontal) .ListItemsSource(&RecentAssetData) .OnGenerateRow(this, &SToolInputAssetComboPanel::OnGenerateWidgetForRecentList) .OnSelectionChanged_Lambda([this](TSharedPtr<FRecentAssetInfo> SelectedItem, ESelectInfo::Type SelectInfo) { NewAssetSelected(SelectedItem->AssetData); }) .ClearSelectionOnClick(false) .SelectionMode(ESelectionMode::Single); PopupContent->AddSlot() .AutoHeight() [ SNew(SBox) .Padding(6.0f) .HeightOverride(FlyoutTileSize.Y + 30.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("RecentsHeaderText", "Recently Used")) ] + SVerticalBox::Slot() .AutoHeight() [ RecentsListView->AsShared() ] ] ]; } else { FilterButtonBarVertPadding = 10; } if (CollectionSets.Num() > 0) { PopupContent->AddSlot() .AutoHeight() .Padding(10, FilterButtonBarVertPadding, 4, 2) [ MakeCollectionSetsButtonPanel(AssetPickerWidget) ]; } PopupContent->AddSlot() [ SNew(SBox) .Padding(6.0f) .HeightOverride(FlyoutSize.Y) .WidthOverride(FlyoutSize.X) [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush("Menu.Background") ) [ AssetPickerWidget ] ] ]; return PopupContent; }))
268 Вызывает RefreshThumbnailFromProperty()
270 Если (InArgs._InitiallySelectedAsset.IsValid())
272   Вызывает NewAssetSelected(InArgs._InitiallySelectedAsset)
275 Операция — ChildSlot [ ComboButton->AsShared() ]
```

<a id="sym-261329"></a>

## SToolInputAssetComboPanel::Construct::__anon0e1ffd690102

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetComboPanel.cpp, строка 112 · function

```
SToolInputAssetComboPanel::Construct::__anon0e1ffd690102()
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [this]
113 Возвращает FText::FromName(AssetThumbnail->GetAssetData().AssetName)
```

<a id="sym-261330"></a>

## SToolInputAssetComboPanel::Construct::__anon0e1ffd690202

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetComboPanel.cpp, строка 125 · function

```
SToolInputAssetComboPanel::Construct::__anon0e1ffd690202(TArrayView<FAssetData> InAssets, FText& OutReason)
```

Лямбда AST · строки 125–132

```
125 Захват лямбды — [this]
126 Объявляет — UObject* AssetObject = InAssets[0].GetAsset();
127 Если ( (AssetObject != nullptr) && AssetObject->IsA(this->AssetClassType))
129   Возвращает true
131 Возвращает false
```

<a id="sym-261331"></a>

## SToolInputAssetComboPanel::Construct::__anon0e1ffd690302

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetComboPanel.cpp, строка 134 · function

```
SToolInputAssetComboPanel::Construct::__anon0e1ffd690302(const FDragDropEvent&, TArrayView<FAssetData> InAssets)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [this]
135 Вызывает this->NewAssetSelected(InAssets[0].GetAsset())
```

<a id="sym-261332"></a>

## SToolInputAssetComboPanel::Construct::__anon0e1ffd690402

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetComboPanel.cpp, строка 172 · function

```
SToolInputAssetComboPanel::Construct::__anon0e1ffd690402()
```

Лямбда AST · строки 172–264

```
171 Захват лямбды — [this, TileThumbnailLabel,bForceShowEngineContent, bForceShowPluginContent, AssetViewType]
174 Объявляет — FAssetPickerConfig Config;
175 Записывает в Config.SelectionMode значение ESelectionMode::Single
176 Записывает в Config.Filter.bRecursiveClasses значение true
177 Вызывает Config.Filter.ClassPaths.Add( this->AssetClassType->GetClassPathName() )
178 Записывает в Config.Filter.bRecursivePaths значение true
180 Записывает в Config.InitialAssetViewType значение AssetViewType
181 Записывает в Config.bFocusSearchBoxWhenOpened значение true
182 Записывает в Config.bAllowNullSelection значение true
183 Записывает в Config.bAllowDragging значение false
184 Записывает в Config.ThumbnailLabel значение TileThumbnailLabel
185 Записывает в Config.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SToolInputAssetComboPanel::NewAssetSelected)
186 Записывает в Config.bForceShowEngineContent значение bForceShowEngineContent
187 Записывает в Config.bForceShowPluginContent значение bForceShowPluginContent
190 Объявляет — TSharedRef<SToolInputAssetPicker> AssetPickerWidget = SNew( SToolInputAssetPicker ) .IsEnabled( true ) .AssetPickerConfig( Config );
194 Объявляет — TSharedRef<SVerticalBox> PopupContent = SNew(SVerticalBox);
196 Объявляет — int32 FilterButtonBarVertPadding = 2;
197 Вызывает UpdateRecentAssets()
198 Если ( RecentAssetsProvider.IsValid() && RecentAssetData.Num() > 0 )
200   Объявляет — TSharedRef<SListView<TSharedPtr<FRecentAssetInfo>>> RecentsListView = SNew(SListView<TSharedPtr<FRecentAssetInfo>>) .Orientation(Orient_Horizontal) .ListItemsSource(&RecentAssetData) .OnGenerateRow(this, &SToolInputAssetComboPanel::OnGenerateWidgetForRecentList) .OnSelectionChanged_Lambda([this](TSharedPtr<FRecentAssetInfo> SelectedItem, ESelectInfo::Type SelectInfo) { NewAssetSelected(SelectedItem->AssetData); }) .ClearSelectionOnClick(false) .SelectionMode(ESelectionMode::Single);
211   Операция — PopupContent->AddSlot() .AutoHeight() [ SNew(SBox) .Padding(6.0f) .HeightOverride(FlyoutTileSize.Y + 30.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("RecentsHeaderText", "Recently Used")) ] + SVerticalBox::Slot() .AutoHeight() [ RecentsListView->AsShared() ] ] ]
233 Иначе
235   Записывает в FilterButtonBarVertPadding значение 10
238 Если (CollectionSets.Num() > 0)
240   Операция — PopupContent->AddSlot() .AutoHeight() .Padding(10, FilterButtonBarVertPadding, 4, 2) [ MakeCollectionSetsButtonPanel(AssetPickerWidget) ]
248 Операция — PopupContent->AddSlot() [ SNew(SBox) .Padding(6.0f) .HeightOverride(FlyoutSize.Y) .WidthOverride(FlyoutSize.X) [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush("Menu.Background") ) [ AssetPickerWidget ] ] ]
263 Возвращает PopupContent
```

<a id="sym-261333"></a>

## SToolInputAssetComboPanel::Construct::__anon0e1ffd690402::__anon0e1ffd690502

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetComboPanel.cpp, строка 205 · function

```
SToolInputAssetComboPanel::Construct::__anon0e1ffd690402::__anon0e1ffd690502(TSharedPtr<FRecentAssetInfo> SelectedItem, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 205–207

```
204 Захват лямбды — [this]
206 Вызывает NewAssetSelected(SelectedItem->AssetData)
```

<a id="sym-261334"></a>

## SToolInputAssetComboPanel::RefreshThumbnailFromProperty

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetComboPanel.cpp, строка 283 · function

```
void SToolInputAssetComboPanel::RefreshThumbnailFromProperty()
```

AST · строки 283–293

```
285 Если (Property.IsValid())
287   Объявляет — FAssetData AssetData;
288   Если (Property->GetValue(AssetData) == FPropertyAccess::Result::Success)
290     Вызывает AssetThumbnail->SetAsset(AssetData)
```

<a id="sym-261335"></a>

## SToolInputAssetComboPanel::RefreshThumbnail

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetComboPanel.cpp, строка 295 · function

```
void SToolInputAssetComboPanel::RefreshThumbnail(const FAssetData & InAssetData) const
```

AST · строки 295–301

```
297 Если (InAssetData.IsValid())
299   Вызывает AssetThumbnail->SetAsset(InAssetData)
```

<a id="sym-261336"></a>

## SToolInputAssetComboPanel::MakeCollectionSetsButtonPanel

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetComboPanel.cpp, строка 303 · function

```
TSharedRef<SWidget> SToolInputAssetComboPanel::MakeCollectionSetsButtonPanel(TSharedRef<SToolInputAssetPicker> AssetPickerView)
```

AST · строки 303–354

```
305 Записывает в ActiveCollectionSetIndex значение 0
307 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
309 Цикл — for ( int32 Index = 0; Index <= CollectionSets.Num(); ++Index)
311   Операция — HorizontalBox->AddSlot() .AutoWidth() .Padding(4,0) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .HAlign(HAlign_Center) .OnCheckStateChanged_Lambda([this, Index, AssetPickerView](ECheckBoxState NewState) { if ( NewState == ECheckBoxState::Checked ) { if (Index == 0) { AssetPickerView->UpdateAssetSourceCollections(TArray<FCollectionRef>()); } else { AssetPickerView->UpdateAssetSourceCollections(this->CollectionSets[Index - 1].Collections); } ActiveCollectionSetIndex = Index; } }) .IsChecked_Lambda([this, Index]() -> ECheckBoxState { return (this->ActiveCollectionSetIndex == Index) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(4, 2)) .AutoWidth() [ SNew(STextBlock) .Justification(ETextJustify::Center) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Text( (Index == 0) ? LOCTEXT("AllFilterLabel", "Show All") : FText::FromString(CollectionSets[Index-1].Name) ) ] ] ]
353 Возвращает HorizontalBox
```

<a id="sym-261337"></a>

## SToolInputAssetComboPanel::MakeCollectionSetsButtonPanel::__anon0e1ffd690602

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetComboPanel.cpp, строка 319 · function

```
SToolInputAssetComboPanel::MakeCollectionSetsButtonPanel::__anon0e1ffd690602(ECheckBoxState NewState)
```

Лямбда AST · строки 319–332

```
318 Захват лямбды — [this, Index, AssetPickerView]
320 Если ( NewState == ECheckBoxState::Checked )
322   Если (Index == 0)
324     Вызывает AssetPickerView->UpdateAssetSourceCollections(TArray<FCollectionRef>())
326   Иначе
328     Вызывает AssetPickerView->UpdateAssetSourceCollections(this->CollectionSets[Index - 1].Collections)
330   Записывает в ActiveCollectionSetIndex значение Index
```

<a id="sym-261338"></a>

## SToolInputAssetComboPanel::MakeCollectionSetsButtonPanel::__anon0e1ffd690702

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetComboPanel.cpp, строка 334 · function

```
ECheckBoxState SToolInputAssetComboPanel::MakeCollectionSetsButtonPanel::__anon0e1ffd690702()
```

Лямбда AST · строки 334–336

```
333 Захват лямбды — [this, Index]
335 Возвращает (this->ActiveCollectionSetIndex == Index) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-261339"></a>

## SToolInputAssetComboPanel::UpdateRecentAssets

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetComboPanel.cpp, строка 357 · function

```
void SToolInputAssetComboPanel::UpdateRecentAssets()
```

AST · строки 357–390

```
359 Если (RecentAssetsProvider.IsValid() == false)
361   Завершает вызов без значения
363 Объявляет — TArray<FAssetData> RecentAssets = RecentAssetsProvider->GetRecentAssetsList();
364 Объявляет — int32 NumRecent = RecentAssets.Num();
366 Цикл с условием — while (RecentAssetData.Num() < NumRecent)
368   Объявляет — FAssetThumbnailConfig ThumbnailConfig;
369   Записывает в ThumbnailConfig.bAllowRealTimeOnHovered значение false
371   Объявляет — TSharedPtr<FRecentAssetInfo> NewInfo = MakeShared<FRecentAssetInfo>();
372   Записывает в NewInfo->Index значение RecentAssetData.Num()
373   Вызывает RecentAssetData.Add(NewInfo)
375   Вызывает RecentThumbnails.Add(MakeShared<FAssetThumbnail>(FAssetData(), FlyoutTileSize.X, FlyoutTileSize.Y, ThumbnailPool))
376   Вызывает RecentThumbnailWidgets.Add(SNew(SBox) .WidthOverride(FlyoutTileSize.X) .HeightOverride(FlyoutTileSize.Y) [ RecentThumbnails[NewInfo->Index]->MakeThumbnailWidget(ThumbnailConfig) ])
384 Цикл — for (int32 k = 0; k < NumRecent; ++k)
386   Записывает в RecentAssetData[k]->AssetData значение RecentAssets[k]
387   Вызывает RecentThumbnails[k]->SetAsset(RecentAssets[k])
```

<a id="sym-261340"></a>

## SToolInputAssetComboPanel::OnGenerateWidgetForRecentList

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetComboPanel.cpp, строка 393 · function

```
TSharedRef<ITableRow> SToolInputAssetComboPanel::OnGenerateWidgetForRecentList(TSharedPtr<FRecentAssetInfo> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 393–403

```
395 Возвращает SNew(STableRow<TSharedPtr<FRecentAssetInfo>>, OwnerTable) //.Style(FAppStyle::Get(), "ProjectBrowser.TableRow") // do not like this style... //.ToolTipText( InItem->AssetData ) // todo - cannot be assigned to STableRow, needs to go on nested widget .Padding(2.0f) [ // todo: maybe add a border around this? RecentThumbnailWidgets[InItem->Index]->AsShared() ]
```

<a id="sym-261341"></a>

## SToolInputAssetComboPanel::NewAssetSelected

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetComboPanel.cpp, строка 406 · function

```
void SToolInputAssetComboPanel::NewAssetSelected(const FAssetData & AssetData)
```

AST · строки 406–423

```
408 Вызывает AssetThumbnail->SetAsset(AssetData)
410 Если (Property.IsValid())
412   Вызывает Property->SetValue(AssetData)
415 Если (RecentAssetsProvider.IsValid())
417   Вызывает RecentAssetsProvider->NotifyNewAsset(AssetData)
420 Вызывает OnSelectionChanged.ExecuteIfBound(AssetData)
422 Вызывает ComboButton->SetIsOpen(false)
```

<a id="sym-261342"></a>

## SToolInputAssetComboPanel::OnAssetThumbnailDoubleClick

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetComboPanel.cpp, строка 426 · function

```
FReply SToolInputAssetComboPanel::OnAssetThumbnailDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 426–442

```
428 Объявляет — const FAssetData& CurData = AssetThumbnail->GetAssetData();
429 Если (CurData.IsValid())
431   Объявляет — UObject* ObjectToEdit = CurData.GetAsset();
432   Если ( ObjectToEdit )
434     Вызывает GEditor->EditObject( ObjectToEdit )
439 Вызывает ComboButton->SetIsOpen(false)
441 Возвращает FReply::Handled()
```

<a id="sym-261343"></a>

## SToolInputAssetPicker::~SToolInputAssetPicker

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetPicker.cpp, строка 29 · function

```
SToolInputAssetPicker::~SToolInputAssetPicker()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-261344"></a>

## SToolInputAssetPicker::Construct

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetPicker.cpp, строка 33 · function

```
void SToolInputAssetPicker::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 33–234

```
35 Записывает в OnAssetsActivated значение InArgs._AssetPickerConfig.OnAssetsActivated
36 Записывает в OnAssetSelected значение InArgs._AssetPickerConfig.OnAssetSelected
37 Записывает в OnAssetEnterPressed значение InArgs._AssetPickerConfig.OnAssetEnterPressed
38 Записывает в bPendingFocusNextFrame значение InArgs._AssetPickerConfig.bFocusSearchBoxWhenOpened
39 Записывает в DefaultFilterMenuExpansion значение InArgs._AssetPickerConfig.DefaultFilterMenuExpansion
41 Если ( InArgs._AssetPickerConfig.bFocusSearchBoxWhenOpened )
43   Вызывает RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateSP( this, &SToolInputAssetPicker::SetFocusPostConstruct ) )
46 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox);
48 Операция — ChildSlot [ VerticalBox ]
53 Объявляет — TAttribute< FText > HighlightText;
54 Объявляет — EThumbnailLabel::Type ThumbnailLabel = InArgs._AssetPickerConfig.ThumbnailLabel;
56 Записывает в FrontendFilters значение MakeShareable(new FAssetFilterCollectionType())
58 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
60 Если (!InArgs._AssetPickerConfig.bAutohideSearchBar)
63   Записывает в HighlightText значение TAttribute< FText >(this, &SToolInputAssetPicker::GetHighlightedText)
64   Операция — HorizontalBox->AddSlot() .FillWidth(1.0f) [ SAssignNew( SearchBoxPtr, SAssetSearchBox ) .HintText(NSLOCTEXT( "ContentBrowser", "SearchBoxHint", "Search Assets" )) .OnTextChanged( this, &SToolInputAssetPicker::OnSearchBoxChanged ) .OnTextCommitted( this, &SToolInputAssetPicker::OnSearchBoxCommitted ) .DelayChangeNotificationsWhileTyping( true ) .OnKeyDownHandler( this, &SToolInputAssetPicker::HandleKeyDownFromSearchBox ) ]
76 Иначе
78   Операция — HorizontalBox->AddSlot() .FillWidth(1.0) [ SNew(SSpacer) ]
86 Операция — VerticalBox->AddSlot() .AutoHeight() .Padding(8.f, 0.f, 8.f, 8.f) [ HorizontalBox ]
94 Если (InArgs._AssetPickerConfig.bAllowNullSelection)
96   Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "ContentBrowser.NoneButton" ) .TextStyle( FAppStyle::Get(), "ContentBrowser.NoneButtonText" ) .Text( LOCTEXT("NoneButtonText", "( None )") ) .ToolTipText( LOCTEXT("NoneButtonTooltip", "Clears the asset selection.") ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SToolInputAssetPicker::OnNoneButtonClicked) ] // Trailing separator + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 4) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] ]
127 Объявляет — TArray<FCollectionRef> CollectionsFilter = InArgs._AssetPickerConfig.CollectionsFilter;
129 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (CollectionsFilter.IsEmpty() && !InArgs._AssetPickerConfig.Collections.IsEmpty())
133 Вызывает CollectionsFilter.Reserve(InArgs._AssetPickerConfig.Collections.Num())
134 Вызывает Algo::Transform( InArgs._AssetPickerConfig.Collections, CollectionsFilter, [](const FCollectionNameType& Collection) { return FCollectionRef(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), Collection); })
139 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS CurrentContentSources = FAssetViewContentSources(InArgs._AssetPickerConfig.Filter.PackagePaths, MoveTemp(CollectionsFilter));
142 Записывает в CurrentBackendFilter значение InArgs._AssetPickerConfig.Filter
143 Вызывает CurrentBackendFilter.PackagePaths.Reset()
146 Объявляет — FOnShouldFilterAsset ShouldFilterAssetDelegate;
148 Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
149 Вызывает AssetReferenceFilterContext.AddReferencingAssets(InArgs._AssetPickerConfig.AdditionalReferencingAssets)
150 Вызывает AssetReferenceFilterContext.AddReferencingAssetsFromPropertyHandle(InArgs._AssetPickerConfig.PropertyHandle)
152 Объявляет — TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = GEditor ? GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext) : nullptr;
153 Если (AssetReferenceFilter.IsValid())
155   Объявляет — FOnShouldFilterAsset ConfigFilter = InArgs._AssetPickerConfig.OnShouldFilterAsset;
156   Записывает в ShouldFilterAssetDelegate значение FOnShouldFilterAsset::CreateLambda([ConfigFilter, AssetReferenceFilter](const FAssetData& AssetData) -> bool { if (!AssetReferenceFilter->PassesFilter(AssetData)) { return true; } if (ConfigFilter.IsBound()) { return ConfigFilter.Execute(AssetData); } return false; })
168 Иначе
170   Записывает в ShouldFilterAssetDelegate значение InArgs._AssetPickerConfig.OnShouldFilterAsset
174 Если (!InArgs._AssetPickerConfig.bAutohideSearchBar)
176   Записывает в TextFilter значение MakeShared<FAssetTextFilter>()
179 Операция — VerticalBox->AddSlot() .FillHeight(1.f) [ SAssignNew(AssetViewPtr, SAssetView) .InitialCategoryFilter(EContentBrowserItemCategoryFilter::IncludeAssets) .SelectionMode( InArgs._AssetPickerConfig.SelectionMode ) .OnShouldFilterAsset(ShouldFilterAssetDelegate) .OnItemSelectionChanged(this, &SToolInputAssetPicker::HandleItemSelectionChanged) .OnItemsActivated(this, &SToolInputAssetPicker::HandleItemsActivated) .OnIsAssetValidForCustomToolTip(InArgs._AssetPickerConfig.OnIsAssetValidForCustomToolTip) .OnGetCustomAssetToolTip(InArgs._AssetPickerConfig.OnGetCustomAssetToolTip) .OnVisualizeAssetToolTip(InArgs._AssetPickerConfig.OnVisualizeAssetToolTip) .OnAssetToolTipClosing(InArgs._AssetPickerConfig.OnAssetToolTipClosing) .FrontendFilters(FrontendFilters) .TextFilter(TextFilter) .InitialContentSources(CurrentContentSources) .InitialBackendFilter(CurrentBackendFilter) .InitialViewType(InArgs._AssetPickerConfig.InitialAssetViewType) .InitialAssetSelection(InArgs._AssetPickerConfig.InitialAssetSelection) .ShowBottomToolbar(InArgs._AssetPickerConfig.bShowBottomToolbar) .OnAssetTagWantsToBeDisplayed(InArgs._AssetPickerConfig.OnAssetTagWantsToBeDisplayed) .OnGetCustomSourceAssets(InArgs._AssetPickerConfig.OnGetCustomSourceAssets) .AllowDragging( InArgs._AssetPickerConfig.bAllowDragging ) .CanShowClasses( InArgs._AssetPickerConfig.bCanShowClasses ) .CanShowFolders( InArgs._AssetPickerConfig.bCanShowFolders ) .CanShowReadOnlyFolders( InArgs._AssetPickerConfig.bCanShowReadOnlyFolders ) .ShowPathInColumnView( InArgs._AssetPickerConfig.bShowPathInColumnView) .ShowTypeInColumnView( InArgs._AssetPickerConfig.bShowTypeInColumnView) .ShowViewOptions(false) // We control this in the asset picker .SortByPathInColumnView( InArgs._AssetPickerConfig.bSortByPathInColumnView) .FilterRecursivelyWithBackendFilter( false ) .CanShowRealTimeThumbnails( InArgs._AssetPickerConfig.bCanShowRealTimeThumbnails ) .CanShowDevelopersFolder( InArgs._AssetPickerConfig.bCanShowDevelopersFolder ) .ForceShowEngineContent( InArgs._AssetPickerConfig.bForceShowEngineContent ) .ForceShowPluginContent( InArgs._AssetPickerConfig.bForceShowPluginContent ) .HighlightedText( HighlightText ) .ThumbnailLabel( ThumbnailLabel ) .AssetShowWarningText( InArgs._AssetPickerConfig.AssetShowWarningText) .AllowFocusOnSync(false) // Stop the asset view from stealing focus (we're in control of that) .HiddenColumnNames(InArgs._AssetPickerConfig.HiddenColumnNames) .CustomColumns(InArgs._AssetPickerConfig.CustomColumns) // custom stuff, should expose as parameters .InitialThumbnailSize(EThumbnailSize::Small) .ShowTypeInTileView(false) ]
225 Если (AssetViewPtr.IsValid() && TextFilter)
227   Объявляет — bool bClassNamesProvided = (InArgs._AssetPickerConfig.Filter.ClassPaths.Num() != 1);
228   Вызывает TextFilter->SetIncludeClassName(bClassNamesProvided || AssetViewPtr->IsIncludingClassNames())
229   Вызывает TextFilter->SetIncludeAssetPath(AssetViewPtr->IsIncludingAssetPaths())
230   Вызывает TextFilter->SetIncludeCollectionNames(AssetViewPtr->IsIncludingCollectionNames())
233 Вызывает AssetViewPtr->RequestSlowFullListRefresh()
```

<a id="sym-261345"></a>

## SToolInputAssetPicker::Construct::__anon839be4c70102

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetPicker.cpp, строка 137 · function

```
SToolInputAssetPicker::Construct::__anon839be4c70102(const FCollectionNameType& Collection)
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — []
137 Возвращает FCollectionRef(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), Collection)
```

<a id="sym-261346"></a>

## SToolInputAssetPicker::Construct::__anon839be4c70202

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetPicker.cpp, строка 156 · function

```
bool SToolInputAssetPicker::Construct::__anon839be4c70202(const FAssetData& AssetData)
```

Лямбда AST · строки 156–166

```
156 Захват лямбды — [ConfigFilter, AssetReferenceFilter]
157 Если (!AssetReferenceFilter->PassesFilter(AssetData))
159   Возвращает true
161 Если (ConfigFilter.IsBound())
163   Возвращает ConfigFilter.Execute(AssetData)
165 Возвращает false
```

<a id="sym-261347"></a>

## SToolInputAssetPicker::UpdateAssetSourceCollections

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetPicker.cpp, строка 236 · function

```
void SToolInputAssetPicker::UpdateAssetSourceCollections(TArray<FCollectionRef> Collections)
```

AST · строки 236–243

```
238 Записывает в CurrentContentSources значение FAssetViewContentSources(MoveTemp(Collections))
239 Если (AssetViewPtr.IsValid())
241   Вызывает AssetViewPtr->SetContentSources(CurrentContentSources)
```

<a id="sym-261348"></a>

## SToolInputAssetPicker::UpdateAssetSourceCollections

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetPicker.cpp, строка 245 · function

```
void SToolInputAssetPicker::UpdateAssetSourceCollections(TArray<FCollectionNameType> Collections)
```

AST · строки 245–256

```
247 Объявляет — TArray<FCollectionRef> CollectionsFilter;
249 Вызывает CollectionsFilter.Reserve(Collections.Num())
250 Вызывает Algo::Transform( Collections, CollectionsFilter, [](const FCollectionNameType& Collection) { return FCollectionRef(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), Collection); })
255 Вызывает UpdateAssetSourceCollections(MoveTemp(CollectionsFilter))
```

<a id="sym-261349"></a>

## SToolInputAssetPicker::UpdateAssetSourceCollections::__anon839be4c70302

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetPicker.cpp, строка 253 · function

```
SToolInputAssetPicker::UpdateAssetSourceCollections::__anon839be4c70302(const FCollectionNameType& Collection)
```

Лямбда AST · строки 253–253

```
253 Захват лямбды — []
253 Возвращает FCollectionRef(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), Collection)
```

<a id="sym-261350"></a>

## SToolInputAssetPicker::SetFocusPostConstruct

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetPicker.cpp, строка 258 · function

```
EActiveTimerReturnType SToolInputAssetPicker::SetFocusPostConstruct(double InCurrentTime,float InDeltaTime)
```

AST · строки 258–271

```
260 Если ( SearchBoxPtr.IsValid() )
262   Объявляет — FWidgetPath WidgetToFocusPath;
263   Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked( SearchBoxPtr.ToSharedRef(), WidgetToFocusPath )
264   Вызывает FSlateApplication::Get().SetKeyboardFocus( WidgetToFocusPath, EFocusCause::SetDirectly )
265   Вызывает WidgetToFocusPath.GetWindow()->SetWidgetToFocusOnActivate(SearchBoxPtr)
267   Возвращает EActiveTimerReturnType::Stop
270 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-261351"></a>

## SToolInputAssetPicker::HandleKeyDownFromSearchBox

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetPicker.cpp, строка 273 · function

```
FReply SToolInputAssetPicker::HandleKeyDownFromSearchBox(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 273–287

```
276 Если (InKeyEvent.GetKey() == EKeys::Up || InKeyEvent.GetKey() == EKeys::Left)
278   Вызывает AssetViewPtr->AdjustActiveSelection(-1)
279   Возвращает FReply::Handled()
281 Иначе
281   Если (InKeyEvent.GetKey() == EKeys::Down || InKeyEvent.GetKey() == EKeys::Right)
283     Вызывает AssetViewPtr->AdjustActiveSelection(+1)
286 Возвращает FReply::Unhandled()
```

<a id="sym-261352"></a>

## SToolInputAssetPicker::OnKeyDown

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetPicker.cpp, строка 289 · function

```
FReply SToolInputAssetPicker::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 289–309

```
291 Если (InKeyEvent.GetKey() == EKeys::Enter)
293   Объявляет — TArray<FContentBrowserItem> SelectionSet = AssetViewPtr->GetSelectedFileItems();
294   Если (SelectionSet.Num() == 1)
296     Объявляет — FAssetData ItemAssetData;
297     Вызывает SelectionSet[0].Legacy_TryGetAssetData(ItemAssetData)
298     Вызывает OnAssetSelected.ExecuteIfBound(ItemAssetData)
300   Иначе
302     Вызывает OnNoneButtonClicked()
305   Возвращает FReply::Handled()
308 Возвращает FReply::Unhandled()
```

<a id="sym-261353"></a>

## SToolInputAssetPicker::GetHighlightedText

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetPicker.cpp, строка 311 · function

```
FText SToolInputAssetPicker::GetHighlightedText() const
```

Возвращает результат TextFilter->GetRawFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает TextFilter->GetRawFilterText()
```

<a id="sym-261354"></a>

## SToolInputAssetPicker::SetSearchBoxText

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetPicker.cpp, строка 316 · function

```
void SToolInputAssetPicker::SetSearchBoxText(const FText & InSearchText)
```

AST · строки 316–331

```
319 Если (!InSearchText.ToString().Equals(TextFilter->GetRawFilterText().ToString(), ESearchCase::CaseSensitive))
321   Вызывает TextFilter->SetRawFilterText(InSearchText)
322   Если (InSearchText.IsEmpty())
324     Вызывает AssetViewPtr->SetUserSearching(false)
326   Иначе
328     Вызывает AssetViewPtr->SetUserSearching(true)
```

<a id="sym-261355"></a>

## SToolInputAssetPicker::OnSearchBoxChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetPicker.cpp, строка 333 · function

```
void SToolInputAssetPicker::OnSearchBoxChanged(const FText & InSearchText)
```

Передаёт управление SetSearchBoxText с аргументами  InSearchText . Сам вызов записан как отдельная инструкция.

AST · строки 333–336

```
335 Вызывает SetSearchBoxText( InSearchText )
```

<a id="sym-261356"></a>

## SToolInputAssetPicker::OnSearchBoxCommitted

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetPicker.cpp, строка 338 · function

```
void SToolInputAssetPicker::OnSearchBoxCommitted(const FText & InSearchText,ETextCommit::Type CommitInfo)
```

AST · строки 338–352

```
340 Вызывает SetSearchBoxText( InSearchText )
342 Если (CommitInfo == ETextCommit::OnEnter)
344   Объявляет — TArray<FContentBrowserItem> SelectionSet = AssetViewPtr->GetSelectedFileItems();
345   Если ( SelectionSet.Num() == 0 )
347     Вызывает AssetViewPtr->AdjustActiveSelection(1)
348     Записывает в SelectionSet значение AssetViewPtr->GetSelectedFileItems()
350   Вызывает HandleItemsActivated(SelectionSet, EAssetTypeActivationMethod::Opened)
```

<a id="sym-261357"></a>

## SToolInputAssetPicker::OnNoneButtonClicked

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetPicker.cpp, строка 356 · function

```
FReply SToolInputAssetPicker::OnNoneButtonClicked()
```

AST · строки 356–364

```
358 Вызывает OnAssetSelected.ExecuteIfBound(FAssetData())
359 Если (AssetViewPtr.IsValid())
361   Вызывает AssetViewPtr->ClearSelection(true)
363 Возвращает FReply::Handled()
```

<a id="sym-261358"></a>

## SToolInputAssetPicker::HandleItemSelectionChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetPicker.cpp, строка 367 · function

```
void SToolInputAssetPicker::HandleItemSelectionChanged(const FContentBrowserItem & InSelectedItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 367–376

```
369 Если (InSelectInfo != ESelectInfo::Direct)
371   Объявляет — FAssetData ItemAssetData;
372   Вызывает InSelectedItem.Legacy_TryGetAssetData(ItemAssetData)
373   Вызывает OnAssetSelected.ExecuteIfBound(ItemAssetData)
```

<a id="sym-261359"></a>

## SToolInputAssetPicker::HandleItemsActivated

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetPicker.cpp, строка 378 · function

```
void SToolInputAssetPicker::HandleItemsActivated(TArrayView<const FContentBrowserItem> ActivatedItems,EAssetTypeActivationMethod::Type ActivationMethod)
```

AST · строки 378–411

```
380 Объявляет — FContentBrowserItem FirstActivatedFolder;
382 Объявляет — TArray<FAssetData> ActivatedAssets;
383 Перебор — for (const FContentBrowserItem& ActivatedItem : ActivatedItems)
385   Если (ActivatedItem.IsFile())
387     Объявляет — FAssetData ItemAssetData;
388     Если (ActivatedItem.Legacy_TryGetAssetData(ItemAssetData))
390       Вызывает ActivatedAssets.Add(MoveTemp(ItemAssetData))
394   Если (ActivatedItem.IsFolder() && !FirstActivatedFolder.IsValid())
396     Записывает в FirstActivatedFolder значение ActivatedItem
400 Если (ActivatedAssets.Num() == 0)
402   Завершает вызов без значения
405 Если (ActivationMethod == EAssetTypeActivationMethod::Opened)
407   Вызывает OnAssetEnterPressed.ExecuteIfBound(ActivatedAssets)
410 Вызывает OnAssetsActivated.ExecuteIfBound( ActivatedAssets, ActivationMethod )
```

<a id="sym-261360"></a>

## SToolInputAssetPicker::RefreshAssetView

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SToolInputAssetPicker.cpp, строка 415 · function

```
void SToolInputAssetPicker::RefreshAssetView(bool bRefreshSources)
```

AST · строки 415–425

```
417 Если (bRefreshSources)
419   Вызывает AssetViewPtr->RequestSlowFullListRefresh()
421 Иначе
423   Вызывает AssetViewPtr->RequestQuickFrontendListRefresh()
```

<a id="sym-261361"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SculptLayersController.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogMeshLayers)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-261362"></a>

## FSculptLayersController::FSculptLayersController

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SculptLayersController.cpp, строка 14 · function

```
FSculptLayersController::FSculptLayersController()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-261363"></a>

## FSculptLayersController::AddMeshLayer

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SculptLayersController.cpp, строка 16 · function

```
int32 FSculptLayersController::AddMeshLayer()
```

AST · строки 16–28

```
19 Если (!ensure(Properties))
21   Возвращает INDEX_NONE
23 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddSculptLayer_Label", "Add Sculpt Layer"));
26 Вызывает Properties->AddLayer()
27 Возвращает Properties->LayerWeights.Num() - 1
```

<a id="sym-261364"></a>

## FSculptLayersController::RemoveMeshLayer

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SculptLayersController.cpp, строка 30 · function

```
bool FSculptLayersController::RemoveMeshLayer(const int32 InLayerIndex)
```

AST · строки 30–41

```
33 Если (!ensure(Properties))
35   Возвращает false
37 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveSculptLayer_Label", "Remove Sculpt Layer"));
40 Возвращает Properties->RemoveLayerAtIndex(InLayerIndex)
```

<a id="sym-261365"></a>

## FSculptLayersController::SetActiveLayer

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SculptLayersController.cpp, строка 43 · function

```
void FSculptLayersController::SetActiveLayer(const int32 InLayerIndex) const
```

AST · строки 43–52

```
46 Если (!ensure(Properties))
48   Завершает вызов без значения
51 Вызывает Properties->SetActiveLayer(InLayerIndex)
```

<a id="sym-261366"></a>

## FSculptLayersController::GetActiveLayer

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SculptLayersController.cpp, строка 54 · function

```
int32 FSculptLayersController::GetActiveLayer() const
```

AST · строки 54–62

```
57 Если (!ensure(Properties))
59   Возвращает INDEX_NONE
61 Возвращает Properties->ActiveLayer - Properties->GetNumLockedBaseLayers()
```

<a id="sym-261367"></a>

## FSculptLayersController::GetLayerName

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SculptLayersController.cpp, строка 64 · function

```
FName FSculptLayersController::GetLayerName(const int32 InLayerIndex) const
```

AST · строки 64–73

```
67 Если (!ensure(Properties))
69   Возвращает NAME_None
72 Возвращает Properties->GetLayerName(InLayerIndex)
```

<a id="sym-261368"></a>

## FSculptLayersController::SetLayerName

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SculptLayersController.cpp, строка 75 · function

```
void FSculptLayersController::SetLayerName(const int32 InLayerIndex,const FName InName) const
```

AST · строки 75–84

```
78 Если (!ensure(Properties))
80   Завершает вызов без значения
83 Возвращает Properties->SetLayerName(InLayerIndex, InName)
```

<a id="sym-261369"></a>

## FSculptLayersController::GetLayerWeight

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SculptLayersController.cpp, строка 87 · function

```
double FSculptLayersController::GetLayerWeight(const int32 InLayerIndex) const
```

AST · строки 87–103

```
90 Если (!ensure(Properties))
92   Возвращает 0.0
96 Если (!Properties->LayerWeights.IsValidIndex(InLayerIndex))
98   Вызывает UE_LOGF(LogMeshLayers, Warning, "Sculpt Layer not found. Invalid index: %d.", InLayerIndex)
99   Возвращает INDEX_NONE
102 Возвращает Properties->LayerWeights[InLayerIndex]
```

<a id="sym-261370"></a>

## FSculptLayersController::SetLayerWeight

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SculptLayersController.cpp, строка 105 · function

```
void FSculptLayersController::SetLayerWeight(const int32 InLayerIndex,const double InWeight,const EPropertyChangeType::Type ChangeType) const
```

AST · строки 105–115

```
108 Если (!ensure(Properties))
110   Завершает вызов без значения
112 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetLayerWeight_Label", "Set Layer Weight"));
114 Вызывает Properties->SetLayerWeight(InLayerIndex, InWeight, ChangeType)
```

<a id="sym-261371"></a>

## FSculptLayersController::GetNumMeshLayers

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SculptLayersController.cpp, строка 117 · function

```
int32 FSculptLayersController::GetNumMeshLayers() const
```

AST · строки 117–124

```
119 Если (!ensure(Properties))
121   Возвращает INDEX_NONE
123 Возвращает Properties->LayerWeights.Num()
```

<a id="sym-261372"></a>

## FSculptLayersController::MoveLayerInStack

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SculptLayersController.cpp, строка 126 · function

```
bool FSculptLayersController::MoveLayerInStack(int32 InLayerToMoveIndex,int32 InTargetIndex)
```

AST · строки 126–138

```
129 Если (!ensure(Properties))
131   Возвращает false
133 Объявляет — FScopedTransaction Transaction(LOCTEXT("ReorderSculptLayers_Label", "Reorder Sculpt Layers"));
135 Вызывает Properties->MoveLayer(InLayerToMoveIndex, InTargetIndex)
137 Возвращает true
```

<a id="sym-261373"></a>

## FSculptLayersController::RefreshLayersStackView

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/ModelingWidgets/SculptLayersController.cpp, строка 140 · function

```
void FSculptLayersController::RefreshLayersStackView() const
```

AST · строки 140–146

```
142 Если (LayersStackView.IsValid())
144   Вызывает LayersStackView->RefreshStackView()
```

<a id="sym-261374"></a>

## STransformGizmoNumericalUIOverlay::Construct

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 29 · function

```
void STransformGizmoNumericalUIOverlay::Construct(const FArguments & InArgs)
```

AST · строки 29–73

```
31 Записывает в bPositionRelativeToBottom значение InArgs._bPositionRelativeToBottom
32 Записывает в DefaultLeftPadding значение InArgs._DefaultLeftPadding
33 Записывает в DefaultVerticalPadding значение InArgs._DefaultVerticalPadding
34 Записывает в TranslationScrubSensitivity значение InArgs._TranslationScrubSensitivity
37 Записывает в DataBinder значение MakeShared<FTransformGizmoDataBinder>()
38 Вызывает DataBinder->InitializeBoundVectors(&DisplayTranslation, &DisplayEulerAngles, &DisplayScale)
39 Вызывает DataBinder->SetDefaultLocalReferenceTransform(InArgs._DefaultLocalReferenceTransform)
40 Вызывает DataBinder->SetTranslationConversionFunctions(InArgs._InternalToDisplayFunction, InArgs._DisplayToInternalFunction)
43 Вызывает DataBinder->OnTrackedGizmoChanged.AddLambda([this](UCombinedTransformGizmo* Gizmo) { if (Gizmo) { WidgetContents->SetContent(CreateWidgetForGizmo(Gizmo->GetGizmoElements())); } })
50 Операция — ChildSlot [ SAssignNew(DraggableBoxOverlay, UE::ToolWidgets::SDraggableBoxOverlay) .InitialAlignmentOffset({ DefaultLeftPadding, DefaultVerticalPadding }) .VAlign(bPositionRelativeToBottom ? VAlign_Bottom : VAlign_Top) .Visibility_Lambda([this]() { return bIsEnabled && DataBinder->HasVisibleGizmo() ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed; }) [ SNew(STickDelegateWidget) .OnTickDelegate(STickDelegateWidget::FOnTick::CreateSP(this, &STransformGizmoNumericalUIOverlay::OnTickWidget)) [ SAssignNew(WidgetContents, SBorder) .BorderImage(FAppStyle::Get().GetBrush("EditorViewport.OverlayBrush")) .Padding(8.f) ] ] ]
72 Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
```

<a id="sym-261375"></a>

## STransformGizmoNumericalUIOverlay::Construct::__anonb61aac480102

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 43 · function

```
STransformGizmoNumericalUIOverlay::Construct::__anonb61aac480102(UCombinedTransformGizmo* Gizmo)
```

Лямбда AST · строки 43–48

```
43 Захват лямбды — [this]
44 Если (Gizmo)
46   Вызывает WidgetContents->SetContent(CreateWidgetForGizmo(Gizmo->GetGizmoElements()))
```

<a id="sym-261376"></a>

## STransformGizmoNumericalUIOverlay::Construct::__anonb61aac480202

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 56 · function

```
STransformGizmoNumericalUIOverlay::Construct::__anonb61aac480202()
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — [this]
57 Возвращает bIsEnabled && DataBinder->HasVisibleGizmo() ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-261377"></a>

## STransformGizmoNumericalUIOverlay::~STransformGizmoNumericalUIOverlay

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 75 · function

```
STransformGizmoNumericalUIOverlay::~STransformGizmoNumericalUIOverlay()
```

AST · строки 75–79

```
77 Вызывает Reset()
78 Записывает в DataBinder значение nullptr
```

<a id="sym-261378"></a>

## STransformGizmoNumericalUIOverlay::Reset

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 81 · function

```
void STransformGizmoNumericalUIOverlay::Reset()
```

AST · строки 81–87

```
83 Если (DataBinder.IsValid())
85   Вызывает DataBinder->Reset()
```

<a id="sym-261379"></a>

## STransformGizmoNumericalUIOverlay::BindToGizmoContextObject

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 89 · function

```
bool STransformGizmoNumericalUIOverlay::BindToGizmoContextObject(UInteractiveToolsContext * ToolsContext)
```

AST · строки 89–101

```
91 Если (ToolsContext && ToolsContext->ContextObjectStore)
93   Объявляет — UCombinedTransformGizmoContextObject* ContextObject = ToolsContext->ContextObjectStore->FindContext<UCombinedTransformGizmoContextObject>();
94   Если (ContextObject)
96     Вызывает DataBinder->BindToGizmoContextObject(ContextObject)
97     Возвращает true
100 Возвращает ensure(false)
```

<a id="sym-261380"></a>

## STransformGizmoNumericalUIOverlay::OnTickWidget

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 103 · function

```
void STransformGizmoNumericalUIOverlay::OnTickWidget(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление DataBinder->UpdateCoordinateSystem без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 103–108

```
107 Вызывает DataBinder->UpdateCoordinateSystem()
```

<a id="sym-261381"></a>

## STransformGizmoNumericalUIOverlay::CreateComponentBaseArgs

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 115 · function

```
SNumericEntryBox<double>::FArguments STransformGizmoNumericalUIOverlay::CreateComponentBaseArgs(FVector3d & TargetVector,int ComponentIndex,TAttribute<bool> IsEnabled)
```

AST · строки 115–169

```
118 Объявляет — const EAxisList::Type Axes[3] { EAxisList::X, EAxisList::Y, EAxisList::Z };
124 Объявляет — SNumericEntryBox<double>::FArguments Args;
126 Объявляет — TWeakPtr<FTransformGizmoDataBinder> DataBinderWeakPtr = DataBinder;
128 Операция — Args.AllowSpin(true) .EditableTextBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox")) .Value(MakeAttributeLambda([&TargetVector, ComponentIndex]()->TOptional<double> { return TargetVector[ComponentIndex]; })) .OnValueChanged(SNumericEntryBox<double>::FOnValueChanged::CreateLambda([DataBinderWeakPtr, &TargetVector, ComponentIndex](double Value) { TargetVector[ComponentIndex] = Value; if (DataBinderWeakPtr.IsValid()) { DataBinderWeakPtr.Pin()->UpdateAfterDataEdit(); } })) // This callback doesn't seem to be that useful because we get OnValueChanged callbacks regardless of the input method. //.OnValueCommitted(SNumericEntryBox<double>::FOnValueCommitted::CreateLambda(this, [](double Value, ETextCommit::Type TextCommitType) {})) .OnBeginSliderMovement(FSimpleDelegate::CreateLambda([DataBinderWeakPtr]() { if (DataBinderWeakPtr.IsValid()) { DataBinderWeakPtr.Pin()->BeginDataEditSequence(); } })) .OnEndSliderMovement(SNumericEntryBox<double>::FOnValueChanged::CreateLambda([DataBinderWeakPtr](double Value) { if (DataBinderWeakPtr.IsValid()) { DataBinderWeakPtr.Pin()->EndDataEditSequence(); } })) .ToolTipText(MakeAttributeLambda([this, &TargetVector, Axis = Axes[ComponentIndex], ComponentIndex] { return FText::Format(LOCTEXT("Component_ToolTip", "{0}: {1}"), AxisDisplayInfo::GetAxisDisplayName(Axis), TargetVector[ComponentIndex]); })) .IsEnabled(IsEnabled) .LabelPadding(FMargin(3.f)) .LabelLocation(SNumericEntryBox<double>::ELabelLocation::Inside) .Label() [ SNumericEntryBox<double>::BuildNarrowColorLabel(AxisDisplayInfo::GetAxisColor(Axes[ComponentIndex])) ]
168 Возвращает Args
```

<a id="sym-261382"></a>

## STransformGizmoNumericalUIOverlay::CreateComponentBaseArgs::__anonb61aac480302

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 130 · function

```
TOptional<double> STransformGizmoNumericalUIOverlay::CreateComponentBaseArgs::__anonb61aac480302()
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — [&TargetVector, ComponentIndex]
130 Возвращает TargetVector[ComponentIndex]
```

<a id="sym-261383"></a>

## STransformGizmoNumericalUIOverlay::CreateComponentBaseArgs::__anonb61aac480402

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 131 · function

```
STransformGizmoNumericalUIOverlay::CreateComponentBaseArgs::__anonb61aac480402(double Value)
```

Лямбда AST · строки 131–137

```
131 Захват лямбды — [DataBinderWeakPtr, &TargetVector, ComponentIndex]
132 Записывает в TargetVector[ComponentIndex] значение Value
133 Если (DataBinderWeakPtr.IsValid())
135   Вызывает DataBinderWeakPtr.Pin()->UpdateAfterDataEdit()
```

<a id="sym-261384"></a>

## STransformGizmoNumericalUIOverlay::CreateComponentBaseArgs::__anonb61aac480502

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 141 · function

```
STransformGizmoNumericalUIOverlay::CreateComponentBaseArgs::__anonb61aac480502()
```

Лямбда AST · строки 141–146

```
141 Захват лямбды — [DataBinderWeakPtr]
142 Если (DataBinderWeakPtr.IsValid())
144   Вызывает DataBinderWeakPtr.Pin()->BeginDataEditSequence()
```

<a id="sym-261385"></a>

## STransformGizmoNumericalUIOverlay::CreateComponentBaseArgs::__anonb61aac480602

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 147 · function

```
STransformGizmoNumericalUIOverlay::CreateComponentBaseArgs::__anonb61aac480602(double Value)
```

Лямбда AST · строки 147–152

```
147 Захват лямбды — [DataBinderWeakPtr]
148 Если (DataBinderWeakPtr.IsValid())
150   Вызывает DataBinderWeakPtr.Pin()->EndDataEditSequence()
```

<a id="sym-261386"></a>

## STransformGizmoNumericalUIOverlay::CreateComponentBaseArgs::__anonb61aac480702

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 154 · function

```
STransformGizmoNumericalUIOverlay::CreateComponentBaseArgs::__anonb61aac480702
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [this, &TargetVector, Axis = Axes[ComponentIndex], ComponentIndex]
155 Возвращает FText::Format(LOCTEXT("Component_ToolTip", "{0}: {1}"), AxisDisplayInfo::GetAxisDisplayName(Axis), TargetVector[ComponentIndex])
```

<a id="sym-261387"></a>

## STransformGizmoNumericalUIOverlay::CreateTranslationComponent

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 171 · function

```
TSharedRef<SWidget> STransformGizmoNumericalUIOverlay::CreateTranslationComponent(int ComponentIndex,TAttribute<bool> IsEnabled)
```

AST · строки 171–187

```
173 Объявляет — TSharedRef<SWidget> WidgetToReturn = SArgumentNew(CreateComponentBaseArgs(DisplayTranslation, ComponentIndex, IsEnabled), SNumericEntryBox<double>) // All four of these have to be explicitly unset for the spin range to be unlimited. .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .MinSliderValue(TOptional<double>()) .MaxSliderValue(TOptional<double>()) // Controls the linear scrolling behavior .LinearDeltaSensitivity(1) .Delta(MakeAttributeLambda([this]() { return TranslationScrubSensitivity; })) ;
186 Возвращает WidgetToReturn
```

<a id="sym-261388"></a>

## STransformGizmoNumericalUIOverlay::CreateTranslationComponent::__anonb61aac480802

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 183 · function

```
STransformGizmoNumericalUIOverlay::CreateTranslationComponent::__anonb61aac480802()
```

Лямбда AST · строки 183–183

```
183 Захват лямбды — [this]
183 Возвращает TranslationScrubSensitivity
```

<a id="sym-261389"></a>

## STransformGizmoNumericalUIOverlay::CreateRotationComponent

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 189 · function

```
TSharedRef<SWidget> STransformGizmoNumericalUIOverlay::CreateRotationComponent(int ComponentIndex,TAttribute<bool> IsEnabled)
```

AST · строки 189–197

```
191 Объявляет — TSharedRef<SWidget> WidgetToReturn = SArgumentNew(CreateComponentBaseArgs(DisplayEulerAngles, ComponentIndex, IsEnabled), SNumericEntryBox<double>) .MinSliderValue(-360) .MaxSliderValue(360) ;
196 Возвращает WidgetToReturn
```

<a id="sym-261390"></a>

## STransformGizmoNumericalUIOverlay::CreateScaleComponent

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 199 · function

```
TSharedRef<SWidget> STransformGizmoNumericalUIOverlay::CreateScaleComponent(int ComponentIndex,TAttribute<bool> IsEnabled)
```

AST · строки 199–215

```
201 Объявляет — TSharedRef<SWidget> WidgetToReturn = SArgumentNew(CreateComponentBaseArgs(DisplayScale, ComponentIndex, IsEnabled), SNumericEntryBox<double>) // All four of these have to be explicitly unset for the spin range to be unlimited. .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .MinSliderValue(TOptional<double>()) .MaxSliderValue(TOptional<double>()) // Controls the linear scrolling behavior .LinearDeltaSensitivity(1) .Delta(0.01) ;
214 Возвращает WidgetToReturn
```

<a id="sym-261391"></a>

## STransformGizmoNumericalUIOverlay::CreateWidgetForGizmo

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 217 · function

```
TSharedRef<SWidget> STransformGizmoNumericalUIOverlay::CreateWidgetForGizmo(ETransformGizmoSubElements GizmoElements)
```

AST · строки 217–453

```
219 Объявляет — using namespace STransformGizmoNumericalUIOverlayLocals;
222 Объявляет — TSharedRef<SVerticalBox> Rows = SNew(SVerticalBox);
224 Объявляет — TSharedRef<SBox> WidgetToReturn = SNew(SBox) .MinDesiredWidth(100.0f * 3.0f) .MaxDesiredWidth(100.0f * 3.0f) [ Rows ];
232 Операция — Rows->AddSlot() .Padding(FMargin(0.f, 0.f, 0.f, 6.f)) [ SNew(SHorizontalBox) // Label + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(STextBlock) .Text(LOCTEXT("DeltaModeLabel", "Delta Mode:")) .ToolTipText(LOCTEXT("DeltaModeTooltip", "In Delta mode, the gizmo values are interpreted as changes relative to last gizmo position.")) ] // Actual on/off toggle + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0, 0.f, 2.f, 0.f)) [ SNew(SCheckBox) //.Style(FAppStyle::Get(), "DetailsView.SectionButton") .Padding(FMargin(5, 2)) .HAlign(HAlign_Center) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { if (NewState == ECheckBoxState::Checked) { DataBinder->ResetToDeltaMode(); } else { DataBinder->SetToDestinationMode(); } }) .IsChecked_Lambda([this]() -> ECheckBoxState { return DataBinder->IsInDeltaMode() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(2.0, 0.f, 2.0, 0.f)) .AutoWidth() [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(LOCTEXT("DeltaModeOnOff", "On/Off")) .ToolTipText(MakeAttributeLambda([this]() -> FText { if (!DataBinder->ShouldDestinationModeBeAllowed()) { return LOCTEXT("GizmoOnlySupportsDeltaMode", "Current gizmo only supports delta mode."); } return LOCTEXT("DeltaModeToggleTooltip", "Toggle delta mode on or off"); })) ] ] .IsEnabled_Lambda([this]() { return DataBinder->ShouldDestinationModeBeAllowed(); }) ] // Reset button for delta mode + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0, 0.f, 0.f, 0.f)) [ SNew(SButton) .Text(LOCTEXT("ResetToDeltaModeButton", "Reset")) .ToolTipText(LOCTEXT("ResetToDeltaModeTooltip", "Reset the location relative to which delta values are measured to be current gizmo position.")) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() { DataBinder->ResetToDeltaMode(); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return DataBinder->IsInDeltaMode(); }) ] ]
312 Если ((GizmoElements & ETransformGizmoSubElements::TranslateAllAxes) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::TranslateAllPlanes) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::FreeTranslate) != ETransformGizmoSubElements::None)
316   Объявляет — TSharedRef<SHorizontalBox> Row = SNew(SHorizontalBox);
317   Операция — Rows->AddSlot() [ Row ]
323   Операция — Row->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, ICON_RIGHT_PADDING, 0.f)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("EditorViewport.TranslateMode")) .ColorAndOpacity(FSlateColor::UseForeground()) ]
333   Объявляет — bool bHaveXComponent = (GizmoElements & ETransformGizmoSubElements::TranslateAxisX) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::TranslatePlaneXY) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::TranslatePlaneXZ) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::FreeTranslate) != ETransformGizmoSubElements::None;
337   Объявляет — bool bHaveYComponent = (GizmoElements & ETransformGizmoSubElements::TranslateAxisY) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::TranslatePlaneXY) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::TranslatePlaneYZ) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::FreeTranslate) != ETransformGizmoSubElements::None;
341   Объявляет — bool bHaveZComponent = (GizmoElements & ETransformGizmoSubElements::TranslateAxisZ) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::TranslatePlaneXZ) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::TranslatePlaneYZ) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::FreeTranslate) != ETransformGizmoSubElements::None;
346   Операция — Row->AddSlot() [ CreateTranslationComponent(0, bHaveXComponent) ]
350   Операция — Row->AddSlot() [ CreateTranslationComponent(1, bHaveYComponent) ]
354   Операция — Row->AddSlot() [ CreateTranslationComponent(2, bHaveZComponent) ]
361 Если ((GizmoElements & ETransformGizmoSubElements::RotateAllAxes) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::FreeRotate) != ETransformGizmoSubElements::None)
364   Объявляет — TSharedRef<SHorizontalBox> Row = SNew(SHorizontalBox);
365   Операция — Rows->AddSlot() [ Row ]
371   Операция — Row->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, ICON_RIGHT_PADDING, 0.f)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("EditorViewport.RotateMode")) .ColorAndOpacity(FSlateColor::UseForeground()) ]
381   Объявляет — bool bHaveXComponent = (GizmoElements & ETransformGizmoSubElements::RotateAxisX) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::FreeRotate) != ETransformGizmoSubElements::None;
383   Объявляет — bool bHaveYComponent = (GizmoElements & ETransformGizmoSubElements::RotateAxisY) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::FreeRotate) != ETransformGizmoSubElements::None;
385   Объявляет — bool bHaveZComponent = (GizmoElements & ETransformGizmoSubElements::RotateAxisZ) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::FreeRotate) != ETransformGizmoSubElements::None;
388   Операция — Row->AddSlot() [ CreateRotationComponent(0, bHaveXComponent) ]
392   Операция — Row->AddSlot() [ CreateRotationComponent(1, bHaveYComponent) ]
396   Операция — Row->AddSlot() [ CreateRotationComponent(2, bHaveZComponent) ]
403 Если ((GizmoElements & ETransformGizmoSubElements::ScaleAllAxes) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::ScaleAllPlanes) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::ScaleUniform) != ETransformGizmoSubElements::None)
407   Объявляет — TSharedRef<SHorizontalBox> Row = SNew(SHorizontalBox);
408   Операция — Rows->AddSlot() [ Row ]
414   Операция — Row->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, ICON_RIGHT_PADDING, 0.f)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("EditorViewport.ScaleMode")) .ColorAndOpacity(FSlateColor::UseForeground()) ]
424   Объявляет — bool bHaveXComponent = (GizmoElements & ETransformGizmoSubElements::ScaleAxisX) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::ScalePlaneXY) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::ScalePlaneXZ) != ETransformGizmoSubElements::None // Alternatively, create this component if the only scaling we have is uniform || ((GizmoElements & ETransformGizmoSubElements::ScaleUniform) != ETransformGizmoSubElements::None && (GizmoElements & ETransformGizmoSubElements::ScaleAllAxes) == ETransformGizmoSubElements::None && (GizmoElements & ETransformGizmoSubElements::ScaleAllPlanes) == ETransformGizmoSubElements::None);
431   Объявляет — bool bHaveYComponent = (GizmoElements & ETransformGizmoSubElements::ScaleAxisY) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::ScalePlaneXY) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::ScalePlaneYZ) != ETransformGizmoSubElements::None;
434   Объявляет — bool bHaveZComponent = (GizmoElements & ETransformGizmoSubElements::ScaleAxisZ) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::ScalePlaneXZ) != ETransformGizmoSubElements::None || (GizmoElements & ETransformGizmoSubElements::ScalePlaneYZ) != ETransformGizmoSubElements::None;
438   Операция — Row->AddSlot() [ CreateScaleComponent(0, bHaveXComponent) ]
442   Операция — Row->AddSlot() [ CreateScaleComponent(1, bHaveYComponent) ]
446   Операция — Row->AddSlot() [ CreateScaleComponent(2, bHaveZComponent) ]
452 Возвращает WidgetToReturn
```

<a id="sym-261392"></a>

## STransformGizmoNumericalUIOverlay::CreateWidgetForGizmo::__anonb61aac480902

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 258 · function

```
STransformGizmoNumericalUIOverlay::CreateWidgetForGizmo::__anonb61aac480902(ECheckBoxState NewState)
```

Лямбда AST · строки 258–267

```
257 Захват лямбды — [this]
259 Если (NewState == ECheckBoxState::Checked)
261   Вызывает DataBinder->ResetToDeltaMode()
263 Иначе
265   Вызывает DataBinder->SetToDestinationMode()
```

<a id="sym-261393"></a>

## STransformGizmoNumericalUIOverlay::CreateWidgetForGizmo::__anonb61aac480a02

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 268 · function

```
ECheckBoxState STransformGizmoNumericalUIOverlay::CreateWidgetForGizmo::__anonb61aac480a02()
```

Лямбда AST · строки 268–268

```
268 Захват лямбды — [this]
268 Возвращает DataBinder->IsInDeltaMode() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-261394"></a>

## STransformGizmoNumericalUIOverlay::CreateWidgetForGizmo::__anonb61aac480b02

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 280 · function

```
FText STransformGizmoNumericalUIOverlay::CreateWidgetForGizmo::__anonb61aac480b02()
```

Лямбда AST · строки 280–286

```
279 Захват лямбды — [this]
281 Если (!DataBinder->ShouldDestinationModeBeAllowed())
283   Возвращает LOCTEXT("GizmoOnlySupportsDeltaMode", "Current gizmo only supports delta mode.")
285 Возвращает LOCTEXT("DeltaModeToggleTooltip", "Toggle delta mode on or off")
```

<a id="sym-261395"></a>

## STransformGizmoNumericalUIOverlay::CreateWidgetForGizmo::__anonb61aac480c02

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 289 · function

```
STransformGizmoNumericalUIOverlay::CreateWidgetForGizmo::__anonb61aac480c02()
```

Лямбда AST · строки 289–291

```
289 Захват лямбды — [this]
290 Возвращает DataBinder->ShouldDestinationModeBeAllowed()
```

<a id="sym-261396"></a>

## STransformGizmoNumericalUIOverlay::CreateWidgetForGizmo::__anonb61aac480d02

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 303 · function

```
STransformGizmoNumericalUIOverlay::CreateWidgetForGizmo::__anonb61aac480d02()
```

Лямбда AST · строки 303–306

```
303 Захват лямбды — [this]
304 Вызывает DataBinder->ResetToDeltaMode()
305 Возвращает FReply::Handled()
```

<a id="sym-261397"></a>

## STransformGizmoNumericalUIOverlay::CreateWidgetForGizmo::__anonb61aac480e02

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 307 · function

```
STransformGizmoNumericalUIOverlay::CreateWidgetForGizmo::__anonb61aac480e02()
```

Лямбда AST · строки 307–307

```
307 Захват лямбды — [this]
307 Возвращает DataBinder->IsInDeltaMode()
```

<a id="sym-261398"></a>

## STransformGizmoNumericalUIOverlay::SetEnabled

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 455 · function

```
void STransformGizmoNumericalUIOverlay::SetEnabled(bool bEnabledIn)
```

Выполняет присваивание bIsEnabled из bEnabledIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 455–464

```
457 Записывает в bIsEnabled значение bEnabledIn
```

<a id="sym-261399"></a>

## STransformGizmoNumericalUIOverlay::ResetPositionInViewport

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 466 · function

```
void STransformGizmoNumericalUIOverlay::ResetPositionInViewport()
```

AST · строки 466–474

```
468 Если (DraggableBoxOverlay.IsValid())
470   Вызывает DraggableBoxOverlay->SetBoxHorizontalAlignment(HAlign_Left)
471   Вызывает DraggableBoxOverlay->SetBoxVerticalAlignment(bPositionRelativeToBottom ? VAlign_Bottom : VAlign_Top)
472   Вызывает DraggableBoxOverlay->SetBoxAlignmentOffset({ DefaultLeftPadding, DefaultVerticalPadding })
```

<a id="sym-261400"></a>

## STransformGizmoNumericalUIOverlay::MakeNumericalUISubMenu

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 476 · function

```
void STransformGizmoNumericalUIOverlay::MakeNumericalUISubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 476–520

```
478 Объявляет — TWeakPtr<STransformGizmoNumericalUIOverlay> NumericalUI = StaticCastSharedRef<STransformGizmoNumericalUIOverlay>(AsShared());
480 Объявляет — const FUIAction NumericalUIAction( FExecuteAction::CreateLambda([NumericalUI] { if (NumericalUI.IsValid()) { TSharedPtr<STransformGizmoNumericalUIOverlay> NumericalUIPinned = NumericalUI.Pin(); NumericalUIPinned->SetEnabled(!NumericalUIPinned->IsEnabled()); } }), FCanExecuteAction::CreateLambda([NumericalUI]() { return NumericalUI.IsValid(); }), FIsActionChecked::CreateLambda([NumericalUI]() { if (!NumericalUI.IsValid()) { return false; } return NumericalUI.Pin()->IsEnabled(); }));
501 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("TransformPanel_Enabled", "Enabled"), LOCTEXT("TransformPanel_Enabled_Tooltip", "Show the Gizmo Transform Panel when a gizmo is visible."), FSlateIcon(), NumericalUIAction, NAME_None, EUserInterfaceActionType::ToggleButton)
505 Объявляет — const FUIAction GizmoMode_ResetNumericalUIPosition( FExecuteAction::CreateLambda([NumericalUI] { if (NumericalUI.IsValid()) { NumericalUI.Pin()->ResetPositionInViewport(); } }), FCanExecuteAction::CreateLambda([NumericalUI]() { return NumericalUI.IsValid() && NumericalUI.Pin()->IsEnabled(); }));
517 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("TransformPanel_ResetPosition", "Reset Panel Position"), LOCTEXT("TransformPanel_ResetPosition_Tooltip", "Reset the Gizmo Transform Panel position in the viewport."), FSlateIcon(), GizmoMode_ResetNumericalUIPosition, NAME_None, EUserInterfaceActionType::Button)
```

<a id="sym-261401"></a>

## STransformGizmoNumericalUIOverlay::MakeNumericalUISubMenu::__anonb61aac480f02

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 482 · function

```
STransformGizmoNumericalUIOverlay::MakeNumericalUISubMenu::__anonb61aac480f02
```

Лямбда AST · строки 482–488

```
481 Захват лямбды — [NumericalUI]
483 Если (NumericalUI.IsValid())
485   Объявляет — TSharedPtr<STransformGizmoNumericalUIOverlay> NumericalUIPinned = NumericalUI.Pin();
486   Вызывает NumericalUIPinned->SetEnabled(!NumericalUIPinned->IsEnabled())
```

<a id="sym-261402"></a>

## STransformGizmoNumericalUIOverlay::MakeNumericalUISubMenu::__anonb61aac481002

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 490 · function

```
STransformGizmoNumericalUIOverlay::MakeNumericalUISubMenu::__anonb61aac481002()
```

Лямбда AST · строки 490–492

```
489 Захват лямбды — [NumericalUI]
491 Возвращает NumericalUI.IsValid()
```

<a id="sym-261403"></a>

## STransformGizmoNumericalUIOverlay::MakeNumericalUISubMenu::__anonb61aac481102

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 494 · function

```
STransformGizmoNumericalUIOverlay::MakeNumericalUISubMenu::__anonb61aac481102()
```

Лямбда AST · строки 494–500

```
493 Захват лямбды — [NumericalUI]
495 Если (!NumericalUI.IsValid())
497   Возвращает false
499 Возвращает NumericalUI.Pin()->IsEnabled()
```

<a id="sym-261404"></a>

## STransformGizmoNumericalUIOverlay::MakeNumericalUISubMenu::__anonb61aac481202

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 507 · function

```
STransformGizmoNumericalUIOverlay::MakeNumericalUISubMenu::__anonb61aac481202
```

Лямбда AST · строки 507–512

```
506 Захват лямбды — [NumericalUI]
508 Если (NumericalUI.IsValid())
510   Вызывает NumericalUI.Pin()->ResetPositionInViewport()
```

<a id="sym-261405"></a>

## STransformGizmoNumericalUIOverlay::MakeNumericalUISubMenu::__anonb61aac481302

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 514 · function

```
STransformGizmoNumericalUIOverlay::MakeNumericalUISubMenu::__anonb61aac481302()
```

Лямбда AST · строки 514–516

```
513 Захват лямбды — [NumericalUI]
515 Возвращает NumericalUI.IsValid() && NumericalUI.Pin()->IsEnabled()
```

<a id="sym-261406"></a>

## STransformGizmoNumericalUIOverlay::SetCustomDisplayConversionFunctions

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 522 · function

```
void STransformGizmoNumericalUIOverlay::SetCustomDisplayConversionFunctions(TFunction<FVector3d (const FVector3d & InternalValue)> InternalToDisplayConversionIn,TFunction<FVector3d (const FVector3d & DisplayValue)> DisplayToInternalConversionIn,double TranslationScrubSensitivityIn)
```

AST · строки 522–533

```
527 Если (ensure(DataBinder.IsValid()))
529   Вызывает DataBinder->SetTranslationConversionFunctions(InternalToDisplayConversionIn, DisplayToInternalConversionIn)
531   Записывает в TranslationScrubSensitivity значение TranslationScrubSensitivityIn
```

<a id="sym-261407"></a>

## STransformGizmoNumericalUIOverlay::SetDefaultLocalReferenceTransform

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Private/STransformGizmoNumericalUIOverlay.cpp, строка 535 · function

```
void STransformGizmoNumericalUIOverlay::SetDefaultLocalReferenceTransform(const TOptional<FTransform> & CustomReferenceTransform)
```

AST · строки 535–541

```
537 Если (ensure(DataBinder.IsValid()))
539   Вызывает DataBinder->SetDefaultLocalReferenceTransform(CustomReferenceTransform)
```

<a id="sym-261408"></a>

## FModelingEditorUIModule::StartupModule

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingEditorUIModule.h, строка 13 · prototype

```
void FModelingEditorUIModule::StartupModule()
```

[Разбор связанной реализации](symbols-0262.md#sym-261216)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-261409"></a>

## FModelingEditorUIModule::ShutdownModule

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingEditorUIModule.h, строка 14 · prototype

```
void FModelingEditorUIModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0262.md#sym-261217)

<a id="sym-261410"></a>

## IMeshLayersController::~IMeshLayersController

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/MeshLayersController.h, строка 19 · prototype

```
IMeshLayersController::~IMeshLayersController()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-261411"></a>

## IMeshLayersController::AddMeshLayer

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/MeshLayersController.h, строка 23 · function

```
int32 IMeshLayersController::AddMeshLayer()
```

AST · строки 23–23

```
23 Возвращает INDEX_NONE
```

<a id="sym-261412"></a>

## IMeshLayersController::RemoveMeshLayer

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/MeshLayersController.h, строка 28 · function

```
bool IMeshLayersController::RemoveMeshLayer(const int32 InLayerIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-261413"></a>

## IMeshLayersController::SetActiveLayer

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/MeshLayersController.h, строка 32 · function

```
void IMeshLayersController::SetActiveLayer(const int32 InLayerIndex) const
```

Границы Ctags · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-261414"></a>

## IMeshLayersController::GetActiveLayer

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/MeshLayersController.h, строка 36 · function

```
int32 IMeshLayersController::GetActiveLayer() const
```

AST · строки 36–36

```
36 Возвращает INDEX_NONE
```

<a id="sym-261415"></a>

## IMeshLayersController::SetLayerName

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/MeshLayersController.h, строка 41 · function

```
void IMeshLayersController::SetLayerName(const int32 InLayerIndex,const FName InName) const
```

Границы Ctags · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-261416"></a>

## IMeshLayersController::GetLayerName

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/MeshLayersController.h, строка 46 · function

```
FName IMeshLayersController::GetLayerName(const int32 InLayerIndex) const
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает FName()
```

<a id="sym-261417"></a>

## IMeshLayersController::SetLayerWeight

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/MeshLayersController.h, строка 52 · function

```
void IMeshLayersController::SetLayerWeight(const int32 InLayerIndex,const double InWeight,const EPropertyChangeType::Type ChangeType) const
```

Границы Ctags · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-261418"></a>

## IMeshLayersController::GetLayerWeight

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/MeshLayersController.h, строка 57 · function

```
double IMeshLayersController::GetLayerWeight(const int32 InLayerIndex) const
```

AST · строки 57–57

```
57 Возвращает 0.0
```

<a id="sym-261419"></a>

## IMeshLayersController::GetNumMeshLayers

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/MeshLayersController.h, строка 61 · prototype

```
int32 IMeshLayersController::GetNumMeshLayers() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-261420"></a>

## IMeshLayersController::MoveLayerInStack

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/MeshLayersController.h, строка 66 · function

```
bool IMeshLayersController::MoveLayerInStack(int32 InLayerToMoveIndex,int32 InTargetIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–66

```
66 Возвращает false
```

<a id="sym-261421"></a>

## IMeshLayersController::RefreshLayersStackView

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/MeshLayersController.h, строка 80 · function

```
void IMeshLayersController::RefreshLayersStackView() const
```

Границы Ctags · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-261422"></a>

## IMeshLayersController::SetProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/MeshLayersController.h, строка 83 · function

```
void IMeshLayersController::SetProperties(UMeshSculptLayerProperties * InProperties)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-261423"></a>

## IMeshLayersController::SetProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/MeshLayersController.h, строка 85 · function

```
void IMeshLayersController::SetProperties(UE::MeshPartition::UProjectMeshLayersModifier * InProperties)
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-261424"></a>

## IMeshLayersController::GetLayerStackView

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/MeshLayersController.h, строка 88 · function

```
TSharedPtr<SMeshLayersStack> IMeshLayersController::GetLayerStackView()
```

AST · строки 88–88

```
88 Возвращает LayersStackView
```

<a id="sym-261425"></a>

## IMeshLayersController::SetLayerStackView

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/MeshLayersController.h, строка 90 · function

```
void IMeshLayersController::SetLayerStackView(const TSharedPtr<SMeshLayersStack> & InLayersStackView)
```

Выполняет присваивание LayersStackView из InLayersStackView. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в LayersStackView значение InLayersStackView
```

<a id="sym-261426"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/MeshLayersController.h, строка 97 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMeshLayers,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-261427"></a>

## UE::ModelingUI::WrapInFixedWidthBox

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/ModelingCustomizationUtil.h, строка 43 · prototype

```
TSharedRef<SBox> UE::ModelingUI::WrapInFixedWidthBox(TSharedRef<SWidget> SubWidget,int32 Width)
```

[Разбор связанной реализации](symbols-0262.md#sym-261221)

Комментарий исходника

```
Wrap a widget in a fixed-width (ie non-resizable) box
```

<a id="sym-261428"></a>

## UE::ModelingUI::MakeFixedWidthLabelSliderHBox

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/ModelingCustomizationUtil.h, строка 50 · prototype

```
TSharedRef<SHorizontalBox> UE::ModelingUI::MakeFixedWidthLabelSliderHBox(TSharedPtr<IPropertyHandle> LabelHandle,TSharedPtr<SDynamicNumericEntry::FDataSource> SliderDataSource,int32 LabelFixedWidth)
```

[Разбор связанной реализации](symbols-0262.md#sym-261222)

Комментарий исходника

```
Make an HBox for a label/slider pair, with the label in a fixed-width box (ie no resizing)
The Label is taken from the existing label of a UProperty Handle
```

<a id="sym-261429"></a>

## UE::ModelingUI::MakeToggleSliderHBox

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/ModelingCustomizationUtil.h, строка 59 · prototype

```
TSharedRef<SHorizontalBox> UE::ModelingUI::MakeToggleSliderHBox(TSharedPtr<IPropertyHandle> BoolToggleHandle,FText ToggleLabelText,TSharedPtr<SDynamicNumericEntry::FDataSource> SliderDataSource,int32 ToggleFixedWidth)
```

[Разбор связанной реализации](symbols-0262.md#sym-261223)

Комментарий исходника

```
Make an HBox for a label/slider pair, with the label in a fixed-width box (ie no resizing)
The Label is taken from the existing label of a UProperty Handle
```

<a id="sym-261430"></a>

## UE::ModelingUI::MakeTwoWidgetDetailRowHBox

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/ModelingCustomizationUtil.h, строка 69 · prototype

```
TSharedRef<SHorizontalBox> UE::ModelingUI::MakeTwoWidgetDetailRowHBox(TSharedRef<SWidget> Widget1,TSharedRef<SWidget> Widget2,float FillWidth1=1.0f,float FillWidth2=1.0f)
```

[Разбор связанной реализации](symbols-0262.md#sym-261225)

Комментарий исходника

```
Make an HBox for two widgets in a details row, with standard padding between them
```

<a id="sym-261431"></a>

## UE::ModelingUI::__anon7f8801170102

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/ModelingCustomizationUtil.h, строка 82 · function

```
UE::ModelingUI::__anon7f8801170102(bool)
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — []
82 Пустое тело функции.
```

<a id="sym-261432"></a>

## UE::ModelingUI::MakeBoolToggleButton

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/ModelingCustomizationUtil.h, строка 79 · prototype

```
TSharedRef<SCheckBox> UE::ModelingUI::MakeBoolToggleButton(TSharedPtr<IPropertyHandle> BoolToggleHandle,FText ButtonLabelText,TFunction<void (bool)> ToggledCallback=[](bool){},int HorzPadding=4)
```

[Разбор связанной реализации](symbols-0262.md#sym-261226)

Комментарий исходника

```
Make a Button that can be clicked to toggle the value of a bool UProperty.
When true, the button is highlighted
```

<a id="sym-261433"></a>

## UE::ModelingUI::ProcessChildWidgetsByType

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/ModelingCustomizationUtil.h, строка 92 · prototype

```
void UE::ModelingUI::ProcessChildWidgetsByType(const TSharedRef<SWidget> & RootWidget,const FString & WidgetType,TFunction<bool (TSharedRef<SWidget> &)> ProcessFunc)
```

[Разбор связанной реализации](symbols-0262.md#sym-261229)

Комментарий исходника

```
Run ProcessFunc over each child widget of WidgetType under RootWidget.
@param RootWidget the root widget to search from.
@param WidgetType the type of widgets to consider
@param ProcessFunc the function to run on each instance of the widget. If return value is false, stop further processing.
```

<a id="sym-261434"></a>

## UE::ModelingUI::SetCustomWidgetErrorString

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/ModelingCustomizationUtil.h, строка 104 · function

```
void UE::ModelingUI::SetCustomWidgetErrorString(FText ErrorString,SlotType & Slot)
```

AST · строки 104–115

```
108 Операция — Slot .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(ErrorString) ]
```

<a id="sym-261435"></a>

## SComboPanel::DECLARE_DELEGATE_OneParam

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SComboPanel.h, строка 49 · prototype

```
SComboPanel::DECLARE_DELEGATE_OneParam(FOnActiveItemChanged,TSharedPtr<FComboPanelItem>)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnActiveItemChanged,TSharedPtr<FComboPanelItem>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-261436"></a>

## SComboPanel::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SComboPanel.h, строка 54 · function

```
SComboPanel::SLATE_BEGIN_ARGS(SComboPanel)
```

AST · строки 54–62

```
55 Инициализирует — : _ComboButtonTileSize(50, 50) , _FlyoutTileSize(85, 85) , _FlyoutSize(600, 400) , _OnSelectionChanged() , _ComboDisplayType(EComboDisplayType::LargeIcon) , _InitialSelectionIndex(0)
61 Пустое тело функции.
```

<a id="sym-261437"></a>

## SComboPanel::SLATE_ARGUMENT

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SComboPanel.h, строка 65 · prototype

```
SComboPanel::SLATE_ARGUMENT(FVector2D,ComboButtonTileSize)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The size of the combo button icon tile
```

<a id="sym-261438"></a>

## SComboPanel::SetSelectionIndex

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SComboPanel.h, строка 103 · prototype

```
UE_API void SComboPanel::SetSelectionIndex(int InSelectionIndex)
```

[Разбор связанной реализации](symbols-0262.md#sym-261241)

Комментарий исходника

```
Sets the currently selected index without user interaction.

@param InSelectionIndex The new selection index for the widget
```

<a id="sym-261439"></a>

## SComboPanel::CreateFlyoutIconTile

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SComboPanel.h, строка 117 · prototype

```
UE_API TSharedRef<ITableRow> SComboPanel::CreateFlyoutIconTile(TSharedPtr<FComboPanelItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0262.md#sym-261244)

Комментарий исходника

```
STileView functions
```

<a id="sym-261440"></a>

## SComboPanel::FlyoutSelectionChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SComboPanel.h, строка 120 · prototype

```
UE_API void SComboPanel::FlyoutSelectionChanged(TSharedPtr<FComboPanelItem> SelectedItemIn,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0262.md#sym-261246)

<a id="sym-261441"></a>

## SComboPanel::OnGetMenuContent

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SComboPanel.h, строка 126 · prototype

```
UE_API TSharedRef<SWidget> SComboPanel::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-0262.md#sym-261242)

Комментарий исходника

```
SComboButton functions
```

<a id="sym-261442"></a>

## SComboPanel::OnMenuOpenChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SComboPanel.h, строка 127 · prototype

```
UE_API void SComboPanel::OnMenuOpenChanged(bool bOpen)
```

[Разбор связанной реализации](symbols-0262.md#sym-261243)

<a id="sym-261443"></a>

## SDynamicNumericEntry::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SDynamicNumericEntry.h, строка 34 · function

```
SDynamicNumericEntry::SLATE_BEGIN_ARGS(SDynamicNumericEntry)
```

AST · строки 34–37

```
35 Инициализирует — : _MaxNumFloatDigits(2)
36 Пустое тело функции.
```

<a id="sym-261444"></a>

## SDynamicNumericEntry::SLATE_ARGUMENT

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SDynamicNumericEntry.h, строка 39 · prototype

```
SDynamicNumericEntry::SLATE_ARGUMENT(TSharedPtr<FDataSource>,Source)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-261445"></a>

## SDynamicNumericEntry::MakeSimpleDataSource

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SDynamicNumericEntry.h, строка 54 · prototype

```
UE_API TSharedPtr<FDataSource> SDynamicNumericEntry::MakeSimpleDataSource(TSharedPtr<IPropertyHandle> PropertyHandle,TInterval<float> ValueRange,TInterval<float> UIRange)
```

Реализация для этой записи пока не установлена.

<a id="sym-261446"></a>

## SDynamicNumericEntry::OnValueChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SDynamicNumericEntry.h, строка 62 · prototype

```
UE_API void SDynamicNumericEntry::OnValueChanged(float NewValue)
```

[Разбор связанной реализации](symbols-0262.md#sym-261258)

<a id="sym-261447"></a>

## SDynamicNumericEntry::OnValueCommitted

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SDynamicNumericEntry.h, строка 63 · prototype

```
UE_API void SDynamicNumericEntry::OnValueCommitted(float NewValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0262.md#sym-261259)

<a id="sym-261448"></a>

## SDynamicNumericEntry::OnBeginSliderMovement

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SDynamicNumericEntry.h, строка 66 · prototype

```
UE_API void SDynamicNumericEntry::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-0262.md#sym-261260)

<a id="sym-261449"></a>

## SDynamicNumericEntry::OnEndSliderMovement

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SDynamicNumericEntry.h, строка 67 · prototype

```
UE_API void SDynamicNumericEntry::OnEndSliderMovement(float NewValue)
```

[Разбор связанной реализации](symbols-0262.md#sym-261261)

<a id="sym-261450"></a>

## SMeshLayersStack::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SMeshLayersStack.h, строка 19 · function

```
SMeshLayersStack::SLATE_BEGIN_ARGS(SMeshLayersStack)
```

AST · строки 19–21

```
20 Инициализирует — : _InAllowAddRemove(true) , _InAllowReordering(true)
21 Пустое тело функции.
```

<a id="sym-261451"></a>

## SMeshLayersStack::SLATE_ARGUMENT

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SMeshLayersStack.h, строка 22 · prototype

```
SMeshLayersStack::SLATE_ARGUMENT(TWeakPtr<IMeshLayersController>,InController)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-261452"></a>

## SMeshLayersStack::RefreshStackView

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SMeshLayersStack.h, строка 29 · prototype

```
void SMeshLayersStack::RefreshStackView() const
```

[Разбор связанной реализации](symbols-0262.md#sym-261325)

<a id="sym-261453"></a>

## STickDelegateWidget::DECLARE_DELEGATE_ThreeParams

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/STickDelegateWidget.h, строка 21 · prototype

```
STickDelegateWidget::DECLARE_DELEGATE_ThreeParams(FOnTick,const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTick,const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-261454"></a>

## STickDelegateWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/STickDelegateWidget.h, строка 23 · function

```
STickDelegateWidget::SLATE_BEGIN_ARGS(STickDelegateWidget)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-261455"></a>

## STickDelegateWidget::SLATE_EVENT

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/STickDelegateWidget.h, строка 24 · prototype

```
STickDelegateWidget::SLATE_EVENT(FOnTick,OnTickDelegate)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-261456"></a>

## STickDelegateWidget::Tick

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/STickDelegateWidget.h, строка 30 · prototype

```
UE_API void STickDelegateWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0262.md#sym-261327)

<a id="sym-261457"></a>

## SToolInputAssetComboPanel::DECLARE_DELEGATE_OneParam

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetComboPanel.h, строка 49 · prototype

```
SToolInputAssetComboPanel::DECLARE_DELEGATE_OneParam(FOnSelectedAssetChanged,const FAssetData & AssetData)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectedAssetChanged,const FAssetData & AssetData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-261458"></a>

## SToolInputAssetComboPanel::FNamedCollectionList::FNamedCollectionList

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetComboPanel.h, строка 54 · prototype

```
SToolInputAssetComboPanel::FNamedCollectionList::FNamedCollectionList()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-261459"></a>

## SToolInputAssetComboPanel::FNamedCollectionList::FNamedCollectionList

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetComboPanel.h, строка 58 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS SToolInputAssetComboPanel::FNamedCollectionList::FNamedCollectionList(const FNamedCollectionList &)
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-261460"></a>

## SToolInputAssetComboPanel::FNamedCollectionList::FNamedCollectionList

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetComboPanel.h, строка 59 · prototype

```
SToolInputAssetComboPanel::FNamedCollectionList::FNamedCollectionList(FNamedCollectionList &&)
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-261461"></a>

## SToolInputAssetComboPanel::FNamedCollectionList::operator =

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetComboPanel.h, строка 61 · prototype

```
FNamedCollectionList & SToolInputAssetComboPanel::FNamedCollectionList::operator =(const FNamedCollectionList &)
```

Явное объявление · строки 61–61

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-261462"></a>

## SToolInputAssetComboPanel::FNamedCollectionList::operator =

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetComboPanel.h, строка 62 · prototype

```
FNamedCollectionList & SToolInputAssetComboPanel::FNamedCollectionList::operator =(FNamedCollectionList &&)
```

Явное объявление · строки 62–62

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-261463"></a>

## SToolInputAssetComboPanel::IRecentAssetsProvider::~IRecentAssetsProvider

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetComboPanel.h, строка 78 · prototype

```
SToolInputAssetComboPanel::IRecentAssetsProvider::~IRecentAssetsProvider()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-261464"></a>

## SToolInputAssetComboPanel::IRecentAssetsProvider::GetRecentAssetsList

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetComboPanel.h, строка 80 · prototype

```
TArray<FAssetData> SToolInputAssetComboPanel::IRecentAssetsProvider::GetRecentAssetsList()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-261465"></a>

## SToolInputAssetComboPanel::IRecentAssetsProvider::NotifyNewAsset

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetComboPanel.h, строка 82 · prototype

```
void SToolInputAssetComboPanel::IRecentAssetsProvider::NotifyNewAsset(const FAssetData & NewAsset)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-261466"></a>

## SToolInputAssetComboPanel::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetComboPanel.h, строка 87 · function

```
SToolInputAssetComboPanel::SLATE_BEGIN_ARGS(SToolInputAssetComboPanel)
```

AST · строки 87–100

```
88 Инициализирует — : _ComboButtonTileSize(50, 50) , _FlyoutTileSize(85, 85) , _FlyoutSize(600, 400) , _AssetClassType(0) , _OnSelectionChanged() , _InitiallySelectedAsset() , _AssetThumbnailLabel(EThumbnailLabel::NoLabel) , _bForceShowEngineContent(false) , _bForceShowPluginContent(false) , _AssetViewType(EAssetViewType::Tile) , _ThumbnailDisplayMode(EThumbnailDisplayMode::AssetThumbnail)
99 Пустое тело функции.
```

<a id="sym-261467"></a>

## SToolInputAssetComboPanel::SLATE_ARGUMENT

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetComboPanel.h, строка 103 · prototype

```
SToolInputAssetComboPanel::SLATE_ARGUMENT(FVector2D,ComboButtonTileSize)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The size of the combo button icon tile
```

<a id="sym-261468"></a>

## SToolInputAssetComboPanel::RefreshThumbnailFromProperty

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetComboPanel.h, строка 158 · prototype

```
UE_API void SToolInputAssetComboPanel::RefreshThumbnailFromProperty()
```

[Разбор связанной реализации](symbols-0262.md#sym-261334)

Комментарий исходника

```
refresh the thumbnail using the AssetComboPanel's Property
```

<a id="sym-261469"></a>

## SToolInputAssetComboPanel::RefreshThumbnail

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetComboPanel.h, строка 160 · prototype

```
UE_API void SToolInputAssetComboPanel::RefreshThumbnail(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261335)

Комментарий исходника

```
refresh the thumbnail using provided AssetData, for cases where Property may not be available
```

<a id="sym-261470"></a>

## SToolInputAssetComboPanel::UpdateRecentAssets

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetComboPanel.h, строка 192 · prototype

```
UE_API void SToolInputAssetComboPanel::UpdateRecentAssets()
```

[Разбор связанной реализации](symbols-0262.md#sym-261339)

<a id="sym-261471"></a>

## SToolInputAssetComboPanel::NewAssetSelected

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetComboPanel.h, строка 194 · prototype

```
UE_API void SToolInputAssetComboPanel::NewAssetSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0262.md#sym-261341)

<a id="sym-261472"></a>

## SToolInputAssetComboPanel::OnAssetThumbnailDoubleClick

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetComboPanel.h, строка 195 · prototype

```
UE_API FReply SToolInputAssetComboPanel::OnAssetThumbnailDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0262.md#sym-261342)

<a id="sym-261473"></a>

## SToolInputAssetComboPanel::OnGenerateWidgetForRecentList

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetComboPanel.h, строка 197 · prototype

```
UE_API TSharedRef<ITableRow> SToolInputAssetComboPanel::OnGenerateWidgetForRecentList(TSharedPtr<FRecentAssetInfo> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0262.md#sym-261340)

<a id="sym-261474"></a>

## SToolInputAssetComboPanel::MakeCollectionSetsButtonPanel

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetComboPanel.h, строка 201 · prototype

```
UE_API TSharedRef<SWidget> SToolInputAssetComboPanel::MakeCollectionSetsButtonPanel(TSharedRef<SToolInputAssetPicker> AssetPickerView)
```

[Разбор связанной реализации](symbols-0262.md#sym-261336)

<a id="sym-261475"></a>

## SToolInputAssetPicker::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetPicker.h, строка 43 · function

```
SToolInputAssetPicker::SLATE_BEGIN_ARGS(SToolInputAssetPicker)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-261476"></a>

## SToolInputAssetPicker::SLATE_ARGUMENT

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetPicker.h, строка 46 · prototype

```
SToolInputAssetPicker::SLATE_ARGUMENT(FAssetPickerConfig,AssetPickerConfig)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
A struct containing details about how the asset picker should behave
```

<a id="sym-261477"></a>

## SToolInputAssetPicker::Construct

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetPicker.h, строка 53 · prototype

```
UE_API void SToolInputAssetPicker::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0262.md#sym-261344)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-261478"></a>

## SToolInputAssetPicker::OnKeyDown

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetPicker.h, строка 56 · prototype

```
UE_API FReply SToolInputAssetPicker::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0262.md#sym-261352)

Комментарий исходника

```
SWidget implementation
```

<a id="sym-261479"></a>

## SToolInputAssetPicker::GetAssetView

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetPicker.h, строка 60 · function

```
const TSharedPtr<SAssetView> & SToolInputAssetPicker::GetAssetView() const
```

Границы Ctags · строки 60–60

```
60 Возвращает AssetViewPtr
```

<a id="sym-261480"></a>

## SToolInputAssetPicker::UpdateAssetSourceCollections

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetPicker.h, строка 66 · prototype

```
UE_API void SToolInputAssetPicker::UpdateAssetSourceCollections(TArray<FCollectionRef> Collections)
```

[Разбор связанной реализации](symbols-0262.md#sym-261347)

Комментарий исходника

```
Update the set of input Assets to be only based on the given set of Collections
(or all Assets, if the Collections list is empty)
```

<a id="sym-261481"></a>

## SToolInputAssetPicker::UpdateAssetSourceCollections

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetPicker.h, строка 69 · prototype

```
UE_API void SToolInputAssetPicker::UpdateAssetSourceCollections(TArray<FCollectionNameType> Collections)
```

[Разбор связанной реализации](symbols-0262.md#sym-261348)

<a id="sym-261482"></a>

## SToolInputAssetPicker::SetFocusPostConstruct

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetPicker.h, строка 73 · prototype

```
UE_API EActiveTimerReturnType SToolInputAssetPicker::SetFocusPostConstruct(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0262.md#sym-261350)

Комментарий исходника

```
Focuses the search box post-construct
```

<a id="sym-261483"></a>

## SToolInputAssetPicker::HandleKeyDownFromSearchBox

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetPicker.h, строка 76 · prototype

```
UE_API FReply SToolInputAssetPicker::HandleKeyDownFromSearchBox(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0262.md#sym-261351)

Комментарий исходника

```
Special case handling for SAssetSearchBox key commands
```

<a id="sym-261484"></a>

## SToolInputAssetPicker::SetSearchBoxText

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetPicker.h, строка 79 · prototype

```
UE_API void SToolInputAssetPicker::SetSearchBoxText(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0262.md#sym-261354)

Комментарий исходника

```
Called when the editable text needs to be set or cleared
```

<a id="sym-261485"></a>

## SToolInputAssetPicker::OnSearchBoxChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetPicker.h, строка 82 · prototype

```
UE_API void SToolInputAssetPicker::OnSearchBoxChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0262.md#sym-261355)

Комментарий исходника

```
Called by the editable text control when the search text is changed by the user
```

<a id="sym-261486"></a>

## SToolInputAssetPicker::OnSearchBoxCommitted

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetPicker.h, строка 85 · prototype

```
UE_API void SToolInputAssetPicker::OnSearchBoxCommitted(const FText & InSearchText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0262.md#sym-261356)

Комментарий исходника

```
Called by the editable text control when the user commits a text change
```

<a id="sym-261487"></a>

## SToolInputAssetPicker::OnNoneButtonClicked

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetPicker.h, строка 88 · prototype

```
UE_API FReply SToolInputAssetPicker::OnNoneButtonClicked()
```

[Разбор связанной реализации](symbols-0262.md#sym-261357)

Комментарий исходника

```
Handler for when the "None" button is clicked
```

<a id="sym-261488"></a>

## SToolInputAssetPicker::HandleItemSelectionChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetPicker.h, строка 91 · prototype

```
UE_API void SToolInputAssetPicker::HandleItemSelectionChanged(const FContentBrowserItem & InSelectedItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0262.md#sym-261358)

Комментарий исходника

```
Handle forwarding picking events. We wrap OnAssetSelected here to prevent 'Direct' selections being identified as user actions
```

<a id="sym-261489"></a>

## SToolInputAssetPicker::HandleItemsActivated

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetPicker.h, строка 94 · prototype

```
UE_API void SToolInputAssetPicker::HandleItemsActivated(TArrayView<const FContentBrowserItem> ActivatedItems,EAssetTypeActivationMethod::Type ActivationMethod)
```

[Разбор связанной реализации](symbols-0262.md#sym-261359)

Комментарий исходника

```
Handler for when the user double clicks, presses enter, or presses space on an asset
```

<a id="sym-261490"></a>

## SToolInputAssetPicker::RefreshAssetView

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetPicker.h, строка 97 · prototype

```
UE_API void SToolInputAssetPicker::RefreshAssetView(bool bRefreshSources)
```

[Разбор связанной реализации](symbols-0262.md#sym-261360)

Комментарий исходника

```
Forces a refresh
```

<a id="sym-261491"></a>

## SToolInputAssetPicker::GetHighlightedText

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SToolInputAssetPicker.h, строка 100 · prototype

```
UE_API FText SToolInputAssetPicker::GetHighlightedText() const
```

[Разбор связанной реализации](symbols-0262.md#sym-261353)

Комментарий исходника

```
@return The text to highlight on the assets
```

<a id="sym-261492"></a>

## FSculptLayersController::FSculptLayersController

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SculptLayersController.h, строка 12 · prototype

```
UE_API FSculptLayersController::FSculptLayersController()
```

[Разбор связанной реализации](symbols-0262.md#sym-261362)

<a id="sym-261493"></a>

## FSculptLayersController::GetProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SculptLayersController.h, строка 16 · function

```
UMeshSculptLayerProperties * FSculptLayersController::GetProperties() const
```

AST · строки 16–16

```
16 Возвращает Properties
```

<a id="sym-261494"></a>

## FSculptLayersController::SetProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SculptLayersController.h, строка 17 · function

```
void FSculptLayersController::SetProperties(UMeshSculptLayerProperties * InProperties)
```

AST · строки 17–20

```
19 Записывает в Properties значение const_cast<UMeshSculptLayerProperties*>(InProperties)
```

<a id="sym-261495"></a>

## FSculptLayersController::AddMeshLayer

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SculptLayersController.h, строка 27 · prototype

```
UE_API int32 FSculptLayersController::AddMeshLayer()
```

[Разбор связанной реализации](symbols-0262.md#sym-261363)

<a id="sym-261496"></a>

## FSculptLayersController::RemoveMeshLayer

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SculptLayersController.h, строка 28 · prototype

```
UE_API bool FSculptLayersController::RemoveMeshLayer(const int32 InLayerIndex)
```

[Разбор связанной реализации](symbols-0262.md#sym-261364)

<a id="sym-261497"></a>

## FSculptLayersController::SetActiveLayer

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SculptLayersController.h, строка 30 · prototype

```
UE_API void FSculptLayersController::SetActiveLayer(const int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261365)

<a id="sym-261498"></a>

## FSculptLayersController::GetActiveLayer

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SculptLayersController.h, строка 31 · prototype

```
UE_API int32 FSculptLayersController::GetActiveLayer() const
```

[Разбор связанной реализации](symbols-0262.md#sym-261366)

<a id="sym-261499"></a>

## FSculptLayersController::SetLayerName

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SculptLayersController.h, строка 33 · prototype

```
UE_API void FSculptLayersController::SetLayerName(const int32 InLayerIndex,const FName InName) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261368)

<a id="sym-261500"></a>

## FSculptLayersController::GetLayerName

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SculptLayersController.h, строка 34 · prototype

```
UE_API FName FSculptLayersController::GetLayerName(const int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261367)

<a id="sym-261501"></a>

## FSculptLayersController::SetLayerWeight

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SculptLayersController.h, строка 35 · prototype

```
UE_API void FSculptLayersController::SetLayerWeight(const int32 InLayerIndex,const double InWeight,const EPropertyChangeType::Type ChangeType) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261370)

<a id="sym-261502"></a>

## FSculptLayersController::GetLayerWeight

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SculptLayersController.h, строка 36 · prototype

```
UE_API double FSculptLayersController::GetLayerWeight(const int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261369)

<a id="sym-261503"></a>

## FSculptLayersController::GetNumMeshLayers

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SculptLayersController.h, строка 38 · prototype

```
UE_API int32 FSculptLayersController::GetNumMeshLayers() const
```

[Разбор связанной реализации](symbols-0262.md#sym-261371)

<a id="sym-261504"></a>

## FSculptLayersController::MoveLayerInStack

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SculptLayersController.h, строка 39 · prototype

```
UE_API bool FSculptLayersController::MoveLayerInStack(int32 InLayerToMoveIndex,int32 InTargetIndex)
```

[Разбор связанной реализации](symbols-0262.md#sym-261372)

<a id="sym-261505"></a>

## FSculptLayersController::RefreshLayersStackView

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/ModelingWidgets/SculptLayersController.h, строка 40 · prototype

```
UE_API void FSculptLayersController::RefreshLayersStackView() const
```

[Разбор связанной реализации](symbols-0262.md#sym-261373)

<a id="sym-261506"></a>

## STransformGizmoNumericalUIOverlay::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/STransformGizmoNumericalUIOverlay.h, строка 35 · function

```
STransformGizmoNumericalUIOverlay::SLATE_BEGIN_ARGS(STransformGizmoNumericalUIOverlay)
```

AST · строки 35–40

```
36 Инициализирует — : _bPositionRelativeToBottom(true) , _DefaultLeftPadding(15) , _DefaultVerticalPadding(15) , _TranslationScrubSensitivity(1)
40 Пустое тело функции.
```

<a id="sym-261507"></a>

## STransformGizmoNumericalUIOverlay::SLATE_ARGUMENT

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/STransformGizmoNumericalUIOverlay.h, строка 44 · prototype

```
STransformGizmoNumericalUIOverlay::SLATE_ARGUMENT(bool,bPositionRelativeToBottom)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
When true (the default) the panel is positioned by measuring a distance from the bottom of
the viewport, and resizing the viewport will keep that distance the same.
```

<a id="sym-261508"></a>

## STransformGizmoNumericalUIOverlay::~STransformGizmoNumericalUIOverlay

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/STransformGizmoNumericalUIOverlay.h, строка 61 · prototype

```
UE_API STransformGizmoNumericalUIOverlay::~STransformGizmoNumericalUIOverlay()
```

[Разбор связанной реализации](symbols-0262.md#sym-261377)

<a id="sym-261509"></a>

## STransformGizmoNumericalUIOverlay::BindToGizmoContextObject

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/STransformGizmoNumericalUIOverlay.h, строка 67 · prototype

```
UE_API bool STransformGizmoNumericalUIOverlay::BindToGizmoContextObject(UInteractiveToolsContext * ToolsContext)
```

[Разбор связанной реализации](symbols-0262.md#sym-261379)

Комментарий исходника

```
Binding to the context object makes it so that the overlay gets attached to any subsequently created 
transform gizmos.
```

<a id="sym-261510"></a>

## STransformGizmoNumericalUIOverlay::IsEnabled

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/STransformGizmoNumericalUIOverlay.h, строка 69 · function

```
bool STransformGizmoNumericalUIOverlay::IsEnabled()
```

AST · строки 69–69

```
69 Возвращает bIsEnabled
```

<a id="sym-261511"></a>

## STransformGizmoNumericalUIOverlay::SetEnabled

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/STransformGizmoNumericalUIOverlay.h, строка 70 · prototype

```
UE_API void STransformGizmoNumericalUIOverlay::SetEnabled(bool bEnabledIn)
```

[Разбор связанной реализации](symbols-0262.md#sym-261398)

<a id="sym-261512"></a>

## STransformGizmoNumericalUIOverlay::ResetPositionInViewport

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/STransformGizmoNumericalUIOverlay.h, строка 75 · prototype

```
UE_API void STransformGizmoNumericalUIOverlay::ResetPositionInViewport()
```

[Разбор связанной реализации](symbols-0262.md#sym-261399)

Комментарий исходника

```
Resets the position of the draggable UI box in the overlay to its default.
```

<a id="sym-261513"></a>

## STransformGizmoNumericalUIOverlay::MakeNumericalUISubMenu

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/STransformGizmoNumericalUIOverlay.h, строка 80 · prototype

```
UE_API void STransformGizmoNumericalUIOverlay::MakeNumericalUISubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0262.md#sym-261400)

Комментарий исходника

```
Creates a submenu to deal with the numerical UI, for placement in some toolbar by the mode/editor.
```

<a id="sym-261514"></a>

## STransformGizmoNumericalUIOverlay::Reset

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/STransformGizmoNumericalUIOverlay.h, строка 85 · prototype

```
UE_API void STransformGizmoNumericalUIOverlay::Reset()
```

[Разбор связанной реализации](symbols-0262.md#sym-261378)

Комментарий исходника

```
Clears all gizmo bindings
```

<a id="sym-261515"></a>

## STransformGizmoNumericalUIOverlay::SetCustomDisplayConversionFunctions

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/STransformGizmoNumericalUIOverlay.h, строка 91 · prototype

```
UE_API void STransformGizmoNumericalUIOverlay::SetCustomDisplayConversionFunctions(TFunction<FVector3d (const FVector3d & InternalValue)> InternalToDisplayConversionIn,TFunction<FVector3d (const FVector3d & DisplayValue)> DisplayToInternalConversionIn,double TranslationScrubSensitivityIn=1.0)
```

[Разбор связанной реализации](symbols-0262.md#sym-261406)

Комментарий исходника

```
Allows the positional (translation) copmonent to be displayed in different units than the gizmo world, for
instance in a UV editor where the world coordinates are not actually 0 to 1.
```

<a id="sym-261516"></a>

## STransformGizmoNumericalUIOverlay::SetDefaultLocalReferenceTransform

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/STransformGizmoNumericalUIOverlay.h, строка 103 · prototype

```
UE_API void STransformGizmoNumericalUIOverlay::SetDefaultLocalReferenceTransform(const TOptional<FTransform> & CustomReferenceTransform)
```

[Разбор связанной реализации](symbols-0262.md#sym-261407)

Комментарий исходника

```
After calling this function, any newly initialized gizmos will be given the provided reference
transform as their custom reference transform. This mainly meant to allow the UI to be used in
a 2D situation (e.g. UV editor) where the gizmos only have two axes. Normally, we only allow 
delta mode in such a case, but the 2D editor can provide the used plane's reference transform 
to allow the gizmos to be usable in destination mode as well.
```

<a id="sym-261517"></a>

## STransformGizmoNumericalUIOverlay::CreateWidgetForGizmo

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/STransformGizmoNumericalUIOverlay.h, строка 125 · prototype

```
UE_API TSharedRef<SWidget> STransformGizmoNumericalUIOverlay::CreateWidgetForGizmo(ETransformGizmoSubElements GizmoElements)
```

[Разбор связанной реализации](symbols-0262.md#sym-261391)

Комментарий исходника

```
Helpers for building the UI when changing gizmo
```

<a id="sym-261518"></a>

## STransformGizmoNumericalUIOverlay::CreateComponentBaseArgs

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/STransformGizmoNumericalUIOverlay.h, строка 126 · prototype

```
UE_API SNumericEntryBox<double>::FArguments STransformGizmoNumericalUIOverlay::CreateComponentBaseArgs(FVector3d & TargetVector,int ComponentIndex,TAttribute<bool> IsEnabled)
```

[Разбор связанной реализации](symbols-0262.md#sym-261381)

<a id="sym-261519"></a>

## STransformGizmoNumericalUIOverlay::CreateTranslationComponent

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/STransformGizmoNumericalUIOverlay.h, строка 127 · prototype

```
UE_API TSharedRef<SWidget> STransformGizmoNumericalUIOverlay::CreateTranslationComponent(int ComponentIndex,TAttribute<bool> IsEnabled)
```

[Разбор связанной реализации](symbols-0262.md#sym-261387)

<a id="sym-261520"></a>

## STransformGizmoNumericalUIOverlay::CreateRotationComponent

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/STransformGizmoNumericalUIOverlay.h, строка 128 · prototype

```
UE_API TSharedRef<SWidget> STransformGizmoNumericalUIOverlay::CreateRotationComponent(int ComponentIndex,TAttribute<bool> IsEnabled)
```

[Разбор связанной реализации](symbols-0262.md#sym-261389)

<a id="sym-261521"></a>

## STransformGizmoNumericalUIOverlay::CreateScaleComponent

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/STransformGizmoNumericalUIOverlay.h, строка 129 · prototype

```
UE_API TSharedRef<SWidget> STransformGizmoNumericalUIOverlay::CreateScaleComponent(int ComponentIndex,TAttribute<bool> IsEnabled)
```

[Разбор связанной реализации](symbols-0262.md#sym-261390)

<a id="sym-261522"></a>

## STransformGizmoNumericalUIOverlay::OnTickWidget

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingEditorUI/Public/STransformGizmoNumericalUIOverlay.h, строка 134 · prototype

```
UE_API void STransformGizmoNumericalUIOverlay::OnTickWidget(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0262.md#sym-261380)

<a id="sym-261523"></a>

## FModelingUIModule::StartupModule

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Private/ModelingUIModule.cpp, строка 7 · function

```
void FModelingUIModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-261524"></a>

## FModelingUIModule::ShutdownModule

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Private/ModelingUIModule.cpp, строка 11 · function

```
void FModelingUIModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-261525"></a>

## SDraggableBoxOverlay::Construct

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Private/ModelingWidgets/SDraggableBox.cpp, строка 14 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void SDraggableBoxOverlay::Construct(const FArguments & InArgs)
```

AST · строки 14–70

```
18 Объявляет — TAttribute<FMargin> DraggableBoxPaddingAttribute;
19 Объявляет — SDraggableBox::FOnDragComplete OnDragCompleteFunction;
21 Если (InArgs._bPositionRelativeToBottom)
23   Записывает в DraggableBoxPaddingAttribute значение MakeAttributeLambda([this]() { return FMargin(DraggableBoxPaddingHorizontal, 0, 0, DraggableBoxPaddingVertical); })
27   Записывает в OnDragCompleteFunction значение SDraggableBox::FOnDragComplete::CreateLambda([this](const FVector2D& ScreenSpacePosition) { FVector2D BottomLeftScreenSpace(ScreenSpacePosition.X, ScreenSpacePosition.Y + DraggableBox->GetTickSpaceGeometry().GetAbsoluteSize().Y); FVector2D BottomLeftLocal = ContainingBox->GetTickSpaceGeometry().AbsoluteToLocal(BottomLeftScreenSpace); DraggableBoxPaddingHorizontal = BottomLeftLocal.X; DraggableBoxPaddingVertical = ContainingBox->GetTickSpaceGeometry().GetLocalSize().Y - BottomLeftLocal.Y; })
36 Иначе
38   Записывает в DraggableBoxPaddingAttribute значение MakeAttributeLambda([this]() { return FMargin(DraggableBoxPaddingHorizontal, DraggableBoxPaddingVertical, 0, 0); })
42   Записывает в OnDragCompleteFunction значение SDraggableBox::FOnDragComplete::CreateLambda([this](const FVector2D& ScreenSpacePosition) { FVector2D Position = ContainingBox->GetTickSpaceGeometry().AbsoluteToLocal(ScreenSpacePosition); DraggableBoxPaddingHorizontal = Position.X; DraggableBoxPaddingVertical = Position.Y; })
50 Операция — ChildSlot [ SAssignNew(ContainingBox, SVerticalBox) .Visibility(EVisibility::SelfHitTestInvisible) + SVerticalBox::Slot() .HAlign(HAlign_Left) .VAlign(InArgs._bPositionRelativeToBottom ? VAlign_Bottom : VAlign_Top) .Padding(DraggableBoxPaddingAttribute) [ // The draggable box itself SAssignNew(DraggableBox, SDraggableBox) .OnDragComplete(OnDragCompleteFunction) [ InArgs._Content.Widget ] ] ]
```

<a id="sym-261526"></a>

## SDraggableBoxOverlay::Construct::__anon3d0c96160102

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Private/ModelingWidgets/SDraggableBox.cpp, строка 24 · function

```
SDraggableBoxOverlay::Construct::__anon3d0c96160102()
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — [this]
25 Возвращает FMargin(DraggableBoxPaddingHorizontal, 0, 0, DraggableBoxPaddingVertical)
```

<a id="sym-261527"></a>

## SDraggableBoxOverlay::Construct::__anon3d0c96160202

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Private/ModelingWidgets/SDraggableBox.cpp, строка 28 · function

```
SDraggableBoxOverlay::Construct::__anon3d0c96160202(const FVector2D& ScreenSpacePosition)
```

Лямбда AST · строки 28–34

```
27 Захват лямбды — [this]
29 Объявляет — FVector2D BottomLeftScreenSpace(ScreenSpacePosition.X, ScreenSpacePosition.Y + DraggableBox->GetTickSpaceGeometry().GetAbsoluteSize().Y);
30 Объявляет — FVector2D BottomLeftLocal = ContainingBox->GetTickSpaceGeometry().AbsoluteToLocal(BottomLeftScreenSpace);
32 Записывает в DraggableBoxPaddingHorizontal значение BottomLeftLocal.X
33 Записывает в DraggableBoxPaddingVertical значение ContainingBox->GetTickSpaceGeometry().GetLocalSize().Y - BottomLeftLocal.Y
```

<a id="sym-261528"></a>

## SDraggableBoxOverlay::Construct::__anon3d0c96160302

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Private/ModelingWidgets/SDraggableBox.cpp, строка 39 · function

```
SDraggableBoxOverlay::Construct::__anon3d0c96160302()
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — [this]
40 Возвращает FMargin(DraggableBoxPaddingHorizontal, DraggableBoxPaddingVertical, 0, 0)
```

<a id="sym-261529"></a>

## SDraggableBoxOverlay::Construct::__anon3d0c96160402

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Private/ModelingWidgets/SDraggableBox.cpp, строка 43 · function

```
SDraggableBoxOverlay::Construct::__anon3d0c96160402(const FVector2D& ScreenSpacePosition)
```

Лямбда AST · строки 43–47

```
42 Захват лямбды — [this]
44 Объявляет — FVector2D Position = ContainingBox->GetTickSpaceGeometry().AbsoluteToLocal(ScreenSpacePosition);
45 Записывает в DraggableBoxPaddingHorizontal значение Position.X
46 Записывает в DraggableBoxPaddingVertical значение Position.Y
```

<a id="sym-261530"></a>

## SDraggableBoxOverlay::SetBoxPosition

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Private/ModelingWidgets/SDraggableBox.cpp, строка 73 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void SDraggableBoxOverlay::SetBoxPosition(float HorizontalPosition,float VerticalPosition)
```

AST · строки 73–77

```
75 Записывает в DraggableBoxPaddingHorizontal значение HorizontalPosition
76 Записывает в DraggableBoxPaddingVertical значение VerticalPosition
```

<a id="sym-261531"></a>

## SDraggableBox::Construct

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Private/ModelingWidgets/SDraggableBox.cpp, строка 81 · function

```
void SDraggableBox::Construct(const FArguments & InArgs)
```

AST · строки 81–99

```
83 Записывает в OnDragComplete значение InArgs._OnDragComplete
85 Операция — ChildSlot [ SAssignNew(InnerWidget, SBackgroundBlur) .BlurStrength(2) .Padding(0.0f) .CornerRadius(FVector4(4.0f, 4.0f, 4.0f, 4.0f)) [ SNew(SBorder) .Padding(0.0f) [ InArgs._Content.Widget ] ] ]
```

<a id="sym-261532"></a>

## SDraggableBox::OnMouseButtonDown

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Private/ModelingWidgets/SDraggableBox.cpp, строка 101 · function

```
FReply SDraggableBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 101–113

```
103 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
105   Возвращает SCompoundWidget::OnMouseButtonDown(MyGeometry, MouseEvent)
110 Записывает в ScreenSpaceOffsetOfGrab значение MouseEvent.GetScreenSpacePosition() - MyGeometry.GetAbsolutePosition()
112 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-261533"></a>

## SDraggableBox::OnDragDetected

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Private/ModelingWidgets/SDraggableBox.cpp, строка 116 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FReply SDraggableBox::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 116–138

```
120 Вызывает SetVisibility(EVisibility::Collapsed)
123 Объявляет — FOnDragComplete OnUIDropped = FOnDragComplete::CreateLambda([this] (const FVector2D& ScreenSpacePosition) { OnDragComplete.ExecuteIfBound(ScreenSpacePosition); SetVisibility(EVisibility::SelfHitTestInvisible); });
128 Объявляет — TSharedRef<FDraggableBoxUIDragOperation> DragDropOperation = FDraggableBoxUIDragOperation::New( // Note that it is important to give the inner widget here, since SDraggableBox itself is invisible now InnerWidget.ToSharedRef(), ScreenSpaceOffsetOfGrab, GetDesiredSize(), OnUIDropped );
137 Возвращает FReply::Handled().BeginDragDrop(DragDropOperation)
```

<a id="sym-261534"></a>

## SDraggableBox::OnDragDetected::__anon3d0c96160502

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Private/ModelingWidgets/SDraggableBox.cpp, строка 123 · function

```
SDraggableBox::OnDragDetected::__anon3d0c96160502(const FVector2D& ScreenSpacePosition)
```

Лямбда AST · строки 123–126

```
123 Захват лямбды — [this]
124 Вызывает OnDragComplete.ExecuteIfBound(ScreenSpacePosition)
125 Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
```

<a id="sym-261535"></a>

## FDraggableBoxUIDragOperation::OnDrop

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Private/ModelingWidgets/SDraggableBox.cpp, строка 143 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FDraggableBoxUIDragOperation::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 143–153

```
145 Объявляет — FVector2D ScreenSpaceDropLocation = MouseEvent.GetScreenSpacePosition() - DecoratorOffsetFromCursor;
147 Вызывает OnDragComplete.ExecuteIfBound(ScreenSpaceDropLocation)
150 Вызывает FDragDropOperation::OnDrop(bDropWasHandled, MouseEvent)
152 Вызывает UIBeingDragged.Reset()
```

<a id="sym-261536"></a>

## FDraggableBoxUIDragOperation::OnDragged

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Private/ModelingWidgets/SDraggableBox.cpp, строка 156 · function

```
void FDraggableBoxUIDragOperation::OnDragged(const FDragDropEvent & DragDropEvent)
```

AST · строки 156–162

```
159 Объявляет — FVector2D TargetPosition = DragDropEvent.GetScreenSpacePosition() - DecoratorOffsetFromCursor;
160 Вызывает CursorDecoratorWindow->UpdateMorphTargetShape(FSlateRect(TargetPosition.X, TargetPosition.Y, TargetPosition.X + LastContentSize.X, TargetPosition.Y + LastContentSize.Y))
161 Вызывает CursorDecoratorWindow->MoveWindowTo(TargetPosition)
```

<a id="sym-261537"></a>

## FDraggableBoxUIDragOperation::New

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Private/ModelingWidgets/SDraggableBox.cpp, строка 165 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedRef<FDraggableBoxUIDragOperation> FDraggableBoxUIDragOperation::New(const TSharedRef<SWidget> & InUIToBeDragged,const FVector2D InDecoratorOffset,const FVector2D & OwnerAreaSize,SDraggableBox::FOnDragComplete & OnDragComplete)
```

AST · строки 165–170

```
168 Объявляет — const TSharedRef<FDraggableBoxUIDragOperation> Operation = MakeShareable(new FDraggableBoxUIDragOperation(InUIToBeDragged, InDecoratorOffset, OwnerAreaSize, OnDragComplete));
169 Возвращает Operation
```

<a id="sym-261538"></a>

## FDraggableBoxUIDragOperation::FDraggableBoxUIDragOperation

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Private/ModelingWidgets/SDraggableBox.cpp, строка 174 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FDraggableBoxUIDragOperation::FDraggableBoxUIDragOperation(const TSharedRef<class SWidget> & InUIToBeDragged,const FVector2D InDecoratorOffset,const FVector2D & OwnerAreaSize,SDraggableBox::FOnDragComplete & InOnDragComplete)
```

AST · строки 174–191

```
176 Инициализирует — : UIBeingDragged(InUIToBeDragged) , DecoratorOffsetFromCursor(InDecoratorOffset) , LastContentSize(OwnerAreaSize) , OnDragComplete(InOnDragComplete)
183 Объявляет — const bool bShowImmediately = true;
184 Записывает в CursorDecoratorWindow значение FSlateApplication::Get().AddWindow(SWindow::MakeStyledCursorDecorator(FAppStyle::Get().GetWidgetStyle<FWindowStyle>("InViewportDecoratorWindow")), bShowImmediately)
185 Вызывает CursorDecoratorWindow->SetOpacity(0.45f)
186 Вызывает CursorDecoratorWindow->SetContent ( InUIToBeDragged )
```

<a id="sym-261539"></a>

## FModelingUIModule::StartupModule

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Public/ModelingUIModule.h, строка 13 · prototype

```
void FModelingUIModule::StartupModule()
```

[Разбор связанной реализации](symbols-0262.md#sym-261523)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-261540"></a>

## FModelingUIModule::ShutdownModule

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Public/ModelingUIModule.h, строка 14 · prototype

```
void FModelingUIModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0262.md#sym-261524)

<a id="sym-261541"></a>

## SDraggableBoxOverlay::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Public/ModelingWidgets/SDraggableBox.h, строка 18 · function

```
SDraggableBoxOverlay::SLATE_BEGIN_ARGS(SDraggableBoxOverlay)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-261542"></a>

## SDraggableBoxOverlay::SLATE_ARGUMENT

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Public/ModelingWidgets/SDraggableBox.h, строка 25 · prototype

```
SDraggableBoxOverlay::SLATE_ARGUMENT(bool,bPositionRelativeToBottom)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
When true, the positioning of the box is relative to the bottom of the widget rather than the top,
so the VerticalPosition in SetBoxPosition is interpreted as distance from the bottom of the
containing widget. The choice here depends on how your widget is generally positioned, for instance
if it is near the bottom, you want this to be true so that making the window smaller does not
immediately clip your box.
```

<a id="sym-261543"></a>

## SDraggableBoxOverlay::SetBoxPosition

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Public/ModelingWidgets/SDraggableBox.h, строка 36 · prototype

```
void SDraggableBoxOverlay::SetBoxPosition(float HorizontalPosition,float VerticalPosition)
```

[Разбор связанной реализации](symbols-0262.md#sym-261530)

Комментарий исходника

```
Sets the box position in the overlay. Horizontal position is distance from left, and vertical position
is distance from bottom or from top depending on whether bPositionRelativeToBottom == true.
```

<a id="sym-261544"></a>

## SDraggableBox::DECLARE_DELEGATE_OneParam

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Public/ModelingWidgets/SDraggableBox.h, строка 59 · prototype

```
SDraggableBox::DECLARE_DELEGATE_OneParam(FOnDragComplete,const FVector2D &)
```

Явное объявление · строки 59–59

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDragComplete,const FVector2D &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-261545"></a>

## SDraggableBox::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Public/ModelingWidgets/SDraggableBox.h, строка 61 · function

```
SDraggableBox::SLATE_BEGIN_ARGS(SDraggableBox)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-261546"></a>

## SDraggableBox::SLATE_EVENT

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Public/ModelingWidgets/SDraggableBox.h, строка 62 · prototype

```
SDraggableBox::SLATE_EVENT(FOnDragComplete,OnDragComplete)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-261547"></a>

## SDraggableBox::OnMouseButtonDown

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Public/ModelingWidgets/SDraggableBox.h, строка 69 · prototype

```
FReply SDraggableBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0262.md#sym-261532)

Комментарий исходника

```
SWidget overrides necessary for box to be draggable
```

<a id="sym-261548"></a>

## SDraggableBox::OnDragDetected

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Public/ModelingWidgets/SDraggableBox.h, строка 70 · prototype

```
FReply SDraggableBox::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0262.md#sym-261533)

<a id="sym-261549"></a>

## FDraggableBoxUIDragOperation::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Public/ModelingWidgets/SDraggableBox.h, строка 92 · prototype

```
FDraggableBoxUIDragOperation::DRAG_DROP_OPERATOR_TYPE(FDraggableBoxUIDragOperation,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-261550"></a>

## FDraggableBoxUIDragOperation::OnDragged

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Public/ModelingWidgets/SDraggableBox.h, строка 96 · prototype

```
void FDraggableBoxUIDragOperation::OnDragged(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0262.md#sym-261536)

<a id="sym-261551"></a>

## FDraggableBoxUIDragOperation::New

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Public/ModelingWidgets/SDraggableBox.h, строка 109 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedRef<FDraggableBoxUIDragOperation> FDraggableBoxUIDragOperation::New(const TSharedRef<class SWidget> & InUIToBeDragged,const FVector2D InDecoratorOffset,const FVector2D & OwnerAreaSize,SDraggableBox::FOnDragComplete & OnDragComplete)
```

[Разбор связанной реализации](symbols-0262.md#sym-261537)

<a id="sym-261552"></a>

## FDraggableBoxUIDragOperation::~FDraggableBoxUIDragOperation

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Public/ModelingWidgets/SDraggableBox.h, строка 114 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FDraggableBoxUIDragOperation::~FDraggableBoxUIDragOperation()
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-261553"></a>

## FDraggableBoxUIDragOperation::FDraggableBoxUIDragOperation

Plugins/Experimental/MeshModelingToolsetExp/Source/ModelingUI/Public/ModelingWidgets/SDraggableBox.h, строка 121 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDraggableBoxUIDragOperation::FDraggableBoxUIDragOperation(const TSharedRef<class SWidget> & InUIToBeDragged,const FVector2D InDecoratorOffsetFromCursor,const FVector2D & OwnerAreaSize,SDraggableBox::FOnDragComplete & OnDragCompletee)
```

[Разбор связанной реализации](symbols-0262.md#sym-261538)

<a id="sym-261554"></a>

## UE::MeshPartition::AMeshPartition::AMeshPartition

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartition.cpp, строка 13 · function

```
UE::MeshPartition::AMeshPartition::AMeshPartition()
```

AST · строки 13–32

```
14 Инициализирует — : MegaMeshComponent(nullptr)
16 Записывает в PrimaryActorTick.bCanEverTick значение false
18 Ветка препроцессора — #if WITH_EDITOR
20   Вызывает SetIsSpatiallyLoaded(false)
23 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("SceneComponent"))
24 Вызывает RootComponent->SetMobility(EComponentMobility::Static)
26 Ветка препроцессора — #if WITH_EDITORONLY_DATA
27   Записывает в TransientSectionAttachAnchor значение CreateDefaultSubobject<USceneComponent>(TEXT("TransientSectionAttachAnchor"))
28   Вызывает TransientSectionAttachAnchor->SetFlags(RF_Transient)
29   Вызывает TransientSectionAttachAnchor->SetMobility(EComponentMobility::Static)
30   Вызывает TransientSectionAttachAnchor->SetupAttachment(RootComponent)
```

<a id="sym-261555"></a>

## UE::MeshPartition::AMeshPartition::PostEditChangeProperty

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartition.cpp, строка 35 · function

```
void UE::MeshPartition::AMeshPartition::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 35–48

```
37 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
39 Если (MegaMeshComponent == nullptr)
41   Завершает вызов без значения
44 Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(AMeshPartition, MegaMeshDefinition))
46   Вызывает MegaMeshComponent->OnDefinitionChanged(MegaMeshDefinition)
```

<a id="sym-261556"></a>

## UE::MeshPartition::AMeshPartition::PostLoad

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartition.cpp, строка 50 · function

```
void UE::MeshPartition::AMeshPartition::PostLoad()
```

AST · строки 50–54

```
52 Вызывает Super::PostLoad()
53 Вызывает RootComponent->SetMobility(EComponentMobility::Static)
```

<a id="sym-261557"></a>

## UE::MeshPartition::AMeshPartition::PostActorCreated

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartition.cpp, строка 56 · function

```
void UE::MeshPartition::AMeshPartition::PostActorCreated()
```

AST · строки 56–60

```
58 Вызывает Super::PostActorCreated()
59 Вызывает InitializeDefinition()
```

<a id="sym-261558"></a>

## UE::MeshPartition::AMeshPartition::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartition.cpp, строка 62 · function

```
void UE::MeshPartition::AMeshPartition::GatherDependencies(MeshPartition::IDependencyInterface & InDependencies) const
```

AST · строки 62–65

```
64 Обновляет InDependencies операцией += с GetActorTransform()
```

<a id="sym-261559"></a>

## UE::MeshPartition::AMeshPartition::PostRegisterAllComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartition.cpp, строка 69 · function

```
void UE::MeshPartition::AMeshPartition::PostRegisterAllComponents()
```

AST · строки 69–77

```
71 Вызывает Super::PostRegisterAllComponents()
73 Если (MegaMeshComponent != nullptr)
75   Вызывает MegaMeshComponent->PostRegisterMegaMeshComponents()
```

<a id="sym-261560"></a>

## UE::MeshPartition::AMeshPartition::PostUnregisterAllComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartition.cpp, строка 79 · function

```
void UE::MeshPartition::AMeshPartition::PostUnregisterAllComponents()
```

AST · строки 79–87

```
81 Если (MegaMeshComponent != nullptr)
83   Вызывает MegaMeshComponent->PostUnregisterMegaMeshComponents()
86 Вызывает Super::PostUnregisterAllComponents()
```

<a id="sym-261561"></a>

## UE::MeshPartition::AMeshPartition::SetMeshPartitionComponent

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartition.cpp, строка 89 · function

```
void UE::MeshPartition::AMeshPartition::SetMeshPartitionComponent(UMeshPartitionComponent * InMeshPartitionComponent)
```

AST · строки 89–104

```
91 Записывает в MegaMeshComponent значение InMeshPartitionComponent
93 Если (MegaMeshComponent != nullptr)
95   Если (!InMeshPartitionComponent->IsRegistered())
97     Вызывает InMeshPartitionComponent->RegisterComponent()
102   Вызывает InMeshPartitionComponent->PostRegisterMegaMeshComponents()
```

<a id="sym-261562"></a>

## UE::MeshPartition::AMeshPartition::SetMeshPartitionDefinition

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartition.cpp, строка 106 · function

```
void UE::MeshPartition::AMeshPartition::SetMeshPartitionDefinition(UMeshPartitionDefinition * InMeshPartitionDefinition)
```

AST · строки 106–114

```
108 Записывает в MegaMeshDefinition значение InMeshPartitionDefinition
110 Если (MegaMeshComponent != nullptr)
112   Вызывает MegaMeshComponent->OnDefinitionChanged(MegaMeshDefinition)
```

<a id="sym-261563"></a>

## UE::MeshPartition::AMeshPartition::WorldToLocal

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartition.cpp, строка 116 · function

```
FBox UE::MeshPartition::AMeshPartition::WorldToLocal(const FBox & InWorldBounds) const
```

AST · строки 116–119

```
118 Возвращает InWorldBounds.InverseTransformBy(GetActorTransform())
```

<a id="sym-261564"></a>

## UE::MeshPartition::AMeshPartition::LocalToWorld

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartition.cpp, строка 121 · function

```
FBox UE::MeshPartition::AMeshPartition::LocalToWorld(const FBox & InLocalBounds) const
```

AST · строки 121–124

```
123 Возвращает InLocalBounds.TransformBy(GetActorTransform())
```

<a id="sym-261565"></a>

## UE::MeshPartition::AMeshPartition::InitializeDefinition

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartition.cpp, строка 126 · function

```
void UE::MeshPartition::AMeshPartition::InitializeDefinition()
```

AST · строки 126–143

```
128 Если (MegaMeshDefinition == nullptr)
130   Объявляет — const MeshPartition::USettings* Settings = GetDefault<MeshPartition::USettings>();
132   Если (Settings != nullptr)
134     Объявляет — TSoftObjectPtr<MeshPartition::UMeshPartitionDefinition> DefaultDefinition = Settings->GetDefaultDefinition();
136     Если (!DefaultDefinition.IsNull())
138       Вызывает SetMeshPartitionDefinition(DefaultDefinition.LoadSynchronous())
139       Вызывает Modify()
```

<a id="sym-261566"></a>

## UE::MeshPartition::Utils::ActorDesc::GetPropertyInt32

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionActorDescUtils.cpp, строка 9 · function

```
int32 UE::MeshPartition::Utils::ActorDesc::GetPropertyInt32(FPropertyPairsMap & PropertyPairsMap,const FName PropertyName,int32 DefaultValue)
```

AST · строки 9–19

```
11 Объявляет — FName PropertyValue;
12 Вызывает PropertyPairsMap.GetProperty(PropertyName, &PropertyValue)
13 Если (!PropertyValue.IsNone())
15   Объявляет — int32 PropertyNumber = FCString::Atoi(*PropertyValue.ToString());
16   Возвращает PropertyNumber
18 Возвращает DefaultValue
```

<a id="sym-261567"></a>

## UE::MeshPartition::Utils::ActorDesc::GetPropertyInt32

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionActorDescUtils.cpp, строка 21 · function

```
int32 UE::MeshPartition::Utils::ActorDesc::GetPropertyInt32(const FWorldPartitionActorDescInstance & InActorDescInstance,const FName PropertyName,int32 DefaultValue)
```

AST · строки 21–31

```
23 Объявляет — FName PropertyValue;
24 Вызывает InActorDescInstance.GetProperty(PropertyName, &PropertyValue)
25 Если (!PropertyValue.IsNone())
27   Объявляет — int32 PropertyNumber = FCString::Atoi(*PropertyValue.ToString());
28   Возвращает PropertyNumber
30 Возвращает DefaultValue
```

<a id="sym-261568"></a>

## UE::MeshPartition::Utils::ActorDesc::SetPropertyInt32

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionActorDescUtils.cpp, строка 33 · function

```
void UE::MeshPartition::Utils::ActorDesc::SetPropertyInt32(FPropertyPairsMap & PropertyPairsMap,const FName PropertyName,int32 NewValue)
```

AST · строки 33–37

```
35 Объявляет — FString PropertyValue = FString::Printf(TEXT("%d"), NewValue);
36 Вызывает PropertyPairsMap.AddProperty(PropertyName, FName(PropertyValue))
```

<a id="sym-261569"></a>

## UE::MeshPartition::Utils::ActorDesc::IncrementPropertyInt32

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionActorDescUtils.cpp, строка 39 · function

```
int32 UE::MeshPartition::Utils::ActorDesc::IncrementPropertyInt32(FPropertyPairsMap & PropertyPairsMap,const FName PropertyName)
```

AST · строки 39–44

```
41 Объявляет — int32 Count = GetPropertyInt32(PropertyPairsMap, PropertyName, 0);
42 Вызывает SetPropertyInt32(PropertyPairsMap, PropertyName, Count + 1)
43 Возвращает Count + 1
```

<a id="sym-261570"></a>

## UE::MeshPartition::Utils::ActorDesc::SetPropertyGUID

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionActorDescUtils.cpp, строка 46 · function

```
void UE::MeshPartition::Utils::ActorDesc::SetPropertyGUID(FPropertyPairsMap & PropertyPairsMap,const FName PropertyName,const FGuid & NewValue)
```

AST · строки 46–50

```
48 Объявляет — FString PropertyValue = NewValue.ToString();
49 Вызывает PropertyPairsMap.AddProperty(PropertyName, FName(PropertyValue))
```

<a id="sym-261571"></a>

## UE::MeshPartition::__anonb9ef449a0111::SetChannelTableOnPrimitiveComponent

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionChannel.cpp, строка 12 · function

```
void UE::MeshPartition::__anonb9ef449a0111::SetChannelTableOnPrimitiveComponent(UPrimitiveComponent * InPrimitiveComponent,TConstArrayView<uint8> InChannelTable)
```

AST · строки 12–75

```
26 Объявляет — TArray<uint32> PackedChannelTable;
27 Вызывает PackedChannelTable.Init(-1, FChannelPacking::TableNumWords)
29 Выбор ветви — switch (FChannelPacking::SlotNumBits)
31   Ветка 8
34     Объявляет — uint64 ChannelTableSize = FMath::Min((uint64)InChannelTable.Num(), (uint64) FChannelPacking::TableNumWords * sizeof(uint32));
35     Вызывает FMemory::Memcpy((void*)PackedChannelTable.GetData(), InChannelTable.GetData(), ChannelTableSize)
37     Выходит из ближайшего цикла или switch — break;
38   Ветка 7
39   Ветка 6
40   Ветка 5
41   Ветка 4
42   Ветка 3
43   Ветка 2
44   Ветка 1
46     Объявляет — uint32 SlotBitsMask = (1 << FChannelPacking::SlotNumBits) - 1;
47     Объявляет — int32 SourceSlotId = 0;
48     Цикл — for (uint32 WordId = 0; (WordId < FChannelPacking::TableNumWords) && (SourceSlotId < InChannelTable.Num()); ++WordId)
51       Объявляет — uint32 DestWord = 0xFFFFFFFF;
53       Цикл — for (uint32 SlotId = 0; (SlotId < FChannelPacking::WordNumSlots) && (SourceSlotId < InChannelTable.Num()); ++SlotId)
56         Обновляет DestWord операцией &= с ~((0xFF & SlotBitsMask) << (SlotId * FChannelPacking::SlotNumBits))
58         Обновляет DestWord операцией |= с (InChannelTable[SourceSlotId] & SlotBitsMask) << (SlotId * FChannelPacking::SlotNumBits)
61         Операция — ++SourceSlotId
65       Записывает в PackedChannelTable[WordId] значение DestWord
68     Выходит из ближайшего цикла или switch — break;
69   Ветка default
71     Выходит из ближайшего цикла или switch — break;
74 Вызывает InPrimitiveComponent->SetDefaultCustomPrimitiveDataFloatArray(UE::MeshPartition::PrimitiveDataIndex, MakeConstArrayView((float*)PackedChannelTable.GetData(), PackedChannelTable.Num()))
```

<a id="sym-261572"></a>

## UE::MeshPartition::FChannelMap::GetChannels

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionChannel.cpp, строка 78 · function

```
TArray<FName> UE::MeshPartition::FChannelMap::GetChannels() const
```

AST · строки 78–86

```
80 Объявляет — TArray<FName> Channels;
81 Перебор — for (const MeshPartition::FChannelDesc& Channel : ChannelDescs)
83   Вызывает Channels.Add(Channel.Name)
85 Возвращает Channels
```

<a id="sym-261573"></a>

## UE::MeshPartition::FChannelMap::FindChannel

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionChannel.cpp, строка 88 · function

```
int32 UE::MeshPartition::FChannelMap::FindChannel(FName InChannelName) const
```

Возвращает результат ChannelDescs.IndexOfByKey с аргументами InChannelName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает ChannelDescs.IndexOfByKey(InChannelName)
```

<a id="sym-261574"></a>

## UE::MeshPartition::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionChannel.cpp, строка 93 · function

```
void UE::MeshPartition::operator +=(MeshPartition::IDependencyInterface & Dependencies,const MeshPartition::FChannelMap & ChannelMap)
```

AST · строки 93–99

```
95 Перебор — for (const MeshPartition::FChannelDesc& Channel : ChannelMap.GetChannelDescs())
97   Обновляет Dependencies операцией += с Channel.Name
```

<a id="sym-261575"></a>

## UE::MeshPartition::FNameWrapper::SerializeFromMismatchedTag

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionChannel.cpp, строка 101 · function

```
bool UE::MeshPartition::FNameWrapper::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 101–110

```
103 Если (Tag.Type == NAME_NameProperty)
105   Операция — Slot << Name
106   Возвращает true
109 Возвращает false
```

<a id="sym-261576"></a>

## UE::MeshPartition::FChannelPacking::SetCustomPrimitiveData

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionChannel.cpp, строка 112 · function

```
void UE::MeshPartition::FChannelPacking::SetCustomPrimitiveData(UPrimitiveComponent * InPrimitiveComponent,TConstArrayView<uint8> InChannelTable,const FVector2f & InChannelTexcoordDesc)
```

AST · строки 112–121

```
114 Если (InPrimitiveComponent)
116   Вызывает SetChannelTableOnPrimitiveComponent(InPrimitiveComponent, InChannelTable)
118   Объявляет — const int32 DataIndex = UE::MeshPartition::PrimitiveDataIndex + 4;
119   Вызывает InPrimitiveComponent->SetDefaultCustomPrimitiveDataVector2f(DataIndex, InChannelTexcoordDesc)
```

<a id="sym-261577"></a>

## UE::MeshPartition::FMeshPartitionCollisionData::FMeshPartitionCollisionData

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 41 · function

```
UE::MeshPartition::FMeshPartitionCollisionData::FMeshPartitionCollisionData()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-261578"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::UMeshPartitionCollisionComponent

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 45 · function

```
UE::MeshPartition::UMeshPartitionCollisionComponent::UMeshPartitionCollisionComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 45–59

```
46 Инициализирует — : Super(ObjectInitializer)
48 Ветка препроцессора — #if WITH_EDITORONLY_DATA
49   Записывает в CollisionData значение MakeShared<FMeshPartitionCollisionData>()
52 Записывает в bHiddenInGame значение true
53 Записывает в bCastDynamicShadow значение false
54 Записывает в bExcludeFromLightAttachmentGroup значение true
56 Вызывает SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
58 Вызывает MarkRenderStateDirty()
```

<a id="sym-261579"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::CalcBounds

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 61 · function

```
FBoxSphereBounds UE::MeshPartition::UMeshPartitionCollisionComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 61–72

```
63 Если (!LocalBounds.IsValid)
68   Объявляет — constexpr double Extent = (double)(KINDA_SMALL_NUMBER + SMALL_NUMBER);
69   Возвращает FBoxSphereBounds(FBox(FVector(-Extent), FVector(Extent)))
71 Возвращает FBoxSphereBounds(LocalBounds.TransformBy(LocalToWorld))
```

<a id="sym-261580"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::OnRegister

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 74 · function

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::OnRegister()
```

Передаёт управление Super::OnRegister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает Super::OnRegister()
```

<a id="sym-261581"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::OnUnregister

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 79 · function

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::OnUnregister()
```

AST · строки 79–85

```
81 Вызывает Super::OnUnregister()
82 Ветка препроцессора — #if WITH_EDITORONLY_DATA
83   Вызывает AbortPendingPhysicsCook()
```

<a id="sym-261582"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::RebuildIfNeeded

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 88 · function

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::RebuildIfNeeded(bool bAllowAsyncBuild)
```

AST · строки 88–94

```
90 Если (bNeedsRebuild)
92   Вызывает RebuildPhysicsData(bAllowAsyncBuild)
```

<a id="sym-261583"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::UpdateLocalBounds

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 96 · function

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::UpdateLocalBounds()
```

AST · строки 96–106

```
98 Вызывает LocalBounds.Init()
99 Если (const FTriMeshCollisionData* Mesh = GetCollisionMesh())
101   Перебор — for (FVector3f Vertex : Mesh->Vertices)
103     Обновляет LocalBounds операцией += с (FVector3d)Vertex
```

<a id="sym-261584"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::SetCollisionData

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 108 · function

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::SetCollisionData(TSharedPtr<FMeshPartitionCollisionData> InCollisionData,FName CollisionProfileName,bool bRebuild)
```

AST · строки 108–141

```
110 Записывает в CollisionData значение InCollisionData
111 Записывает в bNeedsRebuild значение true
113 Вызывает UpdateLocalBounds()
114 Вызывает UpdateBounds()
116 Если (bRebuild)
118   Объявляет — double Time = 0.0;
119   Объявляет — FDurationTimer Timer(Time);
120   Вызывает Timer.Start()
122   Вызывает RebuildPhysicsData()
124   Вызывает Timer.Stop()
125   Вызывает UE_LOGF(LogMegaMesh, Verbose, "UMeshPartitionCollisionComponent::SetMeshCollision created physics state in %.2f seconds", Time)
128 Если (CollisionData.IsValid())
131   Если (CollisionProfileName != BodyInstance.GetCollisionProfileName())
133     Объявляет — ECollisionEnabled::Type OldCollisionEnabled = BodyInstance.GetCollisionEnabled();
134     Вызывает BodyInstance.SetCollisionProfileName(CollisionProfileName)
136     Объявляет — ECollisionEnabled::Type NewCollisionEnabled = BodyInstance.GetCollisionEnabled();
138     Вызывает OnComponentCollisionSettingsChanged(true)
```

<a id="sym-261585"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::RebuildPhysicalMaterialData

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 143 · function

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::RebuildPhysicalMaterialData()
```

AST · строки 143–167

```
145 Вызывает PhysicsOnlyMaterials.Reset()
146 Если (!CollisionData)
148   Завершает вызов без значения
151 Цикл — for (int32 Idx = 0; Idx < CollisionData->PhysicalMaterials.Num(); ++Idx)
155   Объявляет — UMaterialInstanceDynamic* MID = UMaterialInstanceDynamic::Create(nullptr, this);
156   Записывает в MID->PhysMaterial значение CollisionData->PhysicalMaterials[Idx]
157   Записывает в MID->bOverridePhysMaterial значение true
158   Вызывает PhysicsOnlyMaterials.Add(MID)
162 Объявляет — FBodyInstance* BodyInst = GetBodyInstance();
163 Если (BodyInst && BodyInst->IsValidBodyInstance())
165   Вызывает BodyInst->UpdatePhysicalMaterials()
```

<a id="sym-261586"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::RebuildPhysicsData

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 169 · function

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::RebuildPhysicsData(bool bAllowAsyncBuild)
```

AST · строки 169–195

```
171 Записывает в bNeedsRebuild значение false
173 Вызывает MarkRenderStateDirty()
174 Вызывает RebuildPhysicalMaterialData()
176 Если (AsyncBodySetup)
178   Вызывает AsyncBodySetup->AbortPhysicsMeshAsyncCreation()
179   Записывает в AsyncBodySetup значение nullptr
182 Если (!bAllowAsyncBuild || !CVarMeshPartitionAsyncPhysics.GetValueOnGameThread() || !CollisionData.IsValid() || !CollisionData->Mesh.IsSet() || CollisionData->Mesh->Indices.IsEmpty())
185   Записывает в MeshBodySetup значение nullptr
187   Вызывает RecreatePhysicsState()
188   Завершает вызов без значения
191 Записывает в AsyncBodySetup значение CreateBodySetupHelper()
192 Вызывает UE_LOGF(LogMegaMesh, Verbose, "UMeshPartitionCollisionComponent::RebuildPhysicsData enqueuing async physics generation.  guid=%ls", *AsyncBodySetup->BodySetupGuid.ToString())
194 Вызывает AsyncBodySetup->CreatePhysicsMeshesAsync(FOnAsyncPhysicsCookFinished::CreateUObject(this, &UMeshPartitionCollisionComponent::FinishPhysicsAsyncCook, AsyncBodySetup.Get()))
```

<a id="sym-261587"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::FinishPhysicsAsyncCook

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 197 · function

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::FinishPhysicsAsyncCook(bool bSuccess,UBodySetup * FinishedBodySetup)
```

AST · строки 197–214

```
199 Если (FinishedBodySetup != AsyncBodySetup)
201   Вызывает UE_LOGF(LogMegaMesh, Display, "UMeshPartitionCollisionComponent::FinishPhysicsAsyncCook discarding cancelled UBodySetup generation.  guid=%ls", *FinishedBodySetup->BodySetupGuid.ToString())
202   Завершает вызов без значения
209 Вызывает UE_LOGF(LogMegaMesh, Verbose, "UMeshPartitionCollisionComponent::FinishPhysicsAsyncCook applying new UBodySetup.  guid=%ls", *FinishedBodySetup->BodySetupGuid.ToString())
210 Записывает в MeshBodySetup значение FinishedBodySetup
211 Записывает в AsyncBodySetup значение nullptr
213 Вызывает RecreatePhysicsState()
```

<a id="sym-261588"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::AbortPendingPhysicsCook

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 216 · function

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::AbortPendingPhysicsCook()
```

AST · строки 216–224

```
218 Если (AsyncBodySetup)
220   Вызывает UE_LOGF(LogMegaMesh, Display, "UMeshPartitionCollisionComponent::AbortPendingPhysicsCook aborting stale UBodySetup generation.  guid=%ls", *AsyncBodySetup->BodySetupGuid.ToString())
221   Вызывает AsyncBodySetup->AbortPhysicsMeshAsyncCreation()
222   Записывает в AsyncBodySetup значение nullptr
```

<a id="sym-261589"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::CreateBodySetupHelper

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 226 · function

```
UBodySetup * UE::MeshPartition::UMeshPartitionCollisionComponent::CreateBodySetupHelper()
```

AST · строки 226–241

```
228 Объявляет — UBodySetup* NewBodySetup = NewObject<UBodySetup>(this, NAME_None, RF_NoFlags);
229 Записывает в NewBodySetup->BodySetupGuid значение FGuid::NewGuid()
231 Записывает в NewBodySetup->bGenerateMirroredCollision значение false
232 Записывает в NewBodySetup->bDoubleSidedGeometry значение true
233 Записывает в NewBodySetup->CollisionTraceFlag значение CTF_UseComplexAsSimple
235 Вызывает NewBodySetup->DefaultInstance.SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
236 Записывает в NewBodySetup->bSupportUVsAndFaceRemap значение false
237 Записывает в NewBodySetup->bSupportFaceRemapOnMeshBVH значение false
238 Записывает в NewBodySetup->bSupportVertexRemap значение false
240 Возвращает NewBodySetup
```

<a id="sym-261590"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::GetBodySetup

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 244 · function

```
UBodySetup * UE::MeshPartition::UMeshPartitionCollisionComponent::GetBodySetup()
```

AST · строки 244–254

```
246 Ветка препроцессора — #if WITH_EDITORONLY_DATA
247   Если (!MeshBodySetup)
249     Записывает в MeshBodySetup значение CreateBodySetupHelper()
253 Возвращает MeshBodySetup
```

<a id="sym-261591"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::GetPhysicsTriMeshData

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 256 · function

```
bool UE::MeshPartition::UMeshPartitionCollisionComponent::GetPhysicsTriMeshData(struct FTriMeshCollisionData * OutMeshCollisionData,bool InUseAllTriData)
```

AST · строки 256–271

```
258 Ветка препроцессора — #if WITH_EDITORONLY_DATA
259   Если (const FTriMeshCollisionData* Mesh = GetCollisionMesh())
261     Если (ensure(OutMeshCollisionData))
263       Записывает в *OutMeshCollisionData значение *Mesh
264       Возвращает true
267   Ветка препроцессора — #else
268     Вызывает UE_LOGF(LogMegaMesh, Warning, "Mesh Partition Collision Component's complex collision mesh not available at runtime.")
270 Возвращает false
```

<a id="sym-261592"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::ContainsPhysicsTriMeshData

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 273 · function

```
bool UE::MeshPartition::UMeshPartitionCollisionComponent::ContainsPhysicsTriMeshData(bool) const
```

AST · строки 273–282

```
275 Ветка препроцессора — #if WITH_EDITORONLY_DATA
276   Объявляет — const FTriMeshCollisionData* Mesh = GetCollisionMesh();
277   Возвращает Mesh && !Mesh->Indices.IsEmpty()
278   Ветка препроцессора — #else
279     Вызывает UE_LOGF(LogMegaMesh, Warning, "Mesh Partition Collision Component's complex collision mesh not available at runtime.")
280     Возвращает false
```

<a id="sym-261593"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::GetTriMeshSizeEstimates

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 284 · function

```
bool UE::MeshPartition::UMeshPartitionCollisionComponent::GetTriMeshSizeEstimates(struct FTriMeshCollisionDataEstimates & OutTriMeshEstimates,bool) const
```

AST с фрагментами · строки 284–297

```
286 Ветка препроцессора — #if WITH_EDITORONLY_DATA
287   Если (const FTriMeshCollisionData* Mesh = GetCollisionMesh())
289     Записывает в OutTriMeshEstimates.VerticeCount значение Mesh->Vertices.Num()
291   Фрагмент с неоднозначным синтаксисом — else
294 Записывает в OutTriMeshEstimates.VerticeCount значение 0
296 Возвращает true
```

<a id="sym-261594"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::GetMeshId

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 299 · function

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::GetMeshId(FString & OutMeshId)
```

AST · строки 299–302

```
300 Пустое тело функции.
```

<a id="sym-261595"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 305 · function

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::Serialize(FArchive & Ar)
```

AST · строки 305–333

```
307 Вызывает Super::Serialize(Ar)
308 Ветка препроцессора — #if WITH_EDITORONLY_DATA
309   Если (!Ar.IsFilterEditorOnly())
311     Объявляет — bool bHasCollisionData = CollisionData.IsValid();
312     Операция — Ar << bHasCollisionData
313     Если (bHasCollisionData)
315       Если (Ar.IsLoading())
317         Записывает в CollisionData значение MakeShared<FMeshPartitionCollisionData>()
320       Объявляет — bool bHasMesh = CollisionData->Mesh.IsSet();
321       Операция — Ar << bHasMesh
322       Если (bHasMesh)
324         Если (Ar.IsLoading())
326           Вызывает CollisionData->Mesh.Emplace()
328         Операция — Ar << CollisionData->Mesh.GetValue()
```

<a id="sym-261596"></a>

## UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::GetTypeHash

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 340 · function

```
SIZE_T UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::GetTypeHash() const
```

AST · строки 340–344

```
342 Объявляет — static size_t UniquePointer;
343 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-261597"></a>

## UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::FDrawMeshPartitionCollisionSceneProxy

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 346 · function

```
UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::FDrawMeshPartitionCollisionSceneProxy(const UMeshPartitionCollisionComponent * InComponent)
```

AST · строки 346–384

```
347 Инициализирует — : FPrimitiveSceneProxy(InComponent) , CollisionData(InComponent->GetMeshCollisionData()) , VertexFactory(GetScene().GetFeatureLevel(), "FDrawMeshPartitionCollisionVertexFactory")
351 Записывает в bWillEverBeLit значение false
353 Если (HasMeshDataToRender())
355   Вызывает InitMaterialDebugColors(InComponent)
357   Вызывает InitResources(*CollisionData->Mesh)
360   Вызывает ENQUEUE_RENDER_COMMAND(FDrawMeshPartitionCollisionSceneProxyInitialize)( [this](FRHICommandListImmediate& RHICmdList) { PositionVertexBuffer.InitResource(RHICmdList); StaticMeshVertexBuffer.InitResource(RHICmdList); ColorVertexBuffer.InitResource(RHICmdList); FLocalVertexFactory::FDataType Data; PositionVertexBuffer.BindPositionVertexBuffer(&VertexFactory, Data); StaticMeshVertexBuffer.BindTangentVertexBuffer(&VertexFactory, Data); StaticMeshVertexBuffer.BindPackedTexCoordVertexBuffer(&VertexFactory, Data); ColorVertexBuffer.BindColorVertexBuffer(&VertexFactory, Data); VertexFactory.SetData(RHICmdList, Data); VertexFactory.InitResource(RHICmdList); PositionVertexBuffer.InitResource(RHICmdList); StaticMeshVertexBuffer.InitResource(RHICmdList); ColorVertexBuffer.InitResource(RHICmdList); IndexBuffer.InitResource(RHICmdList); })
```

<a id="sym-261598"></a>

## UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::FDrawMeshPartitionCollisionSceneProxy::__anon0d2822a00102

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 362 · function

```
UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::FDrawMeshPartitionCollisionSceneProxy::__anon0d2822a00102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 362–382

```
361 Захват лямбды — [this]
363 Вызывает PositionVertexBuffer.InitResource(RHICmdList)
364 Вызывает StaticMeshVertexBuffer.InitResource(RHICmdList)
365 Вызывает ColorVertexBuffer.InitResource(RHICmdList)
367 Объявляет — FLocalVertexFactory::FDataType Data;
368 Вызывает PositionVertexBuffer.BindPositionVertexBuffer(&VertexFactory, Data)
369 Вызывает StaticMeshVertexBuffer.BindTangentVertexBuffer(&VertexFactory, Data)
370 Вызывает StaticMeshVertexBuffer.BindPackedTexCoordVertexBuffer(&VertexFactory, Data)
371 Вызывает ColorVertexBuffer.BindColorVertexBuffer(&VertexFactory, Data)
373 Вызывает VertexFactory.SetData(RHICmdList, Data)
375 Вызывает VertexFactory.InitResource(RHICmdList)
378 Вызывает PositionVertexBuffer.InitResource(RHICmdList)
379 Вызывает StaticMeshVertexBuffer.InitResource(RHICmdList)
380 Вызывает ColorVertexBuffer.InitResource(RHICmdList)
381 Вызывает IndexBuffer.InitResource(RHICmdList)
```

<a id="sym-261599"></a>

## UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::~FDrawMeshPartitionCollisionSceneProxy

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 386 · function

```
UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::~FDrawMeshPartitionCollisionSceneProxy()
```

AST · строки 386–393

```
388 Вызывает VertexFactory.ReleaseResource()
389 Вызывает PositionVertexBuffer.ReleaseResource()
390 Вызывает StaticMeshVertexBuffer.ReleaseResource()
391 Вызывает ColorVertexBuffer.ReleaseResource()
392 Вызывает IndexBuffer.ReleaseResource()
```

<a id="sym-261600"></a>

## UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::InitMaterialDebugColors

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 395 · function

```
void UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::InitMaterialDebugColors(const UMeshPartitionCollisionComponent * InComponent)
```

AST · строки 395–409

```
397 Вызывает PhysicsMaterialColors.Init(FColor::Black, InComponent->PhysicsOnlyMaterials.Num())
398 Цикл — for (int32 MatIdx = 0; MatIdx < InComponent->PhysicsOnlyMaterials.Num(); ++MatIdx)
400   Если (!InComponent->PhysicsOnlyMaterials[MatIdx])
402     Переходит к следующей итерации — continue;
404   Если (UPhysicalMaterial* PhysMat = InComponent->PhysicsOnlyMaterials[MatIdx]->GetPhysicalMaterial())
406     Записывает в PhysicsMaterialColors[MatIdx] значение PhysMat->DebugColor.ToFColor(/*bSRGB = */false)
```

<a id="sym-261601"></a>

## UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::InitResources

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 411 · function

```
void UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::InitResources(const FTriMeshCollisionData & CollisionMesh)
```

AST · строки 411–490

```
413 Объявляет — TArray<uint32>& Indices = IndexBuffer.Indices;
415 Объявляет — bool bPerTriColors = !CollisionMesh.MaterialIndices.IsEmpty() && PhysicsMaterialColors.Num() > 1;
417 Объявляет — Tasks::FTask BuildIndexBuffer = Tasks::Launch(TEXT("BuildIndexBuffer"), [this, &CollisionMesh, &Indices, bPerTriColors]() { Indices.SetNumUninitialized(CollisionMesh.Indices.Num() * 3); if (bPerTriColors) { ParallelFor(CollisionMesh.Indices.Num() * 3, [&Indices](int32 Idx) { Indices[Idx] = Idx; }); } else { ParallelFor(CollisionMesh.Indices.Num(), [&Indices, &CollisionMesh](int32 TID) { Indices[TID * 3 + 0] = CollisionMesh.Indices[TID].v0; Indices[TID * 3 + 1] = CollisionMesh.Indices[TID].v1; Indices[TID * 3 + 2] = CollisionMesh.Indices[TID].v2; }); } });
441 Объявляет — Tasks::FTask BuildVertexBuffers = Tasks::Launch(TEXT("BuildVertexBuffers"), [this, &CollisionMesh, bPerTriColors]() { if (bPerTriColors) { // Separate vertices per triangle, to support per-triangle colors PositionVertexBuffer.Init(CollisionMesh.Indices.Num() * 3); StaticMeshVertexBuffer.Init(CollisionMesh.Indices.Num() * 3, 1/*num texture coords; cannot be zero*/, false/*cpu access*/); ColorVertexBuffer.Init(CollisionMesh.Indices.Num() * 3); ParallelFor(CollisionMesh.Indices.Num(), [this, &CollisionMesh](int32 TID) { FTriIndices Tri = CollisionMesh.Indices[TID]; int32 Verts[3]{ Tri.v0, Tri.v1, Tri.v2 }; uint16 MatIdx = CollisionMesh.MaterialIndices.IsEmpty() ? 0 : CollisionMesh.MaterialIndices[TID]; FColor UseColor = PhysicsMaterialColors.IsValidIndex(MatIdx) ? PhysicsMaterialColors[MatIdx] : FColor::Black; for (int32 SubIdx = 0; SubIdx < 3; ++SubIdx) { int32 VID = Verts[SubIdx]; int32 OutVID = TID * 3 + SubIdx; PositionVertexBuffer.VertexPosition(OutVID) = CollisionMesh.Vertices[VID]; ColorVertexBuffer.VertexColor(OutVID) = UseColor; // Note: Dummy values currently set for tangents/UVs, since we don't need them for collision view
								StaticMeshVertexBuffer.SetVertexTangents(OutVID, FVector3f::XAxisVector, FVector3f::YAxisVector, FVector3f::ZAxisVector);
								StaticMeshVertexBuffer.SetVertexUV(OutVID, 0, FVector2f(0.f));
							}
						});
				}
				else
				{
					FColor UseColor = PhysicsMaterialColors.IsEmpty() ? FColor::Black : PhysicsMaterialColors[0];
					PositionVertexBuffer.Init(CollisionMesh.Vertices.Num());
					StaticMeshVertexBuffer.Init(CollisionMesh.Vertices.Num(), 1/*num texture coords; cannot be zero*/, false/*cpu access*/);
					ColorVertexBuffer.Init(CollisionMesh.Vertices.Num());

					ParallelFor(CollisionMesh.Vertices.Num(),
						[this, &CollisionMesh, UseColor](int32 VID)
						{
							PositionVertexBuffer.VertexPosition(VID) = CollisionMesh.Vertices[VID];
							ColorVertexBuffer.VertexColor(VID) = UseColor;
							// Note: Dummy values currently set for tangents/UVs, since we don't need them for collision view StaticMeshVertexBuffer.SetVertexTangents(VID, FVector3f::XAxisVector, FVector3f::YAxisVector, FVector3f::ZAxisVector); StaticMeshVertexBuffer.SetVertexUV(VID, 0, FVector2f(0.f)); }); } });
489 Вызывает Tasks::Wait(MakeArrayView({ BuildIndexBuffer, BuildVertexBuffers }))
```

<a id="sym-261602"></a>

## UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::InitResources::__anon0d2822a00202

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 419 · function

```
UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::InitResources::__anon0d2822a00202()
```

Лямбда AST · строки 419–439

```
418 Захват лямбды — [this, &CollisionMesh, &Indices, bPerTriColors]
420 Вызывает Indices.SetNumUninitialized(CollisionMesh.Indices.Num() * 3)
421 Если (bPerTriColors)
423   Вызывает ParallelFor(CollisionMesh.Indices.Num() * 3, [&Indices](int32 Idx) { Indices[Idx] = Idx; })
429 Иначе
431   Вызывает ParallelFor(CollisionMesh.Indices.Num(), [&Indices, &CollisionMesh](int32 TID) { Indices[TID * 3 + 0] = CollisionMesh.Indices[TID].v0; Indices[TID * 3 + 1] = CollisionMesh.Indices[TID].v1; Indices[TID * 3 + 2] = CollisionMesh.Indices[TID].v2; })
```

<a id="sym-261603"></a>

## UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::InitResources::__anon0d2822a00202::__anon0d2822a00302

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 425 · function

```
UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::InitResources::__anon0d2822a00202::__anon0d2822a00302(int32 Idx)
```

Лямбда AST · строки 425–427

```
424 Захват лямбды — [&Indices]
426 Записывает в Indices[Idx] значение Idx
```

<a id="sym-261604"></a>

## UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::InitResources::__anon0d2822a00202::__anon0d2822a00402

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 433 · function

```
UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::InitResources::__anon0d2822a00202::__anon0d2822a00402(int32 TID)
```

Лямбда AST · строки 433–437

```
432 Захват лямбды — [&Indices, &CollisionMesh]
434 Записывает в Indices[TID * 3 + 0] значение CollisionMesh.Indices[TID].v0
435 Записывает в Indices[TID * 3 + 1] значение CollisionMesh.Indices[TID].v1
436 Записывает в Indices[TID * 3 + 2] значение CollisionMesh.Indices[TID].v2
```

<a id="sym-261605"></a>

## UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::InitResources::__anon0d2822a00502

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 443 · function

```
UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::InitResources::__anon0d2822a00502()
```

Лямбда AST · строки 443–487

```
442 Захват лямбды — [this, &CollisionMesh, bPerTriColors]
444 Если (bPerTriColors)
447   Вызывает PositionVertexBuffer.Init(CollisionMesh.Indices.Num() * 3)
448   Вызывает StaticMeshVertexBuffer.Init(CollisionMesh.Indices.Num() * 3, 1/*num texture coords; cannot be zero*/, false/*cpu access*/)
449   Вызывает ColorVertexBuffer.Init(CollisionMesh.Indices.Num() * 3)
451   Вызывает ParallelFor(CollisionMesh.Indices.Num(), [this, &CollisionMesh](int32 TID) { FTriIndices Tri = CollisionMesh.Indices[TID]; int32 Verts[3]{ Tri.v0, Tri.v1, Tri.v2 }; uint16 MatIdx = CollisionMesh.MaterialIndices.IsEmpty() ? 0 : CollisionMesh.MaterialIndices[TID]; FColor UseColor = PhysicsMaterialColors.IsValidIndex(MatIdx) ? PhysicsMaterialColors[MatIdx] : FColor::Black; for (int32 SubIdx = 0; SubIdx < 3; ++SubIdx) { int32 VID = Verts[SubIdx]; int32 OutVID = TID * 3 + SubIdx; PositionVertexBuffer.VertexPosition(OutVID) = CollisionMesh.Vertices[VID]; ColorVertexBuffer.VertexColor(OutVID) = UseColor; // Note: Dummy values currently set for tangents/UVs, since we don't need them for collision view StaticMeshVertexBuffer.SetVertexTangents(OutVID, FVector3f::XAxisVector, FVector3f::YAxisVector, FVector3f::ZAxisVector); StaticMeshVertexBuffer.SetVertexUV(OutVID, 0, FVector2f(0.f)); } })
470 Иначе
472   Объявляет — FColor UseColor = PhysicsMaterialColors.IsEmpty() ? FColor::Black : PhysicsMaterialColors[0];
473   Вызывает PositionVertexBuffer.Init(CollisionMesh.Vertices.Num())
474   Вызывает StaticMeshVertexBuffer.Init(CollisionMesh.Vertices.Num(), 1/*num texture coords; cannot be zero*/, false/*cpu access*/)
475   Вызывает ColorVertexBuffer.Init(CollisionMesh.Vertices.Num())
477   Вызывает ParallelFor(CollisionMesh.Vertices.Num(), [this, &CollisionMesh, UseColor](int32 VID) { PositionVertexBuffer.VertexPosition(VID) = CollisionMesh.Vertices[VID]; ColorVertexBuffer.VertexColor(VID) = UseColor; // Note: Dummy values currently set for tangents/UVs, since we don't need them for collision view StaticMeshVertexBuffer.SetVertexTangents(VID, FVector3f::XAxisVector, FVector3f::YAxisVector, FVector3f::ZAxisVector); StaticMeshVertexBuffer.SetVertexUV(VID, 0, FVector2f(0.f)); })
```

<a id="sym-261606"></a>

## UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::InitResources::__anon0d2822a00502::__anon0d2822a00602

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 453 · function

```
UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::InitResources::__anon0d2822a00502::__anon0d2822a00602(int32 TID)
```

Лямбда AST · строки 453–468

```
452 Захват лямбды — [this, &CollisionMesh]
454 Объявляет — FTriIndices Tri = CollisionMesh.Indices[TID];
455 Объявляет — int32 Verts[3]{ Tri.v0, Tri.v1, Tri.v2 };
456 Объявляет — uint16 MatIdx = CollisionMesh.MaterialIndices.IsEmpty() ? 0 : CollisionMesh.MaterialIndices[TID];
457 Объявляет — FColor UseColor = PhysicsMaterialColors.IsValidIndex(MatIdx) ? PhysicsMaterialColors[MatIdx] : FColor::Black;
458 Цикл — for (int32 SubIdx = 0; SubIdx < 3; ++SubIdx)
460   Объявляет — int32 VID = Verts[SubIdx];
461   Объявляет — int32 OutVID = TID * 3 + SubIdx;
462   Записывает в PositionVertexBuffer.VertexPosition(OutVID) значение CollisionMesh.Vertices[VID]
463   Записывает в ColorVertexBuffer.VertexColor(OutVID) значение UseColor
465   Вызывает StaticMeshVertexBuffer.SetVertexTangents(OutVID, FVector3f::XAxisVector, FVector3f::YAxisVector, FVector3f::ZAxisVector)
466   Вызывает StaticMeshVertexBuffer.SetVertexUV(OutVID, 0, FVector2f(0.f))
```

<a id="sym-261607"></a>

## UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::InitResources::__anon0d2822a00502::__anon0d2822a00702

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 479 · function

```
UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::InitResources::__anon0d2822a00502::__anon0d2822a00702(int32 VID)
```

Лямбда AST · строки 479–485

```
478 Захват лямбды — [this, &CollisionMesh, UseColor]
480 Записывает в PositionVertexBuffer.VertexPosition(VID) значение CollisionMesh.Vertices[VID]
481 Записывает в ColorVertexBuffer.VertexColor(VID) значение UseColor
483 Вызывает StaticMeshVertexBuffer.SetVertexTangents(VID, FVector3f::XAxisVector, FVector3f::YAxisVector, FVector3f::ZAxisVector)
484 Вызывает StaticMeshVertexBuffer.SetVertexUV(VID, 0, FVector2f(0.f))
```

<a id="sym-261608"></a>

## UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::GetDynamicMeshElements

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 492 · function

```
void UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 492–556

```
494 Если (IndexBuffer.Indices.IsEmpty())
496   Завершает вызов без значения
500 Объявляет — FColor SimpleCollisionColor = FColor(157, 149, 223, 255);
501 Объявляет — FColor ComplexCollisionColor = FColor(0, 255, 255, 255);
503 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
505   Если (VisibilityMap & (1 << ViewIndex))
507     Объявляет — const FSceneView* View = Views[ViewIndex];
509     Если (AllowDebugViewmodes())
511       Объявляет — UMaterial* MaterialToUse = GEngine->WireframeMaterial;
513       Объявляет — FLinearColor DrawCollisionColor = SimpleCollisionColor;
514       Если (CVarMeshPartitionCollisionMeshShowPhysicalMaterial.GetValueOnRenderThread() && GEngine->VertexColorViewModeMaterial_ColorOnly)
516         Записывает в MaterialToUse значение GEngine->VertexColorViewModeMaterial_ColorOnly
517         Записывает в DrawCollisionColor значение FLinearColor::White
520       Объявляет — const bool bDrawWireframe = true;
523       Объявляет — FColoredMaterialRenderProxy* CollisionMaterialInstance = new FColoredMaterialRenderProxy(MaterialToUse->GetRenderProxy(), DrawCollisionColor);
524       Вызывает Collector.RegisterOneFrameMaterialProxy(CollisionMaterialInstance)
528       Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
529       Объявляет — FPrimitiveUniformShaderParametersBuilder Builder;
530       Вызывает BuildUniformShaderParameters(Builder)
531       Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), Builder)
532       Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
533       Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
534       Записывает в BatchElement.IndexBuffer значение &IndexBuffer
535       Записывает в Mesh.bWireframe значение bDrawWireframe
536       Записывает в Mesh.bDisableBackfaceCulling значение true
537       Записывает в Mesh.VertexFactory значение &VertexFactory
538       Записывает в Mesh.MaterialRenderProxy значение CollisionMaterialInstance
540       Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
542       Записывает в BatchElement.FirstIndex значение 0
543       Записывает в BatchElement.NumPrimitives значение IndexBuffer.Indices.Num() / 3
544       Записывает в BatchElement.MinVertexIndex значение 0
545       Записывает в BatchElement.MaxVertexIndex значение PositionVertexBuffer.GetNumVertices() - 1
546       Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
547       Записывает в Mesh.Type значение PT_TriangleList
548       Записывает в Mesh.DepthPriorityGroup значение SDPG_World
549       Записывает в Mesh.bCanApplyViewModeOverrides значение true
551       Вызывает Collector.AddMesh(ViewIndex, Mesh)
```

<a id="sym-261609"></a>

## UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::GetViewRelevance

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 558 · function

```
FPrimitiveViewRelevance UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 558–569

```
561 Объявляет — bool bShowForCollision = View->Family->EngineShowFlags.Collision && HasMeshDataToRender();
563 Объявляет — FPrimitiveViewRelevance Result;
564 Записывает в Result.bDrawRelevance значение bShowForCollision
565 Записывает в Result.bDynamicRelevance значение true
566 Записывает в Result.bShadowRelevance значение false
567 Записывает в Result.bEditorPrimitiveRelevance значение UseEditorCompositing(View)
568 Возвращает Result
```

<a id="sym-261610"></a>

## UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::GetMemoryFootprint

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 570 · function

```
uint32 UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 570–570

```
570 Возвращает (sizeof(*this) + GetAllocatedSize())
```

<a id="sym-261611"></a>

## UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::GetAllocatedSize

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 571 · function

```
uint32 UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::GetAllocatedSize(void) const
```

AST · строки 571–571

```
571 Возвращает (FPrimitiveSceneProxy::GetAllocatedSize())
```

<a id="sym-261612"></a>

## UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::HasMeshDataToRender

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 575 · function

```
bool UE::MeshPartition::FDrawMeshPartitionCollisionSceneProxy::HasMeshDataToRender() const
```

AST · строки 575–578

```
577 Возвращает CollisionData.IsValid() && CollisionData->Mesh.IsSet() && !CollisionData->Mesh->Indices.IsEmpty()
```

<a id="sym-261613"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::CreateSceneProxy

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 595 · function

```
FPrimitiveSceneProxy * UE::MeshPartition::UMeshPartitionCollisionComponent::CreateSceneProxy()
```

AST · строки 595–603

```
597 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING && WITH_EDITORONLY_DATA
599   Возвращает new FDrawMeshPartitionCollisionSceneProxy(this)
600   Ветка препроцессора — #else
601     Возвращает Super::CreateSceneProxy()
```

<a id="sym-261614"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::GetMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 607 · function

```
UMaterialInterface * UE::MeshPartition::UMeshPartitionCollisionComponent::GetMaterial(int32 Index) const
```

AST · строки 607–610

```
609 Возвращает PhysicsOnlyMaterials.IsValidIndex(Index) ? PhysicsOnlyMaterials[Index] : nullptr
```

<a id="sym-261615"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::GetNumMaterials

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 612 · function

```
int32 UE::MeshPartition::UMeshPartitionCollisionComponent::GetNumMaterials() const
```

Возвращает результат PhysicsOnlyMaterials.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 612–615

```
614 Возвращает PhysicsOnlyMaterials.Num()
```

<a id="sym-261616"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::SetMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 617 · function

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::SetMaterial(int32 Index,UMaterialInterface * InMaterial)
```

Передаёт управление UE_LOGF с аргументами LogMegaMesh, Warning, "Mesh Partition Collision Components do not support SetMaterial". Сам вызов записан как отдельная инструкция.

AST · строки 617–620

```
619 Вызывает UE_LOGF(LogMegaMesh, Warning, "Mesh Partition Collision Components do not support SetMaterial")
```

<a id="sym-261617"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::SetMaterialByName

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 622 · function

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::SetMaterialByName(FName MaterialSlotName,class UMaterialInterface * Material)
```

Передаёт управление UE_LOGF с аргументами LogMegaMesh, Warning, "Mesh Partition Collision Components do not support SetMaterialByName". Сам вызов записан как отдельная инструкция.

AST · строки 622–625

```
624 Вызывает UE_LOGF(LogMegaMesh, Warning, "Mesh Partition Collision Components do not support SetMaterialByName")
```

<a id="sym-261618"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::CreateAndSetMaterialInstanceDynamic

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 628 · function

```
UMaterialInstanceDynamic * UE::MeshPartition::UMeshPartitionCollisionComponent::CreateAndSetMaterialInstanceDynamic(int32 ElementIndex)
```

AST · строки 628–633

```
630 Вызывает UE_LOGF(LogMegaMesh, Warning, "CreateAndSetMaterialInstanceDynamic on %ls: Mesh Partition Collision Components only use rendering materials to indirectly set physical materials, and should not updated via this method.", *GetPathName())
632 Возвращает nullptr
```

<a id="sym-261619"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::CreateAndSetMaterialInstanceDynamicFromMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 635 · function

```
UMaterialInstanceDynamic * UE::MeshPartition::UMeshPartitionCollisionComponent::CreateAndSetMaterialInstanceDynamicFromMaterial(int32 ElementIndex,class UMaterialInterface * Parent)
```

AST · строки 635–640

```
637 Вызывает UE_LOGF(LogMegaMesh, Warning, "CreateAndSetMaterialInstanceDynamicFromMaterial on %ls: Mesh Partition Collision Components only use rendering materials to indirectly set physical materials, and should not updated via this method.", *GetPathName())
639 Возвращает nullptr
```

<a id="sym-261620"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::CreateDynamicMaterialInstance

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCollisionComponent.cpp, строка 642 · function

```
UMaterialInstanceDynamic * UE::MeshPartition::UMeshPartitionCollisionComponent::CreateDynamicMaterialInstance(int32 ElementIndex,class UMaterialInterface * SourceMaterial,FName OptionalName)
```

AST · строки 642–647

```
644 Вызывает UE_LOGF(LogMegaMesh, Warning, "CreateDynamicMaterialInstance on %ls: Mesh Partition Collision Components only use rendering materials to indirectly set physical materials, and should not updated via this method.", *GetPathName())
646 Возвращает nullptr
```

<a id="sym-261621"></a>

## UE::MeshPartition::ACompiledSection::ACompiledSection

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 38 · function

```
UE::MeshPartition::ACompiledSection::ACompiledSection()
```

AST · строки 38–59

```
39 Инициализирует — : Parent(nullptr)
41 Записывает в PrimaryActorTick.bCanEverTick значение false
43 Объявляет — USceneComponent* SceneComponent = CreateDefaultSubobject<USceneComponent>(TEXT("SceneComponent"));
44 Вызывает SceneComponent->SetMobility(EComponentMobility::Static)
45 Записывает в RootComponent значение SceneComponent
47 Записывает в FarFieldMeshComponent значение CreateDefaultSubobject<MeshPartition::UMeshPartitionStaticMeshComponent>(TEXT("FarFieldMeshComponent"))
48 Вызывает FarFieldMeshComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
49 Вызывает FarFieldMeshComponent->SetupAttachment(RootComponent)
50 Вызывает FarFieldMeshComponent->SetMobility(EComponentMobility::Static)
51 Вызывает FarFieldMeshComponent->SetGenerateOverlapEvents(false)
52 Вызывает FarFieldMeshComponent->SetHiddenInGame(true)
53 Вызывает FarFieldMeshComponent->SetVisibility(false)
54 Записывает в FarFieldMeshComponent->bAffectIndirectLightingWhileHidden значение true
55 Записывает в FarFieldMeshComponent->CastShadow значение false
56 Записывает в FarFieldMeshComponent->bAllowCullDistanceVolume значение false
57 Записывает в FarFieldMeshComponent->bNeverDistanceCull значение true
58 Записывает в FarFieldMeshComponent->bRayTracingFarField значение true
```

<a id="sym-261622"></a>

## UE::MeshPartition::ACompiledSection::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 61 · function

```
void UE::MeshPartition::ACompiledSection::Serialize(FArchive & Ar)
```

AST · строки 61–80

```
65 Если (Ar.IsSaving())
67   Если (Ar.IsPersistent() && !Ar.IsTransacting())
75     Вызывает DetachFromActor(FDetachmentTransformRules::KeepWorldTransform)
79 Вызывает Super::Serialize(Ar)
```

<a id="sym-261623"></a>

## UE::MeshPartition::ACompiledSection::NeedsLoadForTargetPlatform

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 82 · function

```
bool UE::MeshPartition::ACompiledSection::NeedsLoadForTargetPlatform(const class ITargetPlatform * TargetPlatform) const
```

AST · строки 82–89

```
84 Ветка препроцессора — #if WITH_EDITOR
85   Возвращает ShouldBeLoadedForPlatform(TargetPlatform)
86   Ветка препроцессора — #else
87     Возвращает true
```

<a id="sym-261624"></a>

## UE::MeshPartition::ACompiledSection::ShouldBeLoadedForPlatform

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 92 · function

```
bool UE::MeshPartition::ACompiledSection::ShouldBeLoadedForPlatform(const class ITargetPlatform * TargetPlatform) const
```

AST · строки 92–109

```
94 Объявляет — const UMeshPartitionDefinition* MegaMeshDefinition = this->BuildInfo.GetMegaMeshDefinition();
95 Если (MegaMeshDefinition == nullptr)
97   Вызывает UE_LOGF(LogMegaMesh, Warning, "No MegaMesh Definition attached to MegaMesh Compiled Section '%ls' -- using default behavior", *GetName())
98   Возвращает (this->BuildInfo.BuildVariantName == NAME_Default)
102 Объявляет — TArray<FName> BuildVariantNames = MegaMeshDefinition->GetCompiledSectionBuildVariantNamesForPlatform(TargetPlatform);
103 Объявляет — const bool bSectionBelongsToTargetPlatformVariant = Algo::AnyOf(BuildVariantNames, [BuildInfoName = this->BuildInfo.BuildVariantName](const FName& VariantName) { return BuildInfoName == VariantName; });
108 Возвращает bSectionBelongsToTargetPlatformVariant
```

<a id="sym-261625"></a>

## UE::MeshPartition::ACompiledSection::ShouldBeLoadedForPlatform::__anonabd816230102

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 104 · function

```
UE::MeshPartition::ACompiledSection::ShouldBeLoadedForPlatform::__anonabd816230102(const FName& VariantName)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [BuildInfoName = this->BuildInfo.BuildVariantName]
105 Возвращает BuildInfoName == VariantName
```

<a id="sym-261626"></a>

## UE::MeshPartition::ACompiledSection::PreRegisterAllComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 112 · function

```
void UE::MeshPartition::ACompiledSection::PreRegisterAllComponents()
```

AST · строки 112–129

```
114 Ветка препроцессора — #if WITH_EDITOR
115   Если (bIsPlaceholder && GetWorld() && GetWorld()->IsPlayInEditor())
117     Если (MeshPartition::IMeshPartitionCompilerInterface* Compiler = MeshPartition::IMeshPartitionCompilerInterface::Get())
119       Вызывает UE_LOGF(LogMegaMesh, Verbose, "Building placeholder compiled sections for %p %ls", this, *GetActorNameOrLabel())
120       Вызывает Compiler->BuildPlaceholderCompiledSection(this)
122     Иначе
124       Вызывает ensureMsgf(Compiler != nullptr, TEXT("Could not access MegaMesh builder to build meshes for PIE placeholder sections"))
128 Вызывает Super::PreRegisterAllComponents()
```

<a id="sym-261627"></a>

## UE::MeshPartition::ACompiledSection::UpdateVirtualTextureSettings

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 131 · function

```
void UE::MeshPartition::ACompiledSection::UpdateVirtualTextureSettings()
```

AST · строки 131–172

```
133 Перебор — for (TObjectPtr<UMaterialCacheVirtualTexture> MaterialCacheVirtualTexture : MaterialCacheTextures)
135   Вызывает MaterialCacheVirtualTexture->UpdateResource()
139 Если (!IsRunningCommandlet())
141   Объявляет — TArray<TObjectPtr<UStaticMesh>> StaticMeshes = GetStaticMeshes();
143   Объявляет — const bool bNaniteEnabled = UseNanite(GMaxRHIShaderPlatform);
145   Если (StaticMeshes.Num() == VirtualTextureFallbackMeshComponents.Num())
147     Цикл — for (int32 Index = 0; Index < StaticMeshes.Num(); ++Index)
149       Объявляет — UStaticMesh* StaticMesh = StaticMeshes[Index];
150       Объявляет — UStaticMeshComponent* VirtualTextureFallbackMeshComponent = VirtualTextureFallbackMeshComponents[Index];
152       Объявляет — const bool bShouldUsePrimaryRVT = !bNaniteEnabled || (StaticMesh && !StaticMesh->HasValidNaniteData());
153       Если (bShouldUsePrimaryRVT)
155         Вызывает VirtualTextureFallbackMeshComponent->SetVisibility(false)
161 Перебор — for (MeshPartition::UMeshPartitionStaticMeshComponent* MeshComponent : MeshComponents)
163   Если (MeshComponent == nullptr)
165     Переходит к следующей итерации — continue;
168   Вызывает MeshComponent->MarkRenderStateDirty()
171 Вызывает FarFieldMeshComponent->MarkRenderStateDirty()
```

<a id="sym-261628"></a>

## UE::MeshPartition::ACompiledSection::SetupChannelDataOnChildPrimitiveComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 174 · function

```
void UE::MeshPartition::ACompiledSection::SetupChannelDataOnChildPrimitiveComponents()
```

Передаёт управление SetChannelData с аргументами ChannelTable, ChannelTexcoordDesc. Сам вызов записан как отдельная инструкция.

AST · строки 174–178

```
177 Вызывает SetChannelData(ChannelTable, ChannelTexcoordDesc)
```

<a id="sym-261629"></a>

## UE::MeshPartition::ACompiledSection::SetMaterialCacheTileCount

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 180 · function

```
void UE::MeshPartition::ACompiledSection::SetMaterialCacheTileCount(const FIntPoint & TileCount)
```

Выполняет присваивание MaterialCacheTileCount из TileCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–183

```
182 Записывает в MaterialCacheTileCount значение TileCount
```

<a id="sym-261630"></a>

## UE::MeshPartition::ACompiledSection::RecreateMaterialCacheTextures

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 185 · function

```
void UE::MeshPartition::ACompiledSection::RecreateMaterialCacheTextures()
```

AST · строки 185–203

```
187 Если (!MaterialInstance)
189   Завершает вызов без значения
192 Если (IsMaterialCacheEnabled(GetWorld()))
194   Вызывает UpdateMaterialCacheTextures(RootComponent, MaterialInstance, MaterialCacheTileCount, MaterialCacheTextures)
197   Перебор — for (TObjectPtr<UMeshPartitionStaticMeshComponent> MeshComponent : GetMeshComponents())
199     Записывает в MeshComponent->MaterialCacheTextures значение MaterialCacheTextures
200     Вызывает MeshComponent->MarkRenderStateDirty()
```

<a id="sym-261631"></a>

## UE::MeshPartition::ACompiledSection::PostRegisterAllComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 205 · function

```
void UE::MeshPartition::ACompiledSection::PostRegisterAllComponents()
```

AST · строки 205–228

```
207 Если (Parent.IsValid())
213   Если (!IsRunningCookCommandlet())
215     Вызывает AttachToActor(Parent.Get(), FAttachmentTransformRules::KeepWorldTransform)
217   Ветка препроцессора — #if WITH_EDITORONLY_DATA
218     Записывает в bLockLocation значение true
223 Вызывает UpdateVirtualTextureSettings()
225 Вызывает Super::PostRegisterAllComponents()
227 Вызывает SetupChannelDataOnChildPrimitiveComponents()
```

<a id="sym-261632"></a>

## UE::MeshPartition::ACompiledSection::PostUnregisterAllComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 230 · function

```
void UE::MeshPartition::ACompiledSection::PostUnregisterAllComponents()
```

AST · строки 230–239

```
232 Вызывает Super::PostUnregisterAllComponents()
234 Перебор — for (TObjectPtr<UMaterialCacheVirtualTexture> MaterialCacheVirtualTexture : MaterialCacheTextures)
236   Вызывает MaterialCacheVirtualTexture->Unregister()
237   Вызывает MaterialCacheVirtualTexture->ReleaseResource()
```

<a id="sym-261633"></a>

## UE::MeshPartition::ACompiledSection::CreateClassActorDesc

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 242 · function

```
TUniquePtr<FWorldPartitionActorDesc> UE::MeshPartition::ACompiledSection::CreateClassActorDesc() const
```

AST · строки 242–245

```
244 Возвращает TUniquePtr<FWorldPartitionActorDesc>(new MeshPartition::FCompiledSectionActorDesc())
```

<a id="sym-261634"></a>

## UE::MeshPartition::ACompiledSection::GetActorDescProperties

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 247 · function

```
void UE::MeshPartition::ACompiledSection::GetActorDescProperties(FPropertyPairsMap & PropertyPairsMap) const
```

AST · строки 247–257

```
249 Вызывает Super::GetActorDescProperties(PropertyPairsMap)
251 Если (HasAnyFlags(EObjectFlags::RF_ClassDefaultObject | EObjectFlags::RF_ArchetypeObject))
253   Завершает вызов без значения
256 Вызывает PropertyPairsMap.AddProperty(MegaMeshCompiledSectionProperties::MegaMeshCompiledSectionVersion, MegaMeshCompiledSectionProperties::CurrentVersionFName)
```

<a id="sym-261635"></a>

## UE::MeshPartition::ACompiledSection::GetStreamingBounds

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 259 · function

```
void UE::MeshPartition::ACompiledSection::GetStreamingBounds(FBox & OutRuntimeBounds,FBox & OutEditorBounds) const
```

AST · строки 259–269

```
261 Если (bIsPlaceholder)
263   Записывает в OutRuntimeBounds значение OutEditorBounds = PlaceholderStreamingBounds
265 Иначе
267   Вызывает Super::GetStreamingBounds(OutRuntimeBounds, OutEditorBounds)
```

<a id="sym-261636"></a>

## UE::MeshPartition::ACompiledSection::GetHLODRelevantComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 271 · function

```
TArray<UActorComponent * > UE::MeshPartition::ACompiledSection::GetHLODRelevantComponents() const
```

AST · строки 271–291

```
274 Если (FarFieldMeshComponent && FarFieldMeshComponent->GetStaticMesh())
276   Возвращает { FarFieldMeshComponent }
280 Объявляет — TArray<UActorComponent*> HLODRelevantComponents;
281 Вызывает HLODRelevantComponents.Reserve(MeshComponents.Num())
282 Перебор — for (UMeshPartitionStaticMeshComponent* MeshComponent : MeshComponents)
284   Объявляет — UStaticMesh* StaticMesh = MeshComponent ? MeshComponent->GetStaticMesh().Get() : nullptr;
285   Если (StaticMesh && !StaticMesh->GetBoundingBox().GetExtent().Equals(FVector::ZeroVector))
287     Вызывает HLODRelevantComponents.Add(MeshComponent)
290 Возвращает HLODRelevantComponents
```

<a id="sym-261637"></a>

## UE::MeshPartition::ACompiledSection::GetStaticMeshes

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 295 · function

```
TArray<TObjectPtr<UStaticMesh>> UE::MeshPartition::ACompiledSection::GetStaticMeshes() const
```

AST · строки 295–310

```
297 Объявляет — TArray<TObjectPtr<UStaticMesh>> StaticMeshes;
299 Вызывает StaticMeshes.SetNum(MeshComponents.Num())
301 Цикл — for (int32 Index = 0; Index < MeshComponents.Num(); ++Index)
303   Если (MeshComponents[Index] != nullptr)
305     Записывает в StaticMeshes[Index] значение MeshComponents[Index]->GetStaticMesh()
309 Возвращает StaticMeshes
```

<a id="sym-261638"></a>

## UE::MeshPartition::ACompiledSection::AddStaticMesh

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 312 · function

```
void UE::MeshPartition::ACompiledSection::AddStaticMesh(UStaticMesh * InStaticMesh,const FStaticMeshDescriptor & InDescriptor)
```

AST · строки 312–357

```
314 Вызывает Modify(true)
316 Объявляет — MeshPartition::UMeshPartitionStaticMeshComponent* MeshComponent = NewObject<MeshPartition::UMeshPartitionStaticMeshComponent>(this, MakeUniqueObjectName(this, MeshPartition::UMeshPartitionStaticMeshComponent::StaticClass(), TEXT("MeshComponent")));
317 Вызывает MeshComponent->OnComponentCreated()
318 Вызывает AddInstanceComponent(MeshComponent)
320 Вызывает MeshComponent->SetStaticMesh(InStaticMesh)
321 Вызывает MeshComponent->SetupAttachment(RootComponent)
322 Вызывает MeshComponent->SetMobility(EComponentMobility::Static)
323 Вызывает MeshComponent->SetCollisionProfileName(InDescriptor.CollisionProfileName)
324 Вызывает MeshComponent->SetCanEverAffectNavigation(InDescriptor.bCanEverAffectNavigation)
325 Записывает в MeshComponent->MaterialCacheTextures значение MaterialCacheTextures
331 Вызывает FChannelPacking::SetCustomPrimitiveData(MeshComponent, ChannelTable, ChannelTexcoordDesc)
333 Вызывает MeshComponent->RegisterComponent()
334 Вызывает MeshComponents.Emplace(MeshComponent)
336 Объявляет — UStaticMeshComponent* VirtualTextureFallbackMeshComponent = NewObject<UStaticMeshComponent>(this, MakeUniqueObjectName(this, UStaticMeshComponent::StaticClass(), TEXT("VirtualTextureFallbackMeshComponent")));
337 Вызывает VirtualTextureFallbackMeshComponent->OnComponentCreated()
338 Вызывает AddInstanceComponent(VirtualTextureFallbackMeshComponent)
340 Вызывает VirtualTextureFallbackMeshComponent->SetStaticMesh(InStaticMesh)
341 Вызывает VirtualTextureFallbackMeshComponent->SetupAttachment(RootComponent)
342 Вызывает VirtualTextureFallbackMeshComponent->SetMobility(EComponentMobility::Static)
343 Вызывает VirtualTextureFallbackMeshComponent->SetForceDisableNanite(true)
344 Вызывает VirtualTextureFallbackMeshComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
345 Вызывает VirtualTextureFallbackMeshComponent->SetCanEverAffectNavigation(false)
347 Вызывает VirtualTextureFallbackMeshComponent->SetRenderInMainPass(false)
348 Вызывает VirtualTextureFallbackMeshComponent->SetRenderInDepthPass(false)
349 Вызывает VirtualTextureFallbackMeshComponent->SetVisibleInRayTracing(false)
350 Вызывает VirtualTextureFallbackMeshComponent->SetCastShadow(false)
352 Вызывает FChannelPacking::SetCustomPrimitiveData(VirtualTextureFallbackMeshComponent, ChannelTable, ChannelTexcoordDesc)
354 Вызывает VirtualTextureFallbackMeshComponent->RegisterComponent()
356 Вызывает VirtualTextureFallbackMeshComponents.Emplace(VirtualTextureFallbackMeshComponent)
```

<a id="sym-261639"></a>

## UE::MeshPartition::ACompiledSection::AddCollisionComponent

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 359 · function

```
void UE::MeshPartition::ACompiledSection::AddCollisionComponent(UMeshPartitionCollisionComponent * InCollisionComponent)
```

AST · строки 359–370

```
361 Если (InCollisionComponent == nullptr)
363   Завершает вызов без значения
367 Вызывает CollisionComponents.Emplace(InCollisionComponent)
368 Вызывает AddInstanceComponent(InCollisionComponent)
369 Вызывает InCollisionComponent->RegisterComponent()
```

<a id="sym-261640"></a>

## UE::MeshPartition::ACompiledSection::GetFarFieldMesh

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 372 · function

```
UStaticMesh * UE::MeshPartition::ACompiledSection::GetFarFieldMesh() const
```

Возвращает результат FarFieldMeshComponent->GetStaticMesh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–375

```
374 Возвращает FarFieldMeshComponent->GetStaticMesh()
```

<a id="sym-261641"></a>

## UE::MeshPartition::ACompiledSection::SetFarFieldMesh

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 377 · function

```
void UE::MeshPartition::ACompiledSection::SetFarFieldMesh(UStaticMesh * InStaticMesh)
```

AST · строки 377–381

```
379 Вызывает Modify(true)
380 Вызывает FarFieldMeshComponent->SetStaticMesh(InStaticMesh)
```

<a id="sym-261642"></a>

## UE::MeshPartition::ACompiledSection::SetParent

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 383 · function

```
void UE::MeshPartition::ACompiledSection::SetParent(const AMeshPartition * InMegaMesh)
```

AST · строки 383–396

```
385 Вызывает Modify(true)
386 Вызывает DetachFromActor(FDetachmentTransformRules::KeepWorldTransform)
387 Записывает в Parent значение const_cast<AMeshPartition*>(InMegaMesh)
389 Если (Parent.IsValid())
391   Вызывает AttachToActor(Parent.Get(), FAttachmentTransformRules::KeepRelativeTransform)
392   Ветка препроцессора — #if WITH_EDITORONLY_DATA
393     Записывает в bLockLocation значение true
```

<a id="sym-261643"></a>

## UE::MeshPartition::ACompiledSection::GetParentMegaMesh

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 398 · function

```
AMeshPartition * UE::MeshPartition::ACompiledSection::GetParentMegaMesh() const
```

Возвращает результат Parent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–401

```
400 Возвращает Parent.Get()
```

<a id="sym-261644"></a>

## UE::MeshPartition::ACompiledSection::SetChannelData

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 403 · function

```
void UE::MeshPartition::ACompiledSection::SetChannelData(TConstArrayView<uint8> InChannelTable,const FVector2f & InTexcoordDesc)
```

AST · строки 403–417

```
408 Записывает в ChannelTable значение InChannelTable
409 Записывает в ChannelTexcoordDesc значение InTexcoordDesc
412 Вызывает ForAllPrimitiveComponents([&](UPrimitiveComponent* PrimitiveComponent) { FChannelPacking::SetCustomPrimitiveData(PrimitiveComponent, ChannelTable, ChannelTexcoordDesc); return true; })
```

<a id="sym-261645"></a>

## UE::MeshPartition::ACompiledSection::SetChannelData::__anonabd816230202

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 413 · function

```
UE::MeshPartition::ACompiledSection::SetChannelData::__anonabd816230202(UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 413–416

```
412 Захват лямбды — [&]
414 Вызывает FChannelPacking::SetCustomPrimitiveData(PrimitiveComponent, ChannelTable, ChannelTexcoordDesc)
415 Возвращает true
```

<a id="sym-261646"></a>

## UE::MeshPartition::ACompiledSection::SetChannelTexture

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 419 · function

```
void UE::MeshPartition::ACompiledSection::SetChannelTexture(UTexture * InChannelTexture)
```

AST · строки 419–428

```
421 Записывает в ChannelTexture значение InChannelTexture
422 Если (MaterialInstance)
424   Ветка препроцессора — #if WITH_EDITOR
425     Вызывает MaterialInstance->SetTextureParameterValueEditorOnly(UE::MeshPartition::ChannelTextureParameterName, InChannelTexture)
```

<a id="sym-261647"></a>

## UE::MeshPartition::ACompiledSection::SetRuntimeVirtualTextures

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 430 · function

```
void UE::MeshPartition::ACompiledSection::SetRuntimeVirtualTextures(const TArray<TObjectPtr<URuntimeVirtualTexture>> & InRVTs)
```

AST · строки 430–444

```
432 Перебор — for (UStaticMeshComponent* MeshComponent : MeshComponents)
434   Если (MeshComponent != nullptr)
436     Записывает в MeshComponent->RuntimeVirtualTextures значение InRVTs
440 Перебор — for (UStaticMeshComponent* VirtualTextureFallbackMeshComponent : VirtualTextureFallbackMeshComponents)
442   Записывает в VirtualTextureFallbackMeshComponent->RuntimeVirtualTextures значение InRVTs
```

<a id="sym-261648"></a>

## UE::MeshPartition::ACompiledSection::ForAllPrimitiveComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 446 · function

```
void UE::MeshPartition::ACompiledSection::ForAllPrimitiveComponents(TFunctionRef<bool (UPrimitiveComponent *)> InFunc) const
```

AST · строки 446–478

```
448 Объявляет — auto HandleComponent = [InFunc](UPrimitiveComponent* Component) { if (Component == nullptr) { return true; } return InFunc(Component); };
458 Перебор — for (UStaticMeshComponent* MeshComponent : MeshComponents)
460   Если (!HandleComponent(MeshComponent))
462     Завершает вызов без значения
466 Если (!HandleComponent(FarFieldMeshComponent))
468   Завершает вызов без значения
471 Перебор — for (UStaticMeshComponent* VirtualTextureFallbackMeshComponent : VirtualTextureFallbackMeshComponents)
473   Если (!HandleComponent(VirtualTextureFallbackMeshComponent))
475     Завершает вызов без значения
```

<a id="sym-261649"></a>

## UE::MeshPartition::ACompiledSection::ForAllPrimitiveComponents::__anonabd816230302

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 449 · function

```
UE::MeshPartition::ACompiledSection::ForAllPrimitiveComponents::__anonabd816230302(UPrimitiveComponent* Component)
```

Лямбда AST · строки 449–456

```
448 Захват лямбды — [InFunc]
450 Если (Component == nullptr)
452   Возвращает true
455 Возвращает InFunc(Component)
```

<a id="sym-261650"></a>

## UE::MeshPartition::FCompiledSectionBuildInfo::operator ==

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 480 · function

```
bool UE::MeshPartition::FCompiledSectionBuildInfo::operator ==(const FCompiledSectionBuildInfo & Other) const
```

AST · строки 480–498

```
483 Возвращает (BuildKey == Other.BuildKey) && (BuildVariantName == Other.BuildVariantName) && (MegaMeshDefinitionPath == Other.MegaMeshDefinitionPath) && (BaseModifierPaths == Other.BaseModifierPaths) && (ModifiersHash == Other.ModifiersHash) && (PackageDependencies == Other.PackageDependencies) && (PackageHash == Other.PackageHash) && (ModifierSetHash == Other.ModifierSetHash) && (ClassDependencies == Other.ClassDependencies) && (ClassHash == Other.ClassHash) && (BuildVariantHash == Other.BuildVariantHash) && (MegaMeshGUID == Other.MegaMeshGUID) && (MegaMeshPath == Other.MegaMeshPath) && (GridCellCoord == Other.GridCellCoord)
```

<a id="sym-261651"></a>

## UE::MeshPartition::FCompiledSectionBuildInfo::SetMegaMeshDefinition

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 500 · function

```
bool UE::MeshPartition::FCompiledSectionBuildInfo::SetMegaMeshDefinition(const UMeshPartitionDefinition * Definition)
```

AST · строки 500–509

```
502 Если (MegaMeshDefinitionPath.TrySetPath(Definition))
504   Записывает в MegaMeshDefinition значение Definition
505   Возвращает true
507 Записывает в MegaMeshDefinition значение nullptr
508 Возвращает false
```

<a id="sym-261652"></a>

## UE::MeshPartition::FCompiledSectionBuildInfo::GetMegaMeshDefinition

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 511 · function

```
const UMeshPartitionDefinition * UE::MeshPartition::FCompiledSectionBuildInfo::GetMegaMeshDefinition() const
```

AST · строки 511–529

```
513 Если (MegaMeshDefinition == nullptr)
515   Если (MegaMeshDefinitionPath.IsValid())
518     Объявляет — UObject* Definition = StaticLoadObject(UMeshPartitionDefinition::StaticClass(), nullptr, *MegaMeshDefinitionPath.ToString());
521     Записывает в MegaMeshDefinition значение (const UMeshPartitionDefinition*) Definition
523   Если (MegaMeshDefinition == nullptr)
525     Записывает в MegaMeshDefinition значение UMeshPartitionDefinition::StaticClass()->GetDefaultObject<UMeshPartitionDefinition>()
528 Возвращает MegaMeshDefinition
```

<a id="sym-261653"></a>

## UE::MeshPartition::FCompiledSectionBuildInfo::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 531 · function

```
void UE::MeshPartition::FCompiledSectionBuildInfo::Serialize(FArchive & Ar)
```

AST · строки 531–591

```
533 Вызывает Ar.UsingCustomVersion(MeshPartition::FCustomVersion::GUID)
534 Объявляет — const int32 Version = Ar.CustomVer(MeshPartition::FCustomVersion::GUID);
536 Операция — Ar << BuildKey
537 Операция — Ar << BuildVariantName
538 Операция — Ar << MegaMeshDefinitionPath
539 Операция — Ar << BaseModifierPaths
540 Операция — Ar << ModifiersHash
541 Операция — Ar << PackageDependencies
542 Операция — Ar << PackageHash
543 Операция — Ar << ClassHash
544 Операция — Ar << BuildVariantHash
545 Операция — Ar << MegaMeshGUID
546 Операция — Ar << ModifierSetHash
547 Операция — Ar << ClassDependencies
548 Если (Version >= MeshPartition::FCustomVersion::AddedMeshPartitionPathToBuildInfo)
550   Операция — Ar << MegaMeshPath
552 Если (Version >= MeshPartition::FCustomVersion::AddedChecksumsToBuildInfo)
554   Ветка препроцессора — #if WITH_EDITORONLY_DATA
555     Если (!Ar.IsFilterEditorOnly())
557       Операция — Ar << PackageChecksums
558       Операция — Ar << ClassChecksums
563 Если (Version >= MeshPartition::FCustomVersion::AddedGridCellCoordToBuildInfo)
565   Операция — Ar << GridCellCoord.X
566   Операция — Ar << GridCellCoord.Y
567   Операция — Ar << GridCellCoord.Z
571   Операция — Ar << GridSettings.CellSize
573   Если (Version >= MeshPartition::FCustomVersion::Added2DFlagToBuildInfo)
575     Операция — Ar << GridSettings.bIs2D
577   Иначе
579     Записывает в GridSettings.bIs2D значение false
582   Если (Version >= MeshPartition::FCustomVersion::AddedGridOriginToBuildInfo)
584     Операция — Ar << GridSettings.WorldOriginOffset
586   Иначе
588     Записывает в GridSettings.WorldOriginOffset значение FVector::ZeroVector
```

<a id="sym-261654"></a>

## UE::MeshPartition::FCompiledSectionBuildInfo::TargetsSameCompiledSectionAs

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 593 · function

```
bool UE::MeshPartition::FCompiledSectionBuildInfo::TargetsSameCompiledSectionAs(const FCompiledSectionBuildInfo & Other) const
```

AST · строки 593–606

```
597 Объявляет — const bool bGridCoordMatches = (!HasValidGridCellCoord() || !Other.HasValidGridCellCoord()) || (GridCellCoord == Other.GridCellCoord);
599 Возвращает (BuildVariantName == Other.BuildVariantName) && (MegaMeshGUID == Other.MegaMeshGUID) && (MegaMeshDefinitionPath == Other.MegaMeshDefinitionPath) && (BaseModifierPaths == Other.BaseModifierPaths) && // If the path is not valid, it's likely just an old compiled section, default to accept ((!MegaMeshPath.IsValid()) || (MegaMeshPath == Other.MegaMeshPath)) && bGridCoordMatches
```

<a id="sym-261655"></a>

## UE::MeshPartition::FCompiledSectionDescriptor::BuildFromActorDescInstance

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSection.cpp, строка 609 · function

```
bool UE::MeshPartition::FCompiledSectionDescriptor::BuildFromActorDescInstance(const FWorldPartitionActorDescInstance & InActorDescInstance,FCompiledSectionDescriptor & OutCompiledSectionDescriptor)
```

AST · строки 609–631

```
611 Объявляет — using namespace Utils;
612 Объявляет — MeshPartition::FCompiledSectionDescriptor Desc;
614 Объявляет — const MeshPartition::FCompiledSectionActorDesc* ActorDesc = MeshPartition::FCompiledSectionActorDesc::GetFromActorDescInstance(InActorDescInstance);
615 Если (ActorDesc == nullptr)
618   Возвращает false
622 Записывает в Desc.Info значение ActorDesc->GetBuildInfo()
624 Записывает в Desc.ActorDescGuid значение InActorDescInstance.GetGuid()
625 Вызывает check(Desc.ActorDescGuid.IsValid())
627 Записывает в Desc.ActorPath значение InActorDescInstance.GetActorSoftPath()
629 Записывает в OutCompiledSectionDescriptor значение Desc
630 Возвращает true
```

<a id="sym-261656"></a>

## UE::MeshPartition::FCompiledSectionActorDesc::GetFromActorDescInstance

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSectionActorDesc.cpp, строка 13 · function

```
const FCompiledSectionActorDesc * UE::MeshPartition::FCompiledSectionActorDesc::GetFromActorDescInstance(const FWorldPartitionActorDescInstance & InActorDescInstance)
```

AST · строки 13–31

```
16 Объявляет — int32 Version = 0;
17 Объявляет — FName VersionName;
18 Если (InActorDescInstance.GetProperty(MegaMeshCompiledSectionProperties::MegaMeshCompiledSectionVersion, &VersionName))
20   Записывает в Version значение FCString::Atoi(*VersionName.ToString())
23 Объявляет — const int32 kVersionThatUsesCompiledSectionActorDesc = 2;
24 Если (Version < kVersionThatUsesCompiledSectionActorDesc)
26   Возвращает nullptr
30 Возвращает (const FCompiledSectionActorDesc*) InActorDescInstance.GetActorDesc()
```

<a id="sym-261657"></a>

## UE::MeshPartition::FCompiledSectionActorDesc::Init

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSectionActorDesc.cpp, строка 33 · function

```
void UE::MeshPartition::FCompiledSectionActorDesc::Init(const AActor * InActor)
```

AST · строки 33–44

```
35 Вызывает FWorldPartitionActorDesc::Init(InActor)
37 Если (!bIsDefaultActorDesc)
39   Объявляет — const MeshPartition::ACompiledSection* CompiledSection = CastChecked<MeshPartition::ACompiledSection>(InActor);
40   Вызывает check(CompiledSection)
42   Записывает в this->BuildInfo значение CompiledSection->GetBuildInfo()
```

<a id="sym-261658"></a>

## UE::MeshPartition::FCompiledSectionActorDesc::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSectionActorDesc.cpp, строка 46 · function

```
void UE::MeshPartition::FCompiledSectionActorDesc::Serialize(FArchive & Ar)
```

AST · строки 46–54

```
48 Вызывает FWorldPartitionActorDesc::Serialize(Ar)
50 Если (!bIsDefaultActorDesc)
52   Вызывает BuildInfo.Serialize(Ar)
```

<a id="sym-261659"></a>

## UE::MeshPartition::FCompiledSectionActorDesc::Equals

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSectionActorDesc.cpp, строка 56 · function

```
bool UE::MeshPartition::FCompiledSectionActorDesc::Equals(const FWorldPartitionActorDesc * Other) const
```

AST · строки 56–65

```
58 Если (FWorldPartitionActorDesc::Equals(Other))
60   Объявляет — const FCompiledSectionActorDesc* CompiledSectionActorDesc = (FCompiledSectionActorDesc*) Other;
61   Возвращает BuildInfo == CompiledSectionActorDesc->BuildInfo
64 Возвращает false
```

<a id="sym-261660"></a>

## UE::MeshPartition::FCompiledSectionActorDesc::GetSceneOutlinerParent

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompiledSectionActorDesc.cpp, строка 67 · function

```
const FGuid & UE::MeshPartition::FCompiledSectionActorDesc::GetSceneOutlinerParent() const
```

Границы Ctags · строки 67–76

```
69 Объявляет — const FGuid& ParentGuid = BuildInfo.MegaMeshGUID;
70 Если (ParentGuid != GetGuid())
72   Возвращает ParentGuid
74 Объявляет — static FGuid NoParent;
75 Возвращает NoParent
```

<a id="sym-261661"></a>

## UE::MeshPartition::IMeshPartitionCompilerInterface::Get

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompilerInterface.cpp, строка 9 · function

```
IMeshPartitionCompilerInterface * UE::MeshPartition::IMeshPartitionCompilerInterface::Get()
```

AST · строки 9–12

```
11 Возвращает RegisteredCompiler
```

<a id="sym-261662"></a>

## UE::MeshPartition::IMeshPartitionCompilerInterface::RegisterMegaMeshCompiler

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompilerInterface.cpp, строка 14 · function

```
void UE::MeshPartition::IMeshPartitionCompilerInterface::RegisterMegaMeshCompiler(IMeshPartitionCompilerInterface * Compiler)
```

AST · строки 14–18

```
16 Вызывает ensure(RegisteredCompiler == nullptr)
17 Записывает в RegisteredCompiler значение Compiler
```

<a id="sym-261663"></a>

## UE::MeshPartition::IMeshPartitionCompilerInterface::UnregisterMegaMeshCompiler

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompilerInterface.cpp, строка 20 · function

```
void UE::MeshPartition::IMeshPartitionCompilerInterface::UnregisterMegaMeshCompiler(IMeshPartitionCompilerInterface * Compiler)
```

AST · строки 20–26

```
22 Если (ensure(RegisteredCompiler == Compiler))
24   Записывает в RegisteredCompiler значение nullptr
```

<a id="sym-261664"></a>

## UE::MeshPartition::IMeshPartitionCompilerInterface::~IMeshPartitionCompilerInterface

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionCompilerInterface.cpp, строка 28 · function

```
UE::MeshPartition::IMeshPartitionCompilerInterface::~IMeshPartitionCompilerInterface()
```

AST · строки 28–35

```
31 Если (RegisteredCompiler == this)
33   Вызывает UnregisterMegaMeshCompiler(this)
```

<a id="sym-261665"></a>

## UE::MeshPartition::UMeshPartitionComponent::UMeshPartitionComponent

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionComponent.cpp, строка 8 · function

```
UE::MeshPartition::UMeshPartitionComponent::UMeshPartitionComponent()
```

Выполняет присваивание PrimaryComponentTick.bCanEverTick из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 8–11

```
10 Записывает в PrimaryComponentTick.bCanEverTick значение false
```

<a id="sym-261666"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::AMeshPartitionDataLayerContainer

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDataLayerContainer.cpp, строка 21 · function

```
UE::MeshPartition::AMeshPartitionDataLayerContainer::AMeshPartitionDataLayerContainer()
```

AST · строки 21–27

```
23 Ветка препроцессора — #if WITH_EDITOR
24   Записывает в bIsSpatiallyLoaded значение false
25   Записывает в bListedInSceneOutliner значение false
```

<a id="sym-261667"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::Get

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDataLayerContainer.cpp, строка 29 · function

```
AMeshPartitionDataLayerContainer * UE::MeshPartition::AMeshPartitionDataLayerContainer::Get(const UWorld * InWorld)
```

AST · строки 29–37

```
31 Если (auto It = TActorIterator<AMeshPartitionDataLayerContainer>(InWorld); It)
33   Возвращает *It
36 Возвращает nullptr
```

<a id="sym-261668"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::GetOrCreate

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDataLayerContainer.cpp, строка 41 · function

```
AMeshPartitionDataLayerContainer * UE::MeshPartition::AMeshPartitionDataLayerContainer::GetOrCreate(UWorld * InWorld)
```

AST · строки 41–49

```
43 Если (AMeshPartitionDataLayerContainer* Container = Get(InWorld))
45   Возвращает Container
48 Возвращает InWorld->SpawnActor<AMeshPartitionDataLayerContainer>()
```

<a id="sym-261669"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::UpdateDataLayersFromDefinition

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDataLayerContainer.cpp, строка 51 · function

```
bool UE::MeshPartition::AMeshPartitionDataLayerContainer::UpdateDataLayersFromDefinition(const UMeshPartitionDefinition * InDefinition)
```

AST · строки 51–78

```
53 Вызывает Modify(false)
55 Объявляет — bool bWasModified = false;
56 Объявляет — MeshPartition::FPerBuildVariantDataLayers& BuildVariantLayers = PerDefinitionBuildVariantDataLayers.FindOrAdd(InDefinition);
58 Перебор — for (const MeshPartition::FCompiledSectionBuildVariant& Variant : InDefinition->GetCompiledSectionBuildVariants())
60   Если (Variant.Name.IsNone())
62     Переходит к следующей итерации — continue;
65   Если (!BuildVariantLayers.Layers.Contains(Variant.Name))
67     Объявляет — UDataLayerAsset* DataLayer = NewVariantDataLayer(Variant.Name);
68     Вызывает BuildVariantLayers.Layers.Add(Variant.Name, DataLayer)
69     Записывает в bWasModified значение true
73 Если (bWasModified)
75   Вызывает Modify(true)
77 Возвращает bWasModified
```

<a id="sym-261670"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::IsDataLayerOwnedByContainer

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDataLayerContainer.cpp, строка 80 · function

```
bool UE::MeshPartition::AMeshPartitionDataLayerContainer::IsDataLayerOwnedByContainer(const UDataLayerAsset * InDataLayer) const
```

AST · строки 80–93

```
82 Перебор — for (const TPair<TObjectPtr<const UMeshPartitionDefinition>, MeshPartition::FPerBuildVariantDataLayers>& BuildVariantLayers : PerDefinitionBuildVariantDataLayers)
84   Перебор — for (const TPair<FName, TObjectPtr<UDataLayerAsset>>& Layer : BuildVariantLayers.Value.Layers)
86     Если (Layer.Value.Get() == InDataLayer)
88       Возвращает true
92 Возвращает false
```

<a id="sym-261671"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::IsDataLayerRelevantForPlatform

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDataLayerContainer.cpp, строка 95 · function

```
bool UE::MeshPartition::AMeshPartitionDataLayerContainer::IsDataLayerRelevantForPlatform(const UDataLayerAsset * InDataLayer,ITargetPlatform * InTargetPlatform) const
```

AST · строки 95–117

```
97 Перебор — for (const TPair<TObjectPtr<const UMeshPartitionDefinition>, MeshPartition::FPerBuildVariantDataLayers>& BuildVariantLayers : PerDefinitionBuildVariantDataLayers)
99   Объявляет — const UMeshPartitionDefinition* Definition = BuildVariantLayers.Key;
100   Если (!ensure(Definition))
102     Переходит к следующей итерации — continue;
105   Перебор — for (const TPair<FName, TObjectPtr<UDataLayerAsset>>& Layer : BuildVariantLayers.Value.Layers)
107     Если (Layer.Value.Get() == InDataLayer)
109       Объявляет — const FName& VariantName = Layer.Key;
110       Возвращает Definition->GetCompiledSectionBuildVariantNamesForPlatform(InTargetPlatform).Contains(VariantName)
116 Возвращает true
```

<a id="sym-261672"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::FindVariantDataLayer

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDataLayerContainer.cpp, строка 119 · function

```
TObjectPtr<UDataLayerAsset> UE::MeshPartition::AMeshPartitionDataLayerContainer::FindVariantDataLayer(const UMeshPartitionDefinition * InDefinition,const FName & InBuildVariant) const
```

AST · строки 119–126

```
121 Если (const auto* BuildVariantLayers = PerDefinitionBuildVariantDataLayers.Find(InDefinition))
123   Возвращает BuildVariantLayers->Layers.FindRef(InBuildVariant, {}).Get()
125 Возвращает {}
```

<a id="sym-261673"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::InitializeDataLayerInstancesWithWorld

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDataLayerContainer.cpp, строка 128 · function

```
bool UE::MeshPartition::AMeshPartitionDataLayerContainer::InitializeDataLayerInstancesWithWorld(const UMeshPartitionDefinition * InDefinition) const
```

AST · строки 128–150

```
130 Объявляет — UWorld* World = GetWorld();
132 Объявляет — bool bNewDataLayerInstanceCreated = false;
133 Если (const MeshPartition::FPerBuildVariantDataLayers* DataLayersToInitialize = PerDefinitionBuildVariantDataLayers.Find(InDefinition))
135   Перебор — for (const TPair<FName, TObjectPtr<UDataLayerAsset>>& VariantDataLayer : DataLayersToInitialize->Layers)
137     Если (UDataLayerEditorSubsystem::Get()->GetDataLayerInstance(VariantDataLayer.Value) == nullptr)
139       Объявляет — FDataLayerCreationParameters Params;
140       Записывает в Params.WorldDataLayers значение World->GetWorldDataLayers()
141       Записывает в Params.DataLayerAsset значение VariantDataLayer.Value
142       Объявляет — UDataLayerInstance* DataLayer = UDataLayerEditorSubsystem::Get()->CreateDataLayerInstance(Params);
143       Вызывает DataLayer->SetInitialRuntimeState(EDataLayerRuntimeState::Unloaded)
145       Записывает в bNewDataLayerInstanceCreated значение true
149 Возвращает bNewDataLayerInstanceCreated
```

<a id="sym-261674"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::RemoveDataLayerInstancesFromWorld

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDataLayerContainer.cpp, строка 152 · function

```
void UE::MeshPartition::AMeshPartitionDataLayerContainer::RemoveDataLayerInstancesFromWorld() const
```

AST · строки 152–166

```
154 Объявляет — UWorld* World = GetWorld();
156 Перебор — for (const TPair<TObjectPtr<const UMeshPartitionDefinition>, MeshPartition::FPerBuildVariantDataLayers>& DefinitionDataLayers : PerDefinitionBuildVariantDataLayers)
158   Перебор — for (const TPair<FName, TObjectPtr<UDataLayerAsset>>& VariantDataLayer : DefinitionDataLayers.Value.Layers)
160     Если (UDataLayerInstance* Instance = UDataLayerEditorSubsystem::Get()->GetDataLayerInstance(VariantDataLayer.Value))
162       Вызывает UDataLayerEditorSubsystem::Get()->DeleteDataLayer(Instance)
```

<a id="sym-261675"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::ClearAllDataLayers

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDataLayerContainer.cpp, строка 168 · function

```
void UE::MeshPartition::AMeshPartitionDataLayerContainer::ClearAllDataLayers()
```

AST · строки 168–172

```
170 Вызывает RemoveDataLayerInstancesFromWorld()
171 Вызывает PerDefinitionBuildVariantDataLayers.Empty()
```

<a id="sym-261676"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::PruneUnusedDefinitions

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDataLayerContainer.cpp, строка 174 · function

```
int32 UE::MeshPartition::AMeshPartitionDataLayerContainer::PruneUnusedDefinitions(const TSet<const UMeshPartitionDefinition * > & InUsedDefinitions)
```

AST · строки 174–212

```
176 Объявляет — UDataLayerEditorSubsystem* DataLayerEditorSubsystem = UDataLayerEditorSubsystem::Get();
177 Объявляет — int32 NumPruned = 0;
179 Если (DataLayerEditorSubsystem == nullptr)
181   Возвращает 0
184 Цикл — for (auto It = PerDefinitionBuildVariantDataLayers.CreateIterator(); It; ++It)
186   Объявляет — const UMeshPartitionDefinition* Definition = It.Key().Get();
188   Если ((Definition != nullptr) && InUsedDefinitions.Contains(Definition))
190     Переходит к следующей итерации — continue;
193   Если (NumPruned == 0)
195     Вызывает Modify(true)
199   Перебор — for (const TPair<FName, TObjectPtr<UDataLayerAsset>>& VariantDataLayer : It.Value().Layers)
201     Если (UDataLayerInstance* Instance = DataLayerEditorSubsystem->GetDataLayerInstance(VariantDataLayer.Value))
203       Вызывает DataLayerEditorSubsystem->DeleteDataLayer(Instance)
207   Вызывает It.RemoveCurrent()
208   Операция — ++NumPruned
211 Возвращает NumPruned
```

<a id="sym-261677"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::NewVariantDataLayer

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDataLayerContainer.cpp, строка 214 · function

```
UDataLayerAsset * UE::MeshPartition::AMeshPartitionDataLayerContainer::NewVariantDataLayer(const FName & InPlatformName)
```

AST · строки 214–220

```
216 Объявляет — UDataLayerAsset* DataLayer = NewObject<UDataLayerAsset>(this, FName(FString::Printf(TEXT("MPDL_%s"), *InPlatformName.ToString())));
217 Вызывает DataLayer->SetType(EDataLayerType::Runtime)
218 Вызывает DataLayer->SetLoadFilter(EDataLayerLoadFilter::None)
219 Возвращает DataLayer
```

<a id="sym-261678"></a>

## UE::MeshPartition::UMeshPartitionDefinition::UMeshPartitionDefinition

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 23 · function

```
UE::MeshPartition::UMeshPartitionDefinition::UMeshPartitionDefinition()
```

AST · строки 23–35

```
25 Если (HasAnyFlags(RF_ClassDefaultObject))
28   Вызывает CompiledSectionBuildVariants.Add(MeshPartition::FCompiledSectionBuildVariant())
31 Ветка препроцессора — #if WITH_EDITOR
33   Вызывает FCoreUObjectDelegates::OnObjectModified.AddUObject(this, &UMeshPartitionDefinition::OnObjectModified)
```

<a id="sym-261679"></a>

## UE::MeshPartition::UMeshPartitionDefinition::~UMeshPartitionDefinition

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 37 · function

```
UE::MeshPartition::UMeshPartitionDefinition::~UMeshPartitionDefinition()
```

AST · строки 37–43

```
39 Ветка препроцессора — #if WITH_EDITOR
40   Вызывает FCoreUObjectDelegates::OnObjectModified.RemoveAll(this)
41   Вызывает FCoreUObjectDelegates::OnObjectPreSave.RemoveAll(this)
```

<a id="sym-261680"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetDefaultMegaMeshDefinition

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 45 · function

```
const UMeshPartitionDefinition * UE::MeshPartition::UMeshPartitionDefinition::GetDefaultMegaMeshDefinition()
```

AST · строки 45–49

```
48 Возвращает UMeshPartitionDefinition::StaticClass()->GetDefaultObject<UMeshPartitionDefinition>()
```

<a id="sym-261681"></a>

## UE::MeshPartition::UMeshPartitionDefinition::DoesPropertyNameRequireRebuild

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 51 · function

```
bool UE::MeshPartition::UMeshPartitionDefinition::DoesPropertyNameRequireRebuild(const FName & InMemberName,const FName & InName)
```

AST · строки 51–62

```
53 Возвращает (InName == GET_MEMBER_NAME_CHECKED(UMeshPartitionDefinition, ModifierTypePriorities)) || (InMemberName == GET_MEMBER_NAME_CHECKED(UMeshPartitionDefinition, PreviewSectionBuildVariant)) || (InMemberName == GET_MEMBER_NAME_CHECKED(UMeshPartitionDefinition, ChannelMap)) || (InMemberName == GET_MEMBER_NAME_CHECKED(UMeshPartitionDefinition, ChannelTexelSize)) || (InMemberName == GET_MEMBER_NAME_CHECKED(UMeshPartitionDefinition, ChannelUVLayoutMethod)) || (InMemberName == GET_MEMBER_NAME_CHECKED(UMeshPartitionDefinition, ChannelVEUVSamplesPerSquareMeter)) || (InMemberName == GET_MEMBER_NAME_CHECKED(UMeshPartitionDefinition, ChannelVEUVVoxelCount)) || (InMemberName == GET_MEMBER_NAME_CHECKED(UMeshPartitionDefinition, ChannelPlaneProjectionNormalSource)) || (InMemberName == GET_MEMBER_NAME_CHECKED(UMeshPartitionDefinition, ChannelPlaneProjectionFixedNormal))
```

<a id="sym-261682"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariants

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 64 · function

```
TConstArrayView<MeshPartition::FCompiledSectionBuildVariant> UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariants() const
```

AST · строки 64–73

```
66 Если (CompiledSectionBuildVariants.Num() == 0)
68   Объявляет — const UMeshPartitionDefinition* DefaultDefinition = GetDefaultMegaMeshDefinition();
69   Вызывает check(DefaultDefinition->CompiledSectionBuildVariants.Num() > 0)
70   Возвращает DefaultDefinition->CompiledSectionBuildVariants
72 Возвращает CompiledSectionBuildVariants
```

<a id="sym-261683"></a>

## UE::MeshPartition::UMeshPartitionDefinition::SetPreviewSectionBuildVariant

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 76 · function

```
void UE::MeshPartition::UMeshPartitionDefinition::SetPreviewSectionBuildVariant(const MeshPartition::FCommonBuildVariant & InNewPreviewBuildVairant)
```

Выполняет присваивание PreviewSectionBuildVariant из InNewPreviewBuildVairant. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в PreviewSectionBuildVariant значение InNewPreviewBuildVairant
```

<a id="sym-261684"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 81 · function

```
void UE::MeshPartition::UMeshPartitionDefinition::GatherDependencies(MeshPartition::IDependencyInterface & InDependencies,FName InBuildVariantName) const
```

AST · строки 81–130

```
84 Объявляет — TConstArrayView<MeshPartition::FCompiledSectionBuildVariant> BuildVariantArray = GetCompiledSectionBuildVariants();
85 Перебор — for (const MeshPartition::FCompiledSectionBuildVariant& BuildVariant : BuildVariantArray)
87   Если (BuildVariant.Name == InBuildVariantName)
89     Вызывает BuildVariant.GatherDependencies(InDependencies)
94 Если (Material.Get())
96   Обновляет InDependencies операцией += с Material.Get()->GetPathName()
102 Обновляет InDependencies операцией += с ModifierTypePriorities
104 Обновляет InDependencies операцией += с ChannelMap
105 Обновляет InDependencies операцией += с ChannelTexelSize
106 Обновляет InDependencies операцией += с static_cast<uint8>(ChannelUVLayoutMethod)
107 Обновляет InDependencies операцией += с ChannelVEUVSamplesPerSquareMeter
108 Обновляет InDependencies операцией += с ChannelVEUVVoxelCount
109 Обновляет InDependencies операцией += с static_cast<uint8>(ChannelPlaneProjectionNormalSource)
110 Обновляет InDependencies операцией += с ChannelPlaneProjectionFixedNormal
112 Перебор — for (const MeshPartition::FPhysicalMaterialChannel& PhysicalChannel : PhysicalMaterialChannels)
114   Обновляет InDependencies операцией += с PhysicalChannel.ChannelName
115   Обновляет InDependencies операцией += с PhysicalChannel.MinimumCollisionRelevanceWeight
117   Если (PhysicalChannel.Material.Get())
119     Обновляет InDependencies операцией += с PhysicalChannel.Material.Get()->GetPathName()
124 Если (DefaultPhysicalMaterial.Get())
126   Обновляет InDependencies операцией += с DefaultPhysicalMaterial.Get()->GetPathName()
129 Вызывает PreviewSectionBuildVariant.GatherDependencies(InDependencies)
```

<a id="sym-261685"></a>

## UE::MeshPartition::FCommonBuildVariant::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 132 · function

```
void UE::MeshPartition::FCommonBuildVariant::GatherDependencies(MeshPartition::IDependencyInterface & InDependencies) const
```

AST · строки 132–140

```
134 Обновляет InDependencies операцией += с MaxSectionComplexity
136 Если (TransformerPipeline != nullptr)
138   Вызывает TransformerPipeline->GatherDependencies(InDependencies)
```

<a id="sym-261686"></a>

## UE::MeshPartition::FCompiledSectionBuildVariant::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 142 · function

```
void UE::MeshPartition::FCompiledSectionBuildVariant::GatherDependencies(MeshPartition::IDependencyInterface & InDependencies) const
```

AST · строки 142–149

```
144 Вызывает FCommonBuildVariant::GatherDependencies(InDependencies)
146 Обновляет InDependencies операцией += с bSplitSectionsToMatchWorldPartitionRuntimeGrid
```

<a id="sym-261687"></a>

## UE::MeshPartition::FRuntimeSettings::PostSerialize

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 152 · function

```
void UE::MeshPartition::FRuntimeSettings::PostSerialize(const FArchive & InAr)
```

AST · строки 152–162

```
154 Если (InAr.IsLoading())
156   Если (BuildVariantName_DEPRECATED != NAME_None)
158     Вызывает BuildVariantNames.AddUnique(BuildVariantName_DEPRECATED)
159     Записывает в BuildVariantName_DEPRECATED значение NAME_None
```

<a id="sym-261688"></a>

## UE::MeshPartition::UMeshPartitionDefinition::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 164 · function

```
void UE::MeshPartition::UMeshPartitionDefinition::Serialize(FArchive & Ar)
```

AST · строки 164–168

```
166 Вызывает Super::Serialize(Ar)
167 Вызывает Ar.UsingCustomVersion(MeshPartition::FCustomVersion::GUID)
```

<a id="sym-261689"></a>

## UE::MeshPartition::UMeshPartitionDefinition::PostLoad

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 170 · function

```
void UE::MeshPartition::UMeshPartitionDefinition::PostLoad()
```

AST · строки 170–180

```
172 Вызывает Super::PostLoad()
174 Ветка препроцессора — #if WITH_EDITOR
175   Если (GetLinkerCustomVersion(MeshPartition::FCustomVersion::GUID) < MeshPartition::FCustomVersion::BuildVariantCleanup)
177     Записывает в CompiledSectionBuildVariants значение BuildVariants_DEPRECATED
```

<a id="sym-261690"></a>

## UE::MeshPartition::UMeshPartitionDefinition::PostEditChangeProperty

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 183 · function

```
void UE::MeshPartition::UMeshPartitionDefinition::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 183–188

```
185 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
187 Вызывает OnDefinitionModified.Broadcast(InPropertyChangedEvent.GetMemberPropertyName(), InPropertyChangedEvent.GetPropertyName())
```

<a id="sym-261691"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantByName

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 190 · function

```
const MeshPartition::FCompiledSectionBuildVariant & UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantByName(const FName & BuildVariantName) const
```

Границы Ctags · строки 190–210

```
192 Объявляет — TConstArrayView<MeshPartition::FCompiledSectionBuildVariant> BuildVariantArray = GetCompiledSectionBuildVariants();
193 Вызывает check(BuildVariantArray.Num() > 0)
195 Перебор — for (const MeshPartition::FCompiledSectionBuildVariant& BuildVariant : BuildVariantArray)
197   Если (BuildVariant.Name == BuildVariantName)
200     Возвращает BuildVariant
204 Вызывает UE_LOGF(LogMegaMesh, Warning, "MegaMeshDefinition '%ls' could not find Build Variant named '%ls' -- using first BuildVariant '%ls' instead", *this->GetName(), *BuildVariantName.ToString(), *BuildVariantArray[0].Name.ToString())
209 Возвращает BuildVariantArray[0]
```

<a id="sym-261692"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantNamesForCurrentEditorPreview

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 212 · function

```
TArray<FName> UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantNamesForCurrentEditorPreview(const FName & InPreviewPlatformName,ITargetPlatform * PreviewPlatform) const
```

AST · строки 212–238

```
214 Объявляет — auto GetAggregatedBuildVariantNames = [](const TArray<FName> BuildVariantNames) { return FString::JoinBy(BuildVariantNames, TEXT(", "), [](const FName& VariantName) { return VariantName.ToString(); }); };
223 Если (PreviewPlatform)
225   Объявляет — TArray<FName> BuildVariantNames = GetCompiledSectionBuildVariantNamesForPlatform(PreviewPlatform);
227   Вызывает UE_LOGF(LogMegaMesh, Verbose, " - mapped PreviewPlatform %ls to platform [%ls,%ls] (BuildVariants: %ls)", *InPreviewPlatformName.ToString(), *PreviewPlatform->PlatformName(), *PreviewPlatform->IniPlatformName(), *GetAggregatedBuildVariantNames(BuildVariantNames))
228   Возвращает MoveTemp(BuildVariantNames)
232 Объявляет — FName TargetPlatformName = FPlatformProperties::PlatformName();
233 Объявляет — FName IniPlatformName = FPlatformProperties::IniPlatformName();
234 Объявляет — TArray<FName> BuildVariantNames = GetCompiledSectionBuildVariantNamesForPlatform(TargetPlatformName, IniPlatformName);
236 Вызывает UE_LOGF(LogMegaMesh, Verbose, " - no preview platform active, using current platform: %ls (BuildVariants: %ls)", *TargetPlatformName.ToString(), *GetAggregatedBuildVariantNames(BuildVariantNames))
237 Возвращает MoveTemp(BuildVariantNames)
```

<a id="sym-261693"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantNamesForCurrentEditorPreview::__anon01a5412a0102

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 215 · function

```
UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantNamesForCurrentEditorPreview::__anon01a5412a0102(const TArray<FName> BuildVariantNames)
```

Лямбда AST · строки 215–220

```
214 Захват лямбды — []
216 Возвращает FString::JoinBy(BuildVariantNames, TEXT(", "), [](const FName& VariantName) { return VariantName.ToString(); })
```

<a id="sym-261694"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantNamesForCurrentEditorPreview::__anon01a5412a0102::__anon01a5412a0202

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 217 · function

```
UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantNamesForCurrentEditorPreview::__anon01a5412a0102::__anon01a5412a0202(const FName& VariantName)
```

Лямбда AST · строки 217–219

```
216 Захват лямбды — []
218 Возвращает VariantName.ToString()
```

<a id="sym-261695"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantNamesForPlatforms

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 240 · function

```
TArray<FName> UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantNamesForPlatforms(TArray<ITargetPlatform * > TargetPlatforms) const
```

AST · строки 240–254

```
242 Объявляет — TArray<FName> Result;
244 Перебор — for (ITargetPlatform* TargetPlatform : TargetPlatforms)
246   Объявляет — TArray<FName> BuildVariantNames = GetCompiledSectionBuildVariantNamesForPlatform(TargetPlatform);
247   Перебор — for (const FName& BuildVariantName : BuildVariantNames)
249     Вызывает Result.AddUnique(BuildVariantName)
253 Возвращает Result
```

<a id="sym-261696"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantNamesForPlatform

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 256 · function

```
TArray<FName> UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantNamesForPlatform(const ITargetPlatform * TargetPlatform) const
```

AST · строки 256–261

```
258 Объявляет — const FName TargetPlatformName = FName(TargetPlatform->PlatformName());
259 Объявляет — const FName IniPlatformName = FName(TargetPlatform->IniPlatformName());
260 Возвращает GetCompiledSectionBuildVariantNamesForPlatform(TargetPlatformName, IniPlatformName)
```

<a id="sym-261697"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantNamesForPlatform

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 263 · function

```
TArray<FName> UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantNamesForPlatform(const FName & InPlatformName,const FName & InIniPlatformName) const
```

AST · строки 263–297

```
265 Объявляет — TArray<FName> Result;
266 Объявляет — TConstArrayView<MeshPartition::FCompiledSectionBuildVariant> BuildVariantArray = GetCompiledSectionBuildVariants();
268 Вызывает check(BuildVariantArray.Num() > 0)
271 Объявляет — const MeshPartition::FRuntimeSettings& PlatformRuntimeSettings = PerPlatformRuntimeSettings.PerPlatform.Contains(InPlatformName) ? PerPlatformRuntimeSettings.GetValueForPlatform(InPlatformName) : PerPlatformRuntimeSettings.GetValueForPlatform(InIniPlatformName);
277 Перебор — for (const MeshPartition::FCompiledSectionBuildVariant& BuildVariant : BuildVariantArray)
279   Если (PlatformRuntimeSettings.BuildVariantNames.Find(BuildVariant.Name) != INDEX_NONE)
281     Вызывает Result.Emplace(BuildVariant.Name)
285 Если (Result.IsEmpty())
287   Вызывает UE_LOGF(LogMegaMesh, Verbose, "Could not determine the Build Variants from MegaMeshDefinition '%ls' for platform [%ls, %ls] -- will fallback to use the first build variant instead (%ls)", *this->GetName(), *InPlatformName.ToString(), *InIniPlatformName.ToString(), *BuildVariantArray[0].Name.ToString())
293   Вызывает Result.Emplace(BuildVariantArray[0].Name)
296 Возвращает Result
```

<a id="sym-261698"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetAllCompiledSectionBuildVariantNames

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 299 · function

```
TArray<FName> UE::MeshPartition::UMeshPartitionDefinition::GetAllCompiledSectionBuildVariantNames() const
```

AST · строки 299–310

```
301 Объявляет — TArray<FName> Result;
303 Объявляет — TConstArrayView<MeshPartition::FCompiledSectionBuildVariant> BuildVariantArray = GetCompiledSectionBuildVariants();
304 Перебор — for (const MeshPartition::FCompiledSectionBuildVariant& BuildVariant : BuildVariantArray)
306   Вызывает Result.Emplace(BuildVariant.Name)
309 Возвращает Result
```

<a id="sym-261699"></a>

## UE::MeshPartition::UMeshPartitionDefinition::OnObjectModified

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 312 · function

```
void UE::MeshPartition::UMeshPartitionDefinition::OnObjectModified(UObject * InObject)
```

AST · строки 312–320

```
314 Объявляет — UTransformerPipeline* TransformerPipeline = Cast<UTransformerPipeline>(InObject);
316 Если ((TransformerPipeline != nullptr) && (PreviewSectionBuildVariant.TransformerPipeline == TransformerPipeline))
318   Вызывает OnDefinitionModified.Broadcast(GET_MEMBER_NAME_CHECKED(UMeshPartitionDefinition, PreviewSectionBuildVariant), GET_MEMBER_NAME_CHECKED(FCommonBuildVariant, TransformerPipeline))
```

<a id="sym-261700"></a>

## UE::MeshPartition::UMeshPartitionDefinition::ResolveValue

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 324 · function

```
bool UE::MeshPartition::UMeshPartitionDefinition::ResolveValue(FName EntryName,int32 & OutValue,int32 DefaultValue) const
```

AST · строки 324–335

```
326 Записывает в OutValue значение GetChannelMap().FindChannel(EntryName)
328 Если (OutValue == INDEX_NONE)
330   Записывает в OutValue значение DefaultValue
331   Возвращает false
334 Возвращает true
```

<a id="sym-261701"></a>

## UE::MeshPartition::UMeshPartitionDefinition::ForEachEntry

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionDefinition.cpp, строка 337 · function

```
void UE::MeshPartition::UMeshPartitionDefinition::ForEachEntry(TFunctionRef<void (FName Name,int32 Value)> Iterator) const
```

AST · строки 337–345

```
339 Объявляет — int32 Index = 0;
340 Перебор — for (FName Name : GetChannelMap().GetChannels())
342   Вызывает Iterator(Name, Index)
343   Операция — Index++
```

<a id="sym-261702"></a>

## UE::MeshPartition::FGridSettings::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionGridSettings.cpp, строка 9 · function

```
void UE::MeshPartition::FGridSettings::GatherDependencies(IDependencyInterface & InOutDependencies) const
```

AST · строки 9–16

```
11 Обновляет InOutDependencies операцией += с CellSize
12 Обновляет InOutDependencies операцией += с bIs2D
13 Обновляет InOutDependencies операцией += с WorldOriginOffset.X
14 Обновляет InOutDependencies операцией += с WorldOriginOffset.Y
15 Обновляет InOutDependencies операцией += с WorldOriginOffset.Z
```

<a id="sym-261703"></a>

## UE::MeshPartition::operator <<

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionGridSettings.cpp, строка 18 · function

```
FArchive & UE::MeshPartition::operator <<(FArchive & Ar,FGridSettings & InOutSettings)
```

Границы Ctags · строки 18–24

```
20 Операция — Ar << InOutSettings.CellSize
21 Операция — Ar << InOutSettings.bIs2D
22 Операция — Ar << InOutSettings.WorldOriginOffset
23 Возвращает Ar
```

<a id="sym-261704"></a>

## UE::MeshPartition::IsMaterialCacheEnabled

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMaterialCacheCommon.cpp, строка 11 · function

```
bool UE::MeshPartition::IsMaterialCacheEnabled(UWorld * World)
```

Границы Ctags · строки 11–24

```
13 Объявляет — EShaderPlatform ShaderPlatform;
14 Если (World)
16   Записывает в ShaderPlatform значение GetFeatureLevelShaderPlatform_Checked(World->GetFeatureLevel())
18 Иначе
20   Записывает в ShaderPlatform значение GetMaxShaderPlatformChecked()
23 Возвращает IsMaterialCacheEnabled(ShaderPlatform)
```

<a id="sym-261705"></a>

## UE::MeshPartition::UpdateMaterialCacheTextures

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMaterialCacheCommon.cpp, строка 26 · function

```
void UE::MeshPartition::UpdateMaterialCacheTextures(USceneComponent * Owner,UMaterialInterface * Material,const FIntPoint & TileCount,TArray<TObjectPtr<UMaterialCacheVirtualTexture>> & Textures)
```

Границы Ctags · строки 26–59

```
34 Перебор — for (TObjectPtr<UMaterialCacheVirtualTexture> VirtualTexture : Textures)
36   Вызывает VirtualTexture->Unregister()
37   Вызывает VirtualTexture->ReleaseResource()
40 Вызывает Textures.Empty()
43 Объявляет — const FMaterialCachedExpressionData& ExpressionData = Material->GetCachedExpressionData();
46 Перебор — for (TObjectPtr<UMaterialCacheVirtualTextureTag> Tag : ExpressionData.MaterialCacheTags)
48   Объявляет — UMaterialCacheVirtualTexture* VirtualTexture = NewObject<UMaterialCacheVirtualTexture>(Owner->GetOuter());
49   Записывает в VirtualTexture->OwningComponent значение Owner
50   Записывает в VirtualTexture->Tag значение Tag
51   Записывает в VirtualTexture->TileCount значение TileCount
54   Записывает в VirtualTexture->bSharedShading значение true
56   Вызывает VirtualTexture->UpdateResource()
57   Вызывает Textures.Add(VirtualTexture)
```

<a id="sym-261706"></a>

## UE::MeshPartition::MegaMeshMeshDataLocals::AtomicIncrement

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 27 · function

```
void UE::MeshPartition::MegaMeshMeshDataLocals::AtomicIncrement(IntType & Value,std::memory_order MemoryOrder)
```

AST · строки 27–34

```
29 Ветка препроцессора — #if defined(__cpp_lib_atomic_ref)
30   Вызывает std::atomic_ref<IntType>(Value).fetch_add(1, MemoryOrder)
31   Ветка препроцессора — #else
32     Вызывает FPlatformAtomics::InterlockedIncrement(&Value)
```

<a id="sym-261707"></a>

## UE::MeshPartition::FMeshData::AppendVertex

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 37 · function

```
int UE::MeshPartition::FMeshData::AppendVertex(const FVector3d & InPosition)
```

AST · строки 37–81

```
40 Если (FreeVertices.Num() != 0)
42   Вызывает checkSlow(Algo::IsHeap(FreeVertices))
44   Объявляет — int VertexID = -1;
45   Вызывает FreeVertices.HeapPop(VertexID, EAllowShrinking::No)
46   Вызывает ensure(VertexRefCount[VertexID] == INVALID_REF_COUNT)
48   Записывает в Vertices[VertexID] значение InPosition
49   Записывает в VertexRefCount[VertexID] значение 0
50   Записывает в ChannelUVs[VertexID] значение FVector2f::ZeroVector
53   Перебор — for (TArray<FVector2f>& UVChannel : SourceUVChannels)
55     Записывает в UVChannel[VertexID] значение FVector2f::ZeroVector
58   Перебор — for (TPair<FName, TArray<float>>& Channel : WeightLayers)
60     Записывает в Channel.Value[VertexID] значение 0.
63   Возвращает VertexID
65 Объявляет — const int VertexID = Vertices.Add(InPosition);
66 Вызывает ChannelUVs.Add(FVector2f::ZeroVector)
67 Вызывает VertexRefCount.Add(0)
68 Вызывает Normals.Add(FVector3f(0, 0, 1.))
70 Перебор — for (TArray<FVector2f>& UVChannel : SourceUVChannels)
72   Вызывает UVChannel.Add(FVector2f::ZeroVector)
76 Перебор — for (TPair<FName, TArray<float>>& Channel : WeightLayers)
78   Вызывает Channel.Value.Add({})
80 Возвращает VertexID
```

<a id="sym-261708"></a>

## UE::MeshPartition::FMeshData::AppendTriangle

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 83 · function

```
int UE::MeshPartition::FMeshData::AppendTriangle(const Geometry::FIndex3i & InTriangle)
```

AST · строки 83–110

```
85 Цикл — for (int Index = 0; Index < 3; ++Index)
87   Вызывает ensure(IsVertex(InTriangle[Index]))
88   Вызывает ensure(VertexRefCount[InTriangle[Index]] != INVALID_REF_COUNT)
89   Операция — ++VertexRefCount[InTriangle[Index]]
92 Если (FreeTriangles.Num() != 0)
94   Вызывает checkSlow(Algo::IsHeap(FreeTriangles))
96   Объявляет — int TriangleID = - 1;
97   Вызывает FreeTriangles.HeapPop(TriangleID, EAllowShrinking::No)
99   Записывает в Triangles[TriangleID] значение InTriangle
100   Записывает в TriangleRefCount[TriangleID] значение 1
102   Возвращает TriangleID
105 Объявляет — const int TriangleID = Triangles.Add(InTriangle);
106 Вызывает BaseIDLayer.Add({})
107 Вызывает TriangleRefCount.Add(1)
109 Возвращает TriangleID
```

<a id="sym-261709"></a>

## UE::MeshPartition::FMeshData::RecomputeNormals

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 112 · function

```
void UE::MeshPartition::FMeshData::RecomputeNormals(const bool bRequireDeterministicNormals)
```

AST · строки 112–117

```
114 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::FMeshData::RecomputeNormals)
116 Вызывает Geometry::MeshNormals::ComputeVertexNormals<FMeshData, TArray<FVector3f>>(*this, Normals, bRequireDeterministicNormals)
```

<a id="sym-261710"></a>

## UE::MeshPartition::FMeshData::SummarizeUVRegion

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 119 · function

```
void UE::MeshPartition::FMeshData::SummarizeUVRegion()
```

AST · строки 119–129

```
121 Записывает в UVRegion.Min значение FVector2f(FLT_MAX, FLT_MAX)
122 Записывает в UVRegion.Max значение FVector2f(-FLT_MAX, -FLT_MAX)
124 Перебор — for (int32_t VertexIndex : VertexIndicesItr())
126   Записывает в UVRegion.Min значение FVector2f::Min(UVRegion.Min, GetChannelUV(VertexIndex))
127   Записывает в UVRegion.Max значение FVector2f::Max(UVRegion.Max, GetChannelUV(VertexIndex))
```

<a id="sym-261711"></a>

## UE::MeshPartition::FMeshData::GetTriNormal

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 131 · function

```
FVector3d UE::MeshPartition::FMeshData::GetTriNormal(int InTriangleID) const
```

AST · строки 131–136

```
133 Объявляет — FVector3d V0, V1, V2;
134 Вызывает GetTriVertices(InTriangleID, V0, V1, V2)
135 Возвращает Geometry::VectorUtil::Normal(V0, V1, V2)
```

<a id="sym-261712"></a>

## UE::MeshPartition::FMeshData::GetBounds

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 138 · function

```
Geometry::FAxisAlignedBox3d UE::MeshPartition::FMeshData::GetBounds(bool bParallel) const
```

AST · строки 138–160

```
140 Объявляет — TArray<Geometry::FAxisAlignedBox3d> Chunks;
141 Вызывает ParallelForWithTaskContext(Chunks, MaxVertexID(), [&](Geometry::FAxisAlignedBox3d& Chunk, int VertexID) { if (!IsVertex(VertexID)) { return; } Chunk.Contain(GetVertex(VertexID)); }, bParallel ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread )
154 Объявляет — Geometry::FAxisAlignedBox3d Result;
155 Перебор — for (const Geometry::FAxisAlignedBox3d& Chunk : Chunks)
157   Вызывает Result.Contain(Chunk)
159 Возвращает Result
```

<a id="sym-261713"></a>

## UE::MeshPartition::FMeshData::GetBounds::__anonfe87ec080102

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 143 · function

```
UE::MeshPartition::FMeshData::GetBounds::__anonfe87ec080102(Geometry::FAxisAlignedBox3d& Chunk, int VertexID)
```

Лямбда AST · строки 143–150

```
142 Захват лямбды — [&]
144 Если (!IsVertex(VertexID))
146   Завершает вызов без значения
149 Вызывает Chunk.Contain(GetVertex(VertexID))
```

<a id="sym-261714"></a>

## UE::MeshPartition::FMeshData::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 162 · function

```
void UE::MeshPartition::FMeshData::Serialize(FArchive & Ar)
```

AST · строки 162–232

```
164 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshData::Serialize)
167 Если (Ar.IsObjectReferenceCollector())
169   Завершает вызов без значения
172 Операция — Ar << Vertices
173 Операция — Ar << Triangles
174 Операция — Ar << Normals
175 Операция — Ar << WeightLayers
176 Операция — Ar << ChannelUVs
177 Операция — Ar << SourceUVChannels
178 Операция — Ar << BaseIDLayer
179 Операция — Ar << FreeTriangles
180 Операция — Ar << UVRegion
182 Если (Ar.IsLoading())
184   Вызывает checkSlow(Algo::IsHeap(FreeTriangles))
187   Вызывает VertexRefCount.SetNumUninitialized(Vertices.Num())
188   Вызывает TriangleRefCount.SetNumUninitialized(Triangles.Num())
192   Цикл — for (int Index = 0; Index < VertexRefCount.Num(); ++Index)
194     Записывает в VertexRefCount[Index] значение 0
199   Цикл — for (int Index = 0; Index < TriangleRefCount.Num(); ++Index)
201     Записывает в TriangleRefCount[Index] значение 1
204   Перебор — for (int FreeTriangle : FreeTriangles)
206     Записывает в TriangleRefCount[FreeTriangle] значение INVALID_REF_COUNT
209   Вызывает ParallelFor(MaxTriangleID(), [&](int TriangleID) { if (!IsTriangle(TriangleID)) { return; } const Geometry::FIndex3i& Triangle = Triangles[TriangleID]; for (int Index = 0; Index < 3; ++Index) { MegaMeshMeshDataLocals::AtomicIncrement(VertexRefCount[Triangle[Index]], std::memory_order_relaxed); } })
223   Цикл — for (int VertexID = 0; VertexID < Vertices.Num(); ++VertexID)
225     Если (!HasTriangle(VertexID))
227       Вызывает FreeVertices.HeapPush(VertexID)
228       Записывает в VertexRefCount[VertexID] значение INVALID_REF_COUNT
```

<a id="sym-261715"></a>

## UE::MeshPartition::FMeshData::Serialize::__anonfe87ec080202

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 210 · function

```
UE::MeshPartition::FMeshData::Serialize::__anonfe87ec080202(int TriangleID)
```

Лямбда AST · строки 210–221

```
209 Захват лямбды — [&]
211 Если (!IsTriangle(TriangleID))
213   Завершает вызов без значения
216 Объявляет — const Geometry::FIndex3i& Triangle = Triangles[TriangleID];
217 Цикл — for (int Index = 0; Index < 3; ++Index)
219   Вызывает MegaMeshMeshDataLocals::AtomicIncrement(VertexRefCount[Triangle[Index]], std::memory_order_relaxed)
```

<a id="sym-261716"></a>

## UE::MeshPartition::FMeshData::MergeVertexPairs

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 234 · function

```
void UE::MeshPartition::FMeshData::MergeVertexPairs(TConstArrayView<TPair<int,int>> InMergePairs,TOptional<TConstArrayView<int>> InTriangleFilter)
```

AST · строки 234–374

```
236 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::FMeshData::MergeVertexPairs)
238 Операция — using FTrianglesArray = TArray<int, TInlineAllocator<8>>;
240 Объявляет — TMap<int, FTrianglesArray> VertexToTriangle;
241 Объявляет — auto MapVertexToTriangle = [this, &VertexToTriangle](int VertexID, int TriangleID) { FTrianglesArray& TrianglesA = VertexToTriangle.FindOrAdd(VertexID, {}); TrianglesA.Add(TriangleID); };
247 Если (InTriangleFilter.IsSet())
249   Перебор — for (int TriangleID : InTriangleFilter.GetValue())
251     Объявляет — const Geometry::FIndex3i Triangle = GetTriangle(TriangleID);
252     Вызывает MapVertexToTriangle(Triangle.A, TriangleID)
253     Вызывает MapVertexToTriangle(Triangle.B, TriangleID)
254     Вызывает MapVertexToTriangle(Triangle.C, TriangleID)
257 Иначе
265   Объявляет — TSet<int> VerticesOfInterest;
266   Вызывает VerticesOfInterest.Reserve(InMergePairs.Num())
267   Перебор — for (const TPair<int, int>& MergePair : InMergePairs)
269     Объявляет — const int DiscardVID = MergePair.Value;
270     Вызывает VerticesOfInterest.Add(DiscardVID)
273   Объявляет — FCriticalSection CriticalSection;
274   Вызывает ParallelFor(MaxTriangleID(), [&](int TriangleID) { const Geometry::FIndex3i Triangle = GetTriangle(TriangleID); for (int Index = 0; Index < 3; ++Index) { if (VerticesOfInterest.Contains(Triangle[Index])) { FScopeLock Lock(&CriticalSection); MapVertexToTriangle(Triangle[Index], TriangleID); } } })
292 Объявляет — TSet<int32> VidsToCheckLater;
294 Перебор — for (const TPair<int, int>& MergePair : InMergePairs)
296   Объявляет — const int KeepVID = MergePair.Key;
297   Объявляет — const int DiscardVID = MergePair.Value;
300   Если (!IsVertex(KeepVID) || !IsVertex(DiscardVID))
302     Переходит к следующей итерации — continue;
305   Если (!ensure(KeepVID != DiscardVID))
307     Переходит к следующей итерации — continue;
310   Если (!ensure(VertexToTriangle.Contains(DiscardVID)))
312     Переходит к следующей итерации — continue;
315   Объявляет — const FTrianglesArray& TrianglesToFix = VertexToTriangle[DiscardVID];
317   Перебор — for (int TriangleID : TrianglesToFix)
320     Если (!IsTriangle(TriangleID))
322       Переходит к следующей итерации — continue;
325     Объявляет — Geometry::FIndex3i& Triangle = Triangles[TriangleID];
334     Если (Triangle.Contains(KeepVID))
336       Цикл — for (int SubIdx = 0; SubIdx < 3; ++SubIdx)
338         Вызывает VidsToCheckLater.Add(Triangle[SubIdx])
340       Вызывает RemoveTriangle(TriangleID, /*bRemoveUnusedVertices=*/ false)
341       Переходит к следующей итерации — continue;
344     Цикл — for (int Index = 0; Index < 3; ++Index)
346       Если (Triangle[Index] == DiscardVID)
348         Операция — --VertexRefCount[DiscardVID]
349         Операция — ++VertexRefCount[KeepVID]
351         Записывает в Triangle[Index] значение KeepVID
352         Выходит из ближайшего цикла или switch — break;
358   Перебор — for (int TriangleID : TrianglesToFix)
360     Вызывает MapVertexToTriangle(KeepVID, TriangleID)
362   Вызывает VertexToTriangle.Remove(DiscardVID)
364   Вызывает RemoveVertex(DiscardVID)
367 Перебор — for (int32 Vid : VidsToCheckLater)
369   Если (VertexRefCount.IsValidIndex(Vid) && VertexRefCount[Vid] == 0)
371     Вызывает RemoveVertex(Vid)
```

<a id="sym-261717"></a>

## UE::MeshPartition::FMeshData::MergeVertexPairs::__anonfe87ec080302

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 242 · function

```
UE::MeshPartition::FMeshData::MergeVertexPairs::__anonfe87ec080302(int VertexID, int TriangleID)
```

Лямбда AST · строки 242–245

```
241 Захват лямбды — [this, &VertexToTriangle]
243 Объявляет — FTrianglesArray& TrianglesA = VertexToTriangle.FindOrAdd(VertexID, {});
244 Вызывает TrianglesA.Add(TriangleID)
```

<a id="sym-261718"></a>

## UE::MeshPartition::FMeshData::MergeVertexPairs::__anonfe87ec080402

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 275 · function

```
UE::MeshPartition::FMeshData::MergeVertexPairs::__anonfe87ec080402(int TriangleID)
```

Лямбда AST · строки 275–285

```
274 Захват лямбды — [&]
276 Объявляет — const Geometry::FIndex3i Triangle = GetTriangle(TriangleID);
277 Цикл — for (int Index = 0; Index < 3; ++Index)
279   Если (VerticesOfInterest.Contains(Triangle[Index]))
281     Объявляет — FScopeLock Lock(&CriticalSection);
282     Вызывает MapVertexToTriangle(Triangle[Index], TriangleID)
```

<a id="sym-261719"></a>

## UE::MeshPartition::FMeshData::AppendDynamicMesh

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 376 · function

```
void UE::MeshPartition::FMeshData::AppendDynamicMesh(const Geometry::FDynamicMesh3 & InOtherMesh,const FTransform & InRelativeTransform,int InNewBaseID,TSet<int> * OutMergeBoundaryVertices)
```

AST · строки 376–463

```
378 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::FMeshData::AppendDynamicMesh)
380 Объявляет — TMap<int, int> VertexMap;
381 Вызывает VertexMap.Reserve(InOtherMesh.VertexCount())
382 Вызывает ReserveAdditionalVertices(InOtherMesh.VertexCount())
383 Перебор — for (int FromVID : InOtherMesh.VertexIndicesItr())
385   Объявляет — const FVector3d Vertex = InOtherMesh.GetVertex(FromVID);
386   Объявляет — const int ToVID = AppendVertex(InRelativeTransform.TransformPosition(Vertex));
387   Вызывает VertexMap.Add(FromVID, ToVID)
390 Вызывает ReserveAdditionalTriangles(InOtherMesh.TriangleCount())
391 Перебор — for (int FromTID : InOtherMesh.TriangleIndicesItr())
393   Объявляет — const Geometry::FIndex3i FromTriangle = InOtherMesh.GetTriangle(FromTID);
394   Объявляет — Geometry::FIndex3i Triangle;
395   Записывает в Triangle.A значение VertexMap[FromTriangle.A]
396   Записывает в Triangle.B значение VertexMap[FromTriangle.B]
397   Записывает в Triangle.C значение VertexMap[FromTriangle.C]
398   Объявляет — const int TriangleID = AppendTriangle(Triangle);
400   Если (InNewBaseID != INDEX_NONE)
402     Вызывает SetBaseID(TriangleID, InNewBaseID)
406 Если (InOtherMesh.Attributes())
408   Объявляет — const int32 NumUVLayers = InOtherMesh.Attributes()->NumUVLayers();
409   Вызывает GrowSourceUVChannelsTo(NumUVLayers)
411   Цикл — for (int32 UVLayerIdx = 0; UVLayerIdx < FMath::Min(NumUVLayers, MAX_SOURCE_UV_CHANNELS); ++UVLayerIdx)
413     Если (const Geometry::FDynamicMeshUVOverlay* UVLayer = InOtherMesh.Attributes()->GetUVLayer(UVLayerIdx))
415       Перебор — for (int ElementID : UVLayer->ElementIndicesItr())
417         Объявляет — const int VID = UVLayer->GetParentVertex(ElementID);
418         Если (VID != INDEX_NONE)
420           Вызывает SetVertexUV(VertexMap[VID], UVLayer->GetElement(ElementID), UVLayerIdx)
426   Если (const Geometry::FDynamicMeshNormalOverlay* SectionNormalLayer = InOtherMesh.Attributes()->PrimaryNormals())
428     Перебор — for (int ElementID : SectionNormalLayer->ElementIndicesItr())
430       Объявляет — const int VID = SectionNormalLayer->GetParentVertex(ElementID);
431       Если (VID != INDEX_NONE)
433         Вызывает SetVertexNormal(VertexMap[VID], SectionNormalLayer->GetElement(ElementID))
438   Цикл — for (int WeightLayerIndex = 0; WeightLayerIndex < InOtherMesh.Attributes()->NumWeightLayers(); ++WeightLayerIndex)
440     Объявляет — const Geometry::FDynamicMeshWeightAttribute* WeightLayer = InOtherMesh.Attributes()->GetWeightLayer(WeightLayerIndex);
441     Вызывает InitializeWeightLayer(WeightLayer->GetName())
443     Перебор — for (int FromVID : InOtherMesh.VertexIndicesItr())
445       Объявляет — float WeightLayerValue = 0.;
446       Вызывает WeightLayer->GetValue(FromVID, &WeightLayerValue)
447       Вызывает SetWeightLayerValue(WeightLayer->GetName(), VertexMap[FromVID], WeightLayerValue)
452 Если (OutMergeBoundaryVertices)
454   Перебор — for (int EdgeID : InOtherMesh.BoundaryEdgeIndicesItr())
456     Объявляет — Geometry::FDynamicMesh3::FEdge Edge = InOtherMesh.GetEdge(EdgeID);
457     Цикл — for (int Index = 0; Index < 2; ++Index)
459       Вызывает OutMergeBoundaryVertices->Add(VertexMap[Edge.Vert[Index]])
```

<a id="sym-261720"></a>

## UE::MeshPartition::FMeshData::WeldCoincidentVertices

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 465 · function

```
void UE::MeshPartition::FMeshData::WeldCoincidentVertices(TConstArrayView<TPair<int,int>> InVertexSourcePairs)
```

AST · строки 465–506

```
467 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::FMeshData::WeldCoincidentVertices)
469 Объявляет — TSet<TPair<int, int>> MergePairs;
470 Объявляет — FCriticalSection CriticalSection;
471 Вызывает ParallelFor(InVertexSourcePairs.Num(), [&](int Index) { const int VertexID = InVertexSourcePairs[Index].Key; const int SourceID = InVertexSourcePairs[Index].Value; ensure(IsVertex(VertexID)); const FVector3d VertexPos = GetVertex(VertexID); for (const TPair<int, int>& OtherVertex : InVertexSourcePairs) { const int OtherVertexID = OtherVertex.Key; const int OtherSourceID = OtherVertex.Value; if (VertexID == OtherVertexID || SourceID == OtherSourceID) { continue; } const FVector3d OtherVertexPos = GetVertex(OtherVertexID); if (VertexPos.Equals(OtherVertexPos, 1.e-4f)) { FScopeLock Lock(&CriticalSection); if (VertexID > OtherVertexID) { MergePairs.Add({ OtherVertexID, VertexID }); } else { MergePairs.Add({ VertexID, OtherVertexID }); } } } })
505 Вызывает MergeVertexPairs(MergePairs.Array(), {})
```

<a id="sym-261721"></a>

## UE::MeshPartition::FMeshData::WeldCoincidentVertices::__anonfe87ec080502

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 472 · function

```
UE::MeshPartition::FMeshData::WeldCoincidentVertices::__anonfe87ec080502(int Index)
```

Лямбда AST · строки 472–503

```
471 Захват лямбды — [&]
473 Объявляет — const int VertexID = InVertexSourcePairs[Index].Key;
474 Объявляет — const int SourceID = InVertexSourcePairs[Index].Value;
475 Вызывает ensure(IsVertex(VertexID))
476 Объявляет — const FVector3d VertexPos = GetVertex(VertexID);
478 Перебор — for (const TPair<int, int>& OtherVertex : InVertexSourcePairs)
480   Объявляет — const int OtherVertexID = OtherVertex.Key;
481   Объявляет — const int OtherSourceID = OtherVertex.Value;
483   Если (VertexID == OtherVertexID || SourceID == OtherSourceID)
485     Переходит к следующей итерации — continue;
488   Объявляет — const FVector3d OtherVertexPos = GetVertex(OtherVertexID);
490   Если (VertexPos.Equals(OtherVertexPos, 1.e-4f))
492     Объявляет — FScopeLock Lock(&CriticalSection);
493     Если (VertexID > OtherVertexID)
495       Вызывает MergePairs.Add({ OtherVertexID, VertexID })
497     Иначе
499       Вызывает MergePairs.Add({ VertexID, OtherVertexID })
```

<a id="sym-261722"></a>

## UE::MeshPartition::FMeshData::ConvertToDynamicMesh

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 508 · function

```
void UE::MeshPartition::FMeshData::ConvertToDynamicMesh(Geometry::FDynamicMesh3 & OutDynamicMesh) const
```

AST · строки 508–664

```
510 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::FMeshData::ConvertToDynamicMesh)
512 Вызывает checkSlow(CheckValidity())
514 Вызывает OutDynamicMesh.Clear()
516 Вызывает OutDynamicMesh.EnableAttributes()
517 Вызывает OutDynamicMesh.Attributes()->SetNumNormalLayers(1)
518 Вызывает OutDynamicMesh.Attributes()->SetNumWeightLayers(WeightLayers.Num())
520 Объявляет — const int32 NumSourceUVChannels = GetNumSourceUVChannels();
521 Объявляет — const int32 NumUVChannels = GetNumUVChannels();
522 Вызывает OutDynamicMesh.Attributes()->SetNumUVLayers(GetNumUVChannels())
524 Объявляет — int CurrentWeightLayerIndex = 0;
525 Объявляет — TMap<FName, Geometry::FDynamicMeshWeightAttribute*> ResultWeightLayers;
526 Перебор — for (const TPair<FName, TArray<float>>& WeightLayer : WeightLayers)
528   Объявляет — Geometry::FDynamicMeshWeightAttribute* ResultWeightLayer = OutDynamicMesh.Attributes()->GetWeightLayer(CurrentWeightLayerIndex++);
529   Вызывает ResultWeightLayer->SetName(WeightLayer.Key)
530   Вызывает ResultWeightLayers.Add(WeightLayer.Key, ResultWeightLayer)
533 Объявляет — TMap<int, int> VertexMap;
535 Объявляет — Geometry::FDynamicMeshNormalOverlay* NormalOverlay = OutDynamicMesh.Attributes()->PrimaryNormals();
537 Объявляет — TArray<Geometry::FDynamicMeshUVOverlay*> UVOverlays;
538 Вызывает UVOverlays.Reserve(NumUVChannels)
539 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumUVChannels; ++ChannelIdx)
541   Вызывает UVOverlays.Add(OutDynamicMesh.Attributes()->GetUVLayer(ChannelIdx))
546 Объявляет — auto CopyPerVertexAttributes = [this, &UVOverlays, NormalOverlay, NumSourceUVChannels, &ResultWeightLayers] (int32 SourceVID, int32 TargetVID, bool bUnsafe) { const FVector2f ChannelUV = GetChannelUV(SourceVID); UVOverlays[0]->InsertElement(TargetVID, &ChannelUV.X, bUnsafe); for (int32 ChannelIdx = 0; ChannelIdx < NumSourceUVChannels; ++ChannelIdx) { const FVector2f UV = GetVertexUV(SourceVID, ChannelIdx); UVOverlays[ChannelIdx + SOURCE_UV_OFFSET]->InsertElement(TargetVID, &UV.X, bUnsafe); } const FVector3f Normal = GetVertexNormal(SourceVID); NormalOverlay->InsertElement(TargetVID, &Normal.X, bUnsafe); for (const TPair<FName, TArray<float>>& WeightLayer : WeightLayers) { ResultWeightLayers[WeightLayer.Key]->SetNewValue(TargetVID, &WeightLayer.Value[SourceVID]); } };
567 Вызывает OutDynamicMesh.BeginUnsafeVerticesInsert()
568 Вызывает NormalOverlay->BeginUnsafeElementsInsert()
569 Перебор — for (Geometry::FDynamicMeshUVOverlay* UVOverlay : UVOverlays)
571   Вызывает UVOverlay->BeginUnsafeElementsInsert()
573 Перебор — for (int VertexIndex : VertexIndicesItr())
575   Объявляет — Geometry::FVertexInfo VertexInfo;
576   Записывает в VertexInfo.Position значение Vertices[VertexIndex]
578   Вызывает OutDynamicMesh.InsertVertex(VertexIndex, VertexInfo, true)
579   Вызывает VertexMap.Add(VertexIndex, VertexIndex)
581   Вызывает CopyPerVertexAttributes(VertexIndex, VertexIndex, /* bUnsafe = */ true)
583 Вызывает OutDynamicMesh.EndUnsafeVerticesInsert()
584 Вызывает NormalOverlay->EndUnsafeElementsInsert()
585 Перебор — for (Geometry::FDynamicMeshUVOverlay* UVOverlay : UVOverlays)
587   Вызывает UVOverlay->EndUnsafeElementsInsert()
590 Вызывает OutDynamicMesh.BeginUnsafeTrianglesInsert()
591 Объявляет — int32 NumUninsertableTriangles = 0;
592 Объявляет — int32 NumDuplicatedVertices = 0;
593 Перебор — for (int TriangleIndex : TriangleIndicesItr())
595   Объявляет — const Geometry::FIndex3i Triangle = Triangles[TriangleIndex];
597   Объявляет — Geometry::FIndex3i ResultTriangle(VertexMap[Triangle.A], VertexMap[Triangle.B], VertexMap[Triangle.C]);
599   Объявляет — Geometry::EMeshResult InsertResult = OutDynamicMesh.InsertTriangle(TriangleIndex, ResultTriangle, 0, /* bUnsafe = */ true);
601   Если (InsertResult == Geometry::EMeshResult::Failed_WouldCreateNonmanifoldEdge)
605     Объявляет — bool bDuplicate[3] = { false, false, false };
606     Цикл — for (int32 PrevCorner = 2, Corner = 0; Corner < 3; PrevCorner = Corner++)
608       Объявляет — const int32 EID = OutDynamicMesh.FindEdge(ResultTriangle[PrevCorner], ResultTriangle[Corner]);
609       Если (EID != Geometry::FDynamicMesh3::InvalidID && OutDynamicMesh.IsBoundaryEdge(EID) == false)
611         Записывает в bDuplicate[PrevCorner] значение true
612         Записывает в bDuplicate[Corner] значение true
616     Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
618       Если (!bDuplicate[Corner])
620         Переходит к следующей итерации — continue;
622       Объявляет — const int32 SourceVID = Triangle[Corner];
624       Объявляет — const int32 NewVID = OutDynamicMesh.AppendVertex(Vertices[SourceVID]);
625       Записывает в ResultTriangle[Corner] значение NewVID
626       Операция — ++NumDuplicatedVertices
629       Вызывает CopyPerVertexAttributes(SourceVID, NewVID, /* bUnsafe = */ false)
632     Записывает в InsertResult значение OutDynamicMesh.InsertTriangle(TriangleIndex, ResultTriangle, 0, /* bUnsafe = */ true)
635   Если (InsertResult != Geometry::EMeshResult::Ok)
638     Операция — ++NumUninsertableTriangles
639     Переходит к следующей итерации — continue;
643   Перебор — for (Geometry::FDynamicMeshUVOverlay* UVOverlay : UVOverlays)
645     Вызывает UVOverlay->SetTriangle(TriangleIndex, ResultTriangle)
647   Вызывает NormalOverlay->SetTriangle(TriangleIndex, ResultTriangle)
649 Вызывает OutDynamicMesh.EndUnsafeTrianglesInsert()
651 Если (NumDuplicatedVertices > 0 || NumUninsertableTriangles > 0)
653   Вызывает UE_LOGF(LogMegaMesh, Warning, "FMeshData::ConvertToDynamicMesh: duplicated %d vertex/vertices to resolve non-manifold triangles; %d of %d source triangles still could not be represented (degenerate or duplicate) and were skipped.", NumDuplicatedVertices, NumUninsertableTriangles, TriangleCount())
659 Перебор — for (Geometry::FDynamicMeshUVOverlay* UVOverlay : UVOverlays)
661   Вызывает UVOverlay->FreeUnusedElements(nullptr)
663 Вызывает NormalOverlay->FreeUnusedElements(nullptr)
```

<a id="sym-261723"></a>

## UE::MeshPartition::FMeshData::ConvertToDynamicMesh::__anonfe87ec080602

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 548 · function

```
UE::MeshPartition::FMeshData::ConvertToDynamicMesh::__anonfe87ec080602(int32 SourceVID, int32 TargetVID, bool bUnsafe)
```

Лямбда AST · строки 548–565

```
546 Захват лямбды — [this, &UVOverlays, NormalOverlay, NumSourceUVChannels, &ResultWeightLayers]
549 Объявляет — const FVector2f ChannelUV = GetChannelUV(SourceVID);
550 Вызывает UVOverlays[0]->InsertElement(TargetVID, &ChannelUV.X, bUnsafe)
552 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumSourceUVChannels; ++ChannelIdx)
554   Объявляет — const FVector2f UV = GetVertexUV(SourceVID, ChannelIdx);
555   Вызывает UVOverlays[ChannelIdx + SOURCE_UV_OFFSET]->InsertElement(TargetVID, &UV.X, bUnsafe)
558 Объявляет — const FVector3f Normal = GetVertexNormal(SourceVID);
559 Вызывает NormalOverlay->InsertElement(TargetVID, &Normal.X, bUnsafe)
561 Перебор — for (const TPair<FName, TArray<float>>& WeightLayer : WeightLayers)
563   Вызывает ResultWeightLayers[WeightLayer.Key]->SetNewValue(TargetVID, &WeightLayer.Value[SourceVID])
```

<a id="sym-261724"></a>

## UE::MeshPartition::FMeshData::ConvertToMeshDescription

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 666 · function

```
void UE::MeshPartition::FMeshData::ConvertToMeshDescription(FMeshDescription & OutMeshDescription) const
```

AST · строки 666–749

```
668 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::FMeshData::ConvertToMeshDescription)
670 Вызывает checkSlow(CheckValidity())
672 Вызывает OutMeshDescription.Empty()
674 Объявляет — FMeshDescriptionBuilder Builder;
675 Вызывает Builder.SetMeshDescription(&OutMeshDescription)
677 Вызывает Builder.SuspendMeshDescriptionIndexing()
680 Объявляет — const int32 NumSourceUVChannels = GetNumSourceUVChannels();
682 Объявляет — const int32 TotalUVLayers = GetNumUVChannels();
683 Вызывает Builder.SetNumUVLayers(TotalUVLayers)
685 Вызывает Builder.ReserveNewVertices(VertexCount())
687 Вызывает Builder.ReserveNewUVs(VertexCount(), CHANNEL_UV_INDEX)
688 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumSourceUVChannels; ++ChannelIdx)
690   Вызывает Builder.ReserveNewUVs(VertexCount(), ChannelIdx + SOURCE_UV_OFFSET)
693 Объявляет — TArray<FVertexID> VertexMapping;
694 Вызывает VertexMapping.SetNum(MaxVertexID())
696 Объявляет — int NextVertexID = 0;
697 Перебор — for (int VertexID : VertexIndicesItr())
699   Записывает в VertexMapping[VertexID] значение Builder.AppendVertex(GetVertex(VertexID))
702 Объявляет — FPolygonGroupID ZeroGroupID = Builder.AppendPolygonGroup();
704 Перебор — for (int TriangleID : TriangleIndicesItr())
706   Объявляет — Geometry::FIndex3i Triangle = GetTriangle(TriangleID);
708   Объявляет — FVertexInstanceID TriVertInstances[3];
709   Цикл — for (int Index = 0; Index < 3; ++Index)
711     Объявляет — const FVertexID Vertex = VertexMapping[Triangle[Index]];
712     Записывает в TriVertInstances[Index] значение Builder.AppendInstance(Vertex)
715   Объявляет — const FTriangleID NewTriangle = Builder.AppendTriangle(TriVertInstances[0], TriVertInstances[1], TriVertInstances[2], ZeroGroupID);
718   Объявляет — FUVID UVIDs[3] = {};
720   Цикл — for (int Index = 0; Index < 3; ++Index)
722     Объявляет — const FVector2f ChannelUV = GetChannelUV(Triangle[Index]);
723     Записывает в UVIDs[Index] значение Builder.AppendUV(FVector2D(ChannelUV), CHANNEL_UV_INDEX)
726   Вызывает Builder.AppendUVTriangle(NewTriangle, UVIDs[0], UVIDs[1], UVIDs[2], CHANNEL_UV_INDEX)
729   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumSourceUVChannels; ++ChannelIdx)
731     Объявляет — FUVID UVIDs[3] = {};
733     Цикл — for (int Index = 0; Index < 3; ++Index)
735       Записывает в UVIDs[Index] значение Builder.AppendUV(FVector2D(GetVertexUV(Triangle[Index], ChannelIdx)), ChannelIdx + SOURCE_UV_OFFSET)
738     Вызывает Builder.AppendUVTriangle(NewTriangle, UVIDs[0], UVIDs[1], UVIDs[2], ChannelIdx + SOURCE_UV_OFFSET)
741   Цикл — for (int Index = 0; Index < 3; ++Index)
743     Объявляет — const FVector Normal = FVector(GetVertexNormal(Triangle[Index]));
744     Вызывает Builder.SetInstanceNormal(TriVertInstances[Index], Normal)
748 Вызывает Builder.ResumeMeshDescriptionIndexing()
```

<a id="sym-261725"></a>

## UE::MeshPartition::FMeshData::ConvertToTriMeshCollisionData

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 756 · function

```
bool UE::MeshPartition::FMeshData::ConvertToTriMeshCollisionData(FTriMeshCollisionData * CollisionData) const
```

AST · строки 756–842

```
758 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshData::ConvertToTriMeshCollisionData)
759 Вызывает check(CollisionData)
764 Объявляет — constexpr bool bSimplifyCustomMeshCollisionData = false;
765 Если (bSimplifyCustomMeshCollisionData)
767   Объявляет — double Time = 0.0;
768   Объявляет — FDurationTimer Timer(Time);
769   Вызывает Timer.Start()
771   Объявляет — Geometry::FAxisAlignedBox3d Bounds;
773   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GetBounds)
774   Записывает в Bounds значение GetBounds(false)
777   Объявляет — double MaxDim = FMath::Max(FMath::Max(Bounds.Width(), Bounds.Height()), Bounds.Depth());
778   Объявляет — double TargetEdgeLength = MaxDim * CVarCustomMeshPhysicsEdgeLimit.GetValueOnGameThread();
780   Объявляет — const FMeshData* SrcMesh = this;
782   Объявляет — UE::Geometry::TMeshWrapperAdapterd<const MeshPartition::FMeshData> InputAdapter(SrcMesh);
783   Объявляет — UE::Geometry::MeshClusterSimplify::FResultMeshAdapter ResultAdapter;
786   Вызывает CollisionData->Vertices.Reserve(Vertices.Num() / 2)
787   Вызывает CollisionData->Indices.Reserve(Triangles.Num() / 2)
788   Записывает в ResultAdapter.AppendVertex значение [CollisionData](FVector3d V) -> int32 { return CollisionData->Vertices.Add(FVector3f(V)); }
789   Записывает в ResultAdapter.Clear значение [CollisionData]() { CollisionData->Vertices.Empty(); CollisionData->Indices.Empty(); }
790   Записывает в ResultAdapter.GetVertex значение [CollisionData](int32 VID) -> FVector3d { return (FVector3d)CollisionData->Vertices[VID]; }
791   Записывает в ResultAdapter.AppendTriangle значение [CollisionData](UE::Geometry::FIndex3i T)-> int32 { FTriIndices TI; TI.v0 = T.A; TI.v1 = T.B; TI.v2 = T.C; return CollisionData->Indices.Add(TI); }
799   Записывает в ResultAdapter.GetTriangle значение [CollisionData](int32 TID) -> UE::Geometry::FIndex3i { FTriIndices TI = CollisionData->Indices[TID]; return { TI.v0, TI.v1, TI.v2 }; }
805   Объявляет — UE::Geometry::MeshClusterSimplify::FSimplifyOptions SimplifyOptions;
806   Вызывает SimplifyOptions.PreserveEdges.SetSeamConstraints(UE::Geometry::MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Free)
807   Записывает в SimplifyOptions.bTransferAttributes значение false
808   Записывает в SimplifyOptions.TargetEdgeLength значение TargetEdgeLength
810   Объявляет — bool bRet = UE::Geometry::MeshClusterSimplify::Simplify(InputAdapter, ResultAdapter, SimplifyOptions);
811   Вызывает ensure(bRet)
813   Вызывает Timer.Stop()
814   Объявляет — float ReducedVertPct = 100.0f * (float)CollisionData->Vertices.Num() / (float)Vertices.Num();
815   Объявляет — float ReducedTriPct = 100.0f * (float)CollisionData->Indices.Num() / (float)Triangles.Num();
816   Вызывает UE_LOGF(LogMegaMesh, Display, "FCustomMeshData: Prepared simplified collision data with edge length %f, %.2f seconds, Initial: %d verts / %d tris, Simplified: %d (%.1f%%) verts / %d (%.1f%%) tris", SimplifyOptions.TargetEdgeLength, Time, Vertices.Num(), Triangles.Num(), CollisionData->Vertices.Num(), ReducedVertPct, CollisionData->Indices.Num(), ReducedTriPct)
819 Иначе
822   Вызывает CollisionData->Vertices.Reserve(Vertices.Num())
823   Вызывает Algo::Transform(Vertices, CollisionData->Vertices, [](const FVector3d& VertexD) { return FVector3f(VertexD); })
825   Вызывает CollisionData->Indices.Reserve(Triangles.Num())
826   Вызывает Algo::Transform(Triangles, CollisionData->Indices, [](const UE::Geometry::FIndex3i& Tri) { FTriIndices Result; Result.v0 = Tri.A; Result.v1 = Tri.B; Result.v2 = Tri.C; return Result; })
835   Вызывает UE_LOGF(LogMegaMesh, Verbose, "FCustomMeshData: Prepared collision data. %d verts / %d tris", Vertices.Num(), Triangles.Num())
838 Записывает в CollisionData->bFastCook значение true
839 Записывает в CollisionData->bDisableActiveEdgePrecompute значение true
841 Возвращает true
```

<a id="sym-261726"></a>

## UE::MeshPartition::FMeshData::ConvertToTriMeshCollisionData::__anonfe87ec080702

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 788 · function

```
int32 UE::MeshPartition::FMeshData::ConvertToTriMeshCollisionData::__anonfe87ec080702(FVector3d V)
```

Лямбда AST · строки 788–788

```
788 Захват лямбды — [CollisionData]
788 Возвращает CollisionData->Vertices.Add(FVector3f(V))
```

<a id="sym-261727"></a>

## UE::MeshPartition::FMeshData::ConvertToTriMeshCollisionData::__anonfe87ec080802

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 789 · function

```
UE::MeshPartition::FMeshData::ConvertToTriMeshCollisionData::__anonfe87ec080802()
```

Лямбда AST · строки 789–789

```
789 Захват лямбды — [CollisionData]
789 Вызывает CollisionData->Vertices.Empty()
789 Вызывает CollisionData->Indices.Empty()
```

<a id="sym-261728"></a>

## UE::MeshPartition::FMeshData::ConvertToTriMeshCollisionData::__anonfe87ec080902

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 790 · function

```
FVector3d UE::MeshPartition::FMeshData::ConvertToTriMeshCollisionData::__anonfe87ec080902(int32 VID)
```

Лямбда AST · строки 790–790

```
790 Захват лямбды — [CollisionData]
790 Возвращает (FVector3d)CollisionData->Vertices[VID]
```

<a id="sym-261729"></a>

## UE::MeshPartition::FMeshData::ConvertToTriMeshCollisionData::__anonfe87ec080a02

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 792 · function

```
int32 UE::MeshPartition::FMeshData::ConvertToTriMeshCollisionData::__anonfe87ec080a02(UE::Geometry::FIndex3i T)
```

Лямбда AST · строки 792–798

```
791 Захват лямбды — [CollisionData]
793 Объявляет — FTriIndices TI;
794 Записывает в TI.v0 значение T.A
795 Записывает в TI.v1 значение T.B
796 Записывает в TI.v2 значение T.C
797 Возвращает CollisionData->Indices.Add(TI)
```

<a id="sym-261730"></a>

## UE::MeshPartition::FMeshData::ConvertToTriMeshCollisionData::__anonfe87ec080b02

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 800 · function

```
UE::Geometry::FIndex3i UE::MeshPartition::FMeshData::ConvertToTriMeshCollisionData::__anonfe87ec080b02(int32 TID)
```

Лямбда AST · строки 800–803

```
799 Захват лямбды — [CollisionData]
801 Объявляет — FTriIndices TI = CollisionData->Indices[TID];
802 Возвращает { TI.v0, TI.v1, TI.v2 }
```

<a id="sym-261731"></a>

## UE::MeshPartition::FMeshData::ConvertToTriMeshCollisionData::__anonfe87ec080c02

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 823 · function

```
UE::MeshPartition::FMeshData::ConvertToTriMeshCollisionData::__anonfe87ec080c02(const FVector3d& VertexD)
```

Лямбда AST · строки 823–823

```
823 Захват лямбды — []
823 Возвращает FVector3f(VertexD)
```

<a id="sym-261732"></a>

## UE::MeshPartition::FMeshData::ConvertToTriMeshCollisionData::__anonfe87ec080d02

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 827 · function

```
UE::MeshPartition::FMeshData::ConvertToTriMeshCollisionData::__anonfe87ec080d02(const UE::Geometry::FIndex3i& Tri)
```

Лямбда AST · строки 827–833

```
826 Захват лямбды — []
828 Объявляет — FTriIndices Result;
829 Записывает в Result.v0 значение Tri.A
830 Записывает в Result.v1 значение Tri.B
831 Записывает в Result.v2 значение Tri.C
832 Возвращает Result
```

<a id="sym-261733"></a>

## UE::MeshPartition::FMeshData::GetVersionKey

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionMeshData.cpp, строка 844 · function

```
FGuid UE::MeshPartition::FMeshData::GetVersionKey()
```

AST · строки 844–848

```
846 Объявляет — static FGuid VersionKey(TEXT("26ce0266-fdc7-4759-aee9-6692b6b79f93"));
847 Возвращает VersionKey
```

<a id="sym-261734"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogMegaMesh)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-261735"></a>

## UE::MeshPartition::FMeshPartitionModule::StartupModule

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionModule.cpp, строка 13 · function

```
void UE::MeshPartition::FMeshPartitionModule::StartupModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-261736"></a>

## UE::MeshPartition::FMeshPartitionModule::ShutdownModule

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionModule.cpp, строка 17 · function

```
void UE::MeshPartition::FMeshPartitionModule::ShutdownModule()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-261737"></a>

## UE::MeshPartition::UMeshPartitionStaticMeshComponent::UMeshPartitionStaticMeshComponent

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionStaticMeshComponent.cpp, строка 7 · function

```
UE::MeshPartition::UMeshPartitionStaticMeshComponent::UMeshPartitionStaticMeshComponent(const FObjectInitializer & ObjectInitializer)
```

Выполняет присваивание bLumenHeightfield из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7–10

```
9 Записывает в bLumenHeightfield значение true
```

<a id="sym-261738"></a>

## UE::MeshPartition::UMeshPartitionStaticMeshComponent::OnRegister

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionStaticMeshComponent.cpp, строка 12 · function

```
void UE::MeshPartition::UMeshPartitionStaticMeshComponent::OnRegister()
```

Передаёт управление Super::OnRegister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает Super::OnRegister()
```

<a id="sym-261739"></a>

## UE::MeshPartition::UMeshPartitionStaticMeshComponent::OnUnregister

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionStaticMeshComponent.cpp, строка 17 · function

```
void UE::MeshPartition::UMeshPartitionStaticMeshComponent::OnUnregister()
```

Передаёт управление Super::OnUnregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает Super::OnUnregister()
```

<a id="sym-261740"></a>

## UE::MeshPartition::MakeTransformerUnit

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionTransformer.cpp, строка 16 · function

```
FTransformerUnit UE::MeshPartition::MakeTransformerUnit(AActor * InSection,TSharedPtr<const FMeshData> InMesh,bool bInRecomputeNormals,bool bInRecomputeTangents)
```

AST · строки 16–19

```
18 Возвращает FTransformerUnit{InSection, MoveTemp(InMesh), bInRecomputeNormals, bInRecomputeTangents}
```

<a id="sym-261741"></a>

## UE::MeshPartition::GetSectionChecked

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionTransformer.cpp, строка 21 · function

```
AActor * UE::MeshPartition::GetSectionChecked(const FTransformerUnit & InTransformerUnit)
```

AST · строки 21–28

```
23 Объявляет — AActor* Section = InTransformerUnit.Section.Get();
25 Вызывает ensureMsgf(Section != nullptr, TEXT("MeshPartition: transformer section actor was destroyed mid-build (undo/level-stream/world-browser); skipping unit."))
27 Возвращает Section
```

<a id="sym-261742"></a>

## UE::MeshPartition::FTransformerContext::~FTransformerContext

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionTransformer.cpp, строка 30 · function

```
UE::MeshPartition::FTransformerContext::~FTransformerContext()
```

AST · строки 30–45

```
32 Записывает в bWasCancelled значение true
34 Если (JoinTask.IsValid() && !JoinTask.IsCompleted())
36   Если (IsInGameThread())
38     Вызывает WaitOnGameThread(*this)
40   Иначе
42     Вызывает JoinTask.Wait()
```

<a id="sym-261743"></a>

## UE::MeshPartition::WaitOnGameThread

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionTransformer.cpp, строка 47 · function

```
void UE::MeshPartition::WaitOnGameThread(const FTransformerContext & InTransformerContext)
```

AST · строки 47–55

```
49 Объявляет — UE::Tasks::FTask WaitTask = UE::Tasks::Launch(TEXT("WaitOnGameThread_Task"), []() {}, UE::Tasks::Prerequisites(InTransformerContext.JoinTask), UE::Tasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::GameThreadNormalPri);
54 Вызывает WaitTask.Wait()
```

<a id="sym-261744"></a>

## UE::MeshPartition::WaitOnGameThread::__anonc13d44f40102

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionTransformer.cpp, строка 49 · function

```
UE::MeshPartition::WaitOnGameThread::__anonc13d44f40102()
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — []
49 Пустое тело функции.
```

<a id="sym-261745"></a>

## UE::MeshPartition::UTransformerPipeline::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartition/Private/MeshPartitionTransformerPipeline.cpp, строка 14 · function

```
void UE::MeshPartition::UTransformerPipeline::GatherDependencies(MeshPartition::IDependencyInterface & InDependencies) const
```

AST · строки 14–25

```
16 Перебор — for (const TInstancedStruct<UE::MeshPartition::FTransformer>& Transformer : Transformers)
18   Если (!Transformer.IsValid())
20     Переходит к следующей итерации — continue;
23   Вызывает Transformer.Get().GatherDependencies(InDependencies)
```

<a id="sym-261746"></a>

## UE::MeshPartition::AMeshPartition::AMeshPartition

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartition.h, строка 30 · prototype

```
UE_API UE::MeshPartition::AMeshPartition::AMeshPartition()
```

[Разбор связанной реализации](symbols-0262.md#sym-261554)

<a id="sym-261747"></a>

## UE::MeshPartition::AMeshPartition::PostEditChangeProperty

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartition.h, строка 34 · prototype

```
UE_API void UE::MeshPartition::AMeshPartition::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0262.md#sym-261555)

<a id="sym-261748"></a>

## UE::MeshPartition::AMeshPartition::PostLoad

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartition.h, строка 35 · prototype

```
UE_API void UE::MeshPartition::AMeshPartition::PostLoad()
```

[Разбор связанной реализации](symbols-0262.md#sym-261556)

<a id="sym-261749"></a>

## UE::MeshPartition::AMeshPartition::PostActorCreated

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartition.h, строка 36 · prototype

```
UE_API void UE::MeshPartition::AMeshPartition::PostActorCreated()
```

[Разбор связанной реализации](symbols-0262.md#sym-261557)

<a id="sym-261750"></a>

## UE::MeshPartition::AMeshPartition::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartition.h, строка 39 · prototype

```
UE_API void UE::MeshPartition::AMeshPartition::GatherDependencies(MeshPartition::IDependencyInterface & InDependencies) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261558)

Комментарий исходника

```
Adds dependencies on actor-level data (transform, etc.) that affect compiled section results.
```

<a id="sym-261751"></a>

## UE::MeshPartition::AMeshPartition::PostRegisterAllComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartition.h, строка 44 · prototype

```
UE_API void UE::MeshPartition::AMeshPartition::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0262.md#sym-261559)

Комментарий исходника

```
AActor Implementation
```

<a id="sym-261752"></a>

## UE::MeshPartition::AMeshPartition::PostUnregisterAllComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartition.h, строка 45 · prototype

```
UE_API void UE::MeshPartition::AMeshPartition::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-0262.md#sym-261560)

<a id="sym-261753"></a>

## UE::MeshPartition::AMeshPartition::GetMeshPartitionComponent

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartition.h, строка 48 · function

```
UMeshPartitionComponent * UE::MeshPartition::AMeshPartition::GetMeshPartitionComponent() const
```

AST · строки 48–48

```
48 Возвращает MegaMeshComponent
```

<a id="sym-261754"></a>

## UE::MeshPartition::AMeshPartition::SetMeshPartitionComponent

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartition.h, строка 49 · prototype

```
UE_API void UE::MeshPartition::AMeshPartition::SetMeshPartitionComponent(UMeshPartitionComponent * InMeshPartitionComponent)
```

[Разбор связанной реализации](symbols-0262.md#sym-261561)

<a id="sym-261755"></a>

## UE::MeshPartition::AMeshPartition::GetMeshPartitionDefinition

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartition.h, строка 52 · function

```
UMeshPartitionDefinition * UE::MeshPartition::AMeshPartition::GetMeshPartitionDefinition() const
```

AST · строки 52–52

```
52 Возвращает MegaMeshDefinition
```

<a id="sym-261756"></a>

## UE::MeshPartition::AMeshPartition::SetMeshPartitionDefinition

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartition.h, строка 53 · prototype

```
UE_API void UE::MeshPartition::AMeshPartition::SetMeshPartitionDefinition(UMeshPartitionDefinition * InMeshPartitionDefinition)
```

[Разбор связанной реализации](symbols-0262.md#sym-261562)

<a id="sym-261757"></a>

## UE::MeshPartition::AMeshPartition::WorldToLocal

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartition.h, строка 58 · prototype

```
UE_API FBox UE::MeshPartition::AMeshPartition::WorldToLocal(const FBox & InWorldBounds) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261563)

Комментарий исходника

```
World<->local AABB conversion against this actor's live transform.
Convention used by the build pipeline: cell coords / build mesh vertices are in
MeshPartition-local space; descriptor bounds and streaming bounds are in world space.
```

<a id="sym-261758"></a>

## UE::MeshPartition::AMeshPartition::LocalToWorld

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartition.h, строка 59 · prototype

```
UE_API FBox UE::MeshPartition::AMeshPartition::LocalToWorld(const FBox & InLocalBounds) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261564)

<a id="sym-261759"></a>

## UE::MeshPartition::AMeshPartition::GetTransientSectionAttachAnchor

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartition.h, строка 64 · function

```
USceneComponent * UE::MeshPartition::AMeshPartition::GetTransientSectionAttachAnchor() const
```

AST · строки 64–64

```
64 Возвращает TransientSectionAttachAnchor
```

<a id="sym-261760"></a>

## UE::MeshPartition::AMeshPartition::InitializeDefinition

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartition.h, строка 68 · prototype

```
void UE::MeshPartition::AMeshPartition::InitializeDefinition()
```

[Разбор связанной реализации](symbols-0262.md#sym-261565)

<a id="sym-261761"></a>

## UE::MeshPartition::Utils::ActorDesc::GetPropertyInt32

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionActorDescUtils.h, строка 12 · prototype

```
int32 UE::MeshPartition::Utils::ActorDesc::GetPropertyInt32(FPropertyPairsMap & PropertyPairsMap,const FName PropertyName,int32 DefaultValue)
```

[Разбор связанной реализации](symbols-0262.md#sym-261566)

Комментарий исходника

```
functions to work with typed properties
```

<a id="sym-261762"></a>

## UE::MeshPartition::Utils::ActorDesc::GetPropertyInt32

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionActorDescUtils.h, строка 13 · prototype

```
int32 UE::MeshPartition::Utils::ActorDesc::GetPropertyInt32(const FWorldPartitionActorDescInstance & InActorDescInstance,const FName PropertyName,int32 DefaultValue)
```

[Разбор связанной реализации](symbols-0262.md#sym-261567)

<a id="sym-261763"></a>

## UE::MeshPartition::Utils::ActorDesc::SetPropertyInt32

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionActorDescUtils.h, строка 14 · prototype

```
void UE::MeshPartition::Utils::ActorDesc::SetPropertyInt32(FPropertyPairsMap & PropertyPairsMap,const FName PropertyName,int32 NewValue)
```

[Разбор связанной реализации](symbols-0262.md#sym-261568)

<a id="sym-261764"></a>

## UE::MeshPartition::Utils::ActorDesc::IncrementPropertyInt32

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionActorDescUtils.h, строка 16 · prototype

```
int32 UE::MeshPartition::Utils::ActorDesc::IncrementPropertyInt32(FPropertyPairsMap & PropertyPairsMap,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0262.md#sym-261569)

<a id="sym-261765"></a>

## UE::MeshPartition::Utils::ActorDesc::SetPropertyGUID

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionActorDescUtils.h, строка 18 · prototype

```
void UE::MeshPartition::Utils::ActorDesc::SetPropertyGUID(FPropertyPairsMap & PropertyPairsMap,const FName PropertyName,const FGuid & NewValue)
```

[Разбор связанной реализации](symbols-0262.md#sym-261570)

<a id="sym-261766"></a>

## UE::MeshPartition::FChannelDesc::operator ==

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionChannel.h, строка 36 · function

```
bool UE::MeshPartition::FChannelDesc::operator ==(const FName & InOtherName) const
```

Результат определяет оператор == для левого операнда Name и правого операнда InOtherName.

AST · строки 36–36

```
36 Возвращает Name == InOtherName
```

<a id="sym-261767"></a>

## UE::MeshPartition::FChannelMap::GetNumChannels

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionChannel.h, строка 46 · function

```
int32 UE::MeshPartition::FChannelMap::GetNumChannels() const
```

Возвращает результат ChannelDescs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает ChannelDescs.Num()
```

<a id="sym-261768"></a>

## UE::MeshPartition::FChannelMap::GetChannelDescs

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionChannel.h, строка 47 · function

```
TArrayView<const MeshPartition::FChannelDesc> UE::MeshPartition::FChannelMap::GetChannelDescs() const
```

AST · строки 47–47

```
47 Возвращает ChannelDescs
```

<a id="sym-261769"></a>

## UE::MeshPartition::FChannelMap::GetChannels

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionChannel.h, строка 48 · prototype

```
UE_API TArray<FName> UE::MeshPartition::FChannelMap::GetChannels() const
```

[Разбор связанной реализации](symbols-0262.md#sym-261572)

<a id="sym-261770"></a>

## UE::MeshPartition::FChannelMap::FindChannel

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionChannel.h, строка 49 · prototype

```
UE_API int32 UE::MeshPartition::FChannelMap::FindChannel(FName InChannelName) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261573)

<a id="sym-261771"></a>

## UE::MeshPartition::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionChannel.h, строка 56 · prototype

```
void UE::MeshPartition::operator +=(MeshPartition::IDependencyInterface & Dependencies,const MeshPartition::FChannelMap & ChannelMap)
```

[Разбор связанной реализации](symbols-0262.md#sym-261574)

<a id="sym-261772"></a>

## UE::MeshPartition::FChannelPacking::SetCustomPrimitiveData

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionChannel.h, строка 125 · prototype

```
UE_API void UE::MeshPartition::FChannelPacking::SetCustomPrimitiveData(UPrimitiveComponent * InPrimitiveComponent,TConstArrayView<uint8> InChannelTable,const FVector2f & InChannelTexcoordDesc)
```

[Разбор связанной реализации](symbols-0262.md#sym-261576)

<a id="sym-261773"></a>

## UE::MeshPartition::FNameWrapper::FNameWrapper

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionChannel.h, строка 139 · prototype

```
UE::MeshPartition::FNameWrapper::FNameWrapper()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-261774"></a>

## UE::MeshPartition::FNameWrapper::FNameWrapper

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionChannel.h, строка 140 · function

```
UE::MeshPartition::FNameWrapper::FNameWrapper(const FName & NameIn)
```

AST · строки 140–140

```
140 Инициализирует — : Name(NameIn)
140 Пустое тело функции.
```

<a id="sym-261775"></a>

## UE::MeshPartition::FNameWrapper::SetName

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionChannel.h, строка 142 · function

```
void UE::MeshPartition::FNameWrapper::SetName(const FName & NameIn)
```

Выполняет присваивание Name из NameIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–142

```
142 Записывает в Name значение NameIn
```

<a id="sym-261776"></a>

## UE::MeshPartition::FNameWrapper::GetName

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionChannel.h, строка 143 · function

```
const FName & UE::MeshPartition::FNameWrapper::GetName() const
```

Границы Ctags · строки 143–143

```
143 Возвращает Name
```

<a id="sym-261777"></a>

## UE::MeshPartition::FNameWrapper::operator const FName&

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionChannel.h, строка 146 · function

```
UE::MeshPartition::FNameWrapper::operator const FName&() const
```

Границы Ctags · строки 146–146

```
146 Возвращает Name
```

<a id="sym-261778"></a>

## UE::MeshPartition::FNameWrapper::operator FName&

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionChannel.h, строка 147 · function

```
UE::MeshPartition::FNameWrapper::operator FName&()
```

Границы Ctags · строки 147–147

```
147 Возвращает Name
```

<a id="sym-261779"></a>

## UE::MeshPartition::FNameWrapper::operator =

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionChannel.h, строка 148 · function

```
FNameWrapper & UE::MeshPartition::FNameWrapper::operator =(const FName & NameIn)
```

Границы Ctags · строки 148–152

```
150 Вызывает SetName(NameIn)
151 Возвращает *this
```

<a id="sym-261780"></a>

## UE::MeshPartition::FNameWrapper::IsNone

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionChannel.h, строка 153 · function

```
bool UE::MeshPartition::FNameWrapper::IsNone() const
```

Возвращает результат Name.IsNone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает Name.IsNone()
```

<a id="sym-261781"></a>

## UE::MeshPartition::FNameWrapper::operator ==

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionChannel.h, строка 154 · function

```
bool UE::MeshPartition::FNameWrapper::operator ==(const FNameWrapper & Other)
```

Результат определяет оператор == для левого операнда Name и правого операнда Other.Name.

AST · строки 154–154

```
154 Возвращает Name == Other.Name
```

<a id="sym-261782"></a>

## UE::MeshPartition::FNameWrapper::SerializeFromMismatchedTag

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionChannel.h, строка 158 · prototype

```
UE_API bool UE::MeshPartition::FNameWrapper::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0262.md#sym-261575)

Комментарий исходника

```
~ Deserializes the value from a raw FName if that is what we replaced with this struct. Requires
~  a TStructOpsTypeTraits specialization for the derived type.
```

<a id="sym-261783"></a>

## UE::MeshPartition::FChannelName::FChannelName

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionChannel.h, строка 173 · prototype

```
UE::MeshPartition::FChannelName::FChannelName()
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-261784"></a>

## UE::MeshPartition::FChannelName::FChannelName

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionChannel.h, строка 174 · function

```
UE::MeshPartition::FChannelName::FChannelName(const FName & NameIn)
```

AST · строки 174–174

```
174 Инициализирует — : FNameWrapper(NameIn)
174 Пустое тело функции.
```

<a id="sym-261785"></a>

## UE::MeshPartition::FMeshPartitionCollisionData::FMeshPartitionCollisionData

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 31 · prototype

```
UE::MeshPartition::FMeshPartitionCollisionData::FMeshPartitionCollisionData()
```

[Разбор связанной реализации](symbols-0262.md#sym-261577)

<a id="sym-261786"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::GetBodySetup

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 40 · prototype

```
UBodySetup * UE::MeshPartition::UMeshPartitionCollisionComponent::GetBodySetup()
```

[Разбор связанной реализации](symbols-0262.md#sym-261590)

<a id="sym-261787"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::CalcBounds

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 41 · prototype

```
FBoxSphereBounds UE::MeshPartition::UMeshPartitionCollisionComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261579)

<a id="sym-261788"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::OnRegister

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 43 · prototype

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0262.md#sym-261580)

<a id="sym-261789"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::OnUnregister

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 44 · prototype

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0262.md#sym-261581)

<a id="sym-261790"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::SetCollisionData

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 47 · prototype

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::SetCollisionData(TSharedPtr<FMeshPartitionCollisionData> InCollisionData,FName CollisionProfileName,bool bRebuild=true)
```

[Разбор связанной реализации](symbols-0262.md#sym-261584)

<a id="sym-261791"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::RebuildIfNeeded

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 48 · prototype

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::RebuildIfNeeded(bool bAllowAsyncBuild)
```

[Разбор связанной реализации](symbols-0262.md#sym-261582)

<a id="sym-261792"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::GetMeshCollisionData

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 49 · function

```
TSharedPtr<const FMeshPartitionCollisionData> UE::MeshPartition::UMeshPartitionCollisionComponent::GetMeshCollisionData() const
```

AST · строки 49–49

```
49 Возвращает CollisionData
```

<a id="sym-261793"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::GetPhysicsTriMeshData

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 53 · prototype

```
bool UE::MeshPartition::UMeshPartitionCollisionComponent::GetPhysicsTriMeshData(struct FTriMeshCollisionData * CollisionData,bool InUseAllTriData)
```

[Разбор связанной реализации](symbols-0262.md#sym-261591)

Комментарий исходника

```
~ Begin Interface_CollisionDataProvider Interface
```

<a id="sym-261794"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::ContainsPhysicsTriMeshData

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 54 · prototype

```
bool UE::MeshPartition::UMeshPartitionCollisionComponent::ContainsPhysicsTriMeshData(bool InUseAllTriData) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261592)

<a id="sym-261795"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::GetTriMeshSizeEstimates

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 55 · prototype

```
bool UE::MeshPartition::UMeshPartitionCollisionComponent::GetTriMeshSizeEstimates(struct FTriMeshCollisionDataEstimates & OutTriMeshEstimates,bool bInUseAllTriData) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261593)

<a id="sym-261796"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::GetMeshId

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 56 · prototype

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::GetMeshId(FString & OutMeshId)
```

[Разбор связанной реализации](symbols-0262.md#sym-261594)

<a id="sym-261797"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::CreateSceneProxy

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 60 · prototype

```
FPrimitiveSceneProxy * UE::MeshPartition::UMeshPartitionCollisionComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0262.md#sym-261613)

<a id="sym-261798"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 61 · prototype

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0262.md#sym-261595)

<a id="sym-261799"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::CreateBodySetupHelper

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 64 · prototype

```
UBodySetup * UE::MeshPartition::UMeshPartitionCollisionComponent::CreateBodySetupHelper()
```

[Разбор связанной реализации](symbols-0262.md#sym-261589)

<a id="sym-261800"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::RebuildPhysicsData

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 65 · prototype

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::RebuildPhysicsData(bool bAllowAsyncBuild=true)
```

[Разбор связанной реализации](symbols-0262.md#sym-261586)

<a id="sym-261801"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::RebuildPhysicalMaterialData

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 66 · prototype

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::RebuildPhysicalMaterialData()
```

[Разбор связанной реализации](symbols-0262.md#sym-261585)

<a id="sym-261802"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::UpdateLocalBounds

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 67 · prototype

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::UpdateLocalBounds()
```

[Разбор связанной реализации](symbols-0262.md#sym-261583)

<a id="sym-261803"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::AbortPendingPhysicsCook

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 68 · prototype

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::AbortPendingPhysicsCook()
```

[Разбор связанной реализации](symbols-0262.md#sym-261588)

<a id="sym-261804"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::FinishPhysicsAsyncCook

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 69 · prototype

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::FinishPhysicsAsyncCook(bool bSuccess,UBodySetup * FinishedBodySetup)
```

[Разбор связанной реализации](symbols-0262.md#sym-261587)

<a id="sym-261805"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::GetCollisionMesh

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 72 · function

```
FTriMeshCollisionData * UE::MeshPartition::UMeshPartitionCollisionComponent::GetCollisionMesh()
```

AST · строки 72–75

```
74 Возвращает CollisionData.IsValid() ? CollisionData->Mesh.GetPtrOrNull() : nullptr
```

<a id="sym-261806"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::GetCollisionMesh

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 76 · function

```
const FTriMeshCollisionData * UE::MeshPartition::UMeshPartitionCollisionComponent::GetCollisionMesh() const
```

AST · строки 76–79

```
78 Возвращает CollisionData.IsValid() ? CollisionData->Mesh.GetPtrOrNull() : nullptr
```

<a id="sym-261807"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::GetNumMaterials

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 84 · prototype

```
int32 UE::MeshPartition::UMeshPartitionCollisionComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0262.md#sym-261615)

Комментарий исходника

```
UPrimitiveComponent materials methods -- only used to drive physical materials
TODO: These overrides could be removed if BodyInstance had a way to get complex collision materials without going through render materials
```

<a id="sym-261808"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::GetMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 85 · prototype

```
UMaterialInterface * UE::MeshPartition::UMeshPartitionCollisionComponent::GetMaterial(int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261614)

<a id="sym-261809"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::SetMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 88 · prototype

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0262.md#sym-261616)

Комментарий исходника

```
Note: Below material set/create methods are BP-exposed on UPrimitiveComponent, but don't make sense for our physics-only materials use case; do not call them
```

<a id="sym-261810"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::SetMaterialByName

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 89 · prototype

```
void UE::MeshPartition::UMeshPartitionCollisionComponent::SetMaterialByName(FName MaterialSlotName,class UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0262.md#sym-261617)

<a id="sym-261811"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::CreateAndSetMaterialInstanceDynamic

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 90 · prototype

```
UMaterialInstanceDynamic * UE::MeshPartition::UMeshPartitionCollisionComponent::CreateAndSetMaterialInstanceDynamic(int32 ElementIndex)
```

[Разбор связанной реализации](symbols-0262.md#sym-261618)

<a id="sym-261812"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::CreateAndSetMaterialInstanceDynamicFromMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 91 · prototype

```
UMaterialInstanceDynamic * UE::MeshPartition::UMeshPartitionCollisionComponent::CreateAndSetMaterialInstanceDynamicFromMaterial(int32 ElementIndex,class UMaterialInterface * Parent)
```

[Разбор связанной реализации](symbols-0262.md#sym-261619)

<a id="sym-261813"></a>

## UE::MeshPartition::UMeshPartitionCollisionComponent::CreateDynamicMaterialInstance

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCollisionComponent.h, строка 92 · prototype

```
UMaterialInstanceDynamic * UE::MeshPartition::UMeshPartitionCollisionComponent::CreateDynamicMaterialInstance(int32 ElementIndex,class UMaterialInterface * SourceMaterial,FName OptionalName)
```

[Разбор связанной реализации](symbols-0262.md#sym-261620)

<a id="sym-261814"></a>

## UE::MeshPartition::FCompiledSectionBuildInfo::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 138 · prototype

```
void UE::MeshPartition::FCompiledSectionBuildInfo::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0262.md#sym-261653)

<a id="sym-261815"></a>

## UE::MeshPartition::FCompiledSectionBuildInfo::operator ==

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 139 · prototype

```
bool UE::MeshPartition::FCompiledSectionBuildInfo::operator ==(const FCompiledSectionBuildInfo & Other) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261650)

<a id="sym-261816"></a>

## UE::MeshPartition::FCompiledSectionBuildInfo::TargetsSameCompiledSectionAs

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 140 · prototype

```
bool UE::MeshPartition::FCompiledSectionBuildInfo::TargetsSameCompiledSectionAs(const FCompiledSectionBuildInfo & Other) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261654)

<a id="sym-261817"></a>

## UE::MeshPartition::FCompiledSectionBuildInfo::SetMegaMeshDefinition

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 141 · prototype

```
bool UE::MeshPartition::FCompiledSectionBuildInfo::SetMegaMeshDefinition(const UMeshPartitionDefinition * Definition)
```

[Разбор связанной реализации](symbols-0262.md#sym-261651)

<a id="sym-261818"></a>

## UE::MeshPartition::FCompiledSectionBuildInfo::GetMegaMeshDefinition

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 142 · prototype

```
const UMeshPartitionDefinition * UE::MeshPartition::FCompiledSectionBuildInfo::GetMegaMeshDefinition() const
```

[Разбор связанной реализации](symbols-0262.md#sym-261652)

<a id="sym-261819"></a>

## UE::MeshPartition::FCompiledSectionBuildInfo::HasValidGridCellCoord

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 143 · function

```
bool UE::MeshPartition::FCompiledSectionBuildInfo::HasValidGridCellCoord() const
```

Результат определяет оператор != для левого операнда GridCellCoord и правого операнда InvalidGridCellCoord.

AST · строки 143–143

```
143 Возвращает GridCellCoord != InvalidGridCellCoord
```

<a id="sym-261820"></a>

## UE::MeshPartition::FCompiledSectionDescriptor::BuildFromActorDescInstance

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 157 · prototype

```
bool UE::MeshPartition::FCompiledSectionDescriptor::BuildFromActorDescInstance(const FWorldPartitionActorDescInstance & InActorDescInstance,FCompiledSectionDescriptor & OutCompiledSectionDescriptor)
```

[Разбор связанной реализации](symbols-0262.md#sym-261655)

Комментарий исходника

```
construct from the world partition actor desc properties
```

<a id="sym-261821"></a>

## UE::MeshPartition::ACompiledSection::ACompiledSection

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 170 · prototype

```
UE_API UE::MeshPartition::ACompiledSection::ACompiledSection()
```

[Разбор связанной реализации](symbols-0262.md#sym-261621)

<a id="sym-261822"></a>

## UE::MeshPartition::ACompiledSection::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 173 · prototype

```
UE_API void UE::MeshPartition::ACompiledSection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0262.md#sym-261622)

Комментарий исходника

```
UObject Implementation
```

<a id="sym-261823"></a>

## UE::MeshPartition::ACompiledSection::NeedsLoadForTargetPlatform

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 174 · prototype

```
UE_API bool UE::MeshPartition::ACompiledSection::NeedsLoadForTargetPlatform(const class ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261623)

<a id="sym-261824"></a>

## UE::MeshPartition::ACompiledSection::PreRegisterAllComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 178 · prototype

```
UE_API void UE::MeshPartition::ACompiledSection::PreRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0262.md#sym-261626)

Комментарий исходника

```
AActor Implementation
```

<a id="sym-261825"></a>

## UE::MeshPartition::ACompiledSection::PostRegisterAllComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 179 · prototype

```
UE_API void UE::MeshPartition::ACompiledSection::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0262.md#sym-261631)

<a id="sym-261826"></a>

## UE::MeshPartition::ACompiledSection::PostUnregisterAllComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 180 · prototype

```
UE_API void UE::MeshPartition::ACompiledSection::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-0262.md#sym-261632)

<a id="sym-261827"></a>

## UE::MeshPartition::ACompiledSection::IsRuntimeOnly

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 181 · function

```
bool UE::MeshPartition::ACompiledSection::IsRuntimeOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 181–181

```
181 Возвращает true
```

<a id="sym-261828"></a>

## UE::MeshPartition::ACompiledSection::CreateClassActorDesc

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 183 · prototype

```
UE_API TUniquePtr<FWorldPartitionActorDesc> UE::MeshPartition::ACompiledSection::CreateClassActorDesc() const
```

[Разбор связанной реализации](symbols-0262.md#sym-261633)

<a id="sym-261829"></a>

## UE::MeshPartition::ACompiledSection::GetActorDescProperties

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 184 · prototype

```
UE_API void UE::MeshPartition::ACompiledSection::GetActorDescProperties(FPropertyPairsMap & PropertyPairsMap) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261634)

<a id="sym-261830"></a>

## UE::MeshPartition::ACompiledSection::GetStreamingBounds

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 185 · prototype

```
UE_API void UE::MeshPartition::ACompiledSection::GetStreamingBounds(FBox & OutRuntimeBounds,FBox & OutEditorBounds) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261635)

<a id="sym-261831"></a>

## UE::MeshPartition::ACompiledSection::GetHLODRelevantComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 186 · prototype

```
UE_API TArray<UActorComponent * > UE::MeshPartition::ACompiledSection::GetHLODRelevantComponents() const
```

[Разбор связанной реализации](symbols-0262.md#sym-261636)

<a id="sym-261832"></a>

## UE::MeshPartition::ACompiledSection::GetMeshComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 190 · function

```
TArray<TObjectPtr<UMeshPartitionStaticMeshComponent>> & UE::MeshPartition::ACompiledSection::GetMeshComponents()
```

Границы Ctags · строки 190–190

```
190 Возвращает MeshComponents
```

<a id="sym-261833"></a>

## UE::MeshPartition::ACompiledSection::GetMeshComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 191 · function

```
const TArray<TObjectPtr<UMeshPartitionStaticMeshComponent>> & UE::MeshPartition::ACompiledSection::GetMeshComponents() const
```

Границы Ctags · строки 191–191

```
191 Возвращает MeshComponents
```

<a id="sym-261834"></a>

## UE::MeshPartition::ACompiledSection::GetCollisionComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 193 · function

```
TArray<TObjectPtr<UMeshPartitionCollisionComponent>> & UE::MeshPartition::ACompiledSection::GetCollisionComponents()
```

Границы Ctags · строки 193–193

```
193 Возвращает CollisionComponents
```

<a id="sym-261835"></a>

## UE::MeshPartition::ACompiledSection::GetCollisionComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 194 · function

```
const TArray<TObjectPtr<UMeshPartitionCollisionComponent>> & UE::MeshPartition::ACompiledSection::GetCollisionComponents() const
```

Границы Ctags · строки 194–194

```
194 Возвращает CollisionComponents
```

<a id="sym-261836"></a>

## UE::MeshPartition::ACompiledSection::GetStaticMeshes

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 196 · prototype

```
UE_API TArray<TObjectPtr<UStaticMesh>> UE::MeshPartition::ACompiledSection::GetStaticMeshes() const
```

[Разбор связанной реализации](symbols-0262.md#sym-261637)

<a id="sym-261837"></a>

## UE::MeshPartition::ACompiledSection::AddStaticMesh

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 197 · prototype

```
UE_API void UE::MeshPartition::ACompiledSection::AddStaticMesh(UStaticMesh * InStaticMesh,const FStaticMeshDescriptor & InDescriptor)
```

[Разбор связанной реализации](symbols-0262.md#sym-261638)

<a id="sym-261838"></a>

## UE::MeshPartition::ACompiledSection::AddCollisionComponent

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 199 · prototype

```
UE_API void UE::MeshPartition::ACompiledSection::AddCollisionComponent(UMeshPartitionCollisionComponent * InCollisionComponent)
```

[Разбор связанной реализации](symbols-0262.md#sym-261639)

<a id="sym-261839"></a>

## UE::MeshPartition::ACompiledSection::GetFarFieldMesh

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 201 · prototype

```
UE_API UStaticMesh * UE::MeshPartition::ACompiledSection::GetFarFieldMesh() const
```

[Разбор связанной реализации](symbols-0262.md#sym-261640)

<a id="sym-261840"></a>

## UE::MeshPartition::ACompiledSection::SetFarFieldMesh

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 202 · prototype

```
UE_API void UE::MeshPartition::ACompiledSection::SetFarFieldMesh(UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-0262.md#sym-261641)

<a id="sym-261841"></a>

## UE::MeshPartition::ACompiledSection::SetParent

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 204 · prototype

```
UE_API void UE::MeshPartition::ACompiledSection::SetParent(const AMeshPartition * InMegaMesh)
```

[Разбор связанной реализации](symbols-0262.md#sym-261642)

<a id="sym-261842"></a>

## UE::MeshPartition::ACompiledSection::GetParentMegaMesh

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 205 · prototype

```
UE_API AMeshPartition * UE::MeshPartition::ACompiledSection::GetParentMegaMesh() const
```

[Разбор связанной реализации](symbols-0262.md#sym-261643)

<a id="sym-261843"></a>

## UE::MeshPartition::ACompiledSection::SetMaterialInstance

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 207 · function

```
void UE::MeshPartition::ACompiledSection::SetMaterialInstance(UMaterialInstanceConstant * InMaterialInstance)
```

Выполняет присваивание MaterialInstance из InMaterialInstance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 207–207

```
207 Записывает в MaterialInstance значение InMaterialInstance
```

<a id="sym-261844"></a>

## UE::MeshPartition::ACompiledSection::GetMaterialInstance

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 208 · function

```
UMaterialInstanceConstant * UE::MeshPartition::ACompiledSection::GetMaterialInstance() const
```

AST · строки 208–208

```
208 Возвращает MaterialInstance
```

<a id="sym-261845"></a>

## UE::MeshPartition::ACompiledSection::SetChannelData

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 209 · prototype

```
UE_API void UE::MeshPartition::ACompiledSection::SetChannelData(TConstArrayView<uint8> InChannelTable,const FVector2f & InTexcoordDesc)
```

[Разбор связанной реализации](symbols-0262.md#sym-261644)

<a id="sym-261846"></a>

## UE::MeshPartition::ACompiledSection::SetChannelTexture

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 210 · prototype

```
UE_API void UE::MeshPartition::ACompiledSection::SetChannelTexture(UTexture * InChannelTexture)
```

[Разбор связанной реализации](symbols-0262.md#sym-261646)

<a id="sym-261847"></a>

## UE::MeshPartition::ACompiledSection::GetChannelTexture

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 211 · function

```
UTexture * UE::MeshPartition::ACompiledSection::GetChannelTexture()
```

AST · строки 211–211

```
211 Возвращает ChannelTexture
```

<a id="sym-261848"></a>

## UE::MeshPartition::ACompiledSection::GetChannelTable

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 212 · function

```
const TArray<uint8> & UE::MeshPartition::ACompiledSection::GetChannelTable() const
```

Границы Ctags · строки 212–212

```
212 Возвращает ChannelTable
```

<a id="sym-261849"></a>

## UE::MeshPartition::ACompiledSection::UpdateVirtualTextureSettings

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 213 · prototype

```
UE_API void UE::MeshPartition::ACompiledSection::UpdateVirtualTextureSettings()
```

[Разбор связанной реализации](symbols-0262.md#sym-261627)

<a id="sym-261850"></a>

## UE::MeshPartition::ACompiledSection::SetupChannelDataOnChildPrimitiveComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 214 · prototype

```
UE_API void UE::MeshPartition::ACompiledSection::SetupChannelDataOnChildPrimitiveComponents()
```

[Разбор связанной реализации](symbols-0262.md#sym-261628)

<a id="sym-261851"></a>

## UE::MeshPartition::ACompiledSection::SetMaterialCacheTileCount

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 216 · prototype

```
UE_API void UE::MeshPartition::ACompiledSection::SetMaterialCacheTileCount(const FIntPoint & TileCount)
```

[Разбор связанной реализации](symbols-0262.md#sym-261629)

<a id="sym-261852"></a>

## UE::MeshPartition::ACompiledSection::RecreateMaterialCacheTextures

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 217 · prototype

```
UE_API void UE::MeshPartition::ACompiledSection::RecreateMaterialCacheTextures()
```

[Разбор связанной реализации](symbols-0262.md#sym-261630)

<a id="sym-261853"></a>

## UE::MeshPartition::ACompiledSection::GetBuildInfo

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 222 · function

```
const MeshPartition::FCompiledSectionBuildInfo & UE::MeshPartition::ACompiledSection::GetBuildInfo() const
```

Границы Ctags · строки 222–222

```
222 Возвращает BuildInfo
```

<a id="sym-261854"></a>

## UE::MeshPartition::ACompiledSection::SetBuildInfo

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 223 · function

```
void UE::MeshPartition::ACompiledSection::SetBuildInfo(const MeshPartition::FCompiledSectionBuildInfo & InBuildInfo)
```

Выполняет присваивание BuildInfo из InBuildInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 223–223

```
223 Записывает в BuildInfo значение InBuildInfo
```

<a id="sym-261855"></a>

## UE::MeshPartition::ACompiledSection::SetIsPlaceholder

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 226 · function

```
void UE::MeshPartition::ACompiledSection::SetIsPlaceholder(bool bInIsPlaceholder)
```

Выполняет присваивание bIsPlaceholder из bInIsPlaceholder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 226–226

```
226 Записывает в bIsPlaceholder значение bInIsPlaceholder
```

<a id="sym-261856"></a>

## UE::MeshPartition::ACompiledSection::SetPlaceholderStreamingBounds

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 227 · function

```
void UE::MeshPartition::ACompiledSection::SetPlaceholderStreamingBounds(const FBox & Bounds)
```

AST · строки 227–227

```
227 Вызывает check(bIsPlaceholder)
227 Записывает в PlaceholderStreamingBounds значение Bounds
```

<a id="sym-261857"></a>

## UE::MeshPartition::ACompiledSection::IsPlaceholder

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 228 · function

```
bool UE::MeshPartition::ACompiledSection::IsPlaceholder() const
```

AST · строки 228–228

```
228 Возвращает bIsPlaceholder
```

<a id="sym-261858"></a>

## UE::MeshPartition::ACompiledSection::ShouldBeLoadedForPlatform

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 230 · prototype

```
UE_API bool UE::MeshPartition::ACompiledSection::ShouldBeLoadedForPlatform(const class ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261624)

<a id="sym-261859"></a>

## UE::MeshPartition::ACompiledSection::SetRuntimeVirtualTextures

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 233 · prototype

```
UE_API void UE::MeshPartition::ACompiledSection::SetRuntimeVirtualTextures(const TArray<TObjectPtr<URuntimeVirtualTexture>> & InRVTs)
```

[Разбор связанной реализации](symbols-0262.md#sym-261647)

<a id="sym-261860"></a>

## UE::MeshPartition::ACompiledSection::ForAllPrimitiveComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 236 · prototype

```
UE_API void UE::MeshPartition::ACompiledSection::ForAllPrimitiveComponents(TFunctionRef<bool (UPrimitiveComponent *)> InFunc) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261648)

<a id="sym-261861"></a>

## DEFINE_ACTORDESC_TYPE

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSection.h, строка 288 · prototype

```
DEFINE_ACTORDESC_TYPE(UE::MeshPartition::ACompiledSection,UE::MeshPartition::FCompiledSectionActorDesc)
```

[Одноимённые определения макроса](macros.md#macro-388)

<a id="sym-261862"></a>

## UE::MeshPartition::FCompiledSectionActorDesc::GetBuildInfo

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSectionActorDesc.h, строка 19 · function

```
const MeshPartition::FCompiledSectionBuildInfo & UE::MeshPartition::FCompiledSectionActorDesc::GetBuildInfo() const
```

Границы Ctags · строки 19–19

```
19 Возвращает BuildInfo
```

<a id="sym-261863"></a>

## UE::MeshPartition::FCompiledSectionActorDesc::GetFromActorDescInstance

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSectionActorDesc.h, строка 22 · prototype

```
const FCompiledSectionActorDesc * UE::MeshPartition::FCompiledSectionActorDesc::GetFromActorDescInstance(const FWorldPartitionActorDescInstance & InActorDescInstance)
```

[Разбор связанной реализации](symbols-0262.md#sym-261656)

Комментарий исходника

```
may return null if the actor desc is an older one before the custom ActorDesc for compiled sections was introduced
```

<a id="sym-261864"></a>

## UE::MeshPartition::FCompiledSectionActorDesc::Init

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSectionActorDesc.h, строка 26 · prototype

```
void UE::MeshPartition::FCompiledSectionActorDesc::Init(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0262.md#sym-261657)

Комментарий исходника

```
~ Begin FWorldPartitionActorDesc Interface.
```

<a id="sym-261865"></a>

## UE::MeshPartition::FCompiledSectionActorDesc::Equals

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSectionActorDesc.h, строка 27 · prototype

```
bool UE::MeshPartition::FCompiledSectionActorDesc::Equals(const FWorldPartitionActorDesc * Other) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261659)

<a id="sym-261866"></a>

## UE::MeshPartition::FCompiledSectionActorDesc::GetSizeOf

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSectionActorDesc.h, строка 28 · function

```
uint32 UE::MeshPartition::FCompiledSectionActorDesc::GetSizeOf() const
```

Возвращает результат sizeof с аргументами MeshPartition::FCompiledSectionActorDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает sizeof(MeshPartition::FCompiledSectionActorDesc)
```

<a id="sym-261867"></a>

## UE::MeshPartition::FCompiledSectionActorDesc::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSectionActorDesc.h, строка 29 · prototype

```
void UE::MeshPartition::FCompiledSectionActorDesc::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0262.md#sym-261658)

<a id="sym-261868"></a>

## UE::MeshPartition::FCompiledSectionActorDesc::GetSceneOutlinerParent

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompiledSectionActorDesc.h, строка 30 · prototype

```
const FGuid & UE::MeshPartition::FCompiledSectionActorDesc::GetSceneOutlinerParent() const
```

[Разбор связанной реализации](symbols-0262.md#sym-261660)

<a id="sym-261869"></a>

## UE::MeshPartition::IMeshPartitionCompilerInterface::Get

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompilerInterface.h, строка 16 · prototype

```
UE_API IMeshPartitionCompilerInterface * UE::MeshPartition::IMeshPartitionCompilerInterface::Get()
```

[Разбор связанной реализации](symbols-0262.md#sym-261661)

<a id="sym-261870"></a>

## UE::MeshPartition::IMeshPartitionCompilerInterface::BuildPlaceholderCompiledSection

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompilerInterface.h, строка 22 · prototype

```
void UE::MeshPartition::IMeshPartitionCompilerInterface::BuildPlaceholderCompiledSection(MeshPartition::ACompiledSection * CompiledSection)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-261871"></a>

## UE::MeshPartition::IMeshPartitionCompilerInterface::RegisterMegaMeshCompiler

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompilerInterface.h, строка 28 · prototype

```
UE_API void UE::MeshPartition::IMeshPartitionCompilerInterface::RegisterMegaMeshCompiler(IMeshPartitionCompilerInterface * Compiler)
```

[Разбор связанной реализации](symbols-0262.md#sym-261662)

Комментарий исходника

```
Globally register the megamesh compiler used to build compiled sections.
(the compiler is in the editor package, but the placeholder needs to invoke it in runtime code)
```

<a id="sym-261872"></a>

## UE::MeshPartition::IMeshPartitionCompilerInterface::UnregisterMegaMeshCompiler

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompilerInterface.h, строка 33 · prototype

```
UE_API void UE::MeshPartition::IMeshPartitionCompilerInterface::UnregisterMegaMeshCompiler(IMeshPartitionCompilerInterface * Compiler)
```

[Разбор связанной реализации](symbols-0262.md#sym-261663)

Комментарий исходника

```
Globally unregister the megamesh compiler used to build compiled sections.
```

<a id="sym-261873"></a>

## UE::MeshPartition::IMeshPartitionCompilerInterface::~IMeshPartitionCompilerInterface

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionCompilerInterface.h, строка 37 · prototype

```
UE_API UE::MeshPartition::IMeshPartitionCompilerInterface::~IMeshPartitionCompilerInterface()
```

[Разбор связанной реализации](symbols-0262.md#sym-261664)

Комментарий исходника

```
destructor protected and non-virtual so that you can't delete an derived class via a pointer to this interface
```

<a id="sym-261874"></a>

## UE::MeshPartition::UMeshPartitionComponent::UMeshPartitionComponent

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionComponent.h, строка 29 · prototype

```
UE_API UE::MeshPartition::UMeshPartitionComponent::UMeshPartitionComponent()
```

[Разбор связанной реализации](symbols-0262.md#sym-261665)

<a id="sym-261875"></a>

## UE::MeshPartition::UMeshPartitionComponent::PostRegisterMegaMeshComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionComponent.h, строка 31 · function

```
void UE::MeshPartition::UMeshPartitionComponent::PostRegisterMegaMeshComponents()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-261876"></a>

## UE::MeshPartition::UMeshPartitionComponent::PostUnregisterMegaMeshComponents

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionComponent.h, строка 32 · function

```
void UE::MeshPartition::UMeshPartitionComponent::PostUnregisterMegaMeshComponents()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-261877"></a>

## UE::MeshPartition::UMeshPartitionComponent::OnDefinitionChanged

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionComponent.h, строка 37 · function

```
void UE::MeshPartition::UMeshPartitionComponent::OnDefinitionChanged(UMeshPartitionDefinition * InNewDefinition)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-261878"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::AMeshPartitionDataLayerContainer

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDataLayerContainer.h, строка 32 · prototype

```
UE::MeshPartition::AMeshPartitionDataLayerContainer::AMeshPartitionDataLayerContainer()
```

[Разбор связанной реализации](symbols-0262.md#sym-261666)

<a id="sym-261879"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::Get

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDataLayerContainer.h, строка 34 · prototype

```
AMeshPartitionDataLayerContainer * UE::MeshPartition::AMeshPartitionDataLayerContainer::Get(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0262.md#sym-261667)

<a id="sym-261880"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::GetOrCreate

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDataLayerContainer.h, строка 36 · prototype

```
AMeshPartitionDataLayerContainer * UE::MeshPartition::AMeshPartitionDataLayerContainer::GetOrCreate(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0262.md#sym-261668)

<a id="sym-261881"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::UpdateDataLayersFromDefinition

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDataLayerContainer.h, строка 42 · prototype

```
bool UE::MeshPartition::AMeshPartitionDataLayerContainer::UpdateDataLayersFromDefinition(const UMeshPartitionDefinition * InDefinition)
```

[Разбор связанной реализации](symbols-0262.md#sym-261669)

Комментарий исходника

```
Update the internal list of data layers based on build variants in the definition.
@return true if the internal data layer list changed.
```

<a id="sym-261882"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::IsDataLayerOwnedByContainer

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDataLayerContainer.h, строка 45 · prototype

```
bool UE::MeshPartition::AMeshPartitionDataLayerContainer::IsDataLayerOwnedByContainer(const UDataLayerAsset * InDataLayer) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261670)

<a id="sym-261883"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::IsDataLayerRelevantForPlatform

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDataLayerContainer.h, строка 46 · prototype

```
bool UE::MeshPartition::AMeshPartitionDataLayerContainer::IsDataLayerRelevantForPlatform(const UDataLayerAsset * InDataLayer,ITargetPlatform * InTargetPlatform) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261671)

<a id="sym-261884"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::FindVariantDataLayer

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDataLayerContainer.h, строка 48 · prototype

```
TObjectPtr<UDataLayerAsset> UE::MeshPartition::AMeshPartitionDataLayerContainer::FindVariantDataLayer(const UMeshPartitionDefinition * InDefinition,const FName & InBuildVariant) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261672)

<a id="sym-261885"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::InitializeDataLayerInstancesWithWorld

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDataLayerContainer.h, строка 54 · prototype

```
bool UE::MeshPartition::AMeshPartitionDataLayerContainer::InitializeDataLayerInstancesWithWorld(const UMeshPartitionDefinition * InDefinition) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261673)

Комментарий исходника

```
Creates data layer instances for all internal data layer assets. 
@return true if new data layer instances were created.
```

<a id="sym-261886"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::RemoveDataLayerInstancesFromWorld

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDataLayerContainer.h, строка 55 · prototype

```
void UE::MeshPartition::AMeshPartitionDataLayerContainer::RemoveDataLayerInstancesFromWorld() const
```

[Разбор связанной реализации](symbols-0262.md#sym-261674)

<a id="sym-261887"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::ClearAllDataLayers

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDataLayerContainer.h, строка 57 · prototype

```
void UE::MeshPartition::AMeshPartitionDataLayerContainer::ClearAllDataLayers()
```

[Разбор связанной реализации](symbols-0262.md#sym-261675)

<a id="sym-261888"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::PruneUnusedDefinitions

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDataLayerContainer.h, строка 64 · prototype

```
int32 UE::MeshPartition::AMeshPartitionDataLayerContainer::PruneUnusedDefinitions(const TSet<const UMeshPartitionDefinition * > & InUsedDefinitions)
```

[Разбор связанной реализации](symbols-0262.md#sym-261676)

Комментарий исходника

```
Remove entries for definitions that are no longer in use, plus any entries with null/stale definition keys.
Data layer instances for removed entries are deleted from the world.
@return number of entries removed (0 means the container was not modified).
```

<a id="sym-261889"></a>

## UE::MeshPartition::AMeshPartitionDataLayerContainer::NewVariantDataLayer

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDataLayerContainer.h, строка 67 · prototype

```
UDataLayerAsset * UE::MeshPartition::AMeshPartitionDataLayerContainer::NewVariantDataLayer(const FName & InVariantName)
```

[Разбор связанной реализации](symbols-0262.md#sym-261677)

<a id="sym-261890"></a>

## UE::MeshPartition::FCommonBuildVariant::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 53 · prototype

```
void UE::MeshPartition::FCommonBuildVariant::GatherDependencies(MeshPartition::IDependencyInterface & InDependencies) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261685)

<a id="sym-261891"></a>

## UE::MeshPartition::FCompiledSectionBuildVariant::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 72 · prototype

```
void UE::MeshPartition::FCompiledSectionBuildVariant::GatherDependencies(MeshPartition::IDependencyInterface & InDependencies) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261686)

<a id="sym-261892"></a>

## UE::MeshPartition::FRuntimeSettings::PostSerialize

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 82 · prototype

```
void UE::MeshPartition::FRuntimeSettings::PostSerialize(const FArchive & InAr)
```

[Разбор связанной реализации](symbols-0262.md#sym-261687)

<a id="sym-261893"></a>

## UE::MeshPartition::UMeshPartitionDefinition::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 141 · prototype

```
UE::MeshPartition::UMeshPartitionDefinition::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnDefinitionModified,const FName &,const FName &)
```

Явное объявление · строки 141–141

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDefinitionModified,const FName &,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-261894"></a>

## UE::MeshPartition::UMeshPartitionDefinition::UMeshPartitionDefinition

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 144 · prototype

```
UE_API UE::MeshPartition::UMeshPartitionDefinition::UMeshPartitionDefinition()
```

[Разбор связанной реализации](symbols-0262.md#sym-261678)

<a id="sym-261895"></a>

## UE::MeshPartition::UMeshPartitionDefinition::~UMeshPartitionDefinition

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 145 · prototype

```
UE_API UE::MeshPartition::UMeshPartitionDefinition::~UMeshPartitionDefinition()
```

[Разбор связанной реализации](symbols-0262.md#sym-261679)

<a id="sym-261896"></a>

## UE::MeshPartition::UMeshPartitionDefinition::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 148 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionDefinition::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0262.md#sym-261688)

Комментарий исходника

```
UObject Implementation
```

<a id="sym-261897"></a>

## UE::MeshPartition::UMeshPartitionDefinition::PostLoad

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 149 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionDefinition::PostLoad()
```

[Разбор связанной реализации](symbols-0262.md#sym-261689)

<a id="sym-261898"></a>

## UE::MeshPartition::UMeshPartitionDefinition::PostEditChangeProperty

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 151 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionDefinition::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0262.md#sym-261690)

<a id="sym-261899"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 155 · function

```
UMaterialInterface * UE::MeshPartition::UMeshPartitionDefinition::GetMaterial() const
```

AST · строки 155–155

```
155 Возвращает Material
```

<a id="sym-261900"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetOnDefinitionModified

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 157 · function

```
FOnDefinitionModified & UE::MeshPartition::UMeshPartitionDefinition::GetOnDefinitionModified()
```

Границы Ctags · строки 157–157

```
157 Возвращает OnDefinitionModified
```

<a id="sym-261901"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetModifierTypePriorities

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 160 · function

```
const TArray<FName> & UE::MeshPartition::UMeshPartitionDefinition::GetModifierTypePriorities() const
```

Границы Ctags · строки 160–160

```
160 Возвращает ModifierTypePriorities
```

<a id="sym-261902"></a>

## UE::MeshPartition::UMeshPartitionDefinition::IsMaterialPropertyName

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 162 · function

```
bool UE::MeshPartition::UMeshPartitionDefinition::IsMaterialPropertyName(const FName & InName)
```

AST · строки 162–162

```
162 Возвращает InName == GET_MEMBER_NAME_CHECKED(UMeshPartitionDefinition, Material)
```

<a id="sym-261903"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetDefaultMegaMeshDefinition

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 164 · prototype

```
UE_API const class UMeshPartitionDefinition * UE::MeshPartition::UMeshPartitionDefinition::GetDefaultMegaMeshDefinition()
```

[Разбор связанной реализации](symbols-0262.md#sym-261680)

<a id="sym-261904"></a>

## UE::MeshPartition::UMeshPartitionDefinition::DoesPropertyNameRequireRebuild

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 166 · prototype

```
UE_API bool UE::MeshPartition::UMeshPartitionDefinition::DoesPropertyNameRequireRebuild(const FName & InMemberName,const FName & InName)
```

[Разбор связанной реализации](symbols-0262.md#sym-261681)

<a id="sym-261905"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariants

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 168 · prototype

```
UE_API TConstArrayView<MeshPartition::FCompiledSectionBuildVariant> UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariants() const
```

[Разбор связанной реализации](symbols-0262.md#sym-261682)

<a id="sym-261906"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetChannelMap

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 170 · function

```
MeshPartition::FChannelMap & UE::MeshPartition::UMeshPartitionDefinition::GetChannelMap()
```

Границы Ctags · строки 170–170

```
170 Возвращает ChannelMap
```

<a id="sym-261907"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetChannelMap

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 171 · function

```
const MeshPartition::FChannelMap & UE::MeshPartition::UMeshPartitionDefinition::GetChannelMap() const
```

Границы Ctags · строки 171–171

```
171 Возвращает ChannelMap
```

<a id="sym-261908"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetChannelNames

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 174 · function

```
TArray<FName> UE::MeshPartition::UMeshPartitionDefinition::GetChannelNames() const
```

Возвращает результат ChannelMap.GetChannels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–174

```
174 Возвращает ChannelMap.GetChannels()
```

<a id="sym-261909"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetChannelTexelSize

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 176 · function

```
float UE::MeshPartition::UMeshPartitionDefinition::GetChannelTexelSize() const
```

AST · строки 176–176

```
176 Возвращает ChannelTexelSize
```

<a id="sym-261910"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetMaterialCacheTexelSize

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 177 · function

```
float UE::MeshPartition::UMeshPartitionDefinition::GetMaterialCacheTexelSize() const
```

AST · строки 177–177

```
177 Возвращает MaterialCacheTexelSize
```

<a id="sym-261911"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetChannelUVLayoutMethod

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 178 · function

```
EChannelCollectionUVLayoutMethod UE::MeshPartition::UMeshPartitionDefinition::GetChannelUVLayoutMethod() const
```

AST · строки 178–178

```
178 Возвращает ChannelUVLayoutMethod
```

<a id="sym-261912"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetChannelVEUVSamplesPerSquareMeter

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 180 · function

```
UE_EXPERIMENTAL (5.8,"VEUV layout parameters are experimental; the accessor and underlying property may change without deprecation as the algorithm evolves.")float UE::MeshPartition::UMeshPartitionDefinition::GetChannelVEUVSamplesPerSquareMeter() const
```

AST · строки 180–180

```
180 Возвращает ChannelVEUVSamplesPerSquareMeter
```

<a id="sym-261913"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetChannelVEUVVoxelCount

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 182 · function

```
UE::MeshPartition::UMeshPartitionDefinition::GetChannelVEUVVoxelCount() const
```

AST · строки 182–182

```
182 Возвращает ChannelVEUVVoxelCount
```

<a id="sym-261914"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetChannelPlaneProjectionNormalSource

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 183 · function

```
EPlaneProjectionNormalSource UE::MeshPartition::UMeshPartitionDefinition::GetChannelPlaneProjectionNormalSource() const
```

AST · строки 183–183

```
183 Возвращает ChannelPlaneProjectionNormalSource
```

<a id="sym-261915"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetChannelPlaneProjectionFixedNormal

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 184 · function

```
FVector UE::MeshPartition::UMeshPartitionDefinition::GetChannelPlaneProjectionFixedNormal() const
```

AST · строки 184–184

```
184 Возвращает ChannelPlaneProjectionFixedNormal
```

<a id="sym-261916"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetPhysicalMaterialChannels

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 186 · function

```
const TArray<FPhysicalMaterialChannel> & UE::MeshPartition::UMeshPartitionDefinition::GetPhysicalMaterialChannels() const
```

Границы Ctags · строки 186–186

```
186 Возвращает PhysicalMaterialChannels
```

<a id="sym-261917"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetDefaultPhysicalMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 187 · function

```
UPhysicalMaterial * UE::MeshPartition::UMeshPartitionDefinition::GetDefaultPhysicalMaterial() const
```

AST · строки 187–187

```
187 Возвращает DefaultPhysicalMaterial
```

<a id="sym-261918"></a>

## UE::MeshPartition::UMeshPartitionDefinition::ResolveValue

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 190 · prototype

```
UE_API bool UE::MeshPartition::UMeshPartitionDefinition::ResolveValue(FName EntryName,int32 & OutValue,int32 DefaultValue=0) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261700)

Комментарий исходника

```
Enumerarion Provider Interface
```

<a id="sym-261919"></a>

## UE::MeshPartition::UMeshPartitionDefinition::ForEachEntry

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 191 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionDefinition::ForEachEntry(TFunctionRef<void (FName Name,int32 Value)> Iterator) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261701)

<a id="sym-261920"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantNamesForCurrentEditorPreview

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 196 · prototype

```
UE_API TArray<FName> UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantNamesForCurrentEditorPreview(const FName & InPreviewPlatformName,ITargetPlatform * PreviewPlatform) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261692)

Комментарий исходника

```
Get the set of build variants to use in PIE for the specified preview platform. If no preview platform is specified, returns the build variant for the current platform.
```

<a id="sym-261921"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantNamesForPlatforms

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 199 · prototype

```
UE_API TArray<FName> UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantNamesForPlatforms(TArray<ITargetPlatform * > TargetPlatforms) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261695)

Комментарий исходника

```
Get the set of build variants needed for the specified target platforms
```

<a id="sym-261922"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantNamesForPlatform

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 202 · prototype

```
UE_API TArray<FName> UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantNamesForPlatform(const FName & InPlatformName,const FName & InIniPlatformName) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261697)

Комментарий исходника

```
Note that the platform name includes build type like "WindowsClient", while the IniPlatformName is just the platform "Windows".  It looks for PlatformName match first, then if not found it looks for IniPlatformName
```

<a id="sym-261923"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantNamesForPlatform

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 203 · prototype

```
UE_API TArray<FName> UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantNamesForPlatform(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261696)

<a id="sym-261924"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetAllCompiledSectionBuildVariantNames

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 204 · prototype

```
UE_API TArray<FName> UE::MeshPartition::UMeshPartitionDefinition::GetAllCompiledSectionBuildVariantNames() const
```

[Разбор связанной реализации](symbols-0262.md#sym-261698)

<a id="sym-261925"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantByName

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 206 · prototype

```
UE_API const MeshPartition::FCompiledSectionBuildVariant & UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantByName(const FName & BuildVariantName) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261691)

<a id="sym-261926"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetPreviewSectionBuildVariant

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 207 · function

```
const MeshPartition::FCommonBuildVariant & UE::MeshPartition::UMeshPartitionDefinition::GetPreviewSectionBuildVariant() const
```

Границы Ctags · строки 207–207

```
207 Возвращает PreviewSectionBuildVariant
```

<a id="sym-261927"></a>

## UE::MeshPartition::UMeshPartitionDefinition::SetPreviewSectionBuildVariant

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 208 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionDefinition::SetPreviewSectionBuildVariant(const MeshPartition::FCommonBuildVariant & InNewPreviewBuildVairant)
```

[Разбор связанной реализации](symbols-0262.md#sym-261683)

<a id="sym-261928"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 211 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionDefinition::GatherDependencies(MeshPartition::IDependencyInterface & InDependencies,FName InBuildVariantName) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261684)

Комментарий исходника

```
return a hash of all the settings that affect the compiled section results - FILTERED to only those used by the BuildVariant
```

<a id="sym-261929"></a>

## UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantOptions

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 215 · function

```
TArray<FString> UE::MeshPartition::UMeshPartitionDefinition::GetCompiledSectionBuildVariantOptions() const
```

AST · строки 215–225

```
218 Объявляет — TArray<FString> Options;
219 Вызывает Options.Add(FString("None"))
220 Перебор — for (const MeshPartition::FCompiledSectionBuildVariant& BuildVariant : CompiledSectionBuildVariants)
222   Вызывает Options.Add(BuildVariant.Name.ToString())
224 Возвращает Options
```

<a id="sym-261930"></a>

## UE::MeshPartition::UMeshPartitionDefinition::OnObjectModified

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDefinition.h, строка 227 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionDefinition::OnObjectModified(UObject * InObject)
```

[Разбор связанной реализации](symbols-0262.md#sym-261699)

<a id="sym-261931"></a>

## UE::MeshPartition::IDependencyInterface::~IDependencyInterface

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDependencyInterface.h, строка 29 · function

```
UE::MeshPartition::IDependencyInterface::~IDependencyInterface()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-261932"></a>

## UE::MeshPartition::IDependencyInterface::AddPackageDependency

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDependencyInterface.h, строка 30 · prototype

```
void UE::MeshPartition::IDependencyInterface::AddPackageDependency(const UObject * InObject,MeshPartition::EDependencyFlags InDependencyFlags=MeshPartition::EDependencyFlags::None)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-261933"></a>

## UE::MeshPartition::IDependencyInterface::AddPackageDependency

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDependencyInterface.h, строка 31 · prototype

```
void UE::MeshPartition::IDependencyInterface::AddPackageDependency(TArrayView<UObject * > InObjectArray)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-261934"></a>

## UE::MeshPartition::IDependencyInterface::AddClassDependency

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDependencyInterface.h, строка 32 · prototype

```
void UE::MeshPartition::IDependencyInterface::AddClassDependency(const UClass * InClass)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-261935"></a>

## UE::MeshPartition::IDependencyInterface::GetDependentDataArchive

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDependencyInterface.h, строка 35 · prototype

```
FArchive & UE::MeshPartition::IDependencyInterface::GetDependentDataArchive()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-261936"></a>

## UE::MeshPartition::IDependencyInterface::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDependencyInterface.h, строка 39 · prototype

```
void UE::MeshPartition::IDependencyInterface::operator +=(const UDynamicMesh & InMesh)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-261937"></a>

## UE::MeshPartition::IDependencyInterface::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDependencyInterface.h, строка 40 · prototype

```
void UE::MeshPartition::IDependencyInterface::operator +=(const UStaticMesh & InMesh)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-261938"></a>

## UE::MeshPartition::IDependencyInterface::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDependencyInterface.h, строка 41 · prototype

```
void UE::MeshPartition::IDependencyInterface::operator +=(const UTexture & InTexture)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-261939"></a>

## UE::MeshPartition::IDependencyInterface::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDependencyInterface.h, строка 42 · prototype

```
void UE::MeshPartition::IDependencyInterface::operator +=(const UTexture2D & InTexture)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-261940"></a>

## UE::MeshPartition::IDependencyInterface::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDependencyInterface.h, строка 43 · prototype

```
void UE::MeshPartition::IDependencyInterface::operator +=(const UCurveFloat & InTexture)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-261941"></a>

## UE::MeshPartition::IDependencyInterface::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDependencyInterface.h, строка 44 · prototype

```
void UE::MeshPartition::IDependencyInterface::operator +=(const USplineComponent & InSpline)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-261942"></a>

## UE::MeshPartition::IDependencyInterface::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDependencyInterface.h, строка 45 · prototype

```
void UE::MeshPartition::IDependencyInterface::operator +=(const UObject & InObject)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-261943"></a>

## UE::MeshPartition::IDependencyInterface::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDependencyInterface.h, строка 49 · function

```
void UE::MeshPartition::IDependencyInterface::operator +=(const TObjectPtr<T> InObjectPtr)
```

AST · строки 49–55

```
51 Если (InObjectPtr != nullptr)
53   Обновляет *this операцией += с (const T&)*InObjectPtr.Get()
```

<a id="sym-261944"></a>

## UE::MeshPartition::IDependencyInterface::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDependencyInterface.h, строка 58 · function

```
void UE::MeshPartition::IDependencyInterface::operator +=(const T * InDataPtr)
```

AST · строки 58–64

```
60 Если (InDataPtr != nullptr)
62   Обновляет *this операцией += с (const T&)*InDataPtr
```

<a id="sym-261945"></a>

## UE::MeshPartition::IDependencyInterface::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDependencyInterface.h, строка 67 · function

```
void UE::MeshPartition::IDependencyInterface::operator +=(T * InDataPtr)
```

AST · строки 67–73

```
69 Если (InDataPtr != nullptr)
71   Обновляет *this операцией += с (const T&)*InDataPtr
```

<a id="sym-261946"></a>

## UE::MeshPartition::IDependencyInterface::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDependencyInterface.h, строка 77 · function

```
void UE::MeshPartition::IDependencyInterface::operator +=(const T & Data)
```

AST · строки 77–81

```
80 Операция — GetDependentDataArchive() << *const_cast<T*>(&Data)
```

<a id="sym-261947"></a>

## UE::MeshPartition::IDependencyInterface::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDependencyInterface.h, строка 84 · function

```
void UE::MeshPartition::IDependencyInterface::operator +=(T & Data)
```

AST · строки 84–87

```
86 Операция — GetDependentDataArchive() << Data
```

<a id="sym-261948"></a>

## UE::MeshPartition::IDependencyInterface::AddUStructDependencyViaReflection

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionDependencyInterface.h, строка 92 · function

```
void UE::MeshPartition::IDependencyInterface::AddUStructDependencyViaReflection(const T & DataStruct)
```

AST · строки 92–99

```
94 Вызывает check(!GetDependentDataArchive().IsLoading())
95 Объявляет — UScriptStruct* ReflectedStruct = T::StaticStruct();
96 Объявляет — FStructuredArchiveFromArchive StructedAr(GetDependentDataArchive());
97 Объявляет — T DefaultSettings;
98 Вызывает ReflectedStruct->SerializeTaggedProperties(StructedAr.GetSlot(), (uint8*) &DataStruct, ReflectedStruct, (uint8*) &DefaultSettings, nullptr)
```

<a id="sym-261949"></a>

## UE::MeshPartition::FGridSettings::IsGridSplit

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionGridSettings.h, строка 41 · function

```
bool UE::MeshPartition::FGridSettings::IsGridSplit() const
```

Результат определяет оператор > для левого операнда CellSize и правого операнда 0.

AST · строки 41–41

```
41 Возвращает CellSize > 0
```

<a id="sym-261950"></a>

## UE::MeshPartition::FGridSettings::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionGridSettings.h, строка 43 · prototype

```
void UE::MeshPartition::FGridSettings::GatherDependencies(IDependencyInterface & InOutDependencies) const
```

[Разбор связанной реализации](symbols-0262.md#sym-261702)

<a id="sym-261951"></a>

## UE::MeshPartition::operator <<

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionGridSettings.h, строка 46 · prototype

```
FArchive & UE::MeshPartition::operator <<(FArchive & Ar,FGridSettings & InOutSettings)
```

[Разбор связанной реализации](symbols-0262.md#sym-261703)

<a id="sym-261952"></a>

## UE::MeshPartition::IsMaterialCacheEnabled

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMaterialCacheCommon.h, строка 9 · prototype

```
bool UE::MeshPartition::IsMaterialCacheEnabled(UWorld * World)
```

[Разбор связанной реализации](symbols-0262.md#sym-261704)

<a id="sym-261953"></a>

## UE::MeshPartition::UpdateMaterialCacheTextures

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMaterialCacheCommon.h, строка 11 · prototype

```
void UE::MeshPartition::UpdateMaterialCacheTextures(class USceneComponent * Owner,class UMaterialInterface * Material,const FIntPoint & TileCount,TArray<TObjectPtr<UMaterialCacheVirtualTexture>> & Textures)
```

[Разбор связанной реализации](symbols-0262.md#sym-261705)

<a id="sym-261954"></a>

## UE::MeshPartition::FMeshData::Copy

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 26 · function

```
void UE::MeshPartition::FMeshData::Copy(const FMeshData & InOther)
```

AST · строки 26–29

```
28 Записывает в *this значение InOther
```

<a id="sym-261955"></a>

## UE::MeshPartition::FMeshData::Clear

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 31 · function

```
void UE::MeshPartition::FMeshData::Clear()
```

AST · строки 31–44

```
33 Вызывает Vertices.Empty()
34 Вызывает VertexRefCount.Empty()
35 Вызывает TriangleRefCount.Empty()
36 Вызывает Triangles.Empty()
37 Вызывает Normals.Empty()
38 Вызывает SourceUVChannels.Empty()
39 Вызывает ChannelUVs.Empty()
40 Вызывает WeightLayers.Empty()
41 Вызывает BaseIDLayer.Empty()
42 Вызывает FreeVertices.Empty()
43 Вызывает FreeTriangles.Empty()
```

<a id="sym-261956"></a>

## UE::MeshPartition::FMeshData::Reset

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 46 · function

```
void UE::MeshPartition::FMeshData::Reset()
```

AST · строки 46–59

```
48 Вызывает Vertices.Reset()
49 Вызывает VertexRefCount.Reset()
50 Вызывает TriangleRefCount.Empty()
51 Вызывает Triangles.Reset()
52 Вызывает Normals.Reset()
53 Вызывает SourceUVChannels.Reset()
54 Вызывает ChannelUVs.Reset()
55 Вызывает WeightLayers.Reset()
56 Вызывает BaseIDLayer.Reset()
57 Вызывает FreeVertices.Reset()
58 Вызывает FreeTriangles.Reset()
```

<a id="sym-261957"></a>

## UE::MeshPartition::FMeshData::IndexIterator::operator ==

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 63 · function

```
bool UE::MeshPartition::FMeshData::IndexIterator::operator ==(const IndexIterator & InOther) const
```

Результат определяет оператор == для левого операнда Index и правого операнда InOther.Index.

AST · строки 63–66

```
65 Возвращает Index == InOther.Index
```

<a id="sym-261958"></a>

## UE::MeshPartition::FMeshData::IndexIterator::operator !=

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 67 · function

```
bool UE::MeshPartition::FMeshData::IndexIterator::operator !=(const IndexIterator & InOther) const
```

Результат определяет оператор != для левого операнда Index и правого операнда InOther.Index.

AST · строки 67–70

```
69 Возвращает Index != InOther.Index
```

<a id="sym-261959"></a>

## UE::MeshPartition::FMeshData::IndexIterator::operator *

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 72 · function

```
int UE::MeshPartition::FMeshData::IndexIterator::operator *() const
```

AST · строки 72–75

```
74 Возвращает this->Index
```

<a id="sym-261960"></a>

## UE::MeshPartition::FMeshData::IndexIterator::operator ++

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 77 · function

```
IndexIterator & UE::MeshPartition::FMeshData::IndexIterator::operator ++()
```

Границы Ctags · строки 77–81

```
79 Вызывает this->Next()
80 Возвращает *this
```

<a id="sym-261961"></a>

## UE::MeshPartition::FMeshData::IndexIterator::operator ++

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 82 · function

```
IndexIterator UE::MeshPartition::FMeshData::IndexIterator::operator ++(int)
```

AST · строки 82–87

```
84 Объявляет — IndexIterator copy(*this);
85 Вызывает this->Next()
86 Возвращает copy
```

<a id="sym-261962"></a>

## UE::MeshPartition::FMeshData::IndexIterator::IndexIterator

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 89 · function

```
UE::MeshPartition::FMeshData::IndexIterator::IndexIterator(TConstArrayView<int16> InRefCounts,int InIndex,int InLength)
```

AST · строки 89–98

```
90 Инициализирует — : RefCounts(InRefCounts) , Index(InIndex) , Length(InLength)
94 Если (Index != Length && RefCounts[Index] == INVALID_REF_COUNT)
96   Вызывает Next()
```

<a id="sym-261963"></a>

## UE::MeshPartition::FMeshData::IndexIterator::Next

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 100 · function

```
void UE::MeshPartition::FMeshData::IndexIterator::Next()
```

AST · строки 100–107

```
102 Тело цикла — do
104   Операция — ++Index
102 Условие продолжения — (Index != Length && RefCounts[Index] == INVALID_REF_COUNT)
```

<a id="sym-261964"></a>

## UE::MeshPartition::FMeshData::FIndexRange::FIndexRange

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 116 · function

```
UE::MeshPartition::FMeshData::FIndexRange::FIndexRange(TConstArrayView<int16> InRefCounts,int InLength)
```

AST · строки 116–119

```
117 Инициализирует — : RefCounts(InRefCounts) , Length(InLength)
119 Пустое тело функции.
```

<a id="sym-261965"></a>

## UE::MeshPartition::FMeshData::FIndexRange::begin

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 121 · function

```
IndexIterator UE::MeshPartition::FMeshData::FIndexRange::begin()
```

Возвращает результат IndexIterator с аргументами RefCounts, 0 , Length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает IndexIterator(RefCounts, 0 , Length)
```

<a id="sym-261966"></a>

## UE::MeshPartition::FMeshData::FIndexRange::end

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 125 · function

```
IndexIterator UE::MeshPartition::FMeshData::FIndexRange::end()
```

Возвращает результат IndexIterator с аргументами RefCounts, Length, Length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает IndexIterator(RefCounts, Length, Length)
```

<a id="sym-261967"></a>

## UE::MeshPartition::FMeshData::VertexIndicesItr

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 134 · function

```
FIndexRange UE::MeshPartition::FMeshData::VertexIndicesItr() const
```

AST · строки 134–137

```
136 Возвращает FIndexRange(VertexRefCount, Vertices.Num())
```

<a id="sym-261968"></a>

## UE::MeshPartition::FMeshData::MaxVertexID

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 139 · function

```
int32 UE::MeshPartition::FMeshData::MaxVertexID() const
```

Возвращает результат Vertices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает Vertices.Num()
```

<a id="sym-261969"></a>

## UE::MeshPartition::FMeshData::TriangleIndicesItr

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 144 · function

```
FIndexRange UE::MeshPartition::FMeshData::TriangleIndicesItr() const
```

AST · строки 144–147

```
146 Возвращает FIndexRange(TriangleRefCount, Triangles.Num())
```

<a id="sym-261970"></a>

## UE::MeshPartition::FMeshData::GetTriVertices

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 149 · function

```
void UE::MeshPartition::FMeshData::GetTriVertices(int InTriangleID,FVector & InA,FVector & InB,FVector & InC) const
```

AST · строки 149–156

```
151 Вызывает checkSlow(IsTriangle(InTriangleID))
152 Объявляет — Geometry::FIndex3i Triangle = Triangles[InTriangleID];
153 Записывает в InA значение Vertices[Triangle.A]
154 Записывает в InB значение Vertices[Triangle.B]
155 Записывает в InC значение Vertices[Triangle.C]
```

<a id="sym-261971"></a>

## UE::MeshPartition::FMeshData::GetVertex

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 158 · function

```
FVector3d UE::MeshPartition::FMeshData::GetVertex(int InVertexID) const
```

AST · строки 158–162

```
160 Вызывает checkSlow(IsVertex(InVertexID))
161 Возвращает Vertices[InVertexID]
```

<a id="sym-261972"></a>

## UE::MeshPartition::FMeshData::GetVertex

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 164 · function

```
FVector3d & UE::MeshPartition::FMeshData::GetVertex(int InVertexID)
```

Границы Ctags · строки 164–168

```
166 Вызывает checkSlow(IsVertex(InVertexID))
167 Возвращает Vertices[InVertexID]
```

<a id="sym-261973"></a>

## UE::MeshPartition::FMeshData::SetVertex

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 170 · function

```
void UE::MeshPartition::FMeshData::SetVertex(int InVertexID,const FVector3d & InNewVertexPos)
```

AST · строки 170–174

```
172 Вызывает checkSlow(IsVertex(InVertexID))
173 Записывает в Vertices[InVertexID] значение InNewVertexPos
```

<a id="sym-261974"></a>

## UE::MeshPartition::FMeshData::AppendVertex

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 176 · prototype

```
int UE::MeshPartition::FMeshData::AppendVertex(const FVector3d & InPosition)
```

[Разбор связанной реализации](symbols-0262.md#sym-261707)

<a id="sym-261975"></a>

## UE::MeshPartition::FMeshData::RemoveVertex

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 178 · function

```
void UE::MeshPartition::FMeshData::RemoveVertex(int InVertexID)
```

AST · строки 178–185

```
180 Вызывает checkSlow(IsVertex(InVertexID))
182 Вызывает ensure(VertexRefCount[InVertexID] == 0)
183 Записывает в VertexRefCount[InVertexID] значение INVALID_REF_COUNT
184 Вызывает FreeVertices.HeapPush(InVertexID)
```

<a id="sym-261976"></a>

## UE::MeshPartition::FMeshData::VertexCount

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 187 · function

```
int UE::MeshPartition::FMeshData::VertexCount() const
```

AST · строки 187–190

```
189 Возвращает Vertices.Num() - FreeVertices.Num()
```

<a id="sym-261977"></a>

## UE::MeshPartition::FMeshData::ReserveAdditionalVertices

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 193 · function

```
void UE::MeshPartition::FMeshData::ReserveAdditionalVertices(SIZE_T InAdditionalNum)
```

AST · строки 193–211

```
195 Объявляет — const SIZE_T CurrentNum = Vertices.Num();
197 Вызывает ReserveGeometric(Vertices, CurrentNum + InAdditionalNum)
198 Вызывает ReserveGeometric(ChannelUVs, CurrentNum + InAdditionalNum)
199 Вызывает ReserveGeometric(VertexRefCount, CurrentNum + InAdditionalNum)
200 Вызывает ReserveGeometric(Normals, CurrentNum + InAdditionalNum)
202 Перебор — for (TArray<FVector2f>& UVChannel : SourceUVChannels)
204   Вызывает ReserveGeometric(UVChannel, CurrentNum + InAdditionalNum)
207 Перебор — for (TPair<FName, TArray<float>>& Channel : WeightLayers)
209   Вызывает ReserveGeometric(Channel.Value, CurrentNum + InAdditionalNum)
```

<a id="sym-261978"></a>

## UE::MeshPartition::FMeshData::IsVertex

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 213 · function

```
bool UE::MeshPartition::FMeshData::IsVertex(int InVertexID) const
```

AST · строки 213–216

```
215 Возвращает InVertexID >= 0 && InVertexID < Vertices.Num() && VertexRefCount[InVertexID] != INVALID_REF_COUNT
```

<a id="sym-261979"></a>

## UE::MeshPartition::FMeshData::HasTriangle

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 218 · function

```
bool UE::MeshPartition::FMeshData::HasTriangle(int InVertexID) const
```

AST · строки 218–222

```
220 Вызывает checkSlow(IsVertex(InVertexID))
221 Возвращает VertexRefCount[InVertexID] > 0
```

<a id="sym-261980"></a>

## UE::MeshPartition::FMeshData::GetTriangle

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 224 · function

```
Geometry::FIndex3i UE::MeshPartition::FMeshData::GetTriangle(int InTriangleID) const
```

AST · строки 224–228

```
226 Вызывает checkSlow(IsTriangle(InTriangleID))
227 Возвращает Triangles[InTriangleID]
```

<a id="sym-261981"></a>

## UE::MeshPartition::FMeshData::GetTriangle

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 230 · function

```
Geometry::FIndex3i & UE::MeshPartition::FMeshData::GetTriangle(int InTriangleID)
```

Границы Ctags · строки 230–234

```
232 Вызывает checkSlow(IsTriangle(InTriangleID))
233 Возвращает Triangles[InTriangleID]
```

<a id="sym-261982"></a>

## UE::MeshPartition::FMeshData::IsTriangle

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 236 · function

```
bool UE::MeshPartition::FMeshData::IsTriangle(int TriangleID) const
```

AST · строки 236–239

```
238 Возвращает TriangleID >= 0 && TriangleID < Triangles.Num() && TriangleRefCount[TriangleID] != INVALID_REF_COUNT
```

<a id="sym-261983"></a>

## UE::MeshPartition::FMeshData::TriangleCount

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 241 · function

```
int UE::MeshPartition::FMeshData::TriangleCount() const
```

AST · строки 241–245

```
243 Вызывает ensure(Triangles.Num() >= FreeTriangles.Num())
244 Возвращает Triangles.Num() - FreeTriangles.Num()
```

<a id="sym-261984"></a>

## UE::MeshPartition::FMeshData::MaxTriangleID

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 247 · function

```
int UE::MeshPartition::FMeshData::MaxTriangleID() const
```

Возвращает результат Triangles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает Triangles.Num()
```

<a id="sym-261985"></a>

## UE::MeshPartition::FMeshData::AppendTriangle

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 252 · prototype

```
int UE::MeshPartition::FMeshData::AppendTriangle(const Geometry::FIndex3i & InTriangle)
```

[Разбор связанной реализации](symbols-0262.md#sym-261708)

<a id="sym-261986"></a>

## UE::MeshPartition::FMeshData::RemoveTriangle

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 254 · function

```
void UE::MeshPartition::FMeshData::RemoveTriangle(int TriangleID,bool bRemoveUnusedVertices)
```

AST · строки 254–268

```
256 Объявляет — const Geometry::FIndex3i& Triangle = Triangles[TriangleID];
258 Цикл — for (int Index = 0; Index < 3; ++Index)
260   Если (--VertexRefCount[Triangle[Index]] == 0 && bRemoveUnusedVertices)
262     Вызывает RemoveVertex(Triangle[Index])
266 Вызывает FreeTriangles.HeapPush(TriangleID)
267 Записывает в TriangleRefCount[TriangleID] значение INVALID_REF_COUNT
```

<a id="sym-261987"></a>

## UE::MeshPartition::FMeshData::ReserveAdditionalTriangles

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 271 · function

```
void UE::MeshPartition::FMeshData::ReserveAdditionalTriangles(SIZE_T InAdditionalNum)
```

AST · строки 271–276

```
273 Вызывает ReserveGeometric(Triangles, Triangles.Num() + InAdditionalNum)
274 Вызывает ReserveGeometric(BaseIDLayer, Triangles.Num() + InAdditionalNum)
275 Вызывает ReserveGeometric(TriangleRefCount, Triangles.Num() + InAdditionalNum)
```

<a id="sym-261988"></a>

## UE::MeshPartition::FMeshData::SetVertexUV

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 278 · function

```
void UE::MeshPartition::FMeshData::SetVertexUV(int InVertexID,const FVector2f & InUV,int32 InUVChannelIndex)
```

AST · строки 278–283

```
280 Вызывает checkSlow(IsVertex(InVertexID))
281 Вызывает checkSlow(InUVChannelIndex >= 0 && InUVChannelIndex < SourceUVChannels.Num())
282 Записывает в SourceUVChannels[InUVChannelIndex][InVertexID] значение InUV
```

<a id="sym-261989"></a>

## UE::MeshPartition::FMeshData::SetVertexNormal

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 285 · function

```
void UE::MeshPartition::FMeshData::SetVertexNormal(int InVertexID,const FVector3f & InNormal)
```

AST · строки 285–289

```
287 Вызывает checkSlow(IsVertex(InVertexID))
288 Записывает в Normals[InVertexID] значение InNormal
```

<a id="sym-261990"></a>

## UE::MeshPartition::FMeshData::GetWeightLayerNames

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 291 · function

```
TArray<FName> UE::MeshPartition::FMeshData::GetWeightLayerNames() const
```

AST · строки 291–300

```
293 Объявляет — TArray<FName> Result;
294 Вызывает Result.Reserve(WeightLayers.Num())
295 Перебор — for (const TPair<FName, TArray<float>>& WeightLayer : WeightLayers)
297   Вызывает Result.Add(WeightLayer.Key)
299 Возвращает Result
```

<a id="sym-261991"></a>

## UE::MeshPartition::FMeshData::HasWeightLayer

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 302 · function

```
bool UE::MeshPartition::FMeshData::HasWeightLayer(const FName & InWeightLayerName) const
```

Возвращает результат WeightLayers.Contains с аргументами InWeightLayerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает WeightLayers.Contains(InWeightLayerName)
```

<a id="sym-261992"></a>

## UE::MeshPartition::FMeshData::InitializeWeightLayer

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 307 · function

```
void UE::MeshPartition::FMeshData::InitializeWeightLayer(const FName & InWeightLayerName)
```

AST · строки 307–311

```
309 Объявляет — TArray<float>& WeightLayer = WeightLayers.FindOrAdd(InWeightLayerName);
310 Вызывает WeightLayer.SetNumZeroed(Vertices.Num())
```

<a id="sym-261993"></a>

## UE::MeshPartition::FMeshData::GetWeightLayerValues

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 313 · function

```
TArray<float> UE::MeshPartition::FMeshData::GetWeightLayerValues(const FName & InWeightLayerName,TConstArrayView<int> InVertexIDs) const
```

AST · строки 313–326

```
315 Объявляет — TArray<float> Result;
316 Объявляет — const TArray<float>* GlobalWeightChannel = WeightLayers.Find(InWeightLayerName);
317 Вызывает check(GlobalWeightChannel)
319 Перебор — for (int VertexID : InVertexIDs)
321   Вызывает checkSlow(IsVertex(VertexID))
322   Вызывает Result.Add((*GlobalWeightChannel)[VertexID])
325 Возвращает Result
```

<a id="sym-261994"></a>

## UE::MeshPartition::FMeshData::SetWeightLayerValues

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 328 · function

```
void UE::MeshPartition::FMeshData::SetWeightLayerValues(const FName & InWeightLayerName,TConstArrayView<int> InVertexIDs,TConstArrayView<float> InWeightLayerValues)
```

AST · строки 328–342

```
330 Объявляет — TArray<float>* GlobalWeightChannel = WeightLayers.Find(InWeightLayerName);
331 Если (!ensureMsgf(GlobalWeightChannel, TEXT("Missing expected weight channel: %s"), *InWeightLayerName.ToString()))
333   Завершает вызов без значения
336 Цикл — for (int Index = 0; Index < InVertexIDs.Num(); ++Index)
338   Объявляет — const int VertexID = InVertexIDs[Index];
339   Вызывает checkSlow(IsVertex(VertexID))
340   Записывает в (*GlobalWeightChannel)[VertexID] значение InWeightLayerValues[Index]
```

<a id="sym-261995"></a>

## UE::MeshPartition::FMeshData::SetWeightLayerValue

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 344 · function

```
void UE::MeshPartition::FMeshData::SetWeightLayerValue(const FName & InWeightLayerName,int InVertexID,float Value)
```

AST · строки 344–348

```
346 Вызывает checkSlow(IsVertex(InVertexID))
347 Записывает в WeightLayers.FindChecked(InWeightLayerName)[InVertexID] значение Value
```

<a id="sym-261996"></a>

## UE::MeshPartition::FMeshData::GetWeightLayerValues

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 350 · function

```
const TArray<float> & UE::MeshPartition::FMeshData::GetWeightLayerValues(const FName & InWeightLayerName) const
```

Возвращает результат WeightLayers.FindChecked с аргументами InWeightLayerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 350–353

```
352 Возвращает WeightLayers.FindChecked(InWeightLayerName)
```

<a id="sym-261997"></a>

## UE::MeshPartition::FMeshData::GetWeightLayerValue

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 355 · function

```
float UE::MeshPartition::FMeshData::GetWeightLayerValue(const FName & InWeightLayerName,int InVertexID) const
```

AST · строки 355–359

```
357 Вызывает checkSlow(IsVertex(InVertexID))
358 Возвращает WeightLayers.FindChecked(InWeightLayerName)[InVertexID]
```

<a id="sym-261998"></a>

## UE::MeshPartition::FMeshData::GetBaseID

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 361 · function

```
int UE::MeshPartition::FMeshData::GetBaseID(int InTriangleID) const
```

AST · строки 361–365

```
363 Вызывает checkSlow(IsTriangle(InTriangleID))
364 Возвращает BaseIDLayer[InTriangleID]
```

<a id="sym-261999"></a>

## UE::MeshPartition::FMeshData::SetBaseID

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 367 · function

```
void UE::MeshPartition::FMeshData::SetBaseID(int InTriangleID,int InBaseID)
```

AST · строки 367–371

```
369 Вызывает checkSlow(IsTriangle(InTriangleID))
370 Записывает в BaseIDLayer[InTriangleID] значение InBaseID
```

<a id="sym-262000"></a>

## UE::MeshPartition::FMeshData::RecomputeNormals

Plugins/Experimental/MeshPartition/Source/MeshPartition/Public/MeshPartitionMeshData.h, строка 373 · prototype

```
void UE::MeshPartition::FMeshData::RecomputeNormals(const bool bRequireDeterministicNormals=true)
```

[Разбор связанной реализации](symbols-0262.md#sym-261709)

