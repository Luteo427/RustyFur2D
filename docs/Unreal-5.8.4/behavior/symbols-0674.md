# Записи 673001–674000

[По модулям](README.md) · [Предыдущий том](symbols-0673.md) · [Следующий том](symbols-0675.md)

<a id="sym-673001"></a>

## UE::Geometry::SetToolOutputGeometrySelectionForTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/StoredMeshSelectionUtil.cpp, строка 83 · function

```
bool UE::Geometry::SetToolOutputGeometrySelectionForTarget(UInteractiveTool * Tool,UToolTarget * Target,const FGeometrySelection & OutputSelection)
```

Границы Ctags · строки 83–96

```
85 Объявляет — UGeometrySelectionManager* SelectionManager = Tool->GetToolManager()->GetContextObjectStore()->FindContext<UGeometrySelectionManager>();
86 Если (SelectionManager == nullptr)
88   Возвращает false
90 Объявляет — IPrimitiveComponentBackedTarget* TargetInterface = Cast<IPrimitiveComponentBackedTarget>(Target);
91 Если (TargetInterface == nullptr)
93   Возвращает false
95 Возвращает SelectionManager->SetSelectionForComponent(TargetInterface->GetOwnerComponent(), OutputSelection)
```

<a id="sym-673002"></a>

## UELocal::GetLoopRepresentativeVerts

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/StoredMeshSelectionUtil.cpp, строка 109 · function

```
FIndex2i UELocal::GetLoopRepresentativeVerts(const TArray<int32> & Verts)
```

AST · строки 109–126

```
111 Объявляет — int32 NumVerts = Verts.Num();
113 Объявляет — int32 MinVid = Verts[0];
115 Объявляет — int32 MinNeighbor = FMath::Min(Verts[1], Verts[NumVerts - 2]);
117 Цикл — for (int32 i = 1; i < NumVerts - 1; ++i)
119   Если (Verts[i] < MinVid)
121     Записывает в MinVid значение Verts[i]
122     Записывает в MinNeighbor значение FMath::Min(Verts[i - 1], Verts[i + 1])
125 Возвращает FIndex2i(MinVid, MinNeighbor)
```

<a id="sym-673003"></a>

## UE::Geometry::GetGroupEdgeRepresentativeVerts

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/StoredMeshSelectionUtil.cpp, строка 134 · function

```
UE::Geometry::FIndex2i UE::Geometry::GetGroupEdgeRepresentativeVerts(const FGroupTopology & TopologyIn,int GroupEdgeID,const FCompactMaps & CompactMaps)
```

Границы Ctags · строки 134–163

```
136 Вызывает check(GroupEdgeID >= 0 && GroupEdgeID < TopologyIn.Edges.Num())
138 Объявляет — const FGroupTopology::FGroupEdge& GroupEdge = TopologyIn.Edges[GroupEdgeID];
139 Объявляет — const TArray<int32>& Verts = GroupEdge.Span.Vertices;
141 Если (GroupEdge.EndpointCorners.A != IndexConstants::InvalidID)
144   Объявляет — int32 FirstVid = CompactMaps.GetVertexMapping(Verts[0]);
145   Объявляет — int32 FirstNeighbor = CompactMaps.GetVertexMapping(Verts[1]);
146   Объявляет — int32 LastVid = CompactMaps.GetVertexMapping(Verts.Last());
147   Объявляет — int32 LastNeighbor = CompactMaps.GetVertexMapping(Verts[Verts.Num() - 2]);
149   Возвращает FirstVid < LastVid ? FIndex2i(FMath::Min(FirstVid, FirstNeighbor), FMath::Max(FirstVid, FirstNeighbor)) : FIndex2i(FMath::Min(LastVid, LastNeighbor), FMath::Max(LastVid, LastNeighbor))
153 Иначе
155   Объявляет — TArray<int32> RemappedVerts;
156   Вызывает RemappedVerts.SetNum(Verts.Num())
157   Цикл — for (int32 i = 0; i < Verts.Num(); ++i)
159     Записывает в RemappedVerts[i] значение CompactMaps.GetVertexMapping(Verts[i])
161   Возвращает GetLoopRepresentativeVerts(RemappedVerts)
```

<a id="sym-673004"></a>

## UE::Geometry::GetGroupEdgeRepresentativeVerts

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/StoredMeshSelectionUtil.cpp, строка 165 · function

```
UE::Geometry::FIndex2i UE::Geometry::GetGroupEdgeRepresentativeVerts(const FGroupTopology & TopologyIn,int GroupEdgeID)
```

Границы Ctags · строки 165–187

```
167 Вызывает check(GroupEdgeID >= 0 && GroupEdgeID < TopologyIn.Edges.Num())
169 Объявляет — const FGroupTopology::FGroupEdge& GroupEdge = TopologyIn.Edges[GroupEdgeID];
170 Объявляет — const TArray<int32>& Verts = GroupEdge.Span.Vertices;
172 Если (GroupEdge.EndpointCorners.A != IndexConstants::InvalidID)
174   Объявляет — int32 FirstVid = Verts[0];
175   Объявляет — int32 FirstNeighbor = Verts[1];
176   Объявляет — int32 LastVid = Verts.Last();
177   Объявляет — int32 LastNeighbor = Verts[Verts.Num() - 2];
179   Возвращает FirstVid < LastVid ? FIndex2i(FMath::Min(FirstVid, FirstNeighbor), FMath::Max(FirstVid, FirstNeighbor)) : FIndex2i(FMath::Min(LastVid, LastNeighbor), FMath::Max(LastVid, LastNeighbor))
183 Иначе
185   Возвращает GetLoopRepresentativeVerts(Verts)
```

<a id="sym-673005"></a>

## ToolSelectionUtil::SetNewActorSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/ToolSelectionUtil.cpp, строка 25 · function

```
void ToolSelectionUtil::SetNewActorSelection(UInteractiveToolManager * ToolManager,AActor * Actor)
```

AST · строки 25–31

```
27 Объявляет — FSelectedObjectsChangeList NewSelection;
28 Записывает в NewSelection.ModificationType значение ESelectedObjectsModificationType::Replace
29 Вызывает NewSelection.Actors.Add(Actor)
30 Вызывает ToolManager->RequestSelectionChange(NewSelection)
```

<a id="sym-673006"></a>

## ToolSelectionUtil::SetNewActorSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/ToolSelectionUtil.cpp, строка 34 · function

```
void ToolSelectionUtil::SetNewActorSelection(UInteractiveToolManager * ToolManager,const TArray<AActor * > & Actors)
```

AST · строки 34–43

```
36 Объявляет — FSelectedObjectsChangeList NewSelection;
37 Записывает в NewSelection.ModificationType значение ESelectedObjectsModificationType::Replace
38 Перебор — for (AActor* Actor : Actors)
40   Вызывает NewSelection.Actors.Add(Actor)
42 Вызывает ToolManager->RequestSelectionChange(NewSelection)
```

<a id="sym-673007"></a>

## ToolSelectionUtil::AccumulateSelectionElements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/ToolSelectionUtil.cpp, строка 45 · function

```
bool ToolSelectionUtil::AccumulateSelectionElements(FGeometrySelectionElements & Elements,const FGeometrySelection & Selection,const FDynamicMesh3 & SourceMesh,const FGroupTopology * GroupTopology,const FTransform * ApplyTransform,bool bMapFacesToEdges)
```

AST · строки 45–60

```
53 Возвращает AccumulateSelectionElements( Elements, Selection, SourceMesh, GroupTopology, ApplyTransform, EEnumerateSelectionMapping::Default | (bMapFacesToEdges ? EEnumerateSelectionMapping::FacesToEdges : EEnumerateSelectionMapping::None))
```

<a id="sym-673008"></a>

## ToolSelectionUtil::AccumulateSelectionElements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/ToolSelectionUtil.cpp, строка 62 · function

```
bool ToolSelectionUtil::AccumulateSelectionElements(FGeometrySelectionElements & Elements,const FGeometrySelection & Selection,const FDynamicMesh3 & SourceMesh,const FGroupTopology * GroupTopology,const FTransform * ApplyTransform,const EEnumerateSelectionMapping Flags)
```

AST · строки 62–89

```
70 Объявляет — auto AddPoint = [&Elements](uint32 Vid, const FVector3d& Point) { Elements.Points.Add(Point); };
71 Объявляет — auto AddSegment = [&Elements](uint32 Eid, const FSegment3d& Segment) { Elements.Segments.Add(Segment); };
72 Объявляет — auto AddTriangle = [&Elements](uint32 Tid, const FTriangle3d& Triangle) { Elements.Triangles.Add(Triangle); };
74 Если (Selection.TopologyType == EGeometryTopologyType::Polygroup)
76   Если (GroupTopology)
78     Возвращает EnumeratePolygroupSelectionElements(Selection, SourceMesh, GroupTopology, AddPoint, AddSegment, AddTriangle, ApplyTransform, Flags)
82   Объявляет — const FGroupTopology ComputedGroupTopology(&SourceMesh, true);
83   Возвращает EnumeratePolygroupSelectionElements(Selection, SourceMesh, &ComputedGroupTopology, AddPoint, AddSegment, AddTriangle, ApplyTransform, Flags)
87 Возвращает EnumerateTriangleSelectionElements(Selection, SourceMesh, AddPoint, AddSegment, AddTriangle, ApplyTransform, Flags)
```

<a id="sym-673009"></a>

## ToolSelectionUtil::AccumulateSelectionElements::__anon1518bfb40102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/ToolSelectionUtil.cpp, строка 70 · function

```
ToolSelectionUtil::AccumulateSelectionElements::__anon1518bfb40102(uint32 Vid, const FVector3d& Point)
```

Лямбда AST · строки 70–70

```
70 Захват лямбды — [&Elements]
70 Вызывает Elements.Points.Add(Point)
```

<a id="sym-673010"></a>

## ToolSelectionUtil::AccumulateSelectionElements::__anon1518bfb40202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/ToolSelectionUtil.cpp, строка 71 · function

```
ToolSelectionUtil::AccumulateSelectionElements::__anon1518bfb40202(uint32 Eid, const FSegment3d& Segment)
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — [&Elements]
71 Вызывает Elements.Segments.Add(Segment)
```

<a id="sym-673011"></a>

## ToolSelectionUtil::AccumulateSelectionElements::__anon1518bfb40302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/ToolSelectionUtil.cpp, строка 72 · function

```
ToolSelectionUtil::AccumulateSelectionElements::__anon1518bfb40302(uint32 Tid, const FTriangle3d& Triangle)
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — [&Elements]
72 Вызывает Elements.Triangles.Add(Triangle)
```

<a id="sym-673012"></a>

## ToolSelectionUtil::DebugRenderGeometrySelectionElements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/ToolSelectionUtil.cpp, строка 91 · function

```
void ToolSelectionUtil::DebugRenderGeometrySelectionElements(IToolsContextRenderAPI * RenderAPI,const FGeometrySelectionElements & Elements,bool bIsPreview)
```

AST · строки 91–103

```
96 Вызывает DebugRender( RenderAPI, Elements, bIsPreview ? 1.f : 3.f, bIsPreview ? FLinearColor(1, 1, 0, 1) : FLinearColor(0, 0.3f, 0.95f, 1), bIsPreview ? 5.f : 10.f, bIsPreview ? FLinearColor(1, 1, 0, 1) : FLinearColor(0, 0.3f, 0.95f, 1))
```

<a id="sym-673013"></a>

## ToolSelectionUtil::DebugRender

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/ToolSelectionUtil.cpp, строка 105 · function

```
void ToolSelectionUtil::DebugRender(IToolsContextRenderAPI * RenderAPI,const UE::Geometry::FGeometrySelectionElements & Elements,float LineThickness,FLinearColor LineColor,float PointSize,FLinearColor PointColor,float DepthBias,FLinearColor FillColor)
```

AST · строки 105–165

```
115 Если (RenderAPI == nullptr)
117   Завершает вызов без значения
120 Объявляет — FPrimitiveDrawInterface* CurrentPDI = RenderAPI->GetPrimitiveDrawInterface();
123 Объявляет — FDynamicMeshBuilder MeshBuilder(CurrentPDI->View->GetFeatureLevel());
124 Объявляет — int32 DepthPriority = SDPG_World;
125 Объявляет — FVector2f UVs[3] = { FVector2f(0,0), FVector2f(0,1), FVector2f(1,1) };
126 Объявляет — FVector3f Normal = FVector3f(0, 0, 1);
127 Объявляет — FVector3f Tangent = FVector3f(1, 0, 0);
128 Перебор — for (const FTriangle3d& Triangle : Elements.Triangles)
130   Объявляет — int32 V0 = MeshBuilder.AddVertex(FDynamicMeshVertex((FVector3f)Triangle.V[0], Tangent, Normal, UVs[0], FColor::White));
131   Объявляет — int32 V1 = MeshBuilder.AddVertex(FDynamicMeshVertex((FVector3f)Triangle.V[1], Tangent, Normal, UVs[1], FColor::White));
132   Объявляет — int32 V2 = MeshBuilder.AddVertex(FDynamicMeshVertex((FVector3f)Triangle.V[2], Tangent, Normal, UVs[2], FColor::White));
133   Вызывает MeshBuilder.AddTriangle(V0, V1, V2)
139 Объявляет — TObjectPtr<class UMaterialInstanceDynamic> MeshElementSelectionFillColor;
140 Записывает в MeshElementSelectionFillColor значение UMaterialInstanceDynamic::Create((UMaterialInterface*)GEngine->ConstraintLimitMaterial, NULL)
141 Вызывает MeshElementSelectionFillColor->SetVectorParameterValue(FName("Color"), FillColor)
142 Вызывает MeshElementSelectionFillColor->SetScalarParameterValue(FName("Desaturation"), 0.6f)
143 Объявляет — FMaterialRenderProxy* MaterialRenderProxy = MeshElementSelectionFillColor->GetRenderProxy();
146 Вызывает MeshBuilder.Draw(CurrentPDI, FMatrix::Identity, MaterialRenderProxy, DepthPriority, false, false)
148 Объявляет — FToolDataVisualizer Visualizer;
149 Записывает в Visualizer.DepthBias значение DepthBias
150 Вызывает Visualizer.BeginFrame(RenderAPI)
152 Вызывает Visualizer.SetLineParameters(LineColor, LineThickness)
153 Вызывает Visualizer.SetPointParameters(PointColor, PointSize)
155 Перебор — for (const FSegment3d& Segment : Elements.Segments)
157   Вызывает Visualizer.DrawLine(Segment.StartPoint(), Segment.EndPoint())
159 Перебор — for (const FVector3d& Point : Elements.Points)
161   Вызывает Visualizer.DrawPoint(Point)
164 Вызывает Visualizer.EndFrame()
```

<a id="sym-673014"></a>

## FSelectionRenderHelper::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/ToolSelectionUtil.cpp, строка 167 · function

```
void FSelectionRenderHelper::Initialize(const FGeometrySelection & Selection,const FDynamicMesh3 & SourceMesh,const FGroupTopology * Topology,const FTransform * ApplyTransform)
```

AST · строки 167–174

```
172 Объявляет — bool bSuccess = ToolSelectionUtil::AccumulateSelectionElements(Elements, Selection, SourceMesh, Topology, ApplyTransform, EEnumerateSelectionMapping::Default | EEnumerateSelectionMapping::None);
173 Вызывает ensure(bSuccess)
```

<a id="sym-673015"></a>

## FSelectionRenderHelper::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/ToolSelectionUtil.cpp, строка 176 · function

```
void FSelectionRenderHelper::Render(IToolsContextRenderAPI * RenderAPI) const
```

Передаёт управление ToolSelectionUtil::DebugRenderGeometrySelectionElements с аргументами RenderAPI, Elements, false. Сам вызов записан как отдельная инструкция.

AST · строки 176–182

```
181 Вызывает ToolSelectionUtil::DebugRenderGeometrySelectionElements(RenderAPI, Elements, false)
```

<a id="sym-673016"></a>

## FBasePositionSnapSolver3::FBasePositionSnapSolver3

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/BasePositionSnapSolver3.cpp, строка 10 · function

```
FBasePositionSnapSolver3::FBasePositionSnapSolver3()
```

AST · строки 10–18

```
13 Записывает в SnapMetricFunc значение [](const FVector3d& A, const FVector3d& B) { return Distance(A, B); }
15 Записывает в SnapMetricTolerance значение 1.0
17 Вызывает FBasePositionSnapSolver3::Reset()
```

<a id="sym-673017"></a>

## FBasePositionSnapSolver3::FBasePositionSnapSolver3::__anond1ac5ddc0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/BasePositionSnapSolver3.cpp, строка 14 · function

```
FBasePositionSnapSolver3::FBasePositionSnapSolver3::__anond1ac5ddc0102(const FVector3d& A, const FVector3d& B)
```

Лямбда AST · строки 14–14

```
14 Захват лямбды — []
14 Возвращает Distance(A, B)
```

<a id="sym-673018"></a>

## FBasePositionSnapSolver3::Reset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/BasePositionSnapSolver3.cpp, строка 20 · function

```
void FBasePositionSnapSolver3::Reset()
```

AST · строки 20–26

```
22 Вызывает TargetPoints.Reset()
23 Вызывает TargetLines.Reset()
24 Вызывает TargetCircles.Reset()
25 Вызывает ResetActiveSnap()
```

<a id="sym-673019"></a>

## FBasePositionSnapSolver3::ResetActiveSnap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/BasePositionSnapSolver3.cpp, строка 28 · function

```
void FBasePositionSnapSolver3::ResetActiveSnap()
```

Передаёт управление ClearActiveSnapData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает ClearActiveSnapData()
```

<a id="sym-673020"></a>

## FBasePositionSnapSolver3::AddPointTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/BasePositionSnapSolver3.cpp, строка 33 · function

```
void FBasePositionSnapSolver3::AddPointTarget(const FVector3d & Position,int TargetID,int Priority)
```

AST · строки 33–41

```
35 Объявляет — FSnapTargetPoint Point;
36 Записывает в Point.Position значение Position
37 Записывает в Point.TargetID значение TargetID
38 Записывает в Point.Priority значение Priority
39 Записывает в Point.bHaveCustomMetric значение false
40 Вызывает TargetPoints.Add(Point)
```

<a id="sym-673021"></a>

## FBasePositionSnapSolver3::AddPointTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/BasePositionSnapSolver3.cpp, строка 44 · function

```
void FBasePositionSnapSolver3::AddPointTarget(const FVector3d & Position,int TargetID,const FCustomMetric & CustomMetric,int Priority)
```

AST · строки 44–53

```
46 Объявляет — FSnapTargetPoint Point;
47 Записывает в Point.Position значение Position
48 Записывает в Point.TargetID значение TargetID
49 Записывает в Point.Priority значение Priority
50 Записывает в Point.bHaveCustomMetric значение true
51 Записывает в Point.CustomMetric значение CustomMetric
52 Вызывает TargetPoints.Add(Point)
```

<a id="sym-673022"></a>

## FBasePositionSnapSolver3::RemovePointTargetsByID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/BasePositionSnapSolver3.cpp, строка 55 · function

```
bool FBasePositionSnapSolver3::RemovePointTargetsByID(int TargetID)
```

AST · строки 55–69

```
57 Объявляет — bool bRemoved = false;
58 Объявляет — int Num = TargetPoints.Num();
59 Цикл — for (int k = 0; k < Num; ++k)
61   Если (TargetPoints[k].TargetID == TargetID)
63     Вызывает TargetPoints.RemoveAtSwap(k)
64     Операция — k--
64     Операция — Num--
65     Записывает в bRemoved значение true
68 Возвращает bRemoved
```

<a id="sym-673023"></a>

## FBasePositionSnapSolver3::AddLineTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/BasePositionSnapSolver3.cpp, строка 73 · function

```
void FBasePositionSnapSolver3::AddLineTarget(const FLine3d & Line,int TargetID,int Priority)
```

AST · строки 73–77

```
75 Объявляет — FSnapTargetLine Target = { Line, TargetID, Priority };
76 Вызывает TargetLines.Add(Target)
```

<a id="sym-673024"></a>

## FBasePositionSnapSolver3::RemoveLineTargetsByID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/BasePositionSnapSolver3.cpp, строка 80 · function

```
bool FBasePositionSnapSolver3::RemoveLineTargetsByID(int TargetID)
```

AST · строки 80–94

```
82 Объявляет — bool bRemoved = false;
83 Объявляет — int Num = TargetLines.Num();
84 Цикл — for (int k = 0; k < Num; ++k)
86   Если (TargetLines[k].TargetID == TargetID)
88     Вызывает TargetLines.RemoveAtSwap(k)
89     Операция — k--
89     Операция — Num--
90     Записывает в bRemoved значение true
93 Возвращает bRemoved
```

<a id="sym-673025"></a>

## FBasePositionSnapSolver3::AddCircleTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/BasePositionSnapSolver3.cpp, строка 99 · function

```
void FBasePositionSnapSolver3::AddCircleTarget(const FCircle3d & Circle,int TargetID,int Priority)
```

AST · строки 99–103

```
101 Объявляет — FSnapTargetCircle Target = { Circle, TargetID, Priority };
102 Вызывает TargetCircles.Add(Target)
```

<a id="sym-673026"></a>

## FBasePositionSnapSolver3::RemoveCircleTargetsByID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/BasePositionSnapSolver3.cpp, строка 106 · function

```
bool FBasePositionSnapSolver3::RemoveCircleTargetsByID(int TargetID)
```

AST · строки 106–120

```
108 Объявляет — bool bRemoved = false;
109 Объявляет — int Num = TargetCircles.Num();
110 Цикл — for (int k = 0; k < Num; ++k)
112   Если (TargetCircles[k].TargetID == TargetID)
114     Вызывает TargetCircles.RemoveAtSwap(k)
115     Операция — k--
115     Операция — Num--
116     Записывает в bRemoved значение true
119 Возвращает bRemoved
```

<a id="sym-673027"></a>

## FBasePositionSnapSolver3::AddIgnoreTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/BasePositionSnapSolver3.cpp, строка 125 · function

```
void FBasePositionSnapSolver3::AddIgnoreTarget(int TargetID)
```

Передаёт управление IgnoreTargets.Add с аргументами TargetID. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает IgnoreTargets.Add(TargetID)
```

<a id="sym-673028"></a>

## FBasePositionSnapSolver3::RemoveIgnoreTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/BasePositionSnapSolver3.cpp, строка 130 · function

```
void FBasePositionSnapSolver3::RemoveIgnoreTarget(int TargetID)
```

Передаёт управление IgnoreTargets.Remove с аргументами TargetID. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает IgnoreTargets.Remove(TargetID)
```

<a id="sym-673029"></a>

## FBasePositionSnapSolver3::IsIgnored

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/BasePositionSnapSolver3.cpp, строка 135 · function

```
bool FBasePositionSnapSolver3::IsIgnored(int TargetID) const
```

Возвращает результат IgnoreTargets.Contains с аргументами TargetID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает IgnoreTargets.Contains(TargetID)
```

<a id="sym-673030"></a>

## FBasePositionSnapSolver3::FindIndexOfBestSnapInSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/BasePositionSnapSolver3.cpp, строка 141 · function

```
int32 FBasePositionSnapSolver3::FindIndexOfBestSnapInSet(const TArray<FSnapTargetPoint> & TestTargets,double & MinMetric,int & MinPriority,const TFunction<FVector3d (const FVector3d &)> & GetSnapPointFromFunc)
```

AST · строки 141–188

```
144 Объявляет — int32 BestIndex = -1;
145 Объявляет — int NumTargets = TestTargets.Num();
146 Цикл — for (int k = 0; k < NumTargets; ++k)
148   Если (TestTargets[k].Priority > MinPriority)
150     Переходит к следующей итерации — continue;
152   Если (IgnoreTargets.Contains(TestTargets[k].TargetID))
154     Переходит к следующей итерации — continue;
157   Объявляет — double TestMetric = SnapMetricTolerance;
158   Если (TestTargets[k].bHaveCustomMetric)
160     Выбор ветви — switch (TestTargets[k].CustomMetric.Type)
162       Ветка ECustomMetricType::MinValue
163         Записывает в TestMetric значение FMathd::Min(SnapMetricTolerance, TestTargets[k].CustomMetric.Value)
164         Выходит из ближайшего цикла или switch — break;
165       Ветка ECustomMetricType::Multiplier
166         Записывает в TestMetric значение TestTargets[k].CustomMetric.Value * SnapMetricTolerance
167         Выходит из ближайшего цикла или switch — break;
168       Ветка ECustomMetricType::ReplaceValue
169         Записывает в TestMetric значение TestTargets[k].CustomMetric.Value
170         Выходит из ближайшего цикла или switch — break;
174   Объявляет — FVector3d SnapPoint = GetSnapPointFromFunc(TestTargets[k].Position);
175   Объявляет — double Metric = SnapMetricFunc(SnapPoint, TestTargets[k].Position);
177   Если (Metric < TestMetric)
179     Если (Metric < MinMetric || TestTargets[k].Priority < MinPriority)
181       Записывает в MinMetric значение Metric
182       Записывает в BestIndex значение k
183       Записывает в MinPriority значение TestTargets[k].Priority
187 Возвращает BestIndex
```

<a id="sym-673031"></a>

## FBasePositionSnapSolver3::FindBestSnapInSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/BasePositionSnapSolver3.cpp, строка 190 · function

```
const FBasePositionSnapSolver3::FSnapTargetPoint * FBasePositionSnapSolver3::FindBestSnapInSet(const TArray<FSnapTargetPoint> & TestTargets,double & MinMetric,int & MinPriority,const TFunction<FVector3d (const FVector3d &)> & GetSnapPointFromFunc)
```

AST · строки 190–200

```
193 Объявляет — const FSnapTargetPoint* BestTarget = nullptr;
194 Объявляет — int32 BestIndex = FindIndexOfBestSnapInSet(TestTargets, MinMetric, MinPriority, GetSnapPointFromFunc);
195 Если (BestIndex >= 0)
197   Записывает в BestTarget значение &TestTargets[BestIndex]
199 Возвращает BestTarget
```

<a id="sym-673032"></a>

## FBasePositionSnapSolver3::TestSnapTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/BasePositionSnapSolver3.cpp, строка 203 · function

```
bool FBasePositionSnapSolver3::TestSnapTarget(const FSnapTargetPoint & Target,double MinMetric,int MinPriority,const TFunction<FVector3d (const FVector3d &)> & GetSnapPointFromFunc)
```

AST · строки 203–216

```
206 Если (Target.Priority <= MinPriority)
208   Объявляет — FVector3d SnapPoint = GetSnapPointFromFunc(Target.Position);
209   Объявляет — double Metric = SnapMetricFunc(SnapPoint, Target.Position);
210   Если (Metric < SnapMetricTolerance && Metric < MinMetric)
212     Возвращает true
215 Возвращает false
```

<a id="sym-673033"></a>

## FBasePositionSnapSolver3::SetActiveSnapData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/BasePositionSnapSolver3.cpp, строка 221 · function

```
void FBasePositionSnapSolver3::SetActiveSnapData(const FSnapTargetPoint & TargetPoint,const FVector3d & FromPoint,const FVector3d & ToPoint,double Metric)
```

AST · строки 221–228

```
223 Записывает в bHaveActiveSnap значение true
224 Записывает в ActiveSnapTarget значение TargetPoint
225 Записывает в ActiveSnapFromPoint значение FromPoint
226 Записывает в ActiveSnapToPoint значение ToPoint
227 Записывает в SnappedPointMetric значение Metric
```

<a id="sym-673034"></a>

## FBasePositionSnapSolver3::ClearActiveSnapData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/BasePositionSnapSolver3.cpp, строка 230 · function

```
void FBasePositionSnapSolver3::ClearActiveSnapData()
```

Выполняет присваивание bHaveActiveSnap из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 230–233

```
232 Записывает в bHaveActiveSnap значение false
```

<a id="sym-673035"></a>

## UModelingSceneSnappingManager::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 40 · function

```
void UModelingSceneSnappingManager::Initialize(TObjectPtr<UInteractiveToolsContext> ToolsContext)
```

AST · строки 40–61

```
42 Записывает в ParentContext значение ToolsContext
44 Записывает в QueriesAPI значение (ParentContext && ParentContext->ToolManager) ? ParentContext->ToolManager->GetContextQueriesAPI() : nullptr
47 Записывает в SpatialCache значение MakeShared<FSceneGeometrySpatialCache>()
49 Ветка препроцессора — #if WITH_EDITOR
50   Записывает в OnObjectModifiedHandler значение FCoreUObjectDelegates::OnObjectModified.AddLambda([this](UObject* Object) { HandleGlobalObjectModifiedDelegate(Object); })
54   Если (GEngine)
56     Записывает в OnComponentTransformChangedHandle значение GEngine->OnComponentTransformChanged().AddLambda([this](USceneComponent* Component, ETeleportType) { HandleGlobalComponentTransformChangedDelegate(Component); })
```

<a id="sym-673036"></a>

## UModelingSceneSnappingManager::Initialize::__anon529922a40102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 50 · function

```
UModelingSceneSnappingManager::Initialize::__anon529922a40102(UObject* Object)
```

Лямбда AST · строки 50–52

```
50 Захват лямбды — [this]
51 Вызывает HandleGlobalObjectModifiedDelegate(Object)
```

<a id="sym-673037"></a>

## UModelingSceneSnappingManager::Initialize::__anon529922a40202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 56 · function

```
UModelingSceneSnappingManager::Initialize::__anon529922a40202(USceneComponent* Component, ETeleportType)
```

Лямбда AST · строки 56–58

```
56 Захват лямбды — [this]
57 Вызывает HandleGlobalComponentTransformChangedDelegate(Component)
```

<a id="sym-673038"></a>

## UModelingSceneSnappingManager::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 63 · function

```
void UModelingSceneSnappingManager::Shutdown()
```

AST · строки 63–73

```
65 Ветка препроцессора — #if WITH_EDITOR
66   Вызывает FCoreUObjectDelegates::OnObjectModified.Remove(OnObjectModifiedHandler)
68   Если (GEngine)
70     Вызывает GEngine->OnComponentTransformChanged().Remove(OnComponentTransformChangedHandle)
```

<a id="sym-673039"></a>

## UModelingSceneSnappingManager::IsComponentTypeSupported

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 76 · function

```
bool UModelingSceneSnappingManager::IsComponentTypeSupported(const UPrimitiveComponent * Component) const
```

AST · строки 76–82

```
79 Возвращает ( Cast<UStaticMeshComponent>(Component) != nullptr || Cast<UBrushComponent>(Component) != nullptr || Cast<UDynamicMeshComponent>(Component) != nullptr )
```

<a id="sym-673040"></a>

## UModelingSceneSnappingManager::OnActorAdded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 84 · function

```
void UModelingSceneSnappingManager::OnActorAdded(AActor * Actor,TFunctionRef<bool (UPrimitiveComponent *)> PrimitiveFilter)
```

AST · строки 84–108

```
89 Если (Cast<AInternalToolFrameworkActor>(Actor) != nullptr)
91   Завершает вызов без значения
94 Объявляет — TArray<AActor*> AllActors;
95 Вызывает Actor->GetAllChildActors(AllActors, true)
96 Вызывает AllActors.Add(Actor)
97 Перебор — for (AActor* ProcessActor : AllActors)
99   Перебор — for (UActorComponent* Component : ProcessActor->GetComponents())
101     Объявляет — UPrimitiveComponent* PrimComponent = Cast<UPrimitiveComponent>(Component);
102     Если (PrimComponent && PrimitiveFilter(PrimComponent) )
104       Вызывает OnComponentAdded(PrimComponent)
```

<a id="sym-673041"></a>

## UModelingSceneSnappingManager::OnActorRemoved

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 110 · function

```
void UModelingSceneSnappingManager::OnActorRemoved(AActor * Actor)
```

AST · строки 110–125

```
113 Объявляет — TArray<UPrimitiveComponent*> ToRemove;
114 Перебор — for (TPair<UPrimitiveComponent*, AActor*> Pair : ComponentToActorMap)
116   Если (Pair.Value == Actor)
118     Вызывает ToRemove.Add(Pair.Key)
121 Перебор — for (UPrimitiveComponent* Component : ToRemove)
123   Вызывает OnComponentRemoved(Component)
```

<a id="sym-673042"></a>

## UModelingSceneSnappingManager::OnComponentAdded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 127 · function

```
void UModelingSceneSnappingManager::OnComponentAdded(UPrimitiveComponent * Component)
```

AST · строки 127–152

```
129 Если (Component->GetOwner() == nullptr)
131   Завершает вызов без значения
133 Если (IsComponentTypeSupported(Component) == false)
135   Завершает вызов без значения
138 Объявляет — UE::Geometry::FSceneGeometryID GeometryID;
139 Вызывает SpatialCache->EnableComponentTracking(Component, GeometryID)
141 Вызывает ComponentToActorMap.Add(Component, Component->GetOwner())
145 Если (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(Component))
147   Вызывает DynamicMeshComponent->OnMeshChanged.AddUObject(this, &UModelingSceneSnappingManager::HandleDynamicMeshModifiedDelegate, DynamicMeshComponent)
149   Вызывает DynamicMeshComponents.Add(DynamicMeshComponent, TWeakObjectPtr<UDynamicMeshComponent>(DynamicMeshComponent) )
```

<a id="sym-673043"></a>

## UModelingSceneSnappingManager::OnComponentRemoved

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 154 · function

```
void UModelingSceneSnappingManager::OnComponentRemoved(UPrimitiveComponent * Component)
```

AST · строки 154–172

```
156 Вызывает SpatialCache->DisableComponentTracking(Component)
157 Вызывает ComponentToActorMap.Remove(Component)
161 Объявляет — TWeakObjectPtr<UDynamicMeshComponent>* FoundDynamicMesh = DynamicMeshComponents.Find(Component);
162 Если (FoundDynamicMesh != nullptr)
164   Если (FoundDynamicMesh->IsValid())
166     Объявляет — UDynamicMeshComponent* DynamicMeshComponent = FoundDynamicMesh->Get();
167     Вызывает DynamicMeshComponent->OnMeshChanged.RemoveAll(this)
170   Вызывает DynamicMeshComponents.Remove(Component)
```

<a id="sym-673044"></a>

## UModelingSceneSnappingManager::HandleGlobalObjectModifiedDelegate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 175 · function

```
void UModelingSceneSnappingManager::HandleGlobalObjectModifiedDelegate(UObject * Object)
```

AST · строки 175–187

```
177 Если (Cast<UDynamicMeshComponent>(Object))
179   Завершает вызов без значения
182 Объявляет — UPrimitiveComponent* PrimComponent = Cast<UPrimitiveComponent>(Object);
183 Если (PrimComponent)
185   Вызывает OnComponentModified(PrimComponent)
```

<a id="sym-673045"></a>

## UModelingSceneSnappingManager::OnComponentModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 189 · function

```
void UModelingSceneSnappingManager::OnComponentModified(UActorComponent * Component)
```

AST · строки 189–197

```
191 Объявляет — const bool bDeferRebuild = false;
192 Объявляет — UPrimitiveComponent* PrimComponent = Cast<UPrimitiveComponent>(Component);
193 Если (PrimComponent)
195   Вызывает SpatialCache->NotifyGeometryUpdate(PrimComponent, bDeferRebuild)
```

<a id="sym-673046"></a>

## UModelingSceneSnappingManager::HandleGlobalComponentTransformChangedDelegate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 200 · function

```
void UModelingSceneSnappingManager::HandleGlobalComponentTransformChangedDelegate(USceneComponent * Component)
```

AST · строки 200–207

```
202 Объявляет — UPrimitiveComponent* PrimComponent = Cast<UPrimitiveComponent>(Component);
203 Если (PrimComponent && ComponentToActorMap.Contains(PrimComponent))
205   Вызывает SpatialCache->NotifyTransformUpdate(PrimComponent)
```

<a id="sym-673047"></a>

## UModelingSceneSnappingManager::HandleDynamicMeshModifiedDelegate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 210 · function

```
void UModelingSceneSnappingManager::HandleDynamicMeshModifiedDelegate(UDynamicMeshComponent * Component)
```

AST · строки 210–221

```
212 Если (bQueueModifiedDynamicMeshUpdates)
214   Вызывает PendingModifiedDynamicMeshes.Add(Component)
216 Иначе
218   Объявляет — const bool bDeferRebuild = false;
219   Вызывает SpatialCache->NotifyGeometryUpdate(Component, bDeferRebuild)
```

<a id="sym-673048"></a>

## UModelingSceneSnappingManager::PauseSceneGeometryUpdates

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 227 · function

```
void UModelingSceneSnappingManager::PauseSceneGeometryUpdates()
```

AST · строки 227–231

```
229 Вызывает ensure(bQueueModifiedDynamicMeshUpdates == false)
230 Записывает в bQueueModifiedDynamicMeshUpdates значение true
```

<a id="sym-673049"></a>

## UModelingSceneSnappingManager::UnPauseSceneGeometryUpdates

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 234 · function

```
void UModelingSceneSnappingManager::UnPauseSceneGeometryUpdates(bool bImmediateRebuilds)
```

AST · строки 234–245

```
236 Если (ensure(bQueueModifiedDynamicMeshUpdates))
238   Перебор — for (UDynamicMeshComponent* Component : PendingModifiedDynamicMeshes)
240     Вызывает SpatialCache->NotifyGeometryUpdate(Component, !bImmediateRebuilds)
242   Вызывает PendingModifiedDynamicMeshes.Reset()
243   Записывает в bQueueModifiedDynamicMeshUpdates значение false
```

<a id="sym-673050"></a>

## UModelingSceneSnappingManager::BuildSpatialCacheForWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 249 · function

```
void UModelingSceneSnappingManager::BuildSpatialCacheForWorld(UWorld * World,TFunctionRef<bool (AActor *)> ActorFilter,TFunctionRef<bool (UPrimitiveComponent *)> PrimitiveFilter)
```

AST · строки 249–261

```
254 Цикл — for ( TActorIterator<AActor> ActorItr(World); ActorItr; ++ActorItr)
256   Если (ActorFilter(*ActorItr))
258     Вызывает OnActorAdded(*ActorItr, PrimitiveFilter)
```

<a id="sym-673051"></a>

## UModelingSceneSnappingManager::ExecuteSceneSnapQuery

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 264 · function

```
bool UModelingSceneSnappingManager::ExecuteSceneSnapQuery(const FSceneSnapQueryRequest & Request,TArray<FSceneSnapQueryResult> & Results) const
```

AST · строки 264–276

```
266 Выбор ветви — switch (Request.RequestType)
268   Ветка ESceneSnapQueryType::Position
269     Возвращает ExecuteSceneSnapQueryPosition(Request, Results)
270   Ветка ESceneSnapQueryType::Rotation
271     Возвращает ExecuteSceneSnapQueryRotation(Request, Results)
272   Ветка default
273     Вызывает check(!"Only Position and Rotation Snap Queries are supported")
275 Возвращает false
```

<a id="sym-673052"></a>

## UModelingSceneSnappingManager::ExecuteSceneSnapQueryRotation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 279 · function

```
bool UModelingSceneSnappingManager::ExecuteSceneSnapQueryRotation(const FSceneSnapQueryRequest & Request,TArray<FSceneSnapQueryResult> & Results) const
```

AST · строки 279–303

```
281 Если (!QueriesAPI)
283   Возвращает false
286 Если ((Request.TargetTypes & ESceneSnapQueryTargetType::Grid) != ESceneSnapQueryTargetType::None)
288   Объявляет — FToolContextSnappingConfiguration SnappingConfig = QueriesAPI->GetCurrentSnappingSettings();
289   Если (SnappingConfig.bEnableRotationGridSnapping)
291     Объявляет — FRotator Rotator(Request.DeltaRotation);
292     Объявляет — FRotator RotGrid = Request.RotGridSize.Get(SnappingConfig.RotationGridAngles);
293     Записывает в Rotator значение Rotator.GridSnap(RotGrid)
295     Объявляет — FSceneSnapQueryResult SnapResult;
296     Записывает в SnapResult.TargetType значение ESceneSnapQueryTargetType::Grid
297     Записывает в SnapResult.DeltaRotation значение Rotator.Quaternion()
298     Вызывает Results.Add(SnapResult)
299     Возвращает true
302 Возвращает false
```

<a id="sym-673053"></a>

## FindNearestVisibleObjectHit_Internal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 309 · function

```
bool FindNearestVisibleObjectHit_Internal(UWorld * World,FHitResult & HitResultOut,const FRay3d & Ray,bool bIsSceneGeometrySnapQuery,const FSceneQueryVisibilityFilter & VisibilityFilter,UE::Geometry::FSceneGeometrySpatialCache * SpatialCache)
```

AST · строки 309–357

```
317 Объявляет — FCollisionObjectQueryParams ObjectQueryParams(FCollisionObjectQueryParams::AllObjects);
318 Объявляет — FCollisionQueryParams QueryParams = FCollisionQueryParams::DefaultQueryParam;
319 Записывает в QueryParams.bTraceComplex значение true
320 Записывает в QueryParams.bReturnFaceIndex значение bIsSceneGeometrySnapQuery
324 Объявляет — TArray<FHitResult> OutHits;
325 Объявляет — FVector RayEnd = (FVector)(Ray.PointAt(HALF_WORLD_MAX));
326 Если (World->LineTraceMultiByObjectType(OutHits, (FVector)Ray.Origin, RayEnd, ObjectQueryParams, QueryParams) == false)
328   Возвращает false
331 Объявляет — bool bEnableVolumes = CVarEnableModelingVolumeSnapping.GetValueOnAnyThread();
333 Объявляет — double NearestVisible = TNumericLimits<double>::Max();
334 Перебор — for (const FHitResult& CurResult : OutHits)
337   Если (SpatialCache && SpatialCache->HaveCacheForComponent(CurResult.GetComponent()) )
339     Переходит к следующей итерации — continue;
344   Если (bEnableVolumes == false && (Cast<UBrushComponent>(CurResult.GetComponent()) != nullptr || Cast<UShapeComponent>(CurResult.GetComponent()) != nullptr))
346     Переходит к следующей итерации — continue;
349   Если (CurResult.Distance < NearestVisible && VisibilityFilter.IsVisible(CurResult.Component.Get()) )
351     Записывает в HitResultOut значение CurResult
352     Записывает в NearestVisible значение CurResult.Distance
356 Возвращает NearestVisible < TNumericLimits<double>::Max()
```

<a id="sym-673054"></a>

## GetComponentHitTriangle_Internal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 361 · function

```
bool GetComponentHitTriangle_Internal(FHitResult HitResult,VectorType * TriVertices)
```

AST · строки 361–418

```
363 Если (HitResult.Component.IsValid() == false || HitResult.FaceIndex < 0)
365   Возвращает false
368 Объявляет — UStaticMeshComponent* Component = Cast<UStaticMeshComponent>(HitResult.Component.Get());
369 Если (!Component)
371   Возвращает false
378 Объявляет — UStaticMesh* StaticMesh = Component->GetStaticMesh();
382 Объявляет — const int32 MinLODIdx = StaticMesh->GetMinLODIdx();
383 Объявляет — const FStaticMeshLODResources* LOD = StaticMesh->GetRenderData()->GetCurrentFirstLOD(MinLODIdx);
384 Если (!LOD)
386   Возвращает false
389 Объявляет — const FIndexArrayView Indices = LOD->IndexBuffer.GetArrayView();
390 Объявляет — const FPositionVertexBuffer& Vertices = LOD->VertexBuffers.PositionVertexBuffer;
392 Объявляет — const int32 TriIdx = 3 * HitResult.FaceIndex;
393 Если (TriIdx + 2 >= Indices.Num())
395   Возвращает false
398 Объявляет — const uint32 Idx[3] = { Indices[TriIdx], Indices[TriIdx + 1], Indices[TriIdx + 2] };
399 Объявляет — const uint32 NumVertices = Vertices.GetNumVertices();
400 Если (Idx[0] >= NumVertices || Idx[1] >= NumVertices || Idx[2] >= NumVertices)
402   Возвращает false
405 Объявляет — const FVector Positions[3] = { static_cast<FVector>(Vertices.VertexPosition(Idx[0])), static_cast<FVector>(Vertices.VertexPosition(Idx[1])), static_cast<FVector>(Vertices.VertexPosition(Idx[2])) };
412 Объявляет — const FTransform ComponentTransform = Component->GetComponentTransform();
413 Записывает в TriVertices[0] значение static_cast<VectorType>(ComponentTransform.TransformPosition(Positions[0]))
414 Записывает в TriVertices[1] значение static_cast<VectorType>(ComponentTransform.TransformPosition(Positions[1]))
415 Записывает в TriVertices[2] значение static_cast<VectorType>(ComponentTransform.TransformPosition(Positions[2]))
417 Возвращает true
```

<a id="sym-673055"></a>

## UModelingSceneSnappingManager::ExecuteSceneHitQuery

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 423 · function

```
bool UModelingSceneSnappingManager::ExecuteSceneHitQuery(const FSceneHitQueryRequest & Request,FSceneHitQueryResult & ResultOut) const
```

AST · строки 423–480

```
425 Если (!QueriesAPI)
427   Возвращает false
430 Объявляет — FRay3d WorldRay(Request.WorldRay);
432 Объявляет — double MinCurrentHitDist = TNumericLimits<double>::Max();
434 Объявляет — FViewCameraState ViewState;
435 Вызывает QueriesAPI->GetCurrentViewState(ViewState)
437 Объявляет — FSceneGeometryPoint HitPoint;
438 Объявляет — FSceneGeometryID HitIdentifier;
439 Объявляет — bool bHitSceneCache = SpatialCache->FindNearestHit(WorldRay, HitPoint, HitIdentifier, &Request.VisibilityFilter );
440 Если (bHitSceneCache)
442   Объявляет — FVector3d A, B, C;
443   Вызывает SpatialCache->GetGeometry(HitIdentifier, HitPoint.GeometryType, HitPoint.GeometryIndex, true, A, B, C)
444   Записывает в MinCurrentHitDist значение HitPoint.RayDistance
445   Записывает в ResultOut.TargetActor значение HitPoint.Actor
446   Записывает в ResultOut.TargetComponent значение HitPoint.Component
447   Записывает в ResultOut.HitTriIndex значение HitPoint.GeometryIndex
448   Записывает в ResultOut.Position значение HitPoint.WorldPoint
449   Записывает в ResultOut.Normal значение VectorUtil::Normal(A, B, C)
450   Записывает в ResultOut.TriVertices[0] значение A
451   Записывает в ResultOut.TriVertices[1] значение B
452   Записывает в ResultOut.TriVertices[2] значение C
454   Вызывает ResultOut.InitializeHitResult(Request)
458 Объявляет — FHitResult HitResult;
459 Объявляет — bool bHitWorld = FindNearestVisibleObjectHit_Internal( QueriesAPI->GetCurrentEditingWorld(), HitResult, WorldRay, true, Request.VisibilityFilter, SpatialCache.Get());
464 Если (bHitWorld && HitResult.Distance < MinCurrentHitDist )
466   Записывает в MinCurrentHitDist значение HitResult.Distance
467   Записывает в ResultOut.TargetActor значение HitResult.GetActor()
468   Записывает в ResultOut.TargetComponent значение HitResult.GetComponent()
469   Записывает в ResultOut.HitTriIndex значение HitResult.FaceIndex
470   Записывает в ResultOut.Position значение (FVector3d)HitResult.Location
471   Записывает в ResultOut.Normal значение (FVector3d)HitResult.Normal
472   Записывает в ResultOut.HitResult значение HitResult
473   Если (Request.bWantHitGeometryInfo)
475     Вызывает GetComponentHitTriangle_Internal<FVector3d>(HitResult, ResultOut.TriVertices)
479 Возвращает (MinCurrentHitDist < TNumericLimits<double>::Max())
```

<a id="sym-673056"></a>

## UModelingSceneSnappingManager::ExecuteSceneSnapQueryPosition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 484 · function

```
bool UModelingSceneSnappingManager::ExecuteSceneSnapQueryPosition(const FSceneSnapQueryRequest & Request,TArray<FSceneSnapQueryResult> & Results) const
```

AST · строки 484–665

```
486 Если (!QueriesAPI)
488   Возвращает false
491 Объявляет — int FoundResultCount = 0;
493 Если ((Request.TargetTypes & ESceneSnapQueryTargetType::Grid) != ESceneSnapQueryTargetType::None)
495   Объявляет — FToolContextSnappingConfiguration SnappingConfig = QueriesAPI->GetCurrentSnappingSettings();
497   Если (SnappingConfig.bEnablePositionGridSnapping)
499     Объявляет — FSceneSnapQueryResult SnapResult;
500     Записывает в SnapResult.TargetType значение ESceneSnapQueryTargetType::Grid
502     Объявляет — FVector GridSize = Request.GridSize.Get(SnappingConfig.PositionGridDimensions);
504     Записывает в SnapResult.Position.X значение (FVector::FReal)UE::Geometry::SnapToIncrement(Request.Position.X, GridSize.X)
505     Записывает в SnapResult.Position.Y значение (FVector::FReal)UE::Geometry::SnapToIncrement(Request.Position.Y, GridSize.Y)
506     Записывает в SnapResult.Position.Z значение (FVector::FReal)UE::Geometry::SnapToIncrement(Request.Position.Z, GridSize.Z)
508     Вызывает Results.Add(SnapResult)
509     Операция — FoundResultCount++
513 Объявляет — FViewCameraState ViewState;
514 Вызывает QueriesAPI->GetCurrentViewState(ViewState)
523 Объявляет — auto TrySnapToVertex = [](const FSceneSnapQueryRequest& RequestIn, const FRay3d& WorldRay, FSceneSnapQueryResult& SnapResult, double& SmallestSnapAngle) { if ((RequestIn.TargetTypes & ESceneSnapQueryTargetType::MeshVertex) != ESceneSnapQueryTargetType::None) { for (int j = 0; j < 3; ++j) { double VisualAngle = UE::Geometry::VectorUtil::OpeningAngleD((FVector3d)RequestIn.Position, (FVector3d)SnapResult.TriVertices[j], WorldRay.Origin); if (VisualAngle < SmallestSnapAngle) { SmallestSnapAngle = VisualAngle; SnapResult.Position = SnapResult.TriVertices[j]; SnapResult.TargetType = ESceneSnapQueryTargetType::MeshVertex; SnapResult.TriSnapIndex = j; } } } };
542 Объявляет — auto TrySnapToEdge = [](const FSceneSnapQueryRequest& RequestIn, const FVector& SurfacePoint, const FRay3d& WorldRay, FSceneSnapQueryResult& SnapResult, double& SmallestSnapAngle) { if ( ((RequestIn.TargetTypes & ESceneSnapQueryTargetType::MeshEdge) != ESceneSnapQueryTargetType::None) && (SnapResult.TargetType != ESceneSnapQueryTargetType::MeshVertex) ) { for (int j = 0; j < 3; ++j) { UE::Geometry::FSegment3d Segment(SnapResult.TriVertices[j], SnapResult.TriVertices[(j+1)%3]); FVector3d EdgeNearestPt = Segment.NearestPoint(SurfacePoint); double VisualAngle = UE::Geometry::VectorUtil::OpeningAngleD(RequestIn.Position, EdgeNearestPt, WorldRay.Origin); if (VisualAngle < SmallestSnapAngle ) { SmallestSnapAngle = VisualAngle; SnapResult.Position = EdgeNearestPt; SnapResult.TargetType = ESceneSnapQueryTargetType::MeshEdge; SnapResult.TriSnapIndex = j; } } } };
564 Объявляет — FVector3d RayStart = (FVector3d)ViewState.Position;
565 Объявляет — FVector3d RayDirection = (FVector3d)Request.Position - RayStart;
566 Объявляет — FRay3d WorldRay(RayStart, Normalized(RayDirection));
568 Объявляет — FSceneQueryVisibilityFilter TmpFilter;
569 Записывает в TmpFilter.ComponentsToIgnore значение Request.ComponentsToIgnore
570 Записывает в TmpFilter.InvisibleComponentsToInclude значение Request.InvisibleComponentsToInclude
573 Объявляет — FSceneGeometryPoint HitPoint;
574 Объявляет — FSceneGeometryID HitIdentifier;
575 Объявляет — bool bHitSceneCache = SpatialCache->FindNearestHit(WorldRay, HitPoint, HitIdentifier, &TmpFilter);
578 Объявляет — FHitResult HitResult;
579 Объявляет — bool bHitWorld = FindNearestVisibleObjectHit_Internal( QueriesAPI->GetCurrentEditingWorld(), HitResult, WorldRay, true, TmpFilter, SpatialCache.Get());
585 Если (bHitSceneCache && bHitWorld)
587   Если (HitPoint.RayDistance < HitResult.Distance)
589     Записывает в bHitWorld значение false
591   Иначе
593     Записывает в bHitSceneCache значение false
600 Если (bHitSceneCache)
603   Объявляет — double VisualAngle = UE::Geometry::VectorUtil::OpeningAngleD((FVector3d)Request.Position, HitPoint.WorldPoint, RayStart);
604   Если (VisualAngle < (double)Request.VisualAngleThresholdDegrees)
606     Объявляет — FVector3d A, B, C;
607     Вызывает SpatialCache->GetGeometry(HitIdentifier, HitPoint.GeometryType, HitPoint.GeometryIndex, true, A, B, C)
609     Объявляет — FSceneSnapQueryResult SnapResult;
610     Записывает в SnapResult.TriVertices[0] значение (FVector)A
611     Записывает в SnapResult.TriVertices[1] значение (FVector)B
612     Записывает в SnapResult.TriVertices[2] значение (FVector)C
614     Объявляет — double SmallestAngle = Request.VisualAngleThresholdDegrees;
617     Вызывает TrySnapToVertex(Request, WorldRay, SnapResult, SmallestAngle)
620     Вызывает TrySnapToEdge(Request, HitPoint.WorldPoint, WorldRay, SnapResult, SmallestAngle)
623     Если (SmallestAngle < (double)Request.VisualAngleThresholdDegrees)
625       Записывает в SnapResult.TargetActor значение HitPoint.Actor
626       Записывает в SnapResult.TargetComponent значение HitPoint.Component
627       Вызывает Results.Add(SnapResult)
628       Операция — FoundResultCount++
635 Если (bHitWorld)
638   Объявляет — double VisualAngle = UE::Geometry::VectorUtil::OpeningAngleD((FVector3d)Request.Position, (FVector3d)HitResult.ImpactPoint, RayStart);
639   Если (VisualAngle < (double)Request.VisualAngleThresholdDegrees)
641     Объявляет — FSceneSnapQueryResult SnapResult;
642     Если ( GetComponentHitTriangle_Internal<FVector>(HitResult, SnapResult.TriVertices) )
644       Объявляет — double SmallestAngle = Request.VisualAngleThresholdDegrees;
647       Вызывает TrySnapToVertex(Request, WorldRay, SnapResult, SmallestAngle)
650       Вызывает TrySnapToEdge(Request, HitResult.ImpactPoint, WorldRay, SnapResult, SmallestAngle)
653       Если (SmallestAngle < (double)Request.VisualAngleThresholdDegrees)
655         Записывает в SnapResult.TargetActor значение HitResult.HitObjectHandle.FetchActor()
656         Записывает в SnapResult.TargetComponent значение HitResult.Component.Get()
657         Вызывает Results.Add(SnapResult)
658         Операция — FoundResultCount++
664 Возвращает (FoundResultCount > 0)
```

<a id="sym-673057"></a>

## UModelingSceneSnappingManager::ExecuteSceneSnapQueryPosition::__anon529922a40302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 524 · function

```
UModelingSceneSnappingManager::ExecuteSceneSnapQueryPosition::__anon529922a40302(const FSceneSnapQueryRequest& RequestIn, const FRay3d& WorldRay, FSceneSnapQueryResult& SnapResult, double& SmallestSnapAngle)
```

Лямбда AST · строки 524–539

```
523 Захват лямбды — []
525 Если ((RequestIn.TargetTypes & ESceneSnapQueryTargetType::MeshVertex) != ESceneSnapQueryTargetType::None)
527   Цикл — for (int j = 0; j < 3; ++j)
529     Объявляет — double VisualAngle = UE::Geometry::VectorUtil::OpeningAngleD((FVector3d)RequestIn.Position, (FVector3d)SnapResult.TriVertices[j], WorldRay.Origin);
530     Если (VisualAngle < SmallestSnapAngle)
532       Записывает в SmallestSnapAngle значение VisualAngle
533       Записывает в SnapResult.Position значение SnapResult.TriVertices[j]
534       Записывает в SnapResult.TargetType значение ESceneSnapQueryTargetType::MeshVertex
535       Записывает в SnapResult.TriSnapIndex значение j
```

<a id="sym-673058"></a>

## UModelingSceneSnappingManager::ExecuteSceneSnapQueryPosition::__anon529922a40402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 543 · function

```
UModelingSceneSnappingManager::ExecuteSceneSnapQueryPosition::__anon529922a40402(const FSceneSnapQueryRequest& RequestIn, const FVector& SurfacePoint, const FRay3d& WorldRay, FSceneSnapQueryResult& SnapResult, double& SmallestSnapAngle)
```

Лямбда AST · строки 543–561

```
542 Захват лямбды — []
544 Если ( ((RequestIn.TargetTypes & ESceneSnapQueryTargetType::MeshEdge) != ESceneSnapQueryTargetType::None) && (SnapResult.TargetType != ESceneSnapQueryTargetType::MeshVertex) )
547   Цикл — for (int j = 0; j < 3; ++j)
549     Объявляет — UE::Geometry::FSegment3d Segment(SnapResult.TriVertices[j], SnapResult.TriVertices[(j+1)%3]);
550     Объявляет — FVector3d EdgeNearestPt = Segment.NearestPoint(SurfacePoint);
551     Объявляет — double VisualAngle = UE::Geometry::VectorUtil::OpeningAngleD(RequestIn.Position, EdgeNearestPt, WorldRay.Origin);
552     Если (VisualAngle < SmallestSnapAngle )
554       Записывает в SmallestSnapAngle значение VisualAngle
555       Записывает в SnapResult.Position значение EdgeNearestPt
556       Записывает в SnapResult.TargetType значение ESceneSnapQueryTargetType::MeshEdge
557       Записывает в SnapResult.TriSnapIndex значение j
```

<a id="sym-673059"></a>

## UE::Geometry::RegisterSceneSnappingManager

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 668 · function

```
bool UE::Geometry::RegisterSceneSnappingManager(UInteractiveToolsContext * ToolsContext)
```

Границы Ctags · строки 668–690

```
670 Если (ensure(ToolsContext))
672   Объявляет — UModelingSceneSnappingManager* Found = ToolsContext->ContextObjectStore->FindContext<UModelingSceneSnappingManager>();
673   Если (Found == nullptr)
675     Объявляет — UModelingSceneSnappingManager* SelectionManager = NewObject<UModelingSceneSnappingManager>(ToolsContext->ToolManager);
676     Если (ensure(SelectionManager))
678       Вызывает SelectionManager->Initialize(ToolsContext)
679       Вызывает ToolsContext->ContextObjectStore->AddContextObject(SelectionManager)
680       Возвращает true
682     Иначе
684       Возвращает false
687   Возвращает true
689 Возвращает false
```

<a id="sym-673060"></a>

## UE::Geometry::DeregisterSceneSnappingManager

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 694 · function

```
bool UE::Geometry::DeregisterSceneSnappingManager(UInteractiveToolsContext * ToolsContext)
```

Границы Ctags · строки 694–707

```
696 Если (ensure(ToolsContext))
698   Объявляет — UModelingSceneSnappingManager* Found = ToolsContext->ContextObjectStore->FindContext<UModelingSceneSnappingManager>();
699   Если (Found != nullptr)
701     Вызывает Found->Shutdown()
702     Вызывает ToolsContext->ContextObjectStore->RemoveContextObject(Found)
704   Возвращает true
706 Возвращает false
```

<a id="sym-673061"></a>

## UE::Geometry::FindModelingSceneSnappingManager

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/ModelingSceneSnappingManager.cpp, строка 710 · function

```
UModelingSceneSnappingManager * UE::Geometry::FindModelingSceneSnappingManager(UInteractiveToolManager * ToolManager)
```

Границы Ctags · строки 710–721

```
712 Если (ensure(ToolManager))
714   Объявляет — UModelingSceneSnappingManager* Found = ToolManager->GetContextObjectStore()->FindContext<UModelingSceneSnappingManager>();
715   Если (Found != nullptr)
717     Возвращает Found
720 Возвращает nullptr
```

<a id="sym-673062"></a>

## FPointPlanarSnapSolver::FPointPlanarSnapSolver

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/PointPlanarSnapSolver.cpp, строка 12 · function

```
FPointPlanarSnapSolver::FPointPlanarSnapSolver()
```

AST · строки 12–15

```
14 Записывает в Plane значение FFrame3d()
```

<a id="sym-673063"></a>

## FPointPlanarSnapSolver::Reset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/PointPlanarSnapSolver.cpp, строка 17 · function

```
void FPointPlanarSnapSolver::Reset()
```

AST · строки 17–22

```
19 Вызывает FBasePositionSnapSolver3::Reset()
20 Вызывает PointHistory.Reset()
21 Вызывает ResetGenerated()
```

<a id="sym-673064"></a>

## FPointPlanarSnapSolver::ResetGenerated

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/PointPlanarSnapSolver.cpp, строка 25 · function

```
void FPointPlanarSnapSolver::ResetGenerated()
```

AST · строки 25–31

```
27 Вызывает GeneratedLines.Reset()
28 Вызывает IntersectionPoints.Reset()
29 Вызывает IntersectionSecondLinePointers.Reset()
30 Вызывает GeneratedTargets.Reset()
```

<a id="sym-673065"></a>

## FPointPlanarSnapSolver::UpdatePointHistory

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/PointPlanarSnapSolver.cpp, строка 33 · function

```
void FPointPlanarSnapSolver::UpdatePointHistory(const TArray<FVector3d> & Points)
```

AST · строки 33–37

```
35 Записывает в PointHistory значение Points
36 Вызывает ResetGenerated()
```

<a id="sym-673066"></a>

## FPointPlanarSnapSolver::UpdatePointHistory

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/PointPlanarSnapSolver.cpp, строка 39 · function

```
void FPointPlanarSnapSolver::UpdatePointHistory(const TArray<FVector3f> & Points)
```

AST · строки 39–48

```
41 Вызывает PointHistory.Reset()
42 Объявляет — int Num = Points.Num();
43 Цикл — for (int k = 0; k < Num; ++k)
45   Вызывает PointHistory.Add((FVector3d)Points[k])
47 Вызывает ResetGenerated()
```

<a id="sym-673067"></a>

## FPointPlanarSnapSolver::AppendHistoryPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/PointPlanarSnapSolver.cpp, строка 50 · function

```
void FPointPlanarSnapSolver::AppendHistoryPoint(const FVector3d & Point)
```

AST · строки 50–54

```
52 Вызывает PointHistory.Add(Point)
53 Вызывает ResetGenerated()
```

<a id="sym-673068"></a>

## FPointPlanarSnapSolver::InsertHistoryPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/PointPlanarSnapSolver.cpp, строка 56 · function

```
void FPointPlanarSnapSolver::InsertHistoryPoint(const FVector3d & Point,int32 Index)
```

AST · строки 56–60

```
58 Вызывает PointHistory.Insert(Point, Index)
59 Вызывает ResetGenerated()
```

<a id="sym-673069"></a>

## FPointPlanarSnapSolver::RemoveHistoryPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/PointPlanarSnapSolver.cpp, строка 62 · function

```
void FPointPlanarSnapSolver::RemoveHistoryPoint(int32 Index)
```

AST · строки 62–66

```
64 Вызывает PointHistory.RemoveAt(Index)
65 Вызывает ResetGenerated()
```

<a id="sym-673070"></a>

## FPointPlanarSnapSolver::RegenerateTargetLines

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/PointPlanarSnapSolver.cpp, строка 69 · function

```
void FPointPlanarSnapSolver::RegenerateTargetLines(bool bCardinalAxes,bool bLastHistorySegment)
```

AST · строки 69–102

```
71 Вызывает ResetGenerated()
73 Объявляет — int NumHistoryPts = PointHistory.Num();
74 Если (NumHistoryPts == 0)
76   Завершает вызов без значения
79 Объявляет — FVector3d LastPt = PointHistory[NumHistoryPts - 1];
81 Если (bCardinalAxes)
83   Объявляет — FSnapTargetLine AxisLine;
84   Записывает в AxisLine.TargetID значение CardinalAxisTargetID
85   Записывает в AxisLine.Priority значение CardinalAxisPriority
86   Записывает в AxisLine.Line значение FLine3d(LastPt, Plane.X())
87   Вызывает GeneratedLines.Add(AxisLine)
88   Записывает в AxisLine.Line значение FLine3d(LastPt, Plane.Y())
89   Вызывает GeneratedLines.Add(AxisLine)
92 Если (bLastHistorySegment && NumHistoryPts > 1)
94   Объявляет — FSnapTargetLine SegLine;
95   Записывает в SegLine.TargetID значение LastSegmentTargetID
96   Записывает в SegLine.Priority значение LastSegmentPriority
97   Записывает в SegLine.Line значение FLine3d::FromPoints(LastPt, PointHistory[NumHistoryPts-2])
98   Вызывает GeneratedLines.Add(SegLine)
99   Записывает в SegLine.Line.Direction значение FQuaterniond(Plane.Z(), 90, true) * SegLine.Line.Direction
100   Вызывает GeneratedLines.Add(SegLine)
```

<a id="sym-673071"></a>

## FPointPlanarSnapSolver::RegenerateTargetLinesAround

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/PointPlanarSnapSolver.cpp, строка 104 · function

```
void FPointPlanarSnapSolver::RegenerateTargetLinesAround(int32 HistoryIndex,bool bWrapAround,bool bGenerateIntersections)
```

AST · строки 104–146

```
106 Вызывает ResetGenerated()
109 Если (PointHistory.Num() == 0 || HistoryIndex < -1 || HistoryIndex > PointHistory.Num())
111   Завершает вызов без значения
115 Объявляет — FSnapTargetLine AxisLine;
116 Записывает в AxisLine.TargetID значение CardinalAxisTargetID
117 Записывает в AxisLine.Priority значение CardinalAxisPriority
120 Если (HistoryIndex > 0 || (bWrapAround && HistoryIndex == 0))
122   Объявляет — int32 PreviousIndex = (HistoryIndex + PointHistory.Num() - 1) % PointHistory.Num();
124   Записывает в AxisLine.Line значение FLine3d(PointHistory[PreviousIndex], Plane.X())
125   Вызывает GeneratedLines.Add(AxisLine)
126   Записывает в AxisLine.Line значение FLine3d(PointHistory[PreviousIndex], Plane.Y())
127   Вызывает GeneratedLines.Add(AxisLine)
131 Если (HistoryIndex < PointHistory.Num() - 1 || (bWrapAround && HistoryIndex == PointHistory.Num() - 1))
133   Объявляет — int32 NextIndex = (HistoryIndex + 1) % PointHistory.Num();
135   Записывает в AxisLine.Line значение FLine3d(PointHistory[NextIndex], Plane.X())
136   Вызывает GeneratedLines.Add(AxisLine)
137   Записывает в AxisLine.Line значение FLine3d(PointHistory[NextIndex], Plane.Y())
138   Вызывает GeneratedLines.Add(AxisLine)
142 Если (bGenerateIntersections)
144   Вызывает GenerateLineIntersectionTargets()
```

<a id="sym-673072"></a>

## FPointPlanarSnapSolver::GenerateLineIntersectionTargets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/PointPlanarSnapSolver.cpp, строка 148 · function

```
void FPointPlanarSnapSolver::GenerateLineIntersectionTargets()
```

AST · строки 148–217

```
150 Вызывает IntersectionPoints.Reset()
151 Вызывает IntersectionSecondLinePointers.Reset()
153 Объявляет — const double IN_PLANE_THRESHOLD = KINDA_SMALL_NUMBER * 10;
155 Объявляет — FSnapTargetPoint Intersection;
156 Записывает в Intersection.TargetID значение IntersectionTargetID
160 Объявляет — TArray<const FSnapTargetLine*> OriginalLinePointers;
161 Объявляет — TArray<FLine2d> LinesInPlane;
162 Перебор — for (const FSnapTargetLine& Line : GeneratedLines)
164   Объявляет — FVector3d OriginInPlane = Plane.ToFramePoint(Line.Line.Origin);
165   Если (OriginInPlane.Z < IN_PLANE_THRESHOLD)
167     Объявляет — FVector3d DirectionInPlane = Plane.ToFrameVector(Line.Line.Direction);
168     Если (DirectionInPlane.Z < IN_PLANE_THRESHOLD)
170       Вызывает LinesInPlane.Add(FLine2d( FVector2d(OriginInPlane.X, OriginInPlane.Y), FVector2d(DirectionInPlane.X, DirectionInPlane.Y)))
172       Вызывает OriginalLinePointers.Add(&Line)
176 Перебор — for (const FSnapTargetLine& Line : TargetLines)
178   Объявляет — FVector3d OriginInPlane = Plane.ToFramePoint(Line.Line.Origin);
179   Если (OriginInPlane.Z < IN_PLANE_THRESHOLD)
181     Объявляет — FVector3d DirectionInPlane = Plane.ToFrameVector(Line.Line.Direction);
182     Если (DirectionInPlane.Z < IN_PLANE_THRESHOLD)
184       Вызывает LinesInPlane.Add(FLine2d( FVector2d(OriginInPlane.X, OriginInPlane.Y), FVector2d(DirectionInPlane.X, DirectionInPlane.Y)))
186       Вызывает OriginalLinePointers.Add(&Line)
192 Цикл — for (int i = 0; i < LinesInPlane.Num(); ++i)
194   Цикл — for (int j = i; j < LinesInPlane.Num(); ++j)
196     Объявляет — FVector2d IntersectionPoint;
197     Если (LinesInPlane[i].IntersectionPoint(LinesInPlane[j], IntersectionPoint))
199       Записывает в Intersection.Position значение Plane.FromFramePoint(FVector3d(IntersectionPoint.X, IntersectionPoint.Y, 0.0))
205       Объявляет — bool bImportanceIsSwapped = OriginalLinePointers[i]->Priority > OriginalLinePointers[j]->Priority;
206       Объявляет — const FSnapTargetLine* MoreImportantLine = bImportanceIsSwapped ? OriginalLinePointers[j] : OriginalLinePointers[i];
207       Объявляет — const FSnapTargetLine* SecondLine = bImportanceIsSwapped ? OriginalLinePointers[i] : OriginalLinePointers[j];
209       Записывает в Intersection.Priority значение MoreImportantLine->Priority - IntersectionPriorityDelta
210       Записывает в Intersection.SnapLine значение MoreImportantLine->Line
211       Вызывает IntersectionSecondLinePointers.Add(SecondLine)
213       Вызывает IntersectionPoints.Add(Intersection)
```

<a id="sym-673073"></a>

## FPointPlanarSnapSolver::GenerateTargets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/PointPlanarSnapSolver.cpp, строка 219 · function

```
void FPointPlanarSnapSolver::GenerateTargets(const FVector3d & PointIn)
```

AST · строки 219–272

```
221 Вызывает GeneratedTargets.Reset()
223 Объявляет — int NumSnapLines = GeneratedLines.Num();
226 Цикл — for (int j = 0; j < NumSnapLines; ++j)
228   Объявляет — FSnapTargetPoint Target;
229   Записывает в Target.Position значение GeneratedLines[j].Line.NearestPoint(PointIn)
230   Записывает в Target.TargetID значение GeneratedLines[j].TargetID
231   Записывает в Target.Priority значение GeneratedLines[j].Priority
232   Записывает в Target.bIsSnapLine значение true
233   Записывает в Target.SnapLine значение GeneratedLines[j].Line
234   Вызывает GeneratedTargets.Add(Target)
237 Цикл — for (int j = 0; j < TargetLines.Num(); ++j)
239   Объявляет — FSnapTargetPoint Target;
240   Записывает в Target.Position значение TargetLines[j].Line.NearestPoint(PointIn)
241   Записывает в Target.TargetID значение TargetLines[j].TargetID
242   Записывает в Target.Priority значение TargetLines[j].Priority
243   Записывает в Target.bIsSnapLine значение true
244   Записывает в Target.SnapLine значение TargetLines[j].Line
245   Вызывает GeneratedTargets.Add(Target)
249 Если (bEnableSnapToKnownLengths)
251   Объявляет — int NumHistoryPts = PointHistory.Num();
252   Цикл — for (int j = 0; j < NumHistoryPts - 1; ++j)
254     Объявляет — double SegLength = Distance(PointHistory[j], PointHistory[j+1]);
255     Цикл — for (int k = 0; k < NumSnapLines; ++k)
257       Объявляет — FSnapTargetPoint Target;
258       Записывает в Target.TargetID значение GeneratedLines[k].TargetID
259       Записывает в Target.Priority значение GeneratedLines[k].Priority - KnownLengthPriorityDelta
260       Записывает в Target.bIsSnapLine значение true
261       Записывает в Target.SnapLine значение GeneratedLines[k].Line
262       Записывает в Target.bIsSnapDistance значение true
263       Записывает в Target.SnapDistanceID значение j
265       Записывает в Target.Position значение GeneratedLines[k].Line.PointAt(SegLength)
266       Вызывает GeneratedTargets.Add(Target)
267       Записывает в Target.Position значение GeneratedLines[k].Line.PointAt(-SegLength)
268       Вызывает GeneratedTargets.Add(Target)
```

<a id="sym-673074"></a>

## FPointPlanarSnapSolver::UpdateSnappedPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/PointPlanarSnapSolver.cpp, строка 276 · function

```
void FPointPlanarSnapSolver::UpdateSnappedPoint(const FVector3d & PointIn)
```

AST · строки 276–328

```
278 Объявляет — double MinMetric = TNumericLimits<double>::Max();
279 Объявляет — static constexpr int MIN_PRIORITY = TNumericLimits<int>::Max();
280 Объявляет — int BestPriority = MIN_PRIORITY;
281 Объявляет — const FSnapTargetPoint* BestSnapTarget = nullptr;
282 Записывает в bActiveSnapIsIntersection значение false
284 Вызывает GenerateTargets(PointIn)
286 Объявляет — TFunction<FVector3d(const FVector3d&)> GetSnapFromPointFunc = [&PointIn](const FVector3d& Point) { return PointIn; };
291 Объявляет — const FSnapTargetPoint* BestPointTarget = FindBestSnapInSet(TargetPoints, MinMetric, BestPriority, GetSnapFromPointFunc);
292 Если (BestPointTarget != nullptr)
294   Записывает в BestSnapTarget значение BestPointTarget
297 Объявляет — const FSnapTargetPoint* BestLineTarget = FindBestSnapInSet(GeneratedTargets, MinMetric, BestPriority, GetSnapFromPointFunc);
298 Если (BestLineTarget != nullptr)
300   Записывает в BestSnapTarget значение BestLineTarget
303 Объявляет — int32 BestIntersectionIndex = FindIndexOfBestSnapInSet(IntersectionPoints, MinMetric, BestPriority, GetSnapFromPointFunc);
304 Если (BestIntersectionIndex >= 0)
306   Записывает в BestSnapTarget значение &IntersectionPoints[BestIntersectionIndex]
307   Записывает в bActiveSnapIsIntersection значение true
308   Записывает в IntersectionSecondLine значение IntersectionSecondLinePointers[BestIntersectionIndex]->Line
311 Если (bHaveActiveSnap && bEnableStableSnap && ActiveSnapTarget.bIsSnapLine == false)
313   Если (TestSnapTarget(ActiveSnapTarget, MinMetric*StableSnapImproveThresh, BestPriority, GetSnapFromPointFunc))
315     Завершает вызов без значения
319 Если (BestSnapTarget != nullptr)
321   Вызывает SetActiveSnapData(*BestSnapTarget, BestSnapTarget->Position, Plane.ToPlane(BestSnapTarget->Position, 2), MinMetric)
323 Иначе
325   Вызывает ClearActiveSnapData()
```

<a id="sym-673075"></a>

## FPointPlanarSnapSolver::UpdateSnappedPoint::__anonfa7d14e10102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/PointPlanarSnapSolver.cpp, строка 287 · function

```
FPointPlanarSnapSolver::UpdateSnappedPoint::__anonfa7d14e10102(const FVector3d& Point)
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [&PointIn]
288 Возвращает PointIn
```

<a id="sym-673076"></a>

## FPointPlanarSnapSolver::DebugRender

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/PointPlanarSnapSolver.cpp, строка 330 · function

```
void FPointPlanarSnapSolver::DebugRender(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 330–391

```
332 Объявляет — FToolDataVisualizer Renderer;
333 Вызывает Renderer.BeginFrame(RenderAPI)
334 Объявляет — double LineLength = 10000;
336 Объявляет — int ActiveSnapID = (bHaveActiveSnap) ? GetActiveSnapTargetID() : -9999;
338 Перебор — for (const FSnapTargetLine& LineTarget : TargetLines)
340   Если (IsIgnored(LineTarget.TargetID))
342     Переходит к следующей итерации — continue;
345   Объявляет — const FLine3d& Line = LineTarget.Line;
347   Объявляет — FLinearColor UseColor = FColor::Cyan;
348   Объявляет — float LineWidth = (LineTarget.TargetID == ActiveSnapID) ? Renderer.LineThickness : Renderer.LineThickness * 0.5;
349   Вызывает Renderer.DrawLine(Line.PointAt(-LineLength), Line.PointAt(LineLength), UseColor, LineWidth)
352 Перебор — for (const FSnapTargetLine& LineTarget : GeneratedLines)
354   Если (IsIgnored(LineTarget.TargetID))
356     Переходит к следующей итерации — continue;
359   Объявляет — const FLine3d& Line = LineTarget.Line;
361   Объявляет — FLinearColor UseColor = FColor::Cyan;
362   Объявляет — float LineWidth = (LineTarget.TargetID == ActiveSnapID) ? Renderer.LineThickness : Renderer.LineThickness * 0.5;
363   Вызывает Renderer.DrawLine(Line.PointAt(-LineLength), Line.PointAt(LineLength), UseColor, LineWidth)
366 Перебор — for (const FSnapTargetPoint& Point : IntersectionPoints)
368   Если (IsIgnored(Point.TargetID))
370     Переходит к следующей итерации — continue;
373   Объявляет — FLinearColor UseColor = FColor::Cyan;
374   Объявляет — float LineWidth = (Point.TargetID == ActiveSnapID) ? Renderer.LineThickness : Renderer.LineThickness * 0.5;
375   Вызывает Renderer.DrawCircle(Point.Position, FVector3d(1, 0, 0), 3, 64, UseColor, LineWidth, Renderer.bDepthTested)
379 Перебор — for (const FSnapTargetPoint& Point : TargetPoints)
381   Если (IsIgnored(Point.TargetID))
383     Переходит к следующей итерации — continue;
386   Объявляет — FLinearColor UseColor = FColor::Cyan;
387   Объявляет — float LineWidth = (Point.TargetID == ActiveSnapID) ? Renderer.LineThickness : Renderer.LineThickness * 0.5;
388   Вызывает Renderer.DrawCircle(Point.Position, FVector3d(1, 0, 0), 3, 64, UseColor, LineWidth, Renderer.bDepthTested)
```

<a id="sym-673077"></a>

## FRaySpatialSnapSolver::FRaySpatialSnapSolver

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/RaySpatialSnapSolver.cpp, строка 13 · function

```
FRaySpatialSnapSolver::FRaySpatialSnapSolver()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-673078"></a>

## FRaySpatialSnapSolver::GenerateTargetPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/RaySpatialSnapSolver.cpp, строка 19 · function

```
void FRaySpatialSnapSolver::GenerateTargetPoints(const FRay3d & Ray)
```

AST · строки 19–77

```
21 Вызывает GeneratedTargetPoints.Reset()
24 Объявляет — int NumSnapLines = TargetLines.Num();
25 Цикл — for (int j = 0; j < NumSnapLines; ++j)
27   Объявляет — FSnapTargetPoint Target;
28   Объявляет — FDistLine3Ray3d DistQuery(TargetLines[j].Line, Ray);
29   Вызывает DistQuery.GetSquared()
30   Записывает в Target.Position значение DistQuery.LineClosestPoint
32   Записывает в Target.TargetID значение TargetLines[j].TargetID
33   Записывает в Target.Priority значение TargetLines[j].Priority
34   Записывает в Target.bIsSnapLine значение true
35   Записывает в Target.SnapLine значение TargetLines[j].Line
38   Если (PointConstraintFunc != nullptr)
40     Объявляет — FVector3d SnapPos = PointConstraintFunc(Target.Position);
41     Записывает в Target.ConstrainedPosition значение TargetLines[j].Line.NearestPoint(SnapPos)
42     Объявляет — double PosT = TargetLines[j].Line.Project(Target.Position);
43     Объявляет — double PosConstrainT = TargetLines[j].Line.Project(Target.ConstrainedPosition);
46     Если (PosT * PosConstrainT < 0)
48       Записывает в Target.ConstrainedPosition значение TargetLines[j].Line.Origin
50     Записывает в Target.bHaveConstrainedPosition значение true
53   Вызывает GeneratedTargetPoints.Add(Target)
58 Объявляет — int NumSnapCircles = TargetCircles.Num();
59 Объявляет — FLine3d RayLine(Ray.Origin, Ray.Direction);
60 Цикл — for (int j = 0; j < NumSnapCircles; ++j)
62   Объявляет — FSnapTargetPoint Target;
63   Объявляет — FDistLine3Circle3d DistQuery(RayLine, TargetCircles[j].Circle);
64   Вызывает DistQuery.GetSquared()
65   Если (DistQuery.bIsEquiDistant || DistQuery.NumClosestPairs != 1)
67     Переходит к следующей итерации — continue;
69   Записывает в Target.Position значение DistQuery.CircleClosest[0]
70   Записывает в Target.TargetID значение TargetCircles[j].TargetID
71   Записывает в Target.Priority значение TargetCircles[j].Priority
72   Записывает в Target.bIsSnapLine значение false
75   Вызывает GeneratedTargetPoints.Add(Target)
```

<a id="sym-673079"></a>

## FRaySpatialSnapSolver::UpdateSnappedPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/RaySpatialSnapSolver.cpp, строка 80 · function

```
void FRaySpatialSnapSolver::UpdateSnappedPoint(const FRay3d & RayIn)
```

AST · строки 80–129

```
82 Объявляет — double MinMetric = TNumericLimits<double>::Max();
83 Объявляет — static constexpr int MIN_PRIORITY = TNumericLimits<int>::Max();
84 Объявляет — int BestPriority = MIN_PRIORITY;
85 Объявляет — const FSnapTargetPoint* BestSnapTarget = nullptr;
89 Вызывает GenerateTargetPoints(RayIn)
91 Объявляет — TFunction<FVector3d(const FVector3d&)> GetSnapFromPointFunc = [&RayIn](const FVector3d& Point) { return RayIn.ClosestPoint(Point); };
96 Объявляет — const FSnapTargetPoint* BestPointTarget = FindBestSnapInSet(TargetPoints, MinMetric, BestPriority, GetSnapFromPointFunc);
97 Если (BestPointTarget != nullptr)
99   Записывает в BestSnapTarget значение BestPointTarget
102 Объявляет — const FSnapTargetPoint* BestLineTarget = FindBestSnapInSet(GeneratedTargetPoints, MinMetric, BestPriority, GetSnapFromPointFunc);
103 Если (BestLineTarget != nullptr)
105   Записывает в BestSnapTarget значение BestLineTarget
108 Если (bHaveActiveSnap && bEnableStableSnap && ActiveSnapTarget.bIsSnapLine == false)
110   Если (TestSnapTarget(ActiveSnapTarget, MinMetric*StableSnapImproveThresh, BestPriority, GetSnapFromPointFunc))
112     Завершает вызов без значения
117 Если (BestSnapTarget != nullptr)
122   Объявляет — FVector3d UseSnapPosition = (BestSnapTarget->bHaveConstrainedPosition) ? BestSnapTarget->ConstrainedPosition : BestSnapTarget->Position;
123   Вызывает SetActiveSnapData(*BestSnapTarget, RayIn.ClosestPoint(BestSnapTarget->Position), UseSnapPosition, MinMetric)
125 Иначе
127   Вызывает ClearActiveSnapData()
```

<a id="sym-673080"></a>

## FRaySpatialSnapSolver::UpdateSnappedPoint::__anone2ed1d330102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/RaySpatialSnapSolver.cpp, строка 92 · function

```
FRaySpatialSnapSolver::UpdateSnappedPoint::__anone2ed1d330102(const FVector3d& Point)
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [&RayIn]
93 Возвращает RayIn.ClosestPoint(Point)
```

<a id="sym-673081"></a>

## FRaySpatialSnapSolver::Draw

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Snapping/RaySpatialSnapSolver.cpp, строка 134 · function

```
void FRaySpatialSnapSolver::Draw(FToolDataVisualizer * Renderer,float LineLength,TMap<int,FLinearColor> * ColorMap)
```

AST · строки 134–182

```
136 Объявляет — int ActiveSnapID = (bHaveActiveSnap) ? GetActiveSnapTargetID() : -9999;
138 Перебор — for (const FSnapTargetLine& LineTarget : TargetLines)
140   Если (IsIgnored(LineTarget.TargetID))
142     Переходит к следующей итерации — continue;
145   Объявляет — const FLine3d& Line = LineTarget.Line;
147   Объявляет — const FLinearColor* LineColor = (ColorMap == nullptr) ? nullptr : ColorMap->Find(LineTarget.TargetID);
148   Объявляет — FLinearColor UseColor = (LineColor == nullptr) ? Renderer->LineColor : *LineColor;
149   Объявляет — float LineWidth = (LineTarget.TargetID == ActiveSnapID) ? Renderer->LineThickness : Renderer->LineThickness*0.5;
150   Вызывает Renderer->DrawLine(Line.PointAt(-LineLength), Line.PointAt(LineLength), UseColor, LineWidth)
154 Перебор — for (const FSnapTargetCircle& CircleTarget : TargetCircles)
156   Если (IsIgnored(CircleTarget.TargetID))
158     Переходит к следующей итерации — continue;
161   Объявляет — const FCircle3d& Circle = CircleTarget.Circle;
163   Объявляет — const FLinearColor* LineColor = (ColorMap == nullptr) ? nullptr : ColorMap->Find(CircleTarget.TargetID);
164   Объявляет — FLinearColor UseColor = (LineColor == nullptr) ? Renderer->LineColor : *LineColor;
165   Объявляет — float LineWidth = (CircleTarget.TargetID == ActiveSnapID) ? Renderer->LineThickness : Renderer->LineThickness*0.5;
166   Вызывает Renderer->DrawCircle(Circle.GetCenter(), Circle.GetNormal(), (float)Circle.Radius, 64, UseColor, LineWidth, Renderer->bDepthTested)
171 Если (bHaveActiveSnap)
173   Если (HaveActiveSnapLine())
175     Объявляет — const FLine3d& Line = GetActiveSnapLine();
176     Объявляет — const FLinearColor* LineColor = (ColorMap == nullptr) ? nullptr : ColorMap->Find(ActiveSnapID);
177     Объявляет — FLinearColor UseColor = (LineColor == nullptr) ? Renderer->LineColor : *LineColor;
178     Вызывает Renderer->DrawLine( (FVector3d)Line.PointAt(0), GetActiveSnapToPoint(), UseColor, Renderer->LineThickness*0.5)
180   Вызывает Renderer->DrawPoint(GetActiveSnapToPoint())
```

<a id="sym-673082"></a>

## UE::Geometry::SplineUtil::FDrawSplineSettings::FDrawSplineSettings

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/SplineUtil.cpp, строка 12 · function

```
UE::Geometry::SplineUtil::FDrawSplineSettings::FDrawSplineSettings()
```

Границы Ctags · строки 12–16

```
15 Пустое тело функции.
```

<a id="sym-673083"></a>

## UE::Geometry::SplineUtil::DrawSpline

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/SplineUtil.cpp, строка 19 · function

```
void UE::Geometry::SplineUtil::DrawSpline(const USplineComponent & SplineComp,IToolsContextRenderAPI & RenderAPI,const FDrawSplineSettings & Settings)
```

Границы Ctags · строки 19–177

```
21 Объявляет — const FSceneView* View = RenderAPI.GetSceneView();
22 Объявляет — auto GetDashSize = [View](const FVector& Start, const FVector& End, float Scale) -> double { const double StartW = View->WorldToScreen(Start).W; const double EndW = View->WorldToScreen(End).W; const double WLimit = 10.0f; if (StartW > WLimit || EndW > WLimit) { return FMath::Max(StartW, EndW) * Scale; } return 0; };
36 Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI.GetPrimitiveDrawInterface();
38 Объявляет — const FInterpCurveVector& SplineInfo = SplineComp.GetSplinePointsPosition();
40 Объявляет — const float GrabHandleSize = 10.0f;
42 Объявляет — const bool bShouldVisualizeScale = Settings.ScaleVisualizationWidth > 0;
43 Объявляет — const float DefaultScale = Settings.ScaleVisualizationWidth;
45 Объявляет — FVector OldKeyPos(0);
46 Объявляет — FVector OldKeyRightVector(0);
47 Объявляет — FVector OldKeyScale(0);
49 Объявляет — const int32 NumPoints = SplineInfo.Points.Num();
50 Объявляет — const int32 NumSegments = SplineInfo.bIsLooped ? NumPoints : NumPoints - 1;
51 Цикл — for (int32 KeyIdx = 0; KeyIdx < NumSegments + 1; KeyIdx++)
53   Объявляет — const FVector NewKeyPos = SplineComp.GetLocationAtSplinePoint(KeyIdx, ESplineCoordinateSpace::World);
54   Объявляет — const FVector NewKeyRightVector = SplineComp.GetRightVectorAtSplinePoint(KeyIdx, ESplineCoordinateSpace::World);
55   Объявляет — const FVector NewKeyUpVector = SplineComp.GetUpVectorAtSplinePoint(KeyIdx, ESplineCoordinateSpace::World);
56   Объявляет — const FVector NewKeyScale = SplineComp.GetScaleAtSplinePoint(KeyIdx) * DefaultScale;
58   Объявляет — const FColor KeyColor = (Settings.SelectedKeys && Settings.SelectedKeys->Contains(KeyIdx)) ? Settings.SelectedColor : Settings.RegularColor;
62   Если (KeyIdx < NumPoints)
64     Если (bShouldVisualizeScale)
66       Вызывает PDI->DrawLine(NewKeyPos, NewKeyPos - NewKeyRightVector * NewKeyScale.Y, KeyColor, SDPG_Foreground)
67       Вызывает PDI->DrawLine(NewKeyPos, NewKeyPos + NewKeyRightVector * NewKeyScale.Y, KeyColor, SDPG_Foreground)
68       Вызывает PDI->DrawLine(NewKeyPos, NewKeyPos + NewKeyUpVector * NewKeyScale.Z, KeyColor, SDPG_Foreground)
70       Объявляет — const int32 ArcPoints = 20;
71       Объявляет — FVector OldArcPos = NewKeyPos + NewKeyRightVector * NewKeyScale.Y;
72       Цикл — for (int32 ArcIndex = 1; ArcIndex <= ArcPoints; ArcIndex++)
74         Объявляет — float Sin;
75         Объявляет — float Cos;
76         Вызывает FMath::SinCos(&Sin, &Cos, ArcIndex * PI / ArcPoints)
77         Объявляет — const FVector NewArcPos = NewKeyPos + Cos * NewKeyRightVector * NewKeyScale.Y + Sin * NewKeyUpVector * NewKeyScale.Z;
78         Вызывает PDI->DrawLine(OldArcPos, NewArcPos, KeyColor, SDPG_Foreground)
79         Записывает в OldArcPos значение NewArcPos
83     Вызывает PDI->DrawPoint(NewKeyPos, KeyColor, GrabHandleSize, SDPG_Foreground)
87   Если (KeyIdx > 0)
89     Объявляет — const FColor LineColor = Settings.RegularColor;
92     Если (SplineInfo.Points[KeyIdx - 1].InterpMode == CIM_Constant)
94       Объявляет — const double DashSize = GetDashSize(OldKeyPos, NewKeyPos, 0.03f);
95       Если (DashSize > 0.0f)
97         Вызывает DrawDashedLine(PDI, OldKeyPos, NewKeyPos, LineColor, DashSize, SDPG_World)
100     Иначе
103       Объявляет — const bool bKeyIdxLooped = (SplineInfo.bIsLooped && KeyIdx == NumPoints);
104       Объявляет — const int32 BeginIdx = bKeyIdxLooped ? 0 : KeyIdx;
105       Объявляет — const int32 EndIdx = KeyIdx - 1;
106       Объявляет — const bool bBeginSelected = Settings.SelectedKeys && Settings.SelectedKeys->Contains(BeginIdx);
107       Объявляет — const bool bEndSelected = Settings.SelectedKeys && Settings.SelectedKeys->Contains(BeginIdx);
108       Объявляет — const FColor BeginColor = (bBeginSelected) ? Settings.SelectedColor : Settings.RegularColor;
109       Объявляет — const FColor EndColor = (bEndSelected) ? Settings.SelectedColor : Settings.RegularColor;
112       Объявляет — FVector OldPos = OldKeyPos;
113       Объявляет — FVector OldRightVector = OldKeyRightVector;
114       Объявляет — FVector OldScale = OldKeyScale;
117       Объявляет — constexpr int32 NumSteps = 20;
118       Объявляет — constexpr float PartialGradientProportion = 0.75f;
119       Объявляет — constexpr int32 PartialNumSteps = (int32)(NumSteps * PartialGradientProportion);
120       Объявляет — const float SegmentLineThickness = 0;
122       Цикл — for (int32 StepIdx = 1; StepIdx <= NumSteps; StepIdx++)
124         Объявляет — const float StepRatio = StepIdx / static_cast<float>(NumSteps);
125         Объявляет — const float Key = EndIdx + StepRatio;
126         Объявляет — const FVector NewPos = SplineComp.GetLocationAtSplineInputKey(Key, ESplineCoordinateSpace::World);
127         Объявляет — const FVector NewRightVector = SplineComp.GetRightVectorAtSplineInputKey(Key, ESplineCoordinateSpace::World);
128         Объявляет — const FVector NewScale = SplineComp.GetScaleAtSplineInputKey(Key) * DefaultScale;
131         Объявляет — FColor StepColor;
132         Если (bBeginSelected == bEndSelected)
134           Записывает в StepColor значение BeginColor
136         Иначе
136           Если (bBeginSelected && StepIdx > (NumSteps - PartialNumSteps))
138             Объявляет — const float LerpRatio = (1.0f - StepRatio) / PartialGradientProportion;
139             Записывает в StepColor значение FMath::Lerp(BeginColor.ReinterpretAsLinear(), EndColor.ReinterpretAsLinear(), LerpRatio).ToFColor(false)
141           Иначе
141             Если (bEndSelected && StepIdx <= PartialNumSteps)
143               Объявляет — const float LerpRatio = 1.0f - (StepRatio / PartialGradientProportion);
144               Записывает в StepColor значение FMath::Lerp(BeginColor.ReinterpretAsLinear(), EndColor.ReinterpretAsLinear(), LerpRatio).ToFColor(false)
146             Иначе
148               Записывает в StepColor значение Settings.RegularColor
151         Вызывает PDI->DrawLine(OldPos, NewPos, StepColor, SDPG_Foreground, SegmentLineThickness)
152         Если (bShouldVisualizeScale)
154           Вызывает PDI->DrawLine(OldPos - OldRightVector * OldScale.Y, NewPos - NewRightVector * NewScale.Y, LineColor, SDPG_Foreground)
155           Вызывает PDI->DrawLine(OldPos + OldRightVector * OldScale.Y, NewPos + NewRightVector * NewScale.Y, LineColor, SDPG_Foreground)
157           Объявляет — constexpr bool bVisualizeSplineInterpolatedVectors = false;
158           Если (bVisualizeSplineInterpolatedVectors)
160             Объявляет — const FVector NewUpVector = SplineComp.GetUpVectorAtSplineInputKey(Key, ESplineCoordinateSpace::World);
161             Вызывает PDI->DrawLine(NewPos, NewPos + NewUpVector * Settings.ScaleVisualizationWidth * 0.5f, LineColor, SDPG_Foreground)
162             Вызывает PDI->DrawLine(NewPos, NewPos + NewRightVector * Settings.ScaleVisualizationWidth * 0.5f, LineColor, SDPG_Foreground)
166         Записывает в OldPos значение NewPos
167         Записывает в OldRightVector значение NewRightVector
168         Записывает в OldScale значение NewScale
173   Записывает в OldKeyPos значение NewKeyPos
174   Записывает в OldKeyRightVector значение NewKeyRightVector
175   Записывает в OldKeyScale значение NewKeyScale
```

<a id="sym-673084"></a>

## UE::Geometry::SplineUtil::DrawSpline::__anon4067a6e60102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/SplineUtil.cpp, строка 23 · function

```
double UE::Geometry::SplineUtil::DrawSpline::__anon4067a6e60102(const FVector& Start, const FVector& End, float Scale)
```

Лямбда AST · строки 23–34

```
22 Захват лямбды — [View]
24 Объявляет — const double StartW = View->WorldToScreen(Start).W;
25 Объявляет — const double EndW = View->WorldToScreen(End).W;
27 Объявляет — const double WLimit = 10.0f;
28 Если (StartW > WLimit || EndW > WLimit)
30   Возвращает FMath::Max(StartW, EndW) * Scale
33 Возвращает 0
```

<a id="sym-673085"></a>

## UE::Geometry::SplineUtil::ProjectSplineToSurface

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/SplineUtil.cpp, строка 180 · function

```
void UE::Geometry::SplineUtil::ProjectSplineToSurface(FInterpCurveVector & OutputSpline,const FInterpCurveVector & InputSpline,const UE::Geometry::FDynamicMeshAABBTree3 & SurfaceAABBTree,const FTransform & SplineTransform,const FTransform & MeshTransform,double DistanceThreshold,int32 MaxNewPoints)
```

Границы Ctags · строки 180–311

```
188 Если (InputSpline.Points.Num() == 0)
190   Завершает вызов без значения
194 Объявляет — auto GetNearestPointOnSurface = [&SplineTransform, &MeshTransform, &SurfaceAABBTree](const FInterpCurveVector& Spline, double SplinePointT, int32* NearestTriangleID = nullptr) -> FVector3d { const FVector3d SplinePoint = Spline.Eval(SplinePointT, FVector3d(0)); const FVector3d WorldSplinePoint = SplineTransform.TransformPosition(SplinePoint); const FVector3d MeshSpaceSplinePoint = MeshTransform.InverseTransformPosition(WorldSplinePoint); const FVector3d MeshSpaceNearestPoint = SurfaceAABBTree.FindNearestPoint(MeshSpaceSplinePoint); const FVector3d WorldNearestPoint = MeshTransform.TransformPosition(MeshSpaceNearestPoint); const FVector3d SplineNearestPoint = SplineTransform.InverseTransformPosition(WorldNearestPoint); if (NearestTriangleID != nullptr) { double DistToTriSq; *NearestTriangleID = SurfaceAABBTree.FindNearestTriangle(MeshSpaceSplinePoint, DistToTriSq); } return SplineNearestPoint; };
214 Объявляет — auto ProjectToSurface = [&SplineTransform, &MeshTransform, &SurfaceAABBTree, GetNearestPointOnSurface](const FInterpCurveVector& Spline, double SplinePointT, EInterpCurveMode InterpMode) -> FInterpCurvePointVector { int32 NearestTriangleID; const FVector3d SplineNearestPoint = GetNearestPointOnSurface(Spline, SplinePointT, &NearestTriangleID); FInterpCurvePointVector ProjectedPoint; ProjectedPoint.InVal = SplinePointT; ProjectedPoint.OutVal = SplineNearestPoint; ProjectedPoint.InterpMode = InterpMode; if (ensure(SurfaceAABBTree.GetMesh()->IsTriangle(NearestTriangleID))) { // Spline point tangent = spline derivative projected onto the tangent plane of the surface const FVector3d SplineDerivative = Spline.EvalDerivative(SplinePointT, FVector3d(0)); const FVector3d TriangleNormal = SurfaceAABBTree.GetMesh()->GetTriNormal(NearestTriangleID); const FVector3d Tangent = SplineDerivative - SplineDerivative.Dot(TriangleNormal) * TriangleNormal; ProjectedPoint.ArriveTangent = 0.5 * Tangent; ProjectedPoint.LeaveTangent = 0.5 * Tangent; } return ProjectedPoint; };
239 Объявляет — auto ApproximationError = [&SplineTransform, &MeshTransform, &SurfaceAABBTree, GetNearestPointOnSurface](const FInterpCurveVector& Spline, int32 NumSamplesPerSegment = 10) -> TPair<double, double> { NumSamplesPerSegment = FMath::Max(NumSamplesPerSegment, 1); double MaxError = -1.0; double MaxErrorT = -1.0; for (int32 PointIndex = 0; PointIndex < Spline.Points.Num() - 1; ++PointIndex) { const int32 NextPointIndex = PointIndex + 1; const double MinT = Spline.Points[PointIndex].InVal; const double MaxT = Spline.Points[NextPointIndex].InVal; const double DeltaT = (MaxT - MinT) / (NumSamplesPerSegment + 1); for (int32 SampleIndex = 0; SampleIndex < NumSamplesPerSegment; ++SampleIndex) { const double T = MinT + DeltaT * (SampleIndex + 1); const FVector SplinePoint = Spline.Eval(T, FVector(0)); const FVector3d SplineNearestPoint = GetNearestPointOnSurface(Spline, T); const double Error = FVector3d::Distance(SplineNearestPoint, SplinePoint); if (MaxError < Error) { MaxErrorT = T; MaxError = Error; } } } return { MaxErrorT, MaxError }; };
275 Объявляет — const double MaxT = InputSpline.Points.Last().InVal;
276 Объявляет — double AvgSegmentLength = 0.0;
277 Цикл — for (int32 PointIndex = 0; PointIndex < InputSpline.Points.Num(); ++PointIndex)
279   Объявляет — const FInterpCurvePointVector& Point = InputSpline.Points[PointIndex];
280   Объявляет — const FInterpCurvePointVector ProjectedPoint = ProjectToSurface(InputSpline, Point.InVal, Point.InterpMode);
281   Вызывает OutputSpline.Points.Add(ProjectedPoint)
286 Объявляет — TPair<double, double> TAndError = ApproximationError(OutputSpline);
287 Объявляет — double MaxErrorT = TAndError.Key;
288 Объявляет — double MaxError = TAndError.Value;
290 Цикл — for (int32 InsertIteration = 0; InsertIteration < MaxNewPoints; ++InsertIteration)
292   Если (MaxError < DistanceThreshold)
294     Выходит из ближайшего цикла или switch — break;
297   Объявляет — const FInterpCurvePointVector ProjectedPoint = ProjectToSurface(OutputSpline, MaxErrorT, EInterpCurveMode::CIM_CurveAuto);
299   Объявляет — const int32 NewPointIndex = OutputSpline.AddPoint(MaxErrorT, ProjectedPoint.OutVal);
300   Записывает в OutputSpline.Points[NewPointIndex] значение ProjectedPoint
302   Записывает в TAndError значение ApproximationError(OutputSpline)
303   Записывает в MaxErrorT значение TAndError.Key
304   Записывает в MaxError значение TAndError.Value
306   Если (MaxErrorT <= 0.0 || MaxErrorT >= OutputSpline.Points.Last().InVal)
308     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-673086"></a>

## UE::Geometry::SplineUtil::ProjectSplineToSurface::__anon4067a6e60202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/SplineUtil.cpp, строка 195 · function

```
FVector3d UE::Geometry::SplineUtil::ProjectSplineToSurface::__anon4067a6e60202(const FInterpCurveVector& Spline, double SplinePointT, int32* NearestTriangleID = nullptr)
```

Лямбда AST · строки 195–211

```
194 Захват лямбды — [&SplineTransform, &MeshTransform, &SurfaceAABBTree]
196 Объявляет — const FVector3d SplinePoint = Spline.Eval(SplinePointT, FVector3d(0));
197 Объявляет — const FVector3d WorldSplinePoint = SplineTransform.TransformPosition(SplinePoint);
198 Объявляет — const FVector3d MeshSpaceSplinePoint = MeshTransform.InverseTransformPosition(WorldSplinePoint);
200 Объявляет — const FVector3d MeshSpaceNearestPoint = SurfaceAABBTree.FindNearestPoint(MeshSpaceSplinePoint);
201 Объявляет — const FVector3d WorldNearestPoint = MeshTransform.TransformPosition(MeshSpaceNearestPoint);
202 Объявляет — const FVector3d SplineNearestPoint = SplineTransform.InverseTransformPosition(WorldNearestPoint);
204 Если (NearestTriangleID != nullptr)
206   Объявляет — double DistToTriSq;
207   Записывает в *NearestTriangleID значение SurfaceAABBTree.FindNearestTriangle(MeshSpaceSplinePoint, DistToTriSq)
210 Возвращает SplineNearestPoint
```

<a id="sym-673087"></a>

## UE::Geometry::SplineUtil::ProjectSplineToSurface::__anon4067a6e60302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/SplineUtil.cpp, строка 215 · function

```
FInterpCurvePointVector UE::Geometry::SplineUtil::ProjectSplineToSurface::__anon4067a6e60302(const FInterpCurveVector& Spline, double SplinePointT, EInterpCurveMode InterpMode)
```

Лямбда AST · строки 215–235

```
214 Захват лямбды — [&SplineTransform, &MeshTransform, &SurfaceAABBTree, GetNearestPointOnSurface]
216 Объявляет — int32 NearestTriangleID;
217 Объявляет — const FVector3d SplineNearestPoint = GetNearestPointOnSurface(Spline, SplinePointT, &NearestTriangleID);
219 Объявляет — FInterpCurvePointVector ProjectedPoint;
220 Записывает в ProjectedPoint.InVal значение SplinePointT
221 Записывает в ProjectedPoint.OutVal значение SplineNearestPoint
222 Записывает в ProjectedPoint.InterpMode значение InterpMode
224 Если (ensure(SurfaceAABBTree.GetMesh()->IsTriangle(NearestTriangleID)))
227   Объявляет — const FVector3d SplineDerivative = Spline.EvalDerivative(SplinePointT, FVector3d(0));
228   Объявляет — const FVector3d TriangleNormal = SurfaceAABBTree.GetMesh()->GetTriNormal(NearestTriangleID);
229   Объявляет — const FVector3d Tangent = SplineDerivative - SplineDerivative.Dot(TriangleNormal) * TriangleNormal;
230   Записывает в ProjectedPoint.ArriveTangent значение 0.5 * Tangent
231   Записывает в ProjectedPoint.LeaveTangent значение 0.5 * Tangent
234 Возвращает ProjectedPoint
```

<a id="sym-673088"></a>

## UE::Geometry::SplineUtil::ProjectSplineToSurface::__anon4067a6e60402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/SplineUtil.cpp, строка 240 · function

```
TPair<double,double> UE::Geometry::SplineUtil::ProjectSplineToSurface::__anon4067a6e60402(const FInterpCurveVector& Spline, int32 NumSamplesPerSegment = 10)
```

Лямбда AST · строки 240–270

```
239 Захват лямбды — [&SplineTransform, &MeshTransform, &SurfaceAABBTree, GetNearestPointOnSurface]
241 Записывает в NumSamplesPerSegment значение FMath::Max(NumSamplesPerSegment, 1)
243 Объявляет — double MaxError = -1.0;
244 Объявляет — double MaxErrorT = -1.0;
246 Цикл — for (int32 PointIndex = 0; PointIndex < Spline.Points.Num() - 1; ++PointIndex)
248   Объявляет — const int32 NextPointIndex = PointIndex + 1;
250   Объявляет — const double MinT = Spline.Points[PointIndex].InVal;
251   Объявляет — const double MaxT = Spline.Points[NextPointIndex].InVal;
252   Объявляет — const double DeltaT = (MaxT - MinT) / (NumSamplesPerSegment + 1);
254   Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamplesPerSegment; ++SampleIndex)
256     Объявляет — const double T = MinT + DeltaT * (SampleIndex + 1);
257     Объявляет — const FVector SplinePoint = Spline.Eval(T, FVector(0));
258     Объявляет — const FVector3d SplineNearestPoint = GetNearestPointOnSurface(Spline, T);
259     Объявляет — const double Error = FVector3d::Distance(SplineNearestPoint, SplinePoint);
261     Если (MaxError < Error)
263       Записывает в MaxErrorT значение T
264       Записывает в MaxError значение Error
269 Возвращает { MaxErrorT, MaxError }
```

<a id="sym-673089"></a>

## IDynamicMeshProvider::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/TargetInterfaces/DynamicMeshProvider.cpp, строка 13 · function

```
FDynamicMesh3 IDynamicMeshProvider::GetDynamicMesh(bool bRequestTangents)
```

AST · строки 13–18

```
15 Объявляет — FGetMeshParameters GetMeshParams;
16 Записывает в GetMeshParams.bWantMeshTangents значение bRequestTangents
17 Возвращает GetDynamicMesh(GetMeshParams)
```

<a id="sym-673090"></a>

## IDynamicMeshProvider::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/TargetInterfaces/DynamicMeshProvider.cpp, строка 20 · function

```
FDynamicMesh3 IDynamicMeshProvider::GetDynamicMesh(const FGetMeshParameters & InGetMeshParams)
```

Возвращает результат GetDynamicMesh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает GetDynamicMesh()
```

<a id="sym-673091"></a>

## AssetUtilsTestsLocal::GetNumBytes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Tests/AssetUtilsTests.cpp, строка 18 · function

```
int64 AssetUtilsTestsLocal::GetNumBytes(const int32 Width,const int32 Height,const ETextureSourceFormat SourceFormat)
```

AST · строки 18–22

```
20 Вызывает check(TSF_Invalid < SourceFormat && SourceFormat < TSF_MAX)
21 Возвращает static_cast<int64>(Width) * static_cast<int64>(Height) * GTextureSourceFormats[SourceFormat].BytesPerPixel
```

<a id="sym-673092"></a>

## AssetUtilsTestsLocal::FormatUsesUInt8

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Tests/AssetUtilsTests.cpp, строка 24 · function

```
bool AssetUtilsTestsLocal::FormatUsesUInt8(const ETextureSourceFormat SourceFormat)
```

AST · строки 24–27

```
26 Возвращает SourceFormat == TSF_G8 || SourceFormat == TSF_BGRA8 || SourceFormat == TSF_BGRE8
```

<a id="sym-673093"></a>

## AssetUtilsTestsLocal::FormatUsesUInt16

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Tests/AssetUtilsTests.cpp, строка 29 · function

```
bool AssetUtilsTestsLocal::FormatUsesUInt16(const ETextureSourceFormat SourceFormat)
```

AST · строки 29–32

```
31 Возвращает SourceFormat == TSF_RGBA16 || SourceFormat == TSF_G16
```

<a id="sym-673094"></a>

## AssetUtilsTestsLocal::FormatUsesFloat

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Tests/AssetUtilsTests.cpp, строка 34 · function

```
bool AssetUtilsTestsLocal::FormatUsesFloat(const ETextureSourceFormat SourceFormat)
```

AST · строки 34–37

```
36 Возвращает SourceFormat == TSF_RGBA32F || SourceFormat == TSF_R32F
```

<a id="sym-673095"></a>

## AssetUtilsTestsLocal::FormatUsesFloat16

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Tests/AssetUtilsTests.cpp, строка 39 · function

```
bool AssetUtilsTestsLocal::FormatUsesFloat16(const ETextureSourceFormat SourceFormat)
```

AST · строки 39–42

```
41 Возвращает SourceFormat == TSF_RGBA16F || SourceFormat == TSF_R16F
```

<a id="sym-673096"></a>

## AssetUtilsTestsLocal::GetRandomPixels

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Tests/AssetUtilsTests.cpp, строка 44 · function

```
TArray64<uint8> AssetUtilsTestsLocal::GetRandomPixels(const int32 Width,const int32 Height,const ETextureSourceFormat SourceFormat,uint32 Seed)
```

AST · строки 44–93

```
46 Объявляет — const FRandomStream Stream(Seed);
48 Объявляет — const int64 NumBytes = GetNumBytes(Width, Height, SourceFormat);
49 Объявляет — TArray64<uint8> Bytes;
50 Вызывает Bytes.SetNumUninitialized(NumBytes)
52 Если (FormatUsesUInt8(SourceFormat))
54   Цикл — for (int64 Index = 0; Index < NumBytes; ++Index)
57     Записывает в Bytes[Index] значение static_cast<uint8>(Stream.RandRange(0, 255))
60 Иначе
60   Если (FormatUsesUInt16(SourceFormat))
62     Объявляет — uint16* UInt16s = reinterpret_cast<uint16*>(Bytes.GetData());
63     Цикл — for (int64 Index = 0, Num = NumBytes / sizeof(uint16); Index < Num; ++Index)
66       Записывает в UInt16s[Index] значение static_cast<uint16>(Stream.RandRange(0, 65535))
69   Иначе
69     Если (FormatUsesFloat(SourceFormat))
71       Объявляет — float* Floats = reinterpret_cast<float*>(Bytes.GetData());
72       Цикл — for (int64 Index = 0, Num = NumBytes / sizeof(float); Index < Num; ++Index)
75         Записывает в Floats[Index] значение Stream.RandRange(0, 1024 * 1024) / 1024.0f
78     Иначе
78       Если (FormatUsesFloat16(SourceFormat))
80         Объявляет — FFloat16* HalfFloats = reinterpret_cast<FFloat16*>(Bytes.GetData());
81         Цикл — for (int64 Index = 0, Num = NumBytes / sizeof(FFloat16); Index < Num; ++Index)
84           Записывает в HalfFloats[Index] значение Stream.RandRange(0, 1024 * 1024) / 1024.0f
87       Иначе
89         Вызывает ensure(false)
92 Возвращает Bytes
```

<a id="sym-673097"></a>

## AssetUtilsTestsLocal::GetPixelFormat

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Tests/AssetUtilsTests.cpp, строка 95 · function

```
EPixelFormat AssetUtilsTestsLocal::GetPixelFormat(const ETextureSourceFormat SourceFormat)
```

AST · строки 95–99

```
97 Вызывает check(TSF_Invalid < SourceFormat && SourceFormat < TSF_MAX)
98 Возвращает GTextureSourceFormats[SourceFormat].PixelFormat
```

<a id="sym-673098"></a>

## AssetUtilsTestsLocal::GetImage

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Tests/AssetUtilsTests.cpp, строка 101 · function

```
FImage AssetUtilsTestsLocal::GetImage(const int32 Width,const int32 Height,const ERawImageFormat::Type RawFormat,const bool bSRGB,const TArray64<uint8> & Pixels)
```

AST · строки 101–106

```
103 Объявляет — FImage Image(Width, Height, RawFormat, bSRGB ? EGammaSpace::sRGB : EGammaSpace::Linear);
104 Записывает в Image.RawData значение Pixels
105 Возвращает Image
```

<a id="sym-673099"></a>

## AssetUtilsTestsLocal::GetTexture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Tests/AssetUtilsTests.cpp, строка 108 · function

```
TStrongObjectPtr<UTexture2D> AssetUtilsTestsLocal::GetTexture(const int32 Width,const int32 Height,const ETextureSourceFormat SourceFormat,const bool bSRGB,const TArray64<uint8> & Pixels)
```

AST · строки 108–129

```
110 Вызывает check(0 < Width && 0 < Height)
111 Вызывает check(TSF_Invalid < SourceFormat && SourceFormat < TSF_MAX)
112 Вызывает check(Pixels.Num() == GetNumBytes(Width, Height, SourceFormat))
114 Объявляет — TStrongObjectPtr Texture(UTexture2D::CreateTransient(Width, Height, GetPixelFormat(SourceFormat)));
115 Если (Texture)
117   Вызывает Texture->Source.Init(Width, Height, 1, 1, SourceFormat, Pixels.GetData())
119   Записывает в Texture->MipGenSettings значение TMGS_NoMipmaps
120   Записывает в Texture->CompressionSettings значение TC_Default
121   Записывает в Texture->SRGB значение bSRGB
123   Вызывает Texture->PreEditChange(nullptr)
124   Вызывает Texture->PostEditChange()
125   Вызывает Texture->FinishCachePlatformData()
128 Возвращает Texture
```

<a id="sym-673100"></a>

## FAssetUtilsReadTextureTest::RunTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Tests/AssetUtilsTests.cpp, строка 137 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAssetUtilsReadTextureTest,"MeshModeling.AssetUtils.ReadTexture",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FAssetUtilsReadTextureTest::RunTest(const FString & Parameters)
```

AST · строки 137–290

```
139 Объявляет — using namespace AssetUtilsTestsLocal;
141 Объявляет — constexpr int32 Width = 512;
142 Объявляет — constexpr int32 Height = 256;
143 Объявляет — constexpr int64 NumPixels = Width * Height;
144 Объявляет — constexpr uint32 Seed = 0;
147 Объявляет — constexpr bool bRunBenchmark = false;
148 Объявляет — constexpr uint32 BenchmarkNumIterations = 100;
152 Объявляет — constexpr bool bPreferPlatformData = false;
154 Объявляет — ETextureSourceFormat SourceFormats[TSF_MAX - 1];
155 Вызывает Algo::ForEach(SourceFormats, [Value = TSF_Invalid + 1](ETextureSourceFormat& Format) mutable { Format = static_cast<ETextureSourceFormat>(Value++); })
160 Объявляет — ETextureSourceFormat UnsupportedFormats[] = { TSF_RGBA8_DEPRECATED, TSF_RGBE8_DEPRECATED };
165 Объявляет — FMessageLog MessageLog("AutomationTestingLog");
167 Перебор — for (const auto SourceFormat : SourceFormats)
169   Если (Algo::Find(UnsupportedFormats, SourceFormat))
172     Переходит к следующей итерации — continue;
175   Объявляет — const ERawImageFormat::Type RawImageFormat = FImageCoreUtils::ConvertToRawImageFormat(SourceFormat);
176   Если (!TestTrue(FString::Format(TEXT("Format {1} is a valid raw image format."), {GTextureSourceFormats[SourceFormat].Name}), RawImageFormat != ERawImageFormat::Invalid))
180     Переходит к следующей итерации — continue;
183   Объявляет — const TArray<bool> OptionsSRGB = [RawImageFormat] { TArray<bool> Options({false}); if (ERawImageFormat::GetFormatNeedsGammaSpace(RawImageFormat)) { Options.Add(true); } return Options; }();
193   Объявляет — const TArray64<uint8> Pixels = GetRandomPixels(Width, Height, SourceFormat, Seed);
195   Перебор — for (const bool bIsSRGB : OptionsSRGB)
197     Объявляет — auto What = [SourceFormat, bIsSRGB, bPreferPlatformData](FString Step) { return FString::Format(TEXT("{0} ({1}{2}{3})"), { Step, GTextureSourceFormats[SourceFormat].Name, bIsSRGB ? TEXT(", SRGB") : TEXT(""), bPreferPlatformData ? TEXT(", PreferPlatformData") : TEXT("") }); };
207     Объявляет — auto IsEqual = [](const FLinearColor& A, const FVector4f& B, const float Threshold) { return FMath::Abs(A.R - B.X) < Threshold && FMath::Abs(A.G - B.Y) < Threshold && FMath::Abs(A.B - B.Z) < Threshold && FMath::Abs(A.A - B.W) < Threshold; };
215     Объявляет — auto SetMaxError = [](float& MaxError, const FLinearColor& A, const FVector4f& B) { MaxError = FMath::Max(MaxError, FMath::Abs(A.R - B.X)); MaxError = FMath::Max(MaxError, FMath::Abs(A.G - B.Y)); MaxError = FMath::Max(MaxError, FMath::Abs(A.B - B.Z)); MaxError = FMath::Max(MaxError, FMath::Abs(A.A - B.W)); };
223     Объявляет — const TStrongObjectPtr<UTexture2D> Texture = GetTexture(Width, Height, SourceFormat, bIsSRGB, Pixels);
224     Объявляет — const FImage Image = GetImage(Width, Height, RawImageFormat, bIsSRGB, Pixels);
226     Объявляет — UE::Geometry::TImageBuilder<FVector4f> Output;
227     Объявляет — const bool bReadTextureSuccess = UE::AssetUtils::ReadTexture(Texture.Get(), Output, bPreferPlatformData);
228     Если (TestTrue(What("ReadTexture"), bReadTextureSuccess))
230       Если (TestTrue(What("Correct Output Size"), NumPixels == Output.GetDimensions().Num()))
232         Объявляет — const FImage ImageRGBA32F = [&Image] { FImage ImageCopy; Image.CopyTo(ImageCopy, ERawImageFormat::RGBA32F, EGammaSpace::Linear); return ImageCopy; }();
239         Объявляет — const TArrayView64<const FLinearColor> ImageView = ImageRGBA32F.AsRGBA32F();
241         Объявляет — int64 NumErrors = 0;
242         Объявляет — float MaxError = 0.0f;
243         Цикл — for (int64 Index = 0, Num = Output.GetDimensions().Num(); Index < Num; ++Index)
245           Объявляет — const bool bIsEqual = IsEqual(ImageView[Index], Output.GetPixel(Index), 1.e-7f);
246           Обновляет NumErrors операцией += с !bIsEqual
247           Вызывает SetMaxError(MaxError, ImageView[Index], Output.GetPixel(Index))
250         Если (!TestTrue(What("Check Pixels"), NumErrors == 0))
252           Вызывает MessageLog.Warning(FText::FromString(FString::Printf( TEXT("%s - Num Errors: %lld (%.2f%%) - Max Error: %.10f"), *What("Check Pixels"), NumErrors, static_cast<float>(NumErrors) / NumPixels * 100.0f, MaxError)))
258       Если (bRunBenchmark)
260         Объявляет — TArray<double> Timings;
261         Вызывает Timings.Reserve(BenchmarkNumIterations)
262         Цикл — for (int32 Iteration = 0; Iteration < BenchmarkNumIterations; ++Iteration)
264           Объявляет — const uint64 StartCycles = FPlatformTime::Cycles64();
265           Объявляет — const bool bSuccess = UE::AssetUtils::ReadTexture(Texture.Get(), Output, bPreferPlatformData);
266           Объявляет — const uint64 EndCycles = FPlatformTime::Cycles64();
268           Если (bSuccess)
270             Вызывает Timings.Add(FPlatformTime::ToMilliseconds64(EndCycles - StartCycles) * 1000.0)
273         Если (Timings.Num())
275           Вызывает Timings.Sort()
276           Вызывает MessageLog.Info(FText::FromString(FString::Printf( TEXT("%s Min: %.1f us, Median: %.1f us, Max: %.1f us"), *What("Benchmark"), Timings[0], Timings[Timings.Num() / 2], Timings[Timings.Num() - 1])))
280         Иначе
282           Вызывает MessageLog.Error(FText::FromString(FString::Printf(TEXT("%s failed!"), *What("Benchmark"))))
289 Возвращает true
```

<a id="sym-673101"></a>

## FAssetUtilsReadTextureTest::RunTest::__anon73cd28230102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Tests/AssetUtilsTests.cpp, строка 156 · function

```
FAssetUtilsReadTextureTest::RunTest::__anon73cd28230102(ETextureSourceFormat& Format)
```

Лямбда AST · строки 156–158

```
155 Захват лямбды — [Value = TSF_Invalid + 1]
157 Записывает в Format значение static_cast<ETextureSourceFormat>(Value++)
```

<a id="sym-673102"></a>

## FAssetUtilsReadTextureTest::RunTest::__anon73cd28230202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Tests/AssetUtilsTests.cpp, строка 184 · function

```
FAssetUtilsReadTextureTest::RunTest::__anon73cd28230202
```

Лямбда AST · строки 184–191

```
183 Захват лямбды — [RawImageFormat]
185 Объявляет — TArray<bool> Options({false});
186 Если (ERawImageFormat::GetFormatNeedsGammaSpace(RawImageFormat))
188   Вызывает Options.Add(true)
190 Возвращает Options
```

<a id="sym-673103"></a>

## FAssetUtilsReadTextureTest::RunTest::__anon73cd28230302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Tests/AssetUtilsTests.cpp, строка 198 · function

```
FAssetUtilsReadTextureTest::RunTest::__anon73cd28230302(FString Step)
```

Лямбда AST · строки 198–205

```
197 Захват лямбды — [SourceFormat, bIsSRGB, bPreferPlatformData]
199 Возвращает FString::Format(TEXT("{0} ({1}{2}{3})"), { Step, GTextureSourceFormats[SourceFormat].Name, bIsSRGB ? TEXT(", SRGB") : TEXT(""), bPreferPlatformData ? TEXT(", PreferPlatformData") : TEXT("") })
```

<a id="sym-673104"></a>

## FAssetUtilsReadTextureTest::RunTest::__anon73cd28230402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Tests/AssetUtilsTests.cpp, строка 208 · function

```
FAssetUtilsReadTextureTest::RunTest::__anon73cd28230402(const FLinearColor& A, const FVector4f& B, const float Threshold)
```

Лямбда AST · строки 208–213

```
207 Захват лямбды — []
209 Возвращает FMath::Abs(A.R - B.X) < Threshold && FMath::Abs(A.G - B.Y) < Threshold && FMath::Abs(A.B - B.Z) < Threshold && FMath::Abs(A.A - B.W) < Threshold
```

<a id="sym-673105"></a>

## FAssetUtilsReadTextureTest::RunTest::__anon73cd28230502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Tests/AssetUtilsTests.cpp, строка 216 · function

```
FAssetUtilsReadTextureTest::RunTest::__anon73cd28230502(float& MaxError, const FLinearColor& A, const FVector4f& B)
```

Лямбда AST · строки 216–221

```
215 Захват лямбды — []
217 Записывает в MaxError значение FMath::Max(MaxError, FMath::Abs(A.R - B.X))
218 Записывает в MaxError значение FMath::Max(MaxError, FMath::Abs(A.G - B.Y))
219 Записывает в MaxError значение FMath::Max(MaxError, FMath::Abs(A.B - B.Z))
220 Записывает в MaxError значение FMath::Max(MaxError, FMath::Abs(A.A - B.W))
```

<a id="sym-673106"></a>

## FAssetUtilsReadTextureTest::RunTest::__anon73cd28230602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Tests/AssetUtilsTests.cpp, строка 233 · function

```
FAssetUtilsReadTextureTest::RunTest::__anon73cd28230602
```

Лямбда AST · строки 233–237

```
232 Захват лямбды — [&Image]
234 Объявляет — FImage ImageCopy;
235 Вызывает Image.CopyTo(ImageCopy, ERawImageFormat::RGBA32F, EGammaSpace::Linear)
236 Возвращает ImageCopy
```

<a id="sym-673107"></a>

## IToolHostCustomizationAPI::Find

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolHostCustomizationAPI.cpp, строка 11 · function

```
TScriptInterface<IToolHostCustomizationAPI> IToolHostCustomizationAPI::Find(UInteractiveToolManager * ToolManager)
```

AST · строки 11–25

```
13 Если (!ensure(ToolManager))
15   Возвращает nullptr
18 Объявляет — UContextObjectStore* ContextObjectStore = ToolManager->GetContextObjectStore();
19 Если (!ensure(ContextObjectStore))
21   Возвращает nullptr
24 Возвращает ContextObjectStore->FindContextByClass(UToolHostCustomizationAPI::StaticClass())
```

<a id="sym-673108"></a>

## ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSceneQueriesUtil.cpp, строка 15 · function

```
double ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD()
```

AST · строки 15–18

```
17 Возвращает VISUAL_ANGLE_SNAP_THRESHOLD_DEG
```

<a id="sym-673109"></a>

## ToolSceneQueriesUtil::PointSnapQuery

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSceneQueriesUtil.cpp, строка 21 · function

```
bool ToolSceneQueriesUtil::PointSnapQuery(const UInteractiveTool * Tool,const FVector3d & Point1,const FVector3d & Point2,double VisualAngleThreshold)
```

AST · строки 21–27

```
23 Объявляет — IToolsContextQueriesAPI* QueryAPI = Tool->GetToolManager()->GetContextQueriesAPI();
24 Объявляет — FViewCameraState CameraState;
25 Вызывает QueryAPI->GetCurrentViewState(CameraState)
26 Возвращает PointSnapQuery(CameraState, Point1, Point2, VisualAngleThreshold)
```

<a id="sym-673110"></a>

## ToolSceneQueriesUtil::PointSnapQuery

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSceneQueriesUtil.cpp, строка 29 · function

```
bool ToolSceneQueriesUtil::PointSnapQuery(const FViewCameraState & CameraState,const FVector3d & Point1,const FVector3d & Point2,double VisualAngleThreshold)
```

AST · строки 29–52

```
31 Если (!CameraState.bIsOrthographic)
33   Объявляет — double UseThreshold = (VisualAngleThreshold <= 0) ? GetDefaultVisualAngleSnapThreshD() : VisualAngleThreshold;
34   Обновляет UseThreshold операцией *= с CameraState.GetFOVAngleNormalizationFactor()
35   Объявляет — double VisualAngle = VectorUtil::OpeningAngleD(Point1, Point2, (FVector3d)CameraState.Position);
36   Возвращает FMathd::Abs(VisualAngle) < UseThreshold
38 Иначе
43   Объявляет — double AngleThreshold = (VisualAngleThreshold <= 0) ? GetDefaultVisualAngleSnapThreshD() : VisualAngleThreshold;
44   Объявляет — double OrthoThreshold = AngleThreshold * CameraState.OrthoWorldCoordinateWidth / 90.0;
45   Объявляет — FVector3d ViewPlaneNormal = (FVector3d)CameraState.Orientation.GetForwardVector();
46   Объявляет — FVector3d DistanceVector = Point1 - Point2;
49   Записывает в DistanceVector значение DistanceVector - (DistanceVector).Dot(ViewPlaneNormal) * ViewPlaneNormal
50   Возвращает DistanceVector.SquaredLength() < (OrthoThreshold * OrthoThreshold)
```

<a id="sym-673111"></a>

## ToolSceneQueriesUtil::PointSnapMetric

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSceneQueriesUtil.cpp, строка 54 · function

```
double ToolSceneQueriesUtil::PointSnapMetric(const FViewCameraState & CameraState,const FVector3d & Point1,const FVector3d & Point2)
```

AST · строки 54–75

```
56 Если (!CameraState.bIsOrthographic)
58   Объявляет — double VisualAngle = VectorUtil::OpeningAngleD(Point1, Point2, (FVector3d)CameraState.Position);
61   Обновляет VisualAngle операцией /= с CameraState.GetFOVAngleNormalizationFactor()
62   Возвращает FMathd::Abs(VisualAngle)
64 Иначе
66   Объявляет — FVector3d ViewPlaneNormal = (FVector3d)CameraState.Orientation.GetForwardVector();
69   Объявляет — FVector3d DistanceVector = Point1 - Point2;
70   Записывает в DistanceVector значение DistanceVector - (DistanceVector).Dot(ViewPlaneNormal) * ViewPlaneNormal
73   Возвращает DistanceVector.Length() * 90.0 / CameraState.OrthoWorldCoordinateWidth
```

<a id="sym-673112"></a>

## ToolSceneQueriesUtil::CalculateViewVisualAngleD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSceneQueriesUtil.cpp, строка 78 · function

```
double ToolSceneQueriesUtil::CalculateViewVisualAngleD(const UInteractiveTool * Tool,const FVector3d & Point1,const FVector3d & Point2)
```

AST · строки 78–84

```
80 Объявляет — IToolsContextQueriesAPI* QueryAPI = Tool->GetToolManager()->GetContextQueriesAPI();
81 Объявляет — FViewCameraState CameraState;
82 Вызывает QueryAPI->GetCurrentViewState(CameraState)
83 Возвращает CalculateViewVisualAngleD(CameraState, Point1, Point2)
```

<a id="sym-673113"></a>

## ToolSceneQueriesUtil::CalculateViewVisualAngleD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSceneQueriesUtil.cpp, строка 86 · function

```
double ToolSceneQueriesUtil::CalculateViewVisualAngleD(const FViewCameraState & CameraState,const FVector3d & Point1,const FVector3d & Point2)
```

AST · строки 86–90

```
88 Объявляет — double VisualAngle = VectorUtil::OpeningAngleD(Point1, Point2, (FVector3d)CameraState.Position);
89 Возвращает FMathd::Abs(VisualAngle)
```

<a id="sym-673114"></a>

## ToolSceneQueriesUtil::CalculateNormalizedViewVisualAngleD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSceneQueriesUtil.cpp, строка 92 · function

```
double ToolSceneQueriesUtil::CalculateNormalizedViewVisualAngleD(const FViewCameraState & CameraState,const FVector3d & Point1,const FVector3d & Point2)
```

AST · строки 92–97

```
94 Объявляет — double VisualAngle = VectorUtil::OpeningAngleD(Point1, Point2, (FVector3d)CameraState.Position);
95 Объявляет — double FOVNormalization = CameraState.GetFOVAngleNormalizationFactor();
96 Возвращает FMathd::Abs(VisualAngle) / FOVNormalization
```

<a id="sym-673115"></a>

## ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSceneQueriesUtil.cpp, строка 102 · function

```
double ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD(const UInteractiveTool * Tool,const FVector3d & Point,double TargetVisualAngleDeg)
```

AST · строки 102–108

```
104 Объявляет — IToolsContextQueriesAPI* QueryAPI = Tool->GetToolManager()->GetContextQueriesAPI();
105 Объявляет — FViewCameraState CameraState;
106 Вызывает QueryAPI->GetCurrentViewState(CameraState)
107 Возвращает CalculateDimensionFromVisualAngleD(CameraState, Point, TargetVisualAngleDeg)
```

<a id="sym-673116"></a>

## ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSceneQueriesUtil.cpp, строка 109 · function

```
double ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD(const FViewCameraState & CameraState,const FVector3d & Point,double TargetVisualAngleDeg)
```

AST · строки 109–117

```
111 Объявляет — FVector3d EyePos = (FVector3d)CameraState.Position;
112 Объявляет — FVector3d PointVec = Point - EyePos;
113 Обновляет TargetVisualAngleDeg операцией *= с CameraState.GetFOVAngleNormalizationFactor()
114 Объявляет — FVector3d RotPointPos = EyePos + FQuaterniond((FVector3d)CameraState.Up(), TargetVisualAngleDeg, true)*PointVec;
115 Объявляет — double ActualAngleDeg = CalculateViewVisualAngleD(CameraState, Point, RotPointPos);
116 Возвращает Distance(Point, RotPointPos) * (TargetVisualAngleDeg/ActualAngleDeg)
```

<a id="sym-673117"></a>

## ToolSceneQueriesUtil::IsPointVisible

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSceneQueriesUtil.cpp, строка 121 · function

```
bool ToolSceneQueriesUtil::IsPointVisible(const FViewCameraState & CameraState,const FVector3d & Point)
```

AST · строки 121–138

```
123 Если (CameraState.bIsOrthographic == false)
125   Объявляет — FVector3d PointDir = (Point - (FVector3d)CameraState.Position);
127   Если (PointDir.Dot((FVector3d)CameraState.Forward()) < 0.25)
129     Возвращает false
132 Иначе
135   Возвращает true
137 Возвращает true
```

<a id="sym-673118"></a>

## ToolSceneQueriesUtil::FindSceneSnapPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSceneQueriesUtil.cpp, строка 140 · function

```
bool ToolSceneQueriesUtil::FindSceneSnapPoint(const UInteractiveTool * Tool,const FVector3d & Point,FVector3d & SnapPointOut,bool bVertices,bool bEdges,double VisualAngleThreshold,FSnapGeometry * SnapGeometry,FVector * DebugTriangleOut)
```

AST · строки 140–157

```
144 Объявляет — FFindSceneSnapPointParams Params;
146 Записывает в Params.SnappingManager значение USceneSnappingManager::Find(Tool->GetToolManager())
147 Вызывает Tool->GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(Params.CameraState)
148 Записывает в Params.Point значение &Point
149 Записывает в Params.SnapPointOut значение &SnapPointOut
150 Записывает в Params.bVertices значение bVertices
151 Записывает в Params.bEdges значение bEdges
152 Записывает в Params.VisualAngleThreshold значение VisualAngleThreshold
153 Записывает в Params.SnapGeometryOut значение SnapGeometry
154 Записывает в Params.DebugTriangleOut значение DebugTriangleOut
156 Возвращает FindSceneSnapPoint(Params)
```

<a id="sym-673119"></a>

## ToolSceneQueriesUtil::FindSceneSnapPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSceneQueriesUtil.cpp, строка 159 · function

```
bool ToolSceneQueriesUtil::FindSceneSnapPoint(FFindSceneSnapPointParams & Params)
```

AST · строки 159–213

```
161 Объявляет — double UseThreshold = (Params.VisualAngleThreshold <= 0) ? GetDefaultVisualAngleSnapThreshD() : Params.VisualAngleThreshold;
163 Если (!Params.SnappingManager)
165   Возвращает false
168 Обновляет UseThreshold операцией *= с Params.CameraState.GetFOVAngleNormalizationFactor()
170 Объявляет — FSceneSnapQueryRequest Request;
171 Записывает в Request.RequestType значение ESceneSnapQueryType::Position
172 Записывает в Request.TargetTypes значение ESceneSnapQueryTargetType::None
173 Если (Params.bVertices)
175   Обновляет Request.TargetTypes операцией |= с ESceneSnapQueryTargetType::MeshVertex
177 Если (Params.bEdges)
179   Обновляет Request.TargetTypes операцией |= с ESceneSnapQueryTargetType::MeshEdge
181 Записывает в Request.Position значение (FVector)*Params.Point
182 Записывает в Request.VisualAngleThresholdDegrees значение UseThreshold
183 Записывает в Request.ComponentsToIgnore значение Params.ComponentsToIgnore
184 Записывает в Request.InvisibleComponentsToInclude значение Params.InvisibleComponentsToInclude
186 Объявляет — TArray<FSceneSnapQueryResult> Results;
187 Если (Params.SnappingManager->ExecuteSceneSnapQuery(Request, Results))
189   Записывает в *Params.SnapPointOut значение (FVector3d)Results[0].Position
191   Если (Params.SnapGeometryOut != nullptr)
193     Объявляет — int iSnap = Results[0].TriSnapIndex;
194     Записывает в Params.SnapGeometryOut->Points[0] значение (FVector3d)Results[0].TriVertices[iSnap]
195     Записывает в Params.SnapGeometryOut->PointCount значение 1
196     Если (Results[0].TargetType == ESceneSnapQueryTargetType::MeshEdge)
198       Записывает в Params.SnapGeometryOut->Points[1] значение (FVector3d)Results[0].TriVertices[(iSnap+1)%3]
199       Записывает в Params.SnapGeometryOut->PointCount значение 2
203   Если (Params.DebugTriangleOut != nullptr)
205     Записывает в Params.DebugTriangleOut[0] значение Results[0].TriVertices[0]
206     Записывает в Params.DebugTriangleOut[1] значение Results[0].TriVertices[1]
207     Записывает в Params.DebugTriangleOut[2] значение Results[0].TriVertices[2]
210   Возвращает true
212 Возвращает false
```

<a id="sym-673120"></a>

## ToolSceneQueriesUtil::FindWorldGridSnapPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSceneQueriesUtil.cpp, строка 216 · function

```
bool ToolSceneQueriesUtil::FindWorldGridSnapPoint(const UInteractiveTool * Tool,const FVector3d & Point,FVector3d & GridSnapPointOut)
```

AST · строки 216–235

```
218 Объявляет — USceneSnappingManager* SnapManager = USceneSnappingManager::Find(Tool->GetToolManager());
219 Если (!SnapManager)
221   Возвращает false
224 Объявляет — FSceneSnapQueryRequest Request;
225 Записывает в Request.RequestType значение ESceneSnapQueryType::Position
226 Записывает в Request.TargetTypes значение ESceneSnapQueryTargetType::Grid
227 Записывает в Request.Position значение (FVector)Point
228 Объявляет — TArray<FSceneSnapQueryResult> Results;
229 Если ( SnapManager->ExecuteSceneSnapQuery(Request, Results) )
231   Записывает в GridSnapPointOut значение (FVector3d)Results[0].Position
232   Возвращает true
233 Операция — ;
234 Возвращает false
```

<a id="sym-673121"></a>

## ToolSceneQueriesUtil::SnapDistanceToWorldGridSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSceneQueriesUtil.cpp, строка 237 · function

```
double ToolSceneQueriesUtil::SnapDistanceToWorldGridSize(const UInteractiveTool * Tool,const double Distance)
```

AST · строки 237–253

```
239 Объявляет — IToolsContextQueriesAPI* QueryAPI = Tool->GetToolManager()->GetContextQueriesAPI();
240 Объявляет — FToolContextSnappingConfiguration SnapConfig = QueryAPI->GetCurrentSnappingSettings();
242 Если (SnapConfig.IsPositionGridSnappingActive())
244   Объявляет — double DX = SnapConfig.PositionGridDimensions.GetMax();
245   Если (DX > 0.0)
247     Объявляет — int N = FMath::RoundToInt(Distance / DX);
248     Возвращает N * DX
252 Возвращает Distance
```

<a id="sym-673122"></a>

## ToolSceneQueriesUtil::IsVisibleObjectHit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSceneQueriesUtil.cpp, строка 258 · function

```
bool ToolSceneQueriesUtil::IsVisibleObjectHit(const FHitResult & HitResult)
```

AST · строки 258–293

```
260 Объявляет — AActor* Actor = HitResult.GetActor();
261 Если (Actor != nullptr)
263   Ветка препроцессора — #if WITH_EDITOR
264     Если (Actor->IsHidden() || Actor->IsHiddenEd())
266       Возвращает false
268     Ветка препроцессора — #else
269       Если (Actor->IsHidden())
271         Возвращает false
276 Объявляет — UPrimitiveComponent* Component = HitResult.GetComponent();
277 Если (Component != nullptr)
279   Ветка препроцессора — #if WITH_EDITOR
280     Если (Component->IsVisible() == false && Component->IsVisibleInEditor() == false)
282       Возвращает false
284     Ветка препроцессора — #else
285       Если (Component->IsVisible() == false)
287         Возвращает false
292 Возвращает true
```

<a id="sym-673123"></a>

## ToolSceneQueriesUtil::FindNearestVisibleObjectHit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSceneQueriesUtil.cpp, строка 298 · function

```
bool ToolSceneQueriesUtil::FindNearestVisibleObjectHit(UWorld * World,FHitResult & HitResultOut,const FVector & Start,const FVector & End,const TArray<const UPrimitiveComponent * > * IgnoreComponents,const TArray<const UPrimitiveComponent * > * InvisibleComponentsToInclude)
```

AST · строки 298–329

```
301 Объявляет — FCollisionObjectQueryParams ObjectQueryParams(FCollisionObjectQueryParams::AllObjects);
302 Объявляет — FCollisionQueryParams QueryParams = FCollisionQueryParams::DefaultQueryParam;
303 Записывает в QueryParams.bTraceComplex значение true
305 Объявляет — TArray<FHitResult> OutHits;
306 Если (World->LineTraceMultiByObjectType(OutHits, Start, End, ObjectQueryParams, QueryParams) == false)
308   Возвращает false
311 Объявляет — float NearestVisible = TNumericLimits<float>::Max();
312 Перебор — for (const FHitResult& CurResult : OutHits)
314   Если (CurResult.Distance < NearestVisible)
316     Если (IsVisibleObjectHit(CurResult) || (InvisibleComponentsToInclude && InvisibleComponentsToInclude->Contains(CurResult.GetComponent())))
319       Если (IgnoreComponents == nullptr || IgnoreComponents->Contains(CurResult.GetComponent()) == false)
321         Записывает в HitResultOut значение CurResult
322         Записывает в NearestVisible значение CurResult.Distance
328 Возвращает NearestVisible < TNumericLimits<float>::Max()
```

<a id="sym-673124"></a>

## ToolSceneQueriesUtil::FindNearestVisibleObjectHit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSceneQueriesUtil.cpp, строка 332 · function

```
bool ToolSceneQueriesUtil::FindNearestVisibleObjectHit(UWorld * World,FHitResult & HitResultOut,const FRay & Ray,const TArray<const UPrimitiveComponent * > * IgnoreComponents,const TArray<const UPrimitiveComponent * > * InvisibleComponentsToInclude)
```

AST · строки 332–336

```
335 Возвращает FindNearestVisibleObjectHit(World, HitResultOut, Ray.Origin, Ray.PointAt(HALF_WORLD_MAX), IgnoreComponents, InvisibleComponentsToInclude)
```

<a id="sym-673125"></a>

## ToolSceneQueriesUtil::FindNearestVisibleObjectHit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSceneQueriesUtil.cpp, строка 341 · function

```
bool ToolSceneQueriesUtil::FindNearestVisibleObjectHit(USceneSnappingManager * SnapManager,FHitResult & HitResultOut,const FRay & Ray,const TArray<const UPrimitiveComponent * > * IgnoreComponents,const TArray<const UPrimitiveComponent * > * InvisibleComponentsToInclude)
```

AST · строки 341–362

```
344 Если (!SnapManager)
346   Возвращает false
349 Объявляет — FSceneHitQueryRequest Request;
350 Записывает в Request.WorldRay значение (FRay3d)Ray
351 Записывает в Request.bWantHitGeometryInfo значение false
352 Записывает в Request.VisibilityFilter.ComponentsToIgnore значение IgnoreComponents
353 Записывает в Request.VisibilityFilter.InvisibleComponentsToInclude значение InvisibleComponentsToInclude
355 Объявляет — FSceneHitQueryResult Result;
356 Если ( SnapManager->ExecuteSceneHitQuery(Request, Result) )
358   Записывает в HitResultOut значение Result.HitResult
359   Возвращает true
360 Операция — ;
361 Возвращает false
```

<a id="sym-673126"></a>

## ToolSceneQueriesUtil::FindNearestVisibleObjectHit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSceneQueriesUtil.cpp, строка 366 · function

```
bool ToolSceneQueriesUtil::FindNearestVisibleObjectHit(const UInteractiveTool * Tool,FHitResult & HitResultOut,const FVector & Start,const FVector & End,const TArray<const UPrimitiveComponent * > * IgnoreComponents,const TArray<const UPrimitiveComponent * > * InvisibleComponentsToInclude)
```

AST · строки 366–371

```
369 Объявляет — FRay WorldRay(Start, (End - Start), false);
370 Возвращает FindNearestVisibleObjectHit(USceneSnappingManager::Find(Tool->GetToolManager()), HitResultOut, WorldRay, IgnoreComponents, InvisibleComponentsToInclude)
```

<a id="sym-673127"></a>

## ToolSceneQueriesUtil::FindNearestVisibleObjectHit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSceneQueriesUtil.cpp, строка 374 · function

```
bool ToolSceneQueriesUtil::FindNearestVisibleObjectHit(const UInteractiveTool * Tool,FHitResult & HitResultOut,const FRay & Ray,const TArray<const UPrimitiveComponent * > * IgnoreComponents,const TArray<const UPrimitiveComponent * > * InvisibleComponentsToInclude)
```

AST · строки 374–378

```
377 Возвращает FindNearestVisibleObjectHit(USceneSnappingManager::Find(Tool->GetToolManager()), HitResultOut, Ray, IgnoreComponents, InvisibleComponentsToInclude)
```

<a id="sym-673128"></a>

## ToolSetupUtil::GetDefaultMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 22 · function

```
UMaterialInterface * ToolSetupUtil::GetDefaultMaterial()
```

Возвращает результат UMaterial::GetDefaultMaterial с аргументами MD_Surface. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает UMaterial::GetDefaultMaterial(MD_Surface)
```

<a id="sym-673129"></a>

## ToolSetupUtil::GetDefaultMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 28 · function

```
UMaterialInterface * ToolSetupUtil::GetDefaultMaterial(UInteractiveToolManager * ToolManager,UMaterialInterface * SourceMaterial)
```

AST · строки 28–35

```
30 Если (SourceMaterial == nullptr && ToolManager != nullptr)
32   Возвращает ToolManager->GetContextQueriesAPI()->GetStandardMaterial(EStandardToolContextMaterials::VertexColorMaterial)
34 Возвращает SourceMaterial
```

<a id="sym-673130"></a>

## ToolSetupUtil::GetVertexColorMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 38 · function

```
UMaterialInstanceDynamic * ToolSetupUtil::GetVertexColorMaterial(UInteractiveToolManager * ToolManager,bool bTwoSided)
```

AST · строки 38–51

```
42 Объявляет — UMaterial* Material = bTwoSided ? LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/MeshVertexColorMaterialTwoSided")) : LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/MeshVertexColorMaterial"));
45 Если (Material != nullptr)
47   Объявляет — UMaterialInstanceDynamic* MatInstance = UMaterialInstanceDynamic::Create(Material, ToolManager);
48   Возвращает MatInstance
50 Возвращает nullptr
```

<a id="sym-673131"></a>

## ToolSetupUtil::GetVertexColorSculptMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 53 · function

```
UMaterialInterface * ToolSetupUtil::GetVertexColorSculptMaterial(UInteractiveToolManager * ToolManager)
```

AST · строки 53–61

```
55 Объявляет — UMaterialInterface* Material = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/MeshVertexColorSculptMaterial"));
56 Если (Material == nullptr && ToolManager != nullptr)
58   Возвращает ToolManager->GetContextQueriesAPI()->GetStandardMaterial(EStandardToolContextMaterials::VertexColorMaterial)
60 Возвращает Material
```

<a id="sym-673132"></a>

## ToolSetupUtil::GetDefaultWorkingMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 64 · function

```
UMaterialInterface * ToolSetupUtil::GetDefaultWorkingMaterial(UInteractiveToolManager * ToolManager)
```

AST · строки 64–72

```
66 Объявляет — UMaterialInterface* Material = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/InProgressMaterial"));
67 Если (Material == nullptr && ToolManager != nullptr)
69   Возвращает ToolManager->GetContextQueriesAPI()->GetStandardMaterial(EStandardToolContextMaterials::VertexColorMaterial)
71 Возвращает Material
```

<a id="sym-673133"></a>

## ToolSetupUtil::GetDefaultWorkingMaterialInstance

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 75 · function

```
UMaterialInstanceDynamic * ToolSetupUtil::GetDefaultWorkingMaterialInstance(UInteractiveToolManager * ToolManager)
```

AST · строки 75–83

```
77 Объявляет — UMaterialInstanceDynamic* ResultMaterial = nullptr;
78 Если (UMaterialInterface* Material = GetDefaultWorkingMaterial(ToolManager))
80   Записывает в ResultMaterial значение UMaterialInstanceDynamic::Create(Material, ToolManager)
82 Возвращает ResultMaterial
```

<a id="sym-673134"></a>

## ToolSetupUtil::GetDefaultErrorMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 86 · function

```
UMaterialInstanceDynamic * ToolSetupUtil::GetDefaultErrorMaterial(UInteractiveToolManager * ToolManager)
```

AST · строки 86–101

```
88 Объявляет — UMaterialInstanceDynamic* ResultMaterial = nullptr;
89 Если (UMaterialInterface* Material = GetDefaultWorkingMaterial(ToolManager))
91   Объявляет — static constexpr FLinearColor ErrorBrightColor(0.8f, 0.01552f, 0.01552f);
92   Объявляет — static constexpr FLinearColor ErrorDarkColor(0.3386144f, 0.0141136f, 0.0141136f);
93   Объявляет — static constexpr float ErrorTimeFactor = 2.0f;
95   Записывает в ResultMaterial значение UMaterialInstanceDynamic::Create(Material, ToolManager)
96   Вызывает ResultMaterial->SetVectorParameterValue(TEXT("BrightColor"), ErrorBrightColor)
97   Вызывает ResultMaterial->SetVectorParameterValue(TEXT("DarkColor"), ErrorDarkColor)
98   Вызывает ResultMaterial->SetScalarParameterValue(TEXT("TimeFactor"), ErrorTimeFactor)
100 Возвращает ResultMaterial
```

<a id="sym-673135"></a>

## ToolSetupUtil::GetUVCheckerboardMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 104 · function

```
UMaterialInstanceDynamic * ToolSetupUtil::GetUVCheckerboardMaterial(double CheckerDensity)
```

AST · строки 104–117

```
106 Объявляет — UMaterial* CheckerMaterialBase = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/CheckerMaterial"));
107 Если (CheckerMaterialBase != nullptr)
109   Объявляет — UMaterialInstanceDynamic* CheckerMaterial = UMaterialInstanceDynamic::Create(CheckerMaterialBase, NULL);
110   Если (CheckerMaterial != nullptr)
112     Вызывает CheckerMaterial->SetScalarParameterValue("Density", CheckerDensity)
113     Возвращает CheckerMaterial
116 Возвращает UMaterialInstanceDynamic::Create(GetDefaultMaterial(), NULL)
```

<a id="sym-673136"></a>

## ToolSetupUtil::GetDefaultBrushVolumeMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 121 · function

```
UMaterialInstanceDynamic * ToolSetupUtil::GetDefaultBrushVolumeMaterial(UInteractiveToolManager * ToolManager)
```

AST · строки 121–130

```
123 Объявляет — UMaterial* Material = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/BrushIndicatorMaterial"));
124 Если (Material != nullptr)
126   Объявляет — UMaterialInstanceDynamic* MatInstance = UMaterialInstanceDynamic::Create(Material, ToolManager);
127   Возвращает MatInstance
129 Возвращает nullptr
```

<a id="sym-673137"></a>

## ToolSetupUtil::GetDefaultBrushAlphaMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 132 · function

```
UMaterialInstanceDynamic * ToolSetupUtil::GetDefaultBrushAlphaMaterial(UInteractiveToolManager * ToolManager)
```

AST · строки 132–141

```
134 Объявляет — UMaterial* Material = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/BrushAlphaIndicatorMaterial"));
135 Если (Material != nullptr)
137   Объявляет — UMaterialInstanceDynamic* MatInstance = UMaterialInstanceDynamic::Create(Material, ToolManager);
138   Возвращает MatInstance
140 Возвращает nullptr
```

<a id="sym-673138"></a>

## ToolSetupUtil::GetDefaultSculptMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 144 · function

```
UMaterialInterface * ToolSetupUtil::GetDefaultSculptMaterial(UInteractiveToolManager * ToolManager)
```

AST · строки 144–152

```
146 Объявляет — UMaterialInterface* Material = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/SculptMaterial"));
147 Если (Material == nullptr && ToolManager != nullptr)
149   Возвращает ToolManager->GetContextQueriesAPI()->GetStandardMaterial(EStandardToolContextMaterials::VertexColorMaterial)
151 Возвращает Material
```

<a id="sym-673139"></a>

## ToolSetupUtil::GetTransparentSculptMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 156 · function

```
UMaterialInstanceDynamic * ToolSetupUtil::GetTransparentSculptMaterial(UInteractiveToolManager * ToolManager,const FLinearColor & Color,double Opacity,bool bTwoSided)
```

AST · строки 156–171

```
160 Объявляет — UMaterial* Material = bTwoSided ? LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/SculptMaterial_TransparentTwoSided")) : LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/SculptMaterial_Transparent"));
163 Если (Material != nullptr)
165   Объявляет — UMaterialInstanceDynamic* MatInstance = UMaterialInstanceDynamic::Create(Material, ToolManager);
166   Вызывает MatInstance->SetVectorParameterValue(TEXT("Color"), Color)
167   Вызывает MatInstance->SetScalarParameterValue(TEXT("Opacity"), Opacity)
168   Возвращает MatInstance
170 Возвращает nullptr
```

<a id="sym-673140"></a>

## ToolSetupUtil::GetImageBasedSculptMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 175 · function

```
UMaterialInterface * ToolSetupUtil::GetImageBasedSculptMaterial(UInteractiveToolManager * ToolManager,ImageMaterialType Type)
```

AST · строки 175–197

```
177 Объявляет — UMaterialInterface* Material = nullptr;
178 Если (Type == ImageMaterialType::DefaultBasic)
180   Записывает в Material значение LoadObject<UMaterialInstance>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/SculptMaterial_Basic"))
182 Иначе
182   Если (Type == ImageMaterialType::DefaultSoft)
184     Записывает в Material значение LoadObject<UMaterialInstance>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/SculptMaterial_Soft"))
186   Иначе
186     Если (Type == ImageMaterialType::TangentNormalFromView)
188       Записывает в Material значение LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/SculptMaterial_TangentNormalFromView"))
191 Если (Material == nullptr && ToolManager != nullptr)
193   Записывает в Material значение GetDefaultSculptMaterial(ToolManager)
196 Возвращает Material
```

<a id="sym-673141"></a>

## ToolSetupUtil::GetCustomImageBasedSculptMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 201 · function

```
UMaterialInstanceDynamic * ToolSetupUtil::GetCustomImageBasedSculptMaterial(UInteractiveToolManager * ToolManager,UTexture * SetImage)
```

AST · строки 201–214

```
203 Объявляет — UMaterial* Material = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/ImageBasedMaterial_Master"));
204 Если (Material != nullptr)
206   Объявляет — UMaterialInstanceDynamic* MatInstance = UMaterialInstanceDynamic::Create(Material, ToolManager);
207   Если (SetImage != nullptr)
209     Вызывает MatInstance->SetTextureParameterValue(TEXT("ImageTexture"), SetImage)
211   Возвращает MatInstance
213 Возвращает nullptr
```

<a id="sym-673142"></a>

## ToolSetupUtil::GetSelectionMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 218 · function

```
UMaterialInterface * ToolSetupUtil::GetSelectionMaterial(UInteractiveToolManager * ToolManager)
```

AST · строки 218–226

```
220 Объявляет — UMaterialInterface* Material = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/SelectionMaterial"));
221 Если (Material == nullptr && ToolManager != nullptr)
223   Возвращает ToolManager->GetContextQueriesAPI()->GetStandardMaterial(EStandardToolContextMaterials::VertexColorMaterial)
225 Возвращает Material
```

<a id="sym-673143"></a>

## ToolSetupUtil::GetSelectionMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 229 · function

```
UMaterialInterface * ToolSetupUtil::GetSelectionMaterial(const FLinearColor & UseColor,UInteractiveToolManager * ToolManager,float DepthBias)
```

AST · строки 229–247

```
231 Объявляет — UMaterialInterface* Material = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/SelectionMaterial"));
232 Если (Material == nullptr && ToolManager != nullptr)
234   Возвращает ToolManager->GetContextQueriesAPI()->GetStandardMaterial(EStandardToolContextMaterials::VertexColorMaterial)
236 Если (Material != nullptr)
238   Объявляет — UMaterialInstanceDynamic* MatInstance = UMaterialInstanceDynamic::Create(Material, ToolManager);
239   Вызывает MatInstance->SetVectorParameterValue(TEXT("ConstantColor"), UseColor)
240   Если (DepthBias != 0)
242     Вызывает MatInstance->SetScalarParameterValue(TEXT("DepthBias"), DepthBias)
244   Возвращает MatInstance
246 Возвращает Material
```

<a id="sym-673144"></a>

## ToolSetupUtil::GetSimpleCustomMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 250 · function

```
UMaterialInstanceDynamic * ToolSetupUtil::GetSimpleCustomMaterial(UInteractiveToolManager * ToolManager,const FLinearColor & Color,float Opacity)
```

AST · строки 250–261

```
252 Объявляет — UMaterialInterface* Material = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/SimpleBaseMaterial_Transparent"));
253 Если (Material != nullptr)
255   Объявляет — UMaterialInstanceDynamic* MatInstance = UMaterialInstanceDynamic::Create(Material, ToolManager);
256   Вызывает MatInstance->SetVectorParameterValue(TEXT("Color"), Color)
257   Вызывает MatInstance->SetScalarParameterValue(TEXT("Opacity"), Opacity)
258   Возвращает MatInstance
260 Возвращает nullptr
```

<a id="sym-673145"></a>

## ToolSetupUtil::GetSimpleCustomMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 263 · function

```
UMaterialInstanceDynamic * ToolSetupUtil::GetSimpleCustomMaterial(UInteractiveToolManager * ToolManager,const FLinearColor & Color)
```

AST · строки 263–273

```
265 Объявляет — UMaterialInterface* Material = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/SimpleBaseMaterial"));
266 Если (Material != nullptr)
268   Объявляет — UMaterialInstanceDynamic* MatInstance = UMaterialInstanceDynamic::Create(Material, ToolManager);
269   Вызывает MatInstance->SetVectorParameterValue(TEXT("Color"), Color)
270   Возвращает MatInstance
272 Возвращает nullptr
```

<a id="sym-673146"></a>

## ToolSetupUtil::GetCustomTwoSidedDepthOffsetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 275 · function

```
UMaterialInstanceDynamic * ToolSetupUtil::GetCustomTwoSidedDepthOffsetMaterial(UInteractiveToolManager * ToolManager,const FLinearColor & Color,float DepthBias,float Opacity)
```

AST · строки 275–287

```
277 Объявляет — UMaterialInterface* Material = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/SimpleTwoSidedOffsetMaterial_Transparent"));
278 Если (Material != nullptr)
280   Объявляет — UMaterialInstanceDynamic* MatInstance = UMaterialInstanceDynamic::Create(Material, ToolManager);
281   Вызывает MatInstance->SetVectorParameterValue(TEXT("Color"), Color)
282   Вызывает MatInstance->SetScalarParameterValue(TEXT("DepthBias"), DepthBias)
283   Вызывает MatInstance->SetScalarParameterValue(TEXT("Opacity"), Opacity)
284   Возвращает MatInstance
286 Возвращает nullptr
```

<a id="sym-673147"></a>

## ToolSetupUtil::GetCustomTwoSidedDepthOffsetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 289 · function

```
UMaterialInstanceDynamic * ToolSetupUtil::GetCustomTwoSidedDepthOffsetMaterial(UInteractiveToolManager * ToolManager,const FLinearColor & Color,float DepthBias)
```

AST · строки 289–300

```
291 Объявляет — UMaterialInterface* Material = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/SimpleTwoSidedOffsetMaterial"));
292 Если (Material != nullptr)
294   Объявляет — UMaterialInstanceDynamic* MatInstance = UMaterialInstanceDynamic::Create(Material, ToolManager);
295   Вызывает MatInstance->SetVectorParameterValue(TEXT("Color"), Color)
296   Вызывает MatInstance->SetScalarParameterValue(TEXT("DepthBias"), DepthBias)
297   Возвращает MatInstance
299 Возвращает nullptr
```

<a id="sym-673148"></a>

## ToolSetupUtil::GetCustomDepthOffsetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 302 · function

```
UMaterialInstanceDynamic * ToolSetupUtil::GetCustomDepthOffsetMaterial(UInteractiveToolManager * ToolManager,const FLinearColor & Color,float DepthBias,float Opacity)
```

AST · строки 302–314

```
304 Объявляет — UMaterialInterface* Material = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/SimpleOffsetMaterial_Transparent"));
305 Если (Material != nullptr)
307   Объявляет — UMaterialInstanceDynamic* MatInstance = UMaterialInstanceDynamic::Create(Material, ToolManager);
308   Вызывает MatInstance->SetVectorParameterValue(TEXT("Color"), Color)
309   Вызывает MatInstance->SetScalarParameterValue(TEXT("DepthBias"), DepthBias)
310   Вызывает MatInstance->SetScalarParameterValue(TEXT("Opacity"), Opacity)
311   Возвращает MatInstance
313 Возвращает nullptr
```

<a id="sym-673149"></a>

## ToolSetupUtil::GetCustomDepthOffsetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 316 · function

```
UMaterialInstanceDynamic * ToolSetupUtil::GetCustomDepthOffsetMaterial(UInteractiveToolManager * ToolManager,const FLinearColor & Color,float DepthBias)
```

AST · строки 316–327

```
318 Объявляет — UMaterialInterface* Material = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/SimpleOffsetMaterial"));
319 Если (Material != nullptr)
321   Объявляет — UMaterialInstanceDynamic* MatInstance = UMaterialInstanceDynamic::Create(Material, ToolManager);
322   Вызывает MatInstance->SetVectorParameterValue(TEXT("Color"), Color)
323   Вызывает MatInstance->SetScalarParameterValue(TEXT("DepthBias"), DepthBias)
324   Возвращает MatInstance
326 Возвращает nullptr
```

<a id="sym-673150"></a>

## ToolSetupUtil::GetDefaultEditVolumeMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 329 · function

```
UMaterialInterface * ToolSetupUtil::GetDefaultEditVolumeMaterial()
```

AST · строки 329–332

```
331 Возвращает LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/VolumeEditMaterial"))
```

<a id="sym-673151"></a>

## ToolSetupUtil::GetDefaultPointComponentMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 335 · function

```
UMaterialInterface * ToolSetupUtil::GetDefaultPointComponentMaterial(UInteractiveToolManager * ToolManager,bool bDepthTested)
```

AST · строки 335–345

```
337 Объявляет — UMaterialInterface* Material = (bDepthTested) ? LoadObject<UMaterial>(nullptr, TEXT("/Engine/EngineMaterials/PointSetComponentMaterial")) : LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/PointSetOverlaidComponentMaterial"));
340 Если (Material == nullptr && ToolManager != nullptr)
342   Возвращает ToolManager->GetContextQueriesAPI()->GetStandardMaterial(EStandardToolContextMaterials::VertexColorMaterial)
344 Возвращает Material
```

<a id="sym-673152"></a>

## ToolSetupUtil::GetRoundPointComponentMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 347 · function

```
UMaterialInterface * ToolSetupUtil::GetRoundPointComponentMaterial(UInteractiveToolManager * ToolManager,bool bDepthTested)
```

AST · строки 347–357

```
349 Объявляет — UMaterialInterface* Material = (bDepthTested) ? LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/PointSetComponentMaterial_Round")) : LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/PointSetOverlaidComponentMaterial_Round"));
352 Если (Material == nullptr && ToolManager != nullptr)
354   Возвращает ToolManager->GetContextQueriesAPI()->GetStandardMaterial(EStandardToolContextMaterials::VertexColorMaterial)
356 Возвращает Material
```

<a id="sym-673153"></a>

## ToolSetupUtil::GetDefaultLineComponentMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 359 · function

```
UMaterialInterface * ToolSetupUtil::GetDefaultLineComponentMaterial(UInteractiveToolManager * ToolManager,bool bDepthTested)
```

AST · строки 359–370

```
361 Объявляет — UMaterialInterface* Material = (bDepthTested) ? LoadObject<UMaterial>(nullptr, TEXT("/Engine/EngineMaterials/LineSetComponentMaterial")) : LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/LineSetOverlaidComponentMaterial"));
364 Если (Material == nullptr && ToolManager != nullptr)
367   Возвращает ToolManager->GetContextQueriesAPI()->GetStandardMaterial(EStandardToolContextMaterials::VertexColorMaterial)
369 Возвращает Material
```

<a id="sym-673154"></a>

## ToolSetupUtil::GetContrastAdjustmentCurve

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 372 · function

```
UCurveFloat * ToolSetupUtil::GetContrastAdjustmentCurve(UInteractiveToolManager * ToolManager)
```

AST · строки 372–383

```
376 Объявляет — UCurveFloat* Curve = LoadObject<UCurveFloat>(nullptr, TEXT("/MeshModelingToolsetExp/Curves/ContrastAdjustmentCurve"));
380 Объявляет — UCurveFloat* CurveCopy = DuplicateObject<UCurveFloat>(Curve, GetTransientPackage());
382 Возвращает CurveCopy
```

<a id="sym-673155"></a>

## ToolSetupUtil::ApplyRenderingConfigurationToPreview

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 388 · function

```
void ToolSetupUtil::ApplyRenderingConfigurationToPreview(UBaseDynamicMeshComponent * Component,UToolTarget * SourceTarget)
```

AST · строки 388–398

```
390 Объявляет — UModelingComponentsSettings* Settings = GetMutableDefault<UModelingComponentsSettings>();
391 Объявляет — bool bEnableRaytracingSupport = (Settings != nullptr) ? Settings->bEnableRayTracingWhileEditing : false;
394 Если (bEnableRaytracingSupport)
396   Вызывает Component->SetEnableRaytracing(bEnableRaytracingSupport)
```

<a id="sym-673156"></a>

## ToolSetupUtil::ApplyRenderingConfigurationToPreview

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 400 · function

```
void ToolSetupUtil::ApplyRenderingConfigurationToPreview(UPreviewMesh * PreviewMesh,UToolTarget * SourceTarget)
```

AST · строки 400–408

```
402 Объявляет — UBaseDynamicMeshComponent* Component = Cast<UBaseDynamicMeshComponent>(PreviewMesh->GetRootComponent());
403 Если (!Component)
405   Завершает вызов без значения
407 Вызывает ApplyRenderingConfigurationToPreview(Component, SourceTarget)
```

<a id="sym-673157"></a>

## ToolSetupUtil::GetDefaultWorldReferenceFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ToolSetupUtil.cpp, строка 410 · function

```
UE::Geometry::FFrame3d ToolSetupUtil::GetDefaultWorldReferenceFrame(UInteractiveToolManager * ToolManager,UE::Geometry::FQuaterniond DefaultOrientation,double DefaultPlacementDistance)
```

AST · строки 410–445

```
412 Объявляет — using namespace UE::Geometry;
414 Объявляет — FFrame3d Frame;
415 Объявляет — FAxisAlignedBox3d Bounds;
416 Объявляет — bool bIsElementSelection;
417 Объявляет — FToolBuilderState SceneState;
418 Вызывает ToolManager->GetContextQueriesAPI()->GetCurrentSelectionState(SceneState)
419 Если (GetCurrentSelectionWorldFrameBounds(SceneState, Frame, Bounds, bIsElementSelection))
421   Если (bIsElementSelection)
423     Возвращает Frame
425   Иначе
427     Записывает в Frame.Rotation значение DefaultOrientation
428     Возвращает Frame
431 Иначе
433   Объявляет — FViewCameraState CameraState;
434   Вызывает ToolManager->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
435   Объявляет — FHitResult WorldHitResult;
436   Объявляет — FRay Ray(CameraState.Position, CameraState.Forward(), true);
437   Объявляет — double HitParam = DefaultPlacementDistance;
438   Если (ToolSceneQueriesUtil::FindNearestVisibleObjectHit(USceneSnappingManager::Find(ToolManager), WorldHitResult, Ray))
440     Записывает в HitParam значение (double)Ray.GetParameter(WorldHitResult.ImpactPoint)
443   Возвращает FFrame3d(CameraState.Position + CameraState.Forward() * HitParam, DefaultOrientation)
```

<a id="sym-673158"></a>

## UE::TransactionUtil::FLongTransactionTracker::Open

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/TransactionUtil.cpp, строка 10 · function

```
void UE::TransactionUtil::FLongTransactionTracker::Open(FText TransactionName,UInteractiveToolManager * ToolManager)
```

AST · строки 10–20

```
12 Если (OpenCount == 0)
14   Вызывает ToolManager->BeginUndoTransaction(TransactionName)
16 Операция — OpenCount++
19 Вызывает ensureMsgf(OpenCount > 0 && OpenCount <= MaxOpen, TEXT("Opened new long transaction (%s); found unexpected current open count: %d (Expected from 1 to %d)"), *TransactionName.ToString(), OpenCount, MaxOpen)
```

<a id="sym-673159"></a>

## UE::TransactionUtil::FLongTransactionTracker::Close

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/TransactionUtil.cpp, строка 23 · function

```
void UE::TransactionUtil::FLongTransactionTracker::Close(UInteractiveToolManager * ToolManager)
```

AST · строки 23–33

```
26 Вызывает ensureMsgf(OpenCount > 0 && OpenCount <= MaxOpen, TEXT("Closing long transaction; found unexpected current open count: %d (Expected from 1 to %d)"), OpenCount, MaxOpen)
28 Операция — OpenCount--
29 Если (OpenCount == 0)
31   Вызывает ToolManager->EndUndoTransaction()
```

<a id="sym-673160"></a>

## UE::TransactionUtil::FLongTransactionTracker::CloseAll

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/TransactionUtil.cpp, строка 35 · function

```
void UE::TransactionUtil::FLongTransactionTracker::CloseAll(UInteractiveToolManager * ToolManager)
```

AST · строки 35–45

```
38 Вызывает ensureMsgf(OpenCount >= 0 && OpenCount <= MaxOpen, TEXT("Closing any/all long transactions; found unexpected current open count: %d (Expected from 0 to %d)"), OpenCount, MaxOpen)
40 Если (OpenCount > 0)
42   Вызывает ToolManager->EndUndoTransaction()
44 Записывает в OpenCount значение 0
```

<a id="sym-673161"></a>

## UMultiTransformer::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 11 · function

```
void UMultiTransformer::Setup(UInteractiveGizmoManager * GizmoManagerIn,IToolContextTransactionProvider * TransactionProviderIn)
```

AST · строки 11–38

```
13 Записывает в GizmoManager значение GizmoManagerIn
14 Записывает в TransactionProvider значение TransactionProviderIn
16 Записывает в ActiveGizmoFrame значение FFrame3d()
17 Записывает в ActiveGizmoScale значение FVector3d::One()
19 Записывает в ActiveMode значение EMultiTransformerMode::DefaultGizmo
23 Записывает в TransformProxy значение NewObject<UTransformProxy>(this)
24 Вызывает TransformProxy->SetTransform(ActiveGizmoFrame.ToFTransform())
25 Вызывает UpdateShowGizmoState(true)
28 Вызывает TransformProxy->OnTransformChanged.AddUObject(this, &UMultiTransformer::OnProxyTransformChanged)
29 Вызывает TransformProxy->OnBeginTransformEdit.AddUObject(this, &UMultiTransformer::OnBeginProxyTransformEdit)
30 Вызывает TransformProxy->OnEndTransformEdit.AddUObject(this, &UMultiTransformer::OnEndProxyTransformEdit)
31 Вызывает TransformProxy->OnPivotChanged.AddWeakLambda(this, [this](UTransformProxy* Proxy, FTransform Transform) { ActiveGizmoFrame = FFrame3d(Transform); ActiveGizmoScale = FVector3d(Transform.GetScale3D()); })
35 Вызывает TransformProxy->OnEndPivotEdit.AddWeakLambda(this, [this](UTransformProxy* Proxy) { OnEndPivotEdit.Broadcast(); })
```

<a id="sym-673162"></a>

## UMultiTransformer::Setup::__anon5dfd36f90102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 31 · function

```
UMultiTransformer::Setup::__anon5dfd36f90102(UTransformProxy* Proxy, FTransform Transform)
```

Лямбда AST · строки 31–34

```
31 Захват лямбды — [this]
32 Записывает в ActiveGizmoFrame значение FFrame3d(Transform)
33 Записывает в ActiveGizmoScale значение FVector3d(Transform.GetScale3D())
```

<a id="sym-673163"></a>

## UMultiTransformer::Setup::__anon5dfd36f90202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 35 · function

```
UMultiTransformer::Setup::__anon5dfd36f90202(UTransformProxy* Proxy)
```

Лямбда AST · строки 35–37

```
35 Захват лямбды — [this]
36 Вызывает OnEndPivotEdit.Broadcast()
```

<a id="sym-673164"></a>

## UMultiTransformer::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 42 · function

```
void UMultiTransformer::Shutdown()
```

Передаёт управление GizmoManager->DestroyAllGizmosByOwner с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает GizmoManager->DestroyAllGizmosByOwner(this)
```

<a id="sym-673165"></a>

## UMultiTransformer::SetOverrideGizmoCoordinateSystem

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 48 · function

```
void UMultiTransformer::SetOverrideGizmoCoordinateSystem(EToolContextCoordinateSystem CoordSystem)
```

AST · строки 48–60

```
50 Если (GizmoCoordSystem != CoordSystem || bForceGizmoCoordSystem == false)
52   Записывает в bForceGizmoCoordSystem значение true
53   Записывает в GizmoCoordSystem значение CoordSystem
54   Если (TransformGizmo != nullptr)
56     Вызывает UpdateShowGizmoState(false)
57     Вызывает UpdateShowGizmoState(true)
```

<a id="sym-673166"></a>

## UMultiTransformer::SetEnabledGizmoSubElements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 62 · function

```
void UMultiTransformer::SetEnabledGizmoSubElements(ETransformGizmoSubElements EnabledSubElements)
```

AST · строки 62–73

```
64 Если (ActiveGizmoSubElements != EnabledSubElements)
66   Записывает в ActiveGizmoSubElements значение EnabledSubElements
67   Если (TransformGizmo != nullptr)
69     Вызывает UpdateShowGizmoState(false)
70     Вызывает UpdateShowGizmoState(true)
```

<a id="sym-673167"></a>

## UMultiTransformer::SetMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 75 · function

```
void UMultiTransformer::SetMode(EMultiTransformerMode NewMode)
```

AST · строки 75–89

```
77 Если (NewMode != ActiveMode)
79   Если (NewMode == EMultiTransformerMode::DefaultGizmo)
81     Вызывает UpdateShowGizmoState(true)
83   Иначе
85     Вызывает UpdateShowGizmoState(false)
87   Записывает в ActiveMode значение NewMode
```

<a id="sym-673168"></a>

## UMultiTransformer::SetGizmoVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 92 · function

```
void UMultiTransformer::SetGizmoVisibility(bool bVisible)
```

AST · строки 92–102

```
94 Если (bShouldBeVisible != bVisible)
96   Записывает в bShouldBeVisible значение bVisible
97   Если (TransformGizmo != nullptr)
99     Вызывает TransformGizmo->SetVisibility(bVisible)
```

<a id="sym-673169"></a>

## UMultiTransformer::SetGizmoRepositionable

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 104 · function

```
void UMultiTransformer::SetGizmoRepositionable(bool bOn)
```

AST · строки 104–115

```
106 Если (bRepositionableGizmo != bOn)
108   Записывает в bRepositionableGizmo значение bOn
109   Если (TransformGizmo)
111     Вызывает UpdateShowGizmoState(false)
112     Вызывает UpdateShowGizmoState(true)
```

<a id="sym-673170"></a>

## UMultiTransformer::GetGizmoCoordinateSystem

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 117 · function

```
EToolContextCoordinateSystem UMultiTransformer::GetGizmoCoordinateSystem()
```

Выбирает возвращаемое выражение по условию TransformGizmo. При истинном условии вычисляется TransformGizmo->CurrentCoordinateSystem, при ложном — GizmoCoordSystem.

AST · строки 117–120

```
119 Возвращает TransformGizmo ? TransformGizmo->CurrentCoordinateSystem : GizmoCoordSystem
```

<a id="sym-673171"></a>

## UMultiTransformer::SetSnapToWorldGridSourceFunc

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 123 · function

```
void UMultiTransformer::SetSnapToWorldGridSourceFunc(TUniqueFunction<bool ()> EnableSnapFunc)
```

AST · строки 123–126

```
125 Записывает в EnableSnapToWorldGridFunc значение MoveTemp(EnableSnapFunc)
```

<a id="sym-673172"></a>

## UMultiTransformer::SetIsNonUniformScaleAllowedFunction

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 128 · function

```
void UMultiTransformer::SetIsNonUniformScaleAllowedFunction(TFunction<bool ()> IsNonUniformScaleAllowedIn)
```

AST · строки 128–135

```
130 Записывает в IsNonUniformScaleAllowed значение IsNonUniformScaleAllowedIn
131 Если (TransformGizmo != nullptr)
133   Вызывает TransformGizmo->SetIsNonUniformScaleAllowedFunction(IsNonUniformScaleAllowed)
```

<a id="sym-673173"></a>

## UMultiTransformer::SetDisallowNegativeScaling

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 137 · function

```
void UMultiTransformer::SetDisallowNegativeScaling(bool bDisallow)
```

AST · строки 137–144

```
139 Записывает в bDisallowNegativeScaling значение bDisallow
140 Если (TransformGizmo != nullptr)
142   Вызывает TransformGizmo->SetDisallowNegativeScaling(bDisallowNegativeScaling)
```

<a id="sym-673174"></a>

## UMultiTransformer::AddAlignmentMechanic

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 146 · function

```
void UMultiTransformer::AddAlignmentMechanic(UDragAlignmentMechanic * AlignmentMechanic)
```

AST · строки 146–153

```
148 Записывает в DragAlignmentMechanic значение AlignmentMechanic
149 Если (TransformGizmo)
151   Вызывает DragAlignmentMechanic->AddToGizmo(TransformGizmo)
```

<a id="sym-673175"></a>

## UMultiTransformer::Tick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 155 · function

```
void UMultiTransformer::Tick(float DeltaTime)
```

AST · строки 155–163

```
157 Если (TransformGizmo != nullptr)
160   Записывает в TransformGizmo->bSnapToWorldGrid значение (EnableSnapToWorldGridFunc) ? EnableSnapToWorldGridFunc() : false
```

<a id="sym-673176"></a>

## UMultiTransformer::InitializeGizmoPositionFromWorldFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 166 · function

```
void UMultiTransformer::InitializeGizmoPositionFromWorldFrame(const FFrame3d & Frame,bool bResetScale)
```

AST · строки 166–179

```
168 Записывает в ActiveGizmoFrame значение Frame
169 Если (bResetScale)
171   Записывает в ActiveGizmoScale значение FVector3d::One()
174 Если (TransformGizmo != nullptr)
177   Вызывает TransformGizmo->ReinitializeGizmoTransform(ActiveGizmoFrame.ToFTransform())
```

<a id="sym-673177"></a>

## UMultiTransformer::UpdateGizmoPositionFromWorldFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 183 · function

```
void UMultiTransformer::UpdateGizmoPositionFromWorldFrame(const FFrame3d & Frame,bool bResetScale)
```

AST · строки 183–196

```
185 Записывает в ActiveGizmoFrame значение Frame
186 Если (bResetScale)
188   Записывает в ActiveGizmoScale значение FVector3d::One()
191 Если (TransformGizmo != nullptr)
194   Вызывает TransformGizmo->SetNewGizmoTransform(ActiveGizmoFrame.ToFTransform())
```

<a id="sym-673178"></a>

## UMultiTransformer::ResetScale

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 199 · function

```
void UMultiTransformer::ResetScale()
```

AST · строки 199–206

```
201 Записывает в ActiveGizmoScale значение FVector3d::One()
202 Если (TransformGizmo != nullptr)
204   Вызывает TransformGizmo->SetNewChildScale(FVector::OneVector)
```

<a id="sym-673179"></a>

## UMultiTransformer::OnProxyTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 209 · function

```
void UMultiTransformer::OnProxyTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

AST · строки 209–214

```
211 Записывает в ActiveGizmoFrame значение FFrame3d(Transform)
212 Записывает в ActiveGizmoScale значение FVector3d(Transform.GetScale3D())
213 Вызывает OnTransformUpdated.Broadcast()
```

<a id="sym-673180"></a>

## UMultiTransformer::OnBeginProxyTransformEdit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 217 · function

```
void UMultiTransformer::OnBeginProxyTransformEdit(UTransformProxy * Proxy)
```

AST · строки 217–221

```
219 Записывает в bInGizmoEdit значение true
220 Вызывает OnTransformStarted.Broadcast()
```

<a id="sym-673181"></a>

## UMultiTransformer::OnEndProxyTransformEdit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 223 · function

```
void UMultiTransformer::OnEndProxyTransformEdit(UTransformProxy * Proxy)
```

AST · строки 223–227

```
225 Записывает в bInGizmoEdit значение false
226 Вызывает OnTransformCompleted.Broadcast()
```

<a id="sym-673182"></a>

## UMultiTransformer::UpdateShowGizmoState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/MultiTransformer.cpp, строка 231 · function

```
void UMultiTransformer::UpdateShowGizmoState(bool bNewVisibility)
```

AST · строки 231–261

```
233 Если (bNewVisibility == false)
235   Вызывает GizmoManager->DestroyAllGizmosByOwner(this)
236   Записывает в TransformGizmo значение nullptr
238 Иначе
240   Вызывает check(TransformGizmo == nullptr)
241   Записывает в TransformGizmo значение bRepositionableGizmo ? UE::TransformGizmoUtil::CreateCustomRepositionableTransformGizmo(GizmoManager, ActiveGizmoSubElements, this) : UE::TransformGizmoUtil::CreateCustomTransformGizmo(GizmoManager, ActiveGizmoSubElements, this)
243   Если (bForceGizmoCoordSystem)
245     Записывает в TransformGizmo->bUseContextCoordinateSystem значение false
246     Записывает в TransformGizmo->CurrentCoordinateSystem значение GizmoCoordSystem
248   Если (IsNonUniformScaleAllowed)
250     Вызывает TransformGizmo->SetIsNonUniformScaleAllowedFunction(IsNonUniformScaleAllowed)
252   Вызывает TransformGizmo->SetDisallowNegativeScaling(bDisallowNegativeScaling)
253   Если (DragAlignmentMechanic)
255     Вызывает DragAlignmentMechanic->AddToGizmo(TransformGizmo)
257   Вызывает TransformGizmo->SetActiveTarget(TransformProxy, TransactionProvider)
258   Вызывает TransformGizmo->ReinitializeGizmoTransform(ActiveGizmoFrame.ToFTransform())
259   Вызывает TransformGizmo->SetVisibility(bShouldBeVisible)
```

<a id="sym-673183"></a>

## FQuickAxisRotator::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisRotator.cpp, строка 16 · function

```
void FQuickAxisRotator::Initialize()
```

AST · строки 16–36

```
18 Записывает в MoveAxisSolver.SnapMetricTolerance значение ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD()
19 Записывает в MoveAxisSolver.SnapMetricFunc значение [this](const FVector3d& Position1, const FVector3d& Position2) { return ToolSceneQueriesUtil::CalculateNormalizedViewVisualAngleD(this->CameraState, Position1, Position2); }
24 Вызывает QuickAxisRenderer.SetLineParameters(FLinearColor(240, 240, 16), 6)
25 Вызывает QuickAxisRenderer.SetPointParameters(FLinearColor(240, 240, 240), 8)
26 Записывает в QuickAxisRenderer.bDepthTested значение false
27 Вызывает AxisColorMap.Add(RotateXSnapID, FLinearColor::Red)
28 Вызывает AxisColorMap.Add(RotateYSnapID, FLinearColor::Green)
29 Вызывает AxisColorMap.Add(RotateZSnapID, FLinearColor::Blue)
31 Вызывает QuickAxisPreviewRenderer.SetLineParameters(FLinearColor(240, 240, 16), 1)
32 Вызывает QuickAxisPreviewRenderer.SetPointParameters(FLinearColor(240, 240, 240), 1)
33 Записывает в QuickAxisPreviewRenderer.bDepthTested значение false
35 Записывает в AxisFrameWorld значение FFrame3d()
```

<a id="sym-673184"></a>

## FQuickAxisRotator::Initialize::__anon8cdd35980102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisRotator.cpp, строка 20 · function

```
FQuickAxisRotator::Initialize::__anon8cdd35980102(const FVector3d& Position1, const FVector3d& Position2)
```

Лямбда AST · строки 20–22

```
19 Захват лямбды — [this]
21 Возвращает ToolSceneQueriesUtil::CalculateNormalizedViewVisualAngleD(this->CameraState, Position1, Position2)
```

<a id="sym-673185"></a>

## FQuickAxisRotator::SetActiveFrameFromWorldAxes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisRotator.cpp, строка 40 · function

```
void FQuickAxisRotator::SetActiveFrameFromWorldAxes(const FVector3d & Origin)
```

AST · строки 40–44

```
42 Записывает в AxisFrameWorld значение FFrame3d(Origin)
43 Вызывает UpdateSnapAxes()
```

<a id="sym-673186"></a>

## FQuickAxisRotator::SetActiveWorldFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisRotator.cpp, строка 47 · function

```
void FQuickAxisRotator::SetActiveWorldFrame(const FFrame3d & Frame)
```

AST · строки 47–51

```
49 Записывает в AxisFrameWorld значение Frame
50 Вызывает UpdateSnapAxes()
```

<a id="sym-673187"></a>

## FQuickAxisRotator::SetActiveFrameFromWorldNormal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisRotator.cpp, строка 54 · function

```
void FQuickAxisRotator::SetActiveFrameFromWorldNormal(const FVector3d & Origin,const FVector3d & Normal,bool bAlignToWorldAxes)
```

AST · строки 54–74

```
56 Записывает в AxisFrameWorld значение FFrame3d(Origin)
57 Вызывает AxisFrameWorld.AlignAxis(2, Normal)
59 Если (bAlignToWorldAxes)
61   Объявляет — double XDot = FMathd::Abs(AxisFrameWorld.X().Dot(FVector3d::UnitX()));
62   Объявляет — double YDot = FMathd::Abs(AxisFrameWorld.Y().Dot(FVector3d::UnitY()));
63   Если (XDot > YDot)
65     Вызывает AxisFrameWorld.ConstrainedAlignAxis(0, FVector3d::UnitX(), Normal)
67   Иначе
69     Вызывает AxisFrameWorld.ConstrainedAlignAxis(1, FVector3d::UnitY(), Normal)
73 Вызывает UpdateSnapAxes()
```

<a id="sym-673188"></a>

## FQuickAxisRotator::UpdateActiveFrameOrigin

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisRotator.cpp, строка 77 · function

```
void FQuickAxisRotator::UpdateActiveFrameOrigin(const FVector3d & NewOrigin)
```

AST · строки 77–81

```
79 Записывает в AxisFrameWorld.Origin значение NewOrigin
80 Вызывает UpdateSnapAxes()
```

<a id="sym-673189"></a>

## FQuickAxisRotator::UpdateSnapAxes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisRotator.cpp, строка 85 · function

```
void FQuickAxisRotator::UpdateSnapAxes()
```

AST · строки 85–102

```
87 Вызывает MoveAxisSolver.Reset()
89 Объявляет — constexpr double UseRadius = 50.0;
91 Объявляет — const FFrame3d RotXFrame(AxisFrameWorld.Origin, AxisFrameWorld.GetAxis(0));
92 Вызывает MoveAxisSolver.AddCircleTarget(FCircle3d(RotXFrame, UseRadius), RotateXSnapID, 100)
94 Объявляет — const FFrame3d RotYFrame(AxisFrameWorld.Origin, AxisFrameWorld.GetAxis(1));
95 Вызывает MoveAxisSolver.AddCircleTarget(FCircle3d(RotYFrame, UseRadius), RotateYSnapID, 100)
97 Объявляет — const FFrame3d RotZFrame(AxisFrameWorld.Origin, AxisFrameWorld.GetAxis(2));
98 Вызывает MoveAxisSolver.AddCircleTarget(FCircle3d(RotZFrame, UseRadius), RotateZSnapID, 100)
100 Вызывает MoveAxisSolver.AddPointTarget(AxisFrameWorld.Origin, RotateOriginSnapID, FRaySpatialSnapSolver::FCustomMetric::Replace(0.5*ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD()), 50)
```

<a id="sym-673190"></a>

## FQuickAxisRotator::SetAxisLock

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisRotator.cpp, строка 105 · function

```
void FQuickAxisRotator::SetAxisLock()
```

AST · строки 105–122

```
107 Вызывает check(HaveActiveSnapRotation())
108 Объявляет — int ActiveSnapTargetID = MoveAxisSolver.GetActiveSnapTargetID();
109 Записывает в IgnoredAxes значение FIndex3i(RotateXSnapID, RotateYSnapID, RotateZSnapID)
110 Цикл — for ( int j = 0; j < 3; ++j )
112   Если (IgnoredAxes[j] != ActiveSnapTargetID)
114     Вызывает MoveAxisSolver.AddIgnoreTarget(IgnoredAxes[j])
116   Иначе
118     Записывает в IgnoredAxes[j] значение -1
121 Записывает в bHaveLockedToAxis значение true
```

<a id="sym-673191"></a>

## FQuickAxisRotator::ClearAxisLock

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisRotator.cpp, строка 124 · function

```
void FQuickAxisRotator::ClearAxisLock()
```

AST · строки 124–132

```
126 Цикл — for (int j = 0; j < 3; ++j)
128   Вызывает MoveAxisSolver.RemoveIgnoreTarget(IgnoredAxes[j])
129   Записывает в IgnoredAxes[j] значение -1
131 Записывает в bHaveLockedToAxis значение false
```

<a id="sym-673192"></a>

## FQuickAxisRotator::UpdateSnap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisRotator.cpp, строка 135 · function

```
bool FQuickAxisRotator::UpdateSnap(const FRay3d & Ray,FVector3d & SnapPointOut)
```

AST · строки 135–144

```
137 Вызывает MoveAxisSolver.UpdateSnappedPoint(Ray)
138 Если (MoveAxisSolver.HaveActiveSnap())
140   Записывает в SnapPointOut значение MoveAxisSolver.GetActiveSnapToPoint()
141   Возвращает true
143 Возвращает false
```

<a id="sym-673193"></a>

## FQuickAxisRotator::HaveActiveSnap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisRotator.cpp, строка 146 · function

```
bool FQuickAxisRotator::HaveActiveSnap() const
```

Возвращает результат MoveAxisSolver.HaveActiveSnap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает MoveAxisSolver.HaveActiveSnap()
```

<a id="sym-673194"></a>

## FQuickAxisRotator::HaveActiveSnapRotation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisRotator.cpp, строка 152 · function

```
bool FQuickAxisRotator::HaveActiveSnapRotation() const
```

AST · строки 152–157

```
154 Объявляет — int ActiveSnapTargetID = MoveAxisSolver.GetActiveSnapTargetID();
155 Возвращает MoveAxisSolver.HaveActiveSnap() && (ActiveSnapTargetID == RotateXSnapID || ActiveSnapTargetID == RotateYSnapID || ActiveSnapTargetID == RotateZSnapID)
```

<a id="sym-673195"></a>

## FQuickAxisRotator::GetActiveRotationFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisRotator.cpp, строка 160 · function

```
FFrame3d FQuickAxisRotator::GetActiveRotationFrame() const
```

AST · строки 160–169

```
162 Если (HaveActiveSnapRotation() == false)
164   Возвращает FFrame3d(AxisFrameWorld.Origin)
167 Объявляет — int UseAxisIndex = (MoveAxisSolver.GetActiveSnapTargetID() - FRaySpatialSnapSolver::BaseExternalLineID - 1);
168 Возвращает FFrame3d(AxisFrameWorld.Origin, AxisFrameWorld.GetAxis(UseAxisIndex))
```

<a id="sym-673196"></a>

## FQuickAxisRotator::UpdateCameraState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisRotator.cpp, строка 172 · function

```
void FQuickAxisRotator::UpdateCameraState(const FViewCameraState & CameraStateIn)
```

Выполняет присваивание this->CameraState из CameraStateIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–175

```
174 Записывает в this->CameraState значение CameraStateIn
```

<a id="sym-673197"></a>

## FQuickAxisRotator::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisRotator.cpp, строка 178 · function

```
void FQuickAxisRotator::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 178–185

```
180 Объявляет — double CurViewSizeFactor = ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD(CameraState, AxisFrameWorld.Origin, 1.0);
182 Вызывает QuickAxisRenderer.BeginFrame(RenderAPI)
183 Вызывает MoveAxisSolver.Draw(&QuickAxisRenderer, 3*CurViewSizeFactor, &AxisColorMap)
184 Вызывает QuickAxisRenderer.EndFrame()
```

<a id="sym-673198"></a>

## FQuickAxisRotator::PreviewRender

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisRotator.cpp, строка 188 · function

```
void FQuickAxisRotator::PreviewRender(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 188–195

```
190 Объявляет — double CurViewSizeFactor = ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD(CameraState, AxisFrameWorld.Origin, 1.0);
192 Вызывает QuickAxisPreviewRenderer.BeginFrame(RenderAPI)
193 Вызывает MoveAxisSolver.Draw(&QuickAxisPreviewRenderer, 2 * CurViewSizeFactor)
194 Вызывает QuickAxisPreviewRenderer.EndFrame()
```

<a id="sym-673199"></a>

## FQuickAxisRotator::Reset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisRotator.cpp, строка 197 · function

```
void FQuickAxisRotator::Reset()
```

AST · строки 197–201

```
199 Вызывает MoveAxisSolver.Reset()
200 Вызывает ClearAxisLock()
```

<a id="sym-673200"></a>

## FQuickAxisTranslater::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisTranslater.cpp, строка 16 · function

```
void FQuickAxisTranslater::Initialize()
```

AST · строки 16–36

```
18 Записывает в MoveAxisSolver.SnapMetricTolerance значение 9999
19 Записывает в MoveAxisSolver.SnapMetricFunc значение [this](const FVector3d& Position1, const FVector3d& Position2) { return ToolSceneQueriesUtil::CalculateNormalizedViewVisualAngleD(this->CameraState, Position1, Position2); }
24 Вызывает QuickAxisRenderer.SetLineParameters(FLinearColor(240, 240, 16), 6)
25 Вызывает QuickAxisRenderer.SetPointParameters(FLinearColor(240, 240, 240), 8)
26 Записывает в QuickAxisRenderer.bDepthTested значение false
27 Вызывает AxisColorMap.Add(TranslateXSnapID, FLinearColor::Red)
28 Вызывает AxisColorMap.Add(TranslateYSnapID, FLinearColor::Green)
29 Вызывает AxisColorMap.Add(TranslateZSnapID, FLinearColor::Blue)
31 Вызывает QuickAxisPreviewRenderer.SetLineParameters(FLinearColor(240, 240, 16), 1)
32 Вызывает QuickAxisPreviewRenderer.SetPointParameters(FLinearColor(240, 240, 240), 1)
33 Записывает в QuickAxisPreviewRenderer.bDepthTested значение false
35 Записывает в AxisFrameWorld значение FFrame3d()
```

<a id="sym-673201"></a>

## FQuickAxisTranslater::Initialize::__anone09cdf6d0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisTranslater.cpp, строка 20 · function

```
FQuickAxisTranslater::Initialize::__anone09cdf6d0102(const FVector3d& Position1, const FVector3d& Position2)
```

Лямбда AST · строки 20–22

```
19 Захват лямбды — [this]
21 Возвращает ToolSceneQueriesUtil::CalculateNormalizedViewVisualAngleD(this->CameraState, Position1, Position2)
```

<a id="sym-673202"></a>

## FQuickAxisTranslater::SetActiveFrameFromWorldAxes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisTranslater.cpp, строка 40 · function

```
void FQuickAxisTranslater::SetActiveFrameFromWorldAxes(const FVector3d & Origin)
```

AST · строки 40–44

```
42 Записывает в AxisFrameWorld значение FFrame3d(Origin)
43 Вызывает UpdateSnapAxes()
```

<a id="sym-673203"></a>

## FQuickAxisTranslater::SetActiveWorldFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisTranslater.cpp, строка 47 · function

```
void FQuickAxisTranslater::SetActiveWorldFrame(const FFrame3d & Frame)
```

AST · строки 47–51

```
49 Записывает в AxisFrameWorld значение Frame
50 Вызывает UpdateSnapAxes()
```

<a id="sym-673204"></a>

## FQuickAxisTranslater::SetActiveFrameFromWorldNormal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisTranslater.cpp, строка 54 · function

```
void FQuickAxisTranslater::SetActiveFrameFromWorldNormal(const FVector3d & Origin,const FVector3d & Normal,bool bAlignToWorldAxes)
```

AST · строки 54–74

```
56 Записывает в AxisFrameWorld значение FFrame3d(Origin)
57 Вызывает AxisFrameWorld.AlignAxis(2, Normal)
59 Если (bAlignToWorldAxes)
61   Объявляет — double XDot = FMathd::Abs(AxisFrameWorld.X().Dot(FVector3d::UnitX()));
62   Объявляет — double YDot = FMathd::Abs(AxisFrameWorld.Y().Dot(FVector3d::UnitY()));
63   Если (XDot > YDot)
65     Вызывает AxisFrameWorld.ConstrainedAlignAxis(0, FVector3d::UnitX(), Normal)
67   Иначе
69     Вызывает AxisFrameWorld.ConstrainedAlignAxis(1, FVector3d::UnitY(), Normal)
73 Вызывает UpdateSnapAxes()
```

<a id="sym-673205"></a>

## FQuickAxisTranslater::UpdateActiveFrameOrigin

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisTranslater.cpp, строка 77 · function

```
void FQuickAxisTranslater::UpdateActiveFrameOrigin(const FVector3d & NewOrigin)
```

AST · строки 77–81

```
79 Записывает в AxisFrameWorld.Origin значение NewOrigin
80 Вызывает UpdateSnapAxes()
```

<a id="sym-673206"></a>

## ProjectToCameraPlanePos

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisTranslater.cpp, строка 85 · function

```
bool ProjectToCameraPlanePos(const FVector3d & ScenePos,const FFrame3d & CameraPlaneFrame,const FVector3d & CameraPos,FVector2d & CamPlanePos)
```

AST · строки 85–94

```
87 Объявляет — FVector3d HitPos;
88 Если (CameraPlaneFrame.RayPlaneIntersection(CameraPos, UE::Geometry::Normalized(ScenePos - CameraPos), 2, HitPos) == false)
90   Возвращает false
92 Записывает в CamPlanePos значение CameraPlaneFrame.ToPlaneUV(HitPos, 2)
93 Возвращает true
```

<a id="sym-673207"></a>

## FQuickAxisTranslater::UpdateSnapAxes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisTranslater.cpp, строка 97 · function

```
void FQuickAxisTranslater::UpdateSnapAxes()
```

AST · строки 97–186

```
100 Объявляет — static const double ForwardDotTol = FMathd::Cos(15.0 * FMathd::DegToRad);
101 Объявляет — static const double OverlapDotTol = FMathd::Cos(15.0 * FMathd::DegToRad);
103 Вызывает MoveAxisSolver.Reset()
106 Объявляет — FVector3d CameraPosition = (FVector3d)CameraState.Position;
107 Объявляет — FVector3d Forward = (FVector3d)CameraState.Forward();
108 Объявляет — FFrame3d CameraPlaneFrame(CameraPosition + 0.1*Forward, Forward);
111 Объявляет — FVector3d AxisX = AxisFrameWorld.GetAxis(0);
112 Объявляет — FVector3d AxisY = AxisFrameWorld.GetAxis(1);
113 Объявляет — FVector3d AxisZ = AxisFrameWorld.GetAxis(2);
114 Объявляет — bool IgnoreAxis[3] = { false, false, false };
117 Объявляет — FVector3d LocalForward = UE::Geometry::Normalized(AxisFrameWorld.Origin - CameraPosition);
118 Объявляет — double DirectionDotX = AxisX.Dot(LocalForward);
119 Объявляет — double DirectionDotY = AxisY.Dot(LocalForward);
120 Объявляет — double DirectionDotZ = AxisZ.Dot(LocalForward);
123 Если (FMathd::Abs(DirectionDotX) > ForwardDotTol)
125   Записывает в IgnoreAxis[0] значение true
127 Если (FMathd::Abs(DirectionDotY) > ForwardDotTol)
129   Записывает в IgnoreAxis[1] значение true
131 Если (FMathd::Abs(DirectionDotZ) > ForwardDotTol)
133   Записывает в IgnoreAxis[2] значение true
138 Объявляет — FVector2d CamPosCenter, CamPosAxisX, CamPosAxisY, CamPosAxisZ;
139 Объявляет — bool bAllHit = ProjectToCameraPlanePos(AxisFrameWorld.Origin, CameraPlaneFrame, CameraPosition, CamPosCenter) && ProjectToCameraPlanePos(AxisFrameWorld.Origin + 10 * AxisX, CameraPlaneFrame, CameraPosition, CamPosAxisX) // 10 is arbitrary && ProjectToCameraPlanePos(AxisFrameWorld.Origin + 10 * AxisY, CameraPlaneFrame, CameraPosition, CamPosAxisY) && ProjectToCameraPlanePos(AxisFrameWorld.Origin + 10 * AxisZ, CameraPlaneFrame, CameraPosition, CamPosAxisZ);
144 Если (bAllHit == false)
146   Завершает вызов без значения
148 Объявляет — FVector2d PlaneAxisX = UE::Geometry::Normalized(CamPosAxisX - CamPosCenter);
149 Объявляет — FVector2d PlaneAxisY = UE::Geometry::Normalized(CamPosAxisY - CamPosCenter);
150 Объявляет — FVector2d PlaneAxisZ = UE::Geometry::Normalized(CamPosAxisZ - CamPosCenter);
154 Объявляет — double AngleXYDot = (IgnoreAxis[0] || IgnoreAxis[1]) ? 0.0 : FMathd::Abs(PlaneAxisX.Dot(PlaneAxisY));
155 Объявляет — double AngleXZDot = (IgnoreAxis[0] || IgnoreAxis[2]) ? 0.0 : FMathd::Abs(PlaneAxisX.Dot(PlaneAxisZ));
156 Объявляет — double AngleYZDot = (IgnoreAxis[1] || IgnoreAxis[2]) ? 0.0 : FMathd::Abs(PlaneAxisY.Dot(PlaneAxisZ));
157 Если (AngleXYDot > OverlapDotTol)
159   Объявляет — int which = (FMathd::Sign(DirectionDotX) < FMathd::Sign(DirectionDotY)) ? 0 : 1;
160   Записывает в IgnoreAxis[which] значение true
162 Если (AngleXZDot > OverlapDotTol)
164   Объявляет — int which = (FMathd::Sign(DirectionDotX) < FMathd::Sign(DirectionDotZ)) ? 0 : 2;
165   Записывает в IgnoreAxis[which] значение true
167 Если (AngleYZDot > OverlapDotTol)
169   Объявляет — int which = (FMathd::Sign(DirectionDotY) < FMathd::Sign(DirectionDotZ)) ? 1 : 2;
170   Записывает в IgnoreAxis[which] значение true
174 Объявляет — FIndex3i SnapIDs(TranslateXSnapID, TranslateYSnapID, TranslateZSnapID);
175 Цикл — for (int j = 0; j < 3; ++j)
177   Если (IgnoreAxis[j] == false)
179     Объявляет — FVector3d Direction = AxisFrameWorld.GetAxis(j);
180     Вызывает MoveAxisSolver.AddLineTarget(FLine3d(AxisFrameWorld.Origin, Direction), SnapIDs[j], 100)
184 Вызывает MoveAxisSolver.AddPointTarget(AxisFrameWorld.Origin, TranslateOriginSnapID, FRaySpatialSnapSolver::FCustomMetric::Replace(0.5*ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD()), 50)
```

<a id="sym-673208"></a>

## FQuickAxisTranslater::UpdateSnap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisTranslater.cpp, строка 192 · function

```
bool FQuickAxisTranslater::UpdateSnap(const FRay3d & Ray,FVector3d & SnapPointOut,TFunction<FVector3d (const FVector3d &)> PositionConstraintFunc)
```

AST · строки 192–216

```
195 Объявляет — bool bSetConstraintFunc = false;
196 Если (PositionConstraintFunc != nullptr)
198   Вызывает check(MoveAxisSolver.PointConstraintFunc == nullptr)
199   Записывает в MoveAxisSolver.PointConstraintFunc значение PositionConstraintFunc
200   Записывает в bSetConstraintFunc значение true
203 Вызывает MoveAxisSolver.UpdateSnappedPoint(Ray)
205 Если (bSetConstraintFunc)
207   Записывает в MoveAxisSolver.PointConstraintFunc значение nullptr
210 Если (MoveAxisSolver.HaveActiveSnap())
212   Записывает в SnapPointOut значение MoveAxisSolver.GetActiveSnapToPoint()
213   Возвращает true
215 Возвращает false
```

<a id="sym-673209"></a>

## FQuickAxisTranslater::HaveActiveSnap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisTranslater.cpp, строка 218 · function

```
bool FQuickAxisTranslater::HaveActiveSnap() const
```

Возвращает результат MoveAxisSolver.HaveActiveSnap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает MoveAxisSolver.HaveActiveSnap()
```

<a id="sym-673210"></a>

## FQuickAxisTranslater::UpdateCameraState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisTranslater.cpp, строка 225 · function

```
void FQuickAxisTranslater::UpdateCameraState(const FViewCameraState & CameraStateIn)
```

Выполняет присваивание this->CameraState из CameraStateIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 225–228

```
227 Записывает в this->CameraState значение CameraStateIn
```

<a id="sym-673211"></a>

## FQuickAxisTranslater::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisTranslater.cpp, строка 231 · function

```
void FQuickAxisTranslater::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 231–238

```
233 Объявляет — double CurViewSizeFactor = ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD(CameraState, AxisFrameWorld.Origin, 1.0);
235 Вызывает QuickAxisRenderer.BeginFrame(RenderAPI)
236 Вызывает MoveAxisSolver.Draw(&QuickAxisRenderer, 3*CurViewSizeFactor, &AxisColorMap)
237 Вызывает QuickAxisRenderer.EndFrame()
```

<a id="sym-673212"></a>

## FQuickAxisTranslater::PreviewRender

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisTranslater.cpp, строка 241 · function

```
void FQuickAxisTranslater::PreviewRender(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 241–248

```
243 Объявляет — double CurViewSizeFactor = ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD(CameraState, AxisFrameWorld.Origin, 1.0);
245 Вызывает QuickAxisPreviewRenderer.BeginFrame(RenderAPI)
246 Вызывает MoveAxisSolver.Draw(&QuickAxisPreviewRenderer, 2 * CurViewSizeFactor)
247 Вызывает QuickAxisPreviewRenderer.EndFrame()
```

<a id="sym-673213"></a>

## FQuickAxisTranslater::Reset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/QuickAxisTranslater.cpp, строка 251 · function

```
void FQuickAxisTranslater::Reset()
```

Передаёт управление MoveAxisSolver.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает MoveAxisSolver.Reset()
```

<a id="sym-673214"></a>

## FTransformGizmoDataBinder::UpdateDataValuesFromGizmo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 12 · function

```
void FTransformGizmoDataBinder::UpdateDataValuesFromGizmo()
```

AST · строки 12–77

```
14 Если (!CurrentlyTrackedGizmo.IsValid() || !ensure(CurrentlyTrackedGizmo->ActiveTarget))
16   Завершает вызов без значения
19 Объявляет — FTransform CurrentTransform = CurrentlyTrackedGizmo->ActiveTarget->GetTransform();
20 Объявляет — FVector3d CurrentTranslation;
21 Объявляет — FRotator CurrentRotation;
22 Если (bUsingDeltaMode)
24   Записывает в *BoundScale значение CurrentTransform.GetScale3D() / DeltaStartTransform.GetScale3D()
26   Если (CurrentlyTrackedGizmo->CurrentCoordinateSystem == EToolContextCoordinateSystem::Local)
29     Записывает в CurrentRotation значение FRotator(DeltaStartTransform.GetRotation().Inverse() * CurrentTransform.GetRotation())
30     Записывает в CurrentTranslation значение DeltaStartTransform.GetRotation().UnrotateVector(CurrentTransform.GetTranslation() - DeltaStartTransform.GetTranslation())
32   Иначе
35     Записывает в CurrentRotation значение FRotator(CurrentTransform.GetRotation() * DeltaStartTransform.GetRotation().Inverse())
36     Записывает в CurrentTranslation значение CurrentTransform.GetTranslation() - DeltaStartTransform.GetTranslation()
39 Иначе
41   Объявляет — TOptional<FTransform> ReferenceTransformToUse;
42   Если (CurrentlyTrackedGizmo->CurrentCoordinateSystem == EToolContextCoordinateSystem::Local && CurrentCustomLocalReferenceTransform.IsSet())
44     Записывает в ReferenceTransformToUse значение CurrentCustomLocalReferenceTransform
47   Если (ReferenceTransformToUse.IsSet())
49     Объявляет — const FTransform& ReferenceTransform = ReferenceTransformToUse.GetValue();
51     Записывает в *BoundScale значение CurrentTransform.GetScale3D() / ReferenceTransform.GetScale3D()
52     Записывает в CurrentRotation значение FRotator(ReferenceTransform.GetRotation().Inverse() * CurrentTransform.GetRotation())
53     Записывает в CurrentTranslation значение ReferenceTransform.GetRotation().UnrotateVector(CurrentTransform.GetTranslation() - ReferenceTransform.GetTranslation())
55   Иначе
57     Записывает в CurrentTranslation значение CurrentTransform.GetTranslation()
58     Записывает в CurrentRotation значение FRotator(CurrentTransform.GetRotation())
59     Записывает в *BoundScale значение CurrentTransform.GetScale3D()
63 Записывает в *BoundTranslation значение ActualToBoundConversion ? ActualToBoundConversion(CurrentTranslation) : CurrentTranslation
68 Объявляет — FQuat ExistingRotation = FQuat::MakeFromEuler(*BoundEulerAngles);
69 Если (!ExistingRotation.Equals(CurrentRotation.Quaternion(), KINDA_SMALL_NUMBER))
71   Записывает в *BoundEulerAngles значение CurrentRotation.Euler()
74 Записывает в LastTranslation значение *BoundTranslation
75 Записывает в LastEulerAngles значение *BoundEulerAngles
76 Записывает в LastScale значение *BoundScale
```

<a id="sym-673215"></a>

## FTransformGizmoDataBinder::GetGizmoTransformFromDataValues

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 80 · function

```
FTransform FTransformGizmoDataBinder::GetGizmoTransformFromDataValues(bool bLocalCoordinates)
```

AST · строки 80–126

```
82 Объявляет — FVector3d CurrentTranslation = BoundToActualConversion ? BoundToActualConversion(*BoundTranslation) : *BoundTranslation;
83 Объявляет — FRotator CurrentRotation = FRotator::MakeFromEuler(*BoundEulerAngles);
84 Объявляет — FTransform CurrentUITransform(CurrentRotation, CurrentTranslation, *BoundScale);
85 Объявляет — FTransform ResultTransform;
86 Если (bUsingDeltaMode)
88   Вызывает ResultTransform.SetScale3D(DeltaStartTransform.GetScale3D() * *BoundScale)
90   Если (bLocalCoordinates)
92     Вызывает ResultTransform.SetRotation(DeltaStartTransform.GetRotation() * CurrentRotation.Quaternion())
93     Вызывает ResultTransform.SetTranslation(DeltaStartTransform.GetTranslation() + DeltaStartTransform.GetRotation().RotateVector(CurrentTranslation))
96   Иначе
98     Вызывает ResultTransform.SetRotation(CurrentRotation.Quaternion() * DeltaStartTransform.GetRotation())
99     Вызывает ResultTransform.SetTranslation(DeltaStartTransform.GetTranslation() + CurrentTranslation)
102 Иначе
104   Объявляет — TOptional<FTransform> ReferenceTransformToUse;
105   Если (bLocalCoordinates && CurrentCustomLocalReferenceTransform.IsSet())
107     Записывает в ReferenceTransformToUse значение CurrentCustomLocalReferenceTransform
110   Если (ReferenceTransformToUse.IsSet())
112     Объявляет — const FTransform& ReferenceTransform = ReferenceTransformToUse.GetValue();
114     Вызывает ResultTransform.SetScale3D(ReferenceTransform.GetScale3D() * *BoundScale)
115     Вызывает ResultTransform.SetRotation(ReferenceTransform.GetRotation() * CurrentRotation.Quaternion())
116     Вызывает ResultTransform.SetTranslation(ReferenceTransform.GetTranslation() + ReferenceTransform.GetRotation().RotateVector(CurrentTranslation))
119   Иначе
121     Записывает в ResultTransform значение CurrentUITransform
125 Возвращает ResultTransform
```

<a id="sym-673216"></a>

## FTransformGizmoDataBinder::SetTrackedGizmo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 129 · function

```
void FTransformGizmoDataBinder::SetTrackedGizmo(UCombinedTransformGizmo * Gizmo)
```

AST · строки 129–168

```
131 Если (CurrentlyTrackedGizmo != Gizmo && ensure(Gizmo && Gizmo->ActiveTarget && BoundGizmos.Contains(Gizmo)))
133   Записывает в CurrentlyTrackedGizmo значение Gizmo
135   Объявляет — ETransformGizmoSubElements GizmoElements = CurrentlyTrackedGizmo->GetGizmoElements();
137   Записывает в CurrentCustomLocalReferenceTransform значение Gizmo->GetDisplaySpaceTransform()
138   Если (!CurrentCustomLocalReferenceTransform.IsSet())
140     Записывает в CurrentCustomLocalReferenceTransform значение DefaultCustomLocalReferenceTransform
143   Записывает в LastCoordinateSystem значение CurrentlyTrackedGizmo->CurrentCoordinateSystem
145   Записывает в bCurrentGizmoLacksDegreeOfFreedom значение ((GizmoElements & ETransformGizmoSubElements::TranslateAllAxes) != ETransformGizmoSubElements::TranslateAllAxes) || ((GizmoElements & ETransformGizmoSubElements::RotateAllAxes) != ETransformGizmoSubElements::RotateAllAxes)
148   Записывает в bCurrentGizmoOnlyHasUniformScale значение (GizmoElements & ETransformGizmoSubElements::ScaleUniform) != ETransformGizmoSubElements::None && (GizmoElements & ETransformGizmoSubElements::ScaleAllAxes) == ETransformGizmoSubElements::None && (GizmoElements & ETransformGizmoSubElements::ScaleAllPlanes) == ETransformGizmoSubElements::None
153   Если (bAvoidDestinationModeWhenUnsafe && !ShouldDestinationModeBeAllowed() && !bUsingDeltaMode)
155     Вызывает ResetToDeltaMode()
157   Иначе
157     Если (bUsingDeltaMode)
159       Вызывает ResetToDeltaMode()
161     Иначе
163       Вызывает UpdateDataValuesFromGizmo()
166   Вызывает OnTrackedGizmoChanged.Broadcast(Gizmo)
```

<a id="sym-673217"></a>

## FTransformGizmoDataBinder::SetToDeltaMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 170 · function

```
void FTransformGizmoDataBinder::SetToDeltaMode(const FTransform & StartTransform)
```

AST · строки 170–176

```
172 Записывает в bUsingDeltaMode значение true
173 Записывает в DeltaStartTransform значение StartTransform
175 Вызывает UpdateDataValuesFromGizmo()
```

<a id="sym-673218"></a>

## FTransformGizmoDataBinder::ResetToDeltaMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 178 · function

```
void FTransformGizmoDataBinder::ResetToDeltaMode()
```

AST · строки 178–197

```
180 Записывает в bUsingDeltaMode значение true
182 Объявляет — FTransform StartTransform;
183 Если (CurrentlyTrackedGizmo.IsValid() && ensure(CurrentlyTrackedGizmo->ActiveTarget))
185   Записывает в StartTransform значение CurrentlyTrackedGizmo->ActiveTarget->GetTransform()
187 Записывает в DeltaStartTransform значение StartTransform
190 Записывает в *BoundTranslation значение ActualToBoundConversion ? ActualToBoundConversion(FVector::Zero()) : FVector::Zero()
191 Записывает в *BoundEulerAngles значение FVector::Zero()
192 Записывает в *BoundScale значение FVector::One()
194 Записывает в LastTranslation значение *BoundTranslation
195 Записывает в LastEulerAngles значение *BoundEulerAngles
196 Записывает в LastScale значение *BoundScale
```

<a id="sym-673219"></a>

## FTransformGizmoDataBinder::SetToDestinationMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 199 · function

```
void FTransformGizmoDataBinder::SetToDestinationMode()
```

AST · строки 199–203

```
201 Записывает в bUsingDeltaMode значение false
202 Вызывает UpdateDataValuesFromGizmo()
```

<a id="sym-673220"></a>

## FTransformGizmoDataBinder::HasVisibleGizmo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 205 · function

```
bool FTransformGizmoDataBinder::HasVisibleGizmo()
```

AST · строки 205–208

```
207 Возвращает CurrentlyTrackedGizmo.IsValid() && CurrentlyTrackedGizmo->ActiveTarget && CurrentlyTrackedGizmo->IsVisible()
```

<a id="sym-673221"></a>

## FTransformGizmoDataBinder::ShouldDestinationModeBeAllowed

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 210 · function

```
bool FTransformGizmoDataBinder::ShouldDestinationModeBeAllowed()
```

AST · строки 210–216

```
212 Возвращает !(bCurrentGizmoLacksDegreeOfFreedom && !CurrentCustomLocalReferenceTransform.IsSet() && CurrentlyTrackedGizmo.IsValid() && CurrentlyTrackedGizmo->CurrentCoordinateSystem == EToolContextCoordinateSystem::Local)
```

<a id="sym-673222"></a>

## FTransformGizmoDataBinder::OnProxyBeginTransformEdit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 221 · function

```
void FTransformGizmoDataBinder::OnProxyBeginTransformEdit(UTransformProxy * TransformProxy,UCombinedTransformGizmo * Gizmo)
```

AST · строки 221–246

```
223 Если (!TransformProxy)
225   Вызывает checkSlow(false)
226   Завершает вызов без значения
229 Если (bIgnoreCallbackForDebouncing)
231   Завершает вызов без значения
234 Записывает в bGizmoIsBeingDragged значение true
236 Если (bChangeDisplayedGizmoOnDrag && CurrentlyTrackedGizmo != Gizmo)
238   Вызывает SetTrackedGizmo(Gizmo)
241 Если (CurrentlyTrackedGizmo == Gizmo && bUsingDeltaMode)
244   Вызывает ResetToDeltaMode()
```

<a id="sym-673223"></a>

## FTransformGizmoDataBinder::OnProxyTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 248 · function

```
void FTransformGizmoDataBinder::OnProxyTransformChanged(UTransformProxy * TransformProxy,FTransform Transform,UCombinedTransformGizmo * Gizmo)
```

AST · строки 248–282

```
250 Если (!TransformProxy)
252   Вызывает checkSlow(false)
253   Завершает вызов без значения
256 Если (bIgnoreCallbackForDebouncing || CurrentlyTrackedGizmo != Gizmo)
258   Завершает вызов без значения
261 Если (!bGizmoIsBeingDragged && bUsingDeltaMode)
267   Объявляет — FTransform TransformFromUI = GetGizmoTransformFromDataValues(CurrentlyTrackedGizmo->CurrentCoordinateSystem == EToolContextCoordinateSystem::Local);
269   Если (!TransformFromUI.GetRotation().Equals(CurrentlyTrackedGizmo->ActiveTarget->GetTransform().GetRotation(), KINDA_SMALL_NUMBER) || !TransformFromUI.GetTranslation().Equals(CurrentlyTrackedGizmo->ActiveTarget->GetTransform().GetTranslation(), KINDA_SMALL_NUMBER) || !TransformFromUI.GetScale3D().Equals(CurrentlyTrackedGizmo->ActiveTarget->GetTransform().GetScale3D(), KINDA_SMALL_NUMBER))
273     Вызывает ResetToDeltaMode()
276 Иначе
280   Вызывает UpdateDataValuesFromGizmo()
```

<a id="sym-673224"></a>

## FTransformGizmoDataBinder::OnProxyEndTransformEdit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 284 · function

```
void FTransformGizmoDataBinder::OnProxyEndTransformEdit(UTransformProxy * TransformProxy,UCombinedTransformGizmo * Gizmo)
```

Выполняет присваивание bGizmoIsBeingDragged из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 284–287

```
286 Записывает в bGizmoIsBeingDragged значение false
```

<a id="sym-673225"></a>

## FTransformGizmoDataBinder::OnDisplaySpaceTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 289 · function

```
void FTransformGizmoDataBinder::OnDisplaySpaceTransformChanged(UCombinedTransformGizmo * Gizmo,TOptional<FTransform> Transform)
```

AST · строки 289–300

```
291 Если (ensure(Gizmo) && CurrentlyTrackedGizmo == Gizmo)
293   Записывает в CurrentCustomLocalReferenceTransform значение Transform
294   Если (!CurrentCustomLocalReferenceTransform.IsSet())
296     Записывает в CurrentCustomLocalReferenceTransform значение DefaultCustomLocalReferenceTransform
298   Вызывает UpdateDataValuesFromGizmo()
```

<a id="sym-673226"></a>

## FTransformGizmoDataBinder::OnGizmoVisibilityChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 302 · function

```
void FTransformGizmoDataBinder::OnGizmoVisibilityChanged(UCombinedTransformGizmo * GizmoIn,bool bVisible)
```

AST · строки 302–327

```
304 Если (!ensure(GizmoIn))
306   Завершает вызов без значения
310 Если (!HasVisibleGizmo() && bVisible)
312   Вызывает SetTrackedGizmo(GizmoIn)
316 Иначе
316   Если (CurrentlyTrackedGizmo == GizmoIn && !bVisible)
318     Перебор — for (TWeakObjectPtr<UCombinedTransformGizmo> Gizmo : BoundGizmos)
320       Если (Gizmo.IsValid() && Gizmo->ActiveTarget && Gizmo->IsVisible())
322         Вызывает SetTrackedGizmo(Gizmo.Get())
323         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-673227"></a>

## FTransformGizmoDataBinder::BeginDataEditSequence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 332 · function

```
void FTransformGizmoDataBinder::BeginDataEditSequence()
```

AST · строки 332–345

```
334 Записывает в bInDataEditSequence значение true
338 Записывает в ProportionalDragInitialVector значение *BoundScale
340 Если (CurrentlyTrackedGizmo.IsValid() && CurrentlyTrackedGizmo->ActiveTarget)
342   Объявляет — TGuardValue<bool> DebounceGuard(bIgnoreCallbackForDebouncing, true);
343   Вызывает CurrentlyTrackedGizmo->BeginTransformEditSequence()
```

<a id="sym-673228"></a>

## FTransformGizmoDataBinder::UpdateAfterDataEdit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 347 · function

```
void FTransformGizmoDataBinder::UpdateAfterDataEdit()
```

AST · строки 347–420

```
349 Если (bGizmoIsBeingDragged)
356   Завершает вызов без значения
362 Объявляет — bool bScaleChanged = !BoundScale->Equals(LastScale, KINDA_SMALL_NUMBER);
364 Если (!bScaleChanged && BoundTranslation->Equals(LastTranslation, KINDA_SMALL_NUMBER) && BoundEulerAngles->Equals(LastEulerAngles, KINDA_SMALL_NUMBER))
368   Завершает вызов без значения
373 Объявляет — auto ShouldEnforceUniformScale = [this]() { return bEnforceUniformScaleConstraintsIfPresent && CurrentlyTrackedGizmo.IsValid() && !CurrentlyTrackedGizmo->IsNonUniformScaleAllowed(); };
378 Если (bScaleChanged && (bCurrentGizmoOnlyHasUniformScale || ShouldEnforceUniformScale()))
381   Объявляет — FVector3d Difference = *BoundScale - LastScale;
382   Объявляет — int32 DifferenceMaxElementIndex = UE::Geometry::MaxAbsElementIndex(Difference);
384   Объявляет — FVector3d ReferenceVectorToUse = bInDataEditSequence ? ProportionalDragInitialVector : LastScale;
385   Если (ReferenceVectorToUse[DifferenceMaxElementIndex] == 0)
389     Записывает в ReferenceVectorToUse[DifferenceMaxElementIndex] значение 1
392   Записывает в *BoundScale значение ReferenceVectorToUse * ((*BoundScale)[DifferenceMaxElementIndex] / ReferenceVectorToUse[DifferenceMaxElementIndex])
396 Если (CurrentlyTrackedGizmo.IsValid() && CurrentlyTrackedGizmo->ActiveTarget)
398   Объявляет — TGuardValue<bool> DebounceGuard(bIgnoreCallbackForDebouncing, true);
400   Если (!bInDataEditSequence && bTriggerSequenceBookendsForNonSequenceUpdates)
402     Вызывает CurrentlyTrackedGizmo->BeginTransformEditSequence()
404     Вызывает CurrentlyTrackedGizmo->UpdateTransformDuringEditSequence( GetGizmoTransformFromDataValues(CurrentlyTrackedGizmo->CurrentCoordinateSystem == EToolContextCoordinateSystem::Local))
407     Вызывает CurrentlyTrackedGizmo->EndTransformEditSequence()
408     Вызывает UpdateDataValuesFromGizmo()
410   Иначе
412     Вызывает CurrentlyTrackedGizmo->UpdateTransformDuringEditSequence( GetGizmoTransformFromDataValues(CurrentlyTrackedGizmo->CurrentCoordinateSystem == EToolContextCoordinateSystem::Local))
417 Записывает в LastTranslation значение *BoundTranslation
418 Записывает в LastEulerAngles значение *BoundEulerAngles
419 Записывает в LastScale значение *BoundScale
```

<a id="sym-673229"></a>

## FTransformGizmoDataBinder::UpdateAfterDataEdit::__anon148f31ab0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 373 · function

```
FTransformGizmoDataBinder::UpdateAfterDataEdit::__anon148f31ab0102()
```

Лямбда AST · строки 373–376

```
373 Захват лямбды — [this]
374 Возвращает bEnforceUniformScaleConstraintsIfPresent && CurrentlyTrackedGizmo.IsValid() && !CurrentlyTrackedGizmo->IsNonUniformScaleAllowed()
```

<a id="sym-673230"></a>

## FTransformGizmoDataBinder::EndDataEditSequence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 422 · function

```
void FTransformGizmoDataBinder::EndDataEditSequence()
```

AST · строки 422–434

```
424 Записывает в bInDataEditSequence значение false
425 Если (CurrentlyTrackedGizmo.IsValid() && CurrentlyTrackedGizmo->ActiveTarget)
427   Объявляет — TGuardValue<bool> DebounceGuard(bIgnoreCallbackForDebouncing, true);
428   Вызывает CurrentlyTrackedGizmo->EndTransformEditSequence()
432   Вызывает UpdateDataValuesFromGizmo()
```

<a id="sym-673231"></a>

## FTransformGizmoDataBinder::BindToInitializedGizmo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 438 · function

```
void FTransformGizmoDataBinder::BindToInitializedGizmo(UCombinedTransformGizmo * Gizmo,UTransformProxy *)
```

AST · строки 438–462

```
440 Если (!ensure(Gizmo && Gizmo->ActiveTarget && !BoundGizmos.Contains(Gizmo)))
442   Завершает вызов без значения
445 Вызывает Gizmo->ActiveTarget->OnBeginTransformEdit.AddSP(this, &FTransformGizmoDataBinder::OnProxyBeginTransformEdit, Gizmo)
446 Вызывает Gizmo->ActiveTarget->OnTransformChanged.AddSP(this, &FTransformGizmoDataBinder::OnProxyTransformChanged, Gizmo)
447 Вызывает Gizmo->ActiveTarget->OnEndTransformEdit.AddSP(this, &FTransformGizmoDataBinder::OnProxyEndTransformEdit, Gizmo)
449 Вызывает Gizmo->ActiveTarget->OnBeginPivotEdit.AddSP(this, &FTransformGizmoDataBinder::OnProxyBeginTransformEdit, Gizmo)
450 Вызывает Gizmo->ActiveTarget->OnPivotChanged.AddSP(this, &FTransformGizmoDataBinder::OnProxyTransformChanged, Gizmo)
451 Вызывает Gizmo->ActiveTarget->OnEndPivotEdit.AddSP(this, &FTransformGizmoDataBinder::OnProxyEndTransformEdit, Gizmo)
453 Вызывает Gizmo->OnDisplaySpaceTransformChanged.AddSP(this, &FTransformGizmoDataBinder::OnDisplaySpaceTransformChanged)
454 Вызывает Gizmo->OnVisibilityChanged.AddSP(this, &FTransformGizmoDataBinder::OnGizmoVisibilityChanged)
456 Вызывает BoundGizmos.Add(Gizmo)
458 Если (!HasVisibleGizmo())
460   Вызывает SetTrackedGizmo(Gizmo)
```

<a id="sym-673232"></a>

## FTransformGizmoDataBinder::UnbindFromGizmo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 464 · function

```
void FTransformGizmoDataBinder::UnbindFromGizmo(UCombinedTransformGizmo * Gizmo,UTransformProxy *)
```

AST · строки 464–500

```
466 Если (!Gizmo)
468   Завершает вызов без значения
474 Вызывает ensure(Gizmo->ActiveTarget // The second condition here is for cases where we destroyed a gizmo without actually ever calling // SetActiveTarget on it, meaning that we never fully bound to it in the first place. || !BoundGizmos.Contains(Gizmo))
479 Если (Gizmo->ActiveTarget)
481   Вызывает Gizmo->ActiveTarget->OnBeginTransformEdit.RemoveAll(this)
482   Вызывает Gizmo->ActiveTarget->OnTransformChanged.RemoveAll(this)
483   Вызывает Gizmo->ActiveTarget->OnEndTransformEdit.RemoveAll(this)
485   Вызывает Gizmo->ActiveTarget->OnBeginPivotEdit.RemoveAll(this)
486   Вызывает Gizmo->ActiveTarget->OnPivotChanged.RemoveAll(this)
487   Вызывает Gizmo->ActiveTarget->OnEndPivotEdit.RemoveAll(this)
490 Вызывает Gizmo->OnDisplaySpaceTransformChanged.RemoveAll(this)
491 Вызывает Gizmo->OnVisibilityChanged.RemoveAll(this)
493 Вызывает BoundGizmos.Remove(Gizmo)
495 Если (CurrentlyTrackedGizmo == Gizmo)
497   Вызывает CurrentlyTrackedGizmo.Reset()
498   Вызывает CurrentCustomLocalReferenceTransform.Reset()
```

<a id="sym-673233"></a>

## FTransformGizmoDataBinder::BindToGizmoContextObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 502 · function

```
void FTransformGizmoDataBinder::BindToGizmoContextObject(UCombinedTransformGizmoContextObject * ContextObject)
```

AST · строки 502–512

```
504 Если (!ensure(IsValid(ContextObject)))
506   Завершает вызов без значения
509 Вызывает ContextObject->OnGizmoCreated.AddSP(this, &FTransformGizmoDataBinder::BindToUninitializedGizmo)
511 Вызывает ContextObjectsToUnregisterWith.Add(ContextObject)
```

<a id="sym-673234"></a>

## FTransformGizmoDataBinder::BindToUninitializedGizmo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 514 · function

```
void FTransformGizmoDataBinder::BindToUninitializedGizmo(UCombinedTransformGizmo * Gizmo)
```

AST · строки 514–518

```
516 Вызывает Gizmo->OnSetActiveTarget.AddSP(this, &FTransformGizmoDataBinder::BindToInitializedGizmo)
517 Вызывает Gizmo->OnAboutToClearActiveTarget.AddSP(this, &FTransformGizmoDataBinder::UnbindFromGizmo)
```

<a id="sym-673235"></a>

## FTransformGizmoDataBinder::~FTransformGizmoDataBinder

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 520 · function

```
FTransformGizmoDataBinder::~FTransformGizmoDataBinder()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 520–523

```
522 Вызывает Reset()
```

<a id="sym-673236"></a>

## FTransformGizmoDataBinder::Reset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 525 · function

```
void FTransformGizmoDataBinder::Reset()
```

AST · строки 525–559

```
529 Объявляет — TArray<TWeakObjectPtr<UCombinedTransformGizmo>> Gizmos = BoundGizmos.Array();
530 Перебор — for (TWeakObjectPtr<UCombinedTransformGizmo> Gizmo : Gizmos)
532   Если (!Gizmo.IsValid())
534     Переходит к следующей итерации — continue;
537   Вызывает UnbindFromGizmo(Gizmo.Get(), Gizmo->ActiveTarget)
539 Вызывает BoundGizmos.Empty()
541 Вызывает CurrentlyTrackedGizmo.Reset()
542 Вызывает CurrentCustomLocalReferenceTransform.Reset()
543 Вызывает DefaultCustomLocalReferenceTransform.Reset()
545 Записывает в BoundTranslation значение VectorsToUseIfUnbound
546 Записывает в BoundEulerAngles значение VectorsToUseIfUnbound + 1
547 Записывает в BoundScale значение VectorsToUseIfUnbound + 2
549 Перебор — for (TWeakObjectPtr<UCombinedTransformGizmoContextObject>& ContextObject : ContextObjectsToUnregisterWith)
551   Если (ContextObject.IsValid())
553     Вызывает ContextObject->OnGizmoCreated.RemoveAll(this)
556 Вызывает ContextObjectsToUnregisterWith.Empty()
558 Вызывает OnTrackedGizmoChanged.Clear()
```

<a id="sym-673237"></a>

## FTransformGizmoDataBinder::InitializeBoundVectors

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 561 · function

```
void FTransformGizmoDataBinder::InitializeBoundVectors(FVector3d * Translation,FVector3d * RotationEulerAngles,FVector3d * Scale)
```

AST · строки 561–575

```
563 Если (Translation)
565   Записывает в BoundTranslation значение Translation
567 Если (RotationEulerAngles)
569   Записывает в BoundEulerAngles значение RotationEulerAngles
571 Если (Scale)
573   Записывает в BoundScale значение Scale
```

<a id="sym-673238"></a>

## FTransformGizmoDataBinder::UpdateCoordinateSystem

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Transforms/TransformGizmoDataBinder.cpp, строка 577 · function

```
void FTransformGizmoDataBinder::UpdateCoordinateSystem()
```

AST · строки 577–591

```
581 Если (CurrentlyTrackedGizmo.IsValid() && CurrentlyTrackedGizmo->CurrentCoordinateSystem != LastCoordinateSystem)
583   Если (bUsingDeltaMode)
585     Вызывает ResetToDeltaMode()
588   Записывает в LastCoordinateSystem значение CurrentlyTrackedGizmo->CurrentCoordinateSystem
589   Вызывает UpdateDataValuesFromGizmo()
```

<a id="sym-673239"></a>

## UE::WeightMaps::FindVertexWeightMaps

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/WeightMapUtil.cpp, строка 7 · function

```
void UE::WeightMaps::FindVertexWeightMaps(const FMeshDescription * Mesh,TArray<FName> & PropertyNamesOut)
```

Границы Ctags · строки 7–17

```
9 Объявляет — const TAttributesSet<FVertexID>& VertexAttribs = Mesh->VertexAttributes();
10 Вызывает VertexAttribs.ForEach([&](const FName AttributeName, auto AttributesRef) { if (VertexAttribs.HasAttributeOfType<float>(AttributeName)) { PropertyNamesOut.Add(AttributeName); } })
```

<a id="sym-673240"></a>

## UE::WeightMaps::FindVertexWeightMaps::__anon152ba8810102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/WeightMapUtil.cpp, строка 11 · function

```
UE::WeightMaps::FindVertexWeightMaps::__anon152ba8810102(const FName AttributeName, auto AttributesRef)
```

Лямбда AST · строки 11–16

```
10 Захват лямбды — [&]
12 Если (VertexAttribs.HasAttributeOfType<float>(AttributeName))
14   Вызывает PropertyNamesOut.Add(AttributeName)
```

<a id="sym-673241"></a>

## UE::WeightMaps::GetVertexWeightMap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/WeightMapUtil.cpp, строка 20 · function

```
bool UE::WeightMaps::GetVertexWeightMap(const FMeshDescription * Mesh,FName AttributeName,FIndexedWeightMap1f & WeightMap,float DefaultValue)
```

Границы Ctags · строки 20–49

```
22 Записывает в WeightMap.DefaultValue значение DefaultValue
23 Объявляет — TArray<float>& Values = WeightMap.Values;
25 Объявляет — int32 VertexCount = Mesh->Vertices().Num();
26 Если (Values.Num() < VertexCount)
28   Вызывает Values.SetNum(VertexCount)
31 Объявляет — const TAttributesSet<FVertexID>& VertexAttribs = Mesh->VertexAttributes();
32 Объявляет — TVertexAttributesConstRef<float> Attrib = VertexAttribs.GetAttributesRef<float>(AttributeName);
33 Если (Attrib.IsValid())
35   Цикл — for (int32 k = 0; k < VertexCount; ++k)
37     Записывает в Values[k] значение Attrib.Get(FVertexID(k))
39   Возвращает true
41 Иначе
43   Цикл — for (int32 k = 0; k < VertexCount; ++k)
45     Записывает в Values[k] значение DefaultValue
47   Возвращает false
```

<a id="sym-673242"></a>

## UE::MeshDescription::InitializeAutoGeneratedAttributes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/MeshDescriptionUtil.h, строка 26 · prototype

```
void UE::MeshDescription::InitializeAutoGeneratedAttributes(FMeshDescription & Mesh,const FMeshBuildSettings * BuildSettings)
```

[Разбор связанной реализации](symbols-0672.md#sym-671064)

Комментарий исходника

```
Populate any auto-generated attributes of a FMeshDescription that are currently invalid (eg Normals/Tangents, which may be zero until calculated)
```

<a id="sym-673243"></a>

## UE::MeshDescription::InitializeAutoGeneratedAttributes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/MeshDescriptionUtil.h, строка 33 · prototype

```
void UE::MeshDescription::InitializeAutoGeneratedAttributes(FMeshDescription & Mesh,UStaticMesh * StaticMesh,int32 SourceLOD)
```

[Разбор связанной реализации](symbols-0672.md#sym-671065)

Комментарий исходника

```
Populate any auto-generated attributes of a FMeshDescription that are currently invalid (eg Normals/Tangents, which may be zero until calculated)
@param StaticMesh BuildSettings for the Mesh are fetched from this UStaticMesh
@param SourceLOD BuildSettings from this LOD Index are used
```

<a id="sym-673244"></a>

## UE::MeshDescription::InitializeAutoGeneratedAttributes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/MeshDescriptionUtil.h, строка 40 · prototype

```
void UE::MeshDescription::InitializeAutoGeneratedAttributes(FMeshDescription & Mesh,UActorComponent * StaticMeshComponent,int32 SourceLOD)
```

[Разбор связанной реализации](symbols-0672.md#sym-671066)

Комментарий исходника

```
Populate any auto-generated attributes of a FMeshDescription that are currently invalid (eg Normals/Tangents, which may be zero until calculated)
@param StaticMeshComponent BuildSettings for the Mesh are fetched from this Component's UStaticMesh
@param SourceLOD BuildSettings from this LOD Index are used
```

<a id="sym-673245"></a>

## UE::MeshDescription::ConfigureBuildSettings

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/MeshDescriptionUtil.h, строка 65 · prototype

```
void UE::MeshDescription::ConfigureBuildSettings(UStaticMesh * StaticMesh,int32 SourceLOD,FStaticMeshBuildSettingChange NewSettings)
```

[Разбор связанной реализации](symbols-0672.md#sym-671067)

Комментарий исходника

```
Utility function to apply build settings changes to a UStaticMesh
```

<a id="sym-673246"></a>

## UE::AssetUtils::GetStaticMeshLODAssetMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/StaticMeshMaterialUtil.h, строка 53 · prototype

```
bool UE::AssetUtils::GetStaticMeshLODAssetMaterials(UStaticMesh * StaticMeshAsset,int32 LODIndex,FStaticMeshLODMaterialSetInfo & MaterialInfoOut)
```

[Разбор связанной реализации](symbols-0672.md#sym-671068)

Комментарий исходника

```
Extract information about the material set for a given LODIndex of a StaticMeshAsset
```

<a id="sym-673247"></a>

## UE::AssetUtils::GetStaticMeshLODMaterialListBySection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/StaticMeshMaterialUtil.h, строка 64 · prototype

```
bool UE::AssetUtils::GetStaticMeshLODMaterialListBySection(UStaticMesh * StaticMeshAsset,int32 LODIndex,TArray<UMaterialInterface * > & MaterialListOut,TArray<int32> & MaterialIndexOut,TArray<FName> & MaterialSlotNameOut)
```

[Разбор связанной реализации](symbols-0672.md#sym-671069)

Комментарий исходника

```
Construct the linear per-section material list for a given LODIndex of a StaticMeshAsset
@param MaterialListOut the list of linear per-section indices into the Asset Material List
@param MaterialIndexOut the corresponding list of linear per-section indices into the Asset Material List
@param MaterialSlotNameOut the corresponding list of material slot names
```

<a id="sym-673248"></a>

## UE::AssetUtils::GenerateNewMaterialSlotName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/StaticMeshMaterialUtil.h, строка 75 · prototype

```
FName UE::AssetUtils::GenerateNewMaterialSlotName(const TArray<FStaticMaterial> & ExistingMaterials,UMaterialInterface * SlotMaterial,int32 NewSlotIndex)
```

[Разбор связанной реализации](symbols-0672.md#sym-671070)

Комментарий исходника

```
Generate a new unique material slot name for the given SlotMaterial and NewSlotIndex,
ensuring that the name is not already used in the set of ExistingMaterials
```

<a id="sym-673249"></a>

## UE::Geometry::FTexture2DBuilder::~FTexture2DBuilder

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 60 · function

```
UE::Geometry::FTexture2DBuilder::~FTexture2DBuilder()
```

AST · строки 60–63

```
62 Вызывает check(IsEditable() == false)
```

<a id="sym-673250"></a>

## UE::Geometry::FTexture2DBuilder::GetDimensions

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 65 · function

```
const FImageDimensions & UE::Geometry::FTexture2DBuilder::GetDimensions() const
```

Границы Ctags · строки 65–68

```
67 Возвращает Dimensions
```

<a id="sym-673251"></a>

## UE::Geometry::FTexture2DBuilder::GetTextureType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 70 · function

```
const ETextureType UE::Geometry::FTexture2DBuilder::GetTextureType() const
```

AST · строки 70–73

```
72 Возвращает BuildType
```

<a id="sym-673252"></a>

## UE::Geometry::FTexture2DBuilder::GetTexturePixelFormat

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 75 · function

```
const EPixelFormat UE::Geometry::FTexture2DBuilder::GetTexturePixelFormat() const
```

AST · строки 75–78

```
77 Возвращает CurrentPixelFormat
```

<a id="sym-673253"></a>

## UE::Geometry::FTexture2DBuilder::IsByteTexture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 81 · function

```
const bool UE::Geometry::FTexture2DBuilder::IsByteTexture() const
```

Результат определяет оператор == для левого операнда CurrentPixelFormat и правого операнда PF_B8G8R8A8.

AST · строки 81–84

```
83 Возвращает CurrentPixelFormat == PF_B8G8R8A8
```

<a id="sym-673254"></a>

## UE::Geometry::FTexture2DBuilder::IsFloat16Texture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 87 · function

```
const bool UE::Geometry::FTexture2DBuilder::IsFloat16Texture() const
```

Результат определяет оператор == для левого операнда CurrentPixelFormat и правого операнда PF_FloatRGBA.

AST · строки 87–90

```
89 Возвращает CurrentPixelFormat == PF_FloatRGBA
```

<a id="sym-673255"></a>

## UE::Geometry::FTexture2DBuilder::GetTexture2D

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 93 · function

```
UTexture2D * UE::Geometry::FTexture2DBuilder::GetTexture2D() const
```

AST · строки 93–96

```
95 Возвращает RawTexture2D
```

<a id="sym-673256"></a>

## UE::Geometry::FTexture2DBuilder::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 102 · prototype

```
UE_API bool UE::Geometry::FTexture2DBuilder::Initialize(ETextureType BuildTypeIn,FImageDimensions DimensionsIn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671071)

Комментарий исходника

```
Create a new UTexture2D configured with the given BuildType and Dimensions
```

<a id="sym-673257"></a>

## UE::Geometry::FTexture2DBuilder::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 108 · prototype

```
UE_API bool UE::Geometry::FTexture2DBuilder::Initialize(UTexture2D * ExistingTexture,ETextureType BuildTypeIn,bool bLockForEditing=true)
```

[Разбор связанной реализации](symbols-0672.md#sym-671075)

Комментарий исходника

```
Initialize the builder with an existing UTexture2D
```

<a id="sym-673258"></a>

## UE::Geometry::FTexture2DBuilder::InitializeAndReplaceExistingTexture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 114 · prototype

```
UE_API bool UE::Geometry::FTexture2DBuilder::InitializeAndReplaceExistingTexture(UTexture2D * ExistingTexture,ETextureType BuildTypeIn,FImageDimensions DimensionsIn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671072)

Комментарий исходника

```
Create a new UTexture2D 'over' an existing UTexture2D, with the given BuildType and Dimensions
```

<a id="sym-673259"></a>

## UE::Geometry::FTexture2DBuilder::InitializeAndReplaceExistingTexture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 122 · prototype

```
UE_API bool UE::Geometry::FTexture2DBuilder::InitializeAndReplaceExistingTexture(UTexture2D * ExistingTexture,UTexture2D * SourceTexture)
```

[Разбор связанной реализации](symbols-0672.md#sym-671073)

Комментарий исходника

```
Create a new UTexture2D 'over' an existing UTexture2D using the same texture settings
as a given source UTexture2D. This method only initializes the texture settings of ExistingTexture
to match those of SourceTexture. To populate texture data, use Copy(..).
```

<a id="sym-673260"></a>

## UE::Geometry::FTexture2DBuilder::LockForEditing

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 129 · prototype

```
UE_API bool UE::Geometry::FTexture2DBuilder::LockForEditing()
```

[Разбор связанной реализации](symbols-0672.md#sym-671076)

Комментарий исходника

```
Lock the Mip 0 buffer for editing
@return true if lock was successfull. Will return false if already locked.
```

<a id="sym-673261"></a>

## UE::Geometry::FTexture2DBuilder::IsEditable

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 132 · function

```
bool UE::Geometry::FTexture2DBuilder::IsEditable() const
```

AST · строки 132–135

```
134 Возвращает CurrentMipData != nullptr || CurrentMipDataFloat16 != nullptr
```

<a id="sym-673262"></a>

## UE::Geometry::FTexture2DBuilder::Commit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 143 · prototype

```
UE_API void UE::Geometry::FTexture2DBuilder::Commit(bool bUpdateSourceData=true)
```

[Разбор связанной реализации](symbols-0672.md#sym-671077)

Комментарий исходника

```
Unlock the Mip 0 buffer and update the texture rendering data.
This does not PostEditChange() so any materials using this texture may not be updated, the caller must do that.
@param bUpdateSourceData if true, UpdateSourceData() is called to copy the current PlatformData to the SourceData
```

<a id="sym-673263"></a>

## UE::Geometry::FTexture2DBuilder::UpdateSourceData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 151 · prototype

```
UE_API void UE::Geometry::FTexture2DBuilder::UpdateSourceData()
```

[Разбор связанной реализации](symbols-0672.md#sym-671078)

Комментарий исходника

```
Copy the current PlatformData to the UTexture2D Source Data.
This does not require the texture to be locked for editing, if it is not locked, a read-only lock will be acquired as needed
@warning currently assumes both buffers are the same format
```

<a id="sym-673264"></a>

## UE::Geometry::FTexture2DBuilder::Cancel

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 156 · prototype

```
UE_API void UE::Geometry::FTexture2DBuilder::Cancel()
```

[Разбор связанной реализации](symbols-0672.md#sym-671079)

Комментарий исходника

```
Cancel active editing and unlock the texture data
```

<a id="sym-673265"></a>

## UE::Geometry::FTexture2DBuilder::Clear

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 162 · prototype

```
UE_API void UE::Geometry::FTexture2DBuilder::Clear()
```

[Разбор связанной реализации](symbols-0672.md#sym-671080)

Комментарий исходника

```
Clear all texels in the current Mip to the clear/default color for the texture build type
```

<a id="sym-673266"></a>

## UE::Geometry::FTexture2DBuilder::Clear

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 167 · prototype

```
UE_API void UE::Geometry::FTexture2DBuilder::Clear(const FColor & ClearColor)
```

[Разбор связанной реализации](symbols-0672.md#sym-671081)

Комментарий исходника

```
Clear all texels in the current Mip to the given ClearColor
```

<a id="sym-673267"></a>

## UE::Geometry::FTexture2DBuilder::Clear

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 172 · prototype

```
UE_API void UE::Geometry::FTexture2DBuilder::Clear(const FFloat16Color & ClearColor)
```

[Разбор связанной реализации](symbols-0672.md#sym-671082)

Комментарий исходника

```
Clear all texels in the current Mip to the given ClearColor
```

<a id="sym-673268"></a>

## UE::Geometry::FTexture2DBuilder::GetTexel

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 179 · function

```
const FColor & UE::Geometry::FTexture2DBuilder::GetTexel(const FVector2i & ImageCoords) const
```

Границы Ctags · строки 179–184

```
181 Вызывает checkSlow(IsEditable() && IsByteTexture())
182 Объявляет — int64 UseIndex = Dimensions.GetIndex(ImageCoords);
183 Возвращает CurrentMipData[UseIndex]
```

<a id="sym-673269"></a>

## UE::Geometry::FTexture2DBuilder::GetTexel

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 190 · function

```
const FColor & UE::Geometry::FTexture2DBuilder::GetTexel(int64 LinearIndex) const
```

Границы Ctags · строки 190–194

```
192 Вызывает checkSlow(IsEditable() && IsByteTexture())
193 Возвращает CurrentMipData[LinearIndex]
```

<a id="sym-673270"></a>

## UE::Geometry::FTexture2DBuilder::GetTexelFloat16

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 200 · function

```
const FFloat16Color & UE::Geometry::FTexture2DBuilder::GetTexelFloat16(const FVector2i & ImageCoords) const
```

Границы Ctags · строки 200–205

```
202 Вызывает checkSlow(IsEditable() && IsFloat16Texture())
203 Объявляет — int64 UseIndex = Dimensions.GetIndex(ImageCoords);
204 Возвращает CurrentMipDataFloat16[UseIndex]
```

<a id="sym-673271"></a>

## UE::Geometry::FTexture2DBuilder::GetTexelFloat16

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 211 · function

```
const FFloat16Color & UE::Geometry::FTexture2DBuilder::GetTexelFloat16(int64 LinearIndex) const
```

Границы Ctags · строки 211–215

```
213 Вызывает checkSlow(IsEditable() && IsFloat16Texture())
214 Возвращает CurrentMipDataFloat16[LinearIndex]
```

<a id="sym-673272"></a>

## UE::Geometry::FTexture2DBuilder::SetTexel

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 222 · function

```
void UE::Geometry::FTexture2DBuilder::SetTexel(const FVector2i & ImageCoords,const FColor & NewValue)
```

AST · строки 222–227

```
224 Вызывает checkSlow(IsEditable() && IsByteTexture())
225 Объявляет — int64 UseIndex = Dimensions.GetIndex(ImageCoords);
226 Записывает в CurrentMipData[UseIndex] значение NewValue
```

<a id="sym-673273"></a>

## UE::Geometry::FTexture2DBuilder::SetTexel

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 233 · function

```
void UE::Geometry::FTexture2DBuilder::SetTexel(int64 LinearIndex,const FColor & NewValue)
```

AST · строки 233–237

```
235 Вызывает checkSlow(IsEditable() && IsByteTexture())
236 Вызывает SetTexel(Dimensions.GetCoords(LinearIndex), NewValue)
```

<a id="sym-673274"></a>

## UE::Geometry::FTexture2DBuilder::SetTexel

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 243 · function

```
void UE::Geometry::FTexture2DBuilder::SetTexel(const FVector2i & ImageCoords,const FFloat16Color & NewValue)
```

AST · строки 243–248

```
245 Вызывает checkSlow(IsEditable() && IsFloat16Texture())
246 Объявляет — int64 UseIndex = Dimensions.GetIndex(ImageCoords);
247 Записывает в CurrentMipDataFloat16[UseIndex] значение NewValue
```

<a id="sym-673275"></a>

## UE::Geometry::FTexture2DBuilder::SetTexel

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 254 · function

```
void UE::Geometry::FTexture2DBuilder::SetTexel(int64 LinearIndex,const FFloat16Color & NewValue)
```

AST · строки 254–258

```
256 Вызывает checkSlow(IsEditable() && IsFloat16Texture())
257 Вызывает SetTexel(Dimensions.GetCoords(LinearIndex), NewValue)
```

<a id="sym-673276"></a>

## UE::Geometry::FTexture2DBuilder::CopyTexel

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 264 · function

```
void UE::Geometry::FTexture2DBuilder::CopyTexel(int64 FromLinearIndex,int64 ToLinearIndex)
```

AST · строки 264–275

```
266 Вызывает checkSlow(IsEditable())
267 Если (IsByteTexture())
269   Записывает в CurrentMipData[ToLinearIndex] значение CurrentMipData[FromLinearIndex]
271 Иначе
273   Записывает в CurrentMipDataFloat16[ToLinearIndex] значение CurrentMipDataFloat16[FromLinearIndex]
```

<a id="sym-673277"></a>

## UE::Geometry::FTexture2DBuilder::Copy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 282 · prototype

```
UE_API bool UE::Geometry::FTexture2DBuilder::Copy(const TImageBuilder<FVector3f> & SourceImage,const bool bConvertToSRGB=false)
```

[Разбор связанной реализации](symbols-0672.md#sym-671083)

Комментарий исходника

```
populate texel values from floating-point SourceImage
@param bConvertToSRGB if true, SourceImage is assumed to be Linear, and converted to SRGB for the Texture
```

<a id="sym-673278"></a>

## UE::Geometry::FTexture2DBuilder::Copy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 288 · prototype

```
UE_API bool UE::Geometry::FTexture2DBuilder::Copy(const TImageBuilder<FVector4f> & SourceImage,const bool bConvertToSRGB=false)
```

[Разбор связанной реализации](symbols-0672.md#sym-671084)

Комментарий исходника

```
Populate texel values from floating-point SourceImage.
@param bConvertToSRGB if true, SourceImage is assumed to be Linear, and converted to SRGB for the Texture
```

<a id="sym-673279"></a>

## UE::Geometry::FTexture2DBuilder::CopyImageToSourceData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 296 · prototype

```
UE_API bool UE::Geometry::FTexture2DBuilder::CopyImageToSourceData(const TImageBuilder<FVector4f> & SourceImage,const ETextureSourceFormat SourceDataFormat,const bool bConvertToSRGB=false)
```

[Разбор связанной реализации](symbols-0672.md#sym-671085)

Комментарий исходника

```
Populate Source Data texel values from a floating point SourceImage
@param SourceImage the image to copy to source data
@param SourceDataFormat the texture format for the Source Data
@param bConvertToSRGB if true, SourceImage is assumed to be Linear, and converted to SRGB for the Texture
```

<a id="sym-673280"></a>

## UE::Geometry::FTexture2DBuilder::CopyTo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 302 · prototype

```
UE_API bool UE::Geometry::FTexture2DBuilder::CopyTo(TImageBuilder<FVector4f> & DestImage) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671086)

Комментарий исходника

```
copy existing texel values to floating-point DestImage. Assumed to be same color space (eg values are copied without any linear/SRGB conversion)
```

<a id="sym-673281"></a>

## UE::Geometry::FTexture2DBuilder::GetRawTexelBufferUnsafe

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 308 · function

```
const void * UE::Geometry::FTexture2DBuilder::GetRawTexelBufferUnsafe() const
```

AST · строки 308–311

```
310 Возвращает CurrentMipData
```

<a id="sym-673282"></a>

## UE::Geometry::FTexture2DBuilder::GetRawTexelBufferUnsafe

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 317 · function

```
void * UE::Geometry::FTexture2DBuilder::GetRawTexelBufferUnsafe()
```

AST · строки 317–320

```
319 Возвращает CurrentMipData
```

<a id="sym-673283"></a>

## UE::Geometry::FTexture2DBuilder::GetClearColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 326 · prototype

```
UE_API const FColor & UE::Geometry::FTexture2DBuilder::GetClearColor() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671088)

Комментарий исходника

```
@return the default FColor for the current texture build type
```

<a id="sym-673284"></a>

## UE::Geometry::FTexture2DBuilder::GetClearColorFloat16

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 332 · prototype

```
UE_API FFloat16Color UE::Geometry::FTexture2DBuilder::GetClearColorFloat16() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671089)

Комментарий исходника

```
@return the default FFloat16Color for the current texture build type
```

<a id="sym-673285"></a>

## UE::Geometry::FTexture2DBuilder::CopyPlatformDataToSourceData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 338 · prototype

```
UE_API bool UE::Geometry::FTexture2DBuilder::CopyPlatformDataToSourceData(UTexture2D * Texture,ETextureType TextureType)
```

[Разбор связанной реализации](symbols-0672.md#sym-671087)

Комментарий исходника

```
Use a FTexture2DBuilder to copy the PlatformData to the UTexture2D Source data, so it can be saved as an Asset
```

<a id="sym-673286"></a>

## UE::Geometry::FTexture2DBuilder::BuildTextureFromImage

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 347 · function

```
UTexture2D * UE::Geometry::FTexture2DBuilder::BuildTextureFromImage(const TImageBuilder<PixelType> & SourceImage,FTexture2DBuilder::ETextureType TextureType,const bool bConvertToSRGB,bool bPopulateSourceData=true)
```

AST · строки 347–354

```
349 Объявляет — FTexture2DBuilder TexBuilder;
350 Вызывает TexBuilder.Initialize(TextureType, SourceImage.GetDimensions())
351 Вызывает TexBuilder.Copy(SourceImage, bConvertToSRGB)
352 Вызывает TexBuilder.Commit(bPopulateSourceData)
353 Возвращает TexBuilder.GetTexture2D()
```

<a id="sym-673287"></a>

## UE::Geometry::FTexture2DBuilder::InitializeInternal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DBuilder.h, строка 357 · prototype

```
UE_API bool UE::Geometry::FTexture2DBuilder::InitializeInternal(ETextureType BuildTypeIn,FImageDimensions DimensionsIn,UTexture2D * CreatedTextureIn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671074)

<a id="sym-673288"></a>

## UE::AssetUtils::ReadTexture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DUtil.h, строка 27 · prototype

```
bool UE::AssetUtils::ReadTexture(UTexture2D * TextureMap,TImageBuilder<FVector4f> & DestImageOut,const bool bPreferPlatformData=false)
```

[Разбор связанной реализации](symbols-0672.md#sym-671092)

Комментарий исходника

```
Extract the Dimensions and image pixels from an input TextureMap
By default, the "Source" texture data is read. This is only available in-Editor. At runtime, only "Platform" data is available.
@param TextureMap the texture map to read
@param DestImageOut the result of the texture read
@param bPreferPlatformData if true, platform data will be returned even in-Editor.
@return true on success
```

<a id="sym-673289"></a>

## UE::AssetUtils::ConvertToSingleChannel

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DUtil.h, строка 36 · prototype

```
bool UE::AssetUtils::ConvertToSingleChannel(UTexture2D * TextureMap)
```

[Разбор связанной реализации](symbols-0672.md#sym-671093)

Комментарий исходника

```
Convert input UTexture2D to single-channel. Assumption is it has more than one channel. Red channel is used.
@return true on success
```

<a id="sym-673290"></a>

## UE::AssetUtils::ForceVirtualTexturePrefetch

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DUtil.h, строка 43 · prototype

```
bool UE::AssetUtils::ForceVirtualTexturePrefetch(FImageDimensions ScreenSpaceDimensions,bool bWaitForPrefetchToComplete=true)
```

[Разбор связанной реализации](symbols-0672.md#sym-671094)

Комментарий исходника

```
Issue requests to the render thread to force virtual textures to load for the given screen dimensions.
@param bWaitForPrefetchToComplete if true, FlushRenderingCommands() is called to wait for the textures to finish loading
@return true on success
```

<a id="sym-673291"></a>

## UE::AssetUtils::SaveDebugImage

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DUtil.h, строка 49 · prototype

```
bool UE::AssetUtils::SaveDebugImage(const TArray<FColor> & Pixels,FImageDimensions Dimensions,FString DebugSubfolder,FString FilenameBase,int32 UseFileCounter=-1)
```

[Разбор связанной реализации](symbols-0672.md#sym-671096)

Комментарий исходника

```
Save image stored in Pixels, of given Dimensions to <Project>/Intermediate/DebugSubFolder/FilenameBase_<FileCounter>.bmp
If UseFileCounter is not specified, an internal static counter that is incremented each call is used.
```

<a id="sym-673292"></a>

## UE::AssetUtils::SaveDebugImage

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DUtil.h, строка 60 · prototype

```
bool UE::AssetUtils::SaveDebugImage(const TArray<FLinearColor> & Pixels,FImageDimensions Dimensions,bool bConvertToSRGB,FString DebugSubfolder,FString FilenameBase,int32 UseFileCounter=-1)
```

[Разбор связанной реализации](symbols-0672.md#sym-671097)

Комментарий исходника

```
Save image stored in Pixels, of given Dimensions to <Project>/Intermediate/DebugSubFolder/FilenameBase_<FileCounter>.bmp
If UseFileCounter is not specified, an internal static counter that is incremented each call is used.
```

<a id="sym-673293"></a>

## UE::AssetUtils::SaveDebugImage

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/AssetUtils/Texture2DUtil.h, строка 72 · prototype

```
bool UE::AssetUtils::SaveDebugImage(const FImageAdapter & Image,bool bConvertToSRGB,FString DebugSubfolder,FString FilenameBase,int32 UseFileCounter=-1)
```

[Разбор связанной реализации](symbols-0672.md#sym-671098)

Комментарий исходника

```
Save Image to <Project>/Intermediate/DebugSubFolder/FilenameBase_<FileCounter>.bmp
If UseFileCounter is not specified, an internal static counter that is incremented each call is used.
```

<a id="sym-673294"></a>

## UE::Geometry::FRenderCaptureOcclusionHandler::FRenderCaptureOcclusionHandler

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 31 · prototype

```
UE_API UE::Geometry::FRenderCaptureOcclusionHandler::FRenderCaptureOcclusionHandler(FImageDimensions Dimensions)
```

[Разбор связанной реализации](symbols-0672.md#sym-671099)

<a id="sym-673295"></a>

## UE::Geometry::FRenderCaptureOcclusionHandler::RegisterSample

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 33 · prototype

```
UE_API void UE::Geometry::FRenderCaptureOcclusionHandler::RegisterSample(const FVector2i & ImageCoords,bool bSampleValid)
```

[Разбор связанной реализации](symbols-0672.md#sym-671100)

<a id="sym-673296"></a>

## UE::Geometry::FRenderCaptureOcclusionHandler::PushInfillRequired

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 35 · prototype

```
UE_API void UE::Geometry::FRenderCaptureOcclusionHandler::PushInfillRequired(bool bInfillRequired)
```

[Разбор связанной реализации](symbols-0672.md#sym-671101)

<a id="sym-673297"></a>

## UE::Geometry::FRenderCaptureOcclusionHandler::ComputeAndApplyInfill

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 37 · prototype

```
UE_API void UE::Geometry::FRenderCaptureOcclusionHandler::ComputeAndApplyInfill(TArray<TUniquePtr<TImageBuilder<FVector4f>>> & Images)
```

[Разбор связанной реализации](symbols-0672.md#sym-671102)

<a id="sym-673298"></a>

## UE::Geometry::FRenderCaptureOcclusionHandler::FSampleStats::operator ==

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 46 · prototype

```
bool UE::Geometry::FRenderCaptureOcclusionHandler::FSampleStats::operator ==(const FSampleStats & Other) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671108)

Комментарий исходника

```
These are required by the TMarchingPixelInfill implementation
```

<a id="sym-673299"></a>

## UE::Geometry::FRenderCaptureOcclusionHandler::FSampleStats::operator !=

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 47 · prototype

```
bool UE::Geometry::FRenderCaptureOcclusionHandler::FSampleStats::operator !=(const FSampleStats & Other) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671109)

<a id="sym-673300"></a>

## UE::Geometry::FRenderCaptureOcclusionHandler::FSampleStats::operator +=

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 48 · prototype

```
FSampleStats & UE::Geometry::FRenderCaptureOcclusionHandler::FSampleStats::operator +=(const FSampleStats & Other)
```

[Разбор связанной реализации](symbols-0672.md#sym-671110)

<a id="sym-673301"></a>

## UE::Geometry::FRenderCaptureOcclusionHandler::FSampleStats::Zero

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 49 · prototype

```
FSampleStats UE::Geometry::FRenderCaptureOcclusionHandler::FSampleStats::Zero()
```

[Разбор связанной реализации](symbols-0672.md#sym-671111)

<a id="sym-673302"></a>

## UE::Geometry::FRenderCaptureOcclusionHandler::ComputeInfill

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 52 · prototype

```
void UE::Geometry::FRenderCaptureOcclusionHandler::ComputeInfill()
```

[Разбор связанной реализации](symbols-0672.md#sym-671103)

<a id="sym-673303"></a>

## UE::Geometry::FRenderCaptureOcclusionHandler::ApplyInfill

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 54 · prototype

```
void UE::Geometry::FRenderCaptureOcclusionHandler::ApplyInfill(TImageBuilder<FVector4f> & Image) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671106)

<a id="sym-673304"></a>

## UE::Geometry::FSceneCapturePhotoSetSampler::FSceneCapturePhotoSetSampler

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 72 · prototype

```
UE_API UE::Geometry::FSceneCapturePhotoSetSampler::FSceneCapturePhotoSetSampler(FSceneCapturePhotoSet * SceneCapture,float ValidSampleDepthThreshold,const FDynamicMesh3 * Mesh,const FDynamicMeshAABBTree3 * Spatial,const FMeshTangentsd * Tangents)
```

[Разбор связанной реализации](symbols-0672.md#sym-671112)

<a id="sym-673305"></a>

## UE::Geometry::FSceneCapturePhotoSetSampler::UE_NONCOPYABLE

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 79 · prototype

```
UE::Geometry::FSceneCapturePhotoSetSampler::UE_NONCOPYABLE(FSceneCapturePhotoSetSampler)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-673306"></a>

## UE::Geometry::FSceneCapturePhotoSetSampler::SupportsCustomCorrespondence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 81 · prototype

```
UE_API bool UE::Geometry::FSceneCapturePhotoSetSampler::SupportsCustomCorrespondence() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671114)

<a id="sym-673307"></a>

## UE::Geometry::FSceneCapturePhotoSetSampler::ComputeCustomCorrespondence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 84 · prototype

```
UE_API void * UE::Geometry::FSceneCapturePhotoSetSampler::ComputeCustomCorrespondence(const FMeshUVSampleInfo & SampleInfo,FMeshMapEvaluator::FCorrespondenceSample & Sample) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671115)

Комментарий исходника

```
Warning: Expects that Sample.BaseSample.SurfacePoint and Sample.BaseNormal are set when the function is called
```

<a id="sym-673308"></a>

## UE::Geometry::FSceneCapturePhotoSetSampler::IsValidCorrespondence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 86 · prototype

```
UE_API bool UE::Geometry::FSceneCapturePhotoSetSampler::IsValidCorrespondence(const FMeshMapEvaluator::FCorrespondenceSample & Sample) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671116)

<a id="sym-673309"></a>

## UE::Geometry::FSceneCaptureConfig::operator ==

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 107 · prototype

```
UE_API bool UE::Geometry::FSceneCaptureConfig::operator ==(const FSceneCaptureConfig &) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671117)

<a id="sym-673310"></a>

## UE::Geometry::FSceneCaptureConfig::operator !=

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 108 · prototype

```
UE_API bool UE::Geometry::FSceneCaptureConfig::operator !=(const FSceneCaptureConfig &) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671118)

<a id="sym-673311"></a>

## UE::Geometry::ConfigureSceneCapture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 112 · prototype

```
void UE::Geometry::ConfigureSceneCapture(FSceneCapturePhotoSet & SceneCapture,const TArray<TObjectPtr<AActor>> & Actors,const FSceneCaptureConfig & Config,bool bAllowCancel)
```

[Разбор связанной реализации](symbols-0672.md#sym-671119)

<a id="sym-673312"></a>

## UE::Geometry::UpdateSceneCapture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 119 · prototype

```
FRenderCaptureTypeFlags UE::Geometry::UpdateSceneCapture(FSceneCapturePhotoSet & SceneCapture,const TArray<TObjectPtr<AActor>> & Actors,const FSceneCaptureConfig & DesiredConfig,bool bAllowCancel)
```

[Разбор связанной реализации](symbols-0672.md#sym-671121)

<a id="sym-673313"></a>

## UE::Geometry::GetSceneCaptureConfig

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 126 · prototype

```
FSceneCaptureConfig UE::Geometry::GetSceneCaptureConfig(const FSceneCapturePhotoSet & SceneCapture,FSceneCapturePhotoSet::ECaptureTypeStatus QueryStatus=FSceneCapturePhotoSet::ECaptureTypeStatus::Computed)
```

[Разбор связанной реализации](symbols-0672.md#sym-671125)

<a id="sym-673314"></a>

## UE::Geometry::MakeRenderCaptureBaker

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 132 · prototype

```
TUniquePtr<FMeshMapBaker> UE::Geometry::MakeRenderCaptureBaker(FDynamicMesh3 * BaseMesh,TSharedPtr<FMeshTangentsd,ESPMode::ThreadSafe> BaseMeshTangents,TSharedPtr<TArray<int32>,ESPMode::ThreadSafe> BaseMeshUVCharts,FSceneCapturePhotoSet * SceneCapture,FSceneCapturePhotoSetSampler * Sampler,FRenderCaptureTypeFlags PendingBake,int32 TargetUVLayer,EBakeTextureResolution TextureImageSize,EBakeTextureSamplesPerPixel SamplesPerPixel,FRenderCaptureOcclusionHandler * OcclusionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-673315"></a>

## UE::Geometry::GetTexturesFromRenderCaptureBaker

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 159 · prototype

```
void UE::Geometry::GetTexturesFromRenderCaptureBaker(FMeshMapBaker & Baker,FRenderCaptureTextures & TexturesOut)
```

[Разбор связанной реализации](symbols-0672.md#sym-671138)

<a id="sym-673316"></a>

## UE::Geometry::ConfigureSceneCapture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 182 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UE::Geometry::ConfigureSceneCapture(const TUniquePtr<FSceneCapturePhotoSet> & SceneCapture,const TArray<TObjectPtr<AActor>> & Actors,const FSceneCaptureConfig & Config,bool bAllowCancel)
```

[Разбор связанной реализации](symbols-0672.md#sym-671139)

<a id="sym-673317"></a>

## UE::Geometry::UpdateSceneCapture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 190 · prototype

```
FRenderCaptureTypeFlags UE::Geometry::UpdateSceneCapture(const TUniquePtr<FSceneCapturePhotoSet> & SceneCapture,const TArray<TObjectPtr<AActor>> & Actors,const FSceneCaptureConfig & DesiredConfig,bool bAllowCancel)
```

[Разбор связанной реализации](symbols-0672.md#sym-671140)

<a id="sym-673318"></a>

## UE::Geometry::GetSceneCaptureConfig

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 198 · prototype

```
FSceneCaptureConfig UE::Geometry::GetSceneCaptureConfig(const TUniquePtr<FSceneCapturePhotoSet> & SceneCapture,FSceneCapturePhotoSet::ECaptureTypeStatus QueryStatus=FSceneCapturePhotoSet::ECaptureTypeStatus::Computed)
```

[Разбор связанной реализации](symbols-0672.md#sym-671141)

<a id="sym-673319"></a>

## UE::Geometry::GetTexturesFromRenderCaptureBaker

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 205 · prototype

```
void UE::Geometry::GetTexturesFromRenderCaptureBaker(const TUniquePtr<FMeshMapBaker> & Baker,FRenderCaptureTextures & TexturesOut)
```

[Разбор связанной реализации](symbols-0672.md#sym-671142)

<a id="sym-673320"></a>

## UE::Geometry::CapturePhotoSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 260 · prototype

```
TUniquePtr<FSceneCapturePhotoSet> UE::Geometry::CapturePhotoSet(const TArray<TObjectPtr<AActor>> & Actors,const FRenderCaptureOptions & Options,FRenderCaptureUpdate & Update,bool bAllowCancel)
```

[Разбор связанной реализации](symbols-0672.md#sym-671123)

<a id="sym-673321"></a>

## UE::Geometry::UpdatePhotoSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 277 · prototype

```
FRenderCaptureUpdate UE::Geometry::UpdatePhotoSets(const TUniquePtr<FSceneCapturePhotoSet> & SceneCapture,const TArray<TObjectPtr<AActor>> & Actors,const FRenderCaptureOptions & Options,bool bAllowCancel)
```

[Разбор связанной реализации](symbols-0672.md#sym-671124)

<a id="sym-673322"></a>

## UE::Geometry::GetComputedPhotoSetOptions

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 285 · prototype

```
FRenderCaptureOptions UE::Geometry::GetComputedPhotoSetOptions(const TUniquePtr<FSceneCapturePhotoSet> & SceneCapture)
```

[Разбор связанной реализации](symbols-0672.md#sym-671127)

<a id="sym-673323"></a>

## UE::Geometry::MakeRenderCaptureBaker

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Baking/RenderCaptureFunctions.h, строка 291 · prototype

```
TUniquePtr<FMeshMapBaker> UE::Geometry::MakeRenderCaptureBaker(FDynamicMesh3 * BaseMesh,TSharedPtr<FMeshTangentsd,ESPMode::ThreadSafe> BaseMeshTangents,TSharedPtr<TArray<int32>,ESPMode::ThreadSafe> BaseMeshUVCharts,FSceneCapturePhotoSet * SceneCapture,FSceneCapturePhotoSetSampler * Sampler,FRenderCaptureOptions PendingBake,int32 TargetUVLayer,EBakeTextureResolution TextureImageSize,EBakeTextureSamplesPerPixel SamplesPerPixel,FRenderCaptureOcclusionHandler * OcclusionHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-673324"></a>

## UVolumetricBrushStampIndicatorBuilder::BuildGizmo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseGizmos/VolumetricBrushStampIndicator.h, строка 22 · prototype

```
UInteractiveGizmo * UVolumetricBrushStampIndicatorBuilder::BuildGizmo(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671143)

<a id="sym-673325"></a>

## UVolumetricBrushStampIndicator::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseGizmos/VolumetricBrushStampIndicator.h, строка 34 · prototype

```
void UVolumetricBrushStampIndicator::Shutdown()
```

[Разбор связанной реализации](symbols-0672.md#sym-671146)

<a id="sym-673326"></a>

## UVolumetricBrushStampIndicator::SetVolumetricBrushVisible

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseGizmos/VolumetricBrushStampIndicator.h, строка 36 · prototype

```
void UVolumetricBrushStampIndicator::SetVolumetricBrushVisible(bool bInVisible)
```

[Разбор связанной реализации](symbols-0672.md#sym-671147)

<a id="sym-673327"></a>

## UVolumetricBrushStampIndicator::IsVolumetricBrushVisible

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseGizmos/VolumetricBrushStampIndicator.h, строка 38 · prototype

```
bool UVolumetricBrushStampIndicator::IsVolumetricBrushVisible()
```

[Разбор связанной реализации](symbols-0672.md#sym-671148)

<a id="sym-673328"></a>

## UVolumetricBrushStampIndicator::MakeBrushIndicatorMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseGizmos/VolumetricBrushStampIndicator.h, строка 40 · prototype

```
void UVolumetricBrushStampIndicator::MakeBrushIndicatorMesh(UInteractiveTool * ParentTool,UWorld * World)
```

[Разбор связанной реализации](symbols-0672.md#sym-671144)

<a id="sym-673329"></a>

## UVolumetricBrushStampIndicator::GetPreviewMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseGizmos/VolumetricBrushStampIndicator.h, строка 42 · prototype

```
UPreviewMesh * UVolumetricBrushStampIndicator::GetPreviewMesh() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671145)

<a id="sym-673330"></a>

## UBaseCreateFromSelectedToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 29 · prototype

```
UE_API bool UBaseCreateFromSelectedToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671149)

<a id="sym-673331"></a>

## UBaseCreateFromSelectedToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 31 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UBaseCreateFromSelectedToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671150)

<a id="sym-673332"></a>

## UBaseCreateFromSelectedToolBuilder::MaxComponentsSupported

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 34 · function

```
TOptional<int32> UBaseCreateFromSelectedToolBuilder::MaxComponentsSupported() const
```

AST · строки 34–34

```
34 Возвращает TOptional<int32>()
```

<a id="sym-673333"></a>

## UBaseCreateFromSelectedToolBuilder::MinComponentsSupported

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 35 · function

```
int32 UBaseCreateFromSelectedToolBuilder::MinComponentsSupported() const
```

AST · строки 35–35

```
35 Возвращает 1
```

<a id="sym-673334"></a>

## UBaseCreateFromSelectedTool::UBaseCreateFromSelectedTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 109 · prototype

```
UBaseCreateFromSelectedTool::UBaseCreateFromSelectedTool()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-673335"></a>

## UBaseCreateFromSelectedTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 115 · prototype

```
UE_API void UBaseCreateFromSelectedTool::Setup()
```

[Разбор связанной реализации](symbols-0672.md#sym-671151)

<a id="sym-673336"></a>

## UBaseCreateFromSelectedTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 116 · prototype

```
UE_API void UBaseCreateFromSelectedTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0672.md#sym-671166)

<a id="sym-673337"></a>

## UBaseCreateFromSelectedTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 118 · prototype

```
UE_API void UBaseCreateFromSelectedTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0672.md#sym-671156)

<a id="sym-673338"></a>

## UBaseCreateFromSelectedTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 120 · function

```
bool UBaseCreateFromSelectedTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 120–120

```
120 Возвращает true
```

<a id="sym-673339"></a>

## UBaseCreateFromSelectedTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 121 · function

```
bool UBaseCreateFromSelectedTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 121–121

```
121 Возвращает true
```

<a id="sym-673340"></a>

## UBaseCreateFromSelectedTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 122 · prototype

```
UE_API bool UBaseCreateFromSelectedTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671167)

<a id="sym-673341"></a>

## UBaseCreateFromSelectedTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 124 · prototype

```
UE_API void UBaseCreateFromSelectedTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0672.md#sym-671165)

<a id="sym-673342"></a>

## UBaseCreateFromSelectedTool::ConvertInputsAndSetPreviewMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 141 · function

```
void UBaseCreateFromSelectedTool::ConvertInputsAndSetPreviewMaterials(bool bSetPreviewMesh=true)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 141–141

```
141 Вызывает check(false)
```

<a id="sym-673343"></a>

## UBaseCreateFromSelectedTool::SetupProperties

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 144 · function

```
void UBaseCreateFromSelectedTool::SetupProperties()
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-673344"></a>

## UBaseCreateFromSelectedTool::SaveProperties

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 147 · function

```
void UBaseCreateFromSelectedTool::SaveProperties()
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-673345"></a>

## UBaseCreateFromSelectedTool::SetPreviewCallbacks

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 150 · function

```
void UBaseCreateFromSelectedTool::SetPreviewCallbacks()
```

AST · строки 150–150

```
150 Пустое тело функции.
```

<a id="sym-673346"></a>

## UBaseCreateFromSelectedTool::GetCreatedAssetName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 153 · function

```
FString UBaseCreateFromSelectedTool::GetCreatedAssetName() const
```

Возвращает результат TEXT с аргументами "Generated". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает TEXT("Generated")
```

<a id="sym-673347"></a>

## UBaseCreateFromSelectedTool::GetActionName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 156 · prototype

```
UE_API FText UBaseCreateFromSelectedTool::GetActionName() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671160)

Комментарий исходника

```
Return the name of the action to be used in the Undo stack
```

<a id="sym-673348"></a>

## UBaseCreateFromSelectedTool::GetOutputMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 159 · prototype

```
UE_API TArray<UMaterialInterface * > UBaseCreateFromSelectedTool::GetOutputMaterials() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671161)

Комментарий исходника

```
Return the materials to be used on the output mesh on tool accept; defaults to the materials set on the preview
```

<a id="sym-673349"></a>

## UBaseCreateFromSelectedTool::SupportsCollisionTransfer

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 162 · function

```
bool UBaseCreateFromSelectedTool::SupportsCollisionTransfer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 162–165

```
164 Возвращает true
```

<a id="sym-673350"></a>

## UBaseCreateFromSelectedTool::KeepCollisionFrom

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 168 · function

```
bool UBaseCreateFromSelectedTool::KeepCollisionFrom(int32 TargetIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 168–171

```
170 Возвращает true
```

<a id="sym-673351"></a>

## UBaseCreateFromSelectedTool::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 177 · function

```
TUniquePtr<UE::Geometry::FDynamicMeshOperator> UBaseCreateFromSelectedTool::MakeNewOperator()
```

AST · строки 177–181

```
179 Вызывает check(false)
180 Возвращает TUniquePtr<UE::Geometry::FDynamicMeshOperator>()
```

<a id="sym-673352"></a>

## UBaseCreateFromSelectedTool::PrefixWithSourceNameIfSingleSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 186 · prototype

```
UE_API FString UBaseCreateFromSelectedTool::PrefixWithSourceNameIfSingleSelection(const FString & AssetName) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671164)

Комментарий исходника

```
Helper to build asset names
```

<a id="sym-673353"></a>

## UBaseCreateFromSelectedTool::UpdateGizmoVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 189 · prototype

```
UE_API void UBaseCreateFromSelectedTool::UpdateGizmoVisibility()
```

[Разбор связанной реализации](symbols-0672.md#sym-671157)

Комментарий исходника

```
Helpers for managing transform gizoms; typically do not need to be overloaded
```

<a id="sym-673354"></a>

## UBaseCreateFromSelectedTool::SetTransformGizmos

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 190 · prototype

```
UE_API void UBaseCreateFromSelectedTool::SetTransformGizmos()
```

[Разбор связанной реализации](symbols-0672.md#sym-671158)

<a id="sym-673355"></a>

## UBaseCreateFromSelectedTool::TransformChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 191 · prototype

```
UE_API void UBaseCreateFromSelectedTool::TransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0672.md#sym-671159)

<a id="sym-673356"></a>

## UBaseCreateFromSelectedTool::GenerateAsset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 194 · prototype

```
UE_API void UBaseCreateFromSelectedTool::GenerateAsset(const FDynamicMeshOpResult & Result)
```

[Разбор связанной реализации](symbols-0672.md#sym-671162)

Комментарий исходника

```
Helper to generate assets when a result is accepted; typically does not need to be overloaded
```

<a id="sym-673357"></a>

## UBaseCreateFromSelectedTool::UpdateAsset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 197 · prototype

```
UE_API void UBaseCreateFromSelectedTool::UpdateAsset(const FDynamicMeshOpResult & Result,UToolTarget * Target)
```

[Разбор связанной реализации](symbols-0672.md#sym-671163)

Комментарий исходника

```
Helper to generate assets when a result is accepted; typically does not need to be overloaded
```

<a id="sym-673358"></a>

## UBaseCreateFromSelectedTool::GetHiddenGizmoIndex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseCreateFromSelectedTool.h, строка 200 · prototype

```
UE_API int32 UBaseCreateFromSelectedTool::GetHiddenGizmoIndex() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671155)

Комментарий исходника

```
Which of the transform gizmos to hide, or -1 if all gizmos can be shown
```

<a id="sym-673359"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 20 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FMeshBoundaryLoops)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-673360"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 21 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FMeshNormals)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-673361"></a>

## UBaseMeshProcessingToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 33 · prototype

```
UE_API bool UBaseMeshProcessingToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671169)

<a id="sym-673362"></a>

## UBaseMeshProcessingToolBuilder::RequiresInputSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 34 · function

```
bool UBaseMeshProcessingToolBuilder::RequiresInputSelection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-673363"></a>

## UBaseMeshProcessingToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 35 · prototype

```
UE_API USingleTargetWithSelectionTool * UBaseMeshProcessingToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671170)

<a id="sym-673364"></a>

## UBaseMeshProcessingToolBuilder::MakeNewToolInstance

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 41 · function

```
UBaseMeshProcessingTool * UBaseMeshProcessingToolBuilder::MakeNewToolInstance(UObject * Outer) const
```

AST · строки 41–41

```
41 Вызывает check(false)
41 Возвращает nullptr
```

<a id="sym-673365"></a>

## UBaseMeshProcessingToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 44 · prototype

```
UE_API const FToolTargetTypeRequirements & UBaseMeshProcessingToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671168)

<a id="sym-673366"></a>

## UBaseMeshProcessingTool::UBaseMeshProcessingTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 87 · prototype

```
UBaseMeshProcessingTool::UBaseMeshProcessingTool()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-673367"></a>

## UBaseMeshProcessingTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 93 · prototype

```
UE_API void UBaseMeshProcessingTool::Setup()
```

[Разбор связанной реализации](symbols-0672.md#sym-671171)

<a id="sym-673368"></a>

## UBaseMeshProcessingTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 94 · prototype

```
UE_API void UBaseMeshProcessingTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0672.md#sym-671177)

<a id="sym-673369"></a>

## UBaseMeshProcessingTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 96 · prototype

```
UE_API void UBaseMeshProcessingTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0672.md#sym-671179)

<a id="sym-673370"></a>

## UBaseMeshProcessingTool::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 97 · prototype

```
UE_API void UBaseMeshProcessingTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0672.md#sym-671178)

<a id="sym-673371"></a>

## UBaseMeshProcessingTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 99 · function

```
bool UBaseMeshProcessingTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 99–99

```
99 Возвращает true
```

<a id="sym-673372"></a>

## UBaseMeshProcessingTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 100 · prototype

```
UE_API bool UBaseMeshProcessingTool::HasAccept() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671182)

<a id="sym-673373"></a>

## UBaseMeshProcessingTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 101 · prototype

```
UE_API bool UBaseMeshProcessingTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671183)

<a id="sym-673374"></a>

## UBaseMeshProcessingTool::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 113 · function

```
TUniquePtr<UE::Geometry::FDynamicMeshOperator> UBaseMeshProcessingTool::MakeNewOperator()
```

AST · строки 113–117

```
115 Вызывает check(false)
116 Возвращает TUniquePtr<UE::Geometry::FDynamicMeshOperator>()
```

<a id="sym-673375"></a>

## UBaseMeshProcessingTool::HasMeshTopologyChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 123 · function

```
bool UBaseMeshProcessingTool::HasMeshTopologyChanged() const
```

AST · строки 123–127

```
125 Вызывает unimplemented()
126 Возвращает true
```

<a id="sym-673376"></a>

## UBaseMeshProcessingTool::GetToolMessageString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 134 · prototype

```
UE_API FText UBaseMeshProcessingTool::GetToolMessageString() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671174)

Комментарий исходника

```
@return text string shown to user for Accept Transaction that updates input mesh. Subclass should override.
```

<a id="sym-673377"></a>

## UBaseMeshProcessingTool::GetAcceptTransactionName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 137 · prototype

```
UE_API FText UBaseMeshProcessingTool::GetAcceptTransactionName() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671175)

Комментарий исходника

```
@return text string shown to user for Accept Transaction that updates input mesh. Subclass should override.
```

<a id="sym-673378"></a>

## UBaseMeshProcessingTool::InitializeProperties

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 140 · function

```
void UBaseMeshProcessingTool::InitializeProperties()
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-673379"></a>

## UBaseMeshProcessingTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 143 · function

```
void UBaseMeshProcessingTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-673380"></a>

## UBaseMeshProcessingTool::AddOptionalPropertySet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 154 · function

```
PropSetType * UBaseMeshProcessingTool::AddOptionalPropertySet(TUniqueFunction<bool ()> VisibilityFunc,bool bChangeInvalidatesResult=true)
```

AST · строки 154–157

```
156 Возвращает AddOptionalPropertySet<PropSetType>(MoveTemp(VisibilityFunc), []() {}, bChangeInvalidatesResult)
```

<a id="sym-673381"></a>

## UBaseMeshProcessingTool::AddOptionalPropertySet::__anone08fb7c40102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 156 · function

```
UBaseMeshProcessingTool::AddOptionalPropertySet::__anone08fb7c40102()
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — []
156 Пустое тело функции.
```

<a id="sym-673382"></a>

## UBaseMeshProcessingTool::AddOptionalPropertySet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 163 · function

```
PropSetType * UBaseMeshProcessingTool::AddOptionalPropertySet(TUniqueFunction<bool ()> VisibilityFunc,TUniqueFunction<void ()> OnModifiedFunc,bool bChangeInvalidatesResult)
```

AST · строки 163–168

```
165 Объявляет — PropSetType* PropSet = NewObject<PropSetType>(this);
166 Вызывает AddOptionalPropertySet(PropSet, MoveTemp(VisibilityFunc), MoveTemp(OnModifiedFunc), bChangeInvalidatesResult)
167 Возвращает PropSet
```

<a id="sym-673383"></a>

## UBaseMeshProcessingTool::UpdateOptionalPropertyVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 171 · prototype

```
UE_API void UBaseMeshProcessingTool::UpdateOptionalPropertyVisibility()
```

[Разбор связанной реализации](symbols-0672.md#sym-671187)

Комментарий исходника

```
Call this function to update optional property sets visibility. Should call base implementation
```

<a id="sym-673384"></a>

## UBaseMeshProcessingTool::AddOptionalPropertySet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 173 · prototype

```
UE_API void UBaseMeshProcessingTool::AddOptionalPropertySet(UInteractiveToolPropertySet * PropSet,TUniqueFunction<bool ()> VisibilityFunc,TUniqueFunction<void ()> OnModifiedFunc,bool bChangeInvalidatesResult)
```

[Разбор связанной реализации](symbols-0672.md#sym-671184)

<a id="sym-673385"></a>

## UBaseMeshProcessingTool::OnOptionalPropSetModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 187 · prototype

```
UE_API void UBaseMeshProcessingTool::OnOptionalPropSetModified(int32 Index)
```

[Разбор связанной реализации](symbols-0672.md#sym-671186)

<a id="sym-673386"></a>

## UBaseMeshProcessingTool::SavePropertySets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 188 · prototype

```
UE_API void UBaseMeshProcessingTool::SavePropertySets()
```

[Разбор связанной реализации](symbols-0672.md#sym-671176)

<a id="sym-673387"></a>

## UBaseMeshProcessingTool::GetUPreviewMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 195 · function

```
UPreviewMesh * UBaseMeshProcessingTool::GetUPreviewMesh() const
```

AST · строки 195–195

```
195 Возвращает Preview->PreviewMesh
```

<a id="sym-673388"></a>

## UBaseMeshProcessingTool::GetPreviewTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 196 · function

```
const FTransform & UBaseMeshProcessingTool::GetPreviewTransform() const
```

Границы Ctags · строки 196–196

```
196 Возвращает OverrideTransform
```

<a id="sym-673389"></a>

## UBaseMeshProcessingTool::InvalidateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 202 · prototype

```
UE_API void UBaseMeshProcessingTool::InvalidateResult()
```

[Разбор связанной реализации](symbols-0672.md#sym-671180)

<a id="sym-673390"></a>

## UBaseMeshProcessingTool::UpdateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 203 · prototype

```
UE_API void UBaseMeshProcessingTool::UpdateResult()
```

[Разбор связанной реализации](symbols-0672.md#sym-671181)

<a id="sym-673391"></a>

## UBaseMeshProcessingTool::GetInitialMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 214 · function

```
const FDynamicMesh3 & UBaseMeshProcessingTool::GetInitialMesh() const
```

Границы Ctags · строки 214–214

```
214 Возвращает InitialMesh
```

<a id="sym-673392"></a>

## UBaseMeshProcessingTool::GetInitialMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 216 · function

```
FDynamicMesh3 & UBaseMeshProcessingTool::GetInitialMesh()
```

Границы Ctags · строки 216–216

```
216 Возвращает InitialMesh
```

<a id="sym-673393"></a>

## UBaseMeshProcessingTool::RequiresInitialVtxNormals

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 229 · function

```
bool UBaseMeshProcessingTool::RequiresInitialVtxNormals() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 229–229

```
229 Возвращает false
```

<a id="sym-673394"></a>

## UBaseMeshProcessingTool::GetInitialVtxNormals

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 232 · prototype

```
UE_API TSharedPtr<FMeshNormals> & UBaseMeshProcessingTool::GetInitialVtxNormals()
```

[Разбор связанной реализации](symbols-0672.md#sym-671188)

Комментарий исходника

```
@return calculated base normals. This pointer does not change for the lifetime of the Tool.
```

<a id="sym-673395"></a>

## UBaseMeshProcessingTool::RequiresInitialBoundaryLoops

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 248 · function

```
bool UBaseMeshProcessingTool::RequiresInitialBoundaryLoops() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 248–248

```
248 Возвращает false
```

<a id="sym-673396"></a>

## UBaseMeshProcessingTool::GetInitialBoundaryLoops

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 251 · prototype

```
UE_API TSharedPtr<FMeshBoundaryLoops> & UBaseMeshProcessingTool::GetInitialBoundaryLoops()
```

[Разбор связанной реализации](symbols-0672.md#sym-671189)

Комментарий исходника

```
@return calculated base normals. This pointer does not change for the lifetime of the Tool.
```

<a id="sym-673397"></a>

## UBaseMeshProcessingTool::__anone08fb7c40202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 266 · function

```
UBaseMeshProcessingTool::__anone08fb7c40202()
```

Лямбда AST · строки 266–266

```
266 Захват лямбды — []
266 Возвращает true
```

<a id="sym-673398"></a>

## UBaseMeshProcessingTool::AddWeightMapPropertySet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 266 · function

```
PropSetType * UBaseMeshProcessingTool::AddWeightMapPropertySet(TUniqueFunction<bool ()> VisibilityFunc=[](){})
```

AST · строки 266–272

```
268 Объявляет — PropSetType* PropSet = NewObject<PropSetType>(this);
269 Вызывает SetupWeightMapPropertySet(PropSet)
270 Записывает в WeightMapPropertySetVisibleFunc значение MoveTemp(VisibilityFunc)
271 Возвращает PropSet
```

<a id="sym-673399"></a>

## UBaseMeshProcessingTool::SetupWeightMapPropertySet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 274 · prototype

```
UE_API void UBaseMeshProcessingTool::SetupWeightMapPropertySet(UWeightMapSetProperties * Properties)
```

[Разбор связанной реализации](symbols-0672.md#sym-671190)

<a id="sym-673400"></a>

## UBaseMeshProcessingTool::HasActiveWeightMap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 276 · prototype

```
UE_API bool UBaseMeshProcessingTool::HasActiveWeightMap() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671194)

<a id="sym-673401"></a>

## UBaseMeshProcessingTool::GetActiveWeightMap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 277 · prototype

```
UE_API TSharedPtr<FIndexedWeightMap1f> & UBaseMeshProcessingTool::GetActiveWeightMap()
```

[Разбор связанной реализации](symbols-0672.md#sym-671195)

<a id="sym-673402"></a>

## UBaseMeshProcessingTool::OnSelectedWeightMapChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 283 · prototype

```
UE_API void UBaseMeshProcessingTool::OnSelectedWeightMapChanged(bool bInvalidate)
```

[Разбор связанной реализации](symbols-0672.md#sym-671193)

<a id="sym-673403"></a>

## UBaseMeshProcessingTool::RequiresScaleNormalization

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 297 · function

```
bool UBaseMeshProcessingTool::RequiresScaleNormalization() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 297–297

```
297 Возвращает true
```

<a id="sym-673404"></a>

## UBaseMeshProcessingTool::GetScaleNormalizationFactor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseMeshProcessingTool.h, строка 299 · function

```
double UBaseMeshProcessingTool::GetScaleNormalizationFactor() const
```

AST · строки 299–299

```
299 Возвращает 1.0 / SrcScale
```

<a id="sym-673405"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseVoxelTool.h, строка 13 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-673406"></a>

## UBaseVoxelTool::SetupProperties

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseVoxelTool.h, строка 26 · prototype

```
UE_API void UBaseVoxelTool::SetupProperties()
```

[Разбор связанной реализации](symbols-0672.md#sym-671196)

Комментарий исходника

```
Sets up VoxProperties; typically need to overload and call "Super::SetupProperties();"
```

<a id="sym-673407"></a>

## UBaseVoxelTool::SaveProperties

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseVoxelTool.h, строка 29 · prototype

```
UE_API void UBaseVoxelTool::SaveProperties()
```

[Разбор связанной реализации](symbols-0672.md#sym-671197)

Комментарий исходника

```
Saves VoxProperties; typically need to overload and call "Super::SaveProperties();"
```

<a id="sym-673408"></a>

## UBaseVoxelTool::ConvertInputsAndSetPreviewMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseVoxelTool.h, строка 32 · prototype

```
UE_API void UBaseVoxelTool::ConvertInputsAndSetPreviewMaterials(bool bSetPreviewMesh=true)
```

[Разбор связанной реализации](symbols-0672.md#sym-671200)

Комментарий исходника

```
Sets up the default preview and converted inputs for voxel tools; Typically do not need to overload
```

<a id="sym-673409"></a>

## UBaseVoxelTool::GetOutputMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseVoxelTool.h, строка 35 · prototype

```
UE_API TArray<UMaterialInterface * > UBaseVoxelTool::GetOutputMaterials() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671199)

Комментарий исходника

```
Sets the output material to the default "world grid" material
```

<a id="sym-673410"></a>

## UBaseVoxelTool::HasOpenBoundariesInMeshInputs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/BaseVoxelTool.h, строка 38 · prototype

```
UE_API bool UBaseVoxelTool::HasOpenBoundariesInMeshInputs()
```

[Разбор связанной реализации](symbols-0672.md#sym-671198)

Комментарий исходника

```
Test whether any of the OriginalDynamicMeshes has any open boundary edges
```

<a id="sym-673411"></a>

## UMeshSurfacePointMeshEditingToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MeshSurfacePointMeshEditingTool.h, строка 19 · prototype

```
UE_API UMeshSurfacePointTool * UMeshSurfacePointMeshEditingToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671202)

Комментарий исходника

```
@return new Tool instance. Override this in subclasses to build a different Tool class type
```

<a id="sym-673412"></a>

## UMeshSurfacePointMeshEditingToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MeshSurfacePointMeshEditingTool.h, строка 22 · prototype

```
UE_API const FToolTargetTypeRequirements & UMeshSurfacePointMeshEditingToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671201)

<a id="sym-673413"></a>

## UMultiSelectionMeshEditingToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiSelectionMeshEditingTool.h, строка 25 · prototype

```
UE_API bool UMultiSelectionMeshEditingToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671204)

Комментарий исходника

```
@return true if mesh sources can be found in the active selection
```

<a id="sym-673414"></a>

## UMultiSelectionMeshEditingToolBuilder::BuildTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiSelectionMeshEditingTool.h, строка 28 · prototype

```
UE_API UInteractiveTool * UMultiSelectionMeshEditingToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671205)

Комментарий исходника

```
@return new Tool instance initialized with selected mesh source(s)
```

<a id="sym-673415"></a>

## UMultiSelectionMeshEditingToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiSelectionMeshEditingTool.h, строка 31 · prototype

```
UMultiSelectionMeshEditingTool * UMultiSelectionMeshEditingToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

Явное объявление · строки 31–31

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-673416"></a>

## UMultiSelectionMeshEditingToolBuilder::InitializeNewTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiSelectionMeshEditingTool.h, строка 34 · prototype

```
UE_API void UMultiSelectionMeshEditingToolBuilder::InitializeNewTool(UMultiSelectionMeshEditingTool * Tool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671206)

Комментарий исходника

```
Called by BuildTool to configure the Tool with the input mesh source(s) based on the SceneState
```

<a id="sym-673417"></a>

## UMultiSelectionMeshEditingToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiSelectionMeshEditingTool.h, строка 37 · prototype

```
UE_API const FToolTargetTypeRequirements & UMultiSelectionMeshEditingToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671203)

<a id="sym-673418"></a>

## UMultiSelectionMeshEditingTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiSelectionMeshEditingTool.h, строка 49 · prototype

```
UE_API void UMultiSelectionMeshEditingTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0672.md#sym-671207)

<a id="sym-673419"></a>

## UMultiSelectionMeshEditingTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiSelectionMeshEditingTool.h, строка 50 · prototype

```
UE_API void UMultiSelectionMeshEditingTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0672.md#sym-671208)

<a id="sym-673420"></a>

## UMultiSelectionMeshEditingTool::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiSelectionMeshEditingTool.h, строка 52 · prototype

```
UE_API void UMultiSelectionMeshEditingTool::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0672.md#sym-671209)

<a id="sym-673421"></a>

## UMultiSelectionMeshEditingTool::GetTargetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiSelectionMeshEditingTool.h, строка 53 · prototype

```
UE_API UWorld * UMultiSelectionMeshEditingTool::GetTargetWorld()
```

[Разбор связанной реализации](symbols-0672.md#sym-671210)

<a id="sym-673422"></a>

## UMultiSelectionMeshEditingTool::GetMapToSharedSourceData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiSelectionMeshEditingTool.h, строка 61 · prototype

```
UE_API bool UMultiSelectionMeshEditingTool::GetMapToSharedSourceData(TArray<int32> & MapToFirstOccurrences)
```

[Разбор связанной реализации](symbols-0672.md#sym-671211)

Комментарий исходника

```
Helper to find which targets share source data.
Requires UAssetBackedTarget as a tool target requirement.

@return Array of indices, 1:1 with Targets, indicating the first index where a component target sharing the same source data appeared.
```

<a id="sym-673423"></a>

## UMultiTargetWithSelectionToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiTargetWithSelectionTool.h, строка 33 · prototype

```
UE_API bool UMultiTargetWithSelectionToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671213)

Комментарий исходника

```
@return true if mesh sources can be found in the active selection
```

<a id="sym-673424"></a>

## UMultiTargetWithSelectionToolBuilder::BuildTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiTargetWithSelectionTool.h, строка 36 · prototype

```
UE_API UInteractiveTool * UMultiTargetWithSelectionToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671214)

Комментарий исходника

```
@return new Tool instance initialized with selected mesh source(s)
```

<a id="sym-673425"></a>

## UMultiTargetWithSelectionToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiTargetWithSelectionTool.h, строка 39 · prototype

```
UMultiTargetWithSelectionTool * UMultiTargetWithSelectionToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

Явное объявление · строки 39–39

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-673426"></a>

## UMultiTargetWithSelectionToolBuilder::InitializeNewTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiTargetWithSelectionTool.h, строка 42 · prototype

```
UE_API void UMultiTargetWithSelectionToolBuilder::InitializeNewTool(UMultiTargetWithSelectionTool * NewTool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671215)

Комментарий исходника

```
Called by BuildTool to configure the Tool with the input mesh source(s) based on the SceneState
```

<a id="sym-673427"></a>

## UMultiTargetWithSelectionToolBuilder::RequiresInputSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiTargetWithSelectionTool.h, строка 45 · function

```
bool UMultiTargetWithSelectionToolBuilder::RequiresInputSelection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-673428"></a>

## UMultiTargetWithSelectionToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiTargetWithSelectionTool.h, строка 48 · prototype

```
UE_API const FToolTargetTypeRequirements & UMultiTargetWithSelectionToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671212)

<a id="sym-673429"></a>

## UMultiTargetWithSelectionTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiTargetWithSelectionTool.h, строка 60 · prototype

```
UE_API void UMultiTargetWithSelectionTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0672.md#sym-671217)

<a id="sym-673430"></a>

## UMultiTargetWithSelectionTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiTargetWithSelectionTool.h, строка 61 · prototype

```
UE_API void UMultiTargetWithSelectionTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0672.md#sym-671218)

<a id="sym-673431"></a>

## UMultiTargetWithSelectionTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiTargetWithSelectionTool.h, строка 63 · prototype

```
UE_API void UMultiTargetWithSelectionTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0672.md#sym-671216)

<a id="sym-673432"></a>

## UMultiTargetWithSelectionTool::SetTargetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiTargetWithSelectionTool.h, строка 65 · prototype

```
UE_API void UMultiTargetWithSelectionTool::SetTargetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0672.md#sym-671219)

<a id="sym-673433"></a>

## UMultiTargetWithSelectionTool::GetTargetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiTargetWithSelectionTool.h, строка 66 · prototype

```
UE_API UWorld * UMultiTargetWithSelectionTool::GetTargetWorld()
```

[Разбор связанной реализации](symbols-0672.md#sym-671220)

<a id="sym-673434"></a>

## UMultiTargetWithSelectionTool::SetGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiTargetWithSelectionTool.h, строка 74 · prototype

```
UE_API void UMultiTargetWithSelectionTool::SetGeometrySelection(const UE::Geometry::FGeometrySelection & SelectionIn,const int TargetIndex)
```

[Разбор связанной реализации](symbols-0672.md#sym-671222)

<a id="sym-673435"></a>

## UMultiTargetWithSelectionTool::SetGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiTargetWithSelectionTool.h, строка 75 · prototype

```
UE_API void UMultiTargetWithSelectionTool::SetGeometrySelection(UE::Geometry::FGeometrySelection && SelectionIn,const int TargetIndex)
```

[Разбор связанной реализации](symbols-0672.md#sym-671223)

<a id="sym-673436"></a>

## UMultiTargetWithSelectionTool::HasGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiTargetWithSelectionTool.h, строка 78 · prototype

```
UE_API bool UMultiTargetWithSelectionTool::HasGeometrySelection(const int TargetIndex) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671224)

Комментарий исходника

```
@return true if a Selection is available for the Target at the given index
```

<a id="sym-673437"></a>

## UMultiTargetWithSelectionTool::GetGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiTargetWithSelectionTool.h, строка 81 · prototype

```
UE_API const UE::Geometry::FGeometrySelection & UMultiTargetWithSelectionTool::GetGeometrySelection(const int TargetIndex) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671225)

Комментарий исходника

```
@return the input Selection for the Target at the given index
```

<a id="sym-673438"></a>

## UMultiTargetWithSelectionTool::HasAnyGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiTargetWithSelectionTool.h, строка 84 · prototype

```
UE_API bool UMultiTargetWithSelectionTool::HasAnyGeometrySelection() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671226)

Комментарий исходника

```
@return if a Selection is available for ANY of the Targets
```

<a id="sym-673439"></a>

## UMultiTargetWithSelectionTool::InitializeGeometrySelectionArrays

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/MultiTargetWithSelectionTool.h, строка 87 · prototype

```
UE_API void UMultiTargetWithSelectionTool::InitializeGeometrySelectionArrays(const int NumTargets)
```

[Разбор связанной реализации](symbols-0672.md#sym-671221)

Комментарий исходника

```
initialize the Geometry Selection array and the boolean arrays according to the number of targets
```

<a id="sym-673440"></a>

## USingleSelectionMeshEditingToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleSelectionMeshEditingTool.h, строка 25 · prototype

```
UE_API bool USingleSelectionMeshEditingToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671228)

Комментарий исходника

```
@return true if a single mesh source can be found in the active selection
```

<a id="sym-673441"></a>

## USingleSelectionMeshEditingToolBuilder::BuildTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleSelectionMeshEditingTool.h, строка 28 · prototype

```
UE_API UInteractiveTool * USingleSelectionMeshEditingToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671229)

Комментарий исходника

```
@return new Tool instance initialized with selected mesh source
```

<a id="sym-673442"></a>

## USingleSelectionMeshEditingToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleSelectionMeshEditingTool.h, строка 31 · prototype

```
USingleSelectionMeshEditingTool * USingleSelectionMeshEditingToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

Явное объявление · строки 31–31

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-673443"></a>

## USingleSelectionMeshEditingToolBuilder::InitializeNewTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleSelectionMeshEditingTool.h, строка 34 · prototype

```
UE_API void USingleSelectionMeshEditingToolBuilder::InitializeNewTool(USingleSelectionMeshEditingTool * Tool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671230)

Комментарий исходника

```
Called by BuildTool to configure the Tool with the input MeshSource based on the SceneState
```

<a id="sym-673444"></a>

## USingleSelectionMeshEditingToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleSelectionMeshEditingTool.h, строка 37 · prototype

```
UE_API const FToolTargetTypeRequirements & USingleSelectionMeshEditingToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671227)

<a id="sym-673445"></a>

## USingleSelectionMeshEditingTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleSelectionMeshEditingTool.h, строка 49 · prototype

```
UE_API void USingleSelectionMeshEditingTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0672.md#sym-671231)

<a id="sym-673446"></a>

## USingleSelectionMeshEditingTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleSelectionMeshEditingTool.h, строка 50 · prototype

```
UE_API void USingleSelectionMeshEditingTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0672.md#sym-671232)

<a id="sym-673447"></a>

## USingleSelectionMeshEditingTool::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleSelectionMeshEditingTool.h, строка 52 · prototype

```
UE_API void USingleSelectionMeshEditingTool::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0672.md#sym-671233)

<a id="sym-673448"></a>

## USingleSelectionMeshEditingTool::GetTargetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleSelectionMeshEditingTool.h, строка 53 · prototype

```
UE_API UWorld * USingleSelectionMeshEditingTool::GetTargetWorld()
```

[Разбор связанной реализации](symbols-0672.md#sym-671234)

<a id="sym-673449"></a>

## USingleTargetWithSelectionToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleTargetWithSelectionTool.h, строка 24 · prototype

```
UE_API bool USingleTargetWithSelectionToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671236)

Комментарий исходника

```
@return true if a single mesh source can be found in the active selection
```

<a id="sym-673450"></a>

## USingleTargetWithSelectionToolBuilder::BuildTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleTargetWithSelectionTool.h, строка 27 · prototype

```
UE_API UInteractiveTool * USingleTargetWithSelectionToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671237)

Комментарий исходника

```
@return new Tool instance initialized with selected mesh source
```

<a id="sym-673451"></a>

## USingleTargetWithSelectionToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleTargetWithSelectionTool.h, строка 30 · prototype

```
USingleTargetWithSelectionTool * USingleTargetWithSelectionToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

Явное объявление · строки 30–30

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-673452"></a>

## USingleTargetWithSelectionToolBuilder::InitializeNewTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleTargetWithSelectionTool.h, строка 33 · prototype

```
UE_API void USingleTargetWithSelectionToolBuilder::InitializeNewTool(USingleTargetWithSelectionTool * Tool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671238)

Комментарий исходника

```
Called by BuildTool to configure the Tool with the input MeshSource based on the SceneState
```

<a id="sym-673453"></a>

## USingleTargetWithSelectionToolBuilder::RequiresInputSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleTargetWithSelectionTool.h, строка 36 · function

```
bool USingleTargetWithSelectionToolBuilder::RequiresInputSelection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-673454"></a>

## USingleTargetWithSelectionToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleTargetWithSelectionTool.h, строка 39 · prototype

```
UE_API const FToolTargetTypeRequirements & USingleTargetWithSelectionToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671235)

<a id="sym-673455"></a>

## USingleTargetWithSelectionTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleTargetWithSelectionTool.h, строка 49 · prototype

```
UE_API void USingleTargetWithSelectionTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0672.md#sym-671240)

<a id="sym-673456"></a>

## USingleTargetWithSelectionTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleTargetWithSelectionTool.h, строка 50 · prototype

```
UE_API void USingleTargetWithSelectionTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0672.md#sym-671241)

<a id="sym-673457"></a>

## USingleTargetWithSelectionTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleTargetWithSelectionTool.h, строка 52 · prototype

```
UE_API void USingleTargetWithSelectionTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0672.md#sym-671239)

<a id="sym-673458"></a>

## USingleTargetWithSelectionTool::SetTargetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleTargetWithSelectionTool.h, строка 54 · prototype

```
UE_API void USingleTargetWithSelectionTool::SetTargetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0672.md#sym-671242)

<a id="sym-673459"></a>

## USingleTargetWithSelectionTool::GetTargetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleTargetWithSelectionTool.h, строка 55 · prototype

```
UE_API UWorld * USingleTargetWithSelectionTool::GetTargetWorld()
```

[Разбор связанной реализации](symbols-0672.md#sym-671243)

<a id="sym-673460"></a>

## USingleTargetWithSelectionTool::SetGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleTargetWithSelectionTool.h, строка 63 · prototype

```
UE_API void USingleTargetWithSelectionTool::SetGeometrySelection(const UE::Geometry::FGeometrySelection & SelectionIn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671244)

<a id="sym-673461"></a>

## USingleTargetWithSelectionTool::SetGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleTargetWithSelectionTool.h, строка 64 · prototype

```
UE_API void USingleTargetWithSelectionTool::SetGeometrySelection(UE::Geometry::FGeometrySelection && SelectionIn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671245)

<a id="sym-673462"></a>

## USingleTargetWithSelectionTool::HasGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleTargetWithSelectionTool.h, строка 67 · prototype

```
UE_API bool USingleTargetWithSelectionTool::HasGeometrySelection() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671246)

Комментарий исходника

```
@return true if a Selection is available
```

<a id="sym-673463"></a>

## USingleTargetWithSelectionTool::GetGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/BaseTools/SingleTargetWithSelectionTool.h, строка 70 · prototype

```
UE_API const UE::Geometry::FGeometrySelection & USingleTargetWithSelectionTool::GetGeometrySelection() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671247)

Комментарий исходника

```
@return the input Selection
```

<a id="sym-673464"></a>

## TSimpleValueLambdaChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/BasicChanges.h, строка 22 · function

```
void TSimpleValueLambdaChange::Apply(UObject * Object)
```

Передаёт управление ValueChangeFunc с аргументами Object, FromValue, ToValue, false. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает ValueChangeFunc(Object, FromValue, ToValue, false)
```

<a id="sym-673465"></a>

## TSimpleValueLambdaChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/BasicChanges.h, строка 28 · function

```
void TSimpleValueLambdaChange::Revert(UObject * Object)
```

Передаёт управление ValueChangeFunc с аргументами Object, ToValue, FromValue, true. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает ValueChangeFunc(Object, ToValue, FromValue, true)
```

<a id="sym-673466"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/DynamicMeshChangeTarget.h, строка 15 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-673467"></a>

## UDynamicMeshReplacementChangeTarget::UDynamicMeshReplacementChangeTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/DynamicMeshChangeTarget.h, строка 30 · prototype

```
UDynamicMeshReplacementChangeTarget::UDynamicMeshReplacementChangeTarget()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-673468"></a>

## UDynamicMeshReplacementChangeTarget::UDynamicMeshReplacementChangeTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/DynamicMeshChangeTarget.h, строка 31 · function

```
UDynamicMeshReplacementChangeTarget::UDynamicMeshReplacementChangeTarget(TSharedPtr<const FDynamicMesh3,ESPMode::ThreadSafe> Mesh)
```

AST · строки 31–32

```
31 Инициализирует — : Mesh(Mesh)
32 Пустое тело функции.
```

<a id="sym-673469"></a>

## UDynamicMeshReplacementChangeTarget::~UDynamicMeshReplacementChangeTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/DynamicMeshChangeTarget.h, строка 33 · prototype

```
UDynamicMeshReplacementChangeTarget::~UDynamicMeshReplacementChangeTarget()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-673470"></a>

## UDynamicMeshReplacementChangeTarget::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/DynamicMeshChangeTarget.h, строка 38 · prototype

```
UE_API void UDynamicMeshReplacementChangeTarget::ApplyChange(const FMeshReplacementChange * Change,bool bRevert)
```

[Разбор связанной реализации](symbols-0672.md#sym-671248)

Комментарий исходника

```
Apply/Revert a general mesh change to the internal mesh   (implements IMeshReplacementCommandChangeTarget)
```

<a id="sym-673471"></a>

## UDynamicMeshReplacementChangeTarget::SetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/DynamicMeshChangeTarget.h, строка 40 · function

```
void UDynamicMeshReplacementChangeTarget::SetMesh(TSharedPtr<const FDynamicMesh3,ESPMode::ThreadSafe> MeshIn)
```

Выполняет присваивание Mesh из MeshIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в Mesh значение MeshIn
```

<a id="sym-673472"></a>

## UDynamicMeshReplacementChangeTarget::GetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/DynamicMeshChangeTarget.h, строка 45 · function

```
const TSharedPtr<const FDynamicMesh3,ESPMode::ThreadSafe> & UDynamicMeshReplacementChangeTarget::GetMesh() const
```

Границы Ctags · строки 45–48

```
47 Возвращает Mesh
```

<a id="sym-673473"></a>

## UDynamicMeshReplacementChangeTarget::ReplaceMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/DynamicMeshChangeTarget.h, строка 55 · prototype

```
UE_API TUniquePtr<FMeshReplacementChange> UDynamicMeshReplacementChangeTarget::ReplaceMesh(const TSharedPtr<const FDynamicMesh3,ESPMode::ThreadSafe> & UpdateMesh)
```

[Разбор связанной реализации](symbols-0672.md#sym-671249)

Комментарий исходника

```
Update the mesh and return a corresponding FChange
Does not emit the change.
Does not fire OnMeshChanged.
```

<a id="sym-673474"></a>

## TIndexedValuesChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/IndexedAttributeChange.h, строка 25 · prototype

```
void TIndexedValuesChange::Apply(UObject * Object)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673475"></a>

## TIndexedValuesChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/IndexedAttributeChange.h, строка 26 · prototype

```
void TIndexedValuesChange::Revert(UObject * Object)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673476"></a>

## TIndexedValuesChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/IndexedAttributeChange.h, строка 28 · function

```
FString TIndexedValuesChange::ToString() const
```

AST · строки 28–31

```
30 Возвращает FString(TEXT("Indexed Values Change"))
```

<a id="sym-673477"></a>

## TIndexedValuesChangeBuilder::TIndexedValuesChangeBuilder

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/IndexedAttributeChange.h, строка 46 · function

```
TIndexedValuesChangeBuilder::TIndexedValuesChangeBuilder()
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-673478"></a>

## TIndexedValuesChangeBuilder::BeginNewChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/IndexedAttributeChange.h, строка 51 · function

```
void TIndexedValuesChangeBuilder::BeginNewChange()
```

AST · строки 51–55

```
53 Записывает в Change значение MakeUnique<ChangeClassType>()
54 Вызывает SavedIndices.Reset()
```

<a id="sym-673479"></a>

## TIndexedValuesChangeBuilder::UpdateValue

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/IndexedAttributeChange.h, строка 58 · function

```
void TIndexedValuesChangeBuilder::UpdateValue(int32 Index,const ValueType & OldValue,const ValueType & NewValue)
```

AST · строки 58–74

```
60 Вызывает check(Change.IsValid())
61 Объявляет — const int32* FoundIndex = SavedIndices.Find(Index);
62 Если (FoundIndex == nullptr)
64   Объявляет — int32 NewIndex = Change->Indices.Num();
65   Вызывает SavedIndices.Add(Index, NewIndex)
66   Вызывает Change->Indices.Add(Index)
67   Вызывает Change->OldValues.Add(OldValue)
68   Вызывает Change->NewValues.Add(NewValue)
70 Иначе
72   Записывает в Change->NewValues[*FoundIndex] значение NewValue
```

<a id="sym-673480"></a>

## TIndexedValuesChangeBuilder::UpdateValues

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/IndexedAttributeChange.h, строка 77 · function

```
void TIndexedValuesChangeBuilder::UpdateValues(const TArray<int32> & Indices,const TArray<ValueType> & OldValues,const TArray<ValueType> & NewValues)
```

AST · строки 77–84

```
79 Объявляет — int32 NumIndices = Indices.Num();
80 Цикл — for (int32 k = 0; k < NumIndices; ++k)
82   Вызывает UpdateValue(Indices[k], OldValues[k], NewValues[k])
```

<a id="sym-673481"></a>

## TIndexedValuesChangeBuilder::ExtractResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/IndexedAttributeChange.h, строка 87 · function

```
TUniquePtr<ChangeClassType> TIndexedValuesChangeBuilder::ExtractResult()
```

Возвращает результат MoveTemp с аргументами Change. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает MoveTemp(Change)
```

<a id="sym-673482"></a>

## TCustomIndexedValuesChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/IndexedAttributeChange.h, строка 112 · function

```
void TCustomIndexedValuesChange::Apply(UObject * Object)
```

AST · строки 112–118

```
114 Если (ApplyFunction)
116   Вызывает ApplyFunction(Object, CustomData, BaseType::Indices, BaseType::NewValues)
```

<a id="sym-673483"></a>

## TCustomIndexedValuesChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/IndexedAttributeChange.h, строка 120 · function

```
void TCustomIndexedValuesChange::Revert(UObject * Object)
```

AST · строки 120–126

```
122 Если (RevertFunction)
124   Вызывает RevertFunction(Object, CustomData, BaseType::Indices, BaseType::OldValues)
```

<a id="sym-673484"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshPolygroupChange.h, строка 13 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-673485"></a>

## FDynamicMeshGroupEdit::~FDynamicMeshGroupEdit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshPolygroupChange.h, строка 30 · prototype

```
FDynamicMeshGroupEdit::~FDynamicMeshGroupEdit()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-673486"></a>

## FDynamicMeshGroupEdit::ApplyToMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshPolygroupChange.h, строка 32 · prototype

```
UE_API void FDynamicMeshGroupEdit::ApplyToMesh(FDynamicMesh3 * Mesh,bool bRevert)
```

[Разбор связанной реализации](symbols-0672.md#sym-671250)

<a id="sym-673487"></a>

## FDynamicMeshGroupEditBuilder::FDynamicMeshGroupEditBuilder

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshPolygroupChange.h, строка 43 · prototype

```
UE_API FDynamicMeshGroupEditBuilder::FDynamicMeshGroupEditBuilder(FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-0672.md#sym-671251)

<a id="sym-673488"></a>

## FDynamicMeshGroupEditBuilder::FDynamicMeshGroupEditBuilder

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshPolygroupChange.h, строка 44 · prototype

```
UE_API FDynamicMeshGroupEditBuilder::FDynamicMeshGroupEditBuilder(FDynamicMesh3 * Mesh,int32 GroupLayer)
```

[Разбор связанной реализации](symbols-0672.md#sym-671252)

<a id="sym-673489"></a>

## FDynamicMeshGroupEditBuilder::FDynamicMeshGroupEditBuilder

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshPolygroupChange.h, строка 45 · prototype

```
UE_API FDynamicMeshGroupEditBuilder::FDynamicMeshGroupEditBuilder(UE::Geometry::FPolygroupSet * PolygroupSet)
```

[Разбор связанной реализации](symbols-0672.md#sym-671253)

<a id="sym-673490"></a>

## FDynamicMeshGroupEditBuilder::ExtractResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshPolygroupChange.h, строка 47 · function

```
TUniquePtr<FDynamicMeshGroupEdit> FDynamicMeshGroupEditBuilder::ExtractResult()
```

Возвращает результат MoveTemp с аргументами Edit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает MoveTemp(Edit)
```

<a id="sym-673491"></a>

## FDynamicMeshGroupEditBuilder::SaveTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshPolygroupChange.h, строка 49 · prototype

```
UE_API void FDynamicMeshGroupEditBuilder::SaveTriangle(int32 TriangleID)
```

[Разбор связанной реализации](symbols-0672.md#sym-671254)

<a id="sym-673492"></a>

## FDynamicMeshGroupEditBuilder::SaveTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshPolygroupChange.h, строка 50 · prototype

```
UE_API void FDynamicMeshGroupEditBuilder::SaveTriangle(int32 TriangleID,int32 OldGroup,int32 NewGroup)
```

[Разбор связанной реализации](symbols-0672.md#sym-671255)

<a id="sym-673493"></a>

## FDynamicMeshGroupEditBuilder::SaveTriangles

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshPolygroupChange.h, строка 53 · function

```
void FDynamicMeshGroupEditBuilder::SaveTriangles(EnumerableType Enumerable)
```

AST · строки 53–59

```
55 Перебор — for (int32 tid : Enumerable)
57   Вызывает SaveTriangle(tid)
```

<a id="sym-673494"></a>

## FMeshPolygroupChange::FMeshPolygroupChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshPolygroupChange.h, строка 77 · prototype

```
UE_API FMeshPolygroupChange::FMeshPolygroupChange(TUniquePtr<FDynamicMeshGroupEdit> && GroupEditIn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671256)

<a id="sym-673495"></a>

## FMeshPolygroupChange::ApplyChangeToMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshPolygroupChange.h, строка 81 · prototype

```
UE_API void FMeshPolygroupChange::ApplyChangeToMesh(FDynamicMesh3 * Mesh,bool bRevert) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671257)

<a id="sym-673496"></a>

## FMeshSelectionChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshSelectionChange.h, строка 25 · prototype

```
UE_API void FMeshSelectionChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0672.md#sym-671258)

Комментарий исходника

```
Makes the change to the object
```

<a id="sym-673497"></a>

## FMeshSelectionChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshSelectionChange.h, строка 28 · prototype

```
UE_API void FMeshSelectionChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0672.md#sym-671259)

Комментарий исходника

```
Reverts change to the object
```

<a id="sym-673498"></a>

## FMeshSelectionChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshSelectionChange.h, строка 31 · prototype

```
UE_API FString FMeshSelectionChange::ToString() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671260)

Комментарий исходника

```
Describes this change (for debugging)
```

<a id="sym-673499"></a>

## FMeshSelectionChangeBuilder::FMeshSelectionChangeBuilder

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshSelectionChange.h, строка 50 · prototype

```
UE_API FMeshSelectionChangeBuilder::FMeshSelectionChangeBuilder(EMeshSelectionElementType ElementType,bool bAdding)
```

[Разбор связанной реализации](symbols-0672.md#sym-671261)

Комментарий исходника

```
Initialize of a selection change of given type. 
@param ElementType type of element (face/edge/vtx) being added/removed
@param bAdding if true, output change has bAdded=true, otherwise bAdded=false
```

<a id="sym-673500"></a>

## FMeshSelectionChangeBuilder::Add

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshSelectionChange.h, строка 55 · prototype

```
UE_API void FMeshSelectionChangeBuilder::Add(int32 ElementID)
```

[Разбор связанной реализации](symbols-0672.md#sym-671262)

Комментарий исходника

```
Add ElementID to list of changed elements  (which may then be added or removed, depending on bAdding parameter to constructor)
```

<a id="sym-673501"></a>

## FMeshSelectionChangeBuilder::Add

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshSelectionChange.h, строка 60 · prototype

```
UE_API void FMeshSelectionChangeBuilder::Add(const TArray<int32> & Elements)
```

[Разбор связанной реализации](symbols-0672.md#sym-671263)

Комментарий исходника

```
Add Array of elements
```

<a id="sym-673502"></a>

## FMeshSelectionChangeBuilder::Add

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshSelectionChange.h, строка 65 · prototype

```
UE_API void FMeshSelectionChangeBuilder::Add(const TSet<int32> & Elements)
```

[Разбор связанной реализации](symbols-0672.md#sym-671264)

Комментарий исходника

```
Add Set of elements
```

<a id="sym-673503"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshTriangleLabelChange.h, строка 12 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-673504"></a>

## FDynamicMeshTriangleLabelEdit::ApplyToMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshTriangleLabelChange.h, строка 29 · prototype

```
UE_API void FDynamicMeshTriangleLabelEdit::ApplyToMesh(FDynamicMesh3 * Mesh,bool bRevert)
```

[Разбор связанной реализации](symbols-0672.md#sym-671265)

Комментарий исходника

```
Applies the changes to Mesh looking for a FDynamicMeshTriangleLabelAttribute named LayerName
```

<a id="sym-673505"></a>

## FDynamicMeshTriangleLabelEdit::IsTriangleIndexValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshTriangleLabelChange.h, строка 33 · prototype

```
bool FDynamicMeshTriangleLabelEdit::IsTriangleIndexValid(const int32 TriangleIndex,const bool bRevert) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671266)

Комментарий исходника

```
Ensures that TriangleIndex is a valid index for OldLabels or NewLabels
```

<a id="sym-673506"></a>

## FDynamicMeshTriangleLabelEditBuilder::FDynamicMeshTriangleLabelEditBuilder

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshTriangleLabelChange.h, строка 46 · prototype

```
UE_API FDynamicMeshTriangleLabelEditBuilder::FDynamicMeshTriangleLabelEditBuilder(UE::Geometry::FTriangleLabelAdapter * InAdapter)
```

Комментарий исходника

```
Stores a copy of the incoming adapter to get data from, as well as it's name, and starts a new edit
```

<a id="sym-673507"></a>

## FDynamicMeshTriangleLabelEditBuilder::ExtractResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshTriangleLabelChange.h, строка 49 · function

```
TUniquePtr<FDynamicMeshTriangleLabelEdit> FDynamicMeshTriangleLabelEditBuilder::ExtractResult()
```

Возвращает результат MoveTemp с аргументами Edit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает MoveTemp(Edit)
```

<a id="sym-673508"></a>

## FDynamicMeshTriangleLabelEditBuilder::SaveTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshTriangleLabelChange.h, строка 55 · prototype

```
UE_API void FDynamicMeshTriangleLabelEditBuilder::SaveTriangle(int32 TriangleID)
```

[Разбор связанной реализации](symbols-0672.md#sym-671268)

Комментарий исходника

```
Stores old and new label for this triangle using the adapter
```

<a id="sym-673509"></a>

## FDynamicMeshTriangleLabelEditBuilder::SaveTriangles

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshTriangleLabelChange.h, строка 59 · function

```
void FDynamicMeshTriangleLabelEditBuilder::SaveTriangles(EnumerableType Enumerable)
```

AST · строки 59–65

```
61 Перебор — for (int32 tid : Enumerable)
63   Вызывает SaveTriangle(tid)
```

<a id="sym-673510"></a>

## FDynamicMeshTriangleLabelEditBuilder::SaveTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshTriangleLabelChange.h, строка 68 · prototype

```
UE_API void FDynamicMeshTriangleLabelEditBuilder::SaveTriangle(int32 TriangleID,FName OldLabel,FName NewLabel)
```

[Разбор связанной реализации](symbols-0672.md#sym-671269)

Комментарий исходника

```
Stores old and new label for this triangle
```

<a id="sym-673511"></a>

## FMeshTriangleLabelChange::FMeshTriangleLabelChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshTriangleLabelChange.h, строка 85 · prototype

```
UE_API FMeshTriangleLabelChange::FMeshTriangleLabelChange(TUniquePtr<FDynamicMeshTriangleLabelEdit> && LabelEditIn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671270)

<a id="sym-673512"></a>

## FMeshTriangleLabelChange::ApplyChangeToMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/MeshTriangleLabelChange.h, строка 88 · prototype

```
UE_API void FMeshTriangleLabelChange::ApplyChangeToMesh(FDynamicMesh3 * Mesh,bool bRevert) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671271)

Комментарий исходника

```
Applies the underlying triangle label edit on the mesh
```

<a id="sym-673513"></a>

## TValueWatcher::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/ValueWatcher.h, строка 25 · function

```
void TValueWatcher::Initialize(TFunction<ValueType (void)> GetValueFuncIn,TFunction<void (ValueType)> OnValueChangedFuncIn,ValueType InitialValue)
```

AST · строки 25–33

```
30 Записывает в GetValueFunc значение GetValueFuncIn
31 Записывает в OnValueChangedFunc значение OnValueChangedFuncIn
32 Записывает в CachedValue значение InitialValue
```

<a id="sym-673514"></a>

## TValueWatcher::CheckAndUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/ValueWatcher.h, строка 35 · function

```
void TValueWatcher::CheckAndUpdate()
```

AST · строки 35–43

```
37 Объявляет — ValueType CurValue = GetValueFunc();
38 Если (CurValue != CachedValue)
40   Записывает в CachedValue значение GetValueFunc()
41   Вызывает OnValueChangedFunc(CachedValue)
```

<a id="sym-673515"></a>

## TValueWatcher::SilentUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Changes/ValueWatcher.h, строка 48 · function

```
void TValueWatcher::SilentUpdate()
```

AST · строки 48–51

```
50 Записывает в CachedValue значение GetValueFunc()
```

<a id="sym-673516"></a>

## UOctreeDynamicMeshComponent::SetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Components/OctreeDynamicMeshComponent.h, строка 45 · prototype

```
UE_API void UOctreeDynamicMeshComponent::SetMesh(UE::Geometry::FDynamicMesh3 && MoveMesh)
```

[Разбор связанной реализации](symbols-0672.md#sym-671273)

Комментарий исходника

```
initialize the internal mesh from a DynamicMesh
```

<a id="sym-673517"></a>

## UOctreeDynamicMeshComponent::GetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Components/OctreeDynamicMeshComponent.h, строка 50 · function

```
FDynamicMesh3 * UOctreeDynamicMeshComponent::GetMesh()
```

Возвращает результат MeshObject->GetMeshPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает MeshObject->GetMeshPtr()
```

<a id="sym-673518"></a>

## UOctreeDynamicMeshComponent::GetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Components/OctreeDynamicMeshComponent.h, строка 55 · function

```
const FDynamicMesh3 * UOctreeDynamicMeshComponent::GetMesh() const
```

Возвращает результат MeshObject->GetMeshPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает MeshObject->GetMeshPtr()
```

<a id="sym-673519"></a>

## UOctreeDynamicMeshComponent::ProcessMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Components/OctreeDynamicMeshComponent.h, строка 58 · function

```
void UOctreeDynamicMeshComponent::ProcessMesh(TFunctionRef<void (const UE::Geometry::FDynamicMesh3 &)> ProcessFunc) const
```

Передаёт управление MeshObject->ProcessMesh с аргументами ProcessFunc. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает MeshObject->ProcessMesh(ProcessFunc)
```

<a id="sym-673520"></a>

## UOctreeDynamicMeshComponent::GetOctree

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Components/OctreeDynamicMeshComponent.h, строка 64 · function

```
UE::Geometry::FDynamicMeshOctree3 * UOctreeDynamicMeshComponent::GetOctree()
```

Возвращает результат Octree.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает Octree.Get()
```

<a id="sym-673521"></a>

## UOctreeDynamicMeshComponent::ApplyTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Components/OctreeDynamicMeshComponent.h, строка 72 · prototype

```
UE_API void UOctreeDynamicMeshComponent::ApplyTransform(const FTransform3d & Transform,bool bInvert)
```

[Разбор связанной реализации](symbols-0672.md#sym-671274)

Комментарий исходника

```
Apply transform to internal mesh. Invalidates RenderProxy.
@param bInvert if true, inverse tranform is applied instead of forward transform
```

<a id="sym-673522"></a>

## UOctreeDynamicMeshComponent::NotifyMeshUpdated

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Components/OctreeDynamicMeshComponent.h, строка 82 · prototype

```
UE_API void UOctreeDynamicMeshComponent::NotifyMeshUpdated()
```

[Разбор связанной реализации](symbols-0672.md#sym-671275)

Комментарий исходника

```
Call this if you update the mesh via GetMesh()
@todo should provide a function that calls a lambda to modify the mesh, and only return const mesh pointer
```

<a id="sym-673523"></a>

## UOctreeDynamicMeshComponent::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Components/OctreeDynamicMeshComponent.h, строка 87 · prototype

```
UE_API void UOctreeDynamicMeshComponent::ApplyChange(const FMeshVertexChange * Change,bool bRevert)
```

[Разбор связанной реализации](symbols-0672.md#sym-671290)

Комментарий исходника

```
Apply a vertex deformation change to the internal mesh
```

<a id="sym-673524"></a>

## UOctreeDynamicMeshComponent::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Components/OctreeDynamicMeshComponent.h, строка 92 · prototype

```
UE_API void UOctreeDynamicMeshComponent::ApplyChange(const FMeshChange * Change,bool bRevert)
```

[Разбор связанной реализации](symbols-0672.md#sym-671291)

Комментарий исходника

```
Apply a general mesh change to the internal mesh
```

<a id="sym-673525"></a>

## UOctreeDynamicMeshComponent::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Components/OctreeDynamicMeshComponent.h, строка 97 · prototype

```
UE_API void UOctreeDynamicMeshComponent::ApplyChange(const FMeshReplacementChange * Change,bool bRevert)
```

[Разбор связанной реализации](symbols-0672.md#sym-671292)

Комментарий исходника

```
Apply a general mesh replacement change to the internal mesh
```

<a id="sym-673526"></a>

## UOctreeDynamicMeshComponent::NotifyMaterialSetUpdated

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Components/OctreeDynamicMeshComponent.h, строка 116 · prototype

```
UE_API void UOctreeDynamicMeshComponent::NotifyMaterialSetUpdated()
```

[Разбор связанной реализации](symbols-0672.md#sym-671287)

Комментарий исходника

```
This is called to tell our RenderProxy about modifications to the material set.
We need to pass this on for things like material validation in the Editor.
```

<a id="sym-673527"></a>

## UOctreeDynamicMeshComponent::GetBaseSceneProxy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Components/OctreeDynamicMeshComponent.h, строка 120 · function

```
FBaseDynamicMeshSceneProxy * UOctreeDynamicMeshComponent::GetBaseSceneProxy()
```

AST · строки 120–120

```
120 Возвращает (FBaseDynamicMeshSceneProxy*)GetCurrentSceneProxy()
```

<a id="sym-673528"></a>

## UOctreeDynamicMeshComponent::GetCurrentSceneProxy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Components/OctreeDynamicMeshComponent.h, строка 121 · function

```
FOctreeDynamicMeshSceneProxy * UOctreeDynamicMeshComponent::GetCurrentSceneProxy()
```

AST · строки 121–121

```
121 Возвращает (FOctreeDynamicMeshSceneProxy*)SceneProxy
```

<a id="sym-673529"></a>

## UOctreeDynamicMeshComponent::CreateSceneProxy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Components/OctreeDynamicMeshComponent.h, строка 124 · prototype

```
UE_API FPrimitiveSceneProxy * UOctreeDynamicMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0672.md#sym-671282)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-673530"></a>

## UOctreeDynamicMeshComponent::CalcBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Components/OctreeDynamicMeshComponent.h, строка 128 · prototype

```
UE_API FBoxSphereBounds UOctreeDynamicMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671289)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-673531"></a>

## UOctreeDynamicMeshComponent::OnMeshObjectChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Components/OctreeDynamicMeshComponent.h, строка 135 · prototype

```
UE_API void UOctreeDynamicMeshComponent::OnMeshObjectChanged(UDynamicMesh * ChangedMeshObject,FDynamicMeshChangeInfo ChangeInfo)
```

[Разбор связанной реализации](symbols-0672.md#sym-671294)

<a id="sym-673532"></a>

## UOctreeDynamicMeshComponent::OnPreMeshObjectChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Components/OctreeDynamicMeshComponent.h, строка 138 · prototype

```
UE_API void UOctreeDynamicMeshComponent::OnPreMeshObjectChanged(UDynamicMesh * ChangedMeshObject,FDynamicMeshChangeInfo ChangeInfo)
```

[Разбор связанной реализации](symbols-0672.md#sym-671293)

<a id="sym-673533"></a>

## UOctreeDynamicMeshComponent::GetTriangleColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Components/OctreeDynamicMeshComponent.h, строка 152 · prototype

```
UE_API FColor UOctreeDynamicMeshComponent::GetTriangleColor(int TriangleID)
```

[Разбор связанной реализации](symbols-0672.md#sym-671288)

<a id="sym-673534"></a>

## UOctreeDynamicMeshComponent::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Components/OctreeDynamicMeshComponent.h, строка 159 · function

```
UDynamicMesh * UOctreeDynamicMeshComponent::GetDynamicMesh()
```

AST · строки 159–159

```
159 Возвращает MeshObject
```

<a id="sym-673535"></a>

## UOctreeDynamicMeshComponent::SetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Components/OctreeDynamicMeshComponent.h, строка 162 · prototype

```
UE_API void UOctreeDynamicMeshComponent::SetDynamicMesh(UDynamicMesh * NewMesh)
```

[Разбор связанной реализации](symbols-0672.md#sym-671295)

<a id="sym-673536"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ConversionUtils/DynamicMeshViaMeshDescriptionUtil.h, строка 12 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-673537"></a>

## UE::Geometry::GetDynamicMeshViaMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ConversionUtils/DynamicMeshViaMeshDescriptionUtil.h, строка 21 · prototype

```
FDynamicMesh3 UE::Geometry::GetDynamicMeshViaMeshDescription(IMeshDescriptionProvider & MeshDescriptionProvider,bool bRequestTangents)
```

[Разбор связанной реализации](symbols-0672.md#sym-671315)

<a id="sym-673538"></a>

## UE::Geometry::GetDynamicMeshViaMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ConversionUtils/DynamicMeshViaMeshDescriptionUtil.h, строка 24 · prototype

```
FDynamicMesh3 UE::Geometry::GetDynamicMeshViaMeshDescription(IMeshDescriptionProvider & MeshDescriptionProvider,const FGetMeshParameters & InGetMeshParams=FGetMeshParameters ())
```

[Разбор связанной реализации](symbols-0672.md#sym-671316)

<a id="sym-673539"></a>

## UE::Geometry::CommitDynamicMeshViaMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ConversionUtils/DynamicMeshViaMeshDescriptionUtil.h, строка 28 · prototype

```
void UE::Geometry::CommitDynamicMeshViaMeshDescription(FMeshDescription && CurrentMeshDescription,IMeshDescriptionCommitter & MeshDescriptionCommitter,const UE::Geometry::FDynamicMesh3 & Mesh,const IDynamicMeshCommitter::FDynamicMeshCommitInfo & CommitInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-673540"></a>

## UE::Conversion::GeometryCacheToDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ConversionUtils/GeometryCacheToDynamicMesh.h, строка 29 · prototype

```
bool UE::Conversion::GeometryCacheToDynamicMesh(const UGeometryCache & GeometryCache,Geometry::FDynamicMesh3 & MeshOut,const FGeometryCacheToDynamicMeshOptions & Options)
```

[Разбор связанной реализации](symbols-0672.md#sym-671372)

Комментарий исходника

```
Converts a Geometry Cache to a DynamicMesh.

@param GeometryCache The input geometry cache
@param MeshOut The result mesh
```

<a id="sym-673541"></a>

## UE::Conversion::FToMeshOptions::FToMeshOptions

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ConversionUtils/SceneComponentToDynamicMesh.h, строка 45 · prototype

```
UE::Conversion::FToMeshOptions::FToMeshOptions()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-673542"></a>

## UE::Conversion::FToMeshOptions::FToMeshOptions

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ConversionUtils/SceneComponentToDynamicMesh.h, строка 47 · function

```
UE::Conversion::FToMeshOptions::FToMeshOptions(int32 LODIndex,bool bWantNormals=true,bool bWantTangents=true)
```

AST · строки 47–49

```
48 Инициализирует — : LODType(EMeshLODType::SourceModel), LODIndex(LODIndex), bWantNormals(bWantNormals), bWantTangents(bWantTangents)
49 Пустое тело функции.
```

<a id="sym-673543"></a>

## UE::Conversion::GetPolygonGroupToMaterialIndexMap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ConversionUtils/SceneComponentToDynamicMesh.h, строка 70 · prototype

```
TArray<int32> UE::Conversion::GetPolygonGroupToMaterialIndexMap(const UStaticMesh * StaticMesh,EMeshLODType LODType,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0672.md#sym-671385)

Комментарий исходника

```
Helper to find the Polygon Group ID to Material Index remapping for source LOD MeshDescription data.
Returns an empty array for runtime uses, render LODs, and other cases where an identity mapping can be used.

@return a mapping from polygon groups to material indices for the given LODType and LODIndex, or an empty array if the identity map should be used
```

<a id="sym-673544"></a>

## UE::Conversion::SceneComponentToDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ConversionUtils/SceneComponentToDynamicMesh.h, строка 84 · prototype

```
bool UE::Conversion::SceneComponentToDynamicMesh(USceneComponent * SceneComponent,const FToMeshOptions & ConversionOptions,bool bTransformToWorld,Geometry::FDynamicMesh3 & OutMesh,FTransform & OutTransform,FText & OutErrorMessage,TArray<UMaterialInterface * > * OutComponentMaterials=nullptr,TArray<UMaterialInterface * > * OutAssetMaterials=nullptr)
```

[Разбор связанной реализации](symbols-0672.md#sym-671387)

Комментарий исходника

```
Converts geometry from various types of Scene Component to Dynamic Mesh, or reports that it cannot.

@param SceneComponent			Component to attempt to convert to a mesh
@param Options				Options controlling the conversion
@param OutMesh				Stores the converted mesh
@param OutTransform			Stores the world transform of the mesh
@param OutErrorMessage		Stores any error message, if the conversion failed
@param OutComponentMaterials	Stores materials used on component, if non-null and applicable
@param OutAssetMaterials		Stores materials used on asset, if non-null and applicable
@return true if the component could be converted, false otherwise
```

<a id="sym-673545"></a>

## UE::Conversion::StaticMeshToDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ConversionUtils/SceneComponentToDynamicMesh.h, строка 122 · prototype

```
bool UE::Conversion::StaticMeshToDynamicMesh(UStaticMesh * InMesh,Geometry::FDynamicMesh3 & OutMesh,FText & OutErrorMessage,const FStaticMeshConversionOptions & ConversionOptions,EMeshLODType LODType=EMeshLODType::SourceModel,int32 LODIndex=0,bool bUseClosestLOD=true)
```

[Разбор связанной реализации](symbols-0672.md#sym-671386)

Комментарий исходника

```
Converts geometry from Static Mesh to Dynamic Mesh

@param InMesh			Static Mesh to convert
@param OutMesh			Dynamic Mesh to contain static mesh geometry
@param OutErrorMessage	If method returns false, contains error message
@param ConversionOptions	Static mesh conversion settings
@param LODType			Source of data to convert (e.g., render data, source data, or hi res source data)
@param LODIndex			LOD index to convert
@param bUseClosestLOD	Whether to remap to the most similar available LOD rather than fail, if the requested LOD type is not available
```

<a id="sym-673546"></a>

## UE::Conversion::CanConvertSceneComponentToDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ConversionUtils/SceneComponentToDynamicMesh.h, строка 131 · prototype

```
bool UE::Conversion::CanConvertSceneComponentToDynamicMesh(USceneComponent * SceneComponent)
```

[Разбор связанной реализации](symbols-0672.md#sym-671377)

Комментарий исходника

```
Helper to quickly test if we expect to be able to convert SceneComponent to a dynamic mesh

@return true if we expect SceneComponentToDynamicMesh to be able to convert this component to a dynamic mesh
```

<a id="sym-673547"></a>

## UE::Conversion::SkinnedMeshComponentToDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ConversionUtils/SkinnedMeshToDynamicMesh.h, строка 27 · prototype

```
bool UE::Conversion::SkinnedMeshComponentToDynamicMesh(USkinnedMeshComponent & SkinnedMeshComponent,Geometry::FDynamicMesh3 & MeshOut,int32 RequestedLOD,bool bWantTangents)
```

[Разбор связанной реализации](symbols-0672.md#sym-671441)

Комментарий исходника

```
Converts a SkinnedMeshComponent to a DynamicMesh.  In doing so, it will create attribute layers for the vertex normals, tangents, UVs and colors defined on the SkinnedMeshComponent, but 
the resulting mesh will have mesh (edges) seams along any attribute seam.  You may want to weld the dynamic mesh after this conversion.
Per-triangle Material IDs are transfered directly from the SkinnedMeshComponent, and per-triangle Group IDs are assigned to these regions ( specifically the Group ID for a triangle will be the 
Material ID + 1).

If the SkinnedComponent is hidden then the result mesh will be empty, likewise material sections of the SkinnedMeshCompnent that are set to hidden will be ignored during conversion.

@param SkinnedMeshComponent - the input component. Note, the constiness.  Internally this calls some const methods that really aren't const, and some non-const functions that should be..
@param MeshOut       - the result mesh.  Note, this function does not append the new mesh - the MeshOut is cleared by the function before populating it.
@param RequestedLOD  - the LOD to be converted, if a non-existent LOD is requested the result mesh will be empty.
@param bWantTangents - controls if tangents are transfered
```

<a id="sym-673548"></a>

## UE::Geometry::SplineDeformDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ConversionUtils/SplineComponentDeformDynamicMesh.h, строка 21 · prototype

```
void UE::Geometry::SplineDeformDynamicMesh(USplineMeshComponent & SplineMeshComponent,FDynamicMesh3 & Mesh,bool bUpdateTangentSpace=true)
```

[Разбор связанной реализации](symbols-0672.md#sym-671444)

Комментарий исходника

```
Applies a deformation as defined by the SplineMeshComponent to the dynamic mesh
 The normal, tangent, and bi-tangent will be updated if bUpdateTangentSpace is selected.  
 NB: Superior tangents will be obtained by recomputing them after this deformation; 
     while the tangent space update this function does is not ideal, it should be consistent with the SplineMeshComponent GPU computation
```

<a id="sym-673549"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ConversionUtils/VolumeToDynamicMesh.h, строка 11 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-673550"></a>

## UE::Conversion::VolumeToDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ConversionUtils/VolumeToDynamicMesh.h, строка 29 · prototype

```
void UE::Conversion::VolumeToDynamicMesh(AVolume * Volume,UE::Geometry::FDynamicMesh3 & Mesh,const FVolumeToMeshOptions & Options)
```

Комментарий исходника

```
Converts an AVolume to a FDynamicMesh3. Does not initialize normals and does not delete the volume.
```

<a id="sym-673551"></a>

## UE::Conversion::BrushComponentToDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ConversionUtils/VolumeToDynamicMesh.h, строка 34 · prototype

```
void UE::Conversion::BrushComponentToDynamicMesh(UBrushComponent * Component,UE::Geometry::FDynamicMesh3 & Mesh,const FVolumeToMeshOptions & Options)
```

[Разбор связанной реализации](symbols-0672.md#sym-671456)

Комментарий исходника

```
Converts a UBrushComponent to a FDynamicMesh3. Does not initialize normals and does not delete the volume.
```

<a id="sym-673552"></a>

## UE::Conversion::BrushToDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ConversionUtils/VolumeToDynamicMesh.h, строка 39 · prototype

```
void UE::Conversion::BrushToDynamicMesh(UModel & BrushModel,UE::Geometry::FDynamicMesh3 & Mesh,const FVolumeToMeshOptions & Options)
```

[Разбор связанной реализации](symbols-0672.md#sym-671457)

Комментарий исходника

```
Converts a UModel to a FDynamicMesh3. Does not initialize normals.
```

<a id="sym-673553"></a>

## FRenderableLine::FRenderableLine

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 18 · function

```
FRenderableLine::FRenderableLine()
```

AST · строки 18–24

```
19 Инициализирует — : Start(ForceInitToZero) , End(ForceInitToZero) , Color(ForceInitToZero) , Thickness(0.0f) , DepthBias(0.0f)
24 Пустое тело функции.
```

<a id="sym-673554"></a>

## FRenderableLine::FRenderableLine

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 26 · function

```
FRenderableLine::FRenderableLine(const FVector & InStart,const FVector & InEnd,const FColor & InColor,const float InThickness,const float InDepthBias=0.0f)
```

AST · строки 26–32

```
27 Инициализирует — : Start(InStart) , End(InEnd) , Color(InColor) , Thickness(InThickness) , DepthBias(InDepthBias)
32 Пустое тело функции.
```

<a id="sym-673555"></a>

## ULineSetComponent::ULineSetComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 48 · prototype

```
UE_API ULineSetComponent::ULineSetComponent()
```

[Разбор связанной реализации](symbols-0672.md#sym-671468)

<a id="sym-673556"></a>

## ULineSetComponent::SetLineMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 52 · prototype

```
UE_API void ULineSetComponent::SetLineMaterial(UMaterialInterface * InLineMaterial)
```

[Разбор связанной реализации](symbols-0672.md#sym-671469)

Комментарий исходника

```
Specify material which handles lines
```

<a id="sym-673557"></a>

## ULineSetComponent::Clear

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 56 · prototype

```
UE_API void ULineSetComponent::Clear()
```

[Разбор связанной реализации](symbols-0672.md#sym-671470)

Комментарий исходника

```
Clear the line set
```

<a id="sym-673558"></a>

## ULineSetComponent::ReserveLines

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 59 · prototype

```
UE_API void ULineSetComponent::ReserveLines(const int32 MaxID)
```

[Разбор связанной реализации](symbols-0672.md#sym-671471)

Комментарий исходника

```
Reserve enough memory for up to the given ID (for inserting via ID)
```

<a id="sym-673559"></a>

## ULineSetComponent::AddLine

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 62 · prototype

```
UE_API int32 ULineSetComponent::AddLine(const FRenderableLine & OverlayLine)
```

[Разбор связанной реализации](symbols-0672.md#sym-671472)

Комментарий исходника

```
Add a line to be rendered using the component.
```

<a id="sym-673560"></a>

## ULineSetComponent::AddLine

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 65 · function

```
int32 ULineSetComponent::AddLine(const FVector & InStart,const FVector & InEnd,const FColor & InColor,const float InThickness,const float InDepthBias=0.0f)
```

AST · строки 65–69

```
68 Возвращает AddLine(FRenderableLine(InStart, InEnd, InColor, InThickness, InDepthBias))
```

<a id="sym-673561"></a>

## ULineSetComponent::AddLines

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 71 · prototype

```
UE_API int32 ULineSetComponent::AddLines(const TArray<FRenderableLine> & InLines)
```

[Разбор связанной реализации](symbols-0672.md#sym-671475)

<a id="sym-673562"></a>

## ULineSetComponent::AddLines

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 75 · prototype

```
UE_API int32 ULineSetComponent::AddLines(const TArray<FVector> & InStart,const TArray<FVector> & InEnd,const FColor & InColor=FColor::Black,const float InThickness=1.0f,const float InDepthBias=0.0f)
```

[Разбор связанной реализации](symbols-0672.md#sym-671474)

Комментарий исходника

```
Add lines to be rendered using the component.
```

<a id="sym-673563"></a>

## ULineSetComponent::InsertLine

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 83 · prototype

```
UE_API void ULineSetComponent::InsertLine(const int32 ID,const FRenderableLine & OverlayLine)
```

[Разбор связанной реализации](symbols-0672.md#sym-671476)

Комментарий исходника

```
Insert a line with the given ID to the overlay
```

<a id="sym-673564"></a>

## ULineSetComponent::SetLineStart

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 86 · prototype

```
UE_API void ULineSetComponent::SetLineStart(const int32 ID,const FVector & NewPostion)
```

[Разбор связанной реализации](symbols-0672.md#sym-671477)

Комментарий исходника

```
Changes the start coordinates of a line
```

<a id="sym-673565"></a>

## ULineSetComponent::SetLineEnd

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 89 · prototype

```
UE_API void ULineSetComponent::SetLineEnd(const int32 ID,const FVector & NewPostion)
```

[Разбор связанной реализации](symbols-0672.md#sym-671478)

Комментарий исходника

```
Changes the end coordinates of a line
```

<a id="sym-673566"></a>

## ULineSetComponent::SetLineColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 92 · prototype

```
UE_API void ULineSetComponent::SetLineColor(const int32 ID,const FColor & NewColor)
```

[Разбор связанной реализации](symbols-0672.md#sym-671479)

Комментарий исходника

```
Sets the color of a line
```

<a id="sym-673567"></a>

## ULineSetComponent::SetLineThickness

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 95 · prototype

```
UE_API void ULineSetComponent::SetLineThickness(const int32 ID,const float NewThickness)
```

[Разбор связанной реализации](symbols-0672.md#sym-671480)

Комментарий исходника

```
Sets the thickness of a line
```

<a id="sym-673568"></a>

## ULineSetComponent::SetAllLinesColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 99 · prototype

```
UE_API void ULineSetComponent::SetAllLinesColor(const FColor & NewColor)
```

[Разбор связанной реализации](symbols-0672.md#sym-671484)

Комментарий исходника

```
Sets the color of all existing lines
```

<a id="sym-673569"></a>

## ULineSetComponent::SetAllLinesThickness

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 102 · prototype

```
UE_API void ULineSetComponent::SetAllLinesThickness(const float NewThickness)
```

[Разбор связанной реализации](symbols-0672.md#sym-671481)

Комментарий исходника

```
Sets the thickness of all existing lines
```

<a id="sym-673570"></a>

## ULineSetComponent::SetAllLinesDepthBias

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 105 · prototype

```
UE_API void ULineSetComponent::SetAllLinesDepthBias(const float NewDepthBias)
```

[Разбор связанной реализации](symbols-0672.md#sym-671482)

Комментарий исходника

```
Sets the depth bias of all existing lines
```

<a id="sym-673571"></a>

## ULineSetComponent::SetAllLinesLength

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 108 · prototype

```
UE_API void ULineSetComponent::SetAllLinesLength(const float NewLength,bool bUpdateBounds=false)
```

[Разбор связанной реализации](symbols-0672.md#sym-671483)

Комментарий исходника

```
Rescales each line assuming that vertex 0 is the origin
```

<a id="sym-673572"></a>

## ULineSetComponent::RemoveLine

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 111 · prototype

```
UE_API void ULineSetComponent::RemoveLine(const int32 ID)
```

[Разбор связанной реализации](symbols-0672.md#sym-671485)

Комментарий исходника

```
Remove a line from the set
```

<a id="sym-673573"></a>

## ULineSetComponent::IsLineValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 114 · prototype

```
UE_API bool ULineSetComponent::IsLineValid(const int32 ID) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671486)

Комментарий исходника

```
Queries whether a line with the given ID exists
```

<a id="sym-673574"></a>

## ULineSetComponent::AddLines

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 125 · prototype

```
UE_API void ULineSetComponent::AddLines(int32 NumIndices,TFunctionRef<void (int32 Index,TArray<FRenderableLine> & LinesOut)> LineGenFunc,int32 LinesPerIndexHint=-1,bool bDeferRenderStateDirty=false)
```

[Разбор связанной реализации](symbols-0672.md#sym-671490)

Комментарий исходника

```
Add a set of lines for each index in a sequence
@param NumIndices iterate from 0...NumIndices and call LineGenFunc() for each value
@param LineGenFunc called to fetch the lines for an index, callee filles LinesOut array (reset before each call)
@param LinesPerIndexHint if > 0, will reserve space for NumIndices*LinesPerIndexHint new lines
```

<a id="sym-673575"></a>

## ULineSetComponent::CreateSceneProxy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 134 · prototype

```
UE_API FPrimitiveSceneProxy * ULineSetComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0672.md#sym-671487)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-673576"></a>

## ULineSetComponent::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 138 · prototype

```
UE_API int32 ULineSetComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671488)

Комментарий исходника

```
~ Begin UMeshComponent Interface.
```

<a id="sym-673577"></a>

## ULineSetComponent::CalcBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 142 · prototype

```
UE_API FBoxSphereBounds ULineSetComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671489)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-673578"></a>

## ULineSetComponent::AddLineInternal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/LineSetComponent.h, строка 156 · prototype

```
UE_API int32 ULineSetComponent::AddLineInternal(const FRenderableLine & Line)
```

[Разбор связанной реализации](symbols-0672.md#sym-671473)

<a id="sym-673579"></a>

## MeshDebugDraw::DrawNormals

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshDebugDrawing.h, строка 31 · prototype

```
void MeshDebugDraw::DrawNormals(const FDynamicMeshNormalOverlay * Overlay,float Length,FColor Color,float Thickness,bool bScreenSpace,FPrimitiveDrawInterface * PDI,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0672.md#sym-671491)

Комментарий исходника

```
Draw normals of mesh overlay as lines
@param Overlay The overlay that provides the normals (and mesh positions)
@param Length length of the lines in world space
@param Color color of the lines
@param Thickness thickness of the lines
@param bScreenSpace is the thickness in pixel or world space
@param PDI drawing interface
@param Transform transform applied to the line endpoints
```

<a id="sym-673580"></a>

## MeshDebugDraw::DrawVertices

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshDebugDrawing.h, строка 46 · prototype

```
void MeshDebugDraw::DrawVertices(const FDynamicMesh3 * Mesh,const TArray<int> & Indices,float PointSize,FColor Color,FPrimitiveDrawInterface * PDI,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0672.md#sym-671492)

Комментарий исходника

```
Draw vertices of mesh as points
@param Mesh The Mesh that provides the vertices
@param Indices the list of indices
@param PointSize the size of the points in screen space
@param Color color of the lines
@param PDI drawing interface
@param Transform transform applied to the vertex positions
```

<a id="sym-673581"></a>

## MeshDebugDraw::DrawVertices

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshDebugDrawing.h, строка 50 · prototype

```
void MeshDebugDraw::DrawVertices(const FDynamicMesh3 * Mesh,const TSet<int> & Indices,float PointSize,FColor Color,FPrimitiveDrawInterface * PDI,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0672.md#sym-671493)

<a id="sym-673582"></a>

## MeshDebugDraw::DrawTriCentroids

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshDebugDrawing.h, строка 65 · prototype

```
void MeshDebugDraw::DrawTriCentroids(const FDynamicMesh3 * Mesh,const TArray<int> & Indices,float PointSize,FColor Color,FPrimitiveDrawInterface * PDI,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0672.md#sym-671494)

Комментарий исходника

```
Draw mesh triangle centroids as points
@param Mesh The Mesh that provides the vertices
@param Indices the list of triangle indices
@param PointSize the size of the points in screen space
@param Color color of the lines
@param PDI drawing interface
@param Transform transform applied to the centroid positions
```

<a id="sym-673583"></a>

## MeshDebugDraw::DrawSimpleGrid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshDebugDrawing.h, строка 82 · prototype

```
void MeshDebugDraw::DrawSimpleGrid(const FFrame3d & LocalFrame,int GridLines,double GridLineSpacing,float LineWidth,FColor Color,bool bDepthTested,FPrimitiveDrawInterface * PDI,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0672.md#sym-671495)

Комментарий исходника

```
Draw a basic 2D grid with a number of lines at given spacing
@param LocalFrame Pre-transform frame of grid (grid lies in XY plane). 
@param GridLines number of grid lines. If odd, there is a center-line, if even then frame center is at center of a grid square
@param GridLineSpacing spacing size between grid lines
@param LineWidth thickness of the lines in screen space
@param Color color of the lines
@param bDepthTested drawing depth priority
@param PDI drawing interface
@param Transform transform applied to LocalFrame. Pass as Identity() if you have world frame.
```

<a id="sym-673584"></a>

## MeshDebugDraw::DrawSimpleFixedScreenAreaGrid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshDebugDrawing.h, строка 100 · prototype

```
void MeshDebugDraw::DrawSimpleFixedScreenAreaGrid(const FViewCameraState & CameraState,const FFrame3d & LocalFrame,int32 NumGridLines,double VisualAngleSpan,float LineWidth,FColor Color,bool bDepthTested,FPrimitiveDrawInterface * PDI,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0672.md#sym-671496)

Комментарий исходника

```
Draw a basic 2D grid with a given number of lines that covers roughly a constant area of the screen
@param CameraState camera state, required to size grid appropriately
@param LocalFrame Pre-transform frame of grid (grid lies in XY plane).
@param NumGridLines number of grid lines. If odd, there is a center-line, if even then frame center is at center of a grid square
@param VisualAngleSpan visual angle that grid should cover (in degrees, relative to default 90-degree FOV)
@param LineWidth thickness of the lines in screen space
@param Color color of the lines
@param bDepthTested drawing depth priority
@param PDI drawing interface
@param Transform transform applied to LocalFrame. Pass as Identity() if you have world frame.
```

<a id="sym-673585"></a>

## MeshDebugDraw::DrawHierarchicalGrid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshDebugDrawing.h, строка 121 · prototype

```
void MeshDebugDraw::DrawHierarchicalGrid(double BaseGridScale,double GridZoomFactor,int32 MaxLevelDensity,const FVector & WorldMaxBounds,const FVector & WorldMinBounds,int32 Levels,int32 Subdivisions,TArray<FColor> & Colors,const FFrame3d & LocalFrame,float LineWidth,bool bDepthTested,FPrimitiveDrawInterface * PDI,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0672.md#sym-671497)

Комментарий исходника

```
Draw a zoomable, hierarchical grid with configurable depth and density terms
@param BaseGridScale At 1.0 zoom, what is the distance between the top most (level 0) grid lines 
@param GridZoomFactor A pseudo zoom factor, where a value of 1.0 represents the baseline grid scaling with BaseScale the distance between coarsest grid lines.
@param MaxLevelDensity The maximum number of lines to draw at any given grid level
@param Levels Number of hierarchy levels to draw. 1 level is equivalent to a simple grid
@param Subdivisions Number of gridlines inserted between lines of a higher level
@param Colors Array containing colors to use for the grid levels. Must include at least one color. If fewer colors than levels are provided, last color will be repeated as needed.
@param LocalFrame Pre-transform frame of grid (grid lies in XY plane).
@param LineWidth thickness of the lines in screen space
@param bDepthTested drawing depth priority
@param PDI drawing interface
@param Transform transform applied to LocalFrame. Pass as Identity() if you have world frame.
```

<a id="sym-673586"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshElementsVisualizer.h, строка 14 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-673587"></a>

## UMeshElementsVisualizerProperties::ShowAllElements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshElementsVisualizer.h, строка 57 · prototype

```
UE_API void UMeshElementsVisualizerProperties::ShowAllElements(bool bShow)
```

[Разбор связанной реализации](symbols-0672.md#sym-671534)

Комментарий исходника

```
Helper function to set all the bShow... booleans to the same value.
```

<a id="sym-673588"></a>

## UMeshElementsVisualizer::SetMeshAccessFunction

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshElementsVisualizer.h, строка 142 · prototype

```
UE_API void UMeshElementsVisualizer::SetMeshAccessFunction(TUniqueFunction<void (ProcessDynamicMeshFunc)> && MeshAccessFunction)
```

[Разбор связанной реализации](symbols-0672.md#sym-671528)

Комментарий исходника

```
UMeshElementsVisualizer needs access to a mesh to generate it's data structures. However
we may not be able to (or shouldn't) directly pass a pointer to UMeshElementsVisualizer.
For example a UDynamicMeshComponent can expose it's internal mesh via a function ProcessMesh( TFunctionRef<void(const FDynamicMesh3&)> Func ).
UMeshElementsVisualizer cannot directly call that function without knowing about the UDynamicMeshComponent,
which we would like to avoid. So instead the client of UMeshElementsVisualizer provides a 
MeshAccessFunction that we can call with an internal function/lambda that UMeshElementsVisualizer
internals will produce, that can be passed a const FDynamicMesh3& for processing (this is a ProcessDynamicMeshFunc).
The job of the MeshAccessFunction is to call this ProcessDynamicMeshFunc on a FDynamicMesh3,
which it may have direct access to, or it may get by calling (eg) UDynamicMeshComponent::ProcessMesh() internally. 

So for example usage with a Tool that has a DynamicMeshComponent could be as follows:
  MeshElementsVisualizer->SetMeshAccessFunction([this](UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc) {
      DynamicMeshComponent->ProcessMesh(ProcessFunc);
  });
And for usage with a mesh that a Tool class owns:
  MeshElementsVisualizer->SetMeshAccessFunction([this](UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc) {
      ProcessFunc(MyInternalMesh);
  });
```

<a id="sym-673589"></a>

## UMeshElementsVisualizer::NotifyMeshChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshElementsVisualizer.h, строка 148 · prototype

```
UE_API void UMeshElementsVisualizer::NotifyMeshChanged()
```

[Разбор связанной реализации](symbols-0672.md#sym-671533)

Комментарий исходника

```
Call if mesh provided by MeshAccessFunction has been modified, will cause a full recomputation
of all rendering data structures.
```

<a id="sym-673590"></a>

## UMeshElementsVisualizer::OnTick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshElementsVisualizer.h, строка 154 · prototype

```
UE_API void UMeshElementsVisualizer::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0672.md#sym-671531)

Комментарий исходника

```
Client must call this every frame for changes to .Settings to be reflected in rendered result.
```

<a id="sym-673591"></a>

## UMeshElementsVisualizer::OnCreated

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshElementsVisualizer.h, строка 168 · prototype

```
UE_API void UMeshElementsVisualizer::OnCreated()
```

[Разбор связанной реализации](symbols-0672.md#sym-671509)

<a id="sym-673592"></a>

## UMeshElementsVisualizer::UpdateVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshElementsVisualizer.h, строка 172 · prototype

```
UE_API void UMeshElementsVisualizer::UpdateVisibility()
```

[Разбор связанной реализации](symbols-0672.md#sym-671532)

<a id="sym-673593"></a>

## UMeshElementsVisualizer::UpdateLineDepthBiasScale

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshElementsVisualizer.h, строка 173 · prototype

```
UE_API void UMeshElementsVisualizer::UpdateLineDepthBiasScale()
```

[Разбор связанной реализации](symbols-0672.md#sym-671529)

<a id="sym-673594"></a>

## IMeshWireframeSource::~IMeshWireframeSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshWireframeComponent.h, строка 39 · prototype

```
IMeshWireframeSource::~IMeshWireframeSource()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-673595"></a>

## IMeshWireframeSource::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshWireframeComponent.h, строка 42 · prototype

```
bool IMeshWireframeSource::IsValid() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673596"></a>

## IMeshWireframeSource::GetBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshWireframeComponent.h, строка 45 · prototype

```
FBoxSphereBounds IMeshWireframeSource::GetBounds() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673597"></a>

## IMeshWireframeSource::GetVertex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshWireframeComponent.h, строка 47 · prototype

```
FVector IMeshWireframeSource::GetVertex(int32 Index) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673598"></a>

## IMeshWireframeSource::GetEdgeCount

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshWireframeComponent.h, строка 50 · prototype

```
int32 IMeshWireframeSource::GetEdgeCount() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673599"></a>

## IMeshWireframeSource::GetMaxEdgeIndex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshWireframeComponent.h, строка 52 · prototype

```
int32 IMeshWireframeSource::GetMaxEdgeIndex() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673600"></a>

## IMeshWireframeSource::IsEdge

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshWireframeComponent.h, строка 54 · prototype

```
bool IMeshWireframeSource::IsEdge(int32 Index) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673601"></a>

## IMeshWireframeSource::GetEdge

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshWireframeComponent.h, строка 56 · prototype

```
void IMeshWireframeSource::GetEdge(int32 Index,int32 & VertexAOut,int32 & VertexBOut,EMeshEdgeType & TypeOut) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673602"></a>

## IMeshWireframeSourceProvider::~IMeshWireframeSourceProvider

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshWireframeComponent.h, строка 67 · prototype

```
IMeshWireframeSourceProvider::~IMeshWireframeSourceProvider()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-673603"></a>

## IMeshWireframeSourceProvider::AccessMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshWireframeComponent.h, строка 74 · prototype

```
void IMeshWireframeSourceProvider::AccessMesh(TFunctionRef<void (const IMeshWireframeSource &)> ProcessingFunc)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673604"></a>

## UMeshWireframeComponent::UMeshWireframeComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshWireframeComponent.h, строка 97 · prototype

```
UE_API UMeshWireframeComponent::UMeshWireframeComponent()
```

[Разбор связанной реализации](symbols-0672.md#sym-671547)

<a id="sym-673605"></a>

## UMeshWireframeComponent::SetLineMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshWireframeComponent.h, строка 100 · prototype

```
UE_API void UMeshWireframeComponent::SetLineMaterial(UMaterialInterface * InLineMaterial)
```

[Разбор связанной реализации](symbols-0672.md#sym-671551)

Комментарий исходника

```
Specify material which handles lines
```

<a id="sym-673606"></a>

## UMeshWireframeComponent::SetWireframeSourceProvider

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshWireframeComponent.h, строка 105 · prototype

```
UE_API void UMeshWireframeComponent::SetWireframeSourceProvider(TSharedPtr<IMeshWireframeSourceProvider> Provider)
```

[Разбор связанной реализации](symbols-0672.md#sym-671548)

Комментарий исходника

```
Set the wireframe source
```

<a id="sym-673607"></a>

## UMeshWireframeComponent::UpdateWireframe

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshWireframeComponent.h, строка 108 · prototype

```
UE_API void UMeshWireframeComponent::UpdateWireframe()
```

[Разбор связанной реализации](symbols-0672.md#sym-671549)

Комментарий исходника

```
Causes the rendered wireframe to be updated from its source.
```

<a id="sym-673608"></a>

## UMeshWireframeComponent::CreateSceneProxy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshWireframeComponent.h, строка 217 · prototype

```
UE_API FPrimitiveSceneProxy * UMeshWireframeComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0672.md#sym-671552)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-673609"></a>

## UMeshWireframeComponent::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshWireframeComponent.h, строка 221 · prototype

```
UE_API int32 UMeshWireframeComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671554)

Комментарий исходника

```
~ Begin UMeshComponent Interface.
```

<a id="sym-673610"></a>

## UMeshWireframeComponent::CalcBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/MeshWireframeComponent.h, строка 225 · prototype

```
UE_API FBoxSphereBounds UMeshWireframeComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671555)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-673611"></a>

## FRenderablePoint::FRenderablePoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 17 · function

```
FRenderablePoint::FRenderablePoint()
```

AST · строки 17–22

```
18 Инициализирует — : Position(ForceInitToZero) , Color(ForceInitToZero) , Size(0.f) , DepthBias(0.f)
22 Пустое тело функции.
```

<a id="sym-673612"></a>

## FRenderablePoint::FRenderablePoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 24 · function

```
FRenderablePoint::FRenderablePoint(const FVector & InPosition,const FColor & InColor,const float InSize,const float InDepthBias=0.0f)
```

AST · строки 24–29

```
25 Инициализирует — : Position(InPosition) , Color(InColor) , Size(InSize) , DepthBias(InDepthBias)
29 Пустое тело функции.
```

<a id="sym-673613"></a>

## UPointSetComponent::UPointSetComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 55 · prototype

```
UE_API UPointSetComponent::UPointSetComponent()
```

[Разбор связанной реализации](symbols-0672.md#sym-671567)

<a id="sym-673614"></a>

## UPointSetComponent::SetPointMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 59 · prototype

```
UE_API void UPointSetComponent::SetPointMaterial(UMaterialInterface * InPointMaterial)
```

[Разбор связанной реализации](symbols-0672.md#sym-671568)

Комментарий исходника

```
Specify material which handles points
```

<a id="sym-673615"></a>

## UPointSetComponent::Clear

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 63 · prototype

```
UE_API void UPointSetComponent::Clear()
```

[Разбор связанной реализации](symbols-0672.md#sym-671569)

Комментарий исходника

```
Clear all primitives
```

<a id="sym-673616"></a>

## UPointSetComponent::ReservePoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 66 · prototype

```
UE_API void UPointSetComponent::ReservePoints(const int32 MaxID)
```

[Разбор связанной реализации](symbols-0672.md#sym-671570)

Комментарий исходника

```
Reserve enough memory for up to the given ID
```

<a id="sym-673617"></a>

## UPointSetComponent::AddPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 69 · prototype

```
UE_API int32 UPointSetComponent::AddPoint(const FRenderablePoint & OverlayPoint)
```

[Разбор связанной реализации](symbols-0672.md#sym-671571)

Комментарий исходника

```
Add a point to be rendered using the component.
```

<a id="sym-673618"></a>

## UPointSetComponent::AddPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 72 · function

```
int32 UPointSetComponent::AddPoint(const FVector & InPosition,const FColor & InColor,const float InSize,const float InDepthBias=0.0f)
```

AST · строки 72–76

```
75 Возвращает AddPoint(FRenderablePoint(InPosition, InColor, InSize, InDepthBias))
```

<a id="sym-673619"></a>

## UPointSetComponent::AddPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 78 · prototype

```
UE_API int32 UPointSetComponent::AddPoints(const TArray<FRenderablePoint> & InPoints)
```

[Разбор связанной реализации](symbols-0672.md#sym-671574)

<a id="sym-673620"></a>

## UPointSetComponent::AddPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 85 · prototype

```
UE_API int32 UPointSetComponent::AddPoints(const TArray<FVector> & Positions,const FColor & InColor=FColor::Black,const float InSize=2.0f,const float InDepthBias=0.0f)
```

[Разбор связанной реализации](symbols-0672.md#sym-671573)

Комментарий исходника

```
Add points to be rendered using the component. 
@return Number of added points
```

<a id="sym-673621"></a>

## UPointSetComponent::InsertPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 93 · prototype

```
UE_API void UPointSetComponent::InsertPoint(const int32 ID,const FRenderablePoint & OverlayPoint)
```

[Разбор связанной реализации](symbols-0672.md#sym-671575)

Комментарий исходника

```
Insert a point with the given ID into the set.
```

<a id="sym-673622"></a>

## UPointSetComponent::GetPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 96 · prototype

```
UE_API const FRenderablePoint & UPointSetComponent::GetPoint(const int32 ID)
```

[Разбор связанной реализации](symbols-0672.md#sym-671576)

Комментарий исходника

```
Retrieve a point with the given id.
```

<a id="sym-673623"></a>

## UPointSetComponent::SetPointPosition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 99 · prototype

```
UE_API void UPointSetComponent::SetPointPosition(const int32 ID,const FVector & NewPosition)
```

[Разбор связанной реализации](symbols-0672.md#sym-671579)

Комментарий исходника

```
Sets the position of a point (assumes its existence).
```

<a id="sym-673624"></a>

## UPointSetComponent::SetPointColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 102 · prototype

```
UE_API void UPointSetComponent::SetPointColor(const int32 ID,const FColor & NewColor)
```

[Разбор связанной реализации](symbols-0672.md#sym-671577)

Комментарий исходника

```
Sets the color of a point
```

<a id="sym-673625"></a>

## UPointSetComponent::SetPointSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 105 · prototype

```
UE_API void UPointSetComponent::SetPointSize(const int32 ID,const float NewSize)
```

[Разбор связанной реализации](symbols-0672.md#sym-671578)

Комментарий исходника

```
Sets the size of a point
```

<a id="sym-673626"></a>

## UPointSetComponent::SetAllPointsColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 108 · prototype

```
UE_API void UPointSetComponent::SetAllPointsColor(const FColor & NewColor)
```

[Разбор связанной реализации](symbols-0672.md#sym-671580)

Комментарий исходника

```
Sets the color of all points currently in the set.
```

<a id="sym-673627"></a>

## UPointSetComponent::SetAllPointsSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 111 · prototype

```
UE_API void UPointSetComponent::SetAllPointsSize(float NewSize)
```

[Разбор связанной реализации](symbols-0672.md#sym-671581)

Комментарий исходника

```
Sets the size of all points currently in the set.
```

<a id="sym-673628"></a>

## UPointSetComponent::SetAllPointsDepthBias

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 114 · prototype

```
UE_API void UPointSetComponent::SetAllPointsDepthBias(float NewDepthBias)
```

[Разбор связанной реализации](symbols-0672.md#sym-671582)

Комментарий исходника

```
Sets the depth bias of all points currently in the set.
```

<a id="sym-673629"></a>

## UPointSetComponent::RemovePoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 117 · prototype

```
UE_API void UPointSetComponent::RemovePoint(const int32 ID)
```

[Разбор связанной реализации](symbols-0672.md#sym-671583)

Комментарий исходника

```
Remove a point from the set.
```

<a id="sym-673630"></a>

## UPointSetComponent::IsPointValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 120 · prototype

```
UE_API bool UPointSetComponent::IsPointValid(const int32 ID) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671584)

Комментарий исходника

```
Queries whether a point with the given ID exists
```

<a id="sym-673631"></a>

## UPointSetComponent::AddPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 130 · prototype

```
UE_API void UPointSetComponent::AddPoints(int32 NumIndices,TFunctionRef<void (int32 Index,TArray<FRenderablePoint> & PointsOut)> PointGenFunc,int32 PointsPerIndexHint=-1,bool bDeferRenderStateDirty=false)
```

[Разбор связанной реализации](symbols-0672.md#sym-671588)

Комментарий исходника

```
Add a set of points for each index in a sequence
@param NumIndices iterate from 0...NumIndices and call PointGenFunc() for each value
@param PointGenFunc called to fetch the points for an index, callee filles PointsOut array (reset before each call)
@param PointsPerIndexHint if > 0, will reserve space for NumIndices*PointsPerIndexHint new points
```

<a id="sym-673632"></a>

## UPointSetComponent::CreateSceneProxy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 139 · prototype

```
UE_API FPrimitiveSceneProxy * UPointSetComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0672.md#sym-671585)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-673633"></a>

## UPointSetComponent::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 143 · prototype

```
UE_API int32 UPointSetComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671586)

Комментарий исходника

```
~ Begin UMeshComponent Interface.
```

<a id="sym-673634"></a>

## UPointSetComponent::CalcBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 147 · prototype

```
UE_API FBoxSphereBounds UPointSetComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671587)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-673635"></a>

## UPointSetComponent::AddPointInternal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PointSetComponent.h, строка 161 · prototype

```
UE_API int32 UPointSetComponent::AddPointInternal(const FRenderablePoint & Point)
```

[Разбор связанной реализации](symbols-0672.md#sym-671572)

<a id="sym-673636"></a>

## UPolyEditPreviewMesh::InitializeStaticType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PolyEditPreviewMesh.h, строка 28 · prototype

```
UE_API void UPolyEditPreviewMesh::InitializeStaticType(const FDynamicMesh3 * SourceMesh,const TArray<int32> & Triangles,const FTransform3d * MeshTransform=nullptr)
```

[Разбор связанной реализации](symbols-0672.md#sym-671602)

<a id="sym-673637"></a>

## UPolyEditPreviewMesh::UpdateStaticType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PolyEditPreviewMesh.h, строка 30 · prototype

```
UE_API void UPolyEditPreviewMesh::UpdateStaticType(TFunctionRef<void (FDynamicMesh3 &)> UpdateMeshFunc,bool bFullRecalculate)
```

[Разбор связанной реализации](symbols-0672.md#sym-671603)

<a id="sym-673638"></a>

## UPolyEditPreviewMesh::MakeStaticTypeTargetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PolyEditPreviewMesh.h, строка 31 · prototype

```
UE_API void UPolyEditPreviewMesh::MakeStaticTypeTargetMesh(FDynamicMesh3 & TargetMesh)
```

[Разбор связанной реализации](symbols-0672.md#sym-671604)

<a id="sym-673639"></a>

## UPolyEditPreviewMesh::InitializeExtrudeType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PolyEditPreviewMesh.h, строка 37 · prototype

```
UE_API void UPolyEditPreviewMesh::InitializeExtrudeType(const FDynamicMesh3 * SourceMesh,const TArray<int32> & Triangles,const FVector3d & TransformedOffsetDirection,const FTransform3d * MeshTransform=nullptr,bool bDeleteExtrudeBaseFaces=true)
```

[Разбор связанной реализации](symbols-0672.md#sym-671589)

<a id="sym-673640"></a>

## UPolyEditPreviewMesh::InitializeExtrudeType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PolyEditPreviewMesh.h, строка 41 · prototype

```
UE_API void UPolyEditPreviewMesh::InitializeExtrudeType(FDynamicMesh3 && BaseMesh,const FVector3d & TransformedOffsetDirection,const FTransform3d * MeshTransform=nullptr,bool bDeleteExtrudeBaseFaces=true)
```

[Разбор связанной реализации](symbols-0672.md#sym-671590)

<a id="sym-673641"></a>

## UPolyEditPreviewMesh::UpdateExtrudeType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PolyEditPreviewMesh.h, строка 46 · prototype

```
UE_API void UPolyEditPreviewMesh::UpdateExtrudeType(double NewOffset,bool bUseNormalDirection=false)
```

[Разбор связанной реализации](symbols-0672.md#sym-671591)

Комментарий исходника

```
Update extrude-type preview mesh by moving existing offset vertices
```

<a id="sym-673642"></a>

## UPolyEditPreviewMesh::UpdateExtrudeType_FaceNormalAvg

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PolyEditPreviewMesh.h, строка 48 · prototype

```
UE_API void UPolyEditPreviewMesh::UpdateExtrudeType_FaceNormalAvg(double NewOffset)
```

[Разбор связанной реализации](symbols-0672.md#sym-671593)

Комментарий исходника

```
Update extrude-type preview mesh by moving existing offset vertices along their connected triangle normals and then averaging positions
```

<a id="sym-673643"></a>

## UPolyEditPreviewMesh::UpdateExtrudeType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PolyEditPreviewMesh.h, строка 50 · prototype

```
UE_API void UPolyEditPreviewMesh::UpdateExtrudeType(TFunctionRef<void (FDynamicMesh3 &)> UpdateMeshFunc,bool bFullRecalculate)
```

[Разбор связанной реализации](symbols-0672.md#sym-671596)

Комментарий исходника

```
Update extrude-type preview mesh using external function. if bFullRecalculate, mesh is re-initialized w/ initial extrusion patch SourceMesh before calling function
```

<a id="sym-673644"></a>

## UPolyEditPreviewMesh::MakeExtrudeTypeHitTargetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PolyEditPreviewMesh.h, строка 52 · prototype

```
UE_API void UPolyEditPreviewMesh::MakeExtrudeTypeHitTargetMesh(FDynamicMesh3 & TargetMesh,bool bUseNormalDirection=false)
```

[Разбор связанной реализации](symbols-0672.md#sym-671597)

Комментарий исходника

```
Make a hit-target mesh that is an infinite extrusion along extrude direction. If bUseNormalDirection, use per-vertex normals instead
```

<a id="sym-673645"></a>

## UPolyEditPreviewMesh::InitializeInsetType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PolyEditPreviewMesh.h, строка 59 · prototype

```
UE_API void UPolyEditPreviewMesh::InitializeInsetType(const FDynamicMesh3 * SourceMesh,const TArray<int32> & Triangles,const FTransform3d * MeshTransform=nullptr)
```

[Разбор связанной реализации](symbols-0672.md#sym-671599)

<a id="sym-673646"></a>

## UPolyEditPreviewMesh::UpdateInsetType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PolyEditPreviewMesh.h, строка 61 · prototype

```
UE_API void UPolyEditPreviewMesh::UpdateInsetType(double NewOffset,bool bReproject=false,double Softness=0.0,double AreaScaleT=1.0,bool bBoundaryOnly=false)
```

[Разбор связанной реализации](symbols-0672.md#sym-671600)

<a id="sym-673647"></a>

## UPolyEditPreviewMesh::MakeInsetTypeTargetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PolyEditPreviewMesh.h, строка 64 · prototype

```
UE_API void UPolyEditPreviewMesh::MakeInsetTypeTargetMesh(FDynamicMesh3 & TargetMeshOut)
```

[Разбор связанной реализации](symbols-0672.md#sym-671601)

Комментарий исходника

```
@param TargetMeshOut Will be populated with the initial edit patch mesh transformed to world space via the preview mesh transform
```

<a id="sym-673648"></a>

## UPolyEditPreviewMesh::ApplyTranslationToPreview

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PolyEditPreviewMesh.h, строка 66 · function

```
void UPolyEditPreviewMesh::ApplyTranslationToPreview(const FTransform & TransformIn,FTransform & TranslationOut,FTransform & RotateScaleOut)
```

AST · строки 66–72

```
68 Записывает в TranslationOut значение FTransform(TransformIn.GetTranslation())
69 Вызывает SetTransform(TranslationOut)
70 Записывает в RotateScaleOut значение TransformIn
71 Вызывает RotateScaleOut.SetTranslation(FVector::ZeroVector)
```

<a id="sym-673649"></a>

## APreviewGeometryActor::APreviewGeometryActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 23 · function

```
APreviewGeometryActor::APreviewGeometryActor()
```

AST · строки 23–29

```
25 Ветка препроцессора — #if WITH_EDITORONLY_DATA
27   Записывает в bListedInSceneOutliner значение false
```

<a id="sym-673650"></a>

## UPreviewGeometry::~UPreviewGeometry

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 45 · prototype

```
UE_API UPreviewGeometry::~UPreviewGeometry()
```

[Разбор связанной реализации](symbols-0672.md#sym-671605)

<a id="sym-673651"></a>

## UPreviewGeometry::CreateInWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 51 · prototype

```
UE_API void UPreviewGeometry::CreateInWorld(UWorld * World,const FTransform & WithTransform)
```

[Разбор связанной реализации](symbols-0672.md#sym-671606)

Комментарий исходника

```
Create preview mesh in the World with the given transform
```

<a id="sym-673652"></a>

## UPreviewGeometry::Disconnect

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 57 · prototype

```
UE_API void UPreviewGeometry::Disconnect()
```

[Разбор связанной реализации](symbols-0672.md#sym-671607)

Комментарий исходника

```
Remove and destroy preview mesh
```

<a id="sym-673653"></a>

## UPreviewGeometry::GetActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 61 · function

```
APreviewGeometryActor * UPreviewGeometry::GetActor() const
```

AST · строки 61–61

```
61 Возвращает ParentActor
```

<a id="sym-673654"></a>

## UPreviewGeometry::GetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 68 · prototype

```
UE_API FTransform UPreviewGeometry::GetTransform() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671608)

Комментарий исходника

```
Get the current transform on the preview
```

<a id="sym-673655"></a>

## UPreviewGeometry::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 73 · prototype

```
UE_API void UPreviewGeometry::SetTransform(const FTransform & UseTransform)
```

[Разбор связанной реализации](symbols-0672.md#sym-671609)

Комментарий исходника

```
Set the transform on the preview mesh
```

<a id="sym-673656"></a>

## UPreviewGeometry::SetAllVisible

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 79 · prototype

```
UE_API void UPreviewGeometry::SetAllVisible(bool bVisible)
```

[Разбор связанной реализации](symbols-0672.md#sym-671610)

Комментарий исходника

```
Set visibility state of the preview mesh
```

<a id="sym-673657"></a>

## UPreviewGeometry::AddTriangleSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 88 · prototype

```
UE_API UTriangleSetComponent * UPreviewGeometry::AddTriangleSet(const FString & TriangleSetIdentifier)
```

[Разбор связанной реализации](symbols-0672.md#sym-671611)

Комментарий исходника

```
Create a new triangle set with the given TriangleSetIdentifier and return it
```

<a id="sym-673658"></a>

## UPreviewGeometry::FindTriangleSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 92 · prototype

```
UE_API UTriangleSetComponent * UPreviewGeometry::FindTriangleSet(const FString & TriangleSetIdentifier)
```

[Разбор связанной реализации](symbols-0672.md#sym-671612)

Комментарий исходника

```
@return the TriangleSetComponent with the given TriangleSetIdentifier, or nullptr if not found
```

<a id="sym-673659"></a>

## UPreviewGeometry::UpdateTriangleSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 103 · function

```
void UPreviewGeometry::UpdateTriangleSet(const FString & TriangleSetIdentifier,UpdateFuncType UpdateFunc)
```

AST · строки 103–110

```
105 Объявляет — UTriangleSetComponent* TriangleSet = FindTriangleSet(TriangleSetIdentifier);
106 Если (TriangleSet)
108   Вызывает UpdateFunc(TriangleSet)
```

<a id="sym-673660"></a>

## UPreviewGeometry::UpdateAllTriangleSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 116 · function

```
void UPreviewGeometry::UpdateAllTriangleSets(UpdateFuncType UpdateFunc)
```

AST · строки 116–122

```
118 Перебор — for (TPair<FString, TObjectPtr<UTriangleSetComponent>> Entry : TriangleSets)
120   Вызывает UpdateFunc(Entry.Value)
```

<a id="sym-673661"></a>

## UPreviewGeometry::CreateOrUpdateTriangleSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 128 · prototype

```
UE_API UTriangleSetComponent * UPreviewGeometry::CreateOrUpdateTriangleSet(const FString & TriangleSetIdentifier,int32 NumIndices,TFunctionRef<void (int32 Index,TArray<FRenderableTriangle> & TrianglesOut)> TriangleGenFunc,int32 TrianglesPerIndexHint=-1)
```

[Разбор связанной реализации](symbols-0672.md#sym-671613)

Комментарий исходника

```
Add a set of triangles produced by calling TriangleGenFunc for each index in range [0,NumIndices)
@return the created or updated triangle set
```

<a id="sym-673662"></a>

## UPreviewGeometry::RemoveTriangleSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 138 · prototype

```
UE_API bool UPreviewGeometry::RemoveTriangleSet(const FString & TriangleSetIdentifier,bool bDestroy=true)
```

[Разбор связанной реализации](symbols-0672.md#sym-671618)

Комментарий исходника

```
Remove the TriangleSetComponent with the given TriangleSetIdentifier
@param bDestroy if true, component will unregistered and destroyed.
@return true if the TriangleSetComponent was found and removed
```

<a id="sym-673663"></a>

## UPreviewGeometry::RemoveAllTriangleSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 145 · prototype

```
UE_API void UPreviewGeometry::RemoveAllTriangleSets(bool bDestroy=true)
```

[Разбор связанной реализации](symbols-0672.md#sym-671619)

Комментарий исходника

```
Remove all TriangleSetComponents
@param bDestroy if true, the components will unregistered and destroyed.
```

<a id="sym-673664"></a>

## UPreviewGeometry::AddLineSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 154 · prototype

```
UE_API ULineSetComponent * UPreviewGeometry::AddLineSet(const FString & LineSetIdentifier)
```

[Разбор связанной реализации](symbols-0672.md#sym-671614)

Комментарий исходника

```
Create a new line set with the given LineSetIdentifier and return it
```

<a id="sym-673665"></a>

## UPreviewGeometry::FindLineSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 158 · prototype

```
UE_API ULineSetComponent * UPreviewGeometry::FindLineSet(const FString & LineSetIdentifier)
```

[Разбор связанной реализации](symbols-0672.md#sym-671615)

Комментарий исходника

```
@return the LineSetComponent with the given LineSetIdentifier, or nullptr if not found
```

<a id="sym-673666"></a>

## UPreviewGeometry::RemoveLineSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 166 · prototype

```
UE_API bool UPreviewGeometry::RemoveLineSet(const FString & LineSetIdentifier,bool bDestroy=true)
```

[Разбор связанной реализации](symbols-0672.md#sym-671616)

Комментарий исходника

```
Remove the LineSetComponent with the given LineSetIdentifier
@param bDestroy if true, component will unregistered and destroyed. 
@return true if the LineSetComponent was found and removed
```

<a id="sym-673667"></a>

## UPreviewGeometry::RemoveAllLineSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 173 · prototype

```
UE_API void UPreviewGeometry::RemoveAllLineSets(bool bDestroy=true)
```

[Разбор связанной реализации](symbols-0672.md#sym-671617)

Комментарий исходника

```
Remove all LineSetComponents
@param bDestroy if true, the components will unregistered and destroyed.
```

<a id="sym-673668"></a>

## UPreviewGeometry::SetLineSetVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 180 · prototype

```
UE_API bool UPreviewGeometry::SetLineSetVisibility(const FString & LineSetIdentifier,bool bVisible)
```

[Разбор связанной реализации](symbols-0672.md#sym-671620)

Комментарий исходника

```
Set the visibility of the LineSetComponent with the given LineSetIdentifier
@return true if the LineSetComponent was found and updated
```

<a id="sym-673669"></a>

## UPreviewGeometry::SetLineSetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 187 · prototype

```
UE_API bool UPreviewGeometry::SetLineSetMaterial(const FString & LineSetIdentifier,UMaterialInterface * NewMaterial)
```

[Разбор связанной реализации](symbols-0672.md#sym-671621)

Комментарий исходника

```
Set the Material of the LineSetComponent with the given LineSetIdentifier
@return true if the LineSetComponent was found and updated
```

<a id="sym-673670"></a>

## UPreviewGeometry::SetAllLineSetsMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 193 · prototype

```
UE_API void UPreviewGeometry::SetAllLineSetsMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0672.md#sym-671622)

Комментарий исходника

```
Set the Material of all LineSetComponents
```

<a id="sym-673671"></a>

## UPreviewGeometry::UpdateLineSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 205 · function

```
void UPreviewGeometry::UpdateLineSet(const FString & LineSetIdentifier,UpdateFuncType UpdateFunc)
```

AST · строки 205–212

```
207 Объявляет — ULineSetComponent* LineSet = FindLineSet(LineSetIdentifier);
208 Если (LineSet)
210   Вызывает UpdateFunc(LineSet)
```

<a id="sym-673672"></a>

## UPreviewGeometry::UpdateAllLineSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 218 · function

```
void UPreviewGeometry::UpdateAllLineSets(UpdateFuncType UpdateFunc)
```

AST · строки 218–224

```
220 Перебор — for (TPair<FString, TObjectPtr<ULineSetComponent>> Entry : LineSets)
222   Вызывает UpdateFunc(Entry.Value)
```

<a id="sym-673673"></a>

## UPreviewGeometry::CreateOrUpdateLineSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 230 · prototype

```
UE_API ULineSetComponent * UPreviewGeometry::CreateOrUpdateLineSet(const FString & LineSetIdentifier,int32 NumIndices,TFunctionRef<void (int32 Index,TArray<FRenderableLine> & LinesOut)> LineGenFunc,int32 LinesPerIndexHint=-1)
```

[Разбор связанной реализации](symbols-0672.md#sym-671623)

Комментарий исходника

```
Add a set of lines produced by calling LineGenFunc for each index in range [0,NumIndices)
@return the created or updated line set
```

<a id="sym-673674"></a>

## UPreviewGeometry::AddPointSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 240 · prototype

```
UE_API UPointSetComponent * UPreviewGeometry::AddPointSet(const FString & PointSetIdentifier)
```

[Разбор связанной реализации](symbols-0672.md#sym-671624)

Комментарий исходника

```
Create a new point set with the given PointSetIdentifier and return it
```

<a id="sym-673675"></a>

## UPreviewGeometry::FindPointSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 244 · prototype

```
UE_API UPointSetComponent * UPreviewGeometry::FindPointSet(const FString & PointSetIdentifier)
```

[Разбор связанной реализации](symbols-0672.md#sym-671625)

Комментарий исходника

```
@return the PointSetComponent with the given PointSetIdentifier, or nullptr if not found
```

<a id="sym-673676"></a>

## UPreviewGeometry::RemovePointSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 252 · prototype

```
UE_API bool UPreviewGeometry::RemovePointSet(const FString & PointSetIdentifier,bool bDestroy=true)
```

[Разбор связанной реализации](symbols-0672.md#sym-671627)

Комментарий исходника

```
Remove the PointSetComponent with the given PointSetIdentifier
@param bDestroy if true, component will unregistered and destroyed. 
@return true if the PointSetComponent was found and removed
```

<a id="sym-673677"></a>

## UPreviewGeometry::RemoveAllPointSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 259 · prototype

```
UE_API void UPreviewGeometry::RemoveAllPointSets(bool bDestroy=true)
```

[Разбор связанной реализации](symbols-0672.md#sym-671628)

Комментарий исходника

```
Remove all PointSetComponents
@param bDestroy if true, the components will unregistered and destroyed.
```

<a id="sym-673678"></a>

## UPreviewGeometry::SetPointSetVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 266 · prototype

```
UE_API bool UPreviewGeometry::SetPointSetVisibility(const FString & PointSetIdentifier,bool bVisible)
```

[Разбор связанной реализации](symbols-0672.md#sym-671629)

Комментарий исходника

```
Set the visibility of the PointSetComponent with the given PointSetIdentifier
@return true if the PointSetComponent was found and updated
```

<a id="sym-673679"></a>

## UPreviewGeometry::SetPointSetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 273 · prototype

```
UE_API bool UPreviewGeometry::SetPointSetMaterial(const FString & PointSetIdentifier,UMaterialInterface * NewMaterial)
```

[Разбор связанной реализации](symbols-0672.md#sym-671630)

Комментарий исходника

```
Set the Material of the PointSetComponent with the given PointSetIdentifier
@return true if the PointSetComponent was found and updated
```

<a id="sym-673680"></a>

## UPreviewGeometry::SetAllPointSetsMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 279 · prototype

```
UE_API void UPreviewGeometry::SetAllPointSetsMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0672.md#sym-671631)

Комментарий исходника

```
Set the Material of all PointSetComponents
```

<a id="sym-673681"></a>

## UPreviewGeometry::UpdatePointSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 291 · function

```
void UPreviewGeometry::UpdatePointSet(const FString & PointSetIdentifier,UpdateFuncType UpdateFunc)
```

AST · строки 291–298

```
293 Объявляет — UPointSetComponent* PointSet = FindPointSet(PointSetIdentifier);
294 Если (PointSet)
296   Вызывает UpdateFunc(PointSet)
```

<a id="sym-673682"></a>

## UPreviewGeometry::UpdateAllPointSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 304 · function

```
void UPreviewGeometry::UpdateAllPointSets(UpdateFuncType UpdateFunc)
```

AST · строки 304–310

```
306 Перебор — for (TPair<FString, TObjectPtr<UPointSetComponent>> Entry : PointSets)
308   Вызывает UpdateFunc(Entry.Value)
```

<a id="sym-673683"></a>

## UPreviewGeometry::CreateOrUpdatePointSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 315 · prototype

```
UE_API void UPreviewGeometry::CreateOrUpdatePointSet(const FString & PointSetIdentifier,int32 NumIndices,TFunctionRef<void (int32 Index,TArray<FRenderablePoint> & PointsOut)> PointGenFunc,int32 PointsPerIndexHint=-1)
```

[Разбор связанной реализации](symbols-0672.md#sym-671626)

Комментарий исходника

```
Add a set of points produced by calling PointGenFunc for each index in range [0,NumIndices)
```

<a id="sym-673684"></a>

## UPreviewGeometry::OnCreated

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 349 · function

```
void UPreviewGeometry::OnCreated()
```

AST · строки 349–349

```
349 Пустое тело функции.
```

<a id="sym-673685"></a>

## UPreviewGeometry::OnDisconnected

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/PreviewGeometryActor.h, строка 352 · function

```
void UPreviewGeometry::OnDisconnected()
```

AST · строки 352–352

```
352 Пустое тело функции.
```

<a id="sym-673686"></a>

## FRenderableTriangleVertex::FRenderableTriangleVertex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/TriangleSetComponent.h, строка 20 · function

```
FRenderableTriangleVertex::FRenderableTriangleVertex()
```

AST · строки 20–25

```
21 Инициализирует — : Position(ForceInitToZero) , UV(ForceInitToZero) , Normal(ForceInitToZero) , Color(ForceInitToZero)
25 Пустое тело функции.
```

<a id="sym-673687"></a>

## FRenderableTriangleVertex::FRenderableTriangleVertex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/TriangleSetComponent.h, строка 27 · function

```
FRenderableTriangleVertex::FRenderableTriangleVertex(const FVector & InPosition,const FVector2D & InUV,const FVector & InNormal,const FColor & InColor)
```

AST · строки 27–33

```
28 Инициализирует — : Position( InPosition ), UV( InUV ), Normal( InNormal ), Color( InColor )
32 Пустое тело функции.
```

<a id="sym-673688"></a>

## FRenderableTriangle::FRenderableTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/TriangleSetComponent.h, строка 54 · function

```
FRenderableTriangle::FRenderableTriangle()
```

AST · строки 54–59

```
55 Инициализирует — : Material(nullptr) , Vertex0() , Vertex1() , Vertex2()
59 Пустое тело функции.
```

<a id="sym-673689"></a>

## FRenderableTriangle::FRenderableTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/TriangleSetComponent.h, строка 61 · function

```
FRenderableTriangle::FRenderableTriangle(UMaterialInterface * InMaterial,const FRenderableTriangleVertex & InVertex0,const FRenderableTriangleVertex & InVertex1,const FRenderableTriangleVertex & InVertex2)
```

AST · строки 61–68

```
63 Инициализирует — : Material( InMaterial ), Vertex0( InVertex0 ), Vertex1( InVertex1 ), Vertex2( InVertex2 )
67 Пустое тело функции.
```

<a id="sym-673690"></a>

## UTriangleSetComponent::UTriangleSetComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/TriangleSetComponent.h, строка 93 · prototype

```
UE_API UTriangleSetComponent::UTriangleSetComponent()
```

[Разбор связанной реализации](symbols-0672.md#sym-671643)

<a id="sym-673691"></a>

## UTriangleSetComponent::Clear

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/TriangleSetComponent.h, строка 96 · prototype

```
UE_API void UTriangleSetComponent::Clear()
```

[Разбор связанной реализации](symbols-0672.md#sym-671645)

Комментарий исходника

```
Clear the triangle set
```

<a id="sym-673692"></a>

## UTriangleSetComponent::ReserveTriangles

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/TriangleSetComponent.h, строка 99 · prototype

```
UE_API void UTriangleSetComponent::ReserveTriangles(const int32 MaxID)
```

[Разбор связанной реализации](symbols-0672.md#sym-671646)

Комментарий исходника

```
Reserve enough memory for up to the given ID (for inserting via ID)
```

<a id="sym-673693"></a>

## UTriangleSetComponent::AddTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/TriangleSetComponent.h, строка 102 · prototype

```
UE_API int32 UTriangleSetComponent::AddTriangle(const FRenderableTriangle & OverlayTriangle)
```

[Разбор связанной реализации](symbols-0672.md#sym-671647)

Комментарий исходника

```
Add a triangle to be rendered using the component.
```

<a id="sym-673694"></a>

## UTriangleSetComponent::InsertTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/TriangleSetComponent.h, строка 105 · prototype

```
UE_API void UTriangleSetComponent::InsertTriangle(const int32 ID,const FRenderableTriangle & OverlayTriangle)
```

[Разбор связанной реализации](symbols-0672.md#sym-671650)

Комментарий исходника

```
Insert a triangle with the given ID to be rendered using the component.
```

<a id="sym-673695"></a>

## UTriangleSetComponent::RemoveTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/TriangleSetComponent.h, строка 108 · prototype

```
UE_API void UTriangleSetComponent::RemoveTriangle(const int32 ID)
```

[Разбор связанной реализации](symbols-0672.md#sym-671651)

Комментарий исходника

```
Remove a triangle from the component.
```

<a id="sym-673696"></a>

## UTriangleSetComponent::IsTriangleValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/TriangleSetComponent.h, строка 111 · prototype

```
UE_API bool UTriangleSetComponent::IsTriangleValid(const int32 ID) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671654)

Комментарий исходника

```
Queries whether a triangle with the given ID exists in the component.
```

<a id="sym-673697"></a>

## UTriangleSetComponent::SetAllTrianglesColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/TriangleSetComponent.h, строка 114 · prototype

```
UE_API void UTriangleSetComponent::SetAllTrianglesColor(const FColor & NewColor)
```

[Разбор связанной реализации](symbols-0672.md#sym-671655)

Комментарий исходника

```
Sets the color of all existing triangles
```

<a id="sym-673698"></a>

## UTriangleSetComponent::SetAllTrianglesMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/TriangleSetComponent.h, строка 117 · prototype

```
UE_API void UTriangleSetComponent::SetAllTrianglesMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0672.md#sym-671656)

Комментарий исходника

```
Sets the materials of all existing triangles
```

<a id="sym-673699"></a>

## UTriangleSetComponent::AddTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/TriangleSetComponent.h, строка 123 · prototype

```
UE_API int32 UTriangleSetComponent::AddTriangle(const FVector & A,const FVector & B,const FVector & C,const FVector & Normal,const FColor & Color,UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0672.md#sym-671652)

Комментарий исходника

```
Add a triangle with the given vertices, normal, Color, and Material
@return ID of the triangle created
```

<a id="sym-673700"></a>

## UTriangleSetComponent::AddQuad

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/TriangleSetComponent.h, строка 129 · prototype

```
UE_API UE::Geometry::FIndex2i UTriangleSetComponent::AddQuad(const FVector & A,const FVector & B,const FVector & C,const FVector & D,const FVector & Normal,const FColor & Color,UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0672.md#sym-671653)

Комментарий исходника

```
Add a Quad (two triangles) with the given vertices, normal, Color, and Material
@return ID of the two triangles created
```

<a id="sym-673701"></a>

## UTriangleSetComponent::AddTriangles

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/TriangleSetComponent.h, строка 139 · prototype

```
UE_API void UTriangleSetComponent::AddTriangles(int32 NumIndices,TFunctionRef<void (int32 Index,TArray<FRenderableTriangle> & TrianglesOut)> TriangleGenFunc,int32 TrianglesPerIndexHint=-1,bool bDeferRenderStateDirty=false)
```

[Разбор связанной реализации](symbols-0672.md#sym-671649)

Комментарий исходника

```
Add a set of triangles for each index in a sequence
@param NumIndices iterate from 0...NumIndices and call TriangleGenFunc() for each value
@param TriangleGenFunc called to fetch the triangles for an index, callee filles TrianglesOut array (reset before each call)
@param TrianglesPerIndexHint if > 0, will reserve space for NumIndices*TrianglesPerIndexHint new triangles
```

<a id="sym-673702"></a>

## UTriangleSetComponent::CreateSceneProxy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/TriangleSetComponent.h, строка 148 · prototype

```
UE_API FPrimitiveSceneProxy * UTriangleSetComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0672.md#sym-671657)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-673703"></a>

## UTriangleSetComponent::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/TriangleSetComponent.h, строка 152 · prototype

```
UE_API int32 UTriangleSetComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671658)

Комментарий исходника

```
~ Begin UMeshComponent Interface.
```

<a id="sym-673704"></a>

## UTriangleSetComponent::CalcBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/TriangleSetComponent.h, строка 156 · prototype

```
UE_API FBoxSphereBounds UTriangleSetComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671659)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-673705"></a>

## UTriangleSetComponent::FindOrAddMaterialIndex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/TriangleSetComponent.h, строка 159 · prototype

```
UE_API int32 UTriangleSetComponent::FindOrAddMaterialIndex(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0672.md#sym-671644)

<a id="sym-673706"></a>

## UTriangleSetComponent::AddTriangleInternal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/TriangleSetComponent.h, строка 171 · prototype

```
UE_API int32 UTriangleSetComponent::AddTriangleInternal(const FRenderableTriangle & OverlayTriangle)
```

[Разбор связанной реализации](symbols-0672.md#sym-671648)

<a id="sym-673707"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/UVLayoutPreview.h, строка 14 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-673708"></a>

## UUVLayoutPreview::~UUVLayoutPreview

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/UVLayoutPreview.h, строка 74 · prototype

```
UE_API UUVLayoutPreview::~UUVLayoutPreview()
```

[Разбор связанной реализации](symbols-0672.md#sym-671660)

<a id="sym-673709"></a>

## UUVLayoutPreview::CreateInWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/UVLayoutPreview.h, строка 80 · prototype

```
UE_API void UUVLayoutPreview::CreateInWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0672.md#sym-671661)

Комментарий исходника

```
Create preview mesh in the World with the given transform
```

<a id="sym-673710"></a>

## UUVLayoutPreview::Disconnect

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/UVLayoutPreview.h, строка 85 · prototype

```
UE_API void UUVLayoutPreview::Disconnect()
```

[Разбор связанной реализации](symbols-0672.md#sym-671665)

Комментарий исходника

```
Remove and destroy preview mesh
```

<a id="sym-673711"></a>

## UUVLayoutPreview::SetSourceMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/UVLayoutPreview.h, строка 91 · prototype

```
UE_API void UUVLayoutPreview::SetSourceMaterials(const FComponentMaterialSet & MaterialSet)
```

[Разбор связанной реализации](symbols-0672.md#sym-671666)

Комментарий исходника

```
Configure material set for UV-space preview mesh
```

<a id="sym-673712"></a>

## UUVLayoutPreview::SetSourceWorldPosition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/UVLayoutPreview.h, строка 97 · prototype

```
UE_API void UUVLayoutPreview::SetSourceWorldPosition(FTransform WorldTransform,FBox WorldBounds)
```

[Разбор связанной реализации](symbols-0672.md#sym-671667)

Комментарий исходника

```
Specify the current world transform/bounds for the target object. 
UV layout preview is positioned relative to this box
```

<a id="sym-673713"></a>

## UUVLayoutPreview::SetCurrentCameraState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/UVLayoutPreview.h, строка 102 · prototype

```
UE_API void UUVLayoutPreview::SetCurrentCameraState(const FViewCameraState & CameraState)
```

[Разбор связанной реализации](symbols-0672.md#sym-671668)

Комментарий исходника

```
Update the current camera state, used to auto-position the UV layout preview
```

<a id="sym-673714"></a>

## UUVLayoutPreview::UpdateUVMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/UVLayoutPreview.h, строка 107 · prototype

```
UE_API void UUVLayoutPreview::UpdateUVMesh(const FDynamicMesh3 * SourceMesh,int32 SourceUVLayer=0)
```

[Разбор связанной реализации](symbols-0672.md#sym-671674)

Комментарий исходника

```
Notify the UV Layout Preview that the source UVs have been modified
```

<a id="sym-673715"></a>

## UUVLayoutPreview::OnTick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/UVLayoutPreview.h, строка 112 · prototype

```
UE_API void UUVLayoutPreview::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0672.md#sym-671672)

Комментарий исходника

```
Tick the UV Layout Preview, allowing it to update various settings
```

<a id="sym-673716"></a>

## UUVLayoutPreview::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/UVLayoutPreview.h, строка 117 · prototype

```
UE_API void UUVLayoutPreview::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0672.md#sym-671671)

Комментарий исходника

```
Render the UV Layout Preview, allowing it to update various settings
```

<a id="sym-673717"></a>

## UUVLayoutPreview::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/UVLayoutPreview.h, строка 123 · prototype

```
UE_API void UUVLayoutPreview::SetTransform(const FTransform & UseTransform)
```

[Разбор связанной реализации](symbols-0672.md#sym-671669)

Комментарий исходника

```
Set the transform on the UV Layout preview mesh
```

<a id="sym-673718"></a>

## UUVLayoutPreview::SetVisible

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/UVLayoutPreview.h, строка 128 · prototype

```
UE_API void UUVLayoutPreview::SetVisible(bool bVisible)
```

[Разбор связанной реализации](symbols-0672.md#sym-671670)

Комментарий исходника

```
Set the visibility of the UV Layout  preview mesh
```

<a id="sym-673719"></a>

## UUVLayoutPreview::RecalculatePosition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/UVLayoutPreview.h, строка 156 · prototype

```
UE_API void UUVLayoutPreview::RecalculatePosition()
```

[Разбор связанной реализации](symbols-0672.md#sym-671675)

<a id="sym-673720"></a>

## UUVLayoutPreview::GetCurrentScale

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Drawing/UVLayoutPreview.h, строка 169 · prototype

```
UE_API float UUVLayoutPreview::GetCurrentScale()
```

[Разбор связанной реализации](symbols-0672.md#sym-671673)

<a id="sym-673721"></a>

## UInteractiveToolActivity::~UInteractiveToolActivity

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/InteractiveToolActivity.h, строка 71 · prototype

```
UInteractiveToolActivity::~UInteractiveToolActivity()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-673722"></a>

## UInteractiveToolActivity::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/InteractiveToolActivity.h, строка 76 · function

```
void UInteractiveToolActivity::Setup(UInteractiveTool * ParentToolIn)
```

Передаёт управление Super::Setup с аргументами ParentToolIn. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает Super::Setup(ParentToolIn)
```

<a id="sym-673723"></a>

## UInteractiveToolActivity::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/InteractiveToolActivity.h, строка 84 · function

```
void UInteractiveToolActivity::Shutdown(EToolShutdownType ShutdownType)
```

Передаёт управление Super::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает Super::Shutdown()
```

<a id="sym-673724"></a>

## UInteractiveToolActivity::CanStart

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/InteractiveToolActivity.h, строка 92 · function

```
bool UInteractiveToolActivity::CanStart() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–92

```
92 Возвращает false
```

<a id="sym-673725"></a>

## UInteractiveToolActivity::Start

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/InteractiveToolActivity.h, строка 97 · function

```
EToolActivityStartResult UInteractiveToolActivity::Start()
```

AST · строки 97–97

```
97 Возвращает EToolActivityStartResult::FailedStart
```

<a id="sym-673726"></a>

## UInteractiveToolActivity::IsRunning

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/InteractiveToolActivity.h, строка 103 · function

```
bool UInteractiveToolActivity::IsRunning() const
```

Возвращает результат ensure с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–110

```
109 Возвращает ensure(false)
```

<a id="sym-673727"></a>

## UInteractiveToolActivity::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/InteractiveToolActivity.h, строка 116 · function

```
bool UInteractiveToolActivity::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–116

```
116 Возвращает false
```

<a id="sym-673728"></a>

## UInteractiveToolActivity::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/InteractiveToolActivity.h, строка 123 · function

```
bool UInteractiveToolActivity::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 123–123

```
123 Возвращает false
```

<a id="sym-673729"></a>

## UInteractiveToolActivity::End

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/InteractiveToolActivity.h, строка 128 · function

```
EToolActivityEndResult UInteractiveToolActivity::End(EToolShutdownType)
```

AST · строки 128–128

```
128 Возвращает EToolActivityEndResult::ErrorDuringEnd
```

<a id="sym-673730"></a>

## UInteractiveToolActivity::Tick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/InteractiveToolActivity.h, строка 133 · function

```
void UInteractiveToolActivity::Tick(float DeltaTime)
```

Границы Ctags · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-673731"></a>

## UInteractiveToolActivity::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/InteractiveToolActivity.h, строка 138 · function

```
void UInteractiveToolActivity::Render(IToolsContextRenderAPI * RenderAPI)
```

Границы Ctags · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-673732"></a>

## UInteractiveToolActivity::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/InteractiveToolActivity.h, строка 146 · function

```
void UInteractiveToolActivity::Shutdown()
```

AST · строки 146–150

```
148 Вызывает ensure(false)
149 Вызывает Shutdown(EToolShutdownType::Cancel)
```

<a id="sym-673733"></a>

## IToolActivityHost::NotifyActivitySelfEnded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/InteractiveToolActivity.h, строка 167 · prototype

```
void IToolActivityHost::NotifyActivitySelfEnded(UInteractiveToolActivity * Activity)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673734"></a>

## ILatticeStateStorage::StoreLatticePoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/LatticeManager.h, строка 33 · prototype

```
void ILatticeStateStorage::StoreLatticePoints(const TArray<FVector3d> & LatticePoints)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673735"></a>

## ILatticeStateStorage::ReadLatticePoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/LatticeManager.h, строка 34 · prototype

```
void ILatticeStateStorage::ReadLatticePoints(TArray<FVector3d> & LatticePoints) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673736"></a>

## ILatticeStateStorage::StoreInterpolationType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/LatticeManager.h, строка 36 · prototype

```
void ILatticeStateStorage::StoreInterpolationType(ELatticeInterpolationType Type)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673737"></a>

## ILatticeStateStorage::ReadInterpolationType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/LatticeManager.h, строка 37 · prototype

```
ELatticeInterpolationType ILatticeStateStorage::ReadInterpolationType() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673738"></a>

## ILatticeStateStorage::GetInitialBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/LatticeManager.h, строка 39 · prototype

```
UE::Geometry::FAxisAlignedBox3d ILatticeStateStorage::GetInitialBounds() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673739"></a>

## ILatticeStateStorage::GetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/LatticeManager.h, строка 40 · prototype

```
UE::Geometry::FTransformSRT3d ILatticeStateStorage::GetTransform() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673740"></a>

## ILatticeStateStorage::GetResolution

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/LatticeManager.h, строка 41 · prototype

```
UE::Geometry::FVector3i ILatticeStateStorage::GetResolution() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673741"></a>

## ILatticeStateStorage::InteractiveToolStarted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/LatticeManager.h, строка 43 · prototype

```
void ILatticeStateStorage::InteractiveToolStarted()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673742"></a>

## ILatticeStateStorage::InteractiveToolShutDown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/LatticeManager.h, строка 44 · prototype

```
void ILatticeStateStorage::InteractiveToolShutDown()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673743"></a>

## UCollectSurfacePathMechanic::UCollectSurfacePathMechanic

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollectSurfacePathMechanic.h, строка 59 · prototype

```
UE_API UCollectSurfacePathMechanic::UCollectSurfacePathMechanic()
```

[Разбор связанной реализации](symbols-0672.md#sym-671676)

<a id="sym-673744"></a>

## UCollectSurfacePathMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollectSurfacePathMechanic.h, строка 61 · prototype

```
UE_API void UCollectSurfacePathMechanic::Setup(UInteractiveTool * ParentTool)
```

[Разбор связанной реализации](symbols-0672.md#sym-671678)

<a id="sym-673745"></a>

## UCollectSurfacePathMechanic::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollectSurfacePathMechanic.h, строка 62 · prototype

```
UE_API void UCollectSurfacePathMechanic::Shutdown()
```

[Разбор связанной реализации](symbols-0672.md#sym-671679)

<a id="sym-673746"></a>

## UCollectSurfacePathMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollectSurfacePathMechanic.h, строка 63 · prototype

```
UE_API void UCollectSurfacePathMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0672.md#sym-671680)

<a id="sym-673747"></a>

## UCollectSurfacePathMechanic::InitializeMeshSurface

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollectSurfacePathMechanic.h, строка 68 · prototype

```
UE_API void UCollectSurfacePathMechanic::InitializeMeshSurface(FDynamicMesh3 && TargetSurfaceMesh)
```

[Разбор связанной реализации](symbols-0672.md#sym-671681)

Комментарий исходника

```
Set the hit target mesh.
```

<a id="sym-673748"></a>

## UCollectSurfacePathMechanic::InitializePlaneSurface

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollectSurfacePathMechanic.h, строка 69 · prototype

```
UE_API void UCollectSurfacePathMechanic::InitializePlaneSurface(const FFrame3d & TargetPlane)
```

[Разбор связанной реализации](symbols-0672.md#sym-671682)

<a id="sym-673749"></a>

## UCollectSurfacePathMechanic::SetFixedNumPointsMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollectSurfacePathMechanic.h, строка 71 · prototype

```
UE_API void UCollectSurfacePathMechanic::SetFixedNumPointsMode(int32 NumPoints)
```

[Разбор связанной реализации](symbols-0672.md#sym-671683)

<a id="sym-673750"></a>

## UCollectSurfacePathMechanic::SetDrawClosedLoopMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollectSurfacePathMechanic.h, строка 72 · prototype

```
UE_API void UCollectSurfacePathMechanic::SetDrawClosedLoopMode()
```

[Разбор связанной реализации](symbols-0672.md#sym-671685)

<a id="sym-673751"></a>

## UCollectSurfacePathMechanic::SetCloseWithLambdaMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollectSurfacePathMechanic.h, строка 73 · prototype

```
UE_API void UCollectSurfacePathMechanic::SetCloseWithLambdaMode()
```

[Разбор связанной реализации](symbols-0672.md#sym-671684)

<a id="sym-673752"></a>

## UCollectSurfacePathMechanic::SetDoubleClickOrCloseLoopMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollectSurfacePathMechanic.h, строка 74 · prototype

```
UE_API void UCollectSurfacePathMechanic::SetDoubleClickOrCloseLoopMode()
```

[Разбор связанной реализации](symbols-0672.md#sym-671686)

<a id="sym-673753"></a>

## UCollectSurfacePathMechanic::IsHitByRay

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollectSurfacePathMechanic.h, строка 77 · prototype

```
UE_API bool UCollectSurfacePathMechanic::IsHitByRay(const FRay3d & Ray,FFrame3d & HitPoint)
```

[Разбор связанной реализации](symbols-0672.md#sym-671687)

<a id="sym-673754"></a>

## UCollectSurfacePathMechanic::UpdatePreviewPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollectSurfacePathMechanic.h, строка 78 · prototype

```
UE_API bool UCollectSurfacePathMechanic::UpdatePreviewPoint(const FRay3d & Ray)
```

[Разбор связанной реализации](symbols-0672.md#sym-671688)

<a id="sym-673755"></a>

## UCollectSurfacePathMechanic::TryAddPointFromRay

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollectSurfacePathMechanic.h, строка 79 · prototype

```
UE_API bool UCollectSurfacePathMechanic::TryAddPointFromRay(const FRay3d & Ray)
```

[Разбор связанной реализации](symbols-0672.md#sym-671689)

<a id="sym-673756"></a>

## UCollectSurfacePathMechanic::PopLastPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollectSurfacePathMechanic.h, строка 81 · prototype

```
UE_API bool UCollectSurfacePathMechanic::PopLastPoint()
```

[Разбор связанной реализации](symbols-0672.md#sym-671690)

<a id="sym-673757"></a>

## UCollectSurfacePathMechanic::IsDone

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollectSurfacePathMechanic.h, строка 83 · prototype

```
UE_API bool UCollectSurfacePathMechanic::IsDone() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671692)

<a id="sym-673758"></a>

## UCollectSurfacePathMechanic::LoopWasClosed

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollectSurfacePathMechanic.h, строка 86 · function

```
bool UCollectSurfacePathMechanic::LoopWasClosed() const
```

AST · строки 86–89

```
88 Возвращает bLoopWasClosed
```

<a id="sym-673759"></a>

## UCollectSurfacePathMechanic::RayToPathPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollectSurfacePathMechanic.h, строка 98 · prototype

```
UE_API bool UCollectSurfacePathMechanic::RayToPathPoint(const FRay3d & Ray,FFrame3d & PointOut,bool bEnableSnapping)
```

[Разбор связанной реализации](symbols-0672.md#sym-671691)

<a id="sym-673760"></a>

## UCollectSurfacePathMechanic::CheckGeometricClosure

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollectSurfacePathMechanic.h, строка 104 · prototype

```
UE_API bool UCollectSurfacePathMechanic::CheckGeometricClosure(const FFrame3d & Point,bool * bLoopWasClosedOut=nullptr)
```

[Разбор связанной реализации](symbols-0672.md#sym-671693)

<a id="sym-673761"></a>

## UCollisionPrimitivesMechanic::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 45 · prototype

```
UCollisionPrimitivesMechanic::DECLARE_MULTICAST_DELEGATE(OnCollisionGeometryChangedEvent)
```

Явное объявление · строки 45–45

```
Объявляет многоадресный делегат. Аргументы объявления — (OnCollisionGeometryChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-673762"></a>

## UCollisionPrimitivesMechanic::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 49 · prototype

```
UCollisionPrimitivesMechanic::DECLARE_MULTICAST_DELEGATE(OnSelectionChangedEvent)
```

Явное объявление · строки 49–49

```
Объявляет многоадресный делегат. Аргументы объявления — (OnSelectionChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-673763"></a>

## UCollisionPrimitivesMechanic::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 52 · prototype

```
UE_API void UCollisionPrimitivesMechanic::Initialize(TSharedPtr<FPhysicsDataCollection>,const UE::Geometry::FAxisAlignedBox3d & MeshBoundsIn,const FTransform3d & LocalToWorldTransform)
```

[Разбор связанной реализации](symbols-0672.md#sym-671698)

<a id="sym-673764"></a>

## UCollisionPrimitivesMechanic::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 53 · prototype

```
UE_API void UCollisionPrimitivesMechanic::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0672.md#sym-671699)

<a id="sym-673765"></a>

## UCollisionPrimitivesMechanic::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 54 · prototype

```
UE_API void UCollisionPrimitivesMechanic::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0672.md#sym-671702)

<a id="sym-673766"></a>

## UCollisionPrimitivesMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 57 · prototype

```
UE_API void UCollisionPrimitivesMechanic::Setup(UInteractiveTool * ParentTool)
```

[Разбор связанной реализации](symbols-0672.md#sym-671696)

Комментарий исходника

```
UInteractionMechanic
```

<a id="sym-673767"></a>

## UCollisionPrimitivesMechanic::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 58 · prototype

```
UE_API void UCollisionPrimitivesMechanic::Shutdown()
```

[Разбор связанной реализации](symbols-0672.md#sym-671700)

<a id="sym-673768"></a>

## UCollisionPrimitivesMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 59 · prototype

```
UE_API void UCollisionPrimitivesMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0672.md#sym-671701)

<a id="sym-673769"></a>

## UCollisionPrimitivesMechanic::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 62 · prototype

```
UE_API FInputRayHit UCollisionPrimitivesMechanic::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671732)

Комментарий исходника

```
IClickBehaviorTarget implementation
```

<a id="sym-673770"></a>

## UCollisionPrimitivesMechanic::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 63 · prototype

```
UE_API void UCollisionPrimitivesMechanic::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671733)

<a id="sym-673771"></a>

## UCollisionPrimitivesMechanic::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 66 · prototype

```
UE_API FInputRayHit UCollisionPrimitivesMechanic::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671744)

Комментарий исходника

```
IHoverBehaviorTarget implementation
```

<a id="sym-673772"></a>

## UCollisionPrimitivesMechanic::OnBeginHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 67 · prototype

```
UE_API void UCollisionPrimitivesMechanic::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671745)

<a id="sym-673773"></a>

## UCollisionPrimitivesMechanic::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 68 · prototype

```
UE_API bool UCollisionPrimitivesMechanic::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671747)

<a id="sym-673774"></a>

## UCollisionPrimitivesMechanic::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 69 · prototype

```
UE_API void UCollisionPrimitivesMechanic::OnEndHover()
```

[Разбор связанной реализации](symbols-0672.md#sym-671748)

<a id="sym-673775"></a>

## UCollisionPrimitivesMechanic::OnUpdateModifierState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 70 · prototype

```
UE_API void UCollisionPrimitivesMechanic::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671749)

<a id="sym-673776"></a>

## UCollisionPrimitivesMechanic::AddSphere

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 72 · prototype

```
UE_API void UCollisionPrimitivesMechanic::AddSphere()
```

[Разбор связанной реализации](symbols-0672.md#sym-671754)

<a id="sym-673777"></a>

## UCollisionPrimitivesMechanic::AddBox

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 73 · prototype

```
UE_API void UCollisionPrimitivesMechanic::AddBox()
```

[Разбор связанной реализации](symbols-0672.md#sym-671755)

<a id="sym-673778"></a>

## UCollisionPrimitivesMechanic::AddCapsule

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 74 · prototype

```
UE_API void UCollisionPrimitivesMechanic::AddCapsule()
```

[Разбор связанной реализации](symbols-0672.md#sym-671756)

<a id="sym-673779"></a>

## UCollisionPrimitivesMechanic::DuplicateSelectedPrimitive

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 75 · prototype

```
UE_API void UCollisionPrimitivesMechanic::DuplicateSelectedPrimitive()
```

[Разбор связанной реализации](symbols-0672.md#sym-671757)

<a id="sym-673780"></a>

## UCollisionPrimitivesMechanic::DeleteSelectedPrimitive

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 76 · prototype

```
UE_API void UCollisionPrimitivesMechanic::DeleteSelectedPrimitive()
```

[Разбор связанной реализации](symbols-0672.md#sym-671758)

<a id="sym-673781"></a>

## UCollisionPrimitivesMechanic::DeleteAllPrimitives

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 77 · prototype

```
UE_API void UCollisionPrimitivesMechanic::DeleteAllPrimitives()
```

[Разбор связанной реализации](symbols-0672.md#sym-671759)

<a id="sym-673782"></a>

## UCollisionPrimitivesMechanic::UpdateDrawables

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 78 · prototype

```
UE_API void UCollisionPrimitivesMechanic::UpdateDrawables()
```

[Разбор связанной реализации](symbols-0672.md#sym-671723)

<a id="sym-673783"></a>

## UCollisionPrimitivesMechanic::DECLARE_DELEGATE_RetVal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 80 · prototype

```
UCollisionPrimitivesMechanic::DECLARE_DELEGATE_RetVal(bool,FShouldHideGizmo)
```

Явное объявление · строки 80–80

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FShouldHideGizmo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-673784"></a>

## UCollisionPrimitivesMechanic::__anon61e96a300102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 132 · function

```
UCollisionPrimitivesMechanic::__anon61e96a300102()
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — [this]
132 Возвращает bShiftToggle
```

<a id="sym-673785"></a>

## UCollisionPrimitivesMechanic::__anon61e96a300202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 133 · function

```
UCollisionPrimitivesMechanic::__anon61e96a300202()
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [this]
133 Возвращает bCtrlToggle
```

<a id="sym-673786"></a>

## UCollisionPrimitivesMechanic::GizmoTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 185 · prototype

```
UE_API void UCollisionPrimitivesMechanic::GizmoTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0672.md#sym-671726)

Комментарий исходника

```
Callbacks we'll receive from the gizmo proxies
```

<a id="sym-673787"></a>

## UCollisionPrimitivesMechanic::GizmoTransformStarted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 186 · prototype

```
UE_API void UCollisionPrimitivesMechanic::GizmoTransformStarted(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0672.md#sym-671725)

<a id="sym-673788"></a>

## UCollisionPrimitivesMechanic::GizmoTransformEnded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 187 · prototype

```
UE_API void UCollisionPrimitivesMechanic::GizmoTransformEnded(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0672.md#sym-671730)

<a id="sym-673789"></a>

## UCollisionPrimitivesMechanic::IntervalGizmoValueChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 190 · prototype

```
UE_API void UCollisionPrimitivesMechanic::IntervalGizmoValueChanged(UIntervalGizmo * IntervalGizmo,const FVector & Direction,float Value)
```

[Разбор связанной реализации](symbols-0672.md#sym-671724)

Комментарий исходника

```
Callbacks we'll receive from the interval gizmo
```

<a id="sym-673790"></a>

## UCollisionPrimitivesMechanic::ClearHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 195 · prototype

```
UE_API void UCollisionPrimitivesMechanic::ClearHover()
```

[Разбор связанной реализации](symbols-0672.md#sym-671746)

<a id="sym-673791"></a>

## UCollisionPrimitivesMechanic::OnDragRectangleStarted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 204 · prototype

```
UE_API void UCollisionPrimitivesMechanic::OnDragRectangleStarted()
```

[Разбор связанной реализации](symbols-0672.md#sym-671750)

<a id="sym-673792"></a>

## UCollisionPrimitivesMechanic::OnDragRectangleChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 205 · prototype

```
UE_API void UCollisionPrimitivesMechanic::OnDragRectangleChanged(const FCameraRectangle & Rectangle)
```

[Разбор связанной реализации](symbols-0672.md#sym-671751)

<a id="sym-673793"></a>

## UCollisionPrimitivesMechanic::OnDragRectangleFinished

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 206 · prototype

```
UE_API void UCollisionPrimitivesMechanic::OnDragRectangleFinished(const FCameraRectangle & Rectangle,bool bCancelled)
```

[Разбор связанной реализации](symbols-0672.md#sym-671753)

<a id="sym-673794"></a>

## UCollisionPrimitivesMechanic::HitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 215 · prototype

```
UE_API bool UCollisionPrimitivesMechanic::HitTest(const FInputDeviceRay & ClickPos,FInputRayHit & ResultOut)
```

[Разбор связанной реализации](symbols-0672.md#sym-671731)

Комментарий исходника

```
All of the following do not issue undo/redo change objects.
```

<a id="sym-673795"></a>

## UCollisionPrimitivesMechanic::SelectPrimitive

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 216 · prototype

```
UE_API void UCollisionPrimitivesMechanic::SelectPrimitive(int32 PrimitiveID)
```

[Разбор связанной реализации](symbols-0672.md#sym-671743)

<a id="sym-673796"></a>

## UCollisionPrimitivesMechanic::DeselectPrimitive

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 217 · prototype

```
UE_API bool UCollisionPrimitivesMechanic::DeselectPrimitive(int32 PrimitiveID)
```

[Разбор связанной реализации](symbols-0672.md#sym-671742)

<a id="sym-673797"></a>

## UCollisionPrimitivesMechanic::UpdateGizmoLocation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 218 · prototype

```
UE_API void UCollisionPrimitivesMechanic::UpdateGizmoLocation()
```

[Разбор связанной реализации](symbols-0672.md#sym-671734)

<a id="sym-673798"></a>

## UCollisionPrimitivesMechanic::UpdateGizmoVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 219 · prototype

```
UE_API void UCollisionPrimitivesMechanic::UpdateGizmoVisibility()
```

[Разбор связанной реализации](symbols-0672.md#sym-671739)

<a id="sym-673799"></a>

## UCollisionPrimitivesMechanic::UpdateCollisionGeometry

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 221 · prototype

```
UE_API void UCollisionPrimitivesMechanic::UpdateCollisionGeometry(const FKAggregateGeom & NewGeometryIn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671760)

<a id="sym-673800"></a>

## UCollisionPrimitivesMechanic::RebuildDrawables

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 222 · prototype

```
UE_API void UCollisionPrimitivesMechanic::RebuildDrawables(bool bRegenerateCurveLists=true)
```

[Разбор связанной реализации](symbols-0672.md#sym-671703)

<a id="sym-673801"></a>

## UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::FCollisionPrimitivesMechanicSelectionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 234 · prototype

```
UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::FCollisionPrimitivesMechanicSelectionChange(int32 PrimitiveIDIn,bool bAddedIn,const FTransform & PreviousTransformIn,const FTransform & NewTransformIn,int32 ChangeStampIn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671761)

<a id="sym-673802"></a>

## UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::FCollisionPrimitivesMechanicSelectionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 237 · prototype

```
UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::FCollisionPrimitivesMechanicSelectionChange(const TSet<int32> & PrimitiveIDsIn,bool bAddedIn,const FTransform & PreviousTransformIn,const FTransform & NewTransformIn,int32 ChangeStampIn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671762)

<a id="sym-673803"></a>

## UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 240 · prototype

```
void UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0672.md#sym-671763)

<a id="sym-673804"></a>

## UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 241 · prototype

```
void UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0672.md#sym-671764)

<a id="sym-673805"></a>

## UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 242 · function

```
bool UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::HasExpired(UObject * Object) const
```

AST · строки 242–245

```
244 Возвращает Cast<UCollisionPrimitivesMechanic>(Object)->CurrentChangeStamp != ChangeStamp
```

<a id="sym-673806"></a>

## UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 246 · prototype

```
FString UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::ToString() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671765)

<a id="sym-673807"></a>

## UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicGeometryChange::FCollisionPrimitivesMechanicGeometryChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 264 · prototype

```
UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicGeometryChange::FCollisionPrimitivesMechanicGeometryChange(TSharedPtr<FKAggregateGeom> GeometryPreviousIn,TSharedPtr<FKAggregateGeom> GeometryNewIn,int32 ChangeStampIn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671766)

<a id="sym-673808"></a>

## UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicGeometryChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 269 · prototype

```
void UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicGeometryChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0672.md#sym-671767)

<a id="sym-673809"></a>

## UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicGeometryChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 270 · prototype

```
void UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicGeometryChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0672.md#sym-671768)

<a id="sym-673810"></a>

## UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicGeometryChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 271 · function

```
bool UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicGeometryChange::HasExpired(UObject * Object) const
```

AST · строки 271–274

```
273 Возвращает Cast<UCollisionPrimitivesMechanic>(Object)->CurrentChangeStamp != ChangeStamp
```

<a id="sym-673811"></a>

## UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicGeometryChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 275 · prototype

```
FString UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicGeometryChange::ToString() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671769)

<a id="sym-673812"></a>

## UCollisionPrimitivesMechanic::GetSafeAbsScale

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 288 · prototype

```
UE_API FVector3d UCollisionPrimitivesMechanic::GetSafeAbsScale(FVector3d Scale3D) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671729)

Комментарий исходника

```
Helper to get a 'safe' copy of scale in which no elements are zero, so we can divide by each dimension
```

<a id="sym-673813"></a>

## UCollisionPrimitivesMechanic::SetBoxShapeFromIntervals

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 290 · prototype

```
UE_API void UCollisionPrimitivesMechanic::SetBoxShapeFromIntervals(FKBoxElem * BoxElem) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671727)

<a id="sym-673814"></a>

## UCollisionPrimitivesMechanic::SetCapsuleShapeFromIntervals

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CollisionPrimitivesMechanic.h, строка 291 · prototype

```
UE_API void UCollisionPrimitivesMechanic::SetCapsuleShapeFromIntervals(FKSphylElem * CapsuleElem) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671728)

<a id="sym-673815"></a>

## UConstructionPlaneMechanic::__anonb22e70b30102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/ConstructionPlaneMechanic.h, строка 33 · function

```
UConstructionPlaneMechanic::__anonb22e70b30102()
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — []
33 Возвращает true
```

<a id="sym-673816"></a>

## UConstructionPlaneMechanic::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/ConstructionPlaneMechanic.h, строка 39 · prototype

```
UConstructionPlaneMechanic::DECLARE_MULTICAST_DELEGATE(OnConstructionPlaneChangedEvent)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (OnConstructionPlaneChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-673817"></a>

## UConstructionPlaneMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/ConstructionPlaneMechanic.h, строка 45 · prototype

```
UE_API void UConstructionPlaneMechanic::Setup(UInteractiveTool * ParentTool)
```

[Разбор связанной реализации](symbols-0672.md#sym-671770)

<a id="sym-673818"></a>

## UConstructionPlaneMechanic::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/ConstructionPlaneMechanic.h, строка 46 · prototype

```
UE_API void UConstructionPlaneMechanic::Shutdown()
```

[Разбор связанной реализации](symbols-0672.md#sym-671771)

<a id="sym-673819"></a>

## UConstructionPlaneMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/ConstructionPlaneMechanic.h, строка 47 · prototype

```
UE_API void UConstructionPlaneMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0672.md#sym-671782)

<a id="sym-673820"></a>

## UConstructionPlaneMechanic::Tick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/ConstructionPlaneMechanic.h, строка 48 · prototype

```
UE_API void UConstructionPlaneMechanic::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0672.md#sym-671781)

<a id="sym-673821"></a>

## UConstructionPlaneMechanic::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/ConstructionPlaneMechanic.h, строка 50 · prototype

```
UE_API void UConstructionPlaneMechanic::Initialize(UWorld * TargetWorld,const UE::Geometry::FFrame3d & InitialPlane)
```

Реализация для этой записи пока не установлена.

<a id="sym-673822"></a>

## UConstructionPlaneMechanic::SetDrawPlaneFromWorldPos

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/ConstructionPlaneMechanic.h, строка 52 · prototype

```
UE_API void UConstructionPlaneMechanic::SetDrawPlaneFromWorldPos(const FVector3d & Position,const FVector3d & Normal,bool bIgnoreNormal)
```

[Разбор связанной реализации](symbols-0672.md#sym-671779)

<a id="sym-673823"></a>

## UConstructionPlaneMechanic::SetPlaneWithoutBroadcast

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/ConstructionPlaneMechanic.h, строка 59 · prototype

```
UE_API void UConstructionPlaneMechanic::SetPlaneWithoutBroadcast(const UE::Geometry::FFrame3d & Plane)
```

Комментарий исходника

```
Sets the plane without broadcasting OnPlaneChanged. Useful when the user of the tool wants to change
the plane through some other means. Better than setting the Plane field directly because this function
properly deals with the gizmo.
```

<a id="sym-673824"></a>

## UConstructionPlaneMechanic::UpdateClickPriority

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/ConstructionPlaneMechanic.h, строка 61 · prototype

```
UE_API void UConstructionPlaneMechanic::UpdateClickPriority(FInputCapturePriority NewPriority)
```

[Разбор связанной реализации](symbols-0672.md#sym-671777)

<a id="sym-673825"></a>

## UConstructionPlaneMechanic::TransformChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/ConstructionPlaneMechanic.h, строка 85 · prototype

```
UE_API void UConstructionPlaneMechanic::TransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0672.md#sym-671778)

<a id="sym-673826"></a>

## UE::Geometry::FCubeGrid::~FCubeGrid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 23 · prototype

```
UE::Geometry::FCubeGrid::~FCubeGrid()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-673827"></a>

## UE::Geometry::FCubeGrid::DirToFlatDim

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 50 · function

```
int8 UE::Geometry::FCubeGrid::DirToFlatDim(EFaceDirection DirectionIn)
```

AST · строки 50–53

```
52 Возвращает FMath::Abs(static_cast<int8>(DirectionIn)) - 1
```

<a id="sym-673828"></a>

## UE::Geometry::FCubeGrid::DirToNormal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 56 · function

```
FVector3d UE::Geometry::FCubeGrid::DirToNormal(EFaceDirection DirectionIn)
```

AST · строки 56–61

```
58 Объявляет — FVector3d Normal = FVector3d::Zero();
59 Записывает в Normal[DirToFlatDim(DirectionIn)] значение FMath::Sign(static_cast<int8>(DirectionIn))
60 Возвращает Normal
```

<a id="sym-673829"></a>

## UE::Geometry::FCubeGrid::FlipDir

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 64 · function

```
EFaceDirection UE::Geometry::FCubeGrid::FlipDir(EFaceDirection DirectionIn)
```

AST · строки 64–67

```
66 Возвращает static_cast<EFaceDirection>(-static_cast<int8>(DirectionIn))
```

<a id="sym-673830"></a>

## UE::Geometry::FCubeGrid::FCubeFace::FCubeFace

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 76 · prototype

```
UE_API UE::Geometry::FCubeGrid::FCubeFace::FCubeFace(const FVector3d & PointOnFace,EFaceDirection Direction,uint8 SourceCubeGridPower)
```

[Разбор связанной реализации](symbols-0672.md#sym-671785)

<a id="sym-673831"></a>

## UE::Geometry::FCubeGrid::FCubeFace::FCubeFace

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 78 · function

```
UE::Geometry::FCubeGrid::FCubeFace::FCubeFace()
```

AST · строки 78–82

```
79 Инициализирует — : FCubeFace(FVector3d::Zero(), EFaceDirection::PositiveZ, 0)
82 Пустое тело функции.
```

<a id="sym-673832"></a>

## UE::Geometry::FCubeGrid::FCubeFace::GetCenter

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 84 · function

```
const FVector3d & UE::Geometry::FCubeGrid::FCubeFace::GetCenter() const
```

Границы Ctags · строки 84–84

```
84 Возвращает Center
```

<a id="sym-673833"></a>

## UE::Geometry::FCubeGrid::FCubeFace::GetDirection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 85 · function

```
EFaceDirection UE::Geometry::FCubeGrid::FCubeFace::GetDirection() const
```

AST · строки 85–85

```
85 Возвращает Direction
```

<a id="sym-673834"></a>

## UE::Geometry::FCubeGrid::FCubeFace::GetNormal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 87 · function

```
FVector3d UE::Geometry::FCubeGrid::FCubeFace::GetNormal() const
```

Возвращает результат DirToNormal с аргументами Direction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–89

```
88 Возвращает DirToNormal(Direction)
```

<a id="sym-673835"></a>

## UE::Geometry::FCubeGrid::FCubeFace::GetMinCorner

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 91 · prototype

```
UE_API FVector3d UE::Geometry::FCubeGrid::FCubeFace::GetMinCorner() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671786)

<a id="sym-673836"></a>

## UE::Geometry::FCubeGrid::FCubeFace::GetMaxCorner

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 92 · prototype

```
UE_API FVector3d UE::Geometry::FCubeGrid::FCubeFace::GetMaxCorner() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671787)

<a id="sym-673837"></a>

## UE::Geometry::FCubeGrid::FCubeFace::GetSourceCubeGridPower

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 93 · function

```
uint8 UE::Geometry::FCubeGrid::FCubeFace::GetSourceCubeGridPower() const
```

AST · строки 93–93

```
93 Возвращает CubeGridPower
```

<a id="sym-673838"></a>

## UE::Geometry::FCubeGrid::FCubeFace::operator ==

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 95 · function

```
bool UE::Geometry::FCubeGrid::FCubeFace::operator ==(const FCubeFace & Other) const
```

AST · строки 95–98

```
97 Возвращает Center == Other.Center && Direction == Other.Direction
```

<a id="sym-673839"></a>

## UE::Geometry::FCubeGrid::FCubeFace::operator !=

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 99 · function

```
bool UE::Geometry::FCubeGrid::FCubeFace::operator !=(const FCubeFace & Other) const
```

AST · строки 99–102

```
101 Возвращает !(*this == Other)
```

<a id="sym-673840"></a>

## UE::Geometry::FCubeGrid::FCubeGrid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 112 · function

```
UE::Geometry::FCubeGrid::FCubeGrid()
```

AST · строки 112–117

```
113 Инициализирует — : BaseGridCellSize(3.125) , CurrentGridPower(5)
116 Вызывает UpdateCellSize()
```

<a id="sym-673841"></a>

## UE::Geometry::FCubeGrid::GetHitGridFaceBasedOnRay

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 119 · prototype

```
UE_API bool UE::Geometry::FCubeGrid::GetHitGridFaceBasedOnRay(const FVector3d & WorldHitPoint,const FVector3d & NormalOrTowardCameraRay,FCubeGrid::FCubeFace & FaceOut,bool bPierceToBack,double PlaneTolerance) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671790)

<a id="sym-673842"></a>

## UE::Geometry::FCubeGrid::GetGridPower

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 123 · function

```
uint8 UE::Geometry::FCubeGrid::GetGridPower() const
```

AST · строки 123–123

```
123 Возвращает CurrentGridPower
```

<a id="sym-673843"></a>

## UE::Geometry::FCubeGrid::SetGridPower

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 125 · function

```
void UE::Geometry::FCubeGrid::SetGridPower(uint8 PowerIn)
```

AST · строки 125–130

```
127 Вызывает ensureMsgf(PowerIn <= GetMaxGridPower(), TEXT("FCubeGrid: Grid power set above MaxGridPower."))
128 Записывает в CurrentGridPower значение PowerIn
129 Вызывает UpdateCellSize()
```

<a id="sym-673844"></a>

## UE::Geometry::FCubeGrid::GetMaxGridPower

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 131 · function

```
uint8 UE::Geometry::FCubeGrid::GetMaxGridPower() const
```

AST · строки 131–134

```
133 Возвращает sizeof(uint32) * 8 - 1
```

<a id="sym-673845"></a>

## UE::Geometry::FCubeGrid::SetGridPowerMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 135 · function

```
void UE::Geometry::FCubeGrid::SetGridPowerMode(EPowerMode PowerModeIn)
```

AST · строки 135–139

```
137 Записывает в GridPowerMode значение PowerModeIn
138 Вызывает UpdateCellSize()
```

<a id="sym-673846"></a>

## UE::Geometry::FCubeGrid::GetGridPowerMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 140 · function

```
EPowerMode UE::Geometry::FCubeGrid::GetGridPowerMode() const
```

AST · строки 140–140

```
140 Возвращает GridPowerMode
```

<a id="sym-673847"></a>

## UE::Geometry::FCubeGrid::GetBaseGridCellSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 142 · function

```
double UE::Geometry::FCubeGrid::GetBaseGridCellSize() const
```

AST · строки 142–142

```
142 Возвращает BaseGridCellSize
```

<a id="sym-673848"></a>

## UE::Geometry::FCubeGrid::SetBaseGridCellSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 143 · function

```
void UE::Geometry::FCubeGrid::SetBaseGridCellSize(double SizeIn)
```

AST · строки 143–151

```
145 Если (!ensure(SizeIn > 0))
147   Записывает в SizeIn значение KINDA_SMALL_NUMBER
149 Записывает в BaseGridCellSize значение SizeIn
150 Вызывает UpdateCellSize()
```

<a id="sym-673849"></a>

## UE::Geometry::FCubeGrid::GetCurrentGridCellSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 153 · function

```
double UE::Geometry::FCubeGrid::GetCurrentGridCellSize() const
```

AST · строки 153–153

```
153 Возвращает CurrentCellSize
```

<a id="sym-673850"></a>

## UE::Geometry::FCubeGrid::SetCurrentGridCellSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 154 · prototype

```
UE_API void UE::Geometry::FCubeGrid::SetCurrentGridCellSize(double SizeIn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671788)

<a id="sym-673851"></a>

## UE::Geometry::FCubeGrid::GetCellSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 156 · prototype

```
UE_API double UE::Geometry::FCubeGrid::GetCellSize(uint8 GridPower) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671789)

<a id="sym-673852"></a>

## UE::Geometry::FCubeGrid::ToWorldPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 158 · function

```
FVector3d UE::Geometry::FCubeGrid::ToWorldPoint(FVector3d GridPoint) const
```

Возвращает результат GridFrame.FromFramePoint с аргументами GridPoint * CurrentCellSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает GridFrame.FromFramePoint(GridPoint * CurrentCellSize)
```

<a id="sym-673853"></a>

## UE::Geometry::FCubeGrid::ToWorldPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 163 · function

```
FVector3d UE::Geometry::FCubeGrid::ToWorldPoint(FVector3d GridPoint,uint8 GridPower) const
```

AST · строки 163–166

```
165 Возвращает GridFrame.FromFramePoint(GridPoint * GetCellSize(GridPower))
```

<a id="sym-673854"></a>

## UE::Geometry::FCubeGrid::ToGridPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 168 · function

```
FVector3d UE::Geometry::FCubeGrid::ToGridPoint(FVector3d WorldPoint) const
```

AST · строки 168–171

```
170 Возвращает GridFrame.ToFramePoint(WorldPoint) / CurrentCellSize
```

<a id="sym-673855"></a>

## UE::Geometry::FCubeGrid::GetFTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 173 · function

```
FTransform UE::Geometry::FCubeGrid::GetFTransform() const
```

AST · строки 173–178

```
175 Объявляет — FTransform ToReturn = GridFrame.ToFTransform();
176 Вызывает ToReturn.SetScale3D(FVector(GetCurrentGridCellSize()))
177 Возвращает ToReturn
```

<a id="sym-673856"></a>

## UE::Geometry::FCubeGrid::GetFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 180 · function

```
const FFrame3d & UE::Geometry::FCubeGrid::GetFrame() const
```

Границы Ctags · строки 180–180

```
180 Возвращает GridFrame
```

<a id="sym-673857"></a>

## UE::Geometry::FCubeGrid::SetGridFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 181 · function

```
void UE::Geometry::FCubeGrid::SetGridFrame(const FFrame3d & FrameIn)
```

Выполняет присваивание GridFrame из FrameIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 181–181

```
181 Записывает в GridFrame значение FrameIn
```

<a id="sym-673858"></a>

## UE::Geometry::FCubeGrid::UpdateCellSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CubeGrid.h, строка 184 · function

```
void UE::Geometry::FCubeGrid::UpdateCellSize()
```

AST · строки 184–184

```
184 Записывает в CurrentCellSize значение GetCellSize(CurrentGridPower)
```

<a id="sym-673859"></a>

## UCurveControlPointsMechanic::FOrderedPoints::FOrderedPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 67 · function

```
UCurveControlPointsMechanic::FOrderedPoints::FOrderedPoints()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-673860"></a>

## UCurveControlPointsMechanic::FOrderedPoints::FOrderedPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 68 · prototype

```
UCurveControlPointsMechanic::FOrderedPoints::FOrderedPoints(const FOrderedPoints & ToCopy)
```

[Разбор связанной реализации](symbols-0672.md#sym-671848)

<a id="sym-673861"></a>

## UCurveControlPointsMechanic::FOrderedPoints::FOrderedPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 69 · prototype

```
UCurveControlPointsMechanic::FOrderedPoints::FOrderedPoints(const TArray<FVector3d> & PointSequence)
```

[Разбор связанной реализации](symbols-0672.md#sym-671849)

<a id="sym-673862"></a>

## UCurveControlPointsMechanic::FOrderedPoints::Num

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 72 · function

```
int32 UCurveControlPointsMechanic::FOrderedPoints::Num()
```

Возвращает результат Sequence.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает Sequence.Num()
```

<a id="sym-673863"></a>

## UCurveControlPointsMechanic::FOrderedPoints::Last

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 78 · function

```
int32 UCurveControlPointsMechanic::FOrderedPoints::Last()
```

Возвращает результат Sequence.Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает Sequence.Last()
```

<a id="sym-673864"></a>

## UCurveControlPointsMechanic::FOrderedPoints::First

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 84 · function

```
int32 UCurveControlPointsMechanic::FOrderedPoints::First()
```

Возвращает результат индексирования Sequence значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Sequence.

AST · строки 84–87

```
86 Возвращает Sequence[0]
```

<a id="sym-673865"></a>

## UCurveControlPointsMechanic::FOrderedPoints::AppendPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 94 · prototype

```
int32 UCurveControlPointsMechanic::FOrderedPoints::AppendPoint(const FVector3d & PointCoordinates)
```

[Разбор связанной реализации](symbols-0672.md#sym-671850)

Комментарий исходника

```
Appends a point with the given coordinates to the end of the sequence.

@return the new point's ID.
```

<a id="sym-673866"></a>

## UCurveControlPointsMechanic::FOrderedPoints::InsertPointAt

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 105 · prototype

```
int32 UCurveControlPointsMechanic::FOrderedPoints::InsertPointAt(int32 SequencePosition,const FVector3d & PointCoordinates,const int32 * KnownPointID=nullptr)
```

[Разбор связанной реализации](symbols-0672.md#sym-671851)

Комментарий исходника

```
Inserts a point with the given coordinates at the given position in the sequence.

@param KnownPointID If not null, this parameter stores the PointID we want the new point
 to have. This is useful for undo/redo operations, where we want to make sure that the
 we don't end up giving a point a different ID than we did last time. If null, the
 class generates an ID.
@return the new point's ID.
```

<a id="sym-673867"></a>

## UCurveControlPointsMechanic::FOrderedPoints::RemovePointAt

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 112 · prototype

```
int32 UCurveControlPointsMechanic::FOrderedPoints::RemovePointAt(int32 SequencePosition)
```

[Разбор связанной реализации](symbols-0672.md#sym-671852)

Комментарий исходника

```
Removes the point at a particular position in the sequence.

@return point ID of the removed point.
```

<a id="sym-673868"></a>

## UCurveControlPointsMechanic::FOrderedPoints::GetSequencePosition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 117 · function

```
int32 UCurveControlPointsMechanic::FOrderedPoints::GetSequencePosition(int32 PointID)
```

Возвращает результат индексирования PointIDToSequencePosition значением PointID. Проверка допустимости индекса внутри оператора [] зависит от типа PointIDToSequencePosition.

AST · строки 117–120

```
119 Возвращает PointIDToSequencePosition[PointID]
```

<a id="sym-673869"></a>

## UCurveControlPointsMechanic::FOrderedPoints::GetPointIDAt

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 125 · function

```
int32 UCurveControlPointsMechanic::FOrderedPoints::GetPointIDAt(int32 SequencePosition)
```

Возвращает результат индексирования Sequence значением SequencePosition. Проверка допустимости индекса внутри оператора [] зависит от типа Sequence.

AST · строки 125–128

```
127 Возвращает Sequence[SequencePosition]
```

<a id="sym-673870"></a>

## UCurveControlPointsMechanic::FOrderedPoints::GetPointCoordinates

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 133 · function

```
FVector3d UCurveControlPointsMechanic::FOrderedPoints::GetPointCoordinates(int32 PointID) const
```

AST · строки 133–137

```
135 Вызывает check(IsValidPoint(PointID))
136 Возвращает Vertices[PointID]
```

<a id="sym-673871"></a>

## UCurveControlPointsMechanic::FOrderedPoints::GetPointCoordinatesAt

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 142 · function

```
FVector3d UCurveControlPointsMechanic::FOrderedPoints::GetPointCoordinatesAt(int32 SequencePosition) const
```

AST · строки 142–145

```
144 Возвращает Vertices[Sequence[SequencePosition]]
```

<a id="sym-673872"></a>

## UCurveControlPointsMechanic::FOrderedPoints::IsValidPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 150 · function

```
bool UCurveControlPointsMechanic::FOrderedPoints::IsValidPoint(int32 PointID) const
```

Возвращает результат Vertices.IsValidIndex с аргументами PointID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает Vertices.IsValidIndex(PointID)
```

<a id="sym-673873"></a>

## UCurveControlPointsMechanic::FOrderedPoints::SetPointCoordinates

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 158 · function

```
void UCurveControlPointsMechanic::FOrderedPoints::SetPointCoordinates(int32 PointID,const FVector3d & NewCoordinates)
```

AST · строки 158–164

```
160 Вызывает checkSlow(UE::Geometry::VectorUtil::IsFinite(NewCoordinates))
161 Вызывает check(IsValidPoint(PointID))
163 Записывает в Vertices[PointID] значение NewCoordinates
```

<a id="sym-673874"></a>

## UCurveControlPointsMechanic::FOrderedPoints::Empty

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 169 · prototype

```
void UCurveControlPointsMechanic::FOrderedPoints::Empty()
```

[Разбор связанной реализации](symbols-0672.md#sym-671853)

Комментарий исходника

```
Delete all points in the sequence.
```

<a id="sym-673875"></a>

## UCurveControlPointsMechanic::FOrderedPoints::PointIDItr

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 181 · function

```
PointIDEnumerable UCurveControlPointsMechanic::FOrderedPoints::PointIDItr()
```

AST · строки 181–184

```
183 Возвращает Sequence
```

<a id="sym-673876"></a>

## UCurveControlPointsMechanic::FOrderedPoints::ReInitialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 191 · prototype

```
void UCurveControlPointsMechanic::FOrderedPoints::ReInitialize(const TArray<FVector3d> & PointSequence)
```

[Разбор связанной реализации](symbols-0672.md#sym-671854)

<a id="sym-673877"></a>

## UCurveControlPointsMechanic::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 204 · prototype

```
UCurveControlPointsMechanic::DECLARE_MULTICAST_DELEGATE(OnPointsChangedEvent)
```

Явное объявление · строки 204–204

```
Объявляет многоадресный делегат. Аргументы объявления — (OnPointsChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-673878"></a>

## UCurveControlPointsMechanic::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 208 · prototype

```
UCurveControlPointsMechanic::DECLARE_MULTICAST_DELEGATE(OnModeChangedEvent)
```

Явное объявление · строки 208–208

```
Объявляет многоадресный делегат. Аргументы объявления — (OnModeChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-673879"></a>

## UCurveControlPointsMechanic::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 212 · prototype

```
UE_API void UCurveControlPointsMechanic::Initialize(const TArray<FVector3d> & Points,bool bIsLoop)
```

[Разбор связанной реализации](symbols-0672.md#sym-671798)

Комментарий исходника

```
Functions used for initializing the mechanic
```

<a id="sym-673880"></a>

## UCurveControlPointsMechanic::AppendPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 213 · prototype

```
UE_API int32 UCurveControlPointsMechanic::AppendPoint(const FVector3d & PointCoordinates)
```

[Разбор связанной реализации](symbols-0672.md#sym-671800)

<a id="sym-673881"></a>

## UCurveControlPointsMechanic::SetInteractiveInitialization

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 218 · prototype

```
UE_API void UCurveControlPointsMechanic::SetInteractiveInitialization(bool bOn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671804)

Комментарий исходника

```
Interactive initialization mode allows the user to click multiple times to initialize
the curve (without having to hold Ctrl), and to transition to edit mode by clicking the
last or first points (provided the minimal numbers of points have been met)
```

<a id="sym-673882"></a>

## UCurveControlPointsMechanic::IsInInteractiveIntialization

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 219 · function

```
bool UCurveControlPointsMechanic::IsInInteractiveIntialization()
```

AST · строки 219–222

```
221 Возвращает bInteractiveInitializationMode
```

<a id="sym-673883"></a>

## UCurveControlPointsMechanic::SetMinPointsToLeaveInteractiveInitialization

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 226 · function

```
void UCurveControlPointsMechanic::SetMinPointsToLeaveInteractiveInitialization(int32 MinForLoop,int32 MinForNonLoop)
```

AST · строки 226–230

```
228 Записывает в MinPointsForLoop значение MinForLoop
229 Записывает в MinPointsForNonLoop значение MinForNonLoop
```

<a id="sym-673884"></a>

## UCurveControlPointsMechanic::SetAutoRevertToInteractiveInitialization

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 235 · function

```
void UCurveControlPointsMechanic::SetAutoRevertToInteractiveInitialization(bool bOn)
```

Выполняет присваивание bAutoRevertToInteractiveInitialization из bOn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 235–238

```
237 Записывает в bAutoRevertToInteractiveInitialization значение bOn
```

<a id="sym-673885"></a>

## UCurveControlPointsMechanic::SetIsLoop

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 241 · prototype

```
UE_API void UCurveControlPointsMechanic::SetIsLoop(bool bIsLoop)
```

[Разбор связанной реализации](symbols-0672.md#sym-671802)

<a id="sym-673886"></a>

## UCurveControlPointsMechanic::GetIsLoop

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 244 · function

```
bool UCurveControlPointsMechanic::GetIsLoop()
```

AST · строки 244–247

```
246 Возвращает bIsLoop
```

<a id="sym-673887"></a>

## UCurveControlPointsMechanic::SetPlane

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 250 · prototype

```
UE_API void UCurveControlPointsMechanic::SetPlane(const UE::Geometry::FFrame3d & DrawPlaneIn)
```

Комментарий исходника

```
Sets the plane on which new points are added on the ends and in which the points are moved.
```

<a id="sym-673888"></a>

## UCurveControlPointsMechanic::SetSnappingEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 255 · prototype

```
UE_API void UCurveControlPointsMechanic::SetSnappingEnabled(bool bOn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671816)

<a id="sym-673889"></a>

## UCurveControlPointsMechanic::AddSnapLine

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 259 · prototype

```
UE_API void UCurveControlPointsMechanic::AddSnapLine(int32 LineID,const UE::Geometry::FLine3d & Line)
```

Комментарий исходника

```
Adds additional line to snap points to. Useful, for instance, if the curve is a revolution profile curve
and needs to be able to snap to the revolution axis.
```

<a id="sym-673890"></a>

## UCurveControlPointsMechanic::RemoveSnapLine

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 261 · prototype

```
UE_API void UCurveControlPointsMechanic::RemoveSnapLine(int32 LineID)
```

[Разбор связанной реализации](symbols-0672.md#sym-671818)

<a id="sym-673891"></a>

## UCurveControlPointsMechanic::ClearPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 264 · prototype

```
UE_API void UCurveControlPointsMechanic::ClearPoints()
```

[Разбор связанной реализации](symbols-0672.md#sym-671799)

Комментарий исходника

```
Clears all points in the mechanic.
```

<a id="sym-673892"></a>

## UCurveControlPointsMechanic::DeleteSelectedPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 273 · prototype

```
UE_API void UCurveControlPointsMechanic::DeleteSelectedPoints()
```

[Разбор связанной реализации](symbols-0672.md#sym-671830)

Комментарий исходника

```
Deletes currently selected points- can be called on a key press from the parent tool.

Ideally, the mechanic would catch key presses itself, without the tool having to worry 
about it. However for now, we are limited to having to register the key handler in the
tool.
```

<a id="sym-673893"></a>

## UCurveControlPointsMechanic::ExpireChanges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 276 · function

```
void UCurveControlPointsMechanic::ExpireChanges()
```

AST · строки 276–279

```
278 Операция — ++CurrentChangeStamp
```

<a id="sym-673894"></a>

## UCurveControlPointsMechanic::ExtractPointPositions

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 282 · prototype

```
UE_API void UCurveControlPointsMechanic::ExtractPointPositions(TArray<FVector3d> & PositionsOut)
```

[Разбор связанной реализации](symbols-0672.md#sym-671803)

Комментарий исходника

```
Outputs the positions of the points in the control point sequence. Does not clear PositionsOut before use.
```

<a id="sym-673895"></a>

## UCurveControlPointsMechanic::GetNumPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 285 · function

```
int32 UCurveControlPointsMechanic::GetNumPoints()
```

Возвращает результат ControlPoints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает ControlPoints.Num()
```

<a id="sym-673896"></a>

## UCurveControlPointsMechanic::~UCurveControlPointsMechanic

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 292 · prototype

```
UE_API UCurveControlPointsMechanic::~UCurveControlPointsMechanic()
```

[Разбор связанной реализации](symbols-0672.md#sym-671791)

Комментарий исходника

```
Some other standard functions
```

<a id="sym-673897"></a>

## UCurveControlPointsMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 293 · prototype

```
UE_API void UCurveControlPointsMechanic::Setup(UInteractiveTool * ParentTool)
```

[Разбор связанной реализации](symbols-0672.md#sym-671792)

<a id="sym-673898"></a>

## UCurveControlPointsMechanic::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 294 · prototype

```
UE_API void UCurveControlPointsMechanic::Shutdown()
```

[Разбор связанной реализации](symbols-0672.md#sym-671796)

<a id="sym-673899"></a>

## UCurveControlPointsMechanic::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 295 · prototype

```
UE_API void UCurveControlPointsMechanic::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0672.md#sym-671795)

<a id="sym-673900"></a>

## UCurveControlPointsMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 296 · prototype

```
UE_API void UCurveControlPointsMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0672.md#sym-671797)

<a id="sym-673901"></a>

## UCurveControlPointsMechanic::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 299 · prototype

```
UE_API FInputRayHit UCurveControlPointsMechanic::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671810)

Комментарий исходника

```
IClickBehaviorTarget implementation
```

<a id="sym-673902"></a>

## UCurveControlPointsMechanic::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 300 · prototype

```
UE_API void UCurveControlPointsMechanic::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671811)

<a id="sym-673903"></a>

## UCurveControlPointsMechanic::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 303 · prototype

```
UE_API FInputRayHit UCurveControlPointsMechanic::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671822)

Комментарий исходника

```
IHoverBehaviorTarget implementation
```

<a id="sym-673904"></a>

## UCurveControlPointsMechanic::OnBeginHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 304 · prototype

```
UE_API void UCurveControlPointsMechanic::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671823)

<a id="sym-673905"></a>

## UCurveControlPointsMechanic::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 305 · prototype

```
UE_API bool UCurveControlPointsMechanic::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671827)

<a id="sym-673906"></a>

## UCurveControlPointsMechanic::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 306 · prototype

```
UE_API void UCurveControlPointsMechanic::OnEndHover()
```

[Разбор связанной реализации](symbols-0672.md#sym-671828)

<a id="sym-673907"></a>

## UCurveControlPointsMechanic::OnUpdateModifierState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 309 · prototype

```
UE_API void UCurveControlPointsMechanic::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671829)

Комментарий исходника

```
IModifierToggleBehaviorTarget implementation, inherited through IClickBehaviorTarget
```

<a id="sym-673908"></a>

## UCurveControlPointsMechanic::GizmoTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 393 · prototype

```
UE_API void UCurveControlPointsMechanic::GizmoTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0672.md#sym-671806)

Комментарий исходника

```
Callbacks we'll receive from the gizmo proxy
```

<a id="sym-673909"></a>

## UCurveControlPointsMechanic::GizmoTransformStarted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 394 · prototype

```
UE_API void UCurveControlPointsMechanic::GizmoTransformStarted(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0672.md#sym-671805)

<a id="sym-673910"></a>

## UCurveControlPointsMechanic::GizmoTransformEnded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 395 · prototype

```
UE_API void UCurveControlPointsMechanic::GizmoTransformEnded(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0672.md#sym-671807)

<a id="sym-673911"></a>

## UCurveControlPointsMechanic::ClearHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 401 · prototype

```
UE_API void UCurveControlPointsMechanic::ClearHover()
```

[Разбор связанной реализации](symbols-0672.md#sym-671824)

<a id="sym-673912"></a>

## UCurveControlPointsMechanic::UpdateSnapTargetsForHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 404 · prototype

```
UE_API void UCurveControlPointsMechanic::UpdateSnapTargetsForHover()
```

[Разбор связанной реализации](symbols-0672.md#sym-671825)

<a id="sym-673913"></a>

## UCurveControlPointsMechanic::UpdateSnapHistoryPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 405 · prototype

```
UE_API void UCurveControlPointsMechanic::UpdateSnapHistoryPoint(int32 Index,FVector3d NewPosition)
```

[Разбор связанной реализации](symbols-0672.md#sym-671826)

<a id="sym-673914"></a>

## UCurveControlPointsMechanic::ChangeSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 415 · prototype

```
UE_API void UCurveControlPointsMechanic::ChangeSelection(int32 NewPointID,bool AddToSelection)
```

[Разбор связанной реализации](symbols-0672.md#sym-671812)

Комментарий исходника

```
These issue undo/redo change objects, and must therefore not be called in undo/redo code.
```

<a id="sym-673915"></a>

## UCurveControlPointsMechanic::ClearSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 416 · prototype

```
UE_API void UCurveControlPointsMechanic::ClearSelection()
```

[Разбор связанной реализации](symbols-0672.md#sym-671821)

<a id="sym-673916"></a>

## UCurveControlPointsMechanic::InsertPointAt

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 419 · prototype

```
UE_API int32 UCurveControlPointsMechanic::InsertPointAt(int32 SequencePosition,const FVector3d & NewPointCoordinates,const int32 * KnownPointID=nullptr)
```

[Разбор связанной реализации](symbols-0672.md#sym-671801)

Комментарий исходника

```
All of the following do not issue undo/redo change objects.
```

<a id="sym-673917"></a>

## UCurveControlPointsMechanic::DeletePoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 420 · prototype

```
UE_API int32 UCurveControlPointsMechanic::DeletePoint(int32 SequencePosition)
```

[Разбор связанной реализации](symbols-0672.md#sym-671831)

<a id="sym-673918"></a>

## UCurveControlPointsMechanic::HitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 421 · prototype

```
UE_API bool UCurveControlPointsMechanic::HitTest(const FInputDeviceRay & ClickPos,FInputRayHit & ResultOut)
```

[Разбор связанной реализации](symbols-0672.md#sym-671809)

<a id="sym-673919"></a>

## UCurveControlPointsMechanic::SelectPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 422 · prototype

```
UE_API void UCurveControlPointsMechanic::SelectPoint(int32 PointID)
```

[Разбор связанной реализации](symbols-0672.md#sym-671820)

<a id="sym-673920"></a>

## UCurveControlPointsMechanic::DeselectPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 423 · prototype

```
UE_API bool UCurveControlPointsMechanic::DeselectPoint(int32 PointID)
```

[Разбор связанной реализации](symbols-0672.md#sym-671819)

<a id="sym-673921"></a>

## UCurveControlPointsMechanic::UpdateGizmoVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 424 · prototype

```
UE_API void UCurveControlPointsMechanic::UpdateGizmoVisibility()
```

[Разбор связанной реализации](symbols-0672.md#sym-671813)

<a id="sym-673922"></a>

## UCurveControlPointsMechanic::UpdateGizmoLocation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 425 · prototype

```
UE_API void UCurveControlPointsMechanic::UpdateGizmoLocation()
```

[Разбор связанной реализации](symbols-0672.md#sym-671814)

<a id="sym-673923"></a>

## UCurveControlPointsMechanic::UpdatePointLocation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 426 · prototype

```
UE_API void UCurveControlPointsMechanic::UpdatePointLocation(int32 PointID,const FVector3d & NewLocation)
```

[Разбор связанной реализации](symbols-0672.md#sym-671808)

<a id="sym-673924"></a>

## FCurveControlPointsMechanicSelectionChange::FCurveControlPointsMechanicSelectionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 443 · prototype

```
UE_API FCurveControlPointsMechanicSelectionChange::FCurveControlPointsMechanicSelectionChange(int32 SequencePositionIn,bool AddedIn,int32 ChangeStampIn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671832)

<a id="sym-673925"></a>

## FCurveControlPointsMechanicSelectionChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 445 · prototype

```
UE_API void FCurveControlPointsMechanicSelectionChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0672.md#sym-671833)

<a id="sym-673926"></a>

## FCurveControlPointsMechanicSelectionChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 446 · prototype

```
UE_API void FCurveControlPointsMechanicSelectionChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0672.md#sym-671834)

<a id="sym-673927"></a>

## FCurveControlPointsMechanicSelectionChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 447 · function

```
bool FCurveControlPointsMechanicSelectionChange::HasExpired(UObject * Object) const
```

AST · строки 447–450

```
449 Возвращает Cast<UCurveControlPointsMechanic>(Object)->CurrentChangeStamp != ChangeStamp
```

<a id="sym-673928"></a>

## FCurveControlPointsMechanicSelectionChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 451 · prototype

```
UE_API FString FCurveControlPointsMechanicSelectionChange::ToString() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671835)

<a id="sym-673929"></a>

## FCurveControlPointsMechanicInsertionChange::FCurveControlPointsMechanicInsertionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 462 · prototype

```
UE_API FCurveControlPointsMechanicInsertionChange::FCurveControlPointsMechanicInsertionChange(int32 SequencePositionIn,int32 PointID,const FVector3d & CoordinatesIn,bool AddedIn,int32 ChangeStampIn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671836)

<a id="sym-673930"></a>

## FCurveControlPointsMechanicInsertionChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 465 · prototype

```
UE_API void FCurveControlPointsMechanicInsertionChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0672.md#sym-671837)

<a id="sym-673931"></a>

## FCurveControlPointsMechanicInsertionChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 466 · prototype

```
UE_API void FCurveControlPointsMechanicInsertionChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0672.md#sym-671838)

<a id="sym-673932"></a>

## FCurveControlPointsMechanicInsertionChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 467 · function

```
bool FCurveControlPointsMechanicInsertionChange::HasExpired(UObject * Object) const
```

AST · строки 467–470

```
469 Возвращает Cast<UCurveControlPointsMechanic>(Object)->CurrentChangeStamp != ChangeStamp
```

<a id="sym-673933"></a>

## FCurveControlPointsMechanicInsertionChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 471 · prototype

```
UE_API FString FCurveControlPointsMechanicInsertionChange::ToString() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671839)

<a id="sym-673934"></a>

## FCurveControlPointsMechanicModeChange::FCurveControlPointsMechanicModeChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 484 · prototype

```
UE_API FCurveControlPointsMechanicModeChange::FCurveControlPointsMechanicModeChange(bool bDoneWithInitializationIn,bool bIsLoopIn,int32 ChangeStampIn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671840)

<a id="sym-673935"></a>

## FCurveControlPointsMechanicModeChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 486 · prototype

```
UE_API void FCurveControlPointsMechanicModeChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0672.md#sym-671841)

<a id="sym-673936"></a>

## FCurveControlPointsMechanicModeChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 487 · prototype

```
UE_API void FCurveControlPointsMechanicModeChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0672.md#sym-671842)

<a id="sym-673937"></a>

## FCurveControlPointsMechanicModeChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 488 · function

```
bool FCurveControlPointsMechanicModeChange::HasExpired(UObject * Object) const
```

AST · строки 488–491

```
490 Возвращает Cast<UCurveControlPointsMechanic>(Object)->CurrentChangeStamp != ChangeStamp
```

<a id="sym-673938"></a>

## FCurveControlPointsMechanicModeChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 492 · prototype

```
UE_API FString FCurveControlPointsMechanicModeChange::ToString() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671843)

<a id="sym-673939"></a>

## FCurveControlPointsMechanicMovementChange::FCurveControlPointsMechanicMovementChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 503 · prototype

```
UE_API FCurveControlPointsMechanicMovementChange::FCurveControlPointsMechanicMovementChange(int32 PointIDIn,const FVector3d & OriginalPositionIn,const FVector3d & NewPositionIn,int32 ChangeStampIn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671844)

<a id="sym-673940"></a>

## FCurveControlPointsMechanicMovementChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 506 · prototype

```
UE_API void FCurveControlPointsMechanicMovementChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0672.md#sym-671845)

<a id="sym-673941"></a>

## FCurveControlPointsMechanicMovementChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 507 · prototype

```
UE_API void FCurveControlPointsMechanicMovementChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0672.md#sym-671846)

<a id="sym-673942"></a>

## FCurveControlPointsMechanicMovementChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 508 · function

```
bool FCurveControlPointsMechanicMovementChange::HasExpired(UObject * Object) const
```

AST · строки 508–511

```
510 Возвращает Cast<UCurveControlPointsMechanic>(Object)->CurrentChangeStamp != ChangeStamp
```

<a id="sym-673943"></a>

## FCurveControlPointsMechanicMovementChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/CurveControlPointsMechanic.h, строка 512 · prototype

```
UE_API FString FCurveControlPointsMechanicMovementChange::ToString() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671847)

<a id="sym-673944"></a>

## FDragAlignmentBase::~FDragAlignmentBase

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 35 · prototype

```
FDragAlignmentBase::~FDragAlignmentBase()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-673945"></a>

## FDragAlignmentBase::GetSnappingManager

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 40 · prototype

```
USceneSnappingManager * FDragAlignmentBase::GetSnappingManager()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673946"></a>

## FDragAlignmentBase::GetCameraState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 41 · prototype

```
FViewCameraState FDragAlignmentBase::GetCameraState()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673947"></a>

## FDragAlignmentBase::GetAlignmentModeEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 42 · prototype

```
bool FDragAlignmentBase::GetAlignmentModeEnabled() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673948"></a>

## FDragAlignmentBase::GetUObjectContainer

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 43 · prototype

```
UObject * FDragAlignmentBase::GetUObjectContainer()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-673949"></a>

## FDragAlignmentBase::AddToGizmo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 55 · prototype

```
UE_API void FDragAlignmentBase::AddToGizmo(UCombinedTransformGizmo * TransformGizmo,const TArray<const UPrimitiveComponent * > * ComponentsToIgnore=nullptr,const TArray<const UPrimitiveComponent * > * InvisibleComponentsToInclude=nullptr)
```

[Разбор связанной реализации](symbols-0672.md#sym-671855)

Комментарий исходника

```
Adds this mechanic to the given gizmo. Can be called on multiple gizmos, and works both for UCombinedTransformGizmo
and URepositionableTransformGizmo.
For repositioning, the gizmo will not ignore anything in its alignment (so that the gizmo can be aligned to the
target object(s)). For movement, the gizmo will ignore ComponentsToIgnore, as well as modified triangles if used
for deformation.
```

<a id="sym-673950"></a>

## FDragAlignmentBase::AddToGizmo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 61 · prototype

```
UE_API void FDragAlignmentBase::AddToGizmo(UIntervalGizmo * IntervalGizmo,const TArray<const UPrimitiveComponent * > * ComponentsToIgnoreInAlignment=nullptr,const TArray<const UPrimitiveComponent * > * InvisibleComponentsToInclude=nullptr)
```

[Разбор связанной реализации](symbols-0672.md#sym-671864)

Комментарий исходника

```
Like the other AddToGizmo, but acts on interval gizmos.
```

<a id="sym-673951"></a>

## FDragAlignmentBase::InitializeDeformedMeshRayCast

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 70 · prototype

```
UE_API void FDragAlignmentBase::InitializeDeformedMeshRayCast(TFunction<UE::Geometry::FDynamicMeshAABBTree3 * ()> GetSpatialIn,const FTransform3d & TargetTransform,const UE::Geometry::FGroupTopologyDeformer * LinearDeformer)
```

Комментарий исходника

```
Optional- allows the use of the mechanic in mesh deformation. Specifically, alignment will attempt to align
to the dynamic mesh underlying the given FDynamicMeshAABBTree3, and ignore deformed triangles when the gizmo
is moved.
This works with only one deformed mesh, so it probably wouldn't be used with multiple gizmos.
```

<a id="sym-673952"></a>

## FDragAlignmentBase::SetupInternal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 80 · prototype

```
UE_API void FDragAlignmentBase::SetupInternal()
```

[Разбор связанной реализации](symbols-0672.md#sym-671875)

Комментарий исходника

```
Subclasses must call this to initialize the internal functions/states/etc
```

<a id="sym-673953"></a>

## FDragAlignmentBase::RenderInternal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 86 · prototype

```
UE_API void FDragAlignmentBase::RenderInternal(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0672.md#sym-671877)

Комментарий исходника

```
This will draw a line from the last input position to the last output position. This
gets cleared when the transform is ended.
```

<a id="sym-673954"></a>

## FDragAlignmentBase::__anon74e5f9750102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 94 · function

```
FDragAlignmentBase::__anon74e5f9750102(int32 Tid)
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — []
94 Возвращает true
```

<a id="sym-673955"></a>

## FDragAlignmentBase::CastRay

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 112 · prototype

```
UE_API bool FDragAlignmentBase::CastRay(const FRay & WorldRay,FVector & OutputPoint,const TArray<const UPrimitiveComponent * > * ComponentsToIgnore,const TArray<const UPrimitiveComponent * > * InvisibleComponentsToInclude,bool bUseFilter)
```

[Разбор связанной реализации](symbols-0672.md#sym-671874)

<a id="sym-673956"></a>

## FDragAlignmentBase::OnGizmoTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 117 · prototype

```
UE_API void FDragAlignmentBase::OnGizmoTransformChanged(FTransform NewTransform)
```

[Разбор связанной реализации](symbols-0672.md#sym-671869)

<a id="sym-673957"></a>

## UDragAlignmentMechanic::GetSnappingManager

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 132 · prototype

```
UE_API USceneSnappingManager * UDragAlignmentMechanic::GetSnappingManager()
```

[Разбор связанной реализации](symbols-0672.md#sym-671881)

<a id="sym-673958"></a>

## UDragAlignmentMechanic::GetCameraState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 133 · prototype

```
UE_API FViewCameraState UDragAlignmentMechanic::GetCameraState()
```

[Разбор связанной реализации](symbols-0672.md#sym-671882)

<a id="sym-673959"></a>

## UDragAlignmentMechanic::GetAlignmentModeEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 134 · function

```
bool UDragAlignmentMechanic::GetAlignmentModeEnabled() const
```

AST · строки 134–134

```
134 Возвращает bAlignmentToggle
```

<a id="sym-673960"></a>

## UDragAlignmentMechanic::GetUObjectContainer

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 135 · function

```
UObject * UDragAlignmentMechanic::GetUObjectContainer()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 135–135

```
135 Возвращает this
```

<a id="sym-673961"></a>

## UDragAlignmentMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 139 · prototype

```
UE_API void UDragAlignmentMechanic::Setup(UInteractiveTool * ParentToolIn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671878)

<a id="sym-673962"></a>

## UDragAlignmentMechanic::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 140 · prototype

```
UE_API void UDragAlignmentMechanic::Shutdown()
```

[Разбор связанной реализации](symbols-0672.md#sym-671879)

<a id="sym-673963"></a>

## UDragAlignmentMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 143 · prototype

```
UE_API void UDragAlignmentMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0672.md#sym-671880)

<a id="sym-673964"></a>

## UDragAlignmentMechanic::OnUpdateModifierState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 146 · prototype

```
UE_API void UDragAlignmentMechanic::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671883)

Комментарий исходника

```
IModifierToggleBehaviorTarget implementation
```

<a id="sym-673965"></a>

## UDragAlignmentInteraction::GetSnappingManager

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 166 · function

```
USceneSnappingManager * UDragAlignmentInteraction::GetSnappingManager()
```

Возвращает результат SceneSnappingManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает SceneSnappingManager.Get()
```

<a id="sym-673966"></a>

## UDragAlignmentInteraction::GetCameraState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 167 · function

```
FViewCameraState UDragAlignmentInteraction::GetCameraState()
```

AST · строки 167–167

```
167 Возвращает LastRenderCameraState
```

<a id="sym-673967"></a>

## UDragAlignmentInteraction::GetAlignmentModeEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 168 · function

```
bool UDragAlignmentInteraction::GetAlignmentModeEnabled() const
```

AST · строки 168–168

```
168 Возвращает bAlignmentToggle
```

<a id="sym-673968"></a>

## UDragAlignmentInteraction::GetUObjectContainer

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 169 · function

```
UObject * UDragAlignmentInteraction::GetUObjectContainer()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 169–169

```
169 Возвращает this
```

<a id="sym-673969"></a>

## UDragAlignmentInteraction::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 173 · prototype

```
UE_API void UDragAlignmentInteraction::Setup(USceneSnappingManager * SnappingManager)
```

[Разбор связанной реализации](symbols-0672.md#sym-671884)

<a id="sym-673970"></a>

## UDragAlignmentInteraction::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 176 · prototype

```
UE_API void UDragAlignmentInteraction::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0672.md#sym-671887)

Комментарий исходника

```
Client must call this every frame to do alignment visualization rendering
```

<a id="sym-673971"></a>

## UDragAlignmentInteraction::RegisterAsBehaviorTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 182 · prototype

```
UE_API void UDragAlignmentInteraction::RegisterAsBehaviorTarget(UKeyAsModifierInputBehavior * KeyModifierBehavior)
```

[Разбор связанной реализации](symbols-0672.md#sym-671885)

Комментарий исходника

```
Client can call this on setup to connect the interaction to an external Key behavior.
This function is hardcoded to register the the Ctrl key as the modifier that drives the snapping toggle
```

<a id="sym-673972"></a>

## UDragAlignmentInteraction::OnUpdateModifierState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/DragAlignmentMechanic.h, строка 185 · prototype

```
UE_API void UDragAlignmentInteraction::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671886)

Комментарий исходника

```
IModifierToggleBehaviorTarget implementation
```

<a id="sym-673973"></a>

## ULatticeControlPointsMechanic::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 39 · prototype

```
ULatticeControlPointsMechanic::DECLARE_MULTICAST_DELEGATE(OnPointsChangedEvent)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (OnPointsChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-673974"></a>

## ULatticeControlPointsMechanic::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 43 · prototype

```
ULatticeControlPointsMechanic::DECLARE_MULTICAST_DELEGATE(OnSelectionChangedEvent)
```

Явное объявление · строки 43–43

```
Объявляет многоадресный делегат. Аргументы объявления — (OnSelectionChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-673975"></a>

## ULatticeControlPointsMechanic::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 46 · prototype

```
UE_API void ULatticeControlPointsMechanic::Initialize(const TArray<FVector3d> & Points,const TArray<FVector2i> & Edges,const FTransform3d & LocalToWorldTransform)
```

[Разбор связанной реализации](symbols-0672.md#sym-671895)

<a id="sym-673976"></a>

## ULatticeControlPointsMechanic::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 50 · prototype

```
UE_API void ULatticeControlPointsMechanic::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0672.md#sym-671896)

<a id="sym-673977"></a>

## ULatticeControlPointsMechanic::GetControlPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 51 · prototype

```
UE_API const TArray<FVector3d> & ULatticeControlPointsMechanic::GetControlPoints() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671923)

<a id="sym-673978"></a>

## ULatticeControlPointsMechanic::UpdateControlPointPositions

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 52 · prototype

```
UE_API void ULatticeControlPointsMechanic::UpdateControlPointPositions(const TArray<FVector3d> & NewPoints)
```

[Разбор связанной реализации](symbols-0672.md#sym-671924)

<a id="sym-673979"></a>

## ULatticeControlPointsMechanic::SetCoordinateSystem

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 54 · prototype

```
UE_API void ULatticeControlPointsMechanic::SetCoordinateSystem(EToolContextCoordinateSystem InCoordinateSystem)
```

[Разбор связанной реализации](symbols-0672.md#sym-671892)

<a id="sym-673980"></a>

## ULatticeControlPointsMechanic::GetCoordinateSystem

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 55 · prototype

```
UE_API EToolContextCoordinateSystem ULatticeControlPointsMechanic::GetCoordinateSystem() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671893)

<a id="sym-673981"></a>

## ULatticeControlPointsMechanic::UpdateSetPivotMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 57 · prototype

```
UE_API void ULatticeControlPointsMechanic::UpdateSetPivotMode(bool bInSetPivotMode)
```

[Разбор связанной реализации](symbols-0672.md#sym-671894)

<a id="sym-673982"></a>

## ULatticeControlPointsMechanic::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 59 · prototype

```
UE_API void ULatticeControlPointsMechanic::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0672.md#sym-671899)

<a id="sym-673983"></a>

## ULatticeControlPointsMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 62 · prototype

```
UE_API void ULatticeControlPointsMechanic::Setup(UInteractiveTool * ParentTool)
```

[Разбор связанной реализации](symbols-0672.md#sym-671890)

Комментарий исходника

```
UInteractionMechanic
```

<a id="sym-673984"></a>

## ULatticeControlPointsMechanic::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 63 · prototype

```
UE_API void ULatticeControlPointsMechanic::Shutdown()
```

[Разбор связанной реализации](symbols-0672.md#sym-671897)

<a id="sym-673985"></a>

## ULatticeControlPointsMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 64 · prototype

```
UE_API void ULatticeControlPointsMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0672.md#sym-671898)

<a id="sym-673986"></a>

## ULatticeControlPointsMechanic::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 67 · prototype

```
UE_API FInputRayHit ULatticeControlPointsMechanic::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671908)

Комментарий исходника

```
IClickBehaviorTarget implementation
```

<a id="sym-673987"></a>

## ULatticeControlPointsMechanic::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 68 · prototype

```
UE_API void ULatticeControlPointsMechanic::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671909)

<a id="sym-673988"></a>

## ULatticeControlPointsMechanic::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 71 · prototype

```
UE_API FInputRayHit ULatticeControlPointsMechanic::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671914)

Комментарий исходника

```
IHoverBehaviorTarget implementation
```

<a id="sym-673989"></a>

## ULatticeControlPointsMechanic::OnBeginHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 72 · prototype

```
UE_API void ULatticeControlPointsMechanic::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671915)

<a id="sym-673990"></a>

## ULatticeControlPointsMechanic::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 73 · prototype

```
UE_API bool ULatticeControlPointsMechanic::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671917)

<a id="sym-673991"></a>

## ULatticeControlPointsMechanic::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 74 · prototype

```
UE_API void ULatticeControlPointsMechanic::OnEndHover()
```

[Разбор связанной реализации](symbols-0672.md#sym-671918)

<a id="sym-673992"></a>

## ULatticeControlPointsMechanic::OnUpdateModifierState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 75 · prototype

```
UE_API void ULatticeControlPointsMechanic::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671919)

<a id="sym-673993"></a>

## ULatticeControlPointsMechanic::ControlPointIsSelected

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 79 · function

```
bool ULatticeControlPointsMechanic::ControlPointIsSelected(int32 Index)
```

Возвращает результат SelectedPointIDs.Contains с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает SelectedPointIDs.Contains(Index)
```

<a id="sym-673994"></a>

## ULatticeControlPointsMechanic::GetSelectedPointIDs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 84 · function

```
const TSet<int32> & ULatticeControlPointsMechanic::GetSelectedPointIDs() const
```

Границы Ctags · строки 84–87

```
86 Возвращает SelectedPointIDs
```

<a id="sym-673995"></a>

## ULatticeControlPointsMechanic::SetPointColorOverride

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 89 · function

```
void ULatticeControlPointsMechanic::SetPointColorOverride(int32 Index,const FColor & NewColor)
```

AST · строки 89–92

```
91 Записывает в ColorOverrides.FindOrAdd(Index) значение NewColor
```

<a id="sym-673996"></a>

## ULatticeControlPointsMechanic::ClearPointColorOverride

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 94 · function

```
void ULatticeControlPointsMechanic::ClearPointColorOverride(int32 Index)
```

Передаёт управление ColorOverrides.Remove с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает ColorOverrides.Remove(Index)
```

<a id="sym-673997"></a>

## ULatticeControlPointsMechanic::ClearAllPointColorOverrides

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 99 · function

```
void ULatticeControlPointsMechanic::ClearAllPointColorOverrides()
```

Передаёт управление ColorOverrides.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает ColorOverrides.Reset()
```

<a id="sym-673998"></a>

## ULatticeControlPointsMechanic::UpdateDrawables

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 104 · prototype

```
UE_API void ULatticeControlPointsMechanic::UpdateDrawables()
```

[Разбор связанной реализации](symbols-0672.md#sym-671901)

<a id="sym-673999"></a>

## ULatticeControlPointsMechanic::UpdatePointLocations

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 106 · prototype

```
UE_API void ULatticeControlPointsMechanic::UpdatePointLocations(const TMap<int32,FVector3d> & NewLocations)
```

[Разбор связанной реализации](symbols-0672.md#sym-671905)

<a id="sym-674000"></a>

## ULatticeControlPointsMechanic::UpdatePointLocations

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 109 · prototype

```
UE_API void ULatticeControlPointsMechanic::UpdatePointLocations(const TArray<FVector3d> & NewLocations)
```

[Разбор связанной реализации](symbols-0672.md#sym-671906)

Комментарий исходника

```
Set all lattice control points
```

