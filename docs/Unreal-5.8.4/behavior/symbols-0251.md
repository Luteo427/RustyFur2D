# Записи 250001–251000

[По модулям](README.md) · [Предыдущий том](symbols-0250.md) · [Следующий том](symbols-0252.md)

<a id="sym-250001"></a>

## UE::GeometryFlow::FMakeTriangleSetsFromMeshNode::ComputeIndexSets

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshDecompositionNodes/MakeTriangleSetsNode.h, строка 72 · function

```
void UE::GeometryFlow::FMakeTriangleSetsFromMeshNode::ComputeIndexSets(const FNamedDataMap & DatasIn,const FDynamicMesh3 & Mesh,FIndexSets & SetsOut)
```

AST · строки 72–80

```
74 Вызывает SetsOut.IndexSets.SetNum(1)
75 Вызывает SetsOut.IndexSets[0].Reserve(Mesh.TriangleCount())
76 Перебор — for (int32 tid : Mesh.TriangleIndicesItr())
78   Вызывает SetsOut.IndexSets[0].Add(tid)
```

<a id="sym-250002"></a>

## UE::GeometryFlow::FMakeTriangleSetsFromGroupsNode::InParamGroupLayer

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshDecompositionNodes/MakeTriangleSetsNode.h, строка 94 · function

```
const FString UE::GeometryFlow::FMakeTriangleSetsFromGroupsNode::InParamGroupLayer()
```

Возвращает результат TEXT с аргументами "GroupLayerName". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает TEXT("GroupLayerName")
```

<a id="sym-250003"></a>

## UE::GeometryFlow::FMakeTriangleSetsFromGroupsNode::InParamIgnoreGroups

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshDecompositionNodes/MakeTriangleSetsNode.h, строка 95 · function

```
const FString UE::GeometryFlow::FMakeTriangleSetsFromGroupsNode::InParamIgnoreGroups()
```

Возвращает результат TEXT с аргументами "IgnoreGroups". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает TEXT("IgnoreGroups")
```

<a id="sym-250004"></a>

## UE::GeometryFlow::FMakeTriangleSetsFromGroupsNode::FMakeTriangleSetsFromGroupsNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshDecompositionNodes/MakeTriangleSetsNode.h, строка 98 · function

```
UE::GeometryFlow::FMakeTriangleSetsFromGroupsNode::FMakeTriangleSetsFromGroupsNode()
```

AST · строки 98–106

```
98 Инициализирует — : FMakeTriangleSetsFromMeshNode()
100 Вызывает AddInput(InParamGroupLayer(), MakeUnique<TBasicNodeInput<FName, (int)EDataTypes::Name>>(), MakeSafeShared<TMovableData<FName, (int)EDataTypes::Name>>())
104 Вызывает AddInput(InParamIgnoreGroups(), MakeBasicInput<FIndexSets>())
```

<a id="sym-250005"></a>

## UE::GeometryFlow::FMakeTriangleSetsFromGroupsNode::CheckAdditionalInputs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshDecompositionNodes/MakeTriangleSetsNode.h, строка 108 · function

```
void UE::GeometryFlow::FMakeTriangleSetsFromGroupsNode::CheckAdditionalInputs(const FNamedDataMap & DatasIn,bool & bRecomputeRequired,bool & bAllInputsValid)
```

AST · строки 108–112

```
110 Вызывает FindAndUpdateInputForEvaluate(InParamGroupLayer(), DatasIn, bRecomputeRequired, bAllInputsValid)
111 Вызывает FindAndUpdateInputForEvaluate(InParamIgnoreGroups(), DatasIn, bRecomputeRequired, bAllInputsValid)
```

<a id="sym-250006"></a>

## UE::GeometryFlow::FMakeTriangleSetsFromGroupsNode::ComputeIndexSetsForGroups

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshDecompositionNodes/MakeTriangleSetsNode.h, строка 116 · function

```
void UE::GeometryFlow::FMakeTriangleSetsFromGroupsNode::ComputeIndexSetsForGroups(const FDynamicMesh3 & Mesh,const TSet<int32> & IgnoreGroups,TFunction<int32 (int)> TriangleGroupFn,FIndexSets & SetsOut)
```

AST · строки 116–162

```
121 Объявляет — TMap<int32, int32> GroupsMap;
122 Объявляет — TArray<int32> GroupCounts;
123 Объявляет — int32 NumGroups = 0;
124 Перебор — for (int32 tid : Mesh.TriangleIndicesItr())
126   Объявляет — int32 GroupID = TriangleGroupFn(tid);
127   Если (IgnoreGroups.Contains(GroupID))
129     Переходит к следующей итерации — continue;
132   Объявляет — int32* FoundIndex = GroupsMap.Find(GroupID);
133   Если (FoundIndex == nullptr)
135     Объявляет — int32 Index = NumGroups++;
136     Вызывает GroupsMap.Add(GroupID, Index)
137     Вызывает GroupCounts.Add(1)
139   Иначе
141     Операция — GroupCounts[*FoundIndex]++
145 Вызывает SetsOut.IndexSets.SetNum(NumGroups)
146 Цикл — for (int32 k = 0; k < NumGroups; ++k)
148   Вызывает SetsOut.IndexSets[k].Reserve(GroupCounts[k])
151 Перебор — for (int32 tid : Mesh.TriangleIndicesItr())
153   Объявляет — int32 GroupID = TriangleGroupFn(tid);
154   Если (IgnoreGroups.Contains(GroupID))
156     Переходит к следующей итерации — continue;
159   Объявляет — int32* FoundIndex = GroupsMap.Find(GroupID);
160   Вызывает SetsOut.IndexSets[*FoundIndex].Add(tid)
```

<a id="sym-250007"></a>

## UE::GeometryFlow::FMakeTriangleSetsFromGroupsNode::ComputeIndexSets

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshDecompositionNodes/MakeTriangleSetsNode.h, строка 166 · function

```
void UE::GeometryFlow::FMakeTriangleSetsFromGroupsNode::ComputeIndexSets(const FNamedDataMap & DatasIn,const FDynamicMesh3 & Mesh,FIndexSets & SetsOut)
```

AST · строки 166–196

```
168 Объявляет — TSafeSharedPtr<IData> IgnoreGroupsArg = DatasIn.FindData(InParamIgnoreGroups());
169 Объявляет — const FIndexSets& IgnoreGroupsSets = IgnoreGroupsArg->GetDataConstRef<FIndexSets>(FIndexSets::DataTypeIdentifier);
170 Объявляет — TSet<int32> IgnoreGroups;
171 Вызывает IgnoreGroupsSets.GetAllValues(IgnoreGroups)
173 Объявляет — TSafeSharedPtr<IData> GroupLayerArg = DatasIn.FindData(InParamGroupLayer());
174 Объявляет — FName GroupName = GroupLayerArg->GetDataConstRef<FName>((int)EDataTypes::Name);
176 Если (GroupName.IsNone())
178   Завершает вызов без значения
180 Если (Mesh.HasTriangleGroups() && (GroupName == "Default"))
182   Вызывает ComputeIndexSetsForGroups(Mesh, IgnoreGroups, [&Mesh](int TriangleID) { return Mesh.GetTriangleGroup(TriangleID); }, SetsOut)
184 Иначе
184   Если (Mesh.HasAttributes())
186     Цикл — for (int32 PolygroupLayerIndex = 0; PolygroupLayerIndex < Mesh.Attributes()->NumPolygroupLayers(); ++PolygroupLayerIndex)
188       Объявляет — const FDynamicMeshPolygroupAttribute* PolygroupLayer = Mesh.Attributes()->GetPolygroupLayer(PolygroupLayerIndex);
189       Если (PolygroupLayer->GetName() == GroupName)
191         Вызывает ComputeIndexSetsForGroups(Mesh, IgnoreGroups, [&PolygroupLayer](int TriangleID) { return PolygroupLayer->GetValue(TriangleID); }, SetsOut)
```

<a id="sym-250008"></a>

## UE::GeometryFlow::FMakeTriangleSetsFromGroupsNode::ComputeIndexSets::__anond0cfef720102

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshDecompositionNodes/MakeTriangleSetsNode.h, строка 182 · function

```
UE::GeometryFlow::FMakeTriangleSetsFromGroupsNode::ComputeIndexSets::__anond0cfef720102(int TriangleID)
```

Лямбда AST · строки 182–182

```
182 Захват лямбды — [&Mesh]
182 Возвращает Mesh.GetTriangleGroup(TriangleID)
```

<a id="sym-250009"></a>

## UE::GeometryFlow::FMakeTriangleSetsFromGroupsNode::ComputeIndexSets::__anond0cfef720202

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshDecompositionNodes/MakeTriangleSetsNode.h, строка 191 · function

```
UE::GeometryFlow::FMakeTriangleSetsFromGroupsNode::ComputeIndexSets::__anond0cfef720202(int TriangleID)
```

Лямбда AST · строки 191–191

```
191 Захват лямбды — [&PolygroupLayer]
191 Возвращает PolygroupLayer->GetValue(TriangleID)
```

<a id="sym-250010"></a>

## UE::GeometryFlow::FMakeTriangleSetsFromConnectedComponentsNode::ComputeIndexSets

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshDecompositionNodes/MakeTriangleSetsNode.h, строка 207 · function

```
void UE::GeometryFlow::FMakeTriangleSetsFromConnectedComponentsNode::ComputeIndexSets(const FNamedDataMap & DatasIn,const FDynamicMesh3 & Mesh,FIndexSets & SetsOut)
```

AST · строки 207–216

```
209 Объявляет — FMeshConnectedComponents MeshRegions(&Mesh);
210 Вызывает MeshRegions.FindConnectedTriangles()
212 Перебор — for (const FMeshConnectedComponents::FComponent& Component : MeshRegions.Components)
214   Вызывает SetsOut.AppendSet(Component.Indices)
```

<a id="sym-250011"></a>

## UE::GeometryFlow::FMakeTriangleSetsFromWeightMapNode::InParamWeightMap

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshDecompositionNodes/MakeTriangleSetsNode.h, строка 230 · function

```
const FString UE::GeometryFlow::FMakeTriangleSetsFromWeightMapNode::InParamWeightMap()
```

Возвращает результат TEXT с аргументами "WeightMap". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает TEXT("WeightMap")
```

<a id="sym-250012"></a>

## UE::GeometryFlow::FMakeTriangleSetsFromWeightMapNode::InParamThreshold

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshDecompositionNodes/MakeTriangleSetsNode.h, строка 231 · function

```
const FString UE::GeometryFlow::FMakeTriangleSetsFromWeightMapNode::InParamThreshold()
```

Возвращает результат TEXT с аргументами "Threshold". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает TEXT("Threshold")
```

<a id="sym-250013"></a>

## UE::GeometryFlow::FMakeTriangleSetsFromWeightMapNode::FMakeTriangleSetsFromWeightMapNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshDecompositionNodes/MakeTriangleSetsNode.h, строка 233 · function

```
UE::GeometryFlow::FMakeTriangleSetsFromWeightMapNode::FMakeTriangleSetsFromWeightMapNode()
```

AST · строки 233–237

```
233 Инициализирует — : FMakeTriangleSetsFromMeshNode()
235 Вызывает AddInput(InParamWeightMap(), MakeBasicInput<FWeightMap>())
236 Вызывает AddInput(InParamThreshold(), MakeUnique<TBasicNodeInput<float, (int)EDataTypes::Float>>())
```

<a id="sym-250014"></a>

## UE::GeometryFlow::FMakeTriangleSetsFromWeightMapNode::CheckAdditionalInputs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshDecompositionNodes/MakeTriangleSetsNode.h, строка 239 · function

```
void UE::GeometryFlow::FMakeTriangleSetsFromWeightMapNode::CheckAdditionalInputs(const FNamedDataMap & DatasIn,bool & bRecomputeRequired,bool & bAllInputsValid)
```

AST · строки 239–243

```
241 Вызывает FindAndUpdateInputForEvaluate(InParamWeightMap(), DatasIn, bRecomputeRequired, bAllInputsValid)
242 Вызывает FindAndUpdateInputForEvaluate(InParamThreshold(), DatasIn, bRecomputeRequired, bAllInputsValid)
```

<a id="sym-250015"></a>

## UE::GeometryFlow::FMakeTriangleSetsFromWeightMapNode::ComputeIndexSets

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshDecompositionNodes/MakeTriangleSetsNode.h, строка 245 · function

```
void UE::GeometryFlow::FMakeTriangleSetsFromWeightMapNode::ComputeIndexSets(const FNamedDataMap & DatasIn,const FDynamicMesh3 & Mesh,FIndexSets & SetsOut)
```

AST · строки 245–271

```
247 Объявляет — TSafeSharedPtr<IData> WeightMapArg = DatasIn.FindData(InParamWeightMap());
248 Объявляет — const FWeightMap& WeightMap = WeightMapArg->GetDataConstRef<FWeightMap>(FWeightMap::DataTypeIdentifier);
249 Объявляет — const TArray<float>& Weights = WeightMap.Weights;
250 Вызывает check(Weights.Num() >= Mesh.MaxVertexID())
252 Объявляет — TSafeSharedPtr<IData> ThresholdArg = DatasIn.FindData(InParamThreshold());
253 Объявляет — const float Threshold = ThresholdArg->GetDataConstRef<float>((int)EDataTypes::Float);
255 Объявляет — TArray<int32> Set;
257 Перебор — for (int TriangleID : Mesh.TriangleIndicesItr())
259   Объявляет — FIndex3i Triangle = Mesh.GetTriangle(TriangleID);
260   Перебор — for (int VertexID : {Triangle[0], Triangle[1], Triangle[2]} )
262     Если (Weights[VertexID] > Threshold)
264       Вызывает Set.Add(TriangleID)
265       Выходит из ближайшего цикла или switch — break;
270 Вызывает SetsOut.AppendSet(Set)
```

<a id="sym-250016"></a>

## UE::GeometryFlow::FMeshProcessingNodeRegistration::RegisterNodes

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodeRegistration.h, строка 15 · prototype

```
void UE::GeometryFlow::FMeshProcessingNodeRegistration::RegisterNodes()
```

[Разбор связанной реализации](symbols-0250.md#sym-249927)

Комментарий исходника

```
Required registration of the geometry flow graph nodes in the MeshProcessing Module.
```

<a id="sym-250017"></a>

## UE::GeometryFlow::FCompactMeshNode::FCompactMeshNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/CompactMeshNode.h, строка 22 · function

```
UE::GeometryFlow::FCompactMeshNode::FCompactMeshNode()
```

AST · строки 22–26

```
25 Вызывает ConfigureInputFlags(InParamMesh(), FNodeInputFlags::Transformable())
```

<a id="sym-250018"></a>

## UE::GeometryFlow::FCompactMeshNode::ProcessMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/CompactMeshNode.h, строка 28 · function

```
void UE::GeometryFlow::FCompactMeshNode::ProcessMesh(const FNamedDataMap & DatasIn,const FDynamicMesh3 & MeshIn,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

Передаёт управление MeshOut.CompactCopy с аргументами MeshIn. Сам вызов записан как отдельная инструкция.

AST · строки 28–35

```
34 Вызывает MeshOut.CompactCopy(MeshIn)
```

<a id="sym-250019"></a>

## UE::GeometryFlow::FCompactMeshNode::ProcessMeshInPlace

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/CompactMeshNode.h, строка 37 · function

```
void UE::GeometryFlow::FCompactMeshNode::ProcessMeshInPlace(const FNamedDataMap & DatasIn,FDynamicMesh3 & MeshInOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

Передаёт управление MeshInOut.CompactInPlace без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–43

```
42 Вызывает MeshInOut.CompactInPlace()
```

<a id="sym-250020"></a>

## FGenerateConvexHullMeshSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/GenerateConvexHullMeshNode.h, строка 15 · prototype

```
GENERATED_USTRUCT_BODY () FGenerateConvexHullMeshSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EMeshProcessingDataTypes::GenerateConvexHullMeshSettings)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-250021"></a>

## UE::GeometryFlow::FGenerateConvexHullMeshNode::ProcessMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/GenerateConvexHullMeshNode.h, строка 44 · function

```
void UE::GeometryFlow::FGenerateConvexHullMeshNode::ProcessMesh(const FNamedDataMap & DatasIn,const FGenerateConvexHullMeshSettings & SettingsIn,const FDynamicMesh3 & MeshIn,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

Передаёт управление MakeConvexHullMesh с аргументами MeshIn, SettingsIn, MeshOut, EvaluationInfo. Сам вызов записан как отдельная инструкция.

AST · строки 44–52

```
51 Вызывает MakeConvexHullMesh(MeshIn, SettingsIn, MeshOut, EvaluationInfo)
```

<a id="sym-250022"></a>

## UE::GeometryFlow::FGenerateConvexHullMeshNode::MakeConvexHullMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/GenerateConvexHullMeshNode.h, строка 54 · prototype

```
UE_API EGeometryFlowResult UE::GeometryFlow::FGenerateConvexHullMeshNode::MakeConvexHullMesh(const FDynamicMesh3 & MeshIn,const FGenerateConvexHullMeshSettings & Settings,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

[Разбор связанной реализации](symbols-0250.md#sym-249928)

<a id="sym-250023"></a>

## UE::GeometryFlow::FMeshDeleteTrianglesNode::InParamTriangleLists

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshDeleteTrianglesNode.h, строка 22 · function

```
const FString UE::GeometryFlow::FMeshDeleteTrianglesNode::InParamTriangleLists()
```

Возвращает результат TEXT с аргументами "TriangleLists". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("TriangleLists")
```

<a id="sym-250024"></a>

## UE::GeometryFlow::FMeshDeleteTrianglesNode::FMeshDeleteTrianglesNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshDeleteTrianglesNode.h, строка 26 · function

```
UE::GeometryFlow::FMeshDeleteTrianglesNode::FMeshDeleteTrianglesNode()
```

AST · строки 26–32

```
28 Вызывает AddInput(InParamTriangleLists(), MakeBasicInput<FIndexSets>())
31 Вызывает ConfigureInputFlags(InParamMesh(), FNodeInputFlags::Transformable())
```

<a id="sym-250025"></a>

## UE::GeometryFlow::FMeshDeleteTrianglesNode::CheckAdditionalInputs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshDeleteTrianglesNode.h, строка 34 · function

```
void UE::GeometryFlow::FMeshDeleteTrianglesNode::CheckAdditionalInputs(const FNamedDataMap & DatasIn,bool & bRecomputeRequired,bool & bAllInputsValid)
```

AST · строки 34–37

```
36 Вызывает FindAndUpdateInputForEvaluate(InParamTriangleLists(), DatasIn, bRecomputeRequired, bAllInputsValid)
```

<a id="sym-250026"></a>

## UE::GeometryFlow::FMeshDeleteTrianglesNode::ProcessMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshDeleteTrianglesNode.h, строка 40 · function

```
void UE::GeometryFlow::FMeshDeleteTrianglesNode::ProcessMesh(const FNamedDataMap & DatasIn,const FDynamicMesh3 & MeshIn,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 40–48

```
46 Записывает в MeshOut значение MeshIn
47 Вызывает DeleteTrianglesForMesh(DatasIn, MeshOut)
```

<a id="sym-250027"></a>

## UE::GeometryFlow::FMeshDeleteTrianglesNode::ProcessMeshInPlace

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshDeleteTrianglesNode.h, строка 50 · function

```
void UE::GeometryFlow::FMeshDeleteTrianglesNode::ProcessMeshInPlace(const FNamedDataMap & DatasIn,FDynamicMesh3 & MeshInOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

Передаёт управление DeleteTrianglesForMesh с аргументами DatasIn, MeshInOut. Сам вызов записан как отдельная инструкция.

AST · строки 50–56

```
55 Вызывает DeleteTrianglesForMesh(DatasIn, MeshInOut)
```

<a id="sym-250028"></a>

## UE::GeometryFlow::FMeshDeleteTrianglesNode::DeleteTrianglesForMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshDeleteTrianglesNode.h, строка 59 · function

```
void UE::GeometryFlow::FMeshDeleteTrianglesNode::DeleteTrianglesForMesh(const FNamedDataMap & DatasIn,FDynamicMesh3 & EditMesh)
```

AST · строки 59–69

```
61 Объявляет — TSafeSharedPtr<IData> TriangleSetsArg = DatasIn.FindData(InParamTriangleLists());
62 Объявляет — const FIndexSets& TriangleSets = TriangleSetsArg->GetDataConstRef<FIndexSets>(FIndexSets::DataTypeIdentifier);
64 Объявляет — FDynamicMeshEditor Editor(&EditMesh);
65 Перебор — for (const TArray<int32>& Set : TriangleSets.IndexSets)
67   Вызывает Editor.RemoveTriangles(Set, true)
```

<a id="sym-250029"></a>

## FMeshMakeCleanGeometrySettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshMakeCleanGeometryNode.h, строка 15 · prototype

```
GENERATED_USTRUCT_BODY () FMeshMakeCleanGeometrySettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EMeshProcessingDataTypes::MakeCleanGeometrySettings)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-250030"></a>

## UE::GeometryFlow::FMeshMakeCleanGeometryNode::ProcessMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshMakeCleanGeometryNode.h, строка 69 · prototype

```
UE_API void UE::GeometryFlow::FMeshMakeCleanGeometryNode::ProcessMesh(const FNamedDataMap & DatasIn,const FMeshMakeCleanGeometrySettings & SettingsIn,const FDynamicMesh3 & MeshIn,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

[Разбор связанной реализации](symbols-0250.md#sym-249929)

<a id="sym-250031"></a>

## UE::GeometryFlow::FMeshMakeCleanGeometryNode::ProcessMeshInPlace

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshMakeCleanGeometryNode.h, строка 76 · prototype

```
UE_API void UE::GeometryFlow::FMeshMakeCleanGeometryNode::ProcessMeshInPlace(const FNamedDataMap & DatasIn,const FMeshMakeCleanGeometrySettings & Settings,FDynamicMesh3 & MeshInOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

[Разбор связанной реализации](symbols-0250.md#sym-249930)

<a id="sym-250032"></a>

## UE::GeometryFlow::FMeshMakeCleanGeometryNode::ApplyMakeCleanGeometry

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshMakeCleanGeometryNode.h, строка 84 · prototype

```
UE_API void UE::GeometryFlow::FMeshMakeCleanGeometryNode::ApplyMakeCleanGeometry(FDynamicMesh3 & MeshInOut,const FMeshMakeCleanGeometrySettings & Settings)
```

[Разбор связанной реализации](symbols-0250.md#sym-249932)

<a id="sym-250033"></a>

## UE::GeometryFlow::FromUEnum

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshNormalFlowNode.h, строка 27 · function

```
UE::Geometry::FRemesher::ESmoothTypes UE::GeometryFlow::FromUEnum(const EGeometryFlow_SmoothTypes & SmoothType)
```

AST · строки 27–27

```
27 Возвращает static_cast<FRemesher::ESmoothTypes>(SmoothType)
```

<a id="sym-250034"></a>

## UE::GeometryFlow::ToUEnum

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshNormalFlowNode.h, строка 28 · function

```
EGeometryFlow_SmoothTypes UE::GeometryFlow::ToUEnum(const UE::Geometry::FRemesher::ESmoothTypes & SmoothType)
```

AST · строки 28–28

```
28 Возвращает static_cast<EGeometryFlow_SmoothTypes>(SmoothType)
```

<a id="sym-250035"></a>

## FMeshNormalFlowSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshNormalFlowNode.h, строка 36 · prototype

```
GENERATED_USTRUCT_BODY () FMeshNormalFlowSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EMeshProcessingDataTypes::NormalFlowSettings)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-250036"></a>

## UE::GeometryFlow::FMeshNormalFlowNode::InParamTargetMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshNormalFlowNode.h, строка 78 · function

```
const FString UE::GeometryFlow::FMeshNormalFlowNode::InParamTargetMesh()
```

Возвращает результат TEXT с аргументами "TargetMesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает TEXT("TargetMesh")
```

<a id="sym-250037"></a>

## UE::GeometryFlow::FMeshNormalFlowNode::FMeshNormalFlowNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshNormalFlowNode.h, строка 80 · function

```
UE::GeometryFlow::FMeshNormalFlowNode::FMeshNormalFlowNode()
```

AST · строки 80–83

```
80 Инициализирует — : TProcessMeshWithSettingsBaseNode<FMeshNormalFlowSettings>()
82 Вызывает AddInput(InParamTargetMesh(), MakeUnique<FDynamicMeshInput>())
```

<a id="sym-250038"></a>

## UE::GeometryFlow::FMeshNormalFlowNode::ProcessMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshNormalFlowNode.h, строка 85 · prototype

```
UE_API void UE::GeometryFlow::FMeshNormalFlowNode::ProcessMesh(const FNamedDataMap & DatasIn,const FMeshNormalFlowSettings & SettingsIn,const FDynamicMesh3 & MeshIn,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

[Разбор связанной реализации](symbols-0250.md#sym-249936)

<a id="sym-250039"></a>

## UE::GeometryFlow::FMeshNormalFlowNode::ProcessMeshInPlace

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshNormalFlowNode.h, строка 92 · prototype

```
UE_API void UE::GeometryFlow::FMeshNormalFlowNode::ProcessMeshInPlace(const FNamedDataMap & DatasIn,const FMeshNormalFlowSettings & SettingsIn,FDynamicMesh3 & MeshInOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

[Разбор связанной реализации](symbols-0250.md#sym-249937)

<a id="sym-250040"></a>

## UE::GeometryFlow::FMeshNormalFlowNode::CheckAdditionalInputs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshNormalFlowNode.h, строка 98 · prototype

```
UE_API void UE::GeometryFlow::FMeshNormalFlowNode::CheckAdditionalInputs(const FNamedDataMap & DatasIn,bool & bRecomputeRequired,bool & bAllInputsValid)
```

[Разбор связанной реализации](symbols-0250.md#sym-249934)

<a id="sym-250041"></a>

## UE::GeometryFlow::FMeshNormalFlowNode::DoNormalFlow

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshNormalFlowNode.h, строка 105 · prototype

```
UE_API void UE::GeometryFlow::FMeshNormalFlowNode::DoNormalFlow(const FMeshNormalFlowSettings & SettingsIn,const FDynamicMesh3 & ProjectionTargetMesh,bool bAttributesHaveBeenDiscarded,FDynamicMesh3 & EditMesh)
```

[Разбор связанной реализации](symbols-0250.md#sym-249935)

<a id="sym-250042"></a>

## FMeshNormalsSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshNormalsNodes.h, строка 26 · prototype

```
GENERATED_USTRUCT_BODY () FMeshNormalsSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EMeshProcessingDataTypes::NormalsSettings)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-250043"></a>

## UE::GeometryFlow::FromUEnum

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshNormalsNodes.h, строка 60 · function

```
EComputeNormalsType UE::GeometryFlow::FromUEnum(const EGeometryFlow_ComputeNormalsType & ComputeNormalsType)
```

AST · строки 60–63

```
62 Возвращает static_cast<EComputeNormalsType>(ComputeNormalsType)
```

<a id="sym-250044"></a>

## UE::GeometryFlow::ToUEnum

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshNormalsNodes.h, строка 64 · function

```
EGeometryFlow_ComputeNormalsType UE::GeometryFlow::ToUEnum(const EComputeNormalsType & ComputeNormalsType)
```

AST · строки 64–67

```
66 Возвращает static_cast<EGeometryFlow_ComputeNormalsType>(ComputeNormalsType)
```

<a id="sym-250045"></a>

## UE::GeometryFlow::FComputeMeshNormalsNode::FComputeMeshNormalsNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshNormalsNodes.h, строка 84 · function

```
UE::GeometryFlow::FComputeMeshNormalsNode::FComputeMeshNormalsNode()
```

AST · строки 84–88

```
84 Инициализирует — : TProcessMeshWithSettingsBaseNode<FMeshNormalsSettings>()
87 Вызывает ConfigureInputFlags(InParamMesh(), FNodeInputFlags::Transformable())
```

<a id="sym-250046"></a>

## UE::GeometryFlow::FComputeMeshNormalsNode::ProcessMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshNormalsNodes.h, строка 91 · function

```
void UE::GeometryFlow::FComputeMeshNormalsNode::ProcessMesh(const FNamedDataMap & DatasIn,const FMeshNormalsSettings & Settings,const FDynamicMesh3 & MeshIn,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 91–100

```
98 Записывает в MeshOut значение MeshIn
99 Вызывает ComputeNormals(Settings, MeshOut)
```

<a id="sym-250047"></a>

## UE::GeometryFlow::FComputeMeshNormalsNode::ProcessMeshInPlace

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshNormalsNodes.h, строка 102 · function

```
void UE::GeometryFlow::FComputeMeshNormalsNode::ProcessMeshInPlace(const FNamedDataMap & DatasIn,const FMeshNormalsSettings & Settings,FDynamicMesh3 & MeshInOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

Передаёт управление ComputeNormals с аргументами Settings, MeshInOut. Сам вызов записан как отдельная инструкция.

AST · строки 102–109

```
108 Вызывает ComputeNormals(Settings, MeshInOut)
```

<a id="sym-250048"></a>

## UE::GeometryFlow::FComputeMeshNormalsNode::ComputeNormals

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshNormalsNodes.h, строка 112 · function

```
void UE::GeometryFlow::FComputeMeshNormalsNode::ComputeNormals(const FMeshNormalsSettings & Settings,FDynamicMesh3 & MeshInOut)
```

AST · строки 112–155

```
114 Если (MeshInOut.HasAttributes() == false)
116   Вызывает MeshInOut.EnableAttributes()
118 Объявляет — FDynamicMeshNormalOverlay* Normals = MeshInOut.Attributes()->PrimaryNormals();
119 Если (Normals == nullptr)
121   Вызывает MeshInOut.Attributes()->SetNumNormalLayers(1)
122   Записывает в Normals значение MeshInOut.Attributes()->PrimaryNormals()
125 Если (Settings.NormalsType == ToUEnum( EComputeNormalsType::PerTriangle))
127   Вызывает ensure(Settings.bInvert == false)
128   Вызывает FMeshNormals::InitializeMeshToPerTriangleNormals(&MeshInOut)
129   Завершает вызов без значения
131 Иначе
131   Если (Settings.NormalsType == ToUEnum( EComputeNormalsType::PerVertex))
133     Вызывает ensure(Settings.bInvert == false)
134     Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(Normals, false)
135     Завершает вызов без значения
139 Если (Settings.NormalsType == ToUEnum( EComputeNormalsType::FromFaceAngleThreshold))
141   Вызывает FMeshNormals::InitializeOverlayTopologyFromOpeningAngle(&MeshInOut, Normals, Settings.AngleThresholdDeg)
143 Иначе
143   Если (Settings.NormalsType == ToUEnum( EComputeNormalsType::FromGroups))
145     Вызывает FMeshNormals::InitializeOverlayTopologyFromFaceGroups(&MeshInOut, Normals)
147   Иначе
147     Если (Settings.NormalsType != ToUEnum( EComputeNormalsType::RecomputeExistingTopology))
149       Вызывает ensure(false)
152 Объявляет — FMeshNormals MeshNormals(&MeshInOut);
153 Вызывает MeshNormals.RecomputeOverlayNormals(Normals, Settings.bAreaWeighted, Settings.bAngleWeighted)
154 Вызывает MeshNormals.CopyToOverlay(Normals, Settings.bInvert)
```

<a id="sym-250049"></a>

## UE::GeometryFlow::FComputeMeshPerVertexOverlayNormalsNode::ApplyNodeToMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshNormalsNodes.h, строка 169 · function

```
void UE::GeometryFlow::FComputeMeshPerVertexOverlayNormalsNode::ApplyNodeToMesh(FDynamicMesh3 & MeshInOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 169–182

```
171 Если (MeshInOut.HasAttributes() == false)
173   Вызывает MeshInOut.EnableAttributes()
175 Объявляет — FDynamicMeshNormalOverlay* Normals = MeshInOut.Attributes()->PrimaryNormals();
176 Если (Normals == nullptr)
178   Вызывает MeshInOut.Attributes()->SetNumNormalLayers(1)
179   Записывает в Normals значение MeshInOut.Attributes()->PrimaryNormals()
181 Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(Normals, false)
```

<a id="sym-250050"></a>

## UE::GeometryFlow::FComputeMeshPerVertexNormalsNode::ApplyNodeToMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshNormalsNodes.h, строка 195 · function

```
void UE::GeometryFlow::FComputeMeshPerVertexNormalsNode::ApplyNodeToMesh(FDynamicMesh3 & MeshInOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

Передаёт управление FMeshNormals::QuickComputeVertexNormals с аргументами MeshInOut, false. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает FMeshNormals::QuickComputeVertexNormals(MeshInOut, false)
```

<a id="sym-250051"></a>

## UE::GeometryFlow::FProcessMeshBaseNode::InParamMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshProcessingBaseNodes.h, строка 24 · function

```
const FString UE::GeometryFlow::FProcessMeshBaseNode::InParamMesh()
```

Возвращает результат TEXT с аргументами "Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("Mesh")
```

<a id="sym-250052"></a>

## UE::GeometryFlow::FProcessMeshBaseNode::OutParamResultMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshProcessingBaseNodes.h, строка 25 · function

```
const FString UE::GeometryFlow::FProcessMeshBaseNode::OutParamResultMesh()
```

Возвращает результат TEXT с аргументами "ResultMesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает TEXT("ResultMesh")
```

<a id="sym-250053"></a>

## UE::GeometryFlow::FProcessMeshBaseNode::FProcessMeshBaseNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshProcessingBaseNodes.h, строка 28 · function

```
UE::GeometryFlow::FProcessMeshBaseNode::FProcessMeshBaseNode()
```

AST · строки 28–33

```
30 Вызывает AddInput(InParamMesh(), MakeUnique<FDynamicMeshInput>())
32 Вызывает AddOutput(OutParamResultMesh(), MakeUnique<FDynamicMeshOutput>())
```

<a id="sym-250054"></a>

## UE::GeometryFlow::FProcessMeshBaseNode::ProcessMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshProcessingBaseNodes.h, строка 42 · function

```
void UE::GeometryFlow::FProcessMeshBaseNode::ProcessMesh(const FNamedDataMap & DatasIn,const FDynamicMesh3 & MeshIn,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 42–49

```
48 Вызывает check(false)
```

<a id="sym-250055"></a>

## UE::GeometryFlow::FProcessMeshBaseNode::ProcessMeshInPlace

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshProcessingBaseNodes.h, строка 51 · function

```
void UE::GeometryFlow::FProcessMeshBaseNode::ProcessMeshInPlace(const FNamedDataMap & DatasIn,FDynamicMesh3 & MeshInOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 51–57

```
56 Вызывает ensureMsgf(false, TEXT("TProcessMeshBaseNode::ProcessMeshInPlace called but not defined!"))
```

<a id="sym-250056"></a>

## UE::GeometryFlow::FProcessMeshBaseNode::CheckAdditionalInputs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshProcessingBaseNodes.h, строка 60 · function

```
void UE::GeometryFlow::FProcessMeshBaseNode::CheckAdditionalInputs(const FNamedDataMap & DatasIn,bool & bRecomputeRequired,bool & bAllInputsValid)
```

AST · строки 60–63

```
61 Пустое тело функции.
```

<a id="sym-250057"></a>

## UE::GeometryFlow::FProcessMeshBaseNode::Evaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshProcessingBaseNodes.h, строка 67 · function

```
void UE::GeometryFlow::FProcessMeshBaseNode::Evaluate(const FNamedDataMap & DatasIn,FNamedDataMap & DatasOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 67–131

```
72 Если (ensure(DatasOut.Contains(OutParamResultMesh())))
74   Объявляет — bool bAllInputsValid = true;
75   Объявляет — bool bRecomputeRequired = ( IsOutputAvailable(OutParamResultMesh()) == false );
76   Объявляет — TSafeSharedPtr<IData> MeshArg = FindAndUpdateInputForEvaluate(InParamMesh(), DatasIn, bRecomputeRequired, bAllInputsValid);
77   Вызывает CheckAdditionalInputs(DatasIn, bRecomputeRequired, bAllInputsValid)
78   Если (bAllInputsValid)
80     Если (bRecomputeRequired)
83       Вызывает ClearAllOutputs()
85       Объявляет — bool bIsMeshMutable = DatasIn.GetDataFlags(InParamMesh()).bIsMutableData;
86       Если (bIsMeshMutable)
88         Вызывает UE_LOGF(LogGeometryFlowMeshProcessing, Display, "[%ls]  RECOMPUTING MeshOp In Place!", *GetIdentifier())
90         Объявляет — FDynamicMesh3 EditableMesh;
91         Вызывает MeshArg->GiveTo<FDynamicMesh3>(EditableMesh, (int)EMeshProcessingDataTypes::DynamicMesh)
92         Вызывает ProcessMeshInPlace(DatasIn, EditableMesh, EvaluationInfo)
94         Если (EvaluationInfo && EvaluationInfo->Progress && EvaluationInfo->Progress->Cancelled())
96           Завершает вызов без значения
100         Объявляет — TSafeSharedPtr<FDataDynamicMesh> Result = MakeSafeShared<FDataDynamicMesh>();
101         Вызывает Result->MoveData(MoveTemp(EditableMesh))
102         Вызывает SetOutput(OutParamResultMesh(), Result)
104       Иначе
106         Вызывает UE_LOGF(LogGeometryFlowMeshProcessing, Display, "[%ls]  RECOMPUTING MeshOp", *GetIdentifier())
109         Объявляет — const FDynamicMesh3& SourceMesh = MeshArg->GetDataConstRef<FDynamicMesh3>((int)EMeshProcessingDataTypes::DynamicMesh);
112         Объявляет — FDynamicMesh3 ResultMesh;
113         Вызывает ProcessMesh(DatasIn, SourceMesh, ResultMesh, EvaluationInfo)
115         Если (EvaluationInfo && EvaluationInfo->Progress && EvaluationInfo->Progress->Cancelled())
117           Завершает вызов без значения
121         Объявляет — TSafeSharedPtr<FDataDynamicMesh> Result = MakeSafeShared<FDataDynamicMesh>();
122         Вызывает Result->MoveData(MoveTemp(ResultMesh))
123         Вызывает SetOutput(OutParamResultMesh(), Result)
126       Вызывает EvaluationInfo->CountCompute(this)
128     Вызывает DatasOut.SetData(OutParamResultMesh(), GetOutput(OutParamResultMesh()))
```

<a id="sym-250058"></a>

## UE::GeometryFlow::FSimpleInPlaceProcessMeshBaseNode::FSimpleInPlaceProcessMeshBaseNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshProcessingBaseNodes.h, строка 149 · function

```
UE::GeometryFlow::FSimpleInPlaceProcessMeshBaseNode::FSimpleInPlaceProcessMeshBaseNode()
```

AST · строки 149–153

```
152 Вызывает ConfigureInputFlags(InParamMesh(), FNodeInputFlags::Transformable())
```

<a id="sym-250059"></a>

## UE::GeometryFlow::FSimpleInPlaceProcessMeshBaseNode::ProcessMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshProcessingBaseNodes.h, строка 155 · function

```
void UE::GeometryFlow::FSimpleInPlaceProcessMeshBaseNode::ProcessMesh(const FNamedDataMap & DatasIn,const FDynamicMesh3 & MeshIn,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 155–159

```
157 Записывает в MeshOut значение MeshIn
158 Вызывает ApplyNodeToMesh(MeshOut, EvaluationInfo)
```

<a id="sym-250060"></a>

## UE::GeometryFlow::FSimpleInPlaceProcessMeshBaseNode::ProcessMeshInPlace

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshProcessingBaseNodes.h, строка 161 · function

```
void UE::GeometryFlow::FSimpleInPlaceProcessMeshBaseNode::ProcessMeshInPlace(const FNamedDataMap & DatasIn,FDynamicMesh3 & MeshInOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

Передаёт управление ApplyNodeToMesh с аргументами MeshInOut, EvaluationInfo. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает ApplyNodeToMesh(MeshInOut, EvaluationInfo)
```

<a id="sym-250061"></a>

## UE::GeometryFlow::FSimpleInPlaceProcessMeshBaseNode::ApplyNodeToMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshProcessingBaseNodes.h, строка 167 · prototype

```
void UE::GeometryFlow::FSimpleInPlaceProcessMeshBaseNode::ApplyNodeToMesh(FDynamicMesh3 & MeshInOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-250062"></a>

## UE::GeometryFlow::Private::LogMeshProcessing

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshProcessingBaseNodes.h, строка 181 · function

```
void UE::GeometryFlow::Private::LogMeshProcessing(const TCHAR * Identifier,const TCHAR * Message)
```

Передаёт управление UE_LOGF с аргументами LogGeometryFlowMeshProcessing, Display, "[%ls]  %ls", Identifier, Message. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает UE_LOGF(LogGeometryFlowMeshProcessing, Display, "[%ls]  %ls", Identifier, Message)
```

<a id="sym-250063"></a>

## UE::GeometryFlow::TProcessMeshWithSettingsBaseNode::InParamMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshProcessingBaseNodes.h, строка 196 · function

```
const FString UE::GeometryFlow::TProcessMeshWithSettingsBaseNode::InParamMesh()
```

Возвращает результат TEXT с аргументами "Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает TEXT("Mesh")
```

<a id="sym-250064"></a>

## UE::GeometryFlow::TProcessMeshWithSettingsBaseNode::InParamSettings

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshProcessingBaseNodes.h, строка 197 · function

```
const FString UE::GeometryFlow::TProcessMeshWithSettingsBaseNode::InParamSettings()
```

Возвращает результат TEXT с аргументами "Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает TEXT("Settings")
```

<a id="sym-250065"></a>

## UE::GeometryFlow::TProcessMeshWithSettingsBaseNode::OutParamResultMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshProcessingBaseNodes.h, строка 198 · function

```
const FString UE::GeometryFlow::TProcessMeshWithSettingsBaseNode::OutParamResultMesh()
```

Возвращает результат TEXT с аргументами "ResultMesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает TEXT("ResultMesh")
```

<a id="sym-250066"></a>

## UE::GeometryFlow::TProcessMeshWithSettingsBaseNode::TProcessMeshWithSettingsBaseNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshProcessingBaseNodes.h, строка 201 · function

```
UE::GeometryFlow::TProcessMeshWithSettingsBaseNode::TProcessMeshWithSettingsBaseNode()
```

AST · строки 201–207

```
203 Вызывает AddInput(InParamMesh(), MakeUnique<FDynamicMeshInput>())
204 Вызывает AddInput(InParamSettings(), MakeUnique<TBasicNodeInput<SettingsType, SettingsType::DataTypeIdentifier>>())
206 Вызывает AddOutput(OutParamResultMesh(), MakeUnique<FDynamicMeshOutput>())
```

<a id="sym-250067"></a>

## UE::GeometryFlow::TProcessMeshWithSettingsBaseNode::ProcessMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshProcessingBaseNodes.h, строка 210 · function

```
void UE::GeometryFlow::TProcessMeshWithSettingsBaseNode::ProcessMesh(const FNamedDataMap & DatasIn,const SettingsType & SettingsIn,const FDynamicMesh3 & MeshIn,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 210–217

```
216 Пустое тело функции.
```

<a id="sym-250068"></a>

## UE::GeometryFlow::TProcessMeshWithSettingsBaseNode::ProcessMeshInPlace

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshProcessingBaseNodes.h, строка 219 · function

```
void UE::GeometryFlow::TProcessMeshWithSettingsBaseNode::ProcessMeshInPlace(const FNamedDataMap & DatasIn,const SettingsType & SettingsIn,FDynamicMesh3 & MeshInOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 219–226

```
225 Вызывает ensureMsgf(false, TEXT("TProcessMeshWithSettingsBaseNode::ProcessMeshInPlace called but not defined!"))
```

<a id="sym-250069"></a>

## UE::GeometryFlow::TProcessMeshWithSettingsBaseNode::CheckAdditionalInputs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshProcessingBaseNodes.h, строка 229 · function

```
void UE::GeometryFlow::TProcessMeshWithSettingsBaseNode::CheckAdditionalInputs(const FNamedDataMap & DatasIn,bool & bRecomputeRequired,bool & bAllInputsValid)
```

AST · строки 229–232

```
230 Пустое тело функции.
```

<a id="sym-250070"></a>

## UE::GeometryFlow::TProcessMeshWithSettingsBaseNode::Evaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshProcessingBaseNodes.h, строка 236 · function

```
void UE::GeometryFlow::TProcessMeshWithSettingsBaseNode::Evaluate(const FNamedDataMap & DatasIn,FNamedDataMap & DatasOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 236–305

```
241 Если (ensure(DatasOut.Contains(OutParamResultMesh())))
243   Объявляет — bool bAllInputsValid = true;
244   Объявляет — bool bRecomputeRequired = ( IsOutputAvailable(OutParamResultMesh()) == false );
245   Объявляет — TSafeSharedPtr<IData> MeshArg = FindAndUpdateInputForEvaluate(InParamMesh(), DatasIn, bRecomputeRequired, bAllInputsValid);
246   Объявляет — TSafeSharedPtr<IData> SettingsArg = FindAndUpdateInputForEvaluate(InParamSettings(), DatasIn, bRecomputeRequired, bAllInputsValid);
247   Вызывает CheckAdditionalInputs(DatasIn, bRecomputeRequired, bAllInputsValid)
248   Если (bAllInputsValid)
250     Если (bRecomputeRequired)
253       Вызывает ClearAllOutputs()
256       Объявляет — SettingsType Settings;
257       Вызывает SettingsArg->GetDataCopy(Settings, SettingsType::DataTypeIdentifier)
259       Объявляет — bool bIsMeshMutable = DatasIn.GetDataFlags(InParamMesh()).bIsMutableData;
260       Если (bIsMeshMutable)
262         Вызывает Private::LogMeshProcessing(*GetIdentifier(), TEXT("RECOMPUTING MeshOp In Place!"))
264         Объявляет — FDynamicMesh3 EditableMesh;
265         Вызывает MeshArg->GiveTo<FDynamicMesh3>(EditableMesh, (int)EMeshProcessingDataTypes::DynamicMesh)
266         Вызывает ProcessMeshInPlace(DatasIn, Settings, EditableMesh, EvaluationInfo)
268         Если (EvaluationInfo && EvaluationInfo->Progress && EvaluationInfo->Progress->Cancelled())
270           Завершает вызов без значения
274         Объявляет — TSafeSharedPtr<FDataDynamicMesh> Result = MakeSafeShared<FDataDynamicMesh>();
275         Вызывает Result->MoveData(MoveTemp(EditableMesh))
276         Вызывает SetOutput(OutParamResultMesh(), Result)
278       Иначе
280         Вызывает Private::LogMeshProcessing(*GetIdentifier(), TEXT("RECOMPUTING MeshOp"))
283         Объявляет — const FDynamicMesh3& SourceMesh = MeshArg->GetDataConstRef<FDynamicMesh3>((int)EMeshProcessingDataTypes::DynamicMesh);
286         Объявляет — FDynamicMesh3 ResultMesh;
287         Вызывает ProcessMesh(DatasIn, Settings, SourceMesh, ResultMesh, EvaluationInfo)
289         Если (EvaluationInfo && EvaluationInfo->Progress && EvaluationInfo->Progress->Cancelled())
291           Завершает вызов без значения
295         Объявляет — TSafeSharedPtr<FDataDynamicMesh> Result = MakeSafeShared<FDataDynamicMesh>();
296         Вызывает Result->MoveData(MoveTemp(ResultMesh))
297         Вызывает SetOutput(OutParamResultMesh(), Result)
300       Вызывает EvaluationInfo->CountCompute(this)
302     Вызывает DatasOut.SetData(OutParamResultMesh(), GetOutput(OutParamResultMesh()))
```

<a id="sym-250071"></a>

## FMeshRecalculateUVsSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshRecalculateUVsNode.h, строка 23 · prototype

```
GENERATED_USTRUCT_BODY () FMeshRecalculateUVsSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EMeshProcessingDataTypes::RecalculateUVsSettings)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-250072"></a>

## UE::GeometryFlow::FromUEnum

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshRecalculateUVsNode.h, строка 43 · function

```
ERecalculateUVsUnwrapType UE::GeometryFlow::FromUEnum(const EGeometryFlow_RecalculateUVsUnwrapType & UVsUnwrapType)
```

AST · строки 43–46

```
45 Возвращает static_cast<ERecalculateUVsUnwrapType>(UVsUnwrapType)
```

<a id="sym-250073"></a>

## UE::GeometryFlow::ToUEnum

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshRecalculateUVsNode.h, строка 47 · function

```
EGeometryFlow_RecalculateUVsUnwrapType UE::GeometryFlow::ToUEnum(const ERecalculateUVsUnwrapType & UVsUnwrapType)
```

AST · строки 47–50

```
49 Возвращает static_cast<EGeometryFlow_RecalculateUVsUnwrapType>(UVsUnwrapType)
```

<a id="sym-250074"></a>

## UE::GeometryFlow::FMeshRecalculateUVsNode::FMeshRecalculateUVsNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshRecalculateUVsNode.h, строка 66 · function

```
UE::GeometryFlow::FMeshRecalculateUVsNode::FMeshRecalculateUVsNode()
```

AST · строки 66–70

```
66 Инициализирует — : TProcessMeshWithSettingsBaseNode<FMeshRecalculateUVsSettings>()
69 Вызывает ConfigureInputFlags(InParamMesh(), FNodeInputFlags::Transformable())
```

<a id="sym-250075"></a>

## UE::GeometryFlow::FMeshRecalculateUVsNode::ProcessMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshRecalculateUVsNode.h, строка 72 · function

```
void UE::GeometryFlow::FMeshRecalculateUVsNode::ProcessMesh(const FNamedDataMap & DatasIn,const FMeshRecalculateUVsSettings & Settings,const FDynamicMesh3 & MeshIn,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 72–81

```
79 Записывает в MeshOut значение MeshIn
80 Вызывает RecalculateUVsOnMesh(MeshOut, Settings)
```

<a id="sym-250076"></a>

## UE::GeometryFlow::FMeshRecalculateUVsNode::ProcessMeshInPlace

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshRecalculateUVsNode.h, строка 83 · function

```
void UE::GeometryFlow::FMeshRecalculateUVsNode::ProcessMeshInPlace(const FNamedDataMap & DatasIn,const FMeshRecalculateUVsSettings & Settings,FDynamicMesh3 & MeshInOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

Передаёт управление RecalculateUVsOnMesh с аргументами MeshInOut, Settings. Сам вызов записан как отдельная инструкция.

AST · строки 83–90

```
89 Вызывает RecalculateUVsOnMesh(MeshInOut, Settings)
```

<a id="sym-250077"></a>

## UE::GeometryFlow::FMeshRecalculateUVsNode::RecalculateUVsOnMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshRecalculateUVsNode.h, строка 92 · prototype

```
UE_API void UE::GeometryFlow::FMeshRecalculateUVsNode::RecalculateUVsOnMesh(FDynamicMesh3 & EditMesh,const FMeshRecalculateUVsSettings & Settings)
```

[Разбор связанной реализации](symbols-0250.md#sym-249938)

<a id="sym-250078"></a>

## FMeshRepackUVsSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshRepackUVsNode.h, строка 15 · prototype

```
GENERATED_USTRUCT_BODY () FMeshRepackUVsSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EMeshProcessingDataTypes::RepackUVsSettings)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-250079"></a>

## UE::GeometryFlow::FMeshRepackUVsNode::FMeshRepackUVsNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshRepackUVsNode.h, строка 49 · function

```
UE::GeometryFlow::FMeshRepackUVsNode::FMeshRepackUVsNode()
```

AST · строки 49–53

```
49 Инициализирует — : TProcessMeshWithSettingsBaseNode<FMeshRepackUVsSettings>()
52 Вызывает ConfigureInputFlags(InParamMesh(), FNodeInputFlags::Transformable())
```

<a id="sym-250080"></a>

## UE::GeometryFlow::FMeshRepackUVsNode::ProcessMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshRepackUVsNode.h, строка 55 · function

```
void UE::GeometryFlow::FMeshRepackUVsNode::ProcessMesh(const FNamedDataMap & DatasIn,const FMeshRepackUVsSettings & Settings,const FDynamicMesh3 & MeshIn,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 55–64

```
62 Записывает в MeshOut значение MeshIn
63 Вызывает RepackUVsForMesh(MeshOut, Settings)
```

<a id="sym-250081"></a>

## UE::GeometryFlow::FMeshRepackUVsNode::ProcessMeshInPlace

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshRepackUVsNode.h, строка 66 · function

```
void UE::GeometryFlow::FMeshRepackUVsNode::ProcessMeshInPlace(const FNamedDataMap & DatasIn,const FMeshRepackUVsSettings & Settings,FDynamicMesh3 & MeshInOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

Передаёт управление RepackUVsForMesh с аргументами MeshInOut, Settings. Сам вызов записан как отдельная инструкция.

AST · строки 66–73

```
72 Вызывает RepackUVsForMesh(MeshInOut, Settings)
```

<a id="sym-250082"></a>

## UE::GeometryFlow::FMeshRepackUVsNode::RepackUVsForMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshRepackUVsNode.h, строка 75 · prototype

```
UE_API void UE::GeometryFlow::FMeshRepackUVsNode::RepackUVsForMesh(FDynamicMesh3 & EditMesh,const FMeshRepackUVsSettings & Settings)
```

[Разбор связанной реализации](symbols-0250.md#sym-249940)

<a id="sym-250083"></a>

## UE::GeometryFlow::ToEdgeRefineFlags2

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshSimplifyNode.h, строка 58 · function

```
EEdgeRefineFlags UE::GeometryFlow::ToEdgeRefineFlags2(const EGeometryFlow_EdgeRefineFlags & Flag)
```

AST · строки 58–61

```
60 Возвращает static_cast<EEdgeRefineFlags>(Flag)
```

<a id="sym-250084"></a>

## FMeshSimplifySettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshSimplifyNode.h, строка 69 · prototype

```
GENERATED_USTRUCT_BODY () FMeshSimplifySettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EMeshProcessingDataTypes::SimplifySettings)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-250085"></a>

## UE::GeometryFlow::FromUEnum

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshSimplifyNode.h, строка 143 · function

```
EEdgeRefineFlags UE::GeometryFlow::FromUEnum(const EGeometryFlow_EdgeRefineFlags & Flag)
```

AST · строки 143–143

```
143 Возвращает static_cast<EEdgeRefineFlags>(Flag)
```

<a id="sym-250086"></a>

## UE::GeometryFlow::ToUEnum

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshSimplifyNode.h, строка 144 · function

```
EGeometryFlow_EdgeRefineFlags UE::GeometryFlow::ToUEnum(const EEdgeRefineFlags & Flag)
```

AST · строки 144–144

```
144 Возвращает static_cast<EGeometryFlow_EdgeRefineFlags>(Flag)
```

<a id="sym-250087"></a>

## UE::GeometryFlow::FromUEnum

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshSimplifyNode.h, строка 146 · function

```
EMeshSimplifyType UE::GeometryFlow::FromUEnum(const EGeometryFlow_MeshSimplifyType & SimplifyType)
```

AST · строки 146–146

```
146 Возвращает static_cast<EMeshSimplifyType>(SimplifyType)
```

<a id="sym-250088"></a>

## UE::GeometryFlow::ToUEnum

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshSimplifyNode.h, строка 147 · function

```
EGeometryFlow_MeshSimplifyType UE::GeometryFlow::ToUEnum(const EMeshSimplifyType & SimplifyType)
```

AST · строки 147–147

```
147 Возвращает static_cast<EGeometryFlow_MeshSimplifyType>(SimplifyType)
```

<a id="sym-250089"></a>

## UE::GeometryFlow::FromUEnum

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshSimplifyNode.h, строка 149 · function

```
EMeshSimplifyTargetType UE::GeometryFlow::FromUEnum(const EGeomtryFlow_MeshSimplifyTargetType & TargetType)
```

AST · строки 149–149

```
149 Возвращает static_cast<EMeshSimplifyTargetType>(TargetType)
```

<a id="sym-250090"></a>

## UE::GeometryFlow::ToUEnum

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshSimplifyNode.h, строка 150 · function

```
EGeomtryFlow_MeshSimplifyTargetType UE::GeometryFlow::ToUEnum(const EMeshSimplifyTargetType & TargetType)
```

AST · строки 150–150

```
150 Возвращает static_cast<EGeomtryFlow_MeshSimplifyTargetType>(TargetType)
```

<a id="sym-250091"></a>

## UE::GeometryFlow::FSimplifyMeshNode::FSimplifyMeshNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshSimplifyNode.h, строка 157 · function

```
UE::GeometryFlow::FSimplifyMeshNode::FSimplifyMeshNode()
```

AST · строки 157–161

```
157 Инициализирует — : TProcessMeshWithSettingsBaseNode<FMeshSimplifySettings>()
160 Вызывает ConfigureInputFlags(InParamMesh(), FNodeInputFlags::Transformable())
```

<a id="sym-250092"></a>

## UE::GeometryFlow::FSimplifyMeshNode::ProcessMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshSimplifyNode.h, строка 163 · function

```
void UE::GeometryFlow::FSimplifyMeshNode::ProcessMesh(const FNamedDataMap & DatasIn,const FMeshSimplifySettings & Settings,const FDynamicMesh3 & MeshIn,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 163–172

```
170 Вызывает MeshOut.Copy(MeshIn, true, true, true, !Settings.bDiscardAttributes)
171 Вызывает ApplySimplify(Settings, MeshOut, EvaluationInfo)
```

<a id="sym-250093"></a>

## UE::GeometryFlow::FSimplifyMeshNode::ProcessMeshInPlace

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshSimplifyNode.h, строка 174 · function

```
void UE::GeometryFlow::FSimplifyMeshNode::ProcessMeshInPlace(const FNamedDataMap & DatasIn,const FMeshSimplifySettings & Settings,FDynamicMesh3 & MeshInOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

Передаёт управление ApplySimplify с аргументами Settings, MeshInOut, EvaluationInfo. Сам вызов записан как отдельная инструкция.

AST · строки 174–181

```
180 Вызывает ApplySimplify(Settings, MeshInOut, EvaluationInfo)
```

<a id="sym-250094"></a>

## UE::GeometryFlow::FSimplifyMeshNode::DoSimplifyOfType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshSimplifyNode.h, строка 185 · function

```
void UE::GeometryFlow::FSimplifyMeshNode::DoSimplifyOfType(const FMeshSimplifySettings & Settings,FDynamicMesh3 * TargetMesh,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 185–247

```
187 Объявляет — SimplifierType Simplifier(TargetMesh);
189 Если (EvaluationInfo && EvaluationInfo->Progress)
191   Записывает в Simplifier.Progress значение EvaluationInfo->Progress
194 Записывает в Simplifier.ProjectionMode значение SimplifierType::ETargetProjectionMode::NoProjection
195 Записывает в Simplifier.DEBUG_CHECK_LEVEL значение 0
197 Записывает в Simplifier.bAllowSeamCollapse значение Settings.bAllowSeamCollapse
198 Если (Simplifier.bAllowSeamCollapse)
200   Вызывает Simplifier.SetEdgeFlipTolerance(1.e-5)
203   Если (TargetMesh->Attributes())
205     Вызывает TargetMesh->Attributes()->SplitAllBowties()
209 Объявляет — FMeshConstraints Constraints;
210 Вызывает FMeshConstraintsUtil::ConstrainAllBoundariesAndSeams(Constraints, *TargetMesh, FromUEnum(Settings.MeshBoundaryConstraints), FromUEnum(Settings.GroupBorderConstraints), FromUEnum(Settings.MaterialBorderConstraints), Settings.bAllowSeamSplits, !Settings.bPreserveSharpEdges, Settings.bAllowSeamCollapse)
215 Вызывает Simplifier.SetExternalConstraints(MoveTemp(Constraints))
217 Если (Settings.TargetType == EGeomtryFlow_MeshSimplifyTargetType::TrianglePercentage)
219   Объявляет — int32 UseTarget = FMath::Max(4, (int)(Settings.TargetFraction * (double)TargetMesh->TriangleCount()));
220   Вызывает Simplifier.SimplifyToTriangleCount(UseTarget)
222 Иначе
222   Если (Settings.TargetType == EGeomtryFlow_MeshSimplifyTargetType::TriangleCount)
224     Вызывает Simplifier.SimplifyToTriangleCount( FMath::Max(1,Settings.TargetCount) )
226   Иначе
226     Если (Settings.TargetType == EGeomtryFlow_MeshSimplifyTargetType::VertexCount)
228       Вызывает Simplifier.SimplifyToVertexCount( FMath::Max(3, Settings.TargetCount) )
230     Иначе
230       Если (Settings.TargetType == EGeomtryFlow_MeshSimplifyTargetType::GeometricDeviation)
233         Объявляет — FDynamicMesh3 MeshCopy;
234         Вызывает MeshCopy.Copy(*TargetMesh, false, false, false, false)
235         Объявляет — FDynamicMeshAABBTree3 MeshCopySpatial(&MeshCopy, true);
236         Объявляет — FMeshProjectionTarget ProjTarget(&MeshCopy, &MeshCopySpatial);
237         Вызывает Simplifier.SetProjectionTarget(&ProjTarget)
239         Записывает в Simplifier.GeometricErrorConstraint значение SimplifierType::EGeometricErrorCriteria::PredictedPointToProjectionTarget
240         Записывает в Simplifier.GeometricErrorTolerance значение Settings.GeometricTolerance
241         Вызывает Simplifier.SimplifyToVertexCount(3)
243       Иначе
245         Вызывает check(false)
```

<a id="sym-250095"></a>

## UE::GeometryFlow::FSimplifyMeshNode::ApplySimplify

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshSimplifyNode.h, строка 250 · function

```
void UE::GeometryFlow::FSimplifyMeshNode::ApplySimplify(const FMeshSimplifySettings & Settings,FDynamicMesh3 & MeshInOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 250–273

```
252 Если (Settings.bDiscardAttributes)
254   Вызывает MeshInOut.DiscardAttributes()
257 Если (Settings.SimplifyType == EGeometryFlow_MeshSimplifyType::Standard)
259   Вызывает DoSimplifyOfType<FQEMSimplification>(Settings, &MeshInOut, EvaluationInfo)
261 Иначе
261   Если (Settings.SimplifyType == EGeometryFlow_MeshSimplifyType::VolumePreserving)
263     Вызывает DoSimplifyOfType<FVolPresMeshSimplification>(Settings, &MeshInOut, EvaluationInfo)
265   Иначе
265     Если (Settings.SimplifyType == EGeometryFlow_MeshSimplifyType::AttributeAware)
267       Вызывает DoSimplifyOfType<FAttrMeshSimplification>(Settings, &MeshInOut, EvaluationInfo)
269     Иначе
271       Вызывает check(false)
```

<a id="sym-250096"></a>

## FMeshSolidifySettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshSolidifyNode.h, строка 19 · prototype

```
GENERATED_USTRUCT_BODY () FMeshSolidifySettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EMeshProcessingDataTypes::SolidifySettings)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-250097"></a>

## UE::GeometryFlow::FSolidifyMeshNode::ProcessMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshSolidifyNode.h, строка 57 · function

```
void UE::GeometryFlow::FSolidifyMeshNode::ProcessMesh(const FNamedDataMap & DatasIn,const FMeshSolidifySettings & SettingsIn,const FDynamicMesh3 & MeshIn,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

Передаёт управление ApplySolidify с аргументами MeshIn, SettingsIn, MeshOut. Сам вызов записан как отдельная инструкция.

AST · строки 57–65

```
64 Вызывает ApplySolidify(MeshIn, SettingsIn, MeshOut)
```

<a id="sym-250098"></a>

## UE::GeometryFlow::FSolidifyMeshNode::ApplySolidify

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshSolidifyNode.h, строка 67 · function

```
void UE::GeometryFlow::FSolidifyMeshNode::ApplySolidify(const FDynamicMesh3 & MeshIn,const FMeshSolidifySettings & Settings,FDynamicMesh3 & MeshOut)
```

AST · строки 67–83

```
69 Объявляет — FAxisAlignedBox3d Bounds = MeshIn.GetBounds();
71 Объявляет — FDynamicMeshAABBTree3 MeshBVTree(&MeshIn);
72 Объявляет — TFastWindingTree<FDynamicMesh3> FastWinding(&MeshBVTree);
74 Объявляет — TImplicitSolidify<FDynamicMesh3> SolidifyCalc(&MeshIn, &MeshBVTree, &FastWinding);
76 Вызывает SolidifyCalc.SetCellSizeAndExtendBounds(Bounds, Settings.ExtendBounds, Settings.VoxelResolution)
77 Записывает в SolidifyCalc.WindingThreshold значение Settings.WindingThreshold
78 Записывает в SolidifyCalc.SurfaceSearchSteps значение Settings.SurfaceConvergeSteps
79 Записывает в SolidifyCalc.bSolidAtBoundaries значение true
80 Записывает в SolidifyCalc.ExtendBounds значение Settings.ExtendBounds
82 Вызывает MeshOut.Copy(&SolidifyCalc.Generate())
```

<a id="sym-250099"></a>

## FMeshTangentsSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshTangentsNodes.h, строка 29 · prototype

```
GENERATED_USTRUCT_BODY () FMeshTangentsSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EMeshProcessingDataTypes::TangentsSettings)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-250100"></a>

## UE::GeometryFlow::FromUEnum

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshTangentsNodes.h, строка 51 · function

```
EComputeTangentsType UE::GeometryFlow::FromUEnum(const EGeometryFlow_ComputeTangentsType & type)
```

AST · строки 51–51

```
51 Возвращает static_cast<EComputeTangentsType>(type)
```

<a id="sym-250101"></a>

## UE::GeometryFlow::ToUEnum

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshTangentsNodes.h, строка 52 · function

```
EGeometryFlow_ComputeTangentsType UE::GeometryFlow::ToUEnum(const EComputeTangentsType & type)
```

AST · строки 52–52

```
52 Возвращает static_cast<EGeometryFlow_ComputeTangentsType>(type)
```

<a id="sym-250102"></a>

## UE::GeometryFlow::FComputeMeshTangentsNode::FComputeMeshTangentsNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshTangentsNodes.h, строка 73 · function

```
UE::GeometryFlow::FComputeMeshTangentsNode::FComputeMeshTangentsNode()
```

AST · строки 73–75

```
73 Инициализирует — : TTransformerWithSettingsNode()
74 Пустое тело функции.
```

<a id="sym-250103"></a>

## UE::GeometryFlow::FComputeMeshTangentsNode::ComputeOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshTangentsNodes.h, строка 77 · function

```
void UE::GeometryFlow::FComputeMeshTangentsNode::ComputeOutput(const FNamedDataMap & DatasIn,const FMeshTangentsSettings & Settings,const FDynamicMesh3 & MeshIn,FMeshTangentsd & TangentsOut)
```

AST · строки 77–104

```
83 Если (ensure(MeshIn.HasAttributes()) == false)
83   Завершает вызов без значения
86 Объявляет — int UseUVLayer = Settings.UVLayer;
87 Объявляет — bool bValidUVLayer = (UseUVLayer >= 0 && UseUVLayer < MeshIn.Attributes()->NumUVLayers());
88 Если (ensure(bValidUVLayer) == false)
90   Записывает в UseUVLayer значение FMath::Clamp(UseUVLayer, 0, MeshIn.Attributes()->NumUVLayers() - 1)
93 Объявляет — FComputeTangentsOptions Options;
94 Записывает в Options.bAveraged значение (Settings.TangentsType == ToUEnum( EComputeTangentsType::FastMikkT) )
96 Вызывает TangentsOut.SetMesh(&MeshIn)
97 Вызывает TangentsOut.ComputeTriVertexTangents( MeshIn.Attributes()->PrimaryNormals(), MeshIn.Attributes()->GetUVLayer(UseUVLayer), Options)
103 Вызывает TangentsOut.SetMesh(nullptr)
```

<a id="sym-250104"></a>

## FMeshThickenSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshThickenNode.h, строка 16 · prototype

```
GENERATED_USTRUCT_BODY () FMeshThickenSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EMeshProcessingDataTypes::ThickenSettings)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-250105"></a>

## UE::GeometryFlow::FMeshThickenNode::InParamWeightMap

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshThickenNode.h, строка 38 · function

```
const FString UE::GeometryFlow::FMeshThickenNode::InParamWeightMap()
```

Возвращает результат TEXT с аргументами "WeightMap". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает TEXT("WeightMap")
```

<a id="sym-250106"></a>

## UE::GeometryFlow::FMeshThickenNode::FMeshThickenNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshThickenNode.h, строка 40 · function

```
UE::GeometryFlow::FMeshThickenNode::FMeshThickenNode()
```

AST · строки 40–43

```
42 Вызывает AddInput(InParamWeightMap(), MakeUnique<FWeightMapInput>())
```

<a id="sym-250107"></a>

## UE::GeometryFlow::FMeshThickenNode::CheckAdditionalInputs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshThickenNode.h, строка 45 · function

```
void UE::GeometryFlow::FMeshThickenNode::CheckAdditionalInputs(const FNamedDataMap & DatasIn,bool & bRecomputeRequired,bool & bAllInputsValid)
```

AST · строки 45–50

```
49 Вызывает FindAndUpdateInputForEvaluate(InParamWeightMap(), DatasIn, bRecomputeRequired, bAllInputsValid)
```

<a id="sym-250108"></a>

## UE::GeometryFlow::FMeshThickenNode::ProcessMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshThickenNode.h, строка 52 · prototype

```
UE_API void UE::GeometryFlow::FMeshThickenNode::ProcessMesh(const FNamedDataMap & DatasIn,const FMeshThickenSettings & SettingsIn,const FDynamicMesh3 & MeshIn,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

[Разбор связанной реализации](symbols-0250.md#sym-249941)

<a id="sym-250109"></a>

## UE::GeometryFlow::FMeshThickenNode::ProcessMeshInPlace

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshThickenNode.h, строка 59 · prototype

```
UE_API void UE::GeometryFlow::FMeshThickenNode::ProcessMeshInPlace(const FNamedDataMap & DatasIn,const FMeshThickenSettings & Settings,FDynamicMesh3 & MeshInOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

[Разбор связанной реализации](symbols-0250.md#sym-249942)

<a id="sym-250110"></a>

## UE::GeometryFlow::FMeshThickenNode::ApplyThicken

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshThickenNode.h, строка 67 · prototype

```
UE_API void UE::GeometryFlow::FMeshThickenNode::ApplyThicken(FDynamicMesh3 & MeshInOut,const FMeshThickenSettings & Settings,const TArray<float> & VertexWeights)
```

[Разбор связанной реализации](symbols-0250.md#sym-249943)

<a id="sym-250111"></a>

## FVoxMorphologyOpSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshVoxMorphologyNode.h, строка 18 · prototype

```
GENERATED_USTRUCT_BODY () FVoxMorphologyOpSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EMeshProcessingDataTypes::VoxMorphologyOpSettings)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-250112"></a>

## UE::GeometryFlow::TSerializationMethod::Serialize

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshVoxMorphologyNode.h, строка 35 · function

```
void UE::GeometryFlow::TSerializationMethod::Serialize(FArchive & Ar,FVoxMorphologyOpSettings & Data)
```

Передаёт управление UStructSerializer с аргументами Ar, Data. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает UStructSerializer(Ar, Data)
```

<a id="sym-250113"></a>

## UE::GeometryFlow::GEOMETRYFLOW_DECLARE_MORPHOLOGY_SETTINGS_TYPES

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshVoxMorphologyNode.h, строка 48 · prototype

```
UE::GeometryFlow::GEOMETRYFLOW_DECLARE_MORPHOLOGY_SETTINGS_TYPES(FVoxOffsetSettings,VoxOffset)
```

[Одноимённые определения макроса](macros.md#macro-580)

<a id="sym-250114"></a>

## UE::GeometryFlow::GEOMETRYFLOW_DECLARE_MORPHOLOGY_SETTINGS_TYPES

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshVoxMorphologyNode.h, строка 49 · prototype

```
UE::GeometryFlow::GEOMETRYFLOW_DECLARE_MORPHOLOGY_SETTINGS_TYPES(FVoxClosureSettings,VoxClosure)
```

[Одноимённые определения макроса](macros.md#macro-580)

<a id="sym-250115"></a>

## UE::GeometryFlow::GEOMETRYFLOW_DECLARE_MORPHOLOGY_SETTINGS_TYPES

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshVoxMorphologyNode.h, строка 50 · prototype

```
UE::GeometryFlow::GEOMETRYFLOW_DECLARE_MORPHOLOGY_SETTINGS_TYPES(FVoxOpeningSettings,VoxOpening)
```

[Одноимённые определения макроса](macros.md#macro-580)

<a id="sym-250116"></a>

## UE::GeometryFlow::TVoxMorphologyMeshNode::ProcessMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshVoxMorphologyNode.h, строка 61 · function

```
void UE::GeometryFlow::TVoxMorphologyMeshNode::ProcessMesh(const FNamedDataMap & DatasIn,const FVoxMorphologyOpSettings & SettingsIn,const FDynamicMesh3 & MeshIn,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

Передаёт управление ApplyMorphology с аргументами MeshIn, SettingsIn, MeshOut. Сам вызов записан как отдельная инструкция.

AST · строки 61–69

```
68 Вызывает ApplyMorphology(MeshIn, SettingsIn, MeshOut)
```

<a id="sym-250117"></a>

## UE::GeometryFlow::TVoxMorphologyMeshNode::ApplyMorphology

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/MeshVoxMorphologyNode.h, строка 71 · function

```
void UE::GeometryFlow::TVoxMorphologyMeshNode::ApplyMorphology(const FDynamicMesh3 & MeshIn,const FVoxMorphologyOpSettings & Settings,FDynamicMesh3 & MeshOut)
```

AST · строки 71–96

```
73 Если (Settings.Distance == 0.0f)
75   Записывает в MeshOut значение MeshIn
76   Завершает вызов без значения
79 Объявляет — FAxisAlignedBox3d Bounds = MeshIn.GetBounds();
80 Объявляет — FDynamicMeshAABBTree3 MeshBVTree(&MeshIn);
82 Объявляет — TImplicitMorphology<FDynamicMesh3> ImplicitMorphology;
83 Если (MorphologyOp == TImplicitMorphology<FDynamicMesh3>::EMorphologyOp::Dilate && Settings.Distance < 0)
85   Записывает в ImplicitMorphology.MorphologyOp значение TImplicitMorphology<FDynamicMesh3>::EMorphologyOp::Contract
87 Иначе
89   Записывает в ImplicitMorphology.MorphologyOp значение MorphologyOp
91 Записывает в ImplicitMorphology.Source значение &MeshIn
92 Записывает в ImplicitMorphology.SourceSpatial значение &MeshBVTree
93 Вызывает ImplicitMorphology.SetCellSizesAndDistance(Bounds, Settings.Distance, Settings.VoxelResolution, Settings.VoxelResolution)
95 Вызывает MeshOut.Copy(&ImplicitMorphology.Generate())
```

<a id="sym-250118"></a>

## UE::GeometryFlow::FTransferMeshMaterialIDsNode::InParamMaterialSourceMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/TransferMeshMaterialIDsNode.h, строка 22 · function

```
const FString UE::GeometryFlow::FTransferMeshMaterialIDsNode::InParamMaterialSourceMesh()
```

Возвращает результат TEXT с аргументами "MaterialSourceMesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("MaterialSourceMesh")
```

<a id="sym-250119"></a>

## UE::GeometryFlow::FTransferMeshMaterialIDsNode::FTransferMeshMaterialIDsNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/TransferMeshMaterialIDsNode.h, строка 25 · function

```
UE::GeometryFlow::FTransferMeshMaterialIDsNode::FTransferMeshMaterialIDsNode()
```

AST · строки 25–31

```
27 Вызывает AddInput(InParamMaterialSourceMesh(), MakeUnique<FDynamicMeshInput>())
30 Вызывает ConfigureInputFlags(InParamMesh(), FNodeInputFlags::Transformable())
```

<a id="sym-250120"></a>

## UE::GeometryFlow::FTransferMeshMaterialIDsNode::CheckAdditionalInputs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/TransferMeshMaterialIDsNode.h, строка 33 · function

```
void UE::GeometryFlow::FTransferMeshMaterialIDsNode::CheckAdditionalInputs(const FNamedDataMap & DatasIn,bool & bRecomputeRequired,bool & bAllInputsValid)
```

AST · строки 33–36

```
35 Вызывает FindAndUpdateInputForEvaluate(InParamMaterialSourceMesh(), DatasIn, bRecomputeRequired, bAllInputsValid)
```

<a id="sym-250121"></a>

## UE::GeometryFlow::FTransferMeshMaterialIDsNode::ProcessMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/TransferMeshMaterialIDsNode.h, строка 39 · function

```
void UE::GeometryFlow::FTransferMeshMaterialIDsNode::ProcessMesh(const FNamedDataMap & DatasIn,const FDynamicMesh3 & MeshIn,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 39–47

```
45 Записывает в MeshOut значение MeshIn
46 Вызывает TransferMaterialIDs(DatasIn, &MeshOut)
```

<a id="sym-250122"></a>

## UE::GeometryFlow::FTransferMeshMaterialIDsNode::ProcessMeshInPlace

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/TransferMeshMaterialIDsNode.h, строка 49 · function

```
void UE::GeometryFlow::FTransferMeshMaterialIDsNode::ProcessMeshInPlace(const FNamedDataMap & DatasIn,FDynamicMesh3 & MeshInOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

Передаёт управление TransferMaterialIDs с аргументами DatasIn, &MeshInOut. Сам вызов записан как отдельная инструкция.

AST · строки 49–55

```
54 Вызывает TransferMaterialIDs(DatasIn, &MeshInOut)
```

<a id="sym-250123"></a>

## UE::GeometryFlow::FTransferMeshMaterialIDsNode::TransferMaterialIDs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshProcessingNodes/TransferMeshMaterialIDsNode.h, строка 58 · function

```
void UE::GeometryFlow::FTransferMeshMaterialIDsNode::TransferMaterialIDs(const FNamedDataMap & DatasIn,FDynamicMesh3 * TargetMesh)
```

AST · строки 58–75

```
60 Объявляет — TSafeSharedPtr<IData> MaterialSourceMeshArg = DatasIn.FindData(InParamMaterialSourceMesh());
61 Объявляет — const FDynamicMesh3& MaterialSourceMesh = MaterialSourceMeshArg->GetDataConstRef<FDynamicMesh3>((int)EMeshProcessingDataTypes::DynamicMesh);
63 Если (TargetMesh->HasAttributes() == false)
65   Вызывает TargetMesh->EnableAttributes()
67 Если (TargetMesh->Attributes()->HasMaterialID() == false)
69   Вызывает TargetMesh->Attributes()->EnableMaterialID()
72 Объявляет — FMeshAttributeTransfer Transfer(&MaterialSourceMesh, TargetMesh);
73 Записывает в Transfer.TransferType значение EMeshAttributeTransferType::MaterialID
74 Вызывает Transfer.Apply()
```

<a id="sym-250124"></a>

## FGenerateConvexHullSettings::GENERATED_USTRUCT_BODY

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/PhysicsNodes/GenerateSimpleCollisionNode.h, строка 51 · prototype

```
FGenerateConvexHullSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-250125"></a>

## FGenerateSweptHullSettings::GENERATED_USTRUCT_BODY

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/PhysicsNodes/GenerateSimpleCollisionNode.h, строка 69 · prototype

```
FGenerateSweptHullSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-250126"></a>

## FGenerateSimpleCollisionSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/PhysicsNodes/GenerateSimpleCollisionNode.h, строка 85 · prototype

```
GENERATED_USTRUCT_BODY () FGenerateSimpleCollisionSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EMeshProcessingDataTypes::GenerateSimpleCollisionSettings)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-250127"></a>

## UE::GeometryFlow::FGenerateSimpleCollisionNode::InParamMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/PhysicsNodes/GenerateSimpleCollisionNode.h, строка 117 · function

```
const FString UE::GeometryFlow::FGenerateSimpleCollisionNode::InParamMesh()
```

Возвращает результат TEXT с аргументами "Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает TEXT("Mesh")
```

<a id="sym-250128"></a>

## UE::GeometryFlow::FGenerateSimpleCollisionNode::InParamIndexSets

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/PhysicsNodes/GenerateSimpleCollisionNode.h, строка 118 · function

```
const FString UE::GeometryFlow::FGenerateSimpleCollisionNode::InParamIndexSets()
```

Возвращает результат TEXT с аргументами "TriangleSets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает TEXT("TriangleSets")
```

<a id="sym-250129"></a>

## UE::GeometryFlow::FGenerateSimpleCollisionNode::InParamSettings

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/PhysicsNodes/GenerateSimpleCollisionNode.h, строка 119 · function

```
const FString UE::GeometryFlow::FGenerateSimpleCollisionNode::InParamSettings()
```

Возвращает результат TEXT с аргументами "Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает TEXT("Settings")
```

<a id="sym-250130"></a>

## UE::GeometryFlow::FGenerateSimpleCollisionNode::OutParamGeometry

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/PhysicsNodes/GenerateSimpleCollisionNode.h, строка 120 · function

```
const FString UE::GeometryFlow::FGenerateSimpleCollisionNode::OutParamGeometry()
```

Возвращает результат TEXT с аргументами "Geometry". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает TEXT("Geometry")
```

<a id="sym-250131"></a>

## UE::GeometryFlow::FGenerateSimpleCollisionNode::FGenerateSimpleCollisionNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/PhysicsNodes/GenerateSimpleCollisionNode.h, строка 124 · function

```
UE::GeometryFlow::FGenerateSimpleCollisionNode::FGenerateSimpleCollisionNode()
```

AST · строки 124–131

```
126 Вызывает AddInput(InParamMesh(), MakeUnique<FDynamicMeshInput>())
127 Вызывает AddInput(InParamIndexSets(), MakeBasicInput<FIndexSets>())
128 Вызывает AddInput(InParamSettings(), MakeBasicInput<FGenerateSimpleCollisionSettings>())
130 Вызывает AddOutput(OutParamGeometry(), MakeBasicOutput<FCollisionGeometry>())
```

<a id="sym-250132"></a>

## UE::GeometryFlow::FGenerateSimpleCollisionNode::Evaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/PhysicsNodes/GenerateSimpleCollisionNode.h, строка 133 · prototype

```
UE_API void UE::GeometryFlow::FGenerateSimpleCollisionNode::Evaluate(const FNamedDataMap & DatasIn,FNamedDataMap & DatasOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

[Разбор связанной реализации](symbols-0250.md#sym-249950)

<a id="sym-250133"></a>

## UE::GeometryFlow::FGenerateSimpleCollisionNode::EvaluateInternal

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/PhysicsNodes/GenerateSimpleCollisionNode.h, строка 140 · prototype

```
UE_API EGeometryFlowResult UE::GeometryFlow::FGenerateSimpleCollisionNode::EvaluateInternal(const FDynamicMesh3 & Mesh,const FIndexSets & IndexData,const FGenerateSimpleCollisionSettings & Settings,TUniquePtr<FEvaluationInfo> & EvaluationInfo,FCollisionGeometry & OutCollisionGeometry)
```

[Разбор связанной реализации](symbols-0250.md#sym-249949)

<a id="sym-250134"></a>

## FGeometryFlowMeshProcessingEditorModule::StartupModule

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessingEditor/Private/GeometryFlowMeshProcessingEditorModule.cpp, строка 9 · function

```
void FGeometryFlowMeshProcessingEditorModule::StartupModule()
```

Передаёт управление UE::GeometryFlow::FMeshProcessingEditorNodeRegistration::RegisterNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9–15

```
14 Вызывает UE::GeometryFlow::FMeshProcessingEditorNodeRegistration::RegisterNodes()
```

<a id="sym-250135"></a>

## FGeometryFlowMeshProcessingEditorModule::ShutdownModule

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessingEditor/Private/GeometryFlowMeshProcessingEditorModule.cpp, строка 17 · function

```
void FGeometryFlowMeshProcessingEditorModule::ShutdownModule()
```

AST · строки 17–21

```
18 Пустое тело функции.
```

<a id="sym-250136"></a>

## UE::GeometryFlow::FMeshProcessingEditorNodeRegistration::RegisterNodes

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessingEditor/Private/MeshProcessingEditorNodeRegistration.cpp, строка 9 · function

```
void UE::GeometryFlow::FMeshProcessingEditorNodeRegistration::RegisterNodes()
```

Границы Ctags с фрагментами · строки 9–13

```
11 Объявляет — FString CategoryName("UVs");
12 Вызывает GEOMETRYFLOW_REGISTER_NODE_AND_SETTINGS_NODE(MeshAutoGenerateUVs)
```

<a id="sym-250137"></a>

## FMeshAutoGenerateUVsNode::GenerateUVs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessingEditor/Private/MeshProcessingNodes/MeshAutoGenerateUVsNode.cpp, строка 13 · function

```
void FMeshAutoGenerateUVsNode::GenerateUVs(const FDynamicMesh3 & MeshIn,const FMeshAutoGenerateUVsSettings & Settings,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 13–59

```
19 Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> InputMesh = MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(MeshIn);
21 Объявляет — FParameterizeMeshOp ParameterizeMeshOp;
22 Записывает в ParameterizeMeshOp.InputMesh значение InputMesh
23 Записывает в ParameterizeMeshOp.Stretch значение Settings.UVAtlasStretch
24 Записывает в ParameterizeMeshOp.NumCharts значение Settings.UVAtlasNumCharts
25 Записывает в ParameterizeMeshOp.XAtlasMaxIterations значение Settings.XAtlasMaxIterations
27 Записывает в ParameterizeMeshOp.InitialPatchCount значение Settings.NumInitialPatches
28 Записывает в ParameterizeMeshOp.PatchCurvatureAlignmentWeight значение Settings.CurvatureAlignment
29 Записывает в ParameterizeMeshOp.PatchMergingMetricThresh значение Settings.MergingThreshold
30 Записывает в ParameterizeMeshOp.PatchMergingAngleThresh значение Settings.MaxAngleDeviationDeg
31 Записывает в ParameterizeMeshOp.ExpMapNormalSmoothingSteps значение Settings.SmoothingSteps
32 Записывает в ParameterizeMeshOp.ExpMapNormalSmoothingAlpha значение Settings.SmoothingAlpha
34 Записывает в ParameterizeMeshOp.bEnablePacking значение Settings.bAutoPack
35 Записывает в ParameterizeMeshOp.Width значение ParameterizeMeshOp.Height = Settings.PackingTargetWidth
37 Если (FromUEnum(Settings.Method) == EAutoUVMethod::UVAtlas)
39   Записывает в ParameterizeMeshOp.Method значение UE::Geometry::EParamOpBackend::UVAtlas
41 Иначе
41   Если (FromUEnum(Settings.Method) == EAutoUVMethod::XAtlas)
43     Записывает в ParameterizeMeshOp.Method значение UE::Geometry::EParamOpBackend::XAtlas
45   Иначе
47     Записывает в ParameterizeMeshOp.Method значение UE::Geometry::EParamOpBackend::PatchBuilder
50 Вызывает ParameterizeMeshOp.CalculateResult(EvaluationInfo->Progress)
52 Если (EvaluationInfo && EvaluationInfo->Progress && EvaluationInfo->Progress->Cancelled())
54   Завершает вызов без значения
57 Объявляет — TUniquePtr<FDynamicMesh3> ResultMesh = ParameterizeMeshOp.ExtractResult();
58 Записывает в MeshOut значение MoveTemp(*ResultMesh)
```

<a id="sym-250138"></a>

## FGeometryFlowMeshProcessingEditorModule::StartupModule

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessingEditor/Public/GeometryFlowMeshProcessingEditorModule.h, строка 12 · prototype

```
void FGeometryFlowMeshProcessingEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0251.md#sym-250134)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-250139"></a>

## FGeometryFlowMeshProcessingEditorModule::ShutdownModule

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessingEditor/Public/GeometryFlowMeshProcessingEditorModule.h, строка 13 · prototype

```
void FGeometryFlowMeshProcessingEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0251.md#sym-250135)

<a id="sym-250140"></a>

## UE::GeometryFlow::FMeshProcessingEditorNodeRegistration::RegisterNodes

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessingEditor/Public/MeshProcessingEditorNodeRegistration.h, строка 15 · prototype

```
void UE::GeometryFlow::FMeshProcessingEditorNodeRegistration::RegisterNodes()
```

[Разбор связанной реализации](symbols-0251.md#sym-250136)

Комментарий исходника

```
Registration is required for serialization.
```

<a id="sym-250141"></a>

## FMeshAutoGenerateUVsSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessingEditor/Public/MeshProcessingNodes/MeshAutoGenerateUVsNode.h, строка 29 · prototype

```
GENERATED_USTRUCT_BODY () FMeshAutoGenerateUVsSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EMeshProcessingDataTypesEditor::MeshAutoGenerateUVsSettings)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-250142"></a>

## UE::GeometryFlow::FromUEnum

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessingEditor/Public/MeshProcessingNodes/MeshAutoGenerateUVsNode.h, строка 86 · function

```
EAutoUVMethod UE::GeometryFlow::FromUEnum(const EGeometryFlow_AutoUVMethod & UVsUnwrapType)
```

AST · строки 86–89

```
88 Возвращает static_cast<EAutoUVMethod>(UVsUnwrapType)
```

<a id="sym-250143"></a>

## UE::GeometryFlow::ToUEnum

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessingEditor/Public/MeshProcessingNodes/MeshAutoGenerateUVsNode.h, строка 90 · function

```
EGeometryFlow_AutoUVMethod UE::GeometryFlow::ToUEnum(const EAutoUVMethod & UVsUnwrapType)
```

AST · строки 90–93

```
92 Возвращает static_cast<EGeometryFlow_AutoUVMethod>(UVsUnwrapType)
```

<a id="sym-250144"></a>

## UE::GeometryFlow::FMeshAutoGenerateUVsNode::FMeshAutoGenerateUVsNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessingEditor/Public/MeshProcessingNodes/MeshAutoGenerateUVsNode.h, строка 105 · function

```
UE::GeometryFlow::FMeshAutoGenerateUVsNode::FMeshAutoGenerateUVsNode()
```

AST · строки 105–107

```
105 Инициализирует — : TProcessMeshWithSettingsBaseNode<FMeshAutoGenerateUVsSettings>()
106 Пустое тело функции.
```

<a id="sym-250145"></a>

## UE::GeometryFlow::FMeshAutoGenerateUVsNode::ProcessMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessingEditor/Public/MeshProcessingNodes/MeshAutoGenerateUVsNode.h, строка 109 · function

```
void UE::GeometryFlow::FMeshAutoGenerateUVsNode::ProcessMesh(const FNamedDataMap & DatasIn,const FMeshAutoGenerateUVsSettings & Settings,const FDynamicMesh3 & MeshIn,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

Передаёт управление GenerateUVs с аргументами MeshIn, Settings, MeshOut, EvaluationInfo. Сам вызов записан как отдельная инструкция.

AST · строки 109–117

```
116 Вызывает GenerateUVs(MeshIn, Settings, MeshOut, EvaluationInfo)
```

<a id="sym-250146"></a>

## UE::GeometryFlow::FMeshAutoGenerateUVsNode::GenerateUVs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessingEditor/Public/MeshProcessingNodes/MeshAutoGenerateUVsNode.h, строка 119 · prototype

```
UE_API void UE::GeometryFlow::FMeshAutoGenerateUVsNode::GenerateUVs(const FDynamicMesh3 & MeshIn,const FMeshAutoGenerateUVsSettings & Settings,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

[Разбор связанной реализации](symbols-0251.md#sym-250137)

<a id="sym-250147"></a>

## UGizmoSettings::PostInitProperties

Plugins/Experimental/GizmoFramework/Source/GizmoSettings/Private/GizmoSettings.cpp, строка 8 · function

```
void UGizmoSettings::PostInitProperties()
```

AST · строки 8–38

```
10 Вызывает Super::PostInitProperties()
12 Объявляет — bool bConfigNeedsUpdate = false;
14 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
23 Объявляет — FGizmosParameters DefaultGizmosParameters;
24 Если (GizmoParameters_DEPRECATED.bAdditiveIndirectAxes != DefaultGizmosParameters.bAdditiveIndirectAxes || GizmoParameters_DEPRECATED.bEnableExplicit != DefaultGizmosParameters.bEnableExplicit || GizmoParameters_DEPRECATED.RotateMode != DefaultGizmosParameters.RotateMode)
28   Вызывает UEditorInteractiveGizmoManager::SetGizmosParameters(GizmoParameters_DEPRECATED)
30   Записывает в bConfigNeedsUpdate значение true
32 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-250148"></a>

## UGizmoSettings::PostInitProperties

Plugins/Experimental/GizmoFramework/Source/GizmoSettings/Public/GizmoSettings.h, строка 26 · prototype

```
void UGizmoSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0251.md#sym-250147)

<a id="sym-250149"></a>

## UGizmoSettings::SupportsAutoRegistration

Plugins/Experimental/GizmoFramework/Source/GizmoSettings/Public/GizmoSettings.h, строка 29 · function

```
bool UGizmoSettings::SupportsAutoRegistration() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-250150"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataBool

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Private/GlobalConfigurationDataBlueprintLibrary.cpp, строка 8 · function

```
bool UGlobalConfigurationDataBlueprintLibrary::GetConfigDataBool(const FString & EntryName,bool & bValueOut)
```

Возвращает результат UE::GlobalConfigurationData::TryGetData с аргументами EntryName, bValueOut. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает UE::GlobalConfigurationData::TryGetData(EntryName, bValueOut)
```

<a id="sym-250151"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataInt

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Private/GlobalConfigurationDataBlueprintLibrary.cpp, строка 13 · function

```
bool UGlobalConfigurationDataBlueprintLibrary::GetConfigDataInt(const FString & EntryName,int32 & ValueOut)
```

Возвращает результат UE::GlobalConfigurationData::TryGetData с аргументами EntryName, ValueOut. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает UE::GlobalConfigurationData::TryGetData(EntryName, ValueOut)
```

<a id="sym-250152"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataFloat

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Private/GlobalConfigurationDataBlueprintLibrary.cpp, строка 18 · function

```
bool UGlobalConfigurationDataBlueprintLibrary::GetConfigDataFloat(const FString & EntryName,float & ValueOut)
```

Возвращает результат UE::GlobalConfigurationData::TryGetData с аргументами EntryName, ValueOut. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает UE::GlobalConfigurationData::TryGetData(EntryName, ValueOut)
```

<a id="sym-250153"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataString

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Private/GlobalConfigurationDataBlueprintLibrary.cpp, строка 23 · function

```
bool UGlobalConfigurationDataBlueprintLibrary::GetConfigDataString(const FString & EntryName,FString & ValueOut)
```

Возвращает результат UE::GlobalConfigurationData::TryGetData с аргументами EntryName, ValueOut. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает UE::GlobalConfigurationData::TryGetData(EntryName, ValueOut)
```

<a id="sym-250154"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataText

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Private/GlobalConfigurationDataBlueprintLibrary.cpp, строка 28 · function

```
bool UGlobalConfigurationDataBlueprintLibrary::GetConfigDataText(const FString & EntryName,FText & ValueOut)
```

Возвращает результат UE::GlobalConfigurationData::TryGetData с аргументами EntryName, ValueOut. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает UE::GlobalConfigurationData::TryGetData(EntryName, ValueOut)
```

<a id="sym-250155"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataStruct

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Private/GlobalConfigurationDataBlueprintLibrary.cpp, строка 33 · function

```
bool UGlobalConfigurationDataBlueprintLibrary::GetConfigDataStruct(const FString & EntryName,UScriptStruct * StructType,FInstancedStruct & ValueOut)
```

AST · строки 33–41

```
35 Если (StructType)
37   Вызывает ValueOut.InitializeAs(StructType)
38   Возвращает UE::GlobalConfigurationData::TryGetDataOfType(EntryName, ValueOut.GetScriptStruct(), ValueOut.GetMutableMemory())
40 Возвращает false
```

<a id="sym-250156"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataObject

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Private/GlobalConfigurationDataBlueprintLibrary.cpp, строка 43 · function

```
bool UGlobalConfigurationDataBlueprintLibrary::GetConfigDataObject(const FString & EntryName,UObject * ValueInOut)
```

AST · строки 43–50

```
45 Если (ValueInOut)
47   Возвращает UE::GlobalConfigurationData::TryGetDataOfType(EntryName, ValueInOut->GetClass(), ValueInOut)
49 Возвращает false
```

<a id="sym-250157"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataBoolWithDefault

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Private/GlobalConfigurationDataBlueprintLibrary.cpp, строка 52 · function

```
bool UGlobalConfigurationDataBlueprintLibrary::GetConfigDataBoolWithDefault(const FString & EntryName,bool bDefaultValue)
```

Возвращает результат UE::GlobalConfigurationData::GetDataWithDefault с аргументами EntryName, bDefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает UE::GlobalConfigurationData::GetDataWithDefault(EntryName, bDefaultValue)
```

<a id="sym-250158"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataIntWithDefault

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Private/GlobalConfigurationDataBlueprintLibrary.cpp, строка 57 · function

```
int32 UGlobalConfigurationDataBlueprintLibrary::GetConfigDataIntWithDefault(const FString & EntryName,int32 DefaultValue)
```

Возвращает результат UE::GlobalConfigurationData::GetDataWithDefault с аргументами EntryName, DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает UE::GlobalConfigurationData::GetDataWithDefault(EntryName, DefaultValue)
```

<a id="sym-250159"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataFloatWithDefault

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Private/GlobalConfigurationDataBlueprintLibrary.cpp, строка 62 · function

```
float UGlobalConfigurationDataBlueprintLibrary::GetConfigDataFloatWithDefault(const FString & EntryName,float DefaultValue)
```

Возвращает результат UE::GlobalConfigurationData::GetDataWithDefault с аргументами EntryName, DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает UE::GlobalConfigurationData::GetDataWithDefault(EntryName, DefaultValue)
```

<a id="sym-250160"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataStringWithDefault

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Private/GlobalConfigurationDataBlueprintLibrary.cpp, строка 67 · function

```
FString UGlobalConfigurationDataBlueprintLibrary::GetConfigDataStringWithDefault(const FString & EntryName,FString DefaultValue)
```

Возвращает результат UE::GlobalConfigurationData::GetDataWithDefault с аргументами EntryName, DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает UE::GlobalConfigurationData::GetDataWithDefault(EntryName, DefaultValue)
```

<a id="sym-250161"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataTextWithDefault

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Private/GlobalConfigurationDataBlueprintLibrary.cpp, строка 72 · function

```
FText UGlobalConfigurationDataBlueprintLibrary::GetConfigDataTextWithDefault(const FString & EntryName,FText DefaultValue)
```

Возвращает результат UE::GlobalConfigurationData::GetDataWithDefault с аргументами EntryName, DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает UE::GlobalConfigurationData::GetDataWithDefault(EntryName, DefaultValue)
```

<a id="sym-250162"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Private/GlobalConfigurationDataModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,GlobalConfigurationData)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-250163"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataBool

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Public/GlobalConfigurationDataBlueprintLibrary.h, строка 17 · prototype

```
bool UGlobalConfigurationDataBlueprintLibrary::GetConfigDataBool(const FString & EntryName,bool & bValueOut)
```

[Разбор связанной реализации](symbols-0251.md#sym-250150)

<a id="sym-250164"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataInt

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Public/GlobalConfigurationDataBlueprintLibrary.h, строка 20 · prototype

```
bool UGlobalConfigurationDataBlueprintLibrary::GetConfigDataInt(const FString & EntryName,int32 & ValueOut)
```

[Разбор связанной реализации](symbols-0251.md#sym-250151)

<a id="sym-250165"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataFloat

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Public/GlobalConfigurationDataBlueprintLibrary.h, строка 23 · prototype

```
bool UGlobalConfigurationDataBlueprintLibrary::GetConfigDataFloat(const FString & EntryName,float & ValueOut)
```

[Разбор связанной реализации](symbols-0251.md#sym-250152)

<a id="sym-250166"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataString

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Public/GlobalConfigurationDataBlueprintLibrary.h, строка 26 · prototype

```
bool UGlobalConfigurationDataBlueprintLibrary::GetConfigDataString(const FString & EntryName,FString & ValueOut)
```

[Разбор связанной реализации](symbols-0251.md#sym-250153)

<a id="sym-250167"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataText

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Public/GlobalConfigurationDataBlueprintLibrary.h, строка 29 · prototype

```
bool UGlobalConfigurationDataBlueprintLibrary::GetConfigDataText(const FString & EntryName,FText & ValueOut)
```

[Разбор связанной реализации](symbols-0251.md#sym-250154)

<a id="sym-250168"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataStruct

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Public/GlobalConfigurationDataBlueprintLibrary.h, строка 32 · prototype

```
bool UGlobalConfigurationDataBlueprintLibrary::GetConfigDataStruct(const FString & EntryName,UScriptStruct * StructType,FInstancedStruct & ValueOut)
```

[Разбор связанной реализации](symbols-0251.md#sym-250155)

<a id="sym-250169"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataObject

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Public/GlobalConfigurationDataBlueprintLibrary.h, строка 35 · prototype

```
bool UGlobalConfigurationDataBlueprintLibrary::GetConfigDataObject(const FString & EntryName,UObject * ValueInOut)
```

[Разбор связанной реализации](symbols-0251.md#sym-250156)

<a id="sym-250170"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataBoolWithDefault

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Public/GlobalConfigurationDataBlueprintLibrary.h, строка 38 · prototype

```
bool UGlobalConfigurationDataBlueprintLibrary::GetConfigDataBoolWithDefault(const FString & EntryName,bool bDefaultValue)
```

[Разбор связанной реализации](symbols-0251.md#sym-250157)

<a id="sym-250171"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataIntWithDefault

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Public/GlobalConfigurationDataBlueprintLibrary.h, строка 41 · prototype

```
int32 UGlobalConfigurationDataBlueprintLibrary::GetConfigDataIntWithDefault(const FString & EntryName,int32 DefaultValue)
```

[Разбор связанной реализации](symbols-0251.md#sym-250158)

<a id="sym-250172"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataFloatWithDefault

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Public/GlobalConfigurationDataBlueprintLibrary.h, строка 44 · prototype

```
float UGlobalConfigurationDataBlueprintLibrary::GetConfigDataFloatWithDefault(const FString & EntryName,float DefaultValue)
```

[Разбор связанной реализации](symbols-0251.md#sym-250159)

<a id="sym-250173"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataStringWithDefault

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Public/GlobalConfigurationDataBlueprintLibrary.h, строка 47 · prototype

```
FString UGlobalConfigurationDataBlueprintLibrary::GetConfigDataStringWithDefault(const FString & EntryName,FString DefaultValue)
```

[Разбор связанной реализации](symbols-0251.md#sym-250160)

<a id="sym-250174"></a>

## UGlobalConfigurationDataBlueprintLibrary::GetConfigDataTextWithDefault

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/Public/GlobalConfigurationDataBlueprintLibrary.h, строка 50 · prototype

```
FText UGlobalConfigurationDataBlueprintLibrary::GetConfigDataTextWithDefault(const FString & EntryName,FText DefaultValue)
```

[Разбор связанной реализации](symbols-0251.md#sym-250161)

<a id="sym-250175"></a>

## UE::GlobalConfigurationData::TryGetDataOfType

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/GlobalConfigurationData.cpp, строка 9 · function

```
bool UE::GlobalConfigurationData::TryGetDataOfType(const FString & EntryName,const UStruct * Type,void * DataOut)
```

Границы Ctags · строки 9–24

```
11 Если (TSharedPtr<FJsonValue> Data = IGlobalConfigurationRouter::TryGetData(EntryName))
13   Объявляет — TSharedPtr<FJsonObject>* JsonObject;
14   Если (Data->TryGetObject(JsonObject))
16     Возвращает FJsonObjectConverter::JsonObjectToUStruct(JsonObject->ToSharedRef(), Type, DataOut)
18   Иначе
20     Вызывает UE_LOGFMT(LogGlobalConfigurationData, Error, "Failed to json deserialize key {EntryName} from value {EntryValue}", *EntryName, IGlobalConfigurationRouter::TryPrintString(Data))
23 Возвращает false
```

<a id="sym-250176"></a>

## UE::GlobalConfigurationData::TryGetData

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/GlobalConfigurationData.cpp, строка 26 · function

```
bool UE::GlobalConfigurationData::TryGetData(const FString & EntryName,bool & bValueOut)
```

Границы Ctags · строки 26–33

```
28 Если (TSharedPtr<FJsonValue> Data = IGlobalConfigurationRouter::TryGetData(EntryName))
30   Возвращает Data->TryGetBool(bValueOut)
32 Возвращает false
```

<a id="sym-250177"></a>

## UE::GlobalConfigurationData::TryGetData

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/GlobalConfigurationData.cpp, строка 35 · function

```
bool UE::GlobalConfigurationData::TryGetData(const FString & EntryName,int32 & ValueOut)
```

Границы Ctags · строки 35–42

```
37 Если (TSharedPtr<FJsonValue> Data = IGlobalConfigurationRouter::TryGetData(EntryName))
39   Возвращает Data->TryGetNumber(ValueOut)
41 Возвращает false
```

<a id="sym-250178"></a>

## UE::GlobalConfigurationData::TryGetData

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/GlobalConfigurationData.cpp, строка 44 · function

```
bool UE::GlobalConfigurationData::TryGetData(const FString & EntryName,float & ValueOut)
```

Границы Ctags · строки 44–51

```
46 Если (TSharedPtr<FJsonValue> Data = IGlobalConfigurationRouter::TryGetData(EntryName))
48   Возвращает Data->TryGetNumber(ValueOut)
50 Возвращает false
```

<a id="sym-250179"></a>

## UE::GlobalConfigurationData::TryGetData

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/GlobalConfigurationData.cpp, строка 53 · function

```
bool UE::GlobalConfigurationData::TryGetData(const FString & EntryName,FString & ValueOut)
```

Границы Ctags · строки 53–60

```
55 Если (TSharedPtr<FJsonValue> Data = IGlobalConfigurationRouter::TryGetData(EntryName))
57   Возвращает Data->TryGetString(ValueOut)
59 Возвращает false
```

<a id="sym-250180"></a>

## UE::GlobalConfigurationData::TryGetData

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/GlobalConfigurationData.cpp, строка 62 · function

```
bool UE::GlobalConfigurationData::TryGetData(const FString & EntryName,FText & ValueOut)
```

Границы Ctags · строки 62–72

```
64 Объявляет — FString StringData;
65 Если (TryGetData(EntryName, StringData))
68   Записывает в ValueOut значение FText::FromString(MoveTemp(StringData))
69   Возвращает true
71 Возвращает false
```

<a id="sym-250181"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/GlobalConfigurationDataCoreModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogGlobalConfigurationData)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-250182"></a>

## FGlobalConfigurationDataCoreModule::FGlobalConfigurationDataCoreModule

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/GlobalConfigurationDataCoreModule.cpp, строка 15 · function

```
FGlobalConfigurationDataCoreModule::FGlobalConfigurationDataCoreModule()
```

AST · строки 15–19

```
16 Инициализирует — : LowPriorityConfigRouter(TEXT("GlobalConfigurationData"), TEXT("ConfigLow"), INT32_MIN) , HighPriorityConfigRouter(TEXT("GlobalConfigurationDataHotfix"), TEXT("ConfigHigh"), INT32_MAX-1)
18 Пустое тело функции.
```

<a id="sym-250183"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/GlobalConfigurationDataCoreModule.cpp, строка 31 · prototype

```
IMPLEMENT_MODULE(FGlobalConfigurationDataCoreModule,GlobalConfigurationDataCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-250184"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/GlobalConfigurationDataInternal.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGlobalConfigurationData,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-250185"></a>

## IGlobalConfigurationRouter_Private::FStackJsonReader::FStackJsonReader

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/GlobalConfigurationRouter.cpp, строка 18 · function

```
IGlobalConfigurationRouter_Private::FStackJsonReader::FStackJsonReader(const FStringView & String)
```

AST · строки 18–22

```
19 Инициализирует — : TJsonReader(&Reader) , Reader((void*)String.GetData(), String.NumBytes(), false)
21 Пустое тело функции.
```

<a id="sym-250186"></a>

## IGlobalConfigurationRouter_Private::FStackJsonWriter::FStackJsonWriter

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/GlobalConfigurationRouter.cpp, строка 29 · function

```
IGlobalConfigurationRouter_Private::FStackJsonWriter::FStackJsonWriter(FString * Out)
```

AST · строки 29–32

```
30 Инициализирует — : TJsonStringWriter(Out, 0)
31 Пустое тело функции.
```

<a id="sym-250187"></a>

## IGlobalConfigurationRouter::IGlobalConfigurationRouter

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/GlobalConfigurationRouter.cpp, строка 48 · function

```
IGlobalConfigurationRouter::IGlobalConfigurationRouter(FString && InRouterName,int32 InPriority)
```

AST · строки 48–62

```
49 Инициализирует — : RouterName(MoveTemp(InRouterName)) , Priority(InPriority)
52 Вызывает check(IsInGameThread())
53 Вызывает IGlobalConfigurationRouter_Private::RegisteredRouters.Add(this)
54 Вызывает IGlobalConfigurationRouter_Private::RegisteredRouters.Sort([](const IGlobalConfigurationRouter& LHS, const IGlobalConfigurationRouter& RHS) { // Can't have routers with the same priority check(LHS.Priority != RHS.Priority); return LHS.Priority > RHS.Priority; })
61 Вызывает UE_LOGFMT(LogGlobalConfigurationData, Verbose, "Registered Global Configuration Router {RouterName}", RouterName)
```

<a id="sym-250188"></a>

## IGlobalConfigurationRouter::IGlobalConfigurationRouter::__anon87c14c850102

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/GlobalConfigurationRouter.cpp, строка 55 · function

```
IGlobalConfigurationRouter::IGlobalConfigurationRouter::__anon87c14c850102(const IGlobalConfigurationRouter& LHS, const IGlobalConfigurationRouter& RHS)
```

Лямбда AST · строки 55–59

```
54 Захват лямбды — []
57 Вызывает check(LHS.Priority != RHS.Priority)
58 Возвращает LHS.Priority > RHS.Priority
```

<a id="sym-250189"></a>

## IGlobalConfigurationRouter::~IGlobalConfigurationRouter

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/GlobalConfigurationRouter.cpp, строка 63 · function

```
IGlobalConfigurationRouter::~IGlobalConfigurationRouter()
```

AST · строки 63–68

```
65 Вызывает check(IsInGameThread())
66 Вызывает IGlobalConfigurationRouter_Private::RegisteredRouters.Remove(this)
67 Вызывает UE_LOGFMT(LogGlobalConfigurationData, Verbose, "Unregistered Global Configuration Router {RouterName}", RouterName)
```

<a id="sym-250190"></a>

## IGlobalConfigurationRouter::TryGetData

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/GlobalConfigurationRouter.cpp, строка 70 · function

```
TSharedPtr<FJsonValue> IGlobalConfigurationRouter::TryGetData(const FString & FullEntryName)
```

AST · строки 70–119

```
72 Вызывает check(IsInGameThread())
74 Объявляет — FString ObjectName;
75 Объявляет — FString FieldName;
77 Объявляет — const FString& EntryName = FullEntryName.Split(TEXT("."), &ObjectName, &FieldName) ? ObjectName : FullEntryName;
78 Вызывает UE_CLOGFMT(!FieldName.IsEmpty(), LogGlobalConfigurationData, VeryVerbose, "IGlobalConfigurationRouter::TryGetData parsing full entry name into Entry: {EntryName}, Field: {FieldName}", EntryName, FieldName)
80 Перебор — for (const IGlobalConfigurationRouter* Router : IGlobalConfigurationRouter_Private::RegisteredRouters)
82   Объявляет — TSharedPtr<FJsonValue> Result = Router->TryGetDataFromRouter(EntryName);
83   Если (Result.IsValid())
85     Если (!FieldName.IsEmpty())
87       Если (Result->Type == EJson::Object)
89         Если (TSharedPtr<FJsonValue> Field = Result->AsObject()->TryGetField(FieldName))
91           Вызывает UE_LOGFMT(LogGlobalConfigurationData, VeryVerbose, "IGlobalConfigurationRouter::TryGetData found value for {EntryName} in router {RouterName}: {EntryValue}", FullEntryName, Router->RouterName, TryPrintString(Field))
92           Возвращает Field
94         Иначе
96           Вызывает UE_LOGFMT(LogGlobalConfigurationData, Warning, "IGlobalConfigurationRouter::TryGetData found {EntryName} but it does not have field {FieldName}, skipping for router {RouterName}: {EntryValue}", EntryName, FieldName, Router->RouterName, TryPrintString(Result))
97           Переходит к следующей итерации — continue;
100       Иначе
100         Если (GetAllowFlattenJsonObject())
102           Вызывает UE_LOGFMT(LogGlobalConfigurationData, Verbose, "IGlobalConfigurationRouter::TryGetData found {EntryName} but it is not an object that can satisfy field request {FieldName}, assuming flattened data and returning anyway {RouterName}: {EntryValue}", EntryName, FieldName, Router->RouterName, TryPrintString(Result))
103           Возвращает Result
105         Иначе
107           Вызывает UE_LOGFMT(LogGlobalConfigurationData, Warning, "IGlobalConfigurationRouter::TryGetData found {EntryName} but it is not an object that can satisfy field request {FieldName}, skipping for router {RouterName}: {EntryValue}", EntryName, FieldName, Router->RouterName, TryPrintString(Result))
108           Переходит к следующей итерации — continue;
112     Вызывает UE_LOGFMT(LogGlobalConfigurationData, VeryVerbose, "IGlobalConfigurationRouter::TryGetData found value for {EntryName} in router {RouterName}: {EntryValue}", FullEntryName, Router->RouterName, TryPrintString(Result))
113     Возвращает Result
117 Вызывает UE_LOGFMT(LogGlobalConfigurationData, VeryVerbose, "IGlobalConfigurationRouter::TryGetData found no results for {EntryName}", FullEntryName)
118 Возвращает {}
```

<a id="sym-250191"></a>

## IGlobalConfigurationRouter::GetAllRegisteredData

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/GlobalConfigurationRouter.cpp, строка 121 · function

```
void IGlobalConfigurationRouter::GetAllRegisteredData(TMap<FString,TMap<FString,TSharedRef<FJsonValue>>> & DataOut)
```

AST · строки 121–136

```
123 Вызывает check(IsInGameThread())
125 Объявляет — TMap<FString, TSharedRef<FJsonValue>> Entries;
126 Перебор — for (const IGlobalConfigurationRouter* Router : IGlobalConfigurationRouter_Private::RegisteredRouters)
128   Вызывает Entries.Empty()
129   Вызывает Router->GetAllDataFromRouter(Entries)
131   Перебор — for (TPair<FString, TSharedRef<FJsonValue>> Pair : Entries)
133     Вызывает DataOut.FindOrAdd(Pair.Key).Add(Router->RouterName, Pair.Value)
```

<a id="sym-250192"></a>

## IGlobalConfigurationRouter::TryParseString

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/GlobalConfigurationRouter.cpp, строка 138 · function

```
TSharedPtr<FJsonValue> IGlobalConfigurationRouter::TryParseString(const FStringView & String)
```

AST · строки 138–165

```
140 Если (String.IsEmpty())
142   Возвращает {}
145 Объявляет — TSharedPtr<FJsonValue> JsonValue;
146 Объявляет — IGlobalConfigurationRouter_Private::FStackJsonReader Reader(String);
147 Если (FJsonSerializer::Deserialize(Reader, JsonValue))
149   Возвращает JsonValue
151 Иначе
153   Если (IGlobalConfigurationRouter_Private::bShowParseErrorsAsWarning)
155     Вызывает UE_LOGFMT(LogGlobalConfigurationData, Warning, "IGlobalConfigurationRouter::TryParseString parsing {JsonString} failed with error {JsonError}, storing as raw string value instead.", String, Reader.GetErrorMessage())
157   Иначе
159     Вызывает UE_LOGFMT(LogGlobalConfigurationData, Verbose, "IGlobalConfigurationRouter::TryParseString parsing {JsonString} failed with error {JsonError}, storing as raw string value instead.", String, Reader.GetErrorMessage())
164 Возвращает MakeShared<FJsonValueString>(FString(String))
```

<a id="sym-250193"></a>

## IGlobalConfigurationRouter::TryPrintString

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/GlobalConfigurationRouter.cpp, строка 167 · function

```
FString IGlobalConfigurationRouter::TryPrintString(TSharedPtr<FJsonValue> Value)
```

AST · строки 167–178

```
169 Если (!Value.IsValid())
171   Возвращает {}
174 Объявляет — FString OutputString;
175 Объявляет — IGlobalConfigurationRouter_Private::FStackJsonWriter Writer(&OutputString);
176 Вызывает FJsonSerializer::Serialize(Value, FString(), Writer)
177 Возвращает OutputString
```

<a id="sym-250194"></a>

## IGlobalConfigurationRouter::GetAllowFlattenJsonObject

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/GlobalConfigurationRouter.cpp, строка 180 · function

```
bool IGlobalConfigurationRouter::GetAllowFlattenJsonObject()
```

AST · строки 180–183

```
182 Возвращает IGlobalConfigurationRouter_Private::bAllowFlattenJsonObject
```

<a id="sym-250195"></a>

## FGlobalConfigurationConfigRouter::FGlobalConfigurationConfigRouter

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/Routers/GlobalConfigurationConfigRouter.cpp, строка 9 · function

```
FGlobalConfigurationConfigRouter::FGlobalConfigurationConfigRouter(FString && InConfigSection,FString && InRouterName,int32 InPriority)
```

AST · строки 9–15

```
10 Инициализирует — : IGlobalConfigurationRouter(MoveTemp(InRouterName), InPriority) , ConfigSection(MoveTemp(InConfigSection))
13 Вызывает OnConfigSectionsChanged({}, {})
14 Вызывает FCoreDelegates::TSOnConfigSectionsChanged().AddRaw(this, &FGlobalConfigurationConfigRouter::OnConfigSectionsChanged)
```

<a id="sym-250196"></a>

## FGlobalConfigurationConfigRouter::~FGlobalConfigurationConfigRouter

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/Routers/GlobalConfigurationConfigRouter.cpp, строка 17 · function

```
FGlobalConfigurationConfigRouter::~FGlobalConfigurationConfigRouter()
```

AST · строки 17–20

```
19 Вызывает FCoreDelegates::TSOnConfigSectionsChanged().RemoveAll(this)
```

<a id="sym-250197"></a>

## FGlobalConfigurationConfigRouter::TryGetDataFromRouter

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/Routers/GlobalConfigurationConfigRouter.cpp, строка 22 · function

```
TSharedPtr<FJsonValue> FGlobalConfigurationConfigRouter::TryGetDataFromRouter(const FString & EntryName) const
```

AST · строки 22–29

```
24 Если (const TSharedRef<FJsonValue>* Value = StoredData.Find(EntryName))
26   Возвращает *Value
28 Возвращает {}
```

<a id="sym-250198"></a>

## FGlobalConfigurationConfigRouter::GetAllDataFromRouter

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/Routers/GlobalConfigurationConfigRouter.cpp, строка 31 · function

```
void FGlobalConfigurationConfigRouter::GetAllDataFromRouter(TMap<FString,TSharedRef<FJsonValue>> & DataOut) const
```

Выполняет присваивание DataOut из StoredData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в DataOut значение StoredData
```

<a id="sym-250199"></a>

## FGlobalConfigurationConfigRouter::OnConfigSectionsChanged

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/Routers/GlobalConfigurationConfigRouter.cpp, строка 36 · function

```
void FGlobalConfigurationConfigRouter::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionNames)
```

AST · строки 36–52

```
38 Если (SectionNames.IsEmpty() || (IniFilename == GEngineIni && SectionNames.Contains(ConfigSection)))
40   Вызывает StoredData.Empty()
42   Объявляет — FKeyValueSink Visitor = FKeyValueSink::CreateLambda([this](const TCHAR* Key, const TCHAR* ValueString) { if (TSharedPtr<FJsonValue> Value = TryParseString(ValueString)) { StoredData.Add(Key, Value.ToSharedRef()); } });
50   Вызывает GConfig->ForEachEntry(Visitor, *ConfigSection, GEngineIni)
```

<a id="sym-250200"></a>

## FGlobalConfigurationConfigRouter::OnConfigSectionsChanged::__anon0d7b8afe0102

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/Routers/GlobalConfigurationConfigRouter.cpp, строка 43 · function

```
FGlobalConfigurationConfigRouter::OnConfigSectionsChanged::__anon0d7b8afe0102(const TCHAR* Key, const TCHAR* ValueString)
```

Лямбда AST · строки 43–48

```
42 Захват лямбды — [this]
44 Если (TSharedPtr<FJsonValue> Value = TryParseString(ValueString))
46   Вызывает StoredData.Add(Key, Value.ToSharedRef())
```

<a id="sym-250201"></a>

## GlobalConfigurationConfigRouter_Private::RegisterValue

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/Routers/GlobalConfigurationConsoleCommandRouter.cpp, строка 13 · function

```
void GlobalConfigurationConfigRouter_Private::RegisterValue(const TArray<FString> & Args)
```

AST · строки 13–31

```
15 Если (Args.Num() == 2)
17   Если (TSharedPtr<FJsonValue> Value = FGlobalConfigurationConsoleCommandRouter::TryParseString(Args[1]))
19     Вызывает StoredData.Emplace(Args[0], Value.ToSharedRef())
20     Вызывает UE_LOGFMT(LogGlobalConfigurationData, Verbose, "Registering Console Command value for {EntryName}: {EntryValue}", Args[0], Args[1])
22   Иначе
24     Вызывает UE_LOGFMT(LogGlobalConfigurationData, Error, "GCD.RegisterValue failed to parse value for {EntryName}: {EntryValue}", Args[0], Args[1])
27 Иначе
29   Вызывает UE_LOGFMT(LogGlobalConfigurationData, Verbose, "GCD.RegisterValue called with an incorrect number of arguments, did you forget quotes on the value?")
```

<a id="sym-250202"></a>

## GlobalConfigurationConfigRouter_Private::UnregisterValue

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/Routers/GlobalConfigurationConsoleCommandRouter.cpp, строка 33 · function

```
void GlobalConfigurationConfigRouter_Private::UnregisterValue(const TArray<FString> & Args)
```

AST · строки 33–39

```
35 Если (!Args.IsEmpty())
37   Вызывает StoredData.Remove(Args[0])
```

<a id="sym-250203"></a>

## FGlobalConfigurationConsoleCommandRouter::FGlobalConfigurationConsoleCommandRouter

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/Routers/GlobalConfigurationConsoleCommandRouter.cpp, строка 52 · function

```
FGlobalConfigurationConsoleCommandRouter::FGlobalConfigurationConsoleCommandRouter()
```

AST · строки 52–55

```
53 Инициализирует — : IGlobalConfigurationRouter(TEXT("ConsoleCommand"), INT32_MAX)
54 Пустое тело функции.
```

<a id="sym-250204"></a>

## FGlobalConfigurationConsoleCommandRouter::TryGetDataFromRouter

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/Routers/GlobalConfigurationConsoleCommandRouter.cpp, строка 57 · function

```
TSharedPtr<FJsonValue> FGlobalConfigurationConsoleCommandRouter::TryGetDataFromRouter(const FString & EntryName) const
```

AST · строки 57–64

```
59 Если (const TSharedRef<FJsonValue>* Value = GlobalConfigurationConfigRouter_Private::StoredData.Find(EntryName))
61   Возвращает *Value
63 Возвращает {}
```

<a id="sym-250205"></a>

## FGlobalConfigurationConsoleCommandRouter::GetAllDataFromRouter

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Private/Routers/GlobalConfigurationConsoleCommandRouter.cpp, строка 66 · function

```
void FGlobalConfigurationConsoleCommandRouter::GetAllDataFromRouter(TMap<FString,TSharedRef<FJsonValue>> & DataOut) const
```

Выполняет присваивание DataOut из GlobalConfigurationConfigRouter_Private::StoredData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в DataOut значение GlobalConfigurationConfigRouter_Private::StoredData
```

<a id="sym-250206"></a>

## UE::GlobalConfigurationData::TryGetDataOfType

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/GlobalConfigurationData.h, строка 20 · prototype

```
bool UE::GlobalConfigurationData::TryGetDataOfType(const FString & EntryName,const UStruct * Type,void * DataOut)
```

[Разбор связанной реализации](symbols-0251.md#sym-250175)

<a id="sym-250207"></a>

## UE::GlobalConfigurationData::TryGetData

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/GlobalConfigurationData.h, строка 22 · prototype

```
bool UE::GlobalConfigurationData::TryGetData(const FString & EntryName,bool & bValueOut)
```

[Разбор связанной реализации](symbols-0251.md#sym-250176)

<a id="sym-250208"></a>

## UE::GlobalConfigurationData::TryGetData

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/GlobalConfigurationData.h, строка 23 · prototype

```
bool UE::GlobalConfigurationData::TryGetData(const FString & EntryName,int32 & ValueOut)
```

[Разбор связанной реализации](symbols-0251.md#sym-250177)

<a id="sym-250209"></a>

## UE::GlobalConfigurationData::TryGetData

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/GlobalConfigurationData.h, строка 24 · prototype

```
bool UE::GlobalConfigurationData::TryGetData(const FString & EntryName,float & ValueOut)
```

[Разбор связанной реализации](symbols-0251.md#sym-250178)

<a id="sym-250210"></a>

## UE::GlobalConfigurationData::TryGetData

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/GlobalConfigurationData.h, строка 25 · prototype

```
bool UE::GlobalConfigurationData::TryGetData(const FString & EntryName,FString & ValueOut)
```

[Разбор связанной реализации](symbols-0251.md#sym-250179)

<a id="sym-250211"></a>

## UE::GlobalConfigurationData::TryGetData

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/GlobalConfigurationData.h, строка 26 · prototype

```
bool UE::GlobalConfigurationData::TryGetData(const FString & EntryName,FText & ValueOut)
```

[Разбор связанной реализации](symbols-0251.md#sym-250180)

<a id="sym-250212"></a>

## UE::GlobalConfigurationData::TryGetData

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/GlobalConfigurationData.h, строка 29 · function

```
bool UE::GlobalConfigurationData::TryGetData(const FString & EntryName,Type & DataOut)
```

AST · строки 29–32

```
31 Возвращает TryGetDataOfType(EntryName, Type::StaticStruct(), &DataOut)
```

<a id="sym-250213"></a>

## UE::GlobalConfigurationData::TryGetData

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/GlobalConfigurationData.h, строка 35 · function

```
bool UE::GlobalConfigurationData::TryGetData(const FString & EntryName,Type * DataOut)
```

AST · строки 35–38

```
37 Возвращает TryGetDataOfType(EntryName, Type::StaticClass(), DataOut)
```

<a id="sym-250214"></a>

## UE::GlobalConfigurationData::GetDataWithDefault

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/GlobalConfigurationData.h, строка 41 · function

```
Type UE::GlobalConfigurationData::GetDataWithDefault(const FString & EntryName,const Type & DefaultValue)
```

AST · строки 41–50

```
43 Объявляет — Type Data;
44 Если (TryGetData(EntryName, Data))
46   Возвращает Data
49 Возвращает DefaultValue
```

<a id="sym-250215"></a>

## IGlobalConfigurationRouter::IGlobalConfigurationRouter

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/GlobalConfigurationRouter.h, строка 20 · prototype

```
IGlobalConfigurationRouter::IGlobalConfigurationRouter(FString && InRouterName,int32 InPriority)
```

[Разбор связанной реализации](symbols-0251.md#sym-250187)

<a id="sym-250216"></a>

## IGlobalConfigurationRouter::~IGlobalConfigurationRouter

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/GlobalConfigurationRouter.h, строка 21 · prototype

```
IGlobalConfigurationRouter::~IGlobalConfigurationRouter()
```

[Разбор связанной реализации](symbols-0251.md#sym-250189)

<a id="sym-250217"></a>

## IGlobalConfigurationRouter::TryGetData

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/GlobalConfigurationRouter.h, строка 23 · prototype

```
TSharedPtr<FJsonValue> IGlobalConfigurationRouter::TryGetData(const FString & EntryName)
```

[Разбор связанной реализации](symbols-0251.md#sym-250190)

<a id="sym-250218"></a>

## IGlobalConfigurationRouter::GetAllRegisteredData

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/GlobalConfigurationRouter.h, строка 26 · prototype

```
void IGlobalConfigurationRouter::GetAllRegisteredData(TMap<FString,TMap<FString,TSharedRef<FJsonValue>>> & DataOut)
```

[Разбор связанной реализации](symbols-0251.md#sym-250191)

Комментарий исходника

```
Map of Entry Name to a map of Value by Router Name
```

<a id="sym-250219"></a>

## IGlobalConfigurationRouter::TryParseString

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/GlobalConfigurationRouter.h, строка 28 · prototype

```
TSharedPtr<FJsonValue> IGlobalConfigurationRouter::TryParseString(const FStringView & String)
```

[Разбор связанной реализации](symbols-0251.md#sym-250192)

<a id="sym-250220"></a>

## IGlobalConfigurationRouter::TryPrintString

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/GlobalConfigurationRouter.h, строка 29 · prototype

```
FString IGlobalConfigurationRouter::TryPrintString(TSharedPtr<FJsonValue> Value)
```

[Разбор связанной реализации](symbols-0251.md#sym-250193)

<a id="sym-250221"></a>

## IGlobalConfigurationRouter::GetAllowFlattenJsonObject

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/GlobalConfigurationRouter.h, строка 33 · prototype

```
bool IGlobalConfigurationRouter::GetAllowFlattenJsonObject()
```

[Разбор связанной реализации](symbols-0251.md#sym-250194)

Комментарий исходника

```
If enabled allow routers to flatten json objects to a single value. The core system will allow field name references to accept single value returns.
```

<a id="sym-250222"></a>

## IGlobalConfigurationRouter::TryGetDataFromRouter

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/GlobalConfigurationRouter.h, строка 35 · prototype

```
TSharedPtr<FJsonValue> IGlobalConfigurationRouter::TryGetDataFromRouter(const FString & EntryName) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-250223"></a>

## IGlobalConfigurationRouter::GetAllDataFromRouter

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/GlobalConfigurationRouter.h, строка 36 · prototype

```
void IGlobalConfigurationRouter::GetAllDataFromRouter(TMap<FString,TSharedRef<FJsonValue>> & DataOut) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-250224"></a>

## FGlobalConfigurationConfigRouter::FGlobalConfigurationConfigRouter

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/Routers/GlobalConfigurationConfigRouter.h, строка 12 · prototype

```
FGlobalConfigurationConfigRouter::FGlobalConfigurationConfigRouter(FString && InConfigSection,FString && InRouterName,int32 InPriority)
```

[Разбор связанной реализации](symbols-0251.md#sym-250195)

<a id="sym-250225"></a>

## FGlobalConfigurationConfigRouter::~FGlobalConfigurationConfigRouter

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/Routers/GlobalConfigurationConfigRouter.h, строка 13 · prototype

```
FGlobalConfigurationConfigRouter::~FGlobalConfigurationConfigRouter()
```

[Разбор связанной реализации](symbols-0251.md#sym-250196)

<a id="sym-250226"></a>

## FGlobalConfigurationConfigRouter::TryGetDataFromRouter

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/Routers/GlobalConfigurationConfigRouter.h, строка 15 · prototype

```
TSharedPtr<FJsonValue> FGlobalConfigurationConfigRouter::TryGetDataFromRouter(const FString & EntryName) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250197)

<a id="sym-250227"></a>

## FGlobalConfigurationConfigRouter::GetAllDataFromRouter

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/Routers/GlobalConfigurationConfigRouter.h, строка 16 · prototype

```
void FGlobalConfigurationConfigRouter::GetAllDataFromRouter(TMap<FString,TSharedRef<FJsonValue>> & DataOut) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250198)

<a id="sym-250228"></a>

## FGlobalConfigurationConfigRouter::OnConfigSectionsChanged

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/Routers/GlobalConfigurationConfigRouter.h, строка 19 · prototype

```
void FGlobalConfigurationConfigRouter::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionNames)
```

[Разбор связанной реализации](symbols-0251.md#sym-250199)

<a id="sym-250229"></a>

## FGlobalConfigurationConsoleCommandRouter::FGlobalConfigurationConsoleCommandRouter

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/Routers/GlobalConfigurationConsoleCommandRouter.h, строка 14 · prototype

```
FGlobalConfigurationConsoleCommandRouter::FGlobalConfigurationConsoleCommandRouter()
```

[Разбор связанной реализации](symbols-0251.md#sym-250203)

<a id="sym-250230"></a>

## FGlobalConfigurationConsoleCommandRouter::TryGetDataFromRouter

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/Routers/GlobalConfigurationConsoleCommandRouter.h, строка 16 · prototype

```
TSharedPtr<FJsonValue> FGlobalConfigurationConsoleCommandRouter::TryGetDataFromRouter(const FString & EntryName) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250204)

<a id="sym-250231"></a>

## FGlobalConfigurationConsoleCommandRouter::GetAllDataFromRouter

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/Public/Routers/GlobalConfigurationConsoleCommandRouter.h, строка 17 · prototype

```
void FGlobalConfigurationConsoleCommandRouter::GetAllDataFromRouter(TMap<FString,TSharedRef<FJsonValue>> & DataOut) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250205)

<a id="sym-250232"></a>

## UE::CardGen::Private::BuildStrandsPositions

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/BuildCardsSettingsNode.cpp, строка 15 · function

```
void UE::CardGen::Private::BuildStrandsPositions(const FManagedArrayCollection & GroomCollection,TArray<TArray<FVector>> & StrandsPositions,const FHairDescription & HairDescription)
```

AST · строки 15–50

```
17 Объявляет — const GeometryCollection::Facades::FCollectionCurveGeometryFacade CurvesFacade(GroomCollection);
18 Если (CurvesFacade.IsValid())
20   Объявляет — FHairDescriptionGroups HairDescriptionGroups;
21   Вызывает FGroomBuilder::BuildHairDescriptionGroups(HairDescription, HairDescriptionGroups, false)
23   Вызывает StrandsPositions.SetNum(HairDescription.GetNumStrands())
25   Объявляет — int32 PointOffset = 0;
26   Объявляет — const int32 NumCurves = CurvesFacade.GetNumCurves();
27   Цикл — for(int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
29     Объявляет — const int32 GroupIndex = CurvesFacade.GetCurveGeometryIndices()[CurveIndex];
30     Объявляет — const int32 SourceCurve = CurvesFacade.GetCurveSourceIndices()[CurveIndex] >> 1;
32     Если (HairDescriptionGroups.HairGroups.IsValidIndex(GroupIndex) && HairDescriptionGroups.HairGroups[GroupIndex].Strands.StrandsCurves.CurvesMapping.IsValidIndex(SourceCurve))
34       Объявляет — const int32 StrandID = HairDescriptionGroups.HairGroups[GroupIndex].Strands.StrandsCurves.CurvesMapping[SourceCurve];
36       Объявляет — const int32 NumPoints = CurvesFacade.GetCurvePointOffsets()[CurveIndex]-PointOffset;
37       Если (StrandsPositions.IsValidIndex(StrandID))
39         Вызывает StrandsPositions[StrandID].SetNum(NumPoints)
41         Цикл — for(int32 PointIndex = 0; PointIndex < NumPoints; ++PointIndex)
43           Записывает в StrandsPositions[StrandID][PointIndex] значение FVector(CurvesFacade.GetPointRestPositions()[PointIndex + PointOffset])
47     Записывает в PointOffset значение CurvesFacade.GetCurvePointOffsets()[CurveIndex]
```

<a id="sym-250233"></a>

## UE::CardGen::Private::DisplayCardsGroups

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/BuildCardsSettingsNode.cpp, строка 52 · function

```
FString UE::CardGen::Private::DisplayCardsGroups(const UGroomAsset * GroomAsset)
```

AST · строки 52–68

```
54 Объявляет — TArray<FName> GroupNames;
55 Объявляет — TArray<int32> GroupCount;
56 Вызывает FHairCardGeneratorUtils::BuildCardsGroups(GroomAsset, GroupNames, GroupCount)
58 Объявляет — FString CardsGroups;
59 Если (GroupNames.Num() == GroupCount.Num())
61   Цикл — for(int32 GroupIndex = 0; GroupIndex < GroupNames.Num(); ++GroupIndex)
63     Обновляет CardsGroups операцией += с FString("Cards Groups Name = ") + GroupNames[GroupIndex].ToString() + FString(" | Num Strands = ") + FString::FromInt(GroupCount[GroupIndex]) + FString("\n")
67 Возвращает CardsGroups
```

<a id="sym-250234"></a>

## FBuildCardsSettingsNode::FBuildCardsSettingsNode

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/BuildCardsSettingsNode.cpp, строка 71 · function

```
FBuildCardsSettingsNode::FBuildCardsSettingsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 71–78

```
72 Инициализирует — : FDataflowNode(InParam, InGuid)
74 Вызывает RegisterInputConnection(&Collection)
75 Вызывает RegisterInputConnection(&GroomAsset)
76 Вызывает RegisterOutputConnection(&Collection, &Collection)
77 Вызывает RegisterOutputConnection(&CardsSettings)
```

<a id="sym-250235"></a>

## FBuildCardsSettingsNode::OnPropertyChanged

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/BuildCardsSettingsNode.cpp, строка 80 · function

```
void FBuildCardsSettingsNode::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 80–97

```
82 Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FBuildCardsSettingsNode, GenerationSettings) || InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FBuildCardsSettingsNode, GroomAsset))
85   Если (UGroomAsset* LocalAsset = GetValue<TObjectPtr<UGroomAsset>>(Context, &GroomAsset))
87     Если (AssetsDirectoryPath.IsEmpty())
89       Записывает в AssetsDirectoryPath значение HairCardSettings_Helpers::GetGroomDirectoryForHairCards(LocalAsset)
91     Если (AssetsBaseName.IsEmpty())
93       Записывает в AssetsBaseName значение HairCardSettings_Helpers::GetGroomNameForHairCards(LocalAsset)
```

<a id="sym-250236"></a>

## FBuildCardsSettingsNode::Evaluate

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/BuildCardsSettingsNode.cpp, строка 99 · function

```
void FBuildCardsSettingsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 99–203

```
101 Если (Out->IsA<FManagedArrayCollection>(&Collection))
103   Объявляет — FManagedArrayCollection GeometryCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
104   Вызывает SetValue(Context, MoveTemp(GeometryCollection), &Collection)
106 Иначе
106   Если (Out->IsA<TArray<FGroomCardsSettings>>(&CardsSettings))
108     Объявляет — const FManagedArrayCollection& GeometryCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
109     Объявляет — UGroomAsset* LocalAsset = GetValue<TObjectPtr<UGroomAsset>>(Context, &GroomAsset);
110     Объявляет — TArray<FGroomCardsSettings> OutputSettings;
111     Если (LocalAsset)
113       Перебор — for(const FGroomGenerationSettings& LocalSettings : GenerationSettings)
115         Объявляет — FHairGroupsCardsSourceDescription* CardsDescriptionPtr = nullptr;
117         Объявляет — bool bHasCardDescription = false;
118         Перебор — for(FHairGroupsCardsSourceDescription& HairCardsDescription : LocalAsset->GetHairGroupsCards())
120           Если ((LocalSettings.GroupIndex == HairCardsDescription.GroupIndex) && (LocalSettings.LODIndex == HairCardsDescription.LODIndex) && (HairCardsDescription.LODIndex != INDEX_NONE))
123             Записывает в bHasCardDescription значение true
124             Записывает в CardsDescriptionPtr значение &HairCardsDescription
125             Выходит из ближайшего цикла или switch — break;
128         Если (!bHasCardDescription)
130           Объявляет — FHairGroupsCardsSourceDescription CardsDescription;
131           Записывает в CardsDescription.LODIndex значение LocalSettings.LODIndex
132           Записывает в CardsDescription.GroupIndex значение LocalSettings.GroupIndex
133           Вызывает LocalAsset->GetHairGroupsCards().Add(CardsDescription)
135           Объявляет — FHairGroupsCardsSourceDescription& HairCardsDescription = LocalAsset->GetHairGroupsCards().Last();
136           Записывает в CardsDescriptionPtr значение &HairCardsDescription
139         Если (CardsDescriptionPtr)
141           Записывает в CardsDescriptionPtr->Textures значение FHairGroupCardsTextures()
143           Объявляет — FCardsGenerationAdvancedOptions AdvancedOptions;
144           Записывает в AdvancedOptions.bGenerateGeometryForAllGroups значение LocalSettings.AdvancedOptions.bGenerateGeometryForAllGroups
145           Записывает в AdvancedOptions.bReduceCardsFromPreviousLOD значение LocalSettings.AdvancedOptions.bReduceCardsFromPreviousLOD
146           Записывает в AdvancedOptions.RandomSeed значение LocalSettings.AdvancedOptions.RandomSeed
147           Записывает в AdvancedOptions.bUseReservedSpaceFromPreviousLOD значение LocalSettings.AdvancedOptions.bUseReservedSpaceFromPreviousLOD
148           Записывает в AdvancedOptions.AtlasSize значение static_cast<uint8>(LocalSettings.AdvancedOptions.AtlasSize)
149           Записывает в AdvancedOptions.ReserveTextureSpaceLOD значение LocalSettings.AdvancedOptions.ReserveTextureSpaceLOD
150           Записывает в AdvancedOptions.bUseGroomAssetStrandWidth значение LocalSettings.AdvancedOptions.bUseGroomAssetStrandWidth
151           Записывает в AdvancedOptions.DefaultDirectory значение AssetsDirectoryPath
152           Записывает в AdvancedOptions.DefaultName значение AssetsBaseName
154           Вызывает OutputSettings.AddDefaulted()
155           Вызывает FHairCardGeneratorUtils::BuildGenerationSettings(false, LocalAsset, *CardsDescriptionPtr, OutputSettings.Last().GenerationSettings, OutputSettings.Last().GenerationFlags, OutputSettings.Last().PipelineFlags, AdvancedOptions)
158           Если (!LocalSettings.FilterSettings.IsEmpty())
160             Объявляет — TArray<TArray<FName>> FilterCardGroups;
161             Объявляет — TArray<FName> FilterGroupNames;
162             Перебор — for(const FGroomFilterSettings& FilterlSettings : LocalSettings.FilterSettings)
164               Вызывает FilterCardGroups.Add(FilterlSettings.CardGroups)
165               Вызывает FilterGroupNames.Add(FilterlSettings.FilterName)
167             Вызывает OutputSettings.Last().GenerationSettings->BuildFilterGroupSettings(FilterCardGroups, FilterGroupNames)
169             Перебор — for(const FGroomFilterSettings& FilterlSettings : LocalSettings.FilterSettings)
171               Перебор — for(TObjectPtr<UHairCardGeneratorGroupSettings> FilterGroups : OutputSettings.Last().GenerationSettings->GetFilterGroupSettings())
173                 Если (FilterGroups.Get())
175                   Если ((FilterlSettings.FilterName != NAME_None && FilterGroups->GetFilterName() == FilterlSettings.FilterName) || FilterlSettings.FilterName == NAME_None)
177                     Записывает в FilterGroups->TargetNumberOfCards значение FilterlSettings.NumClumps * 3
178                     Записывает в FilterGroups->MaxNumberOfFlyaways значение FilterlSettings.NumFlyaways
179                     Записывает в FilterGroups->TargetTriangleCount значение FilterlSettings.NumTriangles
180                     Записывает в FilterGroups->NumberOfTexturesInAtlas значение FilterlSettings.NumTextures
183                     Записывает в FilterGroups->UseMultiCardClumps значение FilterlSettings.AdvancedOptions.bUseMultiCardClumps
184                     Записывает в FilterGroups->UseAdaptiveSubdivision значение FilterlSettings.AdvancedOptions.bUseAdaptiveSubdivision
185                     Записывает в FilterGroups->MaxVerticalSegmentsPerCard значение FilterlSettings.AdvancedOptions.MaxVerticalSegmentsPerCard
186                     Записывает в FilterGroups->StrandWidthScalingFactor значение FilterlSettings.AdvancedOptions.StrandWidthScalingFactor
187                     Записывает в FilterGroups->UseOptimizedCompressionFactor значение FilterlSettings.AdvancedOptions.UseOptimizedCompressionFactor
192             Вызывает FHairCardGeneratorUtils::LoadGroomStrands(LocalAsset, [&GeometryCollection,LocalAsset](TArray<TArray<FVector>>& CurvesPositions) { UE::CardGen::Private::BuildStrandsPositions(GeometryCollection, CurvesPositions, LocalAsset->GetHairDescription()); })
196             Вызывает OutputSettings.Last().GenerationSettings->UpdateStrandFilterAssignment()
201     Вызывает SetValue(Context, MoveTemp(OutputSettings), &CardsSettings)
```

<a id="sym-250237"></a>

## FBuildCardsSettingsNode::Evaluate::__anon8e3666dc0102

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/BuildCardsSettingsNode.cpp, строка 193 · function

```
FBuildCardsSettingsNode::Evaluate::__anon8e3666dc0102(TArray<TArray<FVector>>& CurvesPositions)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [&GeometryCollection,LocalAsset]
194 Вызывает UE::CardGen::Private::BuildStrandsPositions(GeometryCollection, CurvesPositions, LocalAsset->GetHairDescription())
```

<a id="sym-250238"></a>

## FBuildCardsSettingsNode::DebugDraw

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/BuildCardsSettingsNode.cpp, строка 207 · function

```
void FBuildCardsSettingsNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

AST · строки 207–227

```
209 Если ((DebugDrawParameters.bNodeIsSelected || DebugDrawParameters.bNodeIsPinned))
211   Объявляет — UGroomAsset* LocalAsset = const_cast<UGroomAsset*>(GroomAsset.Get());
212   Если (!LocalAsset)
214     Если (const UE::Dataflow::FEngineContext* EngineContext = Context.AsType<UE::Dataflow::FEngineContext>())
216       Записывает в LocalAsset значение Cast<UGroomAsset>(EngineContext->Owner)
219   Если (LocalAsset)
221     Объявляет — FString CardsInfos = FString("Groom Asset Name : ") + LocalAsset->GetName() + FString("\n");
222     Обновляет CardsInfos операцией += с UE::CardGen::Private::DisplayCardsGroups(LocalAsset)
223     Обновляет CardsInfos операцией += с FString("Num Cards Generations : ") + FString::FromInt(LocalAsset->GetHairGroupsCards().Num())
224     Вызывает DataflowRenderingInterface.DrawOverlayText(CardsInfos)
```

<a id="sym-250239"></a>

## FCardsAssetTerminalNode::FCardsAssetTerminalNode

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/CardsAssetTerminalNode.cpp, строка 15 · function

```
FCardsAssetTerminalNode::FCardsAssetTerminalNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 15–21

```
16 Инициализирует — : FDataflowTerminalNode(InParam, InGuid)
18 Вызывает RegisterInputConnection(&Collection)
19 Вызывает RegisterInputConnection(&CardsSettings)
20 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-250240"></a>

## FCardsAssetTerminalNode::SetAssetValue

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/CardsAssetTerminalNode.cpp, строка 23 · function

```
void FCardsAssetTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

AST · строки 23–51

```
25 Если (UGroomAsset* GroomAsset = Cast<UGroomAsset>(Asset.Get()))
27   Объявляет — TArray<FGroomCardsSettings> LocalSettings = GetValue<TArray<FGroomCardsSettings>>(Context, &CardsSettings);
29   Если (GroomAsset && !GroomAsset->GetHairGroupsCards().IsEmpty())
31     Объявляет — int32 SettingsIndex = 0;
32     Цикл — for(int32 DescriptionIndex = 0, NumDescriptions = GroomAsset->GetHairGroupsCards().Num(); DescriptionIndex < NumDescriptions; ++DescriptionIndex)
35       Объявляет — FHairGroupsCardsSourceDescription HairCardsDescription = GroomAsset->GetHairGroupsCards()[DescriptionIndex];
36       Если (HairCardsDescription.LODIndex != INDEX_NONE && LocalSettings.IsValidIndex(SettingsIndex))
38         Объявляет — const bool bSuccess = FHairCardGeneratorUtils::BuildCardsAssets(GroomAsset, HairCardsDescription, LocalSettings[SettingsIndex].GenerationSettings, LocalSettings[SettingsIndex].GenerationFlags);
41         Если (bSuccess)
43           Вызывает GroomAsset->Modify()
44           Записывает в GroomAsset->GetHairGroupsCards()[DescriptionIndex] значение HairCardsDescription
46         Операция — ++SettingsIndex
```

<a id="sym-250241"></a>

## FCardsAssetTerminalNode::Evaluate

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/CardsAssetTerminalNode.cpp, строка 53 · function

```
void FCardsAssetTerminalNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 53–57

```
55 Объявляет — const FManagedArrayCollection& InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
56 Вызывает SetValue(Context, InCollection, &Collection)
```

<a id="sym-250242"></a>

## FGenerateCardsClumpsNode::FGenerateCardsClumpsNode

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/GenerateCardsClumpsNode.cpp, строка 18 · function

```
FGenerateCardsClumpsNode::FGenerateCardsClumpsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 18–25

```
19 Инициализирует — : FDataflowNode(InParam, InGuid)
21 Вызывает RegisterInputConnection(&Collection)
22 Вызывает RegisterInputConnection(&CardsSettings)
23 Вызывает RegisterOutputConnection(&Collection, &Collection)
24 Вызывает RegisterOutputConnection(&CardsSettings, &CardsSettings)
```

<a id="sym-250243"></a>

## FGenerateCardsClumpsNode::Evaluate

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/GenerateCardsClumpsNode.cpp, строка 27 · function

```
void FGenerateCardsClumpsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 27–126

```
29 Если (Out->IsA<FManagedArrayCollection>(&Collection) || Out->IsA<TArray<FGroomCardsSettings>>(&CardsSettings))
31   Объявляет — TArray<FGroomCardsSettings> OutputSettings = GetValue<TArray<FGroomCardsSettings>>(Context, &CardsSettings);
32   Перебор — for(FGroomCardsSettings& LODSettings : OutputSettings)
35     Если (TObjectPtr<UHairCardGeneratorPluginSettings> GenerationSettings = LODSettings.GenerationSettings)
38       Перебор — for(const FCardsClumpsSettings& OverideSettings : ClumpsSettings)
40         Перебор — for(TObjectPtr<UHairCardGeneratorGroupSettings> FilterSettings : GenerationSettings->GetFilterGroupSettings())
42           Если (FilterSettings.Get())
44             Если ((OverideSettings.FilterName != NAME_None && FilterSettings->GetFilterName() == OverideSettings.FilterName) || OverideSettings.FilterName == NAME_None)
46               Записывает в FilterSettings->TargetNumberOfCards значение OverideSettings.NumCards * 3
47               Записывает в FilterSettings->MaxNumberOfFlyaways значение OverideSettings.NumFlyaways
54   Если (Out->IsA<TArray<FGroomCardsSettings>>(&CardsSettings))
56     Вызывает SetValue(Context, MoveTemp(OutputSettings), &CardsSettings)
58   Иначе
58     Если (Out->IsA<FManagedArrayCollection>(&Collection))
60       Объявляет — FManagedArrayCollection GeometryCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
62       Перебор — for(FGroomCardsSettings& LODSettings : OutputSettings)
64         Если (TObjectPtr<UHairCardGeneratorPluginSettings> GenerationSettings = LODSettings.GenerationSettings)
66           Если (FHairCardGeneratorUtils::LoadGenerationSettings(GenerationSettings))
68             Объявляет — TArray<int32> StrandsClumps;
69             Объявляет — TArray<int32> StrandsFilter;
70             Объявляет — int32 NumClumps = 0;
72             Вызывает StrandsClumps.Init(INDEX_NONE, GeometryCollection.NumElements(GeometryCollection::Facades::FCollectionCurveGeometryFacade::CurvesGroup))
73             Вызывает StrandsFilter.Init(INDEX_NONE, GeometryCollection.NumElements(GeometryCollection::Facades::FCollectionCurveGeometryFacade::CurvesGroup))
75             Объявляет — bool bHasClumps = FHairCardGeneratorUtils::RunCardsGeneration(GenerationSettings, LODSettings.PipelineFlags, [&StrandsClumps, &NumClumps, &StrandsFilter](const TObjectPtr<const UHairCardGeneratorPluginSettings>& GenerationSettings, const int32 FilterIndex, const uint8 GenFlags) { FHairCardClumpData ClumpData; if(FHairCardGeneratorUtils::GenerateCardsClumps(GenerationSettings, FilterIndex, GenFlags, ClumpData)) { for (int32 CurveIndex = 0; CurveIndex < ClumpData.StrandLabels.Num(); ++CurveIndex) { if (StrandsClumps.IsValidIndex(CurveIndex) && ClumpData.StrandLabels[CurveIndex] != INDEX_NONE) { StrandsClumps[CurveIndex] = ClumpData.StrandLabels[CurveIndex] + NumClumps; StrandsFilter[CurveIndex] = FilterIndex; } } NumClumps += ClumpData.MaxMainClump + 1; return true; } return false; }, false);
95             Если (bHasClumps)
97               Объявляет — FString ClumpIndicesLOD = CurveClumpIndicesAttribute.ToString();
98               Вызывает ClumpIndicesLOD.AppendInt(GenerationSettings->GetLODIndex())
100               Объявляет — FString NumClumpsLOD = ObjectNumClumpsAttribute.ToString();
101               Вызывает NumClumpsLOD.AppendInt(GenerationSettings->GetLODIndex())
103               Объявляет — FString FilterIndicesLOD = CurveFilterIndicesAttribute.ToString();
104               Вызывает FilterIndicesLOD.AppendInt(GenerationSettings->GetLODIndex())
106               Объявляет — TManagedArray<int32>& CurveClumpIndices = GeometryCollection.AddAttribute<int32>(FName(ClumpIndicesLOD), GeometryCollection::Facades::FCollectionCurveGeometryFacade::CurvesGroup);
107               Объявляет — TManagedArray<int32>& ObjectNumClumps = GeometryCollection.AddAttribute<int32>(FName(NumClumpsLOD), FGeometryCollection::GeometryGroup);
108               Объявляет — TManagedArray<int32>& CurveFilterIndices = GeometryCollection.AddAttribute<int32>(FName(FilterIndicesLOD), GeometryCollection::Facades::FCollectionCurveGeometryFacade::CurvesGroup);
110               Цикл — for(int32 CurveIndex = 0, NumCurves = CurveClumpIndices.Num(); CurveIndex < NumCurves; ++CurveIndex)
112                 Записывает в CurveClumpIndices[CurveIndex] значение StrandsClumps[CurveIndex]
113                 Записывает в CurveFilterIndices[CurveIndex] значение StrandsFilter[CurveIndex]
115               Цикл — for(int32 ObjectIndex = 0, NumObjects = ObjectNumClumps.Num(); ObjectIndex < NumObjects; ++ObjectIndex)
117                 Записывает в ObjectNumClumps[ObjectIndex] значение NumClumps
123       Вызывает SetValue(Context, MoveTemp(GeometryCollection), &Collection)
```

<a id="sym-250244"></a>

## FGenerateCardsClumpsNode::Evaluate::__anonc3cd465a0102

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/GenerateCardsClumpsNode.cpp, строка 77 · function

```
FGenerateCardsClumpsNode::Evaluate::__anonc3cd465a0102(const TObjectPtr<const UHairCardGeneratorPluginSettings>& GenerationSettings, const int32 FilterIndex, const uint8 GenFlags)
```

Лямбда AST · строки 77–93

```
76 Захват лямбды — [&StrandsClumps, &NumClumps, &StrandsFilter]
78 Объявляет — FHairCardClumpData ClumpData;
79 Если (FHairCardGeneratorUtils::GenerateCardsClumps(GenerationSettings, FilterIndex, GenFlags, ClumpData))
81   Цикл — for (int32 CurveIndex = 0; CurveIndex < ClumpData.StrandLabels.Num(); ++CurveIndex)
83     Если (StrandsClumps.IsValidIndex(CurveIndex) && ClumpData.StrandLabels[CurveIndex] != INDEX_NONE)
85       Записывает в StrandsClumps[CurveIndex] значение ClumpData.StrandLabels[CurveIndex] + NumClumps
86       Записывает в StrandsFilter[CurveIndex] значение FilterIndex
89   Обновляет NumClumps операцией += с ClumpData.MaxMainClump + 1
90   Возвращает true
92 Возвращает false
```

<a id="sym-250245"></a>

## FGenerateCardsGeometryNode::FGenerateCardsGeometryNode

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/GenerateCardsGeometryNode.cpp, строка 17 · function

```
FGenerateCardsGeometryNode::FGenerateCardsGeometryNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 17–24

```
18 Инициализирует — : FDataflowNode(InParam, InGuid)
20 Вызывает RegisterInputConnection(&Collection)
21 Вызывает RegisterInputConnection(&CardsSettings)
22 Вызывает RegisterOutputConnection(&Collection, &Collection)
23 Вызывает RegisterOutputConnection(&CardsSettings, &CardsSettings)
```

<a id="sym-250246"></a>

## FGenerateCardsGeometryNode::Evaluate

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/GenerateCardsGeometryNode.cpp, строка 26 · function

```
void FGenerateCardsGeometryNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 26–144

```
28 Если (Out->IsA<FManagedArrayCollection>(&Collection) || Out->IsA<TArray<FGroomCardsSettings>>(&CardsSettings))
30   Объявляет — TArray<FGroomCardsSettings> OutputSettings = GetValue<TArray<FGroomCardsSettings>>(Context, &CardsSettings);
31   Перебор — for(FGroomCardsSettings& LODSettings : OutputSettings)
34     Если (TObjectPtr<UHairCardGeneratorPluginSettings> GenerationSettings = LODSettings.GenerationSettings)
36       Перебор — for(const FCardsGeometrySettings& OverideSettings : GeometrySettings)
38         Перебор — for(TObjectPtr<UHairCardGeneratorGroupSettings> FilterSettings : GenerationSettings->GetFilterGroupSettings())
40           Если (FilterSettings.Get())
42             Если ((OverideSettings.FilterName != NAME_None && FilterSettings->GetFilterName() == OverideSettings.FilterName) || OverideSettings.FilterName == NAME_None)
44               Записывает в FilterSettings->TargetTriangleCount значение OverideSettings.NumTriangles
51   Если (Out->IsA<TArray<FGroomCardsSettings>>(&CardsSettings))
53     Вызывает SetValue(Context, MoveTemp(OutputSettings), &CardsSettings)
55   Иначе
55     Если (Out->IsA<FManagedArrayCollection>(&Collection))
57       Объявляет — FManagedArrayCollection GeometryCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
59       Перебор — for(FGroomCardsSettings& LODSettings : OutputSettings)
61         Если (TObjectPtr<UHairCardGeneratorPluginSettings> GenerationSettings = LODSettings.GenerationSettings)
63           Если (FHairCardGeneratorUtils::LoadGenerationSettings(GenerationSettings))
65             Объявляет — TArray<FIntVector3> ClumpsFaces;
66             Объявляет — TArray<FVector3f> ClumpsVertices;
67             Объявляет — TArray<int32> CardIndices;
68             Объявляет — int32 GlobalVertexOffset = 0;
69             Объявляет — int32 GlobalCardIndex = 0;
71             Объявляет — bool bHasGeometry = FHairCardGeneratorUtils::RunCardsGeneration(GenerationSettings, LODSettings.PipelineFlags, [&ClumpsFaces, &ClumpsVertices, &CardIndices, &GlobalVertexOffset, &GlobalCardIndex] (const TObjectPtr<const UHairCardGeneratorPluginSettings>& GenerationSettings, const int32 FilterIndex, const uint8 GenFlags) { FHairCardGeomData GeomData; FHairCardMeshData MeshData; int32 CardCount = 0; if(!FHairCardGeneratorUtils::GenerateCardsGeometry(GenerationSettings, FilterIndex, GenFlags, GeomData, MeshData, CardCount)) return false; for (int32 c = 0; c < CardCount; ++c) { const int32 v0 = MeshData.CardVertOffsets[c]; const int32 vc = MeshData.CardVertCounts[c]; const int32 f0 = MeshData.CardFaceOffsets[c]; const int32 fc = MeshData.CardFaceCounts[c]; for (int32 j = 0; j < vc; ++j) { const int32 Base = (v0 + j) * 3; ClumpsVertices.Add(FVector3f(MeshData.Verts[Base], MeshData.Verts[Base+1], MeshData.Verts[Base+2])); CardIndices.Add(GlobalCardIndex); } // Face indices are card-local (0..vc-1); add GlobalVertexOffset for collection indices for (int32 j = 0; j < fc; ++j) { const int32 Base = (f0 + j) * 3; ClumpsFaces.Add(FIntVector3( MeshData.Faces[Base] + GlobalVertexOffset, MeshData.Faces[Base + 1] + GlobalVertexOffset, MeshData.Faces[Base + 2] + GlobalVertexOffset)); } GlobalVertexOffset += vc; ++GlobalCardIndex; } return true; }, false);
109             Если (bHasGeometry)
112               Объявляет — FString CardsVerticesLODGroup = CardsVerticesGroup.ToString();
113               Вызывает CardsVerticesLODGroup.AppendInt(GenerationSettings->GetLODIndex())
115               Объявляет — FString CardsFacesLODGroup = CardsFacesGroup.ToString();
116               Вызывает CardsFacesLODGroup.AppendInt(GenerationSettings->GetLODIndex())
118               Объявляет — TManagedArray<FVector3f>& VertexClumpPositions = GeometryCollection.AddAttribute<FVector3f>(VertexClumpPositionsAttribute, FName(CardsVerticesLODGroup));
119               Объявляет — TManagedArray<FIntVector3>& FaceVertexIndices = GeometryCollection.AddAttribute<FIntVector3>(FaceVertexIndicesAttribute, FName(CardsFacesLODGroup));
120               Объявляет — TManagedArray<int32>& VertexCardIndices = GeometryCollection.AddAttribute<int32>(VertexCardIndicesAttribute, FName(CardsVerticesLODGroup));
122               Вызывает GeometryCollection.EmptyGroup(FName(CardsVerticesLODGroup))
123               Вызывает GeometryCollection.AddElements(ClumpsVertices.Num(), FName(CardsVerticesLODGroup))
125               Вызывает GeometryCollection.EmptyGroup(FName(CardsFacesLODGroup))
126               Вызывает GeometryCollection.AddElements(ClumpsFaces.Num(), FName(CardsFacesLODGroup))
128               Цикл — for(int32 VertexIndex = 0, NumVertices = ClumpsVertices.Num(); VertexIndex < NumVertices; ++VertexIndex)
130                 Записывает в VertexClumpPositions[VertexIndex] значение ClumpsVertices[VertexIndex]
131                 Записывает в VertexCardIndices[VertexIndex] значение CardIndices[VertexIndex]
133               Цикл — for(int32 FaceIndex = 0, NumFaces = ClumpsFaces.Num(); FaceIndex < NumFaces; ++FaceIndex)
135                 Записывает в FaceVertexIndices[FaceIndex] значение ClumpsFaces[FaceIndex]
141       Вызывает SetValue(Context, MoveTemp(GeometryCollection), &Collection)
```

<a id="sym-250247"></a>

## FGenerateCardsGeometryNode::Evaluate::__anonfdec84d20102

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/GenerateCardsGeometryNode.cpp, строка 74 · function

```
FGenerateCardsGeometryNode::Evaluate::__anonfdec84d20102(const TObjectPtr<const UHairCardGeneratorPluginSettings>& GenerationSettings, const int32 FilterIndex, const uint8 GenFlags)
```

Лямбда AST · строки 74–107

```
72 Захват лямбды — [&ClumpsFaces, &ClumpsVertices, &CardIndices, &GlobalVertexOffset, &GlobalCardIndex]
75 Объявляет — FHairCardGeomData GeomData;
76 Объявляет — FHairCardMeshData MeshData;
77 Объявляет — int32 CardCount = 0;
78 Если (!FHairCardGeneratorUtils::GenerateCardsGeometry(GenerationSettings, FilterIndex, GenFlags, GeomData, MeshData, CardCount))
79   Возвращает false
81 Цикл — for (int32 c = 0; c < CardCount; ++c)
83   Объявляет — const int32 v0 = MeshData.CardVertOffsets[c];
84   Объявляет — const int32 vc = MeshData.CardVertCounts[c];
85   Объявляет — const int32 f0 = MeshData.CardFaceOffsets[c];
86   Объявляет — const int32 fc = MeshData.CardFaceCounts[c];
88   Цикл — for (int32 j = 0; j < vc; ++j)
90     Объявляет — const int32 Base = (v0 + j) * 3;
91     Вызывает ClumpsVertices.Add(FVector3f(MeshData.Verts[Base], MeshData.Verts[Base+1], MeshData.Verts[Base+2]))
92     Вызывает CardIndices.Add(GlobalCardIndex)
95   Цикл — for (int32 j = 0; j < fc; ++j)
97     Объявляет — const int32 Base = (f0 + j) * 3;
98     Вызывает ClumpsFaces.Add(FIntVector3( MeshData.Faces[Base] + GlobalVertexOffset, MeshData.Faces[Base + 1] + GlobalVertexOffset, MeshData.Faces[Base + 2] + GlobalVertexOffset))
103   Обновляет GlobalVertexOffset операцией += с vc
104   Операция — ++GlobalCardIndex
106 Возвращает true
```

<a id="sym-250248"></a>

## FGenerateCardsTexturesNode::FGenerateCardsTexturesNode

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/GenerateCardsTexturesNode.cpp, строка 15 · function

```
FGenerateCardsTexturesNode::FGenerateCardsTexturesNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 15–22

```
16 Инициализирует — : FDataflowNode(InParam, InGuid)
18 Вызывает RegisterInputConnection(&Collection)
19 Вызывает RegisterInputConnection(&CardsSettings)
20 Вызывает RegisterOutputConnection(&Collection, &Collection)
21 Вызывает RegisterOutputConnection(&CardsSettings, &CardsSettings)
```

<a id="sym-250249"></a>

## FGenerateCardsTexturesNode::Evaluate

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/GenerateCardsTexturesNode.cpp, строка 24 · function

```
void FGenerateCardsTexturesNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 24–141

```
26 Если (Out->IsA<FManagedArrayCollection>(&Collection) || Out->IsA<TArray<FGroomCardsSettings>>(&CardsSettings))
28   Объявляет — TArray<FGroomCardsSettings> OutputSettings = GetValue<TArray<FGroomCardsSettings>>(Context, &CardsSettings);
29   Перебор — for(FGroomCardsSettings& LODSettings : OutputSettings)
32     Если (TObjectPtr<UHairCardGeneratorPluginSettings> GenerationSettings = LODSettings.GenerationSettings)
34       Перебор — for(const FCardsTextureSettings& OverideSettings : TextureSettings)
36         Перебор — for(TObjectPtr<UHairCardGeneratorGroupSettings> FilterSettings : GenerationSettings->GetFilterGroupSettings())
38           Если (FilterSettings.Get())
40             Если ((OverideSettings.FilterName != NAME_None && FilterSettings->GetFilterName() == OverideSettings.FilterName) || OverideSettings.FilterName == NAME_None)
42               Записывает в FilterSettings->NumberOfTexturesInAtlas значение OverideSettings.NumTextures
49   Если (Out->IsA<TArray<FGroomCardsSettings>>(&CardsSettings))
51     Вызывает SetValue(Context, MoveTemp(OutputSettings), &CardsSettings)
53   Иначе
53     Если (Out->IsA<FManagedArrayCollection>(&Collection))
55       Объявляет — FManagedArrayCollection GroomCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
57       Перебор — for(FGroomCardsSettings& LODSettings : OutputSettings)
59         Если (TObjectPtr<UHairCardGeneratorPluginSettings> GenerationSettings = LODSettings.GenerationSettings)
61           Если (FHairCardGeneratorUtils::LoadGenerationSettings(GenerationSettings))
64             Объявляет — TArray<FHairCardTextureClusterData> AllClusterData;
65             Объявляет — TArray<int32> CardOffsets;
66             Вызывает CardOffsets.Add(0)
68             Объявляет — bool bHasTextures = FHairCardGeneratorUtils::RunCardsGeneration(GenerationSettings, LODSettings.PipelineFlags, [&AllClusterData, &CardOffsets](const TObjectPtr<const UHairCardGeneratorPluginSettings>& GenerationSettings, const int32 FilterIndex, const uint8 GenFlags) { FHairCardTextureClusterData ClusterData; if(!FHairCardGeneratorUtils::GenerateCardsTexturesClusters(GenerationSettings, FilterIndex, GenFlags, ClusterData)) return false; CardOffsets.Add(CardOffsets.Last() + ClusterData.ClustersLabel.Num()); AllClusterData.Add(MoveTemp(ClusterData)); return true; }, false);
79             Если (bHasTextures)
81               Объявляет — FHairCardAtlasLayoutData LayoutData;
82               Объявляет — FHairCardAtlasUVData AtlasUVData;
83               Если (FHairCardGeneratorUtils::GenerateTexturesLayoutAndAtlases(GenerationSettings, LODSettings.PipelineFlags, LayoutData, AtlasUVData))
87                 Объявляет — TArray<int32> CardsTextures;
88                 Цикл — for(int32 Gid = 0; Gid < AllClusterData.Num(); ++Gid)
90                   Объявляет — const FHairCardTextureClusterData& CD = AllClusterData[Gid];
91                   Объявляет — const int32 CardOffset = CardOffsets[Gid];
92                   Объявляет — const int32 NumClusters = CD.ClustersCenterId.Num();
93                   Перебор — for(const int32 ClusterIdx : CD.ClustersLabel)
95                     Вызывает CardsTextures.Add((ClusterIdx >= 0 && ClusterIdx < NumClusters) ? CD.ClustersCenterId[ClusterIdx] + CardOffset : INDEX_NONE)
102                 Объявляет — TArray<FVector2f> VertexUVs;
103                 Вызывает VertexUVs.Reserve(AtlasUVData.VertexUvs.Num() / 2)
104                 Цикл — for(int32 i = 0; i < AtlasUVData.VertexUvs.Num(); i += 2)
106                   Вызывает VertexUVs.Add(FVector2f(AtlasUVData.VertexUvs[i], AtlasUVData.VertexUvs[i + 1]))
109                 Объявляет — FString CardsObjectsLODGroup = CardsObjectsGroup.ToString();
110                 Вызывает CardsObjectsLODGroup.AppendInt(GenerationSettings->GetLODIndex())
112                 Объявляет — FString CardsVerticesLODGroup = FGenerateCardsGeometryNode::CardsVerticesGroup.ToString();
113                 Вызывает CardsVerticesLODGroup.AppendInt(GenerationSettings->GetLODIndex())
115                 Объявляет — TManagedArray<int32>& ObjectTextureIndices = GroomCollection.AddAttribute<int32>(ObjectTextureIndicesAttribute, FName(CardsObjectsLODGroup));
116                 Объявляет — TManagedArray<FVector2f>& VertexTextureUvs = GroomCollection.AddAttribute<FVector2f>(VertexTextureUVsAttribute, FName(CardsVerticesLODGroup));
118                 Вызывает GroomCollection.EmptyGroup(FName(CardsObjectsLODGroup))
119                 Вызывает GroomCollection.AddElements(CardsTextures.Num(), FName(CardsObjectsLODGroup))
121                 Цикл — for(int32 CardIndex = 0, NumCards = CardsTextures.Num(); CardIndex < NumCards; ++CardIndex)
123                   Записывает в ObjectTextureIndices[CardIndex] значение CardsTextures[CardIndex]
126                 Если (VertexUVs.Num() == VertexTextureUvs.Num())
128                   Цикл — for(int32 VertexIndex = 0, NumVertices = VertexUVs.Num(); VertexIndex < NumVertices; ++VertexIndex)
130                     Записывает в VertexTextureUvs[VertexIndex] значение VertexUVs[VertexIndex]
138       Вызывает SetValue(Context, MoveTemp(GroomCollection), &Collection)
```

<a id="sym-250250"></a>

## FGenerateCardsTexturesNode::Evaluate::__anonf283214a0102

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/GenerateCardsTexturesNode.cpp, строка 70 · function

```
FGenerateCardsTexturesNode::Evaluate::__anonf283214a0102(const TObjectPtr<const UHairCardGeneratorPluginSettings>& GenerationSettings, const int32 FilterIndex, const uint8 GenFlags)
```

Лямбда AST · строки 70–77

```
69 Захват лямбды — [&AllClusterData, &CardOffsets]
71 Объявляет — FHairCardTextureClusterData ClusterData;
72 Если (!FHairCardGeneratorUtils::GenerateCardsTexturesClusters(GenerationSettings, FilterIndex, GenFlags, ClusterData))
73   Возвращает false
74 Вызывает CardOffsets.Add(CardOffsets.Last() + ClusterData.ClustersLabel.Num())
75 Вызывает AllClusterData.Add(MoveTemp(ClusterData))
76 Возвращает true
```

<a id="sym-250251"></a>

## UE::CardGen::Private::BuildGeometryCollection

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 37 · function

```
void UE::CardGen::Private::BuildGeometryCollection(const TArray<FVector3f> & InVertexPosisions,const TArray<FVector3f> & InVertexNormals,const TArray<FIntVector3> & InFaceIndices,const TArray<FLinearColor> & InVertexColors,const FName & GeometryName,Geometry::FDynamicMesh3 & DynamicMesh)
```

AST · строки 37–120

```
40 Объявляет — FGeometryCollection GeometryCollection;
43 Вызывает GeometryCollection.EmptyGroup(FGeometryCollection::TransformGroup)
44 Вызывает GeometryCollection.AddElements(1, FGeometryCollection::TransformGroup)
47 Вызывает GeometryCollection.EmptyGroup(FGeometryCollection::GeometryGroup)
48 Вызывает GeometryCollection.AddElements(1, FGeometryCollection::GeometryGroup)
51 Вызывает GeometryCollection.EmptyGroup(FGeometryCollection::VerticesGroup)
52 Вызывает GeometryCollection.AddElements(InVertexPosisions.Num(), FGeometryCollection::VerticesGroup)
55 Вызывает GeometryCollection.EmptyGroup(FGeometryCollection::FacesGroup)
56 Вызывает GeometryCollection.AddElements(InFaceIndices.Num(), FGeometryCollection::FacesGroup)
59 Вызывает GeometryCollection.EmptyGroup(FGeometryCollection::MaterialGroup)
62 Объявляет — TManagedArray<FVector3f>& VertexPositions = GeometryCollection.ModifyAttribute<FVector3f>(FGeometryCollection::VertexPositionAttribute, FGeometryCollection::VerticesGroup);
63 Объявляет — TManagedArray<FVector3f>& VertexNormals = GeometryCollection.ModifyAttribute<FVector3f>(FGeometryCollection::VertexNormalAttribute, FGeometryCollection::VerticesGroup);
64 Объявляет — TManagedArray<FVector3f>& VertexTangentU = GeometryCollection.ModifyAttribute<FVector3f>(FGeometryCollection::VertexTangentUAttribute, FGeometryCollection::VerticesGroup);
65 Объявляет — TManagedArray<FVector3f>& VertexTangentV = GeometryCollection.ModifyAttribute<FVector3f>(FGeometryCollection::VertexTangentVAttribute, FGeometryCollection::VerticesGroup);
66 Объявляет — TManagedArray<FLinearColor>& VertexColors = GeometryCollection.ModifyAttribute<FLinearColor>(FGeometryCollection::ColorAttribute, FGeometryCollection::VerticesGroup);
67 Объявляет — TManagedArray<int32>& VertexTransforms = GeometryCollection.ModifyAttribute<int32>(FGeometryCollection::VertexBoneMapAttribute, FGeometryCollection::VerticesGroup);
70 Объявляет — TManagedArray<FIntVector>& FaceIndices = GeometryCollection.ModifyAttribute<FIntVector>(FGeometryCollection::FaceIndicesAttribute, FGeometryCollection::FacesGroup);
71 Объявляет — TManagedArray<bool>& FaceVisibles = GeometryCollection.ModifyAttribute<bool>(FGeometryCollection::FaceVisibleAttribute, FGeometryCollection::FacesGroup);
74 Объявляет — TManagedArray<int32>& TransformIndex = GeometryCollection.ModifyAttribute<int32>(FGeometryCollection::TransformIndexAttribute, FGeometryCollection::GeometryGroup);
75 Объявляет — TManagedArray<FBox>& BoundingBox = GeometryCollection.ModifyAttribute<FBox>(FGeometryCollection::BoundingBoxAttribute, FGeometryCollection::GeometryGroup);
76 Объявляет — TManagedArray<int32>& VertexStart = GeometryCollection.ModifyAttribute<int32>(FGeometryCollection::VertexStartAttribute, FGeometryCollection::GeometryGroup);
77 Объявляет — TManagedArray<int32>& VertexCount = GeometryCollection.ModifyAttribute<int32>(FGeometryCollection::VertexCountAttribute, FGeometryCollection::GeometryGroup);
78 Объявляет — TManagedArray<int32>& FaceStart = GeometryCollection.ModifyAttribute<int32>(FGeometryCollection::FaceStartAttribute, FGeometryCollection::GeometryGroup);
79 Объявляет — TManagedArray<int32>& FaceCount = GeometryCollection.ModifyAttribute<int32>(FGeometryCollection::FaceCountAttribute, FGeometryCollection::GeometryGroup);
82 Объявляет — TManagedArray<int32>& BoneGeometry = GeometryCollection.ModifyAttribute<int32>(FTransformCollection::GeometryIndexAttribute, FTransformCollection::TransformGroup);
83 Объявляет — TManagedArray<FTransform3f>& BoneTransforms = GeometryCollection.ModifyAttribute<FTransform3f>(FTransformCollection::TransformAttribute, FTransformCollection::TransformGroup);
84 Объявляет — TManagedArray<FString>& BoneNames = GeometryCollection.ModifyAttribute<FString>(FTransformCollection::BoneNameAttribute, FTransformCollection::TransformGroup);
85 Объявляет — TManagedArray<int32>& BoneParent = GeometryCollection.ModifyAttribute<int32>(FTransformCollection::ParentAttribute, FTransformCollection::TransformGroup);
87 Вызывает VertexTangentU.Fill(FVector3f::Zero())
88 Вызывает VertexTangentV.Fill(FVector3f::Zero())
89 Вызывает VertexTransforms.Fill(0)
90 Вызывает FaceVisibles.Fill(true)
92 Записывает в VertexNormals значение InVertexNormals
93 Записывает в VertexPositions значение InVertexPosisions
94 Записывает в VertexColors значение InVertexColors
95 Записывает в FaceIndices значение InFaceIndices
97 Записывает в BoundingBox[0] значение FBox(ForceInitToZero)
98 Записывает в TransformIndex[0] значение 0
99 Записывает в BoneGeometry[0] значение 0
100 Записывает в BoneTransforms[0] значение FTransform3f::Identity
101 Записывает в BoneParent[0] значение INDEX_NONE
102 Записывает в BoneNames[0] значение GeometryName.ToString()
103 Записывает в VertexStart[0] значение 0
104 Записывает в FaceStart[0] значение 0
105 Записывает в VertexCount[0] значение InVertexPosisions.Num()
106 Записывает в FaceCount[0] значение InFaceIndices.Num()
108 Цикл — for(int32 VertexIndex = 0; VertexIndex < InVertexPosisions.Num(); ++VertexIndex)
110   Обновляет BoundingBox[0] операцией += с FVector(VertexPositions[VertexIndex])
112 Объявляет — TArray<int32> TransformIndices;
113 Вызывает TransformIndices.Add(0)
115 Объявляет — TArrayView<const int32> TransformIndicesView = MakeArrayView(TransformIndices);
116 Объявляет — TArrayView<const FTransform3f> BoneTransformsView = MakeArrayView(BoneTransforms.GetConstArray());
118 Объявляет — FTransform UnusedTransform;
119 Вызывает ::ConvertGeometryCollectionToDynamicMesh(DynamicMesh, UnusedTransform, false, GeometryCollection, true, BoneTransformsView, true, TransformIndicesView)
```

<a id="sym-250252"></a>

## UE::CardGen::Private::AddMeshComponents

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 122 · function

```
void UE::CardGen::Private::AddMeshComponents(TArray<Geometry::FDynamicMesh3> & DynamicMeshes,Dataflow::FRenderableComponents & OutComponents,const TArray<TArray<int32>> & FilterTransforms)
```

AST · строки 122–173

```
124 Если (!FilterTransforms.IsEmpty())
126   Перебор — for(const TArray<int32>& TransformsIndices : FilterTransforms)
128     Если (!TransformsIndices.IsEmpty())
130       Объявляет — int32 TransformIndex = TransformsIndices[0];
131       Если (UDynamicMeshComponent* FilterComponent = OutComponents.AddNewComponent<UDynamicMeshComponent>())
133         Если (DynamicMeshes[TransformIndex].VertexCount() > 0)
135           Вызывает FilterComponent->SetMesh(MoveTemp(DynamicMeshes[TransformIndex]))
136           Вызывает FilterComponent->SetOverrideRenderMaterial(Dataflow::Rendering::GetVertexMaterial())
137           Вызывает FilterComponent->SetCastShadow(false)
140         Цикл — for (int32 LocalIndex = 1; LocalIndex < TransformsIndices.Num(); ++LocalIndex)
142           Записывает в TransformIndex значение TransformsIndices[LocalIndex]
143           Если (DynamicMeshes[TransformIndex].VertexCount() > 0)
145             Если (UDynamicMeshComponent* Component = OutComponents.AddNewComponent<UDynamicMeshComponent>(NAME_None, FilterComponent))
147               Вызывает Component->SetupAttachment(FilterComponent)
148               Вызывает Component->SetMesh(MoveTemp(DynamicMeshes[TransformIndex]))
149               Вызывает Component->SetOverrideRenderMaterial(Dataflow::Rendering::GetVertexMaterial())
150               Вызывает Component->SetCastShadow(false)
158 Иначе
160   Цикл — for (int32 TransformIndex = 0; TransformIndex < DynamicMeshes.Num(); ++TransformIndex)
162     Если (DynamicMeshes[TransformIndex].VertexCount() > 0)
164       Если (UDynamicMeshComponent* Component = OutComponents.AddNewComponent<UDynamicMeshComponent>())
166         Вызывает Component->SetMesh(MoveTemp(DynamicMeshes[TransformIndex]))
167         Вызывает Component->SetOverrideRenderMaterial(Dataflow::Rendering::GetVertexMaterial())
168         Вызывает Component->SetCastShadow(false)
```

<a id="sym-250253"></a>

## UE::CardGen::Private::CountClumpsAndFilters

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 175 · function

```
void UE::CardGen::Private::CountClumpsAndFilters(const TArray<int32> & CurveClumpIndices,const TArray<int32> & CurveFilterIndices,TArray<TArray<int32>> & FilterClumpIndices,TArray<TArray<int32>> & ClumpCurveIndices,int32 & NumClumps,int32 & NumFilters)
```

AST · строки 175–213

```
178 Цикл — for(int32 CurveIndex = 0, NumCurves = CurveClumpIndices.Num(); CurveIndex < NumCurves; ++CurveIndex)
180   Записывает в NumClumps значение FMath::Max(NumClumps, CurveClumpIndices[CurveIndex])
181   Записывает в NumFilters значение FMath::Max(NumFilters, CurveFilterIndices[CurveIndex])
183 Операция — ++NumClumps
184 Операция — ++NumFilters
186 Вызывает ClumpCurveIndices.SetNum(NumClumps)
187 Вызывает FilterClumpIndices.SetNum(NumFilters)
190 Цикл — for(int32 CurveIndex = 0, NumCurves = CurveClumpIndices.Num(); CurveIndex < NumCurves; ++CurveIndex)
192   Объявляет — const int32 ClumpIndex = CurveClumpIndices[CurveIndex];
193   Если ((ClumpIndex >= 0) && ClumpCurveIndices.IsValidIndex(ClumpIndex))
195     Вызывает ClumpCurveIndices[ClumpIndex].Add(CurveIndex)
198 Цикл — for(int32 ClumpIndex = 0; ClumpIndex < NumClumps; ++ClumpIndex)
200   Если (!ClumpCurveIndices[ClumpIndex].IsEmpty())
202     Объявляет — const int32 CurveIndex = ClumpCurveIndices[ClumpIndex].Last();
203     Если (CurveFilterIndices.IsValidIndex(CurveIndex))
205       Объявляет — const int32 FilterIndex = CurveFilterIndices[CurveIndex];
206       Если (FilterClumpIndices.IsValidIndex(FilterIndex))
208         Вызывает FilterClumpIndices[FilterIndex].Add(ClumpIndex)
```

<a id="sym-250254"></a>

## UE::CardGen::Private::BuildCardsGeometry

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 215 · function

```
void UE::CardGen::Private::BuildCardsGeometry(const FManagedArrayCollection & Collection,TArray<TArray<FVector3f>> & VertexPositions,TArray<TArray<FVector3f>> & VertexNormals,TArray<TArray<FIntVector3>> & FaceVertices)
```

AST · строки 215–300

```
217 Объявляет — FString CardsVerticesLODGroup = FGenerateCardsGeometryNode::CardsVerticesGroup.ToString();
218 Вызывает CardsVerticesLODGroup.AppendInt(GGroomDataflowCardsLod)
220 Объявляет — FString CardsFacesLODGroup = FGenerateCardsGeometryNode::CardsFacesGroup.ToString();
221 Вызывает CardsFacesLODGroup.AppendInt(GGroomDataflowCardsLod)
223 Если (Collection.HasAttribute(FGenerateCardsGeometryNode::VertexClumpPositionsAttribute, FName(CardsVerticesLODGroup)) && Collection.HasAttribute(FGenerateCardsGeometryNode::FaceVertexIndicesAttribute, FName(CardsFacesLODGroup)) && Collection.HasAttribute(FGenerateCardsGeometryNode::VertexCardIndicesAttribute, FName(CardsVerticesLODGroup)))
227   Объявляет — const TManagedArray<FVector3f>& VertexGlobalPositions = Collection.GetAttribute<FVector3f>( FGenerateCardsGeometryNode::VertexClumpPositionsAttribute, FName(CardsVerticesLODGroup));
230   Объявляет — const TManagedArray<FIntVector3>& FaceGlobalVertices = Collection.GetAttribute<FIntVector3>( FGenerateCardsGeometryNode::FaceVertexIndicesAttribute, FName(CardsFacesLODGroup));
233   Объявляет — const TManagedArray<int32>& VertexCardIndices = Collection.GetAttribute<int32>( FGenerateCardsGeometryNode::VertexCardIndicesAttribute, FName(CardsVerticesLODGroup));
236   Объявляет — int32 NumCards = 0;
237   Перебор — for(const int32& CardIndex : VertexCardIndices.GetConstArray())
239     Записывает в NumCards значение FMath::Max(NumCards, CardIndex)
241   Операция — ++NumCards
243   Объявляет — TArray<TArray<int32>> CardVertexIndices;
244   Объявляет — TArray<TArray<int32>> CardFaceIndices;
245   Объявляет — TArray<int32> VertexLocalIndices;
247   Вызывает CardVertexIndices.SetNum(NumCards)
248   Вызывает CardFaceIndices.SetNum(NumCards)
249   Вызывает VertexLocalIndices.SetNum(VertexCardIndices.Num())
251   Цикл — for (int32 VertexIndex = 0, NumVertices = VertexCardIndices.Num(); VertexIndex < NumVertices; ++VertexIndex)
253     Записывает в VertexLocalIndices[VertexIndex] значение CardVertexIndices[VertexCardIndices[VertexIndex]].Num()
254     Вызывает CardVertexIndices[VertexCardIndices[VertexIndex]].Add(VertexIndex)
257   Цикл — for (int32 FaceIndex = 0, NumFaces = FaceGlobalVertices.Num(); FaceIndex < NumFaces; ++FaceIndex)
259     Вызывает CardFaceIndices[VertexCardIndices[FaceGlobalVertices[FaceIndex][0]]].Add(FaceIndex)
261   Вызывает VertexPositions.SetNum(NumCards)
262   Вызывает VertexNormals.SetNum(NumCards)
263   Вызывает FaceVertices.SetNum(NumCards)
264   Цикл — for(int32 CardIndex = 0; CardIndex < NumCards; ++CardIndex)
266     Объявляет — TArray<int32> VertexNumFaces;
268     Вызывает VertexPositions[CardIndex].Init(FVector3f::Zero(), CardVertexIndices[CardIndex].Num())
269     Вызывает VertexNormals[CardIndex].Init(FVector3f::Zero(), CardVertexIndices[CardIndex].Num())
270     Вызывает VertexNumFaces.Init(0, CardVertexIndices[CardIndex].Num())
271     Вызывает FaceVertices[CardIndex].Init(FIntVector::ZeroValue, CardFaceIndices[CardIndex].Num())
273     Цикл — for (int32 FaceIndex = 0, NumFaces = CardFaceIndices[CardIndex].Num(); FaceIndex < NumFaces; ++FaceIndex)
275       Объявляет — const FIntVector3 GlobalVertices = FaceGlobalVertices[CardFaceIndices[CardIndex][FaceIndex]];
276       Записывает в FaceVertices[CardIndex][FaceIndex] значение FIntVector(VertexLocalIndices[GlobalVertices[0]], VertexLocalIndices[GlobalVertices[1]], VertexLocalIndices[GlobalVertices[2]])
278       Объявляет — const FVector3f FaceNormal = (VertexGlobalPositions[GlobalVertices[2]] - VertexGlobalPositions[GlobalVertices[0]]).Cross( VertexGlobalPositions[GlobalVertices[1]] - VertexGlobalPositions[GlobalVertices[0]]).GetSafeNormal();
281       Обновляет VertexNormals[CardIndex][FaceVertices[CardIndex][FaceIndex][0]] операцией += с FaceNormal
282       Обновляет VertexNormals[CardIndex][FaceVertices[CardIndex][FaceIndex][1]] операцией += с FaceNormal
283       Обновляет VertexNormals[CardIndex][FaceVertices[CardIndex][FaceIndex][2]] операцией += с FaceNormal
285       Операция — VertexNumFaces[FaceVertices[CardIndex][FaceIndex][0]]++
286       Операция — VertexNumFaces[FaceVertices[CardIndex][FaceIndex][1]]++
287       Операция — VertexNumFaces[FaceVertices[CardIndex][FaceIndex][2]]++
290     Цикл — for (int32 VertexIndex = 0, NumVertices = CardVertexIndices[CardIndex].Num(); VertexIndex < NumVertices; ++VertexIndex)
292       Если (VertexNumFaces[VertexIndex] > 0)
294         Обновляет VertexNormals[CardIndex][VertexIndex] операцией /= с VertexNumFaces[VertexIndex]
296       Записывает в VertexPositions[CardIndex][VertexIndex] значение VertexGlobalPositions[CardVertexIndices[CardIndex][VertexIndex]]
```

<a id="sym-250255"></a>

## UE::CardGen::Private::FGeometryCollectionCardsClumpsRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 304 · prototype

```
UE::CardGen::Private::FGeometryCollectionCardsClumpsRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FManagedArrayCollection,Collection)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-250256"></a>

## UE::CardGen::Private::FGeometryCollectionCardsClumpsRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 305 · prototype

```
UE::CardGen::Private::FGeometryCollectionCardsClumpsRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(CardsClumps)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-250257"></a>

## UE::CardGen::Private::FGeometryCollectionCardsClumpsRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 306 · prototype

```
UE::CardGen::Private::FGeometryCollectionCardsClumpsRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(UE::Dataflow::FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-250258"></a>

## UE::CardGen::Private::FGeometryCollectionCardsClumpsRenderableType::CanRender

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 308 · function

```
bool UE::CardGen::Private::FGeometryCollectionCardsClumpsRenderableType::CanRender(const Dataflow::FRenderableTypeInstance & Instance) const
```

AST · строки 308–312

```
310 Объявляет — const FManagedArrayCollection& Collection = GetCollection(Instance);
311 Возвращает Collection.HasGroup(FGeometryCollection::GeometryGroup)
```

<a id="sym-250259"></a>

## UE::CardGen::Private::FGeometryCollectionCardsClumpsRenderableType::GetPrimitiveComponents

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 314 · function

```
void UE::CardGen::Private::FGeometryCollectionCardsClumpsRenderableType::GetPrimitiveComponents(const Dataflow::FRenderableTypeInstance & Instance,Dataflow::FRenderableComponents & OutComponents) const
```

AST · строки 314–534

```
316 Объявляет — TArray<Geometry::FDynamicMesh3> DynamicMeshes;
318 Объявляет — TArray<TArray<int32>> FilterClumpIndices;
319 Объявляет — TArray<TArray<int32>> ClumpCurveIndices;
321 Объявляет — const FManagedArrayCollection& Collection = GetCollection(Instance);
323 Объявляет — FString ClumpIndicesLOD = FGenerateCardsClumpsNode::CurveClumpIndicesAttribute.ToString();
324 Вызывает ClumpIndicesLOD.AppendInt(GGroomDataflowCardsLod)
326 Объявляет — FString FilterIndicesLOD = FGenerateCardsClumpsNode::CurveFilterIndicesAttribute.ToString();
327 Вызывает FilterIndicesLOD.AppendInt(GGroomDataflowCardsLod)
329 Если (Collection.HasAttribute(FName(ClumpIndicesLOD), GeometryCollection::Facades::FCollectionCurveGeometryFacade::CurvesGroup) && Collection.HasAttribute(FName(FilterIndicesLOD), GeometryCollection::Facades::FCollectionCurveGeometryFacade::CurvesGroup))
332   Объявляет — const GeometryCollection::Facades::FCollectionCurveGeometryFacade CurvesFacade(Collection);
333   Если (CurvesFacade.IsValid())
335     Объявляет — const TManagedArray<int32>& CurveClumpIndices = Collection.GetAttribute<int32>(FName(ClumpIndicesLOD), GeometryCollection::Facades::FCollectionCurveGeometryFacade::CurvesGroup);
336     Объявляет — const TManagedArray<int32>& CurveFilterIndices = Collection.GetAttribute<int32>(FName(FilterIndicesLOD), GeometryCollection::Facades::FCollectionCurveGeometryFacade::CurvesGroup);
338     Объявляет — int32 NumClumps = 0, NumFilters = 0;
339     Вызывает CountClumpsAndFilters(CurveClumpIndices.GetConstArray(), CurveFilterIndices.GetConstArray(), FilterClumpIndices, ClumpCurveIndices, NumClumps, NumFilters)
342     Если (Instance.HasUptoDateCachedValue())
344       Записывает в DynamicMeshes значение Instance.GetCachedValue<TArray<Geometry::FDynamicMesh3>>()
346     Иначе
348       Объявляет — FString NumClumpsLOD = FGenerateCardsClumpsNode::ObjectNumClumpsAttribute.ToString();
349       Вызывает NumClumpsLOD.AppendInt(GGroomDataflowCardsLod)
351       Если (Collection.HasAttribute(FName(NumClumpsLOD), FGeometryCollection::GeometryGroup))
353         Объявляет — TArray<TArray<TArray<FVector>>> ClumpMeshPoints;
354         Объявляет — TArray<TArray<FVector>> ClumpMeshOrigins;
355         Объявляет — TArray<TArray<FQuat>> ClumpMeshRotations;
356         Объявляет — TArray<TArray<FVector>> ClumpMeshExtentsX;
357         Объявляет — TArray<TArray<FVector>> ClumpMeshExtentsY;
359         Вызывает ClumpMeshPoints.SetNum(NumClumps)
360         Вызывает ClumpMeshOrigins.SetNum(NumClumps)
361         Вызывает ClumpMeshRotations.SetNum(NumClumps)
362         Вызывает ClumpMeshExtentsX.SetNum(NumClumps)
363         Вызывает ClumpMeshExtentsY.SetNum(NumClumps)
365         Объявляет — static constexpr const int32 NumMeshes = 10;
366         Объявляет — static constexpr const int32 NumCorners = 8;
367         Объявляет — static constexpr const int32 NumTriangles = 12;
368         Объявляет — static constexpr const float MinExtent = 0.5f;
370         Вызывает DynamicMeshes.SetNum(NumClumps)
371         Цикл — for(int32 ClumpIndex = 0; ClumpIndex < NumClumps; ++ClumpIndex)
374           Вызывает ClumpMeshPoints[ClumpIndex].SetNum(NumMeshes+1)
375           Перебор — for (const int32& CurveIndex : ClumpCurveIndices[ClumpIndex])
377             Если (CurvesFacade.GetCurvePointOffsets().IsValidIndex(CurveIndex) && CurvesFacade.GetCurvePointOffsets().IsValidIndex(CurveIndex - 1))
379               Объявляет — const float PointStart = (CurveIndex > 0) ? CurvesFacade.GetCurvePointOffsets()[CurveIndex - 1] : 0;
380               Объявляет — const float PointEnd = CurvesFacade.GetCurvePointOffsets()[CurveIndex]-1;
382               Если (CurvesFacade.GetPointRestPositions().IsValidIndex(PointStart) && CurvesFacade.GetPointRestPositions().IsValidIndex(PointEnd))
384                 Вызывает ClumpMeshPoints[ClumpIndex][0].Add(FVector(CurvesFacade.GetPointRestPositions()[PointStart]))
385                 Вызывает ClumpMeshPoints[ClumpIndex][NumMeshes].Add(FVector(CurvesFacade.GetPointRestPositions()[PointEnd]))
387                 Цикл — for(int32 MeshIndex = 1; MeshIndex < NumMeshes; ++MeshIndex)
389                   Объявляет — const float PointParam = PointStart + (PointEnd - PointStart) * MeshIndex / NumMeshes;
390                   Объявляет — const int32 ParamIndex = FMath::FloorToInt(PointParam);
391                   Объявляет — const float ParamAlpha = PointParam - ParamIndex;
393                   Если (CurvesFacade.GetPointRestPositions().IsValidIndex(ParamIndex) && CurvesFacade.GetPointRestPositions().IsValidIndex(ParamIndex+1))
395                     Вызывает ClumpMeshPoints[ClumpIndex][MeshIndex].Add(FVector(CurvesFacade.GetPointRestPositions()[ParamIndex] * (1.0 - ParamAlpha) + CurvesFacade.GetPointRestPositions()[ParamIndex+1] * ParamAlpha))
403           Вызывает ClumpMeshOrigins[ClumpIndex].Init(FVector::ZeroVector, NumMeshes + 1)
404           Цикл — for (int32 MeshIndex = 0; MeshIndex < NumMeshes+1; ++MeshIndex)
406             Если (!ClumpMeshPoints[ClumpIndex][MeshIndex].IsEmpty())
408               Перебор — for (const FVector& MeshPoint : ClumpMeshPoints[ClumpIndex][MeshIndex])
410                 Обновляет ClumpMeshOrigins[ClumpIndex][MeshIndex] операцией += с MeshPoint
412               Обновляет ClumpMeshOrigins[ClumpIndex][MeshIndex] операцией /= с ClumpMeshPoints[ClumpIndex][MeshIndex].Num()
416           Объявляет — FVector NextTangent = FVector(0,0,1), PrevTangent = FVector(0, 0, 1);
417           Объявляет — FQuat MeshOrientation = FQuat::Identity;
420           Вызывает ClumpMeshRotations[ClumpIndex].Init(FQuat::Identity, NumMeshes)
421           Цикл — for (int32 MeshIndex = 0; MeshIndex < NumMeshes; ++MeshIndex)
423             Записывает в PrevTangent значение NextTangent
424             Записывает в NextTangent значение (ClumpMeshOrigins[ClumpIndex][MeshIndex+1]-ClumpMeshOrigins[ClumpIndex][MeshIndex]).GetSafeNormal()
426             Записывает в MeshOrientation значение (FQuat::FindBetweenNormals(PrevTangent, NextTangent) * MeshOrientation).GetNormalized()
427             Записывает в ClumpMeshRotations[ClumpIndex][MeshIndex] значение MeshOrientation
431           Вызывает ClumpMeshExtentsX[ClumpIndex].Init(FVector::ZeroVector, NumMeshes + 1)
432           Вызывает ClumpMeshExtentsY[ClumpIndex].Init(FVector::ZeroVector, NumMeshes + 1)
434           Объявляет — float MeshExtent = MinExtent;
435           Цикл — for (int32 MeshIndex = 0; MeshIndex < NumMeshes+1; ++MeshIndex)
437             Записывает в MeshOrientation значение (MeshIndex == NumMeshes) ? ClumpMeshRotations[ClumpIndex][MeshIndex-1] : ClumpMeshRotations[ClumpIndex][MeshIndex]
439             Объявляет — const FVector MeshNormalX = MeshOrientation.GetAxisX();
440             Объявляет — const FVector MeshNormalY = MeshOrientation.GetAxisY();
442             Если (MeshIndex == 0)
444               Объявляет — FVector2d MeshExtents(MinExtent, MinExtent);
445               Перебор — for (const FVector& MeshPoint : ClumpMeshPoints[ClumpIndex][MeshIndex])
447                 Объявляет — const FVector LocalPoint = MeshPoint - ClumpMeshOrigins[ClumpIndex][MeshIndex];
449                 Записывает в MeshExtents[0] значение FMath::Max(MeshExtents[0], FMath::Abs(LocalPoint.Dot(MeshNormalX)))
450                 Записывает в MeshExtents[1] значение FMath::Max(MeshExtents[1], FMath::Abs(LocalPoint.Dot(MeshNormalY)))
452               Записывает в MeshExtent значение FMath::Min(MeshExtents[0], MeshExtents[1])
454             Записывает в ClumpMeshExtentsX[ClumpIndex][MeshIndex] значение MeshNormalX * MeshExtent
455             Записывает в ClumpMeshExtentsY[ClumpIndex][MeshIndex] значение MeshNormalY * MeshExtent
458           Объявляет — TArray<FVector3f> VertexLocalPositions;
459           Объявляет — TArray<FVector3f> VertexLocalNormals;
460           Объявляет — TArray<FIntVector> FaceLocalVertices;
462           Вызывает VertexLocalNormals.Init(FVector3f::ZeroVector, NumMeshes * NumCorners)
463           Вызывает VertexLocalPositions.Reserve(NumMeshes * NumCorners)
464           Вызывает FaceLocalVertices.Reserve(NumMeshes * NumTriangles)
466           Объявляет — int32 VertexOffset = 0;
468           Объявляет — auto AddMeshFace = [&VertexOffset, &FaceLocalVertices, &VertexLocalNormals, &VertexLocalPositions](const int32 VertexIndexA, const int32 VertexIndexB, const int32 VertexIndexC) { FIntVector& FaceIndices = FaceLocalVertices.Add_GetRef(FIntVector(VertexOffset + VertexIndexA, VertexOffset + VertexIndexB, VertexOffset + VertexIndexC)); const FVector3f FaceNormal = ((VertexLocalPositions[FaceIndices[2]] - VertexLocalPositions[FaceIndices[0]]).Cross(VertexLocalPositions[FaceIndices[1]] - VertexLocalPositions[FaceIndices[0]])).GetSafeNormal(); VertexLocalNormals[FaceIndices[0]] += FaceNormal; VertexLocalNormals[FaceIndices[1]] += FaceNormal; VertexLocalNormals[FaceIndices[2]] += FaceNormal; };
477           Цикл — for (int32 MeshIndex = 0; MeshIndex < NumMeshes; ++MeshIndex)
480             Объявляет — FVector3f MeshOrigin = FVector3f(ClumpMeshOrigins[ClumpIndex][MeshIndex]);
481             Объявляет — FVector3f MeshExtentX = FVector3f(ClumpMeshExtentsX[ClumpIndex][MeshIndex]);
482             Объявляет — FVector3f MeshExtentY = FVector3f(ClumpMeshExtentsY[ClumpIndex][MeshIndex]);
484             Вызывает VertexLocalPositions.Add(MeshOrigin - MeshExtentX - MeshExtentY)
485             Вызывает VertexLocalPositions.Add(MeshOrigin + MeshExtentX - MeshExtentY)
486             Вызывает VertexLocalPositions.Add(MeshOrigin + MeshExtentX + MeshExtentY)
487             Вызывает VertexLocalPositions.Add(MeshOrigin - MeshExtentX + MeshExtentY)
489             Записывает в MeshOrigin значение FVector3f(ClumpMeshOrigins[ClumpIndex][MeshIndex+1])
490             Записывает в MeshExtentX значение FVector3f(ClumpMeshExtentsX[ClumpIndex][MeshIndex+1])
491             Записывает в MeshExtentY значение FVector3f(ClumpMeshExtentsY[ClumpIndex][MeshIndex+1])
493             Вызывает VertexLocalPositions.Add(MeshOrigin - MeshExtentX - MeshExtentY)
494             Вызывает VertexLocalPositions.Add(MeshOrigin + MeshExtentX - MeshExtentY)
495             Вызывает VertexLocalPositions.Add(MeshOrigin + MeshExtentX + MeshExtentY)
496             Вызывает VertexLocalPositions.Add(MeshOrigin - MeshExtentX + MeshExtentY)
499             Вызывает AddMeshFace(0, 1, 2)
500             Вызывает AddMeshFace(2, 3, 0)
501             Вызывает AddMeshFace(7, 6, 5)
502             Вызывает AddMeshFace(5, 4, 7)
503             Вызывает AddMeshFace(3, 2, 6)
504             Вызывает AddMeshFace(6, 7, 3)
505             Вызывает AddMeshFace(0, 3, 7)
506             Вызывает AddMeshFace(7, 4, 0)
507             Вызывает AddMeshFace(2, 1, 5)
508             Вызывает AddMeshFace(5, 6, 2)
509             Вызывает AddMeshFace(1, 0, 4)
510             Вызывает AddMeshFace(4, 5, 1)
512             Цикл — for(int32 VertexIndex = 0; VertexIndex < NumCorners; ++VertexIndex)
514               Вызывает VertexLocalNormals[VertexIndex + VertexOffset].Normalize()
516             Обновляет VertexOffset операцией += с NumCorners
519           Объявляет — const FLinearColor GroupColor = FLinearColor::IntToDistinctColor(ClumpIndex, 0.75f, 1.0f, 90.0f);
521           Объявляет — TArray<FLinearColor> VertexLocalColors;
522           Вызывает VertexLocalColors.Init(GroupColor, VertexLocalPositions.Num())
524           Объявляет — const FString GeometryName = TEXT("Groom_Clump_") + FString::FromInt(ClumpIndex);
526           Вызывает BuildGeometryCollection(VertexLocalPositions, VertexLocalNormals, FaceLocalVertices, VertexLocalColors, FName(GeometryName), DynamicMeshes[ClumpIndex])
528         Вызывает Instance.CacheValue(DynamicMeshes)
533 Вызывает AddMeshComponents(DynamicMeshes, OutComponents, FilterClumpIndices)
```

<a id="sym-250260"></a>

## UE::CardGen::Private::FGeometryCollectionCardsClumpsRenderableType::GetPrimitiveComponents::__anon54b60ef60102

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 469 · function

```
UE::CardGen::Private::FGeometryCollectionCardsClumpsRenderableType::GetPrimitiveComponents::__anon54b60ef60102(const int32 VertexIndexA, const int32 VertexIndexB, const int32 VertexIndexC)
```

Лямбда AST · строки 469–476

```
468 Захват лямбды — [&VertexOffset, &FaceLocalVertices, &VertexLocalNormals, &VertexLocalPositions]
470 Объявляет — FIntVector& FaceIndices = FaceLocalVertices.Add_GetRef(FIntVector(VertexOffset + VertexIndexA, VertexOffset + VertexIndexB, VertexOffset + VertexIndexC));
471 Объявляет — const FVector3f FaceNormal = ((VertexLocalPositions[FaceIndices[2]] - VertexLocalPositions[FaceIndices[0]]).Cross(VertexLocalPositions[FaceIndices[1]] - VertexLocalPositions[FaceIndices[0]])).GetSafeNormal();
473 Обновляет VertexLocalNormals[FaceIndices[0]] операцией += с FaceNormal
474 Обновляет VertexLocalNormals[FaceIndices[1]] операцией += с FaceNormal
475 Обновляет VertexLocalNormals[FaceIndices[2]] операцией += с FaceNormal
```

<a id="sym-250261"></a>

## UE::CardGen::Private::FGeometryCollectionCardsGeometryRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 539 · prototype

```
UE::CardGen::Private::FGeometryCollectionCardsGeometryRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FManagedArrayCollection,Collection)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-250262"></a>

## UE::CardGen::Private::FGeometryCollectionCardsGeometryRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 540 · prototype

```
UE::CardGen::Private::FGeometryCollectionCardsGeometryRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(CardsGeometry)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-250263"></a>

## UE::CardGen::Private::FGeometryCollectionCardsGeometryRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 541 · prototype

```
UE::CardGen::Private::FGeometryCollectionCardsGeometryRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(UE::Dataflow::FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-250264"></a>

## UE::CardGen::Private::FGeometryCollectionCardsGeometryRenderableType::CanRender

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 543 · function

```
bool UE::CardGen::Private::FGeometryCollectionCardsGeometryRenderableType::CanRender(const Dataflow::FRenderableTypeInstance & Instance) const
```

AST · строки 543–547

```
545 Объявляет — const FManagedArrayCollection& Collection = GetCollection(Instance);
546 Возвращает Collection.HasGroup(FGeometryCollection::GeometryGroup)
```

<a id="sym-250265"></a>

## UE::CardGen::Private::FGeometryCollectionCardsGeometryRenderableType::GetPrimitiveComponents

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 549 · function

```
void UE::CardGen::Private::FGeometryCollectionCardsGeometryRenderableType::GetPrimitiveComponents(const Dataflow::FRenderableTypeInstance & Instance,Dataflow::FRenderableComponents & OutComponents) const
```

AST · строки 549–584

```
551 Объявляет — TArray<Geometry::FDynamicMesh3> DynamicMeshes;
552 Если (Instance.HasUptoDateCachedValue())
554   Записывает в DynamicMeshes значение Instance.GetCachedValue<TArray<Geometry::FDynamicMesh3>>()
556 Иначе
558   Объявляет — const FManagedArrayCollection& Collection = GetCollection(Instance);
560   Объявляет — TArray<TArray<FVector3f>> VertexPositions, VertexNormals;
561   Объявляет — TArray<TArray<FIntVector3>> FaceVertices;
562   Вызывает BuildCardsGeometry(Collection, VertexPositions, VertexNormals, FaceVertices)
564   Если (VertexPositions.Num() == VertexNormals.Num() && VertexNormals.Num() == FaceVertices.Num())
566     Объявляет — const int32 NumCards = VertexPositions.Num();
568     Вызывает DynamicMeshes.SetNum(NumCards)
569     Цикл — for(int32 CardIndex = 0; CardIndex < NumCards; ++CardIndex)
571       Объявляет — const FLinearColor GroupColor = FLinearColor::IntToDistinctColor(CardIndex, 0.75f, 1.0f, 90.0f);
573       Объявляет — TArray<FLinearColor> VertexColors;
574       Вызывает VertexColors.Init(GroupColor, VertexPositions[CardIndex].Num())
576       Объявляет — const FString GeometryName = TEXT("Groom_Card_") + FString::FromInt(CardIndex);
578       Вызывает BuildGeometryCollection(VertexPositions[CardIndex], VertexNormals[CardIndex], FaceVertices[CardIndex], VertexColors, FName(GeometryName), DynamicMeshes[CardIndex])
580     Вызывает Instance.CacheValue(DynamicMeshes)
583 Вызывает AddMeshComponents(DynamicMeshes, OutComponents, {})
```

<a id="sym-250266"></a>

## UE::CardGen::Private::FGeometryCollectionCardsTextureRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 589 · prototype

```
UE::CardGen::Private::FGeometryCollectionCardsTextureRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FManagedArrayCollection,Collection)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-250267"></a>

## UE::CardGen::Private::FGeometryCollectionCardsTextureRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 590 · prototype

```
UE::CardGen::Private::FGeometryCollectionCardsTextureRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(CardsTexture)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-250268"></a>

## UE::CardGen::Private::FGeometryCollectionCardsTextureRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 591 · prototype

```
UE::CardGen::Private::FGeometryCollectionCardsTextureRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(UE::Dataflow::FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-250269"></a>

## UE::CardGen::Private::FGeometryCollectionCardsTextureRenderableType::CanRender

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 593 · function

```
bool UE::CardGen::Private::FGeometryCollectionCardsTextureRenderableType::CanRender(const Dataflow::FRenderableTypeInstance & Instance) const
```

AST · строки 593–597

```
595 Объявляет — const FManagedArrayCollection& Collection = GetCollection(Instance);
596 Возвращает Collection.HasGroup(FGeometryCollection::GeometryGroup)
```

<a id="sym-250270"></a>

## UE::CardGen::Private::FGeometryCollectionCardsTextureRenderableType::GetPrimitiveComponents

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 599 · function

```
void UE::CardGen::Private::FGeometryCollectionCardsTextureRenderableType::GetPrimitiveComponents(const Dataflow::FRenderableTypeInstance & Instance,Dataflow::FRenderableComponents & OutComponents) const
```

AST · строки 599–668

```
601 Объявляет — TArray<Geometry::FDynamicMesh3> DynamicMeshes;
602 Объявляет — TArray<TArray<int32>> FilterCardsIndices;
603 Если (Instance.HasUptoDateCachedValue())
605   Записывает в DynamicMeshes значение Instance.GetCachedValue<TArray<Geometry::FDynamicMesh3>>()
607 Иначе
609   Объявляет — const FManagedArrayCollection& Collection = GetCollection(Instance);
611   Объявляет — TArray<TArray<FVector3f>> VertexPositions, VertexNormals;
612   Объявляет — TArray<TArray<FIntVector3>> FaceVertices;
613   Вызывает BuildCardsGeometry(Collection, VertexPositions, VertexNormals, FaceVertices)
615   Если (VertexPositions.Num() == VertexNormals.Num() && VertexNormals.Num() == FaceVertices.Num())
617     Объявляет — const int32 NumCards = VertexPositions.Num();
619     Объявляет — FString CardsObjectsLODGroup = FGenerateCardsTexturesNode::CardsObjectsGroup.ToString();
620     Вызывает CardsObjectsLODGroup.AppendInt(GGroomDataflowCardsLod)
622     Если (Collection.HasAttribute(FGenerateCardsTexturesNode::ObjectTextureIndicesAttribute, FName(CardsObjectsLODGroup)))
624       Объявляет — const TManagedArray<int32>& CardsTextureArray = Collection.GetAttribute<int32>( FGenerateCardsTexturesNode::ObjectTextureIndicesAttribute, FName(CardsObjectsLODGroup));
627       Вызывает DynamicMeshes.SetNum(NumCards)
629       Объявляет — TArray<int32> TextureIndices;
630       Вызывает TextureIndices.Init(INDEX_NONE, NumCards)
631       Вызывает FilterCardsIndices.SetNum(NumCards)
633       Объявляет — int32 NumTextures = 0;
634       Цикл — for(int32 CardIndex = 0; CardIndex < NumCards; ++CardIndex)
636         Если (CardsTextureArray.IsValidIndex(CardIndex) && CardsTextureArray[CardIndex] == CardIndex)
638           Записывает в TextureIndices[CardIndex] значение NumTextures
639           Вызывает FilterCardsIndices[NumTextures].Add(CardIndex)
640           Операция — ++NumTextures
643       Вызывает FilterCardsIndices.SetNum(NumTextures)
645       Цикл — for(int32 CardIndex = 0; CardIndex < NumCards; ++CardIndex)
647         Объявляет — const int32 TextureIndex = (CardIndex < CardsTextureArray.Num()) ? CardsTextureArray[CardIndex] : INDEX_NONE;
648         Объявляет — FLinearColor CardColor = (TextureIndex != INDEX_NONE) ? FLinearColor::IntToDistinctColor(TextureIndex, 0.75f, 1.0f, 90.0f) : FLinearColor::Black;
649         Обновляет CardColor операцией *= с (TextureIndex == CardIndex) ? 1.0 : GGroomDataflowCardsAlpha
651         Если (TextureIndex != CardIndex && TextureIndices.IsValidIndex(TextureIndex) && FilterCardsIndices.IsValidIndex(TextureIndices[TextureIndex]))
653           Вызывает FilterCardsIndices[TextureIndices[TextureIndex]].Add(CardIndex)
656         Объявляет — TArray<FLinearColor> VertexColors;
657         Вызывает VertexColors.Init(CardColor, VertexPositions[CardIndex].Num())
659         Объявляет — const FString GeometryName = TEXT("Groom_Texture_") + FString::FromInt(CardIndex);
661         Вызывает BuildGeometryCollection(VertexPositions[CardIndex], VertexNormals[CardIndex], FaceVertices[CardIndex], VertexColors, FName(GeometryName), DynamicMeshes[CardIndex])
663       Вызывает Instance.CacheValue(DynamicMeshes)
667 Вызывает AddMeshComponents(DynamicMeshes, OutComponents, FilterCardsIndices)
```

<a id="sym-250271"></a>

## UE::CardGen::Private::FGeometryCollectionCardsUVsRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 673 · prototype

```
UE::CardGen::Private::FGeometryCollectionCardsUVsRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FManagedArrayCollection,Collection)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-250272"></a>

## UE::CardGen::Private::FGeometryCollectionCardsUVsRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 674 · prototype

```
UE::CardGen::Private::FGeometryCollectionCardsUVsRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(CardsTexture)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-250273"></a>

## UE::CardGen::Private::FGeometryCollectionCardsUVsRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 675 · prototype

```
UE::CardGen::Private::FGeometryCollectionCardsUVsRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(UE::Dataflow::FDataflowConstructionUVViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-250274"></a>

## UE::CardGen::Private::FGeometryCollectionCardsUVsRenderableType::CanRender

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 677 · function

```
bool UE::CardGen::Private::FGeometryCollectionCardsUVsRenderableType::CanRender(const Dataflow::FRenderableTypeInstance & Instance) const
```

AST · строки 677–681

```
679 Объявляет — const FManagedArrayCollection& Collection = GetCollection(Instance);
680 Возвращает Collection.HasGroup(FGeometryCollection::GeometryGroup)
```

<a id="sym-250275"></a>

## UE::CardGen::Private::FGeometryCollectionCardsUVsRenderableType::GetPrimitiveComponents

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 683 · function

```
void UE::CardGen::Private::FGeometryCollectionCardsUVsRenderableType::GetPrimitiveComponents(const Dataflow::FRenderableTypeInstance & Instance,Dataflow::FRenderableComponents & OutComponents) const
```

AST · строки 683–732

```
685 Объявляет — TArray<Geometry::FDynamicMesh3> DynamicMeshes;
686 Если (Instance.HasUptoDateCachedValue())
688   Записывает в DynamicMeshes значение Instance.GetCachedValue<TArray<Geometry::FDynamicMesh3>>()
690 Иначе
692   Объявляет — const FManagedArrayCollection& Collection = GetCollection(Instance);
694   Объявляет — FString CardsVerticesLODGroup = FGenerateCardsGeometryNode::CardsVerticesGroup.ToString();
695   Вызывает CardsVerticesLODGroup.AppendInt(GGroomDataflowCardsLod)
697   Объявляет — FString CardsFacesLODGroup = FGenerateCardsGeometryNode::CardsFacesGroup.ToString();
698   Вызывает CardsFacesLODGroup.AppendInt(GGroomDataflowCardsLod)
700   Если (Collection.HasAttribute(FGenerateCardsTexturesNode::VertexTextureUVsAttribute, FName(CardsVerticesLODGroup)) && Collection.HasAttribute(FGenerateCardsGeometryNode::FaceVertexIndicesAttribute, FName(CardsFacesLODGroup)))
703     Объявляет — const TManagedArray<FVector2f>& VertexUVsArray = Collection.GetAttribute<FVector2f>( FGenerateCardsTexturesNode::VertexTextureUVsAttribute, FName(CardsVerticesLODGroup));
706     Объявляет — const TManagedArray<FIntVector3>& FaceIndicesArray = Collection.GetAttribute<FIntVector3>( FGenerateCardsGeometryNode::FaceVertexIndicesAttribute, FName(CardsFacesLODGroup));
709     Объявляет — TArray<FIntVector> FaceIndices = FaceIndicesArray.GetConstArray();
711     Объявляет — TArray<FVector3f> VertexUVs;
712     Вызывает VertexUVs.Init(FVector3f(0.0, 0.0, 1.0), VertexUVsArray.Num())
714     Цикл — for (int32 VertexIndex = 0; VertexIndex < VertexUVsArray.Num(); ++VertexIndex)
716       Записывает в VertexUVs[VertexIndex] значение FVector3f(VertexUVsArray[VertexIndex][0], VertexUVsArray[VertexIndex][1], 0.0f)
719     Объявляет — TArray<FVector3f> VertexNormals;
720     Вызывает VertexNormals.Init(FVector3f(0.0, 0.0, 1.0), VertexUVs.Num())
722     Объявляет — TArray<FLinearColor> VertexColors;
723     Вызывает VertexColors.Init(FLinearColor(0,0,0,0), VertexUVs.Num())
725     Объявляет — const FString GeometryName = TEXT("Groom_UVs");
727     Вызывает DynamicMeshes.SetNum(1)
728     Вызывает BuildGeometryCollection(VertexUVs, VertexNormals, FaceIndices, VertexColors, FName(GeometryName), DynamicMeshes.Last())
731 Вызывает AddMeshComponents(DynamicMeshes, OutComponents, {})
```

<a id="sym-250276"></a>

## UE::CardGen::Private::RegisterCollectionRenderableTypes

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardDataflowRendering.cpp, строка 735 · function

```
void UE::CardGen::Private::RegisterCollectionRenderableTypes()
```

AST · строки 735–741

```
737 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FGeometryCollectionCardsClumpsRenderableType)
738 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FGeometryCollectionCardsGeometryRenderableType)
739 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FGeometryCollectionCardsTextureRenderableType)
740 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FGeometryCollectionCardsUVsRenderableType)
```

<a id="sym-250277"></a>

## FHairCardGeneratorDataflowModule::StartupModule

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardGeneratorDataflowModule.cpp, строка 16 · function

```
void FHairCardGeneratorDataflowModule::StartupModule()
```

AST · строки 16–28

```
18 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGenerateCardsClumpsNode)
19 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGenerateCardsGeometryNode)
20 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGenerateCardsTexturesNode)
21 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FBuildCardsSettingsNode)
22 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FCardsAssetTerminalNode)
23 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FExtractCardsAttributesNode)
24 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FReportCardsAttributesNode)
26 Вызывает UE::CardGen::Private::RegisterCollectionRenderableTypes()
27 Вызывает UE::Groom::RegisterGroomDataflowTemplate({ "SelectCardsDataflowTemplate", "Cards", "Add a Dataflow with a cards generation.", "/HairCardGenerator/Dataflow/Templates/DF_GroomCardsTemplate.DF_GroomCardsTemplate", false })
```

<a id="sym-250278"></a>

## FHairCardGeneratorDataflowModule::ShutdownModule

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/HairCardGeneratorDataflowModule.cpp, строка 30 · function

```
void FHairCardGeneratorDataflowModule::ShutdownModule()
```

Передаёт управление UE::Groom::UnregisterGroomDataflowTemplate с аргументами "SelectCardsDataflowTemplate". Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает UE::Groom::UnregisterGroomDataflowTemplate("SelectCardsDataflowTemplate")
```

<a id="sym-250279"></a>

## UE::Groom::Private::ExtractGroomAttributes

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/ModifyCardsAttributesNode.cpp, строка 17 · function

```
void UE::Groom::Private::ExtractGroomAttributes(FManagedArrayCollection & GroomCollection,const FHairDescription & HairDescription)
```

AST · строки 17–55

```
19 Объявляет — const GeometryCollection::Facades::FCollectionCurveGeometryFacade GeometryFacade(GroomCollection);
20 Объявляет — GeometryCollection::Facades::FCollectionCurveAttributesFacade AttributesFacade(GroomCollection);
22 Объявляет — const TStrandAttributesConstRef<FName> CardGroupsAttribute = HairDescription.StrandAttributes().GetAttributesRef<FName>(HairAttribute::Strand::GroupCardsName);
24 Если (AttributesFacade.IsValid() && GeometryFacade.IsValid())
26   Объявляет — FHairDescriptionGroups HairDescriptionGroups;
27   Вызывает FGroomBuilder::BuildHairDescriptionGroups(HairDescription, HairDescriptionGroups, false)
29   Объявляет — const int32 NumCurves = GeometryFacade.GetNumCurves();
31   Объявляет — TArray<FName> CardGroups;
32   Вызывает CardGroups.SetNum(NumCurves)
34   Цикл — for(int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
36     Объявляет — const int32 GroupIndex = GeometryFacade.GetCurveGeometryIndices()[CurveIndex];
37     Объявляет — const int32 SourceCurve = GeometryFacade.GetCurveSourceIndices()[CurveIndex] >> 1;
39     Если (HairDescriptionGroups.HairGroups.IsValidIndex(GroupIndex) && CardGroups.IsValidIndex(CurveIndex) && HairDescriptionGroups.HairGroups[GroupIndex].Strands.StrandsCurves.CurvesMapping.IsValidIndex(SourceCurve))
42       Объявляет — const int32 StrandID = HairDescriptionGroups.HairGroups[GroupIndex].Strands.StrandsCurves.CurvesMapping[SourceCurve];
43       Если (CardGroupsAttribute.IsValid() && (StrandID < CardGroupsAttribute.GetNumElements()) && (StrandID >= 0))
45         Записывает в CardGroups[CurveIndex] значение CardGroupsAttribute[FStrandID(StrandID)]
47       Иначе
49         Записывает в CardGroups[CurveIndex] значение FName("Default")
53   Вызывает AttributesFacade.SetCurveCardGroups(CardGroups)
```

<a id="sym-250280"></a>

## UE::Groom::Private::ReportGroomAttributes

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/ModifyCardsAttributesNode.cpp, строка 57 · function

```
void UE::Groom::Private::ReportGroomAttributes(const FManagedArrayCollection & GroomCollection,FHairDescription & HairDescription)
```

AST · строки 57–93

```
59 Объявляет — const GeometryCollection::Facades::FCollectionCurveGeometryFacade GeometryFacade(GroomCollection);
60 Объявляет — const GeometryCollection::Facades::FCollectionCurveAttributesFacade AttributesFacade(GroomCollection);
62 Если (AttributesFacade.IsValid() && GeometryFacade.IsValid() && GeometryFacade.GetNumCurves() == AttributesFacade.GetNumCurves())
64   Объявляет — TStrandAttributesRef<FName> CardGroupsAttribute = HairDescription.StrandAttributes().GetAttributesRef<FName>(HairAttribute::Strand::GroupCardsName);
65   Если (!CardGroupsAttribute.IsValid())
67     Вызывает HairDescription.StrandAttributes().RegisterAttribute<FName>(HairAttribute::Strand::GroupCardsName)
68     Записывает в CardGroupsAttribute значение HairDescription.StrandAttributes().GetAttributesRef<FName>(HairAttribute::Strand::GroupCardsName)
71   Объявляет — FHairDescriptionGroups HairDescriptionGroups;
72   Вызывает FGroomBuilder::BuildHairDescriptionGroups(HairDescription, HairDescriptionGroups, false)
74   Объявляет — const int32 NumCurves = GeometryFacade.GetNumCurves();
75   Объявляет — const TArray<FName>& CardGroups = AttributesFacade.GetCurveCardGroups();
77   Цикл — for(int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
79     Объявляет — const int32 GroupIndex = GeometryFacade.GetCurveGeometryIndices()[CurveIndex];
80     Объявляет — const int32 SourceCurve = GeometryFacade.GetCurveSourceIndices()[CurveIndex] >> 1;
82     Если (HairDescriptionGroups.HairGroups.IsValidIndex(GroupIndex) && CardGroups.IsValidIndex(CurveIndex) && HairDescriptionGroups.HairGroups[GroupIndex].Strands.StrandsCurves.CurvesMapping.IsValidIndex(SourceCurve))
85       Объявляет — const int32 StrandID = HairDescriptionGroups.HairGroups[GroupIndex].Strands.StrandsCurves.CurvesMapping[SourceCurve];
86       Если ((StrandID < CardGroupsAttribute.GetNumElements()) && (StrandID >= 0))
88         Записывает в CardGroupsAttribute[FStrandID(StrandID)] значение CardGroups[CurveIndex]
```

<a id="sym-250281"></a>

## FExtractCardsAttributesNode::FExtractCardsAttributesNode

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/ModifyCardsAttributesNode.cpp, строка 96 · function

```
FExtractCardsAttributesNode::FExtractCardsAttributesNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 96–103

```
97 Инициализирует — : FDataflowNode(InParam, InGuid)
99 Вызывает RegisterInputConnection(&Collection)
100 Вызывает RegisterInputConnection(&GroomAsset)
101 Вызывает RegisterOutputConnection(&Collection, &Collection)
102 Вызывает RegisterOutputConnection(&CardGroups)
```

<a id="sym-250282"></a>

## FExtractCardsAttributesNode::Evaluate

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/ModifyCardsAttributesNode.cpp, строка 105 · function

```
void FExtractCardsAttributesNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 105–125

```
107 Если (Out->IsA<FManagedArrayCollection>(&Collection))
109   Объявляет — FManagedArrayCollection GroomCollection= GetValue<FManagedArrayCollection>(Context, &Collection);
110   Если (TObjectPtr<const UGroomAsset> InputAsset = GetValue<TObjectPtr<const UGroomAsset>>(Context, &GroomAsset))
112     Объявляет — const FHairDescription HairDesc = InputAsset->LoadHairDescription(EHairDescriptionType::Source);
113     Вызывает UE::Groom::Private::ExtractGroomAttributes(GroomCollection, HairDesc)
115   Вызывает SetValue(Context, MoveTemp(GroomCollection), &Collection)
117 Иначе
117   Если (Out->IsA<FCollectionAttributeKey>(&CardGroups))
119     Объявляет — FCollectionAttributeKey AttributeKey;
120     Записывает в AttributeKey.Group значение GeometryCollection::Facades::FCollectionCurveGeometryFacade::CurvesGroup.ToString()
121     Записывает в AttributeKey.Attribute значение GeometryCollection::Facades::FCollectionCurveAttributesFacade::CurveCardGroupsAttribute.ToString()
123     Вызывает SetValue(Context, MoveTemp(AttributeKey), &CardGroups)
```

<a id="sym-250283"></a>

## FReportCardsAttributesNode::FReportCardsAttributesNode

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/ModifyCardsAttributesNode.cpp, строка 127 · function

```
FReportCardsAttributesNode::FReportCardsAttributesNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 127–133

```
128 Инициализирует — : FDataflowNode(InParam, InGuid)
130 Вызывает RegisterInputConnection(&Collection)
131 Вызывает RegisterInputConnection(&GroomAsset)
132 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-250284"></a>

## FReportCardsAttributesNode::Evaluate

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Private/ModifyCardsAttributesNode.cpp, строка 135 · function

```
void FReportCardsAttributesNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 135–149

```
137 Если (Out->IsA<FManagedArrayCollection>(&Collection))
139   Объявляет — const FManagedArrayCollection& GroomCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
140   Если (TObjectPtr<UGroomAsset> InputAsset = GetValue<TObjectPtr<UGroomAsset>>(Context, &GroomAsset))
142     Объявляет — FHairDescription HairDesc = InputAsset->LoadHairDescription(EHairDescriptionType::Source);
143     Вызывает UE::Groom::Private::ReportGroomAttributes(GroomCollection, HairDesc)
145     Вызывает InputAsset->CommitHairDescription(MoveTemp(HairDesc), EHairDescriptionType::Edit)
147   Вызывает SetValue(Context, GroomCollection, &Collection)
```

<a id="sym-250285"></a>

## FBuildCardsSettingsNode::FBuildCardsSettingsNode

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Public/BuildCardsSettingsNode.h, строка 173 · prototype

```
FBuildCardsSettingsNode::FBuildCardsSettingsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0251.md#sym-250234)

<a id="sym-250286"></a>

## FBuildCardsSettingsNode::Evaluate

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Public/BuildCardsSettingsNode.h, строка 178 · prototype

```
void FBuildCardsSettingsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250236)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-250287"></a>

## FBuildCardsSettingsNode::CanDebugDraw

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Public/BuildCardsSettingsNode.h, строка 180 · function

```
bool FBuildCardsSettingsNode::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 180–180

```
180 Возвращает true
```

<a id="sym-250288"></a>

## FBuildCardsSettingsNode::CanDebugDrawViewMode

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Public/BuildCardsSettingsNode.h, строка 181 · function

```
bool FBuildCardsSettingsNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 181–181

```
181 Возвращает true
```

<a id="sym-250289"></a>

## FBuildCardsSettingsNode::DebugDraw

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Public/BuildCardsSettingsNode.h, строка 182 · prototype

```
void FBuildCardsSettingsNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250238)

<a id="sym-250290"></a>

## FBuildCardsSettingsNode::OnPropertyChanged

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Public/BuildCardsSettingsNode.h, строка 184 · prototype

```
void FBuildCardsSettingsNode::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0251.md#sym-250235)

<a id="sym-250291"></a>

## FCardsAssetTerminalNode::SetAssetValue

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Public/CardsAssetTerminalNode.h, строка 27 · prototype

```
void FCardsAssetTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250240)

Комментарий исходника

```
~ Begin FDataflowTerminalNode interface
```

<a id="sym-250292"></a>

## FCardsAssetTerminalNode::Evaluate

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Public/CardsAssetTerminalNode.h, строка 28 · prototype

```
void FCardsAssetTerminalNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250241)

<a id="sym-250293"></a>

## FGenerateCardsClumpsNode::FGenerateCardsClumpsNode

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Public/GenerateCardsClumpsNode.h, строка 46 · prototype

```
FGenerateCardsClumpsNode::FGenerateCardsClumpsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0251.md#sym-250242)

<a id="sym-250294"></a>

## FGenerateCardsClumpsNode::Evaluate

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Public/GenerateCardsClumpsNode.h, строка 51 · prototype

```
void FGenerateCardsClumpsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250243)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-250295"></a>

## FGenerateCardsGeometryNode::FGenerateCardsGeometryNode

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Public/GenerateCardsGeometryNode.h, строка 45 · prototype

```
FGenerateCardsGeometryNode::FGenerateCardsGeometryNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0251.md#sym-250245)

<a id="sym-250296"></a>

## FGenerateCardsGeometryNode::Evaluate

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Public/GenerateCardsGeometryNode.h, строка 50 · prototype

```
void FGenerateCardsGeometryNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250246)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-250297"></a>

## FGenerateCardsTexturesNode::FGenerateCardsTexturesNode

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Public/GenerateCardsTexturesNode.h, строка 43 · prototype

```
FGenerateCardsTexturesNode::FGenerateCardsTexturesNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0251.md#sym-250248)

<a id="sym-250298"></a>

## FGenerateCardsTexturesNode::Evaluate

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Public/GenerateCardsTexturesNode.h, строка 48 · prototype

```
void FGenerateCardsTexturesNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250249)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-250299"></a>

## UE::CardGen::Private::RegisterCollectionRenderableTypes

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Public/HairCardDataflowRendering.h, строка 7 · prototype

```
void UE::CardGen::Private::RegisterCollectionRenderableTypes()
```

[Разбор связанной реализации](symbols-0251.md#sym-250276)

<a id="sym-250300"></a>

## FHairCardGeneratorDataflowModule::StartupModule

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Public/HairCardGeneratorDataflowModule.h, строка 14 · prototype

```
void FHairCardGeneratorDataflowModule::StartupModule()
```

[Разбор связанной реализации](symbols-0251.md#sym-250277)

Комментарий исходника

```
~ IModuleInterface begin interface
```

<a id="sym-250301"></a>

## FHairCardGeneratorDataflowModule::ShutdownModule

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Public/HairCardGeneratorDataflowModule.h, строка 15 · prototype

```
void FHairCardGeneratorDataflowModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0251.md#sym-250278)

<a id="sym-250302"></a>

## FExtractCardsAttributesNode::Evaluate

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Public/ModifyCardsAttributesNode.h, строка 31 · prototype

```
void FExtractCardsAttributesNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250282)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-250303"></a>

## FReportCardsAttributesNode::FReportCardsAttributesNode

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Public/ModifyCardsAttributesNode.h, строка 57 · prototype

```
FReportCardsAttributesNode::FReportCardsAttributesNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0251.md#sym-250283)

<a id="sym-250304"></a>

## FReportCardsAttributesNode::Evaluate

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/Public/ModifyCardsAttributesNode.h, строка 62 · prototype

```
void FReportCardsAttributesNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250284)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-250305"></a>

## FHairCardGenCardSubdivider::FHairCardGenCardSubdivider

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.cpp, строка 5 · function

```
FHairCardGenCardSubdivider::FHairCardGenCardSubdivider(const float SubdTolerance,const bool UseAdaptive,const int MaxSubdivisions)
```

AST · строки 5–6

```
5 Инициализирует — : SubdToleranceInitial(SubdTolerance), UseAdaptive(UseAdaptive), MaxSubdivisions(MaxSubdivisions)
6 Пустое тело функции.
```

<a id="sym-250306"></a>

## FHairCardGenCardSubdivider::SetSubdTolerance

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.cpp, строка 8 · function

```
void FHairCardGenCardSubdivider::SetSubdTolerance(const float NewSubdTolerance)
```

Выполняет присваивание SubdToleranceInitial из NewSubdTolerance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 8–11

```
10 Записывает в SubdToleranceInitial значение NewSubdTolerance
```

<a id="sym-250307"></a>

## FHairCardGenCardSubdivider::TArrayToMatrixXf

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.cpp, строка 13 · function

```
MatrixXf FHairCardGenCardSubdivider::TArrayToMatrixXf(const TArray<float> Points)
```

AST · строки 13–26

```
15 Объявляет — int N = Points.Num() / 3;
16 Объявляет — MatrixXf PointMatrix(N, 3);
18 Цикл — for (int i = 0; i < N; i++)
19   Цикл — for (int j = 0; j < 3; j++)
21     Записывает в PointMatrix(i, j) значение Points[3 * i + j]
25 Возвращает PointMatrix
```

<a id="sym-250308"></a>

## FHairCardGenCardSubdivider::MatrixXfToTArray

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.cpp, строка 28 · function

```
TArray<float> FHairCardGenCardSubdivider::MatrixXfToTArray(const MatrixXf PointMatrix)
```

AST · строки 28–43

```
30 Объявляет — int N = PointMatrix.rows();
32 Объявляет — TArray<float> Points;
33 Вызывает Points.SetNum(3 * N)
35 Цикл — for (int i = 0; i < N; i++)
36   Цикл — for (int j = 0; j < 3; j++)
38     Записывает в Points[3 * i + j] значение PointMatrix(i, j)
42 Возвращает Points
```

<a id="sym-250309"></a>

## FHairCardGenCardSubdivider::GetCurveLength

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.cpp, строка 45 · function

```
float FHairCardGenCardSubdivider::GetCurveLength(const MatrixXf Points)
```

AST · строки 45–55

```
47 Объявляет — float TotalLength = 0.0;
49 Цикл — for (int i = 0; i < Points.rows() - 1; ++i)
51   Обновляет TotalLength операцией += с (Points.row(i + 1) - Points.row(i)).norm()
54 Возвращает TotalLength
```

<a id="sym-250310"></a>

## FHairCardGenCardSubdivider::GetAverageCurvatureRadius

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.cpp, строка 57 · function

```
float FHairCardGenCardSubdivider::GetAverageCurvatureRadius(const MatrixXf Points)
```

AST · строки 57–78

```
59 Объявляет — int N = Points.rows();
60 Объявляет — float AverageCurvatureRadius = 0.0;
62 Цикл — for(int i=0; i<(N - 2); ++i)
64   Объявляет — Vector3f P0 = Points.row(i);
65   Объявляет — Vector3f P1 = Points.row(i + 1);
66   Объявляет — Vector3f P2 = Points.row(i + 2);
68   Объявляет — Vector3f T = P1 - P0;
69   Объявляет — Vector3f U = P2 - P0;
70   Объявляет — Vector3f V = P2 - P1;
72   Объявляет — float TriangleArea = 2.0 * (T.cross(U)).norm() + 1e-10;
74   Обновляет AverageCurvatureRadius операцией += с T.norm() * U.norm() * V.norm() / TriangleArea
77 Возвращает AverageCurvatureRadius / (N - 2)
```

<a id="sym-250311"></a>

## FHairCardGenCardSubdivider::NextSubdPoint

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.cpp, строка 80 · function

```
int FHairCardGenCardSubdivider::NextSubdPoint(const int IndStart)
```

AST · строки 80–100

```
82 Объявляет — int IndEnd = IndStart + 1;
83 Объявляет — float CurveDistance = 0;
84 Объявляет — float LinearDistance = 0;
86 Цикл с условием — while (IndEnd < NumInterpPoints - 1)
88   Записывает в LinearDistance значение (MeanCurve.row(IndEnd) - MeanCurve.row(IndStart)).norm()
89   Обновляет CurveDistance операцией += с (MeanCurve.row(IndEnd) - MeanCurve.row(IndEnd - 1)).norm()
91   Если (CurveDistance - LinearDistance > SubdTolerance)
93     Возвращает IndEnd
95   Операция — IndEnd++
98 Записывает в LastDist значение CurveDistance - LinearDistance
99 Возвращает -1
```

<a id="sym-250312"></a>

## FHairCardGenCardSubdivider::AdaptiveIter

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.cpp, строка 102 · function

```
TArray<float> FHairCardGenCardSubdivider::AdaptiveIter()
```

AST · строки 102–117

```
104 Объявляет — TArray<float> SubdPoints;
105 Вызывает SubdPoints.Reserve(60)
107 Объявляет — int Ind = 0;
109 Тело цикла — do
110   Перебор — for (float x : MeanCurve.row(Ind))
110     Вызывает SubdPoints.Add(x)
111   Записывает в Ind значение NextSubdPoint(Ind)
109 Условие продолжения — (Ind > 0)
114 Перебор — for (float x : MeanCurve.row(NumInterpPoints - 1))
114   Вызывает SubdPoints.Add(x)
116 Возвращает SubdPoints
```

<a id="sym-250313"></a>

## FHairCardGenCardSubdivider::GetAdaptiveSubdPoints

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.cpp, строка 119 · function

```
TArray<float> FHairCardGenCardSubdivider::GetAdaptiveSubdPoints()
```

AST · строки 119–138

```
121 Объявляет — TArray<float> SubdPointsNew, SubdPoints = AdaptiveIter();
122 Объявляет — int NumPoints = SubdPoints.Num() / 3;
124 Записывает в LastDist значение 0.
126 Цикл с условием — while (LastDist < 0.9 * SubdTolerance)
128   Обновляет SubdTolerance операцией *= с 0.95f
129   Записывает в SubdPointsNew значение AdaptiveIter()
130   Если (SubdPointsNew.Num() / 3 != NumPoints)
132     Возвращает SubdPoints
134   Записывает в SubdPoints значение SubdPointsNew
137 Возвращает SubdPoints
```

<a id="sym-250314"></a>

## FHairCardGenCardSubdivider::LinearInterpolation

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.cpp, строка 140 · function

```
MatrixXf FHairCardGenCardSubdivider::LinearInterpolation(const MatrixXf Points,const int NumPoints)
```

AST · строки 140–167

```
142 Объявляет — MatrixXf InterpMat(NumPoints, 3);
144 Объявляет — int InputSize = Points.rows();
146 Цикл — for (int j = 0; j < 3; j++)
148   Записывает в InterpMat(0, j) значение Points(0, j)
149   Записывает в InterpMat(NumPoints - 1, j) значение Points(InputSize - 1, j)
151   Цикл — for (int i = 1; i < NumPoints - 1; i++)
152     Объявляет — float IndOutF = (float)(i * (InputSize - 1)) / (float)(NumPoints - 1);
154     Если (fabs(ceilf(IndOutF) - IndOutF) < 1e-5f)
156       Записывает в InterpMat(i, j) значение Points((int)ceil(IndOutF), j)
158     Иначе
160       Объявляет — int IndOutI = (int)floor(IndOutF);
161       Записывает в InterpMat(i, j) значение Points(IndOutI, j) + (Points(IndOutI + 1, j) - Points(IndOutI, j)) * (IndOutF - (float)IndOutI)
166 Возвращает InterpMat
```

<a id="sym-250315"></a>

## FHairCardGenCardSubdivider::GetSubdivisionPoints

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.cpp, строка 169 · function

```
TArray<float> FHairCardGenCardSubdivider::GetSubdivisionPoints(const MatrixXf Points)
```

AST · строки 169–193

```
171 Объявляет — TArray<float> SubdPoints;
173 Если (UseAdaptive)
175   Если (SubdToleranceInitial > 0.)
177     Записывает в SubdTolerance значение SubdToleranceInitial
179     Записывает в MeanCurve значение LinearInterpolation(Points, NumInterpPoints)
180     Записывает в SubdPoints значение GetAdaptiveSubdPoints()
182   Иначе
184     Записывает в SubdPoints значение MatrixXfToTArray(LinearInterpolation(Points, 2))
187 Иначе
189   Записывает в SubdPoints значение MatrixXfToTArray(LinearInterpolation(Points, MaxSubdivisions + 1))
192 Возвращает SubdPoints
```

<a id="sym-250316"></a>

## FHairCardGenCardSubdivider::GetToleranceFromLengthAndCurvRadius

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.cpp, строка 195 · function

```
float FHairCardGenCardSubdivider::GetToleranceFromLengthAndCurvRadius(float Length,float CurvRadius,float Subdivisions)
```

AST · строки 195–203

```
197 Если (Subdivisions <= 0.5)
197   Возвращает -1.
199 Объявляет — float Num = Length * Length * Length;
200 Объявляет — float Den = 3. * CurvRadius * CurvRadius * (2. * Subdivisions - 1.) * (2. * Subdivisions - 1.) * (2. * Subdivisions - 1.);
202 Возвращает Num / Den
```

<a id="sym-250317"></a>

## FHairCardGenCardSubdivider::MatrixXfToTArray

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.h, строка 32 · prototype

```
TArray<float> FHairCardGenCardSubdivider::MatrixXfToTArray(const MatrixXf PointMatrix)
```

[Разбор связанной реализации](symbols-0251.md#sym-250308)

<a id="sym-250318"></a>

## FHairCardGenCardSubdivider::NextSubdPoint

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.h, строка 33 · prototype

```
int FHairCardGenCardSubdivider::NextSubdPoint(const int IndStart)
```

[Разбор связанной реализации](symbols-0251.md#sym-250311)

<a id="sym-250319"></a>

## FHairCardGenCardSubdivider::AdaptiveIter

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.h, строка 34 · prototype

```
TArray<float> FHairCardGenCardSubdivider::AdaptiveIter()
```

[Разбор связанной реализации](symbols-0251.md#sym-250312)

<a id="sym-250320"></a>

## FHairCardGenCardSubdivider::GetAdaptiveSubdPoints

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.h, строка 35 · prototype

```
TArray<float> FHairCardGenCardSubdivider::GetAdaptiveSubdPoints()
```

[Разбор связанной реализации](symbols-0251.md#sym-250313)

<a id="sym-250321"></a>

## FHairCardGenCardSubdivider::LinearInterpolation

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.h, строка 36 · prototype

```
MatrixXf FHairCardGenCardSubdivider::LinearInterpolation(const MatrixXf,const int NumPoints)
```

[Разбор связанной реализации](symbols-0251.md#sym-250314)

<a id="sym-250322"></a>

## FHairCardGenCardSubdivider::FHairCardGenCardSubdivider

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.h, строка 39 · prototype

```
FHairCardGenCardSubdivider::FHairCardGenCardSubdivider(const float SubdTolerance,const bool UseAdaptive,const int MaxSubdivisions)
```

[Разбор связанной реализации](symbols-0251.md#sym-250305)

<a id="sym-250323"></a>

## FHairCardGenCardSubdivider::SetSubdTolerance

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.h, строка 40 · prototype

```
void FHairCardGenCardSubdivider::SetSubdTolerance(const float NewSubdTolerance)
```

[Разбор связанной реализации](symbols-0251.md#sym-250306)

<a id="sym-250324"></a>

## FHairCardGenCardSubdivider::TArrayToMatrixXf

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.h, строка 41 · prototype

```
MatrixXf FHairCardGenCardSubdivider::TArrayToMatrixXf(const TArray<float> Points)
```

[Разбор связанной реализации](symbols-0251.md#sym-250307)

<a id="sym-250325"></a>

## FHairCardGenCardSubdivider::GetSubdivisionPoints

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.h, строка 42 · prototype

```
TArray<float> FHairCardGenCardSubdivider::GetSubdivisionPoints(const MatrixXf Points)
```

[Разбор связанной реализации](symbols-0251.md#sym-250315)

<a id="sym-250326"></a>

## FHairCardGenCardSubdivider::GetCurveLength

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.h, строка 43 · prototype

```
float FHairCardGenCardSubdivider::GetCurveLength(const MatrixXf Points)
```

[Разбор связанной реализации](symbols-0251.md#sym-250309)

<a id="sym-250327"></a>

## FHairCardGenCardSubdivider::GetAverageCurvatureRadius

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.h, строка 44 · prototype

```
float FHairCardGenCardSubdivider::GetAverageCurvatureRadius(const MatrixXf Points)
```

[Разбор связанной реализации](symbols-0251.md#sym-250310)

<a id="sym-250328"></a>

## FHairCardGenCardSubdivider::GetToleranceFromLengthAndCurvRadius

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenCardSubdivider.h, строка 45 · prototype

```
float FHairCardGenCardSubdivider::GetToleranceFromLengthAndCurvRadius(const float Length,const float CurvRadius,const float Subdivisions)
```

[Разбор связанной реализации](symbols-0251.md#sym-250316)

<a id="sym-250329"></a>

## UHairCardGenControllerBase::UHairCardGenControllerBase

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.cpp, строка 17 · function

```
UHairCardGenControllerBase::UHairCardGenControllerBase()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-250330"></a>

## UHairCardGenControllerBase::CreateCardsStaticMesh

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.cpp, строка 21 · function

```
void UHairCardGenControllerBase::CreateCardsStaticMesh(UStaticMesh * StaticMesh,const TArray<float> & verts,const TArray<int32> & faces,const TArray<float> & normals,const TArray<float> & uvs,const TArray<int32> & groups)
```

AST · строки 21–107

```
24 Объявляет — int MaxGroup = 0;
25 Перебор — for ( int GroupIdx : groups)
26   Записывает в MaxGroup значение FMath::Max(MaxGroup, GroupIdx)
29 Вызывает StaticMesh->SetNumSourceModels(1)
30 Объявляет — FStaticMeshSourceModel& Model = StaticMesh->GetSourceModel(0);
31 Записывает в Model.BuildSettings.bRecomputeNormals значение false
32 Записывает в Model.BuildSettings.bRecomputeTangents значение true
33 Записывает в Model.BuildSettings.bComputeWeightedNormals значение true
34 Записывает в Model.BuildSettings.bGenerateLightmapUVs значение false
35 Записывает в Model.BuildSettings.bRemoveDegenerates значение true
37 Объявляет — FMeshDescription* MeshDescription = StaticMesh->CreateMeshDescription(0);
38 Объявляет — FStaticMeshAttributes MeshAttributes(*MeshDescription);
41 Объявляет — FName MaterialName = FName(TEXT("Material_0"));
42 Объявляет — FStaticMaterial DefaultMaterial;
43 Записывает в DefaultMaterial.MaterialInterface значение UMaterial::GetDefaultMaterial(EMaterialDomain::MD_Surface)
44 Записывает в DefaultMaterial.MaterialSlotName значение MaterialName
45 Записывает в DefaultMaterial.ImportedMaterialSlotName значение MaterialName
47 Вызывает StaticMesh->GetStaticMaterials().Add(DefaultMaterial)
49 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = MeshAttributes.GetVertexPositions();
50 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupMaterialSlotNames = MeshAttributes.GetPolygonGroupMaterialSlotNames();
51 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = MeshAttributes.GetVertexInstanceUVs();
52 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = MeshAttributes.GetVertexInstanceNormals();
56 Объявляет — TMap<int32,FPolygonGroupID> CardToGroupMap;
57 Вызывает CardToGroupMap.Reserve(MaxGroup+1)
58 Цикл — for ( int32 VertIndex = 0; VertIndex < groups.Num(); ++VertIndex )
61   Объявляет — int GroupIndex = 0;
62   Если ( CardToGroupMap.Contains(GroupIndex) )
63     Переходит к следующей итерации — continue;
65   Объявляет — const FPolygonGroupID PolygonGroupID = MeshDescription->CreatePolygonGroup();
66   Записывает в PolygonGroupMaterialSlotNames[PolygonGroupID] значение MaterialName
68   Вызывает CardToGroupMap.Add(GroupIndex, PolygonGroupID)
71 Вызывает ensure(verts.Num() % 3 == 0)
72 Цикл — for ( int VertIndex = 0; VertIndex < verts.Num()/3; ++VertIndex )
74   Объявляет — FVertexID VertexID = MeshDescription->CreateVertex();
75   Записывает в VertexPositions[VertexID] значение FVector3f(verts[3*VertIndex], verts[3*VertIndex+1], verts[3*VertIndex+2])
78 Цикл — for ( int TriIdx = 0; TriIdx < faces.Num() / 3; ++TriIdx )
80   Объявляет — TArray<FVertexInstanceID> TriVertIDs;
81   Вызывает TriVertIDs.SetNum(3)
84   Объявляет — const int32 VOrder[] = {2,1,0};
85   Цикл — for ( int cidx = 0; cidx < 3; ++cidx )
87     Объявляет — const int32 TriCornerIdx = 3*TriIdx + VOrder[cidx];
88     Объявляет — const int32 VertCornerIdx = faces[TriCornerIdx];
90     Объявляет — const FVertexID VertexID(VertCornerIdx);
91     Объявляет — const FVertexInstanceID VertexInstanceID = MeshDescription->CreateVertexInstance(VertexID);
93     Вызывает VertexInstanceUVs.Set(VertexInstanceID, 0, FVector2f(uvs[2*VertCornerIdx],uvs[2*VertCornerIdx+1]))
94     Записывает в VertexInstanceNormals[VertexInstanceID] значение -FVector3f(normals[3*VertCornerIdx],normals[3*VertCornerIdx+1],normals[3*VertCornerIdx+2])
96     Записывает в TriVertIDs[cidx] значение VertexInstanceID
100   Объявляет — int GroupIndex = 0;
101   Объявляет — const FPolygonGroupID& PolygonGroupID = CardToGroupMap.FindRef(GroupIndex);
103   Вызывает MeshDescription->CreatePolygon(PolygonGroupID, TriVertIDs)
106 Вызывает StaticMesh->CommitMeshDescription(0)
```

<a id="sym-250331"></a>

## UHairCardGenControllerBase::GetGroomSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.cpp, строка 109 · function

```
TObjectPtr<UHairCardGeneratorPluginSettings> & UHairCardGenControllerBase::GetGroomSettings(TObjectPtr<UGroomAsset> Groom,int LODIndex)
```

Границы Ctags · строки 109–115

```
111 Объявляет — const FString SettingsTag = Groom->GetPathName() + TEXT(":LOD") + FString::FromInt(LODIndex);
114 Возвращает GroomSettingsMap.FindOrAdd(SettingsTag)
```

<a id="sym-250332"></a>

## UHairCardGenControllerBase::UpdateGroomSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.cpp, строка 117 · function

```
void UHairCardGenControllerBase::UpdateGroomSettings(TObjectPtr<UGroomAsset> Groom,int LODIndex,int GroupID,TObjectPtr<UHairCardGeneratorPluginSettings> NewSettings)
```

AST · строки 117–121

```
119 Объявляет — const FString SettingsTag = Groom->GetPathName() + TEXT(":LOD") + FString::FromInt(LODIndex);
120 Записывает в GroomSettingsMap.FindOrAdd(SettingsTag) значение NewSettings
```

<a id="sym-250333"></a>

## UHairCardGenControllerBase::UHairCardGenControllerBase

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 68 · prototype

```
UHairCardGenControllerBase::UHairCardGenControllerBase()
```

[Разбор связанной реализации](symbols-0251.md#sym-250329)

<a id="sym-250334"></a>

## UHairCardGenControllerBase::GetPointsPerCurve

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 71 · prototype

```
int UHairCardGenControllerBase::GetPointsPerCurve()
```

Явное объявление · строки 71–71

```
71 Объявляет событие UHairCardGenControllerBase::GetPointsPerCurve для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250335"></a>

## UHairCardGenControllerBase::LoadGroomData

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 74 · prototype

```
bool UHairCardGenControllerBase::LoadGroomData(const FHairCardGen_GroomData & GroomData,const FString & Name,const FString & CachedGroomsPath,const bool SaveCached=false)
```

Явное объявление · строки 74–74

```
74 Объявляет событие UHairCardGenControllerBase::LoadGroomData для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250336"></a>

## UHairCardGenControllerBase::LoadSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 77 · prototype

```
bool UHairCardGenControllerBase::LoadSettings(const UHairCardGeneratorPluginSettings * GeneratorSettings)
```

Явное объявление · строки 77–77

```
77 Объявляет событие UHairCardGenControllerBase::LoadSettings для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250337"></a>

## UHairCardGenControllerBase::GenerateClumps

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 83 · prototype

```
bool UHairCardGenControllerBase::GenerateClumps(int32 GroupId,FHairCardClumpData & OutClumpData)
```

Явное объявление · строки 83–83

```
83 Объявляет событие UHairCardGenControllerBase::GenerateClumps для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250338"></a>

## UHairCardGenControllerBase::SetOptimizations

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 87 · prototype

```
bool UHairCardGenControllerBase::SetOptimizations(int32 GroupId,const FHairCardClumpData & ClumpData)
```

Явное объявление · строки 87–87

```
87 Объявляет событие UHairCardGenControllerBase::SetOptimizations для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250339"></a>

## UHairCardGenControllerBase::GenerateCardsGeometry

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 91 · prototype

```
bool UHairCardGenControllerBase::GenerateCardsGeometry(FHairCardGeomData & OutGeomData,FHairCardMeshData & OutMeshData,int32 & OutCardCount)
```

Явное объявление · строки 91–91

```
91 Объявляет событие UHairCardGenControllerBase::GenerateCardsGeometry для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250340"></a>

## UHairCardGenControllerBase::ClusterTextures

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 95 · prototype

```
bool UHairCardGenControllerBase::ClusterTextures(int32 GroupId,const FHairCardGeomData & GeomData,const FHairCardMeshData & MeshData,FHairCardTextureClusterData & OutClusterData)
```

Явное объявление · строки 95–95

```
95 Объявляет событие UHairCardGenControllerBase::ClusterTextures для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250341"></a>

## UHairCardGenControllerBase::GenerateTextureLayout

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 102 · prototype

```
bool UHairCardGenControllerBase::GenerateTextureLayout(const TArray<FHairCardGeomData> & AllGeomData,const TArray<FHairCardMeshData> & AllMeshData,const TArray<FHairCardTextureClusterData> & AllClusterData,FHairCardAtlasLayoutData & OutLayoutData,FHairCardAtlasBinpackData & OutBinpackData,FHairCardAtlasUVData & OutAtlasUVData)
```

Явное объявление · строки 102–102

```
102 Объявляет событие UHairCardGenControllerBase::GenerateTextureLayout для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250342"></a>

## UHairCardGenControllerBase::GenerateTextureAtlases

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 111 · prototype

```
bool UHairCardGenControllerBase::GenerateTextureAtlases(const TArray<FHairCardGeomData> & AllGeomData,const TArray<FHairCardMeshData> & AllMeshData,const TArray<FHairCardTextureClusterData> & AllClusterData,const FHairCardAtlasLayoutData & LayoutData,const FHairCardAtlasBinpackData & BinpackData,const float WidthScale=-1)
```

Явное объявление · строки 111–111

```
111 Объявляет событие UHairCardGenControllerBase::GenerateTextureAtlases для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250343"></a>

## UHairCardGenControllerBase::GenerateMesh

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 120 · prototype

```
bool UHairCardGenControllerBase::GenerateMesh(UStaticMesh * StaticMesh,const TArray<FHairCardGeomData> & AllGeomData,const TArray<FHairCardMeshData> & AllMeshData,const TArray<FHairCardTextureClusterData> & AllClusterData,const FHairCardAtlasLayoutData & LayoutData)
```

Явное объявление · строки 120–120

```
120 Объявляет событие UHairCardGenControllerBase::GenerateMesh для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250344"></a>

## UHairCardGenControllerBase::GetNumCardsPerClump

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 130 · prototype

```
TArray<int32> UHairCardGenControllerBase::GetNumCardsPerClump()
```

Явное объявление · строки 130–130

```
130 Объявляет событие UHairCardGenControllerBase::GetNumCardsPerClump для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250345"></a>

## UHairCardGenControllerBase::GetAverageCurve

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 133 · prototype

```
TArray<float> UHairCardGenControllerBase::GetAverageCurve(const int Id,const int Cid)
```

Явное объявление · строки 133–133

```
133 Объявляет событие UHairCardGenControllerBase::GetAverageCurve для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250346"></a>

## UHairCardGenControllerBase::SetInterpolatedAvgCurve

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 136 · prototype

```
void UHairCardGenControllerBase::SetInterpolatedAvgCurve(const int Id,const int Cid,const TArray<float> & Points)
```

Явное объявление · строки 136–136

```
136 Объявляет событие UHairCardGenControllerBase::SetInterpolatedAvgCurve для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250347"></a>

## UHairCardGenControllerBase::SaveClumpData

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 141 · prototype

```
bool UHairCardGenControllerBase::SaveClumpData(int32 GroupId,const FHairCardClumpData & ClumpData)
```

Явное объявление · строки 141–141

```
141 Объявляет событие UHairCardGenControllerBase::SaveClumpData для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250348"></a>

## UHairCardGenControllerBase::LoadClumpData

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 144 · prototype

```
bool UHairCardGenControllerBase::LoadClumpData(int32 GroupId,FHairCardClumpData & OutClumpData)
```

Явное объявление · строки 144–144

```
144 Объявляет событие UHairCardGenControllerBase::LoadClumpData для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250349"></a>

## UHairCardGenControllerBase::SaveCardData

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 147 · prototype

```
bool UHairCardGenControllerBase::SaveCardData(int32 GroupId,const FHairCardGeomData & GeometryData,const FHairCardMeshData & MeshData,int32 CardCount)
```

Явное объявление · строки 147–147

```
147 Объявляет событие UHairCardGenControllerBase::SaveCardData для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250350"></a>

## UHairCardGenControllerBase::LoadCardData

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 150 · prototype

```
bool UHairCardGenControllerBase::LoadCardData(int32 GroupId,FHairCardGeomData & OutGeomData,FHairCardMeshData & OutMeshData,int32 & OutCardCount)
```

Явное объявление · строки 150–150

```
150 Объявляет событие UHairCardGenControllerBase::LoadCardData для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250351"></a>

## UHairCardGenControllerBase::SaveTextureClusterData

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 153 · prototype

```
bool UHairCardGenControllerBase::SaveTextureClusterData(int32 GroupId,const FHairCardTextureClusterData & TexClusterData)
```

Явное объявление · строки 153–153

```
153 Объявляет событие UHairCardGenControllerBase::SaveTextureClusterData для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250352"></a>

## UHairCardGenControllerBase::LoadTextureClusterData

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 156 · prototype

```
bool UHairCardGenControllerBase::LoadTextureClusterData(int32 GroupId,FHairCardTextureClusterData & OutTexClusterData)
```

Явное объявление · строки 156–156

```
156 Объявляет событие UHairCardGenControllerBase::LoadTextureClusterData для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250353"></a>

## UHairCardGenControllerBase::SaveAtlasLayoutData

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 159 · prototype

```
bool UHairCardGenControllerBase::SaveAtlasLayoutData(const FHairCardAtlasLayoutData & LayoutData)
```

Явное объявление · строки 159–159

```
159 Объявляет событие UHairCardGenControllerBase::SaveAtlasLayoutData для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250354"></a>

## UHairCardGenControllerBase::LoadAtlasLayoutData

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 162 · prototype

```
bool UHairCardGenControllerBase::LoadAtlasLayoutData(FHairCardAtlasLayoutData & OutLayoutData)
```

Явное объявление · строки 162–162

```
162 Объявляет событие UHairCardGenControllerBase::LoadAtlasLayoutData для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250355"></a>

## UHairCardGenControllerBase::SaveAtlasBinpackData

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 165 · prototype

```
bool UHairCardGenControllerBase::SaveAtlasBinpackData(const FHairCardAtlasBinpackData & BinpackData)
```

Явное объявление · строки 165–165

```
165 Объявляет событие UHairCardGenControllerBase::SaveAtlasBinpackData для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250356"></a>

## UHairCardGenControllerBase::LoadAtlasBinpackData

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 168 · prototype

```
bool UHairCardGenControllerBase::LoadAtlasBinpackData(FHairCardAtlasBinpackData & OutBinpackData)
```

Явное объявление · строки 168–168

```
168 Объявляет событие UHairCardGenControllerBase::LoadAtlasBinpackData для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-250357"></a>

## UHairCardGenControllerBase::CreateCardsStaticMesh

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 172 · prototype

```
void UHairCardGenControllerBase::CreateCardsStaticMesh(UStaticMesh * StaticMesh,const TArray<float> & verts,const TArray<int32> & faces,const TArray<float> & normals,const TArray<float> & uvs,const TArray<int32> & groups)
```

[Разбор связанной реализации](symbols-0251.md#sym-250330)

Комментарий исходника

```
Helper C++ function for building a static mesh from verts/faces, etc.
```

<a id="sym-250358"></a>

## UHairCardGenControllerBase::GetGroomSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 175 · prototype

```
TObjectPtr<UHairCardGeneratorPluginSettings> & UHairCardGenControllerBase::GetGroomSettings(TObjectPtr<UGroomAsset> Groom,int LODIndex)
```

[Разбор связанной реализации](symbols-0251.md#sym-250331)

<a id="sym-250359"></a>

## UHairCardGenControllerBase::UpdateGroomSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenControllerBase.h, строка 176 · prototype

```
void UHairCardGenControllerBase::UpdateGroomSettings(TObjectPtr<UGroomAsset> Groom,int LODIndex,int GroupID,TObjectPtr<UHairCardGeneratorPluginSettings> NewSettings)
```

[Разбор связанной реализации](symbols-0251.md#sym-250332)

<a id="sym-250360"></a>

## FHairCardGenNaturalCubicSplines::FHairCardGenNaturalCubicSplines

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenNaturalCubicSplines.cpp, строка 5 · function

```
FHairCardGenNaturalCubicSplines::FHairCardGenNaturalCubicSplines(const TArray<float> & Knots,const TArray<float> & Values)
```

AST · строки 5–9

```
7 Вызывает MakeSpline(Knots, Values)
8 Вызывает MakeBins()
```

<a id="sym-250361"></a>

## FHairCardGenNaturalCubicSplines::operator ()

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenNaturalCubicSplines.cpp, строка 11 · function

```
float FHairCardGenNaturalCubicSplines::operator ()(float t) const
```

AST · строки 11–22

```
13 Объявляет — SplineData const& Spline = FindSpline(t);
15 Объявляет — double Value = Spline.Coefficients[3];
16 Цикл — for (int i = 2; i >= 0; i--)
17   Обновляет Value операцией *= с t - Spline.Knot
18   Обновляет Value операцией += с Spline.Coefficients[i]
21 Возвращает Value
```

<a id="sym-250362"></a>

## FHairCardGenNaturalCubicSplines::MakeSpline

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenNaturalCubicSplines.cpp, строка 24 · function

```
void FHairCardGenNaturalCubicSplines::MakeSpline(const TArray<float> & Knots,const TArray<float> & Values)
```

AST · строки 24–74

```
26 Объявляет — const int NumSegments = Knots.Num() - 1;
28 Объявляет — TArray<float> Intervals;
28 Вызывает Intervals.SetNum(NumSegments)
29 Объявляет — TArray<float> Slopes;
29 Вызывает Slopes.SetNum(NumSegments)
31 Цикл — for (int i = 0; i < NumSegments; i++)
33   Объявляет — const float dt = Knots[i + 1] - Knots[i];
34   Объявляет — const float dx = Values[i + 1] - Values[i];
36   Записывает в Intervals[i] значение dt
37   Записывает в Slopes[i] значение dx / dt
40 Объявляет — TArray<float> L;
40 Вызывает L.SetNum(NumSegments + 1)
41 Объявляет — TArray<float> D;
41 Вызывает D.SetNum(NumSegments + 1)
42 Объявляет — TArray<float> U;
42 Вызывает U.SetNum(NumSegments + 1)
43 Объявляет — TArray<float> Y;
43 Вызывает Y.SetNum(NumSegments + 1)
45 Записывает в D[0] значение 1
46 Записывает в D[NumSegments] значение 1
48 Цикл — for (int i = 1; i < NumSegments; i++)
50   Записывает в L[i] значение Intervals[i - 1]
51   Записывает в D[i] значение 2 * (Intervals[i - 1] + Intervals[i])
52   Записывает в U[i] значение Intervals[i]
53   Записывает в Y[i] значение 6 * (Slopes[i] - Slopes[i - 1])
56 Вызывает SolveTridiagonalSystem(L, D, U, Y)
57 Объявляет — TArray<float> const& M = Y;
59 Вызывает Splines.Empty()
60 Вызывает Splines.SetNum(NumSegments)
62 Цикл — for (int i = 0; i < NumSegments; i++)
63   Объявляет — SplineData Spline;
64   Записывает в Spline.Knot значение Knots[i]
65   Записывает в Spline.Coefficients[0] значение Values[i]
66   Записывает в Spline.Coefficients[1] значение Slopes[i] - (M[i + 1] + 2 * M[i]) * Intervals[i] / 6
67   Записывает в Spline.Coefficients[2] значение M[i] / 2
68   Записывает в Spline.Coefficients[3] значение (M[i + 1] - M[i]) / (6 * Intervals[i])
69   Записывает в Splines[i] значение Spline
72 Записывает в LowerBound значение Knots[0]
73 Записывает в UpperBound значение Knots[NumSegments]
```

<a id="sym-250363"></a>

## FHairCardGenNaturalCubicSplines::MakeBins

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenNaturalCubicSplines.cpp, строка 76 · function

```
void FHairCardGenNaturalCubicSplines::MakeBins()
```

AST · строки 76–100

```
78 Записывает в BinInterval значение (UpperBound - LowerBound) / (float)Splines.Num()
80 Объявляет — int Index = 0;
82 Цикл — for (int Bin = 0; ; Bin++)
84   Объявляет — const float BinEdge = LowerBound + BinInterval * Bin;
86   Цикл с условием — while (Index + 1 < Splines.Num() && Splines[Index + 1].Knot <= BinEdge)
88     Операция — Index++
91   Вызывает Bins.Add(Index)
93   Если (Index + 1 == Splines.Num())
95     Выходит из ближайшего цикла или switch — break;
99 Вызывает Bins.Shrink()
```

<a id="sym-250364"></a>

## FHairCardGenNaturalCubicSplines::FindSpline

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenNaturalCubicSplines.cpp, строка 102 · function

```
FHairCardGenNaturalCubicSplines::SplineData const & FHairCardGenNaturalCubicSplines::FindSpline(float t) const
```

Границы Ctags · строки 102–129

```
104 Если (t <= LowerBound)
106   Возвращает Splines[0]
108 Если (t >= UpperBound)
110   Возвращает Splines.Last()
113 Объявляет — int Bin = int((t - LowerBound) / BinInterval);
114 Если (Bin >= Bins.Num())
116   Записывает в Bin значение Bins.Num() - 1
119 Объявляет — int Index = Bins[Bin];
120 Цикл — for (; Index + 1 < Splines.Num(); Index++)
122   Если (t < Splines[Index + 1].Knot)
124     Выходит из ближайшего цикла или switch — break;
128 Возвращает Splines[Index]
```

<a id="sym-250365"></a>

## FHairCardGenNaturalCubicSplines::SolveTridiagonalSystem

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenNaturalCubicSplines.cpp, строка 131 · function

```
void FHairCardGenNaturalCubicSplines::SolveTridiagonalSystem(TArray<float> & Lower,TArray<float> & Diag,TArray<float> & Upper,TArray<float> & RHS)
```

AST · строки 131–176

```
133 Объявляет — const int Dim = RHS.Num();
135 Цикл — for(int i = 0; i < Dim - 1; i++)
137   Если (abs(Diag[i]) >= abs(Lower[i + 1]))
139     Объявляет — const float W = Lower[i + 1] / Diag[i];
140     Обновляет Diag[i + 1] операцией -= с W * Upper[i]
141     Обновляет RHS[i + 1] операцией -= с W * RHS[i]
142     Записывает в Lower[i + 1] значение 0
144   Иначе
146     Объявляет — const float W = Diag[i] / Lower[i + 1];
147     Объявляет — const float U = Diag[i + 1];
149     Записывает в Diag[i] значение Lower[i + 1]
150     Записывает в Diag[i + 1] значение Upper[i] - W * U
151     Записывает в Lower[i + 1] значение Upper[i + 1]
152     Обновляет Upper[i + 1] операцией *= с -W
153     Записывает в Upper[i] значение U
155     Объявляет — const float R = RHS[i];
156     Записывает в RHS[i] значение RHS[i + 1]
157     Записывает в RHS[i + 1] значение R - W * RHS[i + 1]
161 Обновляет RHS[Dim - 1] операцией /= с Diag[Dim - 1]
163 Цикл — for (int iRev = 2; iRev <= Dim; iRev++)
165   Объявляет — int i = Dim - iRev;
166   Если (i == Dim - 2)
168     Обновляет RHS[i] операцией -= с Upper[i] * RHS[i + 1]
170   Иначе
172     Обновляет RHS[i] операцией -= с Upper[i] * RHS[i + 1] + Lower[i + 1] * RHS[i + 2]
174   Обновляет RHS[i] операцией /= с Diag[i]
```

<a id="sym-250366"></a>

## FHairCardGenNaturalCubicSplines::MakeSpline

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenNaturalCubicSplines.h, строка 23 · prototype

```
void FHairCardGenNaturalCubicSplines::MakeSpline(const TArray<float> & Knots,const TArray<float> & Values)
```

[Разбор связанной реализации](symbols-0251.md#sym-250362)

<a id="sym-250367"></a>

## FHairCardGenNaturalCubicSplines::MakeBins

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenNaturalCubicSplines.h, строка 24 · prototype

```
void FHairCardGenNaturalCubicSplines::MakeBins()
```

[Разбор связанной реализации](symbols-0251.md#sym-250363)

<a id="sym-250368"></a>

## FHairCardGenNaturalCubicSplines::FindSpline

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenNaturalCubicSplines.h, строка 25 · prototype

```
SplineData const & FHairCardGenNaturalCubicSplines::FindSpline(float t) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250364)

<a id="sym-250369"></a>

## FHairCardGenNaturalCubicSplines::SolveTridiagonalSystem

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenNaturalCubicSplines.h, строка 26 · prototype

```
void FHairCardGenNaturalCubicSplines::SolveTridiagonalSystem(TArray<float> & Lower,TArray<float> & Diag,TArray<float> & Upper,TArray<float> & RHS)
```

[Разбор связанной реализации](symbols-0251.md#sym-250365)

<a id="sym-250370"></a>

## FHairCardGenNaturalCubicSplines::FHairCardGenNaturalCubicSplines

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenNaturalCubicSplines.h, строка 29 · prototype

```
FHairCardGenNaturalCubicSplines::FHairCardGenNaturalCubicSplines(const TArray<float> & Knots,const TArray<float> & Values)
```

[Разбор связанной реализации](symbols-0251.md#sym-250360)

<a id="sym-250371"></a>

## FHairCardGenNaturalCubicSplines::operator ()

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenNaturalCubicSplines.h, строка 30 · prototype

```
float FHairCardGenNaturalCubicSplines::operator ()(float t) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250361)

<a id="sym-250372"></a>

## SGroupSettingsListRow::SLATE_BEGIN_ARGS

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 45 · function

```
SGroupSettingsListRow::SLATE_BEGIN_ARGS(SGroupSettingsListRow)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-250373"></a>

## SGroupSettingsListRow::Construct

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 48 · prototype

```
void SGroupSettingsListRow::Construct(const FArguments & InArgs,TObjectPtr<UHairCardGeneratorGroupSettings> InGroupSettings,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0251.md#sym-250428)

<a id="sym-250374"></a>

## SGroupSettingsListRow::GenerateWidgetForColumn

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 50 · prototype

```
TSharedRef<SWidget> SGroupSettingsListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0251.md#sym-250429)

<a id="sym-250375"></a>

## SGroupSettingsListRow::TestGetIndex

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 53 · prototype

```
FText SGroupSettingsListRow::TestGetIndex() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250430)

<a id="sym-250376"></a>

## SGroupSettingsListRow::GetGroupFilterText

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 56 · prototype

```
FText SGroupSettingsListRow::GetGroupFilterText() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250431)

Комментарий исходника

```
Card group filter widget
```

<a id="sym-250377"></a>

## SGroupSettingsListRow::ReadTargetNumCards

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 59 · prototype

```
int32 SGroupSettingsListRow::ReadTargetNumCards() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250432)

Комментарий исходника

```
Number of cards widget
```

<a id="sym-250378"></a>

## SGroupSettingsListRow::WriteTargetNumCards

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 60 · prototype

```
void SGroupSettingsListRow::WriteTargetNumCards(int NumCards)
```

[Разбор связанной реализации](symbols-0251.md#sym-250433)

<a id="sym-250379"></a>

## SGroupSettingsListRow::ReadTargetNumTextures

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 63 · prototype

```
int32 SGroupSettingsListRow::ReadTargetNumTextures() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250434)

Комментарий исходника

```
Number of textures widget
```

<a id="sym-250380"></a>

## SGroupSettingsListRow::WriteTargetNumTextures

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 64 · prototype

```
void SGroupSettingsListRow::WriteTargetNumTextures(int NumTextures)
```

[Разбор связанной реализации](symbols-0251.md#sym-250435)

<a id="sym-250381"></a>

## SGroupSettingsListRow::ReadMaxFlyaways

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 67 · prototype

```
int32 SGroupSettingsListRow::ReadMaxFlyaways() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250436)

Комментарий исходника

```
Number of flyaway cards widget
```

<a id="sym-250382"></a>

## SGroupSettingsListRow::WriteMaxFlyaways

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 68 · prototype

```
void SGroupSettingsListRow::WriteMaxFlyaways(int MaxFlyaways)
```

[Разбор связанной реализации](symbols-0251.md#sym-250437)

<a id="sym-250383"></a>

## SGroupSettingsListRow::CheckEditableTriangles

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 71 · prototype

```
bool SGroupSettingsListRow::CheckEditableTriangles() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250438)

Комментарий исходника

```
Number of target triangles widget
```

<a id="sym-250384"></a>

## SGroupSettingsListRow::ReadTargetNumTriangles

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 72 · prototype

```
int32 SGroupSettingsListRow::ReadTargetNumTriangles() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250439)

<a id="sym-250385"></a>

## SGroupSettingsListRow::WriteTargetNumTriangles

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 73 · prototype

```
void SGroupSettingsListRow::WriteTargetNumTriangles(int NumTris)
```

[Разбор связанной реализации](symbols-0251.md#sym-250440)

<a id="sym-250386"></a>

## SGroupSettingsListRow::GetStrandCountText

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 76 · prototype

```
FText SGroupSettingsListRow::GetStrandCountText() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250441)

Комментарий исходника

```
Strand count widget
```

<a id="sym-250387"></a>

## SGroupSettingsListRow::GetGeneratedStateText

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 79 · prototype

```
FText SGroupSettingsListRow::GetGeneratedStateText() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250442)

Комментарий исходника

```
Settings group generation state widget
```

<a id="sym-250388"></a>

## SGroupSettingsListRow::DeleteSettingsGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 82 · prototype

```
FReply SGroupSettingsListRow::DeleteSettingsGroup()
```

[Разбор связанной реализации](symbols-0251.md#sym-250443)

Комментарий исходника

```
Remove Settings group (button widget)
```

<a id="sym-250389"></a>

## SGroupSettingsListRow::CheckDisabledOnReducePrevLOD

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 85 · prototype

```
bool SGroupSettingsListRow::CheckDisabledOnReducePrevLOD() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250444)

Комментарий исходника

```
Return false if reduce from previous LOD is selected
```

<a id="sym-250390"></a>

## SGroupSettingsListRow::GetIntPropertyMetadata

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 87 · prototype

```
int32 SGroupSettingsListRow::GetIntPropertyMetadata(FName PropertyName,FName MetadataField,int32 DefaultValue=0) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250445)

<a id="sym-250391"></a>

## SHairCardGenOptionsWindow::SLATE_BEGIN_ARGS

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 100 · function

```
SHairCardGenOptionsWindow::SLATE_BEGIN_ARGS(SHairCardGenOptionsWindow)
```

AST · строки 100–105

```
101 Инициализирует — : _SettingsObject(nullptr) , _WidgetWindow() , _MaxWindowHeight(0.0f) , _MaxWindowWidth(0.0f)
105 Пустое тело функции.
```

<a id="sym-250392"></a>

## SHairCardGenOptionsWindow::Construct

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 113 · prototype

```
void SHairCardGenOptionsWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0251.md#sym-250446)

<a id="sym-250393"></a>

## SHairCardGenOptionsWindow::SupportsKeyboardFocus

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 116 · function

```
bool SHairCardGenOptionsWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 116–116

```
116 Возвращает true
```

<a id="sym-250394"></a>

## SHairCardGenOptionsWindow::OnKeyDown

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 117 · prototype

```
FReply SHairCardGenOptionsWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0251.md#sym-250449)

<a id="sym-250395"></a>

## SHairCardGenOptionsWindow::SHairCardGenOptionsWindow

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 120 · function

```
SHairCardGenOptionsWindow::SHairCardGenOptionsWindow()
```

AST · строки 120–123

```
121 Инициализирует — : SettingsObject(nullptr) , bRunOnClose(false)
123 Пустое тело функции.
```

<a id="sym-250396"></a>

## SHairCardGenOptionsWindow::RunGenerationOnClose

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 125 · function

```
bool SHairCardGenOptionsWindow::RunGenerationOnClose() const
```

AST · строки 125–125

```
125 Возвращает bRunOnClose
```

<a id="sym-250397"></a>

## SHairCardGenOptionsWindow::SetFocusPostConstruct

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 128 · prototype

```
EActiveTimerReturnType SHairCardGenOptionsWindow::SetFocusPostConstruct(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0251.md#sym-250450)

<a id="sym-250398"></a>

## SHairCardGenOptionsWindow::CanRunGeneration

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 129 · prototype

```
bool SHairCardGenOptionsWindow::CanRunGeneration() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250447)

<a id="sym-250399"></a>

## SHairCardGenOptionsWindow::CanOpenAdvancedSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 130 · prototype

```
bool SHairCardGenOptionsWindow::CanOpenAdvancedSettings() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250448)

<a id="sym-250400"></a>

## SHairCardGenOptionsWindow::OnAddSettingsGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 132 · prototype

```
FReply SHairCardGenOptionsWindow::OnAddSettingsGroup()
```

[Разбор связанной реализации](symbols-0251.md#sym-250451)

<a id="sym-250401"></a>

## SHairCardGenOptionsWindow::OnEditClick

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 133 · prototype

```
FReply SHairCardGenOptionsWindow::OnEditClick()
```

[Разбор связанной реализации](symbols-0251.md#sym-250452)

<a id="sym-250402"></a>

## SHairCardGenOptionsWindow::OnGenerateClick

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 134 · prototype

```
FReply SHairCardGenOptionsWindow::OnGenerateClick()
```

[Разбор связанной реализации](symbols-0251.md#sym-250455)

<a id="sym-250403"></a>

## SHairCardGenOptionsWindow::OnCancelClick

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 135 · prototype

```
FReply SHairCardGenOptionsWindow::OnCancelClick()
```

[Разбор связанной реализации](symbols-0251.md#sym-250453)

<a id="sym-250404"></a>

## SHairCardGenOptionsWindow::OnResetToDefaultClick

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 136 · prototype

```
FReply SHairCardGenOptionsWindow::OnResetToDefaultClick() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250454)

<a id="sym-250405"></a>

## SHairCardGenOptionsWindow::GetTargetAssetName

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 138 · prototype

```
FText SHairCardGenOptionsWindow::GetTargetAssetName() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250459)

<a id="sym-250406"></a>

## SHairCardGenOptionsWindow::GetErrorIcon

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 140 · prototype

```
const FSlateBrush * SHairCardGenOptionsWindow::GetErrorIcon() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250460)

<a id="sym-250407"></a>

## SHairCardGenOptionsWindow::GetErrorIconVisibility

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 141 · prototype

```
EVisibility SHairCardGenOptionsWindow::GetErrorIconVisibility() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250461)

<a id="sym-250408"></a>

## SHairCardGenOptionsWindow::GetErrorIconTooltip

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 142 · prototype

```
FText SHairCardGenOptionsWindow::GetErrorIconTooltip() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250462)

<a id="sym-250409"></a>

## SHairCardGenOptionsWindow::GetGenerateButtonTooltip

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 143 · prototype

```
FText SHairCardGenOptionsWindow::GetGenerateButtonTooltip() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250463)

<a id="sym-250410"></a>

## SHairCardGenOptionsWindow::OnEditGroupSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 145 · prototype

```
void SHairCardGenOptionsWindow::OnEditGroupSettings(TObjectPtr<UHairCardGeneratorGroupSettings> GroupSettings)
```

[Разбор связанной реализации](symbols-0251.md#sym-250456)

<a id="sym-250411"></a>

## SHairCardGenOptionsWindow::IsForceRegen

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 147 · prototype

```
ECheckBoxState SHairCardGenOptionsWindow::IsForceRegen() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250457)

<a id="sym-250412"></a>

## SHairCardGenOptionsWindow::OnForceRegenToggle

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 148 · prototype

```
void SHairCardGenOptionsWindow::OnForceRegenToggle(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0251.md#sym-250458)

<a id="sym-250413"></a>

## SHairCardGenOptionsWindow::GetListSelectionMode

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 150 · function

```
ESelectionMode::Type SHairCardGenOptionsWindow::GetListSelectionMode() const
```

AST · строки 150–150

```
150 Возвращает ESelectionMode::Single
```

<a id="sym-250414"></a>

## SHairCardGenOptionsWindow::OnGenerateOptionListRow

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 151 · prototype

```
TSharedRef<ITableRow> SHairCardGenOptionsWindow::OnGenerateOptionListRow(TObjectPtr<UHairCardGeneratorGroupSettings> InGroupSettings,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0251.md#sym-250464)

<a id="sym-250415"></a>

## SHairCardGroupSettingsWindow::SLATE_BEGIN_ARGS

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 175 · function

```
SHairCardGroupSettingsWindow::SLATE_BEGIN_ARGS(SHairCardGroupSettingsWindow)
```

AST · строки 175–181

```
176 Инициализирует — : _FilterGroupIndex(0) , _SettingsObject(nullptr) , _WidgetWindow() , _MaxWindowHeight(0.0f) , _MaxWindowWidth(0.0f)
181 Пустое тело функции.
```

<a id="sym-250416"></a>

## SHairCardGroupSettingsWindow::Construct

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 191 · prototype

```
void SHairCardGroupSettingsWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0251.md#sym-250465)

<a id="sym-250417"></a>

## SHairCardGroupSettingsWindow::SupportsKeyboardFocus

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 194 · function

```
bool SHairCardGroupSettingsWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 194–194

```
194 Возвращает true
```

<a id="sym-250418"></a>

## SHairCardGroupSettingsWindow::OnKeyDown

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 195 · prototype

```
FReply SHairCardGroupSettingsWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0251.md#sym-250466)

<a id="sym-250419"></a>

## SHairCardGroupSettingsWindow::SHairCardGroupSettingsWindow

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 198 · function

```
SHairCardGroupSettingsWindow::SHairCardGroupSettingsWindow()
```

AST · строки 198–200

```
199 Инициализирует — : SettingsObject(nullptr)
200 Пустое тело функции.
```

<a id="sym-250420"></a>

## SHairCardGroupSettingsWindow::SetFocusPostConstruct

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 203 · prototype

```
EActiveTimerReturnType SHairCardGroupSettingsWindow::SetFocusPostConstruct(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0251.md#sym-250468)

<a id="sym-250421"></a>

## SHairCardGroupSettingsWindow::OnOkClick

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 204 · prototype

```
FReply SHairCardGroupSettingsWindow::OnOkClick()
```

[Разбор связанной реализации](symbols-0251.md#sym-250469)

<a id="sym-250422"></a>

## SHairCardGroupSettingsWindow::OnResetToDefaultClick

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 205 · prototype

```
FReply SHairCardGroupSettingsWindow::OnResetToDefaultClick() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250470)

<a id="sym-250423"></a>

## SHairCardGroupSettingsWindow::GetIntermediateTargetName

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 206 · prototype

```
FText SHairCardGroupSettingsWindow::GetIntermediateTargetName() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250467)

<a id="sym-250424"></a>

## HairCardGenWindow_Impl::IsValidPath

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 225 · prototype

```
bool HairCardGenWindow_Impl::IsValidPath(const FDirectoryPath & ContentPath,const FString & PkgName)
```

[Разбор связанной реализации](symbols-0251.md#sym-250471)

<a id="sym-250425"></a>

## HairCardGenWindow_Impl::DoFilesExist

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 226 · prototype

```
bool HairCardGenWindow_Impl::DoFilesExist(const FDirectoryPath & ContentPath,const FString & PkgName)
```

[Разбор связанной реализации](symbols-0251.md#sym-250472)

<a id="sym-250426"></a>

## HairCardGenWindow_Impl::PromptGroupSettingsDialog

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 228 · prototype

```
bool HairCardGenWindow_Impl::PromptGroupSettingsDialog(TSharedPtr<SWindow> ParentWindow,TObjectPtr<UHairCardGeneratorPluginSettings> Settings,int FilterGroupIndex)
```

[Разбор связанной реализации](symbols-0251.md#sym-250473)

<a id="sym-250427"></a>

## HairCardGenWindow_Utils::PromptUserWithHairCardGenDialog

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 235 · function

```
bool HairCardGenWindow_Utils::PromptUserWithHairCardGenDialog(UHairCardGeneratorPluginSettings * SettingsObject)
```

AST · строки 235–279

```
237 Объявляет — TSharedPtr<SWindow> ParentWindow;
238 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
240   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
241   Записывает в ParentWindow значение MainFrame.GetParentWindow()
248 Объявляет — const float WindowWidth = 600.0f;
249 Объявляет — const float WindowHeight = 400.0f;
250 Объявляет — FVector2D WindowSize = FVector2D(WindowWidth, WindowHeight);
252 Объявляет — FSlateRect WorkAreaRect = FSlateApplicationBase::Get().GetPreferredWorkArea();
253 Объявляет — FVector2D DisplayTopLeft(WorkAreaRect.Left, WorkAreaRect.Top);
254 Объявляет — FVector2D DisplaySize(WorkAreaRect.Right - WorkAreaRect.Left, WorkAreaRect.Bottom - WorkAreaRect.Top);
256 Объявляет — float ScaleFactor = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(DisplayTopLeft.X, DisplayTopLeft.Y);
257 Обновляет WindowSize операцией *= с ScaleFactor
259 Объявляет — FVector2D WindowPosition = (DisplayTopLeft + (DisplaySize - WindowSize) / 2.0f) / ScaleFactor;
261 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("HairCardSettings.Title", "Card Generation Settings")) .SizingRule(ESizingRule::UserSized) .AutoCenter(EAutoCenter::None) .ClientSize(WindowSize) .ScreenPosition(WindowPosition);
268 Объявляет — TSharedPtr<SHairCardGenOptionsWindow> HairCardGenWindow;
269 Вызывает Window->SetContent ( SAssignNew(HairCardGenWindow, SHairCardGenOptionsWindow) .SettingsObject(SettingsObject) .WidgetWindow(Window) )
276 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, /*bSlowTaskWindow =*/false)
278 Возвращает HairCardGenWindow->RunGenerationOnClose()
```

<a id="sym-250428"></a>

## SGroupSettingsListRow::Construct

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 284 · function

```
void SGroupSettingsListRow::Construct(const FArguments & InArgs,TObjectPtr<UHairCardGeneratorGroupSettings> InGroupSettings,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 284–288

```
286 Записывает в GroupSettingsRow значение InGroupSettings
287 Вызывает FSuperRowType::Construct( FSuperRowType::FArguments().Padding(0), InOwnerTableView)
```

<a id="sym-250429"></a>

## SGroupSettingsListRow::GenerateWidgetForColumn

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 290 · function

```
TSharedRef<SWidget> SGroupSettingsListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 290–373

```
292 Если ( ColumnName == TEXT("SettingsIndex") )
294   Возвращает SNew(STextBlock) .Text(this, &SGroupSettingsListRow::TestGetIndex)
297 Иначе
297   Если ( ColumnName == TEXT("CardGroupFilter") )
299     Возвращает SNew(STextBlock) .Text(this, &SGroupSettingsListRow::GetGroupFilterText) .ToolTipText(LOCTEXT("HairCardSettings.CardGroupFilter.ToolTip", "The card groups to which these settings apply"))
303   Иначе
303     Если ( ColumnName == TEXT("TargetNumCards") )
305       Возвращает SNew(SSpinBox<int>) .MinValue(GetIntPropertyMetadata(GET_MEMBER_NAME_CHECKED(UHairCardGeneratorGroupSettings, TargetNumberOfCards), TEXT("ClampMin"), 1)) .MaxValue(GetIntPropertyMetadata(GET_MEMBER_NAME_CHECKED(UHairCardGeneratorGroupSettings, TargetNumberOfCards), TEXT("ClampMax"), 10000)) .Value(this, &SGroupSettingsListRow::ReadTargetNumCards) .OnValueChanged(this, &SGroupSettingsListRow::WriteTargetNumCards) .IsEnabled(this, &SGroupSettingsListRow::CheckDisabledOnReducePrevLOD) .ToolTipText(LOCTEXT("HairCardSettings.TargetNumCards.ToolTip", "The number of cards to generate"))
313     Иначе
313       Если ( ColumnName == TEXT("TargetNumTextures") )
315         Возвращает SNew(SSpinBox<int>) .MinValue(GetIntPropertyMetadata(GET_MEMBER_NAME_CHECKED(UHairCardGeneratorGroupSettings, NumberOfTexturesInAtlas), TEXT("ClampMin"), 1)) .MaxValue(GetIntPropertyMetadata(GET_MEMBER_NAME_CHECKED(UHairCardGeneratorGroupSettings, NumberOfTexturesInAtlas), TEXT("ClampMax"), 300)) .Value(this, &SGroupSettingsListRow::ReadTargetNumTextures) .OnValueChanged(this, &SGroupSettingsListRow::WriteTargetNumTextures) .IsEnabled(this, &SGroupSettingsListRow::CheckDisabledOnReducePrevLOD) .ToolTipText(LOCTEXT("HairCardSettings.TargetNumTextures.ToolTip.InvalidTextureNum", "The number of textures to generate (must be <= number of cards)"))
323       Иначе
323         Если ( ColumnName == TEXT("MaxFlyaways") )
325           Возвращает SNew(SSpinBox<int>) .MinValue(GetIntPropertyMetadata(GET_MEMBER_NAME_CHECKED(UHairCardGeneratorGroupSettings, MaxNumberOfFlyaways), TEXT("ClampMin"), 0)) .MaxValue(GetIntPropertyMetadata(GET_MEMBER_NAME_CHECKED(UHairCardGeneratorGroupSettings, MaxNumberOfFlyaways), TEXT("ClampMax"), 1000)) .Value(this, &SGroupSettingsListRow::ReadMaxFlyaways) .OnValueChanged(this, &SGroupSettingsListRow::WriteMaxFlyaways) .ToolTipText(LOCTEXT("HairCardSettings.MaxFlyaways.ToolTip", "The maximum number of flyaway cards (single distinct strand cards) to allow"))
332         Иначе
332           Если ( ColumnName == TEXT("TargetNumTriangles") )
334             Возвращает SNew(SSpinBox<int>) .MinValue(GetIntPropertyMetadata(GET_MEMBER_NAME_CHECKED(UHairCardGeneratorGroupSettings, TargetTriangleCount), TEXT("ClampMin"), 2)) .MaxValue(GetIntPropertyMetadata(GET_MEMBER_NAME_CHECKED(UHairCardGeneratorGroupSettings, TargetTriangleCount), TEXT("ClampMax"), 100000)) .Value(this, &SGroupSettingsListRow::ReadTargetNumTriangles) .OnValueChanged(this, &SGroupSettingsListRow::WriteTargetNumTriangles) .IsEnabled(this, &SGroupSettingsListRow::CheckEditableTriangles) .ToolTipText(LOCTEXT("HairCardSettings.TargetTriangles.ToolTip", "The total number of triangles to use for all cards (approximate)"))
342           Иначе
342             Если ( ColumnName == TEXT("NumStrands") )
344               Возвращает SNew(STextBlock) .Text(this, &SGroupSettingsListRow::GetStrandCountText) .ToolTipText(LOCTEXT("HairCardSettings.NumStrands.ToolTip", "The number of strands these settings will apply to"))
348             Иначе
348               Если ( ColumnName == TEXT("IsGenerated") )
350                 Возвращает SNew(STextBlock) .Text(this, &SGroupSettingsListRow::GetGeneratedStateText) .ToolTipText(LOCTEXT("HairCardSettings.IsGenerated.ToolTip", "Indicates whether cards and textures have already been generated using these settings"))
354               Иначе
354                 Если ( ColumnName == TEXT("AddDeleteRow") )
356                   Возвращает SNew(SButton) .ButtonStyle( FAppStyle::Get(), "HoverHintOnly" ) .ToolTipText(LOCTEXT("HairCardSettings.RemoveGroup.ToolTip", "Remove this settings group")) .OnClicked( this, &SGroupSettingsListRow::DeleteSettingsGroup ) // .ForegroundColor(FSlateColor::UseForeground()) .HAlign( HAlign_Center ) .VAlign( VAlign_Center ) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) ]
370 Возвращает SNew(STextBlock) . Text( FText::Format( LOCTEXT("HairCardSettings.UnsupprtedColumn", "Unsupported Column: {0}"), FText::FromName( ColumnName ) ) )
```

<a id="sym-250430"></a>

## SGroupSettingsListRow::TestGetIndex

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 375 · function

```
FText SGroupSettingsListRow::TestGetIndex() const
```

AST · строки 375–379

```
378 Возвращает FText::Format(LOCTEXT("HairCardSettings.SettingsIndex", "{0}"), FText::AsNumber(IndexInList))
```

<a id="sym-250431"></a>

## SGroupSettingsListRow::GetGroupFilterText

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 381 · function

```
FText SGroupSettingsListRow::GetGroupFilterText() const
```

AST · строки 381–396

```
383 Объявляет — TStringBuilder<256> ListBuilder;
384 Вызывает ListBuilder.AppendChar(TCHAR('['))
385 Перебор — for ( FName id : GroupSettingsRow->ApplyToCardGroups )
387   Вызывает ListBuilder.Appendf(TEXT("%s, "), *id.ToString())
389 Если ( GroupSettingsRow->ApplyToCardGroups.Num() > 0 )
391   Вызывает ListBuilder.RemoveSuffix(2)
393 Вызывает ListBuilder.AppendChar(TCHAR(']'))
395 Возвращает FText::Format(LOCTEXT("HairCardSettings.CardGroupFilter", "{0}"), FText::FromString(FString(ListBuilder)))
```

<a id="sym-250432"></a>

## SGroupSettingsListRow::ReadTargetNumCards

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 398 · function

```
int32 SGroupSettingsListRow::ReadTargetNumCards() const
```

AST · строки 398–401

```
400 Возвращает GroupSettingsRow->TargetNumberOfCards
```

<a id="sym-250433"></a>

## SGroupSettingsListRow::WriteTargetNumCards

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 403 · function

```
void SGroupSettingsListRow::WriteTargetNumCards(int NumCards)
```

Выполняет присваивание GroupSettingsRow->TargetNumberOfCards из NumCards. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 403–406

```
405 Записывает в GroupSettingsRow->TargetNumberOfCards значение NumCards
```

<a id="sym-250434"></a>

## SGroupSettingsListRow::ReadTargetNumTextures

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 408 · function

```
int32 SGroupSettingsListRow::ReadTargetNumTextures() const
```

AST · строки 408–411

```
410 Возвращает GroupSettingsRow->NumberOfTexturesInAtlas
```

<a id="sym-250435"></a>

## SGroupSettingsListRow::WriteTargetNumTextures

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 413 · function

```
void SGroupSettingsListRow::WriteTargetNumTextures(int NumTextures)
```

Выполняет присваивание GroupSettingsRow->NumberOfTexturesInAtlas из NumTextures. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 413–416

```
415 Записывает в GroupSettingsRow->NumberOfTexturesInAtlas значение NumTextures
```

<a id="sym-250436"></a>

## SGroupSettingsListRow::ReadMaxFlyaways

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 418 · function

```
int32 SGroupSettingsListRow::ReadMaxFlyaways() const
```

AST · строки 418–421

```
420 Возвращает GroupSettingsRow->MaxNumberOfFlyaways
```

<a id="sym-250437"></a>

## SGroupSettingsListRow::WriteMaxFlyaways

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 423 · function

```
void SGroupSettingsListRow::WriteMaxFlyaways(int MaxFlyaways)
```

Выполняет присваивание GroupSettingsRow->MaxNumberOfFlyaways из MaxFlyaways. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 423–426

```
425 Записывает в GroupSettingsRow->MaxNumberOfFlyaways значение MaxFlyaways
```

<a id="sym-250438"></a>

## SGroupSettingsListRow::CheckEditableTriangles

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 428 · function

```
bool SGroupSettingsListRow::CheckEditableTriangles() const
```

AST · строки 428–431

```
430 Возвращает GroupSettingsRow->UseAdaptiveSubdivision
```

<a id="sym-250439"></a>

## SGroupSettingsListRow::ReadTargetNumTriangles

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 433 · function

```
int32 SGroupSettingsListRow::ReadTargetNumTriangles() const
```

AST · строки 433–436

```
435 Возвращает GroupSettingsRow->TargetTriangleCount
```

<a id="sym-250440"></a>

## SGroupSettingsListRow::WriteTargetNumTriangles

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 438 · function

```
void SGroupSettingsListRow::WriteTargetNumTriangles(int NumTris)
```

Выполняет присваивание GroupSettingsRow->TargetTriangleCount из NumTris. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 438–441

```
440 Записывает в GroupSettingsRow->TargetTriangleCount значение NumTris
```

<a id="sym-250441"></a>

## SGroupSettingsListRow::GetStrandCountText

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 443 · function

```
FText SGroupSettingsListRow::GetStrandCountText() const
```

AST · строки 443–446

```
445 Возвращает FText::Format(LOCTEXT("HairCardSettings.GroupStrandCount", "{0}"), FText::AsNumber(GroupSettingsRow->GetStrandCount()))
```

<a id="sym-250442"></a>

## SGroupSettingsListRow::GetGeneratedStateText

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 448 · function

```
FText SGroupSettingsListRow::GetGeneratedStateText() const
```

AST · строки 448–459

```
451 Объявляет — uint8 NeedGenerateFlags = GroupSettingsRow->GetFilterGroupGeneratedFlags();
452 Если ( NeedGenerateFlags == (uint8)EHairCardGenerationPipeline::None )
453   Возвращает FText::Format(LOCTEXT("HairCardSettings.GroupGenerate", "{0}"), FText::FromString(TEXT("No")))
455 Если ( NeedGenerateFlags == (uint8)EHairCardGenerationPipeline::All )
456   Возвращает FText::Format(LOCTEXT("HairCardSettings.GroupGenerate", "{0}"), FText::FromString(TEXT("Yes")))
458 Возвращает FText::Format(LOCTEXT("HairCardSettings.GroupGenerate", "{0}"), FText::FromString(TEXT("Partial")))
```

<a id="sym-250443"></a>

## SGroupSettingsListRow::DeleteSettingsGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 461 · function

```
FReply SGroupSettingsListRow::DeleteSettingsGroup()
```

AST · строки 461–465

```
463 Вызывает GroupSettingsRow->RemoveSettingsFilterGroup()
464 Возвращает FReply::Handled()
```

<a id="sym-250444"></a>

## SGroupSettingsListRow::CheckDisabledOnReducePrevLOD

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 467 · function

```
bool SGroupSettingsListRow::CheckDisabledOnReducePrevLOD() const
```

AST · строки 467–471

```
470 Возвращает !GroupSettingsRow->GetReduceFromPreviousLOD()
```

<a id="sym-250445"></a>

## SGroupSettingsListRow::GetIntPropertyMetadata

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 473 · function

```
int32 SGroupSettingsListRow::GetIntPropertyMetadata(FName PropertyName,FName MetadataField,int32 DefaultValue) const
```

AST · строки 473–491

```
475 Цикл — for (TFieldIterator<FProperty> PropertyIt(GroupSettingsRow->GetClass()); PropertyIt; ++PropertyIt)
477   Если (PropertyIt->GetFName() != PropertyName)
479     Переходит к следующей итерации — continue;
482   Если ( !PropertyIt->HasMetaData(MetadataField) )
484     Возвращает DefaultValue
487   Возвращает PropertyIt->GetIntMetaData(MetadataField)
490 Возвращает DefaultValue
```

<a id="sym-250446"></a>

## SHairCardGenOptionsWindow::Construct

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 497 · function

```
void SHairCardGenOptionsWindow::Construct(const FArguments & InArgs)
```

AST · строки 497–652

```
499 Записывает в SettingsObject значение InArgs._SettingsObject
500 Записывает в WidgetWindow значение InArgs._WidgetWindow
502 Вызывает check(SettingsObject)
504 Объявляет — TSharedPtr<SBox> HeaderBox;
505 Объявляет — TSharedPtr<SBox> DetailsBox;
506 Операция — this->ChildSlot [ SNew(SScrollBox) +SScrollBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SAssignNew(HeaderBox, SBox) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SAssignNew(DetailsBox, SBox) .MaxDesiredHeight(500.0f) .WidthOverride(700.0f) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SAssignNew(GroupSettingsListView, SListView<TObjectPtr<UHairCardGeneratorGroupSettings>>) .ListItemsSource(&SettingsObject->GetFilterGroupSettings()) .OnGenerateRow(this, &SHairCardGenOptionsWindow::OnGenerateOptionListRow) .SelectionMode(this, &SHairCardGenOptionsWindow::GetListSelectionMode) .OnMouseButtonDoubleClick(this, &SHairCardGenOptionsWindow::OnEditGroupSettings) .HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column("SettingsIndex").DefaultLabel(LOCTEXT("HairCardSettings.SettingsIndex.Header", "Id")).FixedWidth(30) + SHeaderRow::Column("CardGroupFilter").DefaultLabel(LOCTEXT("HairCardSettings.CardGroupFilter.Header", "Card Groups")) + SHeaderRow::Column("TargetNumCards").DefaultLabel(LOCTEXT("HairCardSettings.TargetNumCards.Header", "# Cards")) + SHeaderRow::Column("TargetNumTextures").DefaultLabel(LOCTEXT("HairCardSettings.TargetNumTextures.Header", "# Textures")) + SHeaderRow::Column("TargetNumTriangles").DefaultLabel(LOCTEXT("HairCardSettings.TargetNumTriangles.Header", "# Triangles")) + SHeaderRow::Column("MaxFlyaways").DefaultLabel(LOCTEXT("HairCardSettings.MaxFlyaways.Header", "Max Flyaway Cards")) + SHeaderRow::Column("NumStrands").DefaultLabel(LOCTEXT("HairCardSettings.StrandCount.Header", "Strand Count")) + SHeaderRow::Column("IsGenerated").DefaultLabel(LOCTEXT("HairCardSettings.GroupGenerate.Header", "Generate")) + SHeaderRow::Column("AddDeleteRow").FixedWidth(50) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "HoverHintOnly" ) .OnClicked(this, &SHairCardGenOptionsWindow::OnAddSettingsGroup) .ToolTipText(LOCTEXT("HairCardSettings.AddSettingsGroup.ToolTip", "Add new settings group")) .HAlign( HAlign_Center ) .VAlign( VAlign_Center ) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) ] ] ) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SUniformGridPanel) .SlotPadding(1) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("HairCardSettings.GroupEditSettings", "Advanced...")) .ToolTipText(LOCTEXT("HairCardSettings.GroupEditSettings.ToolTip", "Edit advanced settings for currently selected hair card group.")) .OnClicked(this, &SHairCardGenOptionsWindow::OnEditClick) .IsEnabled(this, &SHairCardGenOptionsWindow::CanOpenAdvancedSettings) ] + SUniformGridPanel::Slot(2, 0) [ SNew(SCheckBox) .HAlign(HAlign_Right) .ToolTipText(LOCTEXT("HairCardSettings.ForceRegen.ToolTip", "Force full regeneration")) .IsChecked(this, &SHairCardGenOptionsWindow::IsForceRegen) .OnCheckStateChanged(this, &SHairCardGenOptionsWindow::OnForceRegenToggle) [ SNew(STextBlock).Text(LOCTEXT("HairCardSettings.ForceRegen", "Force Regenerate")) ] ] + SUniformGridPanel::Slot(3, 0) [ SAssignNew(RunButton, SPrimaryButton) .Text(LOCTEXT("HairCardSettings.Generate", "Generate")) .ToolTipText(this, &SHairCardGenOptionsWindow::GetGenerateButtonTooltip) .OnClicked(this, &SHairCardGenOptionsWindow::OnGenerateClick) .IsEnabled(this, &SHairCardGenOptionsWindow::CanRunGeneration) ] + SUniformGridPanel::Slot(4, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("HairCardSettings.Cancel", "Cancel")) .ToolTipText(LOCTEXT("HairCardSettings.Cancel.ToolTip", "Cancel hair card generation.")) .OnClicked(this, &SHairCardGenOptionsWindow::OnCancelClick) ] ] ] ]
606 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
607 Объявляет — FDetailsViewArgs DetailsViewArgs;
608 Записывает в DetailsViewArgs.bAllowSearch значение false
609 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
610 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
612 Вызывает DetailsBox->SetContent(DetailsView->AsShared())
614 Вызывает HeaderBox->SetContent( SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(2.0f, 0.0f)) [ SNew(SImage) .Image(this, &SHairCardGenOptionsWindow::GetErrorIcon) .ToolTipText(this, &SHairCardGenOptionsWindow::GetErrorIconTooltip) .Visibility(this, &SHairCardGenOptionsWindow::GetErrorIconVisibility) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SHairCardGenOptionsWindow::GetTargetAssetName) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(2.0f, 0.0f)) [ SNew(SButton) .Text(LOCTEXT("HairCardSettings.ResetOptions", "Reset hair card solver settings to defaults")) .OnClicked(this, &SHairCardGenOptionsWindow::OnResetToDefaultClick) ] ] )
648 Вызывает DetailsView->SetObject(SettingsObject)
649 Вызывает GroupSettingsListView->RequestListRefresh()
651 Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SHairCardGenOptionsWindow::SetFocusPostConstruct))
```

<a id="sym-250447"></a>

## SHairCardGenOptionsWindow::CanRunGeneration

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 655 · function

```
bool SHairCardGenOptionsWindow::CanRunGeneration() const
```

AST · строки 655–664

```
657 Объявляет — TMap<uint32,uint32> ErrorCountMap;
658 Вызывает SettingsObject->ValidateStrandFilters(ErrorCountMap)
660 Если ( ErrorCountMap.Num() > 0 )
661   Возвращает false
663 Возвращает HairCardGenWindow_Impl::IsValidPath(SettingsObject->DestinationPath, SettingsObject->BaseFilename)
```

<a id="sym-250448"></a>

## SHairCardGenOptionsWindow::CanOpenAdvancedSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 666 · function

```
bool SHairCardGenOptionsWindow::CanOpenAdvancedSettings() const
```

AST · строки 666–670

```
668 Объявляет — int SelectCount = GroupSettingsListView->GetNumItemsSelected();
669 Возвращает !SettingsObject->bReduceCardsFromPreviousLOD && (SelectCount == 1)
```

<a id="sym-250449"></a>

## SHairCardGenOptionsWindow::OnKeyDown

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 672 · function

```
FReply SHairCardGenOptionsWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 672–684

```
674 Если (InKeyEvent.GetKey() == EKeys::Escape)
676   Возвращает OnCancelClick()
678 Иначе
678   Если ( InKeyEvent.GetKey() == EKeys::Enter && CanRunGeneration() )
680     Возвращает OnGenerateClick()
683 Возвращает FReply::Unhandled()
```

<a id="sym-250450"></a>

## SHairCardGenOptionsWindow::SetFocusPostConstruct

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 686 · function

```
EActiveTimerReturnType SHairCardGenOptionsWindow::SetFocusPostConstruct(double InCurrentTime,float InDeltaTime)
```

AST · строки 686–694

```
688 Если (RunButton.IsValid())
690   Вызывает FSlateApplication::Get().SetKeyboardFocus(RunButton, EFocusCause::SetDirectly)
693 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-250451"></a>

## SHairCardGenOptionsWindow::OnAddSettingsGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 696 · function

```
FReply SHairCardGenOptionsWindow::OnAddSettingsGroup()
```

AST · строки 696–700

```
698 Вызывает SettingsObject->AddNewSettingsFilterGroup()
699 Возвращает FReply::Handled()
```

<a id="sym-250452"></a>

## SHairCardGenOptionsWindow::OnEditClick

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 702 · function

```
FReply SHairCardGenOptionsWindow::OnEditClick()
```

AST · строки 702–710

```
704 Объявляет — TArray<TObjectPtr<UHairCardGeneratorGroupSettings>> selectedItems;
705 Объявляет — int count = GroupSettingsListView->GetSelectedItems(selectedItems);
706 Если ( count == 1 )
707   Вызывает OnEditGroupSettings(selectedItems[0])
709 Возвращает FReply::Handled()
```

<a id="sym-250453"></a>

## SHairCardGenOptionsWindow::OnCancelClick

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 712 · function

```
FReply SHairCardGenOptionsWindow::OnCancelClick()
```

AST · строки 712–719

```
714 Если (WidgetWindow.IsValid())
716   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
718 Возвращает FReply::Handled()
```

<a id="sym-250454"></a>

## SHairCardGenOptionsWindow::OnResetToDefaultClick

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 721 · function

```
FReply SHairCardGenOptionsWindow::OnResetToDefaultClick() const
```

AST · строки 721–726

```
723 Вызывает SettingsObject->ResetToDefault(FString(), FString())
724 Вызывает DetailsView->SetObject(SettingsObject, true)
725 Возвращает FReply::Handled()
```

<a id="sym-250455"></a>

## SHairCardGenOptionsWindow::OnGenerateClick

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 728 · function

```
FReply SHairCardGenOptionsWindow::OnGenerateClick()
```

AST · строки 728–736

```
730 Записывает в bRunOnClose значение true
731 Если (WidgetWindow.IsValid())
733   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
735 Возвращает FReply::Handled()
```

<a id="sym-250456"></a>

## SHairCardGenOptionsWindow::OnEditGroupSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 738 · function

```
void SHairCardGenOptionsWindow::OnEditGroupSettings(TObjectPtr<UHairCardGeneratorGroupSettings> FilterGroupSettings)
```

AST · строки 738–748

```
740 Если ( FilterGroupSettings == nullptr || !CanOpenAdvancedSettings() )
741   Завершает вызов без значения
743 Объявляет — int FilterGroupIndex = SettingsObject->GetFilterGroupSettings().Find(FilterGroupSettings);
744 Если ( FilterGroupIndex == INDEX_NONE )
745   Завершает вызов без значения
747 Вызывает HairCardGenWindow_Impl::PromptGroupSettingsDialog(WidgetWindow.Pin(), SettingsObject, FilterGroupIndex)
```

<a id="sym-250457"></a>

## SHairCardGenOptionsWindow::IsForceRegen

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 750 · function

```
ECheckBoxState SHairCardGenOptionsWindow::IsForceRegen() const
```

AST · строки 750–753

```
752 Возвращает (SettingsObject->GetForceRegenerate()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-250458"></a>

## SHairCardGenOptionsWindow::OnForceRegenToggle

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 755 · function

```
void SHairCardGenOptionsWindow::OnForceRegenToggle(ECheckBoxState NewState)
```

Передаёт управление SettingsObject->SetForceRegenerate с аргументами NewState == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 755–758

```
757 Вызывает SettingsObject->SetForceRegenerate(NewState == ECheckBoxState::Checked)
```

<a id="sym-250459"></a>

## SHairCardGenOptionsWindow::GetTargetAssetName

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 760 · function

```
FText SHairCardGenOptionsWindow::GetTargetAssetName() const
```

Возвращает результат FText::FromString с аргументами SettingsObject->BaseFilename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 760–763

```
762 Возвращает FText::FromString(SettingsObject->BaseFilename)
```

<a id="sym-250460"></a>

## SHairCardGenOptionsWindow::GetErrorIcon

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 765 · function

```
const FSlateBrush * SHairCardGenOptionsWindow::GetErrorIcon() const
```

AST · строки 765–776

```
767 Объявляет — TMap<uint32,uint32> ErrorCountMap;
768 Вызывает SettingsObject->ValidateStrandFilters(ErrorCountMap)
769 Если ( ErrorCountMap.Num() > 0 )
770   Возвращает FAppStyle::Get().GetBrush("Icons.ErrorWithColor")
772 Если (!HairCardGenWindow_Impl::IsValidPath(SettingsObject->DestinationPath, SettingsObject->BaseFilename))
773   Возвращает FAppStyle::Get().GetBrush("Icons.ErrorWithColor")
775 Возвращает FAppStyle::Get().GetBrush("Icons.WarningWithColor")
```

<a id="sym-250461"></a>

## SHairCardGenOptionsWindow::GetErrorIconVisibility

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 778 · function

```
EVisibility SHairCardGenOptionsWindow::GetErrorIconVisibility() const
```

AST · строки 778–794

```
780 Объявляет — TMap<uint32,uint32> ErrorCountMap;
781 Объявляет — bool HasUnassignedStrands = SettingsObject->ValidateStrandFilters(ErrorCountMap);
782 Если ( ErrorCountMap.Num() > 0 || HasUnassignedStrands )
784   Возвращает EVisibility::Visible
787 Если (!HairCardGenWindow_Impl::IsValidPath(SettingsObject->DestinationPath, SettingsObject->BaseFilename))
789   Возвращает EVisibility::Visible
792 Возвращает HairCardGenWindow_Impl::DoFilesExist(SettingsObject->DestinationPath, SettingsObject->BaseFilename) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-250462"></a>

## SHairCardGenOptionsWindow::GetErrorIconTooltip

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 796 · function

```
FText SHairCardGenOptionsWindow::GetErrorIconTooltip() const
```

AST · строки 796–814

```
798 Объявляет — TMap<uint32,uint32> ErrorCountMap;
799 Объявляет — bool HasUnassignedStrands = SettingsObject->ValidateStrandFilters(ErrorCountMap);
800 Если ( ErrorCountMap.Num() > 0 )
802   Возвращает LOCTEXT("HairCardSettings.Generate.MultiAssignedStrandsError", "Some strands are included in more than one settings group, cannot run generation")
804 Иначе
804   Если ( HasUnassignedStrands )
806     Возвращает LOCTEXT("HairCardSettings.Generate.UnassignedStrandsWarning", "The settings groups do not cover all groom strands, some strands will be left out of generation.")
809 Если (!HairCardGenWindow_Impl::IsValidPath(SettingsObject->DestinationPath, SettingsObject->BaseFilename))
811   Возвращает LOCTEXT("HairCardSettings.Generate.InvalidFilenameWarning", "The specified filepath is not valid.")
813 Возвращает LOCTEXT("HairCardSettings.Generate.OverwriteFileWarning", "There are pre-existing files using this name. They are likely the previous card assets, which will be replaced and overwritten by this.")
```

<a id="sym-250463"></a>

## SHairCardGenOptionsWindow::GetGenerateButtonTooltip

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 816 · function

```
FText SHairCardGenOptionsWindow::GetGenerateButtonTooltip() const
```

AST · строки 816–830

```
818 Объявляет — TMap<uint32,uint32> ErrorCountMap;
819 Объявляет — bool HasUnassignedStrands = SettingsObject->ValidateStrandFilters(ErrorCountMap);
820 Если ( ErrorCountMap.Num() > 0 )
822   Возвращает LOCTEXT("HairCardSettings.Generate.MultiAssignedStrandsError.ToolTip", "ERROR: Some strands are included in more than one settings group, cannot run generation")
824 Иначе
824   Если ( HasUnassignedStrands )
826     Возвращает LOCTEXT("HairCardSettings.Generate.UnassignedStrandsWarning.ToolTip", "Warning: The settings groups do not cover all groom strands, some strands will be left out of generation")
829 Возвращает LOCTEXT("HairCardSettings.Generate.ToolTip", "Generate hair cards for all card groups. Will replace current card assets and textures on sucessful run.")
```

<a id="sym-250464"></a>

## SHairCardGenOptionsWindow::OnGenerateOptionListRow

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 832 · function

```
TSharedRef<ITableRow> SHairCardGenOptionsWindow::OnGenerateOptionListRow(TObjectPtr<UHairCardGeneratorGroupSettings> InGroupSettings,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами SGroupSettingsListRow, InGroupSettings, OwnerTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 832–835

```
834 Возвращает SNew(SGroupSettingsListRow, InGroupSettings, OwnerTable)
```

<a id="sym-250465"></a>

## SHairCardGroupSettingsWindow::Construct

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 841 · function

```
void SHairCardGroupSettingsWindow::Construct(const FArguments & InArgs)
```

AST · строки 841–932

```
843 Записывает в FilterGroupIndex значение InArgs._FilterGroupIndex
844 Записывает в SettingsObject значение InArgs._SettingsObject
845 Записывает в WidgetWindow значение InArgs._WidgetWindow
847 Вызывает check(SettingsObject)
848 Вызывает check(SettingsObject->GetFilterGroupSettings().Num() > FilterGroupIndex)
850 Объявляет — TSharedPtr<SBox> HeaderBox;
851 Объявляет — TSharedPtr<SBox> DetailsBox;
852 Операция — this->ChildSlot [ SNew(SBox) .MaxDesiredHeight(InArgs._MaxWindowHeight) .MaxDesiredWidth(InArgs._MaxWindowWidth) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SAssignNew(HeaderBox, SBox) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SAssignNew(DetailsBox, SBox) .MaxDesiredHeight(700.0f) .WidthOverride(400.0f) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SUniformGridPanel) .SlotPadding(2) + SUniformGridPanel::Slot(1, 0) [ SAssignNew(OkButton, SPrimaryButton) .Text(LOCTEXT("HairCardSettings.Group.Ok", "Ok")) .ToolTipText(LOCTEXT("HairCardSettings.Group.Ok.ToolTip", "Save hair card generation settings for this card group.")) .OnClicked(this, &SHairCardGroupSettingsWindow::OnOkClick) ] // + SUniformGridPanel::Slot(2, 0) // [ // SNew(SButton) // .HAlign(HAlign_Center) // .Text(LOCTEXT("HairCardSettings.Group.Cancel", "Cancel")) // .ToolTipText(LOCTEXT("HairCardSettings.Group.Cancel.ToolTip", "Discards generation settings changes for this card group.")) // .OnClicked(this, &SHairCardGroupGenOptionsWindow::OnCancelClick) // ] ] ] ]
898 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
899 Объявляет — FDetailsViewArgs DetailsViewArgs;
900 Записывает в DetailsViewArgs.bAllowSearch значение false
901 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
902 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
904 Вызывает DetailsBox->SetContent(DetailsView->AsShared())
906 Вызывает HeaderBox->SetContent( SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SHairCardGroupSettingsWindow::GetIntermediateTargetName) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(FMargin(2.0f, 0.0f)) [ SNew(SButton) .Text(LOCTEXT("HairCardGenWindow_ResetOptions", "Reset to Default")) .OnClicked(this, &SHairCardGroupSettingsWindow::OnResetToDefaultClick) ] ] )
929 Вызывает DetailsView->SetObject(SettingsObject->GetFilterGroupSettings()[FilterGroupIndex])
931 Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SHairCardGroupSettingsWindow::SetFocusPostConstruct))
```

<a id="sym-250466"></a>

## SHairCardGroupSettingsWindow::OnKeyDown

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 934 · function

```
FReply SHairCardGroupSettingsWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 934–943

```
937 Если (InKeyEvent.GetKey() == EKeys::Escape || InKeyEvent.GetKey() == EKeys::Enter)
939   Возвращает OnOkClick()
942 Возвращает FReply::Unhandled()
```

<a id="sym-250467"></a>

## SHairCardGroupSettingsWindow::GetIntermediateTargetName

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 945 · function

```
FText SHairCardGroupSettingsWindow::GetIntermediateTargetName() const
```

AST · строки 945–948

```
947 Возвращает FText::FromString(SettingsObject->BaseFilename + TEXT("_GIDX") + FString::FromInt(FilterGroupIndex))
```

<a id="sym-250468"></a>

## SHairCardGroupSettingsWindow::SetFocusPostConstruct

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 950 · function

```
EActiveTimerReturnType SHairCardGroupSettingsWindow::SetFocusPostConstruct(double InCurrentTime,float InDeltaTime)
```

AST · строки 950–958

```
952 Если (OkButton.IsValid())
954   Вызывает FSlateApplication::Get().SetKeyboardFocus(OkButton, EFocusCause::SetDirectly)
957 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-250469"></a>

## SHairCardGroupSettingsWindow::OnOkClick

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 960 · function

```
FReply SHairCardGroupSettingsWindow::OnOkClick()
```

AST · строки 960–968

```
962 Если (WidgetWindow.IsValid())
964   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
967 Возвращает FReply::Handled()
```

<a id="sym-250470"></a>

## SHairCardGroupSettingsWindow::OnResetToDefaultClick

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 970 · function

```
FReply SHairCardGroupSettingsWindow::OnResetToDefaultClick() const
```

AST · строки 970–977

```
972 Вызывает SettingsObject->ResetFilterGroupSettingsToDefault(FilterGroupIndex)
974 Вызывает DetailsView->SetObject(SettingsObject->GetFilterGroupSettings(FilterGroupIndex), true)
976 Возвращает FReply::Handled()
```

<a id="sym-250471"></a>

## HairCardGenWindow_Impl::IsValidPath

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 981 · function

```
bool HairCardGenWindow_Impl::IsValidPath(const FDirectoryPath & ContentPath,const FString & PkgName)
```

AST · строки 981–992

```
983 Объявляет — FString TargetFilename;
984 Объявляет — bool bValidPath = FPackageName::TryConvertLongPackageNameToFilename(ContentPath.Path / PkgName, TargetFilename);
986 Если (bValidPath)
988   Записывает в bValidPath значение FPaths::ValidatePath(TargetFilename)
991 Возвращает bValidPath
```

<a id="sym-250472"></a>

## HairCardGenWindow_Impl::DoFilesExist

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 994 · function

```
bool HairCardGenWindow_Impl::DoFilesExist(const FDirectoryPath & ContentPath,const FString & PkgName)
```

AST · строки 994–1006

```
996 Объявляет — FString TargetFilename;
997 Если (!FPackageName::TryConvertLongPackageNameToFilename(ContentPath.Path / PkgName, TargetFilename))
999   Возвращает false
1002 Объявляет — TArray<FString> FoundFiles;
1004 Вызывает IFileManager::Get().FindFiles(FoundFiles, *(TargetFilename + TEXT("*.uasset")), /*Files =*/true, /*Directories =*/false)
1005 Возвращает FoundFiles.Num() > 0
```

<a id="sym-250473"></a>

## HairCardGenWindow_Impl::PromptGroupSettingsDialog

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.cpp, строка 1008 · function

```
bool HairCardGenWindow_Impl::PromptGroupSettingsDialog(TSharedPtr<SWindow> ParentWindow,TObjectPtr<UHairCardGeneratorPluginSettings> Settings,int FilterGroupIndex)
```

AST · строки 1008–1045

```
1011 Объявляет — const float WindowWidth = 450.0f;
1012 Объявляет — const float WindowHeight = 750.0f;
1013 Объявляет — FVector2D WindowSize = FVector2D(WindowWidth, WindowHeight);
1015 Объявляет — FSlateRect WorkAreaRect = FSlateApplicationBase::Get().GetPreferredWorkArea();
1016 Объявляет — FVector2D DisplayTopLeft(WorkAreaRect.Left, WorkAreaRect.Top);
1017 Объявляет — FVector2D DisplaySize(WorkAreaRect.Right - WorkAreaRect.Left, WorkAreaRect.Bottom - WorkAreaRect.Top);
1019 Объявляет — float ScaleFactor = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(DisplayTopLeft.X, DisplayTopLeft.Y);
1020 Обновляет WindowSize операцией *= с ScaleFactor
1022 Объявляет — FVector2D WindowPosition = (DisplayTopLeft + (DisplaySize - WindowSize) / 2.0f) / ScaleFactor;
1024 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("HairCardSettings.Group.Title", "Card Group Settings")) .SizingRule(ESizingRule::Autosized) .AutoCenter(EAutoCenter::None) .ClientSize(WindowSize) .ScreenPosition(WindowPosition);
1031 Объявляет — TSharedPtr<SHairCardGroupSettingsWindow> GroupSettingsOptionsWindow;
1032 Вызывает Window->SetContent ( SAssignNew(GroupSettingsOptionsWindow, SHairCardGroupSettingsWindow) .FilterGroupIndex(FilterGroupIndex) .SettingsObject(Settings) .WidgetWindow(Window) .MaxWindowHeight(WindowHeight) .MaxWindowWidth(WindowWidth) )
1042 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, /*bSlowTaskWindow =*/false)
1044 Возвращает true
```

<a id="sym-250474"></a>

## HairCardGenWindow_Utils::PromptUserWithHairCardGenDialog

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenOptionsWindow.h, строка 20 · prototype

```
bool HairCardGenWindow_Utils::PromptUserWithHairCardGenDialog(UHairCardGeneratorPluginSettings * OptionsObject)
```

[Разбор связанной реализации](symbols-0251.md#sym-250427)

Комментарий исходника

```
Opens a modal dialog, prompting the user to run hair card generation.

@param  OptionsObject	Settings structure defining the settings the user wants to run the generation with (may be modified on return)
@raturn True if the user specified they want to run the generation, false if they canceled the process.
```

<a id="sym-250475"></a>

## FHairCardSettingsDetailCustomization::CustomizeDetails

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenSettingsDetail.cpp, строка 17 · function

```
void FHairCardSettingsDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 17–76

```
19 Объявляет — TArray<TWeakObjectPtr<UHairCardGeneratorPluginSettings>> DetailObjects = DetailBuilder.GetObjectsOfTypeBeingCustomized<UHairCardGeneratorPluginSettings>();
20 Если ( DetailObjects.Num() != 1 || !DetailObjects[0].IsValid() )
22   Записывает в SettingsPtr значение nullptr
23   Завершает вызов без значения
27 Записывает в SettingsPtr значение DetailObjects[0]
29 Вызывает DetailBuilder.EditCategory(TEXT("Asset"))
30 Вызывает DetailBuilder.EditCategory(TEXT("Import"))
32 Объявляет — IDetailCategoryBuilder& LodCategory = DetailBuilder.EditCategory(TEXT("Level Of Detail"));
33 Объявляет — const TSharedPtr<IPropertyHandle> ReduceFromLODHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UHairCardGeneratorPluginSettings, bReduceCardsFromPreviousLOD));
34 Объявляет — const TSharedPtr<IPropertyHandle> UseReservedTxHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UHairCardGeneratorPluginSettings, bUseReservedSpaceFromPreviousLOD));
36 Вызывает DetailBuilder.EditCategory(TEXT("Randomness"))
37 Объявляет — IDetailCategoryBuilder& TxRenderCategory = DetailBuilder.EditCategory(TEXT("Texture Rendering"));
40 Вызывает DetailBuilder.HideProperty(ReduceFromLODHandle)
41 Операция — LodCategory.AddCustomRow(LOCTEXT("ReduceFromLOD.Filter", "Reduce Cards from Previous LOD")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ReduceFromLOD.Name", "Reduce Cards from Previous LOD")) .ToolTipText(ReduceFromLODHandle->GetToolTipText()) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FHairCardSettingsDetailCustomization::GetCheckValue, ReduceFromLODHandle) .OnCheckStateChanged(this, &FHairCardSettingsDetailCustomization::SetCheckValue, ReduceFromLODHandle) .IsEnabled(this, &FHairCardSettingsDetailCustomization::IsEnabledReduceFromLOD, ReduceFromLODHandle) .ToolTipText(this, &FHairCardSettingsDetailCustomization::ToolTipReduceFromLOD, ReduceFromLODHandle) ]
59 Вызывает DetailBuilder.HideProperty(UseReservedTxHandle)
60 Операция — TxRenderCategory.AddCustomRow(LOCTEXT("UseReservedTx.Filter", "Use Reserved Space from Previous LOD")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("UseReservedTx.Name", "Use Reserved Space from Previous LOD")) .ToolTipText(UseReservedTxHandle->GetToolTipText()) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FHairCardSettingsDetailCustomization::GetCheckValue, UseReservedTxHandle) .OnCheckStateChanged(this, &FHairCardSettingsDetailCustomization::SetCheckValue, UseReservedTxHandle) .IsEnabled(this, &FHairCardSettingsDetailCustomization::IsEnabledUseReservedTx, UseReservedTxHandle) .ToolTipText(this, &FHairCardSettingsDetailCustomization::ToolUseReservedTx, UseReservedTxHandle) ]
```

<a id="sym-250476"></a>

## FHairCardSettingsDetailCustomization::MakeInstance

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenSettingsDetail.cpp, строка 79 · function

```
TSharedRef<IDetailCustomization> FHairCardSettingsDetailCustomization::MakeInstance()
```

AST · строки 79–82

```
81 Возвращает MakeShareable(new FHairCardSettingsDetailCustomization())
```

<a id="sym-250477"></a>

## FHairCardSettingsDetailCustomization::GetCheckValue

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenSettingsDetail.cpp, строка 86 · function

```
ECheckBoxState FHairCardSettingsDetailCustomization::GetCheckValue(const TSharedPtr<IPropertyHandle> Property) const
```

AST · строки 86–95

```
88 Объявляет — bool CheckVal;
89 Если ( Property.IsValid() && Property->GetValue(CheckVal) )
91   Возвращает (CheckVal) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
94 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-250478"></a>

## FHairCardSettingsDetailCustomization::SetCheckValue

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenSettingsDetail.cpp, строка 97 · function

```
void FHairCardSettingsDetailCustomization::SetCheckValue(ECheckBoxState NewState,TSharedPtr<IPropertyHandle> Property) const
```

AST · строки 97–103

```
99 Если ( Property.IsValid() )
101   Вызывает Property->SetValue(NewState == ECheckBoxState::Checked)
```

<a id="sym-250479"></a>

## FHairCardSettingsDetailCustomization::IsEnabledReduceFromLOD

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenSettingsDetail.cpp, строка 105 · function

```
bool FHairCardSettingsDetailCustomization::IsEnabledReduceFromLOD(const TSharedPtr<IPropertyHandle> Property) const
```

AST · строки 105–109

```
107 Объявляет — FText Ignore;
108 Возвращает CheckReduceFromLOD(Property, Ignore)
```

<a id="sym-250480"></a>

## FHairCardSettingsDetailCustomization::ToolTipReduceFromLOD

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenSettingsDetail.cpp, строка 111 · function

```
FText FHairCardSettingsDetailCustomization::ToolTipReduceFromLOD(const TSharedPtr<IPropertyHandle> Property) const
```

AST · строки 111–117

```
113 Объявляет — FText TooltipInfo;
114 Вызывает CheckReduceFromLOD(Property, TooltipInfo)
116 Возвращает TooltipInfo
```

<a id="sym-250481"></a>

## FHairCardSettingsDetailCustomization::CheckReduceFromLOD

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenSettingsDetail.cpp, строка 119 · function

```
bool FHairCardSettingsDetailCustomization::CheckReduceFromLOD(const TSharedPtr<IPropertyHandle> Property,FText & OutTooltipInfo) const
```

AST · строки 119–128

```
121 Записывает в OutTooltipInfo значение Property->GetToolTipText()
122 Если ( !SettingsPtr.IsValid() )
124   Возвращает false
127 Возвращает SettingsPtr.Get()->CanReduceFromLOD(&OutTooltipInfo)
```

<a id="sym-250482"></a>

## FHairCardSettingsDetailCustomization::IsEnabledUseReservedTx

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenSettingsDetail.cpp, строка 130 · function

```
bool FHairCardSettingsDetailCustomization::IsEnabledUseReservedTx(const TSharedPtr<IPropertyHandle> Property) const
```

AST · строки 130–134

```
132 Объявляет — FText Ignore;
133 Возвращает CheckUseReservedTx(Property, Ignore)
```

<a id="sym-250483"></a>

## FHairCardSettingsDetailCustomization::ToolUseReservedTx

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenSettingsDetail.cpp, строка 137 · function

```
FText FHairCardSettingsDetailCustomization::ToolUseReservedTx(const TSharedPtr<IPropertyHandle> Property) const
```

AST · строки 137–143

```
139 Объявляет — FText TooltipInfo;
140 Вызывает CheckUseReservedTx(Property, TooltipInfo)
142 Возвращает TooltipInfo
```

<a id="sym-250484"></a>

## FHairCardSettingsDetailCustomization::CheckUseReservedTx

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenSettingsDetail.cpp, строка 145 · function

```
bool FHairCardSettingsDetailCustomization::CheckUseReservedTx(const TSharedPtr<IPropertyHandle> Property,FText & OutTooltipInfo) const
```

AST · строки 145–154

```
147 Записывает в OutTooltipInfo значение Property->GetToolTipText()
148 Если ( !SettingsPtr.IsValid() )
150   Возвращает false
153 Возвращает SettingsPtr.Get()->CanUseReservedTx(&OutTooltipInfo)
```

<a id="sym-250485"></a>

## FHairCardSettingsDetailCustomization::CustomizeDetails

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenSettingsDetail.h, строка 20 · prototype

```
void FHairCardSettingsDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0251.md#sym-250475)

Комментарий исходника

```
Function that customizes the Details Panel.
```

<a id="sym-250486"></a>

## FHairCardSettingsDetailCustomization::MakeInstance

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenSettingsDetail.h, строка 23 · prototype

```
TSharedRef<IDetailCustomization> FHairCardSettingsDetailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0251.md#sym-250476)

Комментарий исходника

```
Returns a static instance of the Details Panel customization.
```

<a id="sym-250487"></a>

## FHairCardSettingsDetailCustomization::GetCheckValue

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenSettingsDetail.h, строка 26 · prototype

```
ECheckBoxState FHairCardSettingsDetailCustomization::GetCheckValue(const TSharedPtr<IPropertyHandle> Property) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250477)

<a id="sym-250488"></a>

## FHairCardSettingsDetailCustomization::SetCheckValue

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenSettingsDetail.h, строка 27 · prototype

```
void FHairCardSettingsDetailCustomization::SetCheckValue(ECheckBoxState NewState,const TSharedPtr<IPropertyHandle> Property) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250478)

<a id="sym-250489"></a>

## FHairCardSettingsDetailCustomization::IsEnabledReduceFromLOD

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenSettingsDetail.h, строка 29 · prototype

```
bool FHairCardSettingsDetailCustomization::IsEnabledReduceFromLOD(const TSharedPtr<IPropertyHandle> Property) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250479)

<a id="sym-250490"></a>

## FHairCardSettingsDetailCustomization::ToolTipReduceFromLOD

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenSettingsDetail.h, строка 30 · prototype

```
FText FHairCardSettingsDetailCustomization::ToolTipReduceFromLOD(const TSharedPtr<IPropertyHandle> Property) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250480)

<a id="sym-250491"></a>

## FHairCardSettingsDetailCustomization::CheckReduceFromLOD

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenSettingsDetail.h, строка 31 · prototype

```
bool FHairCardSettingsDetailCustomization::CheckReduceFromLOD(const TSharedPtr<IPropertyHandle> Property,FText & OutTooltipInfo) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250481)

<a id="sym-250492"></a>

## FHairCardSettingsDetailCustomization::IsEnabledUseReservedTx

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenSettingsDetail.h, строка 33 · prototype

```
bool FHairCardSettingsDetailCustomization::IsEnabledUseReservedTx(const TSharedPtr<IPropertyHandle> Property) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250482)

<a id="sym-250493"></a>

## FHairCardSettingsDetailCustomization::ToolUseReservedTx

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenSettingsDetail.h, строка 34 · prototype

```
FText FHairCardSettingsDetailCustomization::ToolUseReservedTx(const TSharedPtr<IPropertyHandle> Property) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250483)

<a id="sym-250494"></a>

## FHairCardSettingsDetailCustomization::CheckUseReservedTx

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenSettingsDetail.h, строка 35 · prototype

```
bool FHairCardSettingsDetailCustomization::CheckUseReservedTx(const TSharedPtr<IPropertyHandle> Property,FText & OutTooltipInfo) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250484)

<a id="sym-250495"></a>

## FHairStrandAttribsRefProxy::IsValid

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 10 · function

```
bool FHairStrandAttribsRefProxy::IsValid() const
```

AST с фрагментами · строки 10–16

```
12 Вызывает UE_CLOGF(!StrandVertCounts.IsValid() || !VertexPositions.IsValid(), LogHairCardGenerator, Error, "Hair description has no vertex information!")
13 Вызывает UE_CLOGF(VertexPositions.GetNumElements() == 0, LogHairCardGenerator, Error, "Hair description has no vertices!")
15 Возвращает StrandVertCounts.IsValid() && VertexPositions.IsValid() && (VertexPositions.GetNumElements() != 0)
```

<a id="sym-250496"></a>

## FHairStrandAttribsRefProxy::IsGuideStrand

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 18 · function

```
bool FHairStrandAttribsRefProxy::IsGuideStrand() const
```

AST · строки 18–21

```
20 Возвращает GuideStrands.IsValid() && (GuideStrands[FStrandID(StrandIndex)] != 0)
```

<a id="sym-250497"></a>

## FHairStrandAttribsRefProxy::HasGroupID

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 23 · function

```
bool FHairStrandAttribsRefProxy::HasGroupID() const
```

Возвращает результат StrandGroupIds.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает StrandGroupIds.IsValid()
```

<a id="sym-250498"></a>

## FHairStrandAttribsRefProxy::GetGroupID

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 28 · function

```
const int & FHairStrandAttribsRefProxy::GetGroupID() const
```

Границы Ctags · строки 28–31

```
30 Возвращает StrandGroupIds[FStrandID(StrandIndex)]
```

<a id="sym-250499"></a>

## FHairStrandAttribsRefProxy::HasStrandWidth

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 33 · function

```
bool FHairStrandAttribsRefProxy::HasStrandWidth() const
```

Возвращает результат StrandWidths.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает StrandWidths.IsValid()
```

<a id="sym-250500"></a>

## FHairStrandAttribsRefProxy::GetStrandWidth

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 38 · function

```
const float & FHairStrandAttribsRefProxy::GetStrandWidth() const
```

Границы Ctags · строки 38–41

```
40 Возвращает StrandWidths[FStrandID(StrandIndex)]
```

<a id="sym-250501"></a>

## FHairStrandAttribsRefProxy::HasCardGroupName

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 43 · function

```
bool FHairStrandAttribsRefProxy::HasCardGroupName() const
```

Возвращает результат StrandGroupCardsNames.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает StrandGroupCardsNames.IsValid()
```

<a id="sym-250502"></a>

## FHairStrandAttribsRefProxy::GetCardGroupName

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 48 · function

```
const FName & FHairStrandAttribsRefProxy::GetCardGroupName() const
```

Границы Ctags · строки 48–51

```
50 Возвращает StrandGroupCardsNames[FStrandID(StrandIndex)]
```

<a id="sym-250503"></a>

## FHairStrandAttribsRefProxy::HasBasisType

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 53 · function

```
bool FHairStrandAttribsRefProxy::HasBasisType() const
```

Возвращает результат StrandBasisType.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает StrandBasisType.IsValid()
```

<a id="sym-250504"></a>

## FHairStrandAttribsRefProxy::GetBasisType

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 58 · function

```
EGroomBasisType FHairStrandAttribsRefProxy::GetBasisType() const
```

AST · строки 58–62

```
60 Объявляет — UEnum* BasisEnum = StaticEnum<EGroomBasisType>();
61 Возвращает (StrandBasisType.IsValid() ? (EGroomBasisType)BasisEnum->GetValueByName(StrandBasisType[FStrandID(StrandIndex)]) : EGroomBasisType::NoBasis)
```

<a id="sym-250505"></a>

## FHairStrandAttribsRefProxy::HasCurveType

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 64 · function

```
bool FHairStrandAttribsRefProxy::HasCurveType() const
```

Возвращает результат StrandCurveType.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает StrandCurveType.IsValid()
```

<a id="sym-250506"></a>

## FHairStrandAttribsRefProxy::GetCurveType

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 69 · function

```
EGroomCurveType FHairStrandAttribsRefProxy::GetCurveType() const
```

AST · строки 69–73

```
71 Объявляет — UEnum* CurveEnum = StaticEnum<EGroomCurveType>();
72 Возвращает (StrandCurveType.IsValid() ? (EGroomCurveType)CurveEnum->GetValueByName(StrandCurveType[FStrandID(StrandIndex)]) : EGroomCurveType::Linear)
```

<a id="sym-250507"></a>

## FHairStrandAttribsRefProxy::HasKnots

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 75 · function

```
bool FHairStrandAttribsRefProxy::HasKnots() const
```

Возвращает результат StrandKnots.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает StrandKnots.IsValid()
```

<a id="sym-250508"></a>

## FHairStrandAttribsRefProxy::GetKnots

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 80 · function

```
TArrayAttribute<const float> FHairStrandAttribsRefProxy::GetKnots() const
```

AST · строки 80–83

```
82 Возвращает StrandKnots[FStrandID(StrandIndex)]
```

<a id="sym-250509"></a>

## FHairStrandAttribsRefProxy::NumVerts

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 85 · function

```
int FHairStrandAttribsRefProxy::NumVerts() const
```

AST · строки 85–88

```
87 Возвращает StrandVertCounts[FStrandID(StrandIndex)]
```

<a id="sym-250510"></a>

## FHairStrandAttribsRefProxy::GetVertexPosition

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 90 · function

```
const FVector3f & FHairStrandAttribsRefProxy::GetVertexPosition(int Index) const
```

Границы Ctags · строки 90–94

```
92 Объявляет — const FVertexID VertID(StartVertIndex + Index);
93 Возвращает VertexPositions[VertID]
```

<a id="sym-250511"></a>

## FHairStrandAttribsRefProxy::GetVertexPositions

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 96 · function

```
TArrayView<const FVector3f> FHairStrandAttribsRefProxy::GetVertexPositions() const
```

AST · строки 96–102

```
98 Объявляет — const FStrandID StrandID(StrandIndex);
99 Объявляет — int VertCount = StrandVertCounts[StrandID];
101 Возвращает TArrayView<const FVector3f>(VertexPositions.GetArrayView(StartVertIndex).GetData(), VertCount)
```

<a id="sym-250512"></a>

## FHairStrandAttribsRefProxy::HasVertexWidths

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 104 · function

```
bool FHairStrandAttribsRefProxy::HasVertexWidths() const
```

Возвращает результат VertexWidths.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает VertexWidths.IsValid()
```

<a id="sym-250513"></a>

## FHairStrandAttribsRefProxy::GetVertexWidth

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 109 · function

```
const float & FHairStrandAttribsRefProxy::GetVertexWidth(int Index) const
```

Границы Ctags · строки 109–113

```
111 Объявляет — const FVertexID VertID(StartVertIndex + Index);
112 Возвращает VertexWidths[VertID]
```

<a id="sym-250514"></a>

## FHairStrandAttribsRefProxy::GetVertexWidths

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 115 · function

```
TArrayView<const float> FHairStrandAttribsRefProxy::GetVertexWidths() const
```

AST · строки 115–121

```
117 Объявляет — const FStrandID StrandID(StrandIndex);
118 Объявляет — int VertCount = StrandVertCounts[StrandID];
120 Возвращает TArrayView<const float>(VertexWidths.GetArrayView(StartVertIndex).GetData(), VertCount)
```

<a id="sym-250515"></a>

## FHairStrandAttribsRefProxy::HasVertexAO

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 123 · function

```
bool FHairStrandAttribsRefProxy::HasVertexAO() const
```

Возвращает результат VertexAOs.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает VertexAOs.IsValid()
```

<a id="sym-250516"></a>

## FHairStrandAttribsRefProxy::GetVertexAO

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 128 · function

```
const float & FHairStrandAttribsRefProxy::GetVertexAO(int Index) const
```

Границы Ctags · строки 128–132

```
130 Объявляет — const FVertexID VertID(StartVertIndex + Index);
131 Возвращает VertexAOs[VertID]
```

<a id="sym-250517"></a>

## FHairStrandAttribsRefProxy::GetVertexAOs

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 134 · function

```
TArrayView<const float> FHairStrandAttribsRefProxy::GetVertexAOs() const
```

AST · строки 134–140

```
136 Объявляет — const FStrandID StrandID(StrandIndex);
137 Объявляет — int VertCount = StrandVertCounts[StrandID];
139 Возвращает TArrayView<const float>(VertexAOs.GetArrayView(StartVertIndex).GetData(), VertCount)
```

<a id="sym-250518"></a>

## FHairStrandAttribsRefProxy::FHairStrandAttribsRefProxy

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 143 · function

```
FHairStrandAttribsRefProxy::FHairStrandAttribsRefProxy(const FHairDescription & InHairDescription)
```

AST · строки 143–157

```
144 Инициализирует — : StrandIndex(0) , StartVertIndex(0) , GuideStrands(InHairDescription.StrandAttributes().GetAttributesRef<int>(HairAttribute::Strand::Guide)) , StrandGroupIds(InHairDescription.StrandAttributes().GetAttributesRef<int>(HairAttribute::Strand::GroupID)) , StrandWidths(InHairDescription.StrandAttributes().GetAttributesRef<float>(HairAttribute::Strand::Width)) , StrandGroupCardsNames(InHairDescription.StrandAttributes().GetAttributesRef<FName>(HairAttribute::Strand::GroupCardsName)) , StrandBasisType(InHairDescription.StrandAttributes().GetAttributesRef<FName>(HairAttribute::Strand::BasisType)) , StrandCurveType(InHairDescription.StrandAttributes().GetAttributesRef<FName>(HairAttribute::Strand::CurveType)) , StrandKnots(InHairDescription.StrandAttributes().GetAttributesRef<TArrayAttribute<float>>(HairAttribute::Strand::Knots)) , StrandVertCounts(InHairDescription.StrandAttributes().GetAttributesRef<int>(HairAttribute::Strand::VertexCount)) , VertexPositions(InHairDescription.VertexAttributes().GetAttributesRef<FVector3f>(HairAttribute::Vertex::Position)) , VertexWidths(InHairDescription.VertexAttributes().GetAttributesRef<float>(HairAttribute::Vertex::Width)) , VertexAOs(InHairDescription.VertexAttributes().GetAttributesRef<float>(HairAttribute::Vertex::AO))
157 Пустое тело функции.
```

<a id="sym-250519"></a>

## FHairStrandAttribsRefProxy::SetStrand

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 160 · function

```
void FHairStrandAttribsRefProxy::SetStrand(int InStrandIndex)
```

AST · строки 160–171

```
162 Объявляет — int StartIdx = FMath::Min(InStrandIndex,StrandIndex);
163 Объявляет — int EndIdx = FMath::Max(InStrandIndex,StrandIndex);
166 Объявляет — int dir = FMath::Sign(EndIdx-StartIdx);
167 Цикл — for ( int i=StartIdx; i < EndIdx; ++i )
168   Обновляет StartVertIndex операцией += с dir * StrandVertCounts[FStrandID(i)]
170 Записывает в StrandIndex значение InStrandIndex
```

<a id="sym-250520"></a>

## FHairStrandAttribsIteratorEnd::FHairStrandAttribsIteratorEnd

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 175 · function

```
FHairStrandAttribsIteratorEnd::FHairStrandAttribsIteratorEnd(const FHairDescription & InHairDescription,int32 InEndIndex)
```

AST · строки 175–178

```
176 Инициализирует — : EndIndex((InEndIndex == INDEX_NONE) ? InHairDescription.GetNumStrands() : InEndIndex) , HairDescription(InHairDescription)
178 Пустое тело функции.
```

<a id="sym-250521"></a>

## FHairStrandAttribsConstIterator::FHairStrandAttribsConstIterator

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 183 · function

```
FHairStrandAttribsConstIterator::FHairStrandAttribsConstIterator(const FHairDescription & InHairDescription,int32 InStartIndex,FHairStrandAttribsConstIterator::EIgnoreStrandFlags InIgnoreFlags)
```

AST · строки 183–191

```
184 Инициализирует — : StrandIndex(InStartIndex) , IgnoreFlags(InIgnoreFlags) , HairDescription(InHairDescription) , AttribsProxy(HairDescription)
189 Если ( StrandIndex < HairDescription.GetNumStrands() )
190   Вызывает FindFiltered()
```

<a id="sym-250522"></a>

## FHairStrandAttribsConstIterator::operator *

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 193 · function

```
const FHairStrandAttribsRefProxy & FHairStrandAttribsConstIterator::operator *() const
```

Границы Ctags · строки 193–196

```
195 Возвращает AttribsProxy
```

<a id="sym-250523"></a>

## FHairStrandAttribsConstIterator::operator ->

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 198 · function

```
const FHairStrandAttribsRefProxy * FHairStrandAttribsConstIterator::operator ->() const
```

Применяет унарный оператор & к AttribsProxy и возвращает результат.

AST · строки 198–201

```
200 Возвращает &AttribsProxy
```

<a id="sym-250524"></a>

## FHairStrandAttribsConstIterator::operator ++

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 203 · function

```
FHairStrandAttribsConstIterator & FHairStrandAttribsConstIterator::operator ++()
```

Границы Ctags · строки 203–214

```
205 Если ( StrandIndex >= HairDescription.GetNumStrands() )
207   Возвращает *this
210 Обновляет StrandIndex операцией += с 1
211 Вызывает FindFiltered()
213 Возвращает *this
```

<a id="sym-250525"></a>

## FHairStrandAttribsConstIterator::operator !=

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 216 · function

```
bool FHairStrandAttribsConstIterator::operator !=(const FHairStrandAttribsConstIterator & Iter) const
```

AST · строки 216–220

```
218 Вызывает UE_CLOGF((&Iter.HairDescription != &HairDescription), LogHairCardGenerator, Error, "Invalid strand iterator comparison (different hair descriptions)!")
219 Возвращает (StrandIndex != Iter.StrandIndex)
```

<a id="sym-250526"></a>

## FHairStrandAttribsConstIterator::operator !=

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 222 · function

```
bool FHairStrandAttribsConstIterator::operator !=(const FHairStrandAttribsIteratorEnd & Iter) const
```

AST · строки 222–225

```
224 Возвращает (StrandIndex < Iter.EndIndex)
```

<a id="sym-250527"></a>

## FHairStrandAttribsConstIterator::FindFiltered

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 227 · function

```
void FHairStrandAttribsConstIterator::FindFiltered()
```

AST · строки 227–240

```
229 Цикл — for ( ; StrandIndex < HairDescription.GetNumStrands(); ++StrandIndex )
231   Вызывает AttribsProxy.SetStrand(StrandIndex)
232   Если ( (IgnoreFlags & IgnoreGuides) && AttribsProxy.IsGuideStrand() )
233     Переходит к следующей итерации — continue;
235   Если ( (IgnoreFlags & IgnoreEmpty) && (AttribsProxy.NumVerts() == 0) )
236     Переходит к следующей итерации — continue;
238   Завершает вызов без значения
```

<a id="sym-250528"></a>

## FStrandAttributesRange::FStrandAttributesRange

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 246 · function

```
FStrandAttributesRange::FStrandAttributesRange(const FHairDescription & HairDesc,FHairStrandAttribsConstIterator::EIgnoreStrandFlags InIgnoreFlags)
```

AST · строки 246–249

```
247 Инициализирует — : HairDescription(HairDesc) , BeginIter(HairDesc, 0, InIgnoreFlags)
249 Пустое тело функции.
```

<a id="sym-250529"></a>

## FStrandAttributesRange::IsValid

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 251 · function

```
bool FStrandAttributesRange::IsValid() const
```

Возвращает результат BeginIter->IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает BeginIter->IsValid()
```

<a id="sym-250530"></a>

## FStrandAttributesRange::NumStrands

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 256 · function

```
int FStrandAttributesRange::NumStrands() const
```

Возвращает результат HairDescription.GetNumStrands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает HairDescription.GetNumStrands()
```

<a id="sym-250531"></a>

## FStrandAttributesRange::NumVerts

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 261 · function

```
int FStrandAttributesRange::NumVerts() const
```

AST · строки 261–264

```
263 Возвращает BeginIter->IsValid() ? BeginIter->VertexPositions.GetNumElements() : 0
```

<a id="sym-250532"></a>

## FStrandAttributesRange::First

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 266 · function

```
const FHairStrandAttribsRefProxy & FStrandAttributesRange::First() const
```

Границы Ctags · строки 266–269

```
268 Возвращает *BeginIter
```

<a id="sym-250533"></a>

## FStrandAttributesRange::begin

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 271 · function

```
FHairStrandAttribsConstIterator FStrandAttributesRange::begin() const
```

AST · строки 271–274

```
273 Возвращает BeginIter
```

<a id="sym-250534"></a>

## FStrandAttributesRange::end

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 276 · function

```
FHairStrandAttribsIteratorEnd FStrandAttributesRange::end() const
```

Возвращает результат FHairStrandAttribsIteratorEnd с аргументами HairDescription. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает FHairStrandAttribsIteratorEnd(HairDescription)
```

<a id="sym-250535"></a>

## FStrandFilterOp_And::FStrandFilterOp_And

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 283 · function

```
FStrandFilterOp_And::FStrandFilterOp_And(TUniquePtr<FComposableStrandFilterOp> InLeftOp,TUniquePtr<FComposableStrandFilterOp> InRightOp)
```

AST · строки 283–285

```
284 Инициализирует — : LeftOp(MoveTemp(InLeftOp)), RightOp(MoveTemp(InRightOp))
285 Пустое тело функции.
```

<a id="sym-250536"></a>

## FStrandFilterOp_And::FilterStrand

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 287 · function

```
bool FStrandFilterOp_And::FilterStrand(const FHairStrandAttribsRefProxy & StrandAttributes)
```

AST · строки 287–290

```
289 Возвращает (LeftOp->FilterStrand(StrandAttributes) && RightOp->FilterStrand(StrandAttributes))
```

<a id="sym-250537"></a>

## FStrandFilterOp_Or::FStrandFilterOp_Or

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 294 · function

```
FStrandFilterOp_Or::FStrandFilterOp_Or(TUniquePtr<FComposableStrandFilterOp> InLeftOp,TUniquePtr<FComposableStrandFilterOp> InRightOp)
```

AST · строки 294–296

```
295 Инициализирует — : LeftOp(MoveTemp(InLeftOp)), RightOp(MoveTemp(InRightOp))
296 Пустое тело функции.
```

<a id="sym-250538"></a>

## FStrandFilterOp_Or::FilterStrand

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 298 · function

```
bool FStrandFilterOp_Or::FilterStrand(const FHairStrandAttribsRefProxy & StrandAttributes)
```

AST · строки 298–301

```
300 Возвращает (LeftOp->FilterStrand(StrandAttributes) || RightOp->FilterStrand(StrandAttributes))
```

<a id="sym-250539"></a>

## FStrandFilterOp_InCardGroup::FStrandFilterOp_InCardGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 305 · function

```
FStrandFilterOp_InCardGroup::FStrandFilterOp_InCardGroup(const TSet<FName> & InCardGroupIds)
```

AST · строки 305–307

```
306 Инициализирует — : CardGroupNames(InCardGroupIds)
307 Пустое тело функции.
```

<a id="sym-250540"></a>

## FStrandFilterOp_InCardGroup::FilterStrand

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.cpp, строка 309 · function

```
bool FStrandFilterOp_InCardGroup::FilterStrand(const FHairStrandAttribsRefProxy & StrandAttributes)
```

AST · строки 309–313

```
312 Возвращает StrandAttributes.HasCardGroupName() ? CardGroupNames.Contains(StrandAttributes.GetCardGroupName()) : true
```

<a id="sym-250541"></a>

## FHairStrandAttribsRefProxy::IsValid

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 20 · prototype

```
bool FHairStrandAttribsRefProxy::IsValid() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250495)

<a id="sym-250542"></a>

## FHairStrandAttribsRefProxy::IsGuideStrand

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 22 · prototype

```
bool FHairStrandAttribsRefProxy::IsGuideStrand() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250496)

<a id="sym-250543"></a>

## FHairStrandAttribsRefProxy::HasGroupID

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 24 · prototype

```
bool FHairStrandAttribsRefProxy::HasGroupID() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250497)

<a id="sym-250544"></a>

## FHairStrandAttribsRefProxy::GetGroupID

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 25 · prototype

```
const int & FHairStrandAttribsRefProxy::GetGroupID() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250498)

<a id="sym-250545"></a>

## FHairStrandAttribsRefProxy::HasStrandWidth

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 27 · prototype

```
bool FHairStrandAttribsRefProxy::HasStrandWidth() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250499)

<a id="sym-250546"></a>

## FHairStrandAttribsRefProxy::GetStrandWidth

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 28 · prototype

```
const float & FHairStrandAttribsRefProxy::GetStrandWidth() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250500)

<a id="sym-250547"></a>

## FHairStrandAttribsRefProxy::HasCardGroupName

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 30 · prototype

```
bool FHairStrandAttribsRefProxy::HasCardGroupName() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250501)

<a id="sym-250548"></a>

## FHairStrandAttribsRefProxy::GetCardGroupName

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 31 · prototype

```
const FName & FHairStrandAttribsRefProxy::GetCardGroupName() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250502)

<a id="sym-250549"></a>

## FHairStrandAttribsRefProxy::HasBasisType

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 33 · prototype

```
bool FHairStrandAttribsRefProxy::HasBasisType() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250503)

<a id="sym-250550"></a>

## FHairStrandAttribsRefProxy::GetBasisType

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 34 · prototype

```
EGroomBasisType FHairStrandAttribsRefProxy::GetBasisType() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250504)

<a id="sym-250551"></a>

## FHairStrandAttribsRefProxy::HasCurveType

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 36 · prototype

```
bool FHairStrandAttribsRefProxy::HasCurveType() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250505)

<a id="sym-250552"></a>

## FHairStrandAttribsRefProxy::GetCurveType

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 37 · prototype

```
EGroomCurveType FHairStrandAttribsRefProxy::GetCurveType() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250506)

<a id="sym-250553"></a>

## FHairStrandAttribsRefProxy::HasKnots

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 39 · prototype

```
bool FHairStrandAttribsRefProxy::HasKnots() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250507)

<a id="sym-250554"></a>

## FHairStrandAttribsRefProxy::GetKnots

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 40 · prototype

```
TArrayAttribute<const float> FHairStrandAttribsRefProxy::GetKnots() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250508)

<a id="sym-250555"></a>

## FHairStrandAttribsRefProxy::NumVerts

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 43 · prototype

```
int FHairStrandAttribsRefProxy::NumVerts() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250509)

Комментарий исходника

```
Per-strand vertex info
```

<a id="sym-250556"></a>

## FHairStrandAttribsRefProxy::GetVertexPosition

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 44 · prototype

```
const FVector3f & FHairStrandAttribsRefProxy::GetVertexPosition(int Index) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250510)

<a id="sym-250557"></a>

## FHairStrandAttribsRefProxy::GetVertexPositions

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 45 · prototype

```
TArrayView<const FVector3f> FHairStrandAttribsRefProxy::GetVertexPositions() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250511)

<a id="sym-250558"></a>

## FHairStrandAttribsRefProxy::HasVertexWidths

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 47 · prototype

```
bool FHairStrandAttribsRefProxy::HasVertexWidths() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250512)

<a id="sym-250559"></a>

## FHairStrandAttribsRefProxy::GetVertexWidth

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 48 · prototype

```
const float & FHairStrandAttribsRefProxy::GetVertexWidth(int Index) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250513)

<a id="sym-250560"></a>

## FHairStrandAttribsRefProxy::GetVertexWidths

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 49 · prototype

```
TArrayView<const float> FHairStrandAttribsRefProxy::GetVertexWidths() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250514)

<a id="sym-250561"></a>

## FHairStrandAttribsRefProxy::HasVertexAO

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 51 · prototype

```
bool FHairStrandAttribsRefProxy::HasVertexAO() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250515)

<a id="sym-250562"></a>

## FHairStrandAttribsRefProxy::GetVertexAO

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 52 · prototype

```
const float & FHairStrandAttribsRefProxy::GetVertexAO(int Index) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250516)

<a id="sym-250563"></a>

## FHairStrandAttribsRefProxy::GetVertexAOs

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 53 · prototype

```
TArrayView<const float> FHairStrandAttribsRefProxy::GetVertexAOs() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250517)

<a id="sym-250564"></a>

## FHairStrandAttribsRefProxy::FHairStrandAttribsRefProxy

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 57 · prototype

```
FHairStrandAttribsRefProxy::FHairStrandAttribsRefProxy()
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-250565"></a>

## FHairStrandAttribsRefProxy::FHairStrandAttribsRefProxy

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 58 · prototype

```
FHairStrandAttribsRefProxy::FHairStrandAttribsRefProxy(const FHairDescription & InHairDescription)
```

[Разбор связанной реализации](symbols-0251.md#sym-250518)

<a id="sym-250566"></a>

## FHairStrandAttribsRefProxy::SetStrand

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 60 · prototype

```
void FHairStrandAttribsRefProxy::SetStrand(int InStrandIndex)
```

[Разбор связанной реализации](symbols-0251.md#sym-250519)

<a id="sym-250567"></a>

## FHairStrandAttribsIteratorEnd::FHairStrandAttribsIteratorEnd

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 86 · prototype

```
FHairStrandAttribsIteratorEnd::FHairStrandAttribsIteratorEnd(const FHairDescription & InHairDescription,int32 InEndIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0251.md#sym-250520)

<a id="sym-250568"></a>

## FHairStrandAttribsConstIterator::FHairStrandAttribsConstIterator

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 111 · prototype

```
FHairStrandAttribsConstIterator::FHairStrandAttribsConstIterator(const FHairDescription & InHairDescription,int32 InStartIndex=0,EIgnoreStrandFlags InIgnoreFlags=EIgnoreStrandFlags::DefaultIgnore)
```

Реализация для этой записи пока не установлена.

<a id="sym-250569"></a>

## FHairStrandAttribsConstIterator::operator *

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 113 · prototype

```
const FHairStrandAttribsRefProxy & FHairStrandAttribsConstIterator::operator *() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250522)

<a id="sym-250570"></a>

## FHairStrandAttribsConstIterator::operator ->

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 114 · prototype

```
const FHairStrandAttribsRefProxy * FHairStrandAttribsConstIterator::operator ->() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250523)

<a id="sym-250571"></a>

## FHairStrandAttribsConstIterator::operator ++

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 115 · prototype

```
FHairStrandAttribsConstIterator & FHairStrandAttribsConstIterator::operator ++()
```

[Разбор связанной реализации](symbols-0251.md#sym-250524)

<a id="sym-250572"></a>

## FHairStrandAttribsConstIterator::operator !=

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 116 · prototype

```
bool FHairStrandAttribsConstIterator::operator !=(const FHairStrandAttribsConstIterator & Iter) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250525)

<a id="sym-250573"></a>

## FHairStrandAttribsConstIterator::operator !=

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 117 · prototype

```
bool FHairStrandAttribsConstIterator::operator !=(const FHairStrandAttribsIteratorEnd & Iter) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250526)

<a id="sym-250574"></a>

## FHairStrandAttribsConstIterator::FHairStrandAttribsConstIterator

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 120 · prototype

```
FHairStrandAttribsConstIterator::FHairStrandAttribsConstIterator()
```

Явное объявление · строки 120–120

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-250575"></a>

## FHairStrandAttribsConstIterator::FindFiltered

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 122 · prototype

```
void FHairStrandAttribsConstIterator::FindFiltered()
```

[Разбор связанной реализации](symbols-0251.md#sym-250527)

<a id="sym-250576"></a>

## FStrandAttributesRange::FStrandAttributesRange

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 138 · prototype

```
FStrandAttributesRange::FStrandAttributesRange(const FHairDescription & HairDesc,FHairStrandAttribsConstIterator::EIgnoreStrandFlags InIgnoreFlags=FHairStrandAttribsConstIterator::DefaultIgnore)
```

[Разбор связанной реализации](symbols-0251.md#sym-250528)

Комментарий исходника

```
Creates a helper class which will return iterator over each strand in a hair description with an attribute proxy to make it relatively easy to access per-strand attributes
@param HairDesc FHairDescription for the groom
@param InIgnoreFlags Flags indicating what strands to ignore during traversal (defaults to ignore guide strands and empty (vert) strands)
```

<a id="sym-250577"></a>

## FStrandAttributesRange::IsValid

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 140 · prototype

```
bool FStrandAttributesRange::IsValid() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250529)

<a id="sym-250578"></a>

## FStrandAttributesRange::NumStrands

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 141 · prototype

```
int FStrandAttributesRange::NumStrands() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250530)

<a id="sym-250579"></a>

## FStrandAttributesRange::NumVerts

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 142 · prototype

```
int FStrandAttributesRange::NumVerts() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250531)

<a id="sym-250580"></a>

## FStrandAttributesRange::First

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 144 · prototype

```
const FHairStrandAttribsRefProxy & FStrandAttributesRange::First() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250532)

<a id="sym-250581"></a>

## FStrandAttributesRange::begin

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 146 · prototype

```
FHairStrandAttribsConstIterator FStrandAttributesRange::begin() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250533)

<a id="sym-250582"></a>

## FStrandAttributesRange::end

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 147 · prototype

```
FHairStrandAttribsIteratorEnd FStrandAttributesRange::end() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250534)

<a id="sym-250583"></a>

## FComposableStrandFilterOp::FilterStrand

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 158 · prototype

```
bool FComposableStrandFilterOp::FilterStrand(const FHairStrandAttribsRefProxy & StrandAttributes)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-250584"></a>

## FComposableStrandFilterOp::~FComposableStrandFilterOp

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 160 · prototype

```
FComposableStrandFilterOp::~FComposableStrandFilterOp()
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-250585"></a>

## FComposableStrandFilterOp::FComposableStrandFilterOp

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 162 · prototype

```
FComposableStrandFilterOp::FComposableStrandFilterOp()
```

Явное объявление · строки 162–162

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-250586"></a>

## FStrandFilterOp_And::FStrandFilterOp_And

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 168 · prototype

```
FStrandFilterOp_And::FStrandFilterOp_And(TUniquePtr<FComposableStrandFilterOp> InLeftOp,TUniquePtr<FComposableStrandFilterOp> InRightOp)
```

[Разбор связанной реализации](symbols-0251.md#sym-250535)

<a id="sym-250587"></a>

## FStrandFilterOp_And::FilterStrand

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 169 · prototype

```
bool FStrandFilterOp_And::FilterStrand(const FHairStrandAttribsRefProxy & StrandAttributes)
```

[Разбор связанной реализации](symbols-0251.md#sym-250536)

<a id="sym-250588"></a>

## FStrandFilterOp_Or::FStrandFilterOp_Or

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 179 · prototype

```
FStrandFilterOp_Or::FStrandFilterOp_Or(TUniquePtr<FComposableStrandFilterOp> InLeftOp,TUniquePtr<FComposableStrandFilterOp> InRightOp)
```

[Разбор связанной реализации](symbols-0251.md#sym-250537)

<a id="sym-250589"></a>

## FStrandFilterOp_Or::FilterStrand

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 180 · prototype

```
bool FStrandFilterOp_Or::FilterStrand(const FHairStrandAttribsRefProxy & StrandAttributes)
```

[Разбор связанной реализации](symbols-0251.md#sym-250538)

<a id="sym-250590"></a>

## FStrandFilterOp_InCardGroup::FStrandFilterOp_InCardGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 190 · prototype

```
FStrandFilterOp_InCardGroup::FStrandFilterOp_InCardGroup(const TSet<FName> & InCardGroupIds)
```

[Разбор связанной реализации](symbols-0251.md#sym-250539)

<a id="sym-250591"></a>

## FStrandFilterOp_InCardGroup::FilterStrand

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandFilter.h, строка 191 · prototype

```
bool FStrandFilterOp_InCardGroup::FilterStrand(const FHairStrandAttribsRefProxy & StrandAttributes)
```

[Разбор связанной реализации](symbols-0251.md#sym-250540)

<a id="sym-250592"></a>

## FHairCardGenStrandNSCInterpolator::FHairCardGenStrandNSCInterpolator

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandNCSInterpolator.cpp, строка 6 · function

```
FHairCardGenStrandNSCInterpolator::FHairCardGenStrandNSCInterpolator(const TArray<FVector> & Positions,const TArray<float> & Widths,const TArray<float> & AOs)
```

AST · строки 6–43

```
8 Объявляет — int NumPoints = Positions.Num();
10 Объявляет — TArray<float> X, Y, Z;
11 Вызывает X.SetNum(NumPoints)
12 Вызывает Y.SetNum(NumPoints)
13 Вызывает Z.SetNum(NumPoints)
15 Цикл — for (int i = 0; i < NumPoints; i++)
16   Записывает в X[i] значение Positions[i].X
17   Записывает в Y[i] значение Positions[i].Y
18   Записывает в Z[i] значение Positions[i].Z
21 Объявляет — TArray<float> DistancesFromStart;
22 Вызывает DistancesFromStart.SetNum(NumPoints)
23 Записывает в DistancesFromStart[0] значение 0
24 Цикл — for (int i = 1; i < NumPoints; ++i)
26   Записывает в DistancesFromStart[i] значение DistancesFromStart[i - 1] + FVector::Dist(Positions[i], Positions[i - 1])
28 Цикл — for (int i = 1; i < NumPoints; ++i)
30   Записывает в DistancesFromStart[i] значение (DistancesFromStart[i] + float(i) * 0.1 * DistancesFromStart.Last()) / ((0.1 * float(NumPoints) + 0.9) * DistancesFromStart.Last())
33 Вызывает Splines.Reserve(5)
35 Вызывает Splines.Add(FHairCardGenNaturalCubicSplines(DistancesFromStart, X))
36 Вызывает Splines.Add(FHairCardGenNaturalCubicSplines(DistancesFromStart, Y))
37 Вызывает Splines.Add(FHairCardGenNaturalCubicSplines(DistancesFromStart, Z))
38 Вызывает Splines.Add(FHairCardGenNaturalCubicSplines(DistancesFromStart, Widths))
39 Если (AOs.Num() > 0)
41   Вызывает Splines.Add(FHairCardGenNaturalCubicSplines(DistancesFromStart, AOs))
```

<a id="sym-250593"></a>

## FHairCardGenStrandNSCInterpolator::GetInterpolatedStrand

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandNCSInterpolator.cpp, строка 45 · function

```
FHairCardGenStrandNSCInterpolator::StrandInterpolationResult FHairCardGenStrandNSCInterpolator::GetInterpolatedStrand(const int NumInterpolatedPoints)
```

AST · строки 45–73

```
47 Объявляет — StrandInterpolationResult Result;
49 Вызывает Result.Positions.SetNum(NumInterpolatedPoints * 3)
50 Вызывает Result.Widths.SetNum(NumInterpolatedPoints)
51 Если (Splines.Num() == 5)
53   Вызывает Result.AOs.SetNum(NumInterpolatedPoints)
56 Цикл — for (int i = 0; i < NumInterpolatedPoints; i++)
58   Объявляет — float T = float(i) / float(NumInterpolatedPoints - 1);
60   Цикл — for (int j = 0; j < 3; j++)
62     Записывает в Result.Positions[i * 3 + j] значение Splines[j](T)
64   Записывает в Result.Widths[i] значение Splines[3](T)
66   Если (Splines.Num() == 5)
68     Записывает в Result.AOs[i] значение Splines[4](T)
72 Возвращает Result
```

<a id="sym-250594"></a>

## FHairCardGenStrandNSCInterpolator::FHairCardGenStrandNSCInterpolator

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandNCSInterpolator.h, строка 23 · prototype

```
FHairCardGenStrandNSCInterpolator::FHairCardGenStrandNSCInterpolator(const TArray<FVector> & Positions,const TArray<float> & Widths,const TArray<float> & AOs)
```

[Разбор связанной реализации](symbols-0251.md#sym-250592)

<a id="sym-250595"></a>

## FHairCardGenStrandNSCInterpolator::GetInterpolatedStrand

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGenStrandNCSInterpolator.h, строка 24 · prototype

```
StrandInterpolationResult FHairCardGenStrandNSCInterpolator::GetInterpolatedStrand(const int NumInterpolatedPoints)
```

[Разбор связанной реализации](symbols-0251.md#sym-250593)

<a id="sym-250596"></a>

## LLM_DEFINE_TAG

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 42 · prototype

```
LogHairCardGenerator LLM_DEFINE_TAG(HairCardGenerator)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-250597"></a>

## FHairCardGenController::GetHairCardGenerator

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 59 · prototype

```
TObjectPtr<UHairCardGenControllerBase> FHairCardGenController::GetHairCardGenerator()
```

[Разбор связанной реализации](symbols-0251.md#sym-250598)

<a id="sym-250598"></a>

## FHairCardGenController::GetHairCardGenerator

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 68 · function

```
TObjectPtr<UHairCardGenControllerBase> FHairCardGenController::GetHairCardGenerator()
```

AST с фрагментами · строки 68–88

```
70 Если ( HairCardGenController.IsValid() )
71   Возвращает HairCardGenController.Get()
74 Объявляет — TArray<UObject*> HairCardGenControllers;
75 Вызывает GetObjectsOfClass(UHairCardGenControllerBase::StaticClass(), HairCardGenControllers)
77 Если ( HairCardGenControllers.Num() == 0 )
79   Вызывает UE_LOGF(LogHairCardGenerator, Error, "Failed to find an active hair card controller.")
80   Возвращает nullptr
83 Если ( HairCardGenControllers.Num() != 1 )
84   Вызывает UE_LOGF(LogHairCardGenerator, Warning, "More than one active hair-card controller (using first controller found).")
86 Записывает в HairCardGenController значение TWeakObjectPtr<UHairCardGenControllerBase>(static_cast<UHairCardGenControllerBase*>(HairCardGenControllers[0]))
87 Возвращает HairCardGenController.Get()
```

<a id="sym-250599"></a>

## HairCardGeneratorEditor_Impl::ParseGroomAssetArg

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 96 · prototype

```
TObjectPtr<UGroomAsset> HairCardGeneratorEditor_Impl::ParseGroomAssetArg(const TArray<FString> & Args,bool bOptional)
```

[Разбор связанной реализации](symbols-0251.md#sym-250623)

<a id="sym-250600"></a>

## HairCardGeneratorEditor_Impl::FindCardSourceDescription

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 97 · prototype

```
FHairGroupsCardsSourceDescription * HairCardGeneratorEditor_Impl::FindCardSourceDescription(TObjectPtr<UGroomAsset> Groom,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0251.md#sym-250624)

<a id="sym-250601"></a>

## HairCardGeneratorEditor_Impl::CreateGroomSettingsLast

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 98 · prototype

```
TObjectPtr<UHairCardGeneratorPluginSettings> HairCardGeneratorEditor_Impl::CreateGroomSettingsLast(TObjectPtr<UGroomAsset> Groom,const FHairGroupsCardsSourceDescription & SourceDesc,const FString & DefaultDirectory="",const FString & DefaultName="")
```

[Разбор связанной реализации](symbols-0251.md#sym-250625)

<a id="sym-250602"></a>

## HairCardGeneratorEditor_Impl::DbgCmdCacheGroom

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 101 · prototype

```
void HairCardGeneratorEditor_Impl::DbgCmdCacheGroom(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0251.md#sym-250626)

<a id="sym-250603"></a>

## HairCardGeneratorEditor_Impl::LoadGroomData

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 103 · prototype

```
bool HairCardGeneratorEditor_Impl::LoadGroomData(UGroomAsset * GroomAsset,const bool SaveCached=false)
```

[Разбор связанной реализации](symbols-0251.md#sym-250627)

<a id="sym-250604"></a>

## HairCardGeneratorEditor_Impl::BuildHairCardGenGroomData

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 104 · prototype

```
bool HairCardGeneratorEditor_Impl::BuildHairCardGenGroomData(const int PointsPerStrand,const FHairDescription & InGroomData,FHairCardGen_GroomData & Out)
```

[Разбор связанной реализации](symbols-0251.md#sym-250628)

<a id="sym-250605"></a>

## HairCardGeneratorEditor_Impl::GenerateCardsForCardGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 105 · prototype

```
bool HairCardGeneratorEditor_Impl::GenerateCardsForCardGroup(const TObjectPtr<const UHairCardGeneratorPluginSettings> GenerationSettings,const int32 FilterIndex,const uint8 GenFlags)
```

[Разбор связанной реализации](symbols-0251.md#sym-250633)

<a id="sym-250606"></a>

## HairCardGeneratorEditor_Impl::GenerateCardsGeometry

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 106 · prototype

```
bool HairCardGeneratorEditor_Impl::GenerateCardsGeometry(TObjectPtr<const UHairCardGeneratorPluginSettings> Settings,int index,FHairCardGeomData & OutGeomData,FHairCardMeshData & OutMeshData,int32 & OutCardCount)
```

[Разбор связанной реализации](symbols-0251.md#sym-250630)

<a id="sym-250607"></a>

## HairCardGeneratorEditor_Impl::GetTextureImportNames

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 107 · prototype

```
void HairCardGeneratorEditor_Impl::GetTextureImportNames(UHairCardGeneratorPluginSettings * Settings,FHairCardImportSettings & ImportSettings)
```

[Разбор связанной реализации](symbols-0251.md#sym-250634)

<a id="sym-250608"></a>

## HairCardGeneratorEditor_Impl::ImportHairCardTextures

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 108 · prototype

```
TArray<UObject * > HairCardGeneratorEditor_Impl::ImportHairCardTextures(const FString & ImportSrc,const FString & ImportDst,const FHairCardImportSettings & ImportSettings)
```

[Разбор связанной реализации](symbols-0251.md#sym-250635)

<a id="sym-250609"></a>

## HairCardGeneratorEditor_Impl::CreateMeshInPackage

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 109 · prototype

```
UStaticMesh * HairCardGeneratorEditor_Impl::CreateMeshInPackage(const FString & DestinationPackage,const FString & BaseFilename,int GroupID)
```

[Разбор связанной реализации](symbols-0251.md#sym-250637)

<a id="sym-250610"></a>

## HairCardGeneratorEditor_Impl::AssignImportedTextures

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 110 · prototype

```
int32 HairCardGeneratorEditor_Impl::AssignImportedTextures(const TArray<UObject * > & ImportedAssets,const FHairCardImportSettings & ImportSettings,FHairGroupsCardsSourceDescription & Assignee)
```

[Разбор связанной реализации](symbols-0251.md#sym-250638)

<a id="sym-250611"></a>

## HairCardGeneratorEditor_Impl::CreateFinishNotification

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 111 · prototype

```
void HairCardGeneratorEditor_Impl::CreateFinishNotification(bool bSuccess,const FText & NotificationText)
```

[Разбор связанной реализации](symbols-0251.md#sym-250639)

<a id="sym-250612"></a>

## FHairCardGeneratorUtils::BuildGenerationSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 125 · function

```
bool FHairCardGeneratorUtils::BuildGenerationSettings(const bool bQuerySettings,UGroomAsset * NewGroomAsset,FHairGroupsCardsSourceDescription & CardsDesc,TObjectPtr<UHairCardGeneratorPluginSettings> & GenerationSettings,uint8 & AllGenFlags,uint8 & PipelineGenFlags,const FCardsGenerationAdvancedOptions & AdvancedOptions)
```

AST · строки 125–197

```
129 Объявляет — TObjectPtr<UHairCardGenControllerBase> CardGenController = FHairCardGenController::GetHairCardGenerator();
130 Если ( !CardGenController )
132   Вызывает UE_LOGF(LogHairCardGenerator, Error, "No hair card generator controller found, cannot generate hair cards!")
133   Возвращает false
136 Вызывает UE_CLOGF(CardsDesc.GenerationSettings && !UHairCardGeneratorPluginSettings::IsCompatibleSettings(CardsDesc.GenerationSettings), LogHairCardGenerator, Warning, "Old hair-card generation settings (from a different generator) will be discarded when you run this generator.")
138 Записывает в GenerationSettings значение CardGenController->GetGroomSettings(NewGroomAsset, CardsDesc.LODIndex)
139 Если ( !GenerationSettings )
141   Записывает в GenerationSettings значение HairCardGeneratorEditor_Impl::CreateGroomSettingsLast(NewGroomAsset, CardsDesc, AdvancedOptions.DefaultDirectory, AdvancedOptions.DefaultName)
143 Иначе
146   Вызывает GenerationSettings->SetGenerateForGroomGroup(CardsDesc.GroupIndex)
147   Вызывает GenerationSettings->PostResetUpdates()
150 Если (bQuerySettings)
152   Если ( !HairCardGenWindow_Utils::PromptUserWithHairCardGenDialog(GenerationSettings) )
154     Возвращает false
157 Иначе
159   Записывает в GenerationSettings->bGenerateGeometryForAllGroups значение AdvancedOptions.bGenerateGeometryForAllGroups
160   Записывает в GenerationSettings->bReduceCardsFromPreviousLOD значение AdvancedOptions.bReduceCardsFromPreviousLOD
161   Записывает в GenerationSettings->RandomSeed значение AdvancedOptions.RandomSeed
162   Записывает в GenerationSettings->bUseReservedSpaceFromPreviousLOD значение AdvancedOptions.bUseReservedSpaceFromPreviousLOD
163   Записывает в GenerationSettings->AtlasSize значение static_cast<EHairCardAtlasSize>(AdvancedOptions.AtlasSize)
164   Записывает в GenerationSettings->ReserveTextureSpaceLOD значение AdvancedOptions.ReserveTextureSpaceLOD
165   Записывает в GenerationSettings->bUseGroomAssetStrandWidth значение AdvancedOptions.bUseGroomAssetStrandWidth
169 Записывает в AllGenFlags значение GenerationSettings->GetAllPipelineGeneratedDifferences()
170 Если ( !GenerationSettings->CheckGenerationFlags(AllGenFlags, EHairCardGenerationPipeline::All) && CardsDesc.ImportedMesh != nullptr )
172   Вызывает UE_LOGF(LogHairCardGenerator, Display, "No settings changes, skipping hair card run")
173   Вызывает HairCardGeneratorEditor_Impl::CreateFinishNotification(true, LOCTEXT("HairCardGen.UpToDate", "Hair card assets are up to date"))
175   Возвращает false
179 Обновляет AllGenFlags операцией |= с (uint8)EHairCardGenerationPipeline::ImportUpdate
182 Записывает в PipelineGenFlags значение GenerationSettings->GetPipelineGeneratedDifferences()
185 Записывает в CardsDesc.GenerationSettings значение GenerationSettings
188 Вызывает CardsDesc.Textures.SetLayout(GenerationSettings->ChannelLayout)
191 Вызывает GenerationSettings->ClearPipelineGenerated()
194 Вызывает GenerationSettings->WriteGenerationSettings()
196 Возвращает true
```

<a id="sym-250613"></a>

## FHairCardGeneratorUtils::LoadGenerationSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 200 · function

```
bool FHairCardGeneratorUtils::LoadGenerationSettings(const TObjectPtr<UHairCardGeneratorPluginSettings> & GenerationSettings)
```

AST · строки 200–217

```
203 Объявляет — TObjectPtr<UHairCardGenControllerBase> CardGenController = FHairCardGenController::GetHairCardGenerator();
204 Если ( !CardGenController )
206   Вызывает UE_LOGF(LogHairCardGenerator, Error, "No hair card generator controller found, cannot generate hair cards!")
207   Возвращает false
210 Если ( !CardGenController->LoadSettings(GenerationSettings) )
212   Вызывает UE_LOGF(LogHairCardGenerator, Error, "Failed to load hair card generation settings. See log for details.")
213   Вызывает HairCardGeneratorEditor_Impl::CreateFinishNotification(false, LOCTEXT("HairCardGen.FailedSettingsLoad", "Failed to load hair card generation settings. See log for details."))
214   Возвращает false
216 Возвращает true
```

<a id="sym-250614"></a>

## FHairCardGeneratorUtils::GenerateCardsClumps

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 219 · function

```
bool FHairCardGeneratorUtils::GenerateCardsClumps(const TObjectPtr<const UHairCardGeneratorPluginSettings> & GenerationSettings,const int32 FilterIndex,const uint8 GenFlags,FHairCardClumpData & OutClumpData)
```

AST · строки 219–240

```
221 Объявляет — TObjectPtr<UHairCardGenControllerBase> CardGenController = FHairCardGenController::GetHairCardGenerator();
222 Если ( !CardGenController )
224   Возвращает false
227 Если ( UHairCardGeneratorPluginSettings::CheckGenerationFlags(GenFlags, EHairCardGenerationPipeline::StrandClustering) && !GenerationSettings->bReduceCardsFromPreviousLOD )
229   Если (!CardGenController->GenerateClumps(FilterIndex, OutClumpData))
231     Вызывает UE_LOGF(LogHairCardGenerator, Error, "Strand clustering failed for settings group %d. Check the log for details.", FilterIndex)
232     Возвращает false
234   Если (!CardGenController->SaveClumpData(FilterIndex, OutClumpData))
236     Вызывает UE_LOG(LogHairCardGenerator, Warning, TEXT("Failed to save clump data for settings group %d."), FilterIndex)
239 Возвращает true
```

<a id="sym-250615"></a>

## FHairCardGeneratorUtils::GenerateCardsGeometry

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 242 · function

```
bool FHairCardGeneratorUtils::GenerateCardsGeometry(const TObjectPtr<const UHairCardGeneratorPluginSettings> & GenerationSettings,const int32 FilterIndex,const uint8 GenFlags,FHairCardGeomData & OutGeomData,FHairCardMeshData & OutMeshData,int32 & OutCardCount)
```

AST с фрагментами · строки 242–262

```
244 Объявляет — TObjectPtr<UHairCardGenControllerBase> CardGenController = FHairCardGenController::GetHairCardGenerator();
245 Если ( !CardGenController )
247   Возвращает false
249 Если ( UHairCardGeneratorPluginSettings::CheckGenerationFlags(GenFlags, EHairCardGenerationPipeline::GeometryGeneration) )
251   Если ( !HairCardGeneratorEditor_Impl::GenerateCardsGeometry(GenerationSettings, FilterIndex, OutGeomData, OutMeshData, OutCardCount) )
253     Вызывает UE_LOGF(LogHairCardGenerator, Error, "Cards geometry failed for settings group %d. Check the log for details.", FilterIndex)
254     Возвращает false
256   Если (!CardGenController->SaveCardData(FilterIndex, OutGeomData, OutMeshData, OutCardCount))
258     Вызывает UE_LOG(LogHairCardGenerator, Warning, TEXT("Failed to save card data for settings group %d."), FilterIndex)
261 Возвращает true
```

<a id="sym-250616"></a>

## FHairCardGeneratorUtils::GenerateCardsTexturesClusters

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 264 · function

```
bool FHairCardGeneratorUtils::GenerateCardsTexturesClusters(const TObjectPtr<const UHairCardGeneratorPluginSettings> & GenerationSettings,const int32 FilterIndex,const uint8 GenFlags,FHairCardTextureClusterData & OutClusterData)
```

AST с фрагментами · строки 264–294

```
267 Объявляет — TObjectPtr<UHairCardGenControllerBase> CardGenController = FHairCardGenController::GetHairCardGenerator();
268 Если ( !CardGenController )
270   Возвращает false
272 Если ( UHairCardGeneratorPluginSettings::CheckGenerationFlags(GenFlags, EHairCardGenerationPipeline::TextureClustering) && !GenerationSettings->bReduceCardsFromPreviousLOD )
274   Объявляет — FHairCardGeomData GeomData;
275   Объявляет — FHairCardMeshData MeshData;
276   Объявляет — int32 CardCount = 0;
277   Если (!CardGenController->LoadCardData(FilterIndex, GeomData, MeshData, CardCount))
279     Вызывает UE_LOG(LogHairCardGenerator, Error, TEXT("Failed to load card data for settings group %d."), FilterIndex)
280     Возвращает false
283   Если (!CardGenController->ClusterTextures(FilterIndex, GeomData, MeshData, OutClusterData))
285     Вызывает UE_LOGF(LogHairCardGenerator, Error, "Texture clustering failed for settings group %d. Check the log for details.", FilterIndex)
286     Возвращает false
288   Если (!CardGenController->SaveTextureClusterData(FilterIndex, OutClusterData))
290     Вызывает UE_LOG(LogHairCardGenerator, Warning, TEXT("Failed to save texture cluster data for settings group %d."), FilterIndex)
293 Возвращает true
```

<a id="sym-250617"></a>

## FHairCardGeneratorUtils::GenerateTexturesLayoutAndAtlases

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 296 · function

```
bool FHairCardGeneratorUtils::GenerateTexturesLayoutAndAtlases(const TObjectPtr<const UHairCardGeneratorPluginSettings> & GenerationSettings,const uint8 GenFlags,FHairCardAtlasLayoutData & OutLayoutData,FHairCardAtlasUVData & OutAtlasUVData)
```

AST · строки 296–361

```
298 Объявляет — TObjectPtr<UHairCardGenControllerBase> CardGenController = FHairCardGenController::GetHairCardGenerator();
299 Если ( !CardGenController )
301   Возвращает false
304 Объявляет — const int32 NumGroups = GenerationSettings->GetFilterGroupSettings().Num();
305 Объявляет — TArray<FHairCardGeomData> AllGeom;
306 Объявляет — TArray<FHairCardMeshData> AllMesh;
307 Объявляет — TArray<FHairCardTextureClusterData> AllCluster;
308 Объявляет — TArray<int32> AllCardCount;
309 Вызывает AllGeom.SetNum(NumGroups)
310 Вызывает AllMesh.SetNum(NumGroups)
311 Вызывает AllCluster.SetNum(NumGroups)
312 Вызывает AllCardCount.SetNum(NumGroups)
313 Цикл — for (int32 i = 0; i < NumGroups; ++i)
315   Если (!CardGenController->LoadCardData(i, AllGeom[i], AllMesh[i], AllCardCount[i]))
317     Вызывает UE_LOG(LogHairCardGenerator, Error, TEXT("Failed to load card data for group %d in texture layout step."), i)
318     Возвращает false
320   Если (!CardGenController->LoadTextureClusterData(i, AllCluster[i]))
322     Вызывает UE_LOG(LogHairCardGenerator, Error, TEXT("Failed to load texture cluster data for group %d in texture layout step."), i)
323     Возвращает false
330 Объявляет — const bool bRunLayout = !GenerationSettings->bReduceCardsFromPreviousLOD;
331 Объявляет — const bool bRunRendering = UHairCardGeneratorPluginSettings::CheckGenerationFlags(GenFlags, EHairCardGenerationPipeline::TextureRendering) && !GenerationSettings->bReduceCardsFromPreviousLOD;
333 Если (bRunLayout)
335   Объявляет — FHairCardAtlasBinpackData BinpackData;
336   Если (!CardGenController->GenerateTextureLayout(AllGeom, AllMesh, AllCluster, OutLayoutData, BinpackData, OutAtlasUVData))
338     Вызывает UE_LOGF(LogHairCardGenerator, Error, "Texture layout failed. See log for details.")
339     Возвращает false
341   Вызывает CardGenController->SaveAtlasLayoutData(OutLayoutData)
342   Вызывает CardGenController->SaveAtlasBinpackData(BinpackData)
345 Если (bRunRendering)
347   Объявляет — FHairCardAtlasBinpackData BinpackData;
348   Если (!CardGenController->LoadAtlasBinpackData(BinpackData))
350     Вызывает UE_LOG(LogHairCardGenerator, Error, TEXT("Failed to load atlas binpack data for texture rendering step."))
351     Возвращает false
353   Если (!CardGenController->GenerateTextureAtlases(AllGeom, AllMesh, AllCluster, OutLayoutData, BinpackData, -1.0f))
355     Вызывает UE_LOGF(LogHairCardGenerator, Error, "Texture atlas creation failed. See log for details.")
356     Возвращает false
360 Возвращает true
```

<a id="sym-250618"></a>

## FHairCardGeneratorUtils::RunCardsGeneration

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 363 · function

```
bool FHairCardGeneratorUtils::RunCardsGeneration(const TObjectPtr<UHairCardGeneratorPluginSettings> & GenerationSettings,const uint8 PipelineFlags,const FGeneratorFunction & PipelineFunction,const bool bCheckFlags)
```

AST · строки 363–398

```
366 Объявляет — bool bAllGenerated = true;
367 Цикл — for ( int32 FilterIndex = 0; FilterIndex < GenerationSettings->GetFilterGroupSettings().Num(); ++FilterIndex )
369   Объявляет — const uint8 GroupGenFlags = bCheckFlags ? (PipelineFlags | GenerationSettings->GetPipelineFilterGroupDifferences(FilterIndex)) : static_cast<uint8>(EHairCardGenerationPipeline::All);
372   Если ( !GenerationSettings->CheckGenerationFlags(GroupGenFlags, EHairCardGenerationPipeline::GroupUpdate) )
374     Вызывает UE_LOGF(LogHairCardGenerator, Display, "Setttings group %d already generated. Skipping.", FilterIndex)
375     Переходит к следующей итерации — continue;
379   Вызывает GenerationSettings->ClearPipelineGeneratedFilterGroup(FilterIndex)
380   Обновляет bAllGenerated операцией &= с PipelineFunction(GenerationSettings, FilterIndex, GroupGenFlags)
383   Если ( !bAllGenerated )
385     Выходит из ближайшего цикла или switch — break;
388   Вызывает GenerationSettings->WritePipelineGeneratedFilterGroup(FilterIndex)
391 Если ( !bAllGenerated )
393   Вызывает UE_LOGF(LogHairCardGenerator, Error, "Failed to generate cards for all groups. See log for details.")
394   Вызывает HairCardGeneratorEditor_Impl::CreateFinishNotification(false, LOCTEXT("HairCardGen.FailedGeneration", "Failed to generate cards for all groups. See log for details."))
395   Возвращает false
397 Возвращает true
```

<a id="sym-250619"></a>

## GenerateHairCardGenGroomData

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 400 · function

```
bool GenerateHairCardGenGroomData(const int PointsPerStrand,const FHairDescription & InGroomData,FHairCardGen_GroomData & Out,const FHairCardGeneratorUtils::FBuilderFunction & BuilderFunction)
```

AST · строки 400–485

```
402 Объявляет — const int NumStrands = InGroomData.GetNumStrands();
403 Вызывает Out.Strands.Reserve(NumStrands)
405 Объявляет — TGroomAttributesConstRef<float> GroomHairWidth = InGroomData.GroomAttributes().GetAttributesRef<float>(HairAttribute::Groom::Width);
406 Объявляет — const FGroomID GroomID = FGroomID(0);
407 Объявляет — const float Groom_DefaultWidth = GroomHairWidth.IsValid() ? GroomHairWidth[GroomID] : 0.f;
409 Объявляет — FStrandAttributesRange TraverseStrands(InGroomData, FHairStrandAttribsConstIterator::DefaultIgnore);
410 Если ( !TraverseStrands.IsValid() )
411   Возвращает false
413 Вызывает UE_CLOGF(!TraverseStrands.First().HasGroupID(), LogHairCardGenerator, Warning, "Groom description has no physics group info, may not generate correctly")
415 Объявляет — const FHairStrandAttribsRefProxy& FirstStrand = TraverseStrands.First();
416 Вызывает UE_CLOGF((!FirstStrand.HasCurveType() || !FirstStrand.HasBasisType() || FirstStrand.HasKnots()), LogHairCardGenerator, Warning, "Invalid strand curve specification, treating as linear")
418 Объявляет — EGroomCurveType CurveType = FirstStrand.GetCurveType();
419 Объявляет — EGroomBasisType BasisType = FirstStrand.GetBasisType();
421 Если (CurveType == EGroomCurveType::VariableOrder)
423   Вызывает UE_LOGF(LogHairCardGenerator, Warning, "VariableOrder curves not supported, treating as linear")
425   Записывает в CurveType значение EGroomCurveType::Linear
426   Записывает в BasisType значение EGroomBasisType::NoBasis
429 Записывает в Out.CurveType значение StaticEnum<EGroomCurveType>()->GetNameStringByValue((int64)CurveType)
430 Записывает в Out.BasisType значение StaticEnum<EGroomBasisType>()->GetNameStringByValue((int64)BasisType)
432 Вызывает Out.VertexPositions.Reserve(NumStrands * PointsPerStrand * 3)
433 Вызывает Out.VertexWidths.Reserve(NumStrands * PointsPerStrand)
434 Объявляет — bool bHasAO = FirstStrand.HasVertexAO();
435 Если (bHasAO)
437   Вызывает Out.VertexOcclusions.Reserve(NumStrands * PointsPerStrand)
440 Объявляет — TArray<TArray<FVector>> StrandsPositions;
441 Вызывает BuilderFunction(StrandsPositions)
443 Объявляет — int32 StrandIndex = 0;
444 Перебор — for ( const FHairStrandAttribsRefProxy& StrandAttribs : TraverseStrands )
446   Объявляет — FHairCardGen_StrandData& OutStrandData = Out.Strands.AddDefaulted_GetRef();
447   Записывает в OutStrandData.GroupID значение StrandAttribs.HasGroupID() ? StrandAttribs.GetGroupID() : -1
449   Объявляет — const float Strand_DefaultWidth = StrandAttribs.HasStrandWidth() ? StrandAttribs.GetStrandWidth() : Groom_DefaultWidth;
451   Объявляет — TArray<FVector> VertexPositions;
452   Вызывает VertexPositions.SetNum(StrandAttribs.NumVerts())
453   Объявляет — TArray<float> VertexWidths;
454   Вызывает VertexWidths.SetNum(StrandAttribs.NumVerts())
455   Объявляет — TArray<float> VertexAOs;
456   Вызывает VertexAOs.Reserve(StrandAttribs.NumVerts())
458   Объявляет — const bool bIsVertexValid = StrandsPositions.IsValidIndex(StrandIndex) && (StrandAttribs.NumVerts() <= StrandsPositions[StrandIndex].Num());
459   Цикл — for (int StrandVertIndex = 0; StrandVertIndex < StrandAttribs.NumVerts(); ++StrandVertIndex)
461     Записывает в VertexPositions[StrandVertIndex] значение bIsVertexValid ? StrandsPositions[StrandIndex][StrandVertIndex] : FVector(StrandAttribs.GetVertexPosition(StrandVertIndex))
462     Записывает в VertexWidths[StrandVertIndex] значение StrandAttribs.HasVertexWidths() ? StrandAttribs.GetVertexWidth(StrandVertIndex) : Strand_DefaultWidth
463     Если (bHasAO)
465       Вызывает VertexAOs.Add(StrandAttribs.GetVertexAO(StrandVertIndex))
469   Объявляет — FHairCardGenStrandNSCInterpolator::StrandInterpolationResult InterpolatedStrand = FHairCardGenStrandNSCInterpolator(VertexPositions, VertexWidths, VertexAOs).GetInterpolatedStrand(PointsPerStrand);
471   Вызывает Out.VertexPositions.Append(InterpolatedStrand.Positions)
472   Вызывает Out.VertexWidths.Append(InterpolatedStrand.Widths)
473   Вызывает Out.VertexOcclusions.Append(InterpolatedStrand.AOs)
474   Операция — ++StrandIndex
477 Вызывает Out.Strands.Shrink()
478 Вызывает Out.VertexPositions.Shrink()
479 Вызывает Out.VertexWidths.Shrink()
480 Вызывает Out.VertexOcclusions.Shrink()
482 Записывает в Out.HairlineGroupID значение INDEX_NONE
484 Возвращает true
```

<a id="sym-250620"></a>

## FHairCardGeneratorUtils::BuildCardsGroups

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 487 · function

```
void FHairCardGeneratorUtils::BuildCardsGroups(TObjectPtr<const UGroomAsset> GroomAsset,TArray<FName> & GroupNames,TArray<int32> & GroupCount)
```

Передаёт управление HairCardSettings_Helpers::GetStrandCardGroupInfo с аргументами GroomAsset, GroupNames, GroupCount. Сам вызов записан как отдельная инструкция.

AST · строки 487–490

```
489 Вызывает HairCardSettings_Helpers::GetStrandCardGroupInfo(GroomAsset, GroupNames, GroupCount)
```

<a id="sym-250621"></a>

## FHairCardGeneratorUtils::LoadGroomStrands

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 492 · function

```
bool FHairCardGeneratorUtils::LoadGroomStrands(const UGroomAsset * GroomAsset,const FBuilderFunction & BuilderFunction)
```

AST · строки 492–504

```
494 Объявляет — TObjectPtr<UHairCardGenControllerBase> CardGenController = FHairCardGenController::GetHairCardGenerator();
495 Если ( !CardGenController )
497   Возвращает false
499 Объявляет — FHairCardGen_GroomData CardGenData;
500 Вызывает GenerateHairCardGenGroomData(CardGenController->GetPointsPerCurve(), GroomAsset->GetHairDescription(), CardGenData, BuilderFunction)
502 Объявляет — FString CachedGroomsPath = FPaths::ProjectIntermediateDir() / TEXT("GroomHairCardGen") / TEXT("CachedGrooms");
503 Возвращает CardGenController->LoadGroomData(CardGenData, GroomAsset->GetName(), CachedGroomsPath)
```

<a id="sym-250622"></a>

## FHairCardGeneratorUtils::BuildCardsAssets

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 506 · function

```
bool FHairCardGeneratorUtils::BuildCardsAssets(UGroomAsset * NewGroomAsset,FHairGroupsCardsSourceDescription & CardsDesc,const TObjectPtr<UHairCardGeneratorPluginSettings> & GenerationSettings,const uint8 GenFlags)
```

AST · строки 506–607

```
510 Объявляет — TObjectPtr<UHairCardGenControllerBase> CardGenController = FHairCardGenController::GetHairCardGenerator();
511 Если ( !CardGenController )
513   Возвращает false
517 Если ( GenerationSettings->CheckGenerationFlags(GenFlags, EHairCardGenerationPipeline::ImportTextures) )
519   Объявляет — FHairCardImportSettings ImportSettings;
520   Вызывает HairCardGeneratorEditor_Impl::GetTextureImportNames(GenerationSettings, ImportSettings)
522   Объявляет — const FString TexturePath = GenerationSettings->GetTextureImportPath();
523   Объявляет — const FString TextureDest = GenerationSettings->GetTextureContentPath();
524   Вызывает UE_LOGF(LogHairCardGenerator, Display, "Importing generated cards from: %ls", *TexturePath)
525   Объявляет — TArray<UObject*> ImportedAssets = HairCardGeneratorEditor_Impl::ImportHairCardTextures(TexturePath, TextureDest, ImportSettings);
526   Если ( ImportedAssets.IsEmpty() )
528     Вызывает UE_LOGF(LogHairCardGenerator, Error, "Failed to import textures. Check '%ls' for the files.", *TexturePath)
529     Вызывает HairCardGeneratorEditor_Impl::CreateFinishNotification(false, LOCTEXT("HairCardGen.FailedTextureImport", "Failed to import textures. See log for details."))
530     Возвращает false
533   Объявляет — const int32 NumAssigned = HairCardGeneratorEditor_Impl::AssignImportedTextures(ImportedAssets, ImportSettings, CardsDesc);
534   Если ( NumAssigned == 0 )
536     Вызывает UE_LOGF(LogHairCardGenerator, Error, "Unable to assign any of the imported assets to the groom. Verify texture file name format.")
537     Вызывает HairCardGeneratorEditor_Impl::CreateFinishNotification(false, LOCTEXT("HairCardGen.FailedAssignImports", "Unable to assign any of the imported assets to the groom. See log for details."))
538     Возвращает false
543 Объявляет — const int32 NumPhysGroups = NewGroomAsset->GetHairDescriptionGroups().HairGroups.Num();
546 Если ( GenerationSettings->CheckGenerationFlags(GenFlags, EHairCardGenerationPipeline::GenerateMesh) )
548   Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT("GeneratingHairCards.BuildMesh", "Building mesh..."));
549   Вызывает SlowTask.MakeDialog(/*bShowCancelButton =*/true)
552   Объявляет — int OutGroupId = (NumPhysGroups > 1) ? GenerationSettings->GetGenerateForGroomGroup() : -1;
553   Объявляет — TObjectPtr<UStaticMesh> NewMesh = HairCardGeneratorEditor_Impl::CreateMeshInPackage(GenerationSettings->DestinationPath.Path, GenerationSettings->BaseFilename, OutGroupId);
554   Если ( !NewMesh )
557     Вызывает UE_LOGF(LogHairCardGenerator, Error, "Unable to create mesh in destination package.")
558     Вызывает HairCardGeneratorEditor_Impl::CreateFinishNotification(false, LOCTEXT("HairCardGen.FailedObjectCreate", "Unable to create mesh in destination package. See log for details."))
559     Возвращает false
563   Объявляет — const int32 NumGroupsForMesh = GenerationSettings->GetFilterGroupSettings().Num();
564   Объявляет — TArray<FHairCardGeomData> MeshAllGeom;
565   Объявляет — TArray<FHairCardMeshData> MeshAllMesh;
566   Объявляет — TArray<FHairCardTextureClusterData> MeshAllCluster;
567   Объявляет — TArray<int32> MeshAllCardCount;
568   Вызывает MeshAllGeom.SetNum(NumGroupsForMesh)
569   Вызывает MeshAllMesh.SetNum(NumGroupsForMesh)
570   Вызывает MeshAllCluster.SetNum(NumGroupsForMesh)
571   Вызывает MeshAllCardCount.SetNum(NumGroupsForMesh)
572   Цикл — for (int32 i = 0; i < NumGroupsForMesh; ++i)
574     Если (!CardGenController->LoadCardData(i, MeshAllGeom[i], MeshAllMesh[i], MeshAllCardCount[i]) || !CardGenController->LoadTextureClusterData(i, MeshAllCluster[i]))
577       Вызывает UE_LOG(LogHairCardGenerator, Error, TEXT("Failed to load stage data for group %d in mesh generation step."), i)
578       Вызывает HairCardGeneratorEditor_Impl::CreateFinishNotification(false, LOCTEXT("HairCardGen.FailedMeshGen", "Mesh generation failed. See log for details."))
579       Возвращает false
582   Объявляет — FHairCardAtlasLayoutData MeshLayoutData;
583   Если (!CardGenController->LoadAtlasLayoutData(MeshLayoutData))
585     Вызывает UE_LOG(LogHairCardGenerator, Error, TEXT("Failed to load atlas layout data in mesh generation step."))
586     Вызывает HairCardGeneratorEditor_Impl::CreateFinishNotification(false, LOCTEXT("HairCardGen.FailedMeshGen", "Mesh generation failed. See log for details."))
587     Возвращает false
590   Если ( !CardGenController->GenerateMesh(NewMesh, MeshAllGeom, MeshAllMesh, MeshAllCluster, MeshLayoutData) )
592     Вызывает UE_LOGF(LogHairCardGenerator, Error, "Mesh generation failed. See log for details.")
593     Вызывает HairCardGeneratorEditor_Impl::CreateFinishNotification(false, LOCTEXT("HairCardGen.FailedMeshGen", "Mesh generation failed. See log for details."))
594     Возвращает false
597   Записывает в CardsDesc.ImportedMesh значение NewMesh
598   Вызывает CardsDesc.UpdateMeshKey()
600   Вызывает NewMesh->PostEditChange()
601   Вызывает NewMesh->GetPackage()->MarkPackageDirty()
604 Вызывает GenerationSettings->WritePipelineGenerated()
605 Вызывает HairCardGeneratorEditor_Impl::CreateFinishNotification(true, LOCTEXT("HairCardGen.GenSuccess", "Hair cards generated successfully."))
606 Возвращает true
```

<a id="sym-250623"></a>

## HairCardGeneratorEditor_Impl::ParseGroomAssetArg

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 613 · function

```
TObjectPtr<UGroomAsset> HairCardGeneratorEditor_Impl::ParseGroomAssetArg(const TArray<FString> & Args,bool bOptional)
```

AST · строки 613–643

```
615 Если ( Args.Num() < 1 )
616   Возвращает nullptr
618 Объявляет — FString AssetPath = Args[0];
619 Объявляет — FSoftObjectPath CheckPath(AssetPath);
621 Если ( !CheckPath.IsValid() )
623   Вызывает UE_CLOGF(!bOptional, LogHairCardGenerator, Error, "The path is not a valid asset path.")
624   Возвращает nullptr
627 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
628 Объявляет — FAssetData ExistingAsset = AssetRegistryModule.Get().GetAssetByObjectPath(CheckPath);
629 Если (!ExistingAsset.IsValid())
631   Вызывает UE_CLOGF(!bOptional, LogHairCardGenerator, Error, "The asset path cannot be found in the registry.")
632   Возвращает nullptr
636 Если (ExistingAsset.GetClass() != UGroomAsset::StaticClass())
638   Вызывает UE_CLOGF(!bOptional, LogHairCardGenerator, Error, "The specified asset is not a groom asset.")
639   Возвращает nullptr
642 Возвращает LoadObject<UGroomAsset>(nullptr, *AssetPath)
```

<a id="sym-250624"></a>

## HairCardGeneratorEditor_Impl::FindCardSourceDescription

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 645 · function

```
FHairGroupsCardsSourceDescription * HairCardGeneratorEditor_Impl::FindCardSourceDescription(TObjectPtr<UGroomAsset> Groom,int32 LODIndex)
```

AST · строки 645–657

```
648 Перебор — for ( FHairGroupsCardsSourceDescription& Desc : Groom->GetHairGroupsCards() )
650   Если ( Desc.LODIndex == LODIndex)
652     Возвращает &Desc
656 Возвращает nullptr
```

<a id="sym-250625"></a>

## HairCardGeneratorEditor_Impl::CreateGroomSettingsLast

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 659 · function

```
TObjectPtr<UHairCardGeneratorPluginSettings> HairCardGeneratorEditor_Impl::CreateGroomSettingsLast(TObjectPtr<UGroomAsset> Groom,const FHairGroupsCardsSourceDescription & SourceDesc,const FString & DefaultDirectory,const FString & DefaultName)
```

AST · строки 659–672

```
662 Объявляет — TObjectPtr<UHairCardGeneratorPluginSettings> NewSettings = NewObject<UHairCardGeneratorPluginSettings>(/*Outer =*/Groom);
663 Вызывает NewSettings->SetSource(Groom, SourceDesc.LODIndex, SourceDesc.GroupIndex)
664 Вызывает NewSettings->ResetToDefault(DefaultDirectory, DefaultName)
667 Если ( NewSettings->ResetFromSettingsJson(DefaultDirectory, DefaultName) )
668   Возвращает NewSettings
670 Вызывает NewSettings->ResetFromSourceDescription(SourceDesc, DefaultDirectory, DefaultName)
671 Возвращает NewSettings
```

<a id="sym-250626"></a>

## HairCardGeneratorEditor_Impl::DbgCmdCacheGroom

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 674 · function

```
void HairCardGeneratorEditor_Impl::DbgCmdCacheGroom(const TArray<FString> & Args)
```

AST · строки 674–684

```
676 Объявляет — TObjectPtr<UGroomAsset> GroomAsset = HairCardGeneratorEditor_Impl::ParseGroomAssetArg(Args, false);
677 Если ( !GroomAsset )
678   Завершает вызов без значения
680 Если ( !HairCardGeneratorEditor_Impl::LoadGroomData(GroomAsset, true) )
682   Вызывает UE_LOGF(LogHairCardGenerator, Error, "Failed to cache groom asset.")
```

<a id="sym-250627"></a>

## HairCardGeneratorEditor_Impl::LoadGroomData

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 686 · function

```
bool HairCardGeneratorEditor_Impl::LoadGroomData(UGroomAsset * NewGroomAsset,const bool SaveCached)
```

AST · строки 686–716

```
688 Если (HairCardGeneratorEditor_Impl::LastGroom == NewGroomAsset && !SaveCached)
690   Возвращает true
692 Иначе
694   Объявляет — TObjectPtr<UHairCardGenControllerBase> CardGenController = FHairCardGenController::GetHairCardGenerator();
695   Если ( !CardGenController )
696     Возвращает false
698   Объявляет — FHairCardGen_GroomData RestructuredData;
699   Если ( !HairCardGeneratorEditor_Impl::BuildHairCardGenGroomData(CardGenController->GetPointsPerCurve(), NewGroomAsset->GetHairDescription(), RestructuredData))
700     Возвращает false
702   Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT("GeneratingHairCards.LoadGroom", "Loading Groom..."));
703   Вызывает SlowTask.MakeDialog(/*bShowCancelButton =*/true)
705   Объявляет — FString CachedGroomsPath = FPaths::ProjectIntermediateDir() / TEXT("GroomHairCardGen") / TEXT("CachedGrooms");
706   Если (!CardGenController->LoadGroomData(RestructuredData, NewGroomAsset->GetName(), CachedGroomsPath, SaveCached))
708     Возвращает false
710   Иначе
712     Записывает в HairCardGeneratorEditor_Impl::LastGroom значение NewGroomAsset
713     Возвращает true
```

<a id="sym-250628"></a>

## HairCardGeneratorEditor_Impl::BuildHairCardGenGroomData

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 718 · function

```
bool HairCardGeneratorEditor_Impl::BuildHairCardGenGroomData(const int PointsPerStrand,const FHairDescription & InGroomData,FHairCardGen_GroomData & Out)
```

AST · строки 718–721

```
720 Возвращает GenerateHairCardGenGroomData(PointsPerStrand, InGroomData, Out, [](TArray<TArray<FVector>>&){})
```

<a id="sym-250629"></a>

## HairCardGeneratorEditor_Impl::BuildHairCardGenGroomData::__anond974c58f0102

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 720 · function

```
HairCardGeneratorEditor_Impl::BuildHairCardGenGroomData::__anond974c58f0102(TArray<TArray<FVector>>&)
```

Лямбда AST · строки 720–720

```
720 Захват лямбды — []
720 Пустое тело функции.
```

<a id="sym-250630"></a>

## HairCardGeneratorEditor_Impl::GenerateCardsGeometry

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 723 · function

```
bool HairCardGeneratorEditor_Impl::GenerateCardsGeometry(TObjectPtr<const UHairCardGeneratorPluginSettings> Settings,int index,FHairCardGeomData & OutGeomData,FHairCardMeshData & OutMeshData,int32 & OutCardCount)
```

AST · строки 723–859

```
725 Объявляет — TObjectPtr<UHairCardGenControllerBase> CardGenController = FHairCardGenController::GetHairCardGenerator();
726 Если ( !CardGenController )
728   Возвращает false
731 Объявляет — FScopedSlowTask SlowTask(10, FText::Format(LOCTEXT("GeneratingHairCards.GeometryOptimization", "Generating cards geometry"), index));
734 Вызывает SlowTask.EnterProgressFrame(1)
735 Объявляет — FHairCardClumpData ClumpData;
736 Если (!CardGenController->LoadClumpData(index, ClumpData))
738   Вызывает UE_LOG(LogHairCardGenerator, Error, TEXT("Failed to load clump data for settings group %d. Check the log for details."), index)
739   Вызывает SlowTask.EnterProgressFrame(9)
740   Возвращает false
743 Если (!CardGenController->SetOptimizations(index, ClumpData))
745   Вызывает UE_LOGF(LogHairCardGenerator, Error, "Card geometry generation failed for settings group %d. Check the log for details.", index)
746   Вызывает SlowTask.EnterProgressFrame(9)
747   Возвращает false
750 Объявляет — TArray<int32> NumCards = CardGenController->GetNumCardsPerClump();
752 Объявляет — int TotalNumCards = 0;
753 Перебор — for (int CurrentNumCards : NumCards)
753   Обновляет TotalNumCards операцией += с CurrentNumCards
758 Если (NumCards.IsEmpty() || TotalNumCards == 0)
760   Вызывает UE_LOG(LogHairCardGenerator, Warning, TEXT("Settings group %d produced no cards — saving empty geometry data and continuing."), index)
761   Вызывает SlowTask.EnterProgressFrame(9)
762   Записывает в OutCardCount значение 0
763   Возвращает true
766 Объявляет — float AvgLength = 0;
767 Объявляет — float AvgCurvRadius = 0;
769 Объявляет — TArray<MatrixXf> AvgCurves;
770 Вызывает AvgCurves.SetNum(TotalNumCards)
772 Объявляет — int CardId = 0;
773 Цикл — for (int Id = 0; Id < NumCards.Num(); Id++)
775   Цикл — for (int Cid = 0; Cid < NumCards[Id]; Cid++)
777     Объявляет — const TArray<float> AvgCurvePoints = CardGenController->GetAverageCurve(Id, Cid);
779     Если (AvgCurvePoints.Num() == 0)
781       Вызывает UE_LOGF(LogHairCardGenerator, Error, "Card geometry generation failed for settings group %d. Check the log for details.", index)
782       Вызывает SlowTask.EnterProgressFrame(9)
783       Возвращает false
786     Записывает в AvgCurves[CardId] значение FHairCardGenCardSubdivider::TArrayToMatrixXf(AvgCurvePoints)
787     Обновляет AvgLength операцией += с FHairCardGenCardSubdivider::GetCurveLength(AvgCurves[CardId])
788     Обновляет AvgCurvRadius операцией += с FHairCardGenCardSubdivider::GetAverageCurvatureRadius(AvgCurves[CardId])
790     Операция — CardId++
794 Обновляет AvgLength операцией /= с (float)TotalNumCards
795 Обновляет AvgCurvRadius операцией /= с (float)TotalNumCards
797 Объявляет — auto GetSubdToleranceFromTriCount = [AvgLength, AvgCurvRadius, TotalNumCards](int TriCount) { const float NumSubdivisions = 0.5 * (float)TriCount / (float)TotalNumCards; return FHairCardGenCardSubdivider::GetToleranceFromLengthAndCurvRadius(AvgLength, AvgCurvRadius, NumSubdivisions); };
803 Объявляет — int const InitialTargetTriCount = Settings->GetFilterGroupSettings(index)->TargetTriangleCount;
805 Объявляет — FHairCardGenCardSubdivider Subdivider( GetSubdToleranceFromTriCount(InitialTargetTriCount), Settings->GetFilterGroupSettings(index)->UseAdaptiveSubdivision, Settings->GetFilterGroupSettings(index)->MaxVerticalSegmentsPerCard);
810 Если (InitialTargetTriCount <= 2 * TotalNumCards)
812   Вызывает Subdivider.SetSubdTolerance(-1.)
814 Иначе
816   Объявляет — auto CountTriangles = [&Subdivider, &AvgCurves]() { int TriCount = 0; for (int CardId = 0; CardId < AvgCurves.Num(); CardId++) TriCount += 2 * (Subdivider.GetSubdivisionPoints(AvgCurves[CardId]).Num() / 3 - 1); return TriCount; };
823   Объявляет — const int InitialTriCount = CountTriangles();
825   Объявляет — int ShiftedTargetTriCount = 2 * InitialTargetTriCount - InitialTriCount;
826   Объявляет — int const MinTargetTriCount = 2.2 * float(TotalNumCards * InitialTargetTriCount) / float(InitialTriCount);
827   Если (ShiftedTargetTriCount < MinTargetTriCount)
827     Записывает в ShiftedTargetTriCount значение MinTargetTriCount
829   Вызывает Subdivider.SetSubdTolerance(GetSubdToleranceFromTriCount(ShiftedTargetTriCount))
830   Объявляет — const int ShiftedTriCount = CountTriangles();
832   Если (InitialTriCount != ShiftedTriCount)
834     Объявляет — const int CorrectedTargetTriCount = InitialTargetTriCount + int(float(ShiftedTargetTriCount - InitialTargetTriCount) / float(ShiftedTriCount - InitialTriCount) * float(InitialTargetTriCount - InitialTriCount));
835     Вызывает Subdivider.SetSubdTolerance(GetSubdToleranceFromTriCount(CorrectedTargetTriCount))
839 Записывает в CardId значение 0
840 Цикл — for (int Id = 0; Id < NumCards.Num(); Id++)
842   Цикл — for (int Cid = 0; Cid < NumCards[Id]; Cid++)
844     Объявляет — TArray<float> SubdividedPoints = Subdivider.GetSubdivisionPoints(AvgCurves[CardId]);
845     Вызывает CardGenController->SetInterpolatedAvgCurve(Id, Cid, SubdividedPoints)
847     Операция — CardId++
851 Вызывает SlowTask.EnterProgressFrame(9)
852 Если (!CardGenController->GenerateCardsGeometry(OutGeomData, OutMeshData, OutCardCount))
854   Вызывает UE_LOGF(LogHairCardGenerator, Error, "Card geometry generation failed for settings group %d. Check the log for details.", index)
855   Возвращает false
858 Возвращает true
```

<a id="sym-250631"></a>

## HairCardGeneratorEditor_Impl::GenerateCardsGeometry::__anond974c58f0202

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 798 · function

```
HairCardGeneratorEditor_Impl::GenerateCardsGeometry::__anond974c58f0202(int TriCount)
```

Лямбда AST · строки 798–801

```
797 Захват лямбды — [AvgLength, AvgCurvRadius, TotalNumCards]
799 Объявляет — const float NumSubdivisions = 0.5 * (float)TriCount / (float)TotalNumCards;
800 Возвращает FHairCardGenCardSubdivider::GetToleranceFromLengthAndCurvRadius(AvgLength, AvgCurvRadius, NumSubdivisions)
```

<a id="sym-250632"></a>

## HairCardGeneratorEditor_Impl::GenerateCardsGeometry::__anond974c58f0302

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 817 · function

```
HairCardGeneratorEditor_Impl::GenerateCardsGeometry::__anond974c58f0302()
```

Лямбда AST · строки 817–821

```
816 Захват лямбды — [&Subdivider, &AvgCurves]
818 Объявляет — int TriCount = 0;
819 Цикл — for (int CardId = 0; CardId < AvgCurves.Num(); CardId++)
819   Обновляет TriCount операцией += с 2 * (Subdivider.GetSubdivisionPoints(AvgCurves[CardId]).Num() / 3 - 1)
820 Возвращает TriCount
```

<a id="sym-250633"></a>

## HairCardGeneratorEditor_Impl::GenerateCardsForCardGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 862 · function

```
bool HairCardGeneratorEditor_Impl::GenerateCardsForCardGroup(const TObjectPtr<const UHairCardGeneratorPluginSettings> GenerationSettings,const int32 FilterIndex,const uint8 GenFlags)
```

AST · строки 862–893

```
864 Объявляет — FScopedSlowTask SlowTask(10, FText::Format(LOCTEXT("GeneratingHairCards.GenerateGroup", "Generating Hair Cards for settings group {0}..."), FilterIndex));
865 Вызывает SlowTask.MakeDialog(/*bShowCancelButton =*/true)
867 Вызывает SlowTask.EnterProgressFrame(1)
868 Объявляет — FHairCardClumpData ClumpData;
869 Если (!FHairCardGeneratorUtils::GenerateCardsClumps(GenerationSettings, FilterIndex, GenFlags, ClumpData))
871   Вызывает SlowTask.EnterProgressFrame(9)
872   Возвращает false
875 Объявляет — FHairCardGeomData GeomData;
876 Объявляет — FHairCardMeshData MeshData;
877 Объявляет — int32 CardCount = 0;
878 Вызывает SlowTask.EnterProgressFrame(5)
879 Если (!FHairCardGeneratorUtils::GenerateCardsGeometry(GenerationSettings, FilterIndex, GenFlags, GeomData, MeshData, CardCount))
881   Вызывает SlowTask.EnterProgressFrame(4)
882   Возвращает false
885 Вызывает SlowTask.EnterProgressFrame(4)
886 Объявляет — FHairCardTextureClusterData ClusterData;
887 Если (!FHairCardGeneratorUtils::GenerateCardsTexturesClusters(GenerationSettings, FilterIndex, GenFlags, ClusterData))
889   Возвращает false
892 Возвращает true
```

<a id="sym-250634"></a>

## HairCardGeneratorEditor_Impl::GetTextureImportNames

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 895 · function

```
void HairCardGeneratorEditor_Impl::GetTextureImportNames(UHairCardGeneratorPluginSettings * Settings,FHairCardImportSettings & ImportSettings)
```

AST · строки 895–907

```
897 Объявляет — uint32 NumTextures = GetHairTextureLayoutTextureCount(Settings->ChannelLayout);
898 Объявляет — FString TextureBasename = Settings->GetTextureImportBaseName();
900 Вызывает ImportSettings.TextureNames.SetNum(NumTextures)
901 Записывает в ImportSettings.MeshName значение Settings->BaseFilename
903 Цикл — for (uint32 i = 0; i < NumTextures; ++i)
905   Записывает в ImportSettings.TextureNames[i] значение FString::Printf(TEXT("%s_TS%d"), *TextureBasename, i)
```

<a id="sym-250635"></a>

## HairCardGeneratorEditor_Impl::ImportHairCardTextures

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 909 · function

```
TArray<UObject * > HairCardGeneratorEditor_Impl::ImportHairCardTextures(const FString & ImportSrc,const FString & ImportDst,const FHairCardImportSettings & ImportSettings)
```

AST · строки 909–934

```
912 Объявляет — UTextureFactory* LinearTextureFactory = NewObject<UTextureFactory>();
913 Записывает в LinearTextureFactory->ColorSpaceMode значение ETextureSourceColorSpace::Linear
915 Объявляет — UAutomatedAssetImportData* AutoImportLinearTextures = NewObject<UAutomatedAssetImportData>();
916 Записывает в AutoImportLinearTextures->DestinationPath значение ImportDst
917 Записывает в AutoImportLinearTextures->bReplaceExisting значение true
918 Записывает в AutoImportLinearTextures->bSkipReadOnly значение false
919 Записывает в AutoImportLinearTextures->Factory значение LinearTextureFactory
921 Объявляет — IPlatformFile& FileManager = FPlatformFileManager::Get().GetPlatformFile();
922 Вызывает FileManager.IterateDirectory(*ImportSrc, [AutoImportLinearTextures, ImportSettings](const TCHAR* FilenameOrDirectory, const bool bIsDirectory)->bool { if (!bIsDirectory) { AutoImportLinearTextures->Filenames.Add(FString(FilenameOrDirectory)); } return true; } )
932 Объявляет — TArray<UObject*> ImportedAssets = FAssetToolsModule::GetModule().Get().ImportAssetsAutomated(AutoImportLinearTextures);
933 Возвращает ImportedAssets
```

<a id="sym-250636"></a>

## HairCardGeneratorEditor_Impl::ImportHairCardTextures::__anond974c58f0402

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 923 · function

```
bool HairCardGeneratorEditor_Impl::ImportHairCardTextures::__anond974c58f0402(const TCHAR* FilenameOrDirectory, const bool bIsDirectory)
```

Лямбда AST · строки 923–929

```
922 Захват лямбды — [AutoImportLinearTextures, ImportSettings]
924 Если (!bIsDirectory)
926   Вызывает AutoImportLinearTextures->Filenames.Add(FString(FilenameOrDirectory))
928 Возвращает true
```

<a id="sym-250637"></a>

## HairCardGeneratorEditor_Impl::CreateMeshInPackage

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 936 · function

```
UStaticMesh * HairCardGeneratorEditor_Impl::CreateMeshInPackage(const FString & DestinationPackage,const FString & BaseFilename,int GroupID)
```

AST · строки 936–973

```
938 Объявляет — FString MeshName = BaseFilename;
939 Если ( GroupID >= 0 )
941   Обновляет MeshName операцией += с FString::Printf(TEXT("_PG%d"), GroupID)
944 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
946 Объявляет — FString PackageDest = ObjectTools::SanitizeInvalidChars(FPaths::Combine(*DestinationPackage, *MeshName), INVALID_LONGPACKAGE_CHARACTERS);
947 Объявляет — FString ObjectName = ObjectTools::SanitizeObjectName(MeshName);
949 Объявляет — UPackage* PackageOuter = CreatePackage(*PackageDest);
950 Объявляет — TObjectPtr<UObject> ExistingMesh = FindObject<UStaticMesh>(PackageOuter, *ObjectName);
951 Если ( !ExistingMesh )
953   Объявляет — UStaticMesh* NewMesh = NewObject<UStaticMesh>(PackageOuter, UStaticMesh::StaticClass(), *ObjectName, RF_Public | RF_Standalone);
955   Вызывает AssetRegistryModule.Get().AssetCreated(NewMesh)
957   Возвращает NewMesh
960 Если ( ExistingMesh->GetClass()->IsChildOf(UStaticMesh::StaticClass()) )
963   Вызывает ExistingMesh->PreEditChange(nullptr)
964   Объявляет — UStaticMesh* NewMesh = NewObject<UStaticMesh>(PackageOuter, UStaticMesh::StaticClass(), *ObjectName, RF_Public | RF_Standalone);
965   Вызывает AssetRegistryModule.Get().AssetCreated(NewMesh)
967   Возвращает NewMesh
970 Вызывает UE_LOGF(LogHairCardGenerator, Error, "Non-mesh asset ('%ls') already exists in package: '%ls'", *ObjectName, *PackageDest)
972 Возвращает nullptr
```

<a id="sym-250638"></a>

## HairCardGeneratorEditor_Impl::AssignImportedTextures

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 975 · function

```
int32 HairCardGeneratorEditor_Impl::AssignImportedTextures(const TArray<UObject * > & ImportedAssets,const FHairCardImportSettings & ImportSettings,FHairGroupsCardsSourceDescription & Assignee)
```

AST · строки 975–1001

```
977 Объявляет — int32 AssignedAssets = 0;
978 Перебор — for (UObject* ImportedObject : ImportedAssets)
980   Объявляет — TObjectPtr<UTexture2D> TextureImport = Cast<UTexture2D>(ImportedObject);
981   Если ( TextureImport )
983     Объявляет — bool bFound = false;
984     Объявляет — int SlotIdx = ImportSettings.TextureNames.Find(TextureImport->GetName());
985     Если (SlotIdx != INDEX_NONE)
987       Вызывает Assignee.Textures.SetTexture(SlotIdx, TextureImport)
988       Записывает в bFound значение true
989       Операция — ++AssignedAssets
992     Вызывает UE_CLOGF(!bFound, LogHairCardGenerator, Warning, "Unable to determine which slot imported texture ('%ls') is for. Check your config.", *TextureImport->GetName())
994   Иначе
996     Вызывает UE_LOGF(LogHairCardGenerator, Warning, "Unused asset imported along with hair card mesh: '%ls'", *ImportedObject->GetName())
1000 Возвращает AssignedAssets
```

<a id="sym-250639"></a>

## HairCardGeneratorEditor_Impl::CreateFinishNotification

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 1003 · function

```
void HairCardGeneratorEditor_Impl::CreateFinishNotification(bool bSuccess,const FText & NotificationText)
```

AST · строки 1003–1018

```
1005 Объявляет — FNotificationInfo Info(NotificationText);
1007 Записывает в Info.bFireAndForget значение true
1008 Записывает в Info.bUseLargeFont значение true
1009 Записывает в Info.bUseSuccessFailIcons значение true
1011 Записывает в Info.FadeOutDuration значение 4.0f
1012 Записывает в Info.ExpireDuration значение Info.FadeOutDuration
1014 Объявляет — SNotificationItem::ECompletionState State = (bSuccess) ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail;
1016 Объявляет — TSharedPtr<SNotificationItem> NotificationPtr = FSlateNotificationManager::Get().AddNotification(Info);
1017 Вызывает NotificationPtr->SetCompletionState(State)
```

<a id="sym-250640"></a>

## FHairCardGeneratorEditorModule::StartupModule

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 1023 · function

```
void FHairCardGeneratorEditorModule::StartupModule()
```

AST с фрагментами · строки 1023–1032

```
1025 Вызывает LLM_SCOPE_BYTAG(HairCardGenerator)
1027 Вызывает HairCardGenerator_Utils::RegisterModularHairCardGenerator(this)
1030 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
1031 Вызывает PropertyModule.RegisterCustomClassLayout(UHairCardGeneratorPluginSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FHairCardSettingsDetailCustomization::MakeInstance))
```

<a id="sym-250641"></a>

## FHairCardGeneratorEditorModule::ShutdownModule

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 1034 · function

```
void FHairCardGeneratorEditorModule::ShutdownModule()
```

AST · строки 1034–1041

```
1036 Вызывает HairCardGenerator_Utils::UnregisterModularHairCardGenerator(this)
1039 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
1040 Вызывает PropertyModule.UnregisterCustomClassLayout(UHairCardGeneratorPluginSettings::StaticClass()->GetFName())
```

<a id="sym-250642"></a>

## FHairCardGeneratorEditorModule::GenerateHairCardsForLOD

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 1043 · function

```
bool FHairCardGeneratorEditorModule::GenerateHairCardsForLOD(UGroomAsset * NewGroomAsset,FHairGroupsCardsSourceDescription & CardsDesc)
```

AST · строки 1043–1098

```
1045 Объявляет — TObjectPtr<UHairCardGeneratorPluginSettings> GenerationSettings = nullptr;
1046 Объявляет — uint8 AllGenFlags = 0, PipelineGenFlags = 0;
1047 Если (!FHairCardGeneratorUtils::BuildGenerationSettings(true, NewGroomAsset, CardsDesc, GenerationSettings, AllGenFlags, PipelineGenFlags, FCardsGenerationAdvancedOptions()))
1049   Возвращает false
1052 Если (!HairCardGeneratorEditor_Impl::LoadGroomData(NewGroomAsset))
1054   Вызывает UE_LOGF(LogHairCardGenerator, Error, "Failed to load groom asset. See log for details.")
1055   Вызывает HairCardGeneratorEditor_Impl::CreateFinishNotification(false, LOCTEXT("HairCardGen.FailedGroomLoad", "Failed to load groom asset. See log for details."))
1056   Возвращает false
1059 Если (GenerationSettings)
1061   Вызывает GenerationSettings->UpdateStrandFilterAssignment()
1064 Если (!FHairCardGeneratorUtils::LoadGenerationSettings(GenerationSettings))
1066   Возвращает false
1070 Объявляет — TObjectPtr<UHairCardGenControllerBase> CardGenController = FHairCardGenController::GetHairCardGenerator();
1071 Если ( !CardGenController )
1073   Вызывает UE_LOGF(LogHairCardGenerator, Error, "No hair card generator controller found, cannot generate hair cards!")
1074   Возвращает false
1077 Если (!FHairCardGeneratorUtils::RunCardsGeneration(GenerationSettings, PipelineGenFlags, [](const TObjectPtr<const UHairCardGeneratorPluginSettings>& GenerationSettings, const int32 FilterIndex, const uint8 GenFlags) { return HairCardGeneratorEditor_Impl::GenerateCardsForCardGroup(GenerationSettings, FilterIndex, GenFlags); }))
1083   Возвращает false
1086 Объявляет — FHairCardAtlasLayoutData LayoutData;
1087 Объявляет — FHairCardAtlasUVData AtlasUVData;
1088 Если (!FHairCardGeneratorUtils::GenerateTexturesLayoutAndAtlases(GenerationSettings, AllGenFlags, LayoutData, AtlasUVData))
1090   Возвращает false
1093 Если (!FHairCardGeneratorUtils::BuildCardsAssets(NewGroomAsset, CardsDesc, GenerationSettings, AllGenFlags))
1095   Возвращает false
1097 Возвращает true
```

<a id="sym-250643"></a>

## FHairCardGeneratorEditorModule::GenerateHairCardsForLOD::__anond974c58f0502

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 1079 · function

```
FHairCardGeneratorEditorModule::GenerateHairCardsForLOD::__anond974c58f0502(const TObjectPtr<const UHairCardGeneratorPluginSettings>& GenerationSettings, const int32 FilterIndex, const uint8 GenFlags)
```

Лямбда AST · строки 1079–1081

```
1078 Захват лямбды — []
1080 Возвращает HairCardGeneratorEditor_Impl::GenerateCardsForCardGroup(GenerationSettings, FilterIndex, GenFlags)
```

<a id="sym-250644"></a>

## FHairCardGeneratorEditorModule::IsCompatibleSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 1100 · function

```
bool FHairCardGeneratorEditorModule::IsCompatibleSettings(UHairCardGenerationSettings * OldSettings)
```

Возвращает результат UHairCardGeneratorPluginSettings::IsCompatibleSettings с аргументами OldSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1100–1103

```
1102 Возвращает UHairCardGeneratorPluginSettings::IsCompatibleSettings(OldSettings)
```

<a id="sym-250645"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorModule.cpp, строка 1105 · prototype

```
IMPLEMENT_MODULE(FHairCardGeneratorEditorModule,HairCardGeneratorEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-250646"></a>

## UHairCardGeneratorEditorSettings::UHairCardGeneratorEditorSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorSettings.cpp, строка 7 · function

```
UHairCardGeneratorEditorSettings::UHairCardGeneratorEditorSettings()
```

AST · строки 7–11

```
8 Инициализирует — : HairCardAssetNameFormat(TEXT("{groom_name}_LOD{lod}")) , HairCardAssetPathFormat(TEXT("{groom_dir}"))
10 Пустое тело функции.
```

<a id="sym-250647"></a>

## UHairCardGeneratorEditorSettings::UHairCardGeneratorEditorSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorEditorSettings.h, строка 19 · prototype

```
UHairCardGeneratorEditorSettings::UHairCardGeneratorEditorSettings()
```

[Разбор связанной реализации](symbols-0251.md#sym-250646)

<a id="sym-250648"></a>

## FJsonHelper::ReadJsonSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 34 · prototype

```
TSharedPtr<FJsonObject> FJsonHelper::ReadJsonSettings(const FString & SettingsFilename)
```

[Разбор связанной реализации](symbols-0251.md#sym-250652)

Комментарий исходника

```
TODO: Need to cache settings with IDirectoryWatcher or FFileCache to avoid hitting fs constantly in UI (similar issue: HCS settings change detection)
```

<a id="sym-250649"></a>

## FJsonHelper::GetStringFieldDefault

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 36 · prototype

```
FString FJsonHelper::GetStringFieldDefault(const TSharedPtr<FJsonObject> & Json,const FString & FieldName,const FString & DefaultVal=TEXT (""))
```

[Разбор связанной реализации](symbols-0251.md#sym-250653)

<a id="sym-250650"></a>

## FJsonHelper::GetBoolFieldDefault

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 37 · prototype

```
bool FJsonHelper::GetBoolFieldDefault(const TSharedPtr<FJsonObject> & Json,const FString & FieldName,bool DefaultVal=false)
```

[Разбор связанной реализации](symbols-0251.md#sym-250654)

<a id="sym-250651"></a>

## FJsonHelper::GetIntFieldDefault

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 38 · prototype

```
int FJsonHelper::GetIntFieldDefault(const TSharedPtr<FJsonObject> & Json,const FString & FieldName,int DefaultVal=0)
```

[Разбор связанной реализации](symbols-0251.md#sym-250655)

<a id="sym-250652"></a>

## FJsonHelper::ReadJsonSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 41 · function

```
TSharedPtr<FJsonObject> FJsonHelper::ReadJsonSettings(const FString & SettingsFilename)
```

AST · строки 41–60

```
43 Объявляет — TSharedPtr<FJsonObject> JsonSettingsObject;
45 Объявляет — FString JsonText;
46 Если ( !FFileHelper::LoadFileToString(JsonText, *SettingsFilename) )
49   Возвращает nullptr
52 Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(JsonText);
53 Если ( !FJsonSerializer::Deserialize(JsonReader.Get(), JsonSettingsObject) )
56   Возвращает nullptr
59 Возвращает JsonSettingsObject
```

<a id="sym-250653"></a>

## FJsonHelper::GetStringFieldDefault

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 62 · function

```
FString FJsonHelper::GetStringFieldDefault(const TSharedPtr<FJsonObject> & Json,const FString & FieldName,const FString & DefaultVal)
```

AST · строки 62–70

```
64 Если (!Json->HasTypedField<EJson::String>(FieldName))
66   Возвращает DefaultVal
69 Возвращает Json->GetStringField(FieldName)
```

<a id="sym-250654"></a>

## FJsonHelper::GetBoolFieldDefault

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 72 · function

```
bool FJsonHelper::GetBoolFieldDefault(const TSharedPtr<FJsonObject> & Json,const FString & FieldName,bool DefaultVal)
```

AST · строки 72–80

```
74 Если (!Json->HasTypedField<EJson::Boolean>(FieldName))
76   Возвращает DefaultVal
79 Возвращает Json->GetBoolField(FieldName)
```

<a id="sym-250655"></a>

## FJsonHelper::GetIntFieldDefault

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 82 · function

```
int FJsonHelper::GetIntFieldDefault(const TSharedPtr<FJsonObject> & Json,const FString & FieldName,int DefaultVal)
```

AST · строки 82–90

```
84 Если (!Json->HasTypedField<EJson::Number>(FieldName))
86   Возвращает DefaultVal
89 Возвращает Json->GetIntegerField(FieldName)
```

<a id="sym-250656"></a>

## HairCardSettings_Helpers::ResetSettingsFromTemplate

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 97 · prototype

```
void HairCardSettings_Helpers::ResetSettingsFromTemplate(TObjectPtr<UObject> SettingsObject,TObjectPtr<const UObject> TemplateObject)
```

[Разбор связанной реализации](symbols-0251.md#sym-250663)

<a id="sym-250657"></a>

## HairCardSettings_Helpers::PipelineSettingsDiff

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 98 · prototype

```
uint8 HairCardSettings_Helpers::PipelineSettingsDiff(TObjectPtr<const UObject> SettingsObject,TObjectPtr<UObject> DiffObject)
```

[Разбор связанной реализации](symbols-0251.md#sym-250664)

<a id="sym-250658"></a>

## HairCardSettings_Helpers::IsWriteableSettingsProperty

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 99 · prototype

```
bool HairCardSettings_Helpers::IsWriteableSettingsProperty(FProperty * Property)
```

[Разбор связанной реализации](symbols-0251.md#sym-250665)

<a id="sym-250659"></a>

## HairCardSettings_Helpers::GetDefaultBaseNameForHairCards

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 107 · function

```
FString HairCardSettings_Helpers::GetDefaultBaseNameForHairCards(TObjectPtr<const UGroomAsset> GroomAsset,int LODIndex,const FString & DefaultName)
```

AST · строки 107–123

```
109 Объявляет — const UHairCardGeneratorEditorSettings* ConfigSettings = GetDefault<UHairCardGeneratorEditorSettings>();
111 Объявляет — FFormatNamedArguments FormatArgs;
112 Если (!DefaultName.IsEmpty())
114   Вызывает FormatArgs.Add(TEXT("groom_name"), FText::FromString(DefaultName))
116 Иначе
116   Если (GroomAsset)
118     Вызывает FormatArgs.Add(TEXT("groom_name"), FText::FromString(GetGroomNameForHairCards(GroomAsset)))
120 Вызывает FormatArgs.Add(TEXT("lod"), LODIndex)
122 Возвращает FText::Format(FText::FromString(ConfigSettings->HairCardAssetNameFormat), FormatArgs).ToString()
```

<a id="sym-250660"></a>

## HairCardSettings_Helpers::GetDefaultDestinationPathForHairCards

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 130 · function

```
FString HairCardSettings_Helpers::GetDefaultDestinationPathForHairCards(TObjectPtr<const UGroomAsset> GroomAsset,int LODIndex,const FString & DefaultDirectory,const FString & DefaultName)
```

AST · строки 130–159

```
132 Объявляет — const UHairCardGeneratorEditorSettings* ConfigSettings = GetDefault<UHairCardGeneratorEditorSettings>();
134 Объявляет — FFormatNamedArguments FormatArgs;
135 Если (!DefaultDirectory.IsEmpty())
137   Вызывает FormatArgs.Add(TEXT("groom_dir"), FText::FromString(DefaultDirectory))
139 Иначе
141   Вызывает FormatArgs.Add(TEXT("groom_dir"), FText::FromString(GetGroomDirectoryForHairCards(GroomAsset)))
144 Если (!DefaultName.IsEmpty())
146   Вызывает FormatArgs.Add(TEXT("groom_name"), FText::FromString(DefaultName))
148 Иначе
148   Если (GroomAsset)
150     Вызывает FormatArgs.Add(TEXT("groom_name"), FText::FromString(GetGroomNameForHairCards(GroomAsset)))
152 Вызывает FormatArgs.Add(TEXT("lod"), LODIndex)
154 Объявляет — FString DirPath = FText::Format(FText::FromString(ConfigSettings->HairCardAssetPathFormat), FormatArgs).ToString();
155 Вызывает FPaths::NormalizeDirectoryName(DirPath)
156 Вызывает FPaths::RemoveDuplicateSlashes(DirPath)
158 Возвращает DirPath
```

<a id="sym-250661"></a>

## HairCardSettings_Helpers::GetGroomDirectoryForHairCards

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 161 · function

```
FString HairCardSettings_Helpers::GetGroomDirectoryForHairCards(TObjectPtr<const UGroomAsset> GroomAsset)
```

AST · строки 161–172

```
163 Если (GroomAsset)
165   Объявляет — FString PackageRoot, PackagePath, PackageName;
166   Вызывает FPackageName::SplitLongPackageName(FPackageName::ObjectPathToPackageName(GroomAsset->GetPathName()), PackageRoot, PackagePath, PackageName)
169   Возвращает PackageRoot + PackagePath
171 Возвращает FPaths::ProjectContentDir()
```

<a id="sym-250662"></a>

## HairCardSettings_Helpers::GetGroomNameForHairCards

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 174 · function

```
FString HairCardSettings_Helpers::GetGroomNameForHairCards(TObjectPtr<const UGroomAsset> GroomAsset)
```

AST · строки 174–177

```
176 Возвращает GroomAsset ? GroomAsset->GetName() : FString()
```

<a id="sym-250663"></a>

## HairCardSettings_Helpers::ResetSettingsFromTemplate

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 179 · function

```
void HairCardSettings_Helpers::ResetSettingsFromTemplate(TObjectPtr<UObject> SettingsObject,TObjectPtr<const UObject> TemplateObject)
```

AST · строки 179–197

```
181 Если ( !TemplateObject->IsA(SettingsObject->GetClass()) )
183   Вызывает UE_LOGF(LogHairCardGenerator, Warning, "Invalid template object for copying settings (%ls)", *SettingsObject->GetName())
184   Завершает вызов без значения
187 Цикл — for (TFieldIterator<FProperty> PropertyIt(SettingsObject->GetClass(), EFieldIterationFlags::IncludeDeprecated); PropertyIt; ++PropertyIt)
189   Если ( !HairCardSettings_Helpers::IsWriteableSettingsProperty(*PropertyIt) )
190     Переходит к следующей итерации — continue;
192   Объявляет — const void* SrcAddress = PropertyIt->ContainerPtrToValuePtr<void>(TemplateObject);
193   Объявляет — void* DstAddress = PropertyIt->ContainerPtrToValuePtr<void>(SettingsObject);
195   Вызывает PropertyIt->CopyCompleteValue(DstAddress, SrcAddress)
```

<a id="sym-250664"></a>

## HairCardSettings_Helpers::PipelineSettingsDiff

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 199 · function

```
uint8 HairCardSettings_Helpers::PipelineSettingsDiff(TObjectPtr<const UObject> SettingsObject,TObjectPtr<UObject> DiffObject)
```

AST · строки 199–244

```
201 Если ( !DiffObject->IsA(SettingsObject->GetClass()) )
203   Вызывает UE_LOGF(LogHairCardGenerator, Warning, "Comparing settings objects of incompatible types (%ls,%ls)", *SettingsObject->GetClass()->GetName(), *DiffObject->GetClass()->GetName())
204   Возвращает (uint8)(EHairCardGenerationSettingsCategories::All)
207 Объявляет — uint8 PipelineDiff = (uint8)EHairCardGenerationSettingsCategories::None;
209 Объявляет — const UEnum* HairCardSettingsCategoriesEnum = StaticEnum<EHairCardGenerationSettingsCategories>();
210 Цикл — for (TFieldIterator<FProperty> PropertyIt(SettingsObject->GetClass(), EFieldIterationFlags::IncludeDeprecated); PropertyIt; ++PropertyIt)
212   Если ( !HairCardSettings_Helpers::IsWriteableSettingsProperty(*PropertyIt) )
213     Переходит к следующей итерации — continue;
215   Если ( !PropertyIt->HasMetaData(TEXT("Category")) )
217     Вызывает UE_LOGF(LogHairCardGenerator, Warning, "Hair Card Settings field: %ls has no category metadata (required for change detection)!", *PropertyIt->GetName())
218     Переходит к следующей итерации — continue;
221   Объявляет — FString BaseCategoryName = PropertyIt->GetMetaData(TEXT("Category"));
224   Вызывает BaseCategoryName.RemoveSpacesInline()
225   Объявляет — int32 SubCatIdx = BaseCategoryName.Find(TEXT("|"));
226   Если ( SubCatIdx != INDEX_NONE )
227     Вызывает BaseCategoryName.LeftInline(SubCatIdx)
229   Объявляет — int64 CategoryPipelineDiff = HairCardSettingsCategoriesEnum->GetValueByNameString(BaseCategoryName);
230   Если ( CategoryPipelineDiff == INDEX_NONE )
232     Вызывает UE_LOGF(LogHairCardGenerator, Warning, "Hair Card Settings field: %ls has unexpected category \"%ls\" (cannot detect pipeline change effects)!", *PropertyIt->GetName(), *BaseCategoryName)
233     Переходит к следующей итерации — continue;
236   Объявляет — const void* SettingsValueAddr = PropertyIt->ContainerPtrToValuePtr<void>(SettingsObject);
237   Объявляет — const void* DiffValueAddr = PropertyIt->ContainerPtrToValuePtr<void>(DiffObject);
239   Если ( !PropertyIt->Identical(SettingsValueAddr, DiffValueAddr) )
240     Обновляет PipelineDiff операцией |= с CategoryPipelineDiff
243 Возвращает PipelineDiff
```

<a id="sym-250665"></a>

## HairCardSettings_Helpers::IsWriteableSettingsProperty

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 246 · function

```
bool HairCardSettings_Helpers::IsWriteableSettingsProperty(FProperty * Property)
```

AST · строки 246–257

```
250 Если ( Property->HasAnyPropertyFlags(CPF_NativeAccessSpecifierPrivate | CPF_NativeAccessSpecifierProtected | CPF_Transient) )
252   Возвращает false
256 Возвращает Property->HasAllPropertyFlags(CPF_BlueprintVisible)
```

<a id="sym-250666"></a>

## HairCardSettings_Helpers::GetStrandCardGroupInfo

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 259 · function

```
void HairCardSettings_Helpers::GetStrandCardGroupInfo(TObjectPtr<const UGroomAsset> GroomAsset,TArray<FName> & OutGrpIds,TArray<int32> & OutGrpCount)
```

AST · строки 259–291

```
261 Объявляет — TMap<FName,int32> IdNames;
263 Объявляет — FHairDescription HairDesc = GroomAsset->GetHairDescription();
264 Объявляет — FStrandAttributesRange TraverseStrands(HairDesc, FHairStrandAttribsConstIterator::IgnoreNone);
265 Если ( TraverseStrands.First().HasCardGroupName() )
267   Перебор — for ( const FHairStrandAttribsRefProxy& StrandAttribs : TraverseStrands )
269     Объявляет — int32* NumStrands = IdNames.Find(StrandAttribs.GetCardGroupName());
270     Если (!NumStrands)
272       Вызывает IdNames.Add(StrandAttribs.GetCardGroupName(), 1)
274     Иначе
276       Обновляет (*NumStrands) операцией += с 1
283 Если ( IdNames.Contains(NAME_None) )
285   Вызывает IdNames.Remove(NAME_None)
286   Вызывает UE_LOGF(LogHairCardGenerator, Warning, "Groom has groom_group_cards_id attribute, but some strands are empty (will be ignored)")
289 Вызывает IdNames.GenerateKeyArray(OutGrpIds)
290 Вызывает IdNames.GenerateValueArray(OutGrpCount)
```

<a id="sym-250667"></a>

## HairCardSettings_Converter::ResetSettingsFromJson

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 298 · prototype

```
bool HairCardSettings_Converter::ResetSettingsFromJson(UObject * SettingsObject,const TSharedPtr<FJsonObject> & JsonObject)
```

[Разбор связанной реализации](symbols-0251.md#sym-250669)

<a id="sym-250668"></a>

## HairCardSettings_Converter::WriteSettingsToJson

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 299 · prototype

```
bool HairCardSettings_Converter::WriteSettingsToJson(UObject * SettingsObject,TSharedRef<FJsonObject> JsonRoot)
```

[Разбор связанной реализации](symbols-0251.md#sym-250670)

<a id="sym-250669"></a>

## HairCardSettings_Converter::ResetSettingsFromJson

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 302 · function

```
bool HairCardSettings_Converter::ResetSettingsFromJson(UObject * SettingsObject,const TSharedPtr<FJsonObject> & JsonObject)
```

AST · строки 302–321

```
304 Цикл — for (TFieldIterator<FProperty> PropertyIt(SettingsObject->GetClass(), EFieldIterationFlags::IncludeDeprecated); PropertyIt; ++PropertyIt)
306   Если ( !HairCardSettings_Helpers::IsWriteableSettingsProperty(*PropertyIt) )
307     Переходит к следующей итерации — continue;
309   Объявляет — TSharedPtr<FJsonValue> PropValue = JsonObject->TryGetField(PropertyIt->GetName());
310   Если ( !PropValue )
312     Вызывает UE_LOGF(LogHairCardGenerator, Warning, "Json Field Not Found: %ls", *PropertyIt->GetName())
313     Переходит к следующей итерации — continue;
316   Объявляет — void* SettingsPropPtr = PropertyIt->ContainerPtrToValuePtr<void>(SettingsObject);
317   Вызывает FJsonObjectConverter::JsonValueToUProperty(PropValue, *PropertyIt, SettingsPropPtr)
320 Возвращает true
```

<a id="sym-250670"></a>

## HairCardSettings_Converter::WriteSettingsToJson

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 323 · function

```
bool HairCardSettings_Converter::WriteSettingsToJson(UObject * SettingsObject,TSharedRef<FJsonObject> JsonRoot)
```

AST · строки 323–337

```
326 Цикл — for (TFieldIterator<FProperty> PropertyIt(SettingsObject->GetClass(), EFieldIterationFlags::IncludeDeprecated); PropertyIt; ++PropertyIt)
328   Если ( !HairCardSettings_Helpers::IsWriteableSettingsProperty(*PropertyIt) )
329     Переходит к следующей итерации — continue;
331   Объявляет — void* SettingsPropPtr = PropertyIt->ContainerPtrToValuePtr<void>(SettingsObject);
332   Объявляет — TSharedPtr<FJsonValue> JsonValue = FJsonObjectConverter::UPropertyToJsonValue(*PropertyIt, SettingsPropPtr);
333   Вызывает JsonRoot->SetField(PropertyIt->GetName(), JsonValue)
336 Возвращает true
```

<a id="sym-250671"></a>

## UHairCardGeneratorPluginSettings::SetSource

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 344 · function

```
void UHairCardGeneratorPluginSettings::SetSource(TObjectPtr<UGroomAsset> InSourceObject,int32 GenLODIndex,int32 PhysGroupIndex)
```

AST · строки 344–349

```
346 Записывает в GroomAsset значение InSourceObject
347 Записывает в LODIndex значение GenLODIndex
348 Записывает в GenerateForGroomGroup значение PhysGroupIndex
```

<a id="sym-250672"></a>

## UHairCardGeneratorPluginSettings::ResetFromSourceDescription

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 351 · function

```
void UHairCardGeneratorPluginSettings::ResetFromSourceDescription(const FHairGroupsCardsSourceDescription & SourceDesc,const FString & DefaultDirectory,const FString & DefaultName)
```

AST · строки 351–397

```
353 Объявляет — TObjectPtr<const UHairCardGeneratorPluginSettings> LastSettings = Cast<UHairCardGeneratorPluginSettings>(SourceDesc.GenerationSettings);
355 Записывает в LODIndex значение SourceDesc.LODIndex
356 Записывает в GenerateForGroomGroup значение SourceDesc.GroupIndex
357 Записывает в OldGeneratedMesh значение SourceDesc.ImportedMesh
359 Если ( LastSettings == nullptr )
361   Записывает в LastSettings значение UHairCardGeneratorPluginSettings::StaticClass()->GetDefaultObject<UHairCardGeneratorPluginSettings>()
364 Вызывает HairCardSettings_Helpers::ResetSettingsFromTemplate(this, LastSettings)
365 Если (OldGeneratedMesh && LODIndex == LastSettings->LODIndex)
367   Записывает в BaseFilename значение OldGeneratedMesh->GetName()
368   Записывает в DestinationPath.Path значение FPackageName::GetLongPackagePath(OldGeneratedMesh->GetOuter()->GetPathName())
370 Иначе
372   Записывает в BaseFilename значение HairCardSettings_Helpers::GetDefaultBaseNameForHairCards(GroomAsset, LODIndex, DefaultName)
373   Записывает в DestinationPath.Path значение HairCardSettings_Helpers::GetDefaultDestinationPathForHairCards(GroomAsset, LODIndex, DefaultDirectory, DefaultName)
376 Объявляет — TArray<int32> CardGroupCount;
377 Вызывает HairCardSettings_Helpers::GetStrandCardGroupInfo(GroomAsset, CardGroupIds, CardGroupCount)
379 Объявляет — int GroupSettingsCount = FMath::Max(1, LastSettings->FilterGroupGenerationSettings.Num());
380 Цикл — for ( int i=0; i < GroupSettingsCount; ++i )
382   Объявляет — TObjectPtr<UHairCardGeneratorGroupSettings> oldOpts;
383   Если ( LastSettings->FilterGroupGenerationSettings.Num() > i )
385     Записывает в oldOpts значение LastSettings->FilterGroupGenerationSettings[i]
387   Иначе
389     Записывает в oldOpts значение UHairCardGeneratorGroupSettings::StaticClass()->GetDefaultObject<UHairCardGeneratorGroupSettings>()
392   Вызывает ResetFilterGroupSettings(i, oldOpts)
394 Вызывает ResetNumFilterGroups(GroupSettingsCount)
396 Вызывает PostResetUpdates()
```

<a id="sym-250673"></a>

## UHairCardGeneratorPluginSettings::ResetFromSettingsJson

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 399 · function

```
bool UHairCardGeneratorPluginSettings::ResetFromSettingsJson(const FString & DefaultDirectory,const FString & DefaultName)
```

AST · строки 399–418

```
402 Если ( BaseFilename.IsEmpty() )
404   Записывает в BaseFilename значение HairCardSettings_Helpers::GetDefaultBaseNameForHairCards(GroomAsset, LODIndex, DefaultName)
405   Записывает в DestinationPath.Path значение HairCardSettings_Helpers::GetDefaultDestinationPathForHairCards(GroomAsset, LODIndex, DefaultDirectory, DefaultName)
406   Вызывает UpdateOutputPaths()
407   Вызывает UpdateParentInfo()
410 Объявляет — const FString SettingsFile = GetSettingsFilename();
411 Если ( !FPaths::FileExists(SettingsFile) )
412   Возвращает false
414 Вызывает ResetFromJson()
415 Вызывает PostResetUpdates()
417 Возвращает true
```

<a id="sym-250674"></a>

## UHairCardGeneratorPluginSettings::ResetToDefault

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 421 · function

```
void UHairCardGeneratorPluginSettings::ResetToDefault(const FString & DefaultDirectory,const FString & DefaultName)
```

AST · строки 421–436

```
423 Объявляет — TObjectPtr<UHairCardGeneratorPluginSettings> DefaultSettings = UHairCardGeneratorPluginSettings::StaticClass()->GetDefaultObject<UHairCardGeneratorPluginSettings>();
424 Вызывает HairCardSettings_Helpers::ResetSettingsFromTemplate(this, DefaultSettings)
426 Записывает в BaseFilename значение HairCardSettings_Helpers::GetDefaultBaseNameForHairCards(GroomAsset, LODIndex, DefaultName)
427 Записывает в DestinationPath.Path значение HairCardSettings_Helpers::GetDefaultDestinationPathForHairCards(GroomAsset, LODIndex, DefaultDirectory, DefaultName)
429 Объявляет — TArray<int32> CardGroupCount;
430 Вызывает HairCardSettings_Helpers::GetStrandCardGroupInfo(GroomAsset, CardGroupIds, CardGroupCount)
432 Вызывает ResetFilterGroupSettings(0, UHairCardGeneratorGroupSettings::StaticClass()->GetDefaultObject<UHairCardGeneratorGroupSettings>())
433 Вызывает ResetNumFilterGroups(1)
435 Вызывает PostResetUpdates()
```

<a id="sym-250675"></a>

## UHairCardGeneratorPluginSettings::ResetFilterGroupSettingsToDefault

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 438 · function

```
void UHairCardGeneratorPluginSettings::ResetFilterGroupSettingsToDefault(int FilterGroupIndex)
```

AST · строки 438–442

```
440 Объявляет — TObjectPtr<UHairCardGeneratorGroupSettings> DefGrpSettings = UHairCardGeneratorGroupSettings::StaticClass()->GetDefaultObject<UHairCardGeneratorGroupSettings>();
441 Вызывает ResetFilterGroupSettings(FilterGroupIndex, DefGrpSettings)
```

<a id="sym-250676"></a>

## UHairCardGeneratorPluginSettings::AddNewSettingsFilterGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 444 · function

```
void UHairCardGeneratorPluginSettings::AddNewSettingsFilterGroup()
```

AST · строки 444–452

```
447 Если ( FilterGroupGenerationSettings.Num() >= CardGroupIds.Num() )
448   Завершает вызов без значения
451 Вызывает ResetFilterGroupSettings(FilterGroupGenerationSettings.Num(), UHairCardGeneratorGroupSettings::StaticClass()->GetDefaultObject<UHairCardGeneratorGroupSettings>())
```

<a id="sym-250677"></a>

## UHairCardGeneratorPluginSettings::RemoveSettingsFilterGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 454 · function

```
void UHairCardGeneratorPluginSettings::RemoveSettingsFilterGroup(TObjectPtr<UHairCardGeneratorGroupSettings> SettingsGroup)
```

AST · строки 454–463

```
457 Если ( FilterGroupGenerationSettings.Num() <= 1 )
458   Завершает вызов без значения
460 Объявляет — int RemoveIndex = FilterGroupGenerationSettings.Find(SettingsGroup);
461 Если ( RemoveIndex != INDEX_NONE )
462   Вызывает FilterGroupGenerationSettings.RemoveAt(RemoveIndex)
```

<a id="sym-250678"></a>

## UHairCardGeneratorPluginSettings::WriteGenerationSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 465 · function

```
void UHairCardGeneratorPluginSettings::WriteGenerationSettings()
```

AST · строки 465–473

```
467 Объявляет — const FString SettingsPath = GetMetadataPath();
469 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
470 Вызывает PlatformFile.CreateDirectoryTree(*SettingsPath)
472 Вызывает WriteToJson()
```

<a id="sym-250679"></a>

## UHairCardGeneratorPluginSettings::CheckGenerationFlags

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 475 · function

```
bool UHairCardGeneratorPluginSettings::CheckGenerationFlags(uint8 NeedsGenFlags,const EHairCardGenerationPipeline PipelineStage)
```

AST · строки 475–478

```
477 Возвращает ((NeedsGenFlags & (uint8)PipelineStage) != 0)
```

<a id="sym-250680"></a>

## UHairCardGeneratorPluginSettings::GetAllPipelineGeneratedDifferences

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 480 · function

```
uint8 UHairCardGeneratorPluginSettings::GetAllPipelineGeneratedDifferences() const
```

AST · строки 480–490

```
482 Объявляет — uint8 PipelineFlags = GetPipelineGeneratedDifferences();
483 Если (PipelineFlags == (uint8)EHairCardGenerationSettingsCategories::All)
484   Возвращает PipelineFlags
486 Цикл — for ( int i=0; i < FilterGroupGenerationSettings.Num(); ++i )
487   Обновляет PipelineFlags операцией |= с FilterGroupGenerationSettings[i]->GetPipelineFilterGroupDifferences()
489 Возвращает PipelineFlags
```

<a id="sym-250681"></a>

## UHairCardGeneratorPluginSettings::GetPipelineGeneratedDifferences

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 492 · function

```
uint8 UHairCardGeneratorPluginSettings::GetPipelineGeneratedDifferences() const
```

AST · строки 492–524

```
494 Если ( bForceRegen )
496   Возвращает (uint8)EHairCardGenerationPipeline::All
499 Объявляет — const FString SettingsBinFile = GetGeneratedSettingsFilename();
500 Если ( !FPaths::FileExists(SettingsBinFile) )
502   Возвращает (uint8)EHairCardGenerationPipeline::All
505 Объявляет — TArray<uint8> SettingsBytes;
506 Если ( !FFileHelper::LoadFileToArray(SettingsBytes, *SettingsBinFile, 0) )
508   Возвращает (uint8)EHairCardGenerationPipeline::All
511 Объявляет — FMemoryReader MemReader(SettingsBytes, true);
513 Объявляет — TObjectPtr<UHairCardGeneratorPluginSettings> DiffObject = NewObject<UHairCardGeneratorPluginSettings>();
514 Вызывает DiffObject->SerializeEditableSettings(MemReader)
515 Записывает в DiffObject->BaseFilename значение BaseFilename
518 Если (DiffObject->Version != Version)
520   Возвращает (uint8)EHairCardGenerationSettingsCategories::All
523 Возвращает HairCardSettings_Helpers::PipelineSettingsDiff(this, DiffObject)
```

<a id="sym-250682"></a>

## UHairCardGeneratorPluginSettings::ClearPipelineGenerated

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 526 · function

```
void UHairCardGeneratorPluginSettings::ClearPipelineGenerated() const
```

AST · строки 526–532

```
528 Объявляет — const FString SettingsBinFile = GetGeneratedSettingsFilename();
530 Объявляет — IPlatformFile& FileManager = FPlatformFileManager::Get().GetPlatformFile();
531 Вызывает FileManager.DeleteFile(*SettingsBinFile)
```

<a id="sym-250683"></a>

## UHairCardGeneratorPluginSettings::WritePipelineGenerated

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 534 · function

```
void UHairCardGeneratorPluginSettings::WritePipelineGenerated()
```

AST · строки 534–549

```
536 Объявляет — const FString GeneratedPath = GetGeneratedSettingsPath();
537 Объявляет — IPlatformFile& FileManager = FPlatformFileManager::Get().GetPlatformFile();
538 Если ( !FileManager.DirectoryExists(*GeneratedPath) )
539   Вызывает FileManager.CreateDirectoryTree(*GeneratedPath)
541 Объявляет — TArray<uint8> SettingsBytes;
542 Вызывает SettingsBytes.Reserve(64)
543 Объявляет — FMemoryWriter MemWriter(SettingsBytes, true);
545 Вызывает SerializeEditableSettings(MemWriter)
547 Объявляет — const FString SettingsBinFile = GetGeneratedSettingsFilename();
548 Вызывает FFileHelper::SaveArrayToFile(SettingsBytes, *SettingsBinFile)
```

<a id="sym-250684"></a>

## UHairCardGeneratorPluginSettings::GetPipelineFilterGroupDifferences

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 551 · function

```
uint8 UHairCardGeneratorPluginSettings::GetPipelineFilterGroupDifferences(int FilterGroupIndex) const
```

AST · строки 551–557

```
553 Если ( FilterGroupIndex > FilterGroupGenerationSettings.Num() )
554   Возвращает (uint8)EHairCardGenerationPipeline::All
556 Возвращает FilterGroupGenerationSettings[FilterGroupIndex]->GetPipelineFilterGroupDifferences()
```

<a id="sym-250685"></a>

## UHairCardGeneratorPluginSettings::ClearPipelineGeneratedFilterGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 559 · function

```
void UHairCardGeneratorPluginSettings::ClearPipelineGeneratedFilterGroup(int FilterGroupIndex) const
```

AST · строки 559–565

```
561 Если ( FilterGroupIndex > FilterGroupGenerationSettings.Num() )
562   Завершает вызов без значения
564 Вызывает FilterGroupGenerationSettings[FilterGroupIndex]->ClearPipelineGeneratedFilterGroup()
```

<a id="sym-250686"></a>

## UHairCardGeneratorPluginSettings::WritePipelineGeneratedFilterGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 567 · function

```
void UHairCardGeneratorPluginSettings::WritePipelineGeneratedFilterGroup(int FilterGroupIndex)
```

AST · строки 567–573

```
569 Если ( FilterGroupIndex > FilterGroupGenerationSettings.Num() )
570   Завершает вызов без значения
572 Вызывает FilterGroupGenerationSettings[FilterGroupIndex]->WritePipelineGeneratedFilterGroup()
```

<a id="sym-250687"></a>

## UHairCardGeneratorPluginSettings::PostResetUpdates

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 575 · function

```
void UHairCardGeneratorPluginSettings::PostResetUpdates()
```

AST · строки 575–583

```
577 Вызывает UpdateOutputPaths()
578 Вызывает UpdateParentInfo()
579 Вызывает UpdateHairWidths()
580 Вызывает UpdateChannelLayout()
582 Вызывает EnforceValidLODSettings()
```

<a id="sym-250688"></a>

## UHairCardGeneratorPluginSettings::UpdateOutputPaths

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 585 · function

```
void UHairCardGeneratorPluginSettings::UpdateOutputPaths()
```

AST · строки 585–591

```
587 Записывает в IntermediatePath значение GetIntermediatePath()
588 Записывает в OutputPath значение GetIntermediatePath() / TEXT("Output") / BaseFilename
589 Цикл — for ( int index = 0; index < FilterGroupGenerationSettings.Num(); ++index )
590   Вызывает FilterGroupGenerationSettings[index]->UpdateGenerateFilename(BaseFilename, index)
```

<a id="sym-250689"></a>

## UHairCardGeneratorPluginSettings::UpdateChannelLayout

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 593 · function

```
void UHairCardGeneratorPluginSettings::UpdateChannelLayout()
```

AST · строки 593–623

```
595 Записывает в ChannelLayout значение EHairTextureLayout::Layout0
597 Объявляет — bool bFoundDesc = false;
598 Объявляет — bool bAllMatched = true;
599 Объявляет — EHairTextureLayout CheckLayout = EHairTextureLayout::Layout0;
600 Перебор — for (const FHairGroupsCardsSourceDescription& Desc : GroomAsset->GetHairGroupsCards())
602   Если (Desc.LODIndex != LODIndex)
604     Переходит к следующей итерации — continue;
607   Если (!bFoundDesc)
609     Записывает в bFoundDesc значение true
610     Записывает в CheckLayout значение Desc.Textures.Layout
613   Если (Desc.GroupIndex == GenerateForGroomGroup)
615     Записывает в ChannelLayout значение Desc.Textures.Layout
618   Записывает в bAllMatched значение bAllMatched & (CheckLayout == Desc.Textures.Layout)
619   Записывает в CheckLayout значение Desc.Textures.Layout
622 Записывает в bValidChannelLayouts значение bFoundDesc & bAllMatched
```

<a id="sym-250690"></a>

## UHairCardGeneratorPluginSettings::UpdateParentInfo

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 625 · function

```
void UHairCardGeneratorPluginSettings::UpdateParentInfo()
```

AST · строки 625–641

```
627 Записывает в BaseParentName значение TEXT("")
629 Если ( LODIndex >= 1 )
632   Объявляет — FString CurLOD = FString::Printf(TEXT("_LOD%d"), LODIndex);
633   Объявляет — FString PrevLOD = FString::Printf(TEXT("_LOD%d"), LODIndex-1);
634   Записывает в BaseParentName значение BaseFilename.Replace(*CurLOD,*PrevLOD, ESearchCase::CaseSensitive)
637 Вызывает FindDerivedTextureSettings()
639 Цикл — for ( int index = 0; index < FilterGroupGenerationSettings.Num(); ++index )
640   Вызывает FilterGroupGenerationSettings[index]->UpdateParentName(BaseParentName, index)
```

<a id="sym-250691"></a>

## UHairCardGeneratorPluginSettings::UpdateHairWidths

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 643 · function

```
void UHairCardGeneratorPluginSettings::UpdateHairWidths()
```

AST · строки 643–666

```
645 Объявляет — int const NumPhysGroups = GroomAsset->GetHairDescriptionGroups().HairGroups.Num();
647 Вызывает HairWidths.Init(-1.0, NumPhysGroups)
648 Вызывает RootScales.Init(1.0, NumPhysGroups)
649 Вызывает TipScales.Init(1.0, NumPhysGroups)
650 Если ( bUseGroomAssetStrandWidth )
652   Цикл — for ( int PhysGroupIdx = 0; PhysGroupIdx<NumPhysGroups; PhysGroupIdx++ )
654     Объявляет — const FHairGeometrySettings& GeometrySettings = GroomAsset->GetHairGroupsRendering()[PhysGroupIdx].GeometrySettings;
656     Записывает в bOverrideHairWidth значение GeometrySettings.HairWidth_Override
658     Если ( bOverrideHairWidth )
660       Записывает в HairWidths[PhysGroupIdx] значение GeometrySettings.HairWidth
662     Записывает в RootScales[PhysGroupIdx] значение GeometrySettings.HairRootScale
663     Записывает в TipScales[PhysGroupIdx] значение GeometrySettings.HairTipScale
```

<a id="sym-250692"></a>

## UHairCardGeneratorPluginSettings::EnforceValidLODSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 668 · function

```
void UHairCardGeneratorPluginSettings::EnforceValidLODSettings()
```

AST · строки 668–674

```
672 Обновляет bReduceCardsFromPreviousLOD операцией &= с CanReduceFromLOD()
673 Обновляет bUseReservedSpaceFromPreviousLOD операцией &= с CanReduceFromLOD()
```

<a id="sym-250693"></a>

## UHairCardGeneratorPluginSettings::FindDerivedTextureSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 677 · function

```
bool UHairCardGeneratorPluginSettings::FindDerivedTextureSettings()
```

AST · строки 677–695

```
679 Записывает в DerivedTextureSettingsName значение TEXT("")
680 Объявляет — bool bUsePreviousTexture = bReduceCardsFromPreviousLOD || bUseReservedSpaceFromPreviousLOD;
681 Если ( !bUsePreviousTexture )
683   Записывает в DerivedTextureSettingsName значение BaseFilename
684   Возвращает true
687 Объявляет — TSharedPtr<FJsonObject> ParentTextureSettings = GetParentTextureSettings();
688 Если ( !ParentTextureSettings.IsValid() )
690   Возвращает false
693 Записывает в DerivedTextureSettingsName значение FJsonHelper::GetStringFieldDefault(ParentTextureSettings, TEXT("BaseFilename"))
694 Возвращает true
```

<a id="sym-250694"></a>

## UHairCardGeneratorPluginSettings::GetParentTextureSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 697 · function

```
TSharedPtr<FJsonObject> UHairCardGeneratorPluginSettings::GetParentTextureSettings() const
```

AST · строки 697–707

```
699 Возвращает TraverseSettingsParents(BaseParentName, [](const TSharedPtr<FJsonObject>& SettingsRoot) { bool bDerivedGeometry = FJsonHelper::GetBoolFieldDefault(SettingsRoot, TEXT("bReduceCardsFromPreviousLOD")); bool bDerivedTexture = FJsonHelper::GetBoolFieldDefault(SettingsRoot, TEXT("bUseReservedSpaceFromPreviousLOD")); return !bDerivedGeometry && !bDerivedTexture; } )
```

<a id="sym-250695"></a>

## UHairCardGeneratorPluginSettings::GetParentTextureSettings::__anonb49a3c220102

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 701 · function

```
UHairCardGeneratorPluginSettings::GetParentTextureSettings::__anonb49a3c220102(const TSharedPtr<FJsonObject>& SettingsRoot)
```

Лямбда AST · строки 701–705

```
700 Захват лямбды — []
702 Объявляет — bool bDerivedGeometry = FJsonHelper::GetBoolFieldDefault(SettingsRoot, TEXT("bReduceCardsFromPreviousLOD"));
703 Объявляет — bool bDerivedTexture = FJsonHelper::GetBoolFieldDefault(SettingsRoot, TEXT("bUseReservedSpaceFromPreviousLOD"));
704 Возвращает !bDerivedGeometry && !bDerivedTexture
```

<a id="sym-250696"></a>

## UHairCardGeneratorPluginSettings::TraverseSettingsParents

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 709 · function

```
TSharedPtr<FJsonObject> UHairCardGeneratorPluginSettings::TraverseSettingsParents(const FString & SettingsName,TFunction<bool (const TSharedPtr<FJsonObject> &)> StopCond)
```

AST · строки 709–742

```
711 Объявляет — TSet<FString> CycleBreak;
712 Объявляет — FString PrevLOD = SettingsName;
715 Объявляет — const int MaxLOD = 15;
716 Цикл — for (int i=0; i < MaxLOD && !PrevLOD.IsEmpty(); ++i)
718   Объявляет — const FString SettingsFilename = GetSettingsFileFromBase(PrevLOD);
719   Объявляет — TSharedPtr<FJsonObject> SettingsRoot = FJsonHelper::ReadJsonSettings(SettingsFilename);
720   Если ( !SettingsRoot.IsValid() )
722     Возвращает nullptr
726   Если ( StopCond(SettingsRoot) )
728     Возвращает SettingsRoot
732   Если ( CycleBreak.Contains(PrevLOD) )
734     Возвращает nullptr
737   Вызывает CycleBreak.Add(PrevLOD)
738   Записывает в PrevLOD значение FJsonHelper::GetStringFieldDefault(SettingsRoot, TEXT("PreviousLOD"))
741 Возвращает nullptr
```

<a id="sym-250697"></a>

## UHairCardGeneratorPluginSettings::GetIntermediatePath

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 745 · function

```
FString UHairCardGeneratorPluginSettings::GetIntermediatePath()
```

AST · строки 745–748

```
747 Возвращает FPaths::ProjectIntermediateDir() / TEXT("GroomHairCardGen")
```

<a id="sym-250698"></a>

## UHairCardGeneratorPluginSettings::GetMetadataPath

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 750 · function

```
FString UHairCardGeneratorPluginSettings::GetMetadataPath()
```

AST · строки 750–753

```
752 Возвращает GetIntermediatePath() / TEXT("Metadata")
```

<a id="sym-250699"></a>

## UHairCardGeneratorPluginSettings::GetGeneratedSettingsPath

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 755 · function

```
FString UHairCardGeneratorPluginSettings::GetGeneratedSettingsPath()
```

AST · строки 755–758

```
757 Возвращает GetMetadataPath() / TEXT("_generated")
```

<a id="sym-250700"></a>

## UHairCardGeneratorPluginSettings::GetTextureImportBaseName

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 761 · function

```
FString UHairCardGeneratorPluginSettings::GetTextureImportBaseName() const
```

AST · строки 761–764

```
763 Возвращает DerivedTextureSettingsName
```

<a id="sym-250701"></a>

## UHairCardGeneratorPluginSettings::GetTextureImportPath

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 766 · function

```
FString UHairCardGeneratorPluginSettings::GetTextureImportPath() const
```

AST · строки 766–769

```
768 Возвращает GetIntermediatePath() / TEXT("Output") / DerivedTextureSettingsName
```

<a id="sym-250702"></a>

## UHairCardGeneratorPluginSettings::GetTextureContentPath

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 771 · function

```
FString UHairCardGeneratorPluginSettings::GetTextureContentPath() const
```

AST · строки 771–776

```
773 Объявляет — const FString SettingsFile = GetSettingsFileFromBase(DerivedTextureSettingsName);
774 Объявляет — TSharedPtr<FJsonObject> SettingsObj = FJsonHelper::ReadJsonSettings(SettingsFile);
775 Возвращает FJsonHelper::GetStringFieldDefault(SettingsObj, TEXT("DestinationPath"))
```

<a id="sym-250703"></a>

## UHairCardGeneratorPluginSettings::GetFullParent

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 779 · function

```
TSharedPtr<FJsonObject> UHairCardGeneratorPluginSettings::GetFullParent() const
```

AST · строки 779–790

```
781 Объявляет — TSharedPtr<FJsonObject> DerivedFullSettings = TraverseSettingsParents(BaseParentName, [](const TSharedPtr<FJsonObject>& SettingsRoot) { bool bDerivedGeometry = FJsonHelper::GetBoolFieldDefault(SettingsRoot, TEXT("bReduceCardsFromPreviousLOD")); return !bDerivedGeometry; } );
789 Возвращает DerivedFullSettings
```

<a id="sym-250704"></a>

## UHairCardGeneratorPluginSettings::GetFullParent::__anonb49a3c220202

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 783 · function

```
UHairCardGeneratorPluginSettings::GetFullParent::__anonb49a3c220202(const TSharedPtr<FJsonObject>& SettingsRoot)
```

Лямбда AST · строки 783–786

```
782 Захват лямбды — []
784 Объявляет — bool bDerivedGeometry = FJsonHelper::GetBoolFieldDefault(SettingsRoot, TEXT("bReduceCardsFromPreviousLOD"));
785 Возвращает !bDerivedGeometry
```

<a id="sym-250705"></a>

## UHairCardGeneratorPluginSettings::HasDerivedTextureSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 792 · function

```
bool UHairCardGeneratorPluginSettings::HasDerivedTextureSettings() const
```

AST · строки 792–797

```
795 Объявляет — TSharedPtr<FJsonObject> ParentTextureSettings = GetParentTextureSettings();
796 Возвращает ParentTextureSettings.IsValid()
```

<a id="sym-250706"></a>

## UHairCardGeneratorPluginSettings::GetDerivedReservedTextureSize

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 799 · function

```
int UHairCardGeneratorPluginSettings::GetDerivedReservedTextureSize() const
```

AST · строки 799–808

```
801 Объявляет — TSharedPtr<FJsonObject> ParentTextureSettings = GetParentTextureSettings();
802 Если ( !ParentTextureSettings.IsValid() )
804   Возвращает 0
807 Возвращает FJsonHelper::GetIntFieldDefault(ParentTextureSettings, TEXT("ReserveTextureSpaceLOD"))
```

<a id="sym-250707"></a>

## UHairCardGeneratorPluginSettings::GetDerivedTextureChannelLayout

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 810 · function

```
FString UHairCardGeneratorPluginSettings::GetDerivedTextureChannelLayout() const
```

AST · строки 810–819

```
812 Объявляет — TSharedPtr<FJsonObject> ParentTextureSettings = GetParentTextureSettings();
813 Если ( !ParentTextureSettings.IsValid() )
815   Возвращает TEXT("")
818 Возвращает FJsonHelper::GetStringFieldDefault(ParentTextureSettings, TEXT("ChannelLayout"))
```

<a id="sym-250708"></a>

## UHairCardGeneratorPluginSettings::GetSettingsFileFromBase

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 822 · function

```
FString UHairCardGeneratorPluginSettings::GetSettingsFileFromBase(const FString & SettingsName)
```

AST · строки 822–825

```
824 Возвращает GetMetadataPath() / SettingsName + TEXT(".json")
```

<a id="sym-250709"></a>

## UHairCardGeneratorPluginSettings::GetSettingsFilename

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 827 · function

```
FString UHairCardGeneratorPluginSettings::GetSettingsFilename() const
```

Возвращает результат GetSettingsFileFromBase с аргументами BaseFilename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 827–830

```
829 Возвращает GetSettingsFileFromBase(BaseFilename)
```

<a id="sym-250710"></a>

## UHairCardGeneratorPluginSettings::GetGeneratedSettingsFilename

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 832 · function

```
FString UHairCardGeneratorPluginSettings::GetGeneratedSettingsFilename() const
```

AST · строки 832–835

```
834 Возвращает GetGeneratedSettingsPath() / BaseFilename + TEXT(".settings.bin")
```

<a id="sym-250711"></a>

## UHairCardGeneratorPluginSettings::GetGeneratedGroupSettingsFilename

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 837 · function

```
FString UHairCardGeneratorPluginSettings::GetGeneratedGroupSettingsFilename(int FilterGroupIndex) const
```

AST · строки 837–840

```
839 Возвращает GetGeneratedSettingsPath() / FilterGroupGenerationSettings[FilterGroupIndex]->GenerateFilename + TEXT(".settings.bin")
```

<a id="sym-250712"></a>

## UHairCardGeneratorPluginSettings::ResetFromJson

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 842 · function

```
void UHairCardGeneratorPluginSettings::ResetFromJson()
```

AST · строки 842–883

```
844 Объявляет — FString SettingsFile = GetSettingsFilename();
845 Объявляет — TSharedPtr<FJsonObject> JsonSettingsObject = FJsonHelper::ReadJsonSettings(SettingsFile);
848 Объявляет — FString TmpBase = BaseFilename;
851 Вызывает HairCardSettings_Converter::ResetSettingsFromJson(this, JsonSettingsObject)
852 Записывает в BaseFilename значение TmpBase
855 Объявляет — const FString DestinationPathField = TEXT("DestinationPath");
856 Если (JsonSettingsObject->HasTypedField<EJson::String>(DestinationPathField))
858   Записывает в DestinationPath.Path значение JsonSettingsObject->GetStringField(DestinationPathField)
861 Объявляет — const FString GroupsArrayFieldName = TEXT("Groups");
863 Если ( !JsonSettingsObject->HasTypedField<EJson::Array>(GroupsArrayFieldName) )
865   Вызывает UE_LOGF(LogHairCardGenerator, Warning, "No haircard group settings found in file: %ls", *SettingsFile)
866   Завершает вызов без значения
869 Объявляет — const TArray<TSharedPtr<FJsonValue>>& JsonGroups = JsonSettingsObject->GetArrayField(GroupsArrayFieldName);
870 Цикл — for ( int Index = 0; Index < JsonGroups.Num(); ++Index )
872   Если ( JsonGroups[Index]->Type != EJson::Object )
874     Вызывает UE_LOGF(LogHairCardGenerator, Warning, "Invalid settings at index %d: %ls", Index, *SettingsFile)
875     Переходит к следующей итерации — continue;
879   Объявляет — const TSharedPtr<FJsonObject>& GroupSettings = JsonGroups[Index]->AsObject();
880   Вызывает ResetFilterGroupSettings(Index, GroupSettings)
882 Вызывает ResetNumFilterGroups(JsonGroups.Num())
```

<a id="sym-250713"></a>

## UHairCardGeneratorPluginSettings::WriteToJson

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 886 · function

```
void UHairCardGeneratorPluginSettings::WriteToJson()
```

AST · строки 886–921

```
888 Объявляет — TSharedRef<FJsonObject> JsonSettingsRoot = MakeShared<FJsonObject>();
889 Вызывает HairCardSettings_Converter::WriteSettingsToJson(this, JsonSettingsRoot)
891 Вызывает JsonSettingsRoot->SetField(TEXT("PreviousLOD"), MakeShared<FJsonValueString>(BaseParentName))
892 Вызывает JsonSettingsRoot->SetField(TEXT("DestinationPath"), MakeShared<FJsonValueString>(DestinationPath.Path))
893 Вызывает JsonSettingsRoot->SetField(TEXT("Version"), MakeShared<FJsonValueString>(Version))
896 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonGroups;
897 Цикл — for ( int Index = 0; Index < FilterGroupGenerationSettings.Num(); ++Index )
899   Объявляет — TSharedRef<FJsonObject> JsonSettingsGroup = MakeShared<FJsonObject>();
900   Вызывает HairCardSettings_Converter::WriteSettingsToJson(FilterGroupGenerationSettings[Index], JsonSettingsGroup)
902   Вызывает JsonGroups.Add(MakeShared<FJsonValueObject>(JsonSettingsGroup))
904 Вызывает JsonSettingsRoot->SetArrayField(TEXT("Groups"), JsonGroups)
906 Объявляет — FString SettingsFile = GetSettingsFilename();
908 Объявляет — FString JsonText;
909 Объявляет — TSharedRef<TJsonWriter<TCHAR>> JsonWriter = TJsonWriterFactory<TCHAR>::Create(&JsonText);
910 Если ( !FJsonSerializer::Serialize(JsonSettingsRoot, JsonWriter, true) )
912   Вызывает UE_LOGF(LogHairCardGenerator, Warning, "Unable to write json settings string for object")
913   Завершает вызов без значения
916 Если ( !FFileHelper::SaveStringToFile(JsonText, *SettingsFile) )
918   Вызывает UE_LOGF(LogHairCardGenerator, Warning, "Unable to write json settings file: %ls", *SettingsFile)
919   Завершает вызов без значения
```

<a id="sym-250714"></a>

## UHairCardGeneratorPluginSettings::SerializeEditableSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 923 · function

```
void UHairCardGeneratorPluginSettings::SerializeEditableSettings(FArchive & Ar)
```

AST · строки 923–945

```
926 Операция — Ar << DestinationPath.Path
927 Операция — Ar << RandomSeed
929 Операция — Ar << AtlasSize
930 Операция — Ar << DepthMinimum
931 Операция — Ar << DepthMaximum
932 Операция — Ar << UVSmoothingIterations
934 Операция — Ar << Version
936 Операция — Ar << bReduceCardsFromPreviousLOD
937 Операция — Ar << bUseReservedSpaceFromPreviousLOD
938 Операция — Ar << ReserveTextureSpaceLOD
939 Операция — Ar << bUseGroomAssetStrandWidth
940 Операция — Ar << ChannelLayout
942 Операция — Ar << HairWidths
943 Операция — Ar << RootScales
944 Операция — Ar << TipScales
```

<a id="sym-250715"></a>

## UHairCardGeneratorPluginSettings::ResetNumFilterGroups

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 947 · function

```
void UHairCardGeneratorPluginSettings::ResetNumFilterGroups(int Count)
```

Передаёт управление FilterGroupGenerationSettings.SetNum с аргументами Count, EAllowShrinking::Yes. Сам вызов записан как отдельная инструкция.

AST · строки 947–950

```
949 Вызывает FilterGroupGenerationSettings.SetNum(Count, EAllowShrinking::Yes)
```

<a id="sym-250716"></a>

## UHairCardGeneratorPluginSettings::MakeSingleFilterGroupSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 952 · function

```
void UHairCardGeneratorPluginSettings::MakeSingleFilterGroupSettings()
```

AST · строки 952–969

```
954 Вызывает FilterGroupGenerationSettings.Reset()
956 Перебор — for(FName& CardGroup : CardGroupIds)
958   Вызывает FilterGroupGenerationSettings.Add(NewObject<UHairCardGeneratorGroupSettings>(this))
960   Вызывает FilterGroupGenerationSettings.Last()->SetSource(GroomAsset, LODIndex)
961   Вызывает FilterGroupGenerationSettings.Last()->Reset(UHairCardGeneratorGroupSettings::StaticClass()->GetDefaultObject<UHairCardGeneratorGroupSettings>())
963   Вызывает FilterGroupGenerationSettings.Last()->ResetFilterDefault({CardGroup})
964   Вызывает FilterGroupGenerationSettings.Last()->UpdateStrandFilter()
967 Вызывает ResetNumFilterGroups(CardGroupIds.Num())
968 Вызывает PostResetUpdates()
```

<a id="sym-250717"></a>

## UHairCardGeneratorPluginSettings::BuildFilterGroupSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 971 · function

```
void UHairCardGeneratorPluginSettings::BuildFilterGroupSettings(const TArray<TArray<FName>> & FilterCardGroups,const TArray<FName> & FilterGroupNames)
```

AST · строки 971–1008

```
973 Если (FilterGroupNames.Num() == FilterCardGroups.Num())
975   Вызывает FilterGroupGenerationSettings.Reset()
976   Объявляет — int32 FilterIndex = 0;
977   Перебор — for(const TArray<FName>& CardGroups : FilterCardGroups)
979     Объявляет — TArray<FName> LocalGroups;
980     Перебор — for(const FName& CardGroup : CardGroups)
982       Если (CardGroupIds.Contains(CardGroup))
984         Вызывает LocalGroups.Add(CardGroup)
987     Вызывает FilterGroupGenerationSettings.Add(NewObject<UHairCardGeneratorGroupSettings>(this))
989     Вызывает FilterGroupGenerationSettings.Last()->SetSource(GroomAsset, LODIndex)
990     Вызывает FilterGroupGenerationSettings.Last()->Reset(UHairCardGeneratorGroupSettings::StaticClass()->GetDefaultObject<UHairCardGeneratorGroupSettings>())
992     Если (!LocalGroups.IsEmpty())
994       Вызывает FilterGroupGenerationSettings.Last()->ResetFilterDefault(LocalGroups)
996     Иначе
998       Вызывает FilterGroupGenerationSettings.Last()->ResetFilterDefault(CardGroupIds)
1000     Вызывает FilterGroupGenerationSettings.Last()->UpdateStrandFilter()
1001     Вызывает FilterGroupGenerationSettings.Last()->SetFilterName(FilterGroupNames[FilterIndex])
1002     Операция — ++FilterIndex
1005   Вызывает ResetNumFilterGroups(FilterGroupGenerationSettings.Num())
1006   Вызывает PostResetUpdates()
```

<a id="sym-250718"></a>

## UHairCardGeneratorPluginSettings::ResetFilterGroupSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1010 · function

```
void UHairCardGeneratorPluginSettings::ResetFilterGroupSettings(int FilterGroupIndex,TObjectPtr<UHairCardGeneratorGroupSettings> OptionsTemplate)
```

AST · строки 1010–1022

```
1012 Если ( FilterGroupGenerationSettings.Num() <= FilterGroupIndex )
1013   Вызывает FilterGroupGenerationSettings.Add(NewObject<UHairCardGeneratorGroupSettings>(this))
1015 Вызывает FilterGroupGenerationSettings[FilterGroupIndex]->SetSource(GroomAsset, LODIndex)
1016 Вызывает FilterGroupGenerationSettings[FilterGroupIndex]->Reset(OptionsTemplate)
1018 Вызывает FilterGroupGenerationSettings[FilterGroupIndex]->ResetFilterDefault(CardGroupIds)
1019 Вызывает FilterGroupGenerationSettings[FilterGroupIndex]->UpdateStrandFilter()
1021 Вызывает FilterGroupGenerationSettings[FilterGroupIndex]->UpdateGenerateFilename(BaseFilename, FilterGroupIndex)
```

<a id="sym-250719"></a>

## UHairCardGeneratorPluginSettings::ResetFilterGroupSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1024 · function

```
void UHairCardGeneratorPluginSettings::ResetFilterGroupSettings(int FilterGroupIndex,const TSharedPtr<FJsonObject> & OptionsTemplate)
```

AST · строки 1024–1036

```
1026 Если ( FilterGroupGenerationSettings.Num() <= FilterGroupIndex )
1027   Вызывает FilterGroupGenerationSettings.Add(NewObject<UHairCardGeneratorGroupSettings>(this))
1029 Вызывает FilterGroupGenerationSettings[FilterGroupIndex]->SetSource(GroomAsset, LODIndex)
1030 Вызывает FilterGroupGenerationSettings[FilterGroupIndex]->Reset(OptionsTemplate)
1032 Вызывает FilterGroupGenerationSettings[FilterGroupIndex]->ResetFilterDefault(CardGroupIds)
1033 Вызывает FilterGroupGenerationSettings[FilterGroupIndex]->UpdateStrandFilter()
1035 Вызывает FilterGroupGenerationSettings[FilterGroupIndex]->UpdateGenerateFilename(BaseFilename, FilterGroupIndex)
```

<a id="sym-250720"></a>

## UHairCardGeneratorPluginSettings::ValidateStrandFilters

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1038 · function

```
bool UHairCardGeneratorPluginSettings::ValidateStrandFilters(TMap<uint32,uint32> & ErrorCountMap)
```

AST · строки 1038–1062

```
1040 Объявляет — bool NeedsUpdate = false;
1041 Перебор — for ( TObjectPtr<UHairCardGeneratorGroupSettings> FilterGroupSettings : FilterGroupGenerationSettings )
1043   Если ( FilterGroupSettings->StrandFilterChecksDirty )
1045     Записывает в NeedsUpdate значение true
1046     Выходит из ближайшего цикла или switch — break;
1050 Если ( NeedsUpdate )
1052   Вызывает ValidateStrandFiltersInternal()
1055 Перебор — for ( TObjectPtr<UHairCardGeneratorGroupSettings> FilterGroupSettings : FilterGroupGenerationSettings )
1057   Записывает в FilterGroupSettings->StrandFilterChecksDirty значение false
1060 Записывает в ErrorCountMap значение StrandErrorCountMap
1061 Возвращает (UnassignedStrandsCount > 0)
```

<a id="sym-250721"></a>

## UHairCardGeneratorPluginSettings::UpdateStrandFilterAssignment

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1064 · function

```
void UHairCardGeneratorPluginSettings::UpdateStrandFilterAssignment()
```

AST · строки 1064–1075

```
1066 Объявляет — FHairDescription HairDesc = GroomAsset->GetHairDescription();
1067 Вызывает StrandFilterGroupIndexMap.Reset(HairDesc.GetNumStrands())
1069 Перебор — for ( const FHairStrandAttribsRefProxy& StrandAttribs : FStrandAttributesRange(HairDesc, FHairStrandAttribsConstIterator::DefaultIgnore) )
1071   Вызывает StrandFilterGroupIndexMap.Add(AssignStrandToFilterGroup(StrandAttribs))
1074 Вызывает StrandFilterGroupIndexMap.Shrink()
```

<a id="sym-250722"></a>

## UHairCardGeneratorPluginSettings::ValidateStrandFiltersInternal

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1077 · function

```
void UHairCardGeneratorPluginSettings::ValidateStrandFiltersInternal()
```

AST · строки 1077–1093

```
1079 Записывает в UnassignedStrandsCount значение 0
1080 Вызывает StrandErrorCountMap.Reset()
1082 Объявляет — FHairDescription HairDesc = GroomAsset->GetHairDescription();
1083 Перебор — for ( const FHairStrandAttribsRefProxy& StrandAttribs : FStrandAttributesRange(HairDesc, FHairStrandAttribsConstIterator::DefaultIgnore) )
1085   Объявляет — uint32 AssignmentBits = CheckAllStrandAssignments(StrandAttribs);
1087   Объявляет — bool AssignedMultipleGroups = (AssignmentBits & (AssignmentBits - 1)) != 0;
1088   Если ( AssignmentBits == 0 )
1089     Обновляет UnassignedStrandsCount операцией += с 1
1090   Иначе
1090     Если ( AssignedMultipleGroups )
1091       Обновляет StrandErrorCountMap.FindOrAdd(AssignmentBits, 0) операцией += с 1
```

<a id="sym-250723"></a>

## UHairCardGeneratorPluginSettings::AssignStrandToFilterGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1095 · function

```
int32 UHairCardGeneratorPluginSettings::AssignStrandToFilterGroup(const FHairStrandAttribsRefProxy & StrandAttribs)
```

AST · строки 1095–1105

```
1097 Цикл — for ( int Index = 0; Index < FilterGroupGenerationSettings.Num(); ++Index )
1099   Объявляет — bool InGroup = FilterGroupGenerationSettings[Index]->StrandsFilter->FilterStrand(StrandAttribs);
1100   Если ( InGroup )
1101     Возвращает Index
1104 Возвращает INDEX_NONE
```

<a id="sym-250724"></a>

## UHairCardGeneratorPluginSettings::CheckAllStrandAssignments

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1107 · function

```
uint32 UHairCardGeneratorPluginSettings::CheckAllStrandAssignments(const FHairStrandAttribsRefProxy & StrandAttribs)
```

AST · строки 1107–1117

```
1109 Объявляет — uint32 Assignment = 0;
1110 Цикл — for ( int Index = 0; Index < FilterGroupGenerationSettings.Num(); ++Index )
1112   Если ( FilterGroupGenerationSettings[Index]->StrandsFilter->FilterStrand(StrandAttribs) )
1113     Обновляет Assignment операцией |= с (1 << Index)
1116 Возвращает Assignment
```

<a id="sym-250725"></a>

## UHairCardGeneratorPluginSettings::CanEditChange

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1119 · function

```
bool UHairCardGeneratorPluginSettings::CanEditChange(const FProperty * InProperty) const
```

AST · строки 1119–1152

```
1121 Объявляет — bool bCanEdit = Super::CanEditChange(InProperty);
1122 Если (!bCanEdit)
1124   Возвращает false
1127 Объявляет — FName PropertyName = InProperty->GetFName();
1130 Если ( bReduceCardsFromPreviousLOD )
1132   Возвращает !((PropertyName == GET_MEMBER_NAME_CHECKED(UHairCardGeneratorPluginSettings, bGenerateGeometryForAllGroups)) || (PropertyName == GET_MEMBER_NAME_CHECKED(UHairCardGeneratorPluginSettings, GenerateForGroomGroup)) || (PropertyName == GET_MEMBER_NAME_CHECKED(UHairCardGeneratorPluginSettings, RandomSeed)) || (PropertyName == GET_MEMBER_NAME_CHECKED(UHairCardGeneratorPluginSettings, AtlasSize)) || (PropertyName == GET_MEMBER_NAME_CHECKED(UHairCardGeneratorPluginSettings, bUseReservedSpaceFromPreviousLOD)) || (PropertyName == GET_MEMBER_NAME_CHECKED(UHairCardGeneratorPluginSettings, ReserveTextureSpaceLOD)) || (PropertyName == GET_MEMBER_NAME_CHECKED(UHairCardGeneratorPluginSettings, bUseGroomAssetStrandWidth)))
1141 Если ( (PropertyName == GET_MEMBER_NAME_CHECKED(UHairCardGeneratorPluginSettings, AtlasSize)) )
1143   Возвращает !bUseReservedSpaceFromPreviousLOD
1146 Если ( (PropertyName == GET_MEMBER_NAME_CHECKED(UHairCardGeneratorPluginSettings, bGenerateGeometryForAllGroups)) )
1148   Возвращает (GenerateForGroomGroup == 0)
1151 Возвращает true
```

<a id="sym-250726"></a>

## UHairCardGeneratorPluginSettings::PostEditChangeProperty

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1154 · function

```
void UHairCardGeneratorPluginSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST с фрагментами · строки 1154–1196

```
1156 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1158 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
1160 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UHairCardGeneratorPluginSettings, BaseFilename))
1162   Если (BaseFilename.IsEmpty())
1164     Записывает в BaseFilename значение HairCardSettings_Helpers::GetDefaultBaseNameForHairCards(GroomAsset, LODIndex, FString())
1166   Иначе
1169     Записывает в BaseFilename значение ObjectTools::SanitizeInvalidChars(BaseFilename, INVALID_OBJECTNAME_CHARACTERS TEXT("\\"))
1172   Если ( !ResetFromSettingsJson(FString(), FString()) )
1174     Вызывает UpdateOutputPaths()
1178   Вызывает UpdateParentInfo()
1180 Иначе
1180   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UHairCardGeneratorPluginSettings, DestinationPath))
1182     Если (DestinationPath.Path.IsEmpty())
1184       Записывает в DestinationPath.Path значение HairCardSettings_Helpers::GetDefaultDestinationPathForHairCards(GroomAsset, LODIndex, FString(), FString())
1187   Иначе
1187     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UHairCardGeneratorPluginSettings, bReduceCardsFromPreviousLOD) || PropertyName == GET_MEMBER_NAME_CHECKED(UHairCardGeneratorPluginSettings, bUseReservedSpaceFromPreviousLOD))
1190       Вызывает UpdateParentInfo()
1192     Иначе
1192       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UHairCardGeneratorPluginSettings, bUseGroomAssetStrandWidth))
1194         Вызывает UpdateHairWidths()
```

<a id="sym-250727"></a>

## UHairCardGeneratorPluginSettings::BuildDDCKey

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1198 · function

```
void UHairCardGeneratorPluginSettings::BuildDDCKey(FArchive & Ar)
```

AST · строки 1198–1207

```
1200 Вызывает SerializeEditableSettings(Ar)
1202 Объявляет — int FilterGroupSettingsCount = FilterGroupGenerationSettings.Num();
1203 Операция — Ar << FilterGroupSettingsCount
1205 Цикл — for ( int i=0; i < FilterGroupGenerationSettings.Num(); ++i )
1206   Вызывает FilterGroupGenerationSettings[i]->BuildDDCSubKey(Ar)
```

<a id="sym-250728"></a>

## UHairCardGeneratorPluginSettings::IsCompatibleSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1210 · function

```
bool UHairCardGeneratorPluginSettings::IsCompatibleSettings(UHairCardGenerationSettings * SettingsObject)
```

AST · строки 1210–1213

```
1212 Возвращает SettingsObject && SettingsObject->IsA<UHairCardGeneratorPluginSettings>()
```

<a id="sym-250729"></a>

## UHairCardGeneratorPluginSettings::GetGroomName

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1215 · function

```
FString UHairCardGeneratorPluginSettings::GetGroomName() const
```

Возвращает результат GroomAsset->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1215–1218

```
1217 Возвращает GroomAsset->GetName()
```

<a id="sym-250730"></a>

## SetIfValid

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1221 · function

```
void SetIfValid(T * OutPtr,const T & Val)
```

AST · строки 1221–1227

```
1223 Если (OutPtr)
1225   Записывает в *OutPtr значение Val
```

<a id="sym-250731"></a>

## UHairCardGeneratorPluginSettings::CanReduceFromLOD

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1229 · function

```
bool UHairCardGeneratorPluginSettings::CanReduceFromLOD(FText * OutInvalidInfo) const
```

AST · строки 1229–1264

```
1231 Если ( GetLODIndex() < 1 )
1233   Вызывает SetIfValid(OutInvalidInfo, LOCTEXT("ReduceFromLOD.LOD0.ToolTip", "Cannot reduce LOD 0 (must run full generation)"))
1234   Возвращает false
1237 Если ( !ValidChannelLayouts() )
1239   Вызывает SetIfValid(OutInvalidInfo, LOCTEXT("ReduceFromLOD.InconsistentGroupLayouts.ToolTip", "Inconsistent texture layouts for groom groups at this LOD"))
1240   Возвращает false
1243 Объявляет — TSharedPtr<FJsonObject> ParentSettingsJson = GetFullParent();
1244 Если ( !ParentSettingsJson.IsValid() )
1246   Вызывает SetIfValid(OutInvalidInfo, LOCTEXT("ReduceFromLOD.InvalidParent.ToolTip", "All lower LODs must be generated using the hair card generator tool"))
1247   Возвращает false
1250 Если ( !ParentSettingsJson->HasTypedField<EJson::String>(TEXT("ChannelLayout")) )
1252   Вызывает SetIfValid(OutInvalidInfo, LOCTEXT("ReduceFromLOD.InvalidChannelLayout.ToolTip", "Invalid texture layout setting in previous LOD"))
1253   Возвращает false
1256 Объявляет — UEnum* EnumClass = StaticEnum<EHairTextureLayout>();
1257 Если ( !EnumClass || ParentSettingsJson->GetStringField(TEXT("ChannelLayout")) != EnumClass->GetNameStringByValue((int64)GetChannelLayout()) )
1259   Вызывает SetIfValid(OutInvalidInfo, LOCTEXT("ReduceFromLOD.InconsistentParentLayout.ToolTip", "Parent texture layout setting differs from current LOD texture layout"))
1260   Возвращает false
1263 Возвращает true
```

<a id="sym-250732"></a>

## UHairCardGeneratorPluginSettings::CanUseReservedTx

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1266 · function

```
bool UHairCardGeneratorPluginSettings::CanUseReservedTx(FText * OutInvalidInfo) const
```

AST · строки 1266–1295

```
1268 Если ( bReduceCardsFromPreviousLOD )
1270   Вызывает SetIfValid(OutInvalidInfo, LOCTEXT("UseReservedTx.Reducing.ToolTip", "Reduced card geometry will use previous LOD texture UVs"))
1271   Возвращает false
1274 Если ( !HasDerivedTextureSettings() )
1276   Вызывает SetIfValid(OutInvalidInfo, LOCTEXT("UseReservedTx.InvalidParent.ToolTip", "Lower LODs must be generated using hair card generator tool with reserved space"))
1277   Возвращает false
1281 Если ( GetDerivedReservedTextureSize() < 5 )
1283   Вызывает SetIfValid(OutInvalidInfo, LOCTEXT("UseReservedTx.NoReservedSpace.ToolTip", "No space reserved in parent LOD chain"))
1284   Возвращает false
1287 Объявляет — UEnum* EnumClass = StaticEnum<EHairTextureLayout>();
1288 Если ( !EnumClass || GetDerivedTextureChannelLayout() != EnumClass->GetNameStringByValue((int64)GetChannelLayout()) )
1290   Вызывает SetIfValid(OutInvalidInfo, LOCTEXT("UseReservedTx.InconsistentReservedLayout.ToolTip", "Parent reserved texture layout setting differs from current LOD texture layout"))
1291   Возвращает false
1294 Возвращает true
```

<a id="sym-250733"></a>

## UHairCardGeneratorGroupSettings::Reset

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1300 · function

```
void UHairCardGeneratorGroupSettings::Reset(TObjectPtr<UHairCardGeneratorGroupSettings> TemplateObject)
```

Передаёт управление HairCardSettings_Helpers::ResetSettingsFromTemplate с аргументами this, TemplateObject. Сам вызов записан как отдельная инструкция.

AST · строки 1300–1303

```
1302 Вызывает HairCardSettings_Helpers::ResetSettingsFromTemplate(this, TemplateObject)
```

<a id="sym-250734"></a>

## UHairCardGeneratorGroupSettings::Reset

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1305 · function

```
void UHairCardGeneratorGroupSettings::Reset(const TSharedPtr<FJsonObject> & TemplateSettings)
```

Передаёт управление HairCardSettings_Converter::ResetSettingsFromJson с аргументами this, TemplateSettings. Сам вызов записан как отдельная инструкция.

AST · строки 1305–1308

```
1307 Вызывает HairCardSettings_Converter::ResetSettingsFromJson(this, TemplateSettings)
```

<a id="sym-250735"></a>

## UHairCardGeneratorGroupSettings::ResetFilterDefault

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1310 · function

```
void UHairCardGeneratorGroupSettings::ResetFilterDefault(const TArray<FName> & CardGroupNames)
```

AST · строки 1310–1322

```
1313 Если ( !ApplyToCardGroups.Contains(NAME_None) )
1314   Завершает вызов без значения
1317 Вызывает ApplyToCardGroups.Reset()
1318 Перебор — for ( FName id : CardGroupNames )
1319   Вызывает ApplyToCardGroups.Add(id)
```

<a id="sym-250736"></a>

## UHairCardGeneratorGroupSettings::UpdateStrandFilter

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1324 · function

```
void UHairCardGeneratorGroupSettings::UpdateStrandFilter()
```

AST · строки 1324–1330

```
1326 Записывает в StrandsFilter значение MakeUnique<FStrandFilterOp_InCardGroup>(ApplyToCardGroups)
1328 Записывает в StrandFilterChecksDirty значение true
1329 Вызывает SetStrandStats()
```

<a id="sym-250737"></a>

## UHairCardGeneratorGroupSettings::UpdateGenerateFilename

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1332 · function

```
void UHairCardGeneratorGroupSettings::UpdateGenerateFilename(const FString & BaseFilename,int index)
```

AST · строки 1332–1335

```
1334 Записывает в GenerateFilename значение BaseFilename + TEXT("_GIDX") + FString::FromInt(index)
```

<a id="sym-250738"></a>

## UHairCardGeneratorGroupSettings::UpdateParentName

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1337 · function

```
void UHairCardGeneratorGroupSettings::UpdateParentName(const FString & BaseParentName,int index)
```

AST · строки 1337–1344

```
1339 Записывает в ParentName значение TEXT("")
1340 Если ( !BaseParentName.IsEmpty() )
1342   Записывает в ParentName значение BaseParentName + TEXT("_GIDX") + FString::FromInt(index)
```

<a id="sym-250739"></a>

## UHairCardGeneratorGroupSettings::RemoveSettingsFilterGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1346 · function

```
void UHairCardGeneratorGroupSettings::RemoveSettingsFilterGroup()
```

AST · строки 1346–1350

```
1348 Объявляет — UHairCardGeneratorPluginSettings* PluginSettings = Cast<UHairCardGeneratorPluginSettings>(GetOuter());
1349 Вызывает PluginSettings->RemoveSettingsFilterGroup(this)
```

<a id="sym-250740"></a>

## UHairCardGeneratorGroupSettings::CanEditChange

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1352 · function

```
bool UHairCardGeneratorGroupSettings::CanEditChange(const FProperty * InProperty) const
```

AST · строки 1352–1371

```
1354 Объявляет — bool bCanEdit = Super::CanEditChange(InProperty);
1355 Если (!bCanEdit)
1357   Возвращает false
1360 Объявляет — FName PropertyName = InProperty->GetFName();
1361 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UHairCardGeneratorGroupSettings, MaxVerticalSegmentsPerCard))
1363   Возвращает !UseAdaptiveSubdivision
1365 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UHairCardGeneratorGroupSettings, TargetTriangleCount))
1367   Возвращает UseAdaptiveSubdivision
1370 Возвращает true
```

<a id="sym-250741"></a>

## UHairCardGeneratorGroupSettings::PostEditChangeProperty

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1373 · function

```
void UHairCardGeneratorGroupSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1373–1383

```
1375 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1377 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
1378 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UHairCardGeneratorGroupSettings, ApplyToCardGroups))
1381   Вызывает UpdateStrandFilter()
```

<a id="sym-250742"></a>

## UHairCardGeneratorGroupSettings::BuildDDCSubKey

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1385 · function

```
void UHairCardGeneratorGroupSettings::BuildDDCSubKey(FArchive & Ar)
```

Передаёт управление SerializeGroupSettings с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 1385–1388

```
1387 Вызывает SerializeGroupSettings(Ar)
```

<a id="sym-250743"></a>

## UHairCardGeneratorGroupSettings::SetSource

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1390 · function

```
void UHairCardGeneratorGroupSettings::SetSource(TObjectPtr<const UGroomAsset> SourceGroom,int32 GenLODIndex)
```

AST · строки 1390–1394

```
1392 Записывает в GroomAsset значение SourceGroom
1393 Записывает в LODIndex значение GenLODIndex
```

<a id="sym-250744"></a>

## UHairCardGeneratorGroupSettings::GetFilterGroupGeneratedFlags

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1396 · function

```
uint8 UHairCardGeneratorGroupSettings::GetFilterGroupGeneratedFlags() const
```

AST · строки 1396–1405

```
1399 Объявляет — UHairCardGeneratorPluginSettings* PluginSettings = Cast<UHairCardGeneratorPluginSettings>(GetOuter());
1400 Объявляет — uint8 PipelineFlags = PluginSettings->GetPipelineGeneratedDifferences();
1401 Если (PipelineFlags == (uint8)EHairCardGenerationSettingsCategories::All)
1402   Возвращает PipelineFlags
1404 Возвращает PipelineFlags | GetPipelineFilterGroupDifferences()
```

<a id="sym-250745"></a>

## UHairCardGeneratorGroupSettings::GetReduceFromPreviousLOD

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1407 · function

```
bool UHairCardGeneratorGroupSettings::GetReduceFromPreviousLOD() const
```

AST · строки 1407–1411

```
1409 Объявляет — UHairCardGeneratorPluginSettings* PluginSettings = Cast<UHairCardGeneratorPluginSettings>(GetOuter());
1410 Возвращает PluginSettings->bReduceCardsFromPreviousLOD
```

<a id="sym-250746"></a>

## UHairCardGeneratorGroupSettings::GetGeneratedFilterGroupSettingsFilename

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1413 · function

```
FString UHairCardGeneratorGroupSettings::GetGeneratedFilterGroupSettingsFilename() const
```

AST · строки 1413–1416

```
1415 Возвращает UHairCardGeneratorPluginSettings::GetGeneratedSettingsPath() / GenerateFilename + TEXT(".settings.bin")
```

<a id="sym-250747"></a>

## UHairCardGeneratorGroupSettings::SerializeGroupSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1418 · function

```
void UHairCardGeneratorGroupSettings::SerializeGroupSettings(FArchive & Ar)
```

AST · строки 1418–1433

```
1421 Операция — Ar << ApplyToCardGroups
1422 Операция — Ar << TargetNumberOfCards
1423 Операция — Ar << MaxNumberOfFlyaways
1424 Операция — Ar << UseMultiCardClumps
1426 Операция — Ar << UseAdaptiveSubdivision
1427 Операция — Ar << MaxVerticalSegmentsPerCard
1428 Операция — Ar << TargetTriangleCount
1430 Операция — Ar << NumberOfTexturesInAtlas
1431 Операция — Ar << StrandWidthScalingFactor
1432 Операция — Ar << UseOptimizedCompressionFactor
```

<a id="sym-250748"></a>

## UHairCardGeneratorGroupSettings::GetPipelineFilterGroupDifferences

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1435 · function

```
uint8 UHairCardGeneratorGroupSettings::GetPipelineFilterGroupDifferences() const
```

AST · строки 1435–1451

```
1437 Объявляет — const FString GroupSettingsBinFile = GetGeneratedFilterGroupSettingsFilename();
1438 Если ( !FPaths::FileExists(GroupSettingsBinFile) )
1439   Возвращает (uint8)EHairCardGenerationPipeline::All
1441 Объявляет — TArray<uint8> SettingsBytes;
1442 Если ( !FFileHelper::LoadFileToArray(SettingsBytes, *GroupSettingsBinFile, 0) )
1443   Возвращает (uint8)EHairCardGenerationPipeline::All
1445 Объявляет — FMemoryReader MemReader(SettingsBytes, true);
1447 Объявляет — TObjectPtr<UHairCardGeneratorGroupSettings> DiffObject = NewObject<UHairCardGeneratorGroupSettings>();
1448 Вызывает DiffObject->SerializeGroupSettings(MemReader)
1450 Возвращает HairCardSettings_Helpers::PipelineSettingsDiff(this, DiffObject)
```

<a id="sym-250749"></a>

## UHairCardGeneratorGroupSettings::ClearPipelineGeneratedFilterGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1453 · function

```
void UHairCardGeneratorGroupSettings::ClearPipelineGeneratedFilterGroup() const
```

AST · строки 1453–1459

```
1455 Объявляет — const FString GroupSettingsBinFile = GetGeneratedFilterGroupSettingsFilename();
1457 Объявляет — IPlatformFile& FileManager = FPlatformFileManager::Get().GetPlatformFile();
1458 Вызывает FileManager.DeleteFile(*GroupSettingsBinFile)
```

<a id="sym-250750"></a>

## UHairCardGeneratorGroupSettings::WritePipelineGeneratedFilterGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1461 · function

```
void UHairCardGeneratorGroupSettings::WritePipelineGeneratedFilterGroup()
```

AST · строки 1461–1476

```
1463 Объявляет — const FString GeneratedPath = UHairCardGeneratorPluginSettings::GetGeneratedSettingsPath();
1464 Объявляет — IPlatformFile& FileManager = FPlatformFileManager::Get().GetPlatformFile();
1465 Если ( !FileManager.DirectoryExists(*GeneratedPath) )
1466   Вызывает FileManager.CreateDirectoryTree(*GeneratedPath)
1468 Объявляет — TArray<uint8> SettingsBytes;
1469 Вызывает SettingsBytes.Reserve(64)
1470 Объявляет — FMemoryWriter MemWriter(SettingsBytes, true);
1472 Вызывает SerializeGroupSettings(MemWriter)
1474 Объявляет — const FString GroupSettingsBinFile = GetGeneratedFilterGroupSettingsFilename();
1475 Вызывает FFileHelper::SaveArrayToFile(SettingsBytes, *GroupSettingsBinFile)
```

<a id="sym-250751"></a>

## UHairCardGeneratorGroupSettings::SetStrandStats

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.cpp, строка 1478 · function

```
void UHairCardGeneratorGroupSettings::SetStrandStats()
```

AST · строки 1478–1512

```
1480 Если ( !GroomAsset )
1481   Завершает вызов без значения
1483 Объявляет — float Length = 0.0;
1484 Объявляет — float AvgCurvRadius = 0.0;
1485 Объявляет — int CountFiltered = 0;
1487 Объявляет — FHairDescription HairDesc = GroomAsset->GetHairDescription();
1488 Перебор — for ( const FHairStrandAttribsRefProxy& StrandAttribs : FStrandAttributesRange(HairDesc, FHairStrandAttribsConstIterator::DefaultIgnore) )
1490   Если ( StrandsFilter->FilterStrand(StrandAttribs) )
1492     Операция — CountFiltered ++
1494     Объявляет — MatrixXf VertexPositions(StrandAttribs.NumVerts(), 3);
1496     Цикл — for (int StrandVertIndex = 0; StrandVertIndex < StrandAttribs.NumVerts(); ++StrandVertIndex)
1498       Объявляет — const FVector3f& VertexPosition = StrandAttribs.GetVertexPosition(StrandVertIndex);
1500       Цикл — for (int i=0; i<3; i++)
1502         Записывает в VertexPositions(StrandVertIndex, i) значение VertexPosition[i]
1506     Обновляет Length операцией += с FHairCardGenCardSubdivider::GetCurveLength(VertexPositions)
1507     Обновляет AvgCurvRadius операцией += с FHairCardGenCardSubdivider::GetAverageCurvatureRadius(VertexPositions)
1511 Записывает в StrandCount значение CountFiltered
```

<a id="sym-250752"></a>

## HairCardSettings_Helpers::GetStrandCardGroupInfo

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 15 · prototype

```
void HairCardSettings_Helpers::GetStrandCardGroupInfo(TObjectPtr<const UGroomAsset> GroomAsset,TArray<FName> & OutGrpIds,TArray<int32> & OutGrpCount)
```

[Разбор связанной реализации](symbols-0251.md#sym-250666)

<a id="sym-250753"></a>

## HairCardSettings_Helpers::GetGroomDirectoryForHairCards

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 103 · prototype

```
FString HairCardSettings_Helpers::GetGroomDirectoryForHairCards(TObjectPtr<const UGroomAsset> GroomAsset)
```

[Разбор связанной реализации](symbols-0251.md#sym-250661)

<a id="sym-250754"></a>

## HairCardSettings_Helpers::GetGroomNameForHairCards

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 104 · prototype

```
FString HairCardSettings_Helpers::GetGroomNameForHairCards(TObjectPtr<const UGroomAsset> GroomAsset)
```

[Разбор связанной реализации](symbols-0251.md#sym-250662)

<a id="sym-250755"></a>

## HairCardSettings_Helpers::GetDefaultBaseNameForHairCards

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 105 · prototype

```
FString HairCardSettings_Helpers::GetDefaultBaseNameForHairCards(TObjectPtr<const UGroomAsset> GroomAsset,int LODIndex,const FString & DefaultName)
```

[Разбор связанной реализации](symbols-0251.md#sym-250659)

<a id="sym-250756"></a>

## HairCardSettings_Helpers::GetDefaultDestinationPathForHairCards

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 106 · prototype

```
FString HairCardSettings_Helpers::GetDefaultDestinationPathForHairCards(TObjectPtr<const UGroomAsset> GroomAsset,int LODIndex,const FString & DefaultDirectory,const FString & DefaultName)
```

[Разбор связанной реализации](symbols-0251.md#sym-250660)

<a id="sym-250757"></a>

## UHairCardGeneratorPluginSettings::SetSource

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 194 · prototype

```
void UHairCardGeneratorPluginSettings::SetSource(TObjectPtr<UGroomAsset> SourceObject,int32 GenLODIndex=0,int32 PhysGroupIndex=0)
```

[Разбор связанной реализации](symbols-0251.md#sym-250671)

<a id="sym-250758"></a>

## UHairCardGeneratorPluginSettings::ResetFromSourceDescription

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 196 · prototype

```
void UHairCardGeneratorPluginSettings::ResetFromSourceDescription(const FHairGroupsCardsSourceDescription & SourceDesc,const FString & DefaultDirectory,const FString & DefaultName)
```

[Разбор связанной реализации](symbols-0251.md#sym-250672)

Комментарий исходника

```
Load last-run values for options from card source description or defaults if no last-run info
```

<a id="sym-250759"></a>

## UHairCardGeneratorPluginSettings::ResetFromSettingsJson

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 198 · prototype

```
bool UHairCardGeneratorPluginSettings::ResetFromSettingsJson(const FString & DefaultDirectory,const FString & DefaultName)
```

[Разбор связанной реализации](symbols-0251.md#sym-250673)

Комментарий исходника

```
Load settings from Json file if one exists
```

<a id="sym-250760"></a>

## UHairCardGeneratorPluginSettings::ResetToDefault

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 200 · prototype

```
void UHairCardGeneratorPluginSettings::ResetToDefault(const FString & DefaultDirectory,const FString & DefaultName)
```

[Разбор связанной реализации](symbols-0251.md#sym-250674)

Комментарий исходника

```
Load default values for all options
```

<a id="sym-250761"></a>

## UHairCardGeneratorPluginSettings::ResetFilterGroupSettingsToDefault

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 201 · prototype

```
void UHairCardGeneratorPluginSettings::ResetFilterGroupSettingsToDefault(int FilterGroupIndex)
```

[Разбор связанной реализации](symbols-0251.md#sym-250675)

<a id="sym-250762"></a>

## UHairCardGeneratorPluginSettings::AddNewSettingsFilterGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 204 · prototype

```
void UHairCardGeneratorPluginSettings::AddNewSettingsFilterGroup()
```

[Разбор связанной реализации](symbols-0251.md#sym-250676)

Комментарий исходника

```
UI Hooks for adding/removing settings groups
```

<a id="sym-250763"></a>

## UHairCardGeneratorPluginSettings::RemoveSettingsFilterGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 205 · prototype

```
void UHairCardGeneratorPluginSettings::RemoveSettingsFilterGroup(TObjectPtr<UHairCardGeneratorGroupSettings> SettingsGroup)
```

[Разбор связанной реализации](symbols-0251.md#sym-250677)

<a id="sym-250764"></a>

## UHairCardGeneratorPluginSettings::MakeSingleFilterGroupSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 208 · prototype

```
void UHairCardGeneratorPluginSettings::MakeSingleFilterGroupSettings()
```

[Разбор связанной реализации](symbols-0251.md#sym-250716)

Комментарий исходника

```
Make filter settings for each groups
```

<a id="sym-250765"></a>

## UHairCardGeneratorPluginSettings::BuildFilterGroupSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 211 · prototype

```
void UHairCardGeneratorPluginSettings::BuildFilterGroupSettings(const TArray<TArray<FName>> & FilterCardGroups,const TArray<FName> & FilterGroupNames)
```

[Разбор связанной реализации](symbols-0251.md#sym-250717)

Комментарий исходника

```
Build the filter group settings according to a list of valid card groups and names
```

<a id="sym-250766"></a>

## UHairCardGeneratorPluginSettings::WriteGenerationSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 214 · prototype

```
void UHairCardGeneratorPluginSettings::WriteGenerationSettings()
```

[Разбор связанной реализации](symbols-0251.md#sym-250678)

Комментарий исходника

```
Output settings to json file
```

<a id="sym-250767"></a>

## UHairCardGeneratorPluginSettings::CheckGenerationFlags

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 217 · prototype

```
bool UHairCardGeneratorPluginSettings::CheckGenerationFlags(uint8 NeedsGenFlags,const EHairCardGenerationPipeline PipelineStage)
```

[Разбор связанной реализации](symbols-0251.md#sym-250679)

Комментарий исходника

```
Handle mapping settings differences to regeneration requirements
```

<a id="sym-250768"></a>

## UHairCardGeneratorPluginSettings::GetAllPipelineGeneratedDifferences

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 218 · prototype

```
uint8 UHairCardGeneratorPluginSettings::GetAllPipelineGeneratedDifferences() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250680)

<a id="sym-250769"></a>

## UHairCardGeneratorPluginSettings::GetPipelineGeneratedDifferences

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 219 · prototype

```
uint8 UHairCardGeneratorPluginSettings::GetPipelineGeneratedDifferences() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250681)

<a id="sym-250770"></a>

## UHairCardGeneratorPluginSettings::ClearPipelineGenerated

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 220 · prototype

```
void UHairCardGeneratorPluginSettings::ClearPipelineGenerated() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250682)

<a id="sym-250771"></a>

## UHairCardGeneratorPluginSettings::WritePipelineGenerated

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 221 · prototype

```
void UHairCardGeneratorPluginSettings::WritePipelineGenerated()
```

[Разбор связанной реализации](symbols-0251.md#sym-250683)

<a id="sym-250772"></a>

## UHairCardGeneratorPluginSettings::GetPipelineFilterGroupDifferences

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 222 · prototype

```
uint8 UHairCardGeneratorPluginSettings::GetPipelineFilterGroupDifferences(int FilterGroupIndex) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250684)

<a id="sym-250773"></a>

## UHairCardGeneratorPluginSettings::ClearPipelineGeneratedFilterGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 223 · prototype

```
void UHairCardGeneratorPluginSettings::ClearPipelineGeneratedFilterGroup(int FilterGroupIndex) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250685)

<a id="sym-250774"></a>

## UHairCardGeneratorPluginSettings::WritePipelineGeneratedFilterGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 224 · prototype

```
void UHairCardGeneratorPluginSettings::WritePipelineGeneratedFilterGroup(int FilterGroupIndex)
```

[Разбор связанной реализации](symbols-0251.md#sym-250686)

<a id="sym-250775"></a>

## UHairCardGeneratorPluginSettings::ValidateStrandFilters

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 227 · prototype

```
bool UHairCardGeneratorPluginSettings::ValidateStrandFilters(TMap<uint32,uint32> & ErrorCountMap)
```

[Разбор связанной реализации](symbols-0251.md#sym-250720)

Комментарий исходника

```
Handle checking and applying group settings strand filters
```

<a id="sym-250776"></a>

## UHairCardGeneratorPluginSettings::UpdateStrandFilterAssignment

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 228 · prototype

```
void UHairCardGeneratorPluginSettings::UpdateStrandFilterAssignment()
```

[Разбор связанной реализации](symbols-0251.md#sym-250721)

<a id="sym-250777"></a>

## UHairCardGeneratorPluginSettings::CanEditChange

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 231 · prototype

```
bool UHairCardGeneratorPluginSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250725)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-250778"></a>

## UHairCardGeneratorPluginSettings::PostEditChangeProperty

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 232 · prototype

```
void UHairCardGeneratorPluginSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0251.md#sym-250726)

<a id="sym-250779"></a>

## UHairCardGeneratorPluginSettings::BuildDDCKey

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 236 · prototype

```
void UHairCardGeneratorPluginSettings::BuildDDCKey(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0251.md#sym-250727)

Комментарий исходника

```
~ Begin UHairCardGenerationSettings interface
```

<a id="sym-250780"></a>

## UHairCardGeneratorPluginSettings::IsCompatibleSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 239 · prototype

```
bool UHairCardGeneratorPluginSettings::IsCompatibleSettings(UHairCardGenerationSettings * SettingsObject)
```

[Разбор связанной реализации](symbols-0251.md#sym-250728)

<a id="sym-250781"></a>

## UHairCardGeneratorPluginSettings::GetIntermediatePath

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 241 · prototype

```
FString UHairCardGeneratorPluginSettings::GetIntermediatePath()
```

[Разбор связанной реализации](symbols-0251.md#sym-250697)

<a id="sym-250782"></a>

## UHairCardGeneratorPluginSettings::GetMetadataPath

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 242 · prototype

```
FString UHairCardGeneratorPluginSettings::GetMetadataPath()
```

[Разбор связанной реализации](symbols-0251.md#sym-250698)

<a id="sym-250783"></a>

## UHairCardGeneratorPluginSettings::GetGeneratedSettingsPath

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 243 · prototype

```
FString UHairCardGeneratorPluginSettings::GetGeneratedSettingsPath()
```

[Разбор связанной реализации](symbols-0251.md#sym-250699)

<a id="sym-250784"></a>

## UHairCardGeneratorPluginSettings::GetTextureImportBaseName

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 245 · prototype

```
FString UHairCardGeneratorPluginSettings::GetTextureImportBaseName() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250700)

<a id="sym-250785"></a>

## UHairCardGeneratorPluginSettings::GetTextureImportPath

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 246 · prototype

```
FString UHairCardGeneratorPluginSettings::GetTextureImportPath() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250701)

<a id="sym-250786"></a>

## UHairCardGeneratorPluginSettings::GetTextureContentPath

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 247 · prototype

```
FString UHairCardGeneratorPluginSettings::GetTextureContentPath() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250702)

<a id="sym-250787"></a>

## UHairCardGeneratorPluginSettings::GetFullParent

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 249 · prototype

```
TSharedPtr<FJsonObject> UHairCardGeneratorPluginSettings::GetFullParent() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250703)

<a id="sym-250788"></a>

## UHairCardGeneratorPluginSettings::HasDerivedTextureSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 250 · prototype

```
bool UHairCardGeneratorPluginSettings::HasDerivedTextureSettings() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250705)

<a id="sym-250789"></a>

## UHairCardGeneratorPluginSettings::GetDerivedReservedTextureSize

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 251 · prototype

```
int UHairCardGeneratorPluginSettings::GetDerivedReservedTextureSize() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250706)

<a id="sym-250790"></a>

## UHairCardGeneratorPluginSettings::GetDerivedTextureChannelLayout

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 252 · prototype

```
FString UHairCardGeneratorPluginSettings::GetDerivedTextureChannelLayout() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250707)

<a id="sym-250791"></a>

## UHairCardGeneratorPluginSettings::GetGroomName

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 254 · prototype

```
FString UHairCardGeneratorPluginSettings::GetGroomName() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250729)

<a id="sym-250792"></a>

## UHairCardGeneratorPluginSettings::GetGroomAsset

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 256 · function

```
UGroomAsset * UHairCardGeneratorPluginSettings::GetGroomAsset() const
```

AST · строки 256–256

```
256 Возвращает GroomAsset
```

<a id="sym-250793"></a>

## UHairCardGeneratorPluginSettings::GetLODIndex

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 257 · function

```
int32 UHairCardGeneratorPluginSettings::GetLODIndex() const
```

AST · строки 257–257

```
257 Возвращает LODIndex
```

<a id="sym-250794"></a>

## UHairCardGeneratorPluginSettings::GetGenerateForGroomGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 258 · function

```
int32 UHairCardGeneratorPluginSettings::GetGenerateForGroomGroup() const
```

AST · строки 258–258

```
258 Возвращает GenerateForGroomGroup
```

<a id="sym-250795"></a>

## UHairCardGeneratorPluginSettings::SetGenerateForGroomGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 259 · function

```
void UHairCardGeneratorPluginSettings::SetGenerateForGroomGroup(int GroupIndex)
```

Выполняет присваивание GenerateForGroomGroup из GroupIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 259–259

```
259 Записывает в GenerateForGroomGroup значение GroupIndex
```

<a id="sym-250796"></a>

## UHairCardGeneratorPluginSettings::GetChannelLayout

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 260 · function

```
EHairTextureLayout UHairCardGeneratorPluginSettings::GetChannelLayout() const
```

AST · строки 260–260

```
260 Возвращает ChannelLayout
```

<a id="sym-250797"></a>

## UHairCardGeneratorPluginSettings::ValidChannelLayouts

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 261 · function

```
bool UHairCardGeneratorPluginSettings::ValidChannelLayouts() const
```

AST · строки 261–261

```
261 Возвращает bValidChannelLayouts
```

<a id="sym-250798"></a>

## UHairCardGeneratorPluginSettings::CanReduceFromLOD

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 263 · prototype

```
bool UHairCardGeneratorPluginSettings::CanReduceFromLOD(FText * OutInvalidInfo=nullptr) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250731)

<a id="sym-250799"></a>

## UHairCardGeneratorPluginSettings::CanUseReservedTx

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 264 · prototype

```
bool UHairCardGeneratorPluginSettings::CanUseReservedTx(FText * OutInvalidInfo=nullptr) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250732)

<a id="sym-250800"></a>

## UHairCardGeneratorPluginSettings::GetForceRegenerate

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 266 · function

```
bool UHairCardGeneratorPluginSettings::GetForceRegenerate() const
```

AST · строки 266–266

```
266 Возвращает bForceRegen
```

<a id="sym-250801"></a>

## UHairCardGeneratorPluginSettings::SetForceRegenerate

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 267 · function

```
void UHairCardGeneratorPluginSettings::SetForceRegenerate(bool bForceRegenerate)
```

Выполняет присваивание bForceRegen из bForceRegenerate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 267–267

```
267 Записывает в bForceRegen значение bForceRegenerate
```

<a id="sym-250802"></a>

## UHairCardGeneratorPluginSettings::GetFilterGroupSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 269 · function

```
TArray<TObjectPtr<UHairCardGeneratorGroupSettings>> & UHairCardGeneratorPluginSettings::GetFilterGroupSettings()
```

Границы Ctags · строки 269–269

```
269 Возвращает FilterGroupGenerationSettings
```

<a id="sym-250803"></a>

## UHairCardGeneratorPluginSettings::GetFilterGroupSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 270 · function

```
const TArray<TObjectPtr<UHairCardGeneratorGroupSettings>> & UHairCardGeneratorPluginSettings::GetFilterGroupSettings() const
```

Границы Ctags · строки 270–270

```
270 Возвращает FilterGroupGenerationSettings
```

<a id="sym-250804"></a>

## UHairCardGeneratorPluginSettings::GetFilterGroupSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 272 · function

```
TObjectPtr<UHairCardGeneratorGroupSettings> & UHairCardGeneratorPluginSettings::GetFilterGroupSettings(int Index)
```

Возвращает результат индексирования FilterGroupGenerationSettings значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа FilterGroupGenerationSettings.

Границы Ctags · строки 272–272

```
272 Возвращает FilterGroupGenerationSettings[Index]
```

<a id="sym-250805"></a>

## UHairCardGeneratorPluginSettings::GetFilterGroupSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 273 · function

```
const TObjectPtr<UHairCardGeneratorGroupSettings> & UHairCardGeneratorPluginSettings::GetFilterGroupSettings(int Index) const
```

Возвращает результат индексирования FilterGroupGenerationSettings значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа FilterGroupGenerationSettings.

Границы Ctags · строки 273–273

```
273 Возвращает FilterGroupGenerationSettings[Index]
```

<a id="sym-250806"></a>

## UHairCardGeneratorPluginSettings::PostResetUpdates

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 275 · prototype

```
void UHairCardGeneratorPluginSettings::PostResetUpdates()
```

[Разбор связанной реализации](symbols-0251.md#sym-250687)

<a id="sym-250807"></a>

## UHairCardGeneratorPluginSettings::UpdateOutputPaths

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 278 · prototype

```
void UHairCardGeneratorPluginSettings::UpdateOutputPaths()
```

[Разбор связанной реализации](symbols-0251.md#sym-250688)

<a id="sym-250808"></a>

## UHairCardGeneratorPluginSettings::UpdateChannelLayout

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 280 · prototype

```
void UHairCardGeneratorPluginSettings::UpdateChannelLayout()
```

[Разбор связанной реализации](symbols-0251.md#sym-250689)

<a id="sym-250809"></a>

## UHairCardGeneratorPluginSettings::UpdateParentInfo

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 282 · prototype

```
void UHairCardGeneratorPluginSettings::UpdateParentInfo()
```

[Разбор связанной реализации](symbols-0251.md#sym-250690)

<a id="sym-250810"></a>

## UHairCardGeneratorPluginSettings::UpdateHairWidths

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 283 · prototype

```
void UHairCardGeneratorPluginSettings::UpdateHairWidths()
```

[Разбор связанной реализации](symbols-0251.md#sym-250691)

<a id="sym-250811"></a>

## UHairCardGeneratorPluginSettings::EnforceValidLODSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 285 · prototype

```
void UHairCardGeneratorPluginSettings::EnforceValidLODSettings()
```

[Разбор связанной реализации](symbols-0251.md#sym-250692)

<a id="sym-250812"></a>

## UHairCardGeneratorPluginSettings::FindDerivedTextureSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 287 · prototype

```
bool UHairCardGeneratorPluginSettings::FindDerivedTextureSettings()
```

[Разбор связанной реализации](symbols-0251.md#sym-250693)

<a id="sym-250813"></a>

## UHairCardGeneratorPluginSettings::GetParentTextureSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 288 · prototype

```
TSharedPtr<FJsonObject> UHairCardGeneratorPluginSettings::GetParentTextureSettings() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250694)

<a id="sym-250814"></a>

## UHairCardGeneratorPluginSettings::TraverseSettingsParents

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 290 · prototype

```
TSharedPtr<FJsonObject> UHairCardGeneratorPluginSettings::TraverseSettingsParents(const FString & SettingsName,TFunction<bool (const TSharedPtr<FJsonObject> &)> StopCond)
```

[Разбор связанной реализации](symbols-0251.md#sym-250696)

<a id="sym-250815"></a>

## UHairCardGeneratorPluginSettings::GetSettingsFileFromBase

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 292 · prototype

```
FString UHairCardGeneratorPluginSettings::GetSettingsFileFromBase(const FString & SettingsName)
```

[Разбор связанной реализации](symbols-0251.md#sym-250708)

<a id="sym-250816"></a>

## UHairCardGeneratorPluginSettings::GetSettingsFilename

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 293 · prototype

```
FString UHairCardGeneratorPluginSettings::GetSettingsFilename() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250709)

<a id="sym-250817"></a>

## UHairCardGeneratorPluginSettings::GetGeneratedSettingsFilename

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 294 · prototype

```
FString UHairCardGeneratorPluginSettings::GetGeneratedSettingsFilename() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250710)

<a id="sym-250818"></a>

## UHairCardGeneratorPluginSettings::GetGeneratedGroupSettingsFilename

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 295 · prototype

```
FString UHairCardGeneratorPluginSettings::GetGeneratedGroupSettingsFilename(int GroupIndex) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250711)

<a id="sym-250819"></a>

## UHairCardGeneratorPluginSettings::ResetFromJson

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 296 · prototype

```
void UHairCardGeneratorPluginSettings::ResetFromJson()
```

[Разбор связанной реализации](symbols-0251.md#sym-250712)

<a id="sym-250820"></a>

## UHairCardGeneratorPluginSettings::WriteToJson

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 297 · prototype

```
void UHairCardGeneratorPluginSettings::WriteToJson()
```

[Разбор связанной реализации](symbols-0251.md#sym-250713)

<a id="sym-250821"></a>

## UHairCardGeneratorPluginSettings::SerializeEditableSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 299 · prototype

```
void UHairCardGeneratorPluginSettings::SerializeEditableSettings(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0251.md#sym-250714)

<a id="sym-250822"></a>

## UHairCardGeneratorPluginSettings::ResetNumFilterGroups

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 301 · prototype

```
void UHairCardGeneratorPluginSettings::ResetNumFilterGroups(int Count)
```

[Разбор связанной реализации](symbols-0251.md#sym-250715)

<a id="sym-250823"></a>

## UHairCardGeneratorPluginSettings::ResetFilterGroupSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 302 · prototype

```
void UHairCardGeneratorPluginSettings::ResetFilterGroupSettings(int FilterGroupIndex,TObjectPtr<UHairCardGeneratorGroupSettings> OptionsTemplate)
```

[Разбор связанной реализации](symbols-0251.md#sym-250718)

<a id="sym-250824"></a>

## UHairCardGeneratorPluginSettings::ResetFilterGroupSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 303 · prototype

```
void UHairCardGeneratorPluginSettings::ResetFilterGroupSettings(int FilterGroupIndex,const TSharedPtr<FJsonObject> & OptionsTemplate)
```

[Разбор связанной реализации](symbols-0251.md#sym-250719)

<a id="sym-250825"></a>

## UHairCardGeneratorPluginSettings::ValidateStrandFiltersInternal

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 305 · prototype

```
void UHairCardGeneratorPluginSettings::ValidateStrandFiltersInternal()
```

[Разбор связанной реализации](symbols-0251.md#sym-250722)

<a id="sym-250826"></a>

## UHairCardGeneratorPluginSettings::AssignStrandToFilterGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 306 · prototype

```
int32 UHairCardGeneratorPluginSettings::AssignStrandToFilterGroup(const FHairStrandAttribsRefProxy & StrandAttribs)
```

[Разбор связанной реализации](symbols-0251.md#sym-250723)

<a id="sym-250827"></a>

## UHairCardGeneratorPluginSettings::CheckAllStrandAssignments

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 307 · prototype

```
uint32 UHairCardGeneratorPluginSettings::CheckAllStrandAssignments(const FHairStrandAttribsRefProxy & StrandAttribs)
```

[Разбор связанной реализации](symbols-0251.md#sym-250724)

<a id="sym-250828"></a>

## UHairCardGeneratorGroupSettings::Reset

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 431 · prototype

```
void UHairCardGeneratorGroupSettings::Reset(TObjectPtr<UHairCardGeneratorGroupSettings> TemplateObject)
```

[Разбор связанной реализации](symbols-0251.md#sym-250733)

<a id="sym-250829"></a>

## UHairCardGeneratorGroupSettings::Reset

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 432 · prototype

```
void UHairCardGeneratorGroupSettings::Reset(const TSharedPtr<FJsonObject> & TemplateSettings)
```

[Разбор связанной реализации](symbols-0251.md#sym-250734)

<a id="sym-250830"></a>

## UHairCardGeneratorGroupSettings::ResetFilterDefault

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 433 · prototype

```
void UHairCardGeneratorGroupSettings::ResetFilterDefault(const TArray<FName> & CardGroupIds)
```

[Разбор связанной реализации](symbols-0251.md#sym-250735)

<a id="sym-250831"></a>

## UHairCardGeneratorGroupSettings::UpdateStrandFilter

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 434 · prototype

```
void UHairCardGeneratorGroupSettings::UpdateStrandFilter()
```

[Разбор связанной реализации](symbols-0251.md#sym-250736)

<a id="sym-250832"></a>

## UHairCardGeneratorGroupSettings::UpdateGenerateFilename

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 435 · prototype

```
void UHairCardGeneratorGroupSettings::UpdateGenerateFilename(const FString & BaseFilename,int index)
```

[Разбор связанной реализации](symbols-0251.md#sym-250737)

<a id="sym-250833"></a>

## UHairCardGeneratorGroupSettings::UpdateParentName

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 436 · prototype

```
void UHairCardGeneratorGroupSettings::UpdateParentName(const FString & BaseParentName,int index)
```

[Разбор связанной реализации](symbols-0251.md#sym-250738)

<a id="sym-250834"></a>

## UHairCardGeneratorGroupSettings::RemoveSettingsFilterGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 438 · prototype

```
void UHairCardGeneratorGroupSettings::RemoveSettingsFilterGroup()
```

[Разбор связанной реализации](symbols-0251.md#sym-250739)

<a id="sym-250835"></a>

## UHairCardGeneratorGroupSettings::CanEditChange

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 441 · prototype

```
bool UHairCardGeneratorGroupSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250740)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-250836"></a>

## UHairCardGeneratorGroupSettings::PostEditChangeProperty

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 442 · prototype

```
void UHairCardGeneratorGroupSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0251.md#sym-250741)

<a id="sym-250837"></a>

## UHairCardGeneratorGroupSettings::GetFilterGroupGeneratedFlags

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 445 · prototype

```
uint8 UHairCardGeneratorGroupSettings::GetFilterGroupGeneratedFlags() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250744)

<a id="sym-250838"></a>

## UHairCardGeneratorGroupSettings::GetReduceFromPreviousLOD

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 446 · prototype

```
bool UHairCardGeneratorGroupSettings::GetReduceFromPreviousLOD() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250745)

<a id="sym-250839"></a>

## UHairCardGeneratorGroupSettings::BuildDDCSubKey

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 448 · prototype

```
void UHairCardGeneratorGroupSettings::BuildDDCSubKey(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0251.md#sym-250742)

<a id="sym-250840"></a>

## UHairCardGeneratorGroupSettings::GetStrandCount

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 450 · function

```
int32 UHairCardGeneratorGroupSettings::GetStrandCount()
```

AST · строки 450–450

```
450 Возвращает StrandCount
```

<a id="sym-250841"></a>

## UHairCardGeneratorGroupSettings::GetFilterName

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 453 · function

```
const FName & UHairCardGeneratorGroupSettings::GetFilterName() const
```

Границы Ctags · строки 453–453

```
453 Возвращает FilterName
```

<a id="sym-250842"></a>

## UHairCardGeneratorGroupSettings::SetFilterName

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 456 · function

```
void UHairCardGeneratorGroupSettings::SetFilterName(const FName & InFilterName)
```

Выполняет присваивание FilterName из InFilterName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 456–456

```
456 Записывает в FilterName значение InFilterName
```

<a id="sym-250843"></a>

## UHairCardGeneratorGroupSettings::SetSource

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 459 · prototype

```
void UHairCardGeneratorGroupSettings::SetSource(TObjectPtr<const UGroomAsset> SourceGroom,int32 GenLODIndex=0)
```

[Разбор связанной реализации](symbols-0251.md#sym-250743)

<a id="sym-250844"></a>

## UHairCardGeneratorGroupSettings::GetGeneratedFilterGroupSettingsFilename

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 461 · prototype

```
FString UHairCardGeneratorGroupSettings::GetGeneratedFilterGroupSettingsFilename() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250746)

<a id="sym-250845"></a>

## UHairCardGeneratorGroupSettings::SerializeGroupSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 463 · prototype

```
void UHairCardGeneratorGroupSettings::SerializeGroupSettings(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0251.md#sym-250747)

<a id="sym-250846"></a>

## UHairCardGeneratorGroupSettings::GetPipelineFilterGroupDifferences

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 465 · prototype

```
uint8 UHairCardGeneratorGroupSettings::GetPipelineFilterGroupDifferences() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250748)

<a id="sym-250847"></a>

## UHairCardGeneratorGroupSettings::ClearPipelineGeneratedFilterGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 466 · prototype

```
void UHairCardGeneratorGroupSettings::ClearPipelineGeneratedFilterGroup() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250749)

<a id="sym-250848"></a>

## UHairCardGeneratorGroupSettings::WritePipelineGeneratedFilterGroup

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 467 · prototype

```
void UHairCardGeneratorGroupSettings::WritePipelineGeneratedFilterGroup()
```

[Разбор связанной реализации](symbols-0251.md#sym-250750)

<a id="sym-250849"></a>

## UHairCardGeneratorGroupSettings::SetStrandStats

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Private/HairCardGeneratorPluginSettings.h, строка 469 · prototype

```
void UHairCardGeneratorGroupSettings::SetStrandStats()
```

[Разбор связанной реализации](symbols-0251.md#sym-250751)

<a id="sym-250850"></a>

## FHairCardGeneratorUtils::BuildGenerationSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Public/HairCardGeneratorEditorModule.h, строка 50 · prototype

```
bool FHairCardGeneratorUtils::BuildGenerationSettings(const bool bQuerySettings,UGroomAsset * GroomAsset,FHairGroupsCardsSourceDescription & CardsDesc,TObjectPtr<UHairCardGeneratorPluginSettings> & GenerationSettings,uint8 & GenerationFlags,uint8 & PipelineFlags,const FCardsGenerationAdvancedOptions & AdvancedOptions)
```

[Разбор связанной реализации](symbols-0251.md#sym-250612)

Комментарий исходника

```
Build the generation settings for a given grom asset and a cards description
```

<a id="sym-250851"></a>

## FHairCardGeneratorUtils::LoadGenerationSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Public/HairCardGeneratorEditorModule.h, строка 54 · prototype

```
bool FHairCardGeneratorUtils::LoadGenerationSettings(const TObjectPtr<UHairCardGeneratorPluginSettings> & GenerationSettings)
```

[Разбор связанной реализации](symbols-0251.md#sym-250613)

Комментарий исходника

```
Load the generation settings for a given grom asset and a cards description
```

<a id="sym-250852"></a>

## FHairCardGeneratorUtils::GenerateCardsClumps

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Public/HairCardGeneratorEditorModule.h, строка 57 · prototype

```
bool FHairCardGeneratorUtils::GenerateCardsClumps(const TObjectPtr<const UHairCardGeneratorPluginSettings> & GenerationSettings,const int32 FilterIndex,const uint8 GenFlags,FHairCardClumpData & OutClumpData)
```

[Разбор связанной реализации](symbols-0251.md#sym-250614)

Комментарий исходника

```
Generate the cards clumps based on the settings given a filter index
```

<a id="sym-250853"></a>

## FHairCardGeneratorUtils::GenerateCardsGeometry

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Public/HairCardGeneratorEditorModule.h, строка 60 · prototype

```
bool FHairCardGeneratorUtils::GenerateCardsGeometry(const TObjectPtr<const UHairCardGeneratorPluginSettings> & GenerationSettings,const int32 FilterIndex,const uint8 GenFlags,FHairCardGeomData & OutGeomData,FHairCardMeshData & OutMeshData,int32 & OutCardCount)
```

[Разбор связанной реализации](symbols-0251.md#sym-250615)

Комментарий исходника

```
Generate the cards geometry based on the settings given a filter index
```

<a id="sym-250854"></a>

## FHairCardGeneratorUtils::GenerateCardsTexturesClusters

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Public/HairCardGeneratorEditorModule.h, строка 63 · prototype

```
bool FHairCardGeneratorUtils::GenerateCardsTexturesClusters(const TObjectPtr<const UHairCardGeneratorPluginSettings> & GenerationSettings,const int32 FilterIndex,const uint8 GenFlags,FHairCardTextureClusterData & OutClusterData)
```

[Разбор связанной реализации](symbols-0251.md#sym-250616)

Комментарий исходника

```
Generate the cards texture clusters based on the settings given a filter index
```

<a id="sym-250855"></a>

## FHairCardGeneratorUtils::GenerateTexturesLayoutAndAtlases

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Public/HairCardGeneratorEditorModule.h, строка 67 · prototype

```
bool FHairCardGeneratorUtils::GenerateTexturesLayoutAndAtlases(const TObjectPtr<const UHairCardGeneratorPluginSettings> & GenerationSettings,const uint8 GenFlags,FHairCardAtlasLayoutData & OutLayoutData,FHairCardAtlasUVData & OutAtlasUVData)
```

[Разбор связанной реализации](symbols-0251.md#sym-250617)

Комментарий исходника

```
Generate the cards texture layout and atlases. OutLayoutData is populated from layout generation or loaded from disk.
 OutAtlasUVData is populated when layout is generated; empty when layout is skipped (only rendering reruns).
```

<a id="sym-250856"></a>

## FHairCardGeneratorUtils::RunCardsGeneration

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Public/HairCardGeneratorEditorModule.h, строка 70 · prototype

```
bool FHairCardGeneratorUtils::RunCardsGeneration(const TObjectPtr<UHairCardGeneratorPluginSettings> & GenerationSettings,const uint8 PipelineFlags,const FGeneratorFunction & PipelineFunction,const bool bCheckFlags=true)
```

[Разбор связанной реализации](symbols-0251.md#sym-250618)

Комментарий исходника

```
Run the cards generation function
```

<a id="sym-250857"></a>

## FHairCardGeneratorUtils::BuildCardsAssets

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Public/HairCardGeneratorEditorModule.h, строка 73 · prototype

```
bool FHairCardGeneratorUtils::BuildCardsAssets(UGroomAsset * NewGroomAsset,FHairGroupsCardsSourceDescription & CardsDesc,const TObjectPtr<UHairCardGeneratorPluginSettings> & GenerationSettings,const uint8 GenFlags)
```

[Разбор связанной реализации](symbols-0251.md#sym-250622)

Комментарий исходника

```
Build and save the cards assets to disk
```

<a id="sym-250858"></a>

## FHairCardGeneratorUtils::LoadGroomStrands

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Public/HairCardGeneratorEditorModule.h, строка 77 · prototype

```
bool FHairCardGeneratorUtils::LoadGroomStrands(const UGroomAsset * GroomAsset,const FBuilderFunction & BuilderFunction)
```

[Разбор связанной реализации](symbols-0251.md#sym-250621)

Комментарий исходника

```
Load the groom strands
```

<a id="sym-250859"></a>

## FHairCardGeneratorUtils::BuildCardsGroups

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Public/HairCardGeneratorEditorModule.h, строка 80 · prototype

```
void FHairCardGeneratorUtils::BuildCardsGroups(TObjectPtr<const UGroomAsset> GroomAsset,TArray<FName> & GroupNames,TArray<int32> & GroupCount)
```

[Разбор связанной реализации](symbols-0251.md#sym-250620)

Комментарий исходника

```
Build the cards group names
```

<a id="sym-250860"></a>

## FHairCardGeneratorEditorModule::StartupModule

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Public/HairCardGeneratorEditorModule.h, строка 88 · prototype

```
void FHairCardGeneratorEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0251.md#sym-250640)

Комментарий исходника

```
~ Begin IModuleInterface API
```

<a id="sym-250861"></a>

## FHairCardGeneratorEditorModule::ShutdownModule

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Public/HairCardGeneratorEditorModule.h, строка 89 · prototype

```
void FHairCardGeneratorEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0251.md#sym-250641)

<a id="sym-250862"></a>

## FHairCardGeneratorEditorModule::GenerateHairCardsForLOD

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Public/HairCardGeneratorEditorModule.h, строка 93 · prototype

```
bool FHairCardGeneratorEditorModule::GenerateHairCardsForLOD(UGroomAsset * Groom,FHairGroupsCardsSourceDescription & CardsDesc)
```

[Разбор связанной реализации](symbols-0251.md#sym-250642)

Комментарий исходника

```
~ Begin IHairCardGenerator API
```

<a id="sym-250863"></a>

## FHairCardGeneratorEditorModule::IsCompatibleSettings

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Public/HairCardGeneratorEditorModule.h, строка 94 · prototype

```
bool FHairCardGeneratorEditorModule::IsCompatibleSettings(UHairCardGenerationSettings * OldSettings)
```

[Разбор связанной реализации](symbols-0251.md#sym-250644)

<a id="sym-250864"></a>

## IHairCardGeneratorEditor::Get

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/Public/IHairCardGeneratorEditor.h, строка 12 · function

```
IHairCardGeneratorEditor & IHairCardGeneratorEditor::Get()
```

Границы Ctags · строки 12–15

```
14 Возвращает FModuleManager::LoadModuleChecked<IHairCardGeneratorEditor>("HairCardGeneratorEditor")
```

<a id="sym-250865"></a>

## UGenerateLODMeshesToolBuilder::CreateNewTool

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 42 · function

```
USingleSelectionMeshEditingTool * UGenerateLODMeshesToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 42–45

```
44 Возвращает NewObject<UGenerateLODMeshesTool>(SceneState.ToolManager)
```

<a id="sym-250866"></a>

## UGenerateLODMeshesToolProperties::UGenerateLODMeshesToolProperties

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 50 · function

```
UGenerateLODMeshesToolProperties::UGenerateLODMeshesToolProperties()
```

AST · строки 50–77

```
52 Записывает в GroupBoundaryConstraint значение EGroupBoundaryConstraint::Ignore
53 Записывает в MaterialBoundaryConstraint значение EMaterialBoundaryConstraint::Ignore
57 Объявляет — FLODLevelGenerateSettings LOD0;
58 Записывает в LOD0.SimplifierType значение ESimplifyType::UEStandard
59 Записывает в LOD0.TargetMode значение ESimplifyTargetType::VertexCount
60 Записывает в LOD0.TargetPercentage значение 50
61 Записывает в LOD0.TargetCount значение 500
62 Вызывает LODLevels.Add(LOD0)
64 Объявляет — FLODLevelGenerateSettings LOD1;
65 Записывает в LOD1.SimplifierType значение ESimplifyType::UEStandard
66 Записывает в LOD1.TargetMode значение ESimplifyTargetType::VertexCount
67 Записывает в LOD1.TargetPercentage значение 30
68 Записывает в LOD1.TargetCount значение 250
69 Вызывает LODLevels.Add(LOD1)
71 Объявляет — FLODLevelGenerateSettings LOD2;
72 Записывает в LOD2.SimplifierType значение ESimplifyType::UEStandard
73 Записывает в LOD2.TargetMode значение ESimplifyTargetType::VertexCount
74 Записывает в LOD2.TargetPercentage значение 15
75 Записывает в LOD2.TargetCount значение 150
76 Вызывает LODLevels.Add(LOD2)
```

<a id="sym-250867"></a>

## UGenerateLODMeshesTool::Setup

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 79 · function

```
void UGenerateLODMeshesTool::Setup()
```

AST · строки 79–138

```
81 Вызывает UInteractiveTool::Setup()
83 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Generate HairHelmet LODs"))
88 Ветка препроцессора — #if WITH_EDITOR
89   Объявляет — static const FText SlowTaskText = LOCTEXT("GenerateLODMeshesInit", "Building mesh simplification data...");
91   Объявляет — FScopedSlowTask SlowTask(3.0f, SlowTaskText);
92   Вызывает SlowTask.MakeDialog()
95   Объявляет — auto EnterProgressFrame = [&SlowTask](int Progress) { SlowTask.EnterProgressFrame((float)Progress); };
99   Ветка препроцессора — #else
100     Объявляет — auto EnterProgressFrame = [](int Progress) {};
102 Объявляет — const FMeshDescription* TargetMeshDescription = UE::ToolTarget::GetMeshDescription(Target);
103 Записывает в OriginalMeshDescription значение MakeShared<FMeshDescription, ESPMode::ThreadSafe>(*TargetMeshDescription)
104 Вызывает EnterProgressFrame(1)
107 Вызывает OriginalMeshDescription->BuildIndexers()
108 Записывает в OriginalMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>()
109 Объявляет — FMeshDescriptionToDynamicMesh Converter;
110 Вызывает Converter.Convert(TargetMeshDescription, *OriginalMesh)
111 Вызывает EnterProgressFrame(2)
112 Записывает в OriginalMeshSpatial значение MakeShared<FDynamicMeshAABBTree3, ESPMode::ThreadSafe>(OriginalMesh.Get(), true)
115 Записывает в WorldBounds значение FAxisAlignedBox3d(Cast<IPrimitiveComponentBackedTarget>(Target)->GetOwnerActor()->GetComponentsBoundingBox())
118 Записывает в SimplifyProperties значение NewObject<UGenerateLODMeshesToolProperties>(this)
119 Вызывает SimplifyProperties->RestoreProperties(this)
120 Вызывает AddToolPropertySource(SimplifyProperties)
122 Вызывает SimplifyProperties->WatchProperty(SimplifyProperties->TargetMode, [this](ESimplifyTargetType) { InvalidateAllPreviews(); })
123 Вызывает SimplifyProperties->WatchProperty(SimplifyProperties->SimplifierType, [this](ESimplifyType) { InvalidateAllPreviews(); })
124 Вызывает SimplifyProperties->WatchProperty(SimplifyProperties->TargetPercentage, [this](int32) { InvalidateAllPreviews(); })
125 Вызывает SimplifyProperties->WatchProperty(SimplifyProperties->TargetEdgeLength, [this](int32) { InvalidateAllPreviews(); })
126 Вызывает SimplifyProperties->WatchProperty(SimplifyProperties->TargetCount, [this](int32) { InvalidateAllPreviews(); })
127 Вызывает SimplifyProperties->WatchProperty(SimplifyProperties->bDiscardAttributes, [this](bool) { InvalidateAllPreviews(); })
128 Вызывает SimplifyProperties->WatchProperty(SimplifyProperties->bReproject, [this](bool) { InvalidateAllPreviews(); })
130 Вызывает SimplifyProperties->WatchProperty(SimplifyProperties->bShowGroupColors, [this](bool bNewValue) { UpdateVisualization(); })
132 Вызывает SimplifyProperties->WatchProperty(SimplifyProperties->bShowWireframe, [this](bool bNewValue) { UpdateVisualization(); })
135 Вызывает UpdateNumPreviews()
137 Вызывает UpdateVisualization()
```

<a id="sym-250868"></a>

## UGenerateLODMeshesTool::Setup::__anon1fd28f730102

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 96 · function

```
UGenerateLODMeshesTool::Setup::__anon1fd28f730102(int Progress)
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [&SlowTask]
97 Вызывает SlowTask.EnterProgressFrame((float)Progress)
```

<a id="sym-250869"></a>

## UGenerateLODMeshesTool::Setup::__anon1fd28f730202

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 122 · function

```
UGenerateLODMeshesTool::Setup::__anon1fd28f730202(ESimplifyTargetType)
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — [this]
122 Вызывает InvalidateAllPreviews()
```

<a id="sym-250870"></a>

## UGenerateLODMeshesTool::Setup::__anon1fd28f730302

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 123 · function

```
UGenerateLODMeshesTool::Setup::__anon1fd28f730302(ESimplifyType)
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — [this]
123 Вызывает InvalidateAllPreviews()
```

<a id="sym-250871"></a>

## UGenerateLODMeshesTool::Setup::__anon1fd28f730402

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 124 · function

```
UGenerateLODMeshesTool::Setup::__anon1fd28f730402(int32)
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — [this]
124 Вызывает InvalidateAllPreviews()
```

<a id="sym-250872"></a>

## UGenerateLODMeshesTool::Setup::__anon1fd28f730502

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 125 · function

```
UGenerateLODMeshesTool::Setup::__anon1fd28f730502(int32)
```

Лямбда AST · строки 125–125

```
125 Захват лямбды — [this]
125 Вызывает InvalidateAllPreviews()
```

<a id="sym-250873"></a>

## UGenerateLODMeshesTool::Setup::__anon1fd28f730602

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 126 · function

```
UGenerateLODMeshesTool::Setup::__anon1fd28f730602(int32)
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [this]
126 Вызывает InvalidateAllPreviews()
```

<a id="sym-250874"></a>

## UGenerateLODMeshesTool::Setup::__anon1fd28f730702

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 127 · function

```
UGenerateLODMeshesTool::Setup::__anon1fd28f730702(bool)
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — [this]
127 Вызывает InvalidateAllPreviews()
```

<a id="sym-250875"></a>

## UGenerateLODMeshesTool::Setup::__anon1fd28f730802

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 128 · function

```
UGenerateLODMeshesTool::Setup::__anon1fd28f730802(bool)
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — [this]
128 Вызывает InvalidateAllPreviews()
```

<a id="sym-250876"></a>

## UGenerateLODMeshesTool::Setup::__anon1fd28f730902

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 131 · function

```
UGenerateLODMeshesTool::Setup::__anon1fd28f730902(bool bNewValue)
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — [this]
131 Вызывает UpdateVisualization()
```

<a id="sym-250877"></a>

## UGenerateLODMeshesTool::Setup::__anon1fd28f730a02

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 133 · function

```
UGenerateLODMeshesTool::Setup::__anon1fd28f730a02(bool bNewValue)
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [this]
133 Вызывает UpdateVisualization()
```

<a id="sym-250878"></a>

## UGenerateLODMeshesTool::OnShutdown

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 141 · function

```
void UGenerateLODMeshesTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 141–157

```
143 Вызывает SimplifyProperties->SaveProperties(this)
144 Вызывает Cast<IPrimitiveComponentBackedTarget>(Target)->SetOwnerVisibility(true)
146 Если (ShutdownType == EToolShutdownType::Accept)
148   Вызывает GenerateAssets()
150 Иначе
152   Перебор — for (UMeshOpPreviewWithBackgroundCompute* Preview : Previews)
154     Вызывает Preview->Shutdown()
```

<a id="sym-250879"></a>

## UGenerateLODMeshesTool::OnTick

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 160 · function

```
void UGenerateLODMeshesTool::OnTick(float DeltaTime)
```

AST · строки 160–178

```
163 Цикл — for (int32 k = 0; k < CachedLODLevels.Num() && k < SimplifyProperties->LODLevels.Num(); ++k)
165   Если (CachedLODLevels[k] != SimplifyProperties->LODLevels[k])
167     Записывает в CachedLODLevels[k] значение SimplifyProperties->LODLevels[k]
168     Записывает в PreviewFactories[k]->LODSettings значение SimplifyProperties->LODLevels[k]
169     Вызывает Previews[k]->InvalidateResult()
174 Перебор — for (UMeshOpPreviewWithBackgroundCompute* Preview : Previews)
176   Вызывает Preview->Tick(DeltaTime)
```

<a id="sym-250880"></a>

## UGenerateLODMeshesTool::UpdateNumPreviews

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 181 · function

```
void UGenerateLODMeshesTool::UpdateNumPreviews()
```

AST · строки 181–232

```
183 Объявляет — int32 NumPreviews = SimplifyProperties->LODLevels.Num();
184 Объявляет — int32 CurNumPreviews = Previews.Num();
186 Вызывает check(CurNumPreviews < NumPreviews)
188 Объявляет — FTransform OrigTransform = Cast<IPrimitiveComponentBackedTarget>(Target)->GetWorldTransform();
189 Объявляет — FVector WorldShift = (FVector)((WorldBounds.Width() * 1.1) * FVector3d::UnitX());
191 Цикл — for (int32 k = CurNumPreviews; k < NumPreviews; ++k)
193   Объявляет — TUniquePtr<FGenerateLODOperatorFactory> Factory = MakeUnique<FGenerateLODOperatorFactory>();
194   Записывает в Factory->ParentTool значение this
196   Объявляет — UMeshOpPreviewWithBackgroundCompute* NewPreview = NewObject<UMeshOpPreviewWithBackgroundCompute>(this);
197   Вызывает NewPreview->Setup(GetTargetWorld(), Factory.Get())
199   Объявляет — FComponentMaterialSet MaterialSet;
200   Вызывает Cast<IMaterialProvider>(Target)->GetMaterialSet(MaterialSet)
201   Вызывает NewPreview->ConfigureMaterials(MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()) )
205   Вызывает NewPreview->PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
206   Вызывает NewPreview->PreviewMesh->UpdatePreview(OriginalMesh.Get())
208   Объявляет — FTransform UseTransform = OrigTransform;
209   Вызывает UseTransform.AddToTranslation( (float)(k+1)*WorldShift )
210   Вызывает NewPreview->PreviewMesh->SetTransform(UseTransform)
212   Записывает в Factory->UseTransform значение UseTransform
214   Вызывает Previews.Add(NewPreview)
215   Вызывает PreviewFactories.Add(MoveTemp(Factory))
217   Вызывает NewPreview->OnMeshUpdated.AddLambda([this](UMeshOpPreviewWithBackgroundCompute* Compute) { OnPreviewUpdated(Compute); })
223 Цикл — for (int32 k = 0; k < Previews.Num(); ++k)
225   Записывает в PreviewFactories[k]->LODSettings значение SimplifyProperties->LODLevels[k]
228 Вызывает CachedLODLevels.Reset()
229 Вызывает CachedLODLevels.SetNum(Previews.Num())
231 Вызывает InvalidateAllPreviews()
```

<a id="sym-250881"></a>

## UGenerateLODMeshesTool::UpdateNumPreviews::__anon1fd28f730b02

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 218 · function

```
UGenerateLODMeshesTool::UpdateNumPreviews::__anon1fd28f730b02(UMeshOpPreviewWithBackgroundCompute* Compute)
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [this]
219 Вызывает OnPreviewUpdated(Compute)
```

<a id="sym-250882"></a>

## UGenerateLODMeshesTool::InvalidateAllPreviews

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 235 · function

```
void UGenerateLODMeshesTool::InvalidateAllPreviews()
```

AST · строки 235–242

```
238 Цикл — for (int32 k = 0; k < Previews.Num(); ++k)
240   Записывает в CachedLODLevels[k] значение FLODLevelGenerateSettings()
```

<a id="sym-250883"></a>

## UGenerateLODMeshesTool::OnPreviewUpdated

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 245 · function

```
void UGenerateLODMeshesTool::OnPreviewUpdated(UMeshOpPreviewWithBackgroundCompute * PreviewCompute)
```

AST · строки 245–261

```
247 Цикл — for (int32 k = 0; k < Previews.Num(); ++k)
249   Если (Previews[k] == PreviewCompute)
251     Объявляет — const FDynamicMesh3* Mesh = Previews[k]->PreviewMesh->GetMesh();
252     Объявляет — const FDynamicMeshUVOverlay* UVLayer = Mesh->Attributes()->GetUVLayer(0);
254     Объявляет — FLODLevelGenerateSettings& GenerateSettings = SimplifyProperties->LODLevels[k];
255     Записывает в GenerateSettings.Result значение FString::Printf(TEXT("V:%d  T:%d  U:%d"), Mesh->VertexCount(), Mesh->TriangleCount(), UVLayer->ElementCount())
258     Завершает вызов без значения
```

<a id="sym-250884"></a>

## FGenerateLODOperatorFactory::MakeNewOperator

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 264 · function

```
TUniquePtr<UE::Geometry::FDynamicMeshOperator> FGenerateLODOperatorFactory::MakeNewOperator()
```

AST · строки 264–295

```
266 Объявляет — TUniquePtr<UE::Geometry::FSimplifyMeshOp> Op = MakeUnique<UE::Geometry::FSimplifyMeshOp>();
268 Объявляет — UGenerateLODMeshesToolProperties* SimplifyProperties = ParentTool->SimplifyProperties;
270 Записывает в Op->SimplifierType значение LODSettings.SimplifierType
271 Записывает в Op->TargetMode значение LODSettings.TargetMode
272 Записывает в Op->TargetCount значение LODSettings.TargetCount
273 Записывает в Op->TargetPercentage значение LODSettings.TargetPercentage
274 Записывает в Op->bReproject значение LODSettings.bReproject
276 Записывает в Op->TargetEdgeLength значение SimplifyProperties->TargetEdgeLength
277 Записывает в Op->bDiscardAttributes значение SimplifyProperties->bDiscardAttributes
278 Записывает в Op->bPreventNormalFlips значение SimplifyProperties->bPreventNormalFlips
279 Записывает в Op->bPreserveSharpEdges значение SimplifyProperties->bPreserveSharpEdges
280 Записывает в Op->bAllowSeamCollapse значение !SimplifyProperties->bPreserveSharpEdges
281 Записывает в Op->MeshBoundaryConstraint значение (EEdgeRefineFlags)SimplifyProperties->MeshBoundaryConstraint
282 Записывает в Op->GroupBoundaryConstraint значение (EEdgeRefineFlags)SimplifyProperties->GroupBoundaryConstraint
283 Записывает в Op->MaterialBoundaryConstraint значение (EEdgeRefineFlags)SimplifyProperties->MaterialBoundaryConstraint
284 Объявляет — FTransform LocalToWorld = this->UseTransform;
285 Вызывает Op->SetTransform(LocalToWorld)
287 Записывает в Op->OriginalMeshDescription значение ParentTool->OriginalMeshDescription
288 Записывает в Op->OriginalMesh значение ParentTool->OriginalMesh
289 Записывает в Op->OriginalMeshSpatial значение ParentTool->OriginalMeshSpatial
291 Объявляет — IMeshReductionManagerModule& MeshReductionModule = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface");
292 Записывает в Op->MeshReduction значение MeshReductionModule.GetStaticMeshReductionInterface()
294 Возвращает Op
```

<a id="sym-250885"></a>

## UGenerateLODMeshesTool::Render

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 299 · function

```
void UGenerateLODMeshesTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 299–322

```
300 Пустое тело функции.
```

<a id="sym-250886"></a>

## UGenerateLODMeshesTool::UpdateVisualization

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 326 · function

```
void UGenerateLODMeshesTool::UpdateVisualization()
```

AST · строки 326–358

```
328 Объявляет — IMaterialProvider* TargetMaterial = Cast<IMaterialProvider>(Target);
329 Объявляет — FComponentMaterialSet MaterialSet;
330 Вызывает TargetMaterial->GetMaterialSet(MaterialSet)
332 Перебор — for (UMeshOpPreviewWithBackgroundCompute* Preview : Previews)
334   Вызывает Preview->PreviewMesh->EnableWireframe(SimplifyProperties->bShowWireframe)
336   Вызывает Preview->ConfigureMaterials(MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()))
```

<a id="sym-250887"></a>

## UGenerateLODMeshesTool::CanAccept

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 360 · function

```
bool UGenerateLODMeshesTool::CanAccept() const
```

AST · строки 360–370

```
362 Перебор — for (UMeshOpPreviewWithBackgroundCompute* Preview : Previews)
364   Если (!Preview->HaveValidResult())
366     Возвращает false
369 Возвращает Super::CanAccept()
```

<a id="sym-250888"></a>

## UGenerateLODMeshesTool::GenerateAssets

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GenerateLODMeshesTool.cpp, строка 372 · function

```
void UGenerateLODMeshesTool::GenerateAssets()
```

AST · строки 372–410

```
374 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("GenerateLODMeshesToolTransactionName", "Simplify Mesh"))
376 Объявляет — IPrimitiveComponentBackedTarget* TargetComponent = Cast<IPrimitiveComponentBackedTarget>(Target);
377 Объявляет — FTransform Transform = TargetComponent->GetWorldTransform();
379 Объявляет — int32 NumLODs = Previews.Num();
380 Цикл — for (int32 k = 0; k < NumLODs; ++k)
382   Объявляет — UMeshOpPreviewWithBackgroundCompute* Preview = Previews[k];
384   Объявляет — FDynamicMeshOpResult OpResult = Preview->Shutdown();
385   Если (OpResult.Mesh->TriangleCount() == 0)
387     Переходит к следующей итерации — continue;
390   Объявляет — FComponentMaterialSet MaterialSet;
391   Вызывает Cast<IMaterialProvider>(Target)->GetMaterialSet(MaterialSet)
393   Объявляет — FString BaseName = UE::Modeling::GetComponentAssetBaseName(TargetComponent->GetOwnerComponent());
394   Объявляет — FString Name = FString::Printf( TEXT("%s_LOD%d"), *BaseName, (SimplifyProperties->NameIndexBase+k) );
396   Объявляет — FCreateMeshObjectParams NewMeshObjectParams;
397   Записывает в NewMeshObjectParams.TargetWorld значение GetTargetWorld()
398   Записывает в NewMeshObjectParams.Transform значение Transform
399   Записывает в NewMeshObjectParams.BaseName значение Name
400   Записывает в NewMeshObjectParams.Materials значение MaterialSet.Materials
401   Вызывает NewMeshObjectParams.SetMesh(OpResult.Mesh.Get())
402   Объявляет — FCreateMeshObjectResult Result = UE::Modeling::CreateMeshObject(GetToolManager(), MoveTemp(NewMeshObjectParams));
403   Если (Result.IsOK() && Result.NewActor != nullptr)
405     Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), Result.NewActor)
409 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-250889"></a>

## UGroomCardsEditorToolBuilder::CreateNewTool

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 43 · function

```
UMeshSurfacePointTool * UGroomCardsEditorToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 43–48

```
45 Объявляет — UGroomCardsEditorTool* NewTool = NewObject<UGroomCardsEditorTool>(SceneState.ToolManager);
46 Вызывает NewTool->SetWorld(SceneState.World)
47 Возвращает NewTool
```

<a id="sym-250890"></a>

## UEditGroomCardsToolActionPropertySet::PostAction

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 51 · function

```
void UEditGroomCardsToolActionPropertySet::PostAction(EEditGroomCardsToolActions Action)
```

AST · строки 51–57

```
53 Если (ParentTool.IsValid())
55   Вызывает ParentTool->RequestAction(Action)
```

<a id="sym-250891"></a>

## UGroomCardsEditorTool::UGroomCardsEditorTool

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 64 · function

```
UGroomCardsEditorTool::UGroomCardsEditorTool()
```

AST · строки 64–67

```
66 Вызывает SetToolDisplayName(LOCTEXT("GroomCardsEditorToolName", "Groom to Mesh"))
```

<a id="sym-250892"></a>

## UGroomCardsEditorTool::Setup

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 72 · function

```
void UGroomCardsEditorTool::Setup()
```

AST · строки 72–165

```
74 Вызывает UMeshSurfacePointTool::Setup()
76 Записывает в PreviewMesh значение NewObject<UPreviewMesh>(this)
77 Записывает в PreviewMesh->bBuildSpatialDataStructure значение true
78 Вызывает PreviewMesh->CreateInWorld(TargetWorld, FTransform::Identity)
79 Вызывает PreviewMesh->SetTransform((FTransform)UE::ToolTarget::GetLocalToWorldTransform(Target))
81 Записывает в MeshMaterial значение ToolSetupUtil::GetDefaultSculptMaterial(GetToolManager())
82 Записывает в UVMaterial значение ToolSetupUtil::GetUVCheckerboardMaterial(50.0)
83 Вызывает PreviewMesh->SetMaterial(MeshMaterial)
88 Записывает в CardMeshSelectionMechanic значение NewObject<UPolygonSelectionMechanic>(this)
89 Записывает в CardMeshSelectionMechanic->bAddSelectionFilterPropertiesToParentTool значение false
90 Вызывает CardMeshSelectionMechanic->Setup(this)
91 Вызывает CardMeshSelectionMechanic->OnSelectionChanged.AddUObject(this, &UGroomCardsEditorTool::OnSelectionModifiedEvent)
92 Записывает в CardMeshSelectionMechanic->PolyEdgesRenderer.LineThickness значение 1.0
93 Вызывает CardMeshSelectionMechanic->DisableBehaviors(this)
96 Объявляет — UMaterialInterface* SelectionMaterial = ToolSetupUtil::GetSelectionMaterial(FLinearColor(0.9f, 0.1f, 0.1f), GetToolManager());
97 Если (SelectionMaterial != nullptr)
99   Вызывает PreviewMesh->SetSecondaryRenderMaterial(SelectionMaterial)
103 Вызывает PreviewMesh->EnableSecondaryTriangleBuffers( [this](const FDynamicMesh3* Mesh, int32 TriangleID) { return CardMeshSelectionMechanic->GetActiveSelection().IsSelectedTriangle(Mesh, Topology.Get(), TriangleID); })
110 Записывает в PreviewGeom значение NewObject<UPreviewGeometry>(this)
111 Вызывает PreviewGeom->CreateInWorld(TargetWorld, FTransform::Identity)
112 Вызывает PreviewGeom->GetActor()->SetActorTransform((FTransform)UE::ToolTarget::GetLocalToWorldTransform(Target))
114 Вызывает UE::ToolTarget::HideSourceObject(Target)
116 Записывает в ControlPointsMechanic значение NewObject<USpaceCurveDeformationMechanic>(this)
117 Вызывает ControlPointsMechanic->Setup(this)
118 Вызывает ControlPointsMechanic->SetWorld(TargetWorld)
119 Вызывает ControlPointsMechanic->OnPointsChanged.AddLambda([this]() { bCurveUpdatePending = true; })
126 Объявляет — USingleClickInputBehavior* ClickBehavior = NewObject<USingleClickInputBehavior>();
127 Вызывает ClickBehavior->Initialize(this)
128 Вызывает AddInputBehavior(ClickBehavior)
131 Вызывает ClickBehavior->SetDefaultPriority(ControlPointsMechanic->ClickBehavior->GetPriority().MakeLower())
133 Вызывает ControlPointsMechanic->ClickBehavior->SetDefaultPriority(FInputCapturePriority(50))
134 Вызывает ControlPointsMechanic->HoverBehavior->SetDefaultPriority(FInputCapturePriority(50))
137 Записывает в InfoProperties значение NewObject<UGroomCardsInfoToolProperties>(this)
138 Вызывает InfoProperties->RestoreProperties(this)
139 Вызывает AddToolPropertySource(InfoProperties)
141 Вызывает ControlPointsMechanic->TransformProperties->RestoreProperties(this)
142 Вызывает AddToolPropertySource(ControlPointsMechanic->TransformProperties)
144 Записывает в SelectActions значение NewObject<USelectGroomCardsToolActions>()
145 Вызывает SelectActions->Initialize(this)
146 Вызывает AddToolPropertySource(SelectActions)
148 Записывает в EditActions значение NewObject<UEditGroomCardsToolActions>()
149 Вызывает EditActions->Initialize(this)
150 Вызывает AddToolPropertySource(EditActions)
152 Записывает в bSetupValid значение false
153 Записывает в bVisualizationChanged значение true
154 Записывает в PendingAction значение EEditGroomCardsToolActions::NoAction
156 Вызывает InitializeMesh()
157 Записывает в bSetupValid значение true
159 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Edit Groom Cards"), EToolMessageLevel::UserNotification)
163 Записывает в OnPreviewMeshChangedHandle значение PreviewMesh->GetOnMeshChanged().Add( FSimpleMulticastDelegate::FDelegate::CreateUObject(this, &UGroomCardsEditorTool::OnPreviewMeshChanged))
```

<a id="sym-250893"></a>

## UGroomCardsEditorTool::Setup::__anonf70d979c0102

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 105 · function

```
UGroomCardsEditorTool::Setup::__anonf70d979c0102(const FDynamicMesh3* Mesh, int32 TriangleID)
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [this]
106 Возвращает CardMeshSelectionMechanic->GetActiveSelection().IsSelectedTriangle(Mesh, Topology.Get(), TriangleID)
```

<a id="sym-250894"></a>

## UGroomCardsEditorTool::Setup::__anonf70d979c0202

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 120 · function

```
UGroomCardsEditorTool::Setup::__anonf70d979c0202()
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — [this]
121 Записывает в bCurveUpdatePending значение true
```

<a id="sym-250895"></a>

## UGroomCardsEditorTool::Shutdown

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 168 · function

```
void UGroomCardsEditorTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 168–196

```
170 Вызывает UMeshSurfacePointTool::Shutdown(ShutdownType)
172 Вызывает CardMeshSelectionMechanic->Shutdown()
174 Вызывает ControlPointsMechanic->TransformProperties->SaveProperties(this)
175 Вызывает ControlPointsMechanic->Shutdown()
177 Вызывает PreviewMesh->GetOnMeshChanged().Remove(OnPreviewMeshChangedHandle)
179 Если (ShutdownType == EToolShutdownType::Accept)
181   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("CardsMeshApplyEditChange", "Update Cards Mesh"))
182   Вызывает PreviewMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { UE::ToolTarget::CommitDynamicMeshUpdate(Target, ReadMesh, false); })
186   Вызывает GetToolManager()->EndUndoTransaction()
189 Вызывает PreviewMesh->Disconnect()
190 Записывает в PreviewMesh значение nullptr
192 Вызывает PreviewGeom->Disconnect()
193 Записывает в PreviewGeom значение nullptr
195 Вызывает UE::ToolTarget::ShowSourceObject(Target)
```

<a id="sym-250896"></a>

## UGroomCardsEditorTool::Shutdown::__anonf70d979c0302

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 183 · function

```
UGroomCardsEditorTool::Shutdown::__anonf70d979c0302(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — [&]
184 Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, ReadMesh, false)
```

<a id="sym-250897"></a>

## UGroomCardsEditorTool::OnTick

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 199 · function

```
void UGroomCardsEditorTool::OnTick(float DeltaTime)
```

AST · строки 199–279

```
201 Если (PendingAction != EEditGroomCardsToolActions::NoAction)
203   Если (PendingAction == EEditGroomCardsToolActions::Delete)
205     Вызывает ApplyDeleteAction()
207   Иначе
207     Если (PendingAction == EEditGroomCardsToolActions::SelectionClear)
209       Если (ControlPointsMechanic)
211         Вызывает ControlPointsMechanic->SelectionClear()
214     Иначе
214       Если (PendingAction == EEditGroomCardsToolActions::SelectionFill)
216         Если (ControlPointsMechanic)
218           Вызывает ControlPointsMechanic->SelectionFill()
221       Иначе
221         Если (PendingAction == EEditGroomCardsToolActions::SelectionAddNext)
223           Если (ControlPointsMechanic)
225             Вызывает ControlPointsMechanic->SelectionGrowToNext()
228         Иначе
228           Если (PendingAction == EEditGroomCardsToolActions::SelectionAddPrevious)
230             Если (ControlPointsMechanic)
232               Вызывает ControlPointsMechanic->SelectionGrowToPrev()
235           Иначе
235             Если (PendingAction == EEditGroomCardsToolActions::SelectionAddToEnd)
237               Если (ControlPointsMechanic)
239                 Вызывает ControlPointsMechanic->SelectionGrowToEnd()
242             Иначе
242               Если (PendingAction == EEditGroomCardsToolActions::SelectionAddToStart)
244                 Если (ControlPointsMechanic)
246                   Вызывает ControlPointsMechanic->SelectionGrowToStart()
249   Записывает в PendingAction значение EEditGroomCardsToolActions::NoAction
252 Если (bVisualizationChanged)
255   Записывает в bVisualizationChanged значение false
259 Если (bSelectionStateDirty)
261   Объявляет — UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(PreviewMesh->GetRootComponent());
262   Если (DynamicMeshComponent)
264     Вызывает DynamicMeshComponent->FastNotifySecondaryTrianglesChanged()
266   Записывает в bSelectionStateDirty значение false
269 Если (bCurveUpdatePending)
271   Вызывает UpdateOnCurveEdit()
272   Записывает в bCurveUpdatePending значение false
275 Если (ControlPointsMechanic)
277   Вызывает ControlPointsMechanic->Tick(DeltaTime)
```

<a id="sym-250898"></a>

## UGroomCardsEditorTool::HasAccept

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 284 · function

```
bool UGroomCardsEditorTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 284–287

```
286 Возвращает true
```

<a id="sym-250899"></a>

## UGroomCardsEditorTool::CanAccept

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 289 · function

```
bool UGroomCardsEditorTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 289–292

```
291 Возвращает true
```

<a id="sym-250900"></a>

## UGroomCardsEditorTool::HitTest

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 300 · function

```
bool UGroomCardsEditorTool::HitTest(const FRay & WorldRay,FHitResult & OutHit)
```

Возвращает результат CardMeshSelectionMechanic->TopologyHitTest с аргументами WorldRay, OutHit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает CardMeshSelectionMechanic->TopologyHitTest(WorldRay, OutHit)
```

<a id="sym-250901"></a>

## UGroomCardsEditorTool::IsHitByClick

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 307 · function

```
FInputRayHit UGroomCardsEditorTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 307–317

```
309 Объявляет — FHitResult OutHit;
310 Если (HitTest(ClickPos.WorldRay, OutHit))
312   Возвращает FInputRayHit(OutHit.Distance)
316 Возвращает FInputRayHit(TNumericLimits<float>::Max())
```

<a id="sym-250902"></a>

## UGroomCardsEditorTool::CanBeginClickDragSequence

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 325 · function

```
FInputRayHit UGroomCardsEditorTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

Возвращает результат FInputRayHit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает FInputRayHit()
```

<a id="sym-250903"></a>

## UGroomCardsEditorTool::OnBeginDrag

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 330 · function

```
void UGroomCardsEditorTool::OnBeginDrag(const FRay & WorldRay)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 330–333

```
332 Вызывает check(false)
```

<a id="sym-250904"></a>

## UGroomCardsEditorTool::OnUpdateDrag

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 335 · function

```
void UGroomCardsEditorTool::OnUpdateDrag(const FRay & Ray)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 335–338

```
337 Вызывает check(false)
```

<a id="sym-250905"></a>

## UGroomCardsEditorTool::OnEndDrag

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 340 · function

```
void UGroomCardsEditorTool::OnEndDrag(const FRay & Ray)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 340–343

```
342 Вызывает check(false)
```

<a id="sym-250906"></a>

## UGroomCardsEditorTool::OnCancelDrag

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 345 · function

```
void UGroomCardsEditorTool::OnCancelDrag()
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 345–348

```
347 Вызывает check(false)
```

<a id="sym-250907"></a>

## UGroomCardsEditorTool::OnUpdateHover

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 351 · function

```
bool UGroomCardsEditorTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 351–358

```
355 Вызывает CardMeshSelectionMechanic->UpdateHighlight(DevicePos.WorldRay)
357 Возвращает true
```

<a id="sym-250908"></a>

## UGroomCardsEditorTool::OnEndHover

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 360 · function

```
void UGroomCardsEditorTool::OnEndHover()
```

Передаёт управление CardMeshSelectionMechanic->ClearHighlight без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 360–363

```
362 Вызывает CardMeshSelectionMechanic->ClearHighlight()
```

<a id="sym-250909"></a>

## FEditableGroomCardSet::Initialize

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 379 · function

```
void FEditableGroomCardSet::Initialize(const FMeshDescription * MeshDescripIn)
```

AST · строки 379–390

```
381 Записывает в FullCardMesh значение MakeShared<FDynamicMesh3>()
382 Вызывает FullCardMesh->EnableTriangleGroups(0)
383 Вызывает FullCardMesh->EnableAttributes()
385 Записывает в CardStrips значение MakeShared<UE::GroomQueries::FMeshCardStripSet>()
387 Вызывает UE::GroomQueries::ExtractAllHairCards(MeshDescripIn, *FullCardMesh, *CardStrips)
388 Вызывает UE::GroomQueries::ExtractCardQuads(*FullCardMesh, *CardStrips)
389 Вызывает UE::GroomQueries::ExtractCardCurves(*FullCardMesh, *CardStrips)
```

<a id="sym-250910"></a>

## FGroomCardEdit::InitializeEncoding

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 415 · function

```
void FGroomCardEdit::InitializeEncoding(const FDynamicMesh3 * Mesh)
```

AST · строки 415–427

```
417 Объявляет — int32 NumCurveVerts = InitialCard.CardCurve.Num();
418 Вызывает CurveMeshVertices.SetNum(NumCurveVerts)
419 Цикл — for ( int32 k = 0; k < NumCurveVerts; ++k )
421   Объявляет — FCardCurvePointInfo VertInfo;
422   Записывает в VertInfo.Vertices значение InitialCard.GetCurvePointVertices(k)
423   Записывает в VertInfo.LocalPoints[0] значение InitialFrames[k].ToFramePoint(Mesh->GetVertex(VertInfo.Vertices.A))
424   Записывает в VertInfo.LocalPoints[1] значение InitialFrames[k].ToFramePoint(Mesh->GetVertex(VertInfo.Vertices.B))
425   Записывает в CurveMeshVertices[k] значение VertInfo
```

<a id="sym-250911"></a>

## FGroomCardEdit::UpdateFromEditedFrames

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 429 · function

```
void FGroomCardEdit::UpdateFromEditedFrames(FDynamicMesh3 & Mesh,FMeshVertexChangeBuilder * Tracker)
```

AST · строки 429–451

```
431 Объявляет — int32 NumCurveVerts = InitialCard.CardCurve.Num();
432 Цикл — for (int32 k = 0; k < NumCurveVerts; ++k)
434   Цикл — for (int32 j = 0; j < 2; ++j)
436     Объявляет — int32 VertIndex = CurveMeshVertices[k].Vertices[j];
437     Объявляет — FVector3d LocalPoint = CurveMeshVertices[k].LocalPoints[j];
438     Объявляет — FVector3d MeshPoint = EditedFrames[k].FromFramePoint(LocalPoint);
439     Если (Tracker)
441       Вызывает Tracker->SaveVertexInitial(&Mesh, VertIndex)
443     Вызывает Mesh.SetVertex(VertIndex, MeshPoint)
446   Записывает в EditedCard.CardCurve[k] значение EditedFrames[k].Origin
447   Записывает в EditedCard.CardCurveFrames[k] значение EditedFrames[k]
```

<a id="sym-250912"></a>

## FGroomCardEditChange::Apply

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 462 · function

```
void FGroomCardEditChange::Apply(UObject * Object)
```

AST · строки 462–465

```
464 Вызывает Cast<UGroomCardsEditorTool>(Object)->ApplyGroomCardEdit(Edit, false)
```

<a id="sym-250913"></a>

## FGroomCardEditChange::Revert

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 467 · function

```
void FGroomCardEditChange::Revert(UObject * Object)
```

AST · строки 467–470

```
469 Вызывает Cast<UGroomCardsEditorTool>(Object)->ApplyGroomCardEdit(Edit, true)
```

<a id="sym-250914"></a>

## UGroomCardsEditorTool::OnClicked

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 478 · function

```
void UGroomCardsEditorTool::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 478–509

```
481 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("CardsEditSelectionChange", "Selection"))
483 Вызывает CardMeshSelectionMechanic->BeginChange()
484 Объявляет — FVector3d LocalHitPosition, LocalHitNormal;
485 Объявляет — bool bSelectionModified = CardMeshSelectionMechanic->UpdateSelection(ClickPos.WorldRay, LocalHitPosition, LocalHitNormal);
486 Вызывает CardMeshSelectionMechanic->EndChangeAndEmitIfModified()
488 Если (bSelectionModified)
491   Вызывает CompleteActiveCardEditAndEmitChanges()
494   Объявляет — const FGroupTopologySelection& CurSelection = CardMeshSelectionMechanic->GetActiveSelection();
495   Если (CurSelection.SelectedGroupIDs.Num() == 1)
497     Если (const int32* SelectedCardGroupID = CurSelection.SelectedGroupIDs.FindArbitraryElement())
499       Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<FBeginGroomCardsEditChange>(*SelectedCardGroupID), LOCTEXT("BeginCardEditChange", "BeginCardEdit"))
502       Вызывает BeginCardEdit(*SelectedCardGroupID)
508 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-250915"></a>

## UGroomCardsEditorTool::CompleteActiveCardEditAndEmitChanges

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 514 · function

```
void UGroomCardsEditorTool::CompleteActiveCardEditAndEmitChanges()
```

AST · строки 514–542

```
517 Если (ActiveCardEdit)
521   Вызывает ControlPointsMechanic->ClearSelection()
523   Объявляет — TUniquePtr<FEndGroomCardsEditChange> EndCardEditChange = MakeUnique<FEndGroomCardsEditChange>();
524   Записывает в EndCardEditChange->CardEdit значение MakePimpl<FGroomCardEdit>()
525   Записывает в *(EndCardEditChange->CardEdit) значение *ActiveCardEdit
526   Вызывает GetToolManager()->EmitObjectChange(this, MoveTemp(EndCardEditChange), LOCTEXT("EndCardEditChange", "EndCardEdit"))
529   Если (bActiveCardEditUpdated)
532     Вызывает PreviewMesh->ForceRebuildSpatial()
534     Объявляет — TUniquePtr<FGroomCardEditChange> CardSetUpdateChange = MakeUnique<FGroomCardEditChange>();
535     Записывает в CardSetUpdateChange->Edit значение *ActiveCardEdit
536     Вызывает CardSetUpdateChange->Apply(this)
537     Вызывает GetToolManager()->EmitObjectChange(this, MoveTemp(CardSetUpdateChange), LOCTEXT("CardSetUpdateChange", "UpdateCardSet"))
540   Вызывает EndCardEdit()
```

<a id="sym-250916"></a>

## UGroomCardsEditorTool::BeginCardEdit

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 547 · function

```
void UGroomCardsEditorTool::BeginCardEdit(int32 CardGroupID)
```

AST · строки 547–579

```
549 Объявляет — const UE::GroomQueries::FMeshCardStrip& CardStrip = EditableCardSet->CardStrips->FindStripForGroup(CardGroupID);
551 Объявляет — FTransformSRT3d Transform(PreviewMesh->GetTransform());
552 Вызывает check(FMathd::Abs(Transform.TransformVector(UE::Geometry::Normalized(FVector3d(1,1,1))).SquaredLength() - 1.0) < FMathd::ZeroTolerance)
553 Объявляет — FFrame3d TransformFrame(Transform.GetTranslation(), Transform.GetRotation());
555 Объявляет — TArray<FFrame3d> LocalFrames;
556 Перебор — for (FFrame3d LocalFrame : CardStrip.CardCurveFrames)
558   Вызывает LocalFrames.Add(LocalFrame)
562 Записывает в ActiveCardEdit значение MakePimpl<FGroomCardEdit>()
563 Записывает в ActiveCardEdit->CardGroupID значение CardGroupID
564 Записывает в ActiveCardEdit->InitialCard значение CardStrip
565 Записывает в ActiveCardEdit->EditedCard значение ActiveCardEdit->InitialCard
566 Записывает в ActiveCardEdit->InitialFrames значение LocalFrames
567 Записывает в ActiveCardEdit->EditedFrames значение ActiveCardEdit->InitialFrames
568 Вызывает ActiveCardEdit->InitializeEncoding(PreviewMesh->GetMesh())
571 Записывает в CurveSourceAdapter значение MakeShared<FSpaceCurveSource>()
572 Записывает в CurveSourceAdapter->GetPointCount значение [this]() { check(ActiveCardEdit.IsValid()); return ActiveCardEdit->EditedFrames.Num(); }
573 Записывает в CurveSourceAdapter->GetPoint значение [this, TransformFrame](int32 Index) { return TransformFrame.FromFrame(ActiveCardEdit->EditedFrames[Index]); }
574 Записывает в CurveSourceAdapter->IsLoop значение []() { return false; }
575 Вызывает ControlPointsMechanic->SetCurveSource(CurveSourceAdapter)
577 Записывает в ActiveCardGroupID значение CardGroupID
578 Записывает в bActiveCardEditUpdated значение false
```

<a id="sym-250917"></a>

## UGroomCardsEditorTool::BeginCardEdit::__anonf70d979c0402

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 572 · function

```
UGroomCardsEditorTool::BeginCardEdit::__anonf70d979c0402()
```

Лямбда AST · строки 572–572

```
572 Захват лямбды — [this]
572 Вызывает check(ActiveCardEdit.IsValid())
572 Возвращает ActiveCardEdit->EditedFrames.Num()
```

<a id="sym-250918"></a>

## UGroomCardsEditorTool::BeginCardEdit::__anonf70d979c0502

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 573 · function

```
UGroomCardsEditorTool::BeginCardEdit::__anonf70d979c0502(int32 Index)
```

Лямбда AST · строки 573–573

```
573 Захват лямбды — [this, TransformFrame]
573 Возвращает TransformFrame.FromFrame(ActiveCardEdit->EditedFrames[Index])
```

<a id="sym-250919"></a>

## UGroomCardsEditorTool::BeginCardEdit::__anonf70d979c0602

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 574 · function

```
UGroomCardsEditorTool::BeginCardEdit::__anonf70d979c0602()
```

Лямбда AST · строки 574–574

```
574 Захват лямбды — []
574 Возвращает false
```

<a id="sym-250920"></a>

## UGroomCardsEditorTool::RestoreCardEdit

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 583 · function

```
void UGroomCardsEditorTool::RestoreCardEdit(const FGroomCardEdit * RestoreEdit)
```

AST · строки 583–606

```
586 Объявляет — FTransformSRT3d Transform(PreviewMesh->GetTransform());
587 Вызывает check(FMathd::Abs(Transform.TransformVector(UE::Geometry::Normalized(FVector3d(1, 1, 1))).SquaredLength() - 1.0) < FMathd::ZeroTolerance)
588 Объявляет — FFrame3d TransformFrame(Transform.GetTranslation(), Transform.GetRotation());
590 Записывает в ActiveCardEdit значение MakePimpl<FGroomCardEdit>()
591 Записывает в *ActiveCardEdit значение *RestoreEdit
594 Записывает в CurveSourceAdapter значение MakeShared<FSpaceCurveSource>()
595 Записывает в CurveSourceAdapter->GetPointCount значение [this]() { check(ActiveCardEdit.IsValid()); return ActiveCardEdit->EditedFrames.Num(); }
596 Записывает в CurveSourceAdapter->GetPoint значение [this, TransformFrame](int32 Index) { return TransformFrame.FromFrame(ActiveCardEdit->EditedFrames[Index]); }
597 Записывает в CurveSourceAdapter->IsLoop значение []() { return false; }
598 Вызывает ControlPointsMechanic->SetCurveSource(CurveSourceAdapter)
602 Записывает в bCurveUpdatePending значение true
604 Записывает в ActiveCardGroupID значение ActiveCardEdit->CardGroupID
605 Записывает в bActiveCardEditUpdated значение false
```

<a id="sym-250921"></a>

## UGroomCardsEditorTool::RestoreCardEdit::__anonf70d979c0702

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 595 · function

```
UGroomCardsEditorTool::RestoreCardEdit::__anonf70d979c0702()
```

Лямбда AST · строки 595–595

```
595 Захват лямбды — [this]
595 Вызывает check(ActiveCardEdit.IsValid())
595 Возвращает ActiveCardEdit->EditedFrames.Num()
```

<a id="sym-250922"></a>

## UGroomCardsEditorTool::RestoreCardEdit::__anonf70d979c0802

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 596 · function

```
UGroomCardsEditorTool::RestoreCardEdit::__anonf70d979c0802(int32 Index)
```

Лямбда AST · строки 596–596

```
596 Захват лямбды — [this, TransformFrame]
596 Возвращает TransformFrame.FromFrame(ActiveCardEdit->EditedFrames[Index])
```

<a id="sym-250923"></a>

## UGroomCardsEditorTool::RestoreCardEdit::__anonf70d979c0902

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 597 · function

```
UGroomCardsEditorTool::RestoreCardEdit::__anonf70d979c0902()
```

Лямбда AST · строки 597–597

```
597 Захват лямбды — []
597 Возвращает false
```

<a id="sym-250924"></a>

## UGroomCardsEditorTool::EndCardEdit

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 611 · function

```
void UGroomCardsEditorTool::EndCardEdit()
```

AST · строки 611–618

```
613 Записывает в ActiveCardEdit значение nullptr
614 Вызывает ControlPointsMechanic->ClearCurveSource()
615 Записывает в CurveSourceAdapter значение nullptr
616 Записывает в ActiveCardGroupID значение -1
617 Записывает в bActiveCardEditUpdated значение false
```

<a id="sym-250925"></a>

## UGroomCardsEditorTool::UpdateOnCurveEdit

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 624 · function

```
void UGroomCardsEditorTool::UpdateOnCurveEdit()
```

AST · строки 624–655

```
626 Вызывает check(ActiveCardEdit && ActiveCardEdit.IsValid())
628 Если (bActiveCardEditUpdated == false)
630   Записывает в bActiveCardEditUpdated значение true
634 Объявляет — FTransformSRT3d Transform(PreviewMesh->GetTransform());
635 Вызывает check( FMathd::Abs(Transform.TransformVector(UE::Geometry::Normalized(FVector3d(1,1,1))).SquaredLength() - 1.0) < FMathd::ZeroTolerance )
636 Объявляет — FFrame3d TransformFrame(Transform.GetTranslation(), Transform.GetRotation());
638 Объявляет — TArray<FFrame3d> NewPositions;
639 Вызывает ControlPointsMechanic->GetCurrentCurvePoints(NewPositions)
641 Цикл — for (int32 k = 0; k < ActiveCardEdit->EditedFrames.Num(); ++k)
643   Объявляет — FFrame3d LocalFrame = TransformFrame.ToFrame(NewPositions[k]);
644   Записывает в ActiveCardEdit->EditedFrames[k] значение LocalFrame
647 Вызывает PreviewMesh->DeferredEditMesh([&](FDynamicMesh3& Mesh) { //ActiveCardEdit->UpdateFromEditedFrames(Mesh, ActiveVertexChange.Get()); ActiveCardEdit->UpdateFromEditedFrames(Mesh, nullptr); }, false)
653 Вызывает PreviewMesh->NotifyDeferredEditCompleted(UPreviewMesh::ERenderUpdateMode::FastUpdate, EMeshRenderAttributeFlags::Positions, false)
```

<a id="sym-250926"></a>

## UGroomCardsEditorTool::UpdateOnCurveEdit::__anonf70d979c0a02

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 648 · function

```
UGroomCardsEditorTool::UpdateOnCurveEdit::__anonf70d979c0a02(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 648–651

```
647 Захват лямбды — [&]
650 Вызывает ActiveCardEdit->UpdateFromEditedFrames(Mesh, nullptr)
```

<a id="sym-250927"></a>

## UGroomCardsEditorTool::ApplyGroomCardEdit

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 659 · function

```
void UGroomCardsEditorTool::ApplyGroomCardEdit(const FGroomCardEdit & Edit,bool bIsRevert)
```

AST · строки 659–667

```
661 Объявляет — UE::GroomQueries::FMeshCardStrip& CardStrip = EditableCardSet->CardStrips->FindStripForGroup(Edit.CardGroupID);
663 Объявляет — const UE::GroomQueries::FMeshCardStrip& SetToStrip = (bIsRevert) ? Edit.InitialCard : Edit.EditedCard;
665 Записывает в CardStrip.CardCurve значение SetToStrip.CardCurve
666 Записывает в CardStrip.CardCurveFrames значение SetToStrip.CardCurveFrames
```

<a id="sym-250928"></a>

## UGroomCardsEditorTool::OnSelectionModifiedEvent

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 672 · function

```
void UGroomCardsEditorTool::OnSelectionModifiedEvent()
```

Выполняет присваивание bSelectionStateDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 672–675

```
674 Записывает в bSelectionStateDirty значение true
```

<a id="sym-250929"></a>

## UGroomCardsEditorTool::BeginMoveChange

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 681 · function

```
void UGroomCardsEditorTool::BeginMoveChange()
```

AST · строки 681–685

```
683 Вызывает check(ActiveVertexChange == nullptr)
684 Записывает в ActiveVertexChange значение new FMeshVertexChangeBuilder(EMeshVertexChangeComponents::VertexPositions | EMeshVertexChangeComponents::OverlayNormals)
```

<a id="sym-250930"></a>

## UGroomCardsEditorTool::EndMoveChange

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 687 · function

```
void UGroomCardsEditorTool::EndMoveChange()
```

AST · строки 687–707

```
689 Вызывает check(ActiveVertexChange)
690 Если (ActiveVertexChange->SavedVertices.Num() > 0)
693   Объявляет — TUniquePtr<TWrappedToolCommandChange<FMeshVertexChange>> NewChange = MakeUnique<TWrappedToolCommandChange<FMeshVertexChange>>();
694   Записывает в NewChange->WrappedChange значение MoveTemp(ActiveVertexChange->Change)
700   Вызывает GetToolManager()->EmitObjectChange(PreviewMesh, MoveTemp(NewChange), LOCTEXT("CardVertexEditChange", "Edit Card"))
702   Вызывает PreviewMesh->ForceRebuildSpatial()
705 Операция — delete ActiveVertexChange
706 Записывает в ActiveVertexChange значение nullptr
```

<a id="sym-250931"></a>

## UGroomCardsEditorTool::Render

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 715 · function

```
void UGroomCardsEditorTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 715–750

```
717 Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
718 Объявляет — FTransform Transform = PreviewMesh->GetTransform();
719 Объявляет — const FDynamicMesh3* Mesh = PreviewMesh->GetMesh();
721 Объявляет — auto DrawCardQuadStripFunc = [&](const UE::GroomQueries::FMeshCardStrip& CardStrip) { for (FIndex4i Quad : CardStrip.QuadLoops) { for (int32 j = 0; j < 4; ++j) { FVector Pos0 = (FVector)Mesh->GetVertex(Quad[j]); FVector Pos1 = (FVector)Mesh->GetVertex(Quad[(j + 1) % 4]); const FLinearColor& UseColor = (j == 0 || j == 2) ? FLinearColor::Green : FLinearColor::Blue; PDI->DrawLine(Transform.TransformPosition(Pos0), Transform.TransformPosition(Pos1), UseColor, SDPG_Foreground, 1.0f, 0.0f, true); } } };
736 Если (CardMeshSelectionMechanic->HasSelection())
738   Перебор — for (int32 SelectedGroup : CardMeshSelectionMechanic->GetActiveSelection().SelectedGroupIDs)
740     Вызывает DrawCardQuadStripFunc(EditableCardSet->CardStrips->FindStripForGroup(SelectedGroup))
745 Если (ControlPointsMechanic != nullptr)
747   Вызывает ControlPointsMechanic->Render(RenderAPI)
```

<a id="sym-250932"></a>

## UGroomCardsEditorTool::Render::__anonf70d979c0b02

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 722 · function

```
UGroomCardsEditorTool::Render::__anonf70d979c0b02(const UE::GroomQueries::FMeshCardStrip& CardStrip)
```

Лямбда AST · строки 722–734

```
721 Захват лямбды — [&]
723 Перебор — for (FIndex4i Quad : CardStrip.QuadLoops)
725   Цикл — for (int32 j = 0; j < 4; ++j)
727     Объявляет — FVector Pos0 = (FVector)Mesh->GetVertex(Quad[j]);
728     Объявляет — FVector Pos1 = (FVector)Mesh->GetVertex(Quad[(j + 1) % 4]);
729     Объявляет — const FLinearColor& UseColor = (j == 0 || j == 2) ? FLinearColor::Green : FLinearColor::Blue;
730     Вызывает PDI->DrawLine(Transform.TransformPosition(Pos0), Transform.TransformPosition(Pos1), UseColor, SDPG_Foreground, 1.0f, 0.0f, true)
```

<a id="sym-250933"></a>

## UGroomCardsEditorTool::UpdateLineSet

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 754 · function

```
void UGroomCardsEditorTool::UpdateLineSet()
```

AST · строки 754–756

```
755 Пустое тело функции.
```

<a id="sym-250934"></a>

## UGroomCardsEditorTool::InitializeMesh

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 761 · function

```
void UGroomCardsEditorTool::InitializeMesh()
```

AST · строки 761–787

```
763 Записывает в EditableCardSet значение MakePimpl<FEditableGroomCardSet>()
764 Вызывает EditableCardSet->Initialize(UE::ToolTarget::GetMeshDescription(Target))
765 Объявляет — const FDynamicMesh3* CardsMesh = EditableCardSet->FullCardMesh.Get();
767 Вызывает PreviewMesh->UpdatePreview(CardsMesh)
769 Вызывает RecomputeTopology()
771 Вызывает UpdateLineSet()
773 Если (CardsMesh->TriangleCount() == 0)
775   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnNoCardsMesage", "Selected LOD does not contain any Card geometry"), EToolMessageLevel::UserWarning)
779 Иначе
781   Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserWarning)
784 Записывает в InfoProperties->NumCards значение EditableCardSet->CardStrips->CardStrips.Num()
785 Записывает в InfoProperties->NumVertices значение EditableCardSet->FullCardMesh->VertexCount()
786 Записывает в InfoProperties->NumTriangles значение EditableCardSet->FullCardMesh->TriangleCount()
```

<a id="sym-250935"></a>

## UGroomCardsEditorTool::RequestAction

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 799 · function

```
void UGroomCardsEditorTool::RequestAction(EEditGroomCardsToolActions ActionType)
```

AST · строки 799–807

```
801 Если (PendingAction != EEditGroomCardsToolActions::NoAction)
803   Завершает вызов без значения
806 Записывает в PendingAction значение ActionType
```

<a id="sym-250936"></a>

## UGroomCardsEditorTool::ApplyDeleteAction

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 815 · function

```
void UGroomCardsEditorTool::ApplyDeleteAction()
```

AST · строки 815–843

```
817 Если (CardMeshSelectionMechanic->HasSelection() == false)
819   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnDeleteFailedMessage", "Cannot Delete Current Selection"), EToolMessageLevel::UserWarning)
822   Завершает вызов без значения
825 Объявляет — const FGroupTopologySelection& Selection = CardMeshSelectionMechanic->GetActiveSelection();
827 Объявляет — TUniquePtr<FMeshChange> MeshChange = PreviewMesh->TrackedEditMesh([&](FDynamicMesh3& EditMesh, FDynamicMeshChangeTracker& ChangeTracker) { FDynamicMeshEditor Editor(&EditMesh); for (int32 SelectedGroup : Selection.SelectedGroupIDs) { const UE::GroomQueries::FMeshCardStrip& CardStrip = EditableCardSet->CardStrips->FindStripForGroup(SelectedGroup); ChangeTracker.SaveTriangles(CardStrip.Triangles, true); Editor.RemoveTriangles(CardStrip.Triangles, true); } });
841 Объявляет — FGroupTopologySelection NewSelection;
842 Вызывает CompleteMeshEditChange(LOCTEXT("StripDeleteChange", "Delete"), MoveTemp(MeshChange), NewSelection)
```

<a id="sym-250937"></a>

## UGroomCardsEditorTool::ApplyDeleteAction::__anonf70d979c0c02

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 829 · function

```
UGroomCardsEditorTool::ApplyDeleteAction::__anonf70d979c0c02(FDynamicMesh3& EditMesh, FDynamicMeshChangeTracker& ChangeTracker)
```

Лямбда AST · строки 829–838

```
828 Захват лямбды — [&]
830 Объявляет — FDynamicMeshEditor Editor(&EditMesh);
831 Перебор — for (int32 SelectedGroup : Selection.SelectedGroupIDs)
833   Объявляет — const UE::GroomQueries::FMeshCardStrip& CardStrip = EditableCardSet->CardStrips->FindStripForGroup(SelectedGroup);
835   Вызывает ChangeTracker.SaveTriangles(CardStrip.Triangles, true)
836   Вызывает Editor.RemoveTriangles(CardStrip.Triangles, true)
```

<a id="sym-250938"></a>

## UGroomCardsEditorTool::RecomputeTopology

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 848 · function

```
void UGroomCardsEditorTool::RecomputeTopology()
```

AST · строки 848–862

```
850 Объявляет — const FDynamicMesh3* Mesh = PreviewMesh->GetMesh();
852 Записывает в Topology значение MakeUnique<FGroupTopology>(Mesh, false)
854 Вызывает Topology->RebuildTopology()
857 Вызывает CardMeshSelectionMechanic->Initialize( PreviewMesh->GetMesh(), PreviewMesh->GetTransform(), TargetWorld, Topology.Get(), [this]() { return PreviewMesh->GetSpatial(); } )
```

<a id="sym-250939"></a>

## UGroomCardsEditorTool::RecomputeTopology::__anonf70d979c0d02

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 860 · function

```
UGroomCardsEditorTool::RecomputeTopology::__anonf70d979c0d02()
```

Лямбда AST · строки 860–860

```
860 Захват лямбды — [this]
860 Возвращает PreviewMesh->GetSpatial()
```

<a id="sym-250940"></a>

## UGroomCardsEditorTool::OnPreviewMeshChanged

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 866 · function

```
void UGroomCardsEditorTool::OnPreviewMeshChanged()
```

Передаёт управление CardMeshSelectionMechanic->NotifyMeshChanged с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 866–869

```
868 Вызывает CardMeshSelectionMechanic->NotifyMeshChanged(false)
```

<a id="sym-250941"></a>

## UGroomCardsEditorTool::AfterTopologyEdit

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 872 · function

```
void UGroomCardsEditorTool::AfterTopologyEdit()
```

AST · строки 872–878

```
874 Записывает в bWasTopologyEdited значение true
875 Вызывает CardMeshSelectionMechanic->NotifyMeshChanged(true)
877 Вызывает RecomputeTopology()
```

<a id="sym-250942"></a>

## UGroomCardsEditorTool::CompleteMeshEditChange

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 883 · function

```
void UGroomCardsEditorTool::CompleteMeshEditChange(const FText & TransactionLabel,TUniquePtr<FToolCommandChange> EditChange,const FGroupTopologySelection & OutputSelection)
```

AST · строки 883–927

```
889 Вызывает GetToolManager()->BeginUndoTransaction(TransactionLabel)
892 Вызывает CompleteActiveCardEditAndEmitChanges()
895 Вызывает CardMeshSelectionMechanic->BeginChange()
896 Вызывает CardMeshSelectionMechanic->ClearSelection()
897 Вызывает GetToolManager()->EmitObjectChange(CardMeshSelectionMechanic, CardMeshSelectionMechanic->EndChange(), LOCTEXT("GroomCardsEditChangeClearSelection", "ClearSelection"))
900 Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<FEditGroomCardsTopologyPreEditChange>(), LOCTEXT("GroomCardsEditChangePreEdit", "PreEdit"))
903 Вызывает GetToolManager()->EmitObjectChange(PreviewMesh, MoveTemp(EditChange), TransactionLabel)
906 Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<FEditGroomCardsTopologyPostEditChange>(), TransactionLabel)
908 Вызывает AfterTopologyEdit()
910 Операция — ModifiedTopologyCounter++
913 Если (OutputSelection.IsEmpty() == false)
915   Вызывает CardMeshSelectionMechanic->BeginChange()
916   Вызывает CardMeshSelectionMechanic->SetSelection(OutputSelection)
917   Вызывает GetToolManager()->EmitObjectChange(CardMeshSelectionMechanic, CardMeshSelectionMechanic->EndChange(), LOCTEXT("PolyMeshExtrudeChangeSetSelection", "SetSelection"))
921 Вызывает GetToolManager()->EndUndoTransaction()
926 Операция — CurrentOperationTimestamp++
```

<a id="sym-250943"></a>

## FEditGroomCardsTopologyPreEditChange::Apply

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 935 · function

```
void FEditGroomCardsTopologyPreEditChange::Apply(UObject * Object)
```

AST · строки 935–937

```
936 Пустое тело функции.
```

<a id="sym-250944"></a>

## FEditGroomCardsTopologyPreEditChange::Revert

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 938 · function

```
void FEditGroomCardsTopologyPreEditChange::Revert(UObject * Object)
```

AST · строки 938–942

```
940 Вызывает Cast<UGroomCardsEditorTool>(Object)->AfterTopologyEdit()
941 Операция — Cast<UGroomCardsEditorTool>(Object)->ModifiedTopologyCounter--
```

<a id="sym-250945"></a>

## FEditGroomCardsTopologyPreEditChange::ToString

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 943 · function

```
FString FEditGroomCardsTopologyPreEditChange::ToString() const
```

Возвращает результат TEXT с аргументами "FEditGroomCardsTopologyPreEditChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 943–946

```
945 Возвращает TEXT("FEditGroomCardsTopologyPreEditChange")
```

<a id="sym-250946"></a>

## FEditGroomCardsTopologyPostEditChange::Apply

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 949 · function

```
void FEditGroomCardsTopologyPostEditChange::Apply(UObject * Object)
```

AST · строки 949–953

```
951 Вызывает Cast<UGroomCardsEditorTool>(Object)->AfterTopologyEdit()
952 Операция — Cast<UGroomCardsEditorTool>(Object)->ModifiedTopologyCounter++
```

<a id="sym-250947"></a>

## FEditGroomCardsTopologyPostEditChange::Revert

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 954 · function

```
void FEditGroomCardsTopologyPostEditChange::Revert(UObject * Object)
```

AST · строки 954–956

```
955 Пустое тело функции.
```

<a id="sym-250948"></a>

## FEditGroomCardsTopologyPostEditChange::ToString

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 957 · function

```
FString FEditGroomCardsTopologyPostEditChange::ToString() const
```

Возвращает результат TEXT с аргументами "FEditGroomCardsTopologyPostEditChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 957–960

```
959 Возвращает TEXT("FEditGroomCardsTopologyPostEditChange")
```

<a id="sym-250949"></a>

## FBeginGroomCardsEditChange::Apply

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 965 · function

```
void FBeginGroomCardsEditChange::Apply(UObject * Object)
```

AST · строки 965–968

```
967 Вызывает Cast<UGroomCardsEditorTool>(Object)->BeginCardEdit(CardGroupID)
```

<a id="sym-250950"></a>

## FBeginGroomCardsEditChange::Revert

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 969 · function

```
void FBeginGroomCardsEditChange::Revert(UObject * Object)
```

AST · строки 969–972

```
971 Вызывает Cast<UGroomCardsEditorTool>(Object)->EndCardEdit()
```

<a id="sym-250951"></a>

## FBeginGroomCardsEditChange::ToString

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 973 · function

```
FString FBeginGroomCardsEditChange::ToString() const
```

Возвращает результат TEXT с аргументами "FBeginGroomCardsEditChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 973–976

```
975 Возвращает TEXT("FBeginGroomCardsEditChange")
```

<a id="sym-250952"></a>

## FEndGroomCardsEditChange::Apply

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 980 · function

```
void FEndGroomCardsEditChange::Apply(UObject * Object)
```

AST · строки 980–983

```
982 Вызывает Cast<UGroomCardsEditorTool>(Object)->EndCardEdit()
```

<a id="sym-250953"></a>

## FEndGroomCardsEditChange::Revert

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 984 · function

```
void FEndGroomCardsEditChange::Revert(UObject * Object)
```

AST · строки 984–987

```
986 Вызывает Cast<UGroomCardsEditorTool>(Object)->RestoreCardEdit(CardEdit.Get())
```

<a id="sym-250954"></a>

## FEndGroomCardsEditChange::ToString

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomCardsEditorTool.cpp, строка 988 · function

```
FString FEndGroomCardsEditChange::ToString() const
```

Возвращает результат TEXT с аргументами "FBeginGroomCardsEditChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 988–991

```
990 Возвращает TEXT("FBeginGroomCardsEditChange")
```

<a id="sym-250955"></a>

## UE::GroomQueries::FMeshCardStripSet::FindStripForGroup

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomQueryUtil.cpp, строка 13 · function

```
const UE::GroomQueries::FMeshCardStrip & UE::GroomQueries::FMeshCardStripSet::FindStripForGroup(int32 GroupIdx) const
```

Границы Ctags · строки 13–17

```
15 Объявляет — int32 CardIdx = TriGroupToCardIndex[GroupIdx];
16 Возвращает CardStrips[CardIdx]
```

<a id="sym-250956"></a>

## UE::GroomQueries::FMeshCardStripSet::FindStripForGroup

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomQueryUtil.cpp, строка 19 · function

```
UE::GroomQueries::FMeshCardStrip & UE::GroomQueries::FMeshCardStripSet::FindStripForGroup(int32 GroupIdx)
```

Границы Ctags · строки 19–23

```
21 Объявляет — int32 CardIdx = TriGroupToCardIndex[GroupIdx];
22 Возвращает CardStrips[CardIdx]
```

<a id="sym-250957"></a>

## UE::GroomQueries::ExtractAllHairCards

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomQueryUtil.cpp, строка 25 · function

```
void UE::GroomQueries::ExtractAllHairCards(AGroomActor * GroomActor,int32 LODIndex,FDynamicMesh3 & MeshOut,FMeshCardStripSet * CardsOut)
```

Границы Ctags · строки 25–149

```
30 Вызывает check(GroomActor->GetGroomComponent())
31 Вызывает check(GroomActor->GetGroomComponent()->GroomAsset)
32 Объявляет — UGroomAsset* Asset = GroomActor->GetGroomComponent()->GroomAsset;
34 Вызывает MeshOut.EnableTriangleGroups(0)
35 Вызывает MeshOut.EnableAttributes()
36 Объявляет — FDynamicMeshUVOverlay* UVs = MeshOut.Attributes()->PrimaryUV();
37 Объявляет — FDynamicMeshNormalOverlay* Normals = MeshOut.Attributes()->PrimaryNormals();
39 Объявляет — int32 NumHairGroups = Asset->GetHairGroupsInfo().Num();
40 Цикл — for (int32 GroupIdx = 0; GroupIdx < NumHairGroups; ++GroupIdx)
42   Объявляет — const FHairGroupInfo& GroupInfo = Asset->GetHairGroupsInfo()[GroupIdx];
43   Объявляет — const FHairGroupPlatformData& GroupData = Asset->GetHairGroupsPlatformData()[GroupIdx];
45   Объявляет — int32 NumCardsLODs = GroupData.Cards.LODs.Num();
46   Если (LODIndex >= NumCardsLODs)
48     Переходит к следующей итерации — continue;
51   Объявляет — UStaticMesh* StaticMesh = nullptr;
52   Перебор — for (const FHairGroupsCardsSourceDescription& Desc : Asset->GetHairGroupsCards())
54     Если (Desc.GroupIndex == GroupIdx && Desc.LODIndex == LODIndex)
56       Записывает в StaticMesh значение Desc.ImportedMesh
60   Если (!StaticMesh)
62     Переходит к следующей итерации — continue;
65   Объявляет — FHairCardsDatas CardData;
66   Объявляет — FHairStrandsDatas DummyStrandsData;
67   Если (!FHairCardsBuilder::ExtractCardsData(StaticMesh, DummyStrandsData, CardData))
69     Переходит к следующей итерации — continue;
71   Объявляет — const FHairCardsGeometry& CardGeo = CardData.Cards;
73   Объявляет — const uint32 CardUVIndex = FHairCardsGeometry::FUVChannel::GetCardUVIndex();
74   Объявляет — int32 NumVerts = CardGeo.GetNumVertices();
75   Объявляет — TArray<int32> MapV, MapN, MapU;
76   Вызывает MapV.SetNum(NumVerts)
77   Вызывает MapU.SetNum(NumVerts)
78   Вызывает MapN.SetNum(NumVerts)
79   Цикл — for (int32 k = 0; k < NumVerts; ++k)
81     Объявляет — int32 NewVID = MeshOut.AppendVertex((FVector3d)CardGeo.Positions[k]);
82     Записывает в MapV[k] значение NewVID
84     Объявляет — int32 NewNormID = Normals->AppendElement((FVector3f)CardGeo.Normals[k]);
85     Записывает в MapN[k] значение NewNormID
87     Объявляет — int32 NewUVID = UVs->AppendElement( FVector2f(CardGeo.UVs[CardUVIndex].UV[k].X, CardGeo.UVs[CardUVIndex].UV[k].Y) );
88     Записывает в MapU[k] значение NewUVID
91   Объявляет — int32 NumCards = CardGeo.IndexOffsets.Num();
93   Объявляет — TArray<int32> CardTriGroups;
94   Вызывает CardTriGroups.SetNum(NumCards)
95   Цикл — for (int32 k = 0; k < NumCards; ++k)
97     Записывает в CardTriGroups[k] значение MeshOut.AllocateTriangleGroup()
100   Объявляет — int32 NumTris = CardGeo.GetNumTriangles();
102   Объявляет — TArray<int32> CardTriVertIndexToGroup;
103   Вызывает CardTriVertIndexToGroup.SetNum(3 * NumTris)
104   Цикл — for (int32 k = 0; k < NumCards; ++k)
106     Объявляет — int32 Offset = CardGeo.IndexOffsets[k];
107     Объявляет — int32 Count = CardGeo.IndexCounts[k];
108     Цикл — for (int32 j = 0; j < Count; ++j)
110       Записывает в CardTriVertIndexToGroup[Offset + j] значение CardTriGroups[k]
114   Если (CardsOut != nullptr)
116     Вызывает CardsOut->CardStrips.Reserve(CardsOut->CardStrips.Num() + NumCards)
117     Цикл — for (int32 k = 0; k < NumCards; ++k)
119       Объявляет — int32 NewCardStripIndex = CardsOut->CardStrips.Num();
120       Объявляет — FMeshCardStrip& NewCardStrip = CardsOut->CardStrips.Emplace_GetRef();
121       Записывает в NewCardStrip.GroupID значение CardTriGroups[k]
122       Записывает в NewCardStrip.SourceInfo.GroupIndex значение GroupIdx
123       Записывает в NewCardStrip.SourceInfo.LODIndex значение LODIndex
124       Записывает в NewCardStrip.SourceInfo.CardIndex значение k
125       Записывает в NewCardStrip.SourceInfo.IndexOffset значение CardGeo.IndexOffsets[k]
126       Записывает в NewCardStrip.SourceInfo.IndexCount значение CardGeo.IndexCounts[k]
128       Вызывает CardsOut->TriGroupToCardIndex.Add(NewCardStrip.GroupID, NewCardStripIndex)
132   Цикл — for (int32 k = 0; k < NumTris; ++k)
134     Объявляет — int32 GroupID = CardTriVertIndexToGroup[3 * k];
135     Объявляет — FIndex3i CardTri(CardGeo.Indices[3 * k], CardGeo.Indices[3 * k + 1], CardGeo.Indices[3 * k + 2]);
137     Объявляет — int32 NewTID = MeshOut.AppendTriangle(MapV[CardTri.A], MapV[CardTri.B], MapV[CardTri.C], GroupID);
138     Вызывает Normals->SetTriangle(NewTID, FIndex3i(MapN[CardTri.A], MapN[CardTri.B], MapN[CardTri.C]))
139     Вызывает UVs->SetTriangle(NewTID, FIndex3i(MapU[CardTri.A], MapU[CardTri.B], MapU[CardTri.C]))
141     Если (CardsOut)
143       Объявляет — int32 CardStripIndex = CardsOut->TriGroupToCardIndex[GroupID];
144       Вызывает CardsOut->CardStrips[CardStripIndex].Triangles.Add(NewTID)
```

<a id="sym-250958"></a>

## UE::GroomQueries::ExtractAllHairCards

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomQueryUtil.cpp, строка 154 · function

```
void UE::GroomQueries::ExtractAllHairCards(const FMeshDescription * SourceMeshIn,FDynamicMesh3 & MeshOut,FMeshCardStripSet & CardsOut)
```

Границы Ctags · строки 154–196

```
159 Объявляет — FMeshDescriptionToDynamicMesh Converter;
160 Вызывает Converter.Convert(SourceMeshIn, MeshOut)
162 Вызывает MeshOut.EnableTriangleGroups()
164 Объявляет — FMeshConnectedComponents Components(&MeshOut);
165 Вызывает Components.FindConnectedTriangles()
166 Объявляет — int32 NumCards = Components.Num();
169 Вызывает CardsOut.CardStrips.Reserve(NumCards)
170 Цикл — for (int32 k = 0; k < NumCards; ++k)
172   Объявляет — int32 CardTriGroup = MeshOut.AllocateTriangleGroup();
174   Вызывает FaceGroupUtil::SetGroupID(MeshOut, Components.GetComponent(k).Indices, CardTriGroup)
176   Объявляет — int32 NewCardStripIndex = CardsOut.CardStrips.Num();
177   Объявляет — FMeshCardStrip& NewCardStrip = CardsOut.CardStrips.Emplace_GetRef();
179   Записывает в NewCardStrip.GroupID значение CardTriGroup
180   Записывает в NewCardStrip.SourceInfo.GroupIndex значение 0
181   Записывает в NewCardStrip.SourceInfo.LODIndex значение 0
182   Записывает в NewCardStrip.SourceInfo.CardIndex значение k
183   Записывает в NewCardStrip.SourceInfo.IndexOffset значение -1
184   Записывает в NewCardStrip.SourceInfo.IndexCount значение -1
186   Вызывает CardsOut.TriGroupToCardIndex.Add(NewCardStrip.GroupID, NewCardStripIndex)
188   Записывает в NewCardStrip.Triangles значение Components.GetComponent(k).Indices
191   Если (ensure(NewCardStrip.Triangles.Num() % 2 == 0) == false)
193     Вызывает NewCardStrip.Triangles.SetNum(NewCardStrip.Triangles.Num() - 1)
```

<a id="sym-250959"></a>

## QuadsAreConnected

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomQueryUtil.cpp, строка 200 · function

```
bool QuadsAreConnected(const FDynamicMesh3 & Mesh,FIndex2i Quad1,FIndex2i Quad2)
```

AST · строки 200–213

```
202 Цикл — for (int32 j = 0; j < 2; ++j)
204   Объявляет — int32 Tri = Quad1[j];
205   Объявляет — FIndex3i TriNbrsTris = Mesh.GetTriNeighbourTris(Quad1[j]);
206   Если (IndexUtil::FindTriIndex(Quad2.A, TriNbrsTris) != IndexConstants::InvalidID || IndexUtil::FindTriIndex(Quad2.B, TriNbrsTris) != IndexConstants::InvalidID)
209     Возвращает true
212 Возвращает false
```

<a id="sym-250960"></a>

## FindSharedQuadEdge

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomQueryUtil.cpp, строка 215 · function

```
FIndex3i FindSharedQuadEdge(const FDynamicMesh3 & Mesh,FIndex4i QuadA,FIndex4i QuadB)
```

AST · строки 215–234

```
217 Цикл — for (int32 j = 0; j < 4; ++j)
219   Объявляет — int32 A = QuadA[j], B = QuadA[(j + 1) % 4];
220   Цикл — for (int32 k = 0; k < 4; ++k)
222     Объявляет — int32 C = QuadB[k], D = QuadB[(k + 1) % 4];
223     Если (A == C && B == D)
225       Возвращает FIndex3i(j, k, 1)
227     Иначе
227       Если (A == D && B == C)
229         Возвращает FIndex3i(j, k, -1)
233 Возвращает FIndex3i(-1, -1, -1)
```

<a id="sym-250961"></a>

## QuadConnectedToTri

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomQueryUtil.cpp, строка 237 · function

```
bool QuadConnectedToTri(const FDynamicMesh3 & Mesh,int32 TriangleID,FIndex2i Quad2)
```

AST · строки 237–246

```
239 Объявляет — FIndex3i TriNbrsTris = Mesh.GetTriNeighbourTris(TriangleID);
240 Если (IndexUtil::FindTriIndex(Quad2.A, TriNbrsTris) != IndexConstants::InvalidID || IndexUtil::FindTriIndex(Quad2.B, TriNbrsTris) != IndexConstants::InvalidID)
243   Возвращает true
245 Возвращает false
```

<a id="sym-250962"></a>

## UE::GroomQueries::ExtractCardQuads

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomQueryUtil.cpp, строка 250 · function

```
void UE::GroomQueries::ExtractCardQuads(const FDynamicMesh3 & Mesh,UE::GroomQueries::FMeshCardStripSet & CardsInOut)
```

Границы Ctags · строки 250–411

```
254 Объявляет — FDynamicMesh3 TmpMesh;
255 Вызывает TmpMesh.Copy(Mesh, false, false, false, false)
257 Объявляет — int32 NumCards = CardsInOut.CardStrips.Num();
258 Цикл — for (int32 ci = 0; ci < NumCards; ++ci)
260   Объявляет — FMeshCardStrip& CardStrip = CardsInOut.CardStrips[ci];
261   Объявляет — bool bIsValidCard = true;
263   Объявляет — TArray<int32> RemainingTris(CardStrip.Triangles);
264   Цикл с условием — while (RemainingTris.Num() > 1)
266     Объявляет — bool bIsLastQuad = (RemainingTris.Num() < 4);
267     Объявляет — int32 LastRemainingTrisCount = RemainingTris.Num();
269     Перебор — for (int32 tid : RemainingTris)
271       Объявляет — FIndex3i TriEdges = TmpMesh.GetTriEdges(tid);
272       Объявляет — FIndex3i TriBdryEdgeFlag( TmpMesh.IsBoundaryEdge(TriEdges.A) ? 1 : 0, TmpMesh.IsBoundaryEdge(TriEdges.B) ? 1 : 0, TmpMesh.IsBoundaryEdge(TriEdges.C) ? 1 : 0);
276       Объявляет — bool bFoundMatch = false;
277       Если ( (TriBdryEdgeFlag.A + TriBdryEdgeFlag.B + TriBdryEdgeFlag.C) == 2 )
279         Объявляет — int32 SharedEdgeIdx = IndexUtil::FindTriIndex(0, TriBdryEdgeFlag);
280         Объявляет — int32 SharedEdge = TriEdges[SharedEdgeIdx];
281         Объявляет — FIndex2i NbrEdgeT = TmpMesh.GetEdgeT(SharedEdge);
282         Вызывает check(NbrEdgeT.B != IndexConstants::InvalidID)
283         Объявляет — int32 OtherTID = (NbrEdgeT.A == tid) ? NbrEdgeT.B : NbrEdgeT.A;
285         Объявляет — FIndex2i CardTris(tid, OtherTID);
287         Объявляет — FIndex3i Tri1 = TmpMesh.GetTriangle(CardTris.A);
288         Объявляет — FIndex3i Tri2 = TmpMesh.GetTriangle(CardTris.B);
291         Объявляет — FIndex2i SharedEdgeV = TmpMesh.GetEdgeV(SharedEdge);
292         Объявляет — FIndex2i OpposingV = TmpMesh.GetEdgeOpposingV(SharedEdge);
295         Объявляет — FIndex4i Quad(Tri1.A, Tri1.B, Tri1.C, 0);
296         Если (SharedEdgeIdx == 0)
298           Записывает в Quad значение FIndex4i(Tri1.B, Tri1.C, Tri1.A, 0)
300         Иначе
300           Если (SharedEdgeIdx == 1)
302             Записывает в Quad значение FIndex4i(Tri1.C, Tri1.A, Tri1.B, 0)
306         Если (IndexUtil::FindTriIndex(Tri2.A, Tri1) == FDynamicMesh3::InvalidID)
308           Записывает в Quad.D значение Tri2.A
310         Иначе
310           Если (IndexUtil::FindTriIndex(Tri2.B, Tri1) == FDynamicMesh3::InvalidID)
312             Записывает в Quad.D значение Tri2.B
314           Иначе
316             Записывает в Quad.D значение Tri2.C
319         Объявляет — int32 FreeVertIdx = -1;
320         Цикл — for (int32 j = 0; j < 3 && FreeVertIdx == -1; ++j)
322           Записывает в FreeVertIdx значение (IndexUtil::FindTriIndex(Quad[j], Tri2) == FDynamicMesh3::InvalidID) ? j : -1
326         Если (CardStrip.QuadTriPairs.Num() == 0 || QuadConnectedToTri(Mesh, CardStrip.QuadTriPairs.Last().B, CardTris))
328           Вызывает CardStrip.QuadTriPairs.Add(CardTris)
329           Вызывает CardStrip.QuadLoops.Add(Quad)
331         Иначе
331           Если (QuadConnectedToTri(Mesh, CardStrip.QuadTriPairs[0].A, CardTris))
333             Вызывает CardStrip.QuadTriPairs.Insert(CardTris, 0)
334             Вызывает CardStrip.QuadLoops.Insert(Quad, 0)
336           Иначе
338             Вызывает check(false)
341         Вызывает RemainingTris.RemoveSwap(tid, EAllowShrinking::No)
342         Вызывает RemainingTris.RemoveSwap(OtherTID, EAllowShrinking::No)
343         Вызывает TmpMesh.RemoveTriangle(tid, false)
345         Объявляет — FIndex3i OtherNbrTris = TmpMesh.GetTriNeighbourTris(OtherTID);
346         Вызывает TmpMesh.RemoveTriangle(OtherTID, false)
350         Цикл — for (int32 j = 0; j < 3; ++j)
352           Если (OtherNbrTris[j] != IndexConstants::InvalidID && OtherNbrTris[j] != tid && RemainingTris.Contains(OtherNbrTris[j]))
354             Объявляет — int32 OtherIdx = RemainingTris.IndexOfByKey(OtherNbrTris[j]);
355             Вызывает Swap(RemainingTris[0], RemainingTris[OtherIdx])
358         Записывает в bFoundMatch значение true
361       Если (bFoundMatch)
363         Выходит из ближайшего цикла или switch — break;
368     Если (LastRemainingTrisCount == RemainingTris.Num())
370       Записывает в bIsValidCard значение false
371       Выходит из ближайшего цикла или switch — break;
375   Если (!bIsValidCard)
377     Переходит к следующей итерации — continue;
385   Объявляет — int32 NumQuads = CardStrip.QuadLoops.Num();
386   Цикл — for (int32 qi = 0; qi < NumQuads && NumQuads > 1; ++qi)
388     Объявляет — bool bIsLast = (qi == NumQuads - 1);
389     Объявляет — FIndex4i CurQuad = CardStrip.QuadLoops[qi];
390     Объявляет — FIndex4i NextQuad = CardStrip.QuadLoops[bIsLast ? (NumQuads-2) : (qi+1)];
391     Объявляет — FIndex3i SharedEdgeInfo = FindSharedQuadEdge(Mesh, CurQuad, NextQuad);
392     Если (ensure(SharedEdgeInfo.A != -1))
394       Записывает в SharedEdgeInfo.A значение (bIsLast) ? ((SharedEdgeInfo.A + 2) % 4) : SharedEdgeInfo.A
395       Если (SharedEdgeInfo.A == 0)
397         Записывает в CardStrip.QuadLoops[qi] значение FIndex4i(CurQuad.C, CurQuad.D, CurQuad.A, CurQuad.B)
399       Иначе
399         Если (SharedEdgeInfo.A == 1)
401           Записывает в CardStrip.QuadLoops[qi] значение FIndex4i(CurQuad.D, CurQuad.A, CurQuad.B, CurQuad.C)
403         Иначе
403           Если (SharedEdgeInfo.A == 3)
405             Записывает в CardStrip.QuadLoops[qi] значение FIndex4i(CurQuad.B, CurQuad.C, CurQuad.D, CurQuad.A)
```

<a id="sym-250963"></a>

## UE::GroomQueries::ExtractCardCurves

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomQueryUtil.cpp, строка 415 · function

```
void UE::GroomQueries::ExtractCardCurves(const FDynamicMesh3 & Mesh,UE::GroomQueries::FMeshCardStripSet & CardsInOut)
```

Границы Ctags · строки 415–495

```
420 Объявляет — int32 NumCards = CardsInOut.CardStrips.Num();
421 Цикл — for (int32 ci = 0; ci < NumCards; ++ci)
423   Объявляет — FMeshCardStrip& CardStrip = CardsInOut.CardStrips[ci];
426   Если (CardStrip.QuadLoops.Num() == 0)
428     Переходит к следующей итерации — continue;
440   Объявляет — int32 NumQuads = CardStrip.QuadLoops.Num();
441   Цикл — for (int32 k = 0; k <= NumQuads; ++k)
443     Объявляет — FVector3d A, B;
444     Если (k == NumQuads)
446       Объявляет — FIndex4i CardQuad = CardStrip.QuadLoops[k-1];
447       Записывает в A значение Mesh.GetVertex(CardQuad.C)
448       Записывает в B значение Mesh.GetVertex(CardQuad.D)
450     Иначе
452       Объявляет — FIndex4i CardQuad = CardStrip.QuadLoops[k];
453       Записывает в A значение Mesh.GetVertex(CardQuad.A)
454       Записывает в B значение Mesh.GetVertex(CardQuad.B)
456     Вызывает CardStrip.CardCurve.Add( (A+B) * 0.5 )
457     Вызывает CardStrip.CardCurveWidth.Add((B - A).Length() * 0.5)
461   Объявляет — int32 NumVertices = CardStrip.CardCurve.Num();
462   Цикл — for (int32 k = 0; k < NumVertices; ++k)
464     Объявляет — FIndex2i AdjacentVerts = CardStrip.GetCurvePointVertices(k);
465     Объявляет — FVector3d Left = Mesh.GetVertex(AdjacentVerts.A);
466     Объявляет — FVector3d Right = Mesh.GetVertex(AdjacentVerts.B);
467     Объявляет — FVector3d Center = CardStrip.CardCurve[k];
469     Объявляет — FFrame3d CardFrame(Center);
470     Вызывает CardFrame.AlignAxis(0, UE::Geometry::Normalized(Right - Center))
472     Объявляет — FVector3d Y;
473     Если (k == 0)
475       Объявляет — FVector3d Forward = CardStrip.CardCurve[k + 1];
476       Записывает в Y значение UE::Geometry::Normalized(Forward - Center)
478     Иначе
478       Если (k == NumVertices - 1)
480         Объявляет — FVector3d Back = CardStrip.CardCurve[k-1];
481         Записывает в Y значение UE::Geometry::Normalized(Center - Back)
483       Иначе
485         Объявляет — FVector3d Forward = CardStrip.CardCurve[k + 1];
486         Объявляет — FVector3d Back = CardStrip.CardCurve[k - 1];
487         Записывает в Y значение UE::Geometry::Normalized(Forward - Back)
490     Вызывает CardFrame.ConstrainedAlignAxis(1, Y, CardFrame.X())
491     Вызывает CardStrip.CardCurveFrames.Add(CardFrame)
```

<a id="sym-250964"></a>

## UE::GroomQueries::ProcessHairCurves

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomQueryUtil.cpp, строка 505 · function

```
void UE::GroomQueries::ProcessHairCurves(AGroomActor * GroomActor,bool bUseGuides,TFunctionRef<void (const TArrayView<FVector3f> & Positions,const TArrayView<float> & Radii)> HairCurveFunc)
```

Границы Ctags · строки 505–569

```
509 Вызывает check(GroomActor->GetGroomComponent())
510 Вызывает check(GroomActor->GetGroomComponent()->GroomAsset)
511 Объявляет — UGroomAsset* Asset = GroomActor->GetGroomComponent()->GroomAsset;
513 Объявляет — int32 NumHairGroups = Asset->GetHairGroupsInfo().Num();
514 Цикл — for (int32 GroupIdx = 0; GroupIdx < NumHairGroups; ++GroupIdx)
516   Объявляет — const FHairGroupInfo& GroupInfo = Asset->GetHairGroupsInfo()[GroupIdx];
517   Объявляет — const FHairGroupPlatformData& GroupData = Asset->GetHairGroupsPlatformData()[GroupIdx];
522   Объявляет — FHairStrandsDatas StrandsData;
523   Объявляет — FHairStrandsDatas GuidesData;
524   Вызывает Asset->GetHairStrandsDatas(GroupIdx, StrandsData, GuidesData)
527   Объявляет — const FHairStrandsDatas& GroupStrandData = (bUseGuides) ? GuidesData : StrandsData;
529   Объявляет — const FHairStrandsPoints& GroupStrandPoints = GroupStrandData.StrandsPoints;
530   Объявляет — const TArray<FVector3f>& Positions = GroupStrandPoints.PointsPosition;
531   Объявляет — const TArray<float>& Radii = GroupStrandPoints.PointsRadius;
533   Объявляет — const FHairStrandsCurves& GroupStrandCurves = GroupStrandData.StrandsCurves;
534   Объявляет — const TArray<uint16>& CurvesCounts = GroupStrandCurves.CurvesCount;
535   Объявляет — const TArray<uint32>& CurvesOffsets = GroupStrandCurves.CurvesOffset;
537   Объявляет — int32 NumCurves = CurvesCounts.Num();
538   Цикл — for (int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
540     Объявляет — int32 Count = (int32)CurvesCounts[CurveIndex];
541     Объявляет — int32 Offset = (int32)CurvesOffsets[CurveIndex];
543     Объявляет — TArrayView<FVector3f> CurvePositions = TArrayView<FVector3f>((FVector3f*)&Positions[Offset], Count);
544     Объявляет — TArrayView<float> CurveRadii = TArrayView<float>((float*)&Radii[Offset], Count);
546     Вызывает HairCurveFunc(CurvePositions, CurveRadii)
```

<a id="sym-250965"></a>

## UE::GroomQueries::FMeshCardStrip::GetCurvePointVertices

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomQueryUtil.h, строка 45 · function

```
FIndex2i UE::GroomQueries::FMeshCardStrip::GetCurvePointVertices(int32 Index) const
```

AST · строки 45–56

```
47 Если (Index >= (CardCurve.Num() - 1))
49   Записывает в Index значение QuadLoops.Num() - 1
50   Возвращает FIndex2i(QuadLoops[Index].D, QuadLoops[Index].C)
52 Иначе
54   Возвращает FIndex2i(QuadLoops[Index].A, QuadLoops[Index].B)
```

<a id="sym-250966"></a>

## UE::GroomQueries::FMeshCardStripSet::FindStripForGroup

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomQueryUtil.h, строка 66 · prototype

```
const FMeshCardStrip & UE::GroomQueries::FMeshCardStripSet::FindStripForGroup(int32 GroupIdx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-250967"></a>

## UE::GroomQueries::FMeshCardStripSet::FindStripForGroup

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomQueryUtil.h, строка 67 · prototype

```
FMeshCardStrip & UE::GroomQueries::FMeshCardStripSet::FindStripForGroup(int32 GroupIdx)
```

[Разбор связанной реализации](symbols-0251.md#sym-250956)

<a id="sym-250968"></a>

## UE::GroomQueries::ExtractAllHairCards

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomQueryUtil.h, строка 70 · prototype

```
void UE::GroomQueries::ExtractAllHairCards(AGroomActor * GroomActor,int32 LODIndex,FDynamicMesh3 & MeshOut,FMeshCardStripSet * CardsOut=nullptr)
```

[Разбор связанной реализации](symbols-0251.md#sym-250957)

<a id="sym-250969"></a>

## UE::GroomQueries::ExtractAllHairCards

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomQueryUtil.h, строка 75 · prototype

```
void UE::GroomQueries::ExtractAllHairCards(const FMeshDescription * SourceMeshIn,FDynamicMesh3 & MeshOut,FMeshCardStripSet & CardsOut)
```

[Разбор связанной реализации](symbols-0251.md#sym-250958)

<a id="sym-250970"></a>

## UE::GroomQueries::ExtractCardQuads

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomQueryUtil.h, строка 80 · prototype

```
void UE::GroomQueries::ExtractCardQuads(const FDynamicMesh3 & Mesh,FMeshCardStripSet & CardsInOut)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 388](symbols-0251.md#sym-250909)

<a id="sym-250971"></a>

## UE::GroomQueries::ExtractCardCurves

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomQueryUtil.h, строка 84 · prototype

```
void UE::GroomQueries::ExtractCardCurves(const FDynamicMesh3 & Mesh,FMeshCardStripSet & CardsInOut)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 389](symbols-0251.md#sym-250909)

<a id="sym-250972"></a>

## UE::GroomQueries::ProcessHairCurves

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomQueryUtil.h, строка 88 · prototype

```
void UE::GroomQueries::ProcessHairCurves(AGroomActor * GroomActor,bool bUseGuides,TFunctionRef<void (const TArrayView<FVector3f> & Positions,const TArrayView<float> & Radii)> HairCurveFunc)
```

[Разбор связанной реализации](symbols-0251.md#sym-250964)

<a id="sym-250973"></a>

## UGroomToMeshToolBuilder::CanBuildTool

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 62 · function

```
bool UGroomToMeshToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 62–65

```
64 Возвращает ToolBuilderUtil::CountSelectedActorsOfType<AGroomActor>(SceneState) == 1
```

<a id="sym-250974"></a>

## UGroomToMeshToolBuilder::BuildTool

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 67 · function

```
UInteractiveTool * UGroomToMeshToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 67–77

```
69 Объявляет — UGroomToMeshTool* NewTool = NewObject<UGroomToMeshTool>(SceneState.ToolManager);
71 Вызывает NewTool->SetWorld(SceneState.World)
72 Объявляет — AGroomActor* Groom = ToolBuilderUtil::FindFirstActorOfType<AGroomActor>(SceneState);
73 Вызывает check(Groom != nullptr)
74 Вызывает NewTool->SetSelection(Groom)
76 Возвращает NewTool
```

<a id="sym-250975"></a>

## UGroomToMeshTool::UGroomToMeshTool

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 85 · function

```
UGroomToMeshTool::UGroomToMeshTool()
```

AST · строки 85–88

```
87 Вызывает SetToolDisplayName(LOCTEXT("GroomToMeshToolName", "Groom to Mesh"))
```

<a id="sym-250976"></a>

## UGroomToMeshTool::SetSelection

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 91 · function

```
void UGroomToMeshTool::SetSelection(AGroomActor * Groom)
```

Выполняет присваивание TargetGroom из Groom. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–94

```
93 Записывает в TargetGroom значение Groom
```

<a id="sym-250977"></a>

## UGroomToMeshTool::Setup

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 97 · function

```
void UGroomToMeshTool::Setup()
```

AST · строки 97–148

```
99 Вызывает UInteractiveTool::Setup()
101 Записывает в PreviewMesh значение NewObject<UPreviewMesh>(this)
102 Записывает в PreviewMesh->bBuildSpatialDataStructure значение false
103 Вызывает PreviewMesh->CreateInWorld(TargetGroom->GetWorld(), FTransform::Identity)
104 Вызывает PreviewMesh->SetTransform(TargetGroom->GetActorTransform())
106 Записывает в MeshMaterial значение ToolSetupUtil::GetDefaultSculptMaterial(GetToolManager())
107 Записывает в UVMaterial значение ToolSetupUtil::GetUVCheckerboardMaterial(50.0)
108 Вызывает PreviewMesh->SetMaterial(MeshMaterial)
110 Записывает в PreviewGeom значение NewObject<UPreviewGeometry>(this)
111 Вызывает PreviewGeom->CreateInWorld(TargetGroom->GetWorld(), FTransform::Identity)
112 Вызывает PreviewGeom->GetActor()->SetActorTransform(TargetGroom->GetActorTransform())
114 Записывает в Settings значение NewObject<UGroomToMeshToolProperties>(this)
115 Вызывает Settings->RestoreProperties(this)
116 Вызывает AddToolPropertySource(Settings)
118 Вызывает Settings->WatchProperty(Settings->VoxelCount, [this](int32) { bResultValid = false; })
119 Вызывает Settings->WatchProperty(Settings->BlendPower, [this](float) { bResultValid = false; })
120 Вызывает Settings->WatchProperty(Settings->RadiusScale, [this](float) { bResultValid = false; })
122 Вызывает Settings->WatchProperty(Settings->bApplyMorphology, [this](bool) { bResultValid = false; })
123 Вызывает Settings->WatchProperty(Settings->ClosingDist, [this](float) { bResultValid = false; })
124 Вызывает Settings->WatchProperty(Settings->OpeningDist, [this](float) { bResultValid = false; })
126 Вызывает Settings->WatchProperty(Settings->bClipToHead, [this](bool) { bResultValid = false; })
127 Вызывает Settings->WatchProperty(Settings->ClipMeshActor, [this](TSoftObjectPtr<AStaticMeshActor>) { bResultValid = false; })
129 Вызывает Settings->WatchProperty(Settings->bSmooth, [this](bool) { bResultValid = false; })
130 Вызывает Settings->WatchProperty(Settings->Smoothness, [this](float) { bResultValid = false; })
131 Вызывает Settings->WatchProperty(Settings->VolumeCorrection, [this](float) { bResultValid = false; })
133 Вызывает Settings->WatchProperty(Settings->UVMode, [this](EGroomToMeshUVMode) { bResultValid = false; })
135 Вызывает Settings->WatchProperty(Settings->bSimplify, [this](bool) { bResultValid = false; })
136 Вызывает Settings->WatchProperty(Settings->VertexCount, [this](int32) { bResultValid = false; })
138 Вызывает Settings->WatchProperty(Settings->bShowSideBySide, [this](bool) { bResultValid = false; })
139 Вызывает Settings->WatchProperty(Settings->bShowGuides, [this](bool) { bResultValid = false; })
140 Вызывает Settings->WatchProperty(Settings->bShowUVs, [this](bool) { bVisualizationChanged = true; })
142 Записывает в bResultValid значение false
143 Записывает в bVisualizationChanged значение true
145 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Convert a Groom to a Static Mesh"), EToolMessageLevel::UserNotification)
```

<a id="sym-250978"></a>

## UGroomToMeshTool::Setup::__anonfa3342780102

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 118 · function

```
UGroomToMeshTool::Setup::__anonfa3342780102(int32)
```

Лямбда AST · строки 118–118

```
118 Захват лямбды — [this]
118 Записывает в bResultValid значение false
```

<a id="sym-250979"></a>

## UGroomToMeshTool::Setup::__anonfa3342780202

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 119 · function

```
UGroomToMeshTool::Setup::__anonfa3342780202(float)
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — [this]
119 Записывает в bResultValid значение false
```

<a id="sym-250980"></a>

## UGroomToMeshTool::Setup::__anonfa3342780302

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 120 · function

```
UGroomToMeshTool::Setup::__anonfa3342780302(float)
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — [this]
120 Записывает в bResultValid значение false
```

<a id="sym-250981"></a>

## UGroomToMeshTool::Setup::__anonfa3342780402

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 122 · function

```
UGroomToMeshTool::Setup::__anonfa3342780402(bool)
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — [this]
122 Записывает в bResultValid значение false
```

<a id="sym-250982"></a>

## UGroomToMeshTool::Setup::__anonfa3342780502

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 123 · function

```
UGroomToMeshTool::Setup::__anonfa3342780502(float)
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — [this]
123 Записывает в bResultValid значение false
```

<a id="sym-250983"></a>

## UGroomToMeshTool::Setup::__anonfa3342780602

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 124 · function

```
UGroomToMeshTool::Setup::__anonfa3342780602(float)
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — [this]
124 Записывает в bResultValid значение false
```

<a id="sym-250984"></a>

## UGroomToMeshTool::Setup::__anonfa3342780702

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 126 · function

```
UGroomToMeshTool::Setup::__anonfa3342780702(bool)
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [this]
126 Записывает в bResultValid значение false
```

<a id="sym-250985"></a>

## UGroomToMeshTool::Setup::__anonfa3342780802

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 127 · function

```
UGroomToMeshTool::Setup::__anonfa3342780802(TSoftObjectPtr<AStaticMeshActor>)
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — [this]
127 Записывает в bResultValid значение false
```

<a id="sym-250986"></a>

## UGroomToMeshTool::Setup::__anonfa3342780902

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 129 · function

```
UGroomToMeshTool::Setup::__anonfa3342780902(bool)
```

Лямбда AST · строки 129–129

```
129 Захват лямбды — [this]
129 Записывает в bResultValid значение false
```

<a id="sym-250987"></a>

## UGroomToMeshTool::Setup::__anonfa3342780a02

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 130 · function

```
UGroomToMeshTool::Setup::__anonfa3342780a02(float)
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — [this]
130 Записывает в bResultValid значение false
```

<a id="sym-250988"></a>

## UGroomToMeshTool::Setup::__anonfa3342780b02

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 131 · function

```
UGroomToMeshTool::Setup::__anonfa3342780b02(float)
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — [this]
131 Записывает в bResultValid значение false
```

<a id="sym-250989"></a>

## UGroomToMeshTool::Setup::__anonfa3342780c02

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 133 · function

```
UGroomToMeshTool::Setup::__anonfa3342780c02(EGroomToMeshUVMode)
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [this]
133 Записывает в bResultValid значение false
```

<a id="sym-250990"></a>

## UGroomToMeshTool::Setup::__anonfa3342780d02

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 135 · function

```
UGroomToMeshTool::Setup::__anonfa3342780d02(bool)
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — [this]
135 Записывает в bResultValid значение false
```

<a id="sym-250991"></a>

## UGroomToMeshTool::Setup::__anonfa3342780e02

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 136 · function

```
UGroomToMeshTool::Setup::__anonfa3342780e02(int32)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [this]
136 Записывает в bResultValid значение false
```

<a id="sym-250992"></a>

## UGroomToMeshTool::Setup::__anonfa3342780f02

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 138 · function

```
UGroomToMeshTool::Setup::__anonfa3342780f02(bool)
```

Лямбда AST · строки 138–138

```
138 Захват лямбды — [this]
138 Записывает в bResultValid значение false
```

<a id="sym-250993"></a>

## UGroomToMeshTool::Setup::__anonfa3342781002

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 139 · function

```
UGroomToMeshTool::Setup::__anonfa3342781002(bool)
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [this]
139 Записывает в bResultValid значение false
```

<a id="sym-250994"></a>

## UGroomToMeshTool::Setup::__anonfa3342781102

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 140 · function

```
UGroomToMeshTool::Setup::__anonfa3342781102(bool)
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — [this]
140 Записывает в bVisualizationChanged значение true
```

<a id="sym-250995"></a>

## UGroomToMeshTool::Shutdown

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 152 · function

```
void UGroomToMeshTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 152–188

```
154 Вызывает Settings->SaveProperties(this)
156 Объявляет — FTransformSRT3d Transform(PreviewMesh->GetTransform());
157 Вызывает PreviewMesh->Disconnect()
158 Записывает в PreviewMesh значение nullptr
160 Вызывает PreviewGeom->Disconnect()
161 Записывает в PreviewGeom значение nullptr
163 Если (ShutdownType == EToolShutdownType::Accept )
165   Объявляет — UMaterialInterface* UseMaterial = UMaterial::GetDefaultMaterial(MD_Surface);
167   Объявляет — FString NewName = TargetGroom.IsValid() ? FString::Printf(TEXT("%sMesh"), *TargetGroom->GetName()) : TEXT("Groom Mesh");
170   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("CreateMeshGroom", "Groom To Mesh"))
172   Объявляет — FCreateMeshObjectParams NewMeshObjectParams;
173   Записывает в NewMeshObjectParams.TargetWorld значение TargetWorld
174   Записывает в NewMeshObjectParams.Transform значение (FTransform)Transform
175   Записывает в NewMeshObjectParams.BaseName значение NewName
176   Вызывает NewMeshObjectParams.Materials.Add(UseMaterial)
177   Вызывает NewMeshObjectParams.SetMesh(&CurrentMesh)
178   Объявляет — FCreateMeshObjectResult Result = UE::Modeling::CreateMeshObject(GetToolManager(), MoveTemp(NewMeshObjectParams));
179   Если (Result.IsOK() && Result.NewActor != nullptr)
181     Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), Result.NewActor)
184   Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-250996"></a>

## UGroomToMeshTool::OnTick

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 191 · function

```
void UGroomToMeshTool::OnTick(float DeltaTime)
```

AST · строки 191–204

```
193 Если (bResultValid == false)
195   Вызывает RecalculateMesh()
196   Записывает в bResultValid значение true
199 Если (bVisualizationChanged)
201   Вызывает PreviewMesh->SetMaterial(Settings->bShowUVs ? UVMaterial : MeshMaterial)
202   Записывает в bVisualizationChanged значение false
```

<a id="sym-250997"></a>

## UGroomToMeshTool::Render

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 206 · function

```
void UGroomToMeshTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 206–208

```
207 Пустое тело функции.
```

<a id="sym-250998"></a>

## UGroomToMeshTool::HasAccept

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 211 · function

```
bool UGroomToMeshTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 211–214

```
213 Возвращает true
```

<a id="sym-250999"></a>

## UGroomToMeshTool::CanAccept

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 216 · function

```
bool UGroomToMeshTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 216–219

```
218 Возвращает true
```

<a id="sym-251000"></a>

## FHairPointSetAttributes::Initialize

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 232 · function

```
void FHairPointSetAttributes::Initialize(FDynamicPointSet3d * Parent)
```

AST · строки 232–237

```
234 Записывает в Radius значение MakeUnique<FRadiusAttribute>(Parent)
236 Вызывает RegisterExternalAttribute(Radius.Get())
```

