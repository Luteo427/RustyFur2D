# Записи 675001–676000

[По модулям](README.md) · [Предыдущий том](symbols-0675.md) · [Следующий том](symbols-0677.md)

<a id="sym-675001"></a>

## UE::Geometry::FMeshEdgesFromTriangleSubIndices::Reset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/StoredMeshSelectionUtil.h, строка 110 · function

```
void UE::Geometry::FMeshEdgesFromTriangleSubIndices::Reset()
```

Передаёт управление EdgeTriIndexPairs.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–110

```
110 Вызывает EdgeTriIndexPairs.Reset()
```

<a id="sym-675002"></a>

## UE::Geometry::FMeshEdgesFromTriangleSubIndices::Empty

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/StoredMeshSelectionUtil.h, строка 111 · function

```
void UE::Geometry::FMeshEdgesFromTriangleSubIndices::Empty()
```

Передаёт управление EdgeTriIndexPairs.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–111

```
111 Вызывает EdgeTriIndexPairs.Empty()
```

<a id="sym-675003"></a>

## UE::Geometry::GetGroupEdgeRepresentativeVerts

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/StoredMeshSelectionUtil.h, строка 141 · prototype

```
FIndex2i UE::Geometry::GetGroupEdgeRepresentativeVerts(const FGroupTopology & TopologyIn,int GroupEdgeID,const FCompactMaps & CompactMaps)
```

[Разбор связанной реализации](symbols-0674.md#sym-673003)

Комментарий исходника

```
Returns a pair of vertex ID's that are representative of a group edge, to be able to identify
a selected group edge independently of a group topology object. 

For non-loop group edges, this will be the vids of the lower-vid endpoint and its neighbor 
in the group edge, arranged in increasing vid order. For loop group edges, this will be the 
lowest vid in the group edge and its lower-vid neighbor in the group edge.

This is basically just identifying the group edge with a specific component edge, but using
vids instead of an edge id makes it a bit easier to apply a compact mapping if the mesh was
compacted, and helps the representative survive translation to/from a mesh description in
cases of compaction.

@param CompactMaps This gets used to remap the vids given in the topology first (i.e., it assumes 
 that the CompactMaps have not yet been applied to the contents of the topology object).
```

<a id="sym-675004"></a>

## UE::Geometry::GetGroupEdgeRepresentativeVerts

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/StoredMeshSelectionUtil.h, строка 149 · prototype

```
FIndex2i UE::Geometry::GetGroupEdgeRepresentativeVerts(const FGroupTopology & TopologyIn,int GroupEdgeID)
```

[Разбор связанной реализации](symbols-0674.md#sym-673004)

Комментарий исходника

```
Returns a pair of vertex ID's that are representative of a group edge, to be able to identify
a selected group edge independently of a group topology object. 

See other overload for more details.
```

<a id="sym-675005"></a>

## ToolSelectionUtil::SetNewActorSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/ToolSelectionUtil.h, строка 33 · prototype

```
void ToolSelectionUtil::SetNewActorSelection(UInteractiveToolManager * ToolManager,AActor * Actor)
```

[Разбор связанной реализации](symbols-0674.md#sym-673005)

Комментарий исходника

```
Change the active selection to the given Actor, via given ToolManager. Replaces existing selection.
```

<a id="sym-675006"></a>

## ToolSelectionUtil::SetNewActorSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/ToolSelectionUtil.h, строка 38 · prototype

```
void ToolSelectionUtil::SetNewActorSelection(UInteractiveToolManager * ToolManager,const TArray<AActor * > & Actors)
```

[Разбор связанной реализации](symbols-0674.md#sym-673006)

Комментарий исходника

```
Change the active selection to the given Actors, via given ToolManager. Replaces existing selection.
```

<a id="sym-675007"></a>

## ToolSelectionUtil::AccumulateSelectionElements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/ToolSelectionUtil.h, строка 43 · prototype

```
bool ToolSelectionUtil::AccumulateSelectionElements(UE::Geometry::FGeometrySelectionElements & Elements,const UE::Geometry::FGeometrySelection & Selection,const UE::Geometry::FDynamicMesh3 & SourceMesh,const UE::Geometry::FGroupTopology * Topology=nullptr,const FTransform * ApplyTransform=nullptr,bool bMapFacesToEdges=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 946](symbols-0673.md#sym-672670)

<a id="sym-675008"></a>

## ToolSelectionUtil::AccumulateSelectionElements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/ToolSelectionUtil.h, строка 58 · prototype

```
bool ToolSelectionUtil::AccumulateSelectionElements(UE::Geometry::FGeometrySelectionElements & Elements,const UE::Geometry::FGeometrySelection & Selection,const UE::Geometry::FDynamicMesh3 & SourceMesh,const UE::Geometry::FGroupTopology * Topology=nullptr,const FTransform * ApplyTransform=nullptr,const UE::Geometry::EEnumerateSelectionMapping Flags=UE::Geometry::EEnumerateSelectionMapping::Default)
```

Употребления имени в той же области · [строка 946](symbols-0673.md#sym-672670)

Комментарий исходника

```
Add the geometry selection elements corresponding to the given Selection to Elements. This function does not
reset Elements before adding elements. If the Selection has Polygroup topology then use the given Topology to
accumulate elements if it isn't null, otherwise compute a FGroupTopology from SourceMesh.TriangleGroups and use
that to accumulate elements. If the Selection has Triangle topology then the Topology argument is ignored.
Return false if there was an error and true otherwise
```

<a id="sym-675009"></a>

## ToolSelectionUtil::DebugRenderGeometrySelectionElements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/ToolSelectionUtil.h, строка 69 · prototype

```
void ToolSelectionUtil::DebugRenderGeometrySelectionElements(IToolsContextRenderAPI * RenderAPI,const UE::Geometry::FGeometrySelectionElements & Elements,bool bIsPreview=false)
```

Комментарий исходника

```
Render the given Elements using FPrimitiveDrawInterface
```

<a id="sym-675010"></a>

## ToolSelectionUtil::DebugRender

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/ToolSelectionUtil.h, строка 75 · prototype

```
void ToolSelectionUtil::DebugRender(IToolsContextRenderAPI * RenderAPI,const UE::Geometry::FGeometrySelectionElements & Elements,float LineThickness,FLinearColor LineColor,float PointSize,FLinearColor PointColor,float DepthBias=0.f,FLinearColor FillColor=FLinearColor (1.0f,0.0f,0.0f))
```

[Разбор связанной реализации](symbols-0674.md#sym-673013)

Комментарий исходника

```
todo [nickolas.drake]: remove this function when no longer used by GeometrySelectionManager
```

<a id="sym-675011"></a>

## UE::Geometry::FSelectionRenderHelper::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/ToolSelectionUtil.h, строка 91 · prototype

```
UE_API void UE::Geometry::FSelectionRenderHelper::Initialize(const FGeometrySelection & Selection,const FDynamicMesh3 & SourceMesh,const FGroupTopology * Topology=nullptr,const FTransform * ApplyTransform=nullptr)
```

[Разбор связанной реализации](symbols-0674.md#sym-673014)

<a id="sym-675012"></a>

## UE::Geometry::FSelectionRenderHelper::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/ToolSelectionUtil.h, строка 96 · prototype

```
UE_API void UE::Geometry::FSelectionRenderHelper::Render(IToolsContextRenderAPI * RenderAPI) const
```

[Разбор связанной реализации](symbols-0674.md#sym-673015)

<a id="sym-675013"></a>

## UE::Geometry::FBasePositionSnapSolver3::FBasePositionSnapSolver3

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 54 · prototype

```
UE_API UE::Geometry::FBasePositionSnapSolver3::FBasePositionSnapSolver3()
```

[Разбор связанной реализации](symbols-0674.md#sym-673016)

<a id="sym-675014"></a>

## UE::Geometry::FBasePositionSnapSolver3::~FBasePositionSnapSolver3

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 55 · prototype

```
UE::Geometry::FBasePositionSnapSolver3::~FBasePositionSnapSolver3()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-675015"></a>

## UE::Geometry::FBasePositionSnapSolver3::FCustomMetric::Minimum

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 75 · function

```
FCustomMetric UE::Geometry::FBasePositionSnapSolver3::FCustomMetric::Minimum(double Val)
```

AST · строки 75–75

```
75 Возвращает FCustomMetric{ ECustomMetricType::MinValue, Val }
```

<a id="sym-675016"></a>

## UE::Geometry::FBasePositionSnapSolver3::FCustomMetric::Replace

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 76 · function

```
FCustomMetric UE::Geometry::FBasePositionSnapSolver3::FCustomMetric::Replace(double Val)
```

AST · строки 76–76

```
76 Возвращает FCustomMetric{ ECustomMetricType::ReplaceValue, Val }
```

<a id="sym-675017"></a>

## UE::Geometry::FBasePositionSnapSolver3::FCustomMetric::Multiplier

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 77 · function

```
FCustomMetric UE::Geometry::FBasePositionSnapSolver3::FCustomMetric::Multiplier(double Val)
```

AST · строки 77–77

```
77 Возвращает FCustomMetric{ ECustomMetricType::Multiplier, Val }
```

<a id="sym-675018"></a>

## UE::Geometry::FBasePositionSnapSolver3::AddPointTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 86 · prototype

```
UE_API void UE::Geometry::FBasePositionSnapSolver3::AddPointTarget(const FVector3d & Position,int TargetID,int Priority=100)
```

[Разбор связанной реализации](symbols-0674.md#sym-673020)

Комментарий исходника

```
Add a snap target point at the given Position
@param Position snap target point location
@param TargetID identifier for this target. Can be shared with other targets
@param Priority importance of this snap point. Lower priority is more important.
```

<a id="sym-675019"></a>

## UE::Geometry::FBasePositionSnapSolver3::AddPointTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 95 · prototype

```
UE_API void UE::Geometry::FBasePositionSnapSolver3::AddPointTarget(const FVector3d & Position,int TargetID,const FCustomMetric & CustomMetric,int Priority=100)
```

[Разбор связанной реализации](symbols-0674.md#sym-673021)

Комментарий исходника

```
Add a snap target point at the given Position
@param Position snap target point location
@param TargetID identifier for this target. Can be shared with other targets
@param CustomMetric Use the given custom metric instead of the default metric
@param Priority importance of this snap point. Lower priority is more important.
```

<a id="sym-675020"></a>

## UE::Geometry::FBasePositionSnapSolver3::RemovePointTargetsByID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 98 · prototype

```
UE_API bool UE::Geometry::FBasePositionSnapSolver3::RemovePointTargetsByID(int TargetID)
```

[Разбор связанной реализации](symbols-0674.md#sym-673022)

Комментарий исходника

```
Remove any point targets with this TargetID
```

<a id="sym-675021"></a>

## UE::Geometry::FBasePositionSnapSolver3::AddLineTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 105 · prototype

```
UE_API void UE::Geometry::FBasePositionSnapSolver3::AddLineTarget(const FLine3d & Line,int TargetID,int Priority=100)
```

[Разбор связанной реализации](symbols-0674.md#sym-673023)

Комментарий исходника

```
Add a snap target line
@param TargetID identifier for this target. Can be shared with other targets
@param Priority importance of this snap line. Lower priority is more important.
```

<a id="sym-675022"></a>

## UE::Geometry::FBasePositionSnapSolver3::RemoveLineTargetsByID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 108 · prototype

```
UE_API bool UE::Geometry::FBasePositionSnapSolver3::RemoveLineTargetsByID(int TargetID)
```

[Разбор связанной реализации](symbols-0674.md#sym-673024)

Комментарий исходника

```
Remove any line targets with this TargetID
```

<a id="sym-675023"></a>

## UE::Geometry::FBasePositionSnapSolver3::AddCircleTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 117 · prototype

```
UE_API void UE::Geometry::FBasePositionSnapSolver3::AddCircleTarget(const FCircle3d & Circle,int TargetID,int Priority=100)
```

[Разбор связанной реализации](symbols-0674.md#sym-673025)

Комментарий исходника

```
Add a snap target Circle
@param TargetID identifier for this target. Can be shared with other targets
@param Priority importance of this snap target. Lower priority is more important.
```

<a id="sym-675024"></a>

## UE::Geometry::FBasePositionSnapSolver3::RemoveCircleTargetsByID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 120 · prototype

```
UE_API bool UE::Geometry::FBasePositionSnapSolver3::RemoveCircleTargetsByID(int TargetID)
```

[Разбор связанной реализации](symbols-0674.md#sym-673026)

Комментарий исходника

```
Remove any line targets with this TargetID
```

<a id="sym-675025"></a>

## UE::Geometry::FBasePositionSnapSolver3::AddIgnoreTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 124 · prototype

```
UE_API void UE::Geometry::FBasePositionSnapSolver3::AddIgnoreTarget(int TargetID)
```

[Разбор связанной реализации](symbols-0674.md#sym-673027)

Комментарий исходника

```
Add given TargetID to the ignore list, so any points/lines with that ID will not be snapped-to
```

<a id="sym-675026"></a>

## UE::Geometry::FBasePositionSnapSolver3::RemoveIgnoreTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 126 · prototype

```
UE_API void UE::Geometry::FBasePositionSnapSolver3::RemoveIgnoreTarget(int TargetID)
```

[Разбор связанной реализации](symbols-0674.md#sym-673028)

Комментарий исходника

```
Add given TargetID from the ignore list
```

<a id="sym-675027"></a>

## UE::Geometry::FBasePositionSnapSolver3::IsIgnored

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 128 · prototype

```
UE_API bool UE::Geometry::FBasePositionSnapSolver3::IsIgnored(int TargetID) const
```

[Разбор связанной реализации](symbols-0674.md#sym-673029)

Комментарий исходника

```
@return true if the given TargetID is in the ignore list
```

<a id="sym-675028"></a>

## UE::Geometry::FBasePositionSnapSolver3::Reset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 131 · prototype

```
UE_API void UE::Geometry::FBasePositionSnapSolver3::Reset()
```

[Разбор связанной реализации](symbols-0674.md#sym-673018)

Комментарий исходника

```
Discard the set of snap points and lines and clear the active snap
```

<a id="sym-675029"></a>

## UE::Geometry::FBasePositionSnapSolver3::ResetActiveSnap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 133 · prototype

```
UE_API void UE::Geometry::FBasePositionSnapSolver3::ResetActiveSnap()
```

[Разбор связанной реализации](symbols-0674.md#sym-673019)

Комментарий исходника

```
Clear the active snap
```

<a id="sym-675030"></a>

## UE::Geometry::FBasePositionSnapSolver3::HaveActiveSnap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 146 · function

```
bool UE::Geometry::FBasePositionSnapSolver3::HaveActiveSnap() const
```

AST · строки 146–146

```
146 Возвращает bHaveActiveSnap
```

<a id="sym-675031"></a>

## UE::Geometry::FBasePositionSnapSolver3::GetActiveSnapToPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 148 · function

```
FVector3d UE::Geometry::FBasePositionSnapSolver3::GetActiveSnapToPoint() const
```

AST · строки 148–148

```
148 Возвращает ActiveSnapToPoint
```

<a id="sym-675032"></a>

## UE::Geometry::FBasePositionSnapSolver3::GetActiveSnapFromPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 150 · function

```
FVector3d UE::Geometry::FBasePositionSnapSolver3::GetActiveSnapFromPoint() const
```

AST · строки 150–150

```
150 Возвращает ActiveSnapFromPoint
```

<a id="sym-675033"></a>

## UE::Geometry::FBasePositionSnapSolver3::GetActiveSnapTargetID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 152 · function

```
int UE::Geometry::FBasePositionSnapSolver3::GetActiveSnapTargetID() const
```

AST · строки 152–152

```
152 Возвращает (bHaveActiveSnap) ? ActiveSnapTarget.TargetID : -1
```

<a id="sym-675034"></a>

## UE::Geometry::FBasePositionSnapSolver3::HaveActiveSnapLine

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 155 · function

```
bool UE::Geometry::FBasePositionSnapSolver3::HaveActiveSnapLine() const
```

AST · строки 155–155

```
155 Возвращает HaveActiveSnap() && ActiveSnapTarget.bIsSnapLine
```

<a id="sym-675035"></a>

## UE::Geometry::FBasePositionSnapSolver3::GetActiveSnapLine

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 157 · function

```
const FLine3d & UE::Geometry::FBasePositionSnapSolver3::GetActiveSnapLine() const
```

Границы Ctags · строки 157–157

```
157 Возвращает ActiveSnapTarget.SnapLine
```

<a id="sym-675036"></a>

## UE::Geometry::FBasePositionSnapSolver3::HaveActiveSnapDistance

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 160 · function

```
bool UE::Geometry::FBasePositionSnapSolver3::HaveActiveSnapDistance() const
```

AST · строки 160–160

```
160 Возвращает HaveActiveSnap() && ActiveSnapTarget.bIsSnapDistance
```

<a id="sym-675037"></a>

## UE::Geometry::FBasePositionSnapSolver3::GetActiveSnapDistanceID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 162 · function

```
int UE::Geometry::FBasePositionSnapSolver3::GetActiveSnapDistanceID() const
```

AST · строки 162–162

```
162 Возвращает ActiveSnapTarget.SnapDistanceID
```

<a id="sym-675038"></a>

## UE::Geometry::FBasePositionSnapSolver3::SetActiveSnapData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 224 · prototype

```
UE_API void UE::Geometry::FBasePositionSnapSolver3::SetActiveSnapData(const FSnapTargetPoint & TargetPoint,const FVector3d & FromPoint,const FVector3d & ToPoint,double Metric)
```

[Разбор связанной реализации](symbols-0674.md#sym-673033)

<a id="sym-675039"></a>

## UE::Geometry::FBasePositionSnapSolver3::ClearActiveSnapData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 225 · prototype

```
UE_API void UE::Geometry::FBasePositionSnapSolver3::ClearActiveSnapData()
```

[Разбор связанной реализации](symbols-0674.md#sym-673034)

<a id="sym-675040"></a>

## UE::Geometry::FBasePositionSnapSolver3::FindIndexOfBestSnapInSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 232 · prototype

```
UE_API int32 UE::Geometry::FBasePositionSnapSolver3::FindIndexOfBestSnapInSet(const TArray<FSnapTargetPoint> & TestTargets,double & MinMetric,int & MinPriority,const TFunction<FVector3d (const FVector3d &)> & GetSnapPointFromFunc)
```

[Разбор связанной реализации](symbols-0674.md#sym-673030)

<a id="sym-675041"></a>

## UE::Geometry::FBasePositionSnapSolver3::FindBestSnapInSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 234 · prototype

```
UE_API const FSnapTargetPoint * UE::Geometry::FBasePositionSnapSolver3::FindBestSnapInSet(const TArray<FSnapTargetPoint> & TestTargets,double & MinMetric,int & MinPriority,const TFunction<FVector3d (const FVector3d &)> & GetSnapPointFromFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-675042"></a>

## UE::Geometry::FBasePositionSnapSolver3::TestSnapTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/BasePositionSnapSolver3.h, строка 237 · prototype

```
UE_API bool UE::Geometry::FBasePositionSnapSolver3::TestSnapTarget(const FSnapTargetPoint & Target,double MinMetric,int MinPriority,const TFunction<FVector3d (const FVector3d &)> & GetSnapPointFromFunc)
```

[Разбор связанной реализации](symbols-0674.md#sym-673032)

<a id="sym-675043"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 16 · prototype

```
PREDECLARE_GEOMETRY(class FSceneGeometrySpatialCache)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-675044"></a>

## UModelingSceneSnappingManager::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 41 · prototype

```
UE_API void UModelingSceneSnappingManager::Initialize(TObjectPtr<UInteractiveToolsContext> ToolsContext)
```

[Разбор связанной реализации](symbols-0674.md#sym-673035)

<a id="sym-675045"></a>

## UModelingSceneSnappingManager::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 42 · prototype

```
UE_API void UModelingSceneSnappingManager::Shutdown()
```

[Разбор связанной реализации](symbols-0674.md#sym-673038)

<a id="sym-675046"></a>

## UModelingSceneSnappingManager::ExecuteSceneHitQuery

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 56 · prototype

```
UE_API bool UModelingSceneSnappingManager::ExecuteSceneHitQuery(const FSceneHitQueryRequest & Request,FSceneHitQueryResult & ResultOut) const
```

[Разбор связанной реализации](symbols-0674.md#sym-673055)

Комментарий исходника

```
Try to find a Hit Point in the scene that satisfies the HitQuery Request.
@param Request hit query configuration
@param ResultOut hit query result, if return is true
@return true if a valid hit was found
@warning implementations are not required (and may not be able) to support hit-testing
```

<a id="sym-675047"></a>

## UModelingSceneSnappingManager::ExecuteSceneSnapQuery

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 65 · prototype

```
UE_API bool UModelingSceneSnappingManager::ExecuteSceneSnapQuery(const FSceneSnapQueryRequest & Request,TArray<FSceneSnapQueryResult> & Results) const
```

[Разбор связанной реализации](symbols-0674.md#sym-673051)

Комментарий исходника

```
Try to find Snap Targets in the scene that satisfy the Snap Query.
@param Request snap query configuration
@param Results list of potential snap results
@return true if any valid snap target was found
@warning implementations are not required (and may not be able) to support snapping
```

<a id="sym-675048"></a>

## UModelingSceneSnappingManager::IsComponentTypeSupported

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 77 · prototype

```
UE_API bool UModelingSceneSnappingManager::IsComponentTypeSupported(const UPrimitiveComponent * Component) const
```

[Разбор связанной реализации](symbols-0674.md#sym-673039)

Комментарий исходника

```
@return true if this Component type is supported by the spatial-cache tracking for hit and snap testing
```

<a id="sym-675049"></a>

## UModelingSceneSnappingManager::OnActorAdded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 80 · prototype

```
UE_API void UModelingSceneSnappingManager::OnActorAdded(AActor * Actor,TFunctionRef<bool (UPrimitiveComponent *)> PrimitiveFilter)
```

[Разбор связанной реализации](symbols-0674.md#sym-673040)

Комментарий исходника

```
Enable spatial-cache tracking for the Components of the Actor that pass the PrimitiveFilter
```

<a id="sym-675050"></a>

## UModelingSceneSnappingManager::OnActorRemoved

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 82 · prototype

```
UE_API void UModelingSceneSnappingManager::OnActorRemoved(AActor * Actor)
```

[Разбор связанной реализации](symbols-0674.md#sym-673041)

Комментарий исходника

```
Disable spatial-cache tracking for any Components of the Actor
```

<a id="sym-675051"></a>

## UModelingSceneSnappingManager::OnComponentAdded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 85 · prototype

```
UE_API void UModelingSceneSnappingManager::OnComponentAdded(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-0674.md#sym-673042)

Комментарий исходника

```
Enable spatial-cache tracking for the Component
```

<a id="sym-675052"></a>

## UModelingSceneSnappingManager::OnComponentRemoved

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 87 · prototype

```
UE_API void UModelingSceneSnappingManager::OnComponentRemoved(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-0674.md#sym-673043)

Комментарий исходника

```
Disable spatial-cache tracking for the Component
```

<a id="sym-675053"></a>

## UModelingSceneSnappingManager::OnComponentModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 89 · prototype

```
UE_API void UModelingSceneSnappingManager::OnComponentModified(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0674.md#sym-673045)

Комментарий исходника

```
Notify the internal spatial-cache tracking system that the Component has been modified (ie cache needs to be rebiult)
```

<a id="sym-675054"></a>

## UModelingSceneSnappingManager::BuildSpatialCacheForWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 92 · prototype

```
UE_API void UModelingSceneSnappingManager::BuildSpatialCacheForWorld(UWorld * World,TFunctionRef<bool (AActor *)> ActorFilter,TFunctionRef<bool (UPrimitiveComponent *)> PrimitiveFilter)
```

[Разбор связанной реализации](symbols-0674.md#sym-673050)

Комментарий исходника

```
Explicitly populate the spatial-cache tracking set with specific Actors/Components (alternative to OnActorAdded route)
```

<a id="sym-675055"></a>

## UModelingSceneSnappingManager::PauseSceneGeometryUpdates

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 108 · prototype

```
UE_API void UModelingSceneSnappingManager::PauseSceneGeometryUpdates()
```

[Разбор связанной реализации](symbols-0674.md#sym-673048)

Комментарий исходника

```
*
Temporarily disable live updates of any modified Actors/Components. Any changes that are
detected while updates are paused will be executed on Unpause.
This is mainly intended for use in interactive operations, eg while live-editing a mesh,
changes may be posted every frame but the cache BVHs/etc only need to be updated on mouse-up, etc
```

<a id="sym-675056"></a>

## UModelingSceneSnappingManager::UnPauseSceneGeometryUpdates

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 114 · prototype

```
UE_API void UModelingSceneSnappingManager::UnPauseSceneGeometryUpdates(bool bImmediateRebuilds=true)
```

[Разбор связанной реализации](symbols-0674.md#sym-673049)

Комментарий исходника

```
Re-enable live updates that were prevented by PauseSceneGeometryUpdates(), and execute
any pending updates that were requested while in the pause state.
@param bImmediateRebuilds If true (default), things like BVH updates will happen immediately, instead of simply being marked as pending
```

<a id="sym-675057"></a>

## UModelingSceneSnappingManager::ExecuteSceneSnapQueryRotation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 124 · prototype

```
UE_API bool UModelingSceneSnappingManager::ExecuteSceneSnapQueryRotation(const FSceneSnapQueryRequest & Request,TArray<FSceneSnapQueryResult> & Results) const
```

[Разбор связанной реализации](symbols-0674.md#sym-673052)

<a id="sym-675058"></a>

## UModelingSceneSnappingManager::ExecuteSceneSnapQueryPosition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 125 · prototype

```
UE_API bool UModelingSceneSnappingManager::ExecuteSceneSnapQueryPosition(const FSceneSnapQueryRequest & Request,TArray<FSceneSnapQueryResult> & Results) const
```

[Разбор связанной реализации](symbols-0674.md#sym-673056)

<a id="sym-675059"></a>

## UModelingSceneSnappingManager::HandleGlobalObjectModifiedDelegate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 135 · prototype

```
UE_API void UModelingSceneSnappingManager::HandleGlobalObjectModifiedDelegate(UObject * Object)
```

[Разбор связанной реализации](symbols-0674.md#sym-673044)

<a id="sym-675060"></a>

## UModelingSceneSnappingManager::HandleGlobalComponentTransformChangedDelegate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 138 · prototype

```
UE_API void UModelingSceneSnappingManager::HandleGlobalComponentTransformChangedDelegate(USceneComponent * Component)
```

[Разбор связанной реализации](symbols-0674.md#sym-673046)

<a id="sym-675061"></a>

## UModelingSceneSnappingManager::HandleDynamicMeshModifiedDelegate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 141 · prototype

```
UE_API void UModelingSceneSnappingManager::HandleDynamicMeshModifiedDelegate(UDynamicMeshComponent * Component)
```

[Разбор связанной реализации](symbols-0674.md#sym-673047)

<a id="sym-675062"></a>

## UE::Geometry::RegisterSceneSnappingManager

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 166 · prototype

```
bool UE::Geometry::RegisterSceneSnappingManager(UInteractiveToolsContext * ToolsContext)
```

[Разбор связанной реализации](symbols-0674.md#sym-673059)

Комментарий исходника

```
If one does not already exist, create a new instance of UModelingSceneSnappingManager and add it to the
ToolsContext's ContextObjectStore
@return true if the ContextObjectStore now has a UModelingSceneSnappingManager (whether it already existed, or was created)
```

<a id="sym-675063"></a>

## UE::Geometry::DeregisterSceneSnappingManager

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 172 · prototype

```
bool UE::Geometry::DeregisterSceneSnappingManager(UInteractiveToolsContext * ToolsContext)
```

[Разбор связанной реализации](symbols-0674.md#sym-673060)

Комментарий исходника

```
Remove any existing UModelingSceneSnappingManager from the ToolsContext's ContextObjectStore
@return true if the ContextObjectStore no longer has a UModelingSceneSnappingManager (whether it was removed, or did not exist)
```

<a id="sym-675064"></a>

## UE::Geometry::FindModelingSceneSnappingManager

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/ModelingSceneSnappingManager.h, строка 179 · prototype

```
UModelingSceneSnappingManager * UE::Geometry::FindModelingSceneSnappingManager(UInteractiveToolManager * ToolManager)
```

[Разбор связанной реализации](symbols-0674.md#sym-673061)

Комментарий исходника

```
Find an existing UModelingSceneSnappingManager in the ToolsContext's ContextObjectStore
@return SelectionManager pointer or nullptr if not found
```

<a id="sym-675065"></a>

## UE::Geometry::FPointPlanarSnapSolver::MinInternalPriority

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/PointPlanarSnapSolver.h, строка 48 · function

```
int UE::Geometry::FPointPlanarSnapSolver::MinInternalPriority() const
```

AST · строки 48–48

```
48 Возвращает FMath::Min(CardinalAxisPriority, LastSegmentPriority) - FMath::Max(IntersectionPriorityDelta, KnownLengthPriorityDelta)
```

<a id="sym-675066"></a>

## UE::Geometry::FPointPlanarSnapSolver::FPointPlanarSnapSolver

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/PointPlanarSnapSolver.h, строка 51 · prototype

```
UE_API UE::Geometry::FPointPlanarSnapSolver::FPointPlanarSnapSolver()
```

[Разбор связанной реализации](symbols-0674.md#sym-673062)

<a id="sym-675067"></a>

## UE::Geometry::FPointPlanarSnapSolver::RegenerateTargetLines

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/PointPlanarSnapSolver.h, строка 62 · prototype

```
UE_API void UE::Geometry::FPointPlanarSnapSolver::RegenerateTargetLines(bool bCardinalAxes,bool bLastHistorySegment)
```

[Разбор связанной реализации](symbols-0674.md#sym-673070)

Комментарий исходника

```
Creates snap lines based on the last point in the point history. Calling the function 
with both parameters set to false clears the generated snap lines.

@param bCardinalAxes If true, the generated lines are parallel to the axes of the plane
 and pass through the last point.
@param bLastHistorySegment If true, adds a snap line through the last point that is 90
 degrees to the last segment.
```

<a id="sym-675068"></a>

## UE::Geometry::FPointPlanarSnapSolver::RegenerateTargetLinesAround

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/PointPlanarSnapSolver.h, строка 79 · prototype

```
UE_API void UE::Geometry::FPointPlanarSnapSolver::RegenerateTargetLinesAround(int32 HistoryIndex,bool bWrapAround=false,bool bGenerateIntersections=true)
```

[Разбор связанной реализации](symbols-0674.md#sym-673071)

Комментарий исходника

```
Sets the snapping lines to be based on the history points *adjacent* to the point with a 
given history index. The given index can be one beyond the ends of the current history
(i.e., -1 or PointHistoryLength) to base the lines on the first/last points.
The snap lines will be parallel to the plane axes.
Useful for moving a point to be aligned with one of its neighbors.

@param HistoryIndex Index in the range [-1, PointHistoryLength()]. The points adjacent
 to that index will be used for line generation.
@param bWrapAround If true, the first point will be considered adjacent to the last
 when HistoryIndex is 0 or PointHistoryLength()-1.
@param bGenerateIntersections If true, intersections will be generated as higher-priority
 points. Intersections are performed with generated and user-specified lines that
 lie in the plane.
```

<a id="sym-675069"></a>

## UE::Geometry::FPointPlanarSnapSolver::Reset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/PointPlanarSnapSolver.h, строка 81 · prototype

```
UE_API void UE::Geometry::FPointPlanarSnapSolver::Reset()
```

[Разбор связанной реализации](symbols-0674.md#sym-673063)

<a id="sym-675070"></a>

## UE::Geometry::FPointPlanarSnapSolver::UpdatePointHistory

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/PointPlanarSnapSolver.h, строка 84 · prototype

```
UE_API void UE::Geometry::FPointPlanarSnapSolver::UpdatePointHistory(const TArray<FVector3d> & Points)
```

[Разбор связанной реализации](symbols-0674.md#sym-673065)

Комментарий исходника

```
Point history manipulation functions. All of them remove the currently generated snap
```

<a id="sym-675071"></a>

## UE::Geometry::FPointPlanarSnapSolver::UpdatePointHistory

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/PointPlanarSnapSolver.h, строка 85 · prototype

```
UE_API void UE::Geometry::FPointPlanarSnapSolver::UpdatePointHistory(const TArray<FVector3f> & Points)
```

[Разбор связанной реализации](symbols-0674.md#sym-673066)

<a id="sym-675072"></a>

## UE::Geometry::FPointPlanarSnapSolver::AppendHistoryPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/PointPlanarSnapSolver.h, строка 86 · prototype

```
UE_API void UE::Geometry::FPointPlanarSnapSolver::AppendHistoryPoint(const FVector3d & Point)
```

[Разбор связанной реализации](symbols-0674.md#sym-673067)

<a id="sym-675073"></a>

## UE::Geometry::FPointPlanarSnapSolver::InsertHistoryPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/PointPlanarSnapSolver.h, строка 87 · prototype

```
UE_API void UE::Geometry::FPointPlanarSnapSolver::InsertHistoryPoint(const FVector3d & Point,int32 Index)
```

[Разбор связанной реализации](symbols-0674.md#sym-673068)

<a id="sym-675074"></a>

## UE::Geometry::FPointPlanarSnapSolver::RemoveHistoryPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/PointPlanarSnapSolver.h, строка 88 · prototype

```
UE_API void UE::Geometry::FPointPlanarSnapSolver::RemoveHistoryPoint(int32 Index)
```

[Разбор связанной реализации](symbols-0674.md#sym-673069)

<a id="sym-675075"></a>

## UE::Geometry::FPointPlanarSnapSolver::PointHistoryLength

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/PointPlanarSnapSolver.h, строка 89 · function

```
int32 UE::Geometry::FPointPlanarSnapSolver::PointHistoryLength()
```

Возвращает результат PointHistory.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает PointHistory.Num()
```

<a id="sym-675076"></a>

## UE::Geometry::FPointPlanarSnapSolver::UpdateSnappedPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/PointPlanarSnapSolver.h, строка 94 · prototype

```
UE_API void UE::Geometry::FPointPlanarSnapSolver::UpdateSnappedPoint(const FVector3d & PointIn)
```

[Разбор связанной реализации](symbols-0674.md#sym-673074)

<a id="sym-675077"></a>

## UE::Geometry::FPointPlanarSnapSolver::HaveActiveSnapIntersection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/PointPlanarSnapSolver.h, строка 100 · function

```
bool UE::Geometry::FPointPlanarSnapSolver::HaveActiveSnapIntersection()
```

AST · строки 100–100

```
100 Возвращает HaveActiveSnap() && bActiveSnapIsIntersection
```

<a id="sym-675078"></a>

## UE::Geometry::FPointPlanarSnapSolver::GetIntersectionSecondLine

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/PointPlanarSnapSolver.h, строка 105 · function

```
const FLine3d & UE::Geometry::FPointPlanarSnapSolver::GetIntersectionSecondLine()
```

Границы Ctags · строки 105–105

```
105 Возвращает IntersectionSecondLine
```

<a id="sym-675079"></a>

## UE::Geometry::FPointPlanarSnapSolver::DebugRender

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/PointPlanarSnapSolver.h, строка 108 · prototype

```
UE_API void UE::Geometry::FPointPlanarSnapSolver::DebugRender(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0674.md#sym-673076)

Комментарий исходника

```
Draws the current snap targets (for debugging)
```

<a id="sym-675080"></a>

## UE::Geometry::FPointPlanarSnapSolver::ResetGenerated

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/PointPlanarSnapSolver.h, строка 125 · prototype

```
UE_API void UE::Geometry::FPointPlanarSnapSolver::ResetGenerated()
```

[Разбор связанной реализации](symbols-0674.md#sym-673064)

<a id="sym-675081"></a>

## UE::Geometry::FPointPlanarSnapSolver::GenerateLineIntersectionTargets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/PointPlanarSnapSolver.h, строка 126 · prototype

```
UE_API void UE::Geometry::FPointPlanarSnapSolver::GenerateLineIntersectionTargets()
```

[Разбор связанной реализации](symbols-0674.md#sym-673072)

<a id="sym-675082"></a>

## UE::Geometry::FPointPlanarSnapSolver::GenerateTargets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/PointPlanarSnapSolver.h, строка 127 · prototype

```
UE_API void UE::Geometry::FPointPlanarSnapSolver::GenerateTargets(const FVector3d & PointIn)
```

[Разбор связанной реализации](symbols-0674.md#sym-673073)

<a id="sym-675083"></a>

## UE::Geometry::FRaySpatialSnapSolver::FRaySpatialSnapSolver

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/RaySpatialSnapSolver.h, строка 27 · prototype

```
UE_API UE::Geometry::FRaySpatialSnapSolver::FRaySpatialSnapSolver()
```

[Разбор связанной реализации](symbols-0674.md#sym-673077)

<a id="sym-675084"></a>

## UE::Geometry::FRaySpatialSnapSolver::UpdateSnappedPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/RaySpatialSnapSolver.h, строка 42 · prototype

```
UE_API void UE::Geometry::FRaySpatialSnapSolver::UpdateSnappedPoint(const FRay3d & Ray)
```

[Разбор связанной реализации](symbols-0674.md#sym-673079)

Комментарий исходника

```
Solve the snapping problem
```

<a id="sym-675085"></a>

## UE::Geometry::FRaySpatialSnapSolver::Draw

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/RaySpatialSnapSolver.h, строка 49 · prototype

```
UE_API void UE::Geometry::FRaySpatialSnapSolver::Draw(FToolDataVisualizer * Renderer,float LineLength,TMap<int,FLinearColor> * ColorMap=nullptr)
```

[Разбор связанной реализации](symbols-0674.md#sym-673081)

Комментарий исходника

```
Visualization of snap targets and result (if available)
```

<a id="sym-675086"></a>

## UE::Geometry::FRaySpatialSnapSolver::GenerateTargetPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Snapping/RaySpatialSnapSolver.h, строка 54 · prototype

```
UE_API void UE::Geometry::FRaySpatialSnapSolver::GenerateTargetPoints(const FRay3d & Ray)
```

[Разбор связанной реализации](symbols-0674.md#sym-673078)

<a id="sym-675087"></a>

## UE::Geometry::SplineUtil::FDrawSplineSettings::FDrawSplineSettings

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/SplineUtil.h, строка 25 · prototype

```
UE_API UE::Geometry::SplineUtil::FDrawSplineSettings::FDrawSplineSettings()
```

[Разбор связанной реализации](symbols-0674.md#sym-673082)

<a id="sym-675088"></a>

## UE::Geometry::SplineUtil::DrawSpline

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/SplineUtil.h, строка 39 · prototype

```
void UE::Geometry::SplineUtil::DrawSpline(const USplineComponent & SplineComp,IToolsContextRenderAPI & RenderAPI,const FDrawSplineSettings & Settings)
```

[Разбор связанной реализации](symbols-0674.md#sym-673083)

<a id="sym-675089"></a>

## UE::Geometry::SplineUtil::ProjectSplineToSurface

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/SplineUtil.h, строка 45 · prototype

```
void UE::Geometry::SplineUtil::ProjectSplineToSurface(FInterpCurveVector & OutputSpline,const FInterpCurveVector & InputSpline,const UE::Geometry::FDynamicMeshAABBTree3 & SurfaceAABBTree,const FTransform & SplineTransform,const FTransform & MeshTransform,double DistanceThreshold=10.0,int32 MaxNewPoints=100)
```

[Разбор связанной реализации](symbols-0674.md#sym-673085)

Комментарий исходника

```
Iteratively subdivide and project a spline so that it lies on the given surface.
NOTE: Point tangents for newly added points are computed using the spline derivative and local surface tangent plane. Rotations and Scales are not handled by this function.
```

<a id="sym-675090"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/TargetInterfaces/DynamicMeshCommitter.h, строка 12 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-675091"></a>

## IDynamicMeshCommitter::FDynamicMeshCommitInfo::FDynamicMeshCommitInfo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/TargetInterfaces/DynamicMeshCommitter.h, строка 37 · function

```
IDynamicMeshCommitter::FDynamicMeshCommitInfo::FDynamicMeshCommitInfo(bool bInitValue)
```

AST · строки 37–46

```
39 Записывает в bPositionsChanged значение bTopologyChanged = bPolygroupsChanged = bNormalsChanged = bTangentsChanged = bUVsChanged = bVertexColorsChanged = bInitValue
```

<a id="sym-675092"></a>

## IDynamicMeshCommitter::FDynamicMeshCommitInfo::FDynamicMeshCommitInfo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/TargetInterfaces/DynamicMeshCommitter.h, строка 49 · function

```
IDynamicMeshCommitter::FDynamicMeshCommitInfo::FDynamicMeshCommitInfo()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-675093"></a>

## IDynamicMeshCommitter::CommitDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/TargetInterfaces/DynamicMeshCommitter.h, строка 67 · function

```
void IDynamicMeshCommitter::CommitDynamicMesh(const UE::Geometry::FDynamicMesh3 & Mesh)
```

AST · строки 67–71

```
69 Объявляет — FDynamicMeshCommitInfo CommitInfo;
70 Вызывает CommitDynamicMesh(Mesh, CommitInfo)
```

<a id="sym-675094"></a>

## IDynamicMeshCommitter::CommitDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/TargetInterfaces/DynamicMeshCommitter.h, строка 72 · prototype

```
void IDynamicMeshCommitter::CommitDynamicMesh(const UE::Geometry::FDynamicMesh3 & Mesh,const FDynamicMeshCommitInfo & CommitInfo)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-675095"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/TargetInterfaces/DynamicMeshProvider.h, строка 16 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-675096"></a>

## IDynamicMeshProvider::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/TargetInterfaces/DynamicMeshProvider.h, строка 32 · prototype

```
UE::Geometry::FDynamicMesh3 IDynamicMeshProvider::GetDynamicMesh()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-675097"></a>

## IDynamicMeshProvider::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/TargetInterfaces/DynamicMeshProvider.h, строка 42 · prototype

```
UE_API UE::Geometry::FDynamicMesh3 IDynamicMeshProvider::GetDynamicMesh(bool bRequestTangents)
```

[Разбор связанной реализации](symbols-0674.md#sym-673089)

Комментарий исходника

```
Gives a copy of a dynamic mesh for tools to operate on.

@param bRequestTangents Request tangents on the returned mesh. Not required if tangents are not on the source data and the provider does not have a standard way to generate them.

Note: Default implementation simply returns GetDynamicMesh(). Overloaded implementations for e.g., Static and Skeletal Mesh sources will enable (and compute if needed) additional tangent data.
```

<a id="sym-675098"></a>

## IDynamicMeshProvider::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/TargetInterfaces/DynamicMeshProvider.h, строка 52 · prototype

```
UE_API UE::Geometry::FDynamicMesh3 IDynamicMeshProvider::GetDynamicMesh(const FGetMeshParameters & InGetMeshParams)
```

[Разбор связанной реализации](symbols-0674.md#sym-673090)

Комментарий исходника

```
Gives a copy of a dynamic mesh for tools to operate on.

@param InGetMeshParams Request specific LOD and/or tangents on the returned mesh.
bWantMeshTangents not required if tangents are not on the source data and the provider does not have a standard way to generate them.

Note: Default implementation simply returns GetDynamicMesh(). Overloaded implementations for e.g., Static and Skeletal Mesh sources will enable (and compute if needed) additional tangent data.
```

<a id="sym-675099"></a>

## IPersistentDynamicMeshSource::GetDynamicMeshContainer

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/TargetInterfaces/DynamicMeshSource.h, строка 29 · prototype

```
UDynamicMesh * IPersistentDynamicMeshSource::GetDynamicMeshContainer()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-675100"></a>

## IPersistentDynamicMeshSource::CommitDynamicMeshChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/TargetInterfaces/DynamicMeshSource.h, строка 36 · prototype

```
void IPersistentDynamicMeshSource::CommitDynamicMeshChange(TUniquePtr<FToolCommandChange> Change,const FText & ChangeMessage)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-675101"></a>

## IPersistentDynamicMeshSource::HasDynamicMeshComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/TargetInterfaces/DynamicMeshSource.h, строка 45 · function

```
bool IPersistentDynamicMeshSource::HasDynamicMeshComponent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-675102"></a>

## IPersistentDynamicMeshSource::GetDynamicMeshComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/TargetInterfaces/DynamicMeshSource.h, строка 50 · function

```
UDynamicMeshComponent * IPersistentDynamicMeshSource::GetDynamicMeshComponent()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 50–50

```
50 Возвращает nullptr
```

<a id="sym-675103"></a>

## IToolHostCustomizationAPI::SupportsAcceptCancelButtonOverride

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolHostCustomizationAPI.h, строка 32 · function

```
bool IToolHostCustomizationAPI::SupportsAcceptCancelButtonOverride()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-675104"></a>

## IToolHostCustomizationAPI::FAcceptCancelButtonOverrideParams::__anon04c550150102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolHostCustomizationAPI.h, строка 40 · function

```
IToolHostCustomizationAPI::FAcceptCancelButtonOverrideParams::__anon04c550150102()
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — []
40 Возвращает true
```

<a id="sym-675105"></a>

## IToolHostCustomizationAPI::RequestAcceptCancelButtonOverride

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolHostCustomizationAPI.h, строка 60 · function

```
bool IToolHostCustomizationAPI::RequestAcceptCancelButtonOverride(FAcceptCancelButtonOverrideParams & Params)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–60

```
60 Возвращает false
```

<a id="sym-675106"></a>

## IToolHostCustomizationAPI::SupportsCompleteButtonOverride

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolHostCustomizationAPI.h, строка 62 · function

```
bool IToolHostCustomizationAPI::SupportsCompleteButtonOverride()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–62

```
62 Возвращает false
```

<a id="sym-675107"></a>

## IToolHostCustomizationAPI::RequestCompleteButtonOverride

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolHostCustomizationAPI.h, строка 85 · function

```
bool IToolHostCustomizationAPI::RequestCompleteButtonOverride(FCompleteButtonOverrideParams & Params)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–85

```
85 Возвращает false
```

<a id="sym-675108"></a>

## IToolHostCustomizationAPI::ClearButtonOverrides

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolHostCustomizationAPI.h, строка 94 · prototype

```
void IToolHostCustomizationAPI::ClearButtonOverrides()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-675109"></a>

## IToolHostCustomizationAPI::Find

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolHostCustomizationAPI.h, строка 100 · prototype

```
TScriptInterface<IToolHostCustomizationAPI> IToolHostCustomizationAPI::Find(UInteractiveToolManager * ToolManager)
```

[Разбор связанной реализации](symbols-0674.md#sym-673107)

Комментарий исходника

```
@return existing IToolHostCustomizationAPI registered in context store via the ToolManager, or nullptr if not found
```

<a id="sym-675110"></a>

## ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSceneQueriesUtil.h, строка 23 · prototype

```
double ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD()
```

[Разбор связанной реализации](symbols-0674.md#sym-673108)

Комментарий исходника

```
@return global visual angle snap threshold (default is 1 degree)
```

<a id="sym-675111"></a>

## ToolSceneQueriesUtil::PointSnapQuery

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSceneQueriesUtil.h, строка 31 · prototype

```
bool ToolSceneQueriesUtil::PointSnapQuery(const UInteractiveTool * Tool,const FVector3d & Point1,const FVector3d & Point2,double VisualAngleThreshold=0)
```

[Разбор связанной реализации](symbols-0674.md#sym-673109)

Комментарий исходника

```
Test if two points are close enough to snap together.
This is done by computing visual angle between points for current camera position.
@param VisualAngleThreshold visual angle threshold to use. If 0, GetDefaultVisualAngleSnapThresh() is used
@return true if visual angle is < threshold
```

<a id="sym-675112"></a>

## ToolSceneQueriesUtil::PointSnapQuery

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSceneQueriesUtil.h, строка 38 · prototype

```
bool ToolSceneQueriesUtil::PointSnapQuery(const FViewCameraState & CameraState,const FVector3d & Point1,const FVector3d & Point2,double VisualAngleThreshold=0)
```

[Разбор связанной реализации](symbols-0674.md#sym-673110)

Комментарий исходника

```
Test if two points are close enough to snap together.
This is done by computing visual angle between points for current camera position.
@param VisualAngleThreshold visual angle threshold to use. If 0, GetDefaultVisualAngleSnapThresh() is used
```

<a id="sym-675113"></a>

## ToolSceneQueriesUtil::PointSnapMetric

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSceneQueriesUtil.h, строка 47 · prototype

```
double ToolSceneQueriesUtil::PointSnapMetric(const FViewCameraState & CameraState,const FVector3d & Point1,const FVector3d & Point2)
```

[Разбор связанной реализации](symbols-0674.md#sym-673111)

Комментарий исходника

```
Get a measurement for testing whether two points can snap together, useful for choosing the best snap point among multiple
options. For perspective mode, the returned metric is the "visual angle" between the points, which is the angle between the points
to the camera scaled such that the visual angle between the horizontal bounds of the view is 90. For orthographic mode, it is a 
projected distance onto the view plane scaled such that the distance between the horizontal bounds of the view is 90.
Thus, the metric is suitable for comparing against a visual angle snap threshold to determine if snapping should happen.
```

<a id="sym-675114"></a>

## ToolSceneQueriesUtil::CalculateViewVisualAngleD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSceneQueriesUtil.h, строка 52 · prototype

```
double ToolSceneQueriesUtil::CalculateViewVisualAngleD(const UInteractiveTool * Tool,const FVector3d & Point1,const FVector3d & Point2)
```

[Разбор связанной реализации](symbols-0674.md#sym-673112)

Комментарий исходника

```
@return visual angle between two 3D points, relative to the current camera position
```

<a id="sym-675115"></a>

## ToolSceneQueriesUtil::CalculateViewVisualAngleD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSceneQueriesUtil.h, строка 58 · prototype

```
double ToolSceneQueriesUtil::CalculateViewVisualAngleD(const FViewCameraState & CameraState,const FVector3d & Point1,const FVector3d & Point2)
```

[Разбор связанной реализации](symbols-0674.md#sym-673113)

Комментарий исходника

```
@return visual angle between two 3D points, relative to the current camera position
```

<a id="sym-675116"></a>

## ToolSceneQueriesUtil::CalculateNormalizedViewVisualAngleD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSceneQueriesUtil.h, строка 63 · prototype

```
double ToolSceneQueriesUtil::CalculateNormalizedViewVisualAngleD(const FViewCameraState & CameraState,const FVector3d & Point1,const FVector3d & Point2)
```

[Разбор связанной реализации](symbols-0674.md#sym-673114)

Комментарий исходника

```
@return visual angle between two 3D points, relative to the current camera position, normalized relative to 90-degree FOV
```

<a id="sym-675117"></a>

## ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSceneQueriesUtil.h, строка 70 · prototype

```
double ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD(const UInteractiveTool * Tool,const FVector3d & Point,double TargetVisualAngleDeg)
```

[Разбор связанной реализации](symbols-0674.md#sym-673115)

Комментарий исходника

```
@return (approximate) 3D dimension that corresponds to a radius of target visual angle around Point, for current camera position
```

<a id="sym-675118"></a>

## ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSceneQueriesUtil.h, строка 75 · prototype

```
double ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD(const FViewCameraState & CameraState,const FVector3d & Point,double TargetVisualAngleDeg)
```

[Разбор связанной реализации](symbols-0674.md#sym-673116)

Комментарий исходника

```
@return (approximate) 3D dimension that corresponds to a radius of target visual angle around Point
```

<a id="sym-675119"></a>

## ToolSceneQueriesUtil::IsPointVisible

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSceneQueriesUtil.h, строка 82 · prototype

```
bool ToolSceneQueriesUtil::IsPointVisible(const FViewCameraState & CameraState,const FVector3d & Point)
```

[Разбор связанной реализации](symbols-0674.md#sym-673117)

Комментарий исходника

```
@return false if point is not currently visible (approximately)
```

<a id="sym-675120"></a>

## ToolSceneQueriesUtil::FindSceneSnapPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSceneQueriesUtil.h, строка 117 · prototype

```
bool ToolSceneQueriesUtil::FindSceneSnapPoint(FFindSceneSnapPointParams & Params)
```

[Разбор связанной реализации](symbols-0674.md#sym-673119)

Комментарий исходника

```
Run a query against the scene to find the best SnapPointOut for the given Point
```

<a id="sym-675121"></a>

## ToolSceneQueriesUtil::FindSceneSnapPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSceneQueriesUtil.h, строка 128 · prototype

```
bool ToolSceneQueriesUtil::FindSceneSnapPoint(const UInteractiveTool * Tool,const FVector3d & Point,FVector3d & SnapPointOut,bool bVertices=true,bool bEdges=false,double VisualAngleThreshold=0,FSnapGeometry * SnapGeometry=nullptr,FVector * DebugTriangleOut=nullptr)
```

[Разбор связанной реализации](symbols-0674.md#sym-673118)

Комментарий исходника

```
Run a query against the scene to find the best SnapPointOut for the given Point
@param bVertices if true, try snapping to mesh vertices in the scene
@param bEdges if true, try snapping to mesh triangle edges in the scene
@param VisualAngleThreshold visual angle threshold to use. If 0, GetDefaultVisualAngleSnapThresh() is used
@param SnapGeometry world-space position of the snap geometry (point/line/polygon)
@param DebugTriangleOut if non-null, triangle containing snap is returned if a snap is found
@return true if a valid snap point was found
```

<a id="sym-675122"></a>

## ToolSceneQueriesUtil::FindWorldGridSnapPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSceneQueriesUtil.h, строка 135 · prototype

```
bool ToolSceneQueriesUtil::FindWorldGridSnapPoint(const UInteractiveTool * Tool,const FVector3d & QueryPoint,FVector3d & GridSnapPointOut)
```

[Разбор связанной реализации](symbols-0674.md#sym-673120)

Комментарий исходника

```
Run a query against the scene to find the nearest WorldGrid snap point
```

<a id="sym-675123"></a>

## ToolSceneQueriesUtil::SnapDistanceToWorldGridSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSceneQueriesUtil.h, строка 140 · prototype

```
double ToolSceneQueriesUtil::SnapDistanceToWorldGridSize(const UInteractiveTool * Tool,const double Distance)
```

[Разбор связанной реализации](symbols-0674.md#sym-673121)

Комментарий исходника

```
Round the given distance to the nearest multiple of the world grid cell size
```

<a id="sym-675124"></a>

## ToolSceneQueriesUtil::IsVisibleObjectHit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSceneQueriesUtil.h, строка 145 · prototype

```
bool ToolSceneQueriesUtil::IsVisibleObjectHit(const FHitResult & HitResult)
```

[Разбор связанной реализации](symbols-0674.md#sym-673122)

Комментарий исходника

```
@return true if HitResult is a hit on a visible Component of a visible Actor (provides correct result in Editor)
```

<a id="sym-675125"></a>

## ToolSceneQueriesUtil::FindNearestVisibleObjectHit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSceneQueriesUtil.h, строка 157 · prototype

```
bool ToolSceneQueriesUtil::FindNearestVisibleObjectHit(UWorld * World,FHitResult & HitResultOut,const FVector & Start,const FVector & End,const TArray<const UPrimitiveComponent * > * IgnoreComponents=nullptr,const TArray<const UPrimitiveComponent * > * InvisibleComponentsToInclude=nullptr)
```

[Разбор связанной реализации](symbols-0674.md#sym-673123)

Комментарий исходника

```
Find the nearest object hit by the LineTrace from Start to End that is currently visible (provides correct result in Editor)
@param World the world to trace into
@param HitResultOut the resulting hit, if true is returned
@param Start start point of line
@param End end point of line
@param IgnoreComponents optional list of Components to ignore
@param InvisibleComponentsToInclude optional list of Components to explicitly include, even if they are not visible
@return true if a visible hit was found
```

<a id="sym-675126"></a>

## ToolSceneQueriesUtil::FindNearestVisibleObjectHit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSceneQueriesUtil.h, строка 171 · prototype

```
bool ToolSceneQueriesUtil::FindNearestVisibleObjectHit(UWorld * World,FHitResult & HitResultOut,const FRay & Ray,const TArray<const UPrimitiveComponent * > * IgnoreComponents=nullptr,const TArray<const UPrimitiveComponent * > * InvisibleComponentsToInclude=nullptr)
```

[Разбор связанной реализации](symbols-0674.md#sym-673124)

Комментарий исходника

```
Find the nearest object hit by the LineTrace from Start to End that is currently visible (provides correct result in Editor)
@param World the world to trace into
@param HitResultOut the resulting hit, if true is returned
@param Ray hit ray
@param IgnoreComponents optional list of Components to ignore
@param InvisibleComponentsToInclude optional list of Components to explicitly include, even if they are not visible
@return true if a visible hit was found
```

<a id="sym-675127"></a>

## ToolSceneQueriesUtil::FindNearestVisibleObjectHit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSceneQueriesUtil.h, строка 186 · prototype

```
bool ToolSceneQueriesUtil::FindNearestVisibleObjectHit(USceneSnappingManager * SnappingManager,FHitResult & HitResultOut,const FRay & Ray,const TArray<const UPrimitiveComponent * > * IgnoreComponents=nullptr,const TArray<const UPrimitiveComponent * > * InvisibleComponentsToInclude=nullptr)
```

[Разбор связанной реализации](symbols-0674.md#sym-673125)

Комментарий исходника

```
Find the nearest object hit by the LineTrace from Start to End that is currently visible (provides correct result in Editor)
@param HitResultOut the resulting hit, if true is returned
@param Start start point of line
@param End end point of line
@param IgnoreComponents optional list of Components to ignore
@param InvisibleComponentsToInclude optional list of Components to explicitly include, even if they are not visible
@return true if a visible hit was found
```

<a id="sym-675128"></a>

## ToolSceneQueriesUtil::FindNearestVisibleObjectHit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSceneQueriesUtil.h, строка 202 · prototype

```
bool ToolSceneQueriesUtil::FindNearestVisibleObjectHit(const UInteractiveTool * Tool,FHitResult & HitResultOut,const FVector & Start,const FVector & End,const TArray<const UPrimitiveComponent * > * IgnoreComponents=nullptr,const TArray<const UPrimitiveComponent * > * InvisibleComponentsToInclude=nullptr)
```

[Разбор связанной реализации](symbols-0674.md#sym-673126)

Комментарий исходника

```
Find the nearest object hit by the LineTrace from Start to End that is currently visible (provides correct result in Editor)
@param HitResultOut the resulting hit, if true is returned
@param Start start point of line
@param End end point of line
@param IgnoreComponents optional list of Components to ignore
@param InvisibleComponentsToInclude optional list of Components to explicitly include, even if they are not visible
@return true if a visible hit was found
```

<a id="sym-675129"></a>

## ToolSceneQueriesUtil::FindNearestVisibleObjectHit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSceneQueriesUtil.h, строка 215 · prototype

```
bool ToolSceneQueriesUtil::FindNearestVisibleObjectHit(const UInteractiveTool * Tool,FHitResult & HitResultOut,const FRay & Ray,const TArray<const UPrimitiveComponent * > * IgnoreComponents=nullptr,const TArray<const UPrimitiveComponent * > * InvisibleComponentsToInclude=nullptr)
```

[Разбор связанной реализации](symbols-0674.md#sym-673127)

Комментарий исходника

```
Find the nearest object hit by the LineTrace from Start to End that is currently visible (provides correct result in Editor)
@param HitResultOut the resulting hit, if true is returned
@param Ray hit ray
@param IgnoreComponents optional list of Components to ignore
@param InvisibleComponentsToInclude optional list of Components to explicitly include, even if they are not visible
@return true if a visible hit was found
```

<a id="sym-675130"></a>

## ToolSetupUtil::GetDefaultMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 25 · prototype

```
UMaterialInterface * ToolSetupUtil::GetDefaultMaterial()
```

[Разбор связанной реализации](symbols-0674.md#sym-673128)

Комментарий исходника

```
Get the default material for surfaces
```

<a id="sym-675131"></a>

## ToolSetupUtil::GetDefaultMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 33 · prototype

```
UMaterialInterface * ToolSetupUtil::GetDefaultMaterial(UInteractiveToolManager * ToolManager,UMaterialInterface * SourceMaterial=nullptr)
```

[Разбор связанной реализации](symbols-0674.md#sym-673129)

Комментарий исходника

```
Get the default material to use for objects in an InteractiveTool. Optionally use SourceMaterial if it is valid.
@param SourceMaterial optional material to use if available
@return default material to use for objects in a tool.
```

<a id="sym-675132"></a>

## ToolSetupUtil::GetVertexColorMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 38 · prototype

```
UMaterialInstanceDynamic * ToolSetupUtil::GetVertexColorMaterial(UInteractiveToolManager * ToolManager,bool bTwoSided=false)
```

[Разбор связанной реализации](symbols-0674.md#sym-673130)

Комментарий исходника

```
@return configurable vertex color material
```

<a id="sym-675133"></a>

## ToolSetupUtil::GetVertexColorSculptMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 43 · prototype

```
UMaterialInterface * ToolSetupUtil::GetVertexColorSculptMaterial(UInteractiveToolManager * ToolManager)
```

[Разбор связанной реализации](symbols-0674.md#sym-673131)

Комментарий исходника

```
@return a vertex color material with sculpt-material shading
```

<a id="sym-675134"></a>

## ToolSetupUtil::GetDefaultWorkingMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 49 · prototype

```
UMaterialInterface * ToolSetupUtil::GetDefaultWorkingMaterial(UInteractiveToolManager * ToolManager)
```

[Разбор связанной реализации](symbols-0674.md#sym-673132)

Комментарий исходника

```
@return default material to use for "Working"/In-Progress animations
```

<a id="sym-675135"></a>

## ToolSetupUtil::GetDefaultWorkingMaterialInstance

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 54 · prototype

```
UMaterialInstanceDynamic * ToolSetupUtil::GetDefaultWorkingMaterialInstance(UInteractiveToolManager * ToolManager)
```

[Разбор связанной реализации](symbols-0674.md#sym-673133)

Комментарий исходника

```
@return default material instance to use for "Working"/In-Progress animations
```

<a id="sym-675136"></a>

## ToolSetupUtil::GetDefaultErrorMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 59 · prototype

```
UMaterialInstanceDynamic * ToolSetupUtil::GetDefaultErrorMaterial(UInteractiveToolManager * ToolManager)
```

[Разбор связанной реализации](symbols-0674.md#sym-673134)

Комментарий исходника

```
@return default material instance to use for "Error" animations
```

<a id="sym-675137"></a>

## ToolSetupUtil::GetUVCheckerboardMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 67 · prototype

```
UMaterialInstanceDynamic * ToolSetupUtil::GetUVCheckerboardMaterial(double CheckerDensity=20.0)
```

[Разбор связанной реализации](symbols-0674.md#sym-673135)

Комментарий исходника

```
Get a black-and-white NxN checkerboard material
@param CheckerDensity Number of checks along row/column
@return default material to use for uv checkerboard visualizations
```

<a id="sym-675138"></a>

## ToolSetupUtil::GetDefaultBrushVolumeMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 73 · prototype

```
UMaterialInstanceDynamic * ToolSetupUtil::GetDefaultBrushVolumeMaterial(UInteractiveToolManager * ToolManager)
```

[Разбор связанной реализации](symbols-0674.md#sym-673136)

Комментарий исходника

```
@return default material to use for brush volume indicators (for instance, a spherical sculpt brush).
```

<a id="sym-675139"></a>

## ToolSetupUtil::GetDefaultBrushAlphaMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 86 · prototype

```
UMaterialInstanceDynamic * ToolSetupUtil::GetDefaultBrushAlphaMaterial(UInteractiveToolManager * ToolManager)
```

[Разбор связанной реализации](symbols-0674.md#sym-673137)

Комментарий исходника

```
Get a Material to use with a square brush plane/ROI indicator that has an analytic falloff function combined w/ an alpha mask texture.
Falloff value will be used for both color and opacity, rendered as Additive with depth-testing disabled
Material Parameters:
 "BrushAlpha" - Texture2D Parameter for brush alpha texture map
 "AlphaPower" - configure whether BrushAlpha texture is multiplied w/ analytic falloff (0 -> disabled, 1 -> enabled)
 "FalloffRatio" - float in range [0,1] that corresponds to width of brush falloff region
 "FalloffMode" - float in range [0,1] used to interpolate between Smooth (0) -> Linear (0.3333) -> Inverse (0.6666) -> Round (1.0)
 "FalloffShape" - float in range [0,1] used to interpolate between Circular (0.0) and Square (1.0) 
 "IntensityScale" - float in range [0,1], multiplier on brightness of falloff highlight (default 0.2)
```

<a id="sym-675140"></a>

## ToolSetupUtil::GetDefaultSculptMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 93 · prototype

```
UMaterialInterface * ToolSetupUtil::GetDefaultSculptMaterial(UInteractiveToolManager * ToolManager)
```

[Разбор связанной реализации](symbols-0674.md#sym-673138)

Комментарий исходника

```
@return Sculpt Material 1
```

<a id="sym-675141"></a>

## ToolSetupUtil::GetTransparentSculptMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 100 · prototype

```
UMaterialInstanceDynamic * ToolSetupUtil::GetTransparentSculptMaterial(UInteractiveToolManager * ToolManager,const FLinearColor & Color,double Opacity,bool bTwoSided)
```

[Разбор связанной реализации](symbols-0674.md#sym-673139)

Комментарий исходника

```
@param bTwoSided A two sided material has some rendering artifacts in a transparent material because of indeterminate
 ordering of triangles within the mesh. Still, it is sometimes useful despite these flaws.
@return Transparent two-sided material suitable for sculpting (has some shine and a Fresnel effect)
```

<a id="sym-675142"></a>

## ToolSetupUtil::GetImageBasedSculptMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 114 · prototype

```
UMaterialInterface * ToolSetupUtil::GetImageBasedSculptMaterial(UInteractiveToolManager * ToolManager,ImageMaterialType Type)
```

[Разбор связанной реализации](symbols-0674.md#sym-673140)

Комментарий исходника

```
@return Image-based sculpt material instance, based ImageMaterialType
```

<a id="sym-675143"></a>

## ToolSetupUtil::GetCustomImageBasedSculptMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 119 · prototype

```
UMaterialInstanceDynamic * ToolSetupUtil::GetCustomImageBasedSculptMaterial(UInteractiveToolManager * ToolManager,UTexture * SetImage)
```

[Разбор связанной реализации](symbols-0674.md#sym-673141)

Комментарий исходника

```
@return Image-based sculpt material that supports changing the image
```

<a id="sym-675144"></a>

## ToolSetupUtil::GetSelectionMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 125 · prototype

```
UMaterialInterface * ToolSetupUtil::GetSelectionMaterial(UInteractiveToolManager * ToolManager)
```

[Разбор связанной реализации](symbols-0674.md#sym-673142)

Комментарий исходника

```
@return Selection Material 1
```

<a id="sym-675145"></a>

## ToolSetupUtil::GetSelectionMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 130 · prototype

```
UMaterialInterface * ToolSetupUtil::GetSelectionMaterial(const FLinearColor & UseColor,UInteractiveToolManager * ToolManager,float DepthBias=0.0f)
```

[Разбор связанной реализации](symbols-0674.md#sym-673143)

Комментарий исходника

```
@return Selection Material 1 with custom color and optional depth bias (depth bias moves vertices towards the camera)
```

<a id="sym-675146"></a>

## ToolSetupUtil::GetSimpleCustomMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 137 · prototype

```
UMaterialInstanceDynamic * ToolSetupUtil::GetSimpleCustomMaterial(UInteractiveToolManager * ToolManager,const FLinearColor & Color,float Opacity)
```

[Разбор связанной реализации](symbols-0674.md#sym-673144)

Комментарий исходника

```
@return Simple material with configurable color and opacity. Note that the material 
 will have translucent blend mode, which can interact poorly with overlapping translucent
 objects, so use the other overload if you do not need opacity control.
```

<a id="sym-675147"></a>

## ToolSetupUtil::GetSimpleCustomMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 142 · prototype

```
UMaterialInstanceDynamic * ToolSetupUtil::GetSimpleCustomMaterial(UInteractiveToolManager * ToolManager,const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-0674.md#sym-673145)

Комментарий исходника

```
@return Simple material with configurable color. The material will have opaque blend mode.
```

<a id="sym-675148"></a>

## ToolSetupUtil::GetCustomDepthOffsetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 149 · prototype

```
UMaterialInstanceDynamic * ToolSetupUtil::GetCustomDepthOffsetMaterial(UInteractiveToolManager * ToolManager,const FLinearColor & Color,float DepthBias,float Opacity)
```

[Разбор связанной реализации](symbols-0674.md#sym-673148)

Комментарий исходника

```
@return Simple material with configurable depth bias, color, and opacity. Note that the material
 will have translucent blend mode, which can interact poorly with overlapping translucent
 objects, so use the other overload if you do not need opacity control.
```

<a id="sym-675149"></a>

## ToolSetupUtil::GetCustomDepthOffsetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 154 · prototype

```
UMaterialInstanceDynamic * ToolSetupUtil::GetCustomDepthOffsetMaterial(UInteractiveToolManager * ToolManager,const FLinearColor & Color,float DepthBias)
```

[Разбор связанной реализации](symbols-0674.md#sym-673149)

Комментарий исходника

```
@return Simple material with configurable depth bias and color. The material will have opaque blend mode.
```

<a id="sym-675150"></a>

## ToolSetupUtil::GetCustomTwoSidedDepthOffsetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 161 · prototype

```
UMaterialInstanceDynamic * ToolSetupUtil::GetCustomTwoSidedDepthOffsetMaterial(UInteractiveToolManager * ToolManager,const FLinearColor & Color,float DepthBias,float Opacity)
```

[Разбор связанной реализации](symbols-0674.md#sym-673146)

Комментарий исходника

```
@return Simple two-sided material with configurable depth bias, color, and opacity. Note that 
 the material will have translucent blend mode, which can interact poorly with overlapping translucent
 objects, so use the other overload if you do not need opacity control.
```

<a id="sym-675151"></a>

## ToolSetupUtil::GetCustomTwoSidedDepthOffsetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 166 · prototype

```
UMaterialInstanceDynamic * ToolSetupUtil::GetCustomTwoSidedDepthOffsetMaterial(UInteractiveToolManager * ToolManager,const FLinearColor & Color,float DepthBias)
```

[Разбор связанной реализации](symbols-0674.md#sym-673147)

Комментарий исходника

```
@return Simple two-sided material with configurable depth bias and color. The material will have opaque blend mode.
```

<a id="sym-675152"></a>

## ToolSetupUtil::GetDefaultEditVolumeMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 171 · prototype

```
UMaterialInterface * ToolSetupUtil::GetDefaultEditVolumeMaterial()
```

[Разбор связанной реализации](symbols-0674.md#sym-673150)

Комментарий исходника

```
@return Material used when editing AVolume objects using our tools.
```

<a id="sym-675153"></a>

## ToolSetupUtil::GetDefaultPointComponentMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 183 · prototype

```
UMaterialInterface * ToolSetupUtil::GetDefaultPointComponentMaterial(UInteractiveToolManager * ToolManager,bool bDepthTested=true)
```

[Разбор связанной реализации](symbols-0674.md#sym-673151)

Комментарий исходника

```
Gets a custom material suitable for use with UPointSetComponent for square points.

@param bDepthTested If true, the material will be depth tested as normal. If false, occluded points will still be
 displayed but dimmed.
 Note that the current implementations of the depth-tested and non-depth-tested modes use opaque and translucent 
 blend modes, respectively, and so inherit their limitations. Specifically, opaque does not support opacity, 
 and translucent does not always follow correct draw order relative to other translucent objects, which means
 that depth bias cannot reliably order lines within a non-depth-tested line set component.
```

<a id="sym-675154"></a>

## ToolSetupUtil::GetRoundPointComponentMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 194 · prototype

```
UMaterialInterface * ToolSetupUtil::GetRoundPointComponentMaterial(UInteractiveToolManager * ToolManager,bool bDepthTested=true)
```

[Разбор связанной реализации](symbols-0674.md#sym-673152)

Комментарий исходника

```
Gets a custom material suitable for use with UPointSetComponent for round points.
Note that this material uses translucent blend mode, and therefore can't always follow the correct draw order
relative to other translucent objects (and within the point set). If this is not acceptible, you will need to use
the depth tested square point material (GetDefaultPointComponentMaterial with bDepthTested = true).

@param bDepthTested If true, the material will be depth tested as normal. If false, occluded portions of lines
 will still be displayed, but dashed and dimmed.
```

<a id="sym-675155"></a>

## ToolSetupUtil::GetDefaultLineComponentMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 206 · prototype

```
UMaterialInterface * ToolSetupUtil::GetDefaultLineComponentMaterial(UInteractiveToolManager * ToolManager,bool bDepthTested=true)
```

[Разбор связанной реализации](symbols-0674.md#sym-673153)

Комментарий исходника

```
Gets a custom material suitable for use with ULineSetComponent.

@param bDepthTested If true, the material will be depth tested as normal. If false, occluded portions of lines
 will still be displayed, but dashed and dimmed. 
 Note that the current implementations of the depth-tested and non-depth-tested modes use opaque and translucent 
 blend modes, respectively, and so inherit their limitations. Specifically, opaque does not support opacity, 
 and translucent does not always follow correct draw order relative to other translucent objects, which means
 that depth bias cannot reliably order lines within a non-depth-tested line set component.
```

<a id="sym-675156"></a>

## ToolSetupUtil::GetContrastAdjustmentCurve

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 211 · prototype

```
UCurveFloat * ToolSetupUtil::GetContrastAdjustmentCurve(UInteractiveToolManager * ToolManager)
```

[Разбор связанной реализации](symbols-0674.md#sym-673154)

Комментарий исходника

```
@return a curve asset used for contrast adjustments when using a texture map for displacements.
```

<a id="sym-675157"></a>

## ToolSetupUtil::GetDefaultWorldReferenceFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 220 · prototype

```
UE::Geometry::FFrame3d ToolSetupUtil::GetDefaultWorldReferenceFrame(UInteractiveToolManager * ToolManager,UE::Geometry::FQuaterniond DefaultOrientation=UE::Geometry::FQuaterniond (),double NoSelectionPlacementDistance=500)
```

[Разбор связанной реализации](symbols-0674.md#sym-673157)

Комментарий исходника

```
Use the current selection, if any, or otherwise the camera position to find a relevant reference frame for creating new objects.
Note: Should be called in tool setup to access the active geometry element selection (if any) before it is cleared by the tool.
@param DefaultOrientation			Orientation to use if there is no geometry element selection providing a natural orientation
@param DefaultPlacementDistance		Distance from camera to place the frame if there is no selection and a raycast doesn't hit anything
```

<a id="sym-675158"></a>

## ToolSetupUtil::ApplyRenderingConfigurationToPreview

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 229 · prototype

```
void ToolSetupUtil::ApplyRenderingConfigurationToPreview(UBaseDynamicMeshComponent * Component,UToolTarget * SourceTarget=nullptr)
```

[Разбор связанной реализации](symbols-0674.md#sym-673155)

<a id="sym-675159"></a>

## ToolSetupUtil::ApplyRenderingConfigurationToPreview

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ToolSetupUtil.h, строка 230 · prototype

```
void ToolSetupUtil::ApplyRenderingConfigurationToPreview(UPreviewMesh * PreviewMesh,UToolTarget * SourceTarget=nullptr)
```

[Разбор связанной реализации](symbols-0674.md#sym-673156)

<a id="sym-675160"></a>

## UE::TransactionUtil::FLongTransactionTracker::FLongTransactionTracker

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/TransactionUtil.h, строка 19 · function

```
UE::TransactionUtil::FLongTransactionTracker::FLongTransactionTracker(int32 MaxOpen=1)
```

AST · строки 19–19

```
19 Инициализирует — : OpenCount(0), MaxOpen(MaxOpen)
19 Пустое тело функции.
```

<a id="sym-675161"></a>

## UE::TransactionUtil::FLongTransactionTracker::~FLongTransactionTracker

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/TransactionUtil.h, строка 20 · function

```
UE::TransactionUtil::FLongTransactionTracker::~FLongTransactionTracker()
```

AST · строки 20–23

```
22 Вызывает ensureMsgf(OpenCount == 0, TEXT("Expected all transactions to be closed, but found %d open."), OpenCount)
```

<a id="sym-675162"></a>

## UE::TransactionUtil::FLongTransactionTracker::Open

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/TransactionUtil.h, строка 26 · prototype

```
void UE::TransactionUtil::FLongTransactionTracker::Open(FText TransactionName,UInteractiveToolManager * ToolManager)
```

[Разбор связанной реализации](symbols-0674.md#sym-673158)

Комментарий исходника

```
Open a single long transaction.
```

<a id="sym-675163"></a>

## UE::TransactionUtil::FLongTransactionTracker::Close

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/TransactionUtil.h, строка 29 · prototype

```
void UE::TransactionUtil::FLongTransactionTracker::Close(UInteractiveToolManager * ToolManager)
```

[Разбор связанной реализации](symbols-0674.md#sym-673159)

Комментарий исходника

```
Close a single long transaction. Expect that at least one is open.
```

<a id="sym-675164"></a>

## UE::TransactionUtil::FLongTransactionTracker::CloseAll

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/TransactionUtil.h, строка 32 · prototype

```
void UE::TransactionUtil::FLongTransactionTracker::CloseAll(UInteractiveToolManager * ToolManager)
```

[Разбор связанной реализации](symbols-0674.md#sym-673160)

Комментарий исходника

```
Close any/all open transactions as part of shutdown of the owning tool/mechanic. Always safe to call on shutdown; OK if none are open.
```

<a id="sym-675165"></a>

## UMultiTransformer::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 40 · prototype

```
UE_API void UMultiTransformer::Setup(UInteractiveGizmoManager * GizmoManager,IToolContextTransactionProvider * TransactionProviderIn)
```

[Разбор связанной реализации](symbols-0674.md#sym-673161)

<a id="sym-675166"></a>

## UMultiTransformer::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 41 · prototype

```
UE_API void UMultiTransformer::Shutdown()
```

[Разбор связанной реализации](symbols-0674.md#sym-673164)

<a id="sym-675167"></a>

## UMultiTransformer::Tick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 43 · prototype

```
UE_API void UMultiTransformer::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0674.md#sym-673175)

<a id="sym-675168"></a>

## UMultiTransformer::InitializeGizmoPositionFromWorldFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 45 · prototype

```
UE_API void UMultiTransformer::InitializeGizmoPositionFromWorldFrame(const FFrame3d & Frame,bool bResetScale=true)
```

[Разбор связанной реализации](symbols-0674.md#sym-673176)

<a id="sym-675169"></a>

## UMultiTransformer::UpdateGizmoPositionFromWorldFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 46 · prototype

```
UE_API void UMultiTransformer::UpdateGizmoPositionFromWorldFrame(const FFrame3d & Frame,bool bResetScale=true)
```

[Разбор связанной реализации](symbols-0674.md#sym-673177)

<a id="sym-675170"></a>

## UMultiTransformer::ResetScale

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 48 · prototype

```
UE_API void UMultiTransformer::ResetScale()
```

[Разбор связанной реализации](symbols-0674.md#sym-673178)

<a id="sym-675171"></a>

## UMultiTransformer::GetCurrentGizmoFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 50 · function

```
const FFrame3d & UMultiTransformer::GetCurrentGizmoFrame() const
```

Границы Ctags · строки 50–50

```
50 Возвращает ActiveGizmoFrame
```

<a id="sym-675172"></a>

## UMultiTransformer::GetCurrentGizmoScale

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 51 · function

```
const FVector3d & UMultiTransformer::GetCurrentGizmoScale() const
```

Границы Ctags · строки 51–51

```
51 Возвращает ActiveGizmoScale
```

<a id="sym-675173"></a>

## UMultiTransformer::InGizmoEdit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 52 · function

```
bool UMultiTransformer::InGizmoEdit() const
```

AST · строки 52–52

```
52 Возвращает bInGizmoEdit
```

<a id="sym-675174"></a>

## UMultiTransformer::GetMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 54 · function

```
EMultiTransformerMode UMultiTransformer::GetMode() const
```

AST · строки 54–54

```
54 Возвращает ActiveMode
```

<a id="sym-675175"></a>

## UMultiTransformer::SetMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 55 · prototype

```
UE_API void UMultiTransformer::SetMode(EMultiTransformerMode NewMode)
```

[Разбор связанной реализации](symbols-0674.md#sym-673167)

<a id="sym-675176"></a>

## UMultiTransformer::SetGizmoVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 57 · prototype

```
UE_API void UMultiTransformer::SetGizmoVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-0674.md#sym-673168)

<a id="sym-675177"></a>

## UMultiTransformer::SetOverrideGizmoCoordinateSystem

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 59 · prototype

```
UE_API void UMultiTransformer::SetOverrideGizmoCoordinateSystem(EToolContextCoordinateSystem CoordSystem)
```

[Разбор связанной реализации](symbols-0674.md#sym-673165)

<a id="sym-675178"></a>

## UMultiTransformer::SetEnabledGizmoSubElements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 61 · prototype

```
UE_API void UMultiTransformer::SetEnabledGizmoSubElements(ETransformGizmoSubElements EnabledSubElements)
```

[Разбор связанной реализации](symbols-0674.md#sym-673166)

<a id="sym-675179"></a>

## UMultiTransformer::SetGizmoRepositionable

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 63 · prototype

```
UE_API void UMultiTransformer::SetGizmoRepositionable(bool bOn)
```

[Разбор связанной реализации](symbols-0674.md#sym-673169)

<a id="sym-675180"></a>

## UMultiTransformer::GetGizmoCoordinateSystem

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 65 · prototype

```
UE_API EToolContextCoordinateSystem UMultiTransformer::GetGizmoCoordinateSystem()
```

[Разбор связанной реализации](symbols-0674.md#sym-673170)

<a id="sym-675181"></a>

## UMultiTransformer::SetSnapToWorldGridSourceFunc

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 67 · prototype

```
UE_API void UMultiTransformer::SetSnapToWorldGridSourceFunc(TUniqueFunction<bool ()> EnableSnapFunc)
```

[Разбор связанной реализации](symbols-0674.md#sym-673171)

<a id="sym-675182"></a>

## UMultiTransformer::SetIsNonUniformScaleAllowedFunction

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 68 · prototype

```
UE_API void UMultiTransformer::SetIsNonUniformScaleAllowedFunction(TFunction<bool ()> IsNonUniformScaleAllowedIn)
```

[Разбор связанной реализации](symbols-0674.md#sym-673172)

<a id="sym-675183"></a>

## UMultiTransformer::SetDisallowNegativeScaling

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 70 · prototype

```
UE_API void UMultiTransformer::SetDisallowNegativeScaling(bool bDisallow)
```

[Разбор связанной реализации](symbols-0674.md#sym-673173)

<a id="sym-675184"></a>

## UMultiTransformer::AddAlignmentMechanic

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 72 · prototype

```
UE_API void UMultiTransformer::AddAlignmentMechanic(UDragAlignmentMechanic * AlignmentMechanic)
```

[Разбор связанной реализации](symbols-0674.md#sym-673174)

<a id="sym-675185"></a>

## UMultiTransformer::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 74 · prototype

```
UMultiTransformer::DECLARE_MULTICAST_DELEGATE(FMultiTransformerEvent)
```

Явное объявление · строки 74–74

```
Объявляет многоадресный делегат. Аргументы объявления — (FMultiTransformerEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-675186"></a>

## UMultiTransformer::OnProxyTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 129 · prototype

```
UE_API void UMultiTransformer::OnProxyTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0674.md#sym-673179)

Комментарий исходника

```
called on PlaneTransformProxy.OnTransformChanged
```

<a id="sym-675187"></a>

## UMultiTransformer::OnBeginProxyTransformEdit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 130 · prototype

```
UE_API void UMultiTransformer::OnBeginProxyTransformEdit(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0674.md#sym-673180)

<a id="sym-675188"></a>

## UMultiTransformer::OnEndProxyTransformEdit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 131 · prototype

```
UE_API void UMultiTransformer::OnEndProxyTransformEdit(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0674.md#sym-673181)

<a id="sym-675189"></a>

## UMultiTransformer::UpdateShowGizmoState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/MultiTransformer.h, строка 134 · prototype

```
UE_API void UMultiTransformer::UpdateShowGizmoState(bool bNewVisibility)
```

[Разбор связанной реализации](symbols-0674.md#sym-673182)

<a id="sym-675190"></a>

## UE::Geometry::FQuickAxisRotator::~FQuickAxisRotator

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisRotator.h, строка 23 · prototype

```
UE::Geometry::FQuickAxisRotator::~FQuickAxisRotator()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-675191"></a>

## UE::Geometry::FQuickAxisRotator::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisRotator.h, строка 28 · prototype

```
UE_API void UE::Geometry::FQuickAxisRotator::Initialize()
```

[Разбор связанной реализации](symbols-0674.md#sym-673183)

Комментарий исходника

```
Set up internal data structures
```

<a id="sym-675192"></a>

## UE::Geometry::FQuickAxisRotator::SetActiveFrameFromWorldAxes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisRotator.h, строка 33 · prototype

```
UE_API void UE::Geometry::FQuickAxisRotator::SetActiveFrameFromWorldAxes(const FVector3d & Origin)
```

[Разбор связанной реализации](symbols-0674.md#sym-673185)

Комментарий исходника

```
Set current transform frame to the unit axes at the given Origin
```

<a id="sym-675193"></a>

## UE::Geometry::FQuickAxisRotator::SetActiveWorldFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisRotator.h, строка 38 · prototype

```
UE_API void UE::Geometry::FQuickAxisRotator::SetActiveWorldFrame(const FFrame3d & Frame)
```

[Разбор связанной реализации](symbols-0674.md#sym-673186)

Комментарий исходника

```
Set current transform frame to the given frame
```

<a id="sym-675194"></a>

## UE::Geometry::FQuickAxisRotator::GetActiveWorldFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisRotator.h, строка 43 · function

```
const FFrame3d & UE::Geometry::FQuickAxisRotator::GetActiveWorldFrame() const
```

Границы Ctags · строки 43–46

```
45 Возвращает AxisFrameWorld
```

<a id="sym-675195"></a>

## UE::Geometry::FQuickAxisRotator::SetActiveFrameFromWorldNormal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisRotator.h, строка 52 · prototype

```
UE_API void UE::Geometry::FQuickAxisRotator::SetActiveFrameFromWorldNormal(const FVector3d & Origin,const FVector3d & Normal,bool bAlignToWorldAxes)
```

[Разбор связанной реализации](symbols-0674.md#sym-673187)

Комментарий исходника

```
Set current snap-axis frame to a frame at the given Origin with Z aligned to the given Normal.
@param bAlignToWorldAxes if true, the frame is rotated around the Normal so that the X and Y axes are best-aligned to the World axes
```

<a id="sym-675196"></a>

## UE::Geometry::FQuickAxisRotator::UpdateActiveFrameOrigin

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisRotator.h, строка 57 · prototype

```
UE_API void UE::Geometry::FQuickAxisRotator::UpdateActiveFrameOrigin(const FVector3d & NewOrigin)
```

[Разбор связанной реализации](symbols-0674.md#sym-673188)

Комментарий исходника

```
Update the current snap-axis frame with a new origin
```

<a id="sym-675197"></a>

## UE::Geometry::FQuickAxisRotator::UpdateSnap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisRotator.h, строка 64 · prototype

```
UE_API bool UE::Geometry::FQuickAxisRotator::UpdateSnap(const FRay3d & Ray,FVector3d & SnapPointOut)
```

[Разбор связанной реализации](symbols-0674.md#sym-673192)

Комментарий исходника

```
Try to find the best snap point for the given Ray, and store in SnapPointOut if found
@return true if found
```

<a id="sym-675198"></a>

## UE::Geometry::FQuickAxisRotator::HaveActiveSnap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisRotator.h, строка 67 · prototype

```
UE_API bool UE::Geometry::FQuickAxisRotator::HaveActiveSnap() const
```

[Разбор связанной реализации](symbols-0674.md#sym-673193)

Комментарий исходника

```
@return true if there is an active snap
```

<a id="sym-675199"></a>

## UE::Geometry::FQuickAxisRotator::HaveActiveSnapRotation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisRotator.h, строка 70 · prototype

```
UE_API bool UE::Geometry::FQuickAxisRotator::HaveActiveSnapRotation() const
```

[Разбор связанной реализации](symbols-0674.md#sym-673194)

<a id="sym-675200"></a>

## UE::Geometry::FQuickAxisRotator::GetActiveRotationFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisRotator.h, строка 72 · prototype

```
UE_API FFrame3d UE::Geometry::FQuickAxisRotator::GetActiveRotationFrame() const
```

[Разбор связанной реализации](symbols-0674.md#sym-673195)

<a id="sym-675201"></a>

## UE::Geometry::FQuickAxisRotator::Reset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisRotator.h, строка 75 · prototype

```
UE_API void UE::Geometry::FQuickAxisRotator::Reset()
```

[Разбор связанной реализации](symbols-0674.md#sym-673199)

Комментарий исходника

```
Reset transformer state
```

<a id="sym-675202"></a>

## UE::Geometry::FQuickAxisRotator::ClearAxisLock

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisRotator.h, строка 78 · prototype

```
UE_API void UE::Geometry::FQuickAxisRotator::ClearAxisLock()
```

[Разбор связанной реализации](symbols-0674.md#sym-673191)

<a id="sym-675203"></a>

## UE::Geometry::FQuickAxisRotator::SetAxisLock

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisRotator.h, строка 79 · prototype

```
UE_API void UE::Geometry::FQuickAxisRotator::SetAxisLock()
```

[Разбор связанной реализации](symbols-0674.md#sym-673190)

<a id="sym-675204"></a>

## UE::Geometry::FQuickAxisRotator::GetHaveLockedToAxis

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisRotator.h, строка 80 · function

```
bool UE::Geometry::FQuickAxisRotator::GetHaveLockedToAxis() const
```

AST · строки 80–80

```
80 Возвращает bHaveLockedToAxis
```

<a id="sym-675205"></a>

## UE::Geometry::FQuickAxisRotator::UpdateCameraState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisRotator.h, строка 86 · prototype

```
UE_API void UE::Geometry::FQuickAxisRotator::UpdateCameraState(const FViewCameraState & CameraState)
```

[Разбор связанной реализации](symbols-0674.md#sym-673196)

Комментарий исходника

```
Update internal copy of camera state. You must call this for snapping to work!
```

<a id="sym-675206"></a>

## UE::Geometry::FQuickAxisRotator::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisRotator.h, строка 92 · prototype

```
UE_API void UE::Geometry::FQuickAxisRotator::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0674.md#sym-673197)

Комментарий исходника

```
Draw a visualization of the current snap axes and active snap point
@param RenderAPI provide access to context rendering info
```

<a id="sym-675207"></a>

## UE::Geometry::FQuickAxisRotator::PreviewRender

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisRotator.h, строка 98 · prototype

```
UE_API void UE::Geometry::FQuickAxisRotator::PreviewRender(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0674.md#sym-673198)

Комментарий исходника

```
Draw a visualization of the current snap axes and active snap point
@param RenderAPI provide access to context rendering info
```

<a id="sym-675208"></a>

## UE::Geometry::FQuickAxisRotator::UpdateSnapAxes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisRotator.h, строка 111 · prototype

```
UE_API void UE::Geometry::FQuickAxisRotator::UpdateSnapAxes()
```

[Разбор связанной реализации](symbols-0674.md#sym-673189)

<a id="sym-675209"></a>

## UE::Geometry::FQuickAxisTranslater::~FQuickAxisTranslater

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisTranslater.h, строка 35 · prototype

```
UE::Geometry::FQuickAxisTranslater::~FQuickAxisTranslater()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-675210"></a>

## UE::Geometry::FQuickAxisTranslater::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisTranslater.h, строка 40 · prototype

```
UE_API void UE::Geometry::FQuickAxisTranslater::Initialize()
```

[Разбор связанной реализации](symbols-0674.md#sym-673200)

Комментарий исходника

```
Set up internal data structures
```

<a id="sym-675211"></a>

## UE::Geometry::FQuickAxisTranslater::SetActiveFrameFromWorldAxes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisTranslater.h, строка 45 · prototype

```
UE_API void UE::Geometry::FQuickAxisTranslater::SetActiveFrameFromWorldAxes(const FVector3d & Origin)
```

[Разбор связанной реализации](symbols-0674.md#sym-673202)

Комментарий исходника

```
Set current snap-axis frame to the unit axes at the given Origin
```

<a id="sym-675212"></a>

## UE::Geometry::FQuickAxisTranslater::SetActiveWorldFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisTranslater.h, строка 50 · prototype

```
UE_API void UE::Geometry::FQuickAxisTranslater::SetActiveWorldFrame(const FFrame3d & Frame)
```

[Разбор связанной реализации](symbols-0674.md#sym-673203)

Комментарий исходника

```
Set current snap-axis frame to the given frame
```

<a id="sym-675213"></a>

## UE::Geometry::FQuickAxisTranslater::SetActiveFrameFromWorldNormal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisTranslater.h, строка 56 · prototype

```
UE_API void UE::Geometry::FQuickAxisTranslater::SetActiveFrameFromWorldNormal(const FVector3d & Origin,const FVector3d & Normal,bool bAlignToWorldAxes)
```

[Разбор связанной реализации](symbols-0674.md#sym-673204)

Комментарий исходника

```
Set current snap-axis frame to a frame at the given Origin with Z aligned to the given Normal.
@param bAlignToWorldAxes if true, the frame is rotated around the Normal so that the X and Y axes are best-aligned to the World axes
```

<a id="sym-675214"></a>

## UE::Geometry::FQuickAxisTranslater::UpdateActiveFrameOrigin

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisTranslater.h, строка 61 · prototype

```
UE_API void UE::Geometry::FQuickAxisTranslater::UpdateActiveFrameOrigin(const FVector3d & NewOrigin)
```

[Разбор связанной реализации](symbols-0674.md#sym-673205)

Комментарий исходника

```
Update the current snap-axis frame with a new origin
```

<a id="sym-675215"></a>

## UE::Geometry::FQuickAxisTranslater::UpdateSnap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisTranslater.h, строка 71 · prototype

```
UE_API bool UE::Geometry::FQuickAxisTranslater::UpdateSnap(const FRay3d & Ray,FVector3d & SnapPointOut,TFunction<FVector3d (const FVector3d &)> PositionConstraintFunc=nullptr)
```

[Разбор связанной реализации](symbols-0674.md#sym-673208)

Комментарий исходника

```
Try to find the best snap point for the given Ray, and store in SnapPointOut if found
@param Ray 3D ray in space of snap points
@param SnapPointOut found snap point
@param PositionConstraintFunc Function that projects potential snap points onto constraint surfaces (eg grid points)
@return true if found
```

<a id="sym-675216"></a>

## UE::Geometry::FQuickAxisTranslater::HaveActiveSnap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisTranslater.h, строка 75 · prototype

```
UE_API bool UE::Geometry::FQuickAxisTranslater::HaveActiveSnap() const
```

[Разбор связанной реализации](symbols-0674.md#sym-673209)

Комментарий исходника

```
@return true if there is an active snap
```

<a id="sym-675217"></a>

## UE::Geometry::FQuickAxisTranslater::UpdateCameraState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisTranslater.h, строка 81 · prototype

```
UE_API void UE::Geometry::FQuickAxisTranslater::UpdateCameraState(const FViewCameraState & CameraState)
```

[Разбор связанной реализации](symbols-0674.md#sym-673210)

Комментарий исходника

```
Update internal copy of camera state. You must call this for snapping to work!
```

<a id="sym-675218"></a>

## UE::Geometry::FQuickAxisTranslater::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisTranslater.h, строка 87 · prototype

```
UE_API void UE::Geometry::FQuickAxisTranslater::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0674.md#sym-673211)

Комментарий исходника

```
Draw a visualization of the current snap axes and active snap point
@param RenderAPI provide access to context rendering info
```

<a id="sym-675219"></a>

## UE::Geometry::FQuickAxisTranslater::PreviewRender

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisTranslater.h, строка 93 · prototype

```
UE_API void UE::Geometry::FQuickAxisTranslater::PreviewRender(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0674.md#sym-673212)

Комментарий исходника

```
Draw a visualization of the current snap axes and active snap point
@param RenderAPI provide access to context rendering info
```

<a id="sym-675220"></a>

## UE::Geometry::FQuickAxisTranslater::Reset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisTranslater.h, строка 96 · prototype

```
UE_API void UE::Geometry::FQuickAxisTranslater::Reset()
```

[Разбор связанной реализации](symbols-0674.md#sym-673213)

Комментарий исходника

```
Reset transformer state
```

<a id="sym-675221"></a>

## UE::Geometry::FQuickAxisTranslater::UpdateSnapAxes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickAxisTranslater.h, строка 106 · prototype

```
UE_API void UE::Geometry::FQuickAxisTranslater::UpdateSnapAxes()
```

[Разбор связанной реализации](symbols-0674.md#sym-673207)

<a id="sym-675222"></a>

## UE::Geometry::FQuickTransformer::~FQuickTransformer

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickTransformer.h, строка 20 · prototype

```
UE::Geometry::FQuickTransformer::~FQuickTransformer()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-675223"></a>

## UE::Geometry::FQuickTransformer::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickTransformer.h, строка 25 · prototype

```
void UE::Geometry::FQuickTransformer::Initialize()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-675224"></a>

## UE::Geometry::FQuickTransformer::SetActiveFrameFromWorldAxes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickTransformer.h, строка 31 · prototype

```
void UE::Geometry::FQuickTransformer::SetActiveFrameFromWorldAxes(const FVector3d & Origin)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-675225"></a>

## UE::Geometry::FQuickTransformer::SetActiveWorldFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickTransformer.h, строка 36 · prototype

```
void UE::Geometry::FQuickTransformer::SetActiveWorldFrame(const FFrame3d & Frame)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-675226"></a>

## UE::Geometry::FQuickTransformer::UpdateActiveFrameOrigin

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickTransformer.h, строка 41 · prototype

```
void UE::Geometry::FQuickTransformer::UpdateActiveFrameOrigin(const FVector3d & NewOrigin)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-675227"></a>

## UE::Geometry::FQuickTransformer::Reset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickTransformer.h, строка 46 · prototype

```
void UE::Geometry::FQuickTransformer::Reset()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-675228"></a>

## UE::Geometry::FQuickTransformer::UpdateCameraState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickTransformer.h, строка 52 · prototype

```
void UE::Geometry::FQuickTransformer::UpdateCameraState(const FViewCameraState & CameraState)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-675229"></a>

## UE::Geometry::FQuickTransformer::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickTransformer.h, строка 58 · prototype

```
void UE::Geometry::FQuickTransformer::Render(IToolsContextRenderAPI * RenderAPI)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-675230"></a>

## UE::Geometry::FQuickTransformer::PreviewRender

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/QuickTransformer.h, строка 64 · prototype

```
void UE::Geometry::FQuickTransformer::PreviewRender(IToolsContextRenderAPI * RenderAPI)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-675231"></a>

## FTransformGizmoDataBinder::~FTransformGizmoDataBinder

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 31 · prototype

```
UE_API FTransformGizmoDataBinder::~FTransformGizmoDataBinder()
```

[Разбор связанной реализации](symbols-0674.md#sym-673235)

<a id="sym-675232"></a>

## FTransformGizmoDataBinder::InitializeBoundVectors

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 38 · prototype

```
UE_API void FTransformGizmoDataBinder::InitializeBoundVectors(FVector3d * Translation,FVector3d * RotaionEulerAngles,FVector3d * Scale)
```

[Разбор связанной реализации](symbols-0674.md#sym-673237)

Комментарий исходника

```
Set the vectors that should reflect the gizmo transform. Any of these pointers can be null,
but currently the same amount of work is done by the binder (it will simply bind to some
internal vectors).
```

<a id="sym-675233"></a>

## FTransformGizmoDataBinder::BindToGizmoContextObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 45 · prototype

```
UE_API void FTransformGizmoDataBinder::BindToGizmoContextObject(UCombinedTransformGizmoContextObject * ContextObject)
```

[Разбор связанной реализации](symbols-0674.md#sym-673233)

Комментарий исходника

```
Makes it so that the gizmo binder attaches to any gizmos created by the context object
in the future. The binding is automatically removed if FTransformGizmoDataBinder is
destroyed.
```

<a id="sym-675234"></a>

## FTransformGizmoDataBinder::BindToInitializedGizmo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 51 · prototype

```
UE_API void FTransformGizmoDataBinder::BindToInitializedGizmo(UCombinedTransformGizmo * Gizmo,UTransformProxy *)
```

[Разбор связанной реализации](symbols-0674.md#sym-673231)

Комментарий исходника

```
Binds to a specific gizmo for tracking. Requires ActiveTarget to be set, and is
done automatically for gizmos when binding via the gizmo context object.
```

<a id="sym-675235"></a>

## FTransformGizmoDataBinder::UnbindFromGizmo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 56 · prototype

```
UE_API void FTransformGizmoDataBinder::UnbindFromGizmo(UCombinedTransformGizmo * Gizmo,UTransformProxy *)
```

[Разбор связанной реализации](symbols-0674.md#sym-673232)

Комментарий исходника

```
Unbinds from a given gizmo. Done automatically for gizmos when their ActiveTarget
is cleared when binding via the gizmo context object.
```

<a id="sym-675236"></a>

## FTransformGizmoDataBinder::BeginDataEditSequence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 64 · prototype

```
UE_API void FTransformGizmoDataBinder::BeginDataEditSequence()
```

[Разбор связанной реализации](symbols-0674.md#sym-673227)

Комментарий исходника

```
Should be called at the beginning of a sequence of UpdateAfterDataEdit calls, for instance
if the bound values are being scrubbed in a display.
```

<a id="sym-675237"></a>

## FTransformGizmoDataBinder::UpdateAfterDataEdit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 70 · prototype

```
UE_API void FTransformGizmoDataBinder::UpdateAfterDataEdit()
```

[Разбор связанной реализации](symbols-0674.md#sym-673228)

Комментарий исходника

```
Called to update the gizmo after updating the bound data. This acts slightly differently
depending on whether we're between begin/end sequence calls (for instance it will trigger
individual undo transactions if not between Begin/End calls).
```

<a id="sym-675238"></a>

## FTransformGizmoDataBinder::EndDataEditSequence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 75 · prototype

```
UE_API void FTransformGizmoDataBinder::EndDataEditSequence()
```

[Разбор связанной реализации](symbols-0674.md#sym-673230)

Комментарий исходника

```
Should be called at the end of a sequence of UpdateAfterDataEdit calls, for instance
if the bound values are being scrubbed in a display.
```

<a id="sym-675239"></a>

## FTransformGizmoDataBinder::UpdateCoordinateSystem

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 82 · prototype

```
UE_API void FTransformGizmoDataBinder::UpdateCoordinateSystem()
```

[Разбор связанной реализации](symbols-0674.md#sym-673238)

Комментарий исходника

```
Can either be called on tick or in response to some broadcast to allow the binder
to respond to coordinate system changes. If not called, the coordinate system will
still be updated the next time that the gizmo is modified.
```

<a id="sym-675240"></a>

## FTransformGizmoDataBinder::HasVisibleGizmo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 87 · prototype

```
UE_API bool FTransformGizmoDataBinder::HasVisibleGizmo()
```

[Разбор связанной реализации](symbols-0674.md#sym-673220)

Комментарий исходника

```
Determines whether there is a visible currently tracked gizmo.
```

<a id="sym-675241"></a>

## FTransformGizmoDataBinder::IsInDeltaMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 94 · function

```
bool FTransformGizmoDataBinder::IsInDeltaMode()
```

AST · строки 94–94

```
94 Возвращает bUsingDeltaMode
```

<a id="sym-675242"></a>

## FTransformGizmoDataBinder::SetToDeltaMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 100 · prototype

```
UE_API void FTransformGizmoDataBinder::SetToDeltaMode(const FTransform & StartTransform)
```

[Разбор связанной реализации](symbols-0674.md#sym-673217)

Комментарий исходника

```
Sets to delta mode with given start transform. This call will update the bound values
appropriately from the current gizmo transform.
```

<a id="sym-675243"></a>

## FTransformGizmoDataBinder::ResetToDeltaMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 106 · prototype

```
UE_API void FTransformGizmoDataBinder::ResetToDeltaMode()
```

[Разбор связанной реализации](symbols-0674.md#sym-673218)

Комментарий исходника

```
Much like SetToDeltaMode, but uses the current gizmo transform as the start transform, meaning
that the bound data values will be reset to zero.
```

<a id="sym-675244"></a>

## FTransformGizmoDataBinder::SetToDestinationMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 113 · prototype

```
UE_API void FTransformGizmoDataBinder::SetToDestinationMode()
```

[Разбор связанной реализации](symbols-0674.md#sym-673219)

Комментарий исходника

```
Sets to destination mode (as opposed to delta mode). Calling this will update the bound values
to reflect the current tracked gizmo transform. If the gizmo is in local coordinate mode and it
has a custom reference transform, that will be used as the reference.
```

<a id="sym-675245"></a>

## FTransformGizmoDataBinder::ShouldDestinationModeBeAllowed

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 125 · prototype

```
UE_API bool FTransformGizmoDataBinder::ShouldDestinationModeBeAllowed()
```

[Разбор связанной реализации](symbols-0674.md#sym-673221)

Комментарий исходника

```
If the gizmo doesn't have all three axes, then it likely needs to stay constrained in some
plane/line. In this situation, allowing destination mode is only safe if the gizmo has a 
DisplaySpaceTransform that (presumably) orients the measurement axes correctly, or if the
coordinate mode is global, in which case the world axes are known to be fine.

Currently, the binder will automatically switch to delta mode when tracking a new gizmo
that doesn't satisfy the above definition of safety, though it won't prevent the mode from
being switched from there...
```

<a id="sym-675246"></a>

## FTransformGizmoDataBinder::SetTrackedGizmo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 135 · prototype

```
UE_API void FTransformGizmoDataBinder::SetTrackedGizmo(UCombinedTransformGizmo * Gizmo)
```

[Разбор связанной реализации](symbols-0674.md#sym-673216)

Комментарий исходника

```
Changes which gizmo is being tracked, out of those to which the data binder has been
bound to via BindToInitializedGizmo().

Note that if the same data binder is bound to multiple gizmos, then it will switch tracked gizmos
automatically whenever a gizmo is dragged, or whenever a gizmo becomes visible without the previously
tracked gizmo being visible.
```

<a id="sym-675247"></a>

## FTransformGizmoDataBinder::SetTranslationConversionFunctions

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 141 · function

```
void FTransformGizmoDataBinder::SetTranslationConversionFunctions(TFunction<FVector3d (const FVector3d & InternalValue)> ActualToBoundConversionIn,TFunction<FVector3d (const FVector3d & DisplayValue)> BoundToActualConversionIn)
```

AST · строки 141–147

```
145 Записывает в ActualToBoundConversion значение ActualToBoundConversionIn
146 Записывает в BoundToActualConversion значение BoundToActualConversionIn
```

<a id="sym-675248"></a>

## FTransformGizmoDataBinder::SetDefaultLocalReferenceTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 154 · function

```
void FTransformGizmoDataBinder::SetDefaultLocalReferenceTransform(TOptional<FTransform> DefaultTransform)
```

Выполняет присваивание DefaultCustomLocalReferenceTransform из DefaultTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 154–157

```
156 Записывает в DefaultCustomLocalReferenceTransform значение DefaultTransform
```

<a id="sym-675249"></a>

## FTransformGizmoDataBinder::Reset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 162 · prototype

```
UE_API void FTransformGizmoDataBinder::Reset()
```

[Разбор связанной реализации](symbols-0674.md#sym-673236)

Комментарий исходника

```
Unbinds from everything
```

<a id="sym-675250"></a>

## FTransformGizmoDataBinder::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 168 · prototype

```
FTransformGizmoDataBinder::DECLARE_MULTICAST_DELEGATE_OneParam(FOnTrackedGizmoChanged,UCombinedTransformGizmo *)
```

Явное объявление · строки 168–168

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTrackedGizmoChanged,UCombinedTransformGizmo *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-675251"></a>

## FTransformGizmoDataBinder::GetGizmoTransformFromDataValues

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 191 · prototype

```
UE_API FTransform FTransformGizmoDataBinder::GetGizmoTransformFromDataValues(bool bLocalCoordinates)
```

[Разбор связанной реализации](symbols-0674.md#sym-673215)

<a id="sym-675252"></a>

## FTransformGizmoDataBinder::UpdateDataValuesFromGizmo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 192 · prototype

```
UE_API void FTransformGizmoDataBinder::UpdateDataValuesFromGizmo()
```

[Разбор связанной реализации](symbols-0674.md#sym-673214)

<a id="sym-675253"></a>

## FTransformGizmoDataBinder::OnProxyBeginTransformEdit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 232 · prototype

```
UE_API void FTransformGizmoDataBinder::OnProxyBeginTransformEdit(UTransformProxy * TransformProxy,UCombinedTransformGizmo * Gizmo)
```

[Разбор связанной реализации](symbols-0674.md#sym-673222)

Комментарий исходника

```
Used in binding to gizmos. Currently these need to be member variables
to allow the use of AddSP, as there is not an AddLambda overload that allows
for subsequent RemoveAll() calls (because AddWeakLambda only works with UObjects).
```

<a id="sym-675254"></a>

## FTransformGizmoDataBinder::OnProxyTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 233 · prototype

```
UE_API void FTransformGizmoDataBinder::OnProxyTransformChanged(UTransformProxy * TransformProxy,FTransform Transform,UCombinedTransformGizmo * Gizmo)
```

[Разбор связанной реализации](symbols-0674.md#sym-673223)

<a id="sym-675255"></a>

## FTransformGizmoDataBinder::OnProxyEndTransformEdit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 234 · prototype

```
UE_API void FTransformGizmoDataBinder::OnProxyEndTransformEdit(UTransformProxy * TransformProxy,UCombinedTransformGizmo * Gizmo)
```

[Разбор связанной реализации](symbols-0674.md#sym-673224)

<a id="sym-675256"></a>

## FTransformGizmoDataBinder::OnDisplaySpaceTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 235 · prototype

```
UE_API void FTransformGizmoDataBinder::OnDisplaySpaceTransformChanged(UCombinedTransformGizmo * Gizmo,TOptional<FTransform> Transform)
```

[Разбор связанной реализации](symbols-0674.md#sym-673225)

<a id="sym-675257"></a>

## FTransformGizmoDataBinder::OnGizmoVisibilityChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 236 · prototype

```
UE_API void FTransformGizmoDataBinder::OnGizmoVisibilityChanged(UCombinedTransformGizmo * Gizmo,bool bVisible)
```

[Разбор связанной реализации](symbols-0674.md#sym-673226)

<a id="sym-675258"></a>

## FTransformGizmoDataBinder::BindToUninitializedGizmo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Transforms/TransformGizmoDataBinder.h, строка 239 · prototype

```
UE_API void FTransformGizmoDataBinder::BindToUninitializedGizmo(UCombinedTransformGizmo * Gizmo)
```

[Разбор связанной реализации](symbols-0674.md#sym-673234)

Комментарий исходника

```
Used for binding to context object, called from the OnGizmoCreated delegate.
```

<a id="sym-675259"></a>

## UE::WeightMaps::FindVertexWeightMaps

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/WeightMapUtil.h, строка 21 · prototype

```
void UE::WeightMaps::FindVertexWeightMaps(const FMeshDescription * Mesh,TArray<FName> & PropertyNamesOut)
```

[Разбор связанной реализации](symbols-0674.md#sym-673239)

Комментарий исходника

```
Find the set of per-vertex weight map attributes on a MeshDescription
```

<a id="sym-675260"></a>

## UE::WeightMaps::GetVertexWeightMap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/WeightMapUtil.h, строка 28 · prototype

```
bool UE::WeightMaps::GetVertexWeightMap(const FMeshDescription * Mesh,FName AttributeName,FIndexedWeightMap1f & WeightMap,float DefaultValue=1.0f)
```

[Разбор связанной реализации](symbols-0674.md#sym-673241)

Комментарий исходника

```
Extract a per-vertex weight map from a MeshDescription
If the attribute with the given name is not found, a WeightMap initialized with the default value is returned
@return false if weight map was not found
```

<a id="sym-675261"></a>

## UE::AssetUtils::CreateDuplicateMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/AssetUtils/CreateMaterialUtil.cpp, строка 13 · function

```
UE::AssetUtils::ECreateMaterialResult UE::AssetUtils::CreateDuplicateMaterial(UMaterialInterface * BaseMaterial,FMaterialAssetOptions & Options,FMaterialAssetResults & ResultsOut)
```

Границы Ctags · строки 13–59

```
19 Если (ensure(Options.UsePackage == nullptr) == false)
21   Возвращает ECreateMaterialResult::InvalidPackage
24 Если (ensure(BaseMaterial) == false)
26   Возвращает ECreateMaterialResult::InvalidBaseMaterial
28 Объявляет — UMaterial* SourceMaterial = BaseMaterial->GetBaseMaterial();
29 Если (ensure(SourceMaterial) == false)
31   Возвращает ECreateMaterialResult::InvalidBaseMaterial
35 Если (FPackageName::DoesPackageExist(Options.NewAssetPath))
37   Вызывает ensure(false)
38   Возвращает ECreateMaterialResult::NameError
41 Объявляет — FString DestinationLongPackagePath = FPackageName::GetLongPackagePath(Options.NewAssetPath);
42 Объявляет — FString DestinationObjectName = FPackageName::GetLongPackageAssetName(Options.NewAssetPath);
44 Объявляет — UObject* NewAsset = IAssetTools::Get().DuplicateAsset(DestinationObjectName, DestinationLongPackagePath, SourceMaterial);
45 Объявляет — UMaterial* NewMaterial = Cast<UMaterial>(NewAsset);
47 Если ( ensure(NewMaterial) == false )
49   Возвращает ECreateMaterialResult::DuplicateFailed
52 Если (Options.bDeferPostEditChange == false)
54   Вызывает NewMaterial->PostEditChange()
57 Записывает в ResultsOut.NewMaterial значение NewMaterial
58 Возвращает ECreateMaterialResult::Ok
```

<a id="sym-675262"></a>

## UE::AssetUtils::CreateDerivedMaterialInstance

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/AssetUtils/CreateMaterialUtil.cpp, строка 61 · function

```
UE::AssetUtils::ECreateMaterialResult UE::AssetUtils::CreateDerivedMaterialInstance(UMaterialInterface * BaseMaterial,FMaterialAssetOptions & Options,FMaterialAssetResults & ResultsOut)
```

Границы Ctags · строки 61–105

```
67 Если (ensure(Options.UsePackage == nullptr) == false)
69   Возвращает ECreateMaterialResult::InvalidPackage
72 Если (ensure(BaseMaterial) == false)
74   Возвращает ECreateMaterialResult::InvalidBaseMaterial
78 Если (FPackageName::DoesPackageExist(Options.NewAssetPath))
80   Вызывает ensure(false)
81   Возвращает ECreateMaterialResult::NameError
84 Объявляет — FString DestinationLongPackagePath = FPackageName::GetLongPackagePath(Options.NewAssetPath);
85 Объявляет — FString DestinationObjectName = FPackageName::GetLongPackageAssetName(Options.NewAssetPath);
87 Объявляет — UMaterialInstanceConstantFactoryNew* Factory = NewObject<UMaterialInstanceConstantFactoryNew>();
88 Записывает в Factory->InitialParent значение BaseMaterial
90 Объявляет — UObject* NewAsset = IAssetTools::Get().CreateAsset(DestinationObjectName, DestinationLongPackagePath, UMaterialInstanceConstant::StaticClass(), Factory);
92 Объявляет — UMaterialInstanceConstant* NewMaterialInstance = Cast<UMaterialInstanceConstant>(NewAsset);
93 Если (ensure(NewMaterialInstance) == false)
95   Возвращает ECreateMaterialResult::DuplicateFailed
98 Если (Options.bDeferPostEditChange == false)
100   Вызывает NewMaterialInstance->PostEditChange()
103 Записывает в ResultsOut.NewMaterialInstance значение NewMaterialInstance
104 Возвращает ECreateMaterialResult::Ok
```

<a id="sym-675263"></a>

## UE::AssetUtils::CreateSkeletalMeshAsset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/AssetUtils/CreateSkeletalMeshUtil.cpp, строка 17 · function

```
UE::AssetUtils::ECreateSkeletalMeshResult UE::AssetUtils::CreateSkeletalMeshAsset(const FSkeletalMeshAssetOptions & Options,FSkeletalMeshResults & ResultsOut)
```

Границы Ctags · строки 17–193

```
22 Объявляет — const FString NewObjectName = FPackageName::GetLongPackageAssetName(Options.NewAssetPath);
24 Если (!ensure(Options.Skeleton))
26   Возвращает ECreateSkeletalMeshResult::InvalidSkeleton
29 Объявляет — UPackage* UsePackage;
30 Если (Options.UsePackage != nullptr)
32   Записывает в UsePackage значение Options.UsePackage
34 Иначе
36   Записывает в UsePackage значение CreatePackage(*Options.NewAssetPath)
38 Если (ensure(UsePackage != nullptr) == false)
40   Возвращает ECreateSkeletalMeshResult::InvalidPackage
43 Вызывает UsePackage->FullyLoad()
45 Объявляет — USkeletalMesh* NewSkeletalMesh = nullptr;
49 Объявляет — USkeletalMesh* ExistingSkelMesh = LoadObject<USkeletalMesh>(UsePackage, *NewObjectName, nullptr, LOAD_NoWarn | LOAD_Quiet);
50 Объявляет — bool bSkelMeshUpdate = false;
51 Объявляет — constexpr EObjectFlags UseFlags = RF_Public | RF_Standalone;
53 Если (ExistingSkelMesh)
55   Записывает в bSkelMeshUpdate значение true
56   Записывает в NewSkeletalMesh значение ExistingSkelMesh
58   Вызывает NewSkeletalMesh->PreEditChange(nullptr)
60   Если (!NewSkeletalMesh->GetMorphTargets().IsEmpty())
62     Вызывает NewSkeletalMesh->UnregisterAllMorphTarget()
65   Объявляет — FSkeletalMeshModel* ImportedResource = NewSkeletalMesh->GetImportedModel();
66   Вызывает ImportedResource->EmptyOriginalReductionSourceMeshData()
67   Вызывает ImportedResource->LODModels.Empty()
68   Вызывает ImportedResource->InlineReductionCacheDatas.Empty()
70   Вызывает NewSkeletalMesh->SetNumSourceModels(0)
71   Вызывает NewSkeletalMesh->GetMaterials().Empty()
72   Вызывает NewSkeletalMesh->GetRefSkeleton().Empty()
73   Вызывает NewSkeletalMesh->SetSkeleton(nullptr)
74   Вызывает NewSkeletalMesh->SetPhysicsAsset(nullptr)
76   Вызывает NewSkeletalMesh->ReleaseResources()
77   Вызывает NewSkeletalMesh->InvalidateDeriveDataCacheGUID()
80   Вызывает NewSkeletalMesh->ClearFlags(RF_Transient)
81   Вызывает NewSkeletalMesh->SetFlags(UseFlags)
83 Иначе
85   Записывает в NewSkeletalMesh значение NewObject<USkeletalMesh>(UsePackage, FName(*NewObjectName), UseFlags)
86   Если (ensure(NewSkeletalMesh != nullptr) == false)
88     Возвращает ECreateSkeletalMeshResult::UnknownError
92 Объявляет — const int32 UseNumSourceModels = FMath::Max(1, Options.NumSourceModels);
94 Объявляет — TArray<const FMeshDescription*> MeshDescriptions;
95 Объявляет — TArray<FMeshDescription> ConstructedMeshDescriptions;
96 Если (!Options.SourceMeshes.MoveMeshDescriptions.IsEmpty())
98   Если (ensure(Options.SourceMeshes.MoveMeshDescriptions.Num() == UseNumSourceModels))
100     Вызывает MeshDescriptions.Append(Options.SourceMeshes.MoveMeshDescriptions)
103 Иначе
103   Если (!Options.SourceMeshes.MeshDescriptions.IsEmpty())
105     Если (ensure(Options.SourceMeshes.MeshDescriptions.Num() == UseNumSourceModels))
107       Вызывает MeshDescriptions.Append(Options.SourceMeshes.MeshDescriptions)
110   Иначе
110     Если (!Options.SourceMeshes.DynamicMeshes.IsEmpty())
112       Если (ensure(Options.SourceMeshes.DynamicMeshes.Num() == UseNumSourceModels))
114         Перебор — for (const FDynamicMesh3* DynamicMesh : Options.SourceMeshes.DynamicMeshes)
116           Вызывает ConstructedMeshDescriptions.AddDefaulted()
117           Объявляет — FConversionToMeshDescriptionOptions ConverterOptions;
118           Записывает в ConverterOptions.bConvertBackToNonManifold значение Options.bConvertBackToNonManifold
119           Объявляет — FDynamicMeshToMeshDescription Converter(ConverterOptions);
120           Объявляет — FSkeletalMeshAttributes Attributes(ConstructedMeshDescriptions.Last());
121           Вызывает Attributes.Register()
122           Вызывает Converter.Convert(DynamicMesh, ConstructedMeshDescriptions.Last(), !Options.bEnableRecomputeTangents)
123           Вызывает MeshDescriptions.Add(&ConstructedMeshDescriptions.Last())
128 Объявляет — TArray<FSkeletalMaterial> Materials;
129 Объявляет — TConstArrayView<FSkeletalMaterial> MaterialView;
130 Если (!Options.SkeletalMaterials.IsEmpty())
132   Записывает в MaterialView значение Options.SkeletalMaterials
134 Иначе
134   Если (!Options.AssetMaterials.IsEmpty())
136     Перебор — for (UMaterialInterface* MaterialInterface : Options.AssetMaterials)
138       Вызывает Materials.Add(FSkeletalMaterial(MaterialInterface))
140     Записывает в MaterialView значение Materials
144 Если (MaterialView.IsEmpty())
146   Вызывает Materials.Add(FSkeletalMaterial())
147   Записывает в MaterialView значение Materials
150 Если (Options.bApplyNaniteSettings)
152   Записывает в NewSkeletalMesh->NaniteSettings значение Options.NaniteSettings
155 Объявляет — FStaticToSkeletalMeshConverter::FInitializationParams Parameters;
156 Записывает в Parameters.Materials значение MaterialView
157 Записывает в Parameters.bRecomputeNormals значение Options.bEnableRecomputeNormals
158 Записывает в Parameters.bRecomputeTangents значение Options.bEnableRecomputeTangents
160 Если (!FStaticToSkeletalMeshConverter::InitializeSkeletalMeshFromMeshDescriptions( NewSkeletalMesh, MeshDescriptions, Options.RefSkeleton ? *Options.RefSkeleton : Options.Skeleton->GetReferenceSkeleton(), Parameters))
166   Возвращает ECreateSkeletalMeshResult::UnknownError
171 Вызывает NewSkeletalMesh->SetSkeleton(Options.Skeleton)
172 Вызывает Options.Skeleton->MergeAllBonesToBoneTree(NewSkeletalMesh)
173 Если (!Options.Skeleton->GetPreviewMesh())
175   Вызывает Options.Skeleton->SetPreviewMesh(NewSkeletalMesh)
178 Если (bSkelMeshUpdate)
181   Цикл — for (TObjectIterator<USkeletalMeshComponent> It; It; ++It)
183     Объявляет — USkeletalMeshComponent* Component = *It;
184     Если (Component && Component->GetSkeletalMeshAsset() == NewSkeletalMesh)
186       Вызывает Component->MarkRenderStateDirty()
191 Записывает в ResultsOut.SkeletalMesh значение NewSkeletalMesh
192 Возвращает ECreateSkeletalMeshResult::Ok
```

<a id="sym-675264"></a>

## UE::AssetUtils::CreateStaticMeshAsset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/AssetUtils/CreateStaticMeshUtil.cpp, строка 28 · function

```
UE::AssetUtils::ECreateStaticMeshResult UE::AssetUtils::CreateStaticMeshAsset(FStaticMeshAssetOptions & Options,FStaticMeshResults & ResultsOut)
```

Границы Ctags с фрагментами · строки 28–247

```
38 Объявляет — ITransaction* UndoState = GUndo;
39 Записывает в GUndo значение nullptr
40 Операция — ON_SCOPE_EXIT{ GUndo = UndoState; }
42 Объявляет — FString NewObjectName = FPackageName::GetLongPackageAssetName(Options.NewAssetPath);
44 Объявляет — UPackage* UsePackage;
45 Если (Options.UsePackage != nullptr)
47   Записывает в UsePackage значение Options.UsePackage
49 Иначе
51   Записывает в UsePackage значение CreatePackage(*Options.NewAssetPath)
53 Если (ensure(UsePackage != nullptr) == false)
55   Возвращает ECreateStaticMeshResult::InvalidPackage
59 Вызывает UsePackage->FullyLoad()
62 Объявляет — EObjectFlags UseFlags = EObjectFlags::RF_Public | EObjectFlags::RF_Standalone;
63 Объявляет — UStaticMesh* NewStaticMesh = NewObject<UStaticMesh>(UsePackage, FName(*NewObjectName), UseFlags);
64 Если (ensure(NewStaticMesh != nullptr) == false)
66   Возвращает ECreateStaticMeshResult::UnknownError
70 Объявляет — int32 UseNumSourceModels = FMath::Clamp(Options.NumSourceModels, 1, MAX_STATIC_MESH_LODS);
71 Вызывает NewStaticMesh->SetNumSourceModels(UseNumSourceModels)
72 Цикл — for (int32 k = 0; k < UseNumSourceModels; ++k)
74   Объявляет — FMeshBuildSettings& BuildSettings = NewStaticMesh->GetSourceModel(k).BuildSettings;
76   Записывает в BuildSettings.bRecomputeNormals значение Options.bEnableRecomputeNormals
77   Записывает в BuildSettings.bRecomputeTangents значение Options.bEnableRecomputeTangents
78   Записывает в BuildSettings.bGenerateLightmapUVs значение Options.bGenerateLightmapUVs
79   Записывает в BuildSettings.bUseFullPrecisionUVs значение Options.bUseFullPrecisionUVs
80   Записывает в BuildSettings.bBuildReversedIndexBuffer значение Options.bBuildReversedIndexBuffer
82   Если (!Options.bAllowDistanceField)
84     Записывает в BuildSettings.DistanceFieldResolutionScale значение 0.0f
87   Вызывает NewStaticMesh->CreateMeshDescription(k)
91 Если (Options.bCreatePhysicsBody)
93   Вызывает NewStaticMesh->CreateBodySetup()
94   Записывает в NewStaticMesh->GetBodySetup()->CollisionTraceFlag значение Options.CollisionType
98 Объявляет — int32 UseNumMaterialSlots = FMath::Max(1, Options.NumMaterialSlots);
101 Объявляет — TArray<FStaticMaterial> StaticMaterials;
102 Цикл — for (int32 MatIdx = 0; MatIdx < UseNumMaterialSlots; ++MatIdx)
104   Объявляет — FStaticMaterial NewMaterial;
106   Если (MatIdx < Options.AssetMaterials.Num() && Options.AssetMaterials[MatIdx] != nullptr)
108     Записывает в NewMaterial.MaterialInterface значение Options.AssetMaterials[MatIdx]
109     Записывает в NewMaterial.MaterialSlotName значение UE::AssetUtils::GenerateNewMaterialSlotName(StaticMaterials, NewMaterial.MaterialInterface, MatIdx)
111   Иначе
113     Записывает в NewMaterial.MaterialInterface значение UMaterial::GetDefaultMaterial(MD_Surface)
114     Записывает в NewMaterial.MaterialSlotName значение UE::AssetUtils::GenerateNewMaterialSlotName(StaticMaterials, nullptr, MatIdx)
116   Записывает в NewMaterial.ImportedMaterialSlotName значение NewMaterial.MaterialSlotName
117   Записывает в NewMaterial.UVChannelData значение FMeshUVChannelInfo(1.f)
118   Вызывает StaticMaterials.Add(NewMaterial)
120 Вызывает NewStaticMesh->SetStaticMaterials(StaticMaterials)
124 Объявляет — int32 MaxNumSections = 0;
127 Если (Options.SourceMeshes.MoveMeshDescriptions.Num() > 0)
129   Если (ensure(Options.SourceMeshes.MoveMeshDescriptions.Num() == UseNumSourceModels))
131     Цикл — for (int32 k = 0; k < UseNumSourceModels; ++k)
133       Объявляет — FMeshDescription* Mesh = NewStaticMesh->GetMeshDescription(k);
134       Записывает в *Mesh значение MoveTemp(*Options.SourceMeshes.MoveMeshDescriptions[k])
135       Записывает в MaxNumSections значение FMath::Max(MaxNumSections, Mesh->PolygonGroups().Num())
136       Вызывает NewStaticMesh->CommitMeshDescription(k)
140 Иначе
140   Если (Options.SourceMeshes.MeshDescriptions.Num() > 0)
142     Если (ensure(Options.SourceMeshes.MeshDescriptions.Num() == UseNumSourceModels))
144       Цикл — for (int32 k = 0; k < UseNumSourceModels; ++k)
146         Объявляет — FMeshDescription* Mesh = NewStaticMesh->GetMeshDescription(k);
147         Записывает в *Mesh значение *Options.SourceMeshes.MeshDescriptions[k]
148         Записывает в MaxNumSections значение FMath::Max(MaxNumSections, Mesh->PolygonGroups().Num())
149         Вызывает NewStaticMesh->CommitMeshDescription(k)
153   Иначе
153     Если (Options.SourceMeshes.DynamicMeshes.Num() > 0)
155       Если (ensure(Options.SourceMeshes.DynamicMeshes.Num() == UseNumSourceModels))
157         Цикл — for (int32 k = 0; k < UseNumSourceModels; ++k)
159           Объявляет — FMeshDescription* Mesh = NewStaticMesh->GetMeshDescription(k);
160           Объявляет — FConversionToMeshDescriptionOptions ConverterOptions;
161           Записывает в ConverterOptions.bConvertBackToNonManifold значение Options.bConvertBackToNonManifold
162           Объявляет — FDynamicMeshToMeshDescription Converter(ConverterOptions);
163           Вызывает Converter.Convert(Options.SourceMeshes.DynamicMeshes[k], *Mesh, !Options.bEnableRecomputeTangents)
164           Записывает в MaxNumSections значение FMath::Max(MaxNumSections, Mesh->PolygonGroups().Num())
165           Вызывает NewStaticMesh->CommitMeshDescription(k)
180 Объявляет — int32 CurNumValidSections = UseNumMaterialSlots;
181 Цикл с условием — while (CurNumValidSections < MaxNumSections)
183   Вызывает NewStaticMesh->GetStaticMaterials().Add(FStaticMaterial())
184   Операция — CurNumValidSections++
188 Объявляет — FMeshSectionInfoMap SectionInfoMap;
189 Цикл — for (int32 LODIndex = 0; LODIndex < UseNumSourceModels; ++LODIndex)
191   Если (FMeshDescription* Mesh = NewStaticMesh->GetMeshDescription(LODIndex))
193     Объявляет — FStaticMeshConstAttributes MeshDescriptionAttributes(*Mesh);
194     Объявляет — TPolygonGroupAttributesConstRef<FName> MaterialSlotNames = MeshDescriptionAttributes.GetPolygonGroupMaterialSlotNames();
195     Объявляет — int32 SectionIndex = 0;
196     Перебор — for (FPolygonGroupID PolygonGroupID : Mesh->PolygonGroups().GetElementIDs())
199       Объявляет — int32 MaterialIndex = INDEX_NONE;
200       Если (MaterialSlotNames[PolygonGroupID] != FName())
202         Записывает в MaterialIndex значение NewStaticMesh->GetStaticMaterials().IndexOfByPredicate( [&MaterialSlotName = MaterialSlotNames[PolygonGroupID]](const FStaticMaterial& StaticMaterial) { return StaticMaterial.MaterialSlotName == MaterialSlotName; } )
206       Если (MaterialIndex == INDEX_NONE)
208         Записывает в MaterialIndex значение SectionIndex
210       Вызывает SectionInfoMap.Set(LODIndex, SectionIndex, FMeshSectionInfo(MaterialIndex))
211       Операция — SectionIndex++
215 Вызывает NewStaticMesh->GetSectionInfoMap().CopyFrom(SectionInfoMap)
216 Вызывает NewStaticMesh->GetOriginalSectionInfoMap().CopyFrom(SectionInfoMap)
219 Записывает в NewStaticMesh->GetNaniteSettings().bEnabled значение false
220 Если (Options.bGenerateNaniteEnabledMesh)
222   Вызывает NewStaticMesh->SetNaniteSettings(Options.NaniteSettings)
226 Записывает в NewStaticMesh->bSupportRayTracing значение Options.bSupportRayTracing
229 Записывает в NewStaticMesh->bGenerateMeshDistanceField значение Options.bAllowDistanceField
232 Если (Options.bGenerateLightmapUVs)
234   Объявляет — FMeshBuildSettings& BuildSettings = NewStaticMesh->GetSourceModel(0).BuildSettings;
235   Вызывает NewStaticMesh->SetLightMapCoordinateIndex(BuildSettings.DstLightmapIndex)
236   Вызывает NewStaticMesh->SetLightMapResolution(BuildSettings.MinLightmapResolution)
239 Объявляет — [[maybe_unused]] bool MarkedDirty = NewStaticMesh->MarkPackageDirty();
240 Если (Options.bDeferPostEditChange == false)
242   Вызывает NewStaticMesh->PostEditChange()
245 Записывает в ResultsOut.StaticMesh значение NewStaticMesh
246 Возвращает ECreateStaticMeshResult::Ok
```

<a id="sym-675265"></a>

## UE::AssetUtils::CreateStaticMeshAsset::__anon1e35f12d0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/AssetUtils/CreateStaticMeshUtil.cpp, строка 203 · function

```
UE::AssetUtils::CreateStaticMeshAsset::__anon1e35f12d0102(const FStaticMaterial& StaticMaterial)
```

Лямбда AST · строки 203–203

```
203 Захват лямбды — [&MaterialSlotName = MaterialSlotNames[PolygonGroupID]]
203 Возвращает StaticMaterial.MaterialSlotName == MaterialSlotName
```

<a id="sym-675266"></a>

## UE::AssetUtils::SaveGeneratedTexture2DAsset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/AssetUtils/CreateTexture2DUtil.cpp, строка 9 · function

```
UE::AssetUtils::ECreateTexture2DResult UE::AssetUtils::SaveGeneratedTexture2DAsset(UTexture2D * GeneratedTexture,FTexture2DAssetOptions & Options,FTexture2DAssetResults & ResultsOut)
```

Границы Ctags · строки 9–101

```
15 Если (ensure(GeneratedTexture) == false)
17   Возвращает ECreateTexture2DResult::InvalidInputTexture
19 Если (ensure(GeneratedTexture->GetOuter() == GetTransientPackage()) == false)
21   Возвращает ECreateTexture2DResult::InvalidInputTexture
23 Если (ensure(GeneratedTexture->Source.IsValid()) == false)
25   Возвращает ECreateTexture2DResult::InvalidInputTexture
28 Объявляет — FString NewObjectName = FPackageName::GetLongPackageAssetName(Options.NewAssetPath);
30 Объявляет — UPackage* UsePackage;
31 Если (Options.UsePackage != nullptr)
33   Записывает в UsePackage значение Options.UsePackage
35 Иначе
37   Записывает в UsePackage значение CreatePackage(*Options.NewAssetPath)
39 Если (ensure(UsePackage != nullptr) == false)
41   Возвращает ECreateTexture2DResult::InvalidPackage
45 Если (UObject* ExistingAsset = StaticFindObject(nullptr, UsePackage, *NewObjectName, EFindObjectFlags::None))
47   Объявляет — UTexture2D* ExistingTexture2D = Cast<UTexture2D>(ExistingAsset);
48   Если (ExistingTexture2D && Options.bOverwriteIfExists)
51     Объявляет — UE::Geometry::TImageBuilder<FVector4f> TexImage;
52     Если (!UE::AssetUtils::ReadTexture(GeneratedTexture, TexImage))
54       Возвращает ECreateTexture2DResult::InvalidInputTexture
57     Объявляет — UE::Geometry::FTexture2DBuilder Builder;
58     Вызывает Builder.InitializeAndReplaceExistingTexture(ExistingTexture2D, GeneratedTexture)
59     Вызывает Builder.Copy(TexImage, GeneratedTexture->SRGB)
60     Вызывает Builder.Commit(true)
61     Записывает в GeneratedTexture значение Builder.GetTexture2D()
63   Иначе
63     Если (!ExistingTexture2D && Options.bOverwriteIfExists)
65       Возвращает ECreateTexture2DResult::OverwriteTypeError
67     Иначе
69       Возвращает ECreateTexture2DResult::NameError
72 Иначе
75   Объявляет — const bool bRenameOK = GeneratedTexture->Rename(*NewObjectName, UsePackage, REN_None);
76   Если (ensure(bRenameOK) == false)
78     Возвращает ECreateTexture2DResult::NameError
82   Вызывает GeneratedTexture->ClearFlags(RF_Transient)
83   Вызывает GeneratedTexture->SetFlags(RF_Public | RF_Standalone | RF_Transactional)
86 Объявляет — [[maybe_unused]] bool MarkedDirty = GeneratedTexture->MarkPackageDirty();
89 Вызывает GeneratedTexture->Modify()
92 Вызывает GeneratedTexture->UpdateResource()
94 Если (Options.bDeferPostEditChange == false)
96   Вызывает GeneratedTexture->PostEditChange()
99 Записывает в ResultsOut.Texture значение GeneratedTexture
100 Возвращает ECreateTexture2DResult::Ok
```

<a id="sym-675267"></a>

## DynamicMeshToVolumeLocals::TriangulatePolygon

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ConversionUtils/DynamicMeshToVolume.cpp, строка 30 · function

```
bool DynamicMeshToVolumeLocals::TriangulatePolygon(FPoly & PolygonIn,TArray<FPoly> & PolygonsOut)
```

AST · строки 30–128

```
32 Вызывает PolygonsOut.Empty()
33 Если (PolygonIn.Vertices.Num() < 3)
35   Возвращает false
38 Если (PolygonIn.Vertices.Num() == 3)
40   Если (!PolygonIn.IsConvex())
44     Вызывает Swap(PolygonIn.Vertices[1], PolygonIn.Vertices[2])
46   Вызывает PolygonsOut.Add(PolygonIn)
47   Возвращает true
50 Объявляет — FFrame3d PolygonFrame((FVector3d)PolygonIn.Base, (FVector3d)PolygonIn.Normal);
51 Объявляет — TArray<FVector2D> Polygon2DCoordinates;
52 Перебор — for (const FVector3f& Vert : PolygonIn.Vertices)
54   Вызывает Polygon2DCoordinates.Add(PolygonFrame.ToPlaneUV((FVector3d)Vert))
56 Объявляет — FPolygon2d Polygon(Polygon2DCoordinates);
58 Объявляет — FConstrainedDelaunay2d Delaunay;
59 Вызывает Delaunay.Add(Polygon)
61 Записывает в Delaunay.bOutputCCW значение true
63 Объявляет — TArray<FIndex3i>* TrianglesToUse = &Delaunay.Triangles;
64 Объявляет — TArray<FIndex3i> PolyTriangles;
65 Если (!Delaunay.Triangulate() || Delaunay.Triangles.Num() == 0)
67   Вызывает PolygonTriangulation::TriangulateSimplePolygon(Polygon.GetVertices(), PolyTriangles, false)
68   Записывает в TrianglesToUse значение &PolyTriangles
71 Перебор — for (const FIndex3i& Triangle : *TrianglesToUse)
73   Объявляет — FPoly PolyToEmit;
74   Вызывает PolyToEmit.Init()
76   Цикл — for (int i = 0; i < 3; ++i)
80     Вызывает PolyToEmit.Vertices.Add(PolygonIn.Vertices[Triangle[i]])
82   Записывает в PolyToEmit.Base значение PolyToEmit.Vertices[0]
88   Если (FVector3f::PointsAreSame(PolyToEmit.Vertices[0], PolyToEmit.Vertices[1]) || FVector3f::PointsAreSame(PolyToEmit.Vertices[0], PolyToEmit.Vertices[2]) || FVector3f::PointsAreSame(PolyToEmit.Vertices[1], PolyToEmit.Vertices[2]))
93     Переходит к следующей итерации — continue;
97   Записывает в PolyToEmit.Normal значение VectorUtil::Normal(PolyToEmit.Vertices[0], PolyToEmit.Vertices[2], PolyToEmit.Vertices[1])
99   Если (!PolyToEmit.Normal.Equals(PolygonIn.Normal))
102     Объявляет — FQuaternionf Rotation(PolygonIn.Normal, PolyToEmit.Normal);
103     Записывает в PolyToEmit.TextureU значение Rotation * PolygonIn.TextureU
104     Записывает в PolyToEmit.TextureV значение Rotation * PolygonIn.TextureV
106   Иначе
108     Записывает в PolyToEmit.TextureU значение PolygonIn.TextureU
109     Записывает в PolyToEmit.TextureV значение PolygonIn.TextureV
112   Если (!ensure(PolyToEmit.IsConvex()))
115     Вызывает Swap(PolyToEmit.Vertices[0], PolyToEmit.Vertices[1])
117     Если (!ensure(PolyToEmit.IsConvex()))
120       Переходит к следующей итерации — continue;
124   Вызывает PolygonsOut.Add(PolyToEmit)
127 Возвращает PolygonsOut.Num() > 0
```

<a id="sym-675268"></a>

## DynamicMeshToVolumeLocals::TriangulateLoopsIntoFaces

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ConversionUtils/DynamicMeshToVolume.cpp, строка 136 · function

```
bool DynamicMeshToVolumeLocals::TriangulateLoopsIntoFaces(const FDynamicMesh3 & InputMesh,const TArray<int32> & Tids,FVector3d PlaneNormal,const TArray<TArray<int32>> & VidLoopsIn,TArray<UE::Conversion::FDynamicMeshFace> & FacesToAppendTo)
```

AST · строки 136–307

```
145 Объявляет — FDynamicMesh3 Submesh;
146 Объявляет — TMap<int32, int32> InputVidToSubmeshVid;
148 Объявляет — TArray<TArray<int32>> HoleFillVidLoops;
149 Перебор — for (const TArray<int32>& BaseLoop : VidLoopsIn)
151   Объявляет — TArray<int32>& HoleFillLoop = HoleFillVidLoops.Emplace_GetRef();
154   Цикл — for (int32 i = BaseLoop.Num() - 1; i >= 0; --i)
156     Объявляет — int32 InputVid = BaseLoop[i];
157     Объявляет — int32* ExistingSubmeshVid = InputVidToSubmeshVid.Find(InputVid);
158     Если (!ExistingSubmeshVid)
160       Объявляет — int32 SubmeshVid = Submesh.AppendVertex(InputMesh.GetVertex(InputVid));
161       Записывает в ExistingSubmeshVid значение &InputVidToSubmeshVid.Add(InputVid, SubmeshVid)
164     Вызывает HoleFillLoop.Add(*ExistingSubmeshVid)
174 Объявляет — bool bRetriangulationSucceeded = true;
175 Объявляет — auto RetriangulationFunc = [&bRetriangulationSucceeded](const TGeneralPolygon2<double>& GeneralPolygon) -> TArray<FIndex3i> { TConstrainedDelaunay2<double> Triangulation; Triangulation.FillRule = TConstrainedDelaunay2<double>::EFillRule::Positive; Triangulation.Add(GeneralPolygon); if (!Triangulation.Triangulate() || !ensure(Triangulation.Triangles.Num() > 0)) { bRetriangulationSucceeded = false; } return Triangulation.Triangles; };
187 Объявляет — FPlanarHoleFiller HoleFiller(&Submesh, &HoleFillVidLoops, RetriangulationFunc, Submesh.GetVertex(HoleFillVidLoops[0][0]), PlaneNormal);
190 Если (!HoleFiller.Fill() || !bRetriangulationSucceeded)
192   Возвращает false
202 Объявляет — TSet<int32> ProcessedTids;
203 Объявляет — int32 TidCount = 0;
204 Перебор — for (int32 Tid : Submesh.TriangleIndicesItr())
206   Если (ProcessedTids.Contains(Tid))
208     Переходит к следующей итерации — continue;
210   Вызывает ProcessedTids.Add(Tid)
212   Объявляет — FIndex3i TriVids = Submesh.GetTriangle(Tid);
216   Объявляет — TArray<int32> PolygonVids;
217   Объявляет — TArray<int32> VidStack{ TriVids[2], TriVids[1], TriVids[0] };
218   Объявляет — int32 FromVid = VidStack[0];
219   Объявляет — int32 PreviousVid = VidStack[1];
221   Цикл с условием — while (!VidStack.IsEmpty())
223     Объявляет — int32 ToVid = VidStack.Pop();
224     Объявляет — int32 CurrentEid = Submesh.FindEdge(FromVid, ToVid);
228     Объявляет — auto AdvanceToNext = [&PolygonVids, ToVid, &PreviousVid, &FromVid]() { PolygonVids.Add(ToVid); PreviousVid = FromVid; FromVid = ToVid; };
236     Объявляет — FIndex2i EdgeTids = Submesh.GetEdgeT(CurrentEid);
237     Если (EdgeTids.B == IndexConstants::InvalidID)
239       Вызывает AdvanceToNext()
240       Переходит к следующей итерации — continue;
242     Объявляет — int32 OtherTid = ProcessedTids.Contains(EdgeTids.A) ? EdgeTids.B : EdgeTids.A;
243     Если (ProcessedTids.Contains(OtherTid))
246       Вызывает AdvanceToNext()
247       Переходит к следующей итерации — continue;
252     Объявляет — FVector3d PreviousVector = (Submesh.GetVertex(FromVid) - Submesh.GetVertex(PreviousVid)).GetSafeNormal();
253     Объявляет — FVector3d PreviousOutVector = PlaneNormal.Cross(PreviousVector);
255     Объявляет — int32 OtherVid = IndexUtil::FindTriOtherVtxUnsafe(FromVid, ToVid, Submesh.GetTriangle(OtherTid));
256     Объявляет — FVector3d VectorToOther = (Submesh.GetVertex(OtherVid) - Submesh.GetVertex(FromVid)).GetSafeNormal();
257     Если (PreviousOutVector.Dot(VectorToOther) > UE_KINDA_SMALL_NUMBER)
259       Вызывает AdvanceToNext()
260       Переходит к следующей итерации — continue;
263     Объявляет — int32 VidAfterToVid = VidStack.IsEmpty() ? PolygonVids[0] : VidStack.Top();
264     Объявляет — FVector3d NextVector = (Submesh.GetVertex(VidAfterToVid) - Submesh.GetVertex(ToVid)).GetSafeNormal();
265     Объявляет — FVector3d NextOutVector = PlaneNormal.Cross(NextVector);
266     Записывает в VectorToOther значение (Submesh.GetVertex(OtherVid) - Submesh.GetVertex(ToVid)).GetSafeNormal()
267     Если (NextOutVector.Dot(VectorToOther) > UE_KINDA_SMALL_NUMBER)
269       Вызывает AdvanceToNext()
270       Переходит к следующей итерации — continue;
274     Вызывает ProcessedTids.Add(OtherTid)
277     Вызывает VidStack.Push(ToVid)
278     Вызывает VidStack.Push(OtherVid)
281     Если (!ensure(++TidCount <= Submesh.TriangleCount()))
283       Возвращает false
288   Объявляет — UE::Conversion::FDynamicMeshFace Face;
290   Вызывает Face.BoundaryLoop.SetNum(PolygonVids.Num())
291   Объявляет — FVector3d PlaneOrigin = FVector3d::Zero();
292   Цикл — for (int i = 0; i < PolygonVids.Num(); ++i)
294     Записывает в Face.BoundaryLoop[i] значение Submesh.GetVertex(PolygonVids[i])
295     Обновляет PlaneOrigin операцией += с Face.BoundaryLoop[i]
297   Обновляет PlaneOrigin операцией /= с PolygonVids.Num()
298   Записывает в Face.Plane значение FFrame3d(PlaneOrigin, PlaneNormal)
301   Вызывает Algo::Reverse(Face.BoundaryLoop)
303   Вызывает FacesToAppendTo.Add(Face)
306 Возвращает true
```

<a id="sym-675269"></a>

## DynamicMeshToVolumeLocals::TriangulateLoopsIntoFaces::__anon4755fc990102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ConversionUtils/DynamicMeshToVolume.cpp, строка 176 · function

```
TArray<FIndex3i> DynamicMeshToVolumeLocals::TriangulateLoopsIntoFaces::__anon4755fc990102(const TGeneralPolygon2<double>& GeneralPolygon)
```

Лямбда AST · строки 176–185

```
175 Захват лямбды — [&bRetriangulationSucceeded]
177 Объявляет — TConstrainedDelaunay2<double> Triangulation;
178 Записывает в Triangulation.FillRule значение TConstrainedDelaunay2<double>::EFillRule::Positive
179 Вызывает Triangulation.Add(GeneralPolygon)
180 Если (!Triangulation.Triangulate() || !ensure(Triangulation.Triangles.Num() > 0))
182   Записывает в bRetriangulationSucceeded значение false
184 Возвращает Triangulation.Triangles
```

<a id="sym-675270"></a>

## DynamicMeshToVolumeLocals::TriangulateLoopsIntoFaces::__anon4755fc990202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ConversionUtils/DynamicMeshToVolume.cpp, строка 229 · function

```
DynamicMeshToVolumeLocals::TriangulateLoopsIntoFaces::__anon4755fc990202()
```

Лямбда AST · строки 229–233

```
228 Захват лямбды — [&PolygonVids, ToVid, &PreviousVid, &FromVid]
230 Вызывает PolygonVids.Add(ToVid)
231 Записывает в PreviousVid значение FromVid
232 Записывает в FromVid значение ToVid
```

<a id="sym-675271"></a>

## DynamicMeshToVolumeLocals::GetVidLoopsWithoutUnneededColinearVerts

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ConversionUtils/DynamicMeshToVolume.cpp, строка 319 · function

```
void DynamicMeshToVolumeLocals::GetVidLoopsWithoutUnneededColinearVerts(const FDynamicMesh3 & InputMesh,const FMeshRegionBoundaryLoops & Loops,TMap<int32,bool> & VertCanBeSkippedMap,TFunctionRef<bool (int32,int32)> TrianglesShouldBeInSameComponent,TArray<TArray<int32>> & VidLoopsOut)
```

AST · строки 319–425

```
323 Объявляет — auto IsVertMeetingPointOfMultipleBoundaries = [&InputMesh, TrianglesShouldBeInSameComponent](int32 Vid) { int NumAttachedBoundaries = 0; for (int32 Eid : InputMesh.VtxEdgesItr(Vid)) { FIndex2i EdgeTids = InputMesh.GetEdgeT(Eid); if (EdgeTids.B == IndexConstants::InvalidID || !TrianglesShouldBeInSameComponent(EdgeTids.A, EdgeTids.B)) { ++NumAttachedBoundaries; } if (NumAttachedBoundaries > 2) { return true; } } return false; };
342 Объявляет — auto CanVertBeSkipped = [&InputMesh, &VertCanBeSkippedMap, &IsVertMeetingPointOfMultipleBoundaries] (int32 Vid, int32 NextVid, const FVector3d& LastAddedVertPosition) { // See if we've already dealt with this vert
			bool* CachedCanSkip = VertCanBeSkippedMap.Find(Vid);
			if (CachedCanSkip)
			{
				return *CachedCanSkip;
			}

			FVector3d PreviousVector = InputMesh.GetVertex(Vid) - LastAddedVertPosition;
			FVector3d NextVector = InputMesh.GetVertex(NextVid) - InputMesh.GetVertex(Vid);

			// Skippability depends in part on colinearity
			bool bCanSkip = !PreviousVector.Normalize() || !NextVector.Normalize()
				// We use abs here because we don't want to keep backwards folding degenerate "fangs" either. This helps // clean up some pathological degenerate soup cases. || FMath::Abs(NextVector.Dot(PreviousVector)) >= 1 - KINDA_SMALL_NUMBER; // However, even if we can skip based on colinearity, we may need to keep the vert if it's something like a T junction if (bCanSkip) { bCanSkip = !IsVertMeetingPointOfMultipleBoundaries(Vid); } VertCanBeSkippedMap.Add(Vid, bCanSkip); return bCanSkip; };
371 Вызывает VidLoopsOut.Reset()
372 Перебор — for (const FEdgeLoop& Loop : Loops.Loops)
374   Объявляет — int32 VidLoopIndex = VidLoopsOut.Emplace();
375   Объявляет — TArray<int32>& VidLoop = VidLoopsOut[VidLoopIndex];
377   Объявляет — int32 NumVerts = Loop.Vertices.Num();
378   Если (!ensure(NumVerts >= 3))
380     Переходит к следующей итерации — continue;
387   Объявляет — FVector3d LastAddedVertPosition = InputMesh.GetVertex(Loop.Vertices[NumVerts - 1]);
389   Цикл — for (int32 i = 0; i < NumVerts - 1; ++i) // Stop right before the last one
391     Объявляет — int32 Vid = Loop.Vertices[i];
392     Объявляет — int32 NextVid = Loop.Vertices[(i + 1) % NumVerts];
394     Если (!CanVertBeSkipped(Vid, NextVid, LastAddedVertPosition))
396       Вызывает VidLoop.Add(Vid)
397       Записывает в LastAddedVertPosition значение InputMesh.GetVertex(Vid)
402   Если (VidLoop.Num() > 0 && !CanVertBeSkipped(Loop.Vertices.Last(), VidLoop[0], LastAddedVertPosition))
404     Вызывает VidLoop.Add(Loop.Vertices.Last())
407   Если (VidLoop.Num() < 3)
422     Вызывает VidLoopsOut.Pop()
```

<a id="sym-675272"></a>

## DynamicMeshToVolumeLocals::GetVidLoopsWithoutUnneededColinearVerts::__anon4755fc990302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ConversionUtils/DynamicMeshToVolume.cpp, строка 324 · function

```
DynamicMeshToVolumeLocals::GetVidLoopsWithoutUnneededColinearVerts::__anon4755fc990302(int32 Vid)
```

Лямбда AST · строки 324–340

```
323 Захват лямбды — [&InputMesh, TrianglesShouldBeInSameComponent]
325 Объявляет — int NumAttachedBoundaries = 0;
326 Перебор — for (int32 Eid : InputMesh.VtxEdgesItr(Vid))
328   Объявляет — FIndex2i EdgeTids = InputMesh.GetEdgeT(Eid);
329   Если (EdgeTids.B == IndexConstants::InvalidID || !TrianglesShouldBeInSameComponent(EdgeTids.A, EdgeTids.B))
331     Операция — ++NumAttachedBoundaries
334   Если (NumAttachedBoundaries > 2)
336     Возвращает true
339 Возвращает false
```

<a id="sym-675273"></a>

## DynamicMeshToVolumeLocals::GetVidLoopsWithoutUnneededColinearVerts::__anon4755fc990402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ConversionUtils/DynamicMeshToVolume.cpp, строка 344 · function

```
DynamicMeshToVolumeLocals::GetVidLoopsWithoutUnneededColinearVerts::__anon4755fc990402(int32 Vid, int32 NextVid, const FVector3d& LastAddedVertPosition)
```

Лямбда AST · строки 344–369

```
342 Захват лямбды — [&InputMesh, &VertCanBeSkippedMap, &IsVertMeetingPointOfMultipleBoundaries]
346 Объявляет — bool* CachedCanSkip = VertCanBeSkippedMap.Find(Vid);
347 Если (CachedCanSkip)
349   Возвращает *CachedCanSkip
352 Объявляет — FVector3d PreviousVector = InputMesh.GetVertex(Vid) - LastAddedVertPosition;
353 Объявляет — FVector3d NextVector = InputMesh.GetVertex(NextVid) - InputMesh.GetVertex(Vid);
356 Объявляет — bool bCanSkip = !PreviousVector.Normalize() || !NextVector.Normalize() // We use abs here because we don't want to keep backwards folding degenerate "fangs" either. This helps // clean up some pathological degenerate soup cases. || FMath::Abs(NextVector.Dot(PreviousVector)) >= 1 - KINDA_SMALL_NUMBER;
362 Если (bCanSkip)
364   Записывает в bCanSkip значение !IsVertMeetingPointOfMultipleBoundaries(Vid)
367 Вызывает VertCanBeSkippedMap.Add(Vid, bCanSkip)
368 Возвращает bCanSkip
```

<a id="sym-675274"></a>

## UE::Conversion::OptimizeIntoConvexPolys

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ConversionUtils/DynamicMeshToVolume.cpp, строка 441 · function

```
void UE::Conversion::OptimizeIntoConvexPolys(ABrush * InOwnerBrush,TArray<FPoly> & InPolygons)
```

AST · строки 441–564

```
443 Объявляет — bool bDidMergePolygons = true;
445 Цикл с условием — while (bDidMergePolygons)
447   Записывает в bDidMergePolygons значение false
449   Цикл — for (int32 PolyIndex = 0; PolyIndex < InPolygons.Num() && !bDidMergePolygons; ++PolyIndex)
451     Объявляет — const FPoly* PolyMain = &InPolygons[PolyIndex];
455     Цикл — for (int32 p2 = PolyIndex + 1; p2 < InPolygons.Num() && !bDidMergePolygons; ++p2)
457       Объявляет — const FPoly* PolyNeighbor = &InPolygons[p2];
459       Если (PolyMain->Normal.Equals(PolyNeighbor->Normal))
463         Объявляет — int32 PolyMainIndex1 = INDEX_NONE, PolyMainIndex2 = INDEX_NONE;
464         Объявляет — int32 PolyNeighborIndex1 = INDEX_NONE, PolyNeighborIndex2 = INDEX_NONE;
466         Объявляет — int32 PolyMainNumVerts = PolyMain->Vertices.Num();
467         Объявляет — int32 PolyNeighborNumVerts = PolyNeighbor->Vertices.Num();
469         Цикл — for (int32 v = 0; v < PolyMainNumVerts; ++v)
471           Объявляет — FVector3f vtx = PolyMain->Vertices[v];
473           Объявляет — int32 idx = INDEX_NONE;
475           Цикл — for (int32 v2 = 0; v2 < PolyNeighborNumVerts; ++v2)
477             Объявляет — const FVector3f* vtx2 = &PolyNeighbor->Vertices[v2];
479             Если (vtx.Equals(*vtx2))
481               Записывает в idx значение v2
482               Выходит из ближайшего цикла или switch — break;
488           Если (idx != INDEX_NONE)
490             Если (PolyMainIndex1 == INDEX_NONE)
492               Записывает в PolyMainIndex1 значение v
493               Записывает в PolyNeighborIndex1 значение idx
495             Иначе
495               Если (PolyMainIndex2 == INDEX_NONE)
497                 Записывает в PolyMainIndex2 значение v
498                 Записывает в PolyNeighborIndex2 значение idx
499                 Выходит из ближайшего цикла или switch — break;
505         Если (!(PolyMainIndex1 != INDEX_NONE && PolyMainIndex2 != INDEX_NONE && (PolyMainIndex1 + 1 == PolyMainIndex2 || (PolyMainIndex1 == 0 && PolyMainIndex2 == PolyMainNumVerts - 1))))
508           Переходит к следующей итерации — continue;
513         Если (PolyMainIndex1 + 1 != PolyMainIndex2)
515           Вызывает Swap(PolyMainIndex1, PolyMainIndex2)
516           Вызывает Swap(PolyNeighborIndex1, PolyNeighborIndex2)
520         Если ((PolyNeighborIndex2 + 1) % PolyNeighborNumVerts != PolyNeighborIndex1)
522           Переходит к следующей итерации — continue;
529         Объявляет — FPoly PolyMerged = *PolyMain;
530         Объявляет — int32 NumTotalVerts = PolyMainNumVerts + PolyNeighborNumVerts - 2;
531         Вызывает PolyMerged.Vertices.SetNumUninitialized(NumTotalVerts)
535         Объявляет — int32 NumVertsToShift = PolyMainNumVerts - 1 - PolyMainIndex1;
536         Цикл — for (int32 i = 0; i < NumVertsToShift; ++i)
538           Записывает в PolyMerged.Vertices[NumTotalVerts - 1 - i] значение PolyMerged.Vertices[PolyMainNumVerts - 1 - i]
541         Цикл — for (int32 i = 1; i < PolyNeighborNumVerts - 1; ++i) // Skipping the shared verts
543           Объявляет — int32 NeighborIndex = (PolyNeighborIndex1 + i) % PolyNeighborNumVerts;
544           Записывает в PolyMerged.Vertices[PolyMainIndex1 + i] значение PolyNeighbor->Vertices[NeighborIndex]
548         Если (PolyMerged.IsCoplanar() && PolyMerged.IsConvex() && PolyMerged.Finalize(InOwnerBrush, 1) == 0)
551           Вызывает InPolygons.RemoveAtSwap(p2)
552           Вызывает InPolygons.RemoveAtSwap(PolyIndex)
555           Вызывает InPolygons.Add(PolyMerged)
558           Записывает в bDidMergePolygons значение true
```

<a id="sym-675275"></a>

## UE::Conversion::ApplyLegacyVolumeCleanup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ConversionUtils/DynamicMeshToVolume.cpp, строка 570 · function

```
void UE::Conversion::ApplyLegacyVolumeCleanup(ABrush * brush)
```

AST · строки 570–629

```
572 Объявляет — using namespace DynamicMeshToVolumeLocals;
575 Цикл — for (int32 x = 0; x < brush->Brush->Polys->Element.Num(); ++x)
577   Объявляет — FPoly* Poly = &brush->Brush->Polys->Element[x];
578   Если (Poly->Vertices.Num() < 3)
580     Вызывает brush->Brush->Polys->Element.RemoveAt(x)
581     Записывает в x значение -1
584 Цикл — for (int32 p = 0; p < brush->Brush->Polys->Element.Num(); ++p)
586   Объявляет — FPoly* Poly = &(brush->Brush->Polys->Element[p]);
587   Записывает в Poly->iLink значение p
588   Объявляет — int32 SaveNumVertices = Poly->Vertices.Num();
589   Если (!Poly->IsCoplanar() || !Poly->IsConvex())
592     Объявляет — FPoly WkPoly = *Poly;
593     Вызывает brush->Brush->Polys->Element.RemoveAt(p)
594     Объявляет — TArray<FPoly> Polygons;
599     Если (TriangulatePolygon(WkPoly, Polygons))
601       Вызывает OptimizeIntoConvexPolys(brush, Polygons)
602       Цикл — for (int32 t = 0; t < Polygons.Num(); ++t)
604         Вызывает brush->Brush->Polys->Element.Add(Polygons[t])
607     Записывает в p значение -1
609   Иначе
611     Объявляет — int32 FixResult = Poly->Fix();
612     Если (FixResult != SaveNumVertices)
616       Если (FixResult == 0)
618         Вызывает brush->Brush->Polys->Element.RemoveAt(p)
620       Записывает в p значение -1
622     Иначе
625       Вызывает Poly->Finalize(brush, 1)
```

<a id="sym-675276"></a>

## UE::Conversion::GetPolygonFaces

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ConversionUtils/DynamicMeshToVolume.cpp, строка 631 · function

```
void UE::Conversion::GetPolygonFaces(const FDynamicMesh3 & InputMesh,const FMeshToVolumeOptions & Options,TArray<FDynamicMeshFace> & FacesOut,FProgressCancel * Progress)
```

AST · строки 631–728

```
634 Если (Progress && Progress->Cancelled())
636   Завершает вызов без значения
639 Объявляет — FDynamicMesh3 LocalMesh;
640 Объявляет — const FDynamicMesh3* UseMesh = &InputMesh;
641 Если (Options.bAutoSimplify && InputMesh.TriangleCount() > Options.MaxTriangles)
643   Записывает в LocalMesh значение InputMesh
644   Вызывает LocalMesh.DiscardAttributes()
646   Если (Progress && Progress->Cancelled())
648     Завершает вызов без значения
652   Объявляет — FQEMSimplification PlanarSimplifier(&LocalMesh);
654   Если (Options.bRespectGroupBoundaries)
656     Объявляет — FMeshConstraints Constraints;
657     Вызывает FMeshConstraintsUtil::SetBoundaryConstraintsWithProjection( Constraints, FMeshConstraintsUtil::EBoundaryType::Group, LocalMesh, /*BoundaryCornerAngleThreshold = */ 30)
662     Вызывает PlanarSimplifier.SetExternalConstraints(Constraints)
665   Вызывает PlanarSimplifier.SimplifyToMinimalPlanar(0.1)
667   Если (Progress && Progress->Cancelled())
669     Завершает вызов без значения
673   Если (LocalMesh.TriangleCount() > Options.MaxTriangles)
675     Объявляет — FVolPresMeshSimplification Simplifier(&LocalMesh);
676     Вызывает Simplifier.SimplifyToTriangleCount(Options.MaxTriangles)
679   Записывает в UseMesh значение &LocalMesh
681   Если (Progress && Progress->Cancelled())
683     Завершает вызов без значения
687 Если (Options.bCleanDegenerate)
690   Если (UseMesh != &LocalMesh)
692     Записывает в LocalMesh значение InputMesh
693     Вызывает LocalMesh.DiscardAttributes()
697   Объявляет — TArray<int32> ToDelete;
698   Перебор — for (int32 tid : LocalMesh.TriangleIndicesItr())
700     Если (LocalMesh.GetTriArea(tid) < Options.MinTriangleArea)
702       Вызывает ToDelete.Add(tid)
705   Объявляет — FDynamicMeshEditor Editor(&LocalMesh);
706   Вызывает Editor.RemoveTriangles(ToDelete, true)
707   Вызывает ToDelete.Reset()
708   Объявляет — const double MinEdgeSq = Options.MinEdgeLength * Options.MinEdgeLength;
709   Перебор — for (int32 eid : LocalMesh.EdgeIndicesItr())
711     Объявляет — FDynamicMesh3::FEdge Edge = LocalMesh.GetEdge(eid);
712     Если ( FVector::DistSquared(LocalMesh.GetVertex(Edge.Vert.A), LocalMesh.GetVertex(Edge.Vert.B)) < MinEdgeSq )
715       Вызывает ToDelete.Add(Edge.Tri.A)
716       Если (Edge.Tri.B != IndexConstants::InvalidID)
718         Вызывает ToDelete.Add(Edge.Tri.B)
722   Вызывает Editor.RemoveTriangles(ToDelete, true)
724   Записывает в UseMesh значение &LocalMesh
727 Вызывает GetPolygonFaces(*UseMesh, FacesOut, Options.bRespectGroupBoundaries)
```

<a id="sym-675277"></a>

## UE::Conversion::DynamicMeshToVolume

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ConversionUtils/DynamicMeshToVolume.cpp, строка 731 · function

```
void UE::Conversion::DynamicMeshToVolume(const FDynamicMesh3 & InputMesh,AVolume * TargetVolume,const FMeshToVolumeOptions & Options)
```

AST · строки 731–736

```
733 Объявляет — TArray<FDynamicMeshFace> Faces;
734 Вызывает GetPolygonFaces(InputMesh, Options, Faces)
735 Вызывает DynamicMeshToVolume(InputMesh, Faces, TargetVolume)
```

<a id="sym-675278"></a>

## UE::Conversion::DynamicMeshToVolume

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ConversionUtils/DynamicMeshToVolume.cpp, строка 738 · function

```
void UE::Conversion::DynamicMeshToVolume(const FDynamicMesh3 &,TArray<FDynamicMeshFace> & Faces,AVolume * TargetVolume)
```

AST · строки 738–852

```
740 Вызывает check(TargetVolume->Brush)
742 Объявляет — UModel* Model = TargetVolume->Brush;
744 Вызывает Model->Modify(false)
746 Вызывает Model->Initialize(TargetVolume)
747 Объявляет — UPolys* Polys = Model->Polys;
749 Перебор — for (FDynamicMeshFace& Face : Faces)
751   Объявляет — int32 NumVertices = Face.BoundaryLoop.Num();
752   Объявляет — FVector Normal = (FVector)Face.Plane.Z();
753   Объявляет — FVector U = (FVector)Face.Plane.X();
754   Объявляет — FVector V = (FVector)Face.Plane.Y();
758   Объявляет — FPoly NewPoly;
759   Записывает в NewPoly.Base значение (FVector3f)Face.BoundaryLoop[0]
760   Записывает в NewPoly.Normal значение (FVector3f)Normal
761   Записывает в NewPoly.TextureU значение (FVector3f)U
762   Записывает в NewPoly.TextureV значение (FVector3f)V
763   Вызывает NewPoly.Vertices.SetNum(NumVertices)
764   Цикл — for (int32 k = 0; k < NumVertices; ++k)
766     Записывает в NewPoly.Vertices[k] значение (FVector3f)Face.BoundaryLoop[k]
768   Записывает в NewPoly.PolyFlags значение 0
769   Записывает в NewPoly.iLink значение NewPoly.iLinkSurf = NewPoly.iBrushPoly = -1
770   Записывает в NewPoly.SmoothingMask значение 0
771   Вызывает Polys->Element.Add(NewPoly)
844 Вызывает ApplyLegacyVolumeCleanup(TargetVolume)
845 Вызывает FBSPOps::bspUnlinkPolys(Model)
848 Вызывает FBSPOps::csgPrepMovingBrush(TargetVolume)
851 Объявляет — [[maybe_unused]] bool MarkedDirty = TargetVolume->MarkPackageDirty();
```

<a id="sym-675279"></a>

## UE::Conversion::GetPolygonFaces

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ConversionUtils/DynamicMeshToVolume.cpp, строка 855 · function

```
void UE::Conversion::GetPolygonFaces(const FDynamicMesh3 & InputMesh,TArray<FDynamicMeshFace> & Faces,bool bRespectGroupBoundaries)
```

AST · строки 855–942

```
857 Объявляет — using namespace DynamicMeshToVolumeLocals;
859 Вызывает Faces.SetNum(0)
865 Объявляет — FMeshNormals Normals(&InputMesh);
866 Вызывает Normals.ComputeTriangleNormals()
867 Вызывает Normals.SetDegenerateTriangleNormalsToNeighborNormal()
869 Объявляет — double NormalTolerance = FMathf::ZeroTolerance;
871 Объявляет — auto TrianglesShouldBeInSameComponent = [&InputMesh, &Normals, NormalTolerance, bRespectGroupBoundaries](int32 Triangle0, int32 Triangle1) { return (!bRespectGroupBoundaries || InputMesh.GetTriangleGroup(Triangle0) == InputMesh.GetTriangleGroup(Triangle1)) // This test is only performed if triangles share an edge, so checking the normal is // sufficient for coplanarity. && Normals[Triangle0].Dot(Normals[Triangle1]) >= 1 - NormalTolerance; };
880 Объявляет — FMeshConnectedComponents Components(&InputMesh);
881 Вызывает Components.FindConnectedTriangles(TrianglesShouldBeInSameComponent)
884 Объявляет — TMap<int32, bool> VertCanBeSkippedMap;
886 Перебор — for (const FMeshConnectedComponents::FComponent& Component : Components)
888   Объявляет — FVector3d FaceNormal = Normals[Component.Indices[0]];
889   Объявляет — FMeshRegionBoundaryLoops Loops(&InputMesh, Component.Indices);
892   Объявляет — TArray<TArray<int32>> VidLoops;
893   Вызывает GetVidLoopsWithoutUnneededColinearVerts(InputMesh, Loops, VertCanBeSkippedMap, TrianglesShouldBeInSameComponent, VidLoops)
896   Если (VidLoops.Num() > 1)
898     Объявляет — int32 PreviousNumFaces = Faces.Num();
899     Если (!TriangulateLoopsIntoFaces(InputMesh, Component.Indices, FaceNormal, VidLoops, Faces))
902       Если (!ensure(Faces.Num() == PreviousNumFaces))
904         Вызывает Faces.SetNum(PreviousNumFaces)
911       Перебор — for (int32 tid : Component.Indices)
913         Объявляет — FDynamicMeshFace Face;
914         Вызывает Face.BoundaryLoop.SetNum(3)
915         Вызывает InputMesh.GetTriVertices(tid, Face.BoundaryLoop[0], Face.BoundaryLoop[1], Face.BoundaryLoop[2])
916         Вызывает Algo::Reverse(Face.BoundaryLoop)
917         Записывает в Face.Plane значение FFrame3d(InputMesh.GetTriCentroid(tid), FaceNormal)
918         Вызывает Faces.Add(Face)
922   Иначе
922     Если (VidLoops.Num() == 1)
924       Объявляет — const TArray<int32>& LoopVids = VidLoops[0];
925       Объявляет — FDynamicMeshFace Face;
927       Объявляет — FVector3d AvgPos(0, 0, 0);
928       Перебор — for (int32 vid : LoopVids)
930         Объявляет — FVector3d Position = InputMesh.GetVertex(vid);
931         Вызывает Face.BoundaryLoop.Add(Position)
932         Обновляет AvgPos операцией += с Position
934       Обновляет AvgPos операцией /= с (double)LoopVids.Num()
935       Вызывает Algo::Reverse(Face.BoundaryLoop)
937       Записывает в Face.Plane значение FFrame3d(AvgPos, FaceNormal)
939       Вызывает Faces.Add(Face)
```

<a id="sym-675280"></a>

## UE::Conversion::GetPolygonFaces::__anon4755fc990502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ConversionUtils/DynamicMeshToVolume.cpp, строка 872 · function

```
UE::Conversion::GetPolygonFaces::__anon4755fc990502(int32 Triangle0, int32 Triangle1)
```

Лямбда AST · строки 872–878

```
871 Захват лямбды — [&InputMesh, &Normals, NormalTolerance, bRespectGroupBoundaries]
873 Возвращает (!bRespectGroupBoundaries || InputMesh.GetTriangleGroup(Triangle0) == InputMesh.GetTriangleGroup(Triangle1)) // This test is only performed if triangles share an edge, so checking the normal is // sufficient for coplanarity. && Normals[Triangle0].Dot(Normals[Triangle1]) >= 1 - NormalTolerance
```

<a id="sym-675281"></a>

## UE::Conversion::GetTriangleFaces

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ConversionUtils/DynamicMeshToVolume.cpp, строка 944 · function

```
void UE::Conversion::GetTriangleFaces(const FDynamicMesh3 & InputMesh,TArray<FDynamicMeshFace> & Faces)
```

AST · строки 944–963

```
946 Вызывает Faces.SetNum(0)
948 Перебор — for (int32 tid : InputMesh.TriangleIndicesItr())
950   Объявляет — FVector3d A, B, C;
951   Вызывает InputMesh.GetTriVertices(tid, A, B, C)
952   Объявляет — FVector3d Centroid, Normal;
952   Объявляет — double Area;
953   Вызывает InputMesh.GetTriInfo(tid, Normal, Area, Centroid)
955   Объявляет — FDynamicMeshFace Face;
956   Записывает в Face.Plane значение FFrame3d(Centroid, Normal)
957   Вызывает Face.BoundaryLoop.Add(A)
958   Вызывает Face.BoundaryLoop.Add(C)
959   Вызывает Face.BoundaryLoop.Add(B)
961   Вызывает Faces.Add(Face)
```

<a id="sym-675282"></a>

## UEditorModelingObjectsCreationAPI::Register

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/EditorModelingObjectsCreationAPI.cpp, строка 44 · function

```
UEditorModelingObjectsCreationAPI * UEditorModelingObjectsCreationAPI::Register(UInteractiveToolsContext * ToolsContext)
```

AST · строки 44–61

```
46 Если (ensure(ToolsContext))
48   Объявляет — UEditorModelingObjectsCreationAPI* CreationAPI = ToolsContext->ContextObjectStore->FindContext<UEditorModelingObjectsCreationAPI>();
49   Если (CreationAPI)
51     Возвращает CreationAPI
53   Записывает в CreationAPI значение NewObject<UEditorModelingObjectsCreationAPI>(ToolsContext)
54   Вызывает ToolsContext->ContextObjectStore->AddContextObject(CreationAPI)
55   Если (ensure(CreationAPI))
57     Возвращает CreationAPI
60 Возвращает nullptr
```

<a id="sym-675283"></a>

## UEditorModelingObjectsCreationAPI::Find

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/EditorModelingObjectsCreationAPI.cpp, строка 63 · function

```
UEditorModelingObjectsCreationAPI * UEditorModelingObjectsCreationAPI::Find(UInteractiveToolsContext * ToolsContext)
```

AST · строки 63–74

```
65 Если (ensure(ToolsContext))
67   Объявляет — UEditorModelingObjectsCreationAPI* CreationAPI = ToolsContext->ContextObjectStore->FindContext<UEditorModelingObjectsCreationAPI>();
68   Если (CreationAPI != nullptr)
70     Возвращает CreationAPI
73 Возвращает nullptr
```

<a id="sym-675284"></a>

## UEditorModelingObjectsCreationAPI::Deregister

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/EditorModelingObjectsCreationAPI.cpp, строка 76 · function

```
bool UEditorModelingObjectsCreationAPI::Deregister(UInteractiveToolsContext * ToolsContext)
```

AST · строки 76–88

```
78 Если (ensure(ToolsContext))
80   Объявляет — UEditorModelingObjectsCreationAPI* CreationAPI = ToolsContext->ContextObjectStore->FindContext<UEditorModelingObjectsCreationAPI>();
81   Если (CreationAPI != nullptr)
83     Вызывает ToolsContext->ContextObjectStore->RemoveContextObject(CreationAPI)
85   Возвращает true
87 Возвращает false
```

<a id="sym-675285"></a>

## UEditorModelingObjectsCreationAPI::CreateMeshObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/EditorModelingObjectsCreationAPI.cpp, строка 91 · function

```
FCreateMeshObjectResult UEditorModelingObjectsCreationAPI::CreateMeshObject(const FCreateMeshObjectParams & CreateMeshParams)
```

AST · строки 91–96

```
94 Вызывает check(false)
95 Возвращает FCreateMeshObjectResult{ ECreateModelingObjectResult::Failed_InvalidMesh }
```

<a id="sym-675286"></a>

## UEditorModelingObjectsCreationAPI::CreateTextureObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/EditorModelingObjectsCreationAPI.cpp, строка 99 · function

```
FCreateTextureObjectResult UEditorModelingObjectsCreationAPI::CreateTextureObject(const FCreateTextureObjectParams & CreateTexParams)
```

AST · строки 99–103

```
101 Объявляет — FCreateTextureObjectParams LocalParams = CreateTexParams;
102 Возвращает CreateTextureObject(MoveTemp(LocalParams))
```

<a id="sym-675287"></a>

## UEditorModelingObjectsCreationAPI::CreateMaterialObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/EditorModelingObjectsCreationAPI.cpp, строка 105 · function

```
FCreateMaterialObjectResult UEditorModelingObjectsCreationAPI::CreateMaterialObject(const FCreateMaterialObjectParams & CreateMaterialParams)
```

AST · строки 105–109

```
107 Объявляет — FCreateMaterialObjectParams LocalParams = CreateMaterialParams;
108 Возвращает CreateMaterialObject(MoveTemp(LocalParams))
```

<a id="sym-675288"></a>

## UEditorModelingObjectsCreationAPI::CreateNewActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/EditorModelingObjectsCreationAPI.cpp, строка 111 · function

```
FCreateActorResult UEditorModelingObjectsCreationAPI::CreateNewActor(const FCreateActorParams & CreateActorParams)
```

AST · строки 111–115

```
113 Объявляет — FCreateActorParams LocalParams = CreateActorParams;
114 Возвращает CreateNewActor(MoveTemp(LocalParams))
```

<a id="sym-675289"></a>

## UEditorModelingObjectsCreationAPI::CreateNewComponentOnActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/EditorModelingObjectsCreationAPI.cpp, строка 117 · function

```
FCreateComponentResult UEditorModelingObjectsCreationAPI::CreateNewComponentOnActor(const FCreateComponentParams & CreateComponentParams)
```

AST · строки 117–121

```
119 Объявляет — FCreateComponentParams LocalParams = CreateComponentParams;
120 Возвращает CreateNewComponentOnActor(MoveTemp(LocalParams))
```

<a id="sym-675290"></a>

## UEditorModelingObjectsCreationAPI::CreateMeshObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/EditorModelingObjectsCreationAPI.cpp, строка 124 · function

```
FCreateMeshObjectResult UEditorModelingObjectsCreationAPI::CreateMeshObject(FCreateMeshObjectParams && CreateMeshParams)
```

AST · строки 124–146

```
126 Объявляет — FCreateMeshObjectResult ResultOut;
127 Если (CreateMeshParams.TypeHint == ECreateObjectTypeHint::Volume)
129   Записывает в ResultOut значение CreateVolume(MoveTemp(CreateMeshParams))
131 Иначе
131   Если (CreateMeshParams.TypeHint == ECreateObjectTypeHint::DynamicMeshActor)
133     Записывает в ResultOut значение CreateDynamicMeshActor(MoveTemp(CreateMeshParams))
135   Иначе
137     Записывает в ResultOut значение CreateStaticMeshAsset(MoveTemp(CreateMeshParams))
140 Если (ResultOut.IsOK())
142   Вызывает OnModelingMeshCreated.Broadcast(ResultOut)
145 Возвращает ResultOut
```

<a id="sym-675291"></a>

## UEditorModelingObjectsCreationAPI::FilterMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/EditorModelingObjectsCreationAPI.cpp, строка 149 · function

```
TArray<UMaterialInterface * > UEditorModelingObjectsCreationAPI::FilterMaterials(const TArray<UMaterialInterface * > & MaterialsIn)
```

AST · строки 149–161

```
151 Объявляет — TArray<UMaterialInterface*> OutputMaterials = MaterialsIn;
152 Цикл — for (int32 k = 0; k < OutputMaterials.Num(); ++k)
154   Объявляет — FString AssetPath = OutputMaterials[k]->GetPathName();
155   Если (AssetPath.StartsWith(TEXT("/MeshModelingToolsetExp/")))
157     Записывает в OutputMaterials[k] значение UMaterial::GetDefaultMaterial(MD_Surface)
160 Возвращает OutputMaterials
```

<a id="sym-675292"></a>

## UEditorModelingObjectsCreationAPI::CreateVolume

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/EditorModelingObjectsCreationAPI.cpp, строка 164 · function

```
FCreateMeshObjectResult UEditorModelingObjectsCreationAPI::CreateVolume(FCreateMeshObjectParams && CreateMeshParams)
```

AST · строки 164–226

```
167 Объявляет — UClass* VolumeClass = ABlockingVolume::StaticClass();
168 Если (CreateMeshParams.TypeHintClass && Cast<AVolume>(CreateMeshParams.TypeHintClass.Get()->GetDefaultObject(false)) != nullptr)
171   Записывает в VolumeClass значение CreateMeshParams.TypeHintClass
175 Объявляет — AVolume* const NewVolumeActor = [VolumeClass, &CreateMeshParams]() -> AVolume* { if (UActorFactory* const VolumeFactory = FActorFactoryAssetProxy::GetFactoryForAssetObject(VolumeClass)) { AActor* const Actor = VolumeFactory->CreateActor(VolumeClass, CreateMeshParams.TargetWorld->GetCurrentLevel(), FTransform::Identity); FActorLabelUtilities::SetActorLabelUnique(Actor, CreateMeshParams.BaseName); return Cast<AVolume>(Actor); } return nullptr; }();
185 Если (!NewVolumeActor)
187   Возвращает FCreateMeshObjectResult{ECreateModelingObjectResult::Failed_ActorCreationFailed}
190 Записывает в NewVolumeActor->BrushType значение EBrushType::Brush_Add
191 Объявляет — UModel* Model = NewObject<UModel>(NewVolumeActor);
192 Записывает в NewVolumeActor->Brush значение Model
193 Записывает в NewVolumeActor->GetBrushComponent()->Brush значение NewVolumeActor->Brush
195 Объявляет — UE::Conversion::FMeshToVolumeOptions Options;
196 Записывает в Options.bAutoSimplify значение true
197 Записывает в Options.MaxTriangles значение FMath::Max(1, CVarModelingMaxVolumeTriangleCount.GetValueOnGameThread())
198 Если (CreateMeshParams.MeshType == ECreateMeshObjectSourceMeshType::DynamicMesh)
200   Вызывает UE::Conversion::DynamicMeshToVolume(CreateMeshParams.DynamicMesh.GetValue(), NewVolumeActor, Options)
202 Иначе
202   Если (CreateMeshParams.MeshType == ECreateMeshObjectSourceMeshType::MeshDescription)
204     Объявляет — FMeshDescriptionToDynamicMesh Converter;
205     Объявляет — FMeshDescription* MeshDescription = &CreateMeshParams.MeshDescription.GetValue();
206     Объявляет — FDynamicMesh3 ConvertedMesh;
207     Вызывает Converter.Convert(MeshDescription, ConvertedMesh)
208     Вызывает UE::Conversion::DynamicMeshToVolume(ConvertedMesh, NewVolumeActor, Options)
210   Иначе
212     Возвращает FCreateMeshObjectResult{ ECreateModelingObjectResult::Failed_InvalidMesh }
215 Вызывает NewVolumeActor->SetActorTransform(CreateMeshParams.Transform)
216 Вызывает FActorLabelUtilities::SetActorLabelUnique(NewVolumeActor, CreateMeshParams.BaseName)
217 Вызывает NewVolumeActor->PostEditChange()
220 Объявляет — FCreateMeshObjectResult ResultOut;
221 Записывает в ResultOut.ResultCode значение ECreateModelingObjectResult::Ok
222 Записывает в ResultOut.NewActor значение NewVolumeActor
223 Записывает в ResultOut.NewComponent значение NewVolumeActor->GetBrushComponent()
224 Записывает в ResultOut.NewAsset значение nullptr
225 Возвращает ResultOut
```

<a id="sym-675293"></a>

## UEditorModelingObjectsCreationAPI::CreateVolume::__anon1be901350102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/EditorModelingObjectsCreationAPI.cpp, строка 176 · function

```
AVolume * UEditorModelingObjectsCreationAPI::CreateVolume::__anon1be901350102()
```

Лямбда AST · строки 176–184

```
175 Захват лямбды — [VolumeClass, &CreateMeshParams]
177 Если (UActorFactory* const VolumeFactory = FActorFactoryAssetProxy::GetFactoryForAssetObject(VolumeClass))
179   Объявляет — AActor* const Actor = VolumeFactory->CreateActor(VolumeClass, CreateMeshParams.TargetWorld->GetCurrentLevel(), FTransform::Identity);
180   Вызывает FActorLabelUtilities::SetActorLabelUnique(Actor, CreateMeshParams.BaseName)
181   Возвращает Cast<AVolume>(Actor)
183 Возвращает nullptr
```

<a id="sym-675294"></a>

## UEditorModelingObjectsCreationAPI::CreateDynamicMeshActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/EditorModelingObjectsCreationAPI.cpp, строка 230 · function

```
FCreateMeshObjectResult UEditorModelingObjectsCreationAPI::CreateDynamicMeshActor(FCreateMeshObjectParams && CreateMeshParams)
```

AST · строки 230–303

```
233 Объявляет — FActorSpawnParameters SpawnInfo;
234 Объявляет — ADynamicMeshActor* NewActor = CreateMeshParams.TargetWorld->SpawnActor<ADynamicMeshActor>(SpawnInfo);
236 Объявляет — UDynamicMeshComponent* NewComponent = NewActor->GetDynamicMeshComponent();
239 Вызывает NewComponent->SetTangentsType(EDynamicMeshComponentTangentsMode::ExternallyProvided)
241 Если (CreateMeshParams.MeshType == ECreateMeshObjectSourceMeshType::DynamicMesh)
243   Объявляет — FDynamicMesh3 SetMesh = MoveTemp(CreateMeshParams.DynamicMesh.GetValue());
244   Если (SetMesh.IsCompact() == false)
246     Вызывает SetMesh.CompactInPlace()
248   Вызывает NewComponent->SetMesh(MoveTemp(SetMesh))
249   Вызывает NewComponent->NotifyMeshUpdated()
251 Иначе
251   Если (CreateMeshParams.MeshType == ECreateMeshObjectSourceMeshType::MeshDescription)
253     Объявляет — const FMeshDescription* MeshDescription = &CreateMeshParams.MeshDescription.GetValue();
254     Объявляет — FDynamicMesh3 Mesh(EMeshComponents::FaceGroups);
255     Вызывает Mesh.EnableAttributes()
256     Объявляет — FMeshDescriptionToDynamicMesh Converter;
257     Вызывает Converter.Convert(MeshDescription, Mesh, true)
258     Вызывает NewComponent->SetMesh(MoveTemp(Mesh))
260   Иначе
262     Возвращает FCreateMeshObjectResult{ ECreateModelingObjectResult::Failed_InvalidMesh }
265 Вызывает NewActor->SetActorTransform(CreateMeshParams.Transform)
266 Вызывает FActorLabelUtilities::SetActorLabelUnique(NewActor, CreateMeshParams.BaseName)
269 Объявляет — TArray<UMaterialInterface*> ComponentMaterials = FilterMaterials(CreateMeshParams.Materials);
270 Цикл — for (int32 k = 0; k < ComponentMaterials.Num(); ++k)
272   Вызывает NewComponent->SetMaterial(k, ComponentMaterials[k])
276 Если (CreateMeshParams.bEnableCollision)
278   Если (CreateMeshParams.CollisionShapeSet.IsSet())
280     Вызывает UE::Geometry::SetSimpleCollision(NewComponent, CreateMeshParams.CollisionShapeSet.GetPtrOrNull())
283   Записывает в NewComponent->CollisionType значение CreateMeshParams.CollisionMode
285   Записывает в NewComponent->bEnableComplexCollision значение true
288   Вызывает NewComponent->UpdateCollision(false)
292 Вызывает NewComponent->SetEnableRaytracing(CreateMeshParams.bEnableRaytracingSupport)
294 Вызывает NewActor->PostEditChange()
297 Объявляет — FCreateMeshObjectResult ResultOut;
298 Записывает в ResultOut.ResultCode значение ECreateModelingObjectResult::Ok
299 Записывает в ResultOut.NewActor значение NewActor
300 Записывает в ResultOut.NewComponent значение NewComponent
301 Записывает в ResultOut.NewAsset значение nullptr
302 Возвращает ResultOut
```

<a id="sym-675295"></a>

## UEditorModelingObjectsCreationAPI::CreateStaticMeshAsset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/EditorModelingObjectsCreationAPI.cpp, строка 308 · function

```
FCreateMeshObjectResult UEditorModelingObjectsCreationAPI::CreateStaticMeshAsset(FCreateMeshObjectParams && CreateMeshParams)
```

AST · строки 308–417

```
310 Объявляет — UE::AssetUtils::FStaticMeshAssetOptions AssetOptions;
312 Объявляет — ECreateModelingObjectResult AssetPathResult = GetNewAssetPath( AssetOptions.NewAssetPath, CreateMeshParams.BaseName, nullptr, CreateMeshParams.TargetWorld);
318 Если (AssetPathResult != ECreateModelingObjectResult::Ok)
320   Возвращает FCreateMeshObjectResult{ AssetPathResult }
323 Записывает в AssetOptions.NumSourceModels значение 1
324 Записывает в AssetOptions.NumMaterialSlots значение CreateMeshParams.Materials.Num()
325 Записывает в AssetOptions.AssetMaterials значение (CreateMeshParams.AssetMaterials.Num() == AssetOptions.NumMaterialSlots) ? FilterMaterials(CreateMeshParams.AssetMaterials) : FilterMaterials(CreateMeshParams.Materials)
328 Записывает в AssetOptions.bEnableRecomputeNormals значение CreateMeshParams.bEnableRecomputeNormals
329 Записывает в AssetOptions.bEnableRecomputeTangents значение CreateMeshParams.bEnableRecomputeTangents
330 Записывает в AssetOptions.bGenerateNaniteEnabledMesh значение CreateMeshParams.bEnableNanite
331 Записывает в AssetOptions.NaniteSettings значение CreateMeshParams.NaniteSettings
332 Записывает в AssetOptions.bGenerateLightmapUVs значение CreateMeshParams.bGenerateLightmapUVs
334 Записывает в AssetOptions.bCreatePhysicsBody значение CreateMeshParams.bEnableCollision
335 Записывает в AssetOptions.CollisionType значение CreateMeshParams.CollisionMode
337 Если (CreateMeshParams.MeshType == ECreateMeshObjectSourceMeshType::DynamicMesh)
339   Объявляет — FDynamicMesh3* DynamicMesh = &CreateMeshParams.DynamicMesh.GetValue();
340   Вызывает AssetOptions.SourceMeshes.DynamicMeshes.Add(DynamicMesh)
342 Иначе
342   Если (CreateMeshParams.MeshType == ECreateMeshObjectSourceMeshType::MeshDescription)
344     Объявляет — FMeshDescription* MeshDescription = &CreateMeshParams.MeshDescription.GetValue();
345     Вызывает AssetOptions.SourceMeshes.MoveMeshDescriptions.Add(MeshDescription)
347   Иначе
349     Возвращает FCreateMeshObjectResult{ ECreateModelingObjectResult::Failed_InvalidMesh }
352 Объявляет — UE::AssetUtils::FStaticMeshResults ResultData;
353 Объявляет — UE::AssetUtils::ECreateStaticMeshResult AssetResult = UE::AssetUtils::CreateStaticMeshAsset(AssetOptions, ResultData);
355 Если (AssetResult != UE::AssetUtils::ECreateStaticMeshResult::Ok)
357   Возвращает FCreateMeshObjectResult{ ECreateModelingObjectResult::Failed_AssetCreationFailed }
360 Объявляет — UStaticMesh* NewStaticMesh = ResultData.StaticMesh;
363 Объявляет — AStaticMeshActor* const StaticMeshActor = [NewStaticMesh, &CreateMeshParams]() -> AStaticMeshActor* { if (UActorFactory* const StaticMeshFactory = FActorFactoryAssetProxy::GetFactoryForAssetObject(NewStaticMesh)) { AActor* const Actor = StaticMeshFactory->CreateActor(NewStaticMesh, CreateMeshParams.TargetWorld->GetCurrentLevel(), FTransform::Identity); FActorLabelUtilities::SetActorLabelUnique(Actor, CreateMeshParams.BaseName); return Cast<AStaticMeshActor>(Actor); } return nullptr; }();
373 Если (!StaticMeshActor)
375   Возвращает FCreateMeshObjectResult{ECreateModelingObjectResult::Failed_ActorCreationFailed}
379 Объявляет — UStaticMeshComponent* const StaticMeshComponent = StaticMeshActor->GetStaticMeshComponent();
382 Вызывает StaticMeshComponent->UnregisterComponent()
384 Вызывает StaticMeshComponent->SetStaticMesh(NewStaticMesh)
387 Объявляет — TArray<UMaterialInterface*> ComponentMaterials = FilterMaterials(CreateMeshParams.Materials);
388 Цикл — for (int32 k = 0; k < ComponentMaterials.Num(); ++k)
390   Вызывает StaticMeshComponent->SetMaterial(k, ComponentMaterials[k])
394 Если (CreateMeshParams.CollisionShapeSet.IsSet())
396   Вызывает UE::Geometry::SetSimpleCollision(StaticMeshComponent, CreateMeshParams.CollisionShapeSet.GetPtrOrNull(), UE::Geometry::GetCollisionSettings(StaticMeshComponent))
401 Вызывает StaticMeshComponent->RegisterComponent()
403 Вызывает NewStaticMesh->PostEditChange()
405 Вызывает StaticMeshComponent->RecreatePhysicsState()
408 Вызывает StaticMeshActor->SetActorTransform(CreateMeshParams.Transform)
411 Объявляет — FCreateMeshObjectResult ResultOut;
412 Записывает в ResultOut.ResultCode значение ECreateModelingObjectResult::Ok
413 Записывает в ResultOut.NewActor значение StaticMeshActor
414 Записывает в ResultOut.NewComponent значение StaticMeshComponent
415 Записывает в ResultOut.NewAsset значение NewStaticMesh
416 Возвращает ResultOut
```

<a id="sym-675296"></a>

## UEditorModelingObjectsCreationAPI::CreateStaticMeshAsset::__anon1be901350202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/EditorModelingObjectsCreationAPI.cpp, строка 364 · function

```
AStaticMeshActor * UEditorModelingObjectsCreationAPI::CreateStaticMeshAsset::__anon1be901350202()
```

Лямбда AST · строки 364–372

```
363 Захват лямбды — [NewStaticMesh, &CreateMeshParams]
365 Если (UActorFactory* const StaticMeshFactory = FActorFactoryAssetProxy::GetFactoryForAssetObject(NewStaticMesh))
367   Объявляет — AActor* const Actor = StaticMeshFactory->CreateActor(NewStaticMesh, CreateMeshParams.TargetWorld->GetCurrentLevel(), FTransform::Identity);
368   Вызывает FActorLabelUtilities::SetActorLabelUnique(Actor, CreateMeshParams.BaseName)
369   Возвращает Cast<AStaticMeshActor>(Actor)
371 Возвращает nullptr
```

<a id="sym-675297"></a>

## UEditorModelingObjectsCreationAPI::CreateTextureObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/EditorModelingObjectsCreationAPI.cpp, строка 422 · function

```
FCreateTextureObjectResult UEditorModelingObjectsCreationAPI::CreateTextureObject(FCreateTextureObjectParams && CreateTexParams)
```

AST · строки 422–467

```
425 Если (!ensure(CreateTexParams.GeneratedTransientTexture))
427   Возвращает FCreateTextureObjectResult{ ECreateModelingObjectResult::Failed_InvalidTexture }
429 Объявляет — UE::AssetUtils::FTexture2DAssetOptions AssetOptions;
430 Объявляет — UE::AssetUtils::FTexture2DAssetResults ResultData;
432 Если (CreateTexParams.FullAssetPath != "")
434   Записывает в AssetOptions.NewAssetPath значение CreateTexParams.FullAssetPath
436 Иначе
438   Объявляет — const ECreateModelingObjectResult AssetPathResult = GetNewAssetPath( AssetOptions.NewAssetPath, CreateTexParams.BaseName, CreateTexParams.StoreRelativeToObject, CreateTexParams.TargetWorld);
444   Если (AssetPathResult != ECreateModelingObjectResult::Ok)
446     Возвращает FCreateTextureObjectResult{ AssetPathResult }
450 Объявляет — const UE::AssetUtils::ECreateTexture2DResult AssetResult = UE::AssetUtils::SaveGeneratedTexture2DAsset( CreateTexParams.GeneratedTransientTexture, AssetOptions, ResultData);
454 Если (AssetResult != UE::AssetUtils::ECreateTexture2DResult::Ok)
456   Возвращает FCreateTextureObjectResult{ ECreateModelingObjectResult::Failed_AssetCreationFailed }
460 Объявляет — FCreateTextureObjectResult ResultOut;
461 Записывает в ResultOut.ResultCode значение ECreateModelingObjectResult::Ok
462 Записывает в ResultOut.NewAsset значение ResultData.Texture
464 Вызывает OnModelingTextureCreated.Broadcast(ResultOut)
466 Возвращает ResultOut
```

<a id="sym-675298"></a>

## UEditorModelingObjectsCreationAPI::CreateMaterialObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/EditorModelingObjectsCreationAPI.cpp, строка 472 · function

```
FCreateMaterialObjectResult UEditorModelingObjectsCreationAPI::CreateMaterialObject(FCreateMaterialObjectParams && CreateMaterialParams)
```

AST · строки 472–512

```
474 Объявляет — UE::AssetUtils::FMaterialAssetOptions AssetOptions;
476 Объявляет — ECreateModelingObjectResult AssetPathResult = GetNewAssetPath( AssetOptions.NewAssetPath, CreateMaterialParams.BaseName, CreateMaterialParams.StoreRelativeToObject, CreateMaterialParams.TargetWorld);
482 Если (AssetPathResult != ECreateModelingObjectResult::Ok)
484   Возвращает FCreateMaterialObjectResult{ AssetPathResult }
488 Если (!ensure(CreateMaterialParams.MaterialToDuplicate))
490   Возвращает FCreateMaterialObjectResult{ ECreateModelingObjectResult::Failed_InvalidMaterial }
493 Объявляет — UE::AssetUtils::FMaterialAssetResults ResultData;
494 Объявляет — UE::AssetUtils::ECreateMaterialResult AssetResult = UE::AssetUtils::CreateDuplicateMaterial( CreateMaterialParams.MaterialToDuplicate, AssetOptions, ResultData);
499 Если (AssetResult != UE::AssetUtils::ECreateMaterialResult::Ok)
501   Возвращает FCreateMaterialObjectResult{ ECreateModelingObjectResult::Failed_AssetCreationFailed }
505 Объявляет — FCreateMaterialObjectResult ResultOut;
506 Записывает в ResultOut.ResultCode значение ECreateModelingObjectResult::Ok
507 Записывает в ResultOut.NewAsset значение ResultData.NewMaterial
509 Вызывает OnModelingMaterialCreated.Broadcast(ResultOut)
511 Возвращает ResultOut
```

<a id="sym-675299"></a>

## UEditorModelingObjectsCreationAPI::CreateNewActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/EditorModelingObjectsCreationAPI.cpp, строка 517 · function

```
FCreateActorResult UEditorModelingObjectsCreationAPI::CreateNewActor(FCreateActorParams && CreateActorParams)
```

AST · строки 517–561

```
520 Объявляет — AActor* NewActor = nullptr;
522 Если (GEditor && CreateActorParams.TemplateAsset)
524   Если (UActorFactory* const ActorFactory = FActorFactoryAssetProxy::GetFactoryForAssetObject(CreateActorParams.TemplateAsset))
526     Записывает в NewActor значение ActorFactory->CreateActor(CreateActorParams.TemplateAsset, CreateActorParams.TargetWorld->GetCurrentLevel(), CreateActorParams.Transform)
527     Вызывает FActorLabelUtilities::SetActorLabelUnique(NewActor, CreateActorParams.BaseName)
532 Если (GEditor && !CreateActorParams.TemplateAsset)
534   Объявляет — UActorFactoryEmptyActor* EmptyActorFactory = NewObject<UActorFactoryEmptyActor>();
535   Объявляет — FAssetData AssetData(EmptyActorFactory->GetDefaultActorClass(FAssetData()));
536   Объявляет — FActorSpawnParameters SpawnParams;
537   Записывает в SpawnParams.Name значение FName(CreateActorParams.BaseName)
538   Записывает в SpawnParams.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Requested
539   Записывает в NewActor значение EmptyActorFactory->CreateActor(AssetData.GetAsset(), CreateActorParams.TargetWorld->GetCurrentLevel(), CreateActorParams.Transform, SpawnParams)
545   Вызывает FActorLabelUtilities::SetActorLabelUnique(NewActor, CreateActorParams.BaseName)
549 Если (!NewActor)
551   Возвращает FCreateActorResult{ ECreateModelingObjectResult::Failed_ActorCreationFailed }
554 Объявляет — FCreateActorResult ResultOut;
555 Записывает в ResultOut.ResultCode значение ECreateModelingObjectResult::Ok
556 Записывает в ResultOut.NewActor значение NewActor
558 Вызывает OnModelingActorCreated.Broadcast(ResultOut)
560 Возвращает ResultOut
```

<a id="sym-675300"></a>

## UEditorModelingObjectsCreationAPI::CreateNewComponentOnActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/EditorModelingObjectsCreationAPI.cpp, строка 563 · function

```
FCreateComponentResult UEditorModelingObjectsCreationAPI::CreateNewComponentOnActor(FCreateComponentParams && CreateComponentParams)
```

AST · строки 563–615

```
565 Объявляет — FCreateComponentResult Result;
567 Если (!ensure(CreateComponentParams.HostActor))
569   Записывает в Result.ResultCode значение ECreateModelingObjectResult::Failed_InvalidActor
570   Возвращает Result
573 Если (CreateComponentParams.bTransact)
575   Вызывает CreateComponentParams.HostActor->Modify()
578 Объявляет — FName NewComponentName = *FComponentEditorUtils::GenerateValidVariableName(CreateComponentParams.ComponentClass, CreateComponentParams.HostActor);
580 Если (!CreateComponentParams.BaseName.IsEmpty())
582   Записывает в NewComponentName значение FName(CreateComponentParams.BaseName)
586 Объявляет — UActorComponent* Component = NewObject<UActorComponent>(CreateComponentParams.HostActor, CreateComponentParams.ComponentClass, NewComponentName, CreateComponentParams.bTransact ? RF_Transactional : RF_NoFlags);
589 Объявляет — USceneComponent* SceneComponent = StaticCast<USceneComponent*>(Component);
590 Если (SceneComponent)
591   Если (CreateComponentParams.bSetAsRoot)
593     Вызывает CreateComponentParams.HostActor->SetRootComponent(SceneComponent)
595   Иначе
597     Вызывает SceneComponent->SetupAttachment(CreateComponentParams.HostActor->GetRootComponent())
601 Вызывает Component->OnComponentCreated()
602 Вызывает CreateComponentParams.HostActor->AddInstanceComponent(Component)
603 Вызывает Component->RegisterComponent()
604 Если (SceneComponent)
605   Вызывает SceneComponent->ResetRelativeTransform()
607 Вызывает CreateComponentParams.HostActor->PostEditChange()
609 Записывает в Result.ResultCode значение ECreateModelingObjectResult::Ok
610 Записывает в Result.NewComponent значение Component
612 Вызывает OnModelingComponentCreated.Broadcast(Result)
614 Возвращает Result
```

<a id="sym-675301"></a>

## UEditorModelingObjectsCreationAPI::GetNewAssetPath

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/EditorModelingObjectsCreationAPI.cpp, строка 617 · function

```
ECreateModelingObjectResult UEditorModelingObjectsCreationAPI::GetNewAssetPath(FString & OutNewAssetPath,const FString & BaseName,const UObject * StoreRelativeToObject,const UWorld * TargetWorld)
```

AST · строки 617–656

```
623 Объявляет — FString RelativeToObjectFolder;
624 Если (StoreRelativeToObject != nullptr)
627   Объявляет — UPackage* AssetOuterPackage = CastChecked<UPackage>(StoreRelativeToObject->GetOuter());
628   Если (ensure(AssetOuterPackage))
630     Объявляет — FString AssetPackageName = AssetOuterPackage->GetName();
631     Записывает в RelativeToObjectFolder значение FPackageName::GetLongPackagePath(AssetPackageName)
634 Иначе
636   Если (!ensure(TargetWorld))
637     Возвращает ECreateModelingObjectResult::Failed_InvalidWorld
641 Если (GetNewAssetPathNameCallback.IsBound())
643   Записывает в OutNewAssetPath значение GetNewAssetPathNameCallback.Execute(BaseName, TargetWorld, RelativeToObjectFolder)
644   Если (OutNewAssetPath.Len() == 0)
646     Возвращает ECreateModelingObjectResult::Cancelled
649 Иначе
651   Объявляет — FString UseBaseFolder = (RelativeToObjectFolder.Len() > 0) ? RelativeToObjectFolder : TEXT("/Game");
652   Записывает в OutNewAssetPath значение FPaths::Combine(UseBaseFolder, BaseName)
655 Возвращает ECreateModelingObjectResult::Ok
```

<a id="sym-675302"></a>

## FModelingComponentsEditorOnlyModule::StartupModule

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ModelingComponentsEditorOnlyModule.cpp, строка 8 · function

```
void FModelingComponentsEditorOnlyModule::StartupModule()
```

Передаёт управление AddComponentTargetFactory с аргументами TUniquePtr<FComponentTargetFactory>{new FVolumeComponentTargetFactory{} }. Сам вызов записан как отдельная инструкция.

AST · строки 8–12

```
11 Вызывает AddComponentTargetFactory(TUniquePtr<FComponentTargetFactory>{new FVolumeComponentTargetFactory{} })
```

<a id="sym-675303"></a>

## FModelingComponentsEditorOnlyModule::ShutdownModule

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ModelingComponentsEditorOnlyModule.cpp, строка 14 · function

```
void FModelingComponentsEditorOnlyModule::ShutdownModule()
```

AST · строки 14–18

```
15 Пустое тело функции.
```

<a id="sym-675304"></a>

## UE::ToolTarget::GetAvailableLODs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ModelingToolTargetEditorOnlyUtil.cpp, строка 8 · function

```
TArray<EMeshLODIdentifier> UE::ToolTarget::GetAvailableLODs(const USkeletalMesh * SkeletalMesh,bool bSkipAutoGenerated)
```

Границы Ctags · строки 8–30

```
10 Объявляет — TArray<EMeshLODIdentifier> AvailableLODs;
12 Если (!SkeletalMesh)
14   Возвращает AvailableLODs
17 Объявляет — const int32 MaxLODs = FMath::Min(8, SkeletalMesh->GetNumSourceModels());
19 Цикл — for (int32 LODIndex = 0; LODIndex < MaxLODs; LODIndex++)
21   Если (bSkipAutoGenerated && !SkeletalMesh->HasMeshDescription(LODIndex))
23     Переходит к следующей итерации — continue;
26   Вызывает AvailableLODs.Add(static_cast<EMeshLODIdentifier>(LODIndex))
29 Возвращает AvailableLODs
```

<a id="sym-675305"></a>

## SubdividePolyLocal::TSubdValue::TSubdValue

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 53 · prototype

```
SubdividePolyLocal::TSubdValue::TSubdValue()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-675306"></a>

## SubdividePolyLocal::TSubdValue::TSubdValue

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 54 · function

```
SubdividePolyLocal::TSubdValue::TSubdValue(const T & InValue)
```

AST · строки 54–54

```
54 Инициализирует — : Value(InValue)
54 Пустое тело функции.
```

<a id="sym-675307"></a>

## SubdividePolyLocal::TSubdValue::Clear

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 56 · function

```
void SubdividePolyLocal::TSubdValue::Clear()
```

AST · строки 56–60

```
58 Записывает в Value значение T{}
59 Записывает в bIsValid значение true
```

<a id="sym-675308"></a>

## SubdividePolyLocal::TSubdValue::AddWithWeight

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 62 · function

```
void SubdividePolyLocal::TSubdValue::AddWithWeight(const TSubdValue & Src,float Weight)
```

AST · строки 62–66

```
64 Обновляет Value операцией += с Weight * Src.Value
65 Обновляет bIsValid операцией &= с Src.bIsValid
```

<a id="sym-675309"></a>

## SubdividePolyLocal::GetBoundaryCorners

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 77 · function

```
void SubdividePolyLocal::GetBoundaryCorners(const FGroupTopology::FGroupBoundary & Boundary,const FGroupTopology & Topology,TArray<int> & Corners)
```

AST · строки 77–107

```
81 Объявляет — int FirstEdgeIndex = Boundary.GroupEdges[0];
82 Вызывает Corners.Add(Topology.Edges[FirstEdgeIndex].EndpointCorners[0])
83 Вызывает Corners.Add(Topology.Edges[FirstEdgeIndex].EndpointCorners[1])
85 Объявляет — int NextEdgeIndex = Boundary.GroupEdges[1];
86 Объявляет — FIndex2i NextEdgeCorners = Topology.Edges[NextEdgeIndex].EndpointCorners;
87 Если (Corners[1] != NextEdgeCorners[0] && Corners[1] != NextEdgeCorners[1])
89   Вызывает Swap(Corners[0], Corners[1])
90   Вызывает check(Corners[1] == NextEdgeCorners[0] || Corners[1] == NextEdgeCorners[1])
93 Цикл — for (int i = 1; i < Boundary.GroupEdges.Num() - 1; ++i)
95   Объявляет — int EdgeIndex = Boundary.GroupEdges[i];
96   Объявляет — FIndex2i CurrEdgeCorners = Topology.Edges[EdgeIndex].EndpointCorners;
97   Если (Corners.Last() == CurrEdgeCorners[0])
99     Вызывает Corners.Add(CurrEdgeCorners[1])
101   Иначе
103     Вызывает check(Corners.Last() == CurrEdgeCorners[1])
104     Вызывает Corners.Add(CurrEdgeCorners[0])
```

<a id="sym-675310"></a>

## SubdividePolyLocal::MostCommonTriangleValueInGroup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 112 · function

```
int32 SubdividePolyLocal::MostCommonTriangleValueInGroup(const FGroupTopology::FGroup & Group,const AttrType * Attr)
```

AST · строки 112–130

```
114 Объявляет — TMap<int32, int32> Votes;
115 Перебор — for (int32 TriangleID : Group.Triangles)
117   Операция — Votes.FindOrAdd(Attr->GetValue(TriangleID), 0)++
119 Объявляет — int32 MaxVotes = -1;
120 Объявляет — int32 BestVal = 0;
121 Перебор — for (const TPair<int32, int32>& V : Votes)
123   Если (V.Value > MaxVotes)
125     Записывает в MaxVotes значение V.Value
126     Записывает в BestVal значение V.Key
129 Возвращает BestVal
```

<a id="sym-675311"></a>

## SubdividePolyLocal::FindTriangleVertex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 135 · function

```
bool SubdividePolyLocal::FindTriangleVertex(const FGroupTopology::FGroup & Group,int VertexID,const FDynamicMesh3 & Mesh,TTuple<int,int> & OutTriangleVertex)
```

AST · строки 135–153

```
140 Перебор — for (int Tri : Group.Triangles) // TODO: do better than linear search
142   Объявляет — FIndex3i TriVertices = Mesh.GetTriangle(Tri);
143   Цикл — for (int i = 0; i < 3; ++i)
145     Если (TriVertices[i] == VertexID)
147       Записывает в OutTriangleVertex значение TTuple<int, int>{ Tri, i }
148       Возвращает true
152 Возвращает false
```

<a id="sym-675312"></a>

## SubdividePolyLocal::AddOrFindOverlayElement

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 158 · function

```
int SubdividePolyLocal::AddOrFindOverlayElement(const OverlayType & Overlay,int CornerElementID,TMap<int,int> & ElementIDToBufferIndex,int & NumBufferElems,TArray<ElementWrapperType> * OutElements)
```

AST · строки 158–186

```
161 Если (const int* ExistingIdx = ElementIDToBufferIndex.Find(CornerElementID))
163   Возвращает *ExistingIdx
166 Объявляет — const int NewIndex = NumBufferElems++;
167 Если (CornerElementID != FDynamicMesh3::InvalidID)
169   Вызывает ElementIDToBufferIndex.Add(CornerElementID, NewIndex)
171 Если (bBuildingCoordBuffer)
173   Если (CornerElementID == FDynamicMesh3::InvalidID)
176     Объявляет — ElementWrapperType InvalidElem{};
177     Записывает в InvalidElem.bIsValid значение false
178     Вызывает OutElements->Add(InvalidElem)
180   Иначе
182     Вызывает OutElements->Add(ElementWrapperType(Overlay.GetElement(CornerElementID)))
185 Возвращает NewIndex
```

<a id="sym-675313"></a>

## SubdividePolyLocal::GetGroupPolyMeshOverlayData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 193 · function

```
bool SubdividePolyLocal::GetGroupPolyMeshOverlayData(const FGroupTopology & Topology,const FDynamicMesh3 & Mesh,const OverlayType & Overlay,TArray<ElementWrapperType> * OutElements,TArray<int> * OutFaceIndices,int * OutNumBufferElems=nullptr)
```

AST · строки 193–258

```
200 Объявляет — TMap<int, int> ElementIDToBufferIndex;
201 Объявляет — int NumBufferElems = 0;
203 Перебор — for (const FGroupTopology::FGroup& Group : Topology.Groups)
205   Если (!ensure(Group.Boundaries.Num() == 1))
207     Возвращает false
209   Если (!ensure(Group.Triangles.Num() > 0))
211     Возвращает false
214   Объявляет — const FGroupTopology::FGroupBoundary& Bdry = Group.Boundaries[0];
216   Объявляет — TArray<int> Corners;
217   Вызывает GetBoundaryCorners(Bdry, Topology, Corners)
219   Объявляет — TArray<int> CornerIndices;
221   Перебор — for (int CornerID : Corners)
223     Объявляет — const int CornerVertexID = Topology.Corners[CornerID].VertexID;
226     Объявляет — TTuple<int, int> TriangleVertex;
227     Если (FindTriangleVertex(Group, CornerVertexID, Mesh, TriangleVertex))
229       Объявляет — const int TriangleID = TriangleVertex.Get<0>();
230       Объявляет — const int TriVertexIndex = TriangleVertex.Get<1>();
232       Объявляет — const FIndex3i ElementTri = Overlay.GetTriangle(TriangleID);
233       Объявляет — const int CornerElementID = ElementTri[TriVertexIndex];
235       Объявляет — const int BufferSlot = AddOrFindOverlayElement<bBuildingCoordBuffer>(Overlay, CornerElementID, ElementIDToBufferIndex, NumBufferElems, OutElements);
236       Если (bBuildingIndexBuffer)
238         Вызывает CornerIndices.Add(BufferSlot)
241     Иначе
243       Возвращает false
247   Если (bBuildingIndexBuffer)
249     Вызывает OutFaceIndices->Append(CornerIndices)
253 Если (OutNumBufferElems)
255   Записывает в *OutNumBufferElems значение NumBufferElems
257 Возвращает true
```

<a id="sym-675314"></a>

## SubdividePolyLocal::GetGroupPolyMeshOverlayCoords

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 262 · function

```
bool SubdividePolyLocal::GetGroupPolyMeshOverlayCoords(const FGroupTopology & Topology,const FDynamicMesh3 & Mesh,const OverlayType & Overlay,TArray<ElementWrapperType> * OutElements)
```

AST · строки 262–266

```
265 Возвращает GetGroupPolyMeshOverlayData<true, false>(Topology, Mesh, Overlay, OutElements, nullptr)
```

<a id="sym-675315"></a>

## SubdividePolyLocal::GetGroupPolyMeshOverlayIndexBuffer

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 269 · function

```
bool SubdividePolyLocal::GetGroupPolyMeshOverlayIndexBuffer(const FGroupTopology & Topology,const FDynamicMesh3 & Mesh,const OverlayType & Overlay,TArray<int> * OutFaceIndices,int * OutNumBufferElems=nullptr)
```

AST · строки 269–274

```
273 Возвращает GetGroupPolyMeshOverlayData<false, true, OverlayType, int>(Topology, Mesh, Overlay, nullptr, OutFaceIndices, OutNumBufferElems)
```

<a id="sym-675316"></a>

## SubdividePolyLocal::GetMeshOverlayData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 280 · function

```
bool SubdividePolyLocal::GetMeshOverlayData(const FDynamicMesh3 & Mesh,const OverlayType & Overlay,TArray<ElementWrapperType> * OutElements,TArray<int> * OutFaceIndices,int * OutNumBufferElems=nullptr)
```

AST · строки 280–318

```
286 Объявляет — TMap<int, int> ElementIDToBufferIndex;
287 Объявляет — int NumBufferElems = 0;
289 Перебор — for (int32 TriangleID : Mesh.TriangleIndicesItr())
291   Объявляет — const FIndex3i ElementTri = Overlay.GetTriangle(TriangleID);
293   Объявляет — FIndex3i CornerIndices{ FDynamicMesh3::InvalidID, FDynamicMesh3::InvalidID, FDynamicMesh3::InvalidID };
295   Цикл — for (int I = 0; I < 3; ++I)
297     Объявляет — const int CornerElementID = ElementTri[I];
298     Объявляет — const int BufferSlot = AddOrFindOverlayElement<bBuildingCoordBuffer>(Overlay, CornerElementID, ElementIDToBufferIndex, NumBufferElems, OutElements);
299     Если (bBuildingIndexBuffer)
301       Записывает в CornerIndices[I] значение BufferSlot
305   Если (bBuildingIndexBuffer)
307     Вызывает OutFaceIndices->Add(CornerIndices[0])
308     Вызывает OutFaceIndices->Add(CornerIndices[1])
309     Вызывает OutFaceIndices->Add(CornerIndices[2])
313 Если (OutNumBufferElems)
315   Записывает в *OutNumBufferElems значение NumBufferElems
317 Возвращает true
```

<a id="sym-675317"></a>

## SubdividePolyLocal::GetMeshOverlayCoords

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 324 · function

```
bool SubdividePolyLocal::GetMeshOverlayCoords(const FDynamicMesh3 & Mesh,const OverlayType & Overlay,TArray<ElementWrapperType> * OutElements)
```

AST · строки 324–328

```
327 Возвращает GetMeshOverlayData<true, false>(Mesh, Overlay, OutElements, nullptr)
```

<a id="sym-675318"></a>

## SubdividePolyLocal::GetMeshOverlayIndexBuffer

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 331 · function

```
bool SubdividePolyLocal::GetMeshOverlayIndexBuffer(const FDynamicMesh3 & Mesh,const OverlayType & Overlay,TArray<int> * OutFaceIndices,int * OutNumBufferElems=nullptr)
```

AST · строки 331–336

```
335 Возвращает GetMeshOverlayData<false, true, OverlayType, int>(Mesh, Overlay, nullptr, OutFaceIndices, OutNumBufferElems)
```

<a id="sym-675319"></a>

## SubdividePolyLocal::InterpolateVertexData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 343 · function

```
void SubdividePolyLocal::InterpolateVertexData(OpenSubdiv::Far::PrimvarRefiner & Interpolator,const OpenSubdiv::Far::TopologyRefiner & TopologyRefiner,int Level,TArray<T> & SourceData,TArray<T> & OutRefinedData)
```

AST · строки 343–359

```
350 Цикл — for (int CurrentLevel = 1; CurrentLevel <= Level; ++CurrentLevel)
352   Объявляет — int NumVertices = TopologyRefiner.GetLevel(CurrentLevel).GetNumVertices();
353   Вызывает OutRefinedData.SetNumUninitialized(NumVertices)
354   Объявляет — T* Src = SourceData.GetData();
355   Объявляет — T* Dst = OutRefinedData.GetData();
356   Вызывает Interpolator.Interpolate(CurrentLevel, Src, Dst)
357   Записывает в SourceData значение OutRefinedData
```

<a id="sym-675320"></a>

## SubdividePolyLocal::InterpolateFaceVaryingData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 363 · function

```
void SubdividePolyLocal::InterpolateFaceVaryingData(OpenSubdiv::Far::PrimvarRefiner & Interpolator,const OpenSubdiv::Far::TopologyRefiner & TopologyRefiner,int Level,int FVarChannel,TArray<T> & SourceData,TArray<T> & OutRefinedData)
```

AST · строки 363–380

```
371 Цикл — for (int CurrentLevel = 1; CurrentLevel <= Level; ++CurrentLevel)
373   Объявляет — int NumFVarValues = TopologyRefiner.GetLevel(CurrentLevel).GetNumFVarValues(FVarChannel);
374   Вызывает OutRefinedData.SetNumUninitialized(NumFVarValues)
375   Объявляет — T* Src = SourceData.GetData();
376   Объявляет — T* Dst = OutRefinedData.GetData();
377   Вызывает Interpolator.InterpolateFaceVarying(CurrentLevel, Src, Dst, FVarChannel)
378   Записывает в SourceData значение OutRefinedData
```

<a id="sym-675321"></a>

## SubdividePolyLocal::InterpolateFaceUniformData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 384 · function

```
void SubdividePolyLocal::InterpolateFaceUniformData(OpenSubdiv::Far::PrimvarRefiner & Interpolator,const OpenSubdiv::Far::TopologyRefiner & TopologyRefiner,int Level,TArray<T> & SourceData,TArray<T> & OutRefinedData)
```

AST · строки 384–399

```
391 Цикл — for (int CurrentLevel = 1; CurrentLevel <= Level; ++CurrentLevel)
393   Вызывает OutRefinedData.SetNumUninitialized(TopologyRefiner.GetLevel(CurrentLevel).GetNumFaces())
394   Объявляет — T* Src = SourceData.GetData();
395   Объявляет — T* Dst = OutRefinedData.GetData();
396   Вызывает Interpolator.InterpolateFaceUniform(CurrentLevel, Src, Dst)
397   Записывает в SourceData значение OutRefinedData
```

<a id="sym-675322"></a>

## SubdividePolyLocal::InitializeOverlayFromRefinedData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 403 · function

```
void SubdividePolyLocal::InitializeOverlayFromRefinedData(OverlayType * Overlay,const TArray<FIndex3i> & ElementTriangles,const TArray<ElementType> & Elements)
```

AST · строки 403–447

```
408 Объявляет — const FDynamicMesh3* Mesh = Overlay->GetParentMesh();
409 Вызывает check(Mesh->IsCompact())
411 Вызывает Overlay->ClearElements()
412 Цикл — for (int ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex)
414   Вызывает Overlay->AppendElement(Elements[ElementIndex])
417 Объявляет — int NumTriangles = Mesh->TriangleCount();
418 Вызывает check(NumTriangles == Mesh->MaxTriangleID())
419 Вызывает check(ElementTriangles.Num() == NumTriangles)
421 Вызывает Overlay->InitializeTriangles(NumTriangles)
422 Цикл — for (int TriangleIndex = 0; TriangleIndex < NumTriangles; ++TriangleIndex)
424   Объявляет — const FIndex3i& ElemTri = ElementTriangles[TriangleIndex];
426   Если (ensure(Mesh->IsTriangle(TriangleIndex)))
428     Объявляет — const FIndex3i MeshTriVertices = Mesh->GetTriangle(TriangleIndex);
429     Цикл — for (int I = 0; I < 3; ++I)
431       Если (ElemTri[I] != FDynamicMesh3::InvalidID)
433         Вызывает Overlay->SetParentVertex(ElemTri[I], MeshTriVertices[I])
438   Если (ElemTri[0] == FDynamicMesh3::InvalidID || ElemTri[1] == FDynamicMesh3::InvalidID || ElemTri[2] == FDynamicMesh3::InvalidID)
440     Вызывает Overlay->UnsetTriangle(TriangleIndex)
442   Иначе
444     Вызывает Overlay->SetTriangle(TriangleIndex, ElemTri)
```

<a id="sym-675323"></a>

## FSubdividePoly::FSubdividePoly

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 478 · function

```
FSubdividePoly::FSubdividePoly(const FGroupTopology & InTopology,const FDynamicMesh3 & InOriginalMesh,int InLevel)
```

AST · строки 478–486

```
480 Инициализирует — : GroupTopology(InTopology) , OriginalMesh(InOriginalMesh) , Level(InLevel)
485 Записывает в Refiner значение MakeUnique<RefinerImpl>()
```

<a id="sym-675324"></a>

## FSubdividePoly::~FSubdividePoly

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 488 · function

```
FSubdividePoly::~FSubdividePoly()
```

AST · строки 488–498

```
490 Ветка препроцессора — #if HAVE_OPENSUBDIV
491   Если (Refiner && Refiner->TopologyRefiner)
494     Операция — delete Refiner->TopologyRefiner
497 Записывает в Refiner значение nullptr
```

<a id="sym-675325"></a>

## FSubdividePoly::ComputeTopologySubdivision

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 501 · function

```
bool FSubdividePoly::ComputeTopologySubdivision()
```

AST · строки 501–729

```
503 Ветка препроцессора — #if HAVE_OPENSUBDIV
504   Если (Level < 1)
506     Возвращает false
509   Объявляет — TArray<int> BoundaryVertsPerFace;
510   Объявляет — TArray<int> NumVertsPerFace;
512   Объявляет — TArray<OpenSubdiv::Far::TopologyDescriptor::FVarChannel> FVarChannels;
515   Объявляет — TArray<TArray<int>> FVarIndexBuffers;
516   Объявляет — FFVarChannelMapping& FVarMapping = Refiner->FVarMapping;
517   Записывает в FVarMapping значение FFVarChannelMapping()
520   Объявляет — auto RegisterFVarChannelForOverlay = [this, &FVarChannels, &FVarIndexBuffers] <typename OverlayType>(const OverlayType& Overlay, bool bUseGroupTopology) -> int { int ChannelIndex = FVarChannels.Num(); TArray<int>& IndexBuffer = FVarIndexBuffers.AddDefaulted_GetRef(); int NumBufferElems = 0; bool bGetIndexOK = bUseGroupTopology ? SubdividePolyLocal::GetGroupPolyMeshOverlayIndexBuffer(GroupTopology, OriginalMesh, Overlay, &IndexBuffer, &NumBufferElems) : SubdividePolyLocal::GetMeshOverlayIndexBuffer(OriginalMesh, Overlay, &IndexBuffer, &NumBufferElems); if (!bGetIndexOK) { return INDEX_NONE; } OpenSubdiv::Far::TopologyDescriptor::FVarChannel Channel; Channel.numValues = NumBufferElems; Channel.valueIndices = IndexBuffer.GetData(); FVarChannels.Add(Channel); return ChannelIndex; };
544   Объявляет — auto RegisterAllFVarChannels = [this, &FVarChannels, &FVarMapping, &RegisterFVarChannelForOverlay] (OpenSubdiv::Far::TopologyDescriptor& Descriptor, bool bUseGroupTopology) -> bool { // Register face-varying channels for all UV layers if (UVComputationMethod == ESubdivisionOutputUVs::Interpolated && OriginalMesh.HasAttributes()) { const int NumUVLayers = OriginalMesh.Attributes()->NumUVLayers(); FVarMapping.UVLayerFVarChannels.SetNumUninitialized(NumUVLayers); for (int LayerIdx = 0; LayerIdx < NumUVLayers; ++LayerIdx) { const FDynamicMeshUVOverlay* UVLayer = OriginalMesh.Attributes()->GetUVLayer(LayerIdx); if (UVLayer != nullptr && UVLayer->ElementCount() > 0) { int Channel = RegisterFVarChannelForOverlay(*UVLayer, bUseGroupTopology); if (Channel < 0) { return false; } FVarMapping.UVLayerFVarChannels[LayerIdx] = Channel; } else { FVarMapping.UVLayerFVarChannels[LayerIdx] = INDEX_NONE; } } } // Register face-varying channel for color overlay if (OriginalMesh.HasAttributes() && OriginalMesh.Attributes()->HasPrimaryColors()) { const FDynamicMeshColorOverlay* ColorOverlay = OriginalMesh.Attributes()->PrimaryColors(); if (ColorOverlay != nullptr && ColorOverlay->ElementCount() > 0) { int Channel = RegisterFVarChannelForOverlay(*ColorOverlay, bUseGroupTopology); if (Channel < 0) { return false; } FVarMapping.ColorFVarChannel = Channel; } } // Register face-varying channel for the primary normal overlay (in Interpolated mode) if (NormalComputationMethod == ESubdivisionOutputNormals::Interpolated && OriginalMesh.HasAttributes() && OriginalMesh.Attributes()->NumNormalLayers() > 0) { const FDynamicMeshNormalOverlay* NormalOverlay = OriginalMesh.Attributes()->PrimaryNormals(); if (NormalOverlay != nullptr && NormalOverlay->ElementCount() > 0) { int Channel = RegisterFVarChannelForOverlay(*NormalOverlay, bUseGroupTopology); if (Channel < 0) { return false; } FVarMapping.NormalFVarChannel = Channel; } } Descriptor.numFVarChannels = FVarChannels.Num(); Descriptor.fvarChannels = FVarChannels.Num() > 0 ? FVarChannels.GetData() : nullptr; return true; };
609   Объявляет — auto DescriptorFromTriangleMesh = [this, &NumVertsPerFace, &BoundaryVertsPerFace, &RegisterAllFVarChannels] (OpenSubdiv::Far::TopologyDescriptor& Descriptor) { for (int32 TriangleID : OriginalMesh.TriangleIndicesItr()) { FIndex3i TriangleVertices = OriginalMesh.GetTriangle(TriangleID); NumVertsPerFace.Add(3); BoundaryVertsPerFace.Add(TriangleVertices[0]); BoundaryVertsPerFace.Add(TriangleVertices[1]); BoundaryVertsPerFace.Add(TriangleVertices[2]); } // TODO: We should probably create a compact mesh descriptor for subdivision to operate on. UETOOL-2944 Descriptor.numVertices = OriginalMesh.MaxVertexID(); Descriptor.numFaces = OriginalMesh.TriangleCount(); Descriptor.numVertsPerFace = NumVertsPerFace.GetData(); Descriptor.vertIndicesPerFace = BoundaryVertsPerFace.GetData(); return RegisterAllFVarChannels(Descriptor, /*bUseGroupTopology=*/ false); };
630   Объявляет — auto DescriptorFromGroupTopology = [this, &NumVertsPerFace, &BoundaryVertsPerFace, &RegisterAllFVarChannels] (OpenSubdiv::Far::TopologyDescriptor& Descriptor) { for (const FGroupTopology::FGroup& Group : GroupTopology.Groups) { if (Group.Boundaries.Num() != 1) { return false; } const FGroupTopology::FGroupBoundary& Boundary = Group.Boundaries[0]; if (Boundary.GroupEdges.Num() < 2) { return false; } TArray<int> Corners; SubdividePolyLocal::GetBoundaryCorners(Boundary, GroupTopology, Corners); NumVertsPerFace.Add(Corners.Num()); BoundaryVertsPerFace.Append(Corners); } Descriptor.numVertices = GroupTopology.Corners.Num(); Descriptor.numFaces = GroupTopology.Groups.Num(); Descriptor.numVertsPerFace = NumVertsPerFace.GetData(); Descriptor.vertIndicesPerFace = BoundaryVertsPerFace.GetData(); return RegisterAllFVarChannels(Descriptor, /*bUseGroupTopology=*/ true); };
661   Объявляет — OpenSubdiv::Far::TopologyDescriptor Descriptor;
663   Если (SubdivisionScheme == ESubdivisionScheme::Loop)
665     Если (!DescriptorFromTriangleMesh(Descriptor))
667       Возвращает false
670   Иначе
672     Если (!DescriptorFromGroupTopology(Descriptor))
674       Возвращает false
678   Операция — using RefinerFactory = OpenSubdiv::Far::TopologyRefinerFactory<OpenSubdiv::Far::TopologyDescriptor>;
679   Объявляет — RefinerFactory::Options RefinerOptions;
681   Объявляет — OpenSubdiv::Sdc::Options::VtxBoundaryInterpolation BoundaryInterpolation = OpenSubdiv::Sdc::Options::VTX_BOUNDARY_EDGE_ONLY;
682   Выбор ветви — switch (BoundaryScheme)
684     Ветка ESubdivisionBoundaryScheme::SmoothCorners
685       Записывает в BoundaryInterpolation значение OpenSubdiv::Sdc::Options::VTX_BOUNDARY_EDGE_ONLY
686       Выходит из ближайшего цикла или switch — break;
687     Ветка ESubdivisionBoundaryScheme::SharpCorners
688       Записывает в BoundaryInterpolation значение OpenSubdiv::Sdc::Options::VTX_BOUNDARY_EDGE_AND_CORNER
689       Выходит из ближайшего цикла или switch — break;
698     Ветка default
699       Вызывает ensure(false)
700       Выходит из ближайшего цикла или switch — break;
702   Вызывает RefinerOptions.schemeOptions.SetVtxBoundaryInterpolation(BoundaryInterpolation)
704   Выбор ветви — switch (SubdivisionScheme)
706     Ветка ESubdivisionScheme::Bilinear
707       Записывает в RefinerOptions.schemeType значение OpenSubdiv::Sdc::SchemeType::SCHEME_BILINEAR
708       Выходит из ближайшего цикла или switch — break;
709     Ветка ESubdivisionScheme::CatmullClark
710       Записывает в RefinerOptions.schemeType значение OpenSubdiv::Sdc::SchemeType::SCHEME_CATMARK
711       Выходит из ближайшего цикла или switch — break;
712     Ветка ESubdivisionScheme::Loop
713       Записывает в RefinerOptions.schemeType значение OpenSubdiv::Sdc::SchemeType::SCHEME_LOOP
714       Выходит из ближайшего цикла или switch — break;
717   Записывает в Refiner->TopologyRefiner значение RefinerFactory::Create(Descriptor, RefinerOptions)
719   Если (Refiner->TopologyRefiner == nullptr)
721     Возвращает false
724   Вызывает Refiner->TopologyRefiner->RefineUniform(OpenSubdiv::Far::TopologyRefiner::UniformOptions(Level))
728 Возвращает true
```

<a id="sym-675326"></a>

## FSubdividePoly::ComputeTopologySubdivision::__anondd6fb83c0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 546 · function

```
bool FSubdividePoly::ComputeTopologySubdivision::__anondd6fb83c0102(OpenSubdiv::Far::TopologyDescriptor& Descriptor, bool bUseGroupTopology)
```

Лямбда AST · строки 546–607

```
544 Захват лямбды — [this, &FVarChannels, &FVarMapping, &RegisterFVarChannelForOverlay]
548 Если (UVComputationMethod == ESubdivisionOutputUVs::Interpolated && OriginalMesh.HasAttributes())
550   Объявляет — const int NumUVLayers = OriginalMesh.Attributes()->NumUVLayers();
551   Вызывает FVarMapping.UVLayerFVarChannels.SetNumUninitialized(NumUVLayers)
553   Цикл — for (int LayerIdx = 0; LayerIdx < NumUVLayers; ++LayerIdx)
555     Объявляет — const FDynamicMeshUVOverlay* UVLayer = OriginalMesh.Attributes()->GetUVLayer(LayerIdx);
556     Если (UVLayer != nullptr && UVLayer->ElementCount() > 0)
558       Объявляет — int Channel = RegisterFVarChannelForOverlay(*UVLayer, bUseGroupTopology);
559       Если (Channel < 0)
561         Возвращает false
563       Записывает в FVarMapping.UVLayerFVarChannels[LayerIdx] значение Channel
565     Иначе
567       Записывает в FVarMapping.UVLayerFVarChannels[LayerIdx] значение INDEX_NONE
573 Если (OriginalMesh.HasAttributes() && OriginalMesh.Attributes()->HasPrimaryColors())
575   Объявляет — const FDynamicMeshColorOverlay* ColorOverlay = OriginalMesh.Attributes()->PrimaryColors();
576   Если (ColorOverlay != nullptr && ColorOverlay->ElementCount() > 0)
578     Объявляет — int Channel = RegisterFVarChannelForOverlay(*ColorOverlay, bUseGroupTopology);
579     Если (Channel < 0)
581       Возвращает false
583     Записывает в FVarMapping.ColorFVarChannel значение Channel
588 Если (NormalComputationMethod == ESubdivisionOutputNormals::Interpolated && OriginalMesh.HasAttributes() && OriginalMesh.Attributes()->NumNormalLayers() > 0)
591   Объявляет — const FDynamicMeshNormalOverlay* NormalOverlay = OriginalMesh.Attributes()->PrimaryNormals();
592   Если (NormalOverlay != nullptr && NormalOverlay->ElementCount() > 0)
594     Объявляет — int Channel = RegisterFVarChannelForOverlay(*NormalOverlay, bUseGroupTopology);
595     Если (Channel < 0)
597       Возвращает false
599     Записывает в FVarMapping.NormalFVarChannel значение Channel
603 Записывает в Descriptor.numFVarChannels значение FVarChannels.Num()
604 Записывает в Descriptor.fvarChannels значение FVarChannels.Num() > 0 ? FVarChannels.GetData() : nullptr
606 Возвращает true
```

<a id="sym-675327"></a>

## FSubdividePoly::ComputeTopologySubdivision::__anondd6fb83c0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 611 · function

```
FSubdividePoly::ComputeTopologySubdivision::__anondd6fb83c0202(OpenSubdiv::Far::TopologyDescriptor& Descriptor)
```

Лямбда AST · строки 611–628

```
609 Захват лямбды — [this, &NumVertsPerFace, &BoundaryVertsPerFace, &RegisterAllFVarChannels]
612 Перебор — for (int32 TriangleID : OriginalMesh.TriangleIndicesItr())
614   Объявляет — FIndex3i TriangleVertices = OriginalMesh.GetTriangle(TriangleID);
615   Вызывает NumVertsPerFace.Add(3)
616   Вызывает BoundaryVertsPerFace.Add(TriangleVertices[0])
617   Вызывает BoundaryVertsPerFace.Add(TriangleVertices[1])
618   Вызывает BoundaryVertsPerFace.Add(TriangleVertices[2])
622 Записывает в Descriptor.numVertices значение OriginalMesh.MaxVertexID()
623 Записывает в Descriptor.numFaces значение OriginalMesh.TriangleCount()
624 Записывает в Descriptor.numVertsPerFace значение NumVertsPerFace.GetData()
625 Записывает в Descriptor.vertIndicesPerFace значение BoundaryVertsPerFace.GetData()
627 Возвращает RegisterAllFVarChannels(Descriptor, /*bUseGroupTopology=*/ false)
```

<a id="sym-675328"></a>

## FSubdividePoly::ComputeTopologySubdivision::__anondd6fb83c0302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 632 · function

```
FSubdividePoly::ComputeTopologySubdivision::__anondd6fb83c0302(OpenSubdiv::Far::TopologyDescriptor& Descriptor)
```

Лямбда AST · строки 632–659

```
630 Захват лямбды — [this, &NumVertsPerFace, &BoundaryVertsPerFace, &RegisterAllFVarChannels]
633 Перебор — for (const FGroupTopology::FGroup& Group : GroupTopology.Groups)
635   Если (Group.Boundaries.Num() != 1)
637     Возвращает false
640   Объявляет — const FGroupTopology::FGroupBoundary& Boundary = Group.Boundaries[0];
641   Если (Boundary.GroupEdges.Num() < 2)
643     Возвращает false
646   Объявляет — TArray<int> Corners;
647   Вызывает SubdividePolyLocal::GetBoundaryCorners(Boundary, GroupTopology, Corners)
649   Вызывает NumVertsPerFace.Add(Corners.Num())
650   Вызывает BoundaryVertsPerFace.Append(Corners)
653 Записывает в Descriptor.numVertices значение GroupTopology.Corners.Num()
654 Записывает в Descriptor.numFaces значение GroupTopology.Groups.Num()
655 Записывает в Descriptor.numVertsPerFace значение NumVertsPerFace.GetData()
656 Записывает в Descriptor.vertIndicesPerFace значение BoundaryVertsPerFace.GetData()
658 Возвращает RegisterAllFVarChannels(Descriptor, /*bUseGroupTopology=*/ true)
```

<a id="sym-675329"></a>

## FSubdividePoly::ComputeSubdividedMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 732 · function

```
bool FSubdividePoly::ComputeSubdividedMesh(FDynamicMesh3 & OutMesh)
```

AST · строки 732–1425

```
734 Ветка препроцессора — #if HAVE_OPENSUBDIV
735   Если (Level < 1)
737     Возвращает false
740   Если (!Refiner || !(Refiner->TopologyRefiner))
742     Возвращает false
745   Объявляет — OpenSubdiv::Far::PrimvarRefiner Interpolator(*Refiner->TopologyRefiner);
748   Объявляет — auto ForEachSourceVertex = [this](TFunctionRef<void(int32)> Fn) { if (SubdivisionScheme == ESubdivisionScheme::Loop) { for (int32 VertexID : OriginalMesh.VertexIndicesItr()) { Fn(VertexID); } } else { for (const FGroupTopology::FCorner& Corner : GroupTopology.Corners) { Fn(Corner.VertexID); } } };
767   Объявляет — auto CollectFaceUniformAttributeSource = [this]<typename AttrType>(const AttrType* Attr, TArray<int32>& OutSource) { if (SubdivisionScheme == ESubdivisionScheme::Loop) { for (int32 TriangleID : OriginalMesh.TriangleIndicesItr()) { OutSource.Add(Attr->GetValue(TriangleID)); } } else { for (const FGroupTopology::FGroup& Group : GroupTopology.Groups) { OutSource.Add(SubdividePolyLocal::MostCommonTriangleValueInGroup(Group, Attr)); } } };
786   Объявляет — auto ExtractAndInterpolateFVarOverlay = [this, &Interpolator] <typename SubdValueType, typename OverlayType> (int FVarChannel, const OverlayType& Overlay, TArray<SubdValueType>& OutRefined) -> bool { TArray<SubdValueType> Source; const bool bOK = (SubdivisionScheme == ESubdivisionScheme::Loop) ? SubdividePolyLocal::GetMeshOverlayCoords(OriginalMesh, Overlay, &Source) : SubdividePolyLocal::GetGroupPolyMeshOverlayCoords(GroupTopology, OriginalMesh, Overlay, &Source); if (!bOK) { return false; } SubdividePolyLocal::InterpolateFaceVaryingData( Interpolator, *Refiner->TopologyRefiner, Level, FVarChannel, Source, OutRefined); return true; };
806   Объявляет — TArray<SubdividePolyLocal::FSubdVec3d> SourcePositions;
807   Вызывает ForEachSourceVertex([this, &SourcePositions](int32 VertexID) { SourcePositions.Add(SubdividePolyLocal::FSubdVec3d(OriginalMesh.GetVertex(VertexID))); })
811   Вызывает ensure(SourcePositions.Num() == Refiner->TopologyRefiner->GetLevel(0).GetNumVertices())
813   Объявляет — TArray<SubdividePolyLocal::FSubdVec3d> RefinedPositions;
814   Вызывает SubdividePolyLocal::InterpolateVertexData( Interpolator, *Refiner->TopologyRefiner, Level, SourcePositions, RefinedPositions)
821   Объявляет — TArray<int32> SourceGroupIDs;
822   Если (SubdivisionScheme == ESubdivisionScheme::Loop)
824     Перебор — for ( int TriangleID : OriginalMesh.TriangleIndicesItr() )
826       Вызывает SourceGroupIDs.Add(OriginalMesh.GetTriangleGroup(TriangleID))
829   Иначе
831     Перебор — for (const FGroupTopology::FGroup& Group : GroupTopology.Groups)
833       Вызывает SourceGroupIDs.Add(Group.GroupID)
836   Вызывает check(SourceGroupIDs.Num() == Refiner->TopologyRefiner->GetLevel(0).GetNumFaces())
838   Объявляет — TArray<int32> RefinedGroupIDs;
839   Если (!bNewPolyGroups)
841     Вызывает SubdividePolyLocal::InterpolateFaceUniformData(Interpolator, *Refiner->TopologyRefiner, Level, SourceGroupIDs, RefinedGroupIDs)
848   Объявляет — const bool bHasMaterialIDs = OriginalMesh.HasAttributes() && OriginalMesh.Attributes()->HasMaterialID();
850   Объявляет — TArray<int32> RefinedMaterialIDs;
851   Если (bHasMaterialIDs)
853     Объявляет — const FDynamicMeshMaterialAttribute* MaterialIDs = OriginalMesh.Attributes()->GetMaterialID();
855     Объявляет — TArray<int32> SourceMaterialIDs;
856     Вызывает CollectFaceUniformAttributeSource(MaterialIDs, SourceMaterialIDs)
858     Вызывает SubdividePolyLocal::InterpolateFaceUniformData(Interpolator, *Refiner->TopologyRefiner, Level, SourceMaterialIDs, RefinedMaterialIDs)
865   Объявляет — const FFVarChannelMapping& FVarMapping = Refiner->FVarMapping;
866   Объявляет — const bool bHasAttributes = OriginalMesh.HasAttributes();
867   Объявляет — const bool bShouldInterpolateUVs = (UVComputationMethod == ESubdivisionOutputUVs::Interpolated) && bHasAttributes;
870   Объявляет — const int NumUVLayers = bShouldInterpolateUVs ? FVarMapping.UVLayerFVarChannels.Num() : 0;
871   Объявляет — TArray<TArray<SubdividePolyLocal::FSubdVec2f>> AllRefinedUVs;
872   Вызывает AllRefinedUVs.SetNum(NumUVLayers)
874   Цикл — for (int LayerIdx = 0; LayerIdx < NumUVLayers; ++LayerIdx)
876     Объявляет — const int FVarChannel = FVarMapping.UVLayerFVarChannels[LayerIdx];
877     Если (FVarChannel < 0)
879       Переходит к следующей итерации — continue;
882     Объявляет — const FDynamicMeshUVOverlay* UVLayer = OriginalMesh.Attributes()->GetUVLayer(LayerIdx);
883     Если (UVLayer == nullptr || UVLayer->ElementCount() == 0)
885       Переходит к следующей итерации — continue;
888     Если (!ExtractAndInterpolateFVarOverlay(FVarChannel, *UVLayer, AllRefinedUVs[LayerIdx]))
890       Возвращает false
897   Объявляет — const bool bShouldInterpolateColors = bHasAttributes && FVarMapping.ColorFVarChannel >= 0 && OriginalMesh.Attributes()->HasPrimaryColors();
901   Объявляет — TArray<SubdividePolyLocal::FSubdVec4f> RefinedColors;
903   Если (bShouldInterpolateColors)
905     Объявляет — const FDynamicMeshColorOverlay* ColorOverlay = OriginalMesh.Attributes()->PrimaryColors();
906     Если (!ExtractAndInterpolateFVarOverlay(FVarMapping.ColorFVarChannel, *ColorOverlay, RefinedColors))
908       Возвращает false
915   Объявляет — const bool bShouldInterpolateNormals = bHasAttributes && FVarMapping.NormalFVarChannel >= 0 && OriginalMesh.Attributes()->NumNormalLayers() > 0;
919   Объявляет — TArray<SubdividePolyLocal::FSubdVec3f> RefinedNormals;
921   Если (bShouldInterpolateNormals)
923     Объявляет — const FDynamicMeshNormalOverlay* NormalOverlay = OriginalMesh.Attributes()->PrimaryNormals();
924     Если (!ExtractAndInterpolateFVarOverlay(FVarMapping.NormalFVarChannel, *NormalOverlay, RefinedNormals))
926       Возвращает false
941   Операция — struct FSkinWeightProfile { FName ProfileName; TArray<int32> BoneIndices; // Sorted list of all bone indices referenced in this profile TArray<TArray<SubdividePolyLocal::FSubdFloat>> RefinedPerBoneWeights; // [BoneChannel][VertexIdx] }
947   Объявляет — TArray<FSkinWeightProfile> RefinedSkinWeightProfiles;
949   Если (bHasAttributes)
951     Объявляет — const TMap<FName, TUniquePtr<FDynamicMeshVertexSkinWeightsAttribute>>& SkinWeightsMap = OriginalMesh.Attributes()->GetSkinWeightsAttributes();
952     Перебор — for (const TPair<FName, TUniquePtr<FDynamicMeshVertexSkinWeightsAttribute>>& Pair : SkinWeightsMap)
954       Объявляет — const FName& ProfileName = Pair.Key;
955       Объявляет — const FDynamicMeshVertexSkinWeightsAttribute* SkinAttr = Pair.Value.Get();
956       Если (SkinAttr == nullptr)
958         Переходит к следующей итерации — continue;
961       Объявляет — FSkinWeightProfile& Profile = RefinedSkinWeightProfiles.AddDefaulted_GetRef();
962       Записывает в Profile.ProfileName значение ProfileName
964       Объявляет — TSet<int32> BoneIndexSet = SkinAttr->GetBoundBoneIndices();
965       Записывает в Profile.BoneIndices значение BoneIndexSet.Array()
966       Вызывает Profile.BoneIndices.Sort()
968       Если (Profile.BoneIndices.Num() == 0)
970         Переходит к следующей итерации — continue;
973       Объявляет — TMap<int32, int32> BoneToChannel;
974       Цикл — for (int32 Ch = 0; Ch < Profile.BoneIndices.Num(); ++Ch)
976         Вызывает BoneToChannel.Add(Profile.BoneIndices[Ch], Ch)
979       Объявляет — const int32 NumBoneChannels = Profile.BoneIndices.Num();
980       Вызывает Profile.RefinedPerBoneWeights.SetNum(NumBoneChannels)
982       Объявляет — TArray<TArray<SubdividePolyLocal::FSubdFloat>> SourcePerBoneWeights;
983       Вызывает SourcePerBoneWeights.SetNum(NumBoneChannels)
985       Вызывает ForEachSourceVertex([&SourcePerBoneWeights, &BoneToChannel, SkinAttr, NumBoneChannels](int32 VertexID) { UE::AnimationCore::FBoneWeights BW; SkinAttr->GetValue(VertexID, BW); for (int32 Ch = 0; Ch < NumBoneChannels; ++Ch) { SourcePerBoneWeights[Ch].Add(SubdividePolyLocal::FSubdFloat(0.0f)); } for (int32 Idx = 0; Idx < BW.Num(); ++Idx) { if (int32* ChannelPtr = BoneToChannel.Find(BW[Idx].GetBoneIndex())) { SourcePerBoneWeights[*ChannelPtr].Last().Value = BW[Idx].GetWeight(); } } })
1004       Цикл — for (int32 Ch = 0; Ch < NumBoneChannels; ++Ch)
1006         Вызывает SubdividePolyLocal::InterpolateVertexData(Interpolator, *Refiner->TopologyRefiner, Level, SourcePerBoneWeights[Ch], Profile.RefinedPerBoneWeights[Ch])
1014   Операция — struct FMorphTargetData { FName MorphName; TArray<SubdividePolyLocal::FSubdVec3f> RefinedDeltas; }
1019   Объявляет — TArray<FMorphTargetData> RefinedMorphTargets;
1021   Если (bHasAttributes)
1023     Объявляет — const TMap<FName, TUniquePtr<FDynamicMeshMorphTargetAttribute>>& MorphMap = OriginalMesh.Attributes()->GetMorphTargetAttributes();
1024     Перебор — for (const TPair<FName, TUniquePtr<FDynamicMeshMorphTargetAttribute>>& Pair : MorphMap)
1026       Объявляет — const FName& MorphName = Pair.Key;
1027       Объявляет — const FDynamicMeshMorphTargetAttribute* MorphAttr = Pair.Value.Get();
1028       Если (MorphAttr == nullptr)
1030         Переходит к следующей итерации — continue;
1033       Объявляет — FMorphTargetData& MorphData = RefinedMorphTargets.AddDefaulted_GetRef();
1034       Записывает в MorphData.MorphName значение MorphName
1036       Объявляет — TArray<SubdividePolyLocal::FSubdVec3f> SourceDeltas;
1037       Вызывает ForEachSourceVertex([&SourceDeltas, MorphAttr](int32 VertexID) { FVector3f Delta; MorphAttr->GetValue(VertexID, Delta); SourceDeltas.Add(SubdividePolyLocal::FSubdVec3f(Delta)); })
1044       Вызывает SubdividePolyLocal::InterpolateVertexData(Interpolator, *Refiner->TopologyRefiner, Level, SourceDeltas, MorphData.RefinedDeltas)
1051   Объявляет — TArray<TArray<SubdividePolyLocal::FSubdFloat>> RefinedWeightLayers;
1053   Если (bHasAttributes)
1055     Объявляет — const int NumWeightLayers = OriginalMesh.Attributes()->NumWeightLayers();
1056     Цикл — for (int LayerIdx = 0; LayerIdx < NumWeightLayers; ++LayerIdx)
1058       Объявляет — const FDynamicMeshWeightAttribute* WeightAttr = OriginalMesh.Attributes()->GetWeightLayer(LayerIdx);
1060       Вызывает check(WeightAttr != nullptr)
1062       Объявляет — TArray<SubdividePolyLocal::FSubdFloat>& RefinedLayerWeights = RefinedWeightLayers.AddDefaulted_GetRef();
1064       Объявляет — TArray<SubdividePolyLocal::FSubdFloat> SourceWeights;
1065       Вызывает ForEachSourceVertex([&SourceWeights, WeightAttr](int32 VertexID) { float W; WeightAttr->GetValue(VertexID, &W); SourceWeights.Add(SubdividePolyLocal::FSubdFloat(W)); })
1072       Вызывает SubdividePolyLocal::InterpolateVertexData(Interpolator, *Refiner->TopologyRefiner, Level, SourceWeights, RefinedLayerWeights)
1079   Объявляет — TArray<TArray<int32>> RefinedPolygroupLayers;
1081   Если (bHasAttributes)
1083     Объявляет — const int NumPolygroupLayers = OriginalMesh.Attributes()->NumPolygroupLayers();
1084     Цикл — for (int LayerIdx = 0; LayerIdx < NumPolygroupLayers; ++LayerIdx)
1086       Объявляет — const FDynamicMeshPolygroupAttribute* PolyAttr = OriginalMesh.Attributes()->GetPolygroupLayer(LayerIdx);
1088       Вызывает check(PolyAttr != nullptr)
1090       Объявляет — TArray<int32>& RefinedLayerPGIDs = RefinedPolygroupLayers.AddDefaulted_GetRef();
1092       Объявляет — TArray<int32> SourcePGIDs;
1093       Вызывает CollectFaceUniformAttributeSource(PolyAttr, SourcePGIDs)
1095       Вызывает SubdividePolyLocal::InterpolateFaceUniformData(Interpolator, *Refiner->TopologyRefiner, Level, SourcePGIDs, RefinedLayerPGIDs)
1100   Вызывает OutMesh.Clear()
1102   Вызывает OutMesh.EnableTriangleGroups()
1105   Объявляет — const bool bNeedAttributes = (NormalComputationMethod != ESubdivisionOutputNormals::None) || (UVComputationMethod != ESubdivisionOutputUVs::None) || bHasMaterialIDs || bShouldInterpolateColors || RefinedSkinWeightProfiles.Num() > 0 || RefinedMorphTargets.Num() > 0 || RefinedWeightLayers.Num() > 0 || RefinedPolygroupLayers.Num() > 0 || (bHasAttributes && OriginalMesh.Attributes()->HasBones());
1115   Если (bNeedAttributes)
1117     Вызывает OutMesh.EnableAttributes()
1121   Перебор — for (const SubdividePolyLocal::FSubdVec3d& V : RefinedPositions)
1123     Вызывает OutMesh.AppendVertex(V.Value)
1126   Объявляет — const OpenSubdiv::Far::TopologyLevel& FinalLevel = Refiner->TopologyRefiner->GetLevel(Level);
1127   Вызывает check(bNewPolyGroups || FinalLevel.GetNumFaces() == RefinedGroupIDs.Num())
1131   Операция — struct FFVarTriangleCollector { int FVarChannel; TArray<FIndex3i> Triangles; }
1136   Объявляет — TArray<FFVarTriangleCollector> FVarCollectors;
1138   Объявляет — TArray<int> UVLayerToCollector;
1139   Вызывает UVLayerToCollector.SetNumUninitialized(NumUVLayers)
1140   Цикл — for (int LayerIdx = 0; LayerIdx < NumUVLayers; ++LayerIdx)
1142     Объявляет — int FVarCh = FVarMapping.UVLayerFVarChannels[LayerIdx];
1143     Если (FVarCh >= 0)
1145       Записывает в UVLayerToCollector[LayerIdx] значение FVarCollectors.Num()
1146       Вызывает FVarCollectors.Add({ FVarCh, {} })
1148     Иначе
1150       Записывает в UVLayerToCollector[LayerIdx] значение INDEX_NONE
1154   Объявляет — int ColorCollectorIdx = INDEX_NONE;
1155   Если (bShouldInterpolateColors)
1157     Записывает в ColorCollectorIdx значение FVarCollectors.Num()
1158     Вызывает FVarCollectors.Add({ FVarMapping.ColorFVarChannel, {} })
1161   Объявляет — int NormalCollectorIdx = INDEX_NONE;
1162   Если (bShouldInterpolateNormals)
1164     Записывает в NormalCollectorIdx значение FVarCollectors.Num()
1165     Вызывает FVarCollectors.Add({ FVarMapping.NormalFVarChannel, {} })
1168   Если (bHasMaterialIDs)
1170     Вызывает OutMesh.Attributes()->EnableMaterialID()
1174   Объявляет — const int32 NumPolygroupLayerAttrs = RefinedPolygroupLayers.Num();
1175   Если (NumPolygroupLayerAttrs > 0)
1177     Вызывает OutMesh.Attributes()->SetNumPolygroupLayers(NumPolygroupLayerAttrs)
1181   Цикл — for (int FaceID = 0; FaceID < FinalLevel.GetNumFaces(); ++FaceID)
1183     Объявляет — int GroupID = bNewPolyGroups ? OutMesh.AllocateTriangleGroup() : RefinedGroupIDs[FaceID];
1185     Объявляет — OpenSubdiv::Far::ConstIndexArray Face = FinalLevel.GetFaceVertices(FaceID);
1187     Объявляет — int TriAIndex = INDEX_NONE;
1188     Объявляет — int TriBIndex = INDEX_NONE;
1190     Если (!ensure(Face.size() == 3 || Face.size() == 4))
1192       Переходит к следующей итерации — continue;
1194     Записывает в TriAIndex значение OutMesh.AppendTriangle(FIndex3i{ Face[0], Face[1], Face[2] }, GroupID)
1195     Если (Face.size() == 4)
1197       Записывает в TriBIndex значение OutMesh.AppendTriangle(FIndex3i{ Face[0], Face[2], Face[3] }, GroupID)
1199     Если (TriAIndex < 0 && TriBIndex < 0)
1201       Переходит к следующей итерации — continue;
1205     Перебор — for (FFVarTriangleCollector& Collector : FVarCollectors)
1207       Объявляет — OpenSubdiv::Far::ConstIndexArray FVarIndices = FinalLevel.GetFaceFVarValues(FaceID, Collector.FVarChannel);
1208       Если (TriAIndex >= 0)
1210         Вызывает Collector.Triangles.Add(FIndex3i{ FVarIndices[0], FVarIndices[1], FVarIndices[2] })
1212       Если (TriBIndex >= 0)
1214         Вызывает Collector.Triangles.Add(FIndex3i{ FVarIndices[0], FVarIndices[2], FVarIndices[3] })
1218     Если (bHasMaterialIDs)
1220       Если (TriAIndex >= 0)
1222         Вызывает OutMesh.Attributes()->GetMaterialID()->SetValue(TriAIndex, RefinedMaterialIDs[FaceID])
1224       Если (TriBIndex >= 0)
1226         Вызывает OutMesh.Attributes()->GetMaterialID()->SetValue(TriBIndex, RefinedMaterialIDs[FaceID])
1230     Цикл — for (int32 LayerIdx = 0; LayerIdx < NumPolygroupLayerAttrs; ++LayerIdx)
1232       Объявляет — FDynamicMeshPolygroupAttribute* PolyAttr = OutMesh.Attributes()->GetPolygroupLayer(LayerIdx);
1233       Объявляет — const int32 GroupValue = RefinedPolygroupLayers[LayerIdx][FaceID];
1234       Если (TriAIndex >= 0)
1236         Вызывает PolyAttr->SetValue(TriAIndex, GroupValue)
1238       Если (TriBIndex >= 0)
1240         Вызывает PolyAttr->SetValue(TriBIndex, GroupValue)
1247   Объявляет — auto UnwrapAndApplyValidity = []<typename SubdValueType, typename RawType>( const TArray<SubdValueType>& SubdArray, TArray<RawType>& OutArray, TArray<FIndex3i>& TriangleIndices) { OutArray.Reserve(SubdArray.Num()); for (const SubdValueType& Elem : SubdArray) { OutArray.Add(Elem.Value); } for (FIndex3i& Tri : TriangleIndices) { for (int Idx = 0; Idx < 3; ++Idx) { if (Tri[Idx] != FDynamicMesh3::InvalidID && !SubdArray[Tri[Idx]].bIsValid) { Tri[Idx] = FDynamicMesh3::InvalidID; } } } };
1269   Если (OutMesh.HasAttributes())
1272     Если (bShouldInterpolateUVs)
1274       Вызывает OutMesh.Attributes()->SetNumUVLayers(NumUVLayers)
1275       Цикл — for (int LayerIdx = 0; LayerIdx < NumUVLayers; ++LayerIdx)
1277         Объявляет — int CollectorIdx = UVLayerToCollector[LayerIdx];
1278         Если (CollectorIdx < 0 || AllRefinedUVs[LayerIdx].Num() == 0)
1280           Переходит к следующей итерации — continue;
1283         Объявляет — TArray<FVector2f> UVElements;
1284         Вызывает UnwrapAndApplyValidity(AllRefinedUVs[LayerIdx], UVElements, FVarCollectors[CollectorIdx].Triangles)
1286         Вызывает SubdividePolyLocal::InitializeOverlayFromRefinedData(OutMesh.Attributes()->GetUVLayer(LayerIdx), FVarCollectors[CollectorIdx].Triangles, UVElements)
1291     Если (ColorCollectorIdx >= 0)
1293       Вызывает OutMesh.Attributes()->EnablePrimaryColors()
1295       Объявляет — TArray<FVector4f> ColorElements;
1296       Вызывает UnwrapAndApplyValidity(RefinedColors, ColorElements, FVarCollectors[ColorCollectorIdx].Triangles)
1298       Вызывает SubdividePolyLocal::InitializeOverlayFromRefinedData(OutMesh.Attributes()->PrimaryColors(), FVarCollectors[ColorCollectorIdx].Triangles, ColorElements)
1302     Если (NormalCollectorIdx >= 0)
1304       Объявляет — TArray<FVector3f> NormalElements;
1305       Вызывает UnwrapAndApplyValidity(RefinedNormals, NormalElements, FVarCollectors[NormalCollectorIdx].Triangles)
1307       Вызывает SubdividePolyLocal::InitializeOverlayFromRefinedData(OutMesh.Attributes()->PrimaryNormals(), FVarCollectors[NormalCollectorIdx].Triangles, NormalElements)
1309     Иначе
1309       Если (NormalComputationMethod == ESubdivisionOutputNormals::Generated)
1311         Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(OutMesh.Attributes()->PrimaryNormals(), /*bUseMeshVertexNormalsIfAvailable=*/ false)
1315     Перебор — for (const FSkinWeightProfile& Profile : RefinedSkinWeightProfiles)
1317       Если (Profile.BoneIndices.Num() == 0 || Profile.RefinedPerBoneWeights.Num() == 0)
1319         Переходит к следующей итерации — continue;
1322       Объявляет — FDynamicMeshVertexSkinWeightsAttribute* NewSkinAttr = new FDynamicMeshVertexSkinWeightsAttribute(&OutMesh);
1323       Вызывает NewSkinAttr->Initialize()
1325       Объявляет — const int32 NumBoneChannels = Profile.BoneIndices.Num();
1326       Объявляет — const int32 NumOutputVerts = Profile.RefinedPerBoneWeights[0].Num();
1328       Цикл — for (int32 VID = 0; VID < NumOutputVerts; ++VID)
1331         Объявляет — TArray<FBoneIndexType, TInlineAllocator<UE::AnimationCore::MaxInlineBoneWeightCount>> BoneIndicesOut;
1332         Объявляет — TArray<float, TInlineAllocator<UE::AnimationCore::MaxInlineBoneWeightCount>> BoneWeightsOut;
1333         Цикл — for (int32 Ch = 0; Ch < NumBoneChannels; ++Ch)
1335           Объявляет — float W = Profile.RefinedPerBoneWeights[Ch][VID].Value;
1336           Если (W > UE_SMALL_NUMBER)
1338             Вызывает BoneIndicesOut.Add(static_cast<FBoneIndexType>(Profile.BoneIndices[Ch]))
1339             Вызывает BoneWeightsOut.Add(W)
1343         Если (BoneIndicesOut.Num() > 0)
1345           Объявляет — UE::AnimationCore::FBoneWeights BW = UE::AnimationCore::FBoneWeights::Create(BoneIndicesOut.GetData(), BoneWeightsOut.GetData(), BoneIndicesOut.Num());
1346           Вызывает NewSkinAttr->SetValue(VID, BW)
1350       Вызывает OutMesh.Attributes()->AttachSkinWeightsAttribute(Profile.ProfileName, NewSkinAttr)
1354     Перебор — for (const FMorphTargetData& MorphData : RefinedMorphTargets)
1356       Если (MorphData.RefinedDeltas.Num() == 0)
1358         Переходит к следующей итерации — continue;
1361       Объявляет — FDynamicMeshMorphTargetAttribute* NewMorphAttr = new FDynamicMeshMorphTargetAttribute(&OutMesh);
1362       Вызывает NewMorphAttr->Initialize()
1364       Цикл — for (int32 VID = 0; VID < MorphData.RefinedDeltas.Num(); ++VID)
1366         Объявляет — const FVector3f& Delta = MorphData.RefinedDeltas[VID].Value;
1367         Вызывает NewMorphAttr->SetValue(VID, Delta)
1370       Вызывает OutMesh.Attributes()->AttachMorphTargetAttribute(MorphData.MorphName, NewMorphAttr)
1374     Если (bHasAttributes && OriginalMesh.Attributes()->HasBones())
1376       Объявляет — const int32 NumBones = OriginalMesh.Attributes()->GetNumBones();
1377       Вызывает OutMesh.Attributes()->EnableBones(NumBones)
1379       Объявляет — auto CopyBoneAttr = [NumBones]<typename BoneAttrType>(const BoneAttrType* Src, BoneAttrType* Dst) { if (Src && Dst) { for (int32 BoneIdx = 0; BoneIdx < NumBones; ++BoneIdx) { Dst->SetValue(BoneIdx, Src->GetValue(BoneIdx)); } } };
1389       Вызывает CopyBoneAttr(OriginalMesh.Attributes()->GetBoneNames(), OutMesh.Attributes()->GetBoneNames())
1390       Вызывает CopyBoneAttr(OriginalMesh.Attributes()->GetBoneParentIndices(), OutMesh.Attributes()->GetBoneParentIndices())
1391       Вызывает CopyBoneAttr(OriginalMesh.Attributes()->GetBonePoses(), OutMesh.Attributes()->GetBonePoses())
1392       Вызывает CopyBoneAttr(OriginalMesh.Attributes()->GetBoneColors(), OutMesh.Attributes()->GetBoneColors())
1396     Если (RefinedWeightLayers.Num() > 0)
1398       Вызывает OutMesh.Attributes()->SetNumWeightLayers(RefinedWeightLayers.Num())
1400       Цикл — for (int32 LayerIdx = 0; LayerIdx < RefinedWeightLayers.Num(); ++LayerIdx)
1402         Объявляет — FDynamicMeshWeightAttribute* WeightAttr = OutMesh.Attributes()->GetWeightLayer(LayerIdx);
1403         Объявляет — const TArray<SubdividePolyLocal::FSubdFloat>& RefinedWeights = RefinedWeightLayers[LayerIdx];
1404         Цикл — for (int32 VID = 0; VID < RefinedWeights.Num(); ++VID)
1406           Объявляет — float W = RefinedWeights[VID].Value;
1407           Вызывает WeightAttr->SetValue(VID, &W)
1415   Вызывает OutMesh.RemoveUnusedVertices()
1417   Ветка препроцессора — #else // HAVE_OPENSUBDIV
1419     Записывает в OutMesh значение OriginalMesh
1424 Возвращает true
```

<a id="sym-675330"></a>

## FSubdividePoly::ComputeSubdividedMesh::__anondd6fb83c0402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 749 · function

```
FSubdividePoly::ComputeSubdividedMesh::__anondd6fb83c0402(TFunctionRef<void(int32)> Fn)
```

Лямбда AST · строки 749–764

```
748 Захват лямбды — [this]
750 Если (SubdivisionScheme == ESubdivisionScheme::Loop)
752   Перебор — for (int32 VertexID : OriginalMesh.VertexIndicesItr())
754     Вызывает Fn(VertexID)
757 Иначе
759   Перебор — for (const FGroupTopology::FCorner& Corner : GroupTopology.Corners)
761     Вызывает Fn(Corner.VertexID)
```

<a id="sym-675331"></a>

## FSubdividePoly::ComputeSubdividedMesh::__anondd6fb83c0502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 808 · function

```
FSubdividePoly::ComputeSubdividedMesh::__anondd6fb83c0502(int32 VertexID)
```

Лямбда AST · строки 808–810

```
807 Захват лямбды — [this, &SourcePositions]
809 Вызывает SourcePositions.Add(SubdividePolyLocal::FSubdVec3d(OriginalMesh.GetVertex(VertexID)))
```

<a id="sym-675332"></a>

## FSubdividePoly::ComputeSubdividedMesh::__anondd6fb83c0602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 986 · function

```
FSubdividePoly::ComputeSubdividedMesh::__anondd6fb83c0602(int32 VertexID)
```

Лямбда AST · строки 986–1002

```
985 Захват лямбды — [&SourcePerBoneWeights, &BoneToChannel, SkinAttr, NumBoneChannels]
987 Объявляет — UE::AnimationCore::FBoneWeights BW;
988 Вызывает SkinAttr->GetValue(VertexID, BW)
990 Цикл — for (int32 Ch = 0; Ch < NumBoneChannels; ++Ch)
992   Вызывает SourcePerBoneWeights[Ch].Add(SubdividePolyLocal::FSubdFloat(0.0f))
995 Цикл — for (int32 Idx = 0; Idx < BW.Num(); ++Idx)
997   Если (int32* ChannelPtr = BoneToChannel.Find(BW[Idx].GetBoneIndex()))
999     Записывает в SourcePerBoneWeights[*ChannelPtr].Last().Value значение BW[Idx].GetWeight()
```

<a id="sym-675333"></a>

## FSubdividePoly::ComputeSubdividedMesh::__anondd6fb83c0702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 1038 · function

```
FSubdividePoly::ComputeSubdividedMesh::__anondd6fb83c0702(int32 VertexID)
```

Лямбда AST · строки 1038–1042

```
1037 Захват лямбды — [&SourceDeltas, MorphAttr]
1039 Объявляет — FVector3f Delta;
1040 Вызывает MorphAttr->GetValue(VertexID, Delta)
1041 Вызывает SourceDeltas.Add(SubdividePolyLocal::FSubdVec3f(Delta))
```

<a id="sym-675334"></a>

## FSubdividePoly::ComputeSubdividedMesh::__anondd6fb83c0802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 1066 · function

```
FSubdividePoly::ComputeSubdividedMesh::__anondd6fb83c0802(int32 VertexID)
```

Лямбда AST · строки 1066–1070

```
1065 Захват лямбды — [&SourceWeights, WeightAttr]
1067 Объявляет — float W;
1068 Вызывает WeightAttr->GetValue(VertexID, &W)
1069 Вызывает SourceWeights.Add(SubdividePolyLocal::FSubdFloat(W))
```

<a id="sym-675335"></a>

## FSubdividePoly::ValidateTopology

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Operations/SubdividePoly.cpp, строка 1429 · function

```
FSubdividePoly::ETopologyCheckResult FSubdividePoly::ValidateTopology()
```

AST · строки 1429–1464

```
1431 Если (GroupTopology.Groups.Num() == 0)
1433   Возвращает ETopologyCheckResult::NoGroups
1436 Перебор — for (const FGroupTopology::FGroup& Group : GroupTopology.Groups)
1438   Если (Group.Boundaries.Num() == 0)
1440     Возвращает ETopologyCheckResult::UnboundedPolygroup
1443   Если (Group.Boundaries.Num() > 1)
1445     Возвращает ETopologyCheckResult::MultiBoundaryPolygroup
1448   Перебор — for (const FGroupTopology::FGroupBoundary& Boundary : Group.Boundaries)
1450     Если (Boundary.GroupEdges.Num() < 3)
1452       Возвращает ETopologyCheckResult::DegeneratePolygroup
1463 Возвращает ETopologyCheckResult::Ok
```

<a id="sym-675336"></a>

## FLevelObjectsObserver::~FLevelObjectsObserver

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Scene/LevelObjectsObserver.cpp, строка 13 · function

```
FLevelObjectsObserver::~FLevelObjectsObserver()
```

AST · строки 13–22

```
16 Если (GEditor && GEngine)
18   Вызывает ensure(!OnActorDeletedHandle.IsValid())
19   Вызывает ensure(!OnActorAddedHandle.IsValid())
20   Вызывает ensure(!OnActorListChangedHandle.IsValid())
```

<a id="sym-675337"></a>

## FLevelObjectsObserver::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Scene/LevelObjectsObserver.cpp, строка 25 · function

```
void FLevelObjectsObserver::Initialize(UWorld * WorldIn)
```

AST · строки 25–36

```
27 Записывает в this->World значение WorldIn
29 Вызывает GEditor->RegisterForUndo(this)
31 Записывает в OnActorDeletedHandle значение GEngine->OnLevelActorDeleted().AddLambda([this](AActor* Actor) { HandleActorDeletedEvent(Actor); })
32 Записывает в OnActorAddedHandle значение GEngine->OnLevelActorAdded().AddLambda([this](AActor* Actor) { HandleActorAddedEvent(Actor); })
33 Записывает в OnActorListChangedHandle значение GEngine->OnLevelActorListChanged().AddLambda([this]() { OnUntrackedLevelChange(); })
35 Вызывает OnUntrackedLevelChange()
```

<a id="sym-675338"></a>

## FLevelObjectsObserver::Initialize::__anona8a46ead0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Scene/LevelObjectsObserver.cpp, строка 31 · function

```
FLevelObjectsObserver::Initialize::__anona8a46ead0102(AActor* Actor)
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — [this]
31 Вызывает HandleActorDeletedEvent(Actor)
```

<a id="sym-675339"></a>

## FLevelObjectsObserver::Initialize::__anona8a46ead0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Scene/LevelObjectsObserver.cpp, строка 32 · function

```
FLevelObjectsObserver::Initialize::__anona8a46ead0202(AActor* Actor)
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — [this]
32 Вызывает HandleActorAddedEvent(Actor)
```

<a id="sym-675340"></a>

## FLevelObjectsObserver::Initialize::__anona8a46ead0302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Scene/LevelObjectsObserver.cpp, строка 33 · function

```
FLevelObjectsObserver::Initialize::__anona8a46ead0302()
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — [this]
33 Вызывает OnUntrackedLevelChange()
```

<a id="sym-675341"></a>

## FLevelObjectsObserver::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Scene/LevelObjectsObserver.cpp, строка 39 · function

```
void FLevelObjectsObserver::Shutdown()
```

AST · строки 39–67

```
41 Перебор — for (AActor* Actor : Actors)
43   Вызывает OnActorRemoved.Broadcast(Actor)
45 Вызывает Actors.Reset()
47 Записывает в this->World значение nullptr
49 Вызывает OnActorAdded.Clear()
50 Вызывает OnActorRemoved.Clear()
52 Если (GEditor != nullptr)
54   Вызывает GEditor->UnregisterForUndo(this)
57 Если (GEngine != nullptr)
59   Вызывает GEngine->OnLevelActorDeleted().Remove(OnActorDeletedHandle)
60   Вызывает GEngine->OnLevelActorAdded().Remove(OnActorAddedHandle)
61   Вызывает GEngine->OnLevelActorListChanged().Remove(OnActorListChangedHandle)
64 Вызывает OnActorDeletedHandle.Reset()
65 Вызывает OnActorAddedHandle.Reset()
66 Вызывает OnActorListChangedHandle.Reset()
```

<a id="sym-675342"></a>

## FLevelObjectsObserver::PostUndo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Scene/LevelObjectsObserver.cpp, строка 70 · function

```
void FLevelObjectsObserver::PostUndo(bool bSuccess)
```

Передаёт управление OnUntrackedLevelChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–74

```
73 Вызывает OnUntrackedLevelChange()
```

<a id="sym-675343"></a>

## FLevelObjectsObserver::PostRedo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Scene/LevelObjectsObserver.cpp, строка 75 · function

```
void FLevelObjectsObserver::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает PostUndo(bSuccess)
```

<a id="sym-675344"></a>

## FLevelObjectsObserver::OnUntrackedLevelChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Scene/LevelObjectsObserver.cpp, строка 82 · function

```
void FLevelObjectsObserver::OnUntrackedLevelChange()
```

AST · строки 82–107

```
86 Объявляет — TSet<AActor*> RemainingActors;
87 Вызывает RemainingActors.Append(Actors)
90 Цикл — for ( TActorIterator<AActor> ActorItr(World); ActorItr; ++ActorItr)
92   Объявляет — AActor* Actor = *ActorItr;
93   Если (Actors.Contains(Actor) == false)
95     Вызывает Actors.Add(Actor)
96     Вызывает OnActorAdded.Broadcast(Actor)
98   Вызывает RemainingActors.Remove(Actor)
102 Перебор — for (AActor* Actor : RemainingActors)
104   Вызывает Actors.Remove(Actor)
105   Вызывает OnActorRemoved.Broadcast(Actor)
```

<a id="sym-675345"></a>

## FLevelObjectsObserver::HandleActorAddedEvent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Scene/LevelObjectsObserver.cpp, строка 110 · function

```
void FLevelObjectsObserver::HandleActorAddedEvent(AActor * Actor)
```

AST · строки 110–117

```
112 Если (Actors.Contains(Actor) == false)
114   Вызывает Actors.Add(Actor)
115   Вызывает OnActorAdded.Broadcast(Actor)
```

<a id="sym-675346"></a>

## FLevelObjectsObserver::HandleActorDeletedEvent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Scene/LevelObjectsObserver.cpp, строка 120 · function

```
void FLevelObjectsObserver::HandleActorDeletedEvent(AActor * Actor)
```

AST · строки 120–127

```
122 Если (Actors.Contains(Actor))
124   Вызывает Actors.Remove(Actor)
125   Вызывает OnActorRemoved.Broadcast(Actor)
```

<a id="sym-675347"></a>

## FStaticMeshSelector::IsLockable

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/StaticMeshSelector.cpp, строка 47 · function

```
bool FStaticMeshSelector::IsLockable() const
```

Возвращает результат CVarEnableModelingSelectionStaticMeshLocking.GetValueOnGameThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает CVarEnableModelingSelectionStaticMeshLocking.GetValueOnGameThread()
```

<a id="sym-675348"></a>

## FStaticMeshSelector::IsLocked

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/StaticMeshSelector.cpp, строка 53 · function

```
bool FStaticMeshSelector::IsLocked() const
```

AST · строки 53–63

```
55 Если (CVarEnableModelingSelectionStaticMeshLocking.GetValueOnGameThread())
57   Возвращает WeakStaticMesh != nullptr && (UEGlobal::UnlockedStaticMeshes.Contains(WeakStaticMesh.Get()) == false)
59 Иначе
61   Возвращает (WeakStaticMesh == nullptr)
```

<a id="sym-675349"></a>

## FStaticMeshSelector::SetLockedState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/StaticMeshSelector.cpp, строка 65 · function

```
void FStaticMeshSelector::SetLockedState(bool bLocked)
```

AST · строки 65–86

```
67 Если (UStaticMesh* StaticMesh = WeakStaticMesh.Get())
69   Если (bLocked)
71     Вызывает UEGlobal::UnlockedStaticMeshes.Remove(StaticMesh)
73   Иначе
75     Вызывает UEGlobal::UnlockedStaticMeshes.Add(StaticMesh)
79     Если (IsLocked() == false)
81       Вызывает CopyFromStaticMesh()
82       Вызывает InvalidateOnMeshChange(FDynamicMeshChangeInfo())
```

<a id="sym-675350"></a>

## FStaticMeshSelector::SetAssetUnlockedOnCreation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/StaticMeshSelector.cpp, строка 89 · function

```
void FStaticMeshSelector::SetAssetUnlockedOnCreation(UStaticMesh * StaticMesh)
```

AST · строки 89–95

```
91 Если (StaticMesh != nullptr)
93   Вызывает UEGlobal::UnlockedStaticMeshes.Add(StaticMesh)
```

<a id="sym-675351"></a>

## FStaticMeshSelector::ResetUnlockedStaticMeshAssets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/StaticMeshSelector.cpp, строка 97 · function

```
void FStaticMeshSelector::ResetUnlockedStaticMeshAssets()
```

Передаёт управление UEGlobal::UnlockedStaticMeshes.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает UEGlobal::UnlockedStaticMeshes.Reset()
```

<a id="sym-675352"></a>

## FStaticMeshSelector::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/StaticMeshSelector.cpp, строка 104 · function

```
bool FStaticMeshSelector::Initialize(FGeometryIdentifier SourceGeometryIdentifierIn)
```

AST · строки 104–157

```
107 Если (SourceGeometryIdentifierIn.TargetType != FGeometryIdentifier::ETargetType::PrimitiveComponent || SourceGeometryIdentifierIn.ObjectType != FGeometryIdentifier::EObjectType::StaticMeshComponent)
110   Возвращает false
112 Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(SourceGeometryIdentifierIn.TargetObject);
113 Если (StaticMeshComponent == nullptr)
115   Возвращает false
117 Записывает в WeakStaticMeshComponent значение StaticMeshComponent
119 Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
120 Если (StaticMesh == nullptr)
122   Возвращает false
124 Записывает в WeakStaticMesh значение StaticMesh
128 Записывает в StaticMesh_OnMeshChangedHandle значение StaticMesh->OnMeshChanged.AddLambda([this]() { if (IsLocked() == false) { CopyFromStaticMesh(); InvalidateOnMeshChange(FDynamicMeshChangeInfo()); } })
138 Вызывает LocalTargetMesh.Reset( NewObject<UDynamicMesh>() )
140 Если (IsLocked() == false)
142   Вызывает CopyFromStaticMesh()
145 Вызывает FBaseDynamicMeshSelector::Initialize(SourceGeometryIdentifierIn, LocalTargetMesh.Get(), [this]() { FTransformSRT3d Result = FTransformSRT3d::Identity(); if (const UStaticMeshComponent* StaticMeshComponent = this->WeakStaticMeshComponent.Get()) { Result = StaticMeshComponent->GetComponentTransform(); } return Result; })
156 Возвращает true
```

<a id="sym-675353"></a>

## FStaticMeshSelector::Initialize::__anon6800b6510102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/StaticMeshSelector.cpp, строка 129 · function

```
FStaticMeshSelector::Initialize::__anon6800b6510102()
```

Лямбда AST · строки 129–135

```
128 Захват лямбды — [this]
130 Если (IsLocked() == false)
132   Вызывает CopyFromStaticMesh()
133   Вызывает InvalidateOnMeshChange(FDynamicMeshChangeInfo())
```

<a id="sym-675354"></a>

## FStaticMeshSelector::Initialize::__anon6800b6510202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/StaticMeshSelector.cpp, строка 147 · function

```
FStaticMeshSelector::Initialize::__anon6800b6510202()
```

Лямбда AST · строки 147–154

```
146 Захват лямбды — [this]
148 Объявляет — FTransformSRT3d Result = FTransformSRT3d::Identity();
149 Если (const UStaticMeshComponent* StaticMeshComponent = this->WeakStaticMeshComponent.Get())
151   Записывает в Result значение StaticMeshComponent->GetComponentTransform()
153 Возвращает Result
```

<a id="sym-675355"></a>

## FStaticMeshSelector::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/StaticMeshSelector.cpp, строка 159 · function

```
void FStaticMeshSelector::Shutdown()
```

AST · строки 159–169

```
161 Если (UStaticMesh* StaticMesh = WeakStaticMesh.Get())
163   Вызывает StaticMesh->OnMeshChanged.Remove(StaticMesh_OnMeshChangedHandle)
165 Вызывает StaticMesh_OnMeshChangedHandle.Reset()
167 Вызывает LocalTargetMesh.Reset()
168 Вызывает FBaseDynamicMeshSelector::Shutdown()
```

<a id="sym-675356"></a>

## FStaticMeshSelector::InitializeTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/StaticMeshSelector.cpp, строка 173 · function

```
IGeometrySelectionTransformer * FStaticMeshSelector::InitializeTransformation(const FGeometrySelection & Selection)
```

AST · строки 173–193

```
175 Вызывает check(!ActiveTransformer)
177 Если (Selection.TopologyType == EGeometryTopologyType::Polygroup)
179   Записывает в ActiveTransformer значение MakeShared<FDynamicMeshPolygroupTransformer>()
181 Иначе
183   Записывает в ActiveTransformer значение MakeShared<FBasicDynamicMeshSelectionTransformer>()
185 Записывает в ActiveTransformer->bEnableSelectionTransformDrawing значение true
187 Вызывает ActiveTransformer->Initialize(this)
188 Записывает в ActiveTransformer->OnEndTransformFunc значение [this](IToolsContextTransactionsAPI*) { CommitMeshTransform(); }
192 Возвращает ActiveTransformer.Get()
```

<a id="sym-675357"></a>

## FStaticMeshSelector::InitializeTransformation::__anon6800b6510302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/StaticMeshSelector.cpp, строка 189 · function

```
FStaticMeshSelector::InitializeTransformation::__anon6800b6510302(IToolsContextTransactionsAPI*)
```

Лямбда AST · строки 189–191

```
188 Захват лямбды — [this]
190 Вызывает CommitMeshTransform()
```

<a id="sym-675358"></a>

## FStaticMeshSelector::ShutdownTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/StaticMeshSelector.cpp, строка 195 · function

```
void FStaticMeshSelector::ShutdownTransformation(IGeometrySelectionTransformer * Transformer)
```

Передаёт управление ActiveTransformer.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает ActiveTransformer.Reset()
```

<a id="sym-675359"></a>

## FStaticMeshSelector::UpdateAfterGeometryEdit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/StaticMeshSelector.cpp, строка 201 · function

```
void FStaticMeshSelector::UpdateAfterGeometryEdit(IToolsContextTransactionsAPI * TransactionsAPI,bool bInTransaction,TUniquePtr<FDynamicMeshChange> DynamicMeshChange,FText GeometryEditTransactionString)
```

AST · строки 201–218

```
207 Если (!bInTransaction)
209   Вызывает TransactionsAPI->BeginUndoTransaction(GeometryEditTransactionString)
212 Вызывает CommitMeshTransform()
214 Если (!bInTransaction)
216   Вызывает TransactionsAPI->EndUndoTransaction()
```

<a id="sym-675360"></a>

## FStaticMeshSelector::CopyFromStaticMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/StaticMeshSelector.cpp, строка 221 · function

```
void FStaticMeshSelector::CopyFromStaticMesh()
```

AST · строки 221–254

```
223 Объявляет — int32 UseLODIndex = 0;
224 Объявляет — const FMeshDescription* SourceMesh = nullptr;
225 Объявляет — FVector BuildScale = FVector::OneVector;
226 Если (const UStaticMesh* StaticMesh = WeakStaticMesh.Get())
228   Записывает в SourceMesh значение StaticMesh->GetMeshDescription(UseLODIndex)
229   Если (StaticMesh->IsSourceModelValid(UseLODIndex))
231     Записывает в BuildScale значение StaticMesh->GetSourceModel(UseLODIndex).BuildSettings.BuildScale3D
235 Если (SourceMesh != nullptr)
237   Объявляет — FDynamicMesh3 NewMesh;
238   Объявляет — FMeshDescriptionToDynamicMesh Converter;
239   Вызывает Converter.Convert(SourceMesh, NewMesh, false /*AssetOptions.bRequestTangents*/ )
240   Если (!BuildScale.Equals(FVector::OneVector))
242     Вызывает MeshTransforms::Scale(NewMesh, BuildScale, FVector::ZeroVector, true)
245   Вызывает LocalTargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { EditMesh = MoveTemp(NewMesh); })
250 Иначе
252   Вызывает LocalTargetMesh->ResetToCube()
```

<a id="sym-675361"></a>

## FStaticMeshSelector::CopyFromStaticMesh::__anon6800b6510402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/StaticMeshSelector.cpp, строка 246 · function

```
FStaticMeshSelector::CopyFromStaticMesh::__anon6800b6510402(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — [&]
247 Записывает в EditMesh значение MoveTemp(NewMesh)
```

<a id="sym-675362"></a>

## FStaticMeshSelector::CommitMeshTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/StaticMeshSelector.cpp, строка 257 · function

```
void FStaticMeshSelector::CommitMeshTransform()
```

AST · строки 257–300

```
259 Объявляет — int32 UseLODIndex = 0;
260 Вызывает FlushRenderingCommands()
264 Если (UStaticMesh* StaticMesh = WeakStaticMesh.Get())
267   Вызывает StaticMesh->SetFlags(RF_Transactional)
269   Вызывает StaticMesh->Modify()
271   Объявляет — FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(UseLODIndex);
272   Если (MeshDescription == nullptr)
274     Записывает в MeshDescription значение StaticMesh->CreateMeshDescription(UseLODIndex)
276   Вызывает StaticMesh->ModifyMeshDescription(UseLODIndex)
278   Объявляет — FConversionToMeshDescriptionOptions ConversionOptions;
279   Объявляет — FDynamicMeshToMeshDescription Converter(ConversionOptions);
280   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { Converter.Convert(&ReadMesh, *MeshDescription, false /*bCopyTangents*/ ); })
284   Объявляет — FVector BuildScale = StaticMesh->GetSourceModel(UseLODIndex).BuildSettings.BuildScale3D;
285   Если (!BuildScale.Equals(FVector::OneVector))
287     Объявляет — FVector InvBuildScale;
288     Цикл — for (int32 SubIdx = 0; SubIdx < 3; ++SubIdx)
290       Записывает в InvBuildScale[SubIdx] значение FMath::IsNearlyZero(BuildScale[SubIdx], FMathd::Epsilon) ? 1.0 : 1.0 / BuildScale[SubIdx]
292     Объявляет — FTransform InvScaleTransform = FTransform::Identity;
293     Вызывает InvScaleTransform.SetScale3D(InvBuildScale)
294     Вызывает FStaticMeshOperations::ApplyTransform(*MeshDescription, InvScaleTransform, true)
297   Вызывает StaticMesh->CommitMeshDescription(UseLODIndex)
298   Вызывает StaticMesh->PostEditChange()
```

<a id="sym-675363"></a>

## FStaticMeshSelector::CommitMeshTransform::__anon6800b6510502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/StaticMeshSelector.cpp, строка 281 · function

```
FStaticMeshSelector::CommitMeshTransform::__anon6800b6510502(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 281–283

```
280 Захват лямбды — [&]
282 Вызывает Converter.Convert(&ReadMesh, *MeshDescription, false /*bCopyTangents*/ )
```

<a id="sym-675364"></a>

## FStaticMeshComponentSelectorFactory::CanBuildForTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/StaticMeshSelector.cpp, строка 305 · function

```
bool FStaticMeshComponentSelectorFactory::CanBuildForTarget(FGeometryIdentifier TargetIdentifier) const
```

AST · строки 305–337

```
307 Если (TargetIdentifier.TargetType == FGeometryIdentifier::ETargetType::PrimitiveComponent)
309   Объявляет — UStaticMeshComponent* Component = TargetIdentifier.GetAsComponentType<UStaticMeshComponent>();
310   Если (Component != nullptr )
314     Если (Cast<UInstancedStaticMeshComponent>(Component))
316       Возвращает false
320     Объявляет — UStaticMesh* StaticMesh = Component->GetStaticMesh();
321     Если (StaticMesh == nullptr || StaticMesh->GetPathName().StartsWith(TEXT("/Engine/")))
324       Возвращает false
328     Если (StaticMesh->GetOutermost()->bIsCookedForEditor)
330       Возвращает false
333     Возвращает true
336 Возвращает false
```

<a id="sym-675365"></a>

## FStaticMeshComponentSelectorFactory::BuildForTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/StaticMeshSelector.cpp, строка 339 · function

```
TUniquePtr<IGeometrySelector> FStaticMeshComponentSelectorFactory::BuildForTarget(FGeometryIdentifier TargetIdentifier) const
```

AST · строки 339–347

```
341 Объявляет — UStaticMeshComponent* Component = TargetIdentifier.GetAsComponentType<UStaticMeshComponent>();
342 Вызывает check(Component != nullptr)
344 Объявляет — TUniquePtr<FStaticMeshSelector> Selector = MakeUnique<FStaticMeshSelector>();
345 Объявляет — bool bInitialized = Selector->Initialize(TargetIdentifier);
346 Возвращает (bInitialized) ? MoveTemp(Selector) : TUniquePtr<IGeometrySelector>()
```

<a id="sym-675366"></a>

## FVolumeSelector::IsLockable

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/VolumeSelector.cpp, строка 45 · function

```
bool FVolumeSelector::IsLockable() const
```

Возвращает результат CVarEnableModelingSelectionVolumeLocking.GetValueOnGameThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает CVarEnableModelingSelectionVolumeLocking.GetValueOnGameThread()
```

<a id="sym-675367"></a>

## FVolumeSelector::IsLocked

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/VolumeSelector.cpp, строка 51 · function

```
bool FVolumeSelector::IsLocked() const
```

AST · строки 51–61

```
53 Если (CVarEnableModelingSelectionVolumeLocking.GetValueOnGameThread())
55   Возвращает BrushComponent != nullptr && (UEGlobal::UnlockedBrushComponents.Contains(BrushComponent) == false)
57 Иначе
59   Возвращает (BrushComponent == nullptr)
```

<a id="sym-675368"></a>

## FVolumeSelector::SetLockedState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/VolumeSelector.cpp, строка 64 · function

```
void FVolumeSelector::SetLockedState(bool bLocked)
```

AST · строки 64–81

```
66 Если (BrushComponent != nullptr)
68   Если (bLocked)
70     Вызывает UEGlobal::UnlockedBrushComponents.Remove(BrushComponent)
72   Иначе
74     Вызывает UEGlobal::UnlockedBrushComponents.Add(BrushComponent)
75     Если (IsLocked() == false)
77       Вызывает UpdateDynamicMeshFromVolume()
```

<a id="sym-675369"></a>

## FVolumeSelector::SetComponentUnlockedOnCreation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/VolumeSelector.cpp, строка 83 · function

```
void FVolumeSelector::SetComponentUnlockedOnCreation(UBrushComponent * BrushComponent)
```

AST · строки 83–89

```
85 Если (BrushComponent != nullptr)
87   Вызывает UEGlobal::UnlockedBrushComponents.Add(BrushComponent)
```

<a id="sym-675370"></a>

## FVolumeSelector::ResetUnlockedBrushComponents

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/VolumeSelector.cpp, строка 91 · function

```
void FVolumeSelector::ResetUnlockedBrushComponents()
```

Передаёт управление UEGlobal::UnlockedBrushComponents.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает UEGlobal::UnlockedBrushComponents.Reset()
```

<a id="sym-675371"></a>

## FVolumeSelector::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/VolumeSelector.cpp, строка 97 · function

```
bool FVolumeSelector::Initialize(FGeometryIdentifier SourceGeometryIdentifierIn)
```

AST · строки 97–132

```
100 Если (SourceGeometryIdentifierIn.TargetType != FGeometryIdentifier::ETargetType::PrimitiveComponent || SourceGeometryIdentifierIn.ObjectType != FGeometryIdentifier::EObjectType::BrushComponent)
103   Возвращает false
105 Записывает в BrushComponent значение Cast<UBrushComponent>(SourceGeometryIdentifierIn.TargetObject)
106 Если (BrushComponent == nullptr)
108   Возвращает false
110 Записывает в ParentVolume значение Cast<AVolume>(BrushComponent->GetOwner())
111 Если (ParentVolume == nullptr)
113   Возвращает false
116 Вызывает LocalTargetMesh.Reset( NewObject<UDynamicMesh>() )
117 Вызывает UpdateDynamicMeshFromVolume()
119 Вызывает FBaseDynamicMeshSelector::Initialize(SourceGeometryIdentifierIn, LocalTargetMesh.Get(), [this]() { return IsValid(this->BrushComponent) ? (UE::Geometry::FTransformSRT3d)this->BrushComponent->GetComponentTransform() : FTransformSRT3d::Identity(); })
126 Если (GEditor != nullptr)
128   Вызывает GEditor->RegisterForUndo(this)
131 Возвращает true
```

<a id="sym-675372"></a>

## FVolumeSelector::Initialize::__anon897d80140102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/VolumeSelector.cpp, строка 120 · function

```
FVolumeSelector::Initialize::__anon897d80140102()
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — [this]
120 Возвращает IsValid(this->BrushComponent) ? (UE::Geometry::FTransformSRT3d)this->BrushComponent->GetComponentTransform() : FTransformSRT3d::Identity()
```

<a id="sym-675373"></a>

## FVolumeSelector::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/VolumeSelector.cpp, строка 135 · function

```
void FVolumeSelector::Shutdown()
```

AST · строки 135–144

```
137 Вызывает LocalTargetMesh.Reset()
138 Вызывает FBaseDynamicMeshSelector::Shutdown()
140 Если (GEditor != nullptr)
142   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-675374"></a>

## FVolumeSelector::PostUndo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/VolumeSelector.cpp, строка 147 · function

```
void FVolumeSelector::PostUndo(bool bSuccess)
```

AST · строки 147–154

```
150 Если (IsLocked() == false)
152   Вызывает UpdateDynamicMeshFromVolume()
```

<a id="sym-675375"></a>

## FVolumeSelector::PostRedo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/VolumeSelector.cpp, строка 155 · function

```
void FVolumeSelector::PostRedo(bool bSuccess)
```

AST · строки 155–162

```
158 Если (IsLocked() == false)
160   Вызывает UpdateDynamicMeshFromVolume()
```

<a id="sym-675376"></a>

## FVolumeSelector::UpdateDynamicMeshFromVolume

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/VolumeSelector.cpp, строка 165 · function

```
void FVolumeSelector::UpdateDynamicMeshFromVolume()
```

AST · строки 165–172

```
167 Вызывает LocalTargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { UE::Conversion::FVolumeToMeshOptions ConvertOptions; UE::Conversion::BrushComponentToDynamicMesh(BrushComponent, EditMesh, ConvertOptions); })
```

<a id="sym-675377"></a>

## FVolumeSelector::UpdateDynamicMeshFromVolume::__anon897d80140202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/VolumeSelector.cpp, строка 168 · function

```
FVolumeSelector::UpdateDynamicMeshFromVolume::__anon897d80140202(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 168–171

```
167 Захват лямбды — [&]
169 Объявляет — UE::Conversion::FVolumeToMeshOptions ConvertOptions;
170 Вызывает UE::Conversion::BrushComponentToDynamicMesh(BrushComponent, EditMesh, ConvertOptions)
```

<a id="sym-675378"></a>

## FVolumeSelector::InitializeTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/VolumeSelector.cpp, строка 175 · function

```
IGeometrySelectionTransformer * FVolumeSelector::InitializeTransformation(const FGeometrySelection & Selection)
```

AST · строки 175–195

```
177 Вызывает check(!ActiveTransformer)
179 Если (Selection.TopologyType == EGeometryTopologyType::Polygroup)
181   Записывает в ActiveTransformer значение MakeShared<FDynamicMeshPolygroupTransformer>()
183 Иначе
185   Записывает в ActiveTransformer значение MakeShared<FBasicDynamicMeshSelectionTransformer>()
187 Записывает в ActiveTransformer->bEnableSelectionTransformDrawing значение true
189 Вызывает ActiveTransformer->Initialize(this)
190 Записывает в ActiveTransformer->OnEndTransformFunc значение [this](IToolsContextTransactionsAPI*) { CommitMeshTransform(); }
194 Возвращает ActiveTransformer.Get()
```

<a id="sym-675379"></a>

## FVolumeSelector::InitializeTransformation::__anon897d80140302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/VolumeSelector.cpp, строка 191 · function

```
FVolumeSelector::InitializeTransformation::__anon897d80140302(IToolsContextTransactionsAPI*)
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — [this]
192 Вызывает CommitMeshTransform()
```

<a id="sym-675380"></a>

## FVolumeSelector::ShutdownTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/VolumeSelector.cpp, строка 197 · function

```
void FVolumeSelector::ShutdownTransformation(IGeometrySelectionTransformer * Transformer)
```

Передаёт управление ActiveTransformer.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает ActiveTransformer.Reset()
```

<a id="sym-675381"></a>

## FVolumeSelector::UpdateAfterGeometryEdit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/VolumeSelector.cpp, строка 204 · function

```
void FVolumeSelector::UpdateAfterGeometryEdit(IToolsContextTransactionsAPI * TransactionsAPI,bool bInTransaction,TUniquePtr<FDynamicMeshChange> DynamicMeshChange,FText GeometryEditTransactionString)
```

AST · строки 204–221

```
210 Если (!bInTransaction)
212   Вызывает TransactionsAPI->BeginUndoTransaction(GeometryEditTransactionString)
215 Вызывает CommitMeshTransform()
217 Если (!bInTransaction)
219   Вызывает TransactionsAPI->EndUndoTransaction()
```

<a id="sym-675382"></a>

## FVolumeSelector::CommitMeshTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/VolumeSelector.cpp, строка 226 · function

```
void FVolumeSelector::CommitMeshTransform()
```

AST · строки 226–247

```
228 Объявляет — FTransform SetTransform = ParentVolume->GetActorTransform();
230 Вызывает ParentVolume->Modify(true)
231 Вызывает BrushComponent->Modify()
233 Объявляет — UE::Conversion::FMeshToVolumeOptions ConvertOptions;
234 Объявляет — FDynamicMesh3 TmpMesh;
235 Вызывает TargetMesh->ProcessMesh([&](const UE::Geometry::FDynamicMesh3& SourceMesh) { TmpMesh = SourceMesh; })
243 Вызывает UE::Conversion::DynamicMeshToVolume(TmpMesh, ParentVolume, ConvertOptions)
244 Вызывает ParentVolume->SetActorTransform(SetTransform)
246 Вызывает ParentVolume->PostEditChange()
```

<a id="sym-675383"></a>

## FVolumeSelector::CommitMeshTransform::__anon897d80140402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/VolumeSelector.cpp, строка 236 · function

```
FVolumeSelector::CommitMeshTransform::__anon897d80140402(const UE::Geometry::FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — [&]
237 Записывает в TmpMesh значение SourceMesh
```

<a id="sym-675384"></a>

## FBrushComponentSelectorFactory::CanBuildForTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/VolumeSelector.cpp, строка 252 · function

```
bool FBrushComponentSelectorFactory::CanBuildForTarget(FGeometryIdentifier TargetIdentifier) const
```

AST · строки 252–263

```
254 Если (TargetIdentifier.TargetType == FGeometryIdentifier::ETargetType::PrimitiveComponent)
256   Объявляет — UBrushComponent* Component = TargetIdentifier.GetAsComponentType<UBrushComponent>();
257   Если (Component && Cast<AVolume>(Component->GetOwner()) != nullptr)
259     Возвращает true
262 Возвращает false
```

<a id="sym-675385"></a>

## FBrushComponentSelectorFactory::BuildForTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/Selection/VolumeSelector.cpp, строка 265 · function

```
TUniquePtr<IGeometrySelector> FBrushComponentSelectorFactory::BuildForTarget(FGeometryIdentifier TargetIdentifier) const
```

AST · строки 265–273

```
267 Объявляет — UBrushComponent* Component = TargetIdentifier.GetAsComponentType<UBrushComponent>();
268 Вызывает check(Component != nullptr)
270 Объявляет — TUniquePtr<FVolumeSelector> Selector = MakeUnique<FVolumeSelector>();
271 Объявляет — bool bInitialized = Selector->Initialize(TargetIdentifier);
272 Возвращает (bInitialized) ? MoveTemp(Selector) : TUniquePtr<IGeometrySelector>()
```

<a id="sym-675386"></a>

## UDynamicMeshComponentToolTarget::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 28 · function

```
bool UDynamicMeshComponentToolTarget::IsValid() const
```

AST · строки 28–46

```
30 Если (!UPrimitiveComponentToolTarget::IsValid())
32   Возвращает false
34 Объявляет — UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(Component);
35 Если (DynamicMeshComponent == nullptr)
37   Возвращает false
39 Объявляет — UDynamicMesh* DynamicMesh = DynamicMeshComponent->GetDynamicMesh();
40 Если (DynamicMesh == nullptr)
42   Возвращает false
45 Возвращает true
```

<a id="sym-675387"></a>

## UDynamicMeshComponentToolTarget::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 49 · function

```
int32 UDynamicMeshComponentToolTarget::GetNumMaterials() const
```

AST · строки 49–52

```
51 Возвращает ensure(IsValid()) ? Component->GetNumMaterials() : 0
```

<a id="sym-675388"></a>

## UDynamicMeshComponentToolTarget::GetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 54 · function

```
UMaterialInterface * UDynamicMeshComponentToolTarget::GetMaterial(int32 MaterialIndex) const
```

AST · строки 54–57

```
56 Возвращает ensure(IsValid()) ? Component->GetMaterial(MaterialIndex) : nullptr
```

<a id="sym-675389"></a>

## UDynamicMeshComponentToolTarget::GetMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 59 · function

```
void UDynamicMeshComponentToolTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bPreferAssetMaterials) const
```

AST · строки 59–69

```
61 Если (!ensure(IsValid()))
61   Завершает вызов без значения
63 Объявляет — int32 NumMaterials = Component->GetNumMaterials();
64 Вызывает MaterialSetOut.Materials.SetNum(NumMaterials)
65 Цикл — for (int32 k = 0; k < NumMaterials; ++k)
67   Записывает в MaterialSetOut.Materials[k] значение Component->GetMaterial(k)
```

<a id="sym-675390"></a>

## UDynamicMeshComponentToolTarget::CommitMaterialSetUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 71 · function

```
bool UDynamicMeshComponentToolTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

AST · строки 71–98

```
73 Если (!ensure(IsValid()))
73   Возвращает false
76 Объявляет — TArray<UMaterialInterface*> FilteredMaterials = MaterialSet.Materials;
77 Цикл — for (int32 k = 0; k < FilteredMaterials.Num(); ++k)
79   Объявляет — FString AssetPath = FilteredMaterials[k]->GetPathName();
80   Если (AssetPath.StartsWith(TEXT("/MeshModelingToolsetExp/")))
82     Записывает в FilteredMaterials[k] значение UMaterial::GetDefaultMaterial(MD_Surface)
86 Объявляет — UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(Component);
88 Объявляет — int32 NumMaterialsNeeded = Component->GetNumMaterials();
89 Объявляет — int32 NumMaterialsGiven = FilteredMaterials.Num();
91 Вызывает DynamicMeshComponent->Modify()
92 Цикл — for (int32 k = 0; k < NumMaterialsGiven; ++k)
94   Вызывает DynamicMeshComponent->SetMaterial(k, FilteredMaterials[k])
97 Возвращает true
```

<a id="sym-675391"></a>

## UDynamicMeshComponentToolTarget::GetMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 101 · function

```
const FMeshDescription * UDynamicMeshComponentToolTarget::GetMeshDescription(const FGetMeshParameters & GetMeshParams)
```

AST · строки 101–125

```
103 Если (ensure(IsValid()))
105   Вызывает ensure(GetMeshParams.bHaveRequestLOD == false)
107   Если (bHaveMeshDescription)
109     Возвращает ConvertedMeshDescription.Get()
112   Объявляет — UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(Component);
114   Записывает в ConvertedMeshDescription значение MakeUnique<FMeshDescription>()
115   Объявляет — FStaticMeshAttributes Attributes(*ConvertedMeshDescription);
116   Вызывает Attributes.Register()
118   Объявляет — FDynamicMeshToMeshDescription Converter;
119   Вызывает Converter.Convert(DynamicMeshComponent->GetMesh(), *ConvertedMeshDescription, true)
121   Записывает в bHaveMeshDescription значение true
122   Возвращает ConvertedMeshDescription.Get()
124 Возвращает nullptr
```

<a id="sym-675392"></a>

## UDynamicMeshComponentToolTarget::GetEmptyMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 127 · function

```
FMeshDescription UDynamicMeshComponentToolTarget::GetEmptyMeshDescription()
```

AST · строки 127–136

```
132 Объявляет — FMeshDescription EmptyMeshDescription;
133 Объявляет — FStaticMeshAttributes Attributes(EmptyMeshDescription);
134 Вызывает Attributes.Register()
135 Возвращает EmptyMeshDescription
```

<a id="sym-675393"></a>

## UDynamicMeshComponentToolTarget::CommitMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 138 · function

```
void UDynamicMeshComponentToolTarget::CommitMeshDescription(const FCommitter & Committer,const FCommitMeshParameters & CommitMeshParams)
```

AST · строки 138–162

```
140 Если (ensure(IsValid()) == false)
140   Завершает вызов без значения
142 Вызывает ensure(CommitMeshParams.bHaveTargetLOD == false)
144 Объявляет — UDynamicMesh* DynamicMesh = GetDynamicMeshContainer();
145 Объявляет — TUniquePtr<FDynamicMesh3> CurrentMesh = DynamicMesh->ExtractMesh();
146 Объявляет — TSharedPtr<FDynamicMesh3> CurrentMeshShared(CurrentMesh.Release());
148 Объявляет — FMeshDescription EditingMeshDescription(*GetMeshDescription());
149 Объявляет — FCommitterParams CommitterParams;
150 Записывает в CommitterParams.MeshDescriptionOut значение &EditingMeshDescription
151 Вызывает Committer(CommitterParams)
152 Объявляет — FMeshDescriptionToDynamicMesh Converter;
153 Объявляет — TSharedPtr<FDynamicMesh3> NewMeshShared = MakeShared<FDynamicMesh3>();
154 Вызывает NewMeshShared->EnableAttributes()
155 Вызывает Converter.Convert(CommitterParams.MeshDescriptionOut, *NewMeshShared, true)
157 Вызывает DynamicMesh->EditMesh([&](FDynamicMesh3& EditMesh) { EditMesh = *NewMeshShared; })
159 Объявляет — TUniquePtr<FMeshReplacementChange> ReplaceChange = MakeUnique<FMeshReplacementChange>(CurrentMeshShared, NewMeshShared);
161 Вызывает CommitDynamicMeshChange(MoveTemp(ReplaceChange), DynamicMeshComponentToolTargetLocals::CommitMeshTransactionName)
```

<a id="sym-675394"></a>

## UDynamicMeshComponentToolTarget::CommitMeshDescription::__anonf48f27b70102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 157 · function

```
UDynamicMeshComponentToolTarget::CommitMeshDescription::__anonf48f27b70102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — [&]
157 Записывает в EditMesh значение *NewMeshShared
```

<a id="sym-675395"></a>

## UDynamicMeshComponentToolTarget::GetDynamicMeshContainer

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 165 · function

```
UDynamicMesh * UDynamicMeshComponentToolTarget::GetDynamicMeshContainer()
```

AST · строки 165–174

```
167 Объявляет — UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(Component);
168 Если (DynamicMeshComponent == nullptr)
170   Возвращает nullptr
173 Возвращает DynamicMeshComponent->GetDynamicMesh()
```

<a id="sym-675396"></a>

## UDynamicMeshComponentToolTarget::HasDynamicMeshComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 176 · function

```
bool UDynamicMeshComponentToolTarget::HasDynamicMeshComponent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 176–179

```
178 Возвращает true
```

<a id="sym-675397"></a>

## UDynamicMeshComponentToolTarget::GetDynamicMeshComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 181 · function

```
UDynamicMeshComponent * UDynamicMeshComponentToolTarget::GetDynamicMeshComponent()
```

AST · строки 181–184

```
183 Возвращает Cast<UDynamicMeshComponent>(Component)
```

<a id="sym-675398"></a>

## UDynamicMeshComponentToolTarget::CommitDynamicMeshChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 188 · function

```
void UDynamicMeshComponentToolTarget::CommitDynamicMeshChange(TUniquePtr<FToolCommandChange> Change,const FText & ChangeMessage)
```

AST · строки 188–207

```
190 Объявляет — UDynamicMesh* DynamicMesh = GetDynamicMeshContainer();
191 Если (DynamicMesh == nullptr)
193   Завершает вызов без значения
196 Объявляет — FScopedTransaction Transaction(ChangeMessage);
197 Вызывает check(GUndo != nullptr)
198 Вызывает DynamicMesh->Modify()
199 Вызывает GUndo->StoreUndo(DynamicMesh, MoveTemp(Change))
202 Если (bHaveMeshDescription)
204   Записывает в ConvertedMeshDescription значение nullptr
205   Записывает в bHaveMeshDescription значение false
```

<a id="sym-675399"></a>

## UDynamicMeshComponentToolTarget::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 209 · function

```
FDynamicMesh3 UDynamicMeshComponentToolTarget::GetDynamicMesh()
```

AST · строки 209–220

```
211 Объявляет — UDynamicMesh* DynamicMesh = GetDynamicMeshContainer();
212 Объявляет — FDynamicMesh3 Mesh;
213 Если (DynamicMesh == nullptr)
215   Возвращает Mesh
218 Вызывает DynamicMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { Mesh = ReadMesh; })
219 Возвращает Mesh
```

<a id="sym-675400"></a>

## UDynamicMeshComponentToolTarget::GetDynamicMesh::__anonf48f27b70202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 218 · function

```
UDynamicMeshComponentToolTarget::GetDynamicMesh::__anonf48f27b70202(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 218–218

```
218 Захват лямбды — [&]
218 Записывает в Mesh значение ReadMesh
```

<a id="sym-675401"></a>

## UDynamicMeshComponentToolTarget::CommitDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 222 · function

```
void UDynamicMeshComponentToolTarget::CommitDynamicMesh(const FDynamicMesh3 & UpdatedMesh,const FDynamicMeshCommitInfo & CommitInfo)
```

Передаёт управление UE::ToolTarget::Internal::CommitDynamicMeshViaIPersistentDynamicMeshSource с аргументами  *this, UpdatedMesh, CommitInfo.bTopologyChanged. Сам вызов записан как отдельная инструкция.

AST · строки 222–226

```
224 Вызывает UE::ToolTarget::Internal::CommitDynamicMeshViaIPersistentDynamicMeshSource( *this, UpdatedMesh, CommitInfo.bTopologyChanged)
```

<a id="sym-675402"></a>

## UDynamicMeshComponentToolTarget::GetBodySetup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 228 · function

```
UBodySetup * UDynamicMeshComponentToolTarget::GetBodySetup() const
```

AST · строки 228–231

```
230 Возвращает IsValid() ? Cast<UDynamicMeshComponent>(Component)->GetBodySetup() : nullptr
```

<a id="sym-675403"></a>

## UDynamicMeshComponentToolTarget::GetComplexCollisionProvider

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 234 · function

```
IInterface_CollisionDataProvider * UDynamicMeshComponentToolTarget::GetComplexCollisionProvider() const
```

AST · строки 234–237

```
236 Возвращает IsValid() ? Cast<UDynamicMeshComponent>(Component) : nullptr
```

<a id="sym-675404"></a>

## UDynamicMeshComponentToolTarget::GetSkeleton

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 239 · function

```
FReferenceSkeleton UDynamicMeshComponentToolTarget::GetSkeleton() const
```

AST · строки 239–271

```
241 Если (!IsValid())
243   Возвращает FReferenceSkeleton()
246 Объявляет — const FDynamicMesh3& EditingMesh = *(Cast<UDynamicMeshComponent>(Component)->GetMesh());
248 Объявляет — FReferenceSkeleton RefSkeleton;
251 Объявляет — FReferenceSkeletonModifier RefSkeletonModifier(RefSkeleton, nullptr);
253 Объявляет — using namespace UE::Geometry;
254 Объявляет — const FDynamicMeshBoneNameAttribute* BoneNameAttrib = EditingMesh.Attributes()->GetBoneNames();
255 Объявляет — const FDynamicMeshBoneParentIndexAttribute* BoneParentIndexAttrib = EditingMesh.Attributes()->GetBoneParentIndices();
256 Объявляет — const FDynamicMeshBonePoseAttribute* BonePoses = EditingMesh.Attributes()->GetBonePoses();
257 Объявляет — const int32 NumBones = EditingMesh.Attributes()->GetNumBones();
259 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
261   Объявляет — const int32 ParentBoneIndex = BoneParentIndexAttrib->GetValue(BoneIndex);
262   Объявляет — FName BoneName = BoneNameAttrib->GetValue(BoneIndex);
263   Объявляет — FMeshBoneInfo BoneInfo(BoneName, BoneName.ToString(), ParentBoneIndex);
265   Объявляет — FTransform Transform = BonePoses->GetValue(BoneIndex);
266   Вызывает RefSkeletonModifier.Add(BoneInfo, Transform)
270 Возвращает RefSkeleton
```

<a id="sym-675405"></a>

## UDynamicMeshComponentToolTarget::SetupSkeletonModifier

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 273 · function

```
void UDynamicMeshComponentToolTarget::SetupSkeletonModifier(USkeletonModifier * InModifier)
```

AST · строки 273–276

```
275 Вызывает InModifier->SetDynamicMesh(GetDynamicMeshContainer())
```

<a id="sym-675406"></a>

## UDynamicMeshComponentToolTarget::CommitSkeletonModifier

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 278 · function

```
void UDynamicMeshComponentToolTarget::CommitSkeletonModifier(USkeletonModifier * InModifier)
```

Передаёт управление InModifier->CommitSkeletonToDynamicMesh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает InModifier->CommitSkeletonToDynamicMesh()
```

<a id="sym-675407"></a>

## UDynamicMeshComponentToolTargetFactory::CanBuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 286 · function

```
bool UDynamicMeshComponentToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements) const
```

AST · строки 286–296

```
288 Объявляет — UDynamicMeshComponent* Component = Cast<UDynamicMeshComponent>(SourceObject);
289 Возвращает Component && IsValidChecked(Component) && !Component->IsUnreachable() && Component->IsValidLowLevel() && Component->GetDynamicMesh() && Component->IsEditable() && Requirements.AreSatisfiedBy(UDynamicMeshComponentToolTarget::StaticClass())
```

<a id="sym-675408"></a>

## UDynamicMeshComponentToolTargetFactory::BuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/DynamicMeshComponentToolTarget.cpp, строка 298 · function

```
UToolTarget * UDynamicMeshComponentToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements)
```

AST · строки 298–305

```
300 Объявляет — UDynamicMeshComponentToolTarget* Target = NewObject<UDynamicMeshComponentToolTarget>();
301 Вызывает Target->InitializeComponent(Cast<UDynamicMeshComponent>(SourceObject))
302 Вызывает checkSlow(Target->Component.IsValid() && Requirements.AreSatisfiedBy(Target))
304 Возвращает Target
```

<a id="sym-675409"></a>

## SkeletalMeshComponentToolTargetLocals::DisplayCriticalWarningMessage

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 25 · function

```
void SkeletalMeshComponentToolTargetLocals::DisplayCriticalWarningMessage(const FText & InMessage)
```

AST · строки 25–32

```
27 Объявляет — FNotificationInfo Info(InMessage);
28 Записывает в Info.ExpireDuration значение 5.0f
29 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
31 Вызывает UE_LOGF(LogGeometry, Warning, "%ls", *InMessage.ToString())
```

<a id="sym-675410"></a>

## USkeletalMeshComponentReadOnlyToolTarget::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 41 · function

```
bool USkeletalMeshComponentReadOnlyToolTarget::IsValid() const
```

AST · строки 41–55

```
43 Если (!UPrimitiveComponentToolTarget::IsValid())
45   Возвращает false
47 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Component);
48 Если (SkeletalMeshComponent == nullptr)
50   Возвращает false
52 Объявляет — const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
54 Возвращает SkeletalMesh != nullptr
```

<a id="sym-675411"></a>

## USkeletalMeshComponentReadOnlyToolTarget::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 57 · function

```
int32 USkeletalMeshComponentReadOnlyToolTarget::GetNumMaterials() const
```

AST · строки 57–60

```
59 Возвращает ensure(IsValid()) ? Component->GetNumMaterials() : 0
```

<a id="sym-675412"></a>

## USkeletalMeshComponentReadOnlyToolTarget::GetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 62 · function

```
UMaterialInterface * USkeletalMeshComponentReadOnlyToolTarget::GetMaterial(int32 MaterialIndex) const
```

AST · строки 62–65

```
64 Возвращает ensure(IsValid()) ? Component->GetMaterial(MaterialIndex) : nullptr
```

<a id="sym-675413"></a>

## USkeletalMeshComponentReadOnlyToolTarget::GetMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 67 · function

```
void USkeletalMeshComponentReadOnlyToolTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bPreferAssetMaterials) const
```

AST · строки 67–85

```
69 Если (!ensure(IsValid()))
69   Завершает вызов без значения
71 Если (bPreferAssetMaterials)
73   Объявляет — const USkeletalMesh* SkeletalMesh = Cast<USkeletalMeshComponent>(Component)->GetSkeletalMeshAsset();
74   Вызывает USkeletalMeshToolTarget::GetMaterialSet(SkeletalMesh, MaterialSetOut, bPreferAssetMaterials)
76 Иначе
78   Объявляет — int32 NumMaterials = Component->GetNumMaterials();
79   Вызывает MaterialSetOut.Materials.SetNum(NumMaterials)
80   Цикл — for (int32 k = 0; k < NumMaterials; ++k)
82     Записывает в MaterialSetOut.Materials[k] значение Component->GetMaterial(k)
```

<a id="sym-675414"></a>

## USkeletalMeshComponentReadOnlyToolTarget::CommitMaterialSetUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 87 · function

```
bool USkeletalMeshComponentReadOnlyToolTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

AST · строки 87–121

```
89 Если (!ensure(IsValid()))
89   Возвращает false
91 Если (bApplyToAsset)
93   Объявляет — USkeletalMesh* SkeletalMesh = Cast<USkeletalMeshComponent>(Component)->GetSkeletalMeshAsset();
96   Объявляет — TUniquePtr<FComponentReregisterContext> ComponentReregisterContext = MakeUnique<FComponentReregisterContext>(Component.Get());
98   Возвращает USkeletalMeshToolTarget::CommitMaterialSetUpdate(SkeletalMesh, MaterialSet, bApplyToAsset)
100 Иначе
102   Объявляет — const int32 NumMaterialsNeeded = Component->GetNumMaterials();
103   Объявляет — const int32 NumMaterialsGiven = MaterialSet.Materials.Num();
109   Вызывает ensure(NumMaterialsNeeded == NumMaterialsGiven)
111   Вызывает check(NumMaterialsGiven > 0)
113   Цикл — for (int32 i = 0; i < NumMaterialsNeeded; ++i)
115     Объявляет — const int32 MaterialToUseIndex = FMath::Min(i, NumMaterialsGiven - 1);
116     Вызывает Component->SetMaterial(i, MaterialSet.Materials[MaterialToUseIndex])
120 Возвращает true
```

<a id="sym-675415"></a>

## USkeletalMeshComponentReadOnlyToolTarget::GetMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 123 · function

```
const FMeshDescription * USkeletalMeshComponentReadOnlyToolTarget::GetMeshDescription(const FGetMeshParameters & GetMeshParams)
```

AST · строки 123–135

```
125 Если (ensure(IsValid()))
127   Объявляет — const USkeletalMesh* SkeletalMesh = GetSkeletalMesh();
128   Объявляет — EMeshLODIdentifier UseLOD = GetMeshParams.bHaveRequestLOD ? GetMeshParams.RequestLOD : EditingLOD;
129   Объявляет — const int32 LODIndex = USkeletalMeshReadOnlyToolTarget::GetValidEditingLOD(SkeletalMesh, UseLOD);
131   Возвращает SkeletalMesh->GetMeshDescription(LODIndex)
134 Возвращает nullptr
```

<a id="sym-675416"></a>

## USkeletalMeshComponentReadOnlyToolTarget::GetEmptyMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 137 · function

```
FMeshDescription USkeletalMeshComponentReadOnlyToolTarget::GetEmptyMeshDescription()
```

AST · строки 137–144

```
139 Объявляет — FMeshDescription EmptyMeshDescription;
140 Объявляет — FSkeletalMeshAttributes MeshAttributes(EmptyMeshDescription);
141 Вызывает MeshAttributes.Register()
143 Возвращает EmptyMeshDescription
```

<a id="sym-675417"></a>

## USkeletalMeshComponentReadOnlyToolTarget::GetAvailableLODs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 146 · function

```
TArray<EMeshLODIdentifier> USkeletalMeshComponentReadOnlyToolTarget::GetAvailableLODs(bool bSkipAutoGenerated) const
```

AST · строки 146–149

```
148 Возвращает USkeletalMeshReadOnlyToolTarget::GetAvailableLODs(GetSkeletalMesh(), bSkipAutoGenerated)
```

<a id="sym-675418"></a>

## USkeletalMeshComponentReadOnlyToolTarget::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 151 · function

```
FDynamicMesh3 USkeletalMeshComponentReadOnlyToolTarget::GetDynamicMesh()
```

Возвращает результат GetDynamicMeshViaMeshDescription с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает GetDynamicMeshViaMeshDescription(*this)
```

<a id="sym-675419"></a>

## USkeletalMeshComponentReadOnlyToolTarget::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 156 · function

```
FDynamicMesh3 USkeletalMeshComponentReadOnlyToolTarget::GetDynamicMesh(const FGetMeshParameters & InGetMeshParams)
```

Возвращает результат GetDynamicMeshViaMeshDescription с аргументами *this, InGetMeshParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает GetDynamicMeshViaMeshDescription(*this, InGetMeshParams)
```

<a id="sym-675420"></a>

## USkeletalMeshComponentReadOnlyToolTarget::GetSkeletalMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 162 · function

```
USkeletalMesh * USkeletalMeshComponentReadOnlyToolTarget::GetSkeletalMesh() const
```

AST · строки 162–165

```
164 Возвращает IsValid() ? Cast<USkeletalMeshComponent>(Component)->GetSkeletalMeshAsset() : nullptr
```

<a id="sym-675421"></a>

## USkeletalMeshComponentReadOnlyToolTarget::GetSkeleton

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 167 · function

```
FReferenceSkeleton USkeletalMeshComponentReadOnlyToolTarget::GetSkeleton() const
```

AST · строки 167–170

```
169 Возвращает IsValid() ? GetSkeletalMesh()->GetRefSkeleton() : FReferenceSkeleton()
```

<a id="sym-675422"></a>

## USkeletalMeshComponentToolTarget::CommitMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 178 · function

```
void USkeletalMeshComponentToolTarget::CommitMeshDescription(const FCommitter & Committer,const FCommitMeshParameters & CommitMeshParams)
```

AST · строки 178–194

```
180 Если (ensure(IsValid()))
182   Объявляет — USkeletalMesh* SkeletalMesh = GetSkeletalMesh();
183   Объявляет — EMeshLODIdentifier UseLOD = CommitMeshParams.bHaveTargetLOD ? CommitMeshParams.TargetLOD : EditingLOD;
184   Объявляет — const int32 LODIndex = USkeletalMeshReadOnlyToolTarget::GetValidEditingLOD(SkeletalMesh, UseLOD);
187   Объявляет — FComponentReregisterContext ComponentReregisterContext(Component.Get());
189   Вызывает USkeletalMeshToolTarget::CommitMeshDescription(SkeletalMesh, Committer, LODIndex)
192   Вызывает Component->RecreatePhysicsState()
```

<a id="sym-675423"></a>

## USkeletalMeshComponentToolTarget::CommitDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 197 · function

```
void USkeletalMeshComponentToolTarget::CommitDynamicMesh(const FDynamicMesh3 & Mesh,const FDynamicMeshCommitInfo & CommitInfo)
```

AST · строки 197–205

```
199 Объявляет — const FMeshDescription* CurrentMeshDescription = GetMeshDescription();
200 Если (ensureMsgf(CurrentMeshDescription, TEXT("Unable to commit mesh, perhaps the user deleted " "the asset while the tool was active?")))
203   Вызывает CommitDynamicMeshViaMeshDescription(FMeshDescription(*CurrentMeshDescription), *this, Mesh, CommitInfo)
```

<a id="sym-675424"></a>

## USkeletalMeshComponentToolTarget::SetupSkeletonModifier

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 207 · function

```
void USkeletalMeshComponentToolTarget::SetupSkeletonModifier(USkeletonModifier * InModifier)
```

AST · строки 207–210

```
209 Вызывает InModifier->SetSkeletalMesh(GetSkeletalMesh())
```

<a id="sym-675425"></a>

## USkeletalMeshComponentToolTarget::CommitSkeletonModifier

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 212 · function

```
void USkeletalMeshComponentToolTarget::CommitSkeletonModifier(USkeletonModifier * InModifier)
```

Передаёт управление InModifier->CommitSkeletonToSkeletalMesh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает InModifier->CommitSkeletonToSkeletalMesh()
```

<a id="sym-675426"></a>

## USkeletalMeshComponentReadOnlyToolTargetFactory::CanBuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 220 · function

```
bool USkeletalMeshComponentReadOnlyToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements) const
```

AST · строки 220–233

```
229 Возвращает Cast<USkeletalMeshComponent>(SourceObject) && Cast<USkeletalMeshComponent>(SourceObject)->GetSkeletalMeshAsset() && ExactCast<USkeletalMesh>(Cast<USkeletalMeshComponent>(SourceObject)->GetSkeletalMeshAsset()) && !ExactCast<USkeletalMesh>(Cast<USkeletalMeshComponent>(SourceObject)->GetSkeletalMeshAsset())->GetOutermost()->bIsCookedForEditor && Requirements.AreSatisfiedBy(USkeletalMeshComponentReadOnlyToolTarget::StaticClass())
```

<a id="sym-675427"></a>

## USkeletalMeshComponentReadOnlyToolTargetFactory::BuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 235 · function

```
UToolTarget * USkeletalMeshComponentReadOnlyToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements)
```

AST · строки 235–242

```
237 Объявляет — USkeletalMeshComponentReadOnlyToolTarget* Target = NewObject<USkeletalMeshComponentReadOnlyToolTarget>();
238 Вызывает Target->InitializeComponent(Cast<USkeletalMeshComponent>(SourceObject))
239 Вызывает checkSlow(Target->Component.IsValid() && Requirements.AreSatisfiedBy(Target))
241 Возвращает Target
```

<a id="sym-675428"></a>

## USkeletalMeshComponentToolTargetFactory::CanBuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 244 · function

```
bool USkeletalMeshComponentToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements) const
```

AST · строки 244–269

```
253 Объявляет — bool bValid = Cast<USkeletalMeshComponent>(SourceObject) && Cast<USkeletalMeshComponent>(SourceObject)->GetSkeletalMeshAsset() && ExactCast<USkeletalMesh>(Cast<USkeletalMeshComponent>(SourceObject)->GetSkeletalMeshAsset()) && !ExactCast<USkeletalMesh>(Cast<USkeletalMeshComponent>(SourceObject)->GetSkeletalMeshAsset())->GetOutermost()->bIsCookedForEditor;
256 Если (!bValid)
258   Возвращает false
261 Если (CanWriteToSource(SourceObject))
263   Возвращает Requirements.AreSatisfiedBy(USkeletalMeshComponentToolTarget::StaticClass())
265 Иначе
267   Возвращает Requirements.AreSatisfiedBy(USkeletalMeshComponentReadOnlyToolTarget::StaticClass())
```

<a id="sym-675429"></a>

## USkeletalMeshComponentToolTargetFactory::BuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 271 · function

```
UToolTarget * USkeletalMeshComponentToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements)
```

AST · строки 271–287

```
273 Объявляет — USkeletalMeshComponentReadOnlyToolTarget* Target;
274 Если (CanWriteToSource(SourceObject))
276   Записывает в Target значение NewObject<USkeletalMeshComponentToolTarget>()
278 Иначе
280   Записывает в Target значение NewObject<USkeletalMeshComponentReadOnlyToolTarget>()
282 Вызывает Target->InitializeComponent(Cast<USkeletalMeshComponent>(SourceObject))
283 Записывает в Target->EditingLOD значение EditingLOD
284 Вызывает checkSlow(Target->Component.IsValid() && Requirements.AreSatisfiedBy(Target))
286 Возвращает Target
```

<a id="sym-675430"></a>

## USkeletalMeshComponentToolTargetFactory::CanWriteToSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 289 · function

```
bool USkeletalMeshComponentToolTargetFactory::CanWriteToSource(const UObject * SourceObject)
```

AST · строки 289–299

```
291 Если (const USkeletalMeshComponent* Component = GetValid(Cast<USkeletalMeshComponent>(SourceObject)))
293   Если (const USkeletalMesh* SkeletalMesh = GetValid(Cast<USkeletalMesh>(Component->GetSkeletalMeshAsset())))
295     Возвращает !SkeletalMesh->GetPathName().StartsWith(TEXT("/Engine/"))
298 Возвращает false
```

<a id="sym-675431"></a>

## USkeletalMeshComponentToolTargetFactory::SetActiveEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshComponentToolTarget.cpp, строка 301 · function

```
void USkeletalMeshComponentToolTargetFactory::SetActiveEditingLOD(EMeshLODIdentifier NewEditingLOD)
```

Выполняет присваивание EditingLOD из NewEditingLOD. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 301–304

```
303 Записывает в EditingLOD значение NewEditingLOD
```

<a id="sym-675432"></a>

## SkeletalMeshToolTargetLocals::DisplayCriticalWarningMessage

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 27 · function

```
void SkeletalMeshToolTargetLocals::DisplayCriticalWarningMessage(const FText & InMessage)
```

AST · строки 27–34

```
29 Объявляет — FNotificationInfo Info(InMessage);
30 Записывает в Info.ExpireDuration значение 5.0f
31 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
33 Вызывает UE_LOGF(LogGeometry, Warning, "%ls", *InMessage.ToString())
```

<a id="sym-675433"></a>

## USkeletalMeshReadOnlyToolTarget::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 43 · function

```
bool USkeletalMeshReadOnlyToolTarget::IsValid() const
```

Возвращает результат SkeletalMesh.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает SkeletalMesh.IsValid()
```

<a id="sym-675434"></a>

## USkeletalMeshReadOnlyToolTarget::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 48 · function

```
bool USkeletalMeshReadOnlyToolTarget::IsValid(const USkeletalMesh * SkeletalMeshIn)
```

AST · строки 48–56

```
50 Если (!SkeletalMeshIn || !IsValidChecked(SkeletalMeshIn) || SkeletalMeshIn->IsUnreachable() || !SkeletalMeshIn->IsValidLowLevel())
52   Возвращает false
55 Возвращает true
```

<a id="sym-675435"></a>

## USkeletalMeshReadOnlyToolTarget::GetAvailableLODs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 58 · function

```
TArray<EMeshLODIdentifier> USkeletalMeshReadOnlyToolTarget::GetAvailableLODs(const USkeletalMesh * SkeletalMesh,bool bSkipAutoGenerated)
```

Возвращает результат UE::ToolTarget::GetAvailableLODs с аргументами SkeletalMesh, bSkipAutoGenerated. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает UE::ToolTarget::GetAvailableLODs(SkeletalMesh, bSkipAutoGenerated)
```

<a id="sym-675436"></a>

## USkeletalMeshReadOnlyToolTarget::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 63 · function

```
int32 USkeletalMeshReadOnlyToolTarget::GetNumMaterials() const
```

AST · строки 63–66

```
65 Возвращает ensure(IsValid()) ? SkeletalMesh->GetMaterials().Num() : 0
```

<a id="sym-675437"></a>

## USkeletalMeshReadOnlyToolTarget::GetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 68 · function

```
UMaterialInterface * USkeletalMeshReadOnlyToolTarget::GetMaterial(int32 MaterialIndex) const
```

AST · строки 68–72

```
70 Возвращает ensure(IsValid() && MaterialIndex < SkeletalMesh->GetMaterials().Num()) ? SkeletalMesh->GetMaterials()[MaterialIndex].MaterialInterface : nullptr
```

<a id="sym-675438"></a>

## USkeletalMeshReadOnlyToolTarget::GetMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 74 · function

```
void USkeletalMeshReadOnlyToolTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bPreferAssetMaterials) const
```

AST · строки 74–78

```
76 Если (!ensure(IsValid()))
76   Завершает вызов без значения
77 Вызывает GetMaterialSet(SkeletalMesh.Get(), MaterialSetOut, bPreferAssetMaterials)
```

<a id="sym-675439"></a>

## USkeletalMeshReadOnlyToolTarget::GetMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 80 · function

```
void USkeletalMeshReadOnlyToolTarget::GetMaterialSet(const USkeletalMesh * SkeletalMeshIn,FComponentMaterialSet & MaterialSetOut,bool bPreferAssetMaterials)
```

AST · строки 80–89

```
83 Объявляет — const TArray<FSkeletalMaterial>& Materials = SkeletalMeshIn->GetMaterials();
84 Вызывает MaterialSetOut.Materials.SetNum(Materials.Num())
85 Цикл — for (int32 k = 0; k < Materials.Num(); ++k)
87   Записывает в MaterialSetOut.Materials[k] значение Materials[k].MaterialInterface
```

<a id="sym-675440"></a>

## USkeletalMeshReadOnlyToolTarget::CommitMaterialSetUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 91 · function

```
bool USkeletalMeshReadOnlyToolTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

AST · строки 91–95

```
93 Если (!ensure(IsValid()))
93   Возвращает false
94 Возвращает CommitMaterialSetUpdate(SkeletalMesh.Get(), MaterialSet, bApplyToAsset)
```

<a id="sym-675441"></a>

## USkeletalMeshReadOnlyToolTarget::CommitMaterialSetUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 97 · function

```
bool USkeletalMeshReadOnlyToolTarget::CommitMaterialSetUpdate(USkeletalMesh * SkeletalMeshIn,const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

AST · строки 97–140

```
100 Если (!bApplyToAsset)
102   Возвращает false
105 Если (SkeletalMeshIn->GetPathName().StartsWith(TEXT("/Engine/")))
107   Вызывает UE_LOGF(LogTemp, Warning, "CANNOT MODIFY BUILT-IN ENGINE ASSET %ls", *SkeletalMeshIn->GetPathName())
108   Возвращает false
112 Вызывает FlushRenderingCommands()
115 Вызывает SkeletalMeshIn->SetFlags(RF_Transactional)
117 Вызывает SkeletalMeshIn->Modify()
119 Объявляет — const int NewNumMaterials = MaterialSet.Materials.Num();
120 Объявляет — TArray<FSkeletalMaterial> &SkeletalMaterials = SkeletalMeshIn->GetMaterials();
121 Если (NewNumMaterials != SkeletalMaterials.Num())
123   Вызывает SkeletalMaterials.SetNum(NewNumMaterials)
125 Цикл — for (int k = 0; k < NewNumMaterials; ++k)
127   Если (SkeletalMaterials[k].MaterialInterface != MaterialSet.Materials[k])
129     Записывает в SkeletalMaterials[k].MaterialInterface значение MaterialSet.Materials[k]
130     Если (SkeletalMaterials[k].MaterialSlotName.IsNone())
132       Записывает в SkeletalMaterials[k].MaterialSlotName значение MaterialSet.Materials[k]->GetFName()
137 Вызывает UE::ToolTarget::Internal::PostEditChangeWithConditionalUndo(SkeletalMeshIn)
139 Возвращает true
```

<a id="sym-675442"></a>

## USkeletalMeshReadOnlyToolTarget::GetValidEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 142 · function

```
int32 USkeletalMeshReadOnlyToolTarget::GetValidEditingLOD(const USkeletalMesh * SkeletalMesh,EMeshLODIdentifier RequestedEditingLOD)
```

AST · строки 142–170

```
144 Объявляет — using namespace SkeletalMeshToolTargetLocals;
146 Объявляет — int32 ValidEditingLOD = 0;
148 Если (RequestedEditingLOD == EMeshLODIdentifier::MaxQuality)
150   Записывает в ValidEditingLOD значение 0
152 Иначе
152   Если (RequestedEditingLOD == EMeshLODIdentifier::HiResSource)
154     Вызывает DisplayCriticalWarningMessage(LOCTEXT("SkelmeshHiresLODUnavailable", "HiRes LOD not available on skeletal meshes. Falling back to using LOD 0."))
156   Иначе
156     Если (RequestedEditingLOD != EMeshLODIdentifier::Default)
158       Записывает в ValidEditingLOD значение static_cast<int32>(RequestedEditingLOD)
162 Объявляет — const int32 MaxLOD = SkeletalMesh->GetLODNum() - 1;
163 Если (ValidEditingLOD > MaxLOD)
165   Вызывает DisplayCriticalWarningMessage(FText::Format(LOCTEXT("SkelmeshLODUnavailable", "LOD {0} requested but is not available. Falling back to LOD {1}."), FText::AsNumber(ValidEditingLOD), FText::AsNumber(MaxLOD)))
166   Записывает в ValidEditingLOD значение MaxLOD
169 Возвращает ValidEditingLOD
```

<a id="sym-675443"></a>

## USkeletalMeshReadOnlyToolTarget::GetMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 172 · function

```
const FMeshDescription * USkeletalMeshReadOnlyToolTarget::GetMeshDescription(const FGetMeshParameters & GetMeshParams)
```

AST · строки 172–183

```
174 Если (ensure(IsValid()))
176   Объявляет — EMeshLODIdentifier UseLOD = GetMeshParams.bHaveRequestLOD ? GetMeshParams.RequestLOD : EditingLOD;
177   Объявляет — const int32 LODIndex = GetValidEditingLOD(SkeletalMesh.Get(),UseLOD);
179   Возвращает SkeletalMesh->GetMeshDescription(LODIndex)
182 Возвращает nullptr
```

<a id="sym-675444"></a>

## USkeletalMeshReadOnlyToolTarget::GetEmptyMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 186 · function

```
FMeshDescription USkeletalMeshReadOnlyToolTarget::GetEmptyMeshDescription()
```

AST · строки 186–193

```
188 Объявляет — FMeshDescription EmptyMeshDescription;
189 Объявляет — FSkeletalMeshAttributes MeshAttributes(EmptyMeshDescription);
190 Вызывает MeshAttributes.Register()
192 Возвращает EmptyMeshDescription
```

<a id="sym-675445"></a>

## USkeletalMeshReadOnlyToolTarget::GetAvailableLODs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 195 · function

```
TArray<EMeshLODIdentifier> USkeletalMeshReadOnlyToolTarget::GetAvailableLODs(bool bSkipAutoGenerated) const
```

AST · строки 195–198

```
197 Возвращает GetAvailableLODs(SkeletalMesh.Get(), bSkipAutoGenerated)
```

<a id="sym-675446"></a>

## USkeletalMeshReadOnlyToolTarget::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 200 · function

```
FDynamicMesh3 USkeletalMeshReadOnlyToolTarget::GetDynamicMesh()
```

Возвращает результат GetDynamicMeshViaMeshDescription с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает GetDynamicMeshViaMeshDescription(*this)
```

<a id="sym-675447"></a>

## USkeletalMeshReadOnlyToolTarget::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 205 · function

```
FDynamicMesh3 USkeletalMeshReadOnlyToolTarget::GetDynamicMesh(const FGetMeshParameters & InGetMeshParams)
```

Возвращает результат GetDynamicMeshViaMeshDescription с аргументами *this, InGetMeshParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает GetDynamicMeshViaMeshDescription(*this, InGetMeshParams)
```

<a id="sym-675448"></a>

## USkeletalMeshReadOnlyToolTarget::GetSkeletalMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 210 · function

```
USkeletalMesh * USkeletalMeshReadOnlyToolTarget::GetSkeletalMesh() const
```

AST · строки 210–213

```
212 Возвращает IsValid() ? SkeletalMesh.Get() : nullptr
```

<a id="sym-675449"></a>

## USkeletalMeshToolTarget::CommitMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 219 · function

```
void USkeletalMeshToolTarget::CommitMeshDescription(const FCommitter & Committer,const FCommitMeshParameters & CommitMeshParams)
```

AST · строки 219–229

```
221 Если (ensure(IsValid()))
223   Объявляет — USkeletalMesh* Mesh = GetSkeletalMesh();
224   Объявляет — EMeshLODIdentifier UseLOD = CommitMeshParams.bHaveTargetLOD ? CommitMeshParams.TargetLOD : EditingLOD;
225   Объявляет — const int32 LODIndex = GetValidEditingLOD(Mesh, UseLOD);
227   Вызывает CommitMeshDescription(Mesh, Committer, LODIndex)
```

<a id="sym-675450"></a>

## USkeletalMeshToolTarget::CommitMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 231 · function

```
void USkeletalMeshToolTarget::CommitMeshDescription(USkeletalMesh * SkeletalMesh,const FCommitter & Committer,int32 LODIndex)
```

AST · строки 231–264

```
233 Объявляет — using namespace SkeletalMeshToolTargetLocals;
235 Если (SkeletalMesh->GetPathName().StartsWith(TEXT("/Engine/")))
237   Вызывает DisplayCriticalWarningMessage(FText::Format(LOCTEXT("CannotModifyBuiltInAssetError", "Cannot modify built-in engine asset: {0}"), FText::FromString(*SkeletalMesh->GetPathName())))
238   Завершает вызов без значения
242 Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(SkeletalMesh);
244 Вызывает FlushRenderingCommands()
247 Вызывает SkeletalMesh->SetFlags(RF_Transactional)
248 Вызывает SkeletalMesh->Modify()
251 Вызывает SkeletalMesh->ModifyMeshDescription(LODIndex)
253 Объявляет — FCommitterParams CommitterParams;
254 Записывает в CommitterParams.MeshDescriptionOut значение SkeletalMesh->GetMeshDescription(LODIndex)
255 Вызывает Committer(CommitterParams)
258 Вызывает SkeletalMesh->CommitMeshDescription(LODIndex)
262 Вызывает FLODUtilities::UpdateLODInfoVertexAttributes(SkeletalMesh, LODIndex, LODIndex, false)
```

<a id="sym-675451"></a>

## USkeletalMeshToolTarget::CommitDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 266 · function

```
void USkeletalMeshToolTarget::CommitDynamicMesh(const FDynamicMesh3 & Mesh,const FDynamicMeshCommitInfo & CommitInfo)
```

AST · строки 266–270

```
268 Объявляет — FMeshDescription CurrentMeshDescription = *GetMeshDescription();
269 Вызывает CommitDynamicMeshViaMeshDescription(MoveTemp(CurrentMeshDescription), *this, Mesh, CommitInfo)
```

<a id="sym-675452"></a>

## USkeletalMeshReadOnlyToolTargetFactory::CanBuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 275 · function

```
bool USkeletalMeshReadOnlyToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements) const
```

AST · строки 275–289

```
284 Объявляет — const USkeletalMesh* SkeletalMesh = ExactCast<USkeletalMesh>(SourceObject);
286 Возвращает SkeletalMesh && !SkeletalMesh->GetOutermost()->bIsCookedForEditor && Requirements.AreSatisfiedBy(USkeletalMeshReadOnlyToolTarget::StaticClass())
```

<a id="sym-675453"></a>

## USkeletalMeshReadOnlyToolTargetFactory::BuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 291 · function

```
UToolTarget * USkeletalMeshReadOnlyToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements)
```

AST · строки 291–298

```
293 Объявляет — USkeletalMeshReadOnlyToolTarget* Target = NewObject<USkeletalMeshReadOnlyToolTarget>();
294 Записывает в Target->SkeletalMesh значение Cast<USkeletalMesh>(SourceObject)
295 Вызывает checkSlow(Target->SkeletalMesh.IsValid() && Requirements.AreSatisfiedBy(Target))
297 Возвращает Target
```

<a id="sym-675454"></a>

## USkeletalMeshToolTargetFactory::CanBuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 300 · function

```
bool USkeletalMeshToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements) const
```

AST · строки 300–326

```
309 Объявляет — const USkeletalMesh* SkeletalMesh = ExactCast<USkeletalMesh>(SourceObject);
311 Объявляет — bool bValid = SkeletalMesh && !SkeletalMesh->GetOutermost()->bIsCookedForEditor;
313 Если (!bValid)
315   Возвращает false
318 Если (CanWriteToSource(SourceObject))
320   Возвращает Requirements.AreSatisfiedBy(USkeletalMeshToolTarget::StaticClass())
322 Иначе
324   Возвращает Requirements.AreSatisfiedBy(USkeletalMeshReadOnlyToolTarget::StaticClass())
```

<a id="sym-675455"></a>

## USkeletalMeshToolTargetFactory::BuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 328 · function

```
UToolTarget * USkeletalMeshToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements)
```

AST · строки 328–344

```
330 Объявляет — USkeletalMeshReadOnlyToolTarget* Target;
331 Если (CanWriteToSource(SourceObject))
333   Записывает в Target значение NewObject<USkeletalMeshToolTarget>()
335 Иначе
337   Записывает в Target значение NewObject<USkeletalMeshReadOnlyToolTarget>()
339 Записывает в Target->SkeletalMesh значение Cast<USkeletalMesh>(SourceObject)
340 Записывает в Target->EditingLOD значение EditingLOD
341 Вызывает checkSlow(Target->SkeletalMesh.IsValid() && Requirements.AreSatisfiedBy(Target))
343 Возвращает Target
```

<a id="sym-675456"></a>

## USkeletalMeshToolTargetFactory::CanWriteToSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 346 · function

```
bool USkeletalMeshToolTargetFactory::CanWriteToSource(const UObject * SourceObject)
```

AST · строки 346–353

```
348 Если (const USkeletalMesh* SkeletalMesh = GetValid(ExactCast<USkeletalMesh>(SourceObject)))
350   Возвращает !SkeletalMesh->GetPathName().StartsWith(TEXT("/Engine/"))
352 Возвращает false
```

<a id="sym-675457"></a>

## USkeletalMeshToolTargetFactory::SetActiveEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/SkeletalMeshToolTarget.cpp, строка 355 · function

```
void USkeletalMeshToolTargetFactory::SetActiveEditingLOD(EMeshLODIdentifier NewEditingLOD)
```

Выполняет присваивание EditingLOD из NewEditingLOD. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 355–358

```
357 Записывает в EditingLOD значение NewEditingLOD
```

<a id="sym-675458"></a>

## UStaticMeshComponentReadOnlyToolTarget::SetEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 22 · function

```
void UStaticMeshComponentReadOnlyToolTarget::SetEditingLOD(EMeshLODIdentifier RequestedEditingLOD)
```

AST · строки 22–34

```
24 Объявляет — EMeshLODIdentifier ValidEditingLOD = EMeshLODIdentifier::LOD0;
26 Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component);
27 Если (ensure(StaticMeshComponent != nullptr))
29   Объявляет — UStaticMesh* StaticMeshAsset = StaticMeshComponent->GetStaticMesh();
30   Записывает в ValidEditingLOD значение UStaticMeshReadOnlyToolTarget::GetValidEditingLOD(StaticMeshAsset, RequestedEditingLOD)
33 Записывает в EditingLOD значение ValidEditingLOD
```

<a id="sym-675459"></a>

## UStaticMeshComponentReadOnlyToolTarget::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 37 · function

```
bool UStaticMeshComponentReadOnlyToolTarget::IsValid() const
```

AST · строки 37–50

```
39 Если (!UPrimitiveComponentToolTarget::IsValid())
41   Возвращает false
43 Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component);
44 Если (StaticMeshComponent == nullptr)
46   Возвращает false
48 Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
49 Возвращает ::IsValid(StaticMesh) && !StaticMesh->IsUnreachable() && StaticMesh->IsValidLowLevel()
```

<a id="sym-675460"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 54 · function

```
int32 UStaticMeshComponentReadOnlyToolTarget::GetNumMaterials() const
```

AST · строки 54–57

```
56 Возвращает ensure(IsValid()) ? Component->GetNumMaterials() : 0
```

<a id="sym-675461"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 59 · function

```
UMaterialInterface * UStaticMeshComponentReadOnlyToolTarget::GetMaterial(int32 MaterialIndex) const
```

AST · строки 59–62

```
61 Возвращает ensure(IsValid()) ? Component->GetMaterial(MaterialIndex) : nullptr
```

<a id="sym-675462"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 64 · function

```
void UStaticMeshComponentReadOnlyToolTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bPreferAssetMaterials) const
```

AST · строки 64–82

```
66 Если (!ensure(IsValid()))
66   Завершает вызов без значения
68 Если (bPreferAssetMaterials)
70   Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMeshComponent>(Component)->GetStaticMesh();
71   Вызывает UStaticMeshReadOnlyToolTarget::GetMaterialSet(StaticMesh, MaterialSetOut, bPreferAssetMaterials)
73 Иначе
75   Объявляет — int32 NumMaterials = Component->GetNumMaterials();
76   Вызывает MaterialSetOut.Materials.SetNum(NumMaterials)
77   Цикл — for (int32 k = 0; k < NumMaterials; ++k)
79     Записывает в MaterialSetOut.Materials[k] значение Component->GetMaterial(k)
```

<a id="sym-675463"></a>

## UStaticMeshComponentReadOnlyToolTarget::CommitMaterialSetUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 84 · function

```
bool UStaticMeshComponentReadOnlyToolTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

AST · строки 84–129

```
86 Если (!ensure(IsValid()))
86   Возвращает false
88 Если (bApplyToAsset)
90   Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMeshComponent>(Component)->GetStaticMesh();
93   Объявляет — TUniquePtr<FComponentReregisterContext> ComponentReregisterContext = MakeUnique<FComponentReregisterContext>(Component.Get());
95   Возвращает UStaticMeshReadOnlyToolTarget::CommitMaterialSetUpdate(StaticMesh, MaterialSet, bApplyToAsset)
97 Иначе
100   Объявляет — TArray<UMaterialInterface*> FilteredMaterials = MaterialSet.Materials;
101   Цикл — for (int32 k = 0; k < FilteredMaterials.Num(); ++k)
103     Объявляет — FString AssetPath = FilteredMaterials[k]->GetPathName();
104     Если (AssetPath.StartsWith(TEXT("/MeshModelingToolsetExp/")))
106       Записывает в FilteredMaterials[k] значение UMaterial::GetDefaultMaterial(MD_Surface)
110   Объявляет — int32 NumMaterialsNeeded = Component->GetNumMaterials();
111   Объявляет — int32 NumMaterialsGiven = FilteredMaterials.Num();
117   Вызывает ensure(NumMaterialsNeeded == NumMaterialsGiven)
119   Вызывает check(NumMaterialsGiven > 0)
121   Цикл — for (int32 i = 0; i < NumMaterialsNeeded; ++i)
123     Объявляет — int32 MaterialToUseIndex = FMath::Min(i, NumMaterialsGiven - 1);
124     Вызывает Component->SetMaterial(i, FilteredMaterials[MaterialToUseIndex])
128 Возвращает true
```

<a id="sym-675464"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 132 · function

```
const FMeshDescription * UStaticMeshComponentReadOnlyToolTarget::GetMeshDescription(const FGetMeshParameters & GetMeshParams)
```

AST · строки 132–147

```
134 Если (ensure(IsValid()))
136   Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMeshComponent>(Component)->GetStaticMesh();
137   Объявляет — EMeshLODIdentifier UseLOD = EditingLOD;
138   Если (StaticMesh && GetMeshParams.bHaveRequestLOD)
140     Записывает в UseLOD значение UStaticMeshReadOnlyToolTarget::GetValidEditingLOD(StaticMesh, GetMeshParams.RequestLOD)
141     Вызывает ensure(UseLOD == GetMeshParams.RequestLOD)
144   Возвращает UStaticMeshReadOnlyToolTarget::GetMeshDescriptionWithScaleApplied(StaticMesh, (int32)UseLOD, CachedMeshDescriptions)
146 Возвращает nullptr
```

<a id="sym-675465"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetPolygonGroupToMaterialIndexMap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 149 · function

```
TArray<int32> UStaticMeshComponentReadOnlyToolTarget::GetPolygonGroupToMaterialIndexMap() const
```

AST · строки 149–157

```
151 Если (IsValid())
153   Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMeshComponent>(Component)->GetStaticMesh();
154   Возвращает UStaticMeshReadOnlyToolTarget::MapSectionToMaterialID(StaticMesh, EditingLOD)
156 Возвращает TArray<int32>()
```

<a id="sym-675466"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetEmptyMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 159 · function

```
FMeshDescription UStaticMeshComponentReadOnlyToolTarget::GetEmptyMeshDescription()
```

AST · строки 159–165

```
161 Объявляет — FMeshDescription EmptyMeshDescription;
162 Объявляет — FStaticMeshAttributes Attributes(EmptyMeshDescription);
163 Вызывает Attributes.Register()
164 Возвращает EmptyMeshDescription
```

<a id="sym-675467"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetMeshDescriptionCopy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 167 · function

```
FMeshDescription UStaticMeshComponentReadOnlyToolTarget::GetMeshDescriptionCopy(const FGetMeshParameters & GetMeshParams)
```

AST · строки 167–220

```
169 Объявляет — auto ApplyBuildScaleIfNeeded = [](FMeshDescription& MeshDescription, FVector BuildScale) { if (!BuildScale.Equals(FVector::OneVector)) { FTransform ScaleTransform = FTransform::Identity; ScaleTransform.SetScale3D(BuildScale); FStaticMeshOperations::ApplyTransform(MeshDescription, ScaleTransform, true); } };
178 Если (ensure(IsValid()))
180   Если (UStaticMesh* StaticMesh = Cast<UStaticMeshComponent>(Component)->GetStaticMesh())
182     Объявляет — EMeshLODIdentifier UseLOD = EditingLOD;
183     Если (GetMeshParams.bHaveRequestLOD)
185       Записывает в UseLOD значение UStaticMeshReadOnlyToolTarget::GetValidEditingLOD(StaticMesh, GetMeshParams.RequestLOD)
186       Вызывает ensure(UseLOD == GetMeshParams.RequestLOD)
188     Если (UseLOD == EMeshLODIdentifier::HiResSource )
190       Если (StaticMesh->IsHiResMeshDescriptionValid())
192         Объявляет — FMeshDescription MeshDescriptionCopy = *StaticMesh->GetHiResMeshDescription();
193         Объявляет — const FStaticMeshSourceModel& SourceModel = StaticMesh->GetHiResSourceModel();
194         Вызывает ApplyBuildScaleIfNeeded(MeshDescriptionCopy, SourceModel.BuildSettings.BuildScale3D)
195         Вызывает UE::MeshDescription::InitializeAutoGeneratedAttributes(MeshDescriptionCopy, &SourceModel.BuildSettings)
196         Возвращает MeshDescriptionCopy
199     Иначе
201       Если (StaticMesh->IsMeshDescriptionValid(static_cast<int32>(UseLOD)))
203         Если (FMeshDescription* SourceMesh = StaticMesh->GetMeshDescription(static_cast<int32>(UseLOD)))
205           Объявляет — FMeshDescription MeshDescriptionCopy = *SourceMesh;
206           Вызывает ApplyBuildScaleIfNeeded(MeshDescriptionCopy, StaticMesh->GetSourceModel((int32)UseLOD).BuildSettings.BuildScale3D)
207           Вызывает UE::MeshDescription::InitializeAutoGeneratedAttributes(MeshDescriptionCopy, StaticMesh, static_cast<int32>(UseLOD))
208           Возвращает MeshDescriptionCopy
216 Объявляет — FMeshDescription EmptyMeshDescription;
217 Объявляет — FStaticMeshAttributes Attributes(EmptyMeshDescription);
218 Вызывает Attributes.Register()
219 Возвращает EmptyMeshDescription
```

<a id="sym-675468"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetMeshDescriptionCopy::__anone53417fa0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 170 · function

```
UStaticMeshComponentReadOnlyToolTarget::GetMeshDescriptionCopy::__anone53417fa0102(FMeshDescription& MeshDescription, FVector BuildScale)
```

Лямбда AST · строки 170–177

```
169 Захват лямбды — []
171 Если (!BuildScale.Equals(FVector::OneVector))
173   Объявляет — FTransform ScaleTransform = FTransform::Identity;
174   Вызывает ScaleTransform.SetScale3D(BuildScale)
175   Вызывает FStaticMeshOperations::ApplyTransform(MeshDescription, ScaleTransform, true)
```

<a id="sym-675469"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetAvailableLODs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 223 · function

```
TArray<EMeshLODIdentifier> UStaticMeshComponentReadOnlyToolTarget::GetAvailableLODs(bool bSkipAutoGenerated) const
```

AST · строки 223–227

```
225 Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMeshComponent>(Component)->GetStaticMesh();
226 Возвращает UStaticMeshReadOnlyToolTarget::GetAvailableLODs(StaticMesh, bSkipAutoGenerated)
```

<a id="sym-675470"></a>

## UStaticMeshComponentToolTarget::CommitMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 230 · function

```
void UStaticMeshComponentToolTarget::CommitMeshDescription(const FCommitter & Committer,const FCommitMeshParameters & CommitParams)
```

AST · строки 230–245

```
232 Если (ensure(IsValid()) == false)
232   Завершает вызов без значения
234 Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMeshComponent>(Component)->GetStaticMesh();
236 Объявляет — EMeshLODIdentifier WriteToLOD = (CommitParams.bHaveTargetLOD && CommitParams.TargetLOD != EMeshLODIdentifier::Default) ? CommitParams.TargetLOD : EditingLOD;
239 Объявляет — FComponentReregisterContext ComponentReregisterContext(Component.Get());
241 Вызывает UStaticMeshToolTarget::CommitMeshDescription(StaticMesh, Committer, WriteToLOD)
244 Вызывает Component->RecreatePhysicsState()
```

<a id="sym-675471"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 247 · function

```
FDynamicMesh3 UStaticMeshComponentReadOnlyToolTarget::GetDynamicMesh()
```

Возвращает результат GetDynamicMeshViaMeshDescription с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает GetDynamicMeshViaMeshDescription(*this)
```

<a id="sym-675472"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 252 · function

```
FDynamicMesh3 UStaticMeshComponentReadOnlyToolTarget::GetDynamicMesh(const FGetMeshParameters & InGetMeshParams)
```

Возвращает результат GetDynamicMeshViaMeshDescription с аргументами *this, InGetMeshParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает GetDynamicMeshViaMeshDescription(*this, InGetMeshParams)
```

<a id="sym-675473"></a>

## UStaticMeshComponentToolTarget::CommitDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 257 · function

```
void UStaticMeshComponentToolTarget::CommitDynamicMesh(const FDynamicMesh3 & Mesh,const FDynamicMeshCommitInfo & CommitInfo)
```

AST · строки 257–265

```
259 Объявляет — const FMeshDescription* CurrentMeshDescription = GetMeshDescription();
260 Если (ensureMsgf(CurrentMeshDescription, TEXT("Unable to commit mesh, perhaps the user deleted " "the asset while the tool was active?")))
263   Вызывает CommitDynamicMeshViaMeshDescription(FMeshDescription(*CurrentMeshDescription), *this, Mesh, CommitInfo)
```

<a id="sym-675474"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetStaticMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 267 · function

```
UStaticMesh * UStaticMeshComponentReadOnlyToolTarget::GetStaticMesh() const
```

AST · строки 267–270

```
269 Возвращает IsValid() ? Cast<UStaticMeshComponent>(Component)->GetStaticMesh() : nullptr
```

<a id="sym-675475"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetBodySetup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 273 · function

```
UBodySetup * UStaticMeshComponentReadOnlyToolTarget::GetBodySetup() const
```

AST · строки 273–281

```
275 Объявляет — UStaticMesh* StaticMesh = GetStaticMesh();
276 Если (StaticMesh)
278   Возвращает StaticMesh->GetBodySetup()
280 Возвращает nullptr
```

<a id="sym-675476"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetComplexCollisionProvider

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 284 · function

```
IInterface_CollisionDataProvider * UStaticMeshComponentReadOnlyToolTarget::GetComplexCollisionProvider() const
```

AST · строки 284–292

```
286 Объявляет — UStaticMesh* StaticMesh = GetStaticMesh();
287 Если (StaticMesh)
289   Возвращает Cast<IInterface_CollisionDataProvider>(StaticMesh)
291 Возвращает nullptr
```

<a id="sym-675477"></a>

## UStaticMeshComponentToolTargetFactory::SourceToStaticMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 297 · function

```
const UStaticMesh * UStaticMeshComponentToolTargetFactory::SourceToStaticMesh(const UObject * SourceObject)
```

AST · строки 297–302

```
299 Объявляет — const UStaticMeshComponent* Component = GetValid(Cast<UStaticMeshComponent>(SourceObject));
300 Объявляет — const UStaticMesh* StaticMesh = (Component && !Component->IsUnreachable() && Component->IsValidLowLevel()) ? Component->GetStaticMesh().Get() : nullptr;
301 Возвращает StaticMesh
```

<a id="sym-675478"></a>

## UStaticMeshComponentToolTargetFactory::CanBuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 304 · function

```
bool UStaticMeshComponentToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements) const
```

AST · строки 304–322

```
306 Объявляет — const UStaticMesh* StaticMesh = SourceToStaticMesh(SourceObject);
307 Объявляет — bool bValid = StaticMesh && !StaticMesh->GetOutermost()->bIsCookedForEditor && UStaticMeshToolTarget::HasNonGeneratedLOD(StaticMesh, EditingLOD);
310 Если (!bValid)
312   Возвращает false
314 Если (CanWriteToSource(SourceObject))
316   Возвращает Requirements.AreSatisfiedBy(UStaticMeshComponentToolTarget::StaticClass())
318 Иначе
320   Возвращает Requirements.AreSatisfiedBy(UStaticMeshComponentReadOnlyToolTarget::StaticClass())
```

<a id="sym-675479"></a>

## UStaticMeshComponentToolTargetFactory::BuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 324 · function

```
UToolTarget * UStaticMeshComponentToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements)
```

AST · строки 324–340

```
326 Объявляет — UStaticMeshComponentReadOnlyToolTarget* Target;
327 Если (CanWriteToSource(SourceObject))
329   Записывает в Target значение NewObject<UStaticMeshComponentToolTarget>()
331 Иначе
333   Записывает в Target значение NewObject<UStaticMeshComponentReadOnlyToolTarget>()
335 Вызывает Target->InitializeComponent(Cast<UStaticMeshComponent>(SourceObject))
336 Вызывает Target->SetEditingLOD(EditingLOD)
337 Вызывает checkSlow(Target->Component.Get() && Requirements.AreSatisfiedBy(Target))
339 Возвращает Target
```

<a id="sym-675480"></a>

## UStaticMeshComponentToolTargetFactory::SetActiveEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 343 · function

```
void UStaticMeshComponentToolTargetFactory::SetActiveEditingLOD(EMeshLODIdentifier NewEditingLOD)
```

Выполняет присваивание EditingLOD из NewEditingLOD. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 343–346

```
345 Записывает в EditingLOD значение NewEditingLOD
```

<a id="sym-675481"></a>

## UStaticMeshComponentToolTargetFactory::CanWriteToSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshComponentToolTarget.cpp, строка 349 · function

```
bool UStaticMeshComponentToolTargetFactory::CanWriteToSource(const UObject * Source)
```

AST · строки 349–357

```
351 Объявляет — const UStaticMesh* StaticMesh = SourceToStaticMesh(Source);
352 Если (StaticMesh)
354   Возвращает !StaticMesh->GetPathName().StartsWith(TEXT("/Engine/"))
356 Возвращает false
```

<a id="sym-675482"></a>

## StaticMeshToolTargetLocals::DisplayCriticalWarningMessage

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 28 · function

```
void StaticMeshToolTargetLocals::DisplayCriticalWarningMessage(const FString & Message)
```

AST · строки 28–35

```
30 Объявляет — FNotificationInfo Info(FText::FromString(Message));
31 Записывает в Info.ExpireDuration значение 5.0f
32 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
34 Вызывает UE_LOGF(LogTemp, Warning, "%ls", *Message)
```

<a id="sym-675483"></a>

## UStaticMeshReadOnlyToolTarget::SetEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 38 · function

```
void UStaticMeshReadOnlyToolTarget::SetEditingLOD(EMeshLODIdentifier RequestedEditingLOD)
```

AST · строки 38–41

```
40 Записывает в EditingLOD значение GetValidEditingLOD(StaticMesh.Get(), RequestedEditingLOD)
```

<a id="sym-675484"></a>

## UStaticMeshReadOnlyToolTarget::GetValidEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 43 · function

```
EMeshLODIdentifier UStaticMeshReadOnlyToolTarget::GetValidEditingLOD(const UStaticMesh * StaticMeshIn,EMeshLODIdentifier RequestedEditingLOD)
```

AST · строки 43–88

```
46 Объявляет — using namespace StaticMeshToolTargetLocals;
48 Объявляет — EMeshLODIdentifier ValidEditingLOD = EMeshLODIdentifier::LOD0;
50 Если (ensure(StaticMeshIn != nullptr))
52   Если (RequestedEditingLOD == EMeshLODIdentifier::MaxQuality)
54     Записывает в ValidEditingLOD значение StaticMeshIn->IsHiResMeshDescriptionValid() ? EMeshLODIdentifier::HiResSource : EMeshLODIdentifier::LOD0
56   Иначе
56     Если (RequestedEditingLOD == EMeshLODIdentifier::HiResSource)
58       Записывает в ValidEditingLOD значение StaticMeshIn->IsHiResMeshDescriptionValid() ? EMeshLODIdentifier::HiResSource : EMeshLODIdentifier::LOD0
59       Если (ValidEditingLOD != EMeshLODIdentifier::HiResSource)
61         Вызывает DisplayCriticalWarningMessage(FString(TEXT("HiRes Source selected but not available - Falling Back to LOD0")))
64     Иначе
66       Записывает в ValidEditingLOD значение RequestedEditingLOD
67       Объявляет — int32 MaxExistingLOD = StaticMeshIn->GetNumSourceModels() - 1;
68       Если ((int32)ValidEditingLOD > MaxExistingLOD)
70         Вызывает DisplayCriticalWarningMessage(FString::Printf(TEXT("LOD%d Requested but not available - Falling Back to LOD%d"), (int32)ValidEditingLOD, 0))
71         Записывает в ValidEditingLOD значение EMeshLODIdentifier::LOD0
76   Если (ValidEditingLOD != EMeshLODIdentifier::HiResSource)
78     Объявляет — const int32 LODint = static_cast<int32>(ValidEditingLOD);
79     Если (!StaticMeshIn->GetSourceModel(LODint).IsSourceModelInitialized())
81       Вызывает DisplayCriticalWarningMessage(FString::Printf(TEXT("LOD%d Requested but is a generated LOD - Falling Back to LOD%d"), LODint, 0))
82       Записывает в ValidEditingLOD значение EMeshLODIdentifier::LOD0
87 Возвращает ValidEditingLOD
```

<a id="sym-675485"></a>

## UStaticMeshReadOnlyToolTarget::GetAvailableLODs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 90 · function

```
TArray<EMeshLODIdentifier> UStaticMeshReadOnlyToolTarget::GetAvailableLODs(bool bSkipAutoGenerated) const
```

AST · строки 90–93

```
92 Возвращает GetAvailableLODs(StaticMesh.Get(), bSkipAutoGenerated)
```

<a id="sym-675486"></a>

## UStaticMeshReadOnlyToolTarget::GetAvailableLODs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 95 · function

```
TArray<EMeshLODIdentifier> UStaticMeshReadOnlyToolTarget::GetAvailableLODs(const UStaticMesh * InStaticMesh,bool bSkipAutoGenerated)
```

AST · строки 95–123

```
97 Объявляет — TArray<EMeshLODIdentifier> AvailableLODs;
99 Если (!InStaticMesh)
101   Возвращает AvailableLODs
104 Если (InStaticMesh->IsHiResMeshDescriptionValid())
106   Вызывает AvailableLODs.Add(EMeshLODIdentifier::HiResSource)
108 Объявляет — int32 NumExistingLOD = FMath::Min(8, InStaticMesh->GetNumSourceModels());
109 Цикл — for (int32 LOD = 0; LOD < NumExistingLOD; ++LOD)
111   Если (bSkipAutoGenerated)
114     Если (!InStaticMesh->GetSourceModel(LOD).IsSourceModelInitialized())
116       Переходит к следующей итерации — continue;
119   Вызывает AvailableLODs.Add((EMeshLODIdentifier)LOD)
122 Возвращает AvailableLODs
```

<a id="sym-675487"></a>

## UStaticMeshReadOnlyToolTarget::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 126 · function

```
bool UStaticMeshReadOnlyToolTarget::IsValid() const
```

AST · строки 126–133

```
128 Если (UStaticMesh* Mesh = StaticMesh.Get())
130   Возвращает ::IsValid(Mesh) && !Mesh->IsUnreachable() && Mesh->IsValidLowLevel()
132 Возвращает false
```

<a id="sym-675488"></a>

## UStaticMeshReadOnlyToolTarget::HasNonGeneratedLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 135 · function

```
bool UStaticMeshReadOnlyToolTarget::HasNonGeneratedLOD(const UStaticMesh * StaticMeshIn,EMeshLODIdentifier MeshLOD)
```

AST · строки 135–175

```
137 Если (!StaticMeshIn)
139   Возвращает false
145 Если (StaticMeshIn->IsCompiling())
147   Возвращает false
150 Если (MeshLOD == EMeshLODIdentifier::Default)
152   Записывает в MeshLOD значение EMeshLODIdentifier::LOD0
154 Если (MeshLOD == EMeshLODIdentifier::HiResSource)
156   Возвращает StaticMeshIn->IsHiResMeshDescriptionValid()
158 Объявляет — const int32 NumExistingLOD = FMath::Min(8, StaticMeshIn->GetNumSourceModels());
159 Если (MeshLOD == EMeshLODIdentifier::MaxQuality)
161   Объявляет — const bool bHasHiRes = StaticMeshIn->IsHiResMeshDescriptionValid();
162   Объявляет — const bool bHasLOD0 = (NumExistingLOD > 0) ? StaticMeshIn->GetSourceModel(0).IsSourceModelInitialized() : false;
163   Возвращает (bHasHiRes || bHasLOD0)
165 Иначе
167   Объявляет — const int32 LODint = static_cast<int32>(MeshLOD);
168   Если (LODint >= NumExistingLOD)
170     Возвращает false
173   Возвращает StaticMeshIn->GetSourceModel(LODint).IsSourceModelInitialized()
```

<a id="sym-675489"></a>

## UStaticMeshReadOnlyToolTarget::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 177 · function

```
int32 UStaticMeshReadOnlyToolTarget::GetNumMaterials() const
```

AST · строки 177–180

```
179 Возвращает ensure(IsValid()) ? StaticMesh->GetStaticMaterials().Num() : 0
```

<a id="sym-675490"></a>

## UStaticMeshReadOnlyToolTarget::GetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 182 · function

```
UMaterialInterface * UStaticMeshReadOnlyToolTarget::GetMaterial(int32 MaterialIndex) const
```

AST · строки 182–185

```
184 Возвращает ensure(IsValid()) ? StaticMesh->GetMaterial(MaterialIndex) : nullptr
```

<a id="sym-675491"></a>

## UStaticMeshReadOnlyToolTarget::GetMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 187 · function

```
void UStaticMeshReadOnlyToolTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bPreferAssetMaterials) const
```

AST · строки 187–192

```
189 Если (!ensure(IsValid()))
189   Завершает вызов без значения
191 Вызывает GetMaterialSet(StaticMesh.Get(), MaterialSetOut, bPreferAssetMaterials)
```

<a id="sym-675492"></a>

## UStaticMeshReadOnlyToolTarget::GetMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 194 · function

```
void UStaticMeshReadOnlyToolTarget::GetMaterialSet(const UStaticMesh * StaticMeshIn,FComponentMaterialSet & MaterialSetOut,bool bPreferAssetMaterials)
```

AST · строки 194–203

```
197 Объявляет — int32 NumMaterials = StaticMeshIn->GetStaticMaterials().Num();
198 Вызывает MaterialSetOut.Materials.SetNum(NumMaterials)
199 Цикл — for (int32 k = 0; k < NumMaterials; ++k)
201   Записывает в MaterialSetOut.Materials[k] значение StaticMeshIn->GetMaterial(k)
```

<a id="sym-675493"></a>

## UStaticMeshReadOnlyToolTarget::CommitMaterialSetUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 205 · function

```
bool UStaticMeshReadOnlyToolTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

AST · строки 205–210

```
207 Если (!ensure(IsValid()))
207   Возвращает false
209 Возвращает CommitMaterialSetUpdate(StaticMesh.Get(), MaterialSet, bApplyToAsset)
```

<a id="sym-675494"></a>

## UStaticMeshReadOnlyToolTarget::CommitMaterialSetUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 212 · function

```
bool UStaticMeshReadOnlyToolTarget::CommitMaterialSetUpdate(UStaticMesh * StaticMeshIn,const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

AST · строки 212–260

```
215 Если (!bApplyToAsset)
217   Возвращает false
220 Если (StaticMeshIn->GetPathName().StartsWith(TEXT("/Engine/")))
222   Вызывает UE_LOGF(LogTemp, Warning, "CANNOT MODIFY BUILT-IN ENGINE ASSET %ls", *StaticMeshIn->GetPathName())
223   Возвращает false
227 Объявляет — TArray<UMaterialInterface*> FilteredMaterials = MaterialSet.Materials;
228 Цикл — for (int32 k = 0; k < FilteredMaterials.Num(); ++k)
230   Объявляет — FString AssetPath = FilteredMaterials[k]->GetPathName();
231   Если (AssetPath.StartsWith(TEXT("/MeshModelingToolsetExp/")))
233     Записывает в FilteredMaterials[k] значение UMaterial::GetDefaultMaterial(MD_Surface)
238 Вызывает FlushRenderingCommands()
241 Вызывает StaticMeshIn->SetFlags(RF_Transactional)
243 Вызывает StaticMeshIn->Modify()
245 Объявляет — int NewNumMaterials = FilteredMaterials.Num();
246 Если (NewNumMaterials != StaticMeshIn->GetStaticMaterials().Num())
248   Вызывает StaticMeshIn->GetStaticMaterials().SetNum(NewNumMaterials)
250 Цикл — for (int k = 0; k < NewNumMaterials; ++k)
252   Если (StaticMeshIn->GetMaterial(k) != FilteredMaterials[k])
254     Вызывает StaticMeshIn->SetMaterial(k, FilteredMaterials[k])
258 Вызывает UE::ToolTarget::Internal::PostEditChangeWithConditionalUndo(StaticMeshIn)
259 Возвращает true
```

<a id="sym-675495"></a>

## UStaticMeshReadOnlyToolTarget::GetMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 262 · function

```
const FMeshDescription * UStaticMeshReadOnlyToolTarget::GetMeshDescription(const FGetMeshParameters & GetMeshParams)
```

AST · строки 262–276

```
264 Если (ensure(IsValid()))
266   Объявляет — EMeshLODIdentifier UseLOD = EditingLOD;
267   Если (GetMeshParams.bHaveRequestLOD)
269     Записывает в UseLOD значение GetValidEditingLOD(StaticMesh.Get(), GetMeshParams.RequestLOD)
270     Вызывает ensure(UseLOD == GetMeshParams.RequestLOD)
273   Возвращает GetMeshDescriptionWithScaleApplied(StaticMesh.Get(), (int32)UseLOD, CachedMeshDescriptions)
275 Возвращает nullptr
```

<a id="sym-675496"></a>

## UStaticMeshReadOnlyToolTarget::GetPolygonGroupToMaterialIndexMap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 278 · function

```
TArray<int32> UStaticMeshReadOnlyToolTarget::GetPolygonGroupToMaterialIndexMap() const
```

AST · строки 278–285

```
280 Если (IsValid())
282   Возвращает UStaticMeshReadOnlyToolTarget::MapSectionToMaterialID(StaticMesh.Get(), EditingLOD)
284 Возвращает TArray<int32>()
```

<a id="sym-675497"></a>

## UStaticMeshReadOnlyToolTarget::MapSectionToMaterialID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 287 · function

```
TArray<int32> UStaticMeshReadOnlyToolTarget::MapSectionToMaterialID(const UStaticMesh * Mesh,EMeshLODIdentifier EditingLOD)
```

AST · строки 287–306

```
289 Объявляет — UE::Conversion::EMeshLODType LODType = [EditingLOD]() { switch (EditingLOD) { case EMeshLODIdentifier::MaxQuality: return UE::Conversion::EMeshLODType::MaxAvailable; case EMeshLODIdentifier::HiResSource: return UE::Conversion::EMeshLODType::HiResSourceModel; default: return UE::Conversion::EMeshLODType::SourceModel; } }();
300 Объявляет — int32 UseLOD = (int32)EditingLOD;
301 Если (UseLOD > 7)
303   Записывает в UseLOD значение 0
305 Возвращает UE::Conversion::GetPolygonGroupToMaterialIndexMap(Mesh, LODType, UseLOD)
```

<a id="sym-675498"></a>

## UStaticMeshReadOnlyToolTarget::MapSectionToMaterialID::__anonc9f29c470102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 289 · function

```
UStaticMeshReadOnlyToolTarget::MapSectionToMaterialID::__anonc9f29c470102()
```

Лямбда AST · строки 289–299

```
289 Захват лямбды — [EditingLOD]
290 Выбор ветви — switch (EditingLOD)
292   Ветка EMeshLODIdentifier::MaxQuality
293     Возвращает UE::Conversion::EMeshLODType::MaxAvailable
294   Ветка EMeshLODIdentifier::HiResSource
295     Возвращает UE::Conversion::EMeshLODType::HiResSourceModel
296   Ветка default
297     Возвращает UE::Conversion::EMeshLODType::SourceModel
```

<a id="sym-675499"></a>

## UStaticMeshReadOnlyToolTarget::GetMeshDescriptionWithScaleApplied

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 308 · function

```
const FMeshDescription * UStaticMeshReadOnlyToolTarget::GetMeshDescriptionWithScaleApplied(const UStaticMesh * StaticMesh,int32 UseLOD,FMeshDescriptionCache & CachedMeshDescriptions,const FGetMeshDescriptionOptions & Options)
```

AST · строки 308–385

```
311 Объявляет — static const FMeshDescription EmptyMeshDescription = [] { FMeshDescription MD; FStaticMeshAttributes(MD).Register(); return MD; }();
318 Если (!StaticMesh)
320   Возвращает &EmptyMeshDescription
323 Объявляет — FMeshDescription* FoundMeshDescription = nullptr;
324 Объявляет — TOptional<FMeshBuildSettings> FoundBuildSettings;
325 Если (UseLOD == (int32)EMeshLODIdentifier::HiResSource)
327   Записывает в FoundMeshDescription значение StaticMesh->GetHiResMeshDescription()
328   Записывает в FoundBuildSettings значение StaticMesh->GetHiResSourceModel().BuildSettings
330 Иначе
332   Записывает в FoundMeshDescription значение StaticMesh->GetMeshDescription(UseLOD)
333   Если (FoundMeshDescription)
335     Записывает в FoundBuildSettings значение StaticMesh->GetSourceModel(UseLOD).BuildSettings
340 Если (FoundBuildSettings)
342   Обновляет FoundBuildSettings->bRecomputeNormals операцией &= с Options.bAllowRecomputeNormals
343   Обновляет FoundBuildSettings->bRecomputeTangents операцией &= с Options.bAllowRecomputeTangents
346 Если (CachedMeshDescriptions.Contains(UseLOD))
348   Если (CachedMeshDescriptions[UseLOD].Source == FoundMeshDescription)
350     Возвращает CachedMeshDescriptions[UseLOD].Copy.Get()
352   Иначе
354     Вызывает CachedMeshDescriptions.Remove(UseLOD)
358 Если (FoundMeshDescription)
360   Объявляет — bool bNeedsBuildScale = !FoundBuildSettings->BuildScale3D.Equals(FVector::OneVector);
361   Объявляет — bool bNeedsNormalTangent = FoundBuildSettings->bRecomputeNormals || FoundBuildSettings->bRecomputeTangents;
363   Если (bNeedsBuildScale || bNeedsNormalTangent)
365     Объявляет — FCachedMeshDescription& Cache = CachedMeshDescriptions.Emplace(UseLOD);
366     Записывает в Cache.Source значение FoundMeshDescription
367     Записывает в Cache.Copy значение MakeUnique<FMeshDescription>(*FoundMeshDescription)
369     Если (bNeedsBuildScale)
371       Объявляет — FTransform ScaleTransform = FTransform::Identity;
372       Вызывает ScaleTransform.SetScale3D(FoundBuildSettings->BuildScale3D)
373       Вызывает FStaticMeshOperations::ApplyTransform(*Cache.Copy, ScaleTransform, true)
375     Если (bNeedsNormalTangent)
377       Вызывает UE::MeshDescription::InitializeAutoGeneratedAttributes(*Cache.Copy, FoundBuildSettings.GetPtrOrNull())
380     Записывает в FoundMeshDescription значение Cache.Copy.Get()
384 Возвращает (FoundMeshDescription != nullptr) ? FoundMeshDescription : &EmptyMeshDescription
```

<a id="sym-675500"></a>

## UStaticMeshReadOnlyToolTarget::GetMeshDescriptionWithScaleApplied::__anonc9f29c470202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 312 · function

```
UStaticMeshReadOnlyToolTarget::GetMeshDescriptionWithScaleApplied::__anonc9f29c470202
```

Лямбда AST · строки 312–316

```
311 Захват лямбды — []
313 Объявляет — FMeshDescription MD;
314 Вызывает FStaticMeshAttributes(MD).Register()
315 Возвращает MD
```

<a id="sym-675501"></a>

## UStaticMeshReadOnlyToolTarget::GetEmptyMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 387 · function

```
FMeshDescription UStaticMeshReadOnlyToolTarget::GetEmptyMeshDescription()
```

AST · строки 387–393

```
389 Объявляет — FMeshDescription EmptyMeshDescription;
390 Объявляет — FStaticMeshAttributes Attributes(EmptyMeshDescription);
391 Вызывает Attributes.Register()
392 Возвращает EmptyMeshDescription
```

<a id="sym-675502"></a>

## UStaticMeshToolTarget::CommitMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 395 · function

```
void UStaticMeshToolTarget::CommitMeshDescription(const FCommitter & Committer,const FCommitMeshParameters & CommitParams)
```

AST · строки 395–402

```
397 Если (ensure(IsValid()) == false)
397   Завершает вызов без значения
399 Объявляет — EMeshLODIdentifier WriteToLOD = (CommitParams.bHaveTargetLOD && CommitParams.TargetLOD != EMeshLODIdentifier::Default) ? CommitParams.TargetLOD : EditingLOD;
401 Вызывает CommitMeshDescription(StaticMesh.Get(), Committer, WriteToLOD)
```

<a id="sym-675503"></a>

## UStaticMeshToolTarget::CommitMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 404 · function

```
void UStaticMeshToolTarget::CommitMeshDescription(UStaticMesh * StaticMeshIn,const FCommitter & Committer,EMeshLODIdentifier EditingLODIn)
```

AST · строки 404–506

```
406 Объявляет — using namespace StaticMeshToolTargetLocals;
408 Если ( ! ensure(EditingLODIn != EMeshLODIdentifier::Default && EditingLODIn != EMeshLODIdentifier::MaxQuality) )
410   Вызывает UE_LOGF(LogGeometry, Warning, "UStaticMeshToolTarget::CommitMeshDescription: invalid Target LOD, must specify explicit LOD")
411   Завершает вызов без значения
413 Если (StaticMeshIn->GetPathName().StartsWith(TEXT("/Engine/")))
415   Вызывает DisplayCriticalWarningMessage(FString::Printf(TEXT("CANNOT MODIFY BUILT-IN ENGINE ASSET %s"), *StaticMeshIn->GetPathName()))
416   Завершает вызов без значения
420 Вызывает FlushRenderingCommands()
423 Вызывает StaticMeshIn->SetFlags(RF_Transactional)
425 Вызывает StaticMeshIn->Modify()
427 Объявляет — FMeshDescription* UpdateMeshDescription = nullptr;
428 Если (EditingLODIn == EMeshLODIdentifier::HiResSource)
430   Записывает в UpdateMeshDescription значение StaticMeshIn->GetHiResMeshDescription()
431   Если (UpdateMeshDescription == nullptr)
433     Записывает в UpdateMeshDescription значение StaticMeshIn->CreateHiResMeshDescription()
436 Иначе
438   Объявляет — int32 UseLODIndex = static_cast<int32>(EditingLODIn);
439   Если (StaticMeshIn->GetNumSourceModels() < UseLODIndex+1)
441     Вызывает StaticMeshIn->SetNumSourceModels(UseLODIndex+1)
444   Записывает в UpdateMeshDescription значение StaticMeshIn->GetMeshDescription(UseLODIndex)
445   Если (UpdateMeshDescription == nullptr)
447     Записывает в UpdateMeshDescription значение StaticMeshIn->CreateMeshDescription(UseLODIndex)
452 Объявляет — UE::MeshDescription::FStaticMeshBuildSettingChange SettingsChange;
453 Записывает в SettingsChange.AutoGeneratedNormals значение UE::MeshDescription::EBuildSettingBoolChange::Disable
454 Если (static_cast<int32>(EditingLODIn) <= (int32)EMeshLODIdentifier::LOD7)
456   Вызывает UE::MeshDescription::ConfigureBuildSettings(StaticMeshIn, static_cast<int32>(EditingLODIn), SettingsChange)
460 Объявляет — FVector BuildScale = FVector::OneVector;
461 Если (EditingLODIn == EMeshLODIdentifier::HiResSource)
463   Вызывает StaticMeshIn->ModifyHiResMeshDescription()
464   Записывает в BuildScale значение StaticMeshIn->GetHiResSourceModel().BuildSettings.BuildScale3D
466 Иначе
468   Вызывает StaticMeshIn->ModifyMeshDescription((int32)EditingLODIn)
469   Если (StaticMeshIn->IsSourceModelValid((int32)EditingLODIn))
471     Записывает в BuildScale значение StaticMeshIn->GetSourceModel((int32)EditingLODIn).BuildSettings.BuildScale3D
475 Объявляет — FCommitterParams CommitterParams;
476 Записывает в CommitterParams.MeshDescriptionOut значение UpdateMeshDescription
478 Вызывает Committer(CommitterParams)
479 Если (!BuildScale.Equals(FVector::OneVector))
481   Объявляет — FTransform InverseBuildScaleTransform = FTransform::Identity;
482   Объявляет — FVector InverseBuildScale;
484   Цикл — for (int32 Idx = 0; Idx < 3; ++Idx)
486     Записывает в InverseBuildScale[Idx] значение FMath::IsNearlyZero(BuildScale[Idx], FMathd::Epsilon) ? 1.0 : 1.0 / BuildScale[Idx]
488   Вызывает InverseBuildScaleTransform.SetScale3D(InverseBuildScale)
489   Вызывает FStaticMeshOperations::ApplyTransform(*UpdateMeshDescription, InverseBuildScaleTransform, true)
492 Если (EditingLODIn == EMeshLODIdentifier::HiResSource)
494   Вызывает StaticMeshIn->CommitHiResMeshDescription()
496 Иначе
498   Вызывает StaticMeshIn->CommitMeshDescription((int32)EditingLODIn)
501   Объявляет — FStaticMeshSourceModel& ThisSourceModel = StaticMeshIn->GetSourceModel((int32)EditingLODIn);
502   Вызывает ThisSourceModel.ResetReductionSetting()
505 Вызывает UE::ToolTarget::Internal::PostEditChangeWithConditionalUndo(StaticMeshIn)
```

<a id="sym-675504"></a>

## UStaticMeshReadOnlyToolTarget::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 508 · function

```
FDynamicMesh3 UStaticMeshReadOnlyToolTarget::GetDynamicMesh()
```

Возвращает результат GetDynamicMeshViaMeshDescription с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–511

```
510 Возвращает GetDynamicMeshViaMeshDescription(*this)
```

<a id="sym-675505"></a>

## UStaticMeshReadOnlyToolTarget::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 513 · function

```
FDynamicMesh3 UStaticMeshReadOnlyToolTarget::GetDynamicMesh(const FGetMeshParameters & InGetMeshParams)
```

Возвращает результат GetDynamicMeshViaMeshDescription с аргументами *this, InGetMeshParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–516

```
515 Возвращает GetDynamicMeshViaMeshDescription(*this, InGetMeshParams)
```

<a id="sym-675506"></a>

## UStaticMeshToolTarget::CommitDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 518 · function

```
void UStaticMeshToolTarget::CommitDynamicMesh(const FDynamicMesh3 & Mesh,const FDynamicMeshCommitInfo & CommitInfo)
```

AST · строки 518–522

```
520 Объявляет — FMeshDescription CurrentMeshDescription = *GetMeshDescription();
521 Вызывает CommitDynamicMeshViaMeshDescription(MoveTemp(CurrentMeshDescription), *this, Mesh, CommitInfo)
```

<a id="sym-675507"></a>

## UStaticMeshReadOnlyToolTarget::GetStaticMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 525 · function

```
UStaticMesh * UStaticMeshReadOnlyToolTarget::GetStaticMesh() const
```

AST · строки 525–528

```
527 Возвращает IsValid() ? StaticMesh.Get() : nullptr
```

<a id="sym-675508"></a>

## UStaticMeshToolTargetFactory::CanBuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 533 · function

```
bool UStaticMeshToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements) const
```

AST · строки 533–551

```
535 Объявляет — const UStaticMesh* StaticMesh = GetValid(Cast<UStaticMesh>(SourceObject));
536 Объявляет — bool bValid = StaticMesh && !StaticMesh->IsUnreachable() && StaticMesh->IsValidLowLevel() && !StaticMesh->GetOutermost()->bIsCookedForEditor && UStaticMeshToolTarget::HasNonGeneratedLOD(StaticMesh, EditingLOD);
539 Если (!bValid)
541   Возвращает false
543 Если (CanWriteToSource(SourceObject))
545   Возвращает Requirements.AreSatisfiedBy(UStaticMeshToolTarget::StaticClass())
547 Иначе
549   Возвращает Requirements.AreSatisfiedBy(UStaticMeshReadOnlyToolTarget::StaticClass())
```

<a id="sym-675509"></a>

## UStaticMeshToolTargetFactory::BuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 553 · function

```
UToolTarget * UStaticMeshToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements)
```

AST · строки 553–569

```
555 Объявляет — UStaticMeshReadOnlyToolTarget* Target;
556 Если (CanWriteToSource(SourceObject))
558   Записывает в Target значение NewObject<UStaticMeshToolTarget>()
560 Иначе
562   Записывает в Target значение NewObject<UStaticMeshReadOnlyToolTarget>()
564 Записывает в Target->StaticMesh значение Cast<UStaticMesh>(SourceObject)
565 Вызывает Target->SetEditingLOD(EditingLOD)
566 Вызывает checkSlow(Target->StaticMesh.IsValid() && Requirements.AreSatisfiedBy(Target))
568 Возвращает Target
```

<a id="sym-675510"></a>

## UStaticMeshToolTargetFactory::SetActiveEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 572 · function

```
void UStaticMeshToolTargetFactory::SetActiveEditingLOD(EMeshLODIdentifier NewEditingLOD)
```

Выполняет присваивание EditingLOD из NewEditingLOD. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 572–575

```
574 Записывает в EditingLOD значение NewEditingLOD
```

<a id="sym-675511"></a>

## UStaticMeshToolTargetFactory::CanWriteToSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/StaticMeshToolTarget.cpp, строка 578 · function

```
bool UStaticMeshToolTargetFactory::CanWriteToSource(const UObject * SourceObject)
```

AST · строки 578–585

```
580 Если (const UStaticMesh* StaticMesh = GetValid(Cast<UStaticMesh>(SourceObject)))
582   Возвращает !StaticMesh->GetPathName().StartsWith(TEXT("/Engine/"))
584 Возвращает false
```

<a id="sym-675512"></a>

## FVolumeComponentTarget::FVolumeComponentTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/VolumeComponentTarget.cpp, строка 18 · function

```
FVolumeComponentTarget::FVolumeComponentTarget(UPrimitiveComponent * Component)
```

AST · строки 18–27

```
19 Инициализирует — : FPrimitiveComponentTarget(Cast<UBrushComponent>(Component))
22 Записывает в VolumeToMeshOptions.bInWorldSpace значение false
23 Записывает в VolumeToMeshOptions.bSetGroups значение true
24 Записывает в VolumeToMeshOptions.bMergeVertices значение true
25 Записывает в VolumeToMeshOptions.bAutoRepairMesh значение false
26 Записывает в VolumeToMeshOptions.bOptimizeMesh значение true
```

<a id="sym-675513"></a>

## FVolumeComponentTarget::GetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/VolumeComponentTarget.cpp, строка 29 · function

```
FMeshDescription * FVolumeComponentTarget::GetMesh()
```

AST · строки 29–61

```
31 Если (!ConvertedMeshDescription.IsValid())
33   Объявляет — UBrushComponent* BrushComponent = Cast<UBrushComponent>(Component);
34   Если (!BrushComponent)
36     Возвращает nullptr
38   Объявляет — AVolume* Volume = Cast<AVolume>(BrushComponent->GetOwner());
39   Если (!Volume)
41     Возвращает nullptr
50   Объявляет — FDynamicMesh3 DynamicMesh;
51   Вызывает UE::Conversion::VolumeToDynamicMesh(Volume, DynamicMesh, GetVolumeToMeshOptions())
52   Вызывает FMeshNormals::InitializeMeshToPerTriangleNormals(&DynamicMesh)
54   Записывает в ConvertedMeshDescription значение MakeUnique<FMeshDescription>()
55   Объявляет — FStaticMeshAttributes Attributes(*ConvertedMeshDescription);
56   Вызывает Attributes.Register()
57   Объявляет — FDynamicMeshToMeshDescription Converter;
58   Вызывает Converter.Convert(&DynamicMesh, *ConvertedMeshDescription)
60 Возвращает ConvertedMeshDescription.Get()
```

<a id="sym-675514"></a>

## FVolumeComponentTarget::GetMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/VolumeComponentTarget.cpp, строка 63 · function

```
void FVolumeComponentTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bAssetMaterials) const
```

AST · строки 63–76

```
65 Вызывает MaterialSetOut.Materials.Reset()
66 Если (IsValid() == false)
68   Завершает вызов без значения
71 Объявляет — UMaterialInterface* Material = ToolSetupUtil::GetDefaultEditVolumeMaterial();
72 Если (Material)
74   Вызывает MaterialSetOut.Materials.Add(Material)
```

<a id="sym-675515"></a>

## FVolumeComponentTarget::HasSameSourceData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/VolumeComponentTarget.cpp, строка 78 · function

```
bool FVolumeComponentTarget::HasSameSourceData(const FPrimitiveComponentTarget & OtherTarget) const
```

AST · строки 78–87

```
80 Если (IsValid())
82   Объявляет — const UBrushComponent* BrushComponent = Cast<UBrushComponent>(Component);
83   Объявляет — const UBrushComponent* OtherBrushComponent = Cast<UBrushComponent>(OtherTarget.Component);
84   Возвращает BrushComponent && BrushComponent == OtherBrushComponent
86 Возвращает false
```

<a id="sym-675516"></a>

## FVolumeComponentTarget::CommitMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/VolumeComponentTarget.cpp, строка 89 · function

```
void FVolumeComponentTarget::CommitMesh(const FCommitter & Committer)
```

AST · строки 89–114

```
91 Вызывает check(IsValid())
93 Объявляет — UBrushComponent* BrushComponent = Cast<UBrushComponent>(Component);
94 Вызывает check(BrushComponent)
95 Объявляет — AVolume* Volume = Cast<AVolume>(BrushComponent->GetOwner());
96 Вызывает check(Volume)
98 Объявляет — FCommitParams CommitParams;
99 Записывает в CommitParams.MeshDescription значение ConvertedMeshDescription.Get()
100 Вызывает Committer(CommitParams)
105 Объявляет — FDynamicMesh3 DynamicMesh;
106 Объявляет — FMeshDescriptionToDynamicMesh Converter;
107 Вызывает Converter.Convert(ConvertedMeshDescription.Get(), DynamicMesh)
109 Объявляет — FTransform Transform = GetWorldTransform();
110 Вызывает UE::Conversion::DynamicMeshToVolume(DynamicMesh, Volume)
112 Вызывает Volume->SetActorTransform(Transform)
113 Вызывает Volume->PostEditChange()
```

<a id="sym-675517"></a>

## FVolumeComponentTargetFactory::CanBuild

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/VolumeComponentTarget.cpp, строка 116 · function

```
bool FVolumeComponentTargetFactory::CanBuild(UActorComponent * Component)
```

AST · строки 116–123

```
118 Если (UBrushComponent* BrushComponent = Cast<UBrushComponent>(Component))
120   Возвращает Cast<AVolume>(BrushComponent->GetOwner()) != nullptr
122 Возвращает false
```

<a id="sym-675518"></a>

## FVolumeComponentTargetFactory::Build

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/VolumeComponentTarget.cpp, строка 125 · function

```
TUniquePtr<FPrimitiveComponentTarget> FVolumeComponentTargetFactory::Build(UPrimitiveComponent * Component)
```

AST · строки 125–139

```
127 Объявляет — UBrushComponent* VolumeBrushComponent = Cast<UBrushComponent>(Component);
128 Если (!VolumeBrushComponent)
130   Возвращает {}
132 Объявляет — AVolume* Volume = Cast<AVolume>(VolumeBrushComponent->GetOwner());
133 Если (!Volume)
135   Возвращает {}
138 Возвращает TUniquePtr<FPrimitiveComponentTarget> { new FVolumeComponentTarget(Component) }
```

<a id="sym-675519"></a>

## UVolumeComponentToolTarget::UVolumeComponentToolTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/VolumeComponentToolTarget.cpp, строка 25 · function

```
UVolumeComponentToolTarget::UVolumeComponentToolTarget()
```

AST · строки 25–38

```
28 Записывает в VolumeToMeshOptions.bInWorldSpace значение false
29 Записывает в VolumeToMeshOptions.bSetGroups значение true
30 Записывает в VolumeToMeshOptions.bMergeVertices значение true
35 Записывает в VolumeToMeshOptions.bAutoRepairMesh значение false
37 Записывает в VolumeToMeshOptions.bOptimizeMesh значение true
```

<a id="sym-675520"></a>

## UVolumeComponentToolTarget::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/VolumeComponentToolTarget.cpp, строка 40 · function

```
int32 UVolumeComponentToolTarget::GetNumMaterials() const
```

AST · строки 40–43

```
42 Возвращает IsValid() ? 1 : 0
```

<a id="sym-675521"></a>

## UVolumeComponentToolTarget::GetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/VolumeComponentToolTarget.cpp, строка 45 · function

```
UMaterialInterface * UVolumeComponentToolTarget::GetMaterial(int32 MaterialIndex) const
```

AST · строки 45–53

```
47 Если (!IsValid() || MaterialIndex > 0)
49   Возвращает nullptr
52 Возвращает ToolSetupUtil::GetDefaultEditVolumeMaterial()
```

<a id="sym-675522"></a>

## UVolumeComponentToolTarget::GetMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/VolumeComponentToolTarget.cpp, строка 55 · function

```
void UVolumeComponentToolTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bPreferAssetMaterials) const
```

AST · строки 55–68

```
57 Вызывает MaterialSetOut.Materials.Reset()
58 Если (IsValid() == false)
60   Завершает вызов без значения
63 Объявляет — UMaterialInterface* Material = ToolSetupUtil::GetDefaultEditVolumeMaterial();
64 Если (Material)
66   Вызывает MaterialSetOut.Materials.Add(Material)
```

<a id="sym-675523"></a>

## UVolumeComponentToolTarget::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/VolumeComponentToolTarget.cpp, строка 70 · function

```
FDynamicMesh3 UVolumeComponentToolTarget::GetDynamicMesh()
```

AST · строки 70–87

```
72 Объявляет — UBrushComponent* BrushComponent = Cast<UBrushComponent>(Component);
73 Если (!BrushComponent)
75   Возвращает nullptr
77 Объявляет — AVolume* Volume = Cast<AVolume>(BrushComponent->GetOwner());
78 Если (!Volume)
80   Возвращает nullptr
83 Объявляет — FDynamicMesh3 DynamicMesh;
84 Вызывает UE::Conversion::VolumeToDynamicMesh(Volume, DynamicMesh, GetVolumeToMeshOptions())
86 Возвращает DynamicMesh
```

<a id="sym-675524"></a>

## UVolumeComponentToolTarget::CommitDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/VolumeComponentToolTarget.cpp, строка 89 · function

```
void UVolumeComponentToolTarget::CommitDynamicMesh(const UE::Geometry::FDynamicMesh3 & Mesh,const FDynamicMeshCommitInfo &)
```

AST · строки 89–108

```
91 Вызывает check(IsValid())
93 Объявляет — UBrushComponent* BrushComponent = Cast<UBrushComponent>(Component);
94 Вызывает check(BrushComponent)
95 Объявляет — AVolume* Volume = Cast<AVolume>(BrushComponent->GetOwner());
96 Вызывает check(Volume)
98 Объявляет — FTransform Transform = GetWorldTransform();
100 Объявляет — UE::Conversion::FMeshToVolumeOptions ConversionOptions;
101 Записывает в ConversionOptions.bAutoSimplify значение true
102 Записывает в ConversionOptions.MaxTriangles значение FMath::Max(1, CVarModelingMaxVolumeTriangleCount.GetValueOnGameThread())
103 Вызывает UE::Conversion::DynamicMeshToVolume(Mesh, Volume, ConversionOptions)
105 Вызывает Volume->SetActorTransform(Transform)
107 Вызывает UE::ToolTarget::Internal::PostEditChangeWithConditionalUndo(Volume)
```

<a id="sym-675525"></a>

## UVolumeComponentToolTarget::GetMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/VolumeComponentToolTarget.cpp, строка 110 · function

```
const FMeshDescription * UVolumeComponentToolTarget::GetMeshDescription(const FGetMeshParameters & GetMeshParams)
```

AST · строки 110–128

```
112 Если (!ConvertedMeshDescription.IsValid())
118   Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> DynamicMesh = MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(GetDynamicMesh());
121   Записывает в ConvertedMeshDescription значение MakeShared<FMeshDescription, ESPMode::ThreadSafe>()
122   Объявляет — FStaticMeshAttributes Attributes(*ConvertedMeshDescription);
123   Вызывает Attributes.Register()
124   Объявляет — FDynamicMeshToMeshDescription Converter;
125   Вызывает Converter.Convert(DynamicMesh.Get(), *ConvertedMeshDescription)
127 Возвращает ConvertedMeshDescription.Get()
```

<a id="sym-675526"></a>

## UVolumeComponentToolTarget::GetEmptyMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/VolumeComponentToolTarget.cpp, строка 130 · function

```
FMeshDescription UVolumeComponentToolTarget::GetEmptyMeshDescription()
```

AST · строки 130–139

```
135 Объявляет — FMeshDescription EmptyMeshDescription;
136 Объявляет — FStaticMeshAttributes Attributes(EmptyMeshDescription);
137 Вызывает Attributes.Register()
138 Возвращает EmptyMeshDescription
```

<a id="sym-675527"></a>

## UVolumeComponentToolTarget::CommitMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/VolumeComponentToolTarget.cpp, строка 141 · function

```
void UVolumeComponentToolTarget::CommitMeshDescription(const FCommitter & Committer,const FCommitMeshParameters & CommitMeshParams)
```

AST · строки 141–164

```
144 Вызывает check(IsValid())
147 Если (!ConvertedMeshDescription.IsValid())
149   Записывает в ConvertedMeshDescription значение MakeShared<FMeshDescription, ESPMode::ThreadSafe>()
150   Объявляет — FStaticMeshAttributes Attributes(*ConvertedMeshDescription);
151   Вызывает Attributes.Register()
153 Объявляет — FCommitterParams CommitParams;
154 Записывает в CommitParams.MeshDescriptionOut значение ConvertedMeshDescription.Get()
155 Вызывает Committer(CommitParams)
159 Объявляет — FDynamicMesh3 DynamicMesh;
160 Объявляет — FMeshDescriptionToDynamicMesh Converter;
161 Вызывает Converter.Convert(ConvertedMeshDescription.Get(), DynamicMesh)
163 Вызывает CommitDynamicMesh(DynamicMesh)
```

<a id="sym-675528"></a>

## UVolumeComponentToolTarget::GetBodySetup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/VolumeComponentToolTarget.cpp, строка 166 · function

```
UBodySetup * UVolumeComponentToolTarget::GetBodySetup() const
```

AST · строки 166–173

```
168 Если (UBrushComponent* BrushComponent = Cast<UBrushComponent>(Component))
170   Возвращает BrushComponent->GetBodySetup()
172 Возвращает nullptr
```

<a id="sym-675529"></a>

## UVolumeComponentToolTargetFactory::CanBuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/VolumeComponentToolTarget.cpp, строка 178 · function

```
bool UVolumeComponentToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements) const
```

AST · строки 178–187

```
180 Объявляет — UBrushComponent* BrushComponent = Cast<UBrushComponent>(SourceObject);
181 Если (!BrushComponent)
183   Возвращает false
186 Возвращает Cast<AVolume>(BrushComponent->GetOwner()) && Requirements.AreSatisfiedBy(UVolumeComponentToolTarget::StaticClass())
```

<a id="sym-675530"></a>

## UVolumeComponentToolTargetFactory::BuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Private/ToolTargets/VolumeComponentToolTarget.cpp, строка 189 · function

```
UToolTarget * UVolumeComponentToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements)
```

AST · строки 189–198

```
191 Объявляет — UVolumeComponentToolTarget* Target = NewObject<UVolumeComponentToolTarget>();
192 Вызывает Target->InitializeComponent(Cast<UBrushComponent>(SourceObject))
194 Вызывает checkSlow(Target->Component.IsValid() && Requirements.AreSatisfiedBy(Target) && Cast<AVolume>(Cast<UBrushComponent>(SourceObject)->GetOwner()))
197 Возвращает Target
```

<a id="sym-675531"></a>

## UE::AssetUtils::CreateDuplicateMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/AssetUtils/CreateMaterialUtil.h, строка 57 · prototype

```
ECreateMaterialResult UE::AssetUtils::CreateDuplicateMaterial(UMaterialInterface * BaseMaterial,FMaterialAssetOptions & Options,FMaterialAssetResults & ResultsOut)
```

[Разбор связанной реализации](symbols-0676.md#sym-675261)

Комментарий исходника

```
Create a new UMaterial Asset by duplicating the parent UMaterial of BaseMaterial
@param Options defines configuration for the new UMaterial Asset
@param ResultsOut new UMaterial is returned here
@return Ok, or error flag if some part of the creation process failed. On failure, no Asset is created.
```

<a id="sym-675532"></a>

## UE::AssetUtils::CreateDerivedMaterialInstance

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/AssetUtils/CreateMaterialUtil.h, строка 70 · prototype

```
ECreateMaterialResult UE::AssetUtils::CreateDerivedMaterialInstance(UMaterialInterface * BaseMaterial,FMaterialAssetOptions & Options,FMaterialAssetResults & ResultsOut)
```

[Разбор связанной реализации](symbols-0676.md#sym-675262)

Комментарий исходника

```
Create a new UMaterialInstanceConstant Asset derived from the parent UMaterial of BaseMaterial.
If the input is a UMaterialInstanceConstant, duplicate it to preserve existing parameters/etc
@param Options defines configuration for the new UMaterialInstanceConstant Asset
@param ResultsOut new UMaterialInstanceConstant is returned here
@return Ok, or error flag if some part of the creation process failed. On failure, no Asset is created.
```

<a id="sym-675533"></a>

## UE::AssetUtils::CreateSkeletalMeshAsset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/AssetUtils/CreateSkeletalMeshUtil.h, строка 104 · prototype

```
ECreateSkeletalMeshResult UE::AssetUtils::CreateSkeletalMeshAsset(const FSkeletalMeshAssetOptions & Options,FSkeletalMeshResults & ResultsOut)
```

[Разбор связанной реализации](symbols-0676.md#sym-675263)

Комментарий исходника

```
Create a new UStaticMesh Asset based on the input Options
@param Options defines configuration for the new UStaticMesh Asset
@param ResultsOut new StaticMesh is returned here
@return Ok, or error flag if some part of the creation process failed. On failure, no Asset is created.
```

<a id="sym-675534"></a>

## UE::AssetUtils::CreateStaticMeshAsset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/AssetUtils/CreateStaticMeshUtil.h, строка 128 · prototype

```
ECreateStaticMeshResult UE::AssetUtils::CreateStaticMeshAsset(FStaticMeshAssetOptions & Options,FStaticMeshResults & ResultsOut)
```

[Разбор связанной реализации](symbols-0676.md#sym-675264)

Комментарий исходника

```
Create a new UStaticMesh Asset based on the input Options
@param Options defines configuration for the new UStaticMesh Asset
@param ResultsOut new StaticMesh is returned here
@return Ok, or error flag if some part of the creation process failed. On failure, no Asset is created.
```

<a id="sym-675535"></a>

## UE::AssetUtils::SaveGeneratedTexture2DAsset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/AssetUtils/CreateTexture2DUtil.h, строка 58 · prototype

```
ECreateTexture2DResult UE::AssetUtils::SaveGeneratedTexture2DAsset(UTexture2D * GeneratedTexture,FTexture2DAssetOptions & Options,FTexture2DAssetResults & ResultsOut)
```

[Разбор связанной реализации](symbols-0676.md#sym-675266)

Комментарий исходника

```
Convert a temporary UTexture2D in the Transient package into a serialized Asset
@param Options defines configuration for the new UTexture2D Asset
@param ResultsOut new UTexture2D is returned here
@return Ok, or error flag if some part of the creation process failed. On failure, no Asset is created.
```

<a id="sym-675536"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ConversionUtils/DynamicMeshToVolume.h, строка 16 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-675537"></a>

## UE::Conversion::GetPolygonFaces

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ConversionUtils/DynamicMeshToVolume.h, строка 61 · prototype

```
void UE::Conversion::GetPolygonFaces(const FDynamicMesh3 & InputMesh,const FMeshToVolumeOptions & Options,TArray<FDynamicMeshFace> & FacesOut,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0676.md#sym-675276)

Комментарий исходника

```
Gets an array of face objects that can be used to convert a dynamic mesh to a volume, based on given FMeshToVolumeOptions.
```

<a id="sym-675538"></a>

## UE::Conversion::GetPolygonFaces

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ConversionUtils/DynamicMeshToVolume.h, строка 68 · prototype

```
void UE::Conversion::GetPolygonFaces(const FDynamicMesh3 & InputMesh,TArray<FDynamicMeshFace> & Faces,bool bRespectGroupBoundaries)
```

[Разбор связанной реализации](symbols-0676.md#sym-675279)

Комментарий исходника

```
Gets an array of face objects that can be used to convert a dynamic mesh to a volume. This version tries to
merge coplanar triangles into polygons.
```

<a id="sym-675539"></a>

## UE::Conversion::GetTriangleFaces

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ConversionUtils/DynamicMeshToVolume.h, строка 74 · prototype

```
void UE::Conversion::GetTriangleFaces(const FDynamicMesh3 & InputMesh,TArray<FDynamicMeshFace> & Faces)
```

[Разбор связанной реализации](symbols-0676.md#sym-675281)

Комментарий исходника

```
Gets an array of face objects that can be used to convert a dynamic mesh to a volume. This version makes
each triangle its own face.
```

<a id="sym-675540"></a>

## UE::Conversion::DynamicMeshToVolume

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ConversionUtils/DynamicMeshToVolume.h, строка 79 · prototype

```
void UE::Conversion::DynamicMeshToVolume(const FDynamicMesh3 & InputMesh,AVolume * TargetVolume,const FMeshToVolumeOptions & Options=FMeshToVolumeOptions ())
```

[Разбор связанной реализации](symbols-0676.md#sym-675277)

Комментарий исходника

```
Converts a dynamic mesh to a volume.
```

<a id="sym-675541"></a>

## UE::Conversion::DynamicMeshToVolume

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ConversionUtils/DynamicMeshToVolume.h, строка 81 · prototype

```
void UE::Conversion::DynamicMeshToVolume(const FDynamicMesh3 & InputMesh,TArray<FDynamicMeshFace> & Faces,AVolume * TargetVolume)
```

[Разбор связанной реализации](symbols-0676.md#sym-675278)

<a id="sym-675542"></a>

## UEditorModelingObjectsCreationAPI::CreateMeshObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 37 · prototype

```
UE_API FCreateMeshObjectResult UEditorModelingObjectsCreationAPI::CreateMeshObject(const FCreateMeshObjectParams & CreateMeshParams)
```

[Разбор связанной реализации](symbols-0676.md#sym-675285)

Комментарий исходника

```
UFUNCTION(BlueprintCallable, Category = "Modeling Objects")
```

<a id="sym-675543"></a>

## UEditorModelingObjectsCreationAPI::CreateTextureObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 40 · prototype

```
UE_API FCreateTextureObjectResult UEditorModelingObjectsCreationAPI::CreateTextureObject(const FCreateTextureObjectParams & CreateTexParams)
```

[Разбор связанной реализации](symbols-0676.md#sym-675286)

Комментарий исходника

```
UFUNCTION(BlueprintCallable, Category = "Modeling Objects")
```

<a id="sym-675544"></a>

## UEditorModelingObjectsCreationAPI::CreateMaterialObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 43 · prototype

```
UE_API FCreateMaterialObjectResult UEditorModelingObjectsCreationAPI::CreateMaterialObject(const FCreateMaterialObjectParams & CreateMaterialParams)
```

[Разбор связанной реализации](symbols-0676.md#sym-675287)

Комментарий исходника

```
UFUNCTION(BlueprintCallable, Category = "Modeling Objects")
```

<a id="sym-675545"></a>

## UEditorModelingObjectsCreationAPI::CreateNewActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 46 · prototype

```
UE_API FCreateActorResult UEditorModelingObjectsCreationAPI::CreateNewActor(const FCreateActorParams & CreateActorParams)
```

[Разбор связанной реализации](symbols-0676.md#sym-675288)

Комментарий исходника

```
UFUNCTION(BlueprintCallable, Category = "Modeling Objects")
```

<a id="sym-675546"></a>

## UEditorModelingObjectsCreationAPI::CreateNewComponentOnActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 49 · prototype

```
UE_API FCreateComponentResult UEditorModelingObjectsCreationAPI::CreateNewComponentOnActor(const FCreateComponentParams & CreateComponentParams)
```

[Разбор связанной реализации](symbols-0676.md#sym-675289)

Комментарий исходника

```
UFUNCTION(BlueprintCallable, Category = "Modeling Objects")
```

<a id="sym-675547"></a>

## UEditorModelingObjectsCreationAPI::HasMoveVariants

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 56 · function

```
bool UEditorModelingObjectsCreationAPI::HasMoveVariants() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-675548"></a>

## UEditorModelingObjectsCreationAPI::CreateMeshObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 58 · prototype

```
UE_API FCreateMeshObjectResult UEditorModelingObjectsCreationAPI::CreateMeshObject(FCreateMeshObjectParams && CreateMeshParams)
```

[Разбор связанной реализации](symbols-0676.md#sym-675290)

<a id="sym-675549"></a>

## UEditorModelingObjectsCreationAPI::CreateTextureObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 60 · prototype

```
UE_API FCreateTextureObjectResult UEditorModelingObjectsCreationAPI::CreateTextureObject(FCreateTextureObjectParams && CreateTexParams)
```

[Разбор связанной реализации](symbols-0676.md#sym-675297)

<a id="sym-675550"></a>

## UEditorModelingObjectsCreationAPI::CreateMaterialObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 62 · prototype

```
UE_API FCreateMaterialObjectResult UEditorModelingObjectsCreationAPI::CreateMaterialObject(FCreateMaterialObjectParams && CreateMaterialParams)
```

[Разбор связанной реализации](symbols-0676.md#sym-675298)

<a id="sym-675551"></a>

## UEditorModelingObjectsCreationAPI::CreateNewActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 64 · prototype

```
UE_API FCreateActorResult UEditorModelingObjectsCreationAPI::CreateNewActor(FCreateActorParams && CreateActorParams)
```

[Разбор связанной реализации](symbols-0676.md#sym-675299)

<a id="sym-675552"></a>

## UEditorModelingObjectsCreationAPI::CreateNewComponentOnActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 66 · prototype

```
UE_API FCreateComponentResult UEditorModelingObjectsCreationAPI::CreateNewComponentOnActor(FCreateComponentParams && CreateComponentParams)
```

[Разбор связанной реализации](symbols-0676.md#sym-675300)

<a id="sym-675553"></a>

## UEditorModelingObjectsCreationAPI::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 72 · prototype

```
UEditorModelingObjectsCreationAPI::DECLARE_DELEGATE_RetVal_ThreeParams(FString,FGetAssetPathNameCallbackSignature,const FString & BaseName,const UWorld * TargetWorld,FString SuggestedFolder)
```

Явное объявление · строки 72–72

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FGetAssetPathNameCallbackSignature,const FString & BaseName,const UWorld * TargetWorld,FString SuggestedFolder). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-675554"></a>

## UEditorModelingObjectsCreationAPI::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 75 · prototype

```
UEditorModelingObjectsCreationAPI::DECLARE_MULTICAST_DELEGATE_OneParam(FModelingMeshCreatedSignature,const FCreateMeshObjectResult & CreatedInfo)
```

Явное объявление · строки 75–75

```
Объявляет многоадресный делегат. Аргументы объявления — (FModelingMeshCreatedSignature,const FCreateMeshObjectResult & CreatedInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-675555"></a>

## UEditorModelingObjectsCreationAPI::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 78 · prototype

```
UEditorModelingObjectsCreationAPI::DECLARE_MULTICAST_DELEGATE_OneParam(FModelingTextureCreatedSignature,const FCreateTextureObjectResult & CreatedInfo)
```

Явное объявление · строки 78–78

```
Объявляет многоадресный делегат. Аргументы объявления — (FModelingTextureCreatedSignature,const FCreateTextureObjectResult & CreatedInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-675556"></a>

## UEditorModelingObjectsCreationAPI::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 81 · prototype

```
UEditorModelingObjectsCreationAPI::DECLARE_MULTICAST_DELEGATE_OneParam(FModelingMaterialCreatedSignature,const FCreateMaterialObjectResult & CreatedInfo)
```

Явное объявление · строки 81–81

```
Объявляет многоадресный делегат. Аргументы объявления — (FModelingMaterialCreatedSignature,const FCreateMaterialObjectResult & CreatedInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-675557"></a>

## UEditorModelingObjectsCreationAPI::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 84 · prototype

```
UEditorModelingObjectsCreationAPI::DECLARE_MULTICAST_DELEGATE_OneParam(FModelingActorCreatedSignature,const FCreateActorResult & CreatedInfo)
```

Явное объявление · строки 84–84

```
Объявляет многоадресный делегат. Аргументы объявления — (FModelingActorCreatedSignature,const FCreateActorResult & CreatedInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-675558"></a>

## UEditorModelingObjectsCreationAPI::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 87 · prototype

```
UEditorModelingObjectsCreationAPI::DECLARE_MULTICAST_DELEGATE_OneParam(FModelingComponentCreatedSignature,const FCreateComponentResult & CreatedInfo)
```

Явное объявление · строки 87–87

```
Объявляет многоадресный делегат. Аргументы объявления — (FModelingComponentCreatedSignature,const FCreateComponentResult & CreatedInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-675559"></a>

## UEditorModelingObjectsCreationAPI::Register

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 94 · prototype

```
UE_API UEditorModelingObjectsCreationAPI * UEditorModelingObjectsCreationAPI::Register(UInteractiveToolsContext * ToolsContext)
```

[Разбор связанной реализации](symbols-0676.md#sym-675282)

<a id="sym-675560"></a>

## UEditorModelingObjectsCreationAPI::Find

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 95 · prototype

```
UE_API UEditorModelingObjectsCreationAPI * UEditorModelingObjectsCreationAPI::Find(UInteractiveToolsContext * ToolsContext)
```

[Разбор связанной реализации](symbols-0676.md#sym-675283)

<a id="sym-675561"></a>

## UEditorModelingObjectsCreationAPI::Deregister

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 96 · prototype

```
UE_API bool UEditorModelingObjectsCreationAPI::Deregister(UInteractiveToolsContext * ToolsContext)
```

[Разбор связанной реализации](symbols-0676.md#sym-675284)

<a id="sym-675562"></a>

## UEditorModelingObjectsCreationAPI::CreateStaticMeshAsset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 103 · prototype

```
UE_API FCreateMeshObjectResult UEditorModelingObjectsCreationAPI::CreateStaticMeshAsset(FCreateMeshObjectParams && CreateMeshParams)
```

[Разбор связанной реализации](symbols-0676.md#sym-675295)

Комментарий исходника

```

internal implementations called by public functions
```

<a id="sym-675563"></a>

## UEditorModelingObjectsCreationAPI::CreateVolume

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 104 · prototype

```
UE_API FCreateMeshObjectResult UEditorModelingObjectsCreationAPI::CreateVolume(FCreateMeshObjectParams && CreateMeshParams)
```

[Разбор связанной реализации](symbols-0676.md#sym-675292)

<a id="sym-675564"></a>

## UEditorModelingObjectsCreationAPI::CreateDynamicMeshActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 105 · prototype

```
UE_API FCreateMeshObjectResult UEditorModelingObjectsCreationAPI::CreateDynamicMeshActor(FCreateMeshObjectParams && CreateMeshParams)
```

[Разбор связанной реализации](symbols-0676.md#sym-675294)

<a id="sym-675565"></a>

## UEditorModelingObjectsCreationAPI::GetNewAssetPath

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 106 · prototype

```
UE_API ECreateModelingObjectResult UEditorModelingObjectsCreationAPI::GetNewAssetPath(FString & OutNewAssetPath,const FString & BaseName,const UObject * StoreRelativeToObject,const UWorld * World)
```

[Разбор связанной реализации](symbols-0676.md#sym-675301)

<a id="sym-675566"></a>

## UEditorModelingObjectsCreationAPI::FilterMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/EditorModelingObjectsCreationAPI.h, строка 108 · prototype

```
UE_API TArray<UMaterialInterface * > UEditorModelingObjectsCreationAPI::FilterMaterials(const TArray<UMaterialInterface * > & MaterialsIn)
```

[Разбор связанной реализации](symbols-0676.md#sym-675291)

<a id="sym-675567"></a>

## FModelingComponentsEditorOnlyModule::StartupModule

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ModelingComponentsEditorOnlyModule.h, строка 13 · prototype

```
void FModelingComponentsEditorOnlyModule::StartupModule()
```

[Разбор связанной реализации](symbols-0676.md#sym-675302)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-675568"></a>

## FModelingComponentsEditorOnlyModule::ShutdownModule

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ModelingComponentsEditorOnlyModule.h, строка 14 · prototype

```
void FModelingComponentsEditorOnlyModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0676.md#sym-675303)

<a id="sym-675569"></a>

## UE::ToolTarget::GetAvailableLODs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ModelingToolTargetEditorOnlyUtil.h, строка 24 · prototype

```
TArray<EMeshLODIdentifier> UE::ToolTarget::GetAvailableLODs(const USkeletalMesh * SkeletalMesh,bool bSkipAutoGenerated)
```

[Разбор связанной реализации](symbols-0676.md#sym-675304)

Комментарий исходника

```
@return available LODs on the Skeletal Mesh
```

<a id="sym-675570"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Operations/SubdividePoly.h, строка 11 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FGroupTopology)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-675571"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Operations/SubdividePoly.h, строка 12 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-675572"></a>

## FSubdividePoly::FSubdividePoly

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Operations/SubdividePoly.h, строка 92 · prototype

```
UE_API FSubdividePoly::FSubdividePoly(const FGroupTopology & InTopology,const FDynamicMesh3 & InOriginalMesh,int InLevel)
```

[Разбор связанной реализации](symbols-0676.md#sym-675323)

<a id="sym-675573"></a>

## FSubdividePoly::~FSubdividePoly

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Operations/SubdividePoly.h, строка 96 · prototype

```
UE_API FSubdividePoly::~FSubdividePoly()
```

[Разбор связанной реализации](symbols-0676.md#sym-675324)

<a id="sym-675574"></a>

## FSubdividePoly::ValidateTopology

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Operations/SubdividePoly.h, строка 107 · prototype

```
UE_API ETopologyCheckResult FSubdividePoly::ValidateTopology()
```

[Разбор связанной реализации](symbols-0676.md#sym-675335)

<a id="sym-675575"></a>

## FSubdividePoly::ComputeTopologySubdivision

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Operations/SubdividePoly.h, строка 109 · prototype

```
UE_API bool FSubdividePoly::ComputeTopologySubdivision()
```

[Разбор связанной реализации](symbols-0676.md#sym-675325)

<a id="sym-675576"></a>

## FSubdividePoly::ComputeSubdividedMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Operations/SubdividePoly.h, строка 111 · prototype

```
UE_API bool FSubdividePoly::ComputeSubdividedMesh(FDynamicMesh3 & OutMesh)
```

[Разбор связанной реализации](symbols-0676.md#sym-675329)

<a id="sym-675577"></a>

## FLevelObjectsObserver::~FLevelObjectsObserver

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Scene/LevelObjectsObserver.h, строка 34 · prototype

```
UE_API FLevelObjectsObserver::~FLevelObjectsObserver()
```

[Разбор связанной реализации](symbols-0676.md#sym-675336)

Комментарий исходника

```
Destructor.
```

<a id="sym-675578"></a>

## FLevelObjectsObserver::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Scene/LevelObjectsObserver.h, строка 39 · prototype

```
UE_API void FLevelObjectsObserver::Initialize(UWorld * WorldIn)
```

[Разбор связанной реализации](symbols-0676.md#sym-675337)

Комментарий исходника

```
Begin watching WorldIn. This will emit OnActorAdded for all Actors in the World.
```

<a id="sym-675579"></a>

## FLevelObjectsObserver::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Scene/LevelObjectsObserver.h, строка 44 · prototype

```
UE_API void FLevelObjectsObserver::Shutdown()
```

[Разбор связанной реализации](symbols-0676.md#sym-675341)

Комментарий исходника

```
Stop watching WorldIn. This will emit OnActorRemoved for all Actors that the Observer is currently aware of.
```

<a id="sym-675580"></a>

## FLevelObjectsObserver::PostUndo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Scene/LevelObjectsObserver.h, строка 47 · prototype

```
UE_API void FLevelObjectsObserver::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0676.md#sym-675342)

Комментарий исходника

```
FEditorUndoClient implementation
```

<a id="sym-675581"></a>

## FLevelObjectsObserver::PostRedo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Scene/LevelObjectsObserver.h, строка 48 · prototype

```
UE_API void FLevelObjectsObserver::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0676.md#sym-675343)

<a id="sym-675582"></a>

## FLevelObjectsObserver::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Scene/LevelObjectsObserver.h, строка 50 · prototype

```
FLevelObjectsObserver::DECLARE_MULTICAST_DELEGATE_OneParam(FActorAddRemoveSignature,AActor *)
```

Явное объявление · строки 50–50

```
Объявляет многоадресный делегат. Аргументы объявления — (FActorAddRemoveSignature,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-675583"></a>

## FLevelObjectsObserver::OnUntrackedLevelChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Scene/LevelObjectsObserver.h, строка 71 · prototype

```
UE_API void FLevelObjectsObserver::OnUntrackedLevelChange()
```

[Разбор связанной реализации](symbols-0676.md#sym-675344)

<a id="sym-675584"></a>

## FLevelObjectsObserver::HandleActorAddedEvent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Scene/LevelObjectsObserver.h, строка 72 · prototype

```
UE_API void FLevelObjectsObserver::HandleActorAddedEvent(AActor * Actor)
```

[Разбор связанной реализации](symbols-0676.md#sym-675345)

<a id="sym-675585"></a>

## FLevelObjectsObserver::HandleActorDeletedEvent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Scene/LevelObjectsObserver.h, строка 73 · prototype

```
UE_API void FLevelObjectsObserver::HandleActorDeletedEvent(AActor * Actor)
```

[Разбор связанной реализации](symbols-0676.md#sym-675346)

<a id="sym-675586"></a>

## FStaticMeshSelector::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/StaticMeshSelector.h, строка 24 · prototype

```
UE_API bool FStaticMeshSelector::Initialize(FGeometryIdentifier SourceGeometryIdentifier)
```

[Разбор связанной реализации](symbols-0676.md#sym-675352)

<a id="sym-675587"></a>

## FStaticMeshSelector::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/StaticMeshSelector.h, строка 31 · prototype

```
UE_API void FStaticMeshSelector::Shutdown()
```

[Разбор связанной реализации](symbols-0676.md#sym-675355)

<a id="sym-675588"></a>

## FStaticMeshSelector::SupportsSleep

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/StaticMeshSelector.h, строка 33 · function

```
bool FStaticMeshSelector::SupportsSleep() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-675589"></a>

## FStaticMeshSelector::IsLockable

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/StaticMeshSelector.h, строка 38 · prototype

```
UE_API bool FStaticMeshSelector::IsLockable() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675347)

<a id="sym-675590"></a>

## FStaticMeshSelector::IsLocked

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/StaticMeshSelector.h, строка 39 · prototype

```
UE_API bool FStaticMeshSelector::IsLocked() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675348)

<a id="sym-675591"></a>

## FStaticMeshSelector::SetLockedState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/StaticMeshSelector.h, строка 40 · prototype

```
UE_API void FStaticMeshSelector::SetLockedState(bool bLocked)
```

[Разбор связанной реализации](symbols-0676.md#sym-675349)

<a id="sym-675592"></a>

## FStaticMeshSelector::InitializeTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/StaticMeshSelector.h, строка 43 · prototype

```
UE_API IGeometrySelectionTransformer * FStaticMeshSelector::InitializeTransformation(const FGeometrySelection & Selection)
```

[Разбор связанной реализации](symbols-0676.md#sym-675356)

<a id="sym-675593"></a>

## FStaticMeshSelector::ShutdownTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/StaticMeshSelector.h, строка 44 · prototype

```
UE_API void FStaticMeshSelector::ShutdownTransformation(IGeometrySelectionTransformer * Transformer)
```

[Разбор связанной реализации](symbols-0676.md#sym-675358)

<a id="sym-675594"></a>

## FStaticMeshSelector::UpdateAfterGeometryEdit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/StaticMeshSelector.h, строка 46 · prototype

```
UE_API void FStaticMeshSelector::UpdateAfterGeometryEdit(IToolsContextTransactionsAPI * TransactionsAPI,bool bInTransaction,TUniquePtr<UE::Geometry::FDynamicMeshChange> DynamicMeshChange,FText GeometryEditTransactionString)
```

Реализация для этой записи пока не установлена.

<a id="sym-675595"></a>

## FStaticMeshSelector::CopyFromStaticMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/StaticMeshSelector.h, строка 59 · prototype

```
UE_API void FStaticMeshSelector::CopyFromStaticMesh()
```

[Разбор связанной реализации](symbols-0676.md#sym-675360)

<a id="sym-675596"></a>

## FStaticMeshSelector::CommitMeshTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/StaticMeshSelector.h, строка 62 · prototype

```
UE_API void FStaticMeshSelector::CommitMeshTransform()
```

[Разбор связанной реализации](symbols-0676.md#sym-675362)

<a id="sym-675597"></a>

## FStaticMeshSelector::SetAssetUnlockedOnCreation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/StaticMeshSelector.h, строка 66 · prototype

```
UE_API void FStaticMeshSelector::SetAssetUnlockedOnCreation(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0676.md#sym-675350)

<a id="sym-675598"></a>

## FStaticMeshSelector::ResetUnlockedStaticMeshAssets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/StaticMeshSelector.h, строка 67 · prototype

```
UE_API void FStaticMeshSelector::ResetUnlockedStaticMeshAssets()
```

[Разбор связанной реализации](symbols-0676.md#sym-675351)

<a id="sym-675599"></a>

## FStaticMeshComponentSelectorFactory::CanBuildForTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/StaticMeshSelector.h, строка 79 · prototype

```
UE_API bool FStaticMeshComponentSelectorFactory::CanBuildForTarget(FGeometryIdentifier TargetIdentifier) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675364)

<a id="sym-675600"></a>

## FStaticMeshComponentSelectorFactory::BuildForTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/StaticMeshSelector.h, строка 80 · prototype

```
UE_API TUniquePtr<IGeometrySelector> FStaticMeshComponentSelectorFactory::BuildForTarget(FGeometryIdentifier TargetIdentifier) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675365)

<a id="sym-675601"></a>

## FVolumeSelector::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/VolumeSelector.h, строка 24 · prototype

```
UE_API bool FVolumeSelector::Initialize(FGeometryIdentifier SourceGeometryIdentifier)
```

[Разбор связанной реализации](symbols-0676.md#sym-675371)

<a id="sym-675602"></a>

## FVolumeSelector::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/VolumeSelector.h, строка 31 · prototype

```
UE_API void FVolumeSelector::Shutdown()
```

[Разбор связанной реализации](symbols-0676.md#sym-675373)

<a id="sym-675603"></a>

## FVolumeSelector::SupportsSleep

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/VolumeSelector.h, строка 33 · function

```
bool FVolumeSelector::SupportsSleep() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-675604"></a>

## FVolumeSelector::IsLockable

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/VolumeSelector.h, строка 37 · prototype

```
UE_API bool FVolumeSelector::IsLockable() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675366)

<a id="sym-675605"></a>

## FVolumeSelector::IsLocked

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/VolumeSelector.h, строка 38 · prototype

```
UE_API bool FVolumeSelector::IsLocked() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675367)

<a id="sym-675606"></a>

## FVolumeSelector::SetLockedState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/VolumeSelector.h, строка 39 · prototype

```
UE_API void FVolumeSelector::SetLockedState(bool bLocked)
```

[Разбор связанной реализации](symbols-0676.md#sym-675368)

<a id="sym-675607"></a>

## FVolumeSelector::InitializeTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/VolumeSelector.h, строка 41 · prototype

```
UE_API IGeometrySelectionTransformer * FVolumeSelector::InitializeTransformation(const FGeometrySelection & Selection)
```

[Разбор связанной реализации](symbols-0676.md#sym-675378)

<a id="sym-675608"></a>

## FVolumeSelector::ShutdownTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/VolumeSelector.h, строка 42 · prototype

```
UE_API void FVolumeSelector::ShutdownTransformation(IGeometrySelectionTransformer * Transformer)
```

[Разбор связанной реализации](symbols-0676.md#sym-675380)

<a id="sym-675609"></a>

## FVolumeSelector::UpdateAfterGeometryEdit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/VolumeSelector.h, строка 44 · prototype

```
UE_API void FVolumeSelector::UpdateAfterGeometryEdit(IToolsContextTransactionsAPI * TransactionsAPI,bool bInTransaction,TUniquePtr<UE::Geometry::FDynamicMeshChange> DynamicMeshChange,FText GeometryEditTransactionString)
```

Реализация для этой записи пока не установлена.

<a id="sym-675610"></a>

## FVolumeSelector::PostUndo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/VolumeSelector.h, строка 52 · prototype

```
UE_API void FVolumeSelector::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0676.md#sym-675374)

Комментарий исходника

```
FEditorUndoClient implementation
```

<a id="sym-675611"></a>

## FVolumeSelector::PostRedo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/VolumeSelector.h, строка 53 · prototype

```
UE_API void FVolumeSelector::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0676.md#sym-675375)

<a id="sym-675612"></a>

## FVolumeSelector::SetComponentUnlockedOnCreation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/VolumeSelector.h, строка 56 · prototype

```
UE_API void FVolumeSelector::SetComponentUnlockedOnCreation(UBrushComponent * Component)
```

[Разбор связанной реализации](symbols-0676.md#sym-675369)

<a id="sym-675613"></a>

## FVolumeSelector::ResetUnlockedBrushComponents

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/VolumeSelector.h, строка 57 · prototype

```
UE_API void FVolumeSelector::ResetUnlockedBrushComponents()
```

[Разбор связанной реализации](symbols-0676.md#sym-675370)

<a id="sym-675614"></a>

## FVolumeSelector::UpdateDynamicMeshFromVolume

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/VolumeSelector.h, строка 66 · prototype

```
UE_API void FVolumeSelector::UpdateDynamicMeshFromVolume()
```

[Разбор связанной реализации](symbols-0676.md#sym-675376)

<a id="sym-675615"></a>

## FVolumeSelector::CommitMeshTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/VolumeSelector.h, строка 69 · prototype

```
UE_API void FVolumeSelector::CommitMeshTransform()
```

[Разбор связанной реализации](symbols-0676.md#sym-675382)

<a id="sym-675616"></a>

## FBrushComponentSelectorFactory::CanBuildForTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/VolumeSelector.h, строка 82 · prototype

```
UE_API bool FBrushComponentSelectorFactory::CanBuildForTarget(FGeometryIdentifier TargetIdentifier) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675384)

<a id="sym-675617"></a>

## FBrushComponentSelectorFactory::BuildForTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/Selection/VolumeSelector.h, строка 83 · prototype

```
UE_API TUniquePtr<IGeometrySelector> FBrushComponentSelectorFactory::BuildForTarget(FGeometryIdentifier TargetIdentifier) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675385)

<a id="sym-675618"></a>

## ISkeletonCommitter::SetupSkeletonModifier

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/TargetInterfaces/SkeletonCommitter.h, строка 24 · prototype

```
void ISkeletonCommitter::SetupSkeletonModifier(USkeletonModifier * InModifier)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-675619"></a>

## ISkeletonCommitter::CommitSkeletonModifier

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/TargetInterfaces/SkeletonCommitter.h, строка 25 · prototype

```
void ISkeletonCommitter::CommitSkeletonModifier(USkeletonModifier * InModifier)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-675620"></a>

## ISkeletonProvider::GetSkeleton

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/TargetInterfaces/SkeletonProvider.h, строка 24 · prototype

```
FReferenceSkeleton ISkeletonProvider::GetSkeleton() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-675621"></a>

## UDynamicMeshComponentToolTarget::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/DynamicMeshComponentToolTarget.h, строка 43 · prototype

```
UE_API bool UDynamicMeshComponentToolTarget::IsValid() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675386)

<a id="sym-675622"></a>

## UDynamicMeshComponentToolTarget::GetMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/DynamicMeshComponentToolTarget.h, строка 48 · prototype

```
UE_API const FMeshDescription * UDynamicMeshComponentToolTarget::GetMeshDescription(const FGetMeshParameters & GetMeshParams=FGetMeshParameters ())
```

[Разбор связанной реализации](symbols-0676.md#sym-675391)

Комментарий исходника

```
IMeshDescriptionProvider implementation
```

<a id="sym-675623"></a>

## UDynamicMeshComponentToolTarget::GetEmptyMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/DynamicMeshComponentToolTarget.h, строка 49 · prototype

```
UE_API FMeshDescription UDynamicMeshComponentToolTarget::GetEmptyMeshDescription()
```

[Разбор связанной реализации](symbols-0676.md#sym-675392)

<a id="sym-675624"></a>

## UDynamicMeshComponentToolTarget::CommitMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/DynamicMeshComponentToolTarget.h, строка 52 · prototype

```
UE_API void UDynamicMeshComponentToolTarget::CommitMeshDescription(const FCommitter & Committer,const FCommitMeshParameters & CommitMeshParams=FCommitMeshParameters ())
```

[Разбор связанной реализации](symbols-0676.md#sym-675393)

Комментарий исходника

```
IMeshDescritpionCommitter implementation
```

<a id="sym-675625"></a>

## UDynamicMeshComponentToolTarget::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/DynamicMeshComponentToolTarget.h, строка 56 · prototype

```
UE_API UE::Geometry::FDynamicMesh3 UDynamicMeshComponentToolTarget::GetDynamicMesh()
```

[Разбор связанной реализации](symbols-0676.md#sym-675399)

Комментарий исходника

```
IDynamicMeshProvider implementation
```

<a id="sym-675626"></a>

## UDynamicMeshComponentToolTarget::CommitDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/DynamicMeshComponentToolTarget.h, строка 59 · prototype

```
UE_API void UDynamicMeshComponentToolTarget::CommitDynamicMesh(const UE::Geometry::FDynamicMesh3 & Mesh,const FDynamicMeshCommitInfo & CommitInfo)
```

Комментарий исходника

```
IDynamicMeshCommitter implementation
```

<a id="sym-675627"></a>

## UDynamicMeshComponentToolTarget::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/DynamicMeshComponentToolTarget.h, строка 63 · prototype

```
UE_API int32 UDynamicMeshComponentToolTarget::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675387)

Комментарий исходника

```
IMaterialProvider implementation
```

<a id="sym-675628"></a>

## UDynamicMeshComponentToolTarget::GetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/DynamicMeshComponentToolTarget.h, строка 64 · prototype

```
UE_API UMaterialInterface * UDynamicMeshComponentToolTarget::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675388)

<a id="sym-675629"></a>

## UDynamicMeshComponentToolTarget::GetMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/DynamicMeshComponentToolTarget.h, строка 65 · prototype

```
UE_API void UDynamicMeshComponentToolTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bPreferAssetMaterials) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675389)

<a id="sym-675630"></a>

## UDynamicMeshComponentToolTarget::CommitMaterialSetUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/DynamicMeshComponentToolTarget.h, строка 66 · prototype

```
UE_API bool UDynamicMeshComponentToolTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

[Разбор связанной реализации](symbols-0676.md#sym-675390)

<a id="sym-675631"></a>

## UDynamicMeshComponentToolTarget::GetDynamicMeshContainer

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/DynamicMeshComponentToolTarget.h, строка 69 · prototype

```
UE_API UDynamicMesh * UDynamicMeshComponentToolTarget::GetDynamicMeshContainer()
```

[Разбор связанной реализации](symbols-0676.md#sym-675395)

Комментарий исходника

```
IPersistentDynamicMeshSource implementation
```

<a id="sym-675632"></a>

## UDynamicMeshComponentToolTarget::CommitDynamicMeshChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/DynamicMeshComponentToolTarget.h, строка 70 · prototype

```
UE_API void UDynamicMeshComponentToolTarget::CommitDynamicMeshChange(TUniquePtr<FToolCommandChange> Change,const FText & ChangeMessage)
```

[Разбор связанной реализации](symbols-0676.md#sym-675398)

<a id="sym-675633"></a>

## UDynamicMeshComponentToolTarget::HasDynamicMeshComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/DynamicMeshComponentToolTarget.h, строка 71 · prototype

```
UE_API bool UDynamicMeshComponentToolTarget::HasDynamicMeshComponent() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675396)

<a id="sym-675634"></a>

## UDynamicMeshComponentToolTarget::GetDynamicMeshComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/DynamicMeshComponentToolTarget.h, строка 72 · prototype

```
UE_API UDynamicMeshComponent * UDynamicMeshComponentToolTarget::GetDynamicMeshComponent()
```

[Разбор связанной реализации](symbols-0676.md#sym-675397)

<a id="sym-675635"></a>

## UDynamicMeshComponentToolTarget::GetBodySetup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/DynamicMeshComponentToolTarget.h, строка 75 · prototype

```
UE_API UBodySetup * UDynamicMeshComponentToolTarget::GetBodySetup() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675402)

Комментарий исходника

```
IPhysicsDataSource implementation
```

<a id="sym-675636"></a>

## UDynamicMeshComponentToolTarget::GetComplexCollisionProvider

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/DynamicMeshComponentToolTarget.h, строка 76 · prototype

```
UE_API IInterface_CollisionDataProvider * UDynamicMeshComponentToolTarget::GetComplexCollisionProvider() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675403)

<a id="sym-675637"></a>

## UDynamicMeshComponentToolTarget::GetSkeleton

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/DynamicMeshComponentToolTarget.h, строка 79 · prototype

```
UE_API FReferenceSkeleton UDynamicMeshComponentToolTarget::GetSkeleton() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675404)

Комментарий исходника

```
ISkeletonProvider implementation
```

<a id="sym-675638"></a>

## UDynamicMeshComponentToolTarget::SetupSkeletonModifier

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/DynamicMeshComponentToolTarget.h, строка 82 · prototype

```
UE_API void UDynamicMeshComponentToolTarget::SetupSkeletonModifier(USkeletonModifier * InModifier)
```

[Разбор связанной реализации](symbols-0676.md#sym-675405)

Комментарий исходника

```
ISkeletonCommitter implementation
```

<a id="sym-675639"></a>

## UDynamicMeshComponentToolTarget::CommitSkeletonModifier

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/DynamicMeshComponentToolTarget.h, строка 83 · prototype

```
UE_API void UDynamicMeshComponentToolTarget::CommitSkeletonModifier(USkeletonModifier * InModifier)
```

[Разбор связанной реализации](symbols-0676.md#sym-675406)

<a id="sym-675640"></a>

## UDynamicMeshComponentToolTargetFactory::CanBuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/DynamicMeshComponentToolTarget.h, строка 105 · prototype

```
UE_API bool UDynamicMeshComponentToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675407)

<a id="sym-675641"></a>

## UDynamicMeshComponentToolTargetFactory::BuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/DynamicMeshComponentToolTarget.h, строка 107 · prototype

```
UE_API UToolTarget * UDynamicMeshComponentToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo)
```

[Разбор связанной реализации](symbols-0676.md#sym-675408)

<a id="sym-675642"></a>

## USkeletalMeshComponentReadOnlyToolTarget::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 43 · prototype

```
UE_API bool USkeletalMeshComponentReadOnlyToolTarget::IsValid() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675410)

Комментарий исходника

```
UToolTarget implementation
```

<a id="sym-675643"></a>

## USkeletalMeshComponentReadOnlyToolTarget::GetMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 46 · prototype

```
UE_API const FMeshDescription * USkeletalMeshComponentReadOnlyToolTarget::GetMeshDescription(const FGetMeshParameters & GetMeshParams=FGetMeshParameters ())
```

[Разбор связанной реализации](symbols-0676.md#sym-675415)

Комментарий исходника

```
IMeshDescriptionProvider implementation
```

<a id="sym-675644"></a>

## USkeletalMeshComponentReadOnlyToolTarget::GetEmptyMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 47 · prototype

```
UE_API FMeshDescription USkeletalMeshComponentReadOnlyToolTarget::GetEmptyMeshDescription()
```

[Разбор связанной реализации](symbols-0676.md#sym-675416)

<a id="sym-675645"></a>

## USkeletalMeshComponentReadOnlyToolTarget::SupportsLODs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 48 · function

```
bool USkeletalMeshComponentReadOnlyToolTarget::SupportsLODs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-675646"></a>

## USkeletalMeshComponentReadOnlyToolTarget::GetAvailableLODs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 49 · prototype

```
UE_API TArray<EMeshLODIdentifier> USkeletalMeshComponentReadOnlyToolTarget::GetAvailableLODs(bool bSkipAutoGenerated=true) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675417)

<a id="sym-675647"></a>

## USkeletalMeshComponentReadOnlyToolTarget::GetMeshDescriptionLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 50 · function

```
EMeshLODIdentifier USkeletalMeshComponentReadOnlyToolTarget::GetMeshDescriptionLOD() const
```

AST · строки 50–50

```
50 Возвращает EditingLOD
```

<a id="sym-675648"></a>

## USkeletalMeshComponentReadOnlyToolTarget::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 54 · prototype

```
UE_API int32 USkeletalMeshComponentReadOnlyToolTarget::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675411)

Комментарий исходника

```
IMaterialProvider implementation
```

<a id="sym-675649"></a>

## USkeletalMeshComponentReadOnlyToolTarget::GetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 55 · prototype

```
UE_API UMaterialInterface * USkeletalMeshComponentReadOnlyToolTarget::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675412)

<a id="sym-675650"></a>

## USkeletalMeshComponentReadOnlyToolTarget::GetMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 56 · prototype

```
UE_API void USkeletalMeshComponentReadOnlyToolTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bPreferAssetMaterials) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675413)

<a id="sym-675651"></a>

## USkeletalMeshComponentReadOnlyToolTarget::CommitMaterialSetUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 57 · prototype

```
UE_API bool USkeletalMeshComponentReadOnlyToolTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

[Разбор связанной реализации](symbols-0676.md#sym-675414)

<a id="sym-675652"></a>

## USkeletalMeshComponentReadOnlyToolTarget::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 60 · prototype

```
UE_API UE::Geometry::FDynamicMesh3 USkeletalMeshComponentReadOnlyToolTarget::GetDynamicMesh()
```

[Разбор связанной реализации](symbols-0676.md#sym-675418)

Комментарий исходника

```
IDynamicMeshProvider
```

<a id="sym-675653"></a>

## USkeletalMeshComponentReadOnlyToolTarget::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 61 · prototype

```
UE_API UE::Geometry::FDynamicMesh3 USkeletalMeshComponentReadOnlyToolTarget::GetDynamicMesh(const FGetMeshParameters & InGetMeshParams)
```

[Разбор связанной реализации](symbols-0676.md#sym-675419)

<a id="sym-675654"></a>

## USkeletalMeshComponentReadOnlyToolTarget::GetSkeletalMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 64 · prototype

```
UE_API USkeletalMesh * USkeletalMeshComponentReadOnlyToolTarget::GetSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675420)

Комментарий исходника

```
ISkeletalMeshBackedTarget implementation
```

<a id="sym-675655"></a>

## USkeletalMeshComponentReadOnlyToolTarget::GetSkeleton

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 67 · prototype

```
UE_API FReferenceSkeleton USkeletalMeshComponentReadOnlyToolTarget::GetSkeleton() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675421)

Комментарий исходника

```
ISkeletonProvider implementation
```

<a id="sym-675656"></a>

## USkeletalMeshComponentToolTarget::CommitMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 94 · prototype

```
UE_API void USkeletalMeshComponentToolTarget::CommitMeshDescription(const FCommitter & Committer,const FCommitMeshParameters & CommitParams=FCommitMeshParameters ())
```

[Разбор связанной реализации](symbols-0676.md#sym-675422)

Комментарий исходника

```
IMeshDescriptionCommitter implementation
```

<a id="sym-675657"></a>

## USkeletalMeshComponentToolTarget::CommitDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 98 · prototype

```
UE_API void USkeletalMeshComponentToolTarget::CommitDynamicMesh(const UE::Geometry::FDynamicMesh3 & Mesh,const FDynamicMeshCommitInfo & CommitInfo)
```

Комментарий исходника

```
IDynamicMeshCommitter
```

<a id="sym-675658"></a>

## USkeletalMeshComponentToolTarget::SetupSkeletonModifier

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 102 · prototype

```
UE_API void USkeletalMeshComponentToolTarget::SetupSkeletonModifier(USkeletonModifier * InModifier)
```

[Разбор связанной реализации](symbols-0676.md#sym-675424)

Комментарий исходника

```
ISkeletonCommitter
```

<a id="sym-675659"></a>

## USkeletalMeshComponentToolTarget::CommitSkeletonModifier

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 103 · prototype

```
UE_API void USkeletalMeshComponentToolTarget::CommitSkeletonModifier(USkeletonModifier * InModifier)
```

[Разбор связанной реализации](symbols-0676.md#sym-675425)

<a id="sym-675660"></a>

## USkeletalMeshComponentReadOnlyToolTargetFactory::CanBuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 119 · prototype

```
UE_API bool USkeletalMeshComponentReadOnlyToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675426)

<a id="sym-675661"></a>

## USkeletalMeshComponentReadOnlyToolTargetFactory::BuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 121 · prototype

```
UE_API UToolTarget * USkeletalMeshComponentReadOnlyToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo)
```

[Разбор связанной реализации](symbols-0676.md#sym-675427)

<a id="sym-675662"></a>

## USkeletalMeshComponentToolTargetFactory::CanBuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 133 · prototype

```
UE_API bool USkeletalMeshComponentToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675428)

<a id="sym-675663"></a>

## USkeletalMeshComponentToolTargetFactory::BuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 135 · prototype

```
UE_API UToolTarget * USkeletalMeshComponentToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo)
```

[Разбор связанной реализации](symbols-0676.md#sym-675429)

<a id="sym-675664"></a>

## USkeletalMeshComponentToolTargetFactory::CanWriteToSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 137 · prototype

```
UE_API bool USkeletalMeshComponentToolTargetFactory::CanWriteToSource(const UObject * SourceObject)
```

[Разбор связанной реализации](symbols-0676.md#sym-675430)

<a id="sym-675665"></a>

## USkeletalMeshComponentToolTargetFactory::GetActiveEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 139 · function

```
EMeshLODIdentifier USkeletalMeshComponentToolTargetFactory::GetActiveEditingLOD() const
```

AST · строки 139–139

```
139 Возвращает EditingLOD
```

<a id="sym-675666"></a>

## USkeletalMeshComponentToolTargetFactory::SetActiveEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshComponentToolTarget.h, строка 140 · prototype

```
UE_API void USkeletalMeshComponentToolTargetFactory::SetActiveEditingLOD(EMeshLODIdentifier NewEditingLOD)
```

[Разбор связанной реализации](symbols-0676.md#sym-675431)

<a id="sym-675667"></a>

## USkeletalMeshReadOnlyToolTarget::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 40 · prototype

```
UE_API bool USkeletalMeshReadOnlyToolTarget::IsValid() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675433)

Комментарий исходника

```
UToolTarget
```

<a id="sym-675668"></a>

## USkeletalMeshReadOnlyToolTarget::GetMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 43 · prototype

```
UE_API const FMeshDescription * USkeletalMeshReadOnlyToolTarget::GetMeshDescription(const FGetMeshParameters & GetMeshParams=FGetMeshParameters ())
```

[Разбор связанной реализации](symbols-0676.md#sym-675443)

Комментарий исходника

```
IMeshDescriptionProvider implementation
```

<a id="sym-675669"></a>

## USkeletalMeshReadOnlyToolTarget::GetEmptyMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 44 · prototype

```
UE_API FMeshDescription USkeletalMeshReadOnlyToolTarget::GetEmptyMeshDescription()
```

[Разбор связанной реализации](symbols-0676.md#sym-675444)

<a id="sym-675670"></a>

## USkeletalMeshReadOnlyToolTarget::SupportsLODs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 45 · function

```
bool USkeletalMeshReadOnlyToolTarget::SupportsLODs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-675671"></a>

## USkeletalMeshReadOnlyToolTarget::GetAvailableLODs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 46 · prototype

```
UE_API TArray<EMeshLODIdentifier> USkeletalMeshReadOnlyToolTarget::GetAvailableLODs(bool bSkipAutoGenerated=true) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675445)

<a id="sym-675672"></a>

## USkeletalMeshReadOnlyToolTarget::GetMeshDescriptionLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 47 · function

```
EMeshLODIdentifier USkeletalMeshReadOnlyToolTarget::GetMeshDescriptionLOD() const
```

AST · строки 47–47

```
47 Возвращает EditingLOD
```

<a id="sym-675673"></a>

## USkeletalMeshReadOnlyToolTarget::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 50 · prototype

```
UE_API int32 USkeletalMeshReadOnlyToolTarget::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675436)

Комментарий исходника

```
IMaterialProvider implementation
```

<a id="sym-675674"></a>

## USkeletalMeshReadOnlyToolTarget::GetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 51 · prototype

```
UE_API UMaterialInterface * USkeletalMeshReadOnlyToolTarget::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675437)

<a id="sym-675675"></a>

## USkeletalMeshReadOnlyToolTarget::GetMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 52 · prototype

```
UE_API void USkeletalMeshReadOnlyToolTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bPreferAssetMaterials) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675438)

<a id="sym-675676"></a>

## USkeletalMeshReadOnlyToolTarget::CommitMaterialSetUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 53 · prototype

```
UE_API bool USkeletalMeshReadOnlyToolTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

[Разбор связанной реализации](symbols-0676.md#sym-675440)

<a id="sym-675677"></a>

## USkeletalMeshReadOnlyToolTarget::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 56 · prototype

```
UE_API UE::Geometry::FDynamicMesh3 USkeletalMeshReadOnlyToolTarget::GetDynamicMesh()
```

[Разбор связанной реализации](symbols-0676.md#sym-675446)

Комментарий исходника

```
IDynamicMeshProvider
```

<a id="sym-675678"></a>

## USkeletalMeshReadOnlyToolTarget::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 57 · prototype

```
UE_API UE::Geometry::FDynamicMesh3 USkeletalMeshReadOnlyToolTarget::GetDynamicMesh(const FGetMeshParameters & InGetMeshParams)
```

[Разбор связанной реализации](symbols-0676.md#sym-675447)

<a id="sym-675679"></a>

## USkeletalMeshReadOnlyToolTarget::GetSkeletalMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 60 · prototype

```
UE_API USkeletalMesh * USkeletalMeshReadOnlyToolTarget::GetSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675448)

Комментарий исходника

```
ISkeletalMeshBackedTarget implementation
```

<a id="sym-675680"></a>

## USkeletalMeshReadOnlyToolTarget::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 75 · prototype

```
UE_API bool USkeletalMeshReadOnlyToolTarget::IsValid(const USkeletalMesh * USkeletalMesh)
```

[Разбор связанной реализации](symbols-0676.md#sym-675434)

<a id="sym-675681"></a>

## USkeletalMeshReadOnlyToolTarget::GetAvailableLODs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 77 · prototype

```
UE_API TArray<EMeshLODIdentifier> USkeletalMeshReadOnlyToolTarget::GetAvailableLODs(const USkeletalMesh * SkeletalMesh,bool bSkipAutoGenerated)
```

[Разбор связанной реализации](symbols-0676.md#sym-675435)

<a id="sym-675682"></a>

## USkeletalMeshReadOnlyToolTarget::GetMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 78 · prototype

```
UE_API void USkeletalMeshReadOnlyToolTarget::GetMaterialSet(const USkeletalMesh * SkeletalMesh,FComponentMaterialSet & MaterialSetOut,bool bPreferAssetMaterials)
```

[Разбор связанной реализации](symbols-0676.md#sym-675439)

<a id="sym-675683"></a>

## USkeletalMeshReadOnlyToolTarget::CommitMaterialSetUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 80 · prototype

```
UE_API bool USkeletalMeshReadOnlyToolTarget::CommitMaterialSetUpdate(USkeletalMesh * SkeletalMesh,const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

[Разбор связанной реализации](symbols-0676.md#sym-675441)

<a id="sym-675684"></a>

## USkeletalMeshReadOnlyToolTarget::GetValidEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 82 · prototype

```
UE_API int32 USkeletalMeshReadOnlyToolTarget::GetValidEditingLOD(const USkeletalMesh * SkeletalMesh,EMeshLODIdentifier RequestedEditingLOD)
```

[Разбор связанной реализации](symbols-0676.md#sym-675442)

<a id="sym-675685"></a>

## USkeletalMeshToolTarget::CommitMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 99 · prototype

```
UE_API void USkeletalMeshToolTarget::CommitMeshDescription(const FCommitter & Committer,const FCommitMeshParameters & CommitMeshParams=FCommitMeshParameters ())
```

[Разбор связанной реализации](symbols-0676.md#sym-675449)

Комментарий исходника

```
IMeshDescriptionCommitter implementation
```

<a id="sym-675686"></a>

## USkeletalMeshToolTarget::CommitDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 103 · prototype

```
UE_API void USkeletalMeshToolTarget::CommitDynamicMesh(const UE::Geometry::FDynamicMesh3 & Mesh,const FDynamicMeshCommitInfo & CommitInfo)
```

Комментарий исходника

```
IDynamicMeshCommitter
```

<a id="sym-675687"></a>

## USkeletalMeshToolTarget::CommitMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 112 · prototype

```
UE_API void USkeletalMeshToolTarget::CommitMeshDescription(USkeletalMesh * SkeletalMesh,const FCommitter & Committer,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0676.md#sym-675450)

<a id="sym-675688"></a>

## USkeletalMeshReadOnlyToolTargetFactory::CanBuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 124 · prototype

```
UE_API bool USkeletalMeshReadOnlyToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675452)

<a id="sym-675689"></a>

## USkeletalMeshReadOnlyToolTargetFactory::BuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 126 · prototype

```
UE_API UToolTarget * USkeletalMeshReadOnlyToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo)
```

[Разбор связанной реализации](symbols-0676.md#sym-675453)

<a id="sym-675690"></a>

## USkeletalMeshToolTargetFactory::CanBuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 138 · prototype

```
UE_API bool USkeletalMeshToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675454)

<a id="sym-675691"></a>

## USkeletalMeshToolTargetFactory::BuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 140 · prototype

```
UE_API UToolTarget * USkeletalMeshToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo)
```

[Разбор связанной реализации](symbols-0676.md#sym-675455)

<a id="sym-675692"></a>

## USkeletalMeshToolTargetFactory::CanWriteToSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 142 · prototype

```
UE_API bool USkeletalMeshToolTargetFactory::CanWriteToSource(const UObject * SourceObject)
```

[Разбор связанной реализации](symbols-0676.md#sym-675456)

<a id="sym-675693"></a>

## USkeletalMeshToolTargetFactory::GetActiveEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 144 · function

```
EMeshLODIdentifier USkeletalMeshToolTargetFactory::GetActiveEditingLOD() const
```

AST · строки 144–144

```
144 Возвращает EditingLOD
```

<a id="sym-675694"></a>

## USkeletalMeshToolTargetFactory::SetActiveEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/SkeletalMeshToolTarget.h, строка 145 · prototype

```
UE_API void USkeletalMeshToolTargetFactory::SetActiveEditingLOD(EMeshLODIdentifier NewEditingLOD)
```

[Разбор связанной реализации](symbols-0676.md#sym-675457)

<a id="sym-675695"></a>

## UStaticMeshComponentReadOnlyToolTarget::SetEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 40 · prototype

```
UE_API void UStaticMeshComponentReadOnlyToolTarget::SetEditingLOD(EMeshLODIdentifier RequestedEditingLOD)
```

[Разбор связанной реализации](symbols-0676.md#sym-675458)

Комментарий исходника

```
Configure active LOD to edit. Can only call this after Component is configured in base UPrimitiveComponentToolTarget.
If requested LOD does not exist, fall back to one that does.
```

<a id="sym-675696"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 43 · function

```
EMeshLODIdentifier UStaticMeshComponentReadOnlyToolTarget::GetEditingLOD() const
```

AST · строки 43–43

```
43 Возвращает EditingLOD
```

<a id="sym-675697"></a>

## UStaticMeshComponentReadOnlyToolTarget::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 46 · prototype

```
UE_API bool UStaticMeshComponentReadOnlyToolTarget::IsValid() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675459)

<a id="sym-675698"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 51 · prototype

```
UE_API const FMeshDescription * UStaticMeshComponentReadOnlyToolTarget::GetMeshDescription(const FGetMeshParameters & GetMeshParams=FGetMeshParameters ())
```

[Разбор связанной реализации](symbols-0676.md#sym-675464)

Комментарий исходника

```
IMeshDescriptionProvider implementation
```

<a id="sym-675699"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetMeshDescriptionCopy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 52 · prototype

```
UE_API FMeshDescription UStaticMeshComponentReadOnlyToolTarget::GetMeshDescriptionCopy(const FGetMeshParameters & GetMeshParams)
```

[Разбор связанной реализации](symbols-0676.md#sym-675467)

<a id="sym-675700"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetEmptyMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 53 · prototype

```
UE_API FMeshDescription UStaticMeshComponentReadOnlyToolTarget::GetEmptyMeshDescription()
```

[Разбор связанной реализации](symbols-0676.md#sym-675466)

<a id="sym-675701"></a>

## UStaticMeshComponentReadOnlyToolTarget::SupportsLODs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 54 · function

```
bool UStaticMeshComponentReadOnlyToolTarget::SupportsLODs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-675702"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetAvailableLODs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 55 · prototype

```
UE_API TArray<EMeshLODIdentifier> UStaticMeshComponentReadOnlyToolTarget::GetAvailableLODs(bool bSkipAutoGenerated=true) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675469)

<a id="sym-675703"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetMeshDescriptionLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 56 · function

```
EMeshLODIdentifier UStaticMeshComponentReadOnlyToolTarget::GetMeshDescriptionLOD() const
```

AST · строки 56–56

```
56 Возвращает EditingLOD
```

<a id="sym-675704"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetPolygonGroupToMaterialIndexMap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 57 · prototype

```
UE_API TArray<int32> UStaticMeshComponentReadOnlyToolTarget::GetPolygonGroupToMaterialIndexMap() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675465)

<a id="sym-675705"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 62 · prototype

```
UE_API UE::Geometry::FDynamicMesh3 UStaticMeshComponentReadOnlyToolTarget::GetDynamicMesh()
```

[Разбор связанной реализации](symbols-0676.md#sym-675471)

Комментарий исходника

```
IDynamicMeshProvider
```

<a id="sym-675706"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 63 · prototype

```
UE_API UE::Geometry::FDynamicMesh3 UStaticMeshComponentReadOnlyToolTarget::GetDynamicMesh(const FGetMeshParameters & InGetMeshParams)
```

[Разбор связанной реализации](symbols-0676.md#sym-675472)

<a id="sym-675707"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 67 · prototype

```
UE_API int32 UStaticMeshComponentReadOnlyToolTarget::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675460)

Комментарий исходника

```
IMaterialProvider implementation
```

<a id="sym-675708"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 68 · prototype

```
UE_API UMaterialInterface * UStaticMeshComponentReadOnlyToolTarget::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675461)

<a id="sym-675709"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 69 · prototype

```
UE_API void UStaticMeshComponentReadOnlyToolTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bPreferAssetMaterials) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675462)

<a id="sym-675710"></a>

## UStaticMeshComponentReadOnlyToolTarget::CommitMaterialSetUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 70 · prototype

```
UE_API bool UStaticMeshComponentReadOnlyToolTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

[Разбор связанной реализации](symbols-0676.md#sym-675463)

<a id="sym-675711"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetStaticMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 73 · prototype

```
UE_API UStaticMesh * UStaticMeshComponentReadOnlyToolTarget::GetStaticMesh() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675474)

Комментарий исходника

```
IStaticMeshBackedTarget
```

<a id="sym-675712"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetBodySetup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 76 · prototype

```
UE_API UBodySetup * UStaticMeshComponentReadOnlyToolTarget::GetBodySetup() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675475)

Комментарий исходника

```
IPhysicsDataSource
```

<a id="sym-675713"></a>

## UStaticMeshComponentReadOnlyToolTarget::GetComplexCollisionProvider

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 77 · prototype

```
UE_API IInterface_CollisionDataProvider * UStaticMeshComponentReadOnlyToolTarget::GetComplexCollisionProvider() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675476)

<a id="sym-675714"></a>

## UStaticMeshComponentToolTarget::CommitDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 104 · prototype

```
UE_API void UStaticMeshComponentToolTarget::CommitDynamicMesh(const UE::Geometry::FDynamicMesh3 & Mesh,const FDynamicMeshCommitInfo & CommitInfo)
```

Комментарий исходника

```
IDynamicMeshCommitter
```

<a id="sym-675715"></a>

## UStaticMeshComponentToolTarget::CommitMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 108 · prototype

```
UE_API void UStaticMeshComponentToolTarget::CommitMeshDescription(const FCommitter & Committer,const FCommitMeshParameters & CommitParams=FCommitMeshParameters ())
```

[Разбор связанной реализации](symbols-0676.md#sym-675470)

Комментарий исходника

```
IMeshDescriptionCommitter implementation
```

<a id="sym-675716"></a>

## UStaticMeshComponentToolTarget::GetPolygonGroupToMaterialIndexMap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 114 · function

```
TArray<int32> UStaticMeshComponentToolTarget::GetPolygonGroupToMaterialIndexMap() const
```

Возвращает результат UStaticMeshComponentReadOnlyToolTarget::GetPolygonGroupToMaterialIndexMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает UStaticMeshComponentReadOnlyToolTarget::GetPolygonGroupToMaterialIndexMap()
```

<a id="sym-675717"></a>

## UStaticMeshComponentToolTargetFactory::CanBuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 128 · prototype

```
UE_API bool UStaticMeshComponentToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675478)

<a id="sym-675718"></a>

## UStaticMeshComponentToolTargetFactory::BuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 130 · prototype

```
UE_API UToolTarget * UStaticMeshComponentToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo)
```

[Разбор связанной реализации](symbols-0676.md#sym-675479)

<a id="sym-675719"></a>

## UStaticMeshComponentToolTargetFactory::GetActiveEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 133 · function

```
EMeshLODIdentifier UStaticMeshComponentToolTargetFactory::GetActiveEditingLOD() const
```

AST · строки 133–133

```
133 Возвращает EditingLOD
```

<a id="sym-675720"></a>

## UStaticMeshComponentToolTargetFactory::SetActiveEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 134 · prototype

```
UE_API void UStaticMeshComponentToolTargetFactory::SetActiveEditingLOD(EMeshLODIdentifier NewEditingLOD)
```

[Разбор связанной реализации](symbols-0676.md#sym-675480)

<a id="sym-675721"></a>

## UStaticMeshComponentToolTargetFactory::CanWriteToSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 136 · prototype

```
UE_API bool UStaticMeshComponentToolTargetFactory::CanWriteToSource(const UObject * Source)
```

[Разбор связанной реализации](symbols-0676.md#sym-675481)

<a id="sym-675722"></a>

## UStaticMeshComponentToolTargetFactory::SourceToStaticMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshComponentToolTarget.h, строка 143 · prototype

```
UE_API const UStaticMesh * UStaticMeshComponentToolTargetFactory::SourceToStaticMesh(const UObject * SourceObject)
```

[Разбор связанной реализации](symbols-0676.md#sym-675477)

<a id="sym-675723"></a>

## UStaticMeshReadOnlyToolTarget::SetEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 44 · prototype

```
UE_API void UStaticMeshReadOnlyToolTarget::SetEditingLOD(EMeshLODIdentifier RequestedEditingLOD)
```

[Разбор связанной реализации](symbols-0676.md#sym-675483)

Комментарий исходника

```
Configure active LOD to edit. Can only call this after Component is configured in base UPrimitiveComponentToolTarget.
If requested LOD does not exist, fall back to one that does.
```

<a id="sym-675724"></a>

## UStaticMeshReadOnlyToolTarget::GetEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 47 · function

```
EMeshLODIdentifier UStaticMeshReadOnlyToolTarget::GetEditingLOD() const
```

AST · строки 47–47

```
47 Возвращает EditingLOD
```

<a id="sym-675725"></a>

## UStaticMeshReadOnlyToolTarget::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 50 · prototype

```
UE_API bool UStaticMeshReadOnlyToolTarget::IsValid() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675487)

Комментарий исходника

```
UToolTarget
```

<a id="sym-675726"></a>

## UStaticMeshReadOnlyToolTarget::GetMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 53 · prototype

```
UE_API const FMeshDescription * UStaticMeshReadOnlyToolTarget::GetMeshDescription(const FGetMeshParameters & GetMeshParams=FGetMeshParameters ())
```

[Разбор связанной реализации](symbols-0676.md#sym-675495)

Комментарий исходника

```
IMeshDescriptionProvider implementation
```

<a id="sym-675727"></a>

## UStaticMeshReadOnlyToolTarget::GetEmptyMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 54 · prototype

```
UE_API FMeshDescription UStaticMeshReadOnlyToolTarget::GetEmptyMeshDescription()
```

[Разбор связанной реализации](symbols-0676.md#sym-675501)

<a id="sym-675728"></a>

## UStaticMeshReadOnlyToolTarget::SupportsLODs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 55 · function

```
bool UStaticMeshReadOnlyToolTarget::SupportsLODs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-675729"></a>

## UStaticMeshReadOnlyToolTarget::GetAvailableLODs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 56 · prototype

```
UE_API TArray<EMeshLODIdentifier> UStaticMeshReadOnlyToolTarget::GetAvailableLODs(bool bSkipAutoGenerated=true) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675485)

<a id="sym-675730"></a>

## UStaticMeshReadOnlyToolTarget::GetMeshDescriptionLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 57 · function

```
EMeshLODIdentifier UStaticMeshReadOnlyToolTarget::GetMeshDescriptionLOD() const
```

AST · строки 57–57

```
57 Возвращает EditingLOD
```

<a id="sym-675731"></a>

## UStaticMeshReadOnlyToolTarget::GetPolygonGroupToMaterialIndexMap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 58 · prototype

```
UE_API TArray<int32> UStaticMeshReadOnlyToolTarget::GetPolygonGroupToMaterialIndexMap() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675496)

<a id="sym-675732"></a>

## UStaticMeshReadOnlyToolTarget::MapSectionToMaterialID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 61 · prototype

```
UE_API TArray<int32> UStaticMeshReadOnlyToolTarget::MapSectionToMaterialID(const UStaticMesh * Mesh,EMeshLODIdentifier EditingLOD)
```

[Разбор связанной реализации](symbols-0676.md#sym-675497)

Комментарий исходника

```
helper to get the material mapping returned by GetPolygonGroupToMaterialIndexMap for any static mesh
```

<a id="sym-675733"></a>

## UStaticMeshReadOnlyToolTarget::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 65 · prototype

```
UE_API UE::Geometry::FDynamicMesh3 UStaticMeshReadOnlyToolTarget::GetDynamicMesh()
```

[Разбор связанной реализации](symbols-0676.md#sym-675504)

Комментарий исходника

```
IDynamicMeshProvider
```

<a id="sym-675734"></a>

## UStaticMeshReadOnlyToolTarget::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 66 · prototype

```
UE_API UE::Geometry::FDynamicMesh3 UStaticMeshReadOnlyToolTarget::GetDynamicMesh(const FGetMeshParameters & InGetMeshParams)
```

[Разбор связанной реализации](symbols-0676.md#sym-675505)

<a id="sym-675735"></a>

## UStaticMeshReadOnlyToolTarget::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 70 · prototype

```
UE_API int32 UStaticMeshReadOnlyToolTarget::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675489)

Комментарий исходника

```
IMaterialProvider implementation
```

<a id="sym-675736"></a>

## UStaticMeshReadOnlyToolTarget::GetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 71 · prototype

```
UE_API UMaterialInterface * UStaticMeshReadOnlyToolTarget::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675490)

<a id="sym-675737"></a>

## UStaticMeshReadOnlyToolTarget::GetMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 72 · prototype

```
UE_API void UStaticMeshReadOnlyToolTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bPreferAssetMaterials) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675491)

<a id="sym-675738"></a>

## UStaticMeshReadOnlyToolTarget::CommitMaterialSetUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 73 · prototype

```
UE_API bool UStaticMeshReadOnlyToolTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

[Разбор связанной реализации](symbols-0676.md#sym-675493)

<a id="sym-675739"></a>

## UStaticMeshReadOnlyToolTarget::GetStaticMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 76 · prototype

```
UE_API UStaticMesh * UStaticMeshReadOnlyToolTarget::GetStaticMesh() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675507)

Комментарий исходника

```
IStaticMeshBackedTarget
```

<a id="sym-675740"></a>

## UStaticMeshReadOnlyToolTarget::FGetMeshDescriptionOptions::Default

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 94 · function

```
FGetMeshDescriptionOptions UStaticMeshReadOnlyToolTarget::FGetMeshDescriptionOptions::Default()
```

AST · строки 94–97

```
96 Возвращает FGetMeshDescriptionOptions{}
```

<a id="sym-675741"></a>

## UStaticMeshReadOnlyToolTarget::GetMeshDescriptionWithScaleApplied

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 99 · prototype

```
UE_API const FMeshDescription * UStaticMeshReadOnlyToolTarget::GetMeshDescriptionWithScaleApplied(const UStaticMesh * Mesh,int32 UseLOD,FMeshDescriptionCache & Cache,const FGetMeshDescriptionOptions & Options=FGetMeshDescriptionOptions::Default ())
```

[Разбор связанной реализации](symbols-0676.md#sym-675499)

<a id="sym-675742"></a>

## UStaticMeshReadOnlyToolTarget::HasNonGeneratedLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 113 · prototype

```
UE_API bool UStaticMeshReadOnlyToolTarget::HasNonGeneratedLOD(const UStaticMesh * StaticMesh,EMeshLODIdentifier MeshLOD)
```

[Разбор связанной реализации](symbols-0676.md#sym-675488)

Комментарий исходника

```
returns true if the mesh has a non-generated LOD of the requested level.  Interprets EMeshLODIdentifier::Default as LOD0
```

<a id="sym-675743"></a>

## UStaticMeshReadOnlyToolTarget::GetValidEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 114 · prototype

```
UE_API EMeshLODIdentifier UStaticMeshReadOnlyToolTarget::GetValidEditingLOD(const UStaticMesh * StaticMesh,EMeshLODIdentifier RequestedEditingLOD)
```

[Разбор связанной реализации](symbols-0676.md#sym-675484)

<a id="sym-675744"></a>

## UStaticMeshReadOnlyToolTarget::GetAvailableLODs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 116 · prototype

```
UE_API TArray<EMeshLODIdentifier> UStaticMeshReadOnlyToolTarget::GetAvailableLODs(const UStaticMesh * StaticMesh,bool bSkipAutoGenerated)
```

[Разбор связанной реализации](symbols-0676.md#sym-675486)

<a id="sym-675745"></a>

## UStaticMeshReadOnlyToolTarget::GetMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 117 · prototype

```
UE_API void UStaticMeshReadOnlyToolTarget::GetMaterialSet(const UStaticMesh * StaticMesh,FComponentMaterialSet & MaterialSetOut,bool bPreferAssetMaterials)
```

[Разбор связанной реализации](symbols-0676.md#sym-675492)

<a id="sym-675746"></a>

## UStaticMeshReadOnlyToolTarget::CommitMaterialSetUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 119 · prototype

```
UE_API bool UStaticMeshReadOnlyToolTarget::CommitMaterialSetUpdate(UStaticMesh * SkeletalMesh,const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

[Разбор связанной реализации](symbols-0676.md#sym-675494)

<a id="sym-675747"></a>

## UStaticMeshToolTarget::CommitMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 145 · prototype

```
UE_API void UStaticMeshToolTarget::CommitMeshDescription(const FCommitter & Committer,const FCommitMeshParameters & CommitParams=FCommitMeshParameters ())
```

[Разбор связанной реализации](symbols-0676.md#sym-675502)

Комментарий исходника

```
IMeshDescriptionCommitter implementation
```

<a id="sym-675748"></a>

## UStaticMeshToolTarget::CommitDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 149 · prototype

```
UE_API void UStaticMeshToolTarget::CommitDynamicMesh(const UE::Geometry::FDynamicMesh3 & Mesh,const FDynamicMeshCommitInfo & CommitInfo)
```

Комментарий исходника

```
IDynamicMeshCommitter
```

<a id="sym-675749"></a>

## UStaticMeshToolTarget::GetPolygonGroupToMaterialIndexMap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 155 · function

```
TArray<int32> UStaticMeshToolTarget::GetPolygonGroupToMaterialIndexMap() const
```

Возвращает результат UStaticMeshReadOnlyToolTarget::GetPolygonGroupToMaterialIndexMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает UStaticMeshReadOnlyToolTarget::GetPolygonGroupToMaterialIndexMap()
```

<a id="sym-675750"></a>

## UStaticMeshToolTarget::CommitMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 163 · prototype

```
UE_API void UStaticMeshToolTarget::CommitMeshDescription(UStaticMesh * StaticMesh,const FCommitter & Committer,EMeshLODIdentifier EditingLODIn)
```

[Разбор связанной реализации](symbols-0676.md#sym-675503)

<a id="sym-675751"></a>

## UStaticMeshToolTargetFactory::CanBuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 176 · prototype

```
UE_API bool UStaticMeshToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675508)

<a id="sym-675752"></a>

## UStaticMeshToolTargetFactory::BuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 178 · prototype

```
UE_API UToolTarget * UStaticMeshToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo)
```

[Разбор связанной реализации](symbols-0676.md#sym-675509)

<a id="sym-675753"></a>

## UStaticMeshToolTargetFactory::GetActiveEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 183 · function

```
EMeshLODIdentifier UStaticMeshToolTargetFactory::GetActiveEditingLOD() const
```

AST · строки 183–183

```
183 Возвращает EditingLOD
```

<a id="sym-675754"></a>

## UStaticMeshToolTargetFactory::SetActiveEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 184 · prototype

```
UE_API void UStaticMeshToolTargetFactory::SetActiveEditingLOD(EMeshLODIdentifier NewEditingLOD)
```

[Разбор связанной реализации](symbols-0676.md#sym-675510)

<a id="sym-675755"></a>

## UStaticMeshToolTargetFactory::CanWriteToSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/StaticMeshToolTarget.h, строка 186 · prototype

```
UE_API bool UStaticMeshToolTargetFactory::CanWriteToSource(const UObject * Source)
```

[Разбор связанной реализации](symbols-0676.md#sym-675511)

<a id="sym-675756"></a>

## FVolumeComponentTargetFactory::CanBuild

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentTarget.h, строка 16 · prototype

```
UE_API bool FVolumeComponentTargetFactory::CanBuild(UActorComponent * Candidate)
```

[Разбор связанной реализации](symbols-0676.md#sym-675517)

<a id="sym-675757"></a>

## FVolumeComponentTargetFactory::Build

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentTarget.h, строка 17 · prototype

```
UE_API TUniquePtr<FPrimitiveComponentTarget> FVolumeComponentTargetFactory::Build(UPrimitiveComponent * PrimitiveComponent)
```

[Разбор связанной реализации](symbols-0676.md#sym-675518)

<a id="sym-675758"></a>

## FVolumeComponentTarget::FVolumeComponentTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentTarget.h, строка 25 · prototype

```
UE_API FVolumeComponentTarget::FVolumeComponentTarget(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-0676.md#sym-675512)

<a id="sym-675759"></a>

## FVolumeComponentTarget::GetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentTarget.h, строка 27 · prototype

```
UE_API FMeshDescription * FVolumeComponentTarget::GetMesh()
```

[Разбор связанной реализации](symbols-0676.md#sym-675513)

<a id="sym-675760"></a>

## FVolumeComponentTarget::CommitMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentTarget.h, строка 28 · prototype

```
UE_API void FVolumeComponentTarget::CommitMesh(const FCommitter &)
```

[Разбор связанной реализации](symbols-0676.md#sym-675516)

<a id="sym-675761"></a>

## FVolumeComponentTarget::GetMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentTarget.h, строка 30 · prototype

```
UE_API void FVolumeComponentTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bAssetMaterials) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675514)

<a id="sym-675762"></a>

## FVolumeComponentTarget::CommitMaterialSetUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentTarget.h, строка 31 · function

```
void FVolumeComponentTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

Границы Ctags · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-675763"></a>

## FVolumeComponentTarget::HasSameSourceData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentTarget.h, строка 33 · prototype

```
UE_API bool FVolumeComponentTarget::HasSameSourceData(const FPrimitiveComponentTarget & OtherTarget) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675515)

<a id="sym-675764"></a>

## FVolumeComponentTarget::GetVolumeToMeshOptions

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentTarget.h, строка 35 · function

```
const UE::Conversion::FVolumeToMeshOptions & FVolumeComponentTarget::GetVolumeToMeshOptions()
```

Границы Ctags · строки 35–35

```
35 Возвращает VolumeToMeshOptions
```

<a id="sym-675765"></a>

## UVolumeComponentToolTarget::UVolumeComponentToolTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentToolTarget.h, строка 43 · prototype

```
UE_API UVolumeComponentToolTarget::UVolumeComponentToolTarget()
```

[Разбор связанной реализации](symbols-0676.md#sym-675519)

<a id="sym-675766"></a>

## UVolumeComponentToolTarget::GetVolumeToMeshOptions

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentToolTarget.h, строка 45 · function

```
const UE::Conversion::FVolumeToMeshOptions & UVolumeComponentToolTarget::GetVolumeToMeshOptions()
```

Границы Ctags · строки 45–45

```
45 Возвращает VolumeToMeshOptions
```

<a id="sym-675767"></a>

## UVolumeComponentToolTarget::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentToolTarget.h, строка 48 · prototype

```
UE_API UE::Geometry::FDynamicMesh3 UVolumeComponentToolTarget::GetDynamicMesh()
```

[Разбор связанной реализации](symbols-0676.md#sym-675523)

Комментарий исходника

```
IDynamicMeshProvider implementation
```

<a id="sym-675768"></a>

## UVolumeComponentToolTarget::CommitDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentToolTarget.h, строка 51 · prototype

```
UE_API void UVolumeComponentToolTarget::CommitDynamicMesh(const UE::Geometry::FDynamicMesh3 & Mesh,const FDynamicMeshCommitInfo &)
```

[Разбор связанной реализации](symbols-0676.md#sym-675524)

Комментарий исходника

```
IDynamicMeshCommitter implementation
```

<a id="sym-675769"></a>

## UVolumeComponentToolTarget::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentToolTarget.h, строка 55 · prototype

```
UE_API int32 UVolumeComponentToolTarget::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675520)

Комментарий исходника

```
IMaterialProvider implementation
```

<a id="sym-675770"></a>

## UVolumeComponentToolTarget::GetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentToolTarget.h, строка 56 · prototype

```
UE_API UMaterialInterface * UVolumeComponentToolTarget::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675521)

<a id="sym-675771"></a>

## UVolumeComponentToolTarget::GetMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentToolTarget.h, строка 58 · prototype

```
UE_API void UVolumeComponentToolTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bPreferAssetMaterials) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675522)

Комментарий исходника

```
Ignores bPreferAssetMaterials
```

<a id="sym-675772"></a>

## UVolumeComponentToolTarget::CommitMaterialSetUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentToolTarget.h, строка 61 · function

```
bool UVolumeComponentToolTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-675773"></a>

## UVolumeComponentToolTarget::GetMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentToolTarget.h, строка 64 · prototype

```
UE_API const FMeshDescription * UVolumeComponentToolTarget::GetMeshDescription(const FGetMeshParameters & GetMeshParams=FGetMeshParameters ())
```

[Разбор связанной реализации](symbols-0676.md#sym-675525)

Комментарий исходника

```
IMeshDescriptionProvider implementation
```

<a id="sym-675774"></a>

## UVolumeComponentToolTarget::GetEmptyMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentToolTarget.h, строка 65 · prototype

```
UE_API FMeshDescription UVolumeComponentToolTarget::GetEmptyMeshDescription()
```

[Разбор связанной реализации](symbols-0676.md#sym-675526)

<a id="sym-675775"></a>

## UVolumeComponentToolTarget::CommitMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentToolTarget.h, строка 68 · prototype

```
UE_API void UVolumeComponentToolTarget::CommitMeshDescription(const FCommitter & Committer,const FCommitMeshParameters & CommitMeshParams=FCommitMeshParameters ())
```

[Разбор связанной реализации](symbols-0676.md#sym-675527)

Комментарий исходника

```
IMeshDescritpionCommitter implementation
```

<a id="sym-675776"></a>

## UVolumeComponentToolTarget::GetBodySetup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentToolTarget.h, строка 72 · prototype

```
UE_API UBodySetup * UVolumeComponentToolTarget::GetBodySetup() const
```

[Разбор связанной реализации](symbols-0676.md#sym-675528)

Комментарий исходника

```
IPhysicsDataSource implementation
```

<a id="sym-675777"></a>

## UVolumeComponentToolTarget::GetComplexCollisionProvider

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentToolTarget.h, строка 74 · function

```
IInterface_CollisionDataProvider * UVolumeComponentToolTarget::GetComplexCollisionProvider() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 74–74

```
74 Возвращает nullptr
```

<a id="sym-675778"></a>

## UVolumeComponentToolTargetFactory::CanBuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentToolTarget.h, строка 96 · prototype

```
UE_API bool UVolumeComponentToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo) const
```

[Разбор связанной реализации](symbols-0676.md#sym-675529)

<a id="sym-675779"></a>

## UVolumeComponentToolTargetFactory::BuildTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/Public/ToolTargets/VolumeComponentToolTarget.h, строка 98 · prototype

```
UE_API UToolTarget * UVolumeComponentToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo)
```

[Разбор связанной реализации](symbols-0676.md#sym-675530)

<a id="sym-675780"></a>

## FMeshBoundaryCache::Calculate

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/BaseOps/SimpleMeshProcessingBaseOp.cpp, строка 10 · function

```
void FMeshBoundaryCache::Calculate(const FDynamicMesh3 & Mesh)
```

AST · строки 10–27

```
12 Объявляет — int32 NV = Mesh.MaxVertexID();
15 Вызывает bIsBoundary.SetNum(NV)
16 Вызывает ParallelFor(NV, [&](int32 vid) { bIsBoundary[vid] = Mesh.IsBoundaryVertex(vid) && Mesh.IsReferencedVertex(vid); })
20 Цикл — for (int32 vid = 0; vid < NV; ++vid)
22   Если (bIsBoundary[vid])
24     Вызывает BoundaryVerts.Add(vid)
```

<a id="sym-675781"></a>

## FMeshBoundaryCache::Calculate::__anon47e114800102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/BaseOps/SimpleMeshProcessingBaseOp.cpp, строка 17 · function

```
FMeshBoundaryCache::Calculate::__anon47e114800102(int32 vid)
```

Лямбда AST · строки 17–19

```
16 Захват лямбды — [&]
18 Записывает в bIsBoundary[vid] значение Mesh.IsBoundaryVertex(vid) && Mesh.IsReferencedVertex(vid)
```

<a id="sym-675782"></a>

## FSimpleMeshProcessingBaseOp::FSimpleMeshProcessingBaseOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/BaseOps/SimpleMeshProcessingBaseOp.cpp, строка 30 · function

```
FSimpleMeshProcessingBaseOp::FSimpleMeshProcessingBaseOp(const FDynamicMesh3 * Mesh)
```

AST · строки 30–41

```
30 Инициализирует — : FDynamicMeshOperator()
34 Вызывает ResultMesh->Copy(*Mesh)
36 Вызывает PositionBuffer.SetNum(ResultMesh->MaxVertexID())
37 Перебор — for (int vid : ResultMesh->VertexIndicesItr())
39   Записывает в PositionBuffer[vid] значение ResultMesh->GetVertex(vid)
```

<a id="sym-675783"></a>

## FSimpleMeshProcessingBaseOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/BaseOps/SimpleMeshProcessingBaseOp.cpp, строка 43 · function

```
void FSimpleMeshProcessingBaseOp::SetTransform(const FTransformSRT3d & XForm)
```

Выполняет присваивание ResultTransform из XForm. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в ResultTransform значение XForm
```

<a id="sym-675784"></a>

## FSimpleMeshProcessingBaseOp::UpdateResultMeshPositions

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/BaseOps/SimpleMeshProcessingBaseOp.cpp, строка 50 · function

```
void FSimpleMeshProcessingBaseOp::UpdateResultMeshPositions()
```

AST · строки 50–57

```
52 Перебор — for (int32 vid : ResultMesh->VertexIndicesItr())
54   Объявляет — const FVector3d Pos = PositionBuffer[vid];
55   Вызывает ResultMesh->SetVertex(vid, Pos)
```

<a id="sym-675785"></a>

## FSimpleMeshProcessingBaseOp::UpdateResultMeshNormals

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/BaseOps/SimpleMeshProcessingBaseOp.cpp, строка 60 · function

```
void FSimpleMeshProcessingBaseOp::UpdateResultMeshNormals()
```

AST · строки 60–73

```
62 Если (ResultMesh->HasAttributes() && ResultMesh->Attributes()->PrimaryNormals() != nullptr)
64   Объявляет — FMeshNormals Normals(ResultMesh.Get());
65   Объявляет — FDynamicMeshNormalOverlay* NormalOverlay = ResultMesh->Attributes()->PrimaryNormals();
66   Вызывает Normals.RecomputeOverlayNormals(NormalOverlay)
67   Вызывает Normals.CopyToOverlay(NormalOverlay)
69 Иначе
71   Вызывает FMeshNormals::QuickComputeVertexNormals(*ResultMesh)
```

<a id="sym-675786"></a>

## FVoxelBaseOp::PostProcessResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/BaseOps/VoxelBaseOp.cpp, строка 14 · function

```
void FVoxelBaseOp::PostProcessResult(FProgressCancel * Progress,double MeshCellSize)
```

AST · строки 14–94

```
16 Если (Progress && Progress->Cancelled())
18   Завершает вызов без значения
21 Если (bRemoveInternalSurfaces)
23   Вызывает UE::MeshAutoRepair::RemoveInternalTriangles(*ResultMesh.Get(), true, EOcclusionTriangleSampling::Centroids, EOcclusionCalculationMode::FastWindingNumber, 0, .5, true)
26 Если (Progress && Progress->Cancelled())
28   Завершает вызов без значения
31 Объявляет — bool bFixNormals = bAutoSimplify;
33 Объявляет — FQEMSimplification Reducer(ResultMesh.Get());
34 Записывает в Reducer.Progress значение Progress
35 Вызывает Reducer.FastCollapsePass(MeshCellSize * .5, 3, true)
37 Если (bAutoSimplify)
39   Объявляет — const double MaxDisplacementSqr = SimplifyMaxErrorFactor * SimplifyMaxErrorFactor * MeshCellSize * MeshCellSize;
40   Вызывает Reducer.SimplifyToMaxError(MaxDisplacementSqr)
44 Если (Progress && Progress->Cancelled())
46   Завершает вызов без значения
49 Если (bFixNormals)
51   Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> OpResultMesh(ExtractResult().Release());
52   Вызывает OpResultMesh->EnableAttributes()
55   Объявляет — FEditNormalsOp EditNormalsOp;
56   Записывает в EditNormalsOp.OriginalMesh значение OpResultMesh
57   Записывает в EditNormalsOp.bFixInconsistentNormals значение false
58   Записывает в EditNormalsOp.bInvertNormals значение false
59   Записывает в EditNormalsOp.bRecomputeNormals значение true
60   Записывает в EditNormalsOp.NormalCalculationMethod значение ENormalCalculationMethod::AreaAngleWeighting
61   Записывает в EditNormalsOp.SplitNormalMethod значение ESplitNormalMethod::FaceNormalThreshold
62   Записывает в EditNormalsOp.bAllowSharpVertices значение false
63   Записывает в EditNormalsOp.NormalSplitThreshold значение 60.f
65   Вызывает EditNormalsOp.SetTransform(FTransform(ResultTransform))
66   Вызывает EditNormalsOp.CalculateResult(Progress)
68   Записывает в ResultMesh значение EditNormalsOp.ExtractResult()
70 Иначе
73   Если (ResultMesh->HasAttributes())
75     Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(ResultMesh->Attributes()->PrimaryNormals(), false)
77   Иначе
79     Вызывает FMeshNormals::QuickComputeVertexNormals(*ResultMesh.Get())
83 Если (Progress && Progress->Cancelled())
85   Завершает вызов без значения
88 Если (MinComponentVolume > 0 || MinComponentArea > 0)
90   Объявляет — FDynamicMeshEditor ComponentRemover(ResultMesh.Get());
91   Вызывает ComponentRemover.RemoveSmallComponents(MinComponentVolume, MinComponentArea)
```

<a id="sym-675787"></a>

## FEditNormalsOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/EditNormalsOp.cpp, строка 17 · function

```
void FEditNormalsOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в ResultTransform значение Transform
```

<a id="sym-675788"></a>

## FEditNormalsOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/EditNormalsOp.cpp, строка 22 · function

```
void FEditNormalsOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 22–52

```
24 Если (Progress && Progress->Cancelled())
26   Завершает вызов без значения
28 Объявляет — bool bDiscardAttributes = false;
29 Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, !bDiscardAttributes)
31 Если (!ensureMsgf(ResultMesh->HasAttributes(), TEXT("Attributes not found on mesh? Conversion should always create them, so this operator should not need to do so.")))
33   Вызывает ResultMesh->EnableAttributes()
36 Если (Progress && Progress->Cancelled())
38   Завершает вызов без значения
43 Если (EditTriangles.IsEmpty() && EditVertices.IsEmpty())
46   Вызывает CalculateResultWholeMesh(Progress)
48 Иначе
50   Вызывает CalculateResultSelection(Progress)
```

<a id="sym-675789"></a>

## FEditNormalsOp::CalculateResultWholeMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/EditNormalsOp.cpp, строка 54 · function

```
void FEditNormalsOp::CalculateResultWholeMesh(FProgressCancel * Progress)
```

AST · строки 54–173

```
57 Объявляет — bool bNeedsRecompute = bRecomputeNormals || SplitNormalMethod != ESplitNormalMethod::UseExistingTopology;
59 Если (bFixInconsistentNormals)
61   Объявляет — FMeshRepairOrientation Repair(ResultMesh.Get());
62   Вызывает Repair.OrientComponents()
64   Если (Progress && Progress->Cancelled())
66     Завершает вызов без значения
68   Объявляет — FDynamicMeshAABBTree3 Tree(ResultMesh.Get());
69   Вызывает Repair.SolveGlobalOrientation(&Tree)
72 Если (Progress && Progress->Cancelled())
74   Завершает вызов без значения
77 Если (bInvertNormals)
79   Перебор — for (int TID : ResultMesh->TriangleIndicesItr())
81     Вызывает ResultMesh->ReverseTriOrientation(TID)
85   Если (!bNeedsRecompute)
87     Объявляет — FDynamicMeshNormalOverlay* Normals = ResultMesh->Attributes()->PrimaryNormals();
88     Перебор — for (int ElID : Normals->ElementIndicesItr())
90       Объявляет — auto El = Normals->GetElement(ElID);
91       Вызывает Normals->SetElement(ElID, -El)
96 Если (Progress && Progress->Cancelled())
98   Завершает вызов без значения
101 Объявляет — float NormalDotProdThreshold = FMathf::Cos(NormalSplitThreshold * FMathf::DegToRad);
103 Объявляет — FMeshNormals FaceNormals(ResultMesh.Get());
104 Если (SplitNormalMethod != ESplitNormalMethod::UseExistingTopology)
106   Если (SplitNormalMethod == ESplitNormalMethod::FaceNormalThreshold)
108     Вызывает FaceNormals.ComputeTriangleNormals()
109     Объявляет — const TArray<FVector3d>& Normals = FaceNormals.GetNormals();
110     Вызывает ResultMesh->Attributes()->PrimaryNormals()->CreateFromPredicate([&Normals, &NormalDotProdThreshold](int VID, int TA, int TB) { return Normals[TA].Dot(Normals[TB]) > NormalDotProdThreshold; }, 0)
115   Иначе
115     Если (SplitNormalMethod == ESplitNormalMethod::PerTriangle)
117       Вызывает FMeshNormals::InitializeMeshToPerTriangleNormals(ResultMesh.Get())
119     Иначе
119       Если (SplitNormalMethod == ESplitNormalMethod::PerVertex)
121         Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(ResultMesh->Attributes()->PrimaryNormals(), false)
123       Иначе
125         Объявляет — FPolygroupSet DefaultGroups(ResultMesh.Get());
126         Объявляет — FPolygroupSet& UsePolygroups = (MeshPolygroups.IsValid()) ? *MeshPolygroups : DefaultGroups;
128         Вызывает ResultMesh->Attributes()->PrimaryNormals()->CreateFromPredicate([this, &UsePolygroups](int VID, int TA, int TB) { return UsePolygroups.GetTriangleGroup(TA) == UsePolygroups.GetTriangleGroup(TB); }, 0)
135 Если (Progress && Progress->Cancelled())
137   Завершает вызов без значения
140 Объявляет — bool bAreaWeight = (NormalCalculationMethod == ENormalCalculationMethod::AreaWeighted || NormalCalculationMethod == ENormalCalculationMethod::AreaAngleWeighting);
141 Объявляет — bool bAngleWeight = (NormalCalculationMethod == ENormalCalculationMethod::AngleWeighted || NormalCalculationMethod == ENormalCalculationMethod::AreaAngleWeighting);
143 Если (bNeedsRecompute)
145   Объявляет — FMeshNormals MeshNormals(ResultMesh.Get());
146   Вызывает MeshNormals.RecomputeOverlayNormals(ResultMesh->Attributes()->PrimaryNormals(), bAreaWeight, bAngleWeight)
147   Вызывает MeshNormals.CopyToOverlay(ResultMesh->Attributes()->PrimaryNormals(), false)
150 Если (Progress && Progress->Cancelled())
152   Завершает вызов без значения
155 Если (SplitNormalMethod == ESplitNormalMethod::FaceNormalThreshold && bAllowSharpVertices)
157   Вызывает ResultMesh->Attributes()->PrimaryNormals()->SplitVerticesWithPredicate( [this, &FaceNormals, &NormalDotProdThreshold](int ElementID, int TriID) { FVector3f ElNormal; ResultMesh->Attributes()->PrimaryNormals()->GetElement(ElementID, ElNormal); return ElNormal.Dot(FVector3f(FaceNormals.GetNormals()[TriID])) <= NormalDotProdThreshold; }, [this, &FaceNormals](int ElementIdx, int TriID, float* FillVect) { FVector3f N(FaceNormals.GetNormals()[TriID]); FillVect[0] = N.X; FillVect[1] = N.Y; FillVect[2] = N.Z; } )
```

<a id="sym-675790"></a>

## FEditNormalsOp::CalculateResultWholeMesh::__anon476ec4390102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/EditNormalsOp.cpp, строка 111 · function

```
FEditNormalsOp::CalculateResultWholeMesh::__anon476ec4390102(int VID, int TA, int TB)
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [&Normals, &NormalDotProdThreshold]
112 Возвращает Normals[TA].Dot(Normals[TB]) > NormalDotProdThreshold
```

<a id="sym-675791"></a>

## FEditNormalsOp::CalculateResultWholeMesh::__anon476ec4390202

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/EditNormalsOp.cpp, строка 129 · function

```
FEditNormalsOp::CalculateResultWholeMesh::__anon476ec4390202(int VID, int TA, int TB)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [this, &UsePolygroups]
130 Возвращает UsePolygroups.GetTriangleGroup(TA) == UsePolygroups.GetTriangleGroup(TB)
```

<a id="sym-675792"></a>

## FEditNormalsOp::CalculateResultWholeMesh::__anon476ec4390302

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/EditNormalsOp.cpp, строка 159 · function

```
FEditNormalsOp::CalculateResultWholeMesh::__anon476ec4390302(int ElementID, int TriID)
```

Лямбда AST · строки 159–163

```
158 Захват лямбды — [this, &FaceNormals, &NormalDotProdThreshold]
160 Объявляет — FVector3f ElNormal;
161 Вызывает ResultMesh->Attributes()->PrimaryNormals()->GetElement(ElementID, ElNormal)
162 Возвращает ElNormal.Dot(FVector3f(FaceNormals.GetNormals()[TriID])) <= NormalDotProdThreshold
```

<a id="sym-675793"></a>

## FEditNormalsOp::CalculateResultWholeMesh::__anon476ec4390402

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/EditNormalsOp.cpp, строка 165 · function

```
FEditNormalsOp::CalculateResultWholeMesh::__anon476ec4390402(int ElementIdx, int TriID, float* FillVect)
```

Лямбда AST · строки 165–170

```
164 Захват лямбды — [this, &FaceNormals]
166 Объявляет — FVector3f N(FaceNormals.GetNormals()[TriID]);
167 Записывает в FillVect[0] значение N.X
168 Записывает в FillVect[1] значение N.Y
169 Записывает в FillVect[2] значение N.Z
```

<a id="sym-675794"></a>

## FEditNormalsOp::CalculateResultSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/EditNormalsOp.cpp, строка 175 · function

```
void FEditNormalsOp::CalculateResultSelection(FProgressCancel * Progress)
```

AST · строки 175–347

```
178 Объявляет — bool bNeedsRecompute = bRecomputeNormals || SplitNormalMethod != ESplitNormalMethod::UseExistingTopology;
182 Объявляет — FDynamicMeshNormalOverlay& ResultNormals = *ResultMesh->Attributes()->PrimaryNormals();
184 Если (bInvertNormals)
186   Если (Progress && Progress->Cancelled())
188     Завершает вызов без значения
191   Объявляет — constexpr int MinEditVerticesForReverse = 2;
192   Операция — static_assert(MinEditVerticesForReverse >= 1 && MinEditVerticesForReverse <= 3);
194   Перебор — for (int TID : EditTriangles)
196     Объявляет — const FIndex3i Vids = ResultMesh->GetTriangle(TID);
198     Объявляет — int NumEditVertices = 0;
199     Обновляет NumEditVertices операцией += с (int)EditVertices.Contains(Vids.A)
200     Если (NumEditVertices >= MinEditVerticesForReverse)
202       Вызывает ResultMesh->ReverseTriOrientation(TID)
203       Переходит к следующей итерации — continue;
206     Обновляет NumEditVertices операцией += с (int)EditVertices.Contains(Vids.B)
207     Если (NumEditVertices >= MinEditVerticesForReverse)
209       Вызывает ResultMesh->ReverseTriOrientation(TID)
210       Переходит к следующей итерации — continue;
213     Обновляет NumEditVertices операцией += с (int)EditVertices.Contains(Vids.C)
214     Если (NumEditVertices >= MinEditVerticesForReverse)
216       Вызывает ResultMesh->ReverseTriOrientation(TID)
217       Переходит к следующей итерации — continue;
220     Вызывает ensure(NumEditVertices >= 1)
223   Если (!bNeedsRecompute)
225     Объявляет — TArray<int> ElementTriangles;
226     Перебор — for (int ElID : ResultNormals.ElementIndicesItr())
228       Если (EditVertices.Find(ResultNormals.GetParentVertex(ElID)))
230         Вызывает ElementTriangles.Reset()
231         Вызывает ResultNormals.GetElementTriangles(ElID, ElementTriangles)
232         Перебор — for (int TID : ElementTriangles)
234           Если (EditTriangles.Find(TID))
236             Объявляет — FVector3f El = ResultNormals.GetElement(ElID);
237             Вызывает ResultNormals.SetElement(ElID, -El)
238             Выходит из ближайшего цикла или switch — break;
246 Объявляет — FDynamicMeshNormalOverlay Workspace(ResultMesh.Get());
247 Вызывает Workspace.Copy(*ResultMesh->Attributes()->PrimaryNormals())
249 Объявляет — FMeshNormals FaceNormals(ResultMesh.Get());
250 Если (SplitNormalMethod != ESplitNormalMethod::UseExistingTopology)
252   Если (Progress && Progress->Cancelled())
254     Завершает вызов без значения
257   Если (SplitNormalMethod == ESplitNormalMethod::FaceNormalThreshold)
259     Вызывает FaceNormals.ComputeTriangleNormals()
260     Объявляет — const TArray<FVector3d>& Normals = FaceNormals.GetNormals();
262     Объявляет — const float NormalDotProdThreshold = FMathf::Cos(NormalSplitThreshold * FMathf::DegToRad);
263     Вызывает Workspace.CreateFromPredicate( [&Normals, &NormalDotProdThreshold](int VID, int TA, int TB) { return Normals[TA].Dot(Normals[TB]) > NormalDotProdThreshold; }, 0)
269   Иначе
269     Если (SplitNormalMethod == ESplitNormalMethod::PerTriangle)
271       Вызывает FMeshNormals::InitializeOverlayToPerTriangleNormals(&Workspace)
273     Иначе
273       Если (SplitNormalMethod == ESplitNormalMethod::PerVertex)
275         Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(&Workspace, false)
277       Иначе
279         Вызывает ensure(SplitNormalMethod == ESplitNormalMethod::FaceGroupID)
281         Объявляет — FPolygroupSet DefaultGroups(ResultMesh.Get());
282         Объявляет — FPolygroupSet& UsePolygroups = (MeshPolygroups.IsValid()) ? *MeshPolygroups : DefaultGroups;
284         Вызывает Workspace.CreateFromPredicate([this, &UsePolygroups](int VID, int TA, int TB) { return UsePolygroups.GetTriangleGroup(TA) == UsePolygroups.GetTriangleGroup(TB); }, 0)
295 Если (bNeedsRecompute)
297   Если (Progress && Progress->Cancelled())
299     Завершает вызов без значения
302   Объявляет — const bool bAreaWeight = NormalCalculationMethod == ENormalCalculationMethod::AreaWeighted || NormalCalculationMethod == ENormalCalculationMethod::AreaAngleWeighting;
305   Объявляет — const bool bAngleWeight = NormalCalculationMethod == ENormalCalculationMethod::AngleWeighted || NormalCalculationMethod == ENormalCalculationMethod::AreaAngleWeighting;
309   Объявляет — FMeshNormals MeshNormals(ResultMesh.Get());
310   Вызывает MeshNormals.RecomputeOverlayNormals(&Workspace, bAreaWeight, bAngleWeight)
311   Вызывает MeshNormals.CopyToOverlay(&Workspace, false)
314 Если (SplitNormalMethod == ESplitNormalMethod::FaceNormalThreshold && bAllowSharpVertices)
316   Если (Progress && Progress->Cancelled())
318     Завершает вызов без значения
321   Объявляет — const float NormalDotProdThreshold = FMathf::Cos(NormalSplitThreshold * FMathf::DegToRad);
322   Вызывает Workspace.SplitVerticesWithPredicate( [this, &FaceNormals, &NormalDotProdThreshold, &Workspace](int ElementID, int TriID) { FVector3f ElNormal; Workspace.GetElement(ElementID, ElNormal); return ElNormal.Dot(FVector3f(FaceNormals.GetNormals()[TriID])) <= NormalDotProdThreshold; }, [this, &FaceNormals](int ElementIdx, int TriID, float* FillVect) { FVector3f N(FaceNormals.GetNormals()[TriID]); FillVect[0] = N.X; FillVect[1] = N.Y; FillVect[2] = N.Z; } )
340 Объявляет — FDynamicMeshEditor Editor(ResultMesh.Get());
341 Вызывает Editor.AppendElementSubset( ResultMesh.Get(), EditTriangles, EditVertices, &Workspace, &ResultNormals)
```

<a id="sym-675795"></a>

## FEditNormalsOp::CalculateResultSelection::__anon476ec4390502

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/EditNormalsOp.cpp, строка 265 · function

```
FEditNormalsOp::CalculateResultSelection::__anon476ec4390502(int VID, int TA, int TB)
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — [&Normals, &NormalDotProdThreshold]
266 Возвращает Normals[TA].Dot(Normals[TB]) > NormalDotProdThreshold
```

<a id="sym-675796"></a>

## FEditNormalsOp::CalculateResultSelection::__anon476ec4390602

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/EditNormalsOp.cpp, строка 285 · function

```
FEditNormalsOp::CalculateResultSelection::__anon476ec4390602(int VID, int TA, int TB)
```

Лямбда AST · строки 285–287

```
284 Захват лямбды — [this, &UsePolygroups]
286 Возвращает UsePolygroups.GetTriangleGroup(TA) == UsePolygroups.GetTriangleGroup(TB)
```

<a id="sym-675797"></a>

## FEditNormalsOp::CalculateResultSelection::__anon476ec4390702

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/EditNormalsOp.cpp, строка 324 · function

```
FEditNormalsOp::CalculateResultSelection::__anon476ec4390702(int ElementID, int TriID)
```

Лямбда AST · строки 324–328

```
323 Захват лямбды — [this, &FaceNormals, &NormalDotProdThreshold, &Workspace]
325 Объявляет — FVector3f ElNormal;
326 Вызывает Workspace.GetElement(ElementID, ElNormal)
327 Возвращает ElNormal.Dot(FVector3f(FaceNormals.GetNormals()[TriID])) <= NormalDotProdThreshold
```

<a id="sym-675798"></a>

## FEditNormalsOp::CalculateResultSelection::__anon476ec4390802

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/EditNormalsOp.cpp, строка 330 · function

```
FEditNormalsOp::CalculateResultSelection::__anon476ec4390802(int ElementIdx, int TriID, float* FillVect)
```

Лямбда AST · строки 330–335

```
329 Захват лямбды — [this, &FaceNormals]
331 Объявляет — FVector3f N(FaceNormals.GetNormals()[TriID]);
332 Записывает в FillVect[0] значение N.X
333 Записывает в FillVect[1] значение N.Y
334 Записывает в FillVect[2] значение N.Z
```

<a id="sym-675799"></a>

## __anonbf4137860111::LoopIsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/HoleFillOp.cpp, строка 19 · function

```
bool __anonbf4137860111::LoopIsValid(const FDynamicMesh3 & Mesh,const FEdgeLoop & Loop)
```

AST · строки 19–50

```
21 Если (Loop.Edges.Num() == 0)
23   Возвращает false
26 Перебор — for (int EdgeID : Loop.Edges)
28   Если (!Mesh.IsBoundaryEdge(EdgeID))
30     Возвращает false
34 Объявляет — FEdgeLoop CheckLoop(&Mesh, Loop.Vertices, Loop.Edges);
35 Если (!CheckLoop.CheckValidity(EValidityCheckFailMode::ReturnOnly))
37   Возвращает false
40 Перебор — for (int VertexID : Loop.Vertices)
42   Если (!Mesh.IsBoundaryVertex(VertexID))
45     Вызывает check(false)
49 Возвращает true
```

<a id="sym-675800"></a>

## __anonbf4137860111::LoopIsAnIsolatedTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/HoleFillOp.cpp, строка 54 · function

```
bool __anonbf4137860111::LoopIsAnIsolatedTriangle(const FDynamicMesh3 & Mesh,const FEdgeLoop & Loop,int & TriangleID)
```

AST · строки 54–79

```
56 Если (Loop.Edges.Num() != 3)
58   Возвращает false
61 Вызывает check(Mesh.IsBoundaryEdge(Loop.Edges[0]))
62 Вызывает check(Mesh.IsBoundaryEdge(Loop.Edges[1]))
63 Вызывает check(Mesh.IsBoundaryEdge(Loop.Edges[2]))
65 Объявляет — FDynamicMesh3::FEdge Edge0 = Mesh.GetEdge(Loop.Edges[0]);
66 Объявляет — FDynamicMesh3::FEdge Edge1 = Mesh.GetEdge(Loop.Edges[1]);
67 Объявляет — FDynamicMesh3::FEdge Edge2 = Mesh.GetEdge(Loop.Edges[2]);
70 Записывает в TriangleID значение Edge0.Tri[0]
71 Если (TriangleID != Edge1.Tri[0])
71   Возвращает false
72 Если (TriangleID != Edge2.Tri[0])
72   Возвращает false
75 Объявляет — const FIndex3i& Verts = Mesh.GetTriangle(TriangleID);
76 Возвращает ((Mesh.GetVtxTriangleCount(Verts[0]) == 1) && (Mesh.GetVtxTriangleCount(Verts[1]) == 1) && (Mesh.GetVtxTriangleCount(Verts[2]) == 1))
```

<a id="sym-675801"></a>

## __anonbf4137860111::MakeSmoothHoleFiller

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/HoleFillOp.cpp, строка 81 · function

```
TUniquePtr<FSmoothHoleFiller> __anonbf4137860111::MakeSmoothHoleFiller(FDynamicMesh3 & Mesh,FEdgeLoop & Loop,const FSmoothFillOptions & Options)
```

AST · строки 81–86

```
83 Объявляет — TUniquePtr<FSmoothHoleFiller> Filler = MakeUnique<FSmoothHoleFiller>(Mesh, Loop);
84 Записывает в Filler->FillOptions значение Options
85 Возвращает Filler
```

<a id="sym-675802"></a>

## __anonbf4137860111::FindParentVertexInBaseTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/HoleFillOp.cpp, строка 90 · function

```
int __anonbf4137860111::FindParentVertexInBaseTriangle(const FDynamicMeshUVOverlay & UVOverlay,int ElementID,int TriangleID)
```

AST · строки 90–96

```
92 Объявляет — const FDynamicMesh3* Mesh = UVOverlay.GetParentMesh();
93 Объявляет — const FIndex3i BaseTriangle = Mesh->GetTriangle(TriangleID);
94 Объявляет — int ParentVertex = UVOverlay.GetParentVertex(ElementID);
95 Возвращает BaseTriangle.IndexOf(ParentVertex)
```

<a id="sym-675803"></a>

## __anonbf4137860111::Area

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/HoleFillOp.cpp, строка 98 · function

```
float __anonbf4137860111::Area(FDynamicMeshUVOverlay & UVOverlay,FIndex3i & Tri)
```

AST · строки 98–103

```
100 Объявляет — const FVector2f AB = UVOverlay.GetElement(Tri[1]) - UVOverlay.GetElement(Tri[0]);
101 Объявляет — const FVector2f AC = UVOverlay.GetElement(Tri[2]) - UVOverlay.GetElement(Tri[0]);
102 Возвращает 0.5f * FMathd::Abs(AB.X * AC.Y - AB.Y * AC.X)
```

<a id="sym-675804"></a>

## __anonbf4137860111::SetUVTriangleFromAdjacentTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/HoleFillOp.cpp, строка 108 · function

```
void __anonbf4137860111::SetUVTriangleFromAdjacentTriangle(FDynamicMeshUVOverlay & UVOverlay,int AdjacentTriangle,int NewTriangleID,FIndex3i & NewTriangleElements)
```

AST · строки 108–164

```
113 Объявляет — const FDynamicMesh3* Mesh = UVOverlay.GetParentMesh();
114 Объявляет — FIndex3i AdjacentTriangleElements = UVOverlay.GetTriangle(AdjacentTriangle);
117 Объявляет — TStaticArray<FVector2f, 2> EdgeElements;
118 Объявляет — int FoundElements = 0;
119 Объявляет — FVector2f OppositeVertexPosition;
120 Цикл — for (int AdjacentTriVertexIndex = 0; AdjacentTriVertexIndex < 3; ++AdjacentTriVertexIndex)
122   Объявляет — int IndexInBaseTriangle = FindParentVertexInBaseTriangle(UVOverlay, AdjacentTriangleElements[AdjacentTriVertexIndex], NewTriangleID);
123   Если (IndexInBaseTriangle >= 0)
125     Записывает в NewTriangleElements[IndexInBaseTriangle] значение AdjacentTriangleElements[AdjacentTriVertexIndex]
126     Записывает в EdgeElements[FoundElements] значение UVOverlay.GetElement(AdjacentTriangleElements[AdjacentTriVertexIndex])
127     Операция — ++FoundElements
129   Иначе
131     Записывает в OppositeVertexPosition значение UVOverlay.GetElement(AdjacentTriangleElements[AdjacentTriVertexIndex])
134 Вызывает check(FoundElements == 2)
137 Объявляет — FIndex3i TriangleVertices = Mesh->GetTriangle(NewTriangleID);
138 Объявляет — FVector2f NewElement = 0.5f * (EdgeElements[0] + EdgeElements[1]);
140 Объявляет — bool bIsDegen = ( Distance(EdgeElements[0], EdgeElements[1]) == 0.0f);
141 Если (!bIsDegen)
145   Объявляет — FVector2f Delta = (NewElement - OppositeVertexPosition);
146   Если (Delta.Length() > 0.0)
148     Обновляет NewElement операцией += с KINDA_SMALL_NUMBER * UE::Geometry::Normalized(Delta)
150   Иначе
152     Записывает в bIsDegen значение true
156 Объявляет — int NewElementIndex = NewTriangleElements.IndexOf(FDynamicMesh3::InvalidID);
157 Записывает в NewTriangleElements[NewElementIndex] значение UVOverlay.AppendElement(NewElement)
158 Вызывает UVOverlay.SetParentVertex(NewTriangleElements[NewElementIndex], TriangleVertices[NewElementIndex])
160 Если (!bIsDegen)
162   Вызывает ensure(Area(UVOverlay, NewTriangleElements) > 0.0)
```

<a id="sym-675805"></a>

## FHoleFillOp::FillSingleTriangleHole

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/HoleFillOp.cpp, строка 169 · function

```
bool FHoleFillOp::FillSingleTriangleHole(const FEdgeLoop & Loop,int32 & NewGroupID)
```

AST · строки 169–330

```
171 Вызывает check(Loop.GetEdgeCount() == 3)
172 Вызывает check(Loop.GetVertexCount() == 3)
174 Записывает в NewGroupID значение ResultMesh->AllocateTriangleGroup()
176 Объявляет — FIndex3i Vertices{ Loop.Vertices[0], Loop.Vertices[1], Loop.Vertices[2] };
179 Объявляет — FIndex3i ExistingEdges;
180 Объявляет — FIndex3i ExistingTriangles;
181 Цикл — for (int Nbr = 0; Nbr < 3; ++Nbr)
183   Записывает в ExistingEdges[Nbr] значение ResultMesh->FindEdge(Vertices[Nbr], Vertices[(Nbr + 1) % 3])
184   Вызывает ensure(ExistingEdges[Nbr] != FDynamicMesh3::InvalidID)
186   Объявляет — FIndex2i EdgeTris = ResultMesh->GetEdgeT(ExistingEdges[Nbr]);
187   Вызывает ensure(EdgeTris[0] != FDynamicMesh3::InvalidID && EdgeTris[1] == FDynamicMesh3::InvalidID)
189   Записывает в ExistingTriangles[Nbr] значение EdgeTris[0]
192 Объявляет — FIndex3i ExistingTri0Vertices = ResultMesh->GetTriangle(ExistingTriangles[0]);
195 Если (IndexUtil::FindTriOrderedEdge(Vertices[0], Vertices[1], ExistingTri0Vertices) != FDynamicMesh3::InvalidID)
198   Вызывает Swap(Vertices[0], Vertices[1])
201   Вызывает Swap(ExistingEdges[1], ExistingEdges[2])
202   Вызывает Swap(ExistingTriangles[1], ExistingTriangles[2])
205 Объявляет — int NewTriangleID = ResultMesh->AppendTriangle(Vertices, NewGroupID);
206 Если (NewTriangleID < 0)
208   Возвращает false
212 Объявляет — auto GetOverlayElementsFromNeighbors = [this, &Vertices, &ExistingTriangles, &ExistingEdges]<typename OverlayType>(OverlayType* Overlay, FIndex3i& NewTriangleElements) -> bool { // We're going to try to assign the overlay elements such that the number of overlay seam edges is minimized. If at least // two of our neighboring triangles have a shared overlay element at one of our vertices, then using the elements // of these two triangles will decrease the number of seam edges because we end up removing two seams and // adding at most one (or none if this was an enclosed hole in a single island). // For each of our vertices, get the elements associated with that vertex by the two neighbor triangles. The // pair we store is (element from previous triangle, element from next triangle). FIndex2i VertElements[3]; for (int NeighborIndex = 0; NeighborIndex < 3; ++NeighborIndex) { FIndex3i NeighborTriVids = ResultMesh->GetTriangle(ExistingTriangles[NeighborIndex]); FIndex3i NeighborTriElements = Overlay->GetTriangle(ExistingTriangles[NeighborIndex]); // Find our two vids in TriVids, get the corresponding elements in TriElements int VertIndex1 = NeighborIndex; int VertIndex2 = (VertIndex1 + 1) % 3; VertElements[VertIndex1].B = NeighborTriElements[IndexUtil::FindTriIndex(Vertices[VertIndex1], NeighborTriVids)]; VertElements[VertIndex2].A = NeighborTriElements[IndexUtil::FindTriIndex(Vertices[VertIndex2], NeighborTriVids)]; } /* * Imagine going counterclockwise from the bottom left in the triangle below. A and B correspond * to the element values in VertUVElements. When the two are equal the vertex has a shared element, * and the adjacent elements need to be on the adjoining sides. * * B.A * / \ * A.---.B * B A */ if (VertElements[0].A == VertElements[0].B) { NewTriangleElements = FIndex3i(VertElements[0].A, VertElements[1].A, VertElements[2].B); } else if (VertElements[1].A == VertElements[1].B) { NewTriangleElements = FIndex3i(VertElements[0].B, VertElements[1].A, VertElements[2].A); } else if (VertElements[2].A == VertElements[2].B) { NewTriangleElements = FIndex3i(VertElements[0].A, VertElements[1].B, VertElements[2].A); } else { return false; // failed to find a clean match, fall back to overlay-type-specific logic } return true; };
264 Если (ResultMesh->HasAttributes() && ResultMesh->Attributes()->PrimaryUV())
266   Объявляет — FDynamicMeshUVOverlay* UVOverlay = ResultMesh->Attributes()->PrimaryUV();
270   Вызывает checkSlow(UVOverlay->IsSeamEdge(ExistingEdges[0]) || !UVOverlay->IsSetTriangle(ExistingTriangles[0]))
271   Вызывает checkSlow(UVOverlay->IsSeamEdge(ExistingEdges[1]) || !UVOverlay->IsSetTriangle(ExistingTriangles[1]))
272   Вызывает checkSlow(UVOverlay->IsSeamEdge(ExistingEdges[2]) || !UVOverlay->IsSetTriangle(ExistingTriangles[2]))
273   Объявляет — FIndex3i NewTriangleElements = FIndex3i::Invalid();
275   Если (!GetOverlayElementsFromNeighbors(UVOverlay, NewTriangleElements))
280     Объявляет — int32 NeighborTidToUse = UVOverlay->IsSetTriangle(ExistingTriangles[0]) ? ExistingTriangles[0] : ExistingTriangles[1];
281     Вызывает SetUVTriangleFromAdjacentTriangle(*UVOverlay, NeighborTidToUse, NewTriangleID, NewTriangleElements)
284   Объявляет — EMeshResult Result = EMeshResult::Ok;
285   Если (NewTriangleElements.A != IndexConstants::InvalidID)
287     Записывает в Result значение UVOverlay->SetTriangle(NewTriangleID, NewTriangleElements)
290   Если (!ensure(Result == EMeshResult::Ok))
294     Возвращает false
298 Если (ResultMesh->HasAttributes() && ResultMesh->Attributes()->HasPrimaryColors())
300   Объявляет — FDynamicMeshColorOverlay* ColorOverlay = ResultMesh->Attributes()->PrimaryColors();
301   Объявляет — FIndex3i NewTriangleElements = FIndex3i::Invalid();
304   Если (GetOverlayElementsFromNeighbors(ColorOverlay, NewTriangleElements))
306     Если (NewTriangleElements.A != IndexConstants::InvalidID)
308       Объявляет — EMeshResult Result = ColorOverlay->SetTriangle(NewTriangleID, NewTriangleElements);
309       Вызывает ensure(Result == EMeshResult::Ok)
312   Иначе
316     Объявляет — TStaticArray<int32, 3> ExistingEdgesArr{ ExistingEdges.A, ExistingEdges.B, ExistingEdges.C };
317     Вызывает HoleFillUtil::FillColorOverlay(*ResultMesh, ExistingEdgesArr, TArrayView<int32>(&NewTriangleID, 1))
323 Если (ResultMesh->HasAttributes())
325   Объявляет — FDynamicMeshEditor Editor(ResultMesh.Get());
326   Вызывает Editor.SetTriangleNormals({ NewTriangleID })
329 Возвращает true
```

<a id="sym-675806"></a>

## FHoleFillOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/HoleFillOp.cpp, строка 333 · function

```
void FHoleFillOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 333–466

```
335 Записывает в NumFailedLoops значение 0
337 Если (Progress && Progress->Cancelled())
339   Завершает вызов без значения
342 Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, true)
344 Если (Loops.Num() == 0)
346   Завершает вызов без значения
349 Если (Progress && Progress->Cancelled())
351   Завершает вызов без значения
354 Объявляет — TSet<int32> NewGroupIDs;
356 Перебор — for (FEdgeLoop& Loop : Loops)
358   Если (!LoopIsValid(*ResultMesh, Loop))
360     Операция — ++NumFailedLoops
361     Переходит к следующей итерации — continue;
364   Если (FillOptions.bRemoveIsolatedTriangles)
366     Объявляет — int IsolatedTriangleID;
367     Если (LoopIsAnIsolatedTriangle(*ResultMesh, Loop, IsolatedTriangleID))
369       Вызывает ResultMesh->RemoveTriangle(IsolatedTriangleID)
370       Переходит к следующей итерации — continue;
374   Если (FillOptions.bQuickFillSmallHoles && Loop.GetEdgeCount() == 3)
376     Объявляет — int32 PossibleNewGroupID;
377     Объявляет — bool bFilledSmallHole = FillSingleTriangleHole(Loop, PossibleNewGroupID);
379     Если (bFilledSmallHole)
382       Вызывает NewGroupIDs.Add(PossibleNewGroupID)
383       Переходит к следующей итерации — continue;
388   Объявляет — int32 NewGroupID = ResultMesh->AllocateTriangleGroup();
389   Вызывает NewGroupIDs.Add(NewGroupID)
392   Объявляет — TArray<FVector3d> VertexPositions;
393   Вызывает Loop.GetVertices(VertexPositions)
394   Объявляет — FVector3d PlaneOrigin;
395   Объявляет — FVector3d PlaneNormal;
396   Вызывает PolygonTriangulation::ComputePolygonPlane<double>(VertexPositions, PlaneNormal, PlaneOrigin)
397   Обновляет PlaneNormal операцией *= с -1.0
400   Объявляет — TUniquePtr<IHoleFiller> Filler;
401   Объявляет — TArray<TArray<int>> VertexLoops;
403   Выбор ветви — switch (FillType)
405     Ветка EHoleFillOpFillType::TriangleFan
406       Записывает в Filler значение MakeUnique<FSimpleHoleFiller>(ResultMesh.Get(), Loop, FSimpleHoleFiller::EFillType::TriangleFan)
407       Выходит из ближайшего цикла или switch — break;
408     Ветка EHoleFillOpFillType::PolygonEarClipping
409       Записывает в Filler значение MakeUnique<FSimpleHoleFiller>(ResultMesh.Get(), Loop, FSimpleHoleFiller::EFillType::PolygonEarClipping)
410       Выходит из ближайшего цикла или switch — break;
411     Ветка EHoleFillOpFillType::Planar
412       Вызывает VertexLoops.Add(Loop.Vertices)
413       Записывает в Filler значение MakeUnique<FPlanarHoleFiller>(ResultMesh.Get(), &VertexLoops, ConstrainedDelaunayTriangulate<double>, PlaneOrigin, PlaneNormal)
418       Выходит из ближайшего цикла или switch — break;
419     Ветка EHoleFillOpFillType::Minimal
420       Записывает в Filler значение MakeUnique<FMinimalHoleFiller>(ResultMesh.Get(), Loop)
421       Выходит из ближайшего цикла или switch — break;
422     Ветка EHoleFillOpFillType::Smooth
423       Записывает в Filler значение MakeSmoothHoleFiller(*ResultMesh, Loop, SmoothFillOptions)
424       Выходит из ближайшего цикла или switch — break;
425     Ветка default
426       Вызывает check(false)
429   Вызывает check(Filler)
430   Объявляет — bool bFilled = Filler->Fill(NewGroupID);
432   Если (!bFilled)
434     Операция — ++NumFailedLoops
435     Переходит к следующей итерации — continue;
439   Если (ResultMesh->HasAttributes())
441     Объявляет — FDynamicMeshEditor Editor(ResultMesh.Get());
442     Объявляет — FFrame3d ProjectionFrame(PlaneOrigin, PlaneNormal);
443     Вызывает Editor.SetTriangleNormals(Filler->NewTriangles, (FVector3f)PlaneNormal)
444     Вызывает Editor.SetTriangleUVsFromProjection(Filler->NewTriangles, ProjectionFrame, MeshUVScaleFactor)
447   Если (Progress && Progress->Cancelled())
449     Завершает вызов без значения
456 Вызывает NewTriangles.Empty()
457 Перебор — for (int TriangleID : ResultMesh->TriangleIndicesItr())
459   Объявляет — int GroupID = ResultMesh->GetTriangleGroup(TriangleID);
460   Если (NewGroupIDs.Contains(GroupID))
462     Вызывает NewTriangles.Emplace(TriangleID)
```

<a id="sym-675807"></a>

## FRemeshMeshOp::CreateRemesher

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/RemeshMeshOp.cpp, строка 20 · function

```
TUniquePtr<FRemesher> FRemeshMeshOp::CreateRemesher(ERemeshType Type,FDynamicMesh3 * TargetMesh)
```

AST · строки 20–55

```
22 Выбор ветви — switch(Type)
24   Ветка ERemeshType::Standard
26     Объявляет — TUniquePtr<FQueueRemesher> QueueRemesher = MakeUnique<FQueueRemesher>(TargetMesh);
27     Записывает в QueueRemesher->MaxRemeshIterations значение MaxRemeshIterations
28     Записывает в QueueRemesher->MinActiveEdgeFraction значение MinActiveEdgeFraction
29     Возвращает QueueRemesher
31   Ветка ERemeshType::FullPass
33     Возвращает MakeUnique<FRemesher>(TargetMesh)
35   Ветка ERemeshType::NormalFlow
37     Объявляет — TUniquePtr<FNormalFlowRemesher> NormalFlowRemesher = MakeUnique<FNormalFlowRemesher>(TargetMesh);
38     Записывает в NormalFlowRemesher->MaxRemeshIterations значение MaxRemeshIterations
39     Записывает в NormalFlowRemesher->MinActiveEdgeFraction значение 0
40     Записывает в NormalFlowRemesher->NumExtraProjectionIterations значение ExtraProjectionIterations
41     Записывает в NormalFlowRemesher->MaxTriangleCount значение FMath::Max(0, TriangleCountHint)
42     Записывает в NormalFlowRemesher->FaceProjectionPassesPerRemeshIteration значение FaceProjectionPassesPerRemeshIteration
43     Записывает в NormalFlowRemesher->SurfaceProjectionSpeed значение SurfaceProjectionSpeed
44     Записывает в NormalFlowRemesher->NormalAlignmentSpeed значение NormalAlignmentSpeed
45     Записывает в NormalFlowRemesher->bSmoothInFillAreas значение bSmoothInFillAreas
46     Записывает в NormalFlowRemesher->FillAreaDistanceMultiplier значение FillAreaDistanceMultiplier
47     Записывает в NormalFlowRemesher->FillAreaSmoothMultiplier значение FillAreaSmoothMultiplier
48     Возвращает NormalFlowRemesher
50   Ветка default
51     Вызывает checkf(false, TEXT("Encountered unexpected Remesh Type"))
52     Возвращает nullptr
```

<a id="sym-675808"></a>

## FRemeshMeshOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/RemeshMeshOp.cpp, строка 57 · function

```
void FRemeshMeshOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–60

```
59 Записывает в ResultTransform значение Transform
```

<a id="sym-675809"></a>

## FRemeshMeshOp::SetUserSpecifiedConstraints

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/RemeshMeshOp.cpp, строка 62 · function

```
void FRemeshMeshOp::SetUserSpecifiedConstraints(const FMeshConstraints & Constraints)
```

Выполняет присваивание UserSpecifiedConstraints из Constraints. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в UserSpecifiedConstraints значение Constraints
```

<a id="sym-675810"></a>

## FRemeshMeshOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/RemeshMeshOp.cpp, строка 67 · function

```
void FRemeshMeshOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 67–292

```
69 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RemeshMeshOp)
71 Если (Progress && Progress->Cancelled())
73   Завершает вызов без значения
78 Объявляет — bool bHasDiscardedAttributes = bDiscardAttributes && !bPreserveSharpEdges && !bNeedsWeightMaps;
79 Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, !bHasDiscardedAttributes)
82 Объявляет — auto SafeDiscardAttributes = [this, &bHasDiscardedAttributes](FDynamicMesh3& Mesh) { if (bHasDiscardedAttributes || !Mesh.HasAttributes()) { return; } bHasDiscardedAttributes = true; if (bNeedsWeightMaps) { // manually turn off attributes aside from the weights Mesh.Attributes()->SetNumNormalLayers(0); Mesh.Attributes()->SetNumPolygroupLayers(0); Mesh.Attributes()->SetNumUVLayers(0); Mesh.Attributes()->DisableBones(); Mesh.Attributes()->DiscardSculptLayers(); Mesh.Attributes()->DisablePrimaryColors(); Mesh.Attributes()->DisableMaterialID(); } else { // discard the entire attribute set Mesh.DiscardAttributes(); } };
108 Если (bDiscardAttributes && bNeedsWeightMaps && !bPreserveSharpEdges)
110   Вызывает SafeDiscardAttributes(*ResultMesh)
113 Если (Progress && Progress->Cancelled())
115   Завершает вызов без значения
118 Объявляет — FDynamicMesh3* TargetMesh = ResultMesh.Get();
120 Объявляет — TUniquePtr<FRemesher> Remesher = CreateRemesher(RemeshType, TargetMesh);
122 Записывает в Remesher->bEnableParallelProjection значение this->bParallel
124 Записывает в Remesher->bEnableSplits значение bSplits
125 Записывает в Remesher->bEnableFlips значение bFlips
126 Записывает в Remesher->bEnableCollapses значение bCollapses
128 Вызывает Remesher->SetTargetEdgeLength(TargetEdgeLength)
130 Записывает в Remesher->ProjectionMode значение (bReproject) ? FRemesher::ETargetProjectionMode::AfterRefinement : FRemesher::ETargetProjectionMode::NoProjection
133 Записывает в Remesher->bEnableSmoothing значение (SmoothingStrength > 0)
134 Записывает в Remesher->SmoothSpeedT значение SmoothingStrength
136 Записывает в Remesher->SmoothType значение FRemesher::ESmoothTypes::Uniform
137 Если (!bDiscardAttributes)
139   Выбор ветви — switch (SmoothingType)
141     Ветка ERemeshSmoothingType::Uniform
142       Записывает в Remesher->SmoothType значение FRemesher::ESmoothTypes::Uniform
143       Записывает в Remesher->FlipMetric значение FRemesher::EFlipMetric::OptimalValence
144       Выходит из ближайшего цикла или switch — break;
145     Ветка ERemeshSmoothingType::Cotangent
146       Записывает в Remesher->SmoothType значение FRemesher::ESmoothTypes::Cotan
147       Записывает в Remesher->FlipMetric значение FRemesher::EFlipMetric::MinEdgeLength
148       Выходит из ближайшего цикла или switch — break;
149     Ветка ERemeshSmoothingType::MeanValue
150       Записывает в Remesher->SmoothType значение FRemesher::ESmoothTypes::MeanValue
151       Записывает в Remesher->FlipMetric значение FRemesher::EFlipMetric::MinEdgeLength
152       Выходит из ближайшего цикла или switch — break;
153     Ветка default
154       Вызывает ensure(false)
157 Объявляет — bool bIsUniformSmooth = (Remesher->SmoothType == FRemesher::ESmoothTypes::Uniform);
159 Записывает в Remesher->bPreventNormalFlips значение bPreventNormalFlips
160 Записывает в Remesher->bPreventTinyTriangles значение bPreventTinyTriangles
162 Записывает в Remesher->DEBUG_CHECK_LEVEL значение 0
164 Объявляет — FMeshConstraints Constraints = UserSpecifiedConstraints;
166 Объявляет — constexpr bool bAllowSeamSplits = true;
167 Объявляет — const bool bAllowSeamCollapse = !bPreserveSharpEdges;
168 Объявляет — const bool bAllowSeamSmoothing = !bPreserveSharpEdges;
170 Вызывает FMeshConstraintsUtil::ConstrainAllBoundariesAndSeams(Constraints, *TargetMesh, MeshBoundaryConstraint, GroupBoundaryConstraint, MaterialBoundaryConstraint, bAllowSeamSplits, bAllowSeamSmoothing, bAllowSeamCollapse)
179 Если (bReprojectConstraints)
181   Вызывает Constraints.ProjectionData.ProjectionCurves.Reset()
183   Если ( MeshBoundaryConstraint != EEdgeRefineFlags::NoConstraint )
185     Вызывает FMeshConstraintsUtil::SetBoundaryConstraintsWithProjection(Constraints, FMeshConstraintsUtil::EBoundaryType::Mesh, *TargetMesh, BoundaryCornerAngleThreshold)
188   Если (GroupBoundaryConstraint != EEdgeRefineFlags::NoConstraint)
190     Вызывает FMeshConstraintsUtil::SetBoundaryConstraintsWithProjection(Constraints, FMeshConstraintsUtil::EBoundaryType::Group, *TargetMesh, BoundaryCornerAngleThreshold)
193   Если (MaterialBoundaryConstraint != EEdgeRefineFlags::NoConstraint)
195     Вызывает FMeshConstraintsUtil::SetBoundaryConstraintsWithProjection(Constraints, FMeshConstraintsUtil::EBoundaryType::MaterialID, *TargetMesh, BoundaryCornerAngleThreshold)
199 Вызывает Remesher->SetExternalConstraints(MoveTemp(Constraints))
201 Если (ProjectionTarget == nullptr)
203   Вызывает check(ProjectionTargetSpatial == nullptr)
204   Записывает в ProjectionTarget значение OriginalMesh.Get()
205   Записывает в ProjectionTargetSpatial значение OriginalMeshSpatial.Get()
208 Объявляет — TUniquePtr<IProjectionTarget> ProjTarget;
209 Если (bUseWorldSpace)
211   Записывает в ProjTarget значение MakeUnique<FWorldSpaceProjectionTarget>(ProjectionTarget, ProjectionTargetSpatial, TargetMeshLocalToWorld, ToolMeshLocalToWorld)
213 Иначе
215   Записывает в ProjTarget значение MakeUnique<FMeshProjectionTarget>(ProjectionTarget, ProjectionTargetSpatial)
217 Вызывает Remesher->SetProjectionTarget(ProjTarget.Get())
219 Записывает в Remesher->CustomEdgeLengthScaleF значение CustomEdgeLengthScaleF
221 Записывает в Remesher->Progress значение Progress
223 Если (bDiscardAttributes && !bHasDiscardedAttributes)
225   Вызывает SafeDiscardAttributes(*TargetMesh)
229 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RemeshMeshOp_Remesh)
230 Если (RemeshType == ERemeshType::FullPass)
233   Цикл — for (int k = 0; k < RemeshIterations; ++k)
240     Если (bIsUniformSmooth == false)
242       Объявляет — bool bUseFlipsThisPass = (k % 2 == 0 && k < RemeshIterations / 2);
243       Записывает в Remesher->bEnableFlips значение bUseFlipsThisPass && bFlips
246     Вызывает Remesher->BasicRemeshPass()
249 Иначе
249   Если (RemeshType == ERemeshType::Standard || RemeshType == ERemeshType::NormalFlow)
252     Вызывает Remesher->BasicRemeshPass()
254   Иначе
256     Вызывает check(!"Encountered unexpected Remesh Type")
261 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RemeshMeshOp_Normals)
262 Если (!TargetMesh->HasAttributes())
264   Вызывает FMeshNormals::QuickComputeVertexNormals(*TargetMesh)
266 Иначе
268   Вызывает FMeshNormals::QuickRecomputeOverlayNormals(*TargetMesh)
272 Если (bHasDiscardedAttributes && TargetMesh->HasAttributes())
276   Вызывает TargetMesh->Attributes()->SetNumUVLayers(1)
277   Вызывает TargetMesh->Attributes()->SetNumNormalLayers(1)
280 Если ((bHasDiscardedAttributes || !TargetMesh->HasAttributes()) && bResultMustHaveAttributesEnabled)
282   Вызывает TargetMesh->EnableAttributes()
283   Если (TargetMesh->HasVertexUVs())
285     Вызывает CopyVertexUVsToOverlay(*TargetMesh, *TargetMesh->Attributes()->PrimaryUV())
287   Если (TargetMesh->HasVertexNormals())
289     Вызывает CopyVertexNormalsToOverlay(*TargetMesh, *TargetMesh->Attributes()->PrimaryNormals())
```

<a id="sym-675811"></a>

## FRemeshMeshOp::CalculateResult::__anon70e3d2280102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/RemeshMeshOp.cpp, строка 83 · function

```
FRemeshMeshOp::CalculateResult::__anon70e3d2280102(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 83–105

```
82 Захват лямбды — [this, &bHasDiscardedAttributes]
84 Если (bHasDiscardedAttributes || !Mesh.HasAttributes())
86   Завершает вызов без значения
88 Записывает в bHasDiscardedAttributes значение true
89 Если (bNeedsWeightMaps)
92   Вызывает Mesh.Attributes()->SetNumNormalLayers(0)
93   Вызывает Mesh.Attributes()->SetNumPolygroupLayers(0)
94   Вызывает Mesh.Attributes()->SetNumUVLayers(0)
95   Вызывает Mesh.Attributes()->DisableBones()
96   Вызывает Mesh.Attributes()->DiscardSculptLayers()
97   Вызывает Mesh.Attributes()->DisablePrimaryColors()
98   Вызывает Mesh.Attributes()->DisableMaterialID()
100 Иначе
103   Вызывает Mesh.DiscardAttributes()
```

<a id="sym-675812"></a>

## FRemeshMeshOp::CalculateTargetEdgeLength

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/RemeshMeshOp.cpp, строка 296 · function

```
double FRemeshMeshOp::CalculateTargetEdgeLength(const FDynamicMesh3 * Mesh,int TargetTriCount,double PrecomputedMeshArea)
```

AST · строки 296–308

```
298 Объявляет — double InitialMeshArea = PrecomputedMeshArea;
299 Если (InitialMeshArea <= 0)
301   Вызывает checkf(Mesh, TEXT("FRemeshMeshOp: Expected either a non-zero precomputed mesh area or a valid Mesh pointer"))
302   Записывает в InitialMeshArea значение TMeshQueries<FDynamicMesh3>::GetVolumeArea(*Mesh).Y
305 Объявляет — double TargetTriArea = InitialMeshArea / (double)TargetTriCount;
306 Объявляет — double EdgeLen = TriangleUtil::EquilateralEdgeLengthForArea(TargetTriArea);
307 Возвращает (double)FMath::RoundToInt(EdgeLen*100.0) / 100.0
```

<a id="sym-675813"></a>

## FRemoveOccludedTrianglesOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/RemoveOccludedTrianglesOp.cpp, строка 16 · function

```
void FRemoveOccludedTrianglesOp::SetTransform(const FTransform & Transform)
```

AST · строки 16–19

```
18 Записывает в ResultTransform значение (FTransformSRT3d)Transform
```

<a id="sym-675814"></a>

## FRemoveOccludedTrianglesOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/RemoveOccludedTrianglesOp.cpp, строка 21 · function

```
void FRemoveOccludedTrianglesOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 21–115

```
23 Если (Progress && Progress->Cancelled())
25   Завершает вызов без значения
28 Объявляет — bool bDiscardAttributes = false;
29 Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, !bDiscardAttributes)
31 Объявляет — auto ShrinkSelection = [](FDynamicMesh3& Mesh, TArray<int>& SelectedTris, int NumShrinks) { FMeshFaceSelection Selection(&Mesh); Selection.Select(SelectedTris); Selection.ContractBorderByOneRingNeighbours(NumShrinks); SelectedTris = Selection.AsArray(); };
39 Объявляет — auto SetNewGroupSelection = [](FDynamicMesh3& Mesh, const TArray<int>& SelectedTris, FName LayerName, bool bActiveGroupIsDefault) { // don't add any new groups if there's nothing to select if (SelectedTris.Num() == 0) { return FIndex2i::Invalid(); } auto SetGroup = [](FDynamicMesh3& WriteMesh, UE::Geometry::FPolygroupSet& ActiveGroupSet, const TArray<int>& SelectedTris) { int32 JacketGroupID = ActiveGroupSet.AllocateNewGroupID(); for (int TID : SelectedTris) { ActiveGroupSet.SetGroup(TID, JacketGroupID, WriteMesh); } return FIndex2i(JacketGroupID, ActiveGroupSet.GroupLayerIndex); }; if (!bActiveGroupIsDefault) { UE::Geometry::FPolygroupSet ActiveGroupSet(&Mesh, LayerName); return SetGroup(Mesh, ActiveGroupSet, SelectedTris); } else { UE::Geometry::FPolygroupSet ActiveGroupSet(&Mesh); return SetGroup(Mesh, ActiveGroupSet, SelectedTris); } };
71 Объявляет — TRemoveOccludedTriangles<FDynamicMesh3> Jacket(ResultMesh.Get());
73 Если (Progress && Progress->Cancelled())
75   Завершает вызов без значения
78 Записывает в Jacket.InsideMode значение InsideMode
79 Записывает в Jacket.TriangleSamplingMethod значение TriangleSamplingMethod
80 Записывает в Jacket.WindingIsoValue значение WindingIsoValue
81 Записывает в Jacket.NormalOffset значение NormalOffset
82 Записывает в Jacket.AddRandomRays значение AddRandomRays
83 Записывает в Jacket.AddTriangleSamples значение AddTriangleSamples
85 Объявляет — TArray<FDynamicMeshAABBTree3*> RawOccluderTrees;
85 Вызывает RawOccluderTrees.SetNum(OccluderTrees.Num())
86 Объявляет — TArray<TFastWindingTree<FDynamicMesh3>*> RawOccluderWindings;
86 Вызывает RawOccluderWindings.SetNum(OccluderWindings.Num())
87 Цикл — for (int32 TreeIdx = 0; TreeIdx < OccluderTrees.Num(); TreeIdx++)
89   Записывает в RawOccluderTrees[TreeIdx] значение OccluderTrees[TreeIdx].Get()
90   Записывает в RawOccluderWindings[TreeIdx] значение OccluderWindings[TreeIdx].Get()
92 Вызывает Jacket.Select(MeshTransforms, RawOccluderTrees, RawOccluderWindings, OccluderTransforms)
93 Если (ShrinkRemoval > 0)
95   Вызывает ShrinkSelection(*ResultMesh.Get(), Jacket.RemovedT, ShrinkRemoval)
98 Если (bSetTriangleGroupInsteadOfRemoving)
100   Объявляет — FIndex2i GroupIDAndLayerIndex = SetNewGroupSelection(*ResultMesh.Get(), Jacket.RemovedT, ActiveGroupLayer, bActiveGroupLayerIsDefault);
101   Записывает в CreatedGroupID значение GroupIDAndLayerIndex.A
102   Записывает в CreatedGroupLayerIndex значение GroupIDAndLayerIndex.B
104 Иначе
106   Вызывает Jacket.RemoveSelected()
109 Если (MinTriCountConnectedComponent > 0 || MinAreaConnectedComponent > 0)
111   Объявляет — FDynamicMeshEditor Editor(ResultMesh.Get());
112   Объявляет — const double MinVolume = -TMathUtilConstants<double>::MaxReal;
113   Вызывает Editor.RemoveSmallComponents(MinVolume, MinAreaConnectedComponent, MinTriCountConnectedComponent)
```

<a id="sym-675815"></a>

## FRemoveOccludedTrianglesOp::CalculateResult::__anonb766cc310102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/RemoveOccludedTrianglesOp.cpp, строка 32 · function

```
FRemoveOccludedTrianglesOp::CalculateResult::__anonb766cc310102(FDynamicMesh3& Mesh, TArray<int>& SelectedTris, int NumShrinks)
```

Лямбда AST · строки 32–37

```
31 Захват лямбды — []
33 Объявляет — FMeshFaceSelection Selection(&Mesh);
34 Вызывает Selection.Select(SelectedTris)
35 Вызывает Selection.ContractBorderByOneRingNeighbours(NumShrinks)
36 Записывает в SelectedTris значение Selection.AsArray()
```

<a id="sym-675816"></a>

## FRemoveOccludedTrianglesOp::CalculateResult::__anonb766cc310202

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/RemoveOccludedTrianglesOp.cpp, строка 40 · function

```
FRemoveOccludedTrianglesOp::CalculateResult::__anonb766cc310202(FDynamicMesh3& Mesh, const TArray<int>& SelectedTris, FName LayerName, bool bActiveGroupIsDefault)
```

Лямбда AST · строки 40–69

```
39 Захват лямбды — []
42 Если (SelectedTris.Num() == 0)
44   Возвращает FIndex2i::Invalid()
47 Объявляет — auto SetGroup = [](FDynamicMesh3& WriteMesh, UE::Geometry::FPolygroupSet& ActiveGroupSet, const TArray<int>& SelectedTris) { int32 JacketGroupID = ActiveGroupSet.AllocateNewGroupID(); for (int TID : SelectedTris) { ActiveGroupSet.SetGroup(TID, JacketGroupID, WriteMesh); } return FIndex2i(JacketGroupID, ActiveGroupSet.GroupLayerIndex); };
59 Если (!bActiveGroupIsDefault)
61   Объявляет — UE::Geometry::FPolygroupSet ActiveGroupSet(&Mesh, LayerName);
62   Возвращает SetGroup(Mesh, ActiveGroupSet, SelectedTris)
64 Иначе
66   Объявляет — UE::Geometry::FPolygroupSet ActiveGroupSet(&Mesh);
67   Возвращает SetGroup(Mesh, ActiveGroupSet, SelectedTris)
```

<a id="sym-675817"></a>

## FRemoveOccludedTrianglesOp::CalculateResult::__anonb766cc310202::__anonb766cc310302

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CleaningOps/RemoveOccludedTrianglesOp.cpp, строка 48 · function

```
FRemoveOccludedTrianglesOp::CalculateResult::__anonb766cc310202::__anonb766cc310302(FDynamicMesh3& WriteMesh, UE::Geometry::FPolygroupSet& ActiveGroupSet, const TArray<int>& SelectedTris)
```

Лямбда AST · строки 48–57

```
47 Захват лямбды — []
49 Объявляет — int32 JacketGroupID = ActiveGroupSet.AllocateNewGroupID();
51 Перебор — for (int TID : SelectedTris)
53   Вызывает ActiveGroupSet.SetGroup(TID, JacketGroupID, WriteMesh)
56 Возвращает FIndex2i(JacketGroupID, ActiveGroupSet.GroupLayerIndex)
```

<a id="sym-675818"></a>

## FBooleanMeshesOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/BooleanMeshesOp.cpp, строка 14 · function

```
void FBooleanMeshesOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в ResultTransform значение Transform
```

<a id="sym-675819"></a>

## FBooleanMeshesOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/BooleanMeshesOp.cpp, строка 19 · function

```
void FBooleanMeshesOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 19–152

```
21 Если (Progress && Progress->Cancelled())
23   Завершает вызов без значения
25 Вызывает check(Meshes.Num() == 2 && Transforms.Num() == 2)
27 Объявляет — int FirstIdx = 0;
28 Если ((!bTrimMode && CSGOperation == ECSGOperation::DifferenceBA) || (bTrimMode && TrimOperation == ETrimOperation::TrimB))
30   Записывает в FirstIdx значение 1
32 Объявляет — int OtherIdx = 1 - FirstIdx;
34 Объявляет — FMeshBoolean::EBooleanOp Op;
36 Если (bTrimMode)
38   Выбор ветви — switch (TrimSide)
40     Ветка ETrimSide::RemoveInside
41       Записывает в Op значение FMeshBoolean::EBooleanOp::TrimInside
42       Выходит из ближайшего цикла или switch — break;
43     Ветка ETrimSide::RemoveOutside
44       Записывает в Op значение FMeshBoolean::EBooleanOp::TrimOutside
45       Выходит из ближайшего цикла или switch — break;
46     Ветка default
47       Вызывает check(false)
48       Записывает в Op значение FMeshBoolean::EBooleanOp::TrimInside
51 Иначе
53   Выбор ветви — switch (CSGOperation)
55     Ветка ECSGOperation::DifferenceAB
56     Ветка ECSGOperation::DifferenceBA
57       Записывает в Op значение FMeshBoolean::EBooleanOp::Difference
58       Выходит из ближайшего цикла или switch — break;
59     Ветка ECSGOperation::Union
60       Записывает в Op значение FMeshBoolean::EBooleanOp::Union
61       Выходит из ближайшего цикла или switch — break;
62     Ветка ECSGOperation::Intersect
63       Записывает в Op значение FMeshBoolean::EBooleanOp::Intersect
64       Выходит из ближайшего цикла или switch — break;
65     Ветка default
66       Вызывает check(false)
67       Записывает в Op значение FMeshBoolean::EBooleanOp::Union
71 Объявляет — FMeshBoolean MeshBoolean(Meshes[FirstIdx].Get(), Transforms[FirstIdx], Meshes[OtherIdx].Get(), Transforms[OtherIdx], ResultMesh.Get(), Op);
72 Если (Progress && Progress->Cancelled())
74   Завершает вызов без значения
77 Записывает в MeshBoolean.bPutResultInInputSpace значение false
78 Записывает в MeshBoolean.bSimplifyAlongNewEdges значение bTryCollapseExtraEdges
79 Записывает в MeshBoolean.WindingThreshold значение WindingThreshold
80 Записывает в MeshBoolean.Progress значение Progress
81 Вызывает MeshBoolean.Compute()
82 Записывает в ResultTransform значение MeshBoolean.ResultTransform
84 Если (Progress && Progress->Cancelled())
86   Завершает вызов без значения
89 Записывает в CreatedBoundaryEdges значение MeshBoolean.CreatedBoundaryEdges
92 Если (CreatedBoundaryEdges.Num() > 0 && bAttemptFixHoles)
94   Объявляет — FMeshBoundaryLoops OpenBoundary(MeshBoolean.Result, false);
95   Объявляет — TSet<int> ConsiderEdges(CreatedBoundaryEdges);
96   Записывает в OpenBoundary.EdgeFilterFunc значение [&ConsiderEdges](int EID) { return ConsiderEdges.Contains(EID); }
100   Вызывает OpenBoundary.Compute()
102   Если (Progress && Progress->Cancelled())
104     Завершает вызов без значения
107   Объявляет — const bool bNeedsNormalsAndUVs = MeshBoolean.Result->HasAttributes();
109   Объявляет — const double MeshUVScaleFactor = (1.0 / MeshBoolean.Result->GetBounds().MaxDim());
110   Перебор — for (FEdgeLoop& Loop : OpenBoundary.Loops)
112     Объявляет — const int32 NewGroupID = MeshBoolean.Result->AllocateTriangleGroup();
114     Объявляет — FMinimalHoleFiller Filler(MeshBoolean.Result, Loop);
115     Объявляет — const bool bFilled = Filler.Fill(NewGroupID);
117     Если (!bFilled)
119       Переходит к следующей итерации — continue;
122     Если (bNeedsNormalsAndUVs)
125       Объявляет — FVector3d PlaneOrigin, PlaneNormal;
127       Объявляет — TArray<FVector3d> VertexPositions;
128       Вызывает Loop.GetVertices(VertexPositions)
130       Вызывает PolygonTriangulation::ComputePolygonPlane<double>(VertexPositions, PlaneNormal, PlaneOrigin)
131       Обновляет PlaneNormal операцией *= с -1.0
135       Объявляет — FDynamicMeshEditor Editor(ResultMesh.Get());
136       Объявляет — FFrame3d ProjectionFrame(PlaneOrigin, PlaneNormal);
137       Вызывает Editor.SetTriangleNormals(Filler.NewTriangles, (FVector3f)PlaneNormal)
138       Вызывает Editor.SetTriangleUVsFromProjection(Filler.NewTriangles, ProjectionFrame, MeshUVScaleFactor)
142   Объявляет — TArray<int32> UpdatedBoundaryEdges;
143   Перебор — for (int EID : CreatedBoundaryEdges)
145     Если (MeshBoolean.Result->IsEdge(EID) && MeshBoolean.Result->IsBoundaryEdge(EID))
147       Вызывает UpdatedBoundaryEdges.Add(EID)
150   Записывает в CreatedBoundaryEdges значение MoveTemp(UpdatedBoundaryEdges)
```

<a id="sym-675820"></a>

## FBooleanMeshesOp::CalculateResult::__anonf2b1dd2f0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/BooleanMeshesOp.cpp, строка 97 · function

```
FBooleanMeshesOp::CalculateResult::__anonf2b1dd2f0102(int EID)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [&ConsiderEdges]
98 Возвращает ConsiderEdges.Contains(EID)
```

<a id="sym-675821"></a>

## CubeGridBooleanOpLocals::FWeldedMinimalBoxMeshGenerator::Generate

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/CubeGridBooleanOp.cpp, строка 39 · function

```
FMeshShapeGenerator & CubeGridBooleanOpLocals::FWeldedMinimalBoxMeshGenerator::Generate()
```

Границы Ctags · строки 39–93

```
42 Вызывает FaceUVOrientations.SetNumZeroed(6)
45 Перебор — for (int& Orientation : FaceUVOrientations)
47   Если (Orientation < 0)
49     Записывает в Orientation значение 4 - ((-Orientation) % 4)
51   Обновляет Orientation операцией %= с 4
64 Объявляет — int FaceIndexWeldingToModify = -1;
65 Если (bCrosswiseDiagonal)
67   Если (CornerInfo.WeldedAtBase[0] && CornerInfo.WeldedAtBase[2] && !CornerInfo.WeldedAtBase[1] && !CornerInfo.WeldedAtBase[3])
70     Записывает в FaceIndexWeldingToModify значение 1
72   Иначе
72     Если (CornerInfo.WeldedAtBase[1] && CornerInfo.WeldedAtBase[3] && !CornerInfo.WeldedAtBase[0] && !CornerInfo.WeldedAtBase[2])
75       Записывает в FaceIndexWeldingToModify значение 0
79 Если (FaceIndexWeldingToModify >= 0)
81   Записывает в CornerInfo.WeldedAtBase[FaceIndexWeldingToModify] значение true
82   Вызывает AppendUsingCurrentSettings()
83   Вызывает Swap(CornerInfo.WeldedAtBase[FaceIndexWeldingToModify], CornerInfo.WeldedAtBase[FaceIndexWeldingToModify + 2])
84   Вызывает AppendUsingCurrentSettings()
85   Записывает в CornerInfo.WeldedAtBase[FaceIndexWeldingToModify + 2] значение false
87 Иначе
89   Вызывает AppendUsingCurrentSettings()
92 Возвращает *this
```

<a id="sym-675822"></a>

## CubeGridBooleanOpLocals::FWeldedMinimalBoxMeshGenerator::AppendUsingCurrentSettings

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/CubeGridBooleanOp.cpp, строка 99 · function

```
void CubeGridBooleanOpLocals::FWeldedMinimalBoxMeshGenerator::AppendUsingCurrentSettings()
```

AST · строки 99–412

```
102 Объявляет — int CornerToVert[8] = { -1,-1,-1,-1,-1,-1,-1,-1 };
104 Объявляет — int GroupID = 0;
109 Объявляет — int UVIndices[4];
110 Объявляет — int NormalIndices[4];
111 Объявляет — int FaceCornerToVert[4];
112 Объявляет — double FaceWidth;
113 Объявляет — double FaceHeight;
115 Объявляет — auto MakeUVsAndNormals = [this, &UVIndices, &NormalIndices, &FaceCornerToVert, &FaceWidth, &FaceHeight] (int FaceCornerIndex, const FVector3f& Normal, int ParentVert, float HeightOffset, int FaceOrientation) { /* * FaceOrientation determines how the face is rotated in UV space. The assignment table ends up: * * FaceOrientation * corner 0 1 2 3 * 0 0,0 h,0 w,h 0,w * 1 w,0 h,w 0,h 0,0 * 2 w,h 0,w 0,0 h,0 * 3 0,h 0,0 w,0 h,w * * Where HeightOffset needs to be added to the column where h is used (V for rotations 0 and 2, U for others) * * From the table, we can see that we can index into IndexUtil::BoxFacesUV with an index that is rotated * backwards from FaceCornerIndex FaceOrientation number of times to get multiplier that we can then multiply * by w and h appropriately. */ int RotatedCornerIndex = (FaceCornerIndex + 4 - FaceOrientation) % 4; // If flipping for subtraction, the order of corners changes from 0, 1, 2, 3 (CCW) to 1, 0, 3, 2. if (bFlipUVsForSubtraction) { // Static analysis doesn't like this commented out version because it thinks that RotatedCornerIndex can
				// end up outside [0,3], which it can't. But we rephrase it below. //RotatedCornerIndex = (RotatedCornerIndex % 2) ? RotatedCornerIndex - 1 : RotatedCornerIndex + 1; static const int Adjustments[4] = { 1, -1, 1, -1 }; RotatedCornerIndex += Adjustments[RotatedCornerIndex]; } FVector2i UVBase = IndexUtil::BoxFacesUV[RotatedCornerIndex]; FVector2f UV; if (FaceOrientation % 2 == 0) { UV.X = UVBase.X * FaceWidth; UV.Y = UVBase.Y * FaceHeight + HeightOffset; } else { UV.X = UVBase.X * FaceHeight + HeightOffset; UV.Y = UVBase.Y * FaceWidth; } UVIndices[FaceCornerIndex] = AppendUV(UV, ParentVert); NormalIndices[FaceCornerIndex] = AppendNormal(Normal, ParentVert); FaceCornerToVert[FaceCornerIndex] = ParentVert; };
168 Объявляет — auto MakeTriangle = [this, &UVIndices, &NormalIndices, &FaceCornerToVert, &GroupID] (int FaceCorner1, int FaceCorner2, int FaceCorner3) { const int TriIndex = AppendTriangle(FaceCornerToVert[FaceCorner1], FaceCornerToVert[FaceCorner2], FaceCornerToVert[FaceCorner3]); SetTrianglePolygon(TriIndex, GroupID); SetTriangleUVs(TriIndex, UVIndices[FaceCorner1], UVIndices[FaceCorner2], UVIndices[FaceCorner3]); SetTriangleNormals(TriIndex, NormalIndices[FaceCorner1], NormalIndices[FaceCorner2], NormalIndices[FaceCorner3]); };
178 Объявляет — FVector3f SideFaceBoxSpaceNormals[4] = { (FVector3f)-Box.AxisX(), (FVector3f)-Box.AxisY(), (FVector3f)Box.AxisX(), (FVector3f)Box.AxisY(), };
186 Объявляет — int BottomCornerToSideFaceIndex[4] = { 4, 3, 5, 2 };
189 Цикл — for (int LeftCorner = 0; LeftCorner < 4; ++LeftCorner)
191   Записывает в GroupID значение LeftCorner
193   Объявляет — int FaceIndex = BottomCornerToSideFaceIndex[LeftCorner];
194   Объявляет — int FaceUVOrientation = FaceUVOrientations[FaceIndex];
199   Объявляет — int RightCorner = (LeftCorner + 3) % 4;
200   Если (CornerInfo.WeldedAtBase[LeftCorner] && CornerInfo.WeldedAtBase[RightCorner])
203     Переходит к следующей итерации — continue;
207   Объявляет — int LeftUp = LeftCorner + 4;
208   Объявляет — int RightUp = RightCorner + 4;
211   Если (CornerToVert[LeftCorner] < 0)
213     Записывает в CornerToVert[LeftCorner] значение AppendVertex(Box.GetCorner(LeftCorner))
215   Если (CornerToVert[RightCorner] < 0)
217     Записывает в CornerToVert[RightCorner] значение AppendVertex(Box.GetCorner(RightCorner))
219   Если (!CornerInfo.WeldedAtBase[LeftCorner] && CornerToVert[LeftUp] < 0)
221     Записывает в CornerToVert[LeftUp] значение AppendVertex(Box.GetCorner(LeftUp))
223   Если (!CornerInfo.WeldedAtBase[RightCorner] && CornerToVert[RightUp] < 0)
225     Записывает в CornerToVert[RightUp] значение AppendVertex(Box.GetCorner(RightUp))
228   Записывает в FaceWidth значение Distance(Box.GetCorner(LeftCorner), Box.GetCorner(RightCorner))
229   Записывает в FaceHeight значение Distance(Box.GetCorner(LeftCorner), Box.GetCorner(LeftUp))
232   Вызывает MakeUVsAndNormals(0, SideFaceBoxSpaceNormals[LeftCorner], CornerToVert[LeftCorner], HeightUVOffset, FaceUVOrientation)
233   Вызывает MakeUVsAndNormals(1, SideFaceBoxSpaceNormals[LeftCorner], CornerToVert[RightCorner], HeightUVOffset, FaceUVOrientation)
235   Если (!CornerInfo.WeldedAtBase[LeftCorner])
237     Вызывает MakeUVsAndNormals(3, SideFaceBoxSpaceNormals[LeftCorner], CornerToVert[LeftUp], HeightUVOffset, FaceUVOrientation)
238     Вызывает MakeTriangle(0, 1, 3)
239     Если (!CornerInfo.WeldedAtBase[RightCorner])
241       Вызывает MakeUVsAndNormals(2, SideFaceBoxSpaceNormals[LeftCorner], CornerToVert[RightUp], HeightUVOffset, FaceUVOrientation)
242       Вызывает MakeTriangle(3, 1, 2)
245   Иначе
247     Вызывает MakeUVsAndNormals(2, SideFaceBoxSpaceNormals[LeftCorner], CornerToVert[RightUp], HeightUVOffset, FaceUVOrientation)
248     Вызывает MakeTriangle(0, 1, 2)
253 Записывает в GroupID значение 4
260 Объявляет — int DiagFaceIdx1 = 0;
261 Если (CornerInfo.WeldedAtBase[1] != CornerInfo.WeldedAtBase[3] || (!CornerInfo.WeldedAtBase[1] && CornerInfo.WeldedAtBase[0] && CornerInfo.WeldedAtBase[2]))
264   Записывает в DiagFaceIdx1 значение 1
266 Записывает в DiagFaceIdx1 значение bCrosswiseDiagonal ? 1 - DiagFaceIdx1 : DiagFaceIdx1
271 Вызывает checkSlow(DiagFaceIdx1 == 0 || DiagFaceIdx1 == 1)
272 Объявляет — int DiagFaceIdx2 = DiagFaceIdx1 + 2;
273 Объявляет — int CCWFromDiag1 = DiagFaceIdx1 + 1;
274 Объявляет — int CCWFromDiag2 = (DiagFaceIdx2 + 1) % 4;
278 Если (CornerToVert[DiagFaceIdx1] < 0)
280   Записывает в CornerToVert[DiagFaceIdx1] значение AppendVertex(Box.GetCorner(DiagFaceIdx1))
282 Если (CornerToVert[DiagFaceIdx2] < 0)
284   Записывает в CornerToVert[DiagFaceIdx2] значение AppendVertex(Box.GetCorner(DiagFaceIdx2))
289 Записывает в FaceWidth значение Distance(Box.GetCorner(0), Box.GetCorner(1))
290 Записывает в FaceHeight значение Distance(Box.GetCorner(0), Box.GetCorner(3))
291 Объявляет — int FaceUVOrientation = FaceUVOrientations[0];
293 Вызывает MakeUVsAndNormals(DiagFaceIdx1, (FVector3f)-Box.Frame.Z(), CornerToVert[DiagFaceIdx1], 0, FaceUVOrientation)
294 Вызывает MakeUVsAndNormals(DiagFaceIdx2, (FVector3f)-Box.Frame.Z(), CornerToVert[DiagFaceIdx2], 0, FaceUVOrientation)
296 Объявляет — bool bDiagonalWelded = CornerInfo.WeldedAtBase[DiagFaceIdx1] && CornerInfo.WeldedAtBase[DiagFaceIdx2];
297 Если (!(bDiagonalWelded && CornerInfo.WeldedAtBase[CCWFromDiag1]))
299   Вызывает MakeUVsAndNormals(CCWFromDiag1, (FVector3f)-Box.Frame.Z(), CornerToVert[CCWFromDiag1], 0, FaceUVOrientation)
300   Вызывает MakeTriangle(DiagFaceIdx1, CCWFromDiag1, DiagFaceIdx2)
302 Если (!(bDiagonalWelded && CornerInfo.WeldedAtBase[CCWFromDiag2]))
304   Вызывает MakeUVsAndNormals(CCWFromDiag2, (FVector3f)-Box.Frame.Z(), CornerToVert[CCWFromDiag2], 0, FaceUVOrientation)
305   Вызывает MakeTriangle(DiagFaceIdx1, DiagFaceIdx2, CCWFromDiag2)
307 Операция — ++GroupID
313 Объявляет — int FaceIdxToOrigIdx[4] = { 5, 4, 7, 6 };
316 Объявляет — bool TopFaceIdxWelded[4] = { false, false, false, false };
319 Объявляет — FVector3d CornerPositions[4];
322 Цикл — for (int i = 0; i < 4; ++i)
324   Объявляет — int CornerIdx = FaceIdxToOrigIdx[i];
325   Если (CornerInfo.WeldedAtBase[CornerIdx - 4])
327     Записывает в CornerToVert[CornerIdx] значение CornerToVert[CornerIdx - 4]
328     Записывает в CornerPositions[i] значение Box.GetCorner(CornerIdx - 4)
329     Записывает в TopFaceIdxWelded[i] значение true
331   Иначе
333     Записывает в CornerPositions[i] значение Box.GetCorner(CornerIdx)
335   Записывает в FaceCornerToVert[i] значение CornerToVert[CornerIdx]
340 Записывает в FaceWidth значение FMath::Max( FVector3d::Distance(CornerPositions[0], CornerPositions[1]), FVector3d::Distance(CornerPositions[2], CornerPositions[3]))
343 Записывает в FaceHeight значение FMath::Max( FVector3d::Distance(CornerPositions[0], CornerPositions[3]), FVector3d::Distance(CornerPositions[1], CornerPositions[2]))
346 Записывает в FaceUVOrientation значение FaceUVOrientations[1]
350 Вызывает checkSlow(DiagFaceIdx1 == 0 || DiagFaceIdx1 == 1)
351 Записывает в DiagFaceIdx1 значение 1 - DiagFaceIdx1
352 Записывает в DiagFaceIdx2 значение DiagFaceIdx1 + 2
353 Записывает в CCWFromDiag1 значение DiagFaceIdx1 + 1
354 Записывает в CCWFromDiag2 значение (DiagFaceIdx2 + 1) % 4
356 Записывает в bDiagonalWelded значение TopFaceIdxWelded[DiagFaceIdx1] && TopFaceIdxWelded[DiagFaceIdx2]
358 Объявляет — bool bIsPlanar = (TopFaceIdxWelded[0] == TopFaceIdxWelded[1] && TopFaceIdxWelded[2] == TopFaceIdxWelded[3]) || (TopFaceIdxWelded[1] == TopFaceIdxWelded[2] && TopFaceIdxWelded[3] == TopFaceIdxWelded[0]);
363 Объявляет — bool bFirstTriExists = !(bDiagonalWelded && TopFaceIdxWelded[CCWFromDiag1]);
364 Если (bFirstTriExists)
366   Объявляет — FVector3f AToC(CornerPositions[DiagFaceIdx2] - CornerPositions[DiagFaceIdx1]);
367   Объявляет — FVector3f AToB(CornerPositions[CCWFromDiag1] - CornerPositions[DiagFaceIdx1]);
368   Объявляет — FVector3f Normal = AToC.Cross(AToB);
369   Вызывает Normal.Normalize()
371   Вызывает MakeUVsAndNormals(DiagFaceIdx1, Normal, FaceCornerToVert[DiagFaceIdx1], 0, FaceUVOrientation)
372   Вызывает MakeUVsAndNormals(CCWFromDiag1, Normal, FaceCornerToVert[CCWFromDiag1], 0, FaceUVOrientation)
373   Вызывает MakeUVsAndNormals(DiagFaceIdx2, Normal, FaceCornerToVert[DiagFaceIdx2], 0, FaceUVOrientation)
375   Вызывает MakeTriangle(DiagFaceIdx1, CCWFromDiag1, DiagFaceIdx2)
377   Если (!bIsPlanar)
379     Операция — ++GroupID
383 Если (!(bDiagonalWelded && TopFaceIdxWelded[CCWFromDiag2]))
385   Если (bIsPlanar)
389     Вызывает MakeUVsAndNormals(CCWFromDiag2, FVector3f(Normals[NormalIndices[DiagFaceIdx1]]), FaceCornerToVert[CCWFromDiag2], 0, FaceUVOrientation)
391   Иначе
393     Объявляет — FVector3d AToC(CornerPositions[CCWFromDiag2] - CornerPositions[DiagFaceIdx1]);
394     Объявляет — FVector3d AToB(CornerPositions[DiagFaceIdx2] - CornerPositions[DiagFaceIdx1]);
395     Объявляет — FVector3d Normal = AToC.Cross(AToB);
396     Вызывает Normal.Normalize()
398     Если (bFirstTriExists)
400       Записывает в NormalIndices[DiagFaceIdx1] значение AppendNormal((FVector3f)Normal, FaceCornerToVert[DiagFaceIdx1])
401       Записывает в NormalIndices[DiagFaceIdx2] значение AppendNormal((FVector3f)Normal, FaceCornerToVert[DiagFaceIdx2])
403     Иначе
405       Вызывает MakeUVsAndNormals(DiagFaceIdx1, (FVector3f)Normal, FaceCornerToVert[DiagFaceIdx1], 0, FaceUVOrientation)
406       Вызывает MakeUVsAndNormals(DiagFaceIdx2, (FVector3f)Normal, FaceCornerToVert[DiagFaceIdx2], 0, FaceUVOrientation)
408     Вызывает MakeUVsAndNormals(CCWFromDiag2, (FVector3f)Normal, FaceCornerToVert[CCWFromDiag2], 0, FaceUVOrientation)
410   Вызывает MakeTriangle(DiagFaceIdx1, DiagFaceIdx2, CCWFromDiag2)
```

<a id="sym-675823"></a>

## CubeGridBooleanOpLocals::FWeldedMinimalBoxMeshGenerator::AppendUsingCurrentSettings::__anond4e982af0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/CubeGridBooleanOp.cpp, строка 116 · function

```
CubeGridBooleanOpLocals::FWeldedMinimalBoxMeshGenerator::AppendUsingCurrentSettings::__anond4e982af0102(int FaceCornerIndex, const FVector3f& Normal, int ParentVert, float HeightOffset, int FaceOrientation)
```

Лямбда AST · строки 116–166

```
115 Захват лямбды — [this, &UVIndices, &NormalIndices, &FaceCornerToVert, &FaceWidth, &FaceHeight]
135 Объявляет — int RotatedCornerIndex = (FaceCornerIndex + 4 - FaceOrientation) % 4;
138 Если (bFlipUVsForSubtraction)
144   Объявляет — static const int Adjustments[4] = { 1, -1, 1, -1 };
145   Обновляет RotatedCornerIndex операцией += с Adjustments[RotatedCornerIndex]
148 Объявляет — FVector2i UVBase = IndexUtil::BoxFacesUV[RotatedCornerIndex];
150 Объявляет — FVector2f UV;
151 Если (FaceOrientation % 2 == 0)
153   Записывает в UV.X значение UVBase.X * FaceWidth
154   Записывает в UV.Y значение UVBase.Y * FaceHeight + HeightOffset
156 Иначе
158   Записывает в UV.X значение UVBase.X * FaceHeight + HeightOffset
159   Записывает в UV.Y значение UVBase.Y * FaceWidth
162 Записывает в UVIndices[FaceCornerIndex] значение AppendUV(UV, ParentVert)
164 Записывает в NormalIndices[FaceCornerIndex] значение AppendNormal(Normal, ParentVert)
165 Записывает в FaceCornerToVert[FaceCornerIndex] значение ParentVert
```

<a id="sym-675824"></a>

## CubeGridBooleanOpLocals::FWeldedMinimalBoxMeshGenerator::AppendUsingCurrentSettings::__anond4e982af0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/CubeGridBooleanOp.cpp, строка 170 · function

```
CubeGridBooleanOpLocals::FWeldedMinimalBoxMeshGenerator::AppendUsingCurrentSettings::__anond4e982af0202(int FaceCorner1, int FaceCorner2, int FaceCorner3)
```

Лямбда AST · строки 170–175

```
168 Захват лямбды — [this, &UVIndices, &NormalIndices, &FaceCornerToVert, &GroupID]
171 Объявляет — const int TriIndex = AppendTriangle(FaceCornerToVert[FaceCorner1], FaceCornerToVert[FaceCorner2], FaceCornerToVert[FaceCorner3]);
172 Вызывает SetTrianglePolygon(TriIndex, GroupID)
173 Вызывает SetTriangleUVs(TriIndex, UVIndices[FaceCorner1], UVIndices[FaceCorner2], UVIndices[FaceCorner3])
174 Вызывает SetTriangleNormals(TriIndex, NormalIndices[FaceCorner1], NormalIndices[FaceCorner2], NormalIndices[FaceCorner3])
```

<a id="sym-675825"></a>

## CubeGridBooleanOpLocals::GetTrisWithChangedPositionsAndConnectivity

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/CubeGridBooleanOp.cpp, строка 415 · function

```
void CubeGridBooleanOpLocals::GetTrisWithChangedPositionsAndConnectivity(const FDynamicMesh3 & StartMeshIn,const FDynamicMesh3 & EndMeshIn,TArray<int32> & TidsOut)
```

AST · строки 415–445

```
420 Объявляет — TSet<int32> ChangedVids;
421 Перебор — for (int32 Vid : StartMeshIn.VertexIndicesItr())
423   Если (!EndMeshIn.IsVertex(Vid) || StartMeshIn.GetVertex(Vid) != EndMeshIn.GetVertex(Vid))
425     Вызывает ChangedVids.Add(Vid)
428 Перебор — for (int32 Tid : StartMeshIn.TriangleIndicesItr())
430   Если (!EndMeshIn.IsTriangle(Tid))
432     Вызывает TidsOut.Add(Tid)
433     Переходит к следующей итерации — continue;
436   Объявляет — FIndex3i TriVids = StartMeshIn.GetTriangle(Tid);
437   Если (TriVids != EndMeshIn.GetTriangle(Tid) || ChangedVids.Contains(TriVids.A) || ChangedVids.Contains(TriVids.B) || ChangedVids.Contains(TriVids.C))
442     Вызывает TidsOut.Add(Tid)
```

<a id="sym-675826"></a>

## FCubeGridBooleanOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/CubeGridBooleanOp.cpp, строка 448 · function

```
void FCubeGridBooleanOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 448–606

```
450 Объявляет — using namespace CubeGridBooleanOpLocals;
452 Если (Progress && Progress->Cancelled())
454   Завершает вызов без значения
457 Вызывает ResultMesh->Copy(*InputMesh)
458 Если (!ResultMesh->HasTriangleGroups())
460   Вызывает ResultMesh->EnableTriangleGroups()
463 Если (Progress && Progress->Cancelled())
465   Завершает вызов без значения
468 Объявляет — TUniquePtr<FDynamicMesh3> OpMesh;
470 Объявляет — FWeldedMinimalBoxMeshGenerator Generator;
471 Записывает в Generator.Box значение WorldBox
472 Если (CornerInfo)
474   Записывает в Generator.CornerInfo значение *CornerInfo
476 Записывает в Generator.bCrosswiseDiagonal значение bCrosswiseDiagonal
477 Записывает в Generator.HeightUVOffset значение OpMeshHeightUVOffset
478 Записывает в Generator.bFlipUVsForSubtraction значение bSubtract
479 Записывает в Generator.FaceUVOrientations значение FaceUVOrientations
481 Записывает в OpMesh значение MakeUnique<FDynamicMesh3>(&Generator.Generate())
483 Если (ensure(OpMesh->HasAttributes()))
486   Вызывает OpMesh->Attributes()->EnableMaterialID()
487   Объявляет — FDynamicMeshMaterialAttribute* MaterialIDs = OpMesh->Attributes()->GetMaterialID();
488   Перебор — for (int32 Tid : OpMesh->TriangleIndicesItr())
490     Вызывает MaterialIDs->SetValue(Tid, OpMeshMaterialID)
494   Объявляет — FDynamicMeshEditor Editor(OpMesh.Get());
495   Объявляет — float WorldUnitsInMetersFactor = .01f;
496   Объявляет — float UVScaleToUse = bWorldSpaceUVs ? WorldUnitsInMetersFactor * UVScale : UVScale;
497   Вызывает Editor.RescaleAttributeUVs(UVScaleToUse, bWorldSpaceUVs)
501   Объявляет — FDynamicMeshUVOverlay* Overlay = OpMesh->Attributes()->PrimaryUV();
502   Перебор — for (int32 ElementID : Overlay->ElementIndicesItr())
504     Объявляет — FVector2f UV = Overlay->GetElement(ElementID);
505     Вызывает Overlay->SetElement(ElementID, FVector2f(UV.X, 1 - UV.Y))
509 Если (!ResultMesh->HasAttributes())
511   Вызывает ResultMesh->EnableAttributes()
513 Если (!ResultMesh->Attributes()->HasMaterialID())
517   Вызывает ResultMesh->Attributes()->EnableMaterialID()
520 Если (Progress && Progress->Cancelled())
522   Завершает вызов без значения
526 Объявляет — FMeshBoolean MeshBoolean(ResultMesh.Get(), InputTransform, OpMesh.Get(), FTransformSRT3d::Identity(), ResultMesh.Get(), bSubtract ? FMeshBoolean::EBooleanOp::Difference : FMeshBoolean::EBooleanOp::Union);
530 Записывает в MeshBoolean.bPutResultInInputSpace значение true
531 Записывает в MeshBoolean.bSimplifyAlongNewEdges значение true
532 Записывает в MeshBoolean.bPopulateSecondMeshGroupMap значение true
533 Вызывает MeshBoolean.Compute()
535 Если (Progress && Progress->Cancelled())
537   Завершает вызов без значения
541 Если (bKeepInputTransform)
543   Записывает в ResultTransform значение InputTransform
545 Иначе
548   Объявляет — FVector3d Center = ResultMesh->GetBounds().Center();
549   Записывает в ResultTransform значение FTransformSRT3d(Center)
551 Вызывает MeshTransforms::ApplyTransformInverse(*ResultMesh, InputTransform, true)
555 Если (Progress && Progress->Cancelled())
557   Завершает вызов без значения
561 Объявляет — TMap<int32, int32> GroupRemappingToApply;
562 Если (ensure(OpMeshSideGroups.Num() == 4))
564   Цикл — for (int SideGroupIndex = 0; SideGroupIndex < 4; ++SideGroupIndex)
568     Объявляет — int32 OpMeshGroupID = SideGroupIndex + 1;
569     Объявляет — const int* ResultGroup = MeshBoolean.SecondMeshGroupMap.FindTo(OpMeshGroupID);
570     Если (ResultGroup)
572       Если (OpMeshSideGroups[SideGroupIndex] != IndexConstants::InvalidID)
574         Вызывает GroupRemappingToApply.Add(*ResultGroup, OpMeshSideGroups[SideGroupIndex])
576       Иначе
578         Записывает в OpMeshSideGroups[SideGroupIndex] значение *ResultGroup
584 Если (!GroupRemappingToApply.IsEmpty())
586   Перебор — for (int32 Tid : ResultMesh->TriangleIndicesItr())
588     Объявляет — const int32* RemapGroup = GroupRemappingToApply.Find(ResultMesh->GetTriangleGroup(Tid));
589     Если (RemapGroup)
591       Вызывает ResultMesh->SetTriangleGroup(Tid, *RemapGroup)
591       Операция — ;
595   Если (Progress && Progress->Cancelled())
597     Завершает вызов без значения
601 Если (bTrackChangedTids)
603   Записывает в ChangedTids значение MakeShared<TArray<int32>, ESPMode::ThreadSafe>()
604   Вызывает GetTrisWithChangedPositionsAndConnectivity(*InputMesh, *ResultMesh, *ChangedTids)
```

<a id="sym-675827"></a>

## FCurveSweepOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/CurveSweepOp.cpp, строка 16 · function

```
void FCurveSweepOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 16–211

```
18 Если (Progress && Progress->Cancelled())
20   Завершает вызов без значения
27 Если (SweepCurve.Num() < (bSweepCurveIsClosed ? 3 : 2) || ProfileCurve.Num() < (bProfileCurveIsClosed ? 3 : 2) || ProfileVerticesToWeld.Num() >= ProfileCurve.Num())
31   Вызывает ResultMesh->Clear()
32   Завершает вызов без значения
36 Объявляет — FProfileSweepGenerator CurveSweeper;
37 Записывает в CurveSweeper.ProfileCurve значение ProfileCurve
38 Записывает в CurveSweeper.SweepCurve значение SweepCurve
39 Записывает в CurveSweeper.WeldedVertices значение ProfileVerticesToWeld
40 Записывает в CurveSweeper.bProfileCurveIsClosed значение bProfileCurveIsClosed
41 Записывает в CurveSweeper.bSweepCurveIsClosed значение bSweepCurveIsClosed
43 Записывает в CurveSweeper.bSharpNormals значение bSharpNormals
44 Записывает в CurveSweeper.UVScale значение UVScale
45 Записывает в CurveSweeper.bUVScaleRelativeWorld значение bUVScaleRelativeWorld
46 Записывает в CurveSweeper.UnitUVInWorldCoordinates значение UnitUVInWorldCoordinates
47 Записывает в CurveSweeper.UVOffset значение UVOffset
48 Записывает в CurveSweeper.bUVsSkipFullyWeldedEdges значение bUVsSkipFullyWeldedEdges
49 Записывает в CurveSweeper.PolygonGroupingMode значение PolygonGroupingMode
50 Записывает в CurveSweeper.QuadSplitMethod значение QuadSplitMode
51 Записывает в CurveSweeper.DiagonalTolerance значение DiagonalTolerance
52 Вызывает CurveSweeper.Generate()
54 Если (Progress && Progress->Cancelled())
56   Завершает вызов без значения
59 Вызывает ResultMesh->Copy(&CurveSweeper)
62 Если (bProfileCurveIsClosed && !bSweepCurveIsClosed && CapFillMode != ECapFillMode::None)
64   Цикл — for (int CapIndex = 0; CapIndex < 2; ++CapIndex)
66     Если (Progress && Progress->Cancelled())
68       Завершает вызов без значения
81     Объявляет — TArray<int32> Edges;
82     Вызывает FEdgeLoop::VertexLoopToEdgeLoop(ResultMesh.Get(), CurveSweeper.EndProfiles[CapIndex], Edges)
83     Объявляет — FEdgeLoop Loop(ResultMesh.Get(), CurveSweeper.EndProfiles[CapIndex], Edges);
86     Если (CapIndex == 0)
88       Вызывает Loop.Reverse()
92     Объявляет — TArray<FVector3d> VertexPositions;
93     Вызывает Loop.GetVertices(VertexPositions)
94     Объявляет — FVector3d PlaneOrigin;
95     Объявляет — FVector3d PlaneNormal;
96     Вызывает PolygonTriangulation::ComputePolygonPlane<double>(VertexPositions, PlaneNormal, PlaneOrigin)
97     Обновляет PlaneNormal операцией *= с -1.0
99     Объявляет — TUniquePtr<IHoleFiller> CapFiller;
100     Объявляет — TArray<TArray<int>> VertexLoops;
101     Выбор ветви — switch (CapFillMode)
103       Ветка ECapFillMode::CenterFan
104         Записывает в CapFiller значение MakeUnique<FSimpleHoleFiller>(ResultMesh.Get(), Loop, FSimpleHoleFiller::EFillType::TriangleFan)
105         Выходит из ближайшего цикла или switch — break;
106       Ветка ECapFillMode::EarClipping
107         Записывает в CapFiller значение MakeUnique<FSimpleHoleFiller>(ResultMesh.Get(), Loop, FSimpleHoleFiller::EFillType::PolygonEarClipping)
108         Выходит из ближайшего цикла или switch — break;
109       Ветка ECapFillMode::Delaunay
110         Вызывает VertexLoops.Add(Loop.Vertices)
111         Записывает в CapFiller значение MakeUnique<FPlanarHoleFiller>(ResultMesh.Get(), &VertexLoops, ConstrainedDelaunayTriangulate<double>, PlaneOrigin, PlaneNormal)
116         Выходит из ближайшего цикла или switch — break;
117       Ветка default
118         Вызывает checkSlow(false)
121     Объявляет — int32 NewGroupID = ResultMesh->AllocateTriangleGroup();
122     Вызывает CapFiller->Fill(NewGroupID)
125     Если (ResultMesh->HasAttributes())
127       Объявляет — FDynamicMeshEditor Editor(ResultMesh.Get());
131       Если (!bSharpNormals)
133         Вызывает Editor.SetTriangleNormals(CapFiller->NewTriangles)
137       Объявляет — FFrame3d ProjectionFrame(PlaneOrigin, PlaneNormal);
138       Если (bUVScaleRelativeWorld)
140         Объявляет — FVector2f ScaleToUse(UVScale);
141         Обновляет ScaleToUse операцией /= с CurveSweeper.UnitUVInWorldCoordinates
142         Вызывает Editor.SetTriangleUVsFromProjection(CapFiller->NewTriangles, ProjectionFrame, ScaleToUse, (FVector2f)UVOffset, 0, // layer true, // shift to origin false)
147       Иначе
149         Вызывает Editor.SetTriangleUVsFromProjection(CapFiller->NewTriangles, ProjectionFrame, (FVector2f)UVScale, (FVector2f)UVOffset, 0, // layer true, // shift to origin true)
159 Если (bSharpNormals)
161   Если (Progress && Progress->Cancelled())
163     Завершает вызов без значения
175   Объявляет — FMeshNormals NormalsUtility(ResultMesh.Get());
176   Вызывает NormalsUtility.ComputeTriangleNormals()
177   Объявляет — const TArray<FVector3d>& Normals = NormalsUtility.GetNormals();
179   Если (Progress && Progress->Cancelled())
181     Завершает вызов без значения
185   Объявляет — float NormalDotProdThreshold = FMathf::Cos(SharpNormalAngleTolerance * FMathf::DegToRad);
186   Вызывает ResultMesh->Attributes()->PrimaryNormals()->CreateFromPredicate([&Normals, &NormalDotProdThreshold](int VID, int TA, int TB) { return Normals[TA].Dot(Normals[TB]) > NormalDotProdThreshold; }, 0)
191   Если (Progress && Progress->Cancelled())
193     Завершает вызов без значения
197   Вызывает NormalsUtility.RecomputeOverlayNormals(ResultMesh->Attributes()->PrimaryNormals(), false, true)
198   Вызывает NormalsUtility.CopyToOverlay(ResultMesh->Attributes()->PrimaryNormals(), false)
201 Если (Progress && Progress->Cancelled())
203   Завершает вызов без значения
207 Объявляет — FVector3d PivotLocation = ResultMesh->GetBounds(true).Center();
208 Вызывает MeshTransforms::Translate(*ResultMesh, -PivotLocation)
209 Записывает в ResultTransform значение FTransformSRT3d::Identity()
210 Вызывает ResultTransform.SetTranslation(PivotLocation)
```

<a id="sym-675828"></a>

## FCurveSweepOp::CalculateResult::__anon579344730102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/CurveSweepOp.cpp, строка 187 · function

```
FCurveSweepOp::CalculateResult::__anon579344730102(int VID, int TA, int TB)
```

Лямбда AST · строки 187–189

```
186 Захват лямбды — [&Normals, &NormalDotProdThreshold]
188 Возвращает Normals[TA].Dot(Normals[TB]) > NormalDotProdThreshold
```

<a id="sym-675829"></a>

## FMirrorOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/MirrorOp.cpp, строка 9 · function

```
void FMirrorOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 9–12

```
11 Записывает в ResultTransform значение Transform
```

<a id="sym-675830"></a>

## FMirrorOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/MirrorOp.cpp, строка 14 · function

```
void FMirrorOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 14–64

```
16 Если (Progress && Progress->Cancelled())
18   Завершает вызов без значения
21 Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, true)
23 Если (Progress && Progress->Cancelled())
25   Завершает вызов без значения
29 Объявляет — TArray<int32> EdgesToWeld;
30 Если (bCropFirst)
37   Объявляет — FMeshPlaneCut Cutter(ResultMesh.Get(), LocalPlaneOrigin, LocalPlaneNormal);
38   Записывает в Cutter.PlaneTolerance значение PlaneTolerance
39   Записывает в Cutter.bSimplifyAlongNewEdges значение bSimplifyAlongNewEdges
40   Вызывает Cutter.Cut()
42   Если (Progress && Progress->Cancelled())
44     Завершает вызов без значения
49 Объявляет — FMeshMirror Mirrorer(ResultMesh.Get(), LocalPlaneOrigin, LocalPlaneNormal);
50 Записывает в Mirrorer.bWeldAlongPlane значение bWeldAlongPlane
51 Записывает в Mirrorer.WeldNormalMode значение WeldNormalMode
52 Записывает в Mirrorer.bAllowBowtieVertexCreation значение bAllowBowtieVertexCreation
53 Записывает в Mirrorer.PlaneTolerance значение PlaneTolerance
56 Если (bAppendToOriginal)
58   Вызывает Mirrorer.MirrorAndAppend(Progress)
60 Иначе
62   Вызывает Mirrorer.Mirror(Progress)
```

<a id="sym-675831"></a>

## FSelfUnionMeshesOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/SelfUnionMeshesOp.cpp, строка 11 · function

```
void FSelfUnionMeshesOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11–14

```
13 Записывает в ResultTransform значение Transform
```

<a id="sym-675832"></a>

## FSelfUnionMeshesOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/SelfUnionMeshesOp.cpp, строка 16 · function

```
void FSelfUnionMeshesOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 16–75

```
18 Если (Progress && Progress->Cancelled())
20   Завершает вызов без значения
23 Записывает в *ResultMesh значение *CombinedMesh
25 Если (Progress && Progress->Cancelled())
27   Завершает вызов без значения
30 Объявляет — FMeshSelfUnion Union(ResultMesh.Get());
31 Записывает в Union.WindingThreshold значение WindingNumberThreshold
32 Записывает в Union.bTrimFlaps значение bTrimFlaps
33 Записывает в Union.bSimplifyAlongNewEdges значение bTryCollapseExtraEdges
34 Объявляет — bool bSuccess = Union.Compute();
36 Если (Progress && Progress->Cancelled())
38   Завершает вызов без значения
41 Записывает в CreatedBoundaryEdges значение Union.CreatedBoundaryEdges
43 Если (!bSuccess && bAttemptFixHoles)
45   Объявляет — FMeshBoundaryLoops OpenBoundary(ResultMesh.Get(), false);
46   Объявляет — TSet<int> ConsiderEdges(CreatedBoundaryEdges);
47   Записывает в OpenBoundary.EdgeFilterFunc значение [&ConsiderEdges](int EID) { return ConsiderEdges.Contains(EID); }
51   Вызывает OpenBoundary.Compute()
53   Если (Progress && Progress->Cancelled())
55     Завершает вызов без значения
58   Перебор — for (FEdgeLoop& Loop : OpenBoundary.Loops)
60     Объявляет — FMinimalHoleFiller Filler(ResultMesh.Get(), Loop);
61     Вызывает Filler.Fill()
64   Объявляет — TArray<int32> UpdatedBoundaryEdges;
65   Перебор — for (int EID : Union.CreatedBoundaryEdges)
67     Если (ResultMesh->IsEdge(EID) && ResultMesh->IsBoundaryEdge(EID))
69       Вызывает UpdatedBoundaryEdges.Add(EID)
72   Записывает в CreatedBoundaryEdges значение MoveTemp(UpdatedBoundaryEdges)
```

<a id="sym-675833"></a>

## FSelfUnionMeshesOp::CalculateResult::__anonf6ca98c20102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/SelfUnionMeshesOp.cpp, строка 48 · function

```
FSelfUnionMeshesOp::CalculateResult::__anonf6ca98c20102(int EID)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [&ConsiderEdges]
49 Возвращает ConsiderEdges.Contains(EID)
```

<a id="sym-675834"></a>

## FVoxelBlendMeshesOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/VoxelBlendMeshesOp.cpp, строка 17 · function

```
void FVoxelBlendMeshesOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в ResultTransform значение Transform
```

<a id="sym-675835"></a>

## FVoxelBlendMeshesOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/VoxelBlendMeshesOp.cpp, строка 22 · function

```
void FVoxelBlendMeshesOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 22–119

```
24 Если (Progress && Progress->Cancelled())
26   Завершает вызов без значения
29 Если (!ensure(Transforms.Num() == Meshes.Num()))
31   Завершает вызов без значения
34 Объявляет — TImplicitBlend<FDynamicMesh3> ImplicitBlend;
35 Записывает в ImplicitBlend.bSubtract значение bSubtract
37 Объявляет — FVector3d AverageTranslation = GetAverageTranslation<FTransform>(Transforms);
38 Записывает в ResultTransform значение FTransformSRT3d(AverageTranslation)
40 Объявляет — TArray<FDynamicMesh3> TransformedMeshes;
40 Вызывает TransformedMeshes.Reserve(Meshes.Num())
41 Объявляет — FAxisAlignedBox3d CombinedBounds = FAxisAlignedBox3d::Empty();
42 Цикл — for (int MeshIdx = 0; MeshIdx < Meshes.Num(); MeshIdx++)
44   Вызывает TransformedMeshes.Emplace(*Meshes[MeshIdx])
45   Если (TransformedMeshes[MeshIdx].TriangleCount() == 0)
47     Переходит к следующей итерации — continue;
50   Объявляет — FTransformSRT3d ToApply = Transforms[MeshIdx];
51   Вызывает ToApply.SetTranslation(ToApply.GetTranslation() - AverageTranslation)
52   Вызывает MeshTransforms::ApplyTransform(TransformedMeshes[MeshIdx], ToApply, true)
54   Если (bVoxWrap)
56     Если (ThickenShells > 0 && !TransformedMeshes[MeshIdx].IsClosed())
59       Объявляет — double CellSize = TransformedMeshes[MeshIdx].GetBounds(true).MaxDim() / InputVoxelCount;
60       Объявляет — double SafeThickness = FMathd::Max(CellSize * 2, ThickenShells);
62       Вызывает FMeshNormals::QuickComputeVertexNormals(TransformedMeshes[MeshIdx])
63       Объявляет — FExtrudeMesh Extrude(&TransformedMeshes[MeshIdx]);
64       Записывает в Extrude.bSkipClosedComponents значение true
65       Записывает в Extrude.DefaultExtrudeDistance значение -SafeThickness
66       Записывает в Extrude.IsPositiveOffset значение false
67       Вызывает Extrude.Apply()
70     Объявляет — FDynamicMeshAABBTree3 Spatial(&TransformedMeshes[MeshIdx]);
71     Объявляет — TFastWindingTree<FDynamicMesh3> Winding(&Spatial);
72     Объявляет — TImplicitSolidify<FDynamicMesh3> Solidify(&TransformedMeshes[MeshIdx], &Spatial, &Winding);
73     Вызывает Solidify.SetCellSizeAndExtendBounds(Spatial.GetBoundingBox(), 0, InputVoxelCount)
74     Записывает в Solidify.CancelF значение [&Progress]() { return Progress && Progress->Cancelled(); }
78     Вызывает TransformedMeshes[MeshIdx].Copy(&Solidify.Generate())
80     Если (Progress && Progress->Cancelled())
81       Завершает вызов без значения
82     Операция — ;
84     Если (bRemoveInternalsAfterVoxWrap)
86       Вызывает UE::MeshAutoRepair::RemoveInternalTriangles(TransformedMeshes[MeshIdx], true, EOcclusionTriangleSampling::Centroids, EOcclusionCalculationMode::FastWindingNumber, 0, .5, true)
90   Если (TransformedMeshes[MeshIdx].TriangleCount() == 0)
92     Переходит к следующей итерации — continue;
94   Вызывает ImplicitBlend.Sources.Add(&TransformedMeshes[MeshIdx])
95   Объявляет — FAxisAlignedBox3d& SourceBounds = ImplicitBlend.SourceBounds.Add_GetRef(TransformedMeshes[MeshIdx].GetBounds(true));
96   Вызывает CombinedBounds.Contain(SourceBounds)
99 Если (ImplicitBlend.Sources.Num() == 0)
101   Завершает вызов без значения
104 Вызывает ImplicitBlend.SetCellSizesAndFalloff(CombinedBounds, BlendFalloff, InputVoxelCount, OutputVoxelCount)
105 Записывает в ImplicitBlend.BlendPower значение BlendPower
106 Записывает в ImplicitBlend.CancelF значение [&Progress]() { return Progress && Progress->Cancelled(); }
111 Если (Progress && Progress->Cancelled())
113   Завершает вызов без значения
116 Вызывает ResultMesh->Copy(&ImplicitBlend.Generate())
118 Вызывает PostProcessResult(Progress, ImplicitBlend.MeshCellSize)
```

<a id="sym-675836"></a>

## FVoxelBlendMeshesOp::CalculateResult::__anon86b9f4e20102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/VoxelBlendMeshesOp.cpp, строка 75 · function

```
FVoxelBlendMeshesOp::CalculateResult::__anon86b9f4e20102()
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [&Progress]
76 Возвращает Progress && Progress->Cancelled()
```

<a id="sym-675837"></a>

## FVoxelBlendMeshesOp::CalculateResult::__anon86b9f4e20202

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/VoxelBlendMeshesOp.cpp, строка 107 · function

```
FVoxelBlendMeshesOp::CalculateResult::__anon86b9f4e20202()
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [&Progress]
108 Возвращает Progress && Progress->Cancelled()
```

<a id="sym-675838"></a>

## FVoxelMorphologyMeshesOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/VoxelMorphologyMeshesOp.cpp, строка 19 · function

```
void FVoxelMorphologyMeshesOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в ResultTransform значение Transform
```

<a id="sym-675839"></a>

## FVoxelMorphologyMeshesOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/VoxelMorphologyMeshesOp.cpp, строка 24 · function

```
void FVoxelMorphologyMeshesOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 24–151

```
26 Если (Progress && Progress->Cancelled())
28   Завершает вызов без значения
31 Объявляет — TImplicitMorphology<FDynamicMesh3> ImplicitMorphology;
32 Выбор ветви — switch (Operation)
34   Ветка EMorphologyOperation::Dilate
35     Записывает в ImplicitMorphology.MorphologyOp значение TImplicitMorphology<FDynamicMesh3>::EMorphologyOp::Dilate
36     Выходит из ближайшего цикла или switch — break;
38   Ветка EMorphologyOperation::Contract
39     Записывает в ImplicitMorphology.MorphologyOp значение TImplicitMorphology<FDynamicMesh3>::EMorphologyOp::Contract
40     Выходит из ближайшего цикла или switch — break;
42   Ветка EMorphologyOperation::Open
43     Записывает в ImplicitMorphology.MorphologyOp значение TImplicitMorphology<FDynamicMesh3>::EMorphologyOp::Open
44     Выходит из ближайшего цикла или switch — break;
46   Ветка EMorphologyOperation::Close
47     Записывает в ImplicitMorphology.MorphologyOp значение TImplicitMorphology<FDynamicMesh3>::EMorphologyOp::Close
48     Выходит из ближайшего цикла или switch — break;
50   Ветка default
51     Вызывает check(false)
54 Если (!ensure(Transforms.Num() == Meshes.Num()))
56   Завершает вызов без значения
59 Объявляет — FDynamicMesh3 CombinedMesh;
60 Объявляет — FVector3d AverageTranslation = GetAverageTranslation<FTransformSRT3d>(Transforms);
61 Записывает в ResultTransform значение FTransformSRT3d(AverageTranslation)
64 Объявляет — FDynamicMeshEditor AppendEditor(&CombinedMesh);
65 Цикл — for (int MeshIdx = 0; MeshIdx < Meshes.Num(); MeshIdx++)
67   Объявляет — FTransformSRT3d MeshTransform = Transforms[MeshIdx];
68   Объявляет — bool bReverseOrientation = MeshTransform.GetDeterminant() < 0;
69   Объявляет — FMeshIndexMappings IndexMaps;
70   Вызывает AppendEditor.AppendMesh(Meshes[MeshIdx].Get(), IndexMaps, [MeshTransform, AverageTranslation](int VID, const FVector3d& Pos) { return MeshTransform.TransformPosition(Pos) - AverageTranslation; }, nullptr )
76   Если (bReverseOrientation)
78     Перебор — for (int TID : Meshes[MeshIdx]->TriangleIndicesItr())
80       Вызывает CombinedMesh.ReverseTriOrientation(IndexMaps.GetNewTriangle(TID))
85 Если (CombinedMesh.TriangleCount() == 0)
87   Завершает вызов без значения
90 Если (bVoxWrapInput && ThickenShells > 0)
93   Объявляет — double CellSize = CombinedMesh.GetBounds(true).MaxDim() / InputVoxelCount;
94   Объявляет — double SafeThickness = FMathd::Max(CellSize * 2, ThickenShells);
96   Вызывает FMeshNormals::QuickComputeVertexNormals(CombinedMesh)
97   Объявляет — FExtrudeMesh Extrude(&CombinedMesh);
98   Записывает в Extrude.bSkipClosedComponents значение true
99   Записывает в Extrude.DefaultExtrudeDistance значение -SafeThickness
100   Записывает в Extrude.IsPositiveOffset значение false
101   Вызывает Extrude.Apply()
104 Записывает в ImplicitMorphology.Source значение &CombinedMesh
105 Объявляет — FDynamicMeshAABBTree3 Spatial(&CombinedMesh, true);
107 Если (bVoxWrapInput)
109   Объявляет — TFastWindingTree<FDynamicMesh3> Winding(&Spatial);
110   Объявляет — TImplicitSolidify<FDynamicMesh3> Solidify(&CombinedMesh, &Spatial, &Winding);
111   Вызывает Solidify.SetCellSizeAndExtendBounds(Spatial.GetBoundingBox(), 0, InputVoxelCount)
112   Записывает в Solidify.CancelF значение [&Progress]() { return Progress && Progress->Cancelled(); }
116   Вызывает CombinedMesh.Copy(&Solidify.Generate())
118   Если (Progress && Progress->Cancelled())
120     Завершает вызов без значения
123   Если (bRemoveInternalsAfterVoxWrap)
125     Вызывает UE::MeshAutoRepair::RemoveInternalTriangles(CombinedMesh, true, EOcclusionTriangleSampling::Centroids, EOcclusionCalculationMode::FastWindingNumber, 0, .5, true)
128   Вызывает Spatial.Build()
131 Если (CombinedMesh.TriangleCount() == 0)
133   Завершает вызов без значения
136 Записывает в ImplicitMorphology.SourceSpatial значение &Spatial
137 Вызывает ImplicitMorphology.SetCellSizesAndDistance(CombinedMesh.GetBounds(true), Distance, InputVoxelCount, OutputVoxelCount)
138 Записывает в ImplicitMorphology.CancelF значение [&Progress]() { return Progress && Progress->Cancelled(); }
143 Если (Progress && Progress->Cancelled())
145   Завершает вызов без значения
148 Вызывает ResultMesh->Copy(&ImplicitMorphology.Generate())
150 Вызывает PostProcessResult(Progress, ImplicitMorphology.MeshCellSize)
```

<a id="sym-675840"></a>

## FVoxelMorphologyMeshesOp::CalculateResult::__anon92f2cf2d0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/VoxelMorphologyMeshesOp.cpp, строка 72 · function

```
FVoxelMorphologyMeshesOp::CalculateResult::__anon92f2cf2d0102(int VID, const FVector3d& Pos)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — [MeshTransform, AverageTranslation]
73 Возвращает MeshTransform.TransformPosition(Pos) - AverageTranslation
```

<a id="sym-675841"></a>

## FVoxelMorphologyMeshesOp::CalculateResult::__anon92f2cf2d0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/VoxelMorphologyMeshesOp.cpp, строка 113 · function

```
FVoxelMorphologyMeshesOp::CalculateResult::__anon92f2cf2d0202()
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [&Progress]
114 Возвращает Progress && Progress->Cancelled()
```

<a id="sym-675842"></a>

## FVoxelMorphologyMeshesOp::CalculateResult::__anon92f2cf2d0302

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/VoxelMorphologyMeshesOp.cpp, строка 139 · function

```
FVoxelMorphologyMeshesOp::CalculateResult::__anon92f2cf2d0302()
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — [&Progress]
140 Возвращает Progress && Progress->Cancelled()
```

<a id="sym-675843"></a>

## FVoxelSolidifyMeshesOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/VoxelSolidifyMeshesOp.cpp, строка 16 · function

```
void FVoxelSolidifyMeshesOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в ResultTransform значение Transform
```

<a id="sym-675844"></a>

## FVoxelSolidifyMeshesOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/VoxelSolidifyMeshesOp.cpp, строка 21 · function

```
void FVoxelSolidifyMeshesOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 21–102

```
23 Если (Progress && Progress->Cancelled())
25   Завершает вызов без значения
28 Если (!ensure(Transforms.Num() == Meshes.Num()))
30   Завершает вызов без значения
33 Объявляет — FDynamicMesh3 CombinedMesh;
35 Объявляет — FVector3d AverageTranslation = GetAverageTranslation<FTransformSRT3d>(Transforms);
36 Записывает в ResultTransform значение FTransformSRT3d(AverageTranslation)
39 Объявляет — FDynamicMeshEditor AppendEditor(&CombinedMesh);
40 Цикл — for (int MeshIdx = 0; MeshIdx < Meshes.Num(); MeshIdx++)
42   Объявляет — FTransformSRT3d MeshTransform = Transforms[MeshIdx];
43   Объявляет — bool bReverseOrientation = MeshTransform.GetDeterminant() < 0;
44   Объявляет — FMeshIndexMappings IndexMaps;
45   Вызывает AppendEditor.AppendMesh(Meshes[MeshIdx].Get(), IndexMaps, [MeshTransform, AverageTranslation](int VID, const FVector3d& Pos) { return MeshTransform.TransformPosition(Pos) - AverageTranslation; }, nullptr )
51   Если (bReverseOrientation)
53     Перебор — for (int TID : Meshes[MeshIdx]->TriangleIndicesItr())
55       Вызывает CombinedMesh.ReverseTriOrientation(IndexMaps.GetNewTriangle(TID))
60 Если (CombinedMesh.TriangleCount() == 0)
62   Завершает вызов без значения
65 Если (bApplyThickenShells)
68   Объявляет — double CellSize = CombinedMesh.GetBounds(true).MaxDim() / InputVoxelCount;
69   Объявляет — double SafeThickness = FMathd::Max(CellSize * 2, ThickenShells);
71   Вызывает FMeshNormals::QuickComputeVertexNormals(CombinedMesh)
72   Объявляет — FExtrudeMesh Extrude(&CombinedMesh);
73   Записывает в Extrude.bSkipClosedComponents значение true
74   Записывает в Extrude.DefaultExtrudeDistance значение -SafeThickness
75   Записывает в Extrude.IsPositiveOffset значение false
76   Вызывает Extrude.Apply()
79 Объявляет — FDynamicMeshAABBTree3 Spatial(&CombinedMesh);
80 Объявляет — TFastWindingTree<FDynamicMesh3> FastWinding(&Spatial);
83 Объявляет — TImplicitSolidify<FDynamicMesh3> Solidify(&CombinedMesh, &Spatial, &FastWinding);
84 Вызывает Solidify.SetCellSizeAndExtendBounds(Spatial.GetBoundingBox(), ExtendBounds, OutputVoxelCount)
85 Записывает в Solidify.WindingThreshold значение WindingThreshold
86 Записывает в Solidify.SurfaceSearchSteps значение SurfaceSearchSteps
87 Записывает в Solidify.bSolidAtBoundaries значение bSolidAtBoundaries
88 Записывает в Solidify.ExtendBounds значение ExtendBounds
89 Записывает в Solidify.CancelF значение [&Progress]() { return Progress && Progress->Cancelled(); }
94 Если (Progress && Progress->Cancelled())
96   Завершает вызов без значения
99 Вызывает ResultMesh->Copy(&Solidify.Generate())
101 Вызывает PostProcessResult(Progress, Solidify.MeshCellSize)
```

<a id="sym-675845"></a>

## FVoxelSolidifyMeshesOp::CalculateResult::__anon977f62200102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/VoxelSolidifyMeshesOp.cpp, строка 47 · function

```
FVoxelSolidifyMeshesOp::CalculateResult::__anon977f62200102(int VID, const FVector3d& Pos)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [MeshTransform, AverageTranslation]
48 Возвращает MeshTransform.TransformPosition(Pos) - AverageTranslation
```

<a id="sym-675846"></a>

## FVoxelSolidifyMeshesOp::CalculateResult::__anon977f62200202

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CompositionOps/VoxelSolidifyMeshesOp.cpp, строка 90 · function

```
FVoxelSolidifyMeshesOp::CalculateResult::__anon977f62200202()
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [&Progress]
91 Возвращает Progress && Progress->Cancelled()
```

<a id="sym-675847"></a>

## FGenerateCrossSectionOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CurveOps/GenerateCrossSectionOp.cpp, строка 14 · function

```
void FGenerateCrossSectionOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в ResultTransform значение Transform
```

<a id="sym-675848"></a>

## FGenerateCrossSectionOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CurveOps/GenerateCrossSectionOp.cpp, строка 19 · function

```
void FGenerateCrossSectionOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 19–52

```
21 Если (Progress && Progress->Cancelled())
23   Завершает вызов без значения
25 Вызывает ResultMesh->Copy(*InputMesh, true, true, true, true)
27 Записывает в MeshCutter значение MakeUnique<FMeshPlaneCut>(ResultMesh.Get(), LocalPlaneOrigin, LocalPlaneNormal)
29 Если (Progress && Progress->Cancelled())
31   Завершает вызов без значения
33 Записывает в MeshCutter->UVScaleFactor значение 1.0
34 Записывает в MeshCutter->bSimplifyAlongNewEdges значение true
36 Если (Progress && Progress->Cancelled())
38   Завершает вызов без значения
41 Вызывает MeshCutter->Cut()
43 Если (Progress && Progress->Cancelled())
45   Завершает вызов без значения
48 Если (Progress && Progress->Cancelled())
50   Завершает вызов без значения
```

<a id="sym-675849"></a>

## FGenerateCrossSectionOp::GetCutLoops

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CurveOps/GenerateCrossSectionOp.cpp, строка 54 · function

```
TArray<TArray<FVector3d>> FGenerateCrossSectionOp::GetCutLoops() const
```

AST · строки 54–84

```
56 Если (!MeshCutter)
58   Возвращает TArray<TArray<FVector3d>>()
61 Если (MeshCutter->OpenBoundaries.Num() == 0)
63   Возвращает TArray<TArray<FVector3d>>()
66 Объявляет — TArray<TArray<FVector3d>> Boundaries;
69 Вызывает ensure(MeshCutter->OpenBoundaries.Num() == 1)
71 Если (MeshCutter->OpenBoundaries[0].CutLoopsFailed)
73   Возвращает TArray<TArray<FVector3d>>()
76 Вызывает Boundaries.SetNum(MeshCutter->OpenBoundaries[0].CutLoops.Num())
78 Цикл — for (int BoundaryIndex = 0; BoundaryIndex < MeshCutter->OpenBoundaries[0].CutLoops.Num(); ++BoundaryIndex)
80   Вызывает MeshCutter->OpenBoundaries[0].CutLoops[BoundaryIndex].GetVertices(Boundaries[BoundaryIndex])
83 Возвращает Boundaries
```

<a id="sym-675850"></a>

## FGenerateCrossSectionOp::GetCutSpans

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CurveOps/GenerateCrossSectionOp.cpp, строка 86 · function

```
TArray<TArray<FVector3d>> FGenerateCrossSectionOp::GetCutSpans() const
```

AST · строки 86–118

```
88 Если (!MeshCutter)
90   Возвращает TArray<TArray<FVector3d>>()
93 Если (MeshCutter->OpenBoundaries.Num() == 0)
95   Возвращает TArray<TArray<FVector3d>>()
98 Объявляет — TArray<TArray<FVector3d>> Boundaries;
101 Вызывает ensure(MeshCutter->OpenBoundaries.Num() == 1)
103 Если (MeshCutter->OpenBoundaries[0].CutLoopsFailed)
105   Возвращает TArray<TArray<FVector3d>>()
108 Вызывает Boundaries.SetNum(MeshCutter->OpenBoundaries[0].CutSpans.Num())
110 Цикл — for (int BoundaryIndex = 0; BoundaryIndex < MeshCutter->OpenBoundaries[0].CutSpans.Num(); ++BoundaryIndex)
112   Объявляет — FPolyline3d Polyline;
113   Вызывает MeshCutter->OpenBoundaries[0].CutSpans[BoundaryIndex].GetPolyline(Polyline)
114   Записывает в Boundaries[BoundaryIndex] значение Polyline.GetVertices()
117 Возвращает Boundaries
```

<a id="sym-675851"></a>

## UGenerateCrossSectionOpFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CurveOps/GenerateCrossSectionOp.cpp, строка 121 · function

```
TUniquePtr<UE::Geometry::FDynamicMeshOperator> UGenerateCrossSectionOpFactory::MakeNewOperator()
```

AST · строки 121–132

```
123 Объявляет — TUniquePtr<FGenerateCrossSectionOp> GenerateCrossSectionOp = MakeUnique<FGenerateCrossSectionOp>();
125 Записывает в GenerateCrossSectionOp->InputMesh значение OriginalMesh
126 Записывает в GenerateCrossSectionOp->LocalPlaneOrigin значение LocalPlaneOrigin
127 Записывает в GenerateCrossSectionOp->LocalPlaneNormal значение LocalPlaneNormal
128 Записывает в GenerateCrossSectionOp->bSimplifyAlongNewEdges значение bSimplifyAlongNewEdges
129 Вызывает GenerateCrossSectionOp->SetTransform(TargetTransform)
131 Возвращает GenerateCrossSectionOp
```

<a id="sym-675852"></a>

## FTriangulateCurvesOp::AddSpline

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CurveOps/TriangulateCurvesOp.cpp, строка 23 · function

```
void FTriangulateCurvesOp::AddSpline(USplineComponent * Spline,double ErrorTolerance)
```

AST · строки 23–37

```
25 Объявляет — FCurvePath& Path = Paths.Emplace_GetRef();
26 Вызывает Spline->ConvertSplineToPolyLine(ESplineCoordinateSpace::Type::World, ErrorTolerance * ErrorTolerance, Path.Vertices)
27 Записывает в Path.bClosed значение Spline->IsClosedLoop()
29 Если (Path.bClosed && Path.Vertices.Num() > 1)
31   Вызывает Path.Vertices.Pop()
33 Если (Paths.Num() == 1)
35   Записывает в FirstPathTransform значение Spline->GetComponentTransform()
```

<a id="sym-675853"></a>

## FTriangulateCurvesOp::AddWorldCurve

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CurveOps/TriangulateCurvesOp.cpp, строка 39 · function

```
void FTriangulateCurvesOp::AddWorldCurve(TArrayView<const FVector3d> WorldSpaceVertices,bool bClosed,const FTransform & ReferenceTransform)
```

AST · строки 39–56

```
41 Объявляет — FCurvePath& Path = Paths.Emplace_GetRef();
42 Записывает в Path.bClosed значение bClosed
44 Если (bClosed && WorldSpaceVertices.Num() > 1 && WorldSpaceVertices[0] == WorldSpaceVertices.Last())
46   Вызывает Path.Vertices.Append(WorldSpaceVertices.Slice(0, WorldSpaceVertices.Num() - 1))
48 Иначе
50   Вызывает Path.Vertices.Append(WorldSpaceVertices)
52 Если (Paths.Num() == 1)
54   Записывает в FirstPathTransform значение ReferenceTransform
```

<a id="sym-675854"></a>

## FTriangulateCurvesOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CurveOps/TriangulateCurvesOp.cpp, строка 58 · function

```
void FTriangulateCurvesOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 58–345

```
60 Если (Progress && Progress->Cancelled())
62   Завершает вызов без значения
65 Вызывает ResultMesh->EnableAttributes()
66 Вызывает ResultMesh->EnableTriangleGroups()
67 Вызывает ResultMesh->EnableVertexNormals(FVector3f::ZAxisVector)
69 Вызывает SetResultTransform(FTransformSRT3d(FirstPathTransform))
71 Объявляет — FAxisAlignedBox3d InputBounds;
72 Перебор — for (const FCurvePath& Path : Paths)
74   Вызывает InputBounds.Contain(Path.Vertices)
76 Объявляет — double UVScaleDenom = bWorldSpaceUVScale ? 100.0 : InputBounds.MaxDim();
77 Объявляет — double UseUVScaleFactor = UVScaleFactor / UVScaleDenom;
79 Объявляет — auto AppendTriangles = [this, UseUVScaleFactor](FDynamicMesh3& Mesh, const TArray<FVector3d>& Vertices, const TArray<FIndex3i>& Tris, int32 GroupID, FVector3d PlaneOrigin, FVector3d Normal, bool bFlip) -> void { if (Tris.IsEmpty()) { return; } FFrame3d ProjectionFrame(ResultTransform.GetTranslation(), Normal); FVector3f LocalNormal = (FVector3f)ResultTransform.InverseTransformNormal(Normal); checkSlow(Mesh.IsCompact()); int32 VertStart = Mesh.MaxVertexID(); int32 TriStart = Mesh.MaxTriangleID(); for (const FVector3d V : Vertices) { int32 VID = Mesh.AppendVertex(ResultTransform.InverseTransformPosition(V)); Mesh.SetVertexNormal(VID, LocalNormal); int32 NormalEID = Mesh.Attributes()->PrimaryNormals()->AppendElement(LocalNormal); int32 UVEID = Mesh.Attributes()->PrimaryUV()->AppendElement(FVector2f(ProjectionFrame.ToPlaneUV(V) * UseUVScaleFactor)); // since we always add vertices and overlay elements at the same time, the IDs must match up checkSlow(VID == NormalEID && NormalEID == UVEID); } for (const FIndex3i& T : Tris) { FIndex3i NewTri(T.A + VertStart, T.B + VertStart, T.C + VertStart); if (bFlip) { Swap(NewTri.B, NewTri.C); } int32 NewTID = Mesh.AppendTriangle(NewTri, GroupID); Mesh.Attributes()->PrimaryNormals()->SetTriangle(NewTID, NewTri); Mesh.Attributes()->PrimaryUV()->SetTriangle(NewTID, NewTri); } };
115 Если (FlattenMethod == EFlattenCurveMethod::DoNotFlatten)
117   Цикл — for (int32 PathIdx = 0; PathIdx < Paths.Num(); ++PathIdx)
119     Если (Paths[PathIdx].Vertices.Num() < 3)
121       Переходит к следующей итерации — continue;
124     Объявляет — FVector3d Normal, PlanePoint;
125     Вызывает PolygonTriangulation::ComputePolygonPlane<double>(Paths[PathIdx].Vertices, Normal, PlanePoint)
126     Если (bFlipResult)
128       Записывает в Normal значение -Normal
130     Объявляет — TArray<FIndex3i> Tris;
131     Вызывает PolygonTriangulation::TriangulateSimplePolygon<double>(Paths[PathIdx].Vertices, Tris, false)
132     Вызывает AppendTriangles(*ResultMesh, Paths[PathIdx].Vertices, Tris, PathIdx, PlanePoint, Normal, bFlipResult)
135   Вызывает ApplyThickness(UseUVScaleFactor)
136   Завершает вызов без значения
139 Объявляет — FVector3d SharedFrameOrigin = InputBounds.Center();
140 Объявляет — FVector3d SharedFrameNormal = FVector::UnitZ();
141 Если (FlattenMethod == EFlattenCurveMethod::AlongX)
143   Записывает в SharedFrameNormal значение FVector::UnitX()
145 Иначе
145   Если (FlattenMethod == EFlattenCurveMethod::AlongY)
147     Записывает в SharedFrameNormal значение FVector::UnitY()
149   Иначе
149     Если (FlattenMethod == EFlattenCurveMethod::ToBestFitPlane && CombineMethod != ECombineCurvesMethod::LeaveSeparate)
153       Объявляет — FVector3d PlanePoint;
154       Объявляет — FVector3d AccumulatedNormal;
155       Вызывает PolygonTriangulation::ComputePolygonPlane<double>(Paths[0].Vertices, AccumulatedNormal, PlanePoint)
156       Цикл — for (int32 PathIdx = 1; PathIdx < Paths.Num(); ++PathIdx)
158         Объявляет — FVector3d PolygonNormal;
159         Вызывает PolygonTriangulation::ComputePolygonPlane<double>(Paths[PathIdx].Vertices, PolygonNormal, PlanePoint)
160         Если (PolygonNormal.Dot(AccumulatedNormal) < 0)
162           Записывает в PolygonNormal значение -PolygonNormal
164         Обновляет AccumulatedNormal операцией += с PolygonNormal
166       Записывает в SharedFrameNormal значение Normalized(AccumulatedNormal)
169 Объявляет — auto ConvertOffsetOpenEndType = [](EOpenCurveEndShapes OpenEnd) -> EPolygonOffsetEndType { switch (OpenEnd) { case EOpenCurveEndShapes::Square: return EPolygonOffsetEndType::Square; case EOpenCurveEndShapes::Round: return EPolygonOffsetEndType::Round; case EOpenCurveEndShapes::Butt: return EPolygonOffsetEndType::Butt; } checkNoEntry(); return EPolygonOffsetEndType::Square; };
184 Объявляет — auto ConvertOffsetJoinType = [](EOffsetJoinMethod OffsetJoin) -> EPolygonOffsetJoinType { switch (OffsetJoin) { case EOffsetJoinMethod::Square: return EPolygonOffsetJoinType::Square; case EOffsetJoinMethod::Miter: return EPolygonOffsetJoinType::Miter; case EOffsetJoinMethod::Round: return EPolygonOffsetJoinType::Round; } checkNoEntry(); return EPolygonOffsetJoinType::Square; };
199 Объявляет — auto ProcessPaths = [&/*TODO FIX*/](FVector3d Normal, FVector3d PlanePoint, TArrayView<const FCurvePath> ToProcess, int32 GroupID) -> int32 { if (bFlipResult) { Normal = -Normal; } TArray<UE::Geometry::FGeneralPolygon2d> PolygonsGroup[2]; // Second group for Intersect/Difference/ExclusiveOr const bool bNeedsSecondGroup = CombineMethod == ECombineCurvesMethod::Intersect || CombineMethod == ECombineCurvesMethod::Difference || CombineMethod == ECombineCurvesMethod::ExclusiveOr; auto GetPolygonsGroup = [&PolygonsGroup, bNeedsSecondGroup](int32 CurveIdx) ->TArray<UE::Geometry::FGeneralPolygon2d>& { return bNeedsSecondGroup && CurveIdx > 0 ? PolygonsGroup[1] : PolygonsGroup[0]; }; // Array of projected points (to be reused) TArray<FVector2D> Projected; const FFrame3d Frame(PlanePoint, Normal); FVector3d FrameX = Frame.GetAxis(0); FVector3d FrameY = Frame.GetAxis(1); FVector3d FrameZ = Frame.GetAxis(2); auto SetProjected = [Frame, &Projected](const FCurvePath& CurvePath) -> void { Projected.Reset(CurvePath.Vertices.Num()); for (const FVector& Pt : CurvePath.Vertices) { Projected.Add(Frame.ToPlaneUV(Pt)); } }; // Array of general polygons (to be reused); TArray<UE::Geometry::FGeneralPolygon2d> PolygonsToAdd; // If open paths are to be offset, use this to convert them to polygons bool bHasProcessedOpenCurves = EOffsetOpenCurvesMethod::Offset == OffsetOpenMethod; // Note: If curve offset is 0, the open curves do not contribute polygons to the output if (bHasProcessedOpenCurves && CurveOffset != 0.0) { for (int32 CurveIdx = 0; CurveIdx < ToProcess.Num(); ++CurveIdx) { const FCurvePath& CurvePath = ToProcess[CurveIdx]; if (!CurvePath.bClosed) { SetProjected(CurvePath); UE::Geometry::FOffsetPolygon2d OffsetPolygon; OffsetPolygon.Polygons.Add(Projected); OffsetPolygon.Offset = CurveOffset; OffsetPolygon.MiterLimit = MiterLimit; OffsetPolygon.JoinType = ConvertOffsetJoinType(OffsetJoinMethod); OffsetPolygon.EndType = ConvertOffsetOpenEndType(OpenEndShape); if (OffsetPolygon.ComputeResult()) { GetPolygonsGroup(CurveIdx).Append(OffsetPolygon.Result); } } } } // Closed-path handling for (int32 CurveIdx = 0; CurveIdx < ToProcess.Num(); ++CurveIdx) { const FCurvePath& CurvePath = ToProcess[CurveIdx]; if (bHasProcessedOpenCurves && !CurvePath.bClosed) { continue; } checkSlow(CurvePath.bClosed || OffsetOpenMethod == EOffsetOpenCurvesMethod::TreatAsClosed); SetProjected(CurvePath); UE::Geometry::FGeneralPolygon2d PolyToProcess(Projected); TArrayView<const FGeneralPolygon2d> InitialPolygons(&PolyToProcess, 1); // Always pre-process with a union to make orientation consistent PolygonsToAdd.Reset(); PolygonsUnion(InitialPolygons, PolygonsToAdd, true); if (OffsetClosedMethod != EOffsetClosedCurvesMethod::DoNotOffset) { PolygonsOffset( CurveOffset, PolygonsToAdd, PolygonsToAdd, true, MiterLimit, ConvertOffsetJoinType(OffsetJoinMethod), OffsetClosedMethod == EOffsetClosedCurvesMethod::OffsetOuterSide ? EPolygonOffsetEndType::Polygon : EPolygonOffsetEndType::Joined); } GetPolygonsGroup(CurveIdx).Append(PolygonsToAdd); } if (CombineMethod == ECombineCurvesMethod::Union) { checkSlow(!bNeedsSecondGroup); PolygonsUnion(PolygonsGroup[0], PolygonsGroup[0], true); } else if (CombineMethod == ECombineCurvesMethod::Intersect) { PolygonsIntersection(PolygonsGroup[0], PolygonsGroup[1], PolygonsGroup[0]); } else if (CombineMethod == ECombineCurvesMethod::Difference) { PolygonsDifference(PolygonsGroup[0], PolygonsGroup[1], PolygonsGroup[0]); } else if (CombineMethod == ECombineCurvesMethod::ExclusiveOr) { PolygonsExclusiveOr(PolygonsGroup[0], PolygonsGroup[1], PolygonsGroup[0]); } // Triangulate and append each polygon separately for (int32 PolyIdx = 0; PolyIdx < PolygonsGroup[0].Num(); ++PolyIdx) { UE::Geometry::FDelaunay2 Delaunay; Delaunay.bAutomaticallyFixEdgesToDuplicateVertices = true; TArray<FIndex3i> Triangles; TArray<FVector2d> Vertices; TArray<FVector3d> Vertices3d; Delaunay.Triangulate(PolygonsGroup[0][PolyIdx], &Triangles, &Vertices, true); Vertices3d.SetNum(Vertices.Num()); for (int32 VIdx = 0; VIdx < Vertices.Num(); ++VIdx) { Vertices3d[VIdx] = Frame.FromPlaneUV(Vertices[VIdx]); } AppendTriangles(*ResultMesh, Vertices3d, Triangles, GroupID++, PlanePoint, Normal, true); } return GroupID; };
322 Если (CombineMethod == ECombineCurvesMethod::LeaveSeparate)
324   Объявляет — int32 GroupIdx = 1;
325   Цикл — for (int32 CurveIdx = 0; CurveIdx < Paths.Num(); ++CurveIdx)
327     Объявляет — FVector3d PlanePoint;
328     Объявляет — FVector3d Normal;
329     Вызывает PolygonTriangulation::ComputePolygonPlane<double>(Paths[CurveIdx].Vertices, Normal, PlanePoint)
330     Объявляет — FVector3d ProjectedFrameOrigin = FVector3d::PointPlaneProject(SharedFrameOrigin, FPlane(PlanePoint, Normal));
331     Записывает в GroupIdx значение ProcessPaths(Normal, ProjectedFrameOrigin, TArrayView<const FCurvePath>(&Paths[CurveIdx], 1), GroupIdx)
334 Иначе
336   Вызывает ProcessPaths(SharedFrameNormal, SharedFrameOrigin, Paths, 1)
339 Вызывает ApplyThickness(UseUVScaleFactor)
341 Если (Progress && Progress->Cancelled())
343   Завершает вызов без значения
```

<a id="sym-675855"></a>

## FTriangulateCurvesOp::CalculateResult::__anonc0f5e7730102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CurveOps/TriangulateCurvesOp.cpp, строка 80 · function

```
void FTriangulateCurvesOp::CalculateResult::__anonc0f5e7730102(FDynamicMesh3& Mesh, const TArray<FVector3d>& Vertices, const TArray<FIndex3i>& Tris, int32 GroupID, FVector3d PlaneOrigin, FVector3d Normal, bool bFlip)
```

Лямбда AST · строки 80–112

```
79 Захват лямбды — [this, UseUVScaleFactor]
81 Если (Tris.IsEmpty())
83   Завершает вызов без значения
86 Объявляет — FFrame3d ProjectionFrame(ResultTransform.GetTranslation(), Normal);
87 Объявляет — FVector3f LocalNormal = (FVector3f)ResultTransform.InverseTransformNormal(Normal);
89 Вызывает checkSlow(Mesh.IsCompact())
90 Объявляет — int32 VertStart = Mesh.MaxVertexID();
91 Объявляет — int32 TriStart = Mesh.MaxTriangleID();
92 Перебор — for (const FVector3d V : Vertices)
94   Объявляет — int32 VID = Mesh.AppendVertex(ResultTransform.InverseTransformPosition(V));
95   Вызывает Mesh.SetVertexNormal(VID, LocalNormal)
96   Объявляет — int32 NormalEID = Mesh.Attributes()->PrimaryNormals()->AppendElement(LocalNormal);
97   Объявляет — int32 UVEID = Mesh.Attributes()->PrimaryUV()->AppendElement(FVector2f(ProjectionFrame.ToPlaneUV(V) * UseUVScaleFactor));
99   Вызывает checkSlow(VID == NormalEID && NormalEID == UVEID)
101 Перебор — for (const FIndex3i& T : Tris)
103   Объявляет — FIndex3i NewTri(T.A + VertStart, T.B + VertStart, T.C + VertStart);
104   Если (bFlip)
106     Вызывает Swap(NewTri.B, NewTri.C)
108   Объявляет — int32 NewTID = Mesh.AppendTriangle(NewTri, GroupID);
109   Вызывает Mesh.Attributes()->PrimaryNormals()->SetTriangle(NewTID, NewTri)
110   Вызывает Mesh.Attributes()->PrimaryUV()->SetTriangle(NewTID, NewTri)
```

<a id="sym-675856"></a>

## FTriangulateCurvesOp::CalculateResult::__anonc0f5e7730202

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CurveOps/TriangulateCurvesOp.cpp, строка 170 · function

```
EPolygonOffsetEndType FTriangulateCurvesOp::CalculateResult::__anonc0f5e7730202(EOpenCurveEndShapes OpenEnd)
```

Лямбда AST · строки 170–182

```
169 Захват лямбды — []
171 Выбор ветви — switch (OpenEnd)
173   Ветка EOpenCurveEndShapes::Square
174     Возвращает EPolygonOffsetEndType::Square
175   Ветка EOpenCurveEndShapes::Round
176     Возвращает EPolygonOffsetEndType::Round
177   Ветка EOpenCurveEndShapes::Butt
178     Возвращает EPolygonOffsetEndType::Butt
180 Вызывает checkNoEntry()
181 Возвращает EPolygonOffsetEndType::Square
```

<a id="sym-675857"></a>

## FTriangulateCurvesOp::CalculateResult::__anonc0f5e7730302

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CurveOps/TriangulateCurvesOp.cpp, строка 185 · function

```
EPolygonOffsetJoinType FTriangulateCurvesOp::CalculateResult::__anonc0f5e7730302(EOffsetJoinMethod OffsetJoin)
```

Лямбда AST · строки 185–197

```
184 Захват лямбды — []
186 Выбор ветви — switch (OffsetJoin)
188   Ветка EOffsetJoinMethod::Square
189     Возвращает EPolygonOffsetJoinType::Square
190   Ветка EOffsetJoinMethod::Miter
191     Возвращает EPolygonOffsetJoinType::Miter
192   Ветка EOffsetJoinMethod::Round
193     Возвращает EPolygonOffsetJoinType::Round
195 Вызывает checkNoEntry()
196 Возвращает EPolygonOffsetJoinType::Square
```

<a id="sym-675858"></a>

## FTriangulateCurvesOp::CalculateResult::__anonc0f5e7730402

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CurveOps/TriangulateCurvesOp.cpp, строка 200 · function

```
int32 FTriangulateCurvesOp::CalculateResult::__anonc0f5e7730402(FVector3d Normal, FVector3d PlanePoint, TArrayView<const FCurvePath> ToProcess, int32 GroupID)
```

Лямбда AST · строки 200–320

```
199 Захват лямбды — [&/*TODO FIX*/]
201 Если (bFlipResult)
203   Записывает в Normal значение -Normal
206 Объявляет — TArray<UE::Geometry::FGeneralPolygon2d> PolygonsGroup[2];
207 Объявляет — const bool bNeedsSecondGroup = CombineMethod == ECombineCurvesMethod::Intersect || CombineMethod == ECombineCurvesMethod::Difference || CombineMethod == ECombineCurvesMethod::ExclusiveOr;
208 Объявляет — auto GetPolygonsGroup = [&PolygonsGroup, bNeedsSecondGroup](int32 CurveIdx) ->TArray<UE::Geometry::FGeneralPolygon2d>& { return bNeedsSecondGroup && CurveIdx > 0 ? PolygonsGroup[1] : PolygonsGroup[0]; };
214 Объявляет — TArray<FVector2D> Projected;
215 Объявляет — const FFrame3d Frame(PlanePoint, Normal);
216 Объявляет — FVector3d FrameX = Frame.GetAxis(0);
217 Объявляет — FVector3d FrameY = Frame.GetAxis(1);
218 Объявляет — FVector3d FrameZ = Frame.GetAxis(2);
219 Объявляет — auto SetProjected = [Frame, &Projected](const FCurvePath& CurvePath) -> void { Projected.Reset(CurvePath.Vertices.Num()); for (const FVector& Pt : CurvePath.Vertices) { Projected.Add(Frame.ToPlaneUV(Pt)); } };
228 Объявляет — TArray<UE::Geometry::FGeneralPolygon2d> PolygonsToAdd;
231 Объявляет — bool bHasProcessedOpenCurves = EOffsetOpenCurvesMethod::Offset == OffsetOpenMethod;
233 Если (bHasProcessedOpenCurves && CurveOffset != 0.0)
235   Цикл — for (int32 CurveIdx = 0; CurveIdx < ToProcess.Num(); ++CurveIdx)
237     Объявляет — const FCurvePath& CurvePath = ToProcess[CurveIdx];
238     Если (!CurvePath.bClosed)
240       Вызывает SetProjected(CurvePath)
241       Объявляет — UE::Geometry::FOffsetPolygon2d OffsetPolygon;
242       Вызывает OffsetPolygon.Polygons.Add(Projected)
243       Записывает в OffsetPolygon.Offset значение CurveOffset
244       Записывает в OffsetPolygon.MiterLimit значение MiterLimit
245       Записывает в OffsetPolygon.JoinType значение ConvertOffsetJoinType(OffsetJoinMethod)
246       Записывает в OffsetPolygon.EndType значение ConvertOffsetOpenEndType(OpenEndShape)
247       Если (OffsetPolygon.ComputeResult())
249         Вызывает GetPolygonsGroup(CurveIdx).Append(OffsetPolygon.Result)
256 Цикл — for (int32 CurveIdx = 0; CurveIdx < ToProcess.Num(); ++CurveIdx)
258   Объявляет — const FCurvePath& CurvePath = ToProcess[CurveIdx];
259   Если (bHasProcessedOpenCurves && !CurvePath.bClosed)
261     Переходит к следующей итерации — continue;
263   Вызывает checkSlow(CurvePath.bClosed || OffsetOpenMethod == EOffsetOpenCurvesMethod::TreatAsClosed)
265   Вызывает SetProjected(CurvePath)
266   Объявляет — UE::Geometry::FGeneralPolygon2d PolyToProcess(Projected);
267   Объявляет — TArrayView<const FGeneralPolygon2d> InitialPolygons(&PolyToProcess, 1);
269   Вызывает PolygonsToAdd.Reset()
270   Вызывает PolygonsUnion(InitialPolygons, PolygonsToAdd, true)
271   Если (OffsetClosedMethod != EOffsetClosedCurvesMethod::DoNotOffset)
273     Вызывает PolygonsOffset( CurveOffset, PolygonsToAdd, PolygonsToAdd, true, MiterLimit, ConvertOffsetJoinType(OffsetJoinMethod), OffsetClosedMethod == EOffsetClosedCurvesMethod::OffsetOuterSide ? EPolygonOffsetEndType::Polygon : EPolygonOffsetEndType::Joined)
281   Вызывает GetPolygonsGroup(CurveIdx).Append(PolygonsToAdd)
284 Если (CombineMethod == ECombineCurvesMethod::Union)
286   Вызывает checkSlow(!bNeedsSecondGroup)
287   Вызывает PolygonsUnion(PolygonsGroup[0], PolygonsGroup[0], true)
289 Иначе
289   Если (CombineMethod == ECombineCurvesMethod::Intersect)
291     Вызывает PolygonsIntersection(PolygonsGroup[0], PolygonsGroup[1], PolygonsGroup[0])
293   Иначе
293     Если (CombineMethod == ECombineCurvesMethod::Difference)
295       Вызывает PolygonsDifference(PolygonsGroup[0], PolygonsGroup[1], PolygonsGroup[0])
297     Иначе
297       Если (CombineMethod == ECombineCurvesMethod::ExclusiveOr)
299         Вызывает PolygonsExclusiveOr(PolygonsGroup[0], PolygonsGroup[1], PolygonsGroup[0])
303 Цикл — for (int32 PolyIdx = 0; PolyIdx < PolygonsGroup[0].Num(); ++PolyIdx)
305   Объявляет — UE::Geometry::FDelaunay2 Delaunay;
306   Записывает в Delaunay.bAutomaticallyFixEdgesToDuplicateVertices значение true
307   Объявляет — TArray<FIndex3i> Triangles;
308   Объявляет — TArray<FVector2d> Vertices;
309   Объявляет — TArray<FVector3d> Vertices3d;
310   Вызывает Delaunay.Triangulate(PolygonsGroup[0][PolyIdx], &Triangles, &Vertices, true)
311   Вызывает Vertices3d.SetNum(Vertices.Num())
312   Цикл — for (int32 VIdx = 0; VIdx < Vertices.Num(); ++VIdx)
314     Записывает в Vertices3d[VIdx] значение Frame.FromPlaneUV(Vertices[VIdx])
316   Вызывает AppendTriangles(*ResultMesh, Vertices3d, Triangles, GroupID++, PlanePoint, Normal, true)
319 Возвращает GroupID
```

<a id="sym-675859"></a>

## FTriangulateCurvesOp::CalculateResult::__anonc0f5e7730402::__anonc0f5e7730502

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CurveOps/TriangulateCurvesOp.cpp, строка 209 · function

```
TArray<UE::Geometry::FGeneralPolygon2d> & FTriangulateCurvesOp::CalculateResult::__anonc0f5e7730402::__anonc0f5e7730502(int32 CurveIdx)
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [&PolygonsGroup, bNeedsSecondGroup]
210 Возвращает bNeedsSecondGroup && CurveIdx > 0 ? PolygonsGroup[1] : PolygonsGroup[0]
```

<a id="sym-675860"></a>

## FTriangulateCurvesOp::CalculateResult::__anonc0f5e7730402::__anonc0f5e7730602

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CurveOps/TriangulateCurvesOp.cpp, строка 220 · function

```
void FTriangulateCurvesOp::CalculateResult::__anonc0f5e7730402::__anonc0f5e7730602(const FCurvePath& CurvePath)
```

Лямбда AST · строки 220–226

```
219 Захват лямбды — [Frame, &Projected]
221 Вызывает Projected.Reset(CurvePath.Vertices.Num())
222 Перебор — for (const FVector& Pt : CurvePath.Vertices)
224   Вызывает Projected.Add(Frame.ToPlaneUV(Pt))
```

<a id="sym-675861"></a>

## FTriangulateCurvesOp::ApplyThickness

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CurveOps/TriangulateCurvesOp.cpp, строка 347 · function

```
void FTriangulateCurvesOp::ApplyThickness(double UseUVScaleFactor)
```

AST · строки 347–356

```
349 Если (Thickness > 0)
351   Объявляет — FExtrudeMesh ExtrudeMesh(ResultMesh.Get());
352   Записывает в ExtrudeMesh.DefaultExtrudeDistance значение Thickness
353   Записывает в ExtrudeMesh.UVScaleFactor значение UseUVScaleFactor
354   Вызывает ExtrudeMesh.Apply()
```

<a id="sym-675862"></a>

## FEdgeLoopInsertionOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CuttingOps/EdgeLoopInsertionOp.cpp, строка 9 · function

```
void FEdgeLoopInsertionOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 9–12

```
11 Записывает в ResultTransform значение Transform
```

<a id="sym-675863"></a>

## FEdgeLoopInsertionOp::GetLoopEdgeLocations

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CuttingOps/EdgeLoopInsertionOp.cpp, строка 14 · function

```
void FEdgeLoopInsertionOp::GetLoopEdgeLocations(TArray<TPair<FVector3d,FVector3d>> & EndPointPairsOut) const
```

AST · строки 14–23

```
16 Вызывает EndPointPairsOut.Reset()
17 Перебор — for (int32 Eid : LoopEids)
19   Объявляет — TPair<FVector3d, FVector3d> Endpoints;
20   Вызывает ResultMesh->GetEdgeV(Eid, Endpoints.Key, Endpoints.Value)
21   Вызывает EndPointPairsOut.Add(MoveTemp(Endpoints))
```

<a id="sym-675864"></a>

## FEdgeLoopInsertionOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CuttingOps/EdgeLoopInsertionOp.cpp, строка 25 · function

```
void FEdgeLoopInsertionOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 25–66

```
27 Записывает в bSucceeded значение false
29 Если (Progress && Progress->Cancelled())
31   Завершает вызов без значения
34 Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, true)
35 Записывает в ResultTopology значение MakeShared<FGroupTopology, ESPMode::ThreadSafe>()
36 Записывает в *ResultTopology значение *OriginalTopology
37 Вызывает ResultTopology->RetargetOnClonedMesh(ResultMesh.Get())
38 Записывает в ChangedTids значение MakeShared<TSet<int32>, ESPMode::ThreadSafe>()
39 Вызывает LoopEids.Reset()
40 Вызывает ProblemGroupEdgeIDs.Reset()
42 Если (Progress && Progress->Cancelled())
44   Завершает вызов без значения
47 Если (InputLengths.Num() > 0)
49   Объявляет — FGroupEdgeInserter::FEdgeLoopInsertionParams Params;
50   Записывает в Params.Mesh значение ResultMesh.Get()
51   Записывает в Params.Topology значение ResultTopology.Get()
52   Записывает в Params.GroupEdgeID значение GroupEdgeID
53   Записывает в Params.Mode значение Mode
54   Записывает в Params.SortedInputLengths значение &InputLengths
55   Записывает в Params.bInputsAreProportions значение bInputsAreProportions
56   Записывает в Params.StartCornerID значение StartCornerID
57   Записывает в Params.VertexTolerance значение VertexTolerance
59   Объявляет — FGroupEdgeInserter Inserter;
60   Объявляет — FGroupEdgeInserter::FOptionalOutputParams OptionalOut;
61   Записывает в OptionalOut.NewEidsOut значение &LoopEids
62   Записывает в OptionalOut.ChangedTidsOut значение ChangedTids.Get()
63   Записывает в OptionalOut.ProblemGroupEdgeIDsOut значение &ProblemGroupEdgeIDs
64   Записывает в bSucceeded значение Inserter.InsertEdgeLoops(Params, OptionalOut, Progress)
```

<a id="sym-675865"></a>

## FGroupEdgeInsertionOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CuttingOps/GroupEdgeInsertionOp.cpp, строка 10 · function

```
void FGroupEdgeInsertionOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в ResultTransform значение Transform
```

<a id="sym-675866"></a>

## FGroupEdgeInsertionOp::GetEdgeLocations

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CuttingOps/GroupEdgeInsertionOp.cpp, строка 15 · function

```
void FGroupEdgeInsertionOp::GetEdgeLocations(TArray<TPair<FVector3d,FVector3d>> & EndPointPairsOut) const
```

AST · строки 15–24

```
17 Вызывает EndPointPairsOut.Reset()
18 Перебор — for (int32 Eid : Eids)
20   Объявляет — TPair<FVector3d, FVector3d> Endpoints;
21   Вызывает ResultMesh->GetEdgeV(Eid, Endpoints.Key, Endpoints.Value)
22   Вызывает EndPointPairsOut.Add(MoveTemp(Endpoints))
```

<a id="sym-675867"></a>

## FGroupEdgeInsertionOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CuttingOps/GroupEdgeInsertionOp.cpp, строка 26 · function

```
void FGroupEdgeInsertionOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 26–62

```
28 Записывает в bSucceeded значение false
30 Если (Progress && Progress->Cancelled())
32   Завершает вызов без значения
35 Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, true)
36 Записывает в ResultTopology значение MakeShared<FGroupTopology, ESPMode::ThreadSafe>()
37 Записывает в *ResultTopology значение *OriginalTopology
38 Вызывает ResultTopology->RetargetOnClonedMesh(ResultMesh.Get())
39 Записывает в ChangedTids значение MakeShared<TSet<int32>, ESPMode::ThreadSafe>()
41 Если (bShowingBaseMesh || (Progress && Progress->Cancelled()))
43   Завершает вызов без значения
46 Объявляет — FGroupEdgeInserter Inserter;
47 Объявляет — FGroupEdgeInserter::FGroupEdgeInsertionParams Params;
48 Записывает в Params.Mesh значение ResultMesh.Get()
49 Записывает в Params.Topology значение ResultTopology.Get()
50 Записывает в Params.Mode значение Mode
51 Записывает в Params.VertexTolerance значение VertexTolerance
52 Записывает в Params.StartPoint значение StartPoint
53 Записывает в Params.EndPoint значение EndPoint
54 Записывает в Params.GroupID значение CommonGroupID
55 Записывает в Params.GroupBoundaryIndex значение CommonBoundaryIndex
57 Объявляет — FGroupEdgeInserter::FOptionalOutputParams OptionalOut;
58 Записывает в OptionalOut.NewEidsOut значение &Eids
59 Записывает в OptionalOut.ChangedTidsOut значение ChangedTids.Get()
61 Записывает в bSucceeded значение Inserter.InsertGroupEdge(Params, OptionalOut, Progress)
```

<a id="sym-675868"></a>

## FPlaneCutOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CuttingOps/PlaneCutOp.cpp, строка 15 · function

```
void FPlaneCutOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в ResultTransform значение Transform
```

<a id="sym-675869"></a>

## FPlaneCutOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/CuttingOps/PlaneCutOp.cpp, строка 20 · function

```
void FPlaneCutOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 20–105

```
22 Если (Progress && Progress->Cancelled())
24   Завершает вызов без значения
26 Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, true)
28 Записывает в CutPlaneLocalThickness значение FMath::Abs(CutPlaneLocalThickness)
30 Объявляет — FMeshPlaneCut Cut(ResultMesh.Get(), LocalPlaneOrigin, LocalPlaneNormal);
32 Если (Progress && Progress->Cancelled())
34   Завершает вызов без значения
36 Записывает в Cut.UVScaleFactor значение UVScaleFactor
37 Записывает в Cut.bSimplifyAlongNewEdges значение bSimplifyAlongNewEdges
40 Если (Progress && Progress->Cancelled())
42   Завершает вызов без значения
44 Если (bKeepBothHalves)
46   Объявляет — int MaxSubObjectID = -1;
47   Объявляет — TDynamicMeshScalarTriangleAttribute<int>* SubObjectAttrib = static_cast<TDynamicMeshScalarTriangleAttribute<int>*>(ResultMesh->Attributes()->GetAttachedAttribute(ObjectIndexAttribute));
48   Перебор — for (int TID : ResultMesh->TriangleIndicesItr())
50     Записывает в MaxSubObjectID значение FMath::Max(MaxSubObjectID, SubObjectAttrib->GetValue(TID))
52   Если (CutPlaneLocalThickness <= Cut.PlaneTolerance)
54     Вызывает Cut.CutWithoutDelete(true, 0, SubObjectAttrib, MaxSubObjectID+1)
56   Иначе
58     Обновляет Cut.PlaneOrigin операцией -= с Cut.PlaneNormal * CutPlaneLocalThickness
59     Вызывает Cut.CutWithoutDelete(true, 0, SubObjectAttrib, MaxSubObjectID + 1, true, false)
61     Объявляет — int SecondCutMaxID = MaxSubObjectID;
62     Перебор — for (int TID : ResultMesh->TriangleIndicesItr())
64       Записывает в SecondCutMaxID значение FMath::Max(SecondCutMaxID, SubObjectAttrib->GetValue(TID))
66     Обновляет Cut.PlaneOrigin операцией += с Cut.PlaneNormal * (2.0 * CutPlaneLocalThickness)
67     Вызывает Cut.CutWithoutDelete(true, 0, SubObjectAttrib, SecondCutMaxID + 1, false, true)
69     Перебор — for (int TID : ResultMesh->TriangleIndicesItr())
71       Объявляет — int SubObjectID = SubObjectAttrib->GetValue(TID);
72       Если (SubObjectID > MaxSubObjectID && SubObjectID <= SecondCutMaxID)
74         Вызывает ResultMesh->RemoveTriangle(TID)
81 Иначе
83   Вызывает Cut.Cut()
87 Если (Progress && Progress->Cancelled())
89   Завершает вызов без значения
91 Если (bFillCutHole)
93   Вызывает Cut.HoleFill(ConstrainedDelaunayTriangulate<double>, bFillSpans)
96 Если (Progress && Progress->Cancelled())
98   Завершает вызов без значения
100 Если (bFillCutHole && bKeepBothHalves)
102   Объявляет — TDynamicMeshScalarTriangleAttribute<int>* SubObjectAttrib = static_cast<TDynamicMeshScalarTriangleAttribute<int>*>(ResultMesh->Attributes()->GetAttachedAttribute(ObjectIndexAttribute));
103   Вызывает Cut.TransferTriangleLabelsToHoleFillTriangles(SubObjectAttrib)
```

<a id="sym-675870"></a>

## ExtrudeOpLocals::UpdateSelectionGroups

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/DeformationOps/ExtrudeOp.cpp, строка 22 · function

```
void ExtrudeOpLocals::UpdateSelectionGroups(FDynamicMesh3 & Mesh,const TArray<int32> TriangleSelectionIn,TArray<int32> & SelectionGidsOut)
```

AST · строки 22–45

```
24 Если (Mesh.HasTriangleGroups())
26   Объявляет — TMap<int32, int32> GroupMap;
27   Перебор — for (int32 Tid : TriangleSelectionIn)
29     Объявляет — int32 Gid = Mesh.GetTriangleGroup(Tid);
30     Объявляет — int32* NewGidPointer = GroupMap.Find(Gid);
31     Если (NewGidPointer)
33       Вызывает Mesh.SetTriangleGroup(Tid, *NewGidPointer)
35     Иначе
37       Объявляет — int32 NewGid = Mesh.AllocateTriangleGroup();
38       Вызывает Mesh.SetTriangleGroup(Tid, NewGid)
39       Вызывает GroupMap.Add(Gid, NewGid)
41       Вызывает SelectionGidsOut.Add(NewGid)
```

<a id="sym-675871"></a>

## FExtrudeOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/DeformationOps/ExtrudeOp.cpp, строка 48 · function

```
void FExtrudeOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 48–67

```
50 Если (FMath::Abs(ExtrudeDistance) < KINDA_SMALL_NUMBER || (Progress && Progress->Cancelled()))
53   Завершает вызов без значения
57 Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, true)
59 Если (ExtrudeMode == EExtrudeMode::Boolean)
61   Вызывает BooleanExtrude(Progress)
63 Иначе
65   Вызывает MoveAndStitchExtrude(Progress)
```

<a id="sym-675872"></a>

## FExtrudeOp::BooleanExtrude

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/DeformationOps/ExtrudeOp.cpp, строка 69 · function

```
bool FExtrudeOp::BooleanExtrude(FProgressCancel * Progress)
```

AST · строки 69–210

```
71 Объявляет — using namespace ExtrudeOpLocals;
73 Если (Progress && Progress->Cancelled())
75   Возвращает false
78 Объявляет — TArray<int32> SelectionGids;
79 Вызывает UpdateSelectionGroups(*ResultMesh, TriangleSelection, SelectionGids)
82 Объявляет — TUniquePtr<FDynamicSubmesh3> Submesh = MakeUnique<FDynamicSubmesh3>(ResultMesh.Get(), TriangleSelection);
84 Вызывает Submesh->MapGroupsToSubmesh(SelectionGids)
86 Если (Progress && Progress->Cancelled())
88   Возвращает false
92 Объявляет — FOffsetMeshRegion Extruder(&Submesh->GetSubmesh());
94 Вызывает Extruder.Triangles.Reserve(TriangleSelection.Num())
95 Перебор — for (int32 Tid : Submesh->GetSubmesh().TriangleIndicesItr())
97   Вызывает Extruder.Triangles.Add(Tid)
101 Записывает в Extruder.LoopEdgesShouldHaveSameGroup значение [&Submesh, this](int32 Eid1, int32 Eid2) { // Unfortunately, we can't just use Submesh->MapEdgeToBaseMesh() for the eids here because
		// that does the mapping via the vertices, and as the extruder extrudes separate full
		// regions, it ends up splitting bowties, which breaks that correspondence. 
		// However, the triangles of the next regions to be extruded don't change, so we can get // the corresponding edges via tid and edge sub index (in the triangle edge triplet). const FDynamicMesh3& ExtrusionMesh = Submesh->GetSubmesh(); int32 Tid1 = ExtrusionMesh.GetEdgeT(Eid1).A; int32 SubIdx1 = IndexUtil::FindTriIndex(Eid1, ExtrusionMesh.GetTriEdges(Tid1)); int32 EidToUse1 = ResultMesh->GetTriEdge(Submesh->MapTriangleToBaseMesh(Tid1), SubIdx1); int32 Tid2 = ExtrusionMesh.GetEdgeT(Eid2).A; int32 SubIdx2 = IndexUtil::FindTriIndex(Eid2, ExtrusionMesh.GetTriEdges(Tid2)); int32 EidToUse2 = ResultMesh->GetTriEdge(Submesh->MapTriangleToBaseMesh(Tid2), SubIdx2); return FOffsetMeshRegion::EdgesSeparateSameGroupsAndAreColinearAtBorder( ResultMesh.Get(), EidToUse1, EidToUse2, bUseColinearityForSettingBorderGroups); }
121 Записывает в Extruder.UVScaleFactor значение UVScaleFactor
122 Если (DirectionMode == EDirectionMode::SingleDirection)
124   Записывает в Extruder.OffsetPositionFunc значение [this](const FVector3d& Pos, const FVector3d& VertexVector, int32 VertexID) { return Pos + ExtrudeDistance * MeshSpaceExtrudeDirection; }
129 Иначе
131   Записывает в Extruder.OffsetPositionFunc значение [this](const FVector3d& Pos, const FVector3d& VertexVector, int32 VertexID) { return Pos + ExtrudeDistance * VertexVector; }
136 Записывает в Extruder.ExtrusionVectorType значение DirectionMode == EDirectionMode::VertexNormals ? FOffsetMeshRegion::EVertexExtrusionVectorType::VertexNormal : DirectionMode == EDirectionMode::SelectedTriangleNormals ? FOffsetMeshRegion::EVertexExtrusionVectorType::SelectionTriNormalsAngleWeightedAverage : DirectionMode == EDirectionMode::SelectedTriangleNormalsEven ? FOffsetMeshRegion::EVertexExtrusionVectorType::SelectionTriNormalsAngleWeightedAdjusted : FOffsetMeshRegion::EVertexExtrusionVectorType::Zero
142 Записывает в Extruder.MaxScaleForAdjustingTriNormalsOffset значение MaxScaleForAdjustingTriNormalsOffset
144 Записывает в Extruder.bIsPositiveOffset значение (ExtrudeDistance > 0)
145 Записывает в Extruder.bOffsetFullComponentsAsSolids значение true
146 Вызывает Extruder.Apply()
148 Вызывает FMeshNormals::QuickComputeVertexNormalsForTriangles(*ResultMesh, Extruder.AllModifiedAndNewTriangles)
150 Если (Progress && Progress->Cancelled())
152   Возвращает false
160 Если (bShellsToSolids)
162   Объявляет — FMeshConnectedComponents SelectionComponents(ResultMesh.Get());
163   Вызывает SelectionComponents.FindTrianglesConnectedToSeeds(TriangleSelection)
165   Объявляет — TSet<int32> TriangleSelectionSet(TriangleSelection);
166   Перебор — for (FMeshConnectedComponents::FComponent& Component : SelectionComponents.Components)
168     Объявляет — bool bWholeComponentIsSelected = true;
169     Перебор — for (int32 Tid : Component.Indices)
171       Если (!TriangleSelectionSet.Contains(Tid))
173         Записывает в bWholeComponentIsSelected значение false
174         Выходит из ближайшего цикла или switch — break;
179     Если (bWholeComponentIsSelected)
181       Перебор — for (int32 Tid : Component.Indices)
183         Вызывает ResultMesh->RemoveTriangle(Tid)
190 Объявляет — FMeshBoolean::EBooleanOp Op = ExtrudeDistance > 0 ? FMeshBoolean::EBooleanOp::Union : FMeshBoolean::EBooleanOp::Difference;
191 Объявляет — FMeshBoolean MeshBoolean(ResultMesh.Get(), FTransformSRT3d::Identity(), &Submesh->GetSubmesh(), FTransformSRT3d::Identity(), ResultMesh.Get(), Op);
192 Записывает в MeshBoolean.bPutResultInInputSpace значение true
193 Записывает в MeshBoolean.bSimplifyAlongNewEdges значение true
194 Записывает в MeshBoolean.bPopulateSecondMeshGroupMap значение true
195 Записывает в MeshBoolean.Progress значение Progress
196 Объявляет — bool bSuccess = MeshBoolean.Compute();
199 Вызывает ExtrudedFaceNewGids.Empty()
200 Перебор — for (int32 Gid : SelectionGids)
202   Объявляет — const int32* NewGid = MeshBoolean.SecondMeshGroupMap.FindTo(Gid);
203   Если (NewGid)
205     Вызывает ExtrudedFaceNewGids.Add(*NewGid)
209 Возвращает bSuccess
```

<a id="sym-675873"></a>

## FExtrudeOp::BooleanExtrude::__anond54b0e0f0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/DeformationOps/ExtrudeOp.cpp, строка 101 · function

```
FExtrudeOp::BooleanExtrude::__anond54b0e0f0102(int32 Eid1, int32 Eid2)
```

Лямбда AST · строки 101–119

```
101 Захват лямбды — [&Submesh, this]
108 Объявляет — const FDynamicMesh3& ExtrusionMesh = Submesh->GetSubmesh();
109 Объявляет — int32 Tid1 = ExtrusionMesh.GetEdgeT(Eid1).A;
110 Объявляет — int32 SubIdx1 = IndexUtil::FindTriIndex(Eid1, ExtrusionMesh.GetTriEdges(Tid1));
111 Объявляет — int32 EidToUse1 = ResultMesh->GetTriEdge(Submesh->MapTriangleToBaseMesh(Tid1), SubIdx1);
113 Объявляет — int32 Tid2 = ExtrusionMesh.GetEdgeT(Eid2).A;
114 Объявляет — int32 SubIdx2 = IndexUtil::FindTriIndex(Eid2, ExtrusionMesh.GetTriEdges(Tid2));
115 Объявляет — int32 EidToUse2 = ResultMesh->GetTriEdge(Submesh->MapTriangleToBaseMesh(Tid2), SubIdx2);
117 Возвращает FOffsetMeshRegion::EdgesSeparateSameGroupsAndAreColinearAtBorder( ResultMesh.Get(), EidToUse1, EidToUse2, bUseColinearityForSettingBorderGroups)
```

<a id="sym-675874"></a>

## FExtrudeOp::BooleanExtrude::__anond54b0e0f0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/DeformationOps/ExtrudeOp.cpp, строка 125 · function

```
FExtrudeOp::BooleanExtrude::__anond54b0e0f0202(const FVector3d& Pos, const FVector3d& VertexVector, int32 VertexID)
```

Лямбда AST · строки 125–127

```
124 Захват лямбды — [this]
126 Возвращает Pos + ExtrudeDistance * MeshSpaceExtrudeDirection
```

<a id="sym-675875"></a>

## FExtrudeOp::BooleanExtrude::__anond54b0e0f0302

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/DeformationOps/ExtrudeOp.cpp, строка 131 · function

```
FExtrudeOp::BooleanExtrude::__anond54b0e0f0302(const FVector3d& Pos, const FVector3d& VertexVector, int32 VertexID)
```

Лямбда AST · строки 131–133

```
131 Захват лямбды — [this]
132 Возвращает Pos + ExtrudeDistance * VertexVector
```

<a id="sym-675876"></a>

## FExtrudeOp::MoveAndStitchExtrude

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/DeformationOps/ExtrudeOp.cpp, строка 212 · function

```
bool FExtrudeOp::MoveAndStitchExtrude(FProgressCancel * Progress)
```

AST · строки 212–270

```
214 Объявляет — using namespace ExtrudeOpLocals;
216 Если (Progress && Progress->Cancelled())
218   Возвращает false
221 Объявляет — TArray<int32> SelectionGids;
222 Вызывает UpdateSelectionGroups(*ResultMesh, TriangleSelection, SelectionGids)
224 Объявляет — FOffsetMeshRegion Extruder(ResultMesh.Get());
225 Записывает в Extruder.UseVersion значение FOffsetMeshRegion::EVersion::Legacy
226 Записывает в Extruder.Triangles значение TriangleSelection
228 Записывает в Extruder.LoopEdgesShouldHaveSameGroup значение [this](int32 Eid1, int32 Eid2) { return FOffsetMeshRegion::EdgesSeparateSameGroupsAndAreColinearAtBorder( ResultMesh.Get(), Eid1, Eid2, bUseColinearityForSettingBorderGroups); }
233 Записывает в Extruder.UVScaleFactor значение UVScaleFactor
234 Если (DirectionMode == EDirectionMode::SingleDirection)
236   Записывает в Extruder.OffsetPositionFunc значение [this](const FVector3d& Pos, const FVector3d& VertexVector, int32 VertexID) { return Pos + ExtrudeDistance * MeshSpaceExtrudeDirection; }
241 Иначе
243   Записывает в Extruder.OffsetPositionFunc значение [this](const FVector3d& Pos, const FVector3d& VertexVector, int32 VertexID) { return Pos + ExtrudeDistance * VertexVector; }
248 Записывает в Extruder.ExtrusionVectorType значение DirectionMode == EDirectionMode::VertexNormals ? FOffsetMeshRegion::EVertexExtrusionVectorType::VertexNormal : DirectionMode == EDirectionMode::SelectedTriangleNormals ? FOffsetMeshRegion::EVertexExtrusionVectorType::SelectionTriNormalsAngleWeightedAverage : DirectionMode == EDirectionMode::SelectedTriangleNormalsEven ? FOffsetMeshRegion::EVertexExtrusionVectorType::SelectionTriNormalsAngleWeightedAdjusted : FOffsetMeshRegion::EVertexExtrusionVectorType::Zero
254 Записывает в Extruder.MaxScaleForAdjustingTriNormalsOffset значение MaxScaleForAdjustingTriNormalsOffset
256 Записывает в Extruder.bIsPositiveOffset значение (ExtrudeDistance > 0)
257 Записывает в Extruder.bOffsetFullComponentsAsSolids значение bShellsToSolids
258 Вызывает Extruder.Apply()
260 Если (Progress && Progress->Cancelled())
262   Возвращает false
265 Вызывает FMeshNormals::QuickComputeVertexNormalsForTriangles(*ResultMesh, Extruder.AllModifiedAndNewTriangles)
267 Записывает в ExtrudedFaceNewGids значение SelectionGids
269 Возвращает true
```

<a id="sym-675877"></a>

## FExtrudeOp::MoveAndStitchExtrude::__anond54b0e0f0402

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/DeformationOps/ExtrudeOp.cpp, строка 228 · function

```
FExtrudeOp::MoveAndStitchExtrude::__anond54b0e0f0402(int32 Eid1, int32 Eid2)
```

Лямбда AST · строки 228–231

```
228 Захват лямбды — [this]
229 Возвращает FOffsetMeshRegion::EdgesSeparateSameGroupsAndAreColinearAtBorder( ResultMesh.Get(), Eid1, Eid2, bUseColinearityForSettingBorderGroups)
```

<a id="sym-675878"></a>

## FExtrudeOp::MoveAndStitchExtrude::__anond54b0e0f0502

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/DeformationOps/ExtrudeOp.cpp, строка 237 · function

```
FExtrudeOp::MoveAndStitchExtrude::__anond54b0e0f0502(const FVector3d& Pos, const FVector3d& VertexVector, int32 VertexID)
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — [this]
238 Возвращает Pos + ExtrudeDistance * MeshSpaceExtrudeDirection
```

<a id="sym-675879"></a>

## FExtrudeOp::MoveAndStitchExtrude::__anond54b0e0f0602

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/DeformationOps/ExtrudeOp.cpp, строка 243 · function

```
FExtrudeOp::MoveAndStitchExtrude::__anond54b0e0f0602(const FVector3d& Pos, const FVector3d& VertexVector, int32 VertexID)
```

Лямбда AST · строки 243–245

```
243 Захват лямбды — [this]
244 Возвращает Pos + ExtrudeDistance * VertexVector
```

<a id="sym-675880"></a>

## FLatticeDeformerOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/DeformationOps/LatticeDeformerOp.cpp, строка 9 · function

```
void FLatticeDeformerOp::CalculateResult(FProgressCancel * Progress)
```

AST с фрагментами · строки 9–170

```
11 Если (Progress && Progress->Cancelled())
13   Завершает вызов без значения
16 Вызывает ResultMesh->Copy(*OriginalMesh)
18 Если (Progress && Progress->Cancelled())
20   Завершает вызов без значения
23 Объявляет — TArray<FVector3d> DeformedPositions;
24 Объявляет — FLatticeExecutionInfo ExecutionInfo = FLatticeExecutionInfo();
25 Записывает в ExecutionInfo.bParallel значение true
27 Объявляет — const bool bUsingSubmesh = Submesh != nullptr;
30 Вызывает Lattice->GetDeformedMeshVertexPositions(LatticeControlPoints, DeformedPositions, InterpolationType, ExecutionInfo, Progress)
32 Если (bUsingSubmesh)
34   Вызывает check(Submesh->GetSubmesh().MaxVertexID() == DeformedPositions.Num())
36 Иначе
38   Вызывает check(ResultMesh->MaxVertexID() == DeformedPositions.Num())
41 Если (Progress && Progress->Cancelled())
43   Завершает вызов без значения
46 Если (bUsingSubmesh)
48   Перебор — for (const int SubVID : Submesh->GetSubmesh().VertexIndicesItr())
51     Объявляет — const int BaseMeshVertexID = Submesh->MapVertexToBaseMesh(SubVID);
53     Вызывает ResultMesh->SetVertex(BaseMeshVertexID, DeformedPositions[SubVID])
55   Перебор — for (const int BaseVID : ResultMesh->VertexIndicesItr())
58     Если (Submesh->MapVertexToSubmesh(BaseVID) == INDEX_NONE)
60       Вызывает ResultMesh->SetVertex(BaseVID, WorldTransform.TransformPosition(ResultMesh->GetVertex(BaseVID)))
64 Иначе
67   Перебор — for (const int VID : ResultMesh->VertexIndicesItr())
69     Если (Lattice->VertexHasValidEmbedding(VID))
71       Вызывает ResultMesh->SetVertex(VID, DeformedPositions[VID])
76 Если (bDeformNormals)
78   Объявляет — auto GetDeformedNormals = [this, &ExecutionInfo, &Progress](const FDynamicMesh3& Mesh, TArray<FVector3f>& DeformedNormals) { if (Mesh.HasAttributes()) { const FDynamicMeshNormalOverlay* NormalOverlay = Mesh.Attributes()->PrimaryNormals(); check(NormalOverlay != nullptr); Lattice->GetRotatedOverlayNormals(LatticeControlPoints, NormalOverlay, DeformedNormals, InterpolationType, ExecutionInfo, Progress); } else if (Mesh.HasVertexNormals()) { TArray<FVector3f> OriginalNormals; OriginalNormals.SetNum(Mesh.MaxVertexID()); for (int VertexID : Mesh.VertexIndicesItr()) { OriginalNormals[VertexID] = Mesh.GetVertexNormal(VertexID); } Lattice->GetRotatedMeshVertexNormals(LatticeControlPoints, OriginalNormals, DeformedNormals, InterpolationType, ExecutionInfo, Progress); } };
110   Объявляет — const FDynamicMesh3& DeformNormalMesh = bUsingSubmesh ? Submesh->GetSubmesh() : *ResultMesh;
111   Объявляет — TArray<FVector3f> DeformedNormals;
112   Вызывает GetDeformedNormals(DeformNormalMesh, DeformedNormals)
114   Если (DeformedNormals.IsEmpty())
116     Завершает вызов без значения
119   Если (Progress && Progress->Cancelled())
121     Завершает вызов без значения
124   Если (bUsingSubmesh)
126     Если (ResultMesh->HasAttributes())
128       Объявляет — const FDynamicMeshNormalOverlay* SubOverlay = Submesh->GetSubmesh().Attributes()->PrimaryNormals();
129       Вызывает check(SubOverlay != nullptr)
131       Объявляет — FDynamicMeshNormalOverlay* ResultOverlay = ResultMesh->Attributes()->PrimaryNormals();
132       Вызывает check(ResultOverlay != nullptr)
134       Перебор — for (const int SubElementID : SubOverlay->ElementIndicesItr())
136         Объявляет — const int BaseElementID = Submesh->MapNormalToBaseMesh(0, SubElementID);
137         Вызывает ResultOverlay->SetElement(BaseElementID, DeformedNormals[SubElementID])
140     Иначе
140       Если (ResultMesh->HasVertexNormals())
142         Перебор — for (const int SubVID : Submesh->GetSubmesh().VertexIndicesItr())
144           Объявляет — const int BaseVertexID = Submesh->MapVertexToBaseMesh(SubVID);
145           Вызывает ResultMesh->SetVertexNormal(BaseVertexID, DeformedNormals[SubVID])
149   Иначе
151     Если (ResultMesh->HasAttributes())
153       Объявляет — FDynamicMeshNormalOverlay* NormalOverlay = ResultMesh->Attributes()->PrimaryNormals();
154       Вызывает check(NormalOverlay != nullptr)
156       Перебор — for (int ElementID : NormalOverlay->ElementIndicesItr())
158         Вызывает NormalOverlay->SetElement(ElementID, DeformedNormals[ElementID])
161     Иначе
161       Если (ResultMesh->HasVertexNormals())
163         Перебор — for (int vid : ResultMesh->VertexIndicesItr())
165           Вызывает ResultMesh->SetVertexNormal(vid, DeformedNormals[vid])
```

<a id="sym-675881"></a>

## FLatticeDeformerOp::CalculateResult::__anon486bf5880102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/DeformationOps/LatticeDeformerOp.cpp, строка 79 · function

```
FLatticeDeformerOp::CalculateResult::__anon486bf5880102(const FDynamicMesh3& Mesh, TArray<FVector3f>& DeformedNormals)
```

Лямбда AST · строки 79–108

```
78 Захват лямбды — [this, &ExecutionInfo, &Progress]
80 Если (Mesh.HasAttributes())
82   Объявляет — const FDynamicMeshNormalOverlay* NormalOverlay = Mesh.Attributes()->PrimaryNormals();
83   Вызывает check(NormalOverlay != nullptr)
85   Вызывает Lattice->GetRotatedOverlayNormals(LatticeControlPoints, NormalOverlay, DeformedNormals, InterpolationType, ExecutionInfo, Progress)
92 Иначе
92   Если (Mesh.HasVertexNormals())
94     Объявляет — TArray<FVector3f> OriginalNormals;
95     Вызывает OriginalNormals.SetNum(Mesh.MaxVertexID())
96     Перебор — for (int VertexID : Mesh.VertexIndicesItr())
98       Записывает в OriginalNormals[VertexID] значение Mesh.GetVertexNormal(VertexID)
101     Вызывает Lattice->GetRotatedMeshVertexNormals(LatticeControlPoints, OriginalNormals, DeformedNormals, InterpolationType, ExecutionInfo, Progress)
```

<a id="sym-675882"></a>

## FLatticeDeformerOp::FLatticeDeformerOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/DeformationOps/LatticeDeformerOp.cpp, строка 172 · function

```
FLatticeDeformerOp::FLatticeDeformerOp(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> InOriginalMesh,TSharedPtr<FFFDLattice,ESPMode::ThreadSafe> InLattice,const TArray<FVector3d> & InLatticeControlPoints,ELatticeInterpolation InInterpolationType,bool bInDeformNormals)
```

AST · строки 172–182

```
176 Инициализирует — : Lattice(InLattice), OriginalMesh(InOriginalMesh), LatticeControlPoints(InLatticeControlPoints), InterpolationType(InInterpolationType), bDeformNormals(bInDeformNormals)
182 Пустое тело функции.
```

<a id="sym-675883"></a>

## FLatticeDeformerOp::FLatticeDeformerOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/DeformationOps/LatticeDeformerOp.cpp, строка 184 · function

```
FLatticeDeformerOp::FLatticeDeformerOp(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> InOriginalMesh,TSharedPtr<FDynamicSubmesh3,ESPMode::ThreadSafe> InSubmesh,FTransform3d InTransform,TSharedPtr<FFFDLattice,ESPMode::ThreadSafe> InLattice,const TArray<FVector3d> & InLatticeControlPoints,ELatticeInterpolation InInterpolationType,bool bInDeformNormals)
```

AST · строки 184–198

```
190 Инициализирует — : Lattice(InLattice), OriginalMesh(InOriginalMesh), Submesh(InSubmesh), WorldTransform(InTransform), LatticeControlPoints(InLatticeControlPoints), InterpolationType(InInterpolationType), bDeformNormals(bInDeformNormals)
198 Пустое тело функции.
```

<a id="sym-675884"></a>

## FBendMeshOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/MeshSpaceDeformerOps/BendMeshOp.cpp, строка 10 · function

```
void FBendMeshOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 10–270

```
12 Вызывает FMeshSpaceDeformerOp::CalculateResult(Progress)
14 Если (!OriginalMesh || (Progress && Progress->Cancelled()))
16   Завершает вызов без значения
32 Объявляет — FMatrix ToYUp(EForceInit::ForceInitToZero);
33 Записывает в ToYUp.M[0][0] значение 1.f
34 Записывает в ToYUp.M[1][2] значение 1.f
35 Записывает в ToYUp.M[2][1] значение -1.f
36 Записывает в ToYUp.M[3][3] значение 1.f
39 Объявляет — FMatrix ObjectToYUpGizmo(EForceInit::ForceInitToZero);
41 Цикл — for (int i = 0; i < 4; ++i)
43   Цикл — for (int j = 0; j < 4; ++j)
45     Цикл — for (int k = 0; k < 4; ++k)
47       Обновляет ObjectToYUpGizmo.M[i][j] операцией += с ToYUp.M[i][k] * ObjectToGizmo.M[k][j]
53 Объявляет — float Det = ObjectToYUpGizmo.Determinant();
58 Если (FMath::Abs(Det) < KINDA_SMALL_NUMBER)
60   Завершает вызов без значения
63 Объявляет — FMatrix YUpGizmoToObject = ObjectToYUpGizmo.Inverse();
68 Объявляет — const double DegreesToRadians = 0.017453292519943295769236907684886;
69 Объявляет — const double TotalBendAngleRadians = -BendDegrees * DegreesToRadians;
72 Если (FMath::Abs(TotalBendAngleRadians) < KINDA_SMALL_NUMBER)
74   Завершает вызов без значения
78 Объявляет — const double YMin = LowerBoundsInterval;
79 Объявляет — const double YMax = UpperBoundsInterval;
80 Объявляет — const double BentLength = YMax - YMin;
82 Объявляет — bool bSharpBend = (BentLength == 0);
86 Объявляет — const double Y0 = bLockBottom ? YMin : 0;
92 Объявляет — const double K = bSharpBend ? 1.0 : TotalBendAngleRadians / BentLength;
93 Объявляет — const double Ik = 1.0 / K;
95 Если (Progress && Progress->Cancelled())
97   Завершает вызов без значения
101 Если (ResultMesh->HasAttributes())
103   Объявляет — FDynamicMeshNormalOverlay* Normals = ResultMesh->Attributes()->PrimaryNormals();
104   Вызывает ParallelFor(Normals->MaxElementID(), [this, Normals, &ObjectToYUpGizmo, &YUpGizmoToObject, YMin, YMax, Y0, K, bSharpBend, TotalBendAngleRadians](int32 ElID) { if (!Normals->IsElement(ElID)) { return; } // get the vertex auto VertexID = Normals->GetParentVertex(ElID); const FVector3d& SrcPos = ResultMesh->GetVertex(VertexID); FVector3d SrcNormal(Normals->GetElement(ElID)); const double SrcPos4[4] = { SrcPos[0], SrcPos[1], SrcPos[2], 1.0 }; // Position in gizmo space double GizmoPos4[4] = { 0., 0., 0., 0. }; for (int i = 0; i < 4; ++i) { for (int j = 0; j < 4; ++j) { GizmoPos4[i] += ObjectToYUpGizmo.M[i][j] * SrcPos4[j]; } } FVector3d RotatedNormal(0, 0, 0); { // Rotate normal to gizmo space. for (int i = 0; i < 3; ++i) { for (int j = 0; j < 3; ++j) { RotatedNormal[i] += YUpGizmoToObject.M[j][i] * SrcNormal[j]; } } } const double YHat = FMath::Clamp(GizmoPos4[1], YMin, YMax); // In the normal case, the bend angle is proportional to the clamped value's
			// position in the bend range. In the sharp bend case, however, where the bent
			// range is 0-sized, there is a jump from 0 to TotalBendAngleRadians at Y0. 
			const double Theta = bSharpBend && GizmoPos4[1] > Y0 ? TotalBendAngleRadians : K * (YHat - Y0);

			const double S0 = TMathUtil<double>::Sin(Theta);
			const double C0 = TMathUtil<double>::Cos(Theta);

			{
				// The below expression for the normal transformation comes from the paper, but can be derived
				// from the inverse of the Jacobian of the transformation that we're applying. We could actually // divide by rate of expansion to keep the normal the same length, but it's cleaner just to set // a normalized vector at the end. double KHat = (!bSharpBend && YHat == GizmoPos4[1]) ? K : 0; double RateOfExpansion = (1. - KHat * GizmoPos4[2]); FVector3d DstNormal(0., 0., 0.); DstNormal[0] = RateOfExpansion * RotatedNormal[0]; DstNormal[1] = C0 * RotatedNormal[1] - S0 * RateOfExpansion * RotatedNormal[2]; DstNormal[2] = S0 * RotatedNormal[1] + C0 * RateOfExpansion * RotatedNormal[2]; // rotate back to mesh space. RotatedNormal = FVector3d(0, 0, 0); for (int i = 0; i < 3; ++i) { for (int j = 0; j < 3; ++j) { RotatedNormal[i] += ObjectToYUpGizmo.M[j][i] * DstNormal[j]; } } } Normals->SetElement(ElID, FVector3f(Normalized(RotatedNormal))); })
181 Если (Progress && Progress->Cancelled())
183   Завершает вызов без значения
187 Вызывает ParallelFor(ResultMesh->MaxVertexID(), [this, &ObjectToYUpGizmo, &YUpGizmoToObject, YMin, YMax, Y0, K, Ik, bSharpBend, TotalBendAngleRadians](int32 VertexID) { if (!ResultMesh->IsVertex(VertexID)) { return; } // The approach we use follows the paper, and uses the variable names used there. However // it may be useful to see some equivalent code that may make the operations more obvious. // This code works on the original Z-up frame and bends along the Z axis instead of Y, so // you would swap Y and Z variables to make it work in the Y-up frame: /* double ClampedZ = FMath::Clamp(GizmoSpacePosition.Z, BentMinZ, BentMaxZ); double ZDifferenceFromClampedRegion = GizmoSpacePosition.Z - ClampedZ; double AngleToRotate = ArcAngle * (ClampedZ - RotationCenterZ) / BentLength; // assumes BentLength != 0 FVector2d YZToRotate(GizmoSpacePosition.Y, RotationCenterZ + ZDifferenceFromClampedRegion); FVector2d RotationCenterYZ(RotationCenterY, RotationCenterZ); FMatrix2d RotationMatrix = FMatrix2d::RotationRad(AngleToRotate); FVector2d RotatedYZ = RotationMatrix * (YZToRotate - RotationCenterYZ) + RotationCenterYZ; FVector3d NewGizmoSpacePosition = FVector3d(GizmoSpacePosition.X, RotatedYZ[0], RotatedYZ[1]); */ const FVector3d SrcPos = ResultMesh->GetVertex(VertexID); const double SrcPos4[4] = { SrcPos[0], SrcPos[1], SrcPos[2], 1.0}; // Position in gizmo space double GizmoPos4[4] = { 0., 0., 0., 0. }; for (int i = 0; i < 4; ++i) { for (int j = 0; j < 4; ++j) { GizmoPos4[i] += ObjectToYUpGizmo.M[i][j] * SrcPos4[j]; } } const double YHat = FMath::Clamp(GizmoPos4[1], YMin, YMax); // In the usual case, the bend angle is proportional to the clamped value's // position in the bend range. In the sharp bend case, however, where the bent // range is 0-sized, there is a jump from 0 to TotalBendAngleRadians at Y0. const double Theta = bSharpBend && GizmoPos4[1] > Y0 ? TotalBendAngleRadians : K * (YHat - Y0); const double S0 = TMathUtil<double>::Sin(Theta); const double C0 = TMathUtil<double>::Cos(Theta); const double ZRelativeRotationCenter = GizmoPos4[2] - Ik; double Y = -S0 * ZRelativeRotationCenter + Y0; double Z = C0 * ZRelativeRotationCenter + Ik; if (GizmoPos4[1] > YMax) { const double YDiff = GizmoPos4[1] - YMax; Y += C0 * YDiff; Z += S0 * YDiff; } else if (GizmoPos4[1] < YMin) { const double YDiff = GizmoPos4[1] - YMin; Y += C0 * YDiff; Z += S0 * YDiff; } GizmoPos4[1] = Y; GizmoPos4[2] = Z; // Position in Obj Space double DstPos4[4] = { 0., 0., 0., 0. }; for (int i = 0; i < 4; ++i) { for (int j = 0; j < 4; ++j) { DstPos4[i] += YUpGizmoToObject.M[i][j] * GizmoPos4[j]; } } ResultMesh->SetVertex(VertexID, FVector3d(DstPos4[0], DstPos4[1], DstPos4[2])); })
```

<a id="sym-675885"></a>

## FBendMeshOp::CalculateResult::__anon2e1c7dc90102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/MeshSpaceDeformerOps/BendMeshOp.cpp, строка 105 · function

```
FBendMeshOp::CalculateResult::__anon2e1c7dc90102(int32 ElID)
```

Лямбда AST · строки 105–178

```
104 Захват лямбды — [this, Normals, &ObjectToYUpGizmo, &YUpGizmoToObject, YMin, YMax, Y0, K, bSharpBend, TotalBendAngleRadians]
106 Если (!Normals->IsElement(ElID))
108   Завершает вызов без значения
112 Объявляет — auto VertexID = Normals->GetParentVertex(ElID);
113 Объявляет — const FVector3d& SrcPos = ResultMesh->GetVertex(VertexID);
115 Объявляет — FVector3d SrcNormal(Normals->GetElement(ElID));
117 Объявляет — const double SrcPos4[4] = { SrcPos[0], SrcPos[1], SrcPos[2], 1.0 };
120 Объявляет — double GizmoPos4[4] = { 0., 0., 0., 0. };
121 Цикл — for (int i = 0; i < 4; ++i)
123   Цикл — for (int j = 0; j < 4; ++j)
125     Обновляет GizmoPos4[i] операцией += с ObjectToYUpGizmo.M[i][j] * SrcPos4[j]
129 Объявляет — FVector3d RotatedNormal(0, 0, 0);
132 Цикл — for (int i = 0; i < 3; ++i)
134   Цикл — for (int j = 0; j < 3; ++j)
136     Обновляет RotatedNormal[i] операцией += с YUpGizmoToObject.M[j][i] * SrcNormal[j]
141 Объявляет — const double YHat = FMath::Clamp(GizmoPos4[1], YMin, YMax);
146 Объявляет — const double Theta = bSharpBend && GizmoPos4[1] > Y0 ? TotalBendAngleRadians : K * (YHat - Y0);
148 Объявляет — const double S0 = TMathUtil<double>::Sin(Theta);
149 Объявляет — const double C0 = TMathUtil<double>::Cos(Theta);
157 Объявляет — double KHat = (!bSharpBend && YHat == GizmoPos4[1]) ? K : 0;
159 Объявляет — double RateOfExpansion = (1. - KHat * GizmoPos4[2]);
160 Объявляет — FVector3d DstNormal(0., 0., 0.);
161 Записывает в DstNormal[0] значение RateOfExpansion * RotatedNormal[0]
162 Записывает в DstNormal[1] значение C0 * RotatedNormal[1] - S0 * RateOfExpansion * RotatedNormal[2]
163 Записывает в DstNormal[2] значение S0 * RotatedNormal[1] + C0 * RateOfExpansion * RotatedNormal[2]
166 Записывает в RotatedNormal значение FVector3d(0, 0, 0)
167 Цикл — for (int i = 0; i < 3; ++i)
169   Цикл — for (int j = 0; j < 3; ++j)
171     Обновляет RotatedNormal[i] операцией += с ObjectToYUpGizmo.M[j][i] * DstNormal[j]
177 Вызывает Normals->SetElement(ElID, FVector3f(Normalized(RotatedNormal)))
```

<a id="sym-675886"></a>

## FBendMeshOp::CalculateResult::__anon2e1c7dc90202

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/MeshSpaceDeformerOps/BendMeshOp.cpp, строка 188 · function

```
FBendMeshOp::CalculateResult::__anon2e1c7dc90202(int32 VertexID)
```

Лямбда AST · строки 188–269

```
187 Захват лямбды — [this, &ObjectToYUpGizmo, &YUpGizmoToObject, YMin, YMax, Y0, K, Ik, bSharpBend, TotalBendAngleRadians]
189 Если (!ResultMesh->IsVertex(VertexID))
191   Завершает вызов без значения
214 Объявляет — const FVector3d SrcPos = ResultMesh->GetVertex(VertexID);
215 Объявляет — const double SrcPos4[4] = { SrcPos[0], SrcPos[1], SrcPos[2], 1.0};
218 Объявляет — double GizmoPos4[4] = { 0., 0., 0., 0. };
219 Цикл — for (int i = 0; i < 4; ++i)
221   Цикл — for (int j = 0; j < 4; ++j)
223     Обновляет GizmoPos4[i] операцией += с ObjectToYUpGizmo.M[i][j] * SrcPos4[j]
227 Объявляет — const double YHat = FMath::Clamp(GizmoPos4[1], YMin, YMax);
232 Объявляет — const double Theta = bSharpBend && GizmoPos4[1] > Y0 ? TotalBendAngleRadians : K * (YHat - Y0);
234 Объявляет — const double S0 = TMathUtil<double>::Sin(Theta);
235 Объявляет — const double C0 = TMathUtil<double>::Cos(Theta);
237 Объявляет — const double ZRelativeRotationCenter = GizmoPos4[2] - Ik;
239 Объявляет — double Y = -S0 * ZRelativeRotationCenter + Y0;
240 Объявляет — double Z = C0 * ZRelativeRotationCenter + Ik;
242 Если (GizmoPos4[1] > YMax)
244   Объявляет — const double YDiff = GizmoPos4[1] - YMax;
245   Обновляет Y операцией += с C0 * YDiff
246   Обновляет Z операцией += с S0 * YDiff
248 Иначе
248   Если (GizmoPos4[1] < YMin)
250     Объявляет — const double YDiff = GizmoPos4[1] - YMin;
251     Обновляет Y операцией += с C0 * YDiff
252     Обновляет Z операцией += с S0 * YDiff
255 Записывает в GizmoPos4[1] значение Y
256 Записывает в GizmoPos4[2] значение Z
259 Объявляет — double DstPos4[4] = { 0., 0., 0., 0. };
260 Цикл — for (int i = 0; i < 4; ++i)
262   Цикл — for (int j = 0; j < 4; ++j)
264     Обновляет DstPos4[i] операцией += с YUpGizmoToObject.M[i][j] * GizmoPos4[j]
268 Вызывает ResultMesh->SetVertex(VertexID, FVector3d(DstPos4[0], DstPos4[1], DstPos4[2]))
```

<a id="sym-675887"></a>

## coserp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/MeshSpaceDeformerOps/FlareMeshOp.cpp, строка 12 · function

```
T coserp(float percent,const T & value1,const T & value2)
```

AST · строки 12–15

```
14 Возвращает T(0.5) * (cos(percent*PI) * (value1 - value2) + value1 + value2)
```

<a id="sym-675888"></a>

## inverseCoserp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/MeshSpaceDeformerOps/FlareMeshOp.cpp, строка 18 · function

```
double inverseCoserp(const T & valueBetween,const T & value1,const T & value2)
```

AST · строки 18–21

```
20 Возвращает acos((T(2) * valueBetween - value1 - value2) / (value1 - value2)) / PI
```

<a id="sym-675889"></a>

## sinerp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/MeshSpaceDeformerOps/FlareMeshOp.cpp, строка 24 · function

```
T sinerp(float percent,const T & value1,const T & value2)
```

AST · строки 24–27

```
26 Возвращает T(0.5) * (sin(percent * PI) * (value1 - value2) + value1 + value2)
```

<a id="sym-675890"></a>

## inverseSinerp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/MeshSpaceDeformerOps/FlareMeshOp.cpp, строка 30 · function

```
double inverseSinerp(const T & valueBetween,const T & value1,const T & value2)
```

AST · строки 30–33

```
32 Возвращает asin((T(2.0) * valueBetween - value1 - value2) / (value1 - value2)) / PI
```

<a id="sym-675891"></a>

## FFlareMeshOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/MeshSpaceDeformerOps/FlareMeshOp.cpp, строка 37 · function

```
void FFlareMeshOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 37–300

```
39 Вызывает FMeshSpaceDeformerOp::CalculateResult(Progress)
41 Если (!OriginalMesh || (Progress && Progress->Cancelled()))
43   Завершает вызов без значения
46 Объявляет — float Det = ObjectToGizmo.Determinant();
50 Если (FMath::Abs(Det) < 1.e-4)
52   Завершает вызов без значения
55 Объявляет — FMatrix GizmoToObject = ObjectToGizmo.Inverse();
58 Объявляет — const double ZMin = LowerBoundsInterval;
59 Объявляет — const double ZMax = UpperBoundsInterval;
61 Объявляет — const double FlareRatioX = FlarePercentX / 100.;
62 Объявляет — const double FlareRatioY = FlarePercentY / 100.;
64 Если (ResultMesh->HasAttributes())
68   Объявляет — FDynamicMeshNormalOverlay* Normals = ResultMesh->Attributes()->PrimaryNormals();
69   Вызывает ParallelFor(Normals->MaxElementID(), [this, Normals, &GizmoToObject, ZMin, ZMax, FlareRatioX, FlareRatioY](int32 ElID) { if (!Normals->IsElement(ElID)) { return; } // get the vertex auto VertexID = Normals->GetParentVertex(ElID); const FVector3d& SrcPos = ResultMesh->GetVertex(VertexID); FVector3f SrcNormalF = Normals->GetElement(ElID); FVector3d SrcNormal; SrcNormal[0] = SrcNormalF[0]; SrcNormal[1] = SrcNormalF[1]; SrcNormal[2] = SrcNormalF[2]; const double SrcPos4[4] = { SrcPos[0], SrcPos[1], SrcPos[2], 1.0 }; // Position in gizmo space double GizmoPos4[4] = { 0., 0., 0., 0. }; for (int i = 0; i < 4; ++i) { for (int j = 0; j < 4; ++j) { GizmoPos4[i] += ObjectToGizmo.M[i][j] * SrcPos4[j]; } } FVector3d RotatedNormal(0, 0, 0); { // Rotate normal to gizmo space. for (int i = 0; i < 3; ++i) { for (int j = 0; j < 3; ++j) { RotatedNormal[i] += GizmoToObject.M[j][i] * SrcNormal[j]; } } } // transform normal. Do this before changing GizmoPos // To get the normal, note that the positions are transformed like this: // X = Rx * x // Y = Ry * y // Z = z // The jacobian is: // Rx 0 x*DRx // 0 Ry y*DRy // 0 0 1 // Where DRx is dRx/dz and DRy is dRy/dz // Then take the transpose of the inverse of the Jacobian and multiply by the determinant (or don't, since we don't // care about the length, but it's cleaner if you do). double Rx = 0., Ry = 0., DRx = 0., DRy = 0.; const double T = FMath::Clamp((GizmoPos4[2] - ZMin) / (ZMax - ZMin), 0.0, 1.0); switch (FlareType) // evaluate the requested curve and its slope { case EFlareType::LinearFlare : { const double LinearDisplacement = (T < 0.5) ? 2. * T : 2. * (1. - T); Rx = 1. + FlareRatioX * LinearDisplacement; Ry = 1. + FlareRatioY * LinearDisplacement; double DLinearDz = (T < 0.5) ? 2. / (ZMax - ZMin) : -2. / (ZMax - ZMin); // hack: make normal transitions between regions of discontinuous surface slope (critical points) less noticable { const double HalfSmoothDist = 0.05; if (FMath::Abs(T - 0.5) < HalfSmoothDist) { double Alpha = (T - 0.5 + HalfSmoothDist) / (2. * HalfSmoothDist); DLinearDz = FMath::Lerp(2. / (ZMax - ZMin), -2. / (ZMax - ZMin), Alpha); } if (T < HalfSmoothDist) { double Alpha = (T + HalfSmoothDist) / (2. * HalfSmoothDist); DLinearDz = FMath::Lerp(0. , 2. / (ZMax - ZMin), Alpha); } if (1. - T < HalfSmoothDist) { double Alpha = (T - 1. + HalfSmoothDist) / (2. * HalfSmoothDist); DLinearDz = FMath::Lerp(-2. / (ZMax - ZMin), 0., Alpha); } } DRx = FlareRatioX * DLinearDz; DRy = FlareRatioY * DLinearDz; } break; case EFlareType::SinFlare : { const double SinPiT = FMath::Sin(PI * T); const double CosPiT = FMath::Cos(PI * T); Rx = 1. + FlareRatioX * SinPiT; Ry = 1. + FlareRatioY * SinPiT; DRx = FlareRatioX * CosPiT * (PI / (ZMax - ZMin)); DRy = FlareRatioY * CosPiT * (PI / (ZMax - ZMin)); } break; case EFlareType::SinSqrFlare : { const double SinPiT = FMath::Sin(PI * T); const double Sin2PiT = FMath::Sin(2 * PI * T); Rx = 1. + FlareRatioX * SinPiT * SinPiT; Ry = 1. + FlareRatioY * SinPiT * SinPiT; DRx = FlareRatioX * Sin2PiT * (PI / (ZMax - ZMin)); DRy = FlareRatioY * Sin2PiT * (PI / (ZMax - ZMin)); } break; default : { // should never reach this check(0); } } if (GizmoPos4[2] > ZMax || GizmoPos4[2] < ZMin) { DRx = DRy = 0.f; } FVector3d DstNormal(0., 0., 0.); DstNormal[0] = Ry * RotatedNormal[0]; DstNormal[1] = Rx * RotatedNormal[1]; DstNormal[2] = -Ry * DRx * GizmoPos4[0] * RotatedNormal[0] - Rx * DRy * GizmoPos4[1] * RotatedNormal[1] + Rx * Ry * RotatedNormal[2]; // rotate back to mesh space. RotatedNormal = FVector3d(0, 0, 0); for (int i = 0; i < 3; ++i) { for (int j = 0; j < 3; ++j) { RotatedNormal[i] += ObjectToGizmo.M[j][i] * DstNormal[j]; } } Normals->SetElement(ElID, FVector3f(Normalized(RotatedNormal))); })
219 Если (Progress && Progress->Cancelled())
221   Завершает вызов без значения
224 Вызывает ParallelFor(ResultMesh->MaxVertexID(), [this, &GizmoToObject, ZMin, ZMax, FlareRatioX, FlareRatioY](int32 VertexID) { if (!ResultMesh->IsVertex(VertexID)) { return; } const FVector3d SrcPos = ResultMesh->GetVertex(VertexID); const double SrcPos4[4] = { SrcPos[0], SrcPos[1], SrcPos[2], 1.0 }; // Position in gizmo space double GizmoPos4[4] = { 0., 0., 0., 0. }; for (int i = 0; i < 4; ++i) { for (int j = 0; j < 4; ++j) { GizmoPos4[i] += ObjectToGizmo.M[i][j] * SrcPos4[j]; } } // Parameterize curve between ZMin and ZMax to go between 0, 1 double T = FMath::Clamp( (GizmoPos4[2]- ZMin) / (ZMax - ZMin), 0.0, 1.0); double Rx = 0., Ry = 0.; switch (FlareType) { case EFlareType::LinearFlare : { const double LinearDisplacement = (T < 0.5) ? 2. * T : 2. * (1. - T); Rx = 1. + FlareRatioX * LinearDisplacement; Ry = 1. + FlareRatioY * LinearDisplacement; } break; case EFlareType::SinFlare : { const double SinPiT = FMath::Sin(PI * T); Rx = 1. + FlareRatioX * SinPiT; Ry = 1. + FlareRatioY * SinPiT; } break; case EFlareType::SinSqrFlare : { const double SinPiT = FMath::Sin(PI * T); Rx = 1. + FlareRatioX * SinPiT * SinPiT; Ry = 1. + FlareRatioY * SinPiT * SinPiT; } break; default : { // should never.. check(0); } } // 2d scale x,y values. GizmoPos4[0] *= Rx; GizmoPos4[1] *= Ry; double DstPos4[4] = { 0., 0., 0., 0. }; for (int i = 0; i < 4; ++i) { for (int j = 0; j < 4; ++j) { DstPos4[i] += GizmoToObject.M[i][j] * GizmoPos4[j]; } } // set the position ResultMesh->SetVertex(VertexID, FVector3d(DstPos4[0], DstPos4[1], DstPos4[2])); })
```

<a id="sym-675892"></a>

## FFlareMeshOp::CalculateResult::__anone6c3381a0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/MeshSpaceDeformerOps/FlareMeshOp.cpp, строка 70 · function

```
FFlareMeshOp::CalculateResult::__anone6c3381a0102(int32 ElID)
```

Лямбда AST · строки 70–216

```
69 Захват лямбды — [this, Normals, &GizmoToObject, ZMin, ZMax, FlareRatioX, FlareRatioY]
71 Если (!Normals->IsElement(ElID))
73   Завершает вызов без значения
77 Объявляет — auto VertexID = Normals->GetParentVertex(ElID);
78 Объявляет — const FVector3d& SrcPos = ResultMesh->GetVertex(VertexID);
80 Объявляет — FVector3f SrcNormalF = Normals->GetElement(ElID);
81 Объявляет — FVector3d SrcNormal;
82 Записывает в SrcNormal[0] значение SrcNormalF[0]
82 Записывает в SrcNormal[1] значение SrcNormalF[1]
82 Записывает в SrcNormal[2] значение SrcNormalF[2]
85 Объявляет — const double SrcPos4[4] = { SrcPos[0], SrcPos[1], SrcPos[2], 1.0 };
88 Объявляет — double GizmoPos4[4] = { 0., 0., 0., 0. };
89 Цикл — for (int i = 0; i < 4; ++i)
91   Цикл — for (int j = 0; j < 4; ++j)
93     Обновляет GizmoPos4[i] операцией += с ObjectToGizmo.M[i][j] * SrcPos4[j]
97 Объявляет — FVector3d RotatedNormal(0, 0, 0);
100 Цикл — for (int i = 0; i < 3; ++i)
102   Цикл — for (int j = 0; j < 3; ++j)
104     Обновляет RotatedNormal[i] операцией += с GizmoToObject.M[j][i] * SrcNormal[j]
121 Объявляет — double Rx = 0., Ry = 0., DRx = 0., DRy = 0.;
122 Объявляет — const double T = FMath::Clamp((GizmoPos4[2] - ZMin) / (ZMax - ZMin), 0.0, 1.0);
124 Выбор ветви — switch (FlareType) // evaluate the requested curve and its slope
126   Ветка EFlareType::LinearFlare
128     Объявляет — const double LinearDisplacement = (T < 0.5) ? 2. * T : 2. * (1. - T);
129     Записывает в Rx значение 1. + FlareRatioX * LinearDisplacement
130     Записывает в Ry значение 1. + FlareRatioY * LinearDisplacement
132     Объявляет — double DLinearDz = (T < 0.5) ? 2. / (ZMax - ZMin) : -2. / (ZMax - ZMin);
136     Объявляет — const double HalfSmoothDist = 0.05;
137     Если (FMath::Abs(T - 0.5) < HalfSmoothDist)
139       Объявляет — double Alpha = (T - 0.5 + HalfSmoothDist) / (2. * HalfSmoothDist);
140       Записывает в DLinearDz значение FMath::Lerp(2. / (ZMax - ZMin), -2. / (ZMax - ZMin), Alpha)
142     Если (T < HalfSmoothDist)
144       Объявляет — double Alpha = (T + HalfSmoothDist) / (2. * HalfSmoothDist);
145       Записывает в DLinearDz значение FMath::Lerp(0. , 2. / (ZMax - ZMin), Alpha)
147     Если (1. - T < HalfSmoothDist)
149       Объявляет — double Alpha = (T - 1. + HalfSmoothDist) / (2. * HalfSmoothDist);
150       Записывает в DLinearDz значение FMath::Lerp(-2. / (ZMax - ZMin), 0., Alpha)
154     Записывает в DRx значение FlareRatioX * DLinearDz
155     Записывает в DRy значение FlareRatioY * DLinearDz
157     Выходит из ближайшего цикла или switch — break;
159   Ветка EFlareType::SinFlare
161     Объявляет — const double SinPiT = FMath::Sin(PI * T);
162     Объявляет — const double CosPiT = FMath::Cos(PI * T);
164     Записывает в Rx значение 1. + FlareRatioX * SinPiT
165     Записывает в Ry значение 1. + FlareRatioY * SinPiT
167     Записывает в DRx значение FlareRatioX * CosPiT * (PI / (ZMax - ZMin))
168     Записывает в DRy значение FlareRatioY * CosPiT * (PI / (ZMax - ZMin))
171     Выходит из ближайшего цикла или switch — break;
173   Ветка EFlareType::SinSqrFlare
175     Объявляет — const double SinPiT = FMath::Sin(PI * T);
176     Объявляет — const double Sin2PiT = FMath::Sin(2 * PI * T);
178     Записывает в Rx значение 1. + FlareRatioX * SinPiT * SinPiT
179     Записывает в Ry значение 1. + FlareRatioY * SinPiT * SinPiT
181     Записывает в DRx значение FlareRatioX * Sin2PiT * (PI / (ZMax - ZMin))
182     Записывает в DRy значение FlareRatioY * Sin2PiT * (PI / (ZMax - ZMin))
184     Выходит из ближайшего цикла или switch — break;
186   Ветка default
189     Вызывает check(0)
193 Если (GizmoPos4[2] > ZMax || GizmoPos4[2] < ZMin)
195   Записывает в DRx значение DRy = 0.f
198 Объявляет — FVector3d DstNormal(0., 0., 0.);
199 Записывает в DstNormal[0] значение Ry * RotatedNormal[0]
200 Записывает в DstNormal[1] значение Rx * RotatedNormal[1]
201 Записывает в DstNormal[2] значение -Ry * DRx * GizmoPos4[0] * RotatedNormal[0] - Rx * DRy * GizmoPos4[1] * RotatedNormal[1] + Rx * Ry * RotatedNormal[2]
204 Записывает в RotatedNormal значение FVector3d(0, 0, 0)
205 Цикл — for (int i = 0; i < 3; ++i)
207   Цикл — for (int j = 0; j < 3; ++j)
209     Обновляет RotatedNormal[i] операцией += с ObjectToGizmo.M[j][i] * DstNormal[j]
215 Вызывает Normals->SetElement(ElID, FVector3f(Normalized(RotatedNormal)))
```

<a id="sym-675893"></a>

## FFlareMeshOp::CalculateResult::__anone6c3381a0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/MeshSpaceDeformerOps/FlareMeshOp.cpp, строка 225 · function

```
FFlareMeshOp::CalculateResult::__anone6c3381a0202(int32 VertexID)
```

Лямбда AST · строки 225–298

```
224 Захват лямбды — [this, &GizmoToObject, ZMin, ZMax, FlareRatioX, FlareRatioY]
226 Если (!ResultMesh->IsVertex(VertexID))
228   Завершает вызов без значения
231 Объявляет — const FVector3d SrcPos = ResultMesh->GetVertex(VertexID);
233 Объявляет — const double SrcPos4[4] = { SrcPos[0], SrcPos[1], SrcPos[2], 1.0 };
236 Объявляет — double GizmoPos4[4] = { 0., 0., 0., 0. };
237 Цикл — for (int i = 0; i < 4; ++i)
239   Цикл — for (int j = 0; j < 4; ++j)
241     Обновляет GizmoPos4[i] операцией += с ObjectToGizmo.M[i][j] * SrcPos4[j]
247 Объявляет — double T = FMath::Clamp( (GizmoPos4[2]- ZMin) / (ZMax - ZMin), 0.0, 1.0);
248 Объявляет — double Rx = 0., Ry = 0.;
249 Выбор ветви — switch (FlareType)
251   Ветка EFlareType::LinearFlare
253     Объявляет — const double LinearDisplacement = (T < 0.5) ? 2. * T : 2. * (1. - T);
254     Записывает в Rx значение 1. + FlareRatioX * LinearDisplacement
255     Записывает в Ry значение 1. + FlareRatioY * LinearDisplacement
257     Выходит из ближайшего цикла или switch — break;
259   Ветка EFlareType::SinFlare
261     Объявляет — const double SinPiT = FMath::Sin(PI * T);
262     Записывает в Rx значение 1. + FlareRatioX * SinPiT
263     Записывает в Ry значение 1. + FlareRatioY * SinPiT
265     Выходит из ближайшего цикла или switch — break;
267   Ветка EFlareType::SinSqrFlare
269     Объявляет — const double SinPiT = FMath::Sin(PI * T);
270     Записывает в Rx значение 1. + FlareRatioX * SinPiT * SinPiT
271     Записывает в Ry значение 1. + FlareRatioY * SinPiT * SinPiT
273     Выходит из ближайшего цикла или switch — break;
275   Ветка default
278     Вызывает check(0)
283 Обновляет GizmoPos4[0] операцией *= с Rx
284 Обновляет GizmoPos4[1] операцией *= с Ry
287 Объявляет — double DstPos4[4] = { 0., 0., 0., 0. };
288 Цикл — for (int i = 0; i < 4; ++i)
290   Цикл — for (int j = 0; j < 4; ++j)
292     Обновляет DstPos4[i] операцией += с GizmoToObject.M[i][j] * GizmoPos4[j]
297 Вызывает ResultMesh->SetVertex(VertexID, FVector3d(DstPos4[0], DstPos4[1], DstPos4[2]))
```

<a id="sym-675894"></a>

## FMeshSpaceDeformerOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/MeshSpaceDeformerOps/MeshSpaceDeformerOp.cpp, строка 8 · function

```
void FMeshSpaceDeformerOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 8–11

```
10 Записывает в ResultTransform значение Transform
```

<a id="sym-675895"></a>

## FMeshSpaceDeformerOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/MeshSpaceDeformerOps/MeshSpaceDeformerOp.cpp, строка 13 · function

```
void FMeshSpaceDeformerOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 13–77

```
15 Если ((Progress && Progress->Cancelled()) || !OriginalMesh)
17   Завершает вызов без значения
20 Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, true)
22 Если (Progress && Progress->Cancelled())
24   Завершает вызов без значения
27 Объявляет — FMatrix WorldToGizmo(EForceInit::ForceInitToZero);
30 Объявляет — const FMatrix3d ToGizmo(GizmoFrame.GetAxis(0), GizmoFrame.GetAxis(1), GizmoFrame.GetAxis(2), true /* row constructor*/);
42 Цикл — for (int i = 0; i < 3; ++i)
44   Цикл — for (int j = 0; j < 3; ++j)
46     Записывает в WorldToGizmo.M[i][j] значение ToGizmo(i, j)
50 Объявляет — FVector3d Translation = ToGizmo * GizmoFrame.Origin;
51 Записывает в WorldToGizmo.M[0][3] значение -Translation[0]
52 Записывает в WorldToGizmo.M[1][3] значение -Translation[1]
53 Записывает в WorldToGizmo.M[2][3] значение -Translation[2]
54 Записывает в WorldToGizmo.M[3][3] значение 1.f
59 Объявляет — FMatrix ObjectToWorld = FTransform(ResultTransform).ToMatrixWithScale().GetTransposed();
61 Записывает в ObjectToGizmo значение FMatrix(EForceInit::ForceInitToZero)
64 Цикл — for (int i = 0; i < 4; ++i)
66   Цикл — for (int j = 0; j < 4; ++j)
68     Цикл — for (int k = 0; k < 4; ++k)
70       Обновляет ObjectToGizmo.M[i][j] операцией += с WorldToGizmo.M[i][k] * ObjectToWorld.M[k][j]
```

<a id="sym-675896"></a>

## FTwistMeshOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/MeshSpaceDeformerOps/TwistMeshOp.cpp, строка 11 · function

```
void FTwistMeshOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 11–188

```
13 Вызывает FMeshSpaceDeformerOp::CalculateResult(Progress)
15 Если (!OriginalMesh || (Progress && Progress->Cancelled()))
17   Завершает вызов без значения
20 Объявляет — float Det = ObjectToGizmo.Determinant();
24 Если (FMath::Abs(Det) < 1.e-4)
26   Завершает вызов без значения
32 Объявляет — FMatrix GizmoToObject = ObjectToGizmo.Inverse();
37 Объявляет — const double ZMin = LowerBoundsInterval;
38 Объявляет — const double ZMax = UpperBoundsInterval;
41 Объявляет — const double DegreesToRadians = 0.017453292519943295769236907684886;
42 Объявляет — const double ThetaRadians = DegreesToRadians * TwistDegrees;
44 Если (ResultMesh->HasAttributes())
48   Объявляет — FDynamicMeshNormalOverlay* Normals = ResultMesh->Attributes()->PrimaryNormals();
49   Вызывает ParallelFor(Normals->MaxElementID(), [this, Normals, &GizmoToObject, ZMin, ZMax, ThetaRadians](int32 ElID) { if (!Normals->IsElement(ElID)) { return; } // get the vertex auto VertexID = Normals->GetParentVertex(ElID); const FVector3d& SrcPos = ResultMesh->GetVertex(VertexID); FVector3f SrcNormalF = Normals->GetElement(ElID); FVector3d SrcNormal; SrcNormal[0] = SrcNormalF[0]; SrcNormal[1] = SrcNormalF[1]; SrcNormal[2] = SrcNormalF[2]; const double SrcPos4[4] = { SrcPos[0], SrcPos[1], SrcPos[2], 1.0 }; // Position in gizmo space double GizmoPos4[4] = { 0., 0., 0., 0. }; for (int i = 0; i < 4; ++i) { for (int j = 0; j < 4; ++j) { GizmoPos4[i] += ObjectToGizmo.M[i][j] * SrcPos4[j]; } } FVector3d RotatedNormal(0, 0, 0); { // Rotate normal to gizmo space. for (int i = 0; i < 3; ++i) { for (int j = 0; j < 3; ++j) { RotatedNormal[i] += GizmoToObject.M[j][i] * SrcNormal[j]; } } } double T = FMath::Clamp((GizmoPos4[2] - ZMin) / (ZMax - ZMin), 0.0, 1.0) - (bLockBottom ? 0 : 0.5); double Theta = ThetaRadians * T; const double C0 = FMath::Cos(Theta); const double S0 = FMath::Sin(Theta); // transform normal. Do this before changing GizmoPos { // rotate with twist deformation double DthetaDZ = ThetaRadians / (ZMax - ZMin); if (GizmoPos4[2] > ZMax || GizmoPos4[2] < ZMin) DthetaDZ = 0.; FVector3d DstNormal(0., 0., 0.); DstNormal[0] = C0 * RotatedNormal[0] - S0 * RotatedNormal[1]; DstNormal[1] = S0 * RotatedNormal[0] + C0 * RotatedNormal[1]; DstNormal[2] = DthetaDZ * (GizmoPos4[1] * RotatedNormal[0] - GizmoPos4[0] * RotatedNormal[1]) + RotatedNormal[2]; // rotate back to mesh space. RotatedNormal = FVector3d(0, 0, 0); for (int i = 0; i < 3; ++i) { for (int j = 0; j < 3; ++j) { RotatedNormal[i] += ObjectToGizmo.M[j][i] * DstNormal[j]; } } } Normals->SetElement(ElID, FVector3f(Normalized(RotatedNormal))); })
129 Если (Progress && Progress->Cancelled())
131   Завершает вызов без значения
135 Вызывает ParallelFor(ResultMesh->MaxVertexID(), [this, &GizmoToObject, ZMin, ZMax, ThetaRadians](int32 VertexID) { if (!ResultMesh->IsVertex(VertexID)) { return; } const FVector3d SrcPos = ResultMesh->GetVertex(VertexID); const double SrcPos4[4] = { SrcPos[0], SrcPos[1], SrcPos[2], 1.0 }; // Position in gizmo space double GizmoPos4[4] = { 0., 0., 0., 0. }; for (int i = 0; i < 4; ++i) { for (int j = 0; j < 4; ++j) { GizmoPos4[i] += ObjectToGizmo.M[i][j] * SrcPos4[j]; } } double T = FMath::Clamp( (GizmoPos4[2] - ZMin) / ( ZMax - ZMin ), 0.0, 1.0) - (bLockBottom ? 0 : 0.5); double Theta = ThetaRadians * T; const double C0 = FMath::Cos(Theta); const double S0 = FMath::Sin(Theta); // apply 2d rotation. const double X = C0 * GizmoPos4[0] - S0 * GizmoPos4[1]; const double Y = S0 * GizmoPos4[0] + C0 * GizmoPos4[1]; GizmoPos4[0] = X; GizmoPos4[1] = Y; // Position in Obj Space double DstPos4[4] = { 0., 0., 0., 0. }; for (int i = 0; i < 4; ++i) { for (int j = 0; j < 4; ++j) { DstPos4[i] += GizmoToObject.M[i][j] * GizmoPos4[j]; } } // set the position ResultMesh->SetVertex(VertexID, FVector3d(DstPos4[0], DstPos4[1], DstPos4[2])); })
```

<a id="sym-675897"></a>

## FTwistMeshOp::CalculateResult::__anondcc7facb0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/MeshSpaceDeformerOps/TwistMeshOp.cpp, строка 50 · function

```
FTwistMeshOp::CalculateResult::__anondcc7facb0102(int32 ElID)
```

Лямбда AST · строки 50–126

```
49 Захват лямбды — [this, Normals, &GizmoToObject, ZMin, ZMax, ThetaRadians]
51 Если (!Normals->IsElement(ElID))
53   Завершает вызов без значения
57 Объявляет — auto VertexID = Normals->GetParentVertex(ElID);
58 Объявляет — const FVector3d& SrcPos = ResultMesh->GetVertex(VertexID);
60 Объявляет — FVector3f SrcNormalF = Normals->GetElement(ElID);
61 Объявляет — FVector3d SrcNormal;
62 Записывает в SrcNormal[0] значение SrcNormalF[0]
62 Записывает в SrcNormal[1] значение SrcNormalF[1]
62 Записывает в SrcNormal[2] значение SrcNormalF[2]
66 Объявляет — const double SrcPos4[4] = { SrcPos[0], SrcPos[1], SrcPos[2], 1.0 };
69 Объявляет — double GizmoPos4[4] = { 0., 0., 0., 0. };
70 Цикл — for (int i = 0; i < 4; ++i)
72   Цикл — for (int j = 0; j < 4; ++j)
74     Обновляет GizmoPos4[i] операцией += с ObjectToGizmo.M[i][j] * SrcPos4[j]
78 Объявляет — FVector3d RotatedNormal(0, 0, 0);
81 Цикл — for (int i = 0; i < 3; ++i)
83   Цикл — for (int j = 0; j < 3; ++j)
85     Обновляет RotatedNormal[i] операцией += с GizmoToObject.M[j][i] * SrcNormal[j]
91 Объявляет — double T = FMath::Clamp((GizmoPos4[2] - ZMin) / (ZMax - ZMin), 0.0, 1.0) - (bLockBottom ? 0 : 0.5);
93 Объявляет — double Theta = ThetaRadians * T;
97 Объявляет — const double C0 = FMath::Cos(Theta);
98 Объявляет — const double S0 = FMath::Sin(Theta);
105 Объявляет — double DthetaDZ = ThetaRadians / (ZMax - ZMin);
106 Если (GizmoPos4[2] > ZMax || GizmoPos4[2] < ZMin)
106   Записывает в DthetaDZ значение 0.
108 Объявляет — FVector3d DstNormal(0., 0., 0.);
109 Записывает в DstNormal[0] значение C0 * RotatedNormal[0] - S0 * RotatedNormal[1]
110 Записывает в DstNormal[1] значение S0 * RotatedNormal[0] + C0 * RotatedNormal[1]
111 Записывает в DstNormal[2] значение DthetaDZ * (GizmoPos4[1] * RotatedNormal[0] - GizmoPos4[0] * RotatedNormal[1]) + RotatedNormal[2]
114 Записывает в RotatedNormal значение FVector3d(0, 0, 0)
115 Цикл — for (int i = 0; i < 3; ++i)
117   Цикл — for (int j = 0; j < 3; ++j)
119     Обновляет RotatedNormal[i] операцией += с ObjectToGizmo.M[j][i] * DstNormal[j]
125 Вызывает Normals->SetElement(ElID, FVector3f(Normalized(RotatedNormal)))
```

<a id="sym-675898"></a>

## FTwistMeshOp::CalculateResult::__anondcc7facb0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/MeshSpaceDeformerOps/TwistMeshOp.cpp, строка 136 · function

```
FTwistMeshOp::CalculateResult::__anondcc7facb0202(int32 VertexID)
```

Лямбда AST · строки 136–187

```
135 Захват лямбды — [this, &GizmoToObject, ZMin, ZMax, ThetaRadians]
137 Если (!ResultMesh->IsVertex(VertexID))
139   Завершает вызов без значения
142 Объявляет — const FVector3d SrcPos = ResultMesh->GetVertex(VertexID);
143 Объявляет — const double SrcPos4[4] = { SrcPos[0], SrcPos[1], SrcPos[2], 1.0 };
146 Объявляет — double GizmoPos4[4] = { 0., 0., 0., 0. };
147 Цикл — for (int i = 0; i < 4; ++i)
149   Цикл — for (int j = 0; j < 4; ++j)
151     Обновляет GizmoPos4[i] операцией += с ObjectToGizmo.M[i][j] * SrcPos4[j]
155 Объявляет — double T = FMath::Clamp( (GizmoPos4[2] - ZMin) / ( ZMax - ZMin ), 0.0, 1.0) - (bLockBottom ? 0 : 0.5);
157 Объявляет — double Theta = ThetaRadians * T;
161 Объявляет — const double C0 = FMath::Cos(Theta);
162 Объявляет — const double S0 = FMath::Sin(Theta);
166 Объявляет — const double X = C0 * GizmoPos4[0] - S0 * GizmoPos4[1];
167 Объявляет — const double Y = S0 * GizmoPos4[0] + C0 * GizmoPos4[1];
169 Записывает в GizmoPos4[0] значение X
170 Записывает в GizmoPos4[1] значение Y
175 Объявляет — double DstPos4[4] = { 0., 0., 0., 0. };
176 Цикл — for (int i = 0; i < 4; ++i)
178   Цикл — for (int j = 0; j < 4; ++j)
180     Обновляет DstPos4[i] операцией += с GizmoToObject.M[i][j] * GizmoPos4[j]
185 Вызывает ResultMesh->SetVertex(VertexID, FVector3d(DstPos4[0], DstPos4[1], DstPos4[2]))
```

<a id="sym-675899"></a>

## FModelingOperatorsModule::StartupModule

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ModelingOperatorsModule.cpp, строка 7 · function

```
void FModelingOperatorsModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-675900"></a>

## FModelingOperatorsModule::ShutdownModule

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ModelingOperatorsModule.cpp, строка 12 · function

```
void FModelingOperatorsModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-675901"></a>

## UE::Geometry::TileConnectedComponents::TileConnectedComponents

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/RecomputeUVsOp.cpp, строка 32 · function

```
UE::Geometry::TileConnectedComponents::TileConnectedComponents(const FMeshConnectedComponents & ConnectedComponentsIn,const FVector2i & TileIn)
```

AST · строки 32–40

```
33 Инициализирует — : ConnectedComponents(ConnectedComponentsIn), Tile(TileIn)
36 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < ConnectedComponents.Num(); ++ComponentIndex)
38   Вызывает TileTids.Append(ConnectedComponents[ComponentIndex].Indices)
```

<a id="sym-675902"></a>

## FRecomputeUVsOp::NormalizeUVAreas

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/RecomputeUVsOp.cpp, строка 49 · function

```
void FRecomputeUVsOp::NormalizeUVAreas(const FDynamicMesh3 & Mesh,FDynamicMeshUVOverlay * Overlay,const TileConnectedComponents & TileComponents,float GlobalScale)
```

AST · строки 49–92

```
51 Объявляет — int32 NumComponents = TileComponents.ConnectedComponents.Num();
53 Вызывает ParallelFor(NumComponents, [&](int32 k) { const TArray<int>& Triangles = TileComponents.ConnectedComponents[k].Indices; TSet<int> UVElements; UVElements.Reserve(Triangles.Num() * 3); double AreaUV = 0; double Area3D = 0; FVector3d Triangle3D[3]; FVector2d TriangleUV[3]; FAxisAlignedBox2d BoundsUV = FAxisAlignedBox2d::Empty(); for (int tid : Triangles) { FIndex3i TriElements = Overlay->GetTriangle(tid); if (!TriElements.Contains(FDynamicMesh3::InvalidID)) { for (int j = 0; j < 3; ++j) { TriangleUV[j] = FVector2d(Overlay->GetElement(TriElements[j])); BoundsUV.Contain(TriangleUV[j]); Triangle3D[j] = Mesh.GetVertex(Overlay->GetParentVertex(TriElements[j])); UVElements.Add(TriElements[j]); } AreaUV += VectorUtil::Area(TriangleUV[0], TriangleUV[1], TriangleUV[2]); Area3D += VectorUtil::Area(Triangle3D[0], Triangle3D[1], Triangle3D[2]); } } double LinearScale = (AreaUV > 0.00001) ? (FMathd::Sqrt(Area3D) / FMathd::Sqrt(AreaUV)) : 1.0; LinearScale = LinearScale * GlobalScale; FVector2d ComponentOrigin = BoundsUV.Center(); for (int elemid : UVElements) { FVector2d UV = FVector2d(Overlay->GetElement(elemid)); UV = (UV - ComponentOrigin) * LinearScale; Overlay->SetElement(elemid, FVector2f(UV)); } })
```

<a id="sym-675903"></a>

## FRecomputeUVsOp::NormalizeUVAreas::__anon4b4f6e070102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/RecomputeUVsOp.cpp, строка 54 · function

```
FRecomputeUVsOp::NormalizeUVAreas::__anon4b4f6e070102(int32 k)
```

Лямбда AST · строки 54–91

```
53 Захват лямбды — [&]
55 Объявляет — const TArray<int>& Triangles = TileComponents.ConnectedComponents[k].Indices;
56 Объявляет — TSet<int> UVElements;
57 Вызывает UVElements.Reserve(Triangles.Num() * 3)
58 Объявляет — double AreaUV = 0;
59 Объявляет — double Area3D = 0;
60 Объявляет — FVector3d Triangle3D[3];
61 Объявляет — FVector2d TriangleUV[3];
62 Объявляет — FAxisAlignedBox2d BoundsUV = FAxisAlignedBox2d::Empty();
64 Перебор — for (int tid : Triangles)
66   Объявляет — FIndex3i TriElements = Overlay->GetTriangle(tid);
67   Если (!TriElements.Contains(FDynamicMesh3::InvalidID))
69     Цикл — for (int j = 0; j < 3; ++j)
71       Записывает в TriangleUV[j] значение FVector2d(Overlay->GetElement(TriElements[j]))
72       Вызывает BoundsUV.Contain(TriangleUV[j])
73       Записывает в Triangle3D[j] значение Mesh.GetVertex(Overlay->GetParentVertex(TriElements[j]))
74       Вызывает UVElements.Add(TriElements[j])
76     Обновляет AreaUV операцией += с VectorUtil::Area(TriangleUV[0], TriangleUV[1], TriangleUV[2])
77     Обновляет Area3D операцией += с VectorUtil::Area(Triangle3D[0], Triangle3D[1], Triangle3D[2])
81 Объявляет — double LinearScale = (AreaUV > 0.00001) ? (FMathd::Sqrt(Area3D) / FMathd::Sqrt(AreaUV)) : 1.0;
82 Записывает в LinearScale значение LinearScale * GlobalScale
83 Объявляет — FVector2d ComponentOrigin = BoundsUV.Center();
85 Перебор — for (int elemid : UVElements)
87   Объявляет — FVector2d UV = FVector2d(Overlay->GetElement(elemid));
88   Записывает в UV значение (UV - ComponentOrigin) * LinearScale
89   Вызывает Overlay->SetElement(elemid, FVector2f(UV))
```

<a id="sym-675904"></a>

## FRecomputeUVsOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/RecomputeUVsOp.cpp, строка 95 · function

```
void FRecomputeUVsOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 95–115

```
97 Записывает в NewResultInfo значение FGeometryResult(EGeometryResultType::InProgress)
98 Объявляет — bool bOK = false;
100 Если (IsValid())
102   Если (bMergingOptimization)
104     Записывает в bOK значение CalculateResult_RegionOptimization(Progress)
106   Иначе
108     Записывает в bOK значение CalculateResult_Basic(Progress)
112 Вызывает NewResultInfo.SetSuccess(bOK, Progress)
113 Вызывает SetResultInfo(NewResultInfo)
```

<a id="sym-675905"></a>

## FRecomputeUVsOp::CollectIslandComponentsPerTile

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/RecomputeUVsOp.cpp, строка 117 · function

```
void FRecomputeUVsOp::CollectIslandComponentsPerTile(const FDynamicMeshUVOverlay & UVOverlay,TArray<TileConnectedComponents> & ComponentsPerTile,bool & bUseExistingUVTopology)
```

AST · строки 117–213

```
119 Записывает в bUseExistingUVTopology значение false
120 Вызывает ComponentsPerTile.Empty()
122 Объявляет — TArray<FVector2i> Tiles;
123 Объявляет — TArray<TUniquePtr<TArray<int32>>> TileTids;
125 Если (bUDIMsEnabled)
127   Объявляет — TOptional<TArray<int32>> SelectionArray;
128   Если (Selection.IsSet())
130     Записывает в SelectionArray значение Selection.GetValue().Array()
132   Объявляет — FDynamicMeshUDIMClassifier TileClassifier(&UVOverlay, SelectionArray);
134   Записывает в Tiles значение TileClassifier.ActiveTiles()
135   Перебор — for (const FVector2i& Tile : Tiles)
137     Вызывает TileTids.Emplace(MakeUnique<TArray<int32>>(TileClassifier.TidsForTile(Tile)))
140 Иначе
142   Если (Selection.IsSet())
144     Вызывает Tiles.Add({ 0,0 })
145     Вызывает TileTids.Emplace(MakeUnique<TArray<int32>>(Selection.GetValue().Array()))
147   Иначе
149     Вызывает Tiles.Add({ 0,0 })
150     Вызывает TileTids.Add(nullptr)
154 Цикл — for (int32 TileIndex = 0; TileIndex < Tiles.Num(); ++TileIndex)
156   Объявляет — FMeshConnectedComponents ConnectedComponents(ResultMesh.Get());
157   Если (IslandMode == ERecomputeUVsIslandMode::PolyGroups)
159     Если (InputGroups != nullptr)
161       Если (TileTids[TileIndex])
163         Вызывает ConnectedComponents.FindConnectedTriangles(*TileTids[TileIndex], [this](int32 CurTri, int32 NbrTri) { return InputGroups->GetTriangleGroup(CurTri) == InputGroups->GetTriangleGroup(NbrTri); })
167       Иначе
169         Вызывает ConnectedComponents.FindConnectedTriangles([this](int32 CurTri, int32 NbrTri) { return InputGroups->GetTriangleGroup(CurTri) == InputGroups->GetTriangleGroup(NbrTri); })
174     Иначе
176       Если (TileTids[TileIndex])
178         Вызывает ConnectedComponents.FindConnectedTriangles(*TileTids[TileIndex], [this](int32 CurTri, int32 NbrTri) { return ResultMesh->GetTriangleGroup(CurTri) == ResultMesh->GetTriangleGroup(NbrTri); })
182       Иначе
184         Вызывает ConnectedComponents.FindConnectedTriangles([this](int32 CurTri, int32 NbrTri) { return ResultMesh->GetTriangleGroup(CurTri) == ResultMesh->GetTriangleGroup(NbrTri); })
190   Иначе
192     Если (TileTids[TileIndex])
194       Вызывает ConnectedComponents.FindConnectedTriangles(*TileTids[TileIndex], [&](int32 Triangle0, int32 Triangle1) { return UVOverlay.AreTrianglesConnected(Triangle0, Triangle1); })
198     Иначе
200       Вызывает ConnectedComponents.FindConnectedTriangles([&](int32 Triangle0, int32 Triangle1) { return UVOverlay.AreTrianglesConnected(Triangle0, Triangle1); })
205     Записывает в bUseExistingUVTopology значение true
208   Если (!ConnectedComponents.Components.IsEmpty())
210     Вызывает ComponentsPerTile.Emplace(ConnectedComponents, Tiles[TileIndex])
```

<a id="sym-675906"></a>

## FRecomputeUVsOp::CollectIslandComponentsPerTile::__anon4b4f6e070202

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/RecomputeUVsOp.cpp, строка 163 · function

```
FRecomputeUVsOp::CollectIslandComponentsPerTile::__anon4b4f6e070202(int32 CurTri, int32 NbrTri)
```

Лямбда AST · строки 163–165

```
163 Захват лямбды — [this]
164 Возвращает InputGroups->GetTriangleGroup(CurTri) == InputGroups->GetTriangleGroup(NbrTri)
```

<a id="sym-675907"></a>

## FRecomputeUVsOp::CollectIslandComponentsPerTile::__anon4b4f6e070302

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/RecomputeUVsOp.cpp, строка 169 · function

```
FRecomputeUVsOp::CollectIslandComponentsPerTile::__anon4b4f6e070302(int32 CurTri, int32 NbrTri)
```

Лямбда AST · строки 169–171

```
169 Захват лямбды — [this]
170 Возвращает InputGroups->GetTriangleGroup(CurTri) == InputGroups->GetTriangleGroup(NbrTri)
```

<a id="sym-675908"></a>

## FRecomputeUVsOp::CollectIslandComponentsPerTile::__anon4b4f6e070402

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/RecomputeUVsOp.cpp, строка 178 · function

```
FRecomputeUVsOp::CollectIslandComponentsPerTile::__anon4b4f6e070402(int32 CurTri, int32 NbrTri)
```

Лямбда AST · строки 178–180

```
178 Захват лямбды — [this]
179 Возвращает ResultMesh->GetTriangleGroup(CurTri) == ResultMesh->GetTriangleGroup(NbrTri)
```

<a id="sym-675909"></a>

## FRecomputeUVsOp::CollectIslandComponentsPerTile::__anon4b4f6e070502

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/RecomputeUVsOp.cpp, строка 184 · function

```
FRecomputeUVsOp::CollectIslandComponentsPerTile::__anon4b4f6e070502(int32 CurTri, int32 NbrTri)
```

Лямбда AST · строки 184–186

```
184 Захват лямбды — [this]
185 Возвращает ResultMesh->GetTriangleGroup(CurTri) == ResultMesh->GetTriangleGroup(NbrTri)
```

<a id="sym-675910"></a>

## FRecomputeUVsOp::CollectIslandComponentsPerTile::__anon4b4f6e070602

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/RecomputeUVsOp.cpp, строка 194 · function

```
FRecomputeUVsOp::CollectIslandComponentsPerTile::__anon4b4f6e070602(int32 Triangle0, int32 Triangle1)
```

Лямбда AST · строки 194–196

```
194 Захват лямбды — [&]
195 Возвращает UVOverlay.AreTrianglesConnected(Triangle0, Triangle1)
```

<a id="sym-675911"></a>

## FRecomputeUVsOp::CollectIslandComponentsPerTile::__anon4b4f6e070702

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/RecomputeUVsOp.cpp, строка 200 · function

```
FRecomputeUVsOp::CollectIslandComponentsPerTile::__anon4b4f6e070702(int32 Triangle0, int32 Triangle1)
```

Лямбда AST · строки 200–202

```
200 Захват лямбды — [&]
201 Возвращает UVOverlay.AreTrianglesConnected(Triangle0, Triangle1)
```

<a id="sym-675912"></a>

## FRecomputeUVsOp::CalculateResult_Basic

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/RecomputeUVsOp.cpp, строка 215 · function

```
bool FRecomputeUVsOp::CalculateResult_Basic(FProgressCancel * Progress)
```

AST · строки 215–390

```
217 Если (!InputMesh.IsValid())
219   Возвращает false
222 Записывает в ResultMesh значение MakeUnique<FDynamicMesh3>(*InputMesh)
224 Объявляет — FDynamicMesh3* BaseMesh = ResultMesh.Get();
225 Объявляет — FDynamicMeshUVEditor UVEditor(BaseMesh, UVLayer, true);
226 Объявляет — FDynamicMeshUVOverlay* UseOverlay = UVEditor.GetOverlay();
227 Если (ensure(UseOverlay != nullptr) == false)
229   Возвращает false
232 Если (Progress && Progress->Cancelled())
234   Возвращает false
238 Объявляет — bool bUseExistingUVTopology = false;
239 Объявляет — TArray< TileConnectedComponents > ComponentsPerTile;
240 Вызывает CollectIslandComponentsPerTile(*UseOverlay, ComponentsPerTile, bUseExistingUVTopology)
242 Если (Progress && Progress->Cancelled())
244   Возвращает false
248 Перебор — for (TileConnectedComponents& TileComponents : ComponentsPerTile)
250   Объявляет — int32 NumComponents = TileComponents.ConnectedComponents.Num();
251   Объявляет — TArray<bool> bComponentSolved;
252   Вызывает bComponentSolved.Init(false, NumComponents)
253   Объявляет — int32 SuccessCount = 0;
254   Объявляет — TArray<FAxisAlignedBox2f> PerComponentBoundingBoxes;
255   Вызывает PerComponentBoundingBoxes.SetNum(NumComponents)
258   Цикл — for (int32 k = 0; k < NumComponents; ++k)
260     Объявляет — const TArray<int32>& ComponentTris = TileComponents.ConnectedComponents[k].Indices;
262     Объявляет — FAxisAlignedBox2f& UVBounds = PerComponentBoundingBoxes[k];
263     Если (bPackToOriginalBounds)
265       Перебор — for (int32 tid : ComponentTris)
267         Если (UseOverlay->IsSetTriangle(tid))
269           Объявляет — FIndex3i UVTri = UseOverlay->GetTriangle(tid);
270           Объявляет — FVector2f U = UseOverlay->GetElement(UVTri.A);
271           Объявляет — FVector2f V = UseOverlay->GetElement(UVTri.B);
272           Объявляет — FVector2f W = UseOverlay->GetElement(UVTri.C);
273           Вызывает UVBounds.Contain(U)
273           Вызывает UVBounds.Contain(V)
273           Вызывает UVBounds.Contain(W)
278     Записывает в bComponentSolved[k] значение false
279     Выбор ветви — switch (UnwrapType)
281       Ветка ERecomputeUVsUnwrapType::ExpMap
283         Объявляет — FDynamicMeshUVEditor::FExpMapOptions Options;
284         Записывает в Options.NormalSmoothingRounds значение this->NormalSmoothingRounds
285         Записывает в Options.NormalSmoothingAlpha значение this->NormalSmoothingAlpha
286         Записывает в bComponentSolved[k] значение UVEditor.SetTriangleUVsFromExpMap(ComponentTris, Options)
288         Выходит из ближайшего цикла или switch — break;
290       Ветка ERecomputeUVsUnwrapType::ConformalFreeBoundary
291         Записывает в bComponentSolved[k] значение UVEditor.SetTriangleUVsFromFreeBoundaryConformal(ComponentTris, bUseExistingUVTopology)
292         Если (bComponentSolved[k])
294           Вызывает UVEditor.ScaleUVAreaTo3DArea(ComponentTris, true)
296         Выходит из ближайшего цикла или switch — break;
297       Ветка ERecomputeUVsUnwrapType::SpectralConformal
299         Записывает в bComponentSolved[k] значение UVEditor.SetTriangleUVsFromFreeBoundarySpectralConformal(ComponentTris, bUseExistingUVTopology, bPreserveIrregularity)
300         Если (bComponentSolved[k])
302           Вызывает UVEditor.ScaleUVAreaTo3DArea(ComponentTris, true)
304         Выходит из ближайшего цикла или switch — break;
308     Если (bComponentSolved[k])
310       Операция — SuccessCount++
313     Если (Progress && Progress->Cancelled())
315       Возвращает false
320   Если (bAutoRotate)
322     Вызывает ParallelFor(NumComponents, [&](int32 k) { if (Progress && Progress->Cancelled()) { return; } if (bComponentSolved[k]) { const TArray<int32>& ComponentTris = TileComponents.ConnectedComponents[k].Indices; UVEditor.AutoOrientUVArea(ComponentTris); }; })
335   Если (Progress && Progress->Cancelled())
337     Возвращает false
340   Если (bPackToOriginalBounds)
342     Вызывает ParallelFor(NumComponents, [&](int32 k) { if (Progress && Progress->Cancelled()) { return; } if (bComponentSolved[k]) { const TArray<int32>& ComponentTris = TileComponents.ConnectedComponents[k].Indices; const FAxisAlignedBox2f& UVBounds = PerComponentBoundingBoxes[k]; UVEditor.ScaleUVAreaToBoundingBox(ComponentTris, UVBounds, true, true); } })
356   Если (Progress && Progress->Cancelled())
358     Возвращает false
361   Если (bNormalizeAreas)
364     Вызывает NormalizeUVAreas(*ResultMesh, UseOverlay, TileComponents, AreaScaling)
367   Если (Progress && Progress->Cancelled())
369     Возвращает false
372   Если (bPackUVs && ensure(TileComponents.TileTids.Num() > 0))
374     Объявляет — bool bPackingSuccess = UVEditor.UDIMPack(PackingTextureResolution, PackingGutterWidth, TileComponents.Tile, &TileComponents.TileTids);
375     Если (!bPackingSuccess)
377       Вызывает NewResultInfo.AddError(FGeometryError(0, LOCTEXT("IslandPackingFailed", "Failed to pack UV islands")))
378       Возвращает false
382   Если (Progress && Progress->Cancelled())
384     Возвращает false
389 Возвращает true
```

<a id="sym-675913"></a>

## FRecomputeUVsOp::CalculateResult_Basic::__anon4b4f6e070802

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/RecomputeUVsOp.cpp, строка 323 · function

```
FRecomputeUVsOp::CalculateResult_Basic::__anon4b4f6e070802(int32 k)
```

Лямбда AST · строки 323–333

```
322 Захват лямбды — [&]
324 Если (Progress && Progress->Cancelled())
326   Завершает вызов без значения
328 Если (bComponentSolved[k])
330   Объявляет — const TArray<int32>& ComponentTris = TileComponents.ConnectedComponents[k].Indices;
331   Вызывает UVEditor.AutoOrientUVArea(ComponentTris)
332 Операция — ;
```

<a id="sym-675914"></a>

## FRecomputeUVsOp::CalculateResult_Basic::__anon4b4f6e070902

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/RecomputeUVsOp.cpp, строка 343 · function

```
FRecomputeUVsOp::CalculateResult_Basic::__anon4b4f6e070902(int32 k)
```

Лямбда AST · строки 343–354

```
342 Захват лямбды — [&]
344 Если (Progress && Progress->Cancelled())
346   Завершает вызов без значения
348 Если (bComponentSolved[k])
350   Объявляет — const TArray<int32>& ComponentTris = TileComponents.ConnectedComponents[k].Indices;
351   Объявляет — const FAxisAlignedBox2f& UVBounds = PerComponentBoundingBoxes[k];
352   Вызывает UVEditor.ScaleUVAreaToBoundingBox(ComponentTris, UVBounds, true, true)
```

<a id="sym-675915"></a>

## FRecomputeUVsOp::CalculateResult_RegionOptimization

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/RecomputeUVsOp.cpp, строка 397 · function

```
bool FRecomputeUVsOp::CalculateResult_RegionOptimization(FProgressCancel * Progress)
```

AST · строки 397–512

```
399 Если (!InputMesh.IsValid())
401   Возвращает false
404 Записывает в ResultMesh значение MakeUnique<FDynamicMesh3>(*InputMesh)
406 Объявляет — FDynamicMesh3* BaseMesh = ResultMesh.Get();
407 Объявляет — FDynamicMeshUVEditor UVEditor(BaseMesh, UVLayer, true);
408 Объявляет — FDynamicMeshUVOverlay* UseOverlay = UVEditor.GetOverlay();
409 Если (ensure(UseOverlay != nullptr) == false)
411   Возвращает false
414 Если (Progress && Progress->Cancelled())
416   Возвращает false
420 Объявляет — bool bUseExistingUVTopology = false;
421 Объявляет — TArray< TileConnectedComponents > ComponentsPerTile;
422 Вызывает CollectIslandComponentsPerTile(*UseOverlay, ComponentsPerTile, bUseExistingUVTopology)
424 Если (Progress && Progress->Cancelled())
426   Возвращает false
429 Перебор — for (TileConnectedComponents& TileComponents : ComponentsPerTile)
431   Объявляет — FPatchBasedMeshUVGenerator UVGenerator;
432   Записывает в UVGenerator.MergingThreshold значение this->MergingThreshold
433   Записывает в UVGenerator.CompactnessThreshold значение this->CompactnessThreshold
434   Записывает в UVGenerator.MaxNormalDeviationDeg значение this->MaxNormalDeviationDeg
435   Записывает в UVGenerator.NormalSmoothingRounds значение this->NormalSmoothingRounds
436   Записывает в UVGenerator.NormalSmoothingAlpha значение this->NormalSmoothingAlpha
438   Объявляет — TArray<TArray<int32>> UVIslandTriangleSets;
439   Объявляет — bool bIslandsOK = UVGenerator.ComputeIslandsByRegionMerging(*BaseMesh, *UseOverlay, TileComponents.ConnectedComponents, UVIslandTriangleSets, Progress);
441   Если (bIslandsOK == false)
443     Вызывает NewResultInfo.AddError(FGeometryError(0, LOCTEXT("IslandMergingFailed", "Failed to merge UV islands")))
444     Возвращает false
447   Если (Progress && Progress->Cancelled())
449     Возвращает false
452   Объявляет — TArray<bool> bIslandUVsValid;
453   Объявляет — int32 NumSolvesFailed = UVGenerator.ComputeUVsFromTriangleSets(*BaseMesh, *UseOverlay, UVIslandTriangleSets, bIslandUVsValid, Progress);
454   Если (NumSolvesFailed > 0)
456     Вызывает NewResultInfo.AddWarning(FGeometryWarning(0, LOCTEXT("PartialSolvesFailed", "Failed to compute UVs for some UV islands")))
459   Если (Progress && Progress->Cancelled())
461     Возвращает false
464   Если (bAutoRotate)
466     Вызывает ParallelFor(UVIslandTriangleSets.Num(), [&](int32 k) { if (Progress && Progress->Cancelled()) { return; } if (bIslandUVsValid[k]) { UVEditor.AutoOrientUVArea(UVIslandTriangleSets[k]); } })
478   Если (Progress && Progress->Cancelled())
480     Возвращает false
483   Если (bNormalizeAreas)
486     Вызывает NormalizeUVAreas(*ResultMesh, UseOverlay, TileComponents, AreaScaling)
490   Если (Progress && Progress->Cancelled())
492     Возвращает false
495   Если (bPackUVs)
497     Объявляет — bool bPackingSuccess = UVEditor.UDIMPack(PackingTextureResolution, PackingGutterWidth, TileComponents.Tile, &TileComponents.TileTids);
498     Если (!bPackingSuccess)
500       Вызывает NewResultInfo.AddError(FGeometryError(0, LOCTEXT("IslandPackingFailed", "Failed to pack UV islands")))
501       Возвращает false
505   Если (Progress && Progress->Cancelled())
507     Возвращает false
511 Возвращает true
```

<a id="sym-675916"></a>

## FRecomputeUVsOp::CalculateResult_RegionOptimization::__anon4b4f6e070a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/RecomputeUVsOp.cpp, строка 467 · function

```
FRecomputeUVsOp::CalculateResult_RegionOptimization::__anon4b4f6e070a02(int32 k)
```

Лямбда AST · строки 467–476

```
466 Захват лямбды — [&]
468 Если (Progress && Progress->Cancelled())
470   Завершает вызов без значения
472 Если (bIslandUVsValid[k])
474   Вызывает UVEditor.AutoOrientUVArea(UVIslandTriangleSets[k])
```

<a id="sym-675917"></a>

## FRecomputeUVsOp::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/RecomputeUVsOp.cpp, строка 514 · function

```
bool FRecomputeUVsOp::IsValid() const
```

AST · строки 514–523

```
516 Если (bPackToOriginalBounds && (bMergingOptimization || IslandMode == ERecomputeUVsIslandMode::PolyGroups))
519   Возвращает false
522 Возвращает true
```

<a id="sym-675918"></a>

## URecomputeUVsOpFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/RecomputeUVsOp.cpp, строка 531 · function

```
TUniquePtr<FDynamicMeshOperator> URecomputeUVsOpFactory::MakeNewOperator()
```

AST · строки 531–601

```
533 Объявляет — TUniquePtr<FRecomputeUVsOp> RecomputeUVsOp = MakeUnique<FRecomputeUVsOp>();
535 Записывает в RecomputeUVsOp->InputMesh значение OriginalMesh
536 Записывает в RecomputeUVsOp->InputGroups значение InputGroups
537 Записывает в RecomputeUVsOp->UVLayer значение GetSelectedUVChannel()
539 Записывает в RecomputeUVsOp->IslandMode значение static_cast<ERecomputeUVsIslandMode>(Settings->IslandGeneration)
541 Выбор ветви — switch (Settings->UnwrapType)
543   Ветка ERecomputeUVsPropertiesUnwrapType::ExpMap
544     Записывает в RecomputeUVsOp->UnwrapType значение ERecomputeUVsUnwrapType::ExpMap
545     Записывает в RecomputeUVsOp->bMergingOptimization значение false
546     Выходит из ближайшего цикла или switch — break;
547   Ветка ERecomputeUVsPropertiesUnwrapType::Conformal
548     Записывает в RecomputeUVsOp->UnwrapType значение ERecomputeUVsUnwrapType::ConformalFreeBoundary
549     Записывает в RecomputeUVsOp->bMergingOptimization значение false
550     Выходит из ближайшего цикла или switch — break;
551   Ветка ERecomputeUVsPropertiesUnwrapType::IslandMerging
552     Записывает в RecomputeUVsOp->UnwrapType значение ERecomputeUVsUnwrapType::ExpMap
553     Записывает в RecomputeUVsOp->bMergingOptimization значение true
554     Выходит из ближайшего цикла или switch — break;
555   Ветка ERecomputeUVsPropertiesUnwrapType::SpectralConformal
556     Записывает в RecomputeUVsOp->UnwrapType значение ERecomputeUVsUnwrapType::SpectralConformal
557     Записывает в RecomputeUVsOp->bMergingOptimization значение false
558     Выходит из ближайшего цикла или switch — break;
561 Записывает в RecomputeUVsOp->bAutoRotate значение (Settings->AutoRotation == ERecomputeUVsToolOrientationMode::MinBounds)
563 Записывает в RecomputeUVsOp->NormalSmoothingRounds значение Settings->SmoothingSteps
564 Записывает в RecomputeUVsOp->NormalSmoothingAlpha значение Settings->SmoothingAlpha
566 Записывает в RecomputeUVsOp->bPreserveIrregularity значение Settings->bPreserveIrregularity
568 Записывает в RecomputeUVsOp->MergingThreshold значение Settings->MergingDistortionThreshold
569 Записывает в RecomputeUVsOp->MaxNormalDeviationDeg значение Settings->MergingAngleThreshold
571 Записывает в RecomputeUVsOp->bPackUVs значение false
572 Записывает в RecomputeUVsOp->bNormalizeAreas значение false
573 Записывает в RecomputeUVsOp->bUDIMsEnabled значение Settings->bEnableUDIMLayout
575 Выбор ветви — switch (Settings->LayoutType)
577   Ветка ERecomputeUVsPropertiesLayoutType::None
578     Выходит из ближайшего цикла или switch — break;
579   Ветка ERecomputeUVsPropertiesLayoutType::Repack
580     Записывает в RecomputeUVsOp->bPackUVs значение true
581     Записывает в RecomputeUVsOp->PackingTextureResolution значение Settings->TextureResolution
582     Выходит из ближайшего цикла или switch — break;
583   Ветка ERecomputeUVsPropertiesLayoutType::NormalizeToExistingBounds
584     Записывает в RecomputeUVsOp->bPackToOriginalBounds значение true
585     Записывает в RecomputeUVsOp->bPackUVs значение false
586     Записывает в RecomputeUVsOp->bNormalizeAreas значение false
587     Выходит из ближайшего цикла или switch — break;
588   Ветка ERecomputeUVsPropertiesLayoutType::NormalizeToBounds
589     Записывает в RecomputeUVsOp->bNormalizeAreas значение true
590     Записывает в RecomputeUVsOp->AreaScaling значение Settings->NormalizeScale / static_cast<float>(OriginalMesh->GetBounds().MaxDim())
591     Выходит из ближайшего цикла или switch — break;
592   Ветка ERecomputeUVsPropertiesLayoutType::NormalizeToWorld
593     Записывает в RecomputeUVsOp->bNormalizeAreas значение true
594     Записывает в RecomputeUVsOp->AreaScaling значение Settings->NormalizeScale
597 Вызывает RecomputeUVsOp->SetTransform(TargetTransform)
598 Записывает в RecomputeUVsOp->Selection значение Selection
600 Возвращает RecomputeUVsOp
```

<a id="sym-675919"></a>

## UVTexelDensityOpLocals::ExternalUVToInternalUV

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/TexelDensityOp.cpp, строка 21 · function

```
FVector2f UVTexelDensityOpLocals::ExternalUVToInternalUV(const FVector2f & UV)
```

Возвращает результат FVector2f с аргументами UV.X, 1 - UV.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает FVector2f(UV.X, 1 - UV.Y)
```

<a id="sym-675920"></a>

## UVTexelDensityOpLocals::InternalUVToExternalUV

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/TexelDensityOp.cpp, строка 26 · function

```
FVector2f UVTexelDensityOpLocals::InternalUVToExternalUV(const FVector2f & UV)
```

Возвращает результат FVector2f с аргументами UV.X, 1 - UV.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FVector2f(UV.X, 1 - UV.Y)
```

<a id="sym-675921"></a>

## UVTexelDensityOpLocals::TileConnectedComponents::TileConnectedComponents

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/TexelDensityOp.cpp, строка 33 · function

```
UVTexelDensityOpLocals::TileConnectedComponents::TileConnectedComponents(const FMeshConnectedComponents & ConnectedComponentsIn,const FVector2i & TileIn)
```

AST · строки 33–41

```
34 Инициализирует — : ConnectedComponents(ConnectedComponentsIn), Tile(TileIn)
37 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < ConnectedComponents.Num(); ++ComponentIndex)
39   Вызывает TileTids.Append(ConnectedComponents[ComponentIndex].Indices)
```

<a id="sym-675922"></a>

## UVTexelDensityOpLocals::CollectIslandComponentsPerTile

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/TexelDensityOp.cpp, строка 48 · function

```
void UVTexelDensityOpLocals::CollectIslandComponentsPerTile(const FDynamicMesh3 & Mesh,const FDynamicMeshUVOverlay & UVOverlay,TOptional<TSet<int32>> & Selection,TArray<TileConnectedComponents> & ComponentsPerTile,bool bUDIMsEnabled)
```

AST · строки 48–111

```
51 Вызывает ComponentsPerTile.Empty()
53 Объявляет — TArray<FVector2i> Tiles;
54 Объявляет — TArray<TUniquePtr<TArray<int32>>> TileTids;
56 Если (bUDIMsEnabled)
58   Объявляет — TOptional<TArray<int32>> SelectionArray;
59   Если (Selection.IsSet())
61     Записывает в SelectionArray значение Selection.GetValue().Array()
63   Объявляет — FDynamicMeshUDIMClassifier TileClassifier(&UVOverlay, SelectionArray);
65   Записывает в Tiles значение TileClassifier.ActiveTiles()
66   Перебор — for (const FVector2i& Tile : Tiles)
68     Вызывает TileTids.Emplace(MakeUnique<TArray<int32>>(TileClassifier.TidsForTile(Tile)))
71 Иначе
73   Если (Selection.IsSet())
75     Вызывает Tiles.Add({ 0,0 })
76     Вызывает TileTids.Emplace(MakeUnique<TArray<int32>>(Selection.GetValue().Array()))
78   Иначе
80     Вызывает Tiles.Add({ 0,0 })
81     Вызывает TileTids.Emplace(MakeUnique<TArray<int32>>())
82     Вызывает TileTids[0]->Reserve(Mesh.TriangleCount())
83     Перебор — for (int32 Tid : Mesh.TriangleIndicesItr())
85       Вызывает TileTids[0]->Add(Tid)
90 Цикл — for (int32 TileIndex = 0; TileIndex < Tiles.Num(); ++TileIndex)
92   Объявляет — FMeshConnectedComponents ConnectedComponents(&Mesh);
93   Если (TileTids[TileIndex])
95     Вызывает ConnectedComponents.FindConnectedTriangles(*TileTids[TileIndex], [&](int32 Triangle0, int32 Triangle1) { return UVOverlay.AreTrianglesConnected(Triangle0, Triangle1); })
99   Иначе
101     Вызывает ConnectedComponents.FindConnectedTriangles([&](int32 Triangle0, int32 Triangle1) { return UVOverlay.AreTrianglesConnected(Triangle0, Triangle1); })
106   Если (!ConnectedComponents.Components.IsEmpty())
108     Вызывает ComponentsPerTile.Emplace(ConnectedComponents, Tiles[TileIndex])
```

<a id="sym-675923"></a>

## UVTexelDensityOpLocals::CollectIslandComponentsPerTile::__anon87f6b5970102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/TexelDensityOp.cpp, строка 95 · function

```
UVTexelDensityOpLocals::CollectIslandComponentsPerTile::__anon87f6b5970102(int32 Triangle0, int32 Triangle1)
```

Лямбда AST · строки 95–97

```
95 Захват лямбды — [&]
96 Возвращает UVOverlay.AreTrianglesConnected(Triangle0, Triangle1)
```

<a id="sym-675924"></a>

## UVTexelDensityOpLocals::CollectIslandComponentsPerTile::__anon87f6b5970202

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/TexelDensityOp.cpp, строка 101 · function

```
UVTexelDensityOpLocals::CollectIslandComponentsPerTile::__anon87f6b5970202(int32 Triangle0, int32 Triangle1)
```

Лямбда AST · строки 101–103

```
101 Захват лямбды — [&]
102 Возвращает UVOverlay.AreTrianglesConnected(Triangle0, Triangle1)
```

<a id="sym-675925"></a>

## UUVEditorTexelDensitySettings::InSamplingMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/TexelDensityOp.cpp, строка 114 · function

```
bool UUVEditorTexelDensitySettings::InSamplingMode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 114–117

```
116 Возвращает true
```

<a id="sym-675926"></a>

## FUVEditorTexelDensityOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/TexelDensityOp.cpp, строка 120 · function

```
void FUVEditorTexelDensityOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–123

```
122 Записывает в ResultTransform значение Transform
```

<a id="sym-675927"></a>

## FUVEditorTexelDensityOp::ScaleMeshSubRegionByDensity

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/TexelDensityOp.cpp, строка 126 · function

```
void FUVEditorTexelDensityOp::ScaleMeshSubRegionByDensity(FDynamicMeshUVOverlay * UVLayer,const TArray<int32> & Tids,TSet<int32> & UVElements,int32 TileResolution)
```

AST · строки 126–152

```
128 Объявляет — double AverageTidTexelDensity = 0.0;
129 Объявляет — int SetTriangleCount = 0;
130 Перебор — for (int Tid : Tids)
132   Если (ResultMesh->Attributes()->GetUVLayer(UVLayerIndex)->IsSetTriangle(Tid))
134     Обновляет AverageTidTexelDensity операцией += с FUVMetrics::TexelDensity(*ResultMesh, UVLayerIndex, Tid, TileResolution)
135     Операция — SetTriangleCount++
138 Если (SetTriangleCount)
140   Обновляет AverageTidTexelDensity операцией /= с SetTriangleCount
143 Объявляет — double TargetTexelDensity = (double)TargetPixelCountMeasurement / TargetWorldSpaceMeasurement;
144 Объявляет — double RequiredGlobalScaleFactor = TargetTexelDensity / AverageTidTexelDensity;
146 Перебор — for (int ElementID : UVElements)
148   Объявляет — FVector2f UV = UVTexelDensityOpLocals::InternalUVToExternalUV(UVLayer->GetElement(ElementID));
149   Записывает в UV значение (UV * RequiredGlobalScaleFactor)
150   Вызывает UVLayer->SetElement(ElementID, UVTexelDensityOpLocals::ExternalUVToInternalUV(UV))
```

<a id="sym-675928"></a>

## FUVEditorTexelDensityOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/TexelDensityOp.cpp, строка 156 · function

```
void FUVEditorTexelDensityOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 156–318

```
158 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVLayoutOp_CalculateResult)
160 Если (Progress && Progress->Cancelled())
162   Завершает вызов без значения
164 Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, true)
166 Если (!ensureMsgf(ResultMesh->HasAttributes(), TEXT("Attributes not found on mesh? Conversion should always create them, so this operator should not need to do so.")))
168   Вызывает ResultMesh->EnableAttributes()
171 Если (Progress && Progress->Cancelled())
173   Завершает вызов без значения
177 Объявляет — int UVLayerInput = UVLayerIndex;
178 Объявляет — FDynamicMeshUVOverlay* UseUVLayer = ResultMesh->Attributes()->GetUVLayer(UVLayerInput);
181 Если (Progress && Progress->Cancelled())
183   Завершает вызов без значения
186 Если (bMaintainOriginatingUDIM)
188   Объявляет — TArray<UVTexelDensityOpLocals::TileConnectedComponents> TileComponents;
189   Вызывает UVTexelDensityOpLocals::CollectIslandComponentsPerTile(*ResultMesh, *ResultMesh->Attributes()->GetUVLayer(UVLayerIndex), Selection, TileComponents, true)
191   Перебор — for (UVTexelDensityOpLocals::TileConnectedComponents Tile : TileComponents)
193     Объявляет — FVector2i TileIndex = Tile.Tile;
194     Объявляет — float TileResolution = TextureResolution;
195     Если (TextureResolutionPerUDIM.IsSet() && TileIndex.X >= 0 && TileIndex.X <= UE::TextureUtilitiesCommon::UDIM_Max_X && TileIndex.Y >= 0 && TileIndex.Y <= UE::TextureUtilitiesCommon::UDIM_Max_Y)
199       Объявляет — const int32 TileID = UE::TextureUtilitiesCommon::GetUDIMIndex(TileIndex.X, TileIndex.Y);
200       Записывает в TileResolution значение TextureResolutionPerUDIM.GetValue().FindOrAdd(TileID, this->TextureResolution)
203     Объявляет — TSet<int32> ElementsToMove;
204     Вызывает ElementsToMove.Reserve(Tile.TileTids.Num() * 3)
205     Перебор — for (int Tid : Tile.TileTids)
207       Объявляет — FIndex3i Elements = UseUVLayer->GetTriangle(Tid);
208       Вызывает ElementsToMove.Add(Elements[0])
209       Вызывает ElementsToMove.Add(Elements[1])
210       Вызывает ElementsToMove.Add(Elements[2])
213     Перебор — for (int32 Element : ElementsToMove)
215       Объявляет — FVector2f UV = UVTexelDensityOpLocals::InternalUVToExternalUV(UseUVLayer->GetElement(Element));
216       Записывает в UV значение UV - FVector2f(TileIndex)
217       Вызывает UseUVLayer->SetElement(Element, UVTexelDensityOpLocals::ExternalUVToInternalUV(UV))
221     Объявляет — FDynamicMeshUVPacker Packer(UseUVLayer, MakeUnique<TArray<int32>>(Tile.TileTids));
222     Записывает в Packer.TextureResolution значение TileResolution
223     Вызывает ExecutePacker(Packer)
224     Если (Progress && Progress->Cancelled())
226       Завершает вызов без значения
229     Если (TexelDensityMode == EUVTexelDensityOpModes::ScaleGlobal)
231       Вызывает ScaleMeshSubRegionByDensity(UseUVLayer, Tile.TileTids, ElementsToMove, TileResolution)
234     Если (TexelDensityMode == EUVTexelDensityOpModes::ScaleIslands)
236       Цикл — for (int32 ComponentIndex = 0; ComponentIndex < Tile.ConnectedComponents.Components.Num(); ComponentIndex++)
238         Объявляет — const TArray<int32>& ComponentTids = Tile.ConnectedComponents.Components[ComponentIndex].Indices;
240         Объявляет — TSet<int32> ComponentElementsToMove;
241         Вызывает ComponentElementsToMove.Reserve(ComponentTids.Num() * 3)
242         Перебор — for (int Tid : ComponentTids)
244           Объявляет — FIndex3i Elements = UseUVLayer->GetTriangle(Tid);
245           Вызывает ComponentElementsToMove.Add(Elements[0])
246           Вызывает ComponentElementsToMove.Add(Elements[1])
247           Вызывает ComponentElementsToMove.Add(Elements[2])
250         Вызывает ScaleMeshSubRegionByDensity(UseUVLayer, ComponentTids, ComponentElementsToMove, TileResolution)
254     Перебор — for (int32 Element : ElementsToMove)
256       Объявляет — FVector2f UV = UVTexelDensityOpLocals::InternalUVToExternalUV(UseUVLayer->GetElement(Element));
257       Записывает в UV значение UV + FVector2f(TileIndex)
258       Вызывает UseUVLayer->SetElement(Element, UVTexelDensityOpLocals::ExternalUVToInternalUV(UV))
262 Иначе
264   Объявляет — TArray<UVTexelDensityOpLocals::TileConnectedComponents> TileComponents;
265   Вызывает UVTexelDensityOpLocals::CollectIslandComponentsPerTile(*ResultMesh, *ResultMesh->Attributes()->GetUVLayer(UVLayerIndex), Selection, TileComponents, false)
267   Если (TileComponents.Num() == 0)
269     Завершает вызов без значения
272   Объявляет — TSet<int32> ElementsToMove;
273   Вызывает ElementsToMove.Reserve(TileComponents[0].TileTids.Num() * 3)
274   Перебор — for (int Tid : TileComponents[0].TileTids)
276     Объявляет — FIndex3i Elements = UseUVLayer->GetTriangle(Tid);
277     Вызывает ElementsToMove.Add(Elements[0])
278     Вызывает ElementsToMove.Add(Elements[1])
279     Вызывает ElementsToMove.Add(Elements[2])
282   Объявляет — FDynamicMeshUVPacker Packer(UseUVLayer, MakeUnique<TArray<int32>>(TileComponents[0].TileTids));
283   Записывает в Packer.TextureResolution значение TextureResolution
284   Вызывает ExecutePacker(Packer)
285   Если (Progress && Progress->Cancelled())
287     Завершает вызов без значения
290   Если (TexelDensityMode == EUVTexelDensityOpModes::ScaleGlobal)
292     Вызывает ScaleMeshSubRegionByDensity(UseUVLayer, TileComponents[0].TileTids, ElementsToMove, TextureResolution)
295   Если (TexelDensityMode == EUVTexelDensityOpModes::ScaleIslands)
297     Цикл — for (int32 ComponentIndex = 0; ComponentIndex < TileComponents[0].ConnectedComponents.Components.Num(); ComponentIndex++)
299       Объявляет — const TArray<int32>& ComponentTids = TileComponents[0].ConnectedComponents.Components[ComponentIndex].Indices;
301       Объявляет — TSet<int32> ComponentElementsToMove;
302       Вызывает ComponentElementsToMove.Reserve(ComponentTids.Num() * 3)
303       Перебор — for (int Tid : ComponentTids)
305         Объявляет — FIndex3i Elements = UseUVLayer->GetTriangle(Tid);
306         Вызывает ComponentElementsToMove.Add(Elements[0])
307         Вызывает ComponentElementsToMove.Add(Elements[1])
308         Вызывает ComponentElementsToMove.Add(Elements[2])
311       Вызывает ScaleMeshSubRegionByDensity(UseUVLayer, ComponentTids, ComponentElementsToMove, TextureResolution)
```

<a id="sym-675929"></a>

## FUVEditorTexelDensityOp::ExecutePacker

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/TexelDensityOp.cpp, строка 320 · function

```
void FUVEditorTexelDensityOp::ExecutePacker(FDynamicMeshUVPacker & Packer)
```

AST · строки 320–331

```
322 Если (TexelDensityMode == EUVTexelDensityOpModes::Normalize)
324   Записывает в Packer.bScaleIslandsByWorldSpaceTexelRatio значение true
325   Если (Packer.StandardPack() == false)
328     Завершает вызов без значения
```

<a id="sym-675930"></a>

## UUVTexelDensityOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/TexelDensityOp.cpp, строка 333 · function

```
TUniquePtr<FDynamicMeshOperator> UUVTexelDensityOperatorFactory::MakeNewOperator()
```

AST · строки 333–367

```
335 Объявляет — TUniquePtr<FUVEditorTexelDensityOp> Op = MakeUnique<FUVEditorTexelDensityOp>();
337 Записывает в Op->OriginalMesh значение OriginalMesh
339 Выбор ветви — switch (Settings->TexelDensityMode)
341   Ветка ETexelDensityToolMode::ApplyToIslands
342     Записывает в Op->TexelDensityMode значение EUVTexelDensityOpModes::ScaleIslands
343     Выходит из ближайшего цикла или switch — break;
344   Ветка ETexelDensityToolMode::ApplyToWhole
345     Записывает в Op->TexelDensityMode значение EUVTexelDensityOpModes::ScaleGlobal
346     Выходит из ближайшего цикла или switch — break;
347   Ветка ETexelDensityToolMode::Normalize
348     Записывает в Op->TexelDensityMode значение EUVTexelDensityOpModes::Normalize
349     Выходит из ближайшего цикла или switch — break;
350   Ветка default
351     Вызывает ensure(false)
352     Выходит из ближайшего цикла или switch — break;
355 Записывает в Op->TextureResolution значение Settings->TextureResolution
356 Записывает в Op->TargetWorldSpaceMeasurement значение Settings->TargetWorldUnits
357 Записывает в Op->TargetPixelCountMeasurement значение Settings->TargetPixelCount
359 Записывает в Op->UVLayerIndex значение GetSelectedUVChannel()
360 Записывает в Op->TextureResolution значение Settings->TextureResolution
361 Вызывает Op->SetTransform(TargetTransform)
362 Записывает в Op->bMaintainOriginatingUDIM значение Settings->bEnableUDIMLayout
363 Записывает в Op->Selection значение Selection
364 Записывает в Op->TextureResolutionPerUDIM значение TextureResolutionPerUDIM
366 Возвращает Op
```

<a id="sym-675931"></a>

## UVLayoutOpLocals::ExternalUVToInternalUV

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/UVLayoutOp.cpp, строка 19 · function

```
FVector2f UVLayoutOpLocals::ExternalUVToInternalUV(const FVector2f & UV)
```

Возвращает результат FVector2f с аргументами UV.X, 1 - UV.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FVector2f(UV.X, 1 - UV.Y)
```

<a id="sym-675932"></a>

## UVLayoutOpLocals::InternalUVToExternalUV

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/UVLayoutOp.cpp, строка 24 · function

```
FVector2f UVLayoutOpLocals::InternalUVToExternalUV(const FVector2f & UV)
```

Возвращает результат FVector2f с аргументами UV.X, 1 - UV.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает FVector2f(UV.X, 1 - UV.Y)
```

<a id="sym-675933"></a>

## FUVLayoutOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/UVLayoutOp.cpp, строка 31 · function

```
void FUVLayoutOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в ResultTransform значение Transform
```

<a id="sym-675934"></a>

## FUVLayoutOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/UVLayoutOp.cpp, строка 37 · function

```
void FUVLayoutOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 37–163

```
39 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVLayoutOp_CalculateResult)
41 Если (Progress && Progress->Cancelled())
43   Завершает вызов без значения
45 Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, true)
47 Если (!ensureMsgf(ResultMesh->HasAttributes(), TEXT("Attributes not found on mesh? Conversion should always create them, so this operator should not need to do so.")))
49   Вызывает ResultMesh->EnableAttributes()
52 Если (Progress && Progress->Cancelled())
54   Завершает вызов без значения
58 Объявляет — int UVLayerInput = UVLayerIndex;
59 Объявляет — FDynamicMeshUVOverlay* UseUVLayer = ResultMesh->Attributes()->GetUVLayer(UVLayerInput);
62 Объявляет — bool bWillRepackIslands = (UVLayoutMode != EUVLayoutOpLayoutModes::TransformOnly);
65 Если (bWillRepackIslands || bAlwaysSplitBowties)
67   Вызывает UseUVLayer->SplitBowties()
70 Если (Progress && Progress->Cancelled())
72   Завершает вызов без значения
75 Если (bMaintainOriginatingUDIM)
77   Объявляет — TOptional<TArray<int32>> SelectionArray;
78   Если (Selection.IsSet())
80     Записывает в SelectionArray значение Selection.GetValue().Array()
82   Объявляет — FDynamicMeshUDIMClassifier TileClassifier(UseUVLayer, SelectionArray);
84   Объявляет — TArray<FVector2i> Tiles = TileClassifier.ActiveTiles();
86   Перебор — for (FVector2i TileIndex : Tiles)
88     Объявляет — TUniquePtr<TArray<int32>> TileTids;
89     Записывает в TileTids значение MakeUnique<TArray<int32>>(TileClassifier.TidsForTile(TileIndex))
90     Объявляет — float TileResolution = TextureResolution;
91     Если (TextureResolutionPerUDIM.IsSet() && TileIndex.X >= 0 && TileIndex.X <= UE::TextureUtilitiesCommon::UDIM_Max_X && TileIndex.Y >= 0 && TileIndex.Y <= UE::TextureUtilitiesCommon::UDIM_Max_Y)
95       Объявляет — const int32 TileID = UE::TextureUtilitiesCommon::GetUDIMIndex(TileIndex.X, TileIndex.Y);
96       Записывает в TileResolution значение TextureResolutionPerUDIM.GetValue().FindOrAdd(TileID, this->TextureResolution)
100     Объявляет — TSet<int32> ElementsToMove;
101     Вызывает ElementsToMove.Reserve(TileTids->Num() * 3)
102     Перебор — for (int Tid : *TileTids)
104       Объявляет — FIndex3i Elements = UseUVLayer->GetTriangle(Tid);
105       Вызывает ElementsToMove.Add(Elements[0])
106       Вызывает ElementsToMove.Add(Elements[1])
107       Вызывает ElementsToMove.Add(Elements[2])
111     Объявляет — FDynamicMeshUVPacker Packer(UseUVLayer, MoveTemp(TileTids) );
112     Записывает в Packer.TextureResolution значение TileResolution
113     Вызывает ExecutePacker(Packer)
114     Если (Progress && Progress->Cancelled())
116       Завершает вызов без значения
119     Перебор — for (int32 Element : ElementsToMove)
121       Объявляет — FVector2f UV = UVLayoutOpLocals::InternalUVToExternalUV(UseUVLayer->GetElement(Element));
122       Записывает в UV значение UV + FVector2f(TileIndex)
123       Вызывает UseUVLayer->SetElement(Element, UVLayoutOpLocals::ExternalUVToInternalUV(UV))
127 Иначе
129   Объявляет — TUniquePtr<TArray<int32>> TidsToLayout = nullptr;
130   Если (Selection.IsSet())
132     Записывает в TidsToLayout значение MakeUnique<TArray<int32>>()
133     Объявляет — TSet<int32>& SelectionSet = Selection.GetValue();
134     Вызывает TidsToLayout->Reserve(SelectionSet.Num())
135     Перебор — for(int Tid : SelectionSet)
137       Если (OriginalMesh->IsTriangle(Tid))
139         Вызывает TidsToLayout->Add(Tid)
144   Объявляет — FDynamicMeshUVPacker Packer(UseUVLayer, MoveTemp(TidsToLayout) );
145   Записывает в Packer.TextureResolution значение this->TextureResolution
146   Вызывает ExecutePacker(Packer)
147   Если (Progress && Progress->Cancelled())
149     Завершает вызов без значения
153 Если (UVScaleFactor != 1.0 || UVTranslation != FVector2f::Zero() )
155   Перебор — for (int ElementID : UseUVLayer->ElementIndicesItr())
157     Объявляет — FVector2f UV = UVLayoutOpLocals::InternalUVToExternalUV(UseUVLayer->GetElement(ElementID));
158     Записывает в UV значение (UV * UVScaleFactor) + UVTranslation
159     Вызывает UseUVLayer->SetElement(ElementID, UVLayoutOpLocals::ExternalUVToInternalUV(UV))
```

<a id="sym-675935"></a>

## FUVLayoutOp::ExecutePacker

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/UVLayoutOp.cpp, строка 165 · function

```
void FUVLayoutOp::ExecutePacker(FDynamicMeshUVPacker & Packer)
```

AST · строки 165–197

```
167 Записывает в Packer.GutterSize значение this->GutterSize
168 Записывает в Packer.bAllowFlips значение this->bAllowFlips
169 Записывает в Packer.bPreserveScale значение this->bPreserveScale
170 Записывает в Packer.bPreserveRotation значение this->bPreserveRotation
172 Если (UVLayoutMode == EUVLayoutOpLayoutModes::RepackToUnitRect)
174   Если (Packer.StandardPack() == false)
177     Завершает вызов без значения
180 Иначе
180   Если (UVLayoutMode == EUVLayoutOpLayoutModes::StackInUnitRect)
182     Если (Packer.StackPack() == false)
185       Завершает вызов без значения
188   Иначе
188     Если (UVLayoutMode == EUVLayoutOpLayoutModes::Normalize)
190       Записывает в Packer.bScaleIslandsByWorldSpaceTexelRatio значение true
191       Если (Packer.StandardPack() == false)
194         Завершает вызов без значения
```

<a id="sym-675936"></a>

## UUVLayoutOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/UVLayoutOp.cpp, строка 199 · function

```
TUniquePtr<FDynamicMeshOperator> UUVLayoutOperatorFactory::MakeNewOperator()
```

AST · строки 199–234

```
201 Объявляет — TUniquePtr<FUVLayoutOp> Op = MakeUnique<FUVLayoutOp>();
203 Записывает в Op->OriginalMesh значение OriginalMesh
205 Выбор ветви — switch (Settings->LayoutType)
207   Ветка EUVLayoutType::Transform
208     Записывает в Op->UVLayoutMode значение EUVLayoutOpLayoutModes::TransformOnly
209     Выходит из ближайшего цикла или switch — break;
210   Ветка EUVLayoutType::Stack
211     Записывает в Op->UVLayoutMode значение EUVLayoutOpLayoutModes::StackInUnitRect
212     Выходит из ближайшего цикла или switch — break;
213   Ветка EUVLayoutType::Repack
214     Записывает в Op->UVLayoutMode значение EUVLayoutOpLayoutModes::RepackToUnitRect
215     Выходит из ближайшего цикла или switch — break;
216   Ветка EUVLayoutType::Normalize
217     Записывает в Op->UVLayoutMode значение EUVLayoutOpLayoutModes::Normalize
218     Выходит из ближайшего цикла или switch — break;
221 Записывает в Op->UVLayerIndex значение GetSelectedUVChannel()
222 Записывает в Op->TextureResolution значение Settings->TextureResolution
223 Записывает в Op->bPreserveScale значение Settings->bPreserveScale
224 Записывает в Op->bPreserveRotation значение Settings->bPreserveRotation
225 Записывает в Op->bAllowFlips значение Settings->bAllowFlips
226 Записывает в Op->UVScaleFactor значение Settings->Scale
227 Записывает в Op->UVTranslation значение FVector2f(Settings->Translation)
228 Вызывает Op->SetTransform(TargetTransform)
229 Записывает в Op->bMaintainOriginatingUDIM значение Settings->bEnableUDIMLayout
230 Записывает в Op->Selection значение Selection
231 Записывает в Op->TextureResolutionPerUDIM значение TextureResolutionPerUDIM
233 Возвращает Op
```

<a id="sym-675937"></a>

## FUVProjectionOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/UVProjectionOp.cpp, строка 14 · function

```
void FUVProjectionOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 14–46

```
16 Если (Progress && Progress->Cancelled())
18   Завершает вызов без значения
20 Записывает в *ResultMesh значение *OriginalMesh
21 Если (!ensureMsgf(ResultMesh->HasAttributes(), TEXT("Attributes not found on mesh? Conversion should always create them, so this operator should not need to do so.")))
23   Вызывает ResultMesh->EnableAttributes()
26 Если (ProjectionMethod == EUVProjectionMethod::Plane)
28   Вызывает CalculateResult_Plane(Progress)
30 Если (ProjectionMethod == EUVProjectionMethod::ExpMap)
32   Вызывает CalculateResult_ExpMap(Progress)
34 Иначе
34   Если (ProjectionMethod == EUVProjectionMethod::Box)
36     Вызывает CalculateResult_Box(Progress)
38   Иначе
38     Если (ProjectionMethod == EUVProjectionMethod::Cylinder)
40       Вызывает CalculateResult_Cylinder(Progress)
42     Иначе
44       Завершает вызов без значения
```

<a id="sym-675938"></a>

## ApplyUVTransforms

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/UVProjectionOp.cpp, строка 49 · function

```
void ApplyUVTransforms(FDynamicMeshUVEditor & UVEditor,const TArray<int32> & UVElements,FVector2f UVOrigin,float UVRotationAngleDeg,FVector2f UVScale,FVector2f UVTranslate)
```

AST · строки 49–62

```
56 Объявляет — FMatrix2f RotationMatrix = FMatrix2f::RotationDeg(UVRotationAngleDeg);
57 Вызывает UVEditor.TransformUVElements(UVElements, [&](const FVector2f& UV) { FVector2f UVScaleRotate = (RotationMatrix * UV) * UVScale; return (UVScaleRotate + UVOrigin) + UVTranslate; })
```

<a id="sym-675939"></a>

## ApplyUVTransforms::__anon147c59fd0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/UVProjectionOp.cpp, строка 58 · function

```
ApplyUVTransforms::__anon147c59fd0102(const FVector2f& UV)
```

Лямбда AST · строки 58–61

```
57 Захват лямбды — [&]
59 Объявляет — FVector2f UVScaleRotate = (RotationMatrix * UV) * UVScale;
60 Возвращает (UVScaleRotate + UVOrigin) + UVTranslate
```

<a id="sym-675940"></a>

## FUVProjectionOp::CalculateResult_Box

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/UVProjectionOp.cpp, строка 65 · function

```
void FUVProjectionOp::CalculateResult_Box(FProgressCancel * Progress)
```

AST · строки 65–89

```
67 Объявляет — FDynamicMeshUVEditor UVEditor(ResultMesh.Get(), UseUVLayer, true);
69 Объявляет — FUVEditResult EditResult;
70 Если (!TriangleROI || TriangleROI->Num() == 0)
72   Объявляет — TArray<int32> Triangles;
73   Перебор — for (int32 tid : ResultMesh->TriangleIndicesItr())
75     Вызывает Triangles.Add(tid)
77   Вызывает UVEditor.SetTriangleUVsFromBoxProjection(Triangles, [&](const FVector3d P) { return MeshToProjectionSpace.TransformPosition(P); }, ProjectionBox.Frame, 2*ProjectionBox.Extents, MinRegionSize, &EditResult)
80 Иначе
82   Вызывает UVEditor.SetTriangleUVsFromBoxProjection(*TriangleROI, [&](const FVector3d P) { return MeshToProjectionSpace.TransformPosition(P); }, ProjectionBox.Frame, 2*ProjectionBox.Extents, MinRegionSize, &EditResult)
88 Вызывает ApplyUVTransforms(UVEditor, EditResult.NewUVElements, UVOrigin, UVRotationAngleDeg, UVScale, UVTranslate)
```

<a id="sym-675941"></a>

## FUVProjectionOp::CalculateResult_Box::__anon147c59fd0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/UVProjectionOp.cpp, строка 77 · function

```
FUVProjectionOp::CalculateResult_Box::__anon147c59fd0202(const FVector3d P)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [&]
77 Возвращает MeshToProjectionSpace.TransformPosition(P)
```

<a id="sym-675942"></a>

## FUVProjectionOp::CalculateResult_Box::__anon147c59fd0302

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/UVProjectionOp.cpp, строка 82 · function

```
FUVProjectionOp::CalculateResult_Box::__anon147c59fd0302(const FVector3d P)
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — [&]
82 Возвращает MeshToProjectionSpace.TransformPosition(P)
```

<a id="sym-675943"></a>

## FUVProjectionOp::CalculateResult_Plane

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/UVProjectionOp.cpp, строка 92 · function

```
void FUVProjectionOp::CalculateResult_Plane(FProgressCancel * Progress)
```

AST · строки 92–119

```
94 Объявляет — FFrame3d ProjectionFrame(ProjectionBox.Frame);
95 Объявляет — FVector2d Dimensions(2 * ProjectionBox.Extents.X, 2 * ProjectionBox.Extents.Y);
97 Объявляет — FDynamicMeshUVEditor UVEditor(ResultMesh.Get(), UseUVLayer, true);
99 Объявляет — FUVEditResult EditResult;
100 Если (!TriangleROI || TriangleROI->Num() == 0)
102   Объявляет — TArray<int32> Triangles;
103   Перебор — for (int32 tid : ResultMesh->TriangleIndicesItr())
105     Вызывает Triangles.Add(tid)
107   Вызывает UVEditor.SetTriangleUVsFromPlanarProjection(Triangles, [&](const FVector3d P) { return MeshToProjectionSpace.TransformPosition(P); }, ProjectionFrame, Dimensions, &EditResult)
110 Иначе
112   Вызывает UVEditor.SetTriangleUVsFromPlanarProjection(*TriangleROI, [&](const FVector3d P) { return MeshToProjectionSpace.TransformPosition(P); }, ProjectionFrame, Dimensions, &EditResult)
118 Вызывает ApplyUVTransforms(UVEditor, EditResult.NewUVElements, UVOrigin, UVRotationAngleDeg, UVScale, UVTranslate)
```

<a id="sym-675944"></a>

## FUVProjectionOp::CalculateResult_Plane::__anon147c59fd0402

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/UVProjectionOp.cpp, строка 107 · function

```
FUVProjectionOp::CalculateResult_Plane::__anon147c59fd0402(const FVector3d P)
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [&]
107 Возвращает MeshToProjectionSpace.TransformPosition(P)
```

<a id="sym-675945"></a>

## FUVProjectionOp::CalculateResult_Plane::__anon147c59fd0502

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/UVProjectionOp.cpp, строка 112 · function

```
FUVProjectionOp::CalculateResult_Plane::__anon147c59fd0502(const FVector3d P)
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — [&]
112 Возвращает MeshToProjectionSpace.TransformPosition(P)
```

<a id="sym-675946"></a>

## FUVProjectionOp::CalculateResult_ExpMap

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/UVProjectionOp.cpp, строка 122 · function

```
void FUVProjectionOp::CalculateResult_ExpMap(FProgressCancel * Progress)
```

AST · строки 122–149

```
124 Объявляет — FFrame3d ProjectionFrame(ProjectionBox.Frame);
125 Объявляет — FVector2d Dimensions(2 * ProjectionBox.Extents.X, 2 * ProjectionBox.Extents.Y);
127 Объявляет — FDynamicMeshUVEditor UVEditor(ResultMesh.Get(), UseUVLayer, true);
129 Объявляет — FUVEditResult EditResult;
130 Если (!TriangleROI || TriangleROI->Num() == 0)
132   Объявляет — TArray<int32> Triangles;
133   Перебор — for (int32 tid : ResultMesh->TriangleIndicesItr())
135     Вызывает Triangles.Add(tid)
137   Вызывает UVEditor.SetTriangleUVsFromExpMap(Triangles, [&](const FVector3d P) { return MeshToProjectionSpace.TransformPosition(P); }, ProjectionFrame, Dimensions, SmoothingRounds, SmoothingAlpha, BlendWeight, &EditResult)
140 Иначе
142   Вызывает UVEditor.SetTriangleUVsFromExpMap(*TriangleROI, [&](const FVector3d P) { return MeshToProjectionSpace.TransformPosition(P); }, ProjectionFrame, Dimensions, SmoothingRounds, SmoothingAlpha, BlendWeight, &EditResult)
148 Вызывает ApplyUVTransforms(UVEditor, EditResult.NewUVElements, UVOrigin, UVRotationAngleDeg, UVScale, UVTranslate)
```

<a id="sym-675947"></a>

## FUVProjectionOp::CalculateResult_ExpMap::__anon147c59fd0602

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/UVProjectionOp.cpp, строка 137 · function

```
FUVProjectionOp::CalculateResult_ExpMap::__anon147c59fd0602(const FVector3d P)
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — [&]
137 Возвращает MeshToProjectionSpace.TransformPosition(P)
```

<a id="sym-675948"></a>

## FUVProjectionOp::CalculateResult_ExpMap::__anon147c59fd0702

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/UVProjectionOp.cpp, строка 142 · function

```
FUVProjectionOp::CalculateResult_ExpMap::__anon147c59fd0702(const FVector3d P)
```

Лямбда AST · строки 142–142

```
142 Захват лямбды — [&]
142 Возвращает MeshToProjectionSpace.TransformPosition(P)
```

<a id="sym-675949"></a>

## FUVProjectionOp::CalculateResult_Cylinder

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/UVProjectionOp.cpp, строка 152 · function

```
void FUVProjectionOp::CalculateResult_Cylinder(FProgressCancel * Progress)
```

AST · строки 152–176

```
154 Объявляет — FDynamicMeshUVEditor UVEditor(ResultMesh.Get(), UseUVLayer, true);
156 Объявляет — FUVEditResult EditResult;
157 Если (!TriangleROI || TriangleROI->Num() == 0)
159   Объявляет — TArray<int32> Triangles;
160   Перебор — for (int32 tid : ResultMesh->TriangleIndicesItr())
162     Вызывает Triangles.Add(tid)
164   Вызывает UVEditor.SetTriangleUVsFromCylinderProjection(Triangles, [&](const FVector3d P) { return MeshToProjectionSpace.TransformPosition(P); }, ProjectionBox.Frame, 2 * ProjectionBox.Extents, CylinderSplitAngle, &EditResult)
167 Иначе
169   Вызывает UVEditor.SetTriangleUVsFromCylinderProjection(*TriangleROI, [&](const FVector3d P) { return MeshToProjectionSpace.TransformPosition(P); }, ProjectionBox.Frame, 2 * ProjectionBox.Extents, CylinderSplitAngle, &EditResult)
175 Вызывает ApplyUVTransforms(UVEditor, EditResult.NewUVElements, UVOrigin, UVRotationAngleDeg, UVScale, UVTranslate)
```

<a id="sym-675950"></a>

## FUVProjectionOp::CalculateResult_Cylinder::__anon147c59fd0802

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/UVProjectionOp.cpp, строка 164 · function

```
FUVProjectionOp::CalculateResult_Cylinder::__anon147c59fd0802(const FVector3d P)
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — [&]
164 Возвращает MeshToProjectionSpace.TransformPosition(P)
```

<a id="sym-675951"></a>

## FUVProjectionOp::CalculateResult_Cylinder::__anon147c59fd0902

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/ParameterizationOps/UVProjectionOp.cpp, строка 169 · function

```
FUVProjectionOp::CalculateResult_Cylinder::__anon147c59fd0902(const FVector3d P)
```

Лямбда AST · строки 169–169

```
169 Захват лямбды — [&]
169 Возвращает MeshToProjectionSpace.TransformPosition(P)
```

<a id="sym-675952"></a>

## FLinearExtrusionOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/PolyModelingOps/LinearExtrusionOp.cpp, строка 12 · function

```
void FLinearExtrusionOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 12–23

```
14 Объявляет — bool bMeshValid = OriginalMeshShared->AccessSharedObject([&](const FDynamicMesh3& Mesh) { *ResultMesh = Mesh; });
19 Если (bMeshValid)
21   Вызывает CalculateResultInPlace(*ResultMesh, Progress)
```

<a id="sym-675953"></a>

## FLinearExtrusionOp::CalculateResult::__anon75ecee950102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/PolyModelingOps/LinearExtrusionOp.cpp, строка 15 · function

```
FLinearExtrusionOp::CalculateResult::__anon75ecee950102(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 15–17

```
14 Захват лямбды — [&]
16 Записывает в *ResultMesh значение Mesh
```

<a id="sym-675954"></a>

## FLinearExtrusionOp::CalculateResultInPlace

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/PolyModelingOps/LinearExtrusionOp.cpp, строка 27 · function

```
bool FLinearExtrusionOp::CalculateResultInPlace(FDynamicMesh3 & EditMesh,FProgressCancel * Progress)
```

AST · строки 27–110

```
29 Если (Progress && Progress->Cancelled())
31   Возвращает false
34 Объявляет — FOffsetMeshRegion Extruder(&EditMesh);
36 Записывает в Extruder.Triangles значение TriangleSelection
37 Записывает в Extruder.NumSubdivisions значение NumSubdivisions
39 Если ( bInferGroupsFromNeighbours )
41   Записывает в Extruder.LoopEdgesShouldHaveSameGroup значение [this, &EditMesh](int32 EdgeID1, int32 EdgeID2) { return FOffsetMeshRegion::EdgesSeparateSameGroupsAndAreColinearAtBorder( &EditMesh, EdgeID1, EdgeID2, bUseColinearityForSettingBorderGroups); }
47 Иначе
49   Записывает в Extruder.LoopEdgesShouldHaveSameGroup значение [this, &EditMesh](int32 EdgeID1, int32 EdgeID2) { return true; }
51 Записывает в Extruder.bGroupPerSubdivision значение bNewGroupPerSubdivision
52 Записывает в Extruder.bSingleGroupPerArea значение !bRemapExtrudeGroups
53 Записывает в Extruder.CreaseAngleThresholdDeg значение CreaseAngleThresholdDeg
55 Записывает в Extruder.UVScaleFactor значение UVScaleFactor
56 Записывает в Extruder.bUVIslandPerGroup значение bUVIslandPerGroup
58 Записывает в Extruder.SetMaterialID значение SetMaterialID
59 Записывает в Extruder.bInferMaterialID значение bInferMaterialID
61 Записывает в Extruder.ExtrusionVectorType значение FOffsetMeshRegion::EVertexExtrusionVectorType::Zero
62 Записывает в Extruder.OffsetPositionFunc значение [this](const FVector3d& Pos, const FVector3d& VertexVector, int32 VertexID) { FVector3d RelativePos = StartFrame.ToFramePoint(Pos); if (this->RegionModifierMode == ESelectionShapeModifierMode::FlattenToPlane) { RelativePos.Z = 0; } RelativePos *= Scale; FVector3d NewPos = ToFrame.FromFramePoint(RelativePos); if (this->RegionModifierMode == ESelectionShapeModifierMode::RaycastToPlane) { FVector3d Direction = Normalized(ToFrame.Origin - StartFrame.Origin); if (ToFrame.RayPlaneIntersection(Pos, Direction, 2, NewPos) == false) { if (ToFrame.RayPlaneIntersection(Pos, -Direction, 2, NewPos) == false) { NewPos = Pos; } } FRay3d Ray(Pos, Direction); double RayT = Ray.GetParameter(NewPos); if (FMathd::Abs(RayT) > RaycastMaxDistance) { NewPos = Ray.PointAt(RaycastMaxDistance * FMathd::Sign(RayT)); } } return NewPos; }
93 Записывает в Extruder.bIsPositiveOffset значение (ToFrame.Origin - StartFrame.Origin).Dot(StartFrame.Z()) > 0
94 Записывает в Extruder.bOffsetFullComponentsAsSolids значение bShellsToSolids
96 Вызывает Extruder.Apply()
98 Если (Progress && Progress->Cancelled())
100   Возвращает false
103 Если (bRecomputeNormals)
105   Вызывает FMeshNormals::RecomputeOverlayTriNormals(EditMesh, Extruder.AllModifiedAndNewTriangles)
109 Возвращает true
```

<a id="sym-675955"></a>

## FLinearExtrusionOp::CalculateResultInPlace::__anon75ecee950202

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/PolyModelingOps/LinearExtrusionOp.cpp, строка 42 · function

```
FLinearExtrusionOp::CalculateResultInPlace::__anon75ecee950202(int32 EdgeID1, int32 EdgeID2)
```

Лямбда AST · строки 42–45

```
41 Захват лямбды — [this, &EditMesh]
43 Возвращает FOffsetMeshRegion::EdgesSeparateSameGroupsAndAreColinearAtBorder( &EditMesh, EdgeID1, EdgeID2, bUseColinearityForSettingBorderGroups)
```

<a id="sym-675956"></a>

## FLinearExtrusionOp::CalculateResultInPlace::__anon75ecee950302

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/PolyModelingOps/LinearExtrusionOp.cpp, строка 49 · function

```
FLinearExtrusionOp::CalculateResultInPlace::__anon75ecee950302(int32 EdgeID1, int32 EdgeID2)
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — [this, &EditMesh]
49 Возвращает true
```

<a id="sym-675957"></a>

## FLinearExtrusionOp::CalculateResultInPlace::__anon75ecee950402

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/PolyModelingOps/LinearExtrusionOp.cpp, строка 63 · function

```
FLinearExtrusionOp::CalculateResultInPlace::__anon75ecee950402(const FVector3d& Pos, const FVector3d& VertexVector, int32 VertexID)
```

Лямбда AST · строки 63–91

```
62 Захват лямбды — [this]
64 Объявляет — FVector3d RelativePos = StartFrame.ToFramePoint(Pos);
65 Если (this->RegionModifierMode == ESelectionShapeModifierMode::FlattenToPlane)
67   Записывает в RelativePos.Z значение 0
69 Обновляет RelativePos операцией *= с Scale
70 Объявляет — FVector3d NewPos = ToFrame.FromFramePoint(RelativePos);
72 Если (this->RegionModifierMode == ESelectionShapeModifierMode::RaycastToPlane)
74   Объявляет — FVector3d Direction = Normalized(ToFrame.Origin - StartFrame.Origin);
75   Если (ToFrame.RayPlaneIntersection(Pos, Direction, 2, NewPos) == false)
77     Если (ToFrame.RayPlaneIntersection(Pos, -Direction, 2, NewPos) == false)
79       Записывает в NewPos значение Pos
82   Объявляет — FRay3d Ray(Pos, Direction);
83   Объявляет — double RayT = Ray.GetParameter(NewPos);
84   Если (FMathd::Abs(RayT) > RaycastMaxDistance)
86     Записывает в NewPos значение Ray.PointAt(RaycastMaxDistance * FMathd::Sign(RayT))
90 Возвращает NewPos
```

<a id="sym-675958"></a>

## FRegionOffsetOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/PolyModelingOps/RegionOffsetOp.cpp, строка 12 · function

```
void FRegionOffsetOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 12–23

```
14 Объявляет — bool bMeshValid = OriginalMeshShared->AccessSharedObject([&](const FDynamicMesh3& Mesh) { *ResultMesh = Mesh; });
19 Если (bMeshValid)
21   Вызывает CalculateResultInPlace(*ResultMesh, Progress)
```

<a id="sym-675959"></a>

## FRegionOffsetOp::CalculateResult::__anonad1273940102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/PolyModelingOps/RegionOffsetOp.cpp, строка 15 · function

```
FRegionOffsetOp::CalculateResult::__anonad1273940102(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 15–17

```
14 Захват лямбды — [&]
16 Записывает в *ResultMesh значение Mesh
```

<a id="sym-675960"></a>

## FRegionOffsetOp::CalculateResultInPlace

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/PolyModelingOps/RegionOffsetOp.cpp, строка 27 · function

```
bool FRegionOffsetOp::CalculateResultInPlace(FDynamicMesh3 & EditMesh,FProgressCancel * Progress)
```

AST · строки 27–97

```
29 Если (Progress && Progress->Cancelled())
31   Возвращает false
34 Если ( FMathd::Abs(OffsetDistance) < FMathd::ZeroTolerance )
36   Возвращает true
39 Объявляет — FOffsetMeshRegion Extruder(&EditMesh);
41 Записывает в Extruder.Triangles значение TriangleSelection
42 Записывает в Extruder.NumSubdivisions значение NumSubdivisions
44 Если ( bInferGroupsFromNeighbours )
46   Записывает в Extruder.LoopEdgesShouldHaveSameGroup значение [this, &EditMesh](int32 EdgeID1, int32 EdgeID2) { return FOffsetMeshRegion::EdgesSeparateSameGroupsAndAreColinearAtBorder( &EditMesh, EdgeID1, EdgeID2, bUseColinearityForSettingBorderGroups); }
52 Иначе
54   Записывает в Extruder.LoopEdgesShouldHaveSameGroup значение [this, &EditMesh](int32 EdgeID1, int32 EdgeID2) { return true; }
56 Записывает в Extruder.bGroupPerSubdivision значение bNewGroupPerSubdivision
57 Записывает в Extruder.bSingleGroupPerArea значение !bRemapExtrudeGroups
58 Записывает в Extruder.CreaseAngleThresholdDeg значение CreaseAngleThresholdDeg
60 Записывает в Extruder.UVScaleFactor значение UVScaleFactor
61 Записывает в Extruder.bUVIslandPerGroup значение bUVIslandPerGroup
63 Записывает в Extruder.SetMaterialID значение SetMaterialID
64 Записывает в Extruder.bInferMaterialID значение bInferMaterialID
66 Записывает в Extruder.ExtrusionVectorType значение FOffsetMeshRegion::EVertexExtrusionVectorType::VertexNormal
67 Если (OffsetMode == EOffsetComputationMode::FaceNormals)
69   Записывает в Extruder.ExtrusionVectorType значение FOffsetMeshRegion::EVertexExtrusionVectorType::SelectionTriNormalsAngleWeightedAverage
71 Иначе
71   Если (OffsetMode == EOffsetComputationMode::ApproximateConstantThickness)
73     Записывает в Extruder.ExtrusionVectorType значение FOffsetMeshRegion::EVertexExtrusionVectorType::SelectionTriNormalsAngleWeightedAdjusted
76 Записывает в Extruder.OffsetPositionFunc значение [this](const FVector3d& Pos, const FVector3d& VertexVector, int32 VertexID) { return Pos + OffsetDistance * VertexVector; }
80 Записывает в Extruder.bIsPositiveOffset значение (OffsetDistance > 0)
81 Записывает в Extruder.bOffsetFullComponentsAsSolids значение bShellsToSolids
83 Вызывает Extruder.Apply()
85 Если (Progress && Progress->Cancelled())
87   Возвращает false
90 Если (bRecomputeNormals)
92   Вызывает FMeshNormals::RecomputeOverlayTriNormals(EditMesh, Extruder.AllModifiedAndNewTriangles)
96 Возвращает true
```

<a id="sym-675961"></a>

## FRegionOffsetOp::CalculateResultInPlace::__anonad1273940202

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/PolyModelingOps/RegionOffsetOp.cpp, строка 47 · function

```
FRegionOffsetOp::CalculateResultInPlace::__anonad1273940202(int32 EdgeID1, int32 EdgeID2)
```

Лямбда AST · строки 47–50

```
46 Захват лямбды — [this, &EditMesh]
48 Возвращает FOffsetMeshRegion::EdgesSeparateSameGroupsAndAreColinearAtBorder( &EditMesh, EdgeID1, EdgeID2, bUseColinearityForSettingBorderGroups)
```

<a id="sym-675962"></a>

## FRegionOffsetOp::CalculateResultInPlace::__anonad1273940302

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/PolyModelingOps/RegionOffsetOp.cpp, строка 54 · function

```
FRegionOffsetOp::CalculateResultInPlace::__anonad1273940302(int32 EdgeID1, int32 EdgeID2)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — [this, &EditMesh]
54 Возвращает true
```

<a id="sym-675963"></a>

## FRegionOffsetOp::CalculateResultInPlace::__anonad1273940402

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/PolyModelingOps/RegionOffsetOp.cpp, строка 76 · function

```
FRegionOffsetOp::CalculateResultInPlace::__anonad1273940402(const FVector3d& Pos, const FVector3d& VertexVector, int32 VertexID)
```

Лямбда AST · строки 76–78

```
76 Захват лямбды — [this]
77 Возвращает Pos + OffsetDistance * VertexVector
```

<a id="sym-675964"></a>

## UE::Geometry::FSkinBindingOp::SetTransformHierarchyFromReferenceSkeleton

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/SkinningOps/SkinBindingOp.cpp, строка 12 · function

```
void UE::Geometry::FSkinBindingOp::SetTransformHierarchyFromReferenceSkeleton(const FReferenceSkeleton & InRefSkeleton)
```

AST · строки 12–27

```
17 Объявляет — const TArray<FMeshBoneInfo>& BoneInfo = InRefSkeleton.GetRawRefBoneInfo();
18 Объявляет — const TArray<FTransform>& BonePose = InRefSkeleton.GetRawRefBonePose();
20 Вызывает BoneTransformHierarchy.Reset(BoneInfo.Num())
22 Цикл — for (int32 Index = 0; Index < BoneInfo.Num(); Index++)
24   Объявляет — SkinBinding::FBonePoseInfo Info{ .LocalTransform = BonePose[Index], .Name = BoneInfo[Index].Name, .ParentIndex = BoneInfo[Index].ParentIndex };
25   Вызывает BoneTransformHierarchy.Add(Info)
```

<a id="sym-675965"></a>

## UE::Geometry::FSkinBindingOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/SkinningOps/SkinBindingOp.cpp, строка 30 · function

```
void UE::Geometry::FSkinBindingOp::CalculateResult(FProgressCancel * InProgress)
```

AST · строки 30–52

```
32 Если (InProgress && InProgress->Cancelled())
34   Завершает вызов без значения
37 Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, true)
39 Если (InProgress && InProgress->Cancelled())
41   Завершает вызов без значения
44 Объявляет — SkinBinding::FBindSettings Settings { .Stiffness = Stiffness, .MaxInfluences = MaxInfluences, .VoxelResolution = VoxelResolution, .BindType = BindType, };
51 Вызывает SkinBinding::CreateSkinWeights(*ResultMesh, BoneTransformHierarchy, ProfileName, Settings)
```

<a id="sym-675966"></a>

## FCotanSmoothingOp::FCotanSmoothingOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/SmoothingOps/CotanSmoothingOp.cpp, строка 10 · function

```
FCotanSmoothingOp::FCotanSmoothingOp(const FDynamicMesh3 * Mesh,const FSmoothingOpBase::FOptions & OptionsIn)
```

AST · строки 10–13

```
10 Инициализирует — : FSmoothingOpBase(Mesh, OptionsIn)
12 Пустое тело функции.
```

<a id="sym-675967"></a>

## FCotanSmoothingOp::FCotanSmoothingOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/SmoothingOps/CotanSmoothingOp.cpp, строка 15 · function

```
FCotanSmoothingOp::FCotanSmoothingOp(const FDynamicMesh3 * Mesh,const FSmoothingOpBase::FOptions & OptionsIn,const FDynamicSubmesh3 & Submesh)
```

AST · строки 15–18

```
15 Инициализирует — : FSmoothingOpBase(Mesh, OptionsIn, Submesh)
17 Пустое тело функции.
```

<a id="sym-675968"></a>

## FCotanSmoothingOp::GetSmoothPower

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/SmoothingOps/CotanSmoothingOp.cpp, строка 20 · function

```
double FCotanSmoothingOp::GetSmoothPower(int32 VertexID,bool bIsBoundary)
```

AST · строки 20–29

```
22 Объявляет — double UsePower = SmoothOptions.SmoothPower;
23 Если (SmoothOptions.bUseWeightMap)
25   Объявляет — double t = FMathd::Clamp(SmoothOptions.WeightMap->GetValue(VertexID), 0.0, 1.0);
26   Записывает в UsePower значение FMathd::Lerp(SmoothOptions.WeightMapMinMultiplier * UsePower, UsePower, t)
28 Возвращает UsePower
```

<a id="sym-675969"></a>

## FCotanSmoothingOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/SmoothingOps/CotanSmoothingOp.cpp, строка 32 · function

```
void FCotanSmoothingOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 32–45

```
35 Вызывает Smooth(Progress)
37 Если (Progress && Progress->Cancelled())
39   Завершает вызов без значения
43 Вызывает UpdateResultMesh()
```

<a id="sym-675970"></a>

## FCotanSmoothingOp::Smooth

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/SmoothingOps/CotanSmoothingOp.cpp, строка 47 · function

```
void FCotanSmoothingOp::Smooth(FProgressCancel * Progress)
```

AST · строки 47–104

```
49 Объявляет — ELaplacianWeightScheme UseScheme = ELaplacianWeightScheme::ClampedCotangent;
50 Если (SmoothOptions.bUniform)
52   Записывает в UseScheme значение ELaplacianWeightScheme::Uniform
55 Если (Progress && Progress->Cancelled())
57   Завершает вызов без значения
60 Объявляет — TUniquePtr<UE::Solvers::IConstrainedMeshSolver> Smoother = UE::MeshDeformation::ConstructConstrainedMeshSmoother( UseScheme, *ResultMesh);
63 Если (Progress && Progress->Cancelled())
65   Завершает вызов без значения
68 Если (SmoothOptions.SmoothPower < 0.0001)
70   Перебор — for (int32 vid : ResultMesh->VertexIndicesItr())
72     Записывает в PositionBuffer[vid] значение ResultMesh->GetVertex(vid)
75 Иначе
75   Если (SmoothOptions.SmoothPower > 10000 )
77     Вызывает Smoother->Deform(PositionBuffer)
79   Иначе
81     Перебор — for (int32 vid : ResultMesh->VertexIndicesItr())
83       Объявляет — FVector3d Position = ResultMesh->GetVertex(vid);
84       Объявляет — double VertPower = GetSmoothPower(vid, false);
85       Объявляет — double Weight = (VertPower < FMathf::ZeroTolerance) ? 999999.0 : (1.0 / VertPower);
87       Если (SmoothOptions.NormalOffset != 0)
89         Вызывает check(SmoothOptions.BaseNormals.IsValid())
90         Обновляет Position операцией += с SmoothOptions.NormalOffset * SmoothOptions.BaseNormals->GetNormals()[vid]
93       Вызывает Smoother->AddConstraint(vid, Weight, Position, false)
96     Если (Progress && Progress->Cancelled())
98       Завершает вызов без значения
101     Вызывает Smoother->Deform(PositionBuffer)
```

<a id="sym-675971"></a>

## FIterativeSmoothingOp::FIterativeSmoothingOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/SmoothingOps/IterativeSmoothingOp.cpp, строка 8 · function

```
FIterativeSmoothingOp::FIterativeSmoothingOp(const FDynamicMesh3 * Mesh,const FSmoothingOpBase::FOptions & OptionsIn)
```

AST · строки 8–11

```
8 Инициализирует — : FSmoothingOpBase(Mesh, OptionsIn)
10 Пустое тело функции.
```

<a id="sym-675972"></a>

## FIterativeSmoothingOp::FIterativeSmoothingOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/SmoothingOps/IterativeSmoothingOp.cpp, строка 13 · function

```
FIterativeSmoothingOp::FIterativeSmoothingOp(const FDynamicMesh3 * Mesh,const FSmoothingOpBase::FOptions & OptionsIn,const FDynamicSubmesh3 & Submesh)
```

AST · строки 13–16

```
13 Инициализирует — : FSmoothingOpBase(Mesh, OptionsIn, Submesh)
15 Пустое тело функции.
```

<a id="sym-675973"></a>

## FIterativeSmoothingOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/SmoothingOps/IterativeSmoothingOp.cpp, строка 19 · function

```
void FIterativeSmoothingOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 19–46

```
22 Если (SmoothOptions.bUseImplicit)
24   Если (SmoothOptions.bUniform)
26     Вызывает Smooth_MeanValue(Progress)
28   Иначе
30     Вызывает Smooth_Implicit_Cotan(Progress)
33 Иначе
35   Вызывает Smooth_Forward(SmoothOptions.bUniform, Progress)
38 Если (Progress && Progress->Cancelled())
40   Завершает вызов без значения
44 Вызывает UpdateResultMesh()
```

<a id="sym-675974"></a>

## FIterativeSmoothingOp::GetSmoothAlpha

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/SmoothingOps/IterativeSmoothingOp.cpp, строка 49 · function

```
double FIterativeSmoothingOp::GetSmoothAlpha(int32 VertexID,bool bIsBoundary)
```

AST · строки 49–58

```
51 Объявляет — double UseAlpha = (bIsBoundary) ? SmoothOptions.BoundarySmoothAlpha : SmoothOptions.SmoothAlpha;
52 Если (SmoothOptions.bUseWeightMap)
54   Объявляет — double t = FMathd::Clamp(SmoothOptions.WeightMap->GetValue(VertexID), 0.0, 1.0);
55   Записывает в UseAlpha значение FMathd::Lerp(SmoothOptions.WeightMapMinMultiplier * UseAlpha, UseAlpha, t)
57 Возвращает UseAlpha
```

<a id="sym-675975"></a>

## FIterativeSmoothingOp::Smooth_Implicit_Cotan

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/SmoothingOps/IterativeSmoothingOp.cpp, строка 61 · function

```
void FIterativeSmoothingOp::Smooth_Implicit_Cotan(FProgressCancel * Progress)
```

AST · строки 61–66

```
63 Объявляет — double Intensity = 1.;
64 Вызывает UE::MeshDeformation::ComputeSmoothing_BiHarmonic(ELaplacianWeightScheme::ClampedCotangent, *ResultMesh, SmoothOptions.SmoothAlpha, Intensity, SmoothOptions.Iterations, PositionBuffer, Progress)
```

<a id="sym-675976"></a>

## FIterativeSmoothingOp::Smooth_MeanValue

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/SmoothingOps/IterativeSmoothingOp.cpp, строка 69 · function

```
void FIterativeSmoothingOp::Smooth_MeanValue(FProgressCancel * Progress)
```

AST · строки 69–74

```
71 Объявляет — double Intensity = 1.;
72 Вызывает UE::MeshDeformation::ComputeSmoothing_BiHarmonic(ELaplacianWeightScheme::MeanValue, *ResultMesh, SmoothOptions.SmoothAlpha, Intensity, SmoothOptions.Iterations, PositionBuffer, Progress)
```

<a id="sym-675977"></a>

## FIterativeSmoothingOp::Smooth_Forward

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/SmoothingOps/IterativeSmoothingOp.cpp, строка 77 · function

```
void FIterativeSmoothingOp::Smooth_Forward(bool bUniform,FProgressCancel * Progress)
```

AST · строки 77–81

```
79 Вызывает UE::MeshDeformation::ComputeSmoothing_Forward(bUniform, SmoothOptions.bSmoothBoundary, *ResultMesh, [this](int VID, bool bBoundary) { return GetSmoothAlpha(VID, bBoundary); }, SmoothOptions.Iterations, PositionBuffer, Progress)
```

<a id="sym-675978"></a>

## FIterativeSmoothingOp::Smooth_Forward::__anon97d641330102

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/SmoothingOps/IterativeSmoothingOp.cpp, строка 80 · function

```
FIterativeSmoothingOp::Smooth_Forward::__anon97d641330102(int VID, bool bBoundary)
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [this]
80 Возвращает GetSmoothAlpha(VID, bBoundary)
```

<a id="sym-675979"></a>

## FSmoothingOpBase::FSmoothingOpBase

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/SmoothingOps/SmoothingOpBase.cpp, строка 11 · function

```
FSmoothingOpBase::FSmoothingOpBase(const FDynamicMesh3 * Mesh,const FOptions & OptionsIn)
```

AST · строки 11–24

```
11 Инициализирует — : FDynamicMeshOperator(), SmoothOptions(OptionsIn)
16 Вызывает ResultMesh->Copy(*Mesh)
18 Вызывает PositionBuffer.SetNum(ResultMesh->MaxVertexID())
20 Перебор — for (int VID : ResultMesh->VertexIndicesItr())
22   Записывает в PositionBuffer[VID] значение ResultMesh->GetVertex(VID)
```

<a id="sym-675980"></a>

## FSmoothingOpBase::FSmoothingOpBase

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/SmoothingOps/SmoothingOpBase.cpp, строка 26 · function

```
FSmoothingOpBase::FSmoothingOpBase(const FDynamicMesh3 * Mesh,const FOptions & OptionsIn,const FDynamicSubmesh3 & Submesh)
```

AST · строки 26–44

```
26 Инициализирует — : FDynamicMeshOperator(), SmoothOptions(OptionsIn)
31 Записывает в SavedMesh значение MakeUnique<FDynamicMesh3>(*Mesh)
33 Записывает в ResultMesh значение MakeUnique<FDynamicMesh3>(Submesh.GetSubmesh())
34 Объявляет — const int32 NumVertsToSmooth = ResultMesh->MaxVertexID();
35 Вызывает PositionBuffer.SetNum(NumVertsToSmooth)
36 Вызывает SmoothedToOriginalMap.SetNum(NumVertsToSmooth)
38 Перебор — for (int SubmeshVID : ResultMesh->VertexIndicesItr())
40   Объявляет — const FVector3d VertexPosition = ResultMesh->GetVertex(SubmeshVID);
41   Записывает в PositionBuffer[SubmeshVID] значение VertexPosition
42   Записывает в SmoothedToOriginalMap[SubmeshVID] значение Submesh.MapVertexToBaseMesh(SubmeshVID)
```

<a id="sym-675981"></a>

## FSmoothingOpBase::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/SmoothingOps/SmoothingOpBase.cpp, строка 46 · function

```
void FSmoothingOpBase::SetTransform(const FTransformSRT3d & XForm)
```

Выполняет присваивание ResultTransform из XForm. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в ResultTransform значение XForm
```

<a id="sym-675982"></a>

## FSmoothingOpBase::UpdateResultMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Private/SmoothingOps/SmoothingOpBase.cpp, строка 52 · function

```
void FSmoothingOpBase::UpdateResultMesh()
```

AST · строки 52–93

```
55 Если (SavedMesh != nullptr)
57   Перебор — for (int32 VID : SavedMesh->VertexIndicesItr())
60     Если (SmoothedToOriginalMap.Contains(VID))
62       Объявляет — int32 SubmeshIndex = SmoothedToOriginalMap.Find(VID);
63       Объявляет — const FVector3d Pos = PositionBuffer[SubmeshIndex];
64       Вызывает SavedMesh->SetVertex(VID, Pos)
68   Записывает в ResultMesh значение MoveTemp(SavedMesh)
71 Иначе
74   Перебор — for (int32 VID : ResultMesh->VertexIndicesItr())
76     Объявляет — const FVector3d Pos = PositionBuffer[VID];
77     Вызывает ResultMesh->SetVertex(VID, Pos)
82 Если (ResultMesh->HasAttributes())
84   Объявляет — FMeshNormals Normals(ResultMesh.Get());
85   Объявляет — FDynamicMeshNormalOverlay* NormalOverlay = ResultMesh->Attributes()->PrimaryNormals();
86   Вызывает Normals.RecomputeOverlayNormals(NormalOverlay)
87   Вызывает Normals.CopyToOverlay(NormalOverlay)
89 Иначе
91   Вызывает FMeshNormals::QuickComputeVertexNormals(*ResultMesh)
```

<a id="sym-675983"></a>

## UE::Geometry::TModelingOpTask::TModelingOpTask

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BackgroundModelingComputeSource.h, строка 33 · function

```
UE::Geometry::TModelingOpTask::TModelingOpTask(TUniquePtr<OpType> OperatorIn)
```

AST · строки 33–35

```
33 Инициализирует — : Operator(MoveTemp(OperatorIn))
35 Пустое тело функции.
```

<a id="sym-675984"></a>

## UE::Geometry::TModelingOpTask::ExtractOperator

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BackgroundModelingComputeSource.h, строка 40 · function

```
TUniquePtr<OpType> UE::Geometry::TModelingOpTask::ExtractOperator()
```

Возвращает результат MoveTemp с аргументами Operator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает MoveTemp(Operator)
```

<a id="sym-675985"></a>

## UE::Geometry::TModelingOpTask::DoWork

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BackgroundModelingComputeSource.h, строка 49 · function

```
void UE::Geometry::TModelingOpTask::DoWork()
```

AST · строки 49–57

```
51 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ModelingOpTask_DoWork)
53 Если (Operator)
55   Вызывает Operator->CalculateResult(GetProgress())
```

<a id="sym-675986"></a>

## UE::Geometry::TModelingOpTask::GetStatId

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BackgroundModelingComputeSource.h, строка 60 · function

```
TStatId UE::Geometry::TModelingOpTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами TModelingOpTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(TModelingOpTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-675987"></a>

## UE::Geometry::TBackgroundModelingComputeSource::StartNewCompute

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BackgroundModelingComputeSource.h, строка 151 · prototype

```
void UE::Geometry::TBackgroundModelingComputeSource::StartNewCompute()
```

[Разбор связанной реализации](symbols-0676.md#sym-675999)

<a id="sym-675988"></a>

## UE::Geometry::TBackgroundModelingComputeSource::TBackgroundModelingComputeSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BackgroundModelingComputeSource.h, строка 154 · function

```
UE::Geometry::TBackgroundModelingComputeSource::TBackgroundModelingComputeSource(OpTypeFactory * OperatorSourceIn)
```

AST · строки 154–159

```
155 Инициализирует — : OperatorSource(OperatorSourceIn)
157 Записывает в TaskState значение EBackgroundComputeTaskState::NotActive
158 Записывает в ActiveTaskCount значение MakeShared<std::atomic<int>>(0)
```

<a id="sym-675989"></a>

## UE::Geometry::TBackgroundModelingComputeSource::~TBackgroundModelingComputeSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BackgroundModelingComputeSource.h, строка 161 · prototype

```
UE::Geometry::TBackgroundModelingComputeSource::~TBackgroundModelingComputeSource()
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-675990"></a>

## UE::Geometry::TBackgroundModelingComputeSource::Tick

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BackgroundModelingComputeSource.h, строка 167 · prototype

```
void UE::Geometry::TBackgroundModelingComputeSource::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0676.md#sym-675997)

Комментарий исходника

```
Tick the active computation. Client must call this frequently with valid DeltaTime
parameter, as cancellation/restart cycles are based on time delay specified by CancelActiveOpDelaySeconds
```

<a id="sym-675991"></a>

## UE::Geometry::TBackgroundModelingComputeSource::CancelActiveCompute

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BackgroundModelingComputeSource.h, строка 172 · prototype

```
void UE::Geometry::TBackgroundModelingComputeSource::CancelActiveCompute()
```

[Разбор связанной реализации](symbols-0676.md#sym-675998)

Комментарий исходника

```
Cancel the active computation immediately and do not start a new one
```

<a id="sym-675992"></a>

## UE::Geometry::TBackgroundModelingComputeSource::NotifyActiveComputeInvalidated

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BackgroundModelingComputeSource.h, строка 178 · prototype

```
void UE::Geometry::TBackgroundModelingComputeSource::NotifyActiveComputeInvalidated()
```

[Разбор связанной реализации](symbols-0676.md#sym-676000)

Комментарий исходника

```
Cancel the active computation if one is running, after a delay of CancelActiveOpDelaySeconds.
Then start a new one.
```

<a id="sym-675993"></a>

## UE::Geometry::TBackgroundModelingComputeSource::CheckStatus

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BackgroundModelingComputeSource.h, строка 195 · prototype

```
FStatus UE::Geometry::TBackgroundModelingComputeSource::CheckStatus() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676001)

Комментарий исходника

```
Return status of the active background computation.
```

<a id="sym-675994"></a>

## UE::Geometry::TBackgroundModelingComputeSource::IsWaitingForBackgroundTasks

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BackgroundModelingComputeSource.h, строка 198 · function

```
bool UE::Geometry::TBackgroundModelingComputeSource::IsWaitingForBackgroundTasks(int32 & NumTasks) const
```

AST · строки 198–206

```
200 Если (bWaitingForActiveTasksToFinish)
202   Записывает в NumTasks значение *ActiveTaskCount
203   Возвращает NumTasks >= MaxActiveTaskCount
205 Возвращает false
```

<a id="sym-675995"></a>

## UE::Geometry::TBackgroundModelingComputeSource::ExtractResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BackgroundModelingComputeSource.h, строка 211 · prototype

```
TUniquePtr<OpType> UE::Geometry::TBackgroundModelingComputeSource::ExtractResult()
```

[Разбор связанной реализации](symbols-0677.md#sym-676002)

Комментарий исходника

```
@return The last computed Operator. This may only be called once, the caller then owns the Operator.
```

<a id="sym-675996"></a>

## UE::Geometry::TBackgroundModelingComputeSource::GetElapsedComputeTime

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BackgroundModelingComputeSource.h, строка 216 · function

```
double UE::Geometry::TBackgroundModelingComputeSource::GetElapsedComputeTime() const
```

AST · строки 216–223

```
217 Объявляет — FStatus Status = CheckStatus();
218 Если (Status.TaskStatus == EBackgroundComputeTaskStatus::InProgress)
220   Возвращает Status.ElapsedTime
222 Возвращает 0.
```

<a id="sym-675997"></a>

## UE::Geometry::TBackgroundModelingComputeSource::Tick

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BackgroundModelingComputeSource.h, строка 245 · function

```
void UE::Geometry::TBackgroundModelingComputeSource::Tick(float DeltaTime)
```

AST · строки 245–269

```
247 Обновляет AccumTime операцией += с (double)DeltaTime
249 Если (TaskState == EBackgroundComputeTaskState::WaitingToCancel)
251   Если ((AccumTime - LastInvalidateTime) > CancelActiveOpDelaySeconds)
253     Вызывает CancelActiveCompute()
255     Объявляет — int Active = *ActiveTaskCount;
256     Если (Active < MaxActiveTaskCount)
258       Записывает в bWaitingForActiveTasksToFinish значение false
259       Вызывает StartNewCompute()
261     Иначе
263       Записывает в bWaitingForActiveTasksToFinish значение true
265       Записывает в TaskState значение EBackgroundComputeTaskState::WaitingToCancel
```

<a id="sym-675998"></a>

## UE::Geometry::TBackgroundModelingComputeSource::CancelActiveCompute

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BackgroundModelingComputeSource.h, строка 274 · function

```
void UE::Geometry::TBackgroundModelingComputeSource::CancelActiveCompute()
```

AST · строки 274–282

```
276 Если (ActiveBackgroundTask != nullptr)
278   Вызывает ActiveBackgroundTask->CancelAndDelete()
279   Записывает в ActiveBackgroundTask значение nullptr
281 Записывает в TaskState значение EBackgroundComputeTaskState::NotActive
```

<a id="sym-675999"></a>

## UE::Geometry::TBackgroundModelingComputeSource::StartNewCompute

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BackgroundModelingComputeSource.h, строка 285 · function

```
void UE::Geometry::TBackgroundModelingComputeSource::StartNewCompute()
```

AST · строки 285–297

```
287 Вызывает check(ActiveBackgroundTask == nullptr)
289 Операция — (*ActiveTaskCount)++
290 Объявляет — TUniquePtr<OpType> NewOp = OperatorSource->MakeNewOperator();
291 Записывает в ActiveBackgroundTask значение new FAsyncTaskExecuterWithAbort<TModelingOpTask<OpType> >(MoveTemp(NewOp))
292 Записывает в ActiveBackgroundTask->TaskCounter значение ActiveTaskCount
293 Вызывает ActiveBackgroundTask->StartBackgroundTask()
295 Записывает в LastStartTime значение AccumTime
296 Записывает в TaskState значение EBackgroundComputeTaskState::ComputingResult
```

<a id="sym-676000"></a>

## UE::Geometry::TBackgroundModelingComputeSource::NotifyActiveComputeInvalidated

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/Public/BackgroundModelingComputeSource.h, строка 301 · function

```
void UE::Geometry::TBackgroundModelingComputeSource::NotifyActiveComputeInvalidated()
```

AST · строки 301–317

```
304 Если (TaskState == EBackgroundComputeTaskState::ComputingResult)
306   Записывает в LastInvalidateTime значение AccumTime
307   Записывает в TaskState значение EBackgroundComputeTaskState::WaitingToCancel
311 Если (TaskState == EBackgroundComputeTaskState::NotActive)
313   Вызывает StartNewCompute()
314   Завершает вызов без значения
```

