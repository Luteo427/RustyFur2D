# Записи 178001–179000

[По модулям](README.md) · [Предыдущий том](symbols-0178.md) · [Следующий том](symbols-0180.md)

<a id="sym-178001"></a>

## ProxyLOD::GenerateUVs::__anondcace6830502

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.cpp, строка 479 · function

```
ProxyLOD::GenerateUVs::__anondcace6830502()
```

Лямбда AST · строки 479–490

```
478 Захват лямбды — [&]
480 Объявляет — const size_t NumNewVerts = vb.size();
481 Объявляет — TArray<FVector3f> NewTransferNormalsArray;
482 Вызывает ResizeArray(NewTransferNormalsArray, NumNewVerts)
485 Вызывает DirectX::UVAtlasApplyRemap(InOutMesh.TransferNormal.GetData(), sizeof(FVector3f), NumVerts, NumNewVerts, vertexRemapArray.data(), NewTransferNormalsArray.GetData())
488 Вызывает Swap(NewTransferNormalsArray, InOutMesh.TransferNormal)
```

<a id="sym-178002"></a>

## ProxyLOD::GenerateUVs::__anondcace6830602

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.cpp, строка 494 · function

```
ProxyLOD::GenerateUVs::__anondcace6830602()
```

Лямбда AST · строки 494–505

```
493 Захват лямбды — [&]
495 Объявляет — const size_t NumNewVerts = vb.size();
496 Объявляет — TArray<FVector3f> NewTangentArray;
497 Вызывает ResizeArray(NewTangentArray, NumNewVerts)
500 Вызывает DirectX::UVAtlasApplyRemap(InOutMesh.Tangent.GetData(), sizeof(FVector3f), NumVerts, NumNewVerts, vertexRemapArray.data(), NewTangentArray.GetData())
503 Вызывает Swap(NewTangentArray, InOutMesh.Tangent)
```

<a id="sym-178003"></a>

## ProxyLOD::GenerateUVs::__anondcace6830702

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.cpp, строка 508 · function

```
ProxyLOD::GenerateUVs::__anondcace6830702()
```

Лямбда AST · строки 508–519

```
507 Захват лямбды — [&]
509 Объявляет — const size_t NumNewVerts = vb.size();
510 Объявляет — TArray<FVector3f> NewBiTangentArray;
511 Вызывает ResizeArray(NewBiTangentArray, NumNewVerts)
514 Вызывает DirectX::UVAtlasApplyRemap(InOutMesh.BiTangent.GetData(), sizeof(FVector3f), NumVerts, NumNewVerts, vertexRemapArray.data(), NewBiTangentArray.GetData())
517 Вызывает Swap(NewBiTangentArray, InOutMesh.BiTangent)
```

<a id="sym-178004"></a>

## ProxyLOD::GenerateUVs::__anondcace6830802

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.cpp, строка 527 · function

```
ProxyLOD::GenerateUVs::__anondcace6830802(const ProxyLOD::FIntRange& Range)
```

Лямбда AST · строки 527–533

```
526 Захват лямбды — [&InOutMesh, &facePartitioning]
528 Объявляет — auto& FacePartition = InOutMesh.FacePartition;
529 Цикл — for (int32 f = Range.begin(), F = Range.end(); f < F; ++f)
531   Записывает в FacePartition[f] значение facePartitioning[f]
```

<a id="sym-178005"></a>

## ProxyLOD::GenerateAdjacency

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.cpp, строка 546 · function

```
void ProxyLOD::GenerateAdjacency(const FAOSMesh & AOSMesh,std::vector<uint32> & AdjacencyArray)
```

AST · строки 546–562

```
548 Объявляет — const uint32 NumTris = AOSMesh.GetNumIndexes() / 3;
549 Объявляет — const uint32 AdjacencySize = AOSMesh.GetNumIndexes();
552 Объявляет — std::vector<FVector3f> PosArray;
553 Вызывает AOSMesh.GetPosArray(PosArray)
556 Вызывает AdjacencyArray.resize(AdjacencySize)
559 Объявляет — const float Eps = 0.f;
560 Объявляет — HRESULT hr = DirectX::GenerateAdjacencyAndPointReps(AOSMesh.Indexes, NumTris, (DirectX::XMFLOAT3*)PosArray.data(), PosArray.size(), Eps, NULL /* optional point rep pointer*/, AdjacencyArray.data());
```

<a id="sym-178006"></a>

## ProxyLOD::GenerateAdjacency

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.cpp, строка 564 · function

```
void ProxyLOD::GenerateAdjacency(const FVertexDataMesh & Mesh,std::vector<uint32> & AdjacencyArray)
```

AST · строки 564–580

```
566 Объявляет — const uint32 NumTris = Mesh.Indices.Num() / 3;
567 Объявляет — const uint32 AdjacencySize = Mesh.Indices.Num();
570 Объявляет — const FVector3f* PosArray = Mesh.Points.GetData();
571 Объявляет — const uint32 NumPos = Mesh.Points.Num();
574 Вызывает AdjacencyArray.resize(AdjacencySize)
577 Объявляет — const float Eps = 0.f;
578 Объявляет — HRESULT hr = DirectX::GenerateAdjacencyAndPointReps(Mesh.Indices.GetData(), NumTris, (const DirectX::XMFLOAT3*)PosArray, NumPos, Eps, NULL /* optional point rep pointer*/, AdjacencyArray.data());
```

<a id="sym-178007"></a>

## ProxyLOD::GenerateAdjacency

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.cpp, строка 581 · function

```
void ProxyLOD::GenerateAdjacency(const FMeshDescription & RawMesh,std::vector<uint32> & AdjacencyArray)
```

AST · строки 581–610

```
583 Объявляет — uint32 NumTris = RawMesh.Triangles().Num();
584 Объявляет — const uint32 NumVerts = RawMesh.Vertices().Num();
585 Объявляет — const uint32 AdjacencySize = RawMesh.VertexInstances().Num();
588 Вызывает AdjacencyArray.resize(AdjacencySize)
592 Объявляет — TArrayView<const FVector3f> VertexPositionsAttribute = RawMesh.GetVertexPositions().GetRawArray();
593 Объявляет — TArray<FVector3f> VertexPositions;
594 Вызывает VertexPositions.AddZeroed(NumVerts)
595 Перебор — for (const FVertexID VertexID : RawMesh.Vertices().GetElementIDs())
597   Записывает в VertexPositions[VertexID.GetValue()] значение VertexPositionsAttribute[VertexID]
600 Объявляет — TArray<uint32> Indices;
601 Вызывает Indices.AddZeroed(AdjacencySize)
603 Перебор — for (const FVertexInstanceID VertexInstanceID : RawMesh.VertexInstances().GetElementIDs())
605   Записывает в Indices[VertexInstanceID.GetValue()] значение RawMesh.GetVertexInstanceVertex(VertexInstanceID).GetValue()
608 Объявляет — const float Eps = 0.f;
609 Объявляет — HRESULT hr = DirectX::GenerateAdjacencyAndPointReps(Indices.GetData(), NumTris, (DirectX::XMFLOAT3*)VertexPositions.GetData(), NumVerts, Eps, NULL /* optional point rep pointer*/, AdjacencyArray.data());
```

<a id="sym-178008"></a>

## ProxyLOD::GenerateAdjacenyAndCleanMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.cpp, строка 612 · function

```
bool ProxyLOD::GenerateAdjacenyAndCleanMesh(FVertexDataMesh & InOutMesh,std::vector<uint32> & Adjacency)
```

AST · строки 612–661

```
614 Объявляет — std::vector<uint32_t> dupVerts;
616 Объявляет — uint32 CleanCount = 0;
617 Цикл с условием — while (CleanCount == 0 || (dupVerts.size() != 0 && CleanCount < 5))
619   Операция — CleanCount++
622   Вызывает Adjacency.clear()
623   Вызывает GenerateAdjacency(InOutMesh, Adjacency)
625   Вызывает dupVerts.clear()
626   Объявляет — HRESULT hr = DirectX::Clean(InOutMesh.Indices.GetData(), InOutMesh.Indices.Num() / 3, InOutMesh.Points.Num(), Adjacency.data(), NULL, dupVerts, true /*break bowties*/);
628   Вызывает SplitVertices(InOutMesh, dupVerts)
630   Объявляет — uint32 Offset = InOutMesh.Points.Num();
633   Цикл — for (int32 f = 0; f < InOutMesh.Indices.Num() / 3; ++f)
635     Цикл — for (int32 v = 0; v < 3; ++v)
637       Объявляет — const uint32 Idx = InOutMesh.Indices[3 * f + v];
640       Если (Idx > Offset - 1)
642         Объявляет — const uint32 TriIds[3] = { InOutMesh.Indices[3 * f], InOutMesh.Indices[3 * f + 1], InOutMesh.Indices[3 * f + 2] };
645         Объявляет — FVector3f CenterOfFace = InOutMesh.Points[TriIds[0]] + InOutMesh.Points[TriIds[1]] + InOutMesh.Points[TriIds[2]];
646         Обновляет CenterOfFace операцией /= с 3.f
649         Объявляет — FVector3f PointToCenter = (InOutMesh.Points[Idx] - CenterOfFace);
650         Вызывает PointToCenter.Normalize()
653         Записывает в InOutMesh.Points[Idx] значение InOutMesh.Points[Idx] - 0.0001f * PointToCenter
659 Возвращает (dupVerts.size() == 0)
```

<a id="sym-178009"></a>

## ProxyLOD::GenerateUVs

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.h, строка 34 · prototype

```
bool ProxyLOD::GenerateUVs(FVertexDataMesh & InOutMesh,const FTextureAtlasDesc & InTextureAtlasDesc,const bool bVertexColorParts=false)
```

[Разбор связанной реализации](symbols-0178.md#sym-177996)

Комментарий исходника

```
Primary entry point:
Method that generates new UVs on the FVertexDataMesh according to the parameters specified in the FTextureAtlasDesc
The underlying code uses Isometeric approach (Iso-Charts) in UV generation.

As a debugging option, the updated InOutMesh can have vertex colors that distinguish the various UV charts.

NB: The mesh vertex count may change as vertices are split on UV seams.

@param InOutMesh            Mesh that will be updated by this function, adding UVs
@param InTextureAtlasDesc   Description of the texel resolution of the desired texture atlas.
@param bVertColorParts      Option to add vertex colors according the the chart in the texture atlas, used for debugging.

@return 'true' if the UV generation succeeded,  'false' if it failed.
```

<a id="sym-178010"></a>

## ProxyLOD::GenerateUVs

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.h, строка 60 · prototype

```
bool ProxyLOD::GenerateUVs(FVertexDataMesh & InOutMesh,const FTextureAtlasDesc & TextureAtlasDesc,const bool bVertexColorParts,const float MaxStretch,const size_t MaxChartNumber,const bool bComputeIMTNormal,std::function<HRESULT __cdecl (float percentComplete)> StatusCallBack,float * MaxStretchOut=NULL,size_t * NumChartsOut=NULL)
```

[Разбор связанной реализации](symbols-0178.md#sym-177998)

Комментарий исходника

```
Lower-level entry point:
Method that generates new UVs on the FVertexDataMesh according to the parameters specified in the FTextureAtlasDesc
The underlying code uses Isometeric approach (Iso-Charts) in UV generation.

As a debugging option, the updated InOutMesh can have vertex colors that distinguish the various UV charts.

NB: The mesh vertex count may change as vertices are split on UV seams.

@param InOutMesh            Mesh that will be updated by this function, adding UVs
@param InTextureAtlasDesc   Description of the texel resolution of the desired texture atlas.
@param bVertColorParts      Option to add vertex colors according the the chart in the texture atlas, used for debugging.
@param MaxStretch           The maximum amount of stretch between (0 - none and 1 - any)
@param MaxChartNumber       Maximum number of charts required for the atlas.  If this is 0, will be parameterized solely on stretch. 
                            Note, not a hard limit - isochart will stop when a valid charting is found that is greater or equal to this number.
@param bComputeIMTNormal    Compute a metric tensor from the normals.  Generally not a good thing.
@param StatusCallBack       Allows for termination of the UV generation.
@param MaxStretchOut        Actual max stretch used in computing uvs
@param NumChartsOut         Number of charts actually generated

@return 'true' if the UV generation succeeded,  'false' if it failed.
```

<a id="sym-178011"></a>

## ProxyLOD::GenerateUVs

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.h, строка 95 · prototype

```
bool ProxyLOD::GenerateUVs(const FTextureAtlasDesc & TextureAtlasDesc,const TArray<FVector3f> & VertexBuffer,const TArray<int32> & IndexBuffer,const TArray<int32> & AdjacencyBuffer,TFunction<bool (float)> & Callback,TArray<FVector2D> & UVVertexBuffer,TArray<int32> & UVIndexBuffer,TArray<int32> & VertexRemapArray,float & MaxStretch,int32 & NumCharts)
```

Комментарий исходника

```
Lower-level entry point:
Method that generates new UVs inconstant with the mesh defined by the VertexBuffer/IndexBuffer 
according to the parameters specified in the FTextureAtlasDesc
The underlying code uses Isometeric approach (Iso-Charts) in UV generation.
This assumes that the caller has already generated the mesh adjacency information. 



@param InTextureAtlasDesc   Description of the texel resolution of the desired texture atlas.
@param VertexBuffer         Positions of vertices
@param IndexBuffer          Triangle definitions
@param AdjacencyBuffer      3 entries for each face, each entry is the face index of the face that is adjacent to the given face. -1 means no face.
@param StatusCallBack       Allows for termination of the UV generation.
@param UVVertexBuffer       Resulting UVs
@param UVIndexBuffer        Connectivity for the UVs
@param VertexRemapArray     Array that remaps the vertices split by the UV generation to the source vertices.
@param MaxStretch           On Input, The maximum amount of stretch between (0 - none and 1 - any), on Output the actual max stretch used.
@param MaxChartNumber       On Input Maximum number of charts required for the atlas.  If this is 0, will be parameterized solely on stretch.
                            Note, not a hard limit - isochart will stop when a valid charting is found that is greater or equal to this number.
                            On Output: Number of charts actually generated

@return 'true' if the UV generation succeeded,  'false' if it failed.
```

<a id="sym-178012"></a>

## ProxyLOD::GenerateAdjacenyAndCleanMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.h, строка 115 · prototype

```
bool ProxyLOD::GenerateAdjacenyAndCleanMesh(FVertexDataMesh & InOutMesh,std::vector<uint32> & OutAdjacency)
```

[Разбор связанной реализации](symbols-0179.md#sym-178008)

Комментарий исходника

```
Generate adjacency data needed for the mesh, additionally this may alter the mesh in attempting to 
remove mesh degeneracy problems.  This method is primarily called within GenerateUVs

@param InOutMesh          Mesh to process.
@param OutAdjacency       Adjacency data understood by the DirectX Mesh code.

@return  'true' if the mesh was successfully cleaned of all bow-ties.
```

<a id="sym-178013"></a>

## ProxyLOD::GenerateAdjacency

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.h, строка 125 · prototype

```
void ProxyLOD::GenerateAdjacency(const FVertexDataMesh & InMesh,std::vector<uint32> & OutAdjacencyArray)
```

[Разбор связанной реализации](symbols-0179.md#sym-178006)

Комментарий исходника

```
Generate mesh adjacency used by mesh clean code and uv generation code.
Various mesh types are supported.

@param InOutMesh          Mesh to process.
@param OutAdjacency       Adjacency data understood by the DirectX Mesh code.
```

<a id="sym-178014"></a>

## ProxyLOD::GenerateAdjacency

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.h, строка 126 · prototype

```
void ProxyLOD::GenerateAdjacency(const FAOSMesh & InMesh,std::vector<uint32> & OutAdjacencyArray)
```

[Разбор связанной реализации](symbols-0179.md#sym-178005)

<a id="sym-178015"></a>

## ProxyLOD::GenerateAdjacency

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.h, строка 127 · prototype

```
void ProxyLOD::GenerateAdjacency(const FMeshDescription & InMesh,std::vector<uint32> & OutAdjacencyArray)
```

[Разбор связанной реализации](symbols-0179.md#sym-178007)

<a id="sym-178016"></a>

## ProxyLOD::CreatePartitionArray

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshPartition.h, строка 44 · prototype

```
void ProxyLOD::CreatePartitionArray(const TAOSMesh<VertexType> & InMesh,const PartitionFunctor & Functor,TArray<int32> & OutPartitionArray)
```

[Разбор связанной реализации](symbols-0179.md#sym-178021)

Комментарий исходника

```
Create an array that maps triangle faces to various partitions.

Required Interface
   struct FunctorInterface
   {
       int32 operator()(const FVector (&In)[3]);
       int32 NumPartitions() const ;
    };

@param InMesh             Triangle mesh - the various faces will be assigned to partitions.
@param Functor            The partition functor takes the three verts of a triangle and returns a partition value
                         
@param OutPartitionArray  Has one entry for each face in the mesh - OutPartitionArray[i] indicates the partition assignment 
                          for face 'i'.  Any previous content will be destroyed.
```

<a id="sym-178017"></a>

## ProxyLOD::PartitionMeshSplit

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshPartition.h, строка 64 · prototype

```
void ProxyLOD::PartitionMeshSplit(const TAOSMesh<VertexType> & InMesh,const PartitionFunctor & Functor,TArray<TAOSMesh<VertexType>> & OutMeshArray)
```

[Разбор связанной реализации](symbols-0179.md#sym-178023)

Комментарий исходника

```
Generate an array of meshes that results from applying the partition functor to spatially split the mesh.

Required Interface
   struct FunctorInterface
   {
       int32 operator()(const FVector (&In)[3]);
       int32 NumPartitions() const ;
    };

@param InMesh        Mesh to partition into multiple meshes.
@param Functor       A functor that controls face to partition assignment.
@param OutMeshArray  Array of meshes that corresponds to the original geometry.  Any previous content will be destroyed.
```

<a id="sym-178018"></a>

## ProxyLOD::PartitionOnMajorAxis

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshPartition.h, строка 79 · prototype

```
void ProxyLOD::PartitionOnMajorAxis(const TAOSMesh<VertexType> & InMesh,const ProxyLOD::FBBox & InBBox,uint32 InNumPartitions,TArray<TAOSMesh<VertexType>> & OutMeshArray)
```

[Разбор связанной реализации](symbols-0179.md#sym-178029)

Комментарий исходника

```
Decompose the bbox into "NumPartitions" equal sized blocks along the major axis, numbered [0.. NumPartitions-1].
A triangle is assigned to the partition with smallest id number that contains one of its verts.
On return ResultMeshArray will hold a unique mesh for each logical partition.

@param InMesh        Mesh to partition into multiple meshes.
@param InBBox        The bounds that are subdivided into spatial partitions.
@param OutMeshArray  Array of meshes that corresponds to the original geometry.  Any previous content will be destroyed.
```

<a id="sym-178019"></a>

## ProxyLOD::MergeMeshArray

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshPartition.h, строка 95 · prototype

```
bool ProxyLOD::MergeMeshArray(TArray<TAOSMesh<VertexType>> & InMeshArray,TAOSMesh<VertexType> & OutMesh)
```

[Разбор связанной реализации](symbols-0179.md#sym-178030)

Комментарий исходника

```
Merges the input MeshArray into a single mesh.

NB: Note this destroys the input mesh array 
NB: the resulting mesh has split verts on the seams of the merge.

@param InMeshArray  Array of meshes.  Will be destroyed.
@param OutMesh      Container holding the union of all meshes.  Will have split verts on seams.
```

<a id="sym-178020"></a>

## ProxyLOD::MergeMeshArray

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshPartition.h, строка 112 · prototype

```
bool ProxyLOD::MergeMeshArray(TArray<TAOSMesh<VertexType>> & InMeshArray,const TArray<int32> * InSeamVertArrayOfArrays,TAOSMesh<VertexType> & OutMesh)
```

[Разбор связанной реализации](symbols-0179.md#sym-178031)

Комментарий исходника

```
Merges the input MeshArray into a single mesh.  This function makes use of tagged vertexes, called seam verts 
that have been identified as having a duplicate vertex in at least one other mesh.  In use these seam verts are
identified by the simplifier as "locked" verts.

NB: the duplicate locked verts should be eliminated.

@param InMeshArray  Array of meshes.  Will be destroyed
@param InSeamVerts  Array of Arrays of seam vertex identifiers.  One array of seam vertexes for each mesh
                    in the mesh array.  These are special tags that indicate a duplicate (also taged) vertex should exist
                    in at least one of the other meshes.

@param OutMesh      On return this should hold a fully merged mesh - all "seam" vertices should be merged.
```

<a id="sym-178021"></a>

## ProxyLOD::CreatePartitionArray

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshPartition.h, строка 122 · function

```
void ProxyLOD::CreatePartitionArray(const TAOSMesh<VertexType> & Mesh,const PartitionFunctor & Functor,TArray<int32> & PartitionArray)
```

AST · строки 122–152

```
128 Объявляет — const int32 NumTris = Mesh.GetNumIndexes() / 3;
132 Вызывает ResizeArray(PartitionArray, NumTris)
134 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FIntRange(0, NumTris), [&Mesh, &Functor, &PartitionArray](const ProxyLOD::FIntRange& Range) { const VertexType* VertArray = Mesh.Vertexes; const uint32* IndexArray = Mesh.Indexes; // loop over the tris for (int32 tri = Range.begin(), Tri = Range.end(); tri < Tri; ++tri) { int32 Offset = tri * 3; uint32 Idxs[3] = { IndexArray[Offset], IndexArray[Offset + 1], IndexArray[Offset + 2] }; FVector Verts[3] = { (FVector)VertArray[Idxs[0]].GetPos(), (FVector)VertArray[Idxs[1]].GetPos(), (FVector)VertArray[Idxs[2]].GetPos() }; PartitionArray[tri] = Functor(Verts); } })
```

<a id="sym-178022"></a>

## ProxyLOD::CreatePartitionArray::__anone1385c230102

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshPartition.h, строка 135 · function

```
ProxyLOD::CreatePartitionArray::__anone1385c230102(const ProxyLOD::FIntRange& Range)
```

Лямбда AST · строки 135–150

```
134 Захват лямбды — [&Mesh, &Functor, &PartitionArray]
136 Объявляет — const VertexType* VertArray = Mesh.Vertexes;
137 Объявляет — const uint32* IndexArray = Mesh.Indexes;
141 Цикл — for (int32 tri = Range.begin(), Tri = Range.end(); tri < Tri; ++tri)
143   Объявляет — int32 Offset = tri * 3;
144   Объявляет — uint32 Idxs[3] = { IndexArray[Offset], IndexArray[Offset + 1], IndexArray[Offset + 2] };
146   Объявляет — FVector Verts[3] = { (FVector)VertArray[Idxs[0]].GetPos(), (FVector)VertArray[Idxs[1]].GetPos(), (FVector)VertArray[Idxs[2]].GetPos() };
148   Записывает в PartitionArray[tri] значение Functor(Verts)
```

<a id="sym-178023"></a>

## ProxyLOD::PartitionMeshSplit

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshPartition.h, строка 156 · function

```
void ProxyLOD::PartitionMeshSplit(const TAOSMesh<VertexType> & SrcMesh,const PartitionFunctor & Functor,TArray<TAOSMesh<VertexType>> & ResultMeshArray)
```

AST · строки 156–232

```
160 Операция — typedef TAOSMesh<VertexType> MeshType;
162 Объявляет — const int32 NumPartitions = Functor.NumPartitions();
166 Объявляет — TArray<int32> PartitionArray;
170 Вызывает CreatePartitionArray(SrcMesh, Functor, PartitionArray)
174 Вызывает ResultMeshArray.Empty(NumPartitions)
176 Вызывает ResultMeshArray.AddZeroed(NumPartitions)
182 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FIntRange(0, NumPartitions), [&SrcMesh, &PartitionArray, &ResultMeshArray](const ProxyLOD::FIntRange& Range) { // loop over the partitions. for (int32 p = Range.begin(), P = Range.end(); p < P; ++p) { std::vector<VertexType> TmpVertArray; std::vector<uint32> TmpIdxArray; std::unordered_map<uint32, uint32> IndxMap; // maps index in old vert array to index in local vert array. for (int32 i = 0, I = PartitionArray.Num(); i < I; ++i) { // if triangle belongs to this partition, // add it to the TmpIdxArray and add any new verts to the TmpVertArray if (PartitionArray[i] == p) { // the three verts for (int32 v = i * 3; v < (i + 1) * 3; ++v) { const auto VertIdx = SrcMesh.Indexes[v]; auto LocalIdxItr = IndxMap.find(VertIdx); // we already have this vertex if (LocalIdxItr != IndxMap.end()) { TmpIdxArray.push_back(LocalIdxItr->second); } else { // add this vertex to our vertex array TmpVertArray.push_back(SrcMesh.Vertexes[VertIdx]); uint32 LocalIdx = TmpVertArray.size() - 1; TmpIdxArray.push_back(LocalIdx); IndxMap[VertIdx] = LocalIdx; } } } } // Copy the results into the Mesh MeshType& Mesh = ResultMeshArray[p]; Mesh.Resize(TmpVertArray.size(), TmpIdxArray.size() / 3); for (int32 i = 0; i < TmpVertArray.size(); ++i) Mesh.Vertexes[i] = TmpVertArray[i]; for (int32 i = 0; i < TmpIdxArray.size(); ++i) Mesh.Indexes[i] = TmpIdxArray[i]; } })
```

<a id="sym-178024"></a>

## ProxyLOD::PartitionMeshSplit::__anone1385c230202

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshPartition.h, строка 183 · function

```
ProxyLOD::PartitionMeshSplit::__anone1385c230202(const ProxyLOD::FIntRange& Range)
```

Лямбда AST · строки 183–230

```
182 Захват лямбды — [&SrcMesh, &PartitionArray, &ResultMeshArray]
185 Цикл — for (int32 p = Range.begin(), P = Range.end(); p < P; ++p)
188   Объявляет — std::vector<VertexType> TmpVertArray;
189   Объявляет — std::vector<uint32> TmpIdxArray;
190   Объявляет — std::unordered_map<uint32, uint32> IndxMap;
192   Цикл — for (int32 i = 0, I = PartitionArray.Num(); i < I; ++i)
196     Если (PartitionArray[i] == p)
199       Цикл — for (int32 v = i * 3; v < (i + 1) * 3; ++v)
201         Объявляет — const auto VertIdx = SrcMesh.Indexes[v];
202         Объявляет — auto LocalIdxItr = IndxMap.find(VertIdx);
205         Если (LocalIdxItr != IndxMap.end())
207           Вызывает TmpIdxArray.push_back(LocalIdxItr->second)
209         Иначе
212           Вызывает TmpVertArray.push_back(SrcMesh.Vertexes[VertIdx])
213           Объявляет — uint32 LocalIdx = TmpVertArray.size() - 1;
214           Вызывает TmpIdxArray.push_back(LocalIdx)
215           Записывает в IndxMap[VertIdx] значение LocalIdx
222   Объявляет — MeshType& Mesh = ResultMeshArray[p];
223   Вызывает Mesh.Resize(TmpVertArray.size(), TmpIdxArray.size() / 3)
225   Цикл — for (int32 i = 0; i < TmpVertArray.size(); ++i)
225     Записывает в Mesh.Vertexes[i] значение TmpVertArray[i]
226   Цикл — for (int32 i = 0; i < TmpIdxArray.size(); ++i)
226     Записывает в Mesh.Indexes[i] значение TmpIdxArray[i]
```

<a id="sym-178025"></a>

## ProxyLOD::FMajorAxisPartitionFunctor::FMajorAxisPartitionFunctor

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshPartition.h, строка 239 · function

```
ProxyLOD::FMajorAxisPartitionFunctor::FMajorAxisPartitionFunctor(const ProxyLOD::FBBox & BBox,const int32 NumPartitions)
```

AST · строки 239–249

```
240 Инициализирует — : Num(NumPartitions)
243 Записывает в MajorIndex значение BBox.maxExtent()
245 Записывает в Min значение BBox.min()[MajorIndex]
247 Записывает в NumOnLength значение float(NumPartitions) / (BBox.max()[MajorIndex] - Min)
```

<a id="sym-178026"></a>

## ProxyLOD::FMajorAxisPartitionFunctor::FMajorAxisPartitionFunctor

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshPartition.h, строка 250 · function

```
ProxyLOD::FMajorAxisPartitionFunctor::FMajorAxisPartitionFunctor(const FMajorAxisPartitionFunctor & other)
```

AST · строки 250–252

```
250 Инициализирует — : Num(other.Num), MajorIndex(other.MajorIndex), Min(other.Min), NumOnLength(other.NumOnLength)
252 Пустое тело функции.
```

<a id="sym-178027"></a>

## ProxyLOD::FMajorAxisPartitionFunctor::operator ()

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshPartition.h, строка 254 · function

```
int32 ProxyLOD::FMajorAxisPartitionFunctor::operator ()(const FVector (& Verts)[3]) const
```

AST · строки 254–261

```
257 Объявляет — float SmallestVert = FMath::Min3(Verts[0][MajorIndex], Verts[1][MajorIndex], Verts[2][MajorIndex]);
258 Объявляет — const int32 PartitionValue = FMath::FloorToInt(NumOnLength * (SmallestVert - Min));
260 Возвращает FMath::Clamp(PartitionValue, 0, Num - 1)
```

<a id="sym-178028"></a>

## ProxyLOD::FMajorAxisPartitionFunctor::NumPartitions

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshPartition.h, строка 263 · function

```
int32 ProxyLOD::FMajorAxisPartitionFunctor::NumPartitions() const
```

AST · строки 263–263

```
263 Возвращает Num
```

<a id="sym-178029"></a>

## ProxyLOD::PartitionOnMajorAxis

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshPartition.h, строка 275 · function

```
void ProxyLOD::PartitionOnMajorAxis(const TAOSMesh<VertexType> & SrcMesh,const ProxyLOD::FBBox & BBox,uint32 NumPartitions,TArray<TAOSMesh<VertexType>> & ResultMeshArray)
```

AST · строки 275–289

```
283 Объявляет — FMajorAxisPartitionFunctor PartitionFunctor(BBox, NumPartitions);
287 Вызывает PartitionMeshSplit(SrcMesh, PartitionFunctor, ResultMeshArray)
```

<a id="sym-178030"></a>

## ProxyLOD::MergeMeshArray

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshPartition.h, строка 293 · function

```
bool ProxyLOD::MergeMeshArray(TArray<TAOSMesh<VertexType>> & MeshArray,TAOSMesh<VertexType> & ResultMesh)
```

AST · строки 293–342

```
297 Объявляет — const int32 NumMeshes = MeshArray.Num();
298 Объявляет — TArray<uint32> VrtOffsets;
299 Объявляет — TArray<uint32> IdxOffsets;
301 Вызывает ResizeArray(VrtOffsets, NumMeshes + 1)
302 Вызывает ResizeArray(IdxOffsets, NumMeshes + 1)
304 Записывает в VrtOffsets[0] значение 0
304 Записывает в IdxOffsets[0] значение 0
306 Цикл — for (int32 i = 0; i < NumMeshes; ++i)
308   Объявляет — const auto& Mesh = MeshArray[i];
310   Записывает в VrtOffsets[i + 1] значение VrtOffsets[i] + Mesh.GetNumVertexes()
311   Записывает в IdxOffsets[i + 1] значение IdxOffsets[i] + Mesh.GetNumIndexes()
315 Если (VrtOffsets[NumMeshes] == 0)
315   Возвращает false
317 Вызывает ResultMesh.Resize(VrtOffsets[NumMeshes] /*vert count*/, IdxOffsets[NumMeshes] / 3 /*face count*/)
319 Цикл — for (int32 m = 0; m < NumMeshes; ++m)
321   Объявляет — auto& Mesh = MeshArray[m];
324   Объявляет — uint32 VOffset = VrtOffsets[m];
325   Цикл — for (uint32 v = 0; v < Mesh.GetNumVertexes(); ++v)
327     Записывает в ResultMesh.Vertexes[VOffset + v] значение Mesh.Vertexes[v]
331   Объявляет — uint32 IOffset = IdxOffsets[m];
332   Цикл — for (uint32 i = 0; i < Mesh.GetNumIndexes(); ++i)
334     Записывает в ResultMesh.Indexes[IOffset + i] значение VOffset + Mesh.Indexes[i]
338   Вызывает Mesh.Empty()
341 Возвращает true
```

<a id="sym-178031"></a>

## ProxyLOD::MergeMeshArray

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshPartition.h, строка 347 · function

```
bool ProxyLOD::MergeMeshArray(TArray<TAOSMesh<VertexType>> & MeshArray,const TArray<int32> * SeamVertArrayOfArrays,TAOSMesh<VertexType> & ResultMesh)
```

AST с фрагментами · строки 347–558

```
352 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::MergeMeshArray) const
353 Объявляет — int32 NumPartitions = MeshArray.Num();
356 Вызывает ResultMesh.Empty()
360 Объявляет — int32 NumSeamVerts = 0;
361 Цикл — for (int32 i = 0; i < NumPartitions; ++i)
363   Обновляет NumSeamVerts операцией += с SeamVertArrayOfArrays[i].Num()
368 Если (NumSeamVerts == 0)
370   Вызывает MergeMeshArray(MeshArray, ResultMesh)
371   Возвращает true
376 Объявляет — const int32 MeshSectionCount = MeshArray.Num();
383 Объявляет — TArray<uint32> SeamVerts;
384 Вызывает ResizeArray(SeamVerts, NumSeamVerts)
386 Объявляет — int32 VertOffset = 0;
387 Объявляет — int32 DstOffset = 0;
388 Цикл — for (int32 i = 0; i < MeshSectionCount; ++i)
390   Объявляет — const TArray<int32>& SeamVertArray = SeamVertArrayOfArrays[i];
391   Объявляет — const int32 NumLocalSeamVerts = SeamVertArray.Num();
393   Цикл — for (int32 j = 0; j < NumLocalSeamVerts; ++j)
395     Записывает в SeamVerts[j + DstOffset] значение VertOffset + SeamVertArray[j]
398   Обновляет VertOffset операцией += с MeshArray[i].GetNumVertexes()
399   Обновляет DstOffset операцией += с NumLocalSeamVerts
404 Объявляет — TAOSMesh<VertexType> TmpMesh;
409 Вызывает MergeMeshArray(MeshArray, TmpMesh)
413 Объявляет — FHashTable PositionHashTable(1024, NumSeamVerts);
415 Объявляет — auto HashPoint = [](const FVector& Pos) ->uint32 { union { float f; uint32 i; } x; union { float f; uint32 i; } y; union { float f; uint32 i; } z; x.f = Pos.X; y.f = Pos.Y; z.f = Pos.Z; return Murmur32({ x.i, y.i, z.i }); };
431 Объявляет — TArray<uint32> PositionHashValues;
432 Вызывает ResizeArray(PositionHashValues, NumSeamVerts)
433 Цикл — for (int32 i = 0; i < NumSeamVerts; ++i)
436   Объявляет — const uint32 VertId = SeamVerts[i];
437   Объявляет — const FVector& Position = (FVector)TmpMesh.Vertexes[VertId].Position;
438   Объявляет — const uint32 HashValue = HashPoint(Position);
439   Записывает в PositionHashValues[i] значение HashValue
440   Вызывает PositionHashTable.Add(HashValue, VertId)
450 Объявляет — TArray<uint32> RegularVertIds;
451 Вызывает ResizeArray(RegularVertIds, NumSeamVerts)
453 Цикл — for (int32 i = 0; i < NumSeamVerts; ++i)
455   Объявляет — const uint32 VertId = SeamVerts[i];
456   Объявляет — const FVector& Position = (FVector)TmpMesh.Vertexes[VertId].Position;
457   Объявляет — const int32 HashValue = PositionHashValues[i];
460   Объявляет — TArray<uint32, TInlineAllocator<4> > Duplicates;
461   Цикл — for (uint32 j = PositionHashTable.First(HashValue); PositionHashTable.IsValid(j); j = PositionHashTable.Next(j))
463     Если (j != VertId)
465       Объявляет — const FVector& OtherPosition = (FVector)TmpMesh.Vertexes[j].Position;
468       Если (Position == OtherPosition)
470         Вызывает Duplicates.Push(j)
478   Объявляет — uint32 RemapValue = VertId;
479   Цикл — for (int32 j = 0; j < Duplicates.Num(); ++j)
481     Записывает в RemapValue значение FMath::Min(RemapValue, Duplicates[j])
484   Записывает в RegularVertIds[i] значение RemapValue
489 Объявляет — TArray<uint32> VertMap;
490 Вызывает ResizeArray(VertMap, TmpMesh.GetNumVertexes())
492 Цикл — for (int32 i = 0; i < VertMap.Num(); ++i)
492   Записывает в VertMap[i] значение (uint32)i
494 Цикл — for (int32 i = 0; i < NumSeamVerts; ++i)
496   Объявляет — uint32 OldVertIdx = SeamVerts[i];
497   Объявляет — uint32 RegularIdx = RegularVertIds[i];
499   Записывает в VertMap[OldVertIdx] значение RegularIdx
505 Цикл — for (uint32 i = 0; i < TmpMesh.GetNumIndexes(); ++i)
507   Записывает в TmpMesh.Indexes[i] значение VertMap[TmpMesh.Indexes[i]]
513 Объявляет — TArray<uint32> TmpIndexArray;
514 Вызывает ResizeArray(TmpIndexArray, TmpMesh.GetNumIndexes())
516 Объявляет — std::vector<VertexType> TmpVertArray;
518 Объявляет — std::unordered_map<uint32, uint32> VertexCompactMap;
520 Цикл — for (uint32 Idx = 0; Idx < TmpMesh.GetNumIndexes(); ++Idx)
522   Объявляет — const uint32 OldVertId = TmpMesh.Indexes[Idx];
524   Объявляет — auto VertIdItr = VertexCompactMap.find(OldVertId);
527   Если (VertIdItr != VertexCompactMap.end())
529     Записывает в TmpIndexArray[Idx] значение VertIdItr->second
531   Иначе
534     Вызывает TmpVertArray.push_back(TmpMesh.Vertexes[OldVertId])
535     Объявляет — uint32 VertId = TmpVertArray.size() - 1;
536     Записывает в TmpIndexArray[Idx] значение VertId
537     Записывает в VertexCompactMap[OldVertId] значение VertId
542 Вызывает ResultMesh.Resize(TmpVertArray.size(), TmpIndexArray.Num() / 3)
546 Цикл — for (uint32 i = 0; i < ResultMesh.GetNumVertexes(); ++i)
548   Записывает в ResultMesh.Vertexes[i] значение TmpVertArray[i]
552 Цикл — for (uint32 i = 0; i < ResultMesh.GetNumIndexes(); ++i)
554   Записывает в ResultMesh.Indexes[i] значение TmpIndexArray[i]
557 Возвращает true
```

<a id="sym-178032"></a>

## ProxyLOD::MergeMeshArray::__anone1385c230302

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshPartition.h, строка 416 · function

```
uint32 ProxyLOD::MergeMeshArray::__anone1385c230302(const FVector& Pos)
```

Лямбда AST · строки 416–426

```
415 Захват лямбды — []
417 Объявляет — union { float f; uint32 i; } x;
418 Объявляет — union { float f; uint32 i; } y;
419 Объявляет — union { float f; uint32 i; } z;
421 Записывает в x.f значение Pos.X
422 Записывает в y.f значение Pos.Y
423 Записывает в z.f значение Pos.Z
425 Возвращает Murmur32({ x.i, y.i, z.i })
```

<a id="sym-178033"></a>

## OffsetSDF

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshSDFConversions.cpp, строка 24 · function

```
openvdb::FloatGrid::Ptr OffsetSDF(const openvdb::FloatGrid::Ptr InSDFVolume,const double WSOffset,const double ResultVoxelSize)
```

AST с фрагментами · строки 24–53

```
26 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(OffsetSDF) // Extract the iso-surface with offset DilationInVoxels. // The voxel size in world space units : taking the first element is okay, since the voxels are square. const
31 Объявляет — double VoxelSize = InSDFVolume->transform().voxelSize()[0];
34 Вызывает checkSlow(2. * VoxelSize > WSOffset && 2. * VoxelSize > -WSOffset)
36 Объявляет — const double IsoValue = WSOffset;
38 Объявляет — FMixedPolyMesh MixedPolyMesh;
40 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OpenVDB::VolumeToMesh)
41 Вызывает openvdb::tools::volumeToMesh(*InSDFVolume, MixedPolyMesh.Points, MixedPolyMesh.Triangles, MixedPolyMesh.Quads, IsoValue, 0.001)
45 Объявляет — openvdb::FloatGrid::Ptr OutSDFVolume = openvdb::FloatGrid::create(*InSDFVolume);
46 Вызывает OutSDFVolume->setTransform(openvdb::math::Transform::createLinearTransform(ResultVoxelSize))
49 Записывает в MixedPolyMesh.Transform значение OutSDFVolume->transform()
50 Вызывает ProxyLOD::MeshToSDFVolume(MixedPolyMesh, OutSDFVolume->transform(), OutSDFVolume)
52 Возвращает OutSDFVolume
```

<a id="sym-178034"></a>

## ProxyLOD::CloseGaps

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshSDFConversions.cpp, строка 56 · function

```
void ProxyLOD::CloseGaps(openvdb::FloatGrid::Ptr InOutSDFVolume,const double GapRadius,const int32 MaxDilations)
```

AST с фрагментами · строки 56–167

```
69 Если (!InOutSDFVolume)
71   Завершает вызов без значения
76 Объявляет — const double InputVoxelSize = InOutSDFVolume->transform().voxelSize()[0];
80 Если (GapRadius < InputVoxelSize)
82   Завершает вызов без значения
85 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::CloseGaps) const
86 Объявляет — double MaxOffsetInVoxels = 1.5;
90 Объявляет — const double DefaultStepSize = MaxOffsetInVoxels * InputVoxelSize;
91 Объявляет — const int32 DefaultStepNum = FMath::FloorToInt(float( GapRadius / (MaxOffsetInVoxels * InputVoxelSize)));
92 Объявляет — const double DefaultRemainder = GapRadius - DefaultStepNum * DefaultStepSize;
96 Объявляет — const double AltStepSize = (GapRadius - InputVoxelSize) / MaxDilations;
97 Объявляет — const int32 AltStepNum = MaxDilations;
98 Объявляет — const double AltRemainder = InputVoxelSize;
100 Объявляет — const bool bUseDefaultValues = !(MaxDilations < DefaultStepNum);
104 Объявляет — double WorkingStepSize;
105 Объявляет — double WorkingRemainder;
106 Объявляет — double WorkingVoxelSize;
107 Объявляет — int32 StepNum;
108 Если (bUseDefaultValues)
110   Записывает в WorkingStepSize значение DefaultStepSize
111   Записывает в WorkingRemainder значение DefaultRemainder
112   Записывает в WorkingVoxelSize значение InputVoxelSize
113   Записывает в StepNum значение DefaultStepNum
115 Иначе
117   Записывает в WorkingStepSize значение AltStepSize
118   Записывает в WorkingRemainder значение AltRemainder
119   Записывает в WorkingVoxelSize значение AltStepSize / MaxOffsetInVoxels
120   Записывает в StepNum значение AltStepNum
123 Объявляет — openvdb::FloatGrid::Ptr TmpGrid = InOutSDFVolume;
125 Объявляет — const bool bRequireRemainder = (!bUseDefaultValues || WorkingRemainder > 0.1 * InputVoxelSize);
129 Если (bRequireRemainder)
132   Записывает в TmpGrid значение OffsetSDF(TmpGrid, WorkingRemainder, WorkingVoxelSize)
135 Цикл — for (int32 step = 0; step < StepNum; ++step)
137   Записывает в TmpGrid значение OffsetSDF(TmpGrid, WorkingStepSize, WorkingVoxelSize)
142 Цикл — for (int32 step = 0; step < StepNum; ++step)
144   Записывает в TmpGrid значение OffsetSDF(TmpGrid, -WorkingStepSize, WorkingVoxelSize)
147 Если (bRequireRemainder)
150   Записывает в TmpGrid значение OffsetSDF(TmpGrid, -WorkingRemainder, InputVoxelSize)
156 Записывает в TmpGrid значение OffsetSDF(TmpGrid, -.5 * InputVoxelSize, InputVoxelSize)
160 Вызывает openvdb::tools::csgUnion(*InOutSDFVolume, *TmpGrid)
164 Объявляет — const float HalfBandWidth = 2.f;
165 Вызывает openvdb::tools::pruneLevelSet(InOutSDFVolume->tree(), HalfBandWidth, -HalfBandWidth)
```

<a id="sym-178035"></a>

## ProxyLOD::RemoveClipped

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshSDFConversions.cpp, строка 169 · function

```
void ProxyLOD::RemoveClipped(openvdb::FloatGrid::Ptr InOutSDFVolume,openvdb::FloatGrid::Ptr ClippingVolume)
```

AST с фрагментами · строки 169–181

```
171 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::RemoveClipped)
175 Вызывает openvdb::tools::csgDifference(*InOutSDFVolume, *ClippingVolume, true)
179 Объявляет — const float HalfBandWidth = 2.f;
180 Вызывает openvdb::tools::pruneLevelSet(InOutSDFVolume->tree(), HalfBandWidth, -HalfBandWidth)
```

<a id="sym-178036"></a>

## ProxyLOD::MeshToSDFVolume

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshSDFConversions.h, строка 27 · prototype

```
bool ProxyLOD::MeshToSDFVolume(const SrcMeshType & InMesh,const openvdb::math::Transform & InTransform,openvdb::FloatGrid::Ptr & OutSDFGrid,openvdb::Int32Grid * OutPolyIndexGrid=nullptr)
```

[Разбор связанной реализации](symbols-0179.md#sym-178041)

Комментарий исходника

```
Generate a single sparse Signed Distance Field (SDF) Grid from the polys managed by InMesh,  
Optionally store the index of the closest poly is recorded in a sparse PolyIndexGrid.  

@param  InMesh			Source polygons to be voxelized.
@param  OutSDFGrid        Resulting sparse signed distance field.
@param  OutPolyIndexGrid  Optional resulting sparse grid. For each voxel with valid distance in the OutSDFGrid
                          the index of the closest poly will be recorded in the corresponding voxel 
                          of the OutPolyIndedGrid.

@retun 'true' is success, 'false' will generally be an out of memory error.
```

<a id="sym-178037"></a>

## ProxyLOD::SDFVolumeToMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshSDFConversions.h, строка 44 · prototype

```
void ProxyLOD::SDFVolumeToMesh(const openvdb::FloatGrid::ConstPtr InSDFVolume,const double IsoValue,const double AdaptivityValue,DstMeshType & OutMesh)
```

[Разбор связанной реализации](symbols-0179.md#sym-178042)

Комментарий исходника

```
Extract the isosurface (=IsoValue) of the given SDF volume, in the form of triangle mesh.

NB: This produces geometry only, and ignores Tangents, Texture Coordinates and Colors etc. 

@param  InSDFVolume       Sparse signed distance field: voxel based representation of geometry.  
@param  IsoValue          Indicates the surface defined by this distance value.
@param  AdaptivityValue   Internal adaptivity attempts to simplify regions of low curvature. 
                          Local face normals are compared using this value as a threshold.
@param  OutMesh           Resulting triangular mesh that is consistent with the surface defined by the iso-value.
```

<a id="sym-178038"></a>

## ProxyLOD::ExtractIsosurfaceWithNormals

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshSDFConversions.h, строка 62 · prototype

```
void ProxyLOD::ExtractIsosurfaceWithNormals(const openvdb::FloatGrid::ConstPtr InSDFVolume,const double IsoValue,const double Adaptivity,TAOSMesh<AOSVertexType> & OutMesh)
```

[Разбор связанной реализации](symbols-0179.md#sym-178043)

Комментарий исходника

```
Extract the isosurface (=IsoValue) of the given SDF volume, in the form of triangle mesh and adds
very simple vertex normals.

NB: This produces geometry only, and ignores Tangents, Texture Coordinates and Colors etc.

@param  InSDFVolume       Sparse signed distance field: voxel based representation of geometry.
@param  IsoValue          Indicates the surface defined by this distance value.
@param  AdaptivityValue   Internal adaptivity attempts to simplify regions of low curvature.
                          Local face normals are compared using this value as a threshold.
@param  OutMesh           Resulting triangular mesh that is consistent with the surface defined by the iso-value.
```

<a id="sym-178039"></a>

## ProxyLOD::CloseGaps

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshSDFConversions.h, строка 85 · prototype

```
void ProxyLOD::CloseGaps(openvdb::FloatGrid::Ptr InOutSDFVolume,const double GapRadius,const int32 MaxDilations)
```

[Разбор связанной реализации](symbols-0179.md#sym-178034)

Комментарий исходника

```
Updates the InOutSDFVollume to potentially close small holes and gaps in the iso-surface.

This is particularly useful when processing distant buildings (where the doors
and windows may only be a few voxels in size).  In this case, closing the openings
may result in a water-tight mesh and thus remove interior geometry.

NB: In addition to closing holes, this may merge nearby separate objects.

@param InOutSDFVolume      Signed distance field that will be altered
@param GapRadius           1/2 the length scale of the gap or hole size.
@param MaxDilations        The max allowed number of dilation/erosion pairs,

NB: If the GapRadius is large compared with the voxelsize of the input volume, 
the dilations and erosions will be done with a larger voxelsize (as determined
by MaxDilations).
```

<a id="sym-178040"></a>

## ProxyLOD::RemoveClipped

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshSDFConversions.h, строка 96 · prototype

```
void ProxyLOD::RemoveClipped(openvdb::FloatGrid::Ptr InOutSDFVolume,openvdb::FloatGrid::Ptr ClippingVolume)
```

[Разбор связанной реализации](symbols-0179.md#sym-178035)

Комментарий исходника

```
Update the InOutSDFVolume by doing a CSG difference with the Clipping volume.

NB: In addition to altering the InOutSDFVolume, this may destroy the clipping volume

@param InOutSDFVolume     Signed distance field representing the interesting geometry.
@param ClippingVolume     Signed distance field representing the region to be subtracted from the interesting geometry.
```

<a id="sym-178041"></a>

## ProxyLOD::MeshToSDFVolume

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshSDFConversions.h, строка 101 · function

```
bool ProxyLOD::MeshToSDFVolume(const SrcMeshType & InMesh,const openvdb::math::Transform & InTransform,openvdb::FloatGrid::Ptr & SDFGrid,openvdb::Int32Grid * PolyIndexGrid)
```

AST с фрагментами · строки 101–135

```
103 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::MeshToSDFVolume)
105 Объявляет — bool bSuccess = true;
106 Защищённый блок — try
108   Объявляет — const float HalfBandWidth = 2.f;
109   Объявляет — int Flags = 0;
111   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OpenVDB::MeshToVolume)
112   Записывает в SDFGrid значение openvdb::tools::meshToVolume<openvdb::FloatGrid>(InMesh, InTransform, HalfBandWidth /*exterior*/, HalfBandWidth/*interior*/, Flags, PolyIndexGrid)
117   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OpenVDB::PruneLevelSet)
118   Вызывает openvdb::tools::pruneLevelSet(SDFGrid->tree(), HalfBandWidth, -HalfBandWidth)
121   Обработчик исключения — catch (std::bad_alloc&)
123     Записывает в bSuccess значение false
124     Если (SDFGrid)
126       Вызывает SDFGrid->tree().clear()
128     Если (PolyIndexGrid)
130       Вызывает PolyIndexGrid->clear()
134 Возвращает bSuccess
```

<a id="sym-178042"></a>

## ProxyLOD::SDFVolumeToMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshSDFConversions.h, строка 139 · function

```
void ProxyLOD::SDFVolumeToMesh(const openvdb::FloatGrid::ConstPtr SDFVolume,const double IsoValue,const double Adaptivity,DstMeshType & OutMesh)
```

AST с фрагментами · строки 139–156

```
141 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::SDFVolumeToMesh) // we should be generating a new FMeshDescription. OutMesh.Empty()
149 Объявляет — FMixedPolyMesh TempMixedPolyMesh;
153 Вызывает openvdb::tools::volumeToMesh(*SDFVolume, TempMixedPolyMesh.Points, TempMixedPolyMesh.Triangles, TempMixedPolyMesh.Quads, IsoValue, Adaptivity)
155 Вызывает MixedPolyMeshToAOSMesh(TempMixedPolyMesh, OutMesh)
```

<a id="sym-178043"></a>

## ProxyLOD::ExtractIsosurfaceWithNormals

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshSDFConversions.h, строка 159 · function

```
void ProxyLOD::ExtractIsosurfaceWithNormals(const openvdb::FloatGrid::ConstPtr SDFVolume,const double IsoValue,const double Adaptivity,TAOSMesh<AOSVertexType> & OutMesh)
```

AST · строки 159–164

```
161 Вызывает SDFVolumeToMesh(SDFVolume, IsoValue, Adaptivity, OutMesh)
163 Вызывает AddNormals(OutMesh)
```

<a id="sym-178044"></a>

## FMeshDescriptionAdapter::FMeshDescriptionAdapter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 8 · function

```
FMeshDescriptionAdapter::FMeshDescriptionAdapter(const FMeshDescription & InRawMesh,const openvdb::math::Transform & InTransform)
```

AST · строки 8–12

```
8 Инициализирует — : RawMesh(&InRawMesh), Transform(InTransform)
11 Вызывает InitializeCacheData()
```

<a id="sym-178045"></a>

## FMeshDescriptionAdapter::FMeshDescriptionAdapter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 14 · function

```
FMeshDescriptionAdapter::FMeshDescriptionAdapter(const FMeshDescriptionAdapter & other)
```

AST · строки 14–18

```
15 Инициализирует — : RawMesh(other.RawMesh), Transform(other.Transform)
17 Вызывает InitializeCacheData()
```

<a id="sym-178046"></a>

## FMeshDescriptionAdapter::InitializeCacheData

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 20 · function

```
void FMeshDescriptionAdapter::InitializeCacheData()
```

AST · строки 20–35

```
22 Записывает в VertexPositions значение RawMesh->GetVertexPositions()
23 Записывает в TriangleCount значение RawMesh->Triangles().Num()
25 Вызывает IndexBuffer.Reserve(TriangleCount * 3)
27 Перебор — for (const FTriangleID TriangleID : RawMesh->Triangles().GetElementIDs())
29   Вызывает IndexBuffer.Add(RawMesh->GetTriangleVertexInstance(TriangleID, 0))
30   Вызывает IndexBuffer.Add(RawMesh->GetTriangleVertexInstance(TriangleID, 1))
31   Вызывает IndexBuffer.Add(RawMesh->GetTriangleVertexInstance(TriangleID, 2))
```

<a id="sym-178047"></a>

## FMeshDescriptionAdapter::polygonCount

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 37 · function

```
size_t FMeshDescriptionAdapter::polygonCount() const
```

Возвращает результат size_t с аргументами TriangleCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает size_t(TriangleCount)
```

<a id="sym-178048"></a>

## FMeshDescriptionAdapter::pointCount

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 42 · function

```
size_t FMeshDescriptionAdapter::pointCount() const
```

AST · строки 42–45

```
44 Возвращает size_t(RawMesh->Vertices().Num())
```

<a id="sym-178049"></a>

## FMeshDescriptionAdapter::getIndexSpacePoint

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 47 · function

```
void FMeshDescriptionAdapter::getIndexSpacePoint(size_t FaceNumber,size_t CornerNumber,openvdb::Vec3d & pos) const
```

AST · строки 47–57

```
50 Объявляет — const FVertexInstanceID VertexInstanceID = IndexBuffer[FaceNumber * 3 + CornerNumber];
52 Объявляет — const FVertexID VertexID = RawMesh->GetVertexInstanceVertex(VertexInstanceID);
55 Объявляет — FVector3f Position = VertexPositions[VertexID];
56 Записывает в pos значение Transform.worldToIndex(openvdb::Vec3d(Position.X, Position.Y, Position.Z))
```

<a id="sym-178050"></a>

## FMeshDescriptionArrayAdapter::SetupInstances

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 59 · function

```
void FMeshDescriptionArrayAdapter::SetupInstances(int32 MeshCount,TFunctionRef<const FInstancedMeshMergeData * (uint32 Index)> GetMeshFunction)
```

AST · строки 59–80

```
61 Вызывает InstancesTransformArray.Reserve(MeshCount)
62 Вызывает InstancesAdjointTArray.Reserve(MeshCount)
64 Цикл — for (int32 MeshIdx = 0; MeshIdx < MeshCount; ++MeshIdx)
66   Объявляет — const FInstancedMeshMergeData* InstancedMeshMergeData = GetMeshFunction(MeshIdx);
68   Вызывает InstancesTransformArray.Add(InstancedMeshMergeData->InstanceTransforms)
71   Объявляет — TArray<FMatrix>& AdjointTArray = InstancesAdjointTArray.Emplace_GetRef();
72   Перебор — for (const FTransform& InstanceTransform : InstancedMeshMergeData->InstanceTransforms)
74     Объявляет — FMatrix Matrix = InstanceTransform.ToMatrixWithScale();
75     Объявляет — FMatrix AdjointT = Matrix.TransposeAdjoint();
76     Вызывает AdjointT.RemoveScaling()
77     Вызывает AdjointTArray.Add(AdjointT)
```

<a id="sym-178051"></a>

## FMeshDescriptionArrayAdapter::Construct

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 82 · function

```
void FMeshDescriptionArrayAdapter::Construct(int32 MeshCount,TFunctionRef<const FMeshMergeData * (uint32 Index)> GetMeshFunction)
```

AST · строки 82–85

```
84 Вызывает Construct(MeshCount, GetMeshFunction, [](uint32 Index) { return 1; })
```

<a id="sym-178052"></a>

## FMeshDescriptionArrayAdapter::Construct::__anonbb58d5d90102

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 84 · function

```
FMeshDescriptionArrayAdapter::Construct::__anonbb58d5d90102(uint32 Index)
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — []
84 Возвращает 1
```

<a id="sym-178053"></a>

## FMeshDescriptionArrayAdapter::Construct

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 87 · function

```
void FMeshDescriptionArrayAdapter::Construct(int32 MeshCount,TFunctionRef<const FMeshMergeData * (uint32 Index)> GetMeshFunction,TFunctionRef<int32 (uint32 Index)> GetInstanceCountFunction)
```

AST · строки 87–153

```
89 Записывает в PointCount значение 0
90 Записывает в PolyCount значение 0
92 Вызывает PolyOffsetArray.clear()
93 Вызывает IndexBufferArray.clear()
94 Вызывает RawMeshArray.clear()
95 Вызывает MergeDataArray.clear()
97 Вызывает PolyOffsetArray.reserve(MeshCount)
98 Вызывает IndexBufferArray.reserve(MeshCount)
99 Вызывает RawMeshArray.reserve(MeshCount)
100 Вызывает MergeDataArray.reserve(MeshCount)
102 Вызывает PolyOffsetArray.push_back(PolyCount)
103 Цикл — for (int32 MeshIdx = 0; MeshIdx < MeshCount; ++MeshIdx)
105   Объявляет — const FMeshMergeData* MergeData = GetMeshFunction(MeshIdx);
107   Объявляет — int32 InstanceCount = GetInstanceCountFunction(MeshIdx);
108   Вызывает check(InstanceCount > 0)
110   Объявляет — FMeshDescription *RawMesh = MergeData->RawMesh;
113   Объявляет — int32 MeshPolyCount = RawMesh->Triangles().Num();
114   Если (MeshPolyCount > 0)
117     Вызывает IndexBufferArray.push_back(std::vector<FVertexInstanceID>())
118     Объявляет — std::vector<FVertexInstanceID>& IndexBuffer = IndexBufferArray.back();
119     Вызывает IndexBuffer.reserve(MeshPolyCount * 3)
121     Перебор — for (const FTriangleID TriangleID : RawMesh->Triangles().GetElementIDs())
123       Вызывает IndexBuffer.push_back(RawMesh->GetTriangleVertexInstance(TriangleID, 0))
124       Вызывает IndexBuffer.push_back(RawMesh->GetTriangleVertexInstance(TriangleID, 1))
125       Вызывает IndexBuffer.push_back(RawMesh->GetTriangleVertexInstance(TriangleID, 2))
128     Обновляет PointCount операцией += с size_t(RawMesh->Vertices().Num()) * InstanceCount
129     Обновляет PolyCount операцией += с MeshPolyCount * InstanceCount
131     Вызывает PolyOffsetArray.push_back(PolyCount)
132     Вызывает RawMeshArray.push_back(RawMesh)
133     Вызывает MergeDataArray.push_back(MergeData)
137 Вызывает RawMeshArrayData.SetNumUninitialized(MergeDataArray.size())
140 Вызывает ParallelFor( RawMeshArrayData.Num(), [this, &GetMeshFunction](int32 MeshIdx) { const FMeshMergeData* MergeData = MergeDataArray[MeshIdx]; FMeshDescription *RawMesh = MergeData->RawMesh; new (&RawMeshArrayData[MeshIdx]) FMeshDescriptionAttributesGetter(RawMesh); }, EParallelForFlags::Unbalanced )
152 Вызывает ComputeAABB(this->BBox)
```

<a id="sym-178054"></a>

## FMeshDescriptionArrayAdapter::Construct::__anonbb58d5d90202

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 143 · function

```
FMeshDescriptionArrayAdapter::Construct::__anonbb58d5d90202(int32 MeshIdx)
```

Лямбда AST · строки 143–147

```
142 Захват лямбды — [this, &GetMeshFunction]
144 Объявляет — const FMeshMergeData* MergeData = MergeDataArray[MeshIdx];
145 Объявляет — FMeshDescription *RawMesh = MergeData->RawMesh;
146 Операция — new (&RawMeshArrayData[MeshIdx]) FMeshDescriptionAttributesGetter(RawMesh)
```

<a id="sym-178055"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 156 · function

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter(const TArray<const FInstancedMeshMergeData * > & InMergeDataPtrArray)
```

AST · строки 156–163

```
159 Записывает в Transform значение openvdb::math::Transform::createLinearTransform(1.)
161 Вызывает SetupInstances(InMergeDataPtrArray.Num(), [&InMergeDataPtrArray](uint32 Index) { return InMergeDataPtrArray[Index]; })
162 Вызывает Construct(InMergeDataPtrArray.Num(), [&InMergeDataPtrArray](uint32 Index) { return InMergeDataPtrArray[Index]; }, [&InMergeDataPtrArray](uint32 Index) { return InMergeDataPtrArray[Index]->InstanceTransforms.IsEmpty() ? 1 : InMergeDataPtrArray[Index]->InstanceTransforms.Num(); })
```

<a id="sym-178056"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter::__anonbb58d5d90302

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 161 · function

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter::__anonbb58d5d90302(uint32 Index)
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — [&InMergeDataPtrArray]
161 Возвращает InMergeDataPtrArray[Index]
```

<a id="sym-178057"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter::__anonbb58d5d90402

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 162 · function

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter::__anonbb58d5d90402(uint32 Index)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-178057)

<a id="sym-178058"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter::__anonbb58d5d90502

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 162 · function

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter::__anonbb58d5d90502(uint32 Index)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-178058)

<a id="sym-178059"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 165 · function

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter(const TArray<const FMeshMergeData * > & InMergeDataPtrArray)
```

AST · строки 165–171

```
168 Записывает в Transform значение openvdb::math::Transform::createLinearTransform(1.)
170 Вызывает Construct(InMergeDataPtrArray.Num(), [&InMergeDataPtrArray](uint32 Index) { return InMergeDataPtrArray[Index]; })
```

<a id="sym-178060"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter::__anonbb58d5d90602

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 170 · function

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter::__anonbb58d5d90602(uint32 Index)
```

Лямбда AST · строки 170–170

```
170 Захват лямбды — [&InMergeDataPtrArray]
170 Возвращает InMergeDataPtrArray[Index]
```

<a id="sym-178061"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 173 · function

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter(const TArray<FMeshMergeData> & InMergeDataArray)
```

AST · строки 173–179

```
176 Записывает в Transform значение openvdb::math::Transform::createLinearTransform(1.)
178 Вызывает Construct(InMergeDataArray.Num(), [&InMergeDataArray](uint32 Index) { return &InMergeDataArray[Index]; })
```

<a id="sym-178062"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter::__anonbb58d5d90702

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 178 · function

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter::__anonbb58d5d90702(uint32 Index)
```

Лямбда AST · строки 178–178

```
178 Захват лямбды — [&InMergeDataArray]
178 Возвращает &InMergeDataArray[Index]
```

<a id="sym-178063"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 181 · function

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter(const TArray<FInstancedMeshMergeData> & InMergeDataArray)
```

AST · строки 181–188

```
184 Записывает в Transform значение openvdb::math::Transform::createLinearTransform(1.)
186 Вызывает SetupInstances(InMergeDataArray.Num(), [&InMergeDataArray](uint32 Index) { return &InMergeDataArray[Index]; })
187 Вызывает Construct(InMergeDataArray.Num(), [&InMergeDataArray](uint32 Index) { return &InMergeDataArray[Index]; }, [&InMergeDataArray](uint32 Index) { return InMergeDataArray[Index].InstanceTransforms.Num(); })
```

<a id="sym-178064"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter::__anonbb58d5d90802

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 186 · function

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter::__anonbb58d5d90802(uint32 Index)
```

Лямбда AST · строки 186–186

```
186 Захват лямбды — [&InMergeDataArray]
186 Возвращает &InMergeDataArray[Index]
```

<a id="sym-178065"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter::__anonbb58d5d90902

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 187 · function

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter::__anonbb58d5d90902(uint32 Index)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-178065)

<a id="sym-178066"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter::__anonbb58d5d90a02

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 187 · function

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter::__anonbb58d5d90a02(uint32 Index)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-178066)

<a id="sym-178067"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 190 · function

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter(const TArray<FMeshMergeData> & InMergeDataArray,const openvdb::math::Transform::Ptr InTransform)
```

AST · строки 190–194

```
191 Инициализирует — : Transform(InTransform)
193 Вызывает Construct(InMergeDataArray.Num(), [&InMergeDataArray](uint32 Index) { return &InMergeDataArray[Index]; })
```

<a id="sym-178068"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter::__anonbb58d5d90b02

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 193 · function

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter::__anonbb58d5d90b02(uint32 Index)
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — [&InMergeDataArray]
193 Возвращает &InMergeDataArray[Index]
```

<a id="sym-178069"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 196 · function

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter(const FMeshDescriptionArrayAdapter & other)
```

AST · строки 196–223

```
197 Инициализирует — :Transform(other.Transform), PointCount(other.PointCount), PolyCount(other.PolyCount), BBox(other.BBox)
199 Записывает в RawMeshArray значение other.RawMeshArray
200 Записывает в PolyOffsetArray значение other.PolyOffsetArray
201 Записывает в MergeDataArray значение other.MergeDataArray
202 Записывает в InstancesTransformArray значение other.InstancesTransformArray
203 Записывает в InstancesAdjointTArray значение other.InstancesAdjointTArray
205 Вызывает RawMeshArrayData.SetNumUninitialized(RawMeshArray.size())
208 Вызывает ParallelFor( RawMeshArray.size(), [this](int32 MeshIdx) { new (&RawMeshArrayData[MeshIdx]) FMeshDescriptionAttributesGetter(RawMeshArray[MeshIdx]); }, EParallelForFlags::Unbalanced )
217 Вызывает IndexBufferArray.reserve(other.IndexBufferArray.size())
218 Перебор — for (const auto& IndexBuffer : other.IndexBufferArray)
220   Вызывает IndexBufferArray.push_back(IndexBuffer)
```

<a id="sym-178070"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter::__anonbb58d5d90c02

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 211 · function

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter::__anonbb58d5d90c02(int32 MeshIdx)
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [this]
212 Операция — new (&RawMeshArrayData[MeshIdx]) FMeshDescriptionAttributesGetter(RawMeshArray[MeshIdx])
```

<a id="sym-178071"></a>

## FMeshDescriptionArrayAdapter::~FMeshDescriptionArrayAdapter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 225 · function

```
FMeshDescriptionArrayAdapter::~FMeshDescriptionArrayAdapter()
```

AST · строки 225–232

```
227 Вызывает RawMeshArray.clear()
229 Вызывает RawMeshArrayData.Empty()
230 Вызывает MergeDataArray.clear()
231 Вызывает PolyOffsetArray.clear()
```

<a id="sym-178072"></a>

## FMeshDescriptionArrayAdapter::GetWorldSpacePoint

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 234 · function

```
void FMeshDescriptionArrayAdapter::GetWorldSpacePoint(size_t FaceNumber,size_t CornerNumber,openvdb::Vec3d & pos) const
```

AST · строки 234–254

```
236 Объявляет — int32 MeshIdx, InstanceIdx, LocalFaceNumber;
238 Объявляет — const FMeshDescriptionAttributesGetter* AttributesGetter = nullptr;
239 Объявляет — const FMeshDescription& RawMesh = GetRawMesh(FaceNumber, MeshIdx, InstanceIdx, LocalFaceNumber, &AttributesGetter);
240 Вызывает check(AttributesGetter)
242 Объявляет — const auto& IndexBuffer = IndexBufferArray[MeshIdx];
244 Объявляет — const FVertexInstanceID VertexInstanceID = IndexBuffer[3 * LocalFaceNumber + int32(CornerNumber)];
246 Объявляет — FVector3f Position = AttributesGetter->VertexPositions[RawMesh.GetVertexInstanceVertex(VertexInstanceID)];
248 Если (InstanceIdx != INDEX_NONE)
250   Записывает в Position значение (FVector3f)InstancesTransformArray[MeshIdx][InstanceIdx].TransformPosition((FVector)Position)
253 Записывает в pos значение openvdb::Vec3d(Position.X, Position.Y, Position.Z)
```

<a id="sym-178073"></a>

## FMeshDescriptionArrayAdapter::getIndexSpacePoint

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 256 · function

```
void FMeshDescriptionArrayAdapter::getIndexSpacePoint(size_t FaceNumber,size_t CornerNumber,openvdb::Vec3d & pos) const
```

AST · строки 256–262

```
258 Объявляет — openvdb::Vec3d Position;
259 Вызывает GetWorldSpacePoint(FaceNumber, CornerNumber, Position)
260 Записывает в pos значение Transform->worldToIndex(Position)
```

<a id="sym-178074"></a>

## FMeshDescriptionArrayAdapter::GetMeshMergeData

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 264 · function

```
const FMeshMergeData & FMeshDescriptionArrayAdapter::GetMeshMergeData(uint32 Idx) const
```

Границы Ctags · строки 264–268

```
266 Вызывает checkSlow(Idx < MergeDataArray.size())
267 Возвращает *MergeDataArray[Idx]
```

<a id="sym-178075"></a>

## FMeshDescriptionArrayAdapter::UpdateMaterialsID

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 270 · function

```
void FMeshDescriptionArrayAdapter::UpdateMaterialsID()
```

AST · строки 270–292

```
272 Цикл — for (int32 MeshIdx = 0; MeshIdx < MergeDataArray.size(); ++MeshIdx)
274   Объявляет — FMeshDescription* MeshDescription = RawMeshArray[MeshIdx];
276   Вызывает check(MergeDataArray[MeshIdx]->RawMesh->Polygons().Num() == MeshDescription->Polygons().Num())
277   Объявляет — TMap<FPolygonGroupID, FPolygonGroupID> RemapGroup;
278   Объявляет — TArray<int32> UniqueMaterials;
279   Перебор — for (const FPolygonID PolygonID : MeshDescription->Polygons().GetElementIDs())
281     Объявляет — FPolygonGroupID NewPolygonGroupID = MergeDataArray[MeshIdx]->RawMesh->GetPolygonPolygonGroup(PolygonID);
282     Если (!UniqueMaterials.Contains(NewPolygonGroupID.GetValue()))
284       Вызывает UniqueMaterials.Add(NewPolygonGroupID.GetValue())
285       Объявляет — FPolygonGroupID OriginalPolygonGroupID = MeshDescription->GetPolygonPolygonGroup(PolygonID);
286       Вызывает RemapGroup.Add(OriginalPolygonGroupID, NewPolygonGroupID)
290   Вызывает MeshDescription->RemapPolygonGroups(RemapGroup)
```

<a id="sym-178076"></a>

## FMeshDescriptionArrayAdapter::GetRawPoly

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 294 · function

```
FMeshDescriptionArrayAdapter::FRawPoly FMeshDescriptionArrayAdapter::GetRawPoly(const size_t FaceNumber,int32 & OutMeshIdx,int32 & OutInstanceIdx,int32 & OutLocalFaceNumber,const ERawPolyValues RawPolyValues) const
```

AST · строки 294–387

```
296 Вызывает checkSlow(FaceNumber < PolyCount)
298 Объявляет — int32 MeshIdx, InstanceIdx, LocalFaceNumber;
300 Объявляет — const FMeshDescriptionAttributesGetter* AttributesGetter = nullptr;
301 Объявляет — const FMeshDescription& RawMesh = GetRawMesh(FaceNumber, MeshIdx, InstanceIdx, LocalFaceNumber, &AttributesGetter);
302 Вызывает check(AttributesGetter)
303 Записывает в OutMeshIdx значение MeshIdx
304 Записывает в OutInstanceIdx значение InstanceIdx
305 Записывает в OutLocalFaceNumber значение LocalFaceNumber
307 Вызывает checkSlow(LocalFaceNumber < AttributesGetter->TriangleCount)
309 Объявляет — FRawPoly RawPoly;
310 Записывает в RawPoly.MeshIdx значение MeshIdx
311 Объявляет — FPolygonID PolygonID(LocalFaceNumber);
312 Записывает в RawPoly.FaceMaterialIndex значение RawMesh.GetPolygonPolygonGroup(PolygonID).GetValue()
313 Записывает в RawPoly.FaceSmoothingMask значение AttributesGetter->FaceSmoothingMasks[LocalFaceNumber]
315 Объявляет — const bool bIsMirrored = InstanceIdx != INDEX_NONE ? InstancesTransformArray[MeshIdx][InstanceIdx].GetDeterminant() < 0.f : false;
316 Объявляет — const float MulBy = bIsMirrored ? -1.f : 1.f;
318 Перебор — for (const FTriangleID TriangleID : RawMesh.GetPolygonTriangles(PolygonID))
320   Объявляет — TArrayView<const FVertexInstanceID> VertexInstanceIDs = RawMesh.GetTriangleVertexInstances(TriangleID);
322   Если ((RawPolyValues & ERawPolyValues::VertexPositions) == ERawPolyValues::VertexPositions)
324     Цикл — for (int32 i = 0; i < 3; ++i)
326       Записывает в RawPoly.VertexPositions[i] значение AttributesGetter->VertexPositions[RawMesh.GetVertexInstanceVertex(VertexInstanceIDs[i])]
329     Если (InstanceIdx != INDEX_NONE)
331       Цикл — for (int32 i = 0; i < 3; ++i)
333         Записывает в RawPoly.VertexPositions[i] значение (FVector3f)InstancesTransformArray[MeshIdx][InstanceIdx].TransformPosition((FVector)RawPoly.VertexPositions[i])
338   Если ((RawPolyValues & ERawPolyValues::WedgeTangents) == ERawPolyValues::WedgeTangents)
340     Цикл — for (int32 i = 0; i < 3; ++i)
342       Записывает в RawPoly.WedgeTangentX[i] значение AttributesGetter->VertexInstanceTangents[VertexInstanceIDs[i]]
343       Записывает в RawPoly.WedgeTangentY[i] значение FVector3f::CrossProduct(AttributesGetter->VertexInstanceNormals[VertexInstanceIDs[i]], AttributesGetter->VertexInstanceTangents[VertexInstanceIDs[i]]).GetSafeNormal() * AttributesGetter->VertexInstanceBinormalSigns[VertexInstanceIDs[i]]
344       Записывает в RawPoly.WedgeTangentZ[i] значение AttributesGetter->VertexInstanceNormals[VertexInstanceIDs[i]]
347     Если (InstanceIdx != INDEX_NONE)
349       Цикл — for (int32 i = 0; i < 3; ++i)
351         Записывает в RawPoly.WedgeTangentX[i] значение FVector4f(InstancesAdjointTArray[MeshIdx][InstanceIdx].TransformVector((FVector)RawPoly.WedgeTangentX[i]) * MulBy)
352         Записывает в RawPoly.WedgeTangentY[i] значение FVector4f(InstancesAdjointTArray[MeshIdx][InstanceIdx].TransformVector((FVector)RawPoly.WedgeTangentY[i]) * MulBy)
353         Записывает в RawPoly.WedgeTangentZ[i] значение FVector4f(InstancesAdjointTArray[MeshIdx][InstanceIdx].TransformVector((FVector)RawPoly.WedgeTangentZ[i]) * MulBy)
358   Если ((RawPolyValues & ERawPolyValues::WedgeColors) == ERawPolyValues::WedgeColors)
360     Цикл — for (int32 i = 0; i < 3; ++i)
362       Записывает в RawPoly.WedgeColors[i] значение FLinearColor(AttributesGetter->VertexInstanceColors[VertexInstanceIDs[i]]).ToFColor(true)
366   Если ((RawPolyValues & ERawPolyValues::WedgeTexCoords) == ERawPolyValues::WedgeTexCoords)
368     Цикл — for (int32 i = 0; i < 3; ++i)
371       Цикл — for (int Idx = 0; Idx < MAX_MESH_TEXTURE_COORDS_MD; ++Idx)
373         Если (AttributesGetter->VertexInstanceUVs.GetNumChannels() > Idx)
375           Записывает в RawPoly.WedgeTexCoords[Idx][i] значение FVector2D(AttributesGetter->VertexInstanceUVs.Get(VertexInstanceIDs[i], Idx))
377         Иначе
379           Записывает в RawPoly.WedgeTexCoords[Idx][i] значение FVector2D(0.f, 0.f)
386 Возвращает RawPoly
```

<a id="sym-178077"></a>

## FMeshDescriptionArrayAdapter::GetRawPoly

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 389 · function

```
FMeshDescriptionArrayAdapter::FRawPoly FMeshDescriptionArrayAdapter::GetRawPoly(const size_t FaceNumber,const ERawPolyValues RawPolyValues) const
```

AST · строки 389–393

```
391 Объявляет — int32 IgnoreMeshId, IgnoreInstanceIdx, IgnoreLocalFaceNumber;
392 Возвращает GetRawPoly(FaceNumber, IgnoreMeshId, IgnoreInstanceIdx, IgnoreLocalFaceNumber, RawPolyValues)
```

<a id="sym-178078"></a>

## FMeshDescriptionArrayAdapter::GetRawMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 397 · function

```
const FMeshDescription & FMeshDescriptionArrayAdapter::GetRawMesh(const size_t FaceNumber,int32 & MeshIdx,int32 & InstanceIdx,int32 & LocalFaceNumber,const FMeshDescriptionAttributesGetter ** OutAttributesGetter) const
```

Границы Ctags · строки 397–423

```
400 Объявляет — auto it = std::upper_bound(PolyOffsetArray.begin(), PolyOffsetArray.end(), FaceNumber);
401 Записывает в MeshIdx значение std::distance(PolyOffsetArray.begin(), it) - 1
404 Записывает в LocalFaceNumber значение int32(FaceNumber) - PolyOffsetArray[MeshIdx]
406 Объявляет — int32 InstanceCount = !InstancesTransformArray.IsEmpty() ? InstancesTransformArray[MeshIdx].Num() : INDEX_NONE;
407 Если (InstanceCount > 0)
409   Объявляет — int32 NumFacesPerInstance = RawMeshArrayData[MeshIdx].TriangleCount;
410   Записывает в InstanceIdx значение LocalFaceNumber / NumFacesPerInstance
411   Записывает в LocalFaceNumber значение LocalFaceNumber % NumFacesPerInstance
413 Иначе
415   Записывает в InstanceIdx значение INDEX_NONE
418 Объявляет — const FMeshDescription* MeshDescription = RawMeshArray[MeshIdx];
420 Записывает в *OutAttributesGetter значение &RawMeshArrayData[MeshIdx]
422 Возвращает *MeshDescription
```

<a id="sym-178079"></a>

## FMeshDescriptionArrayAdapter::ComputeAABB

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 425 · function

```
void FMeshDescriptionArrayAdapter::ComputeAABB(ProxyLOD::FBBox & InOutBBox)
```

AST · строки 425–456

```
427 Объявляет — uint32 NumTris = this->polygonCount();
428 Записывает в InOutBBox значение ProxyLOD::Parallel_Reduce(ProxyLOD::FIntRange(0, NumTris), ProxyLOD::FBBox(), [this](const ProxyLOD::FIntRange& Range, ProxyLOD::FBBox TargetBBox)->ProxyLOD::FBBox { // loop over faces for (int32 f = Range.begin(), F = Range.end(); f < F; ++f) { openvdb::Vec3d Pos; // loop over verts for (int32 v = 0; v < 3; ++v) { this->GetWorldSpacePoint(f, v, Pos); TargetBBox.expand(Pos); } } return TargetBBox; }, [](const ProxyLOD::FBBox& BBoxA, const ProxyLOD::FBBox& BBoxB)->ProxyLOD::FBBox { ProxyLOD::FBBox Result(BBoxA); Result.expand(BBoxB); return Result; } )
```

<a id="sym-178080"></a>

## FMeshDescriptionArrayAdapter::ComputeAABB::__anonbb58d5d90d02

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 430 · function

```
ProxyLOD::FBBox FMeshDescriptionArrayAdapter::ComputeAABB::__anonbb58d5d90d02(const ProxyLOD::FIntRange& Range, ProxyLOD::FBBox TargetBBox)
```

Лямбда AST · строки 430–447

```
429 Захват лямбды — [this]
432 Цикл — for (int32 f = Range.begin(), F = Range.end(); f < F; ++f)
434   Объявляет — openvdb::Vec3d Pos;
436   Цикл — for (int32 v = 0; v < 3; ++v)
438     Вызывает this->GetWorldSpacePoint(f, v, Pos)
440     Вызывает TargetBBox.expand(Pos)
445 Возвращает TargetBBox
```

<a id="sym-178081"></a>

## FMeshDescriptionArrayAdapter::ComputeAABB::__anonbb58d5d90e02

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 448 · function

```
ProxyLOD::FBBox FMeshDescriptionArrayAdapter::ComputeAABB::__anonbb58d5d90e02(const ProxyLOD::FBBox& BBoxA, const ProxyLOD::FBBox& BBoxB)
```

Лямбда AST · строки 448–453

```
447 Захват лямбды — []
449 Объявляет — ProxyLOD::FBBox Result(BBoxA);
450 Вызывает Result.expand(BBoxB)
452 Возвращает Result
```

<a id="sym-178082"></a>

## FClosestPolyField::FClosestPolyField

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 459 · function

```
FClosestPolyField::FClosestPolyField(const FMeshDescriptionArrayAdapter & MeshArray,const openvdb::Int32Grid::Ptr & SrcPolyIndexGrid)
```

AST · строки 459–462

```
459 Инициализирует — : RawMeshArrayAdapter(&MeshArray), ClosestPolyGrid(SrcPolyIndexGrid)
462 Пустое тело функции.
```

<a id="sym-178083"></a>

## FClosestPolyField::FClosestPolyField

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 464 · function

```
FClosestPolyField::FClosestPolyField(const FClosestPolyField & other)
```

AST · строки 464–467

```
464 Инициализирует — : RawMeshArrayAdapter(other.RawMeshArrayAdapter), ClosestPolyGrid(other.ClosestPolyGrid)
467 Пустое тело функции.
```

<a id="sym-178084"></a>

## FClosestPolyField::FPolyConstAccessor::FPolyConstAccessor

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 469 · function

```
FClosestPolyField::FPolyConstAccessor::FPolyConstAccessor(const openvdb::Int32Grid * PolyIndexGrid,const FMeshDescriptionArrayAdapter * MeshArrayAdapter)
```

Границы Ctags · строки 469–474

```
473 Пустое тело функции.
```

<a id="sym-178085"></a>

## FClosestPolyField::FPolyConstAccessor::Get

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 476 · function

```
FMeshDescriptionArrayAdapter::FRawPoly FClosestPolyField::FPolyConstAccessor::Get(const openvdb::Vec3d & WorldPos,bool & bSuccess) const
```

Границы Ctags · строки 476–485

```
478 Вызывает checkSlow(MeshArray != NULL)
479 Объявляет — const openvdb::Coord ijk = XForm->worldToIndexCellCentered(WorldPos);
480 Объявляет — openvdb::Int32 SrcPolyId;
481 Записывает в bSuccess значение CAccessor.probeValue(ijk, SrcPolyId)
483 Записывает в SrcPolyId значение (bSuccess) ? SrcPolyId : 0
484 Возвращает MeshArray->GetRawPoly(SrcPolyId)
```

<a id="sym-178086"></a>

## FClosestPolyField::GetPolyConstAccessor

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.cpp, строка 488 · function

```
FClosestPolyField::FPolyConstAccessor FClosestPolyField::GetPolyConstAccessor() const
```

AST · строки 488–494

```
490 Вызывает checkSlow(RawMeshArrayAdapter != NULL)
491 Вызывает checkSlow(ClosestPolyGrid != NULL)
493 Возвращает FPolyConstAccessor(ClosestPolyGrid.get(), RawMeshArrayAdapter)
```

<a id="sym-178087"></a>

## ResizeArray

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 57 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END void ResizeArray(TArray<ValueType> & Array,int32 Size)
```

AST · строки 57–61

```
59 Вызывает Array.Empty(Size)
60 Вызывает Array.AddUninitialized(Size)
```

<a id="sym-178088"></a>

## ResizeInializedArray

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 68 · function

```
void ResizeInializedArray(TArray<ValueType> & Array,int32 Size)
```

AST · строки 68–83

```
70 Если (Size == 0)
72   Объявляет — TArray<ValueType> EmptyVector;
73   Вызывает Swap(EmptyVector, Array)
75 Иначе
78   Объявляет — TArray<ValueType> Tmp;
79   Вызывает Tmp.InsertDefaulted(0, Size)
81   Вызывает Swap(Array, Tmp)
```

<a id="sym-178089"></a>

## FMixedPolyMesh::polygonCount

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 101 · function

```
size_t FMixedPolyMesh::polygonCount() const
```

AST · строки 101–104

```
103 Возвращает Quads.size() + Triangles.size()
```

<a id="sym-178090"></a>

## FMixedPolyMesh::pointCount

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 107 · function

```
size_t FMixedPolyMesh::pointCount() const
```

Возвращает результат Points.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает Points.size()
```

<a id="sym-178091"></a>

## FMixedPolyMesh::vertexCount

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 113 · function

```
size_t FMixedPolyMesh::vertexCount(size_t n) const
```

AST · строки 113–116

```
115 Возвращает PolygonIsQuad(n) ? 4 : 3
```

<a id="sym-178092"></a>

## FMixedPolyMesh::getIndexSpacePoint

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 119 · function

```
void FMixedPolyMesh::getIndexSpacePoint(size_t n,size_t v,openvdb::Vec3d & pos) const
```

AST · строки 119–131

```
121 Если (PolygonIsQuad(n))
123   Записывает в pos значение Points[Quads[GetQuadIndex(n)][v]]
125 Иначе
127   Записывает в pos значение Points[Triangles[GetTriangleIndex(n)][v]]
130 Записывает в pos значение Transform.worldToIndex(pos)
```

<a id="sym-178093"></a>

## FMixedPolyMesh::PolygonIsQuad

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 135 · function

```
bool FMixedPolyMesh::PolygonIsQuad(size_t n) const
```

AST · строки 135–138

```
137 Возвращает n < Quads.size()
```

<a id="sym-178094"></a>

## FMixedPolyMesh::PolygonIsTriangle

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 140 · function

```
bool FMixedPolyMesh::PolygonIsTriangle(size_t n) const
```

AST · строки 140–143

```
142 Возвращает n >= Triangles.size()
```

<a id="sym-178095"></a>

## FMixedPolyMesh::GetQuadIndex

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 145 · function

```
size_t FMixedPolyMesh::GetQuadIndex(size_t n) const
```

AST · строки 145–148

```
147 Возвращает n
```

<a id="sym-178096"></a>

## FMixedPolyMesh::GetTriangleIndex

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 150 · function

```
size_t FMixedPolyMesh::GetTriangleIndex(size_t n) const
```

AST · строки 150–153

```
152 Возвращает n - Quads.size()
```

<a id="sym-178097"></a>

## TAOSMesh::TAOSMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 196 · prototype

```
TAOSMesh::TAOSMesh()
```

[Разбор связанной реализации](symbols-0179.md#sym-178154)

<a id="sym-178098"></a>

## TAOSMesh::TAOSMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 197 · prototype

```
TAOSMesh::TAOSMesh(int32 VertCount,int32 FaceCount)
```

[Разбор связанной реализации](symbols-0179.md#sym-178155)

<a id="sym-178099"></a>

## TAOSMesh::~TAOSMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 199 · prototype

```
TAOSMesh::~TAOSMesh()
```

[Разбор связанной реализации](symbols-0179.md#sym-178156)

<a id="sym-178100"></a>

## TAOSMesh::Empty

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 202 · prototype

```
void TAOSMesh::Empty()
```

[Разбор связанной реализации](symbols-0179.md#sym-178157)

Комментарий исходника

```
reset the mesh to size zero, deleting content.
```

<a id="sym-178101"></a>

## TAOSMesh::Resize

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 205 · prototype

```
void TAOSMesh::Resize(int32 VertCount,int32 FaceCount)
```

[Разбор связанной реализации](symbols-0179.md#sym-178158)

Комментарий исходника

```
resize the mesh, deleting the current content.
```

<a id="sym-178102"></a>

## TAOSMesh::SetVertexAndIndexCount

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 208 · prototype

```
void TAOSMesh::SetVertexAndIndexCount(uint32 VertCount,uint32 IndexCount)
```

[Разбор связанной реализации](symbols-0179.md#sym-178159)

Комментарий исходника

```
set the real vertex & index count after duplicate removal
```

<a id="sym-178103"></a>

## TAOSMesh::Swap

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 211 · prototype

```
void TAOSMesh::Swap(TAOSMesh & other)
```

[Разбор связанной реализации](symbols-0179.md#sym-178160)

Комментарий исходника

```
Swap content with an existing mesh of the same type.
```

<a id="sym-178104"></a>

## TAOSMesh::GetFace

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 215 · prototype

```
openvdb::Vec3I TAOSMesh::GetFace(int32 FaceNumber) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178161)

Комментарий исходника

```
Get the indices that correspond to this face.
```

<a id="sym-178105"></a>

## TAOSMesh::GetPosArray

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 218 · prototype

```
void TAOSMesh::GetPosArray(std::vector<FVector3f> & PosArray) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178162)

Комментарий исходника

```
Get an array of positions only.
```

<a id="sym-178106"></a>

## TAOSMesh::ComputeDegenerateTriCount

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 222 · prototype

```
int32 TAOSMesh::ComputeDegenerateTriCount() const
```

[Разбор связанной реализации](symbols-0179.md#sym-178164)

Комментарий исходника

```
This method is for testing only.  Not designed for perf.
```

<a id="sym-178107"></a>

## TAOSMesh::IsEmpty

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 225 · function

```
bool TAOSMesh::IsEmpty() const
```

AST · строки 225–225

```
225 Возвращает (NumVertexes == 0 || NumIndexes == 0)
```

<a id="sym-178108"></a>

## TAOSMesh::GetNumVertexes

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 226 · function

```
uint32 TAOSMesh::GetNumVertexes() const
```

AST · строки 226–226

```
226 Возвращает NumVertexes
```

<a id="sym-178109"></a>

## TAOSMesh::GetNumIndexes

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 227 · function

```
uint32 TAOSMesh::GetNumIndexes() const
```

AST · строки 227–227

```
227 Возвращает NumIndexes
```

<a id="sym-178110"></a>

## TAOSMesh::TAOSMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 240 · prototype

```
TAOSMesh::TAOSMesh(const TAOSMesh & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-178111"></a>

## FMeshDescriptionAdapter::FMeshDescriptionAdapter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 262 · prototype

```
FMeshDescriptionAdapter::FMeshDescriptionAdapter(const FMeshDescription & InRawMesh,const openvdb::math::Transform & InTransform)
```

[Разбор связанной реализации](symbols-0179.md#sym-178044)

Комментарий исходника

```
Constructor
```

<a id="sym-178112"></a>

## FMeshDescriptionAdapter::FMeshDescriptionAdapter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 263 · prototype

```
FMeshDescriptionAdapter::FMeshDescriptionAdapter(const FMeshDescriptionAdapter & other)
```

[Разбор связанной реализации](symbols-0179.md#sym-178045)

<a id="sym-178113"></a>

## FMeshDescriptionAdapter::polygonCount

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 266 · prototype

```
size_t FMeshDescriptionAdapter::polygonCount() const
```

[Разбор связанной реализации](symbols-0179.md#sym-178047)

Комментарий исходника

```
Total number of polygons
```

<a id="sym-178114"></a>

## FMeshDescriptionAdapter::pointCount

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 269 · prototype

```
size_t FMeshDescriptionAdapter::pointCount() const
```

[Разбор связанной реализации](symbols-0179.md#sym-178048)

Комментарий исходника

```
Total number of points (vertex locations)
```

<a id="sym-178115"></a>

## FMeshDescriptionAdapter::vertexCount

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 272 · function

```
size_t FMeshDescriptionAdapter::vertexCount(size_t n) const
```

AST · строки 272–272

```
272 Возвращает 3
```

<a id="sym-178116"></a>

## FMeshDescriptionAdapter::getIndexSpacePoint

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 275 · prototype

```
void FMeshDescriptionAdapter::getIndexSpacePoint(size_t FaceNumber,size_t CornerNumber,openvdb::Vec3d & pos) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178049)

Комментарий исходника

```
Return position pos in local grid index space for polygon n and vertex v
```

<a id="sym-178117"></a>

## FMeshDescriptionAdapter::GetTransform

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 280 · function

```
const openvdb::math::Transform & FMeshDescriptionAdapter::GetTransform() const
```

Границы Ctags · строки 280–283

```
282 Возвращает Transform
```

<a id="sym-178118"></a>

## FMeshDescriptionAdapter::InitializeCacheData

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 294 · prototype

```
void FMeshDescriptionAdapter::InitializeCacheData()
```

[Разбор связанной реализации](symbols-0179.md#sym-178046)

Комментарий исходника

```

Cache data
```

<a id="sym-178119"></a>

## ENUM_CLASS_FLAGS

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 322 · prototype

```
ENUM_CLASS_FLAGS(ERawPolyValues)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-178120"></a>

## FMeshDescriptionArrayAdapter::polygonCount

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 337 · function

```
size_t FMeshDescriptionArrayAdapter::polygonCount() const
```

AST · строки 337–340

```
339 Возвращает PolyCount
```

<a id="sym-178121"></a>

## FMeshDescriptionArrayAdapter::pointCount

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 343 · function

```
size_t FMeshDescriptionArrayAdapter::pointCount() const
```

AST · строки 343–346

```
345 Возвращает PointCount
```

<a id="sym-178122"></a>

## FMeshDescriptionArrayAdapter::vertexCount

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 349 · function

```
size_t FMeshDescriptionArrayAdapter::vertexCount(size_t n) const
```

AST · строки 349–352

```
351 Возвращает 3
```

<a id="sym-178123"></a>

## FMeshDescriptionArrayAdapter::getIndexSpacePoint

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 355 · prototype

```
void FMeshDescriptionArrayAdapter::getIndexSpacePoint(size_t FaceNumber,size_t CornerNumber,openvdb::Vec3d & pos) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178073)

Комментарий исходника

```
Return position pos in local grid index space for polygon (face number) n and vertex (conrner number) v
```

<a id="sym-178124"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 358 · prototype

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter(const TArray<FMeshMergeData> & InMergeDataArray,const openvdb::math::Transform::Ptr InTransform)
```

[Разбор связанной реализации](symbols-0179.md#sym-178067)

<a id="sym-178125"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 359 · prototype

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter(const TArray<const FMeshMergeData * > & InMergeDataPtrArray)
```

[Разбор связанной реализации](symbols-0179.md#sym-178059)

<a id="sym-178126"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 360 · prototype

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter(const TArray<const FInstancedMeshMergeData * > & InMergeDataPtrArray)
```

[Разбор связанной реализации](symbols-0179.md#sym-178055)

<a id="sym-178127"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 361 · prototype

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter(const TArray<FMeshMergeData> & InMergeDataArray)
```

[Разбор связанной реализации](symbols-0179.md#sym-178061)

<a id="sym-178128"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 362 · prototype

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter(const TArray<FInstancedMeshMergeData> & InMergeDataArray)
```

[Разбор связанной реализации](symbols-0179.md#sym-178063)

<a id="sym-178129"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 365 · prototype

```
FMeshDescriptionArrayAdapter::FMeshDescriptionArrayAdapter(const FMeshDescriptionArrayAdapter & other)
```

[Разбор связанной реализации](symbols-0179.md#sym-178069)

Комментарий исходника

```
copy constructor
```

<a id="sym-178130"></a>

## FMeshDescriptionArrayAdapter::~FMeshDescriptionArrayAdapter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 368 · prototype

```
FMeshDescriptionArrayAdapter::~FMeshDescriptionArrayAdapter()
```

[Разбор связанной реализации](symbols-0179.md#sym-178071)

Комментарий исходника

```
Destructor
```

<a id="sym-178131"></a>

## FMeshDescriptionArrayAdapter::GetWorldSpacePoint

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 371 · prototype

```
void FMeshDescriptionArrayAdapter::GetWorldSpacePoint(size_t FaceNumber,size_t CornerNumber,openvdb::Vec3d & pos) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178072)

Комментарий исходника

```
Return position for polygon (face number) n and vertex (corner number) v
```

<a id="sym-178132"></a>

## FMeshDescriptionArrayAdapter::GetMeshMergeData

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 374 · prototype

```
const FMeshMergeData & FMeshDescriptionArrayAdapter::GetMeshMergeData(uint32 Idx) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178074)

Комментарий исходника

```
Access to the FMeshMergeData data elements in the array.
```

<a id="sym-178133"></a>

## FMeshDescriptionArrayAdapter::UpdateMaterialsID

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 377 · prototype

```
void FMeshDescriptionArrayAdapter::UpdateMaterialsID()
```

[Разбор связанной реализации](symbols-0179.md#sym-178075)

Комментарий исходника

```
Set the FMeshMergeData material into the FMeshDescription
```

<a id="sym-178134"></a>

## FMeshDescriptionArrayAdapter::FMeshDescriptionAttributesGetter::FMeshDescriptionAttributesGetter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 408 · function

```
FMeshDescriptionArrayAdapter::FMeshDescriptionAttributesGetter::FMeshDescriptionAttributesGetter(const FMeshDescription * MeshDescription)
```

AST · строки 408–422

```
410 Объявляет — FStaticMeshConstAttributes Attributes(*MeshDescription);
412 Записывает в VertexPositions значение Attributes.GetVertexPositions()
413 Записывает в VertexInstanceNormals значение Attributes.GetVertexInstanceNormals()
414 Записывает в VertexInstanceTangents значение Attributes.GetVertexInstanceTangents()
415 Записывает в VertexInstanceBinormalSigns значение Attributes.GetVertexInstanceBinormalSigns()
416 Записывает в VertexInstanceColors значение Attributes.GetVertexInstanceColors()
417 Записывает в VertexInstanceUVs значение Attributes.GetVertexInstanceUVs()
419 Записывает в TriangleCount значение MeshDescription->Triangles().Num()
420 Вызывает FaceSmoothingMasks.AddZeroed(TriangleCount)
421 Вызывает FStaticMeshOperations::ConvertHardEdgesToSmoothGroup(*MeshDescription, FaceSmoothingMasks)
```

<a id="sym-178135"></a>

## FMeshDescriptionArrayAdapter::GetRawPoly

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 444 · prototype

```
FMeshDescriptionArrayAdapter::FRawPoly FMeshDescriptionArrayAdapter::GetRawPoly(const size_t FaceNumber,int32 & OutMeshIdx,int32 & OutInstanceIdx,int32 & OutLocalFaceNumber,const ERawPolyValues RawPolyValues=ERawPolyValues::All) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178076)

Комментарий исходника

```
Returns a copy of the data associated with this poly in the form of a struct.

@param FaceNumber          The triangle Id when treating all the meshes as a single mesh
@param OutMeshIdx          The Id of the actual mesh that owns this poly
@param OutInstanceIdx      The instance index, if any, or INDEX_NONE
@param OutLocalFaceNumber  The Id within that mesh of this poly
@param RawPolyValues       Reduce computations by specifying which values will be used from FRawPoly.

@return  A copy of the raw mesh data associated with this poly.
```

<a id="sym-178136"></a>

## FMeshDescriptionArrayAdapter::GetRawPoly

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 454 · prototype

```
FMeshDescriptionArrayAdapter::FRawPoly FMeshDescriptionArrayAdapter::GetRawPoly(const size_t FaceNumber,const ERawPolyValues RawPolyValues=ERawPolyValues::All) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178077)

Комментарий исходника

```
Returns a copy of the data associated with this poly in the form of a struct.

@param FaceNumber          The triangle Id when treating all the meshes as a single mesh
@param RawPolyValues       Reduce computations by specifying which values will be used from FRawPoly.

@return  A copy of the raw mesh data associated with this poly.
```

<a id="sym-178137"></a>

## FMeshDescriptionArrayAdapter::GetTransform

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 459 · function

```
const openvdb::math::Transform & FMeshDescriptionArrayAdapter::GetTransform() const
```

Границы Ctags · строки 459–462

```
461 Возвращает *Transform
```

<a id="sym-178138"></a>

## FMeshDescriptionArrayAdapter::SetTransform

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 464 · function

```
void FMeshDescriptionArrayAdapter::SetTransform(const openvdb::math::Transform::Ptr Xform)
```

Выполняет присваивание Transform из Xform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 464–467

```
466 Записывает в Transform значение Xform
```

<a id="sym-178139"></a>

## FMeshDescriptionArrayAdapter::GetBBox

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 471 · function

```
const ProxyLOD::FBBox & FMeshDescriptionArrayAdapter::GetBBox() const
```

Границы Ctags · строки 471–474

```
473 Возвращает BBox
```

<a id="sym-178140"></a>

## FMeshDescriptionArrayAdapter::SetupInstances

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 477 · prototype

```
void FMeshDescriptionArrayAdapter::SetupInstances(int32 MeshCount,TFunctionRef<const FInstancedMeshMergeData * (uint32 Index)> GetMeshFunction)
```

[Разбор связанной реализации](symbols-0179.md#sym-178050)

<a id="sym-178141"></a>

## FMeshDescriptionArrayAdapter::Construct

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 479 · prototype

```
void FMeshDescriptionArrayAdapter::Construct(int32 MeshCount,TFunctionRef<const FMeshMergeData * (uint32 Index)> GetMeshFunction)
```

[Разбор связанной реализации](symbols-0179.md#sym-178051)

<a id="sym-178142"></a>

## FMeshDescriptionArrayAdapter::Construct

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 480 · prototype

```
void FMeshDescriptionArrayAdapter::Construct(int32 MeshCount,TFunctionRef<const FMeshMergeData * (uint32 Index)> GetMeshFunction,TFunctionRef<int32 (uint32 Index)> GetInstanceCountFunction)
```

[Разбор связанной реализации](symbols-0179.md#sym-178053)

<a id="sym-178143"></a>

## FMeshDescriptionArrayAdapter::GetRawMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 482 · prototype

```
const FMeshDescription & FMeshDescriptionArrayAdapter::GetRawMesh(const size_t FaceNumber,int32 & MeshIdx,int32 & InstanceIdx,int32 & LocalFaceNumber,const FMeshDescriptionAttributesGetter ** OutAttributesGetter) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178078)

<a id="sym-178144"></a>

## FMeshDescriptionArrayAdapter::ComputeAABB

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 484 · prototype

```
void FMeshDescriptionArrayAdapter::ComputeAABB(ProxyLOD::FBBox & InOutBBox)
```

[Разбор связанной реализации](symbols-0179.md#sym-178079)

<a id="sym-178145"></a>

## FClosestPolyField::create

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 534 · function

```
ConstPtr FClosestPolyField::create(const FMeshDescriptionArrayAdapter & MeshArray,const openvdb::Int32Grid::Ptr SrcPolyIndexGrid)
```

AST · строки 534–537

```
536 Возвращает ConstPtr(new FClosestPolyField(MeshArray, SrcPolyIndexGrid))
```

<a id="sym-178146"></a>

## FClosestPolyField::FClosestPolyField

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 539 · prototype

```
FClosestPolyField::FClosestPolyField(const FMeshDescriptionArrayAdapter & MeshArray,const openvdb::Int32Grid::Ptr & SrcPolyIndexGrid)
```

[Разбор связанной реализации](symbols-0179.md#sym-178082)

<a id="sym-178147"></a>

## FClosestPolyField::FClosestPolyField

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 541 · prototype

```
FClosestPolyField::FClosestPolyField(const FClosestPolyField & other)
```

[Разбор связанной реализации](symbols-0179.md#sym-178083)

<a id="sym-178148"></a>

## FClosestPolyField::FPolyConstAccessor::FPolyConstAccessor

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 551 · prototype

```
FClosestPolyField::FPolyConstAccessor::FPolyConstAccessor(const openvdb::Int32Grid * PolyIndexGrid,const FMeshDescriptionArrayAdapter * MeshArrayAdapter)
```

[Разбор связанной реализации](symbols-0179.md#sym-178084)

<a id="sym-178149"></a>

## FClosestPolyField::FPolyConstAccessor::Get

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 561 · prototype

```
FMeshDescriptionArrayAdapter::FRawPoly FClosestPolyField::FPolyConstAccessor::Get(const openvdb::Vec3d & WorldPos,bool & bSuccess) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178085)

Комментарий исходника

```
Return the closest poly, also let us know if the query failed.

@param WorldPos    Query location in physical space - will be snapped to a voxel center internally. 
@param bSuccess    On return will be 'true' if the the voxel contained valid data, 'false' otherwise.

@return FRawyPoly  Stuct holding all the data associated with the closest poly in the reference geometry.
```

<a id="sym-178150"></a>

## FClosestPolyField::FPolyConstAccessor::Get

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 562 · function

```
FMeshDescriptionArrayAdapter::FRawPoly FClosestPolyField::FPolyConstAccessor::Get(const FVector3f & WorldPos,bool & bSuccess) const
```

AST · строки 562–565

```
564 Возвращает this->Get(openvdb::Vec3d(WorldPos.X, WorldPos.Y, WorldPos.Z), bSuccess)
```

<a id="sym-178151"></a>

## FClosestPolyField::GetPolyConstAccessor

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 577 · prototype

```
FClosestPolyField::FPolyConstAccessor FClosestPolyField::GetPolyConstAccessor() const
```

[Разбор связанной реализации](symbols-0179.md#sym-178086)

Комментарий исходника

```
For threaded work, each thread should have its own PolyConstAccessor
```

<a id="sym-178152"></a>

## FClosestPolyField::GetVoxelSize

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 585 · function

```
double FClosestPolyField::GetVoxelSize() const
```

AST · строки 585–585

```
585 Возвращает ClosestPolyGrid->voxelSize()[0]
```

<a id="sym-178153"></a>

## FClosestPolyField::MeshAdapter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 590 · function

```
const FMeshDescriptionArrayAdapter & FClosestPolyField::MeshAdapter() const
```

Границы Ctags · строки 590–590

```
590 Возвращает *RawMeshArrayAdapter
```

<a id="sym-178154"></a>

## TAOSMesh::TAOSMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 603 · function

```
TAOSMesh::TAOSMesh()
```

AST · строки 603–608

```
603 Инициализирует — : Vertexes(NULL), Indexes(NULL), NumVertexes(0), NumIndexes(0)
608 Пустое тело функции.
```

<a id="sym-178155"></a>

## TAOSMesh::TAOSMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 611 · function

```
TAOSMesh::TAOSMesh(int32 VertCount,int32 FaceCount)
```

AST · строки 611–618

```
611 Инициализирует — : Vertexes(NULL), Indexes(NULL), NumVertexes(0), NumIndexes(0)
617 Вызывает this->Resize(VertCount, FaceCount)
```

<a id="sym-178156"></a>

## TAOSMesh::~TAOSMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 621 · function

```
TAOSMesh::~TAOSMesh()
```

Передаёт управление this->Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 621–624

```
623 Вызывает this->Empty()
```

<a id="sym-178157"></a>

## TAOSMesh::Empty

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 627 · function

```
void TAOSMesh::Empty()
```

AST · строки 627–636

```
629 Если (Vertexes)
629   Операция — delete[] Vertexes
630 Если (Indexes)
630   Операция — delete[] Indexes
632 Записывает в Vertexes значение NULL
633 Записывает в Indexes значение NULL
634 Записывает в NumVertexes значение 0
635 Записывает в NumIndexes значение 0
```

<a id="sym-178158"></a>

## TAOSMesh::Resize

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 639 · function

```
void TAOSMesh::Resize(int32 VertCount,int32 FaceCount)
```

AST · строки 639–654

```
641 Вызывает check(VertCount > -1)
641 Вызывает check(FaceCount > -1)
643 Вызывает this->Empty()
645 Если (FaceCount > 0 && VertCount > 0)
647   Записывает в NumVertexes значение VertCount
648   Записывает в NumIndexes значение FaceCount * 3
650   Записывает в Vertexes значение new VertexType[VertCount]
651   Записывает в Indexes значение new uint32[NumIndexes]
```

<a id="sym-178159"></a>

## TAOSMesh::SetVertexAndIndexCount

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 657 · function

```
void TAOSMesh::SetVertexAndIndexCount(uint32 VertCount,uint32 IndexCount)
```

AST · строки 657–664

```
659 Вызывает check(VertCount <= NumVertexes)
660 Вызывает check(IndexCount <= NumIndexes)
662 Записывает в NumVertexes значение VertCount
663 Записывает в NumIndexes значение IndexCount
```

<a id="sym-178160"></a>

## TAOSMesh::Swap

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 667 · function

```
void TAOSMesh::Swap(TAOSMesh & other)
```

AST · строки 667–694

```
671 Объявляет — uint32 Tmp = other.NumVertexes;
672 Записывает в other.NumVertexes значение NumVertexes
673 Записывает в NumVertexes значение Tmp
675 Записывает в Tmp значение other.NumIndexes
676 Записывает в other.NumIndexes значение NumIndexes
677 Записывает в NumIndexes значение Tmp
682 Объявляет — VertexType* TmpVp = other.Vertexes;
683 Записывает в other.Vertexes значение Vertexes
684 Записывает в Vertexes значение TmpVp
689 Объявляет — uint32* TmpIdp = other.Indexes;
690 Записывает в other.Indexes значение Indexes
691 Записывает в Indexes значение TmpIdp
```

<a id="sym-178161"></a>

## TAOSMesh::GetFace

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 697 · function

```
openvdb::Vec3I TAOSMesh::GetFace(int32 FaceNumber) const
```

AST · строки 697–703

```
699 Вызывает check(FaceNumber > -1)
699 Вызывает check(uint32(FaceNumber * 3) < NumIndexes)
701 Объявляет — uint32 offset = FaceNumber * 3;
702 Возвращает openvdb::Vec3I(Indexes[offset], Indexes[offset + 1], Indexes[offset + 2])
```

<a id="sym-178162"></a>

## TAOSMesh::GetPosArray

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 706 · function

```
void TAOSMesh::GetPosArray(std::vector<FVector3f> & PosArray) const
```

AST · строки 706–723

```
709 Вызывает PosArray.resize(NumVertexes)
712 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, NumVertexes), [this, &PosArray](const ProxyLOD::FUIntRange& Range) { FVector3f* Pos = PosArray.data(); FPositionNormalVertex* VertexArray = this->Vertexes; for (uint32 r = Range.begin(), R = Range.end(); r < R; ++r) { Pos[r] = VertexArray[r].GetPos(); } })
```

<a id="sym-178163"></a>

## TAOSMesh::GetPosArray::__anonc258b4be0102

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 713 · function

```
TAOSMesh::GetPosArray::__anonc258b4be0102(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 713–722

```
712 Захват лямбды — [this, &PosArray]
714 Объявляет — FVector3f* Pos = PosArray.data();
715 Объявляет — FPositionNormalVertex* VertexArray = this->Vertexes;
718 Цикл — for (uint32 r = Range.begin(), R = Range.end(); r < R; ++r)
720   Записывает в Pos[r] значение VertexArray[r].GetPos()
```

<a id="sym-178164"></a>

## TAOSMesh::ComputeDegenerateTriCount

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshTypes.h, строка 726 · function

```
int32 TAOSMesh::ComputeDegenerateTriCount() const
```

AST · строки 726–745

```
728 Объявляет — int32 DegenerateTriCount = 0;
729 Объявляет — uint32 NumTris = GetNumIndexes() / 3;
730 Цикл — for (uint32 i = 0; i < NumTris; ++i)
732   Объявляет — uint32 Offset = i * 3;
733   Объявляет — uint32 Idx[3] = { Indexes[Offset], Indexes[Offset + 1], Indexes[Offset + 2] };
734   Объявляет — FVector Tri[3] = { Vertexes[Idx[0]].GetPos(), Vertexes[Idx[1]].GetPos(), Vertexes[Idx[2]].GetPos() };
736   Объявляет — const FVector NormalDir = (Tri[2] - Tri[0]) ^ (Tri[1] - Tri[0]);
738   Если (NormalDir.SizeSquared() == 0.0f)
740     Операция — DegenerateTriCount++
744 Возвращает DegenerateTriCount
```

<a id="sym-178165"></a>

## ProxyLOD::ComputeTangentSpace

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 31 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END void ProxyLOD::ComputeTangentSpace(FMeshDescription & RawMesh,const bool bRecomputeNormals)
```

AST · строки 31–36

```
34 Объявляет — EComputeNTBsFlags ComputeNTBsOptions = EComputeNTBsFlags::BlendOverlappingNormals | EComputeNTBsFlags::IgnoreDegenerateTriangles | EComputeNTBsFlags::Tangents | EComputeNTBsFlags::UseMikkTSpace;
35 Вызывает FStaticMeshOperations::ComputeTangentsAndNormals(RawMesh, ComputeNTBsOptions)
```

<a id="sym-178166"></a>

## ProxyLOD::ComputeVertexNormals

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 41 · function

```
void ProxyLOD::ComputeVertexNormals(FVertexDataMesh & InOutMesh,const ENormalComputationMethod Method)
```

AST · строки 41–85

```
48 Объявляет — const DirectX::XMFLOAT3* Pos = (DirectX::XMFLOAT3*) (InOutMesh.Points.GetData());
49 Объявляет — const size_t NumVerts = InOutMesh.Points.Num();
50 Объявляет — const size_t NumFaces = InOutMesh.Indices.Num() / 3;
51 Объявляет — uint32* indices = InOutMesh.Indices.GetData();
53 Объявляет — auto& NormalArray = InOutMesh.Normal;
54 Вызывает ResizeArray(NormalArray, NumVerts)
56 Объявляет — DirectX::XMFLOAT3* Normals = (DirectX::XMFLOAT3*)NormalArray.GetData();
59 Объявляет — DWORD NormalFlags = 0;
60 Выбор ветви — switch (Method)
62   Ветка ENormalComputationMethod::AngleWeighted
63     Обновляет NormalFlags операцией |= с DirectX::CNORM_FLAGS::CNORM_DEFAULT
64     Выходит из ближайшего цикла или switch — break;
65   Ветка ENormalComputationMethod::AreaWeighted
66     Обновляет NormalFlags операцией |= с DirectX::CNORM_FLAGS::CNORM_WEIGHT_BY_AREA
67     Выходит из ближайшего цикла или switch — break;
69   Ветка ENormalComputationMethod::EqualWeighted
70     Обновляет NormalFlags операцией |= с DirectX::CNORM_FLAGS::CNORM_WEIGHT_EQUAL
71     Выходит из ближайшего цикла или switch — break;
74   Ветка default
75     Обновляет NormalFlags операцией |= с DirectX::CNORM_FLAGS::CNORM_DEFAULT
76     Выходит из ближайшего цикла или switch — break;
80 Ветка препроцессора — #if (PROXYLOD_CLOCKWISE_TRIANGLES == 1)
81   Обновляет NormalFlags операцией |= с DirectX::CNORM_FLAGS::CNORM_WIND_CW
83 Вызывает DirectX::ComputeNormals(indices, NumFaces, Pos, NumVerts, NormalFlags, Normals)
```

<a id="sym-178167"></a>

## ProxyLOD::ComputeTangentSpace

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 91 · function

```
void ProxyLOD::ComputeTangentSpace(FVertexDataMesh & InOutMesh,const bool bRecomputeNormals)
```

AST · строки 91–155

```
99 Объявляет — const DirectX::XMFLOAT3* Pos = (DirectX::XMFLOAT3*) (InOutMesh.Points.GetData());
100 Объявляет — const size_t NumVerts = InOutMesh.Points.Num();
101 Объявляет — const size_t NumFaces = InOutMesh.Indices.Num() / 3;
102 Объявляет — uint32* indices = InOutMesh.Indices.GetData();
105 Если (bRecomputeNormals)
107   Объявляет — auto& NormalArray = InOutMesh.Normal;
108   Вызывает ResizeArray(NormalArray, NumVerts)
110   Объявляет — DirectX::XMFLOAT3* Normals = (DirectX::XMFLOAT3*)NormalArray.GetData();
113   Объявляет — DWORD NormalFlags = 0;
114   Обновляет NormalFlags операцией |= с DirectX::CNORM_FLAGS::CNORM_DEFAULT
115   Ветка препроцессора — #if (PROXYLOD_CLOCKWISE_TRIANGLES == 1)
116     Обновляет NormalFlags операцией |= с DirectX::CNORM_FLAGS::CNORM_WIND_CW
118   Вызывает DirectX::ComputeNormals(indices, NumFaces, Pos, NumVerts, NormalFlags, Normals)
123 Объявляет — const auto& NormalArray = InOutMesh.Normal;
124 Объявляет — const DirectX::XMFLOAT3* Normals = (const DirectX::XMFLOAT3*)NormalArray.GetData();
126 Объявляет — const auto& UVArray = InOutMesh.UVs;
127 Объявляет — const DirectX::XMFLOAT2* TexCoords = (const DirectX::XMFLOAT2*)UVArray.GetData();
130 Объявляет — auto& TangentArray = InOutMesh.Tangent;
131 Вызывает ResizeArray(TangentArray, NumVerts)
133 Объявляет — auto& BiTangentArray = InOutMesh.BiTangent;
134 Вызывает ResizeArray(BiTangentArray, NumVerts)
139 Объявляет — DirectX::XMFLOAT4* TangentX = new DirectX::XMFLOAT4[NumVerts];
140 Вызывает DirectX::ComputeTangentFrame(indices, NumFaces, Pos, Normals, TexCoords, NumVerts, TangentX, (DirectX::XMFLOAT3*)BiTangentArray.GetData())
142 Объявляет — auto& TangentHanded = InOutMesh.TangentHanded;
143 Вызывает ResizeArray(TangentHanded, NumVerts)
145 Цикл — for (int32 v = 0; v < NumVerts; ++v)
149   Записывает в TangentHanded[v] значение (TangentX[v].w > 0) ? 1 : -1
151   Записывает в TangentArray[v] значение FVector3f(TangentX[v].x, TangentX[v].y, TangentX[v].z)
154 Если (TangentX)
154   Операция — delete[] TangentX
```

<a id="sym-178168"></a>

## FVertexIdToFaceIdAdjacency::FVertexIdToFaceIdAdjacency

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 162 · function

```
FVertexIdToFaceIdAdjacency::FVertexIdToFaceIdAdjacency(const uint32 * Indices,const int32 NumIndices,const int32 InNumVerts)
```

AST · строки 162–199

```
164 Операция — typedef uint32 VertIdxType;
165 Вызывает check(NumIndices % 3 == 0)
167 Вызывает checkSlow(InNumVerts > -1)
168 Вызывает checkSlow(NumIndices > -1)
170 Если (NumIndices == 0 && InNumVerts == 0)
170   Завершает вызов без значения
174 Объявляет — const int32 NumTris = NumIndices / 3;
179 Вызывает ResizeInializedArray(VertexToFaces, InNumVerts)
185 Цикл — for (int32 f = 0; f < NumTris; ++f)
189   Объявляет — const int32 TriOffset = 3 * f;
190   Вызывает checkSlow(TriOffset + 2 < NumIndices)
191   Объявляет — const VertIdxType VertId[3] = { Indices[TriOffset + 0], Indices[TriOffset + 1], Indices[TriOffset + 2] };
193   Цикл — for (int v = 0; v < 3; ++v)
194     Вызывает checkSlow(VertId[v] < (uint32)InNumVerts)
196     Вызывает VertexToFaces[VertId[v]].Add(f)
```

<a id="sym-178169"></a>

## FVertexIdToFaceIdAdjacency::FindAdjacentFaces

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 211 · function

```
bool FVertexIdToFaceIdAdjacency::FindAdjacentFaces(const uint32 Vert0,const uint32 Vert1,FaceList & AdjFaces) const
```

AST · строки 211–242

```
219 Объявляет — const FaceList& FacesAdjacentToV0 = this->VertexToFaces[Vert0];
220 Объявляет — const FaceList& FacesAdjacentToV1 = this->VertexToFaces[Vert1];
223 Объявляет — bool bManifold = true;
225 Перебор — for (auto V0FaceId : FacesAdjacentToV0)
228   Объявляет — int32 Result = FacesAdjacentToV1.Find(V0FaceId);
229   Если (Result != INDEX_NONE)
231     Вызывает AdjFaces.Add(V0FaceId)
236 Если (AdjFaces.Num() == 0 || AdjFaces.Num() > 2)
238   Записывает в bManifold значение false
241 Возвращает bManifold
```

<a id="sym-178170"></a>

## FVertexIdToFaceIdAdjacency::FVertexIdToFaceIdAdjacency

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 251 · prototype

```
FVertexIdToFaceIdAdjacency::FVertexIdToFaceIdAdjacency()
```

Реализация для этой записи пока не установлена.

<a id="sym-178171"></a>

## FAdjacencyData::SimpleEdge::SimpleEdge

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 264 · function

```
FAdjacencyData::SimpleEdge::SimpleEdge()
```

AST · строки 264–264

```
264 Записывает в Verts[0] значение 0
264 Записывает в Verts[1] значение 0
```

<a id="sym-178172"></a>

## FAdjacencyData::SimpleEdge::SimpleEdge

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 267 · function

```
FAdjacencyData::SimpleEdge::SimpleEdge(const uint32 VertA,const uint32 VertB)
```

AST · строки 267–279

```
269 Если (VertA > VertB)
271   Записывает в Verts[0] значение VertB
272   Записывает в Verts[1] значение VertA
274 Иначе
276   Записывает в Verts[0] значение VertA
277   Записывает в Verts[1] значение VertB
```

<a id="sym-178173"></a>

## FAdjacencyData::SimpleEdge::SimpleEdge

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 281 · function

```
FAdjacencyData::SimpleEdge::SimpleEdge(const SimpleEdge & other)
```

AST · строки 281–285

```
283 Записывает в Verts[0] значение other.Verts[0]
284 Записывает в Verts[1] значение other.Verts[1]
```

<a id="sym-178174"></a>

## FAdjacencyData::SimpleEdge::operator =

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 286 · function

```
SimpleEdge & FAdjacencyData::SimpleEdge::operator =(const SimpleEdge & other)
```

Границы Ctags · строки 286–291

```
288 Записывает в Verts[0] значение other.Verts[0]
289 Записывает в Verts[1] значение other.Verts[1]
290 Возвращает *this
```

<a id="sym-178175"></a>

## FAdjacencyData::SimpleEdge::operator ==

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 293 · function

```
bool FAdjacencyData::SimpleEdge::operator ==(const SimpleEdge & other) const
```

AST · строки 293–296

```
295 Возвращает (Verts[0] == other.Verts[0] && Verts[1] == other.Verts[1])
```

<a id="sym-178176"></a>

## FAdjacencyData::SimpleEdge::operator <

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 298 · function

```
bool FAdjacencyData::SimpleEdge::operator <(const SimpleEdge & other) const
```

AST · строки 298–301

```
300 Возвращает (other.Verts[0] > Verts[0] || (other.Verts[0] == Verts[0] && other.Verts[1] > Verts[1]))
```

<a id="sym-178177"></a>

## FAdjacencyData::SimpleEdgeComparator::operator ()

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 308 · function

```
bool FAdjacencyData::SimpleEdgeComparator::operator ()(const SimpleEdge & lhs,const SimpleEdge & rhs) const
```

AST с фрагментами · строки 308–311

```
310 Возвращает lhs.operator<(rhs)
```

<a id="sym-178178"></a>

## FAdjacencyData::FaceAssociation::FaceAssociation

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 317 · function

```
FAdjacencyData::FaceAssociation::FaceAssociation()
```

AST · строки 317–321

```
317 Инициализирует — : FaceId(-1), NextId(-1), LastId(-1)
321 Пустое тело функции.
```

<a id="sym-178179"></a>

## FAdjacencyData::FaceAssociation::FaceAssociation

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 323 · function

```
FAdjacencyData::FaceAssociation::FaceAssociation(const int32 Id)
```

AST · строки 323–327

```
323 Инициализирует — : FaceId(Id), NextId(Id), LastId(Id)
327 Пустое тело функции.
```

<a id="sym-178180"></a>

## FAdjacencyData::FaceAssociation::FaceAssociation

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 329 · function

```
FAdjacencyData::FaceAssociation::FaceAssociation(const FaceAssociation & other)
```

AST · строки 329–333

```
329 Инициализирует — : FaceId(other.FaceId), NextId(other.NextId), LastId(other.LastId)
333 Пустое тело функции.
```

<a id="sym-178181"></a>

## FAdjacencyData::FAdjacencyData

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 341 · function

```
FAdjacencyData::FAdjacencyData(const uint32 * Indices,const int32 NumIndices,const int32 InNumVerts)
```

AST · строки 341–422

```
341 Инициализирует — : FVertexIdToFaceIdAdjacency(Indices, NumIndices, InNumVerts)
346 Объявляет — int32 NumVerts = InNumVerts;
350 Объявляет — const int32 NumTris = NumIndices / 3;
351 Вызывает check(NumIndices % 3 == 0)
354 Объявляет — std::map< SimpleEdge, FaceList, SimpleEdgeComparator > EdgeToFaceMap;
359 Цикл — for (int32 faceIdx = 0; faceIdx < NumTris; ++faceIdx)
361   Объявляет — int32 offset = 3 * faceIdx;
364   Цикл — for (int32 v = 0; v < 3; ++v)
366     Объявляет — int32 nv = (v + 1) % 3;
367     Вызывает checkSlow(nv < NumVerts)
369     Объявляет — SimpleEdge Edge(Indices[offset + v], Indices[offset + nv]);
370     Объявляет — auto Search = EdgeToFaceMap.find(Edge);
371     Если (Search != EdgeToFaceMap.end())
373       Объявляет — auto& Faces = Search->second;
374       Вызывает Faces.Add(faceIdx)
376     Иначе
378       Вызывает EdgeToFaceMap[Edge].Add(faceIdx)
384 Объявляет — const int32 NumEdges = (int32)(EdgeToFaceMap.size());
386 Вызывает ResizeArray(EdgeArray, NumEdges)
389 Вызывает ResizeInializedArray(EdgeToFaces, NumEdges)
393 Объявляет — int32 offset = 0;
394 Цикл — for (auto iter = EdgeToFaceMap.begin(); iter != EdgeToFaceMap.end(); ++iter)
396   Записывает в EdgeArray[offset] значение iter->first
398   Вызывает Swap(EdgeToFaces[offset], iter->second)
400   Операция — offset++
407 Вызывает ResizeInializedArray(VertexToEdges, NumVerts)
411 Цикл — for (int32 edgeIdx = 0; edgeIdx < NumEdges; ++edgeIdx)
413   Объявляет — const auto& Edge = EdgeArray[edgeIdx];
414   Вызывает checkSlow(Edge.Verts[0] < Edge.Verts[1])
415   Цикл — for (int32 v = 0; v < 2; ++v)
417     Объявляет — uint32 VertIdx = Edge.Verts[v];
418     Вызывает VertexToEdges[VertIdx].Add(edgeIdx)
```

<a id="sym-178182"></a>

## FAdjacencyData::FindAdjacentFaces

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 435 · function

```
bool FAdjacencyData::FindAdjacentFaces(const SimpleEdge & Edge,FaceList & AdjFaces) const
```

Возвращает результат FVertexIdToFaceIdAdjacency::FindAdjacentFaces с аргументами Edge.Verts[0], Edge.Verts[1], AdjFaces. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает FVertexIdToFaceIdAdjacency::FindAdjacentFaces(Edge.Verts[0], Edge.Verts[1], AdjFaces)
```

<a id="sym-178183"></a>

## FAdjacencyData::FAdjacencyData

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 449 · prototype

```
FAdjacencyData::FAdjacencyData(const FAdjacencyData & other)
```

Комментарий исходника

```
don't copy
```

<a id="sym-178184"></a>

## ProxyLOD::SplitHardAngles

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 453 · function

```
void ProxyLOD::SplitHardAngles(const float HardAngleRadians,const TArray<FVector3f> & FaceNormals,const int32 NumVerts,TArray<uint32> & Indices,std::vector<uint32_t> & AdditionalVertices)
```

AST · строки 453–927

```
456 Объявляет — const uint32 NumIndices = Indices.Num();
459 Объявляет — const uint32 NumFaces = NumIndices / 3;
461 Вызывает checkSlow(NumFaces == FaceNormals.Num())
465 Объявляет — FAdjacencyData Adjacency(Indices.GetData(), NumIndices, NumVerts);
469 Объявляет — const int32 NumEdges = Adjacency.EdgeArray.Num();
473 Вызывает std::vector<uint32_t>().swap(AdditionalVertices)
478 Объявляет — TArray<float> EdgeAngleArray;
479 Вызывает ResizeArray(EdgeAngleArray, NumEdges)
486 Цикл — for (int32 edgeIdx = 0; edgeIdx < NumEdges; ++edgeIdx)
489   Объявляет — const auto& Faces = Adjacency.EdgeToFaces[edgeIdx];
491   Если (Faces.Num() == 2)
493     Объявляет — const FVector3f& N0 = FaceNormals[Faces[0]];
494     Объявляет — const FVector3f& N1 = FaceNormals[Faces[1]];
496     Объявляет — const float CosOfAngle = FMath::Clamp(FVector3f::DotProduct(N0, N1), -1.f, 1.f);
497     Объявляет — const float AngleInRadians = FMath::Acos(CosOfAngle);
499     Записывает в EdgeAngleArray[edgeIdx] значение AngleInRadians
501   Иначе
503     Записывает в EdgeAngleArray[edgeIdx] значение 0.f
512 Объявляет — TArray<int32> SplitVertexList;
517 Объявляет — TArray<int16> TwoFaceEdgeMask;
518 Вызывает ResizeInializedArray(TwoFaceEdgeMask, NumEdges)
520 Цикл — for (int32 edgeIdx = 0; edgeIdx < NumEdges; ++edgeIdx)
522   Записывает в TwoFaceEdgeMask[edgeIdx] значение 1
523   Объявляет — const auto& Faces = Adjacency.EdgeToFaces[edgeIdx];
524   Вызывает checkSlow(Faces.Num() > 0)
525   Если (Faces.Num() != 2)
527     Записывает в TwoFaceEdgeMask[edgeIdx] значение 0
537 Объявляет — TArray<int16> VertToSplitMask;
538 Вызывает ResizeInializedArray(VertToSplitMask, NumVerts)
540 Цикл — for (int32 vertIdx = 0; vertIdx < NumVerts; ++vertIdx)
540   Записывает в VertToSplitMask[vertIdx] значение 0
542 Цикл — for (int32 edgeIdx = 0; edgeIdx < NumEdges; ++edgeIdx)
546   Если (TwoFaceEdgeMask[edgeIdx] == 0)
548     Переходит к следующей итерации — continue;
553   Если (EdgeAngleArray[edgeIdx] < HardAngleRadians)
555     Переходит к следующей итерации — continue;
560   Объявляет — const FAdjacencyData::SimpleEdge& Edge = Adjacency.EdgeArray[edgeIdx];
566   Записывает в VertToSplitMask[Edge.Verts[0]] значение 1
567   Записывает в VertToSplitMask[Edge.Verts[1]] значение 1
577 Цикл — for (int32 vertIdx = 0; vertIdx < NumVerts; ++vertIdx)
579   Если (VertToSplitMask[vertIdx] == 1)
581     Объявляет — bool bValid = true;
585     Объявляет — const auto& AdjEdges = Adjacency.VertexToEdges[vertIdx];
587     Перебор — for (auto edgeIdx : AdjEdges)
589       Если (TwoFaceEdgeMask[edgeIdx] == 0)
591         Записывает в bValid значение false
595     Если (bValid == false)
597       Записывает в VertToSplitMask[vertIdx] значение 0
604 Объявляет — int32 NumSplitVerts = 0;
605 Цикл — for (int32 vertIdx = 0; vertIdx < NumVerts; ++vertIdx)
607   Обновляет NumSplitVerts операцией += с VertToSplitMask[vertIdx]
612 Вызывает ResizeInializedArray(SplitVertexList, NumSplitVerts)
615 Объявляет — int32 offset = 0;
616 Цикл — for (int32 vertIdx = 0; vertIdx < NumVerts; ++vertIdx)
618   Если (VertToSplitMask[vertIdx] == 1)
620     Вызывает checkSlow(offset < NumSplitVerts)
621     Записывает в SplitVertexList[offset] значение vertIdx
622     Операция — offset++
631 Если (SplitVertexList.Num() == 0)
633   Завершает вызов без значения
644 Операция — typedef FAdjacencyData::FaceList FaceGroupType;
645 Операция — typedef TArray<FaceGroupType> ListOfFaceGroupType;
647 Объявляет — TArray<ListOfFaceGroupType> PerVertArrayOfFaceGroups;
648 Вызывает ResizeInializedArray(PerVertArrayOfFaceGroups, SplitVertexList.Num())
652 Вызывает Parallel_For(FIntRange(0, SplitVertexList.Num()), [&](const FIntRange& Range)->void { // for (int32 i = 0, IMax = SplitVertexList.Num(); i < IMax; ++i) for (int32 i = Range.begin(); i < Range.end(); ++i) { // The index of the split vert in the vertex array - of the split verts, this is the "i-th" one. const int32 splitVertIdx = SplitVertexList[i]; checkSlow(splitVertIdx < NumVerts && splitVertIdx > -1); // // -- Need to establish connectivity between the faces that are adjacent to the split vert. // // All the edges that are adjacent to this vert. const auto& VertexAdjacentEdges = Adjacency.VertexToEdges[splitVertIdx]; // All the faces that are adjacent to this vertex. const auto& AdjFaces = Adjacency.VertexToFaces[splitVertIdx]; const int32 NumAdjFaces = AdjFaces.Num(); // Start grouping the faces with their neighbor by constructing something // like a link-list. // Generate the link-list elements : each one "owns" a faceId TArray<FAdjacencyData::FaceAssociation> FaceToFaceAssociation; for (const auto& faceIdx : AdjFaces) { FaceToFaceAssociation.Add(FAdjacencyData::FaceAssociation(faceIdx)); } // A map to index into the link-list by faceId std::map<int32, FAdjacencyData::FaceAssociation*> AssociationMap; for (int32 a = 0, AMax = (int32)FaceToFaceAssociation.Num(); a < AMax; ++a) { FAdjacencyData::FaceAssociation& Association = FaceToFaceAssociation[a]; AssociationMap[Association.FaceId] = &(Association); } // loop over the edges, making associations between adjacent faces if the edge isn't "Sharp"
			// Keep track of the sharpest, non-hard edge.  This runner-up may be used to help split the faces
			// should there be only one hard edge.

			float SharpestAbsAngle = -1.f;
			int32 SharpestEdgeIdx = -1;
			for (const auto& edgeIdx : VertexAdjacentEdges)
			{
				const float AbsCurrentAngle = EdgeAngleArray[edgeIdx];

				if (AbsCurrentAngle < HardAngleRadians) // Not a "Hard" edge.  The faces should be connected in this case.
				{
					// Keep track of the sharpest non-hard edge.  Will have to use this to form the splitting groups
					// if there aren't any "hard edges" leaving this vert. if (AbsCurrentAngle > SharpestAbsAngle) { SharpestAbsAngle = AbsCurrentAngle; SharpestEdgeIdx = edgeIdx; } // The faces adj to this edge const auto& Faces = Adjacency.EdgeToFaces[edgeIdx]; // This is redundant check. We have already required that all edges have two faces. checkSlow(Faces.Num() < 3); // need this to be manifold! // By convention, for our link-list LastId <= FaceId <=NextId if (Faces.Num() == 2) { int32 FaceA, FaceB; if (Faces[0] < Faces[1]) { FaceA = Faces[0]; FaceB = Faces[1]; } else { FaceA = Faces[1]; FaceB = Faces[0]; } checkSlow(FaceA != FaceB); auto& AssociationA = AssociationMap[FaceA]; AssociationA->NextId = FaceB; auto& AssociationB = AssociationMap[FaceB]; AssociationB->LastId = FaceA; } } } // How many groups do our associations define? // Lets count the number of times LastId == FaceId; int32 GroupCount = 0; int32 LastCount = 0; int32 NextCount = 0; for (const auto& Association : FaceToFaceAssociation) { if (Association.LastId == Association.FaceId) { LastCount++; GroupCount++; } if (Association.NextId == Association.FaceId) { NextCount++; } } checkSlow(LastCount > 0 && NextCount > 0); // If we have only one group, then use the next sharpest edge to break it into two // if possible. if (GroupCount == 1 && SharpestEdgeIdx != -1) { // Get the faces for the next sharpest edge const auto& Faces = Adjacency.EdgeToFaces[SharpestEdgeIdx]; checkSlow(Faces.Num() < 3); // need this to be manifold! if (Faces.Num() == 2) { int32 FaceA, FaceB; if (Faces[0] < Faces[1]) { FaceA = Faces[0]; FaceB = Faces[1]; } else { FaceA = Faces[1]; FaceB = Faces[0]; } checkSlow(FaceA != FaceB); auto& AssociationA = AssociationMap[FaceA]; //checkSlow(AssociationA->NextId == FaceB || AssociationA->NextId == FaceA || AssociationA->LastId == FaceA); AssociationA->NextId = FaceA; auto& AssociationB = AssociationMap[FaceB]; //checkSlow(AssociationB->LastId == FaceA || AssociationB->NextId == FaceB || AssociationB->LastId == FaceB); AssociationB->LastId = FaceB; GroupCount++; } } // Should I fix the triangles now? Okay, lets do that, but it might be better to store this information and do that // in a following parallel pass. // loop over the groups in the association. // The i-th split vert now has the face group ListOfFaceGroupType& FaceGroups = PerVertArrayOfFaceGroups[i]; if (GroupCount > 1) { for (auto& Association : FaceToFaceAssociation) { if (Association.FaceId != -1) { // Add this group. FaceGroups.Add(FaceGroupType()); FaceGroupType& FacesInGroup = FaceGroups.Last(); FacesInGroup.Add(Association.FaceId); // Go Forward, if there is a next if (Association.NextId != Association.FaceId) { int32 NextId = Association.NextId; int32 CurId = Association.FaceId; while (NextId != CurId && CurId != -1) { auto& CurAssociation = AssociationMap[NextId]; CurId = CurAssociation->FaceId; NextId = CurAssociation->NextId; if (CurId != -1) FacesInGroup.Add(CurId); // Mark as used CurAssociation->FaceId = -1; } } // Go backward, if there is a Last if (Association.LastId != Association.FaceId) { int32 LastId = Association.LastId; int32 CurId = Association.FaceId; while (LastId != CurId && CurId != -1) { auto& CurAssociation = AssociationMap[LastId]; CurId = CurAssociation->FaceId; LastId = CurAssociation->LastId; if (CurId != -1) FacesInGroup.Add(CurId); // Mark as used CurAssociation->FaceId = -1; } } // Mark this one as used: Association.FaceId = -1; } } } else // There was only one group. Put all the faces in it. { FaceGroups.Add(FaceGroupType()); FaceGroupType& FacesInGroup = FaceGroups.Last(); for (auto& Association : FaceToFaceAssociation) { FacesInGroup.Add(Association.FaceId); } } } })
880 Цикл — for (int32 i = 0, IMax = SplitVertexList.Num(); i < IMax; ++i)
883   Объявляет — const int32 splitVertIdx = SplitVertexList[i];
886   Объявляет — const ListOfFaceGroupType& FaceGroups = PerVertArrayOfFaceGroups[i];
891   Цикл — for (int32 faceGroupIDx = 0, FGmax = (int32)FaceGroups.Num(); faceGroupIDx < FGmax; ++faceGroupIDx)
894     Если (faceGroupIDx == 0)
894       Переходит к следующей итерации — continue;
896     Объявляет — const auto& FacesInGroup = FaceGroups[faceGroupIDx];
899     Объявляет — uint32 NewVertOffset = (uint32)AdditionalVertices.size() + (uint32)NumVerts;
901     Перебор — for (const auto FaceId : FacesInGroup)
908       Объявляет — int32 offset = 3 * FaceId;
909       Цикл — for (int32 v = 0; v < 3; ++v)
911         Вызывает checkSlow(v + offset < (int32)NumIndices)
913         Если (Indices[v + offset] == splitVertIdx)
915           Записывает в Indices[v + offset] значение NewVertOffset
921     Вызывает AdditionalVertices.push_back(splitVertIdx)
```

<a id="sym-178185"></a>

## ProxyLOD::SplitHardAngles::__anon581b04200102

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 653 · function

```
void ProxyLOD::SplitHardAngles::__anon581b04200102(const FIntRange& Range)
```

Лямбда AST · строки 653–875

```
652 Захват лямбды — [&]
655 Цикл — for (int32 i = Range.begin(); i < Range.end(); ++i)
659   Объявляет — const int32 splitVertIdx = SplitVertexList[i];
661   Вызывает checkSlow(splitVertIdx < NumVerts && splitVertIdx > -1)
669   Объявляет — const auto& VertexAdjacentEdges = Adjacency.VertexToEdges[splitVertIdx];
673   Объявляет — const auto& AdjFaces = Adjacency.VertexToFaces[splitVertIdx];
674   Объявляет — const int32 NumAdjFaces = AdjFaces.Num();
680   Объявляет — TArray<FAdjacencyData::FaceAssociation> FaceToFaceAssociation;
681   Перебор — for (const auto& faceIdx : AdjFaces)
683     Вызывает FaceToFaceAssociation.Add(FAdjacencyData::FaceAssociation(faceIdx))
687   Объявляет — std::map<int32, FAdjacencyData::FaceAssociation*> AssociationMap;
688   Цикл — for (int32 a = 0, AMax = (int32)FaceToFaceAssociation.Num(); a < AMax; ++a)
690     Объявляет — FAdjacencyData::FaceAssociation& Association = FaceToFaceAssociation[a];
691     Записывает в AssociationMap[Association.FaceId] значение &(Association)
698   Объявляет — float SharpestAbsAngle = -1.f;
699   Объявляет — int32 SharpestEdgeIdx = -1;
700   Перебор — for (const auto& edgeIdx : VertexAdjacentEdges)
702     Объявляет — const float AbsCurrentAngle = EdgeAngleArray[edgeIdx];
704     Если (AbsCurrentAngle < HardAngleRadians)
709       Если (AbsCurrentAngle > SharpestAbsAngle)
711         Записывает в SharpestAbsAngle значение AbsCurrentAngle
712         Записывает в SharpestEdgeIdx значение edgeIdx
717       Объявляет — const auto& Faces = Adjacency.EdgeToFaces[edgeIdx];
719       Вызывает checkSlow(Faces.Num() < 3)
722       Если (Faces.Num() == 2)
724         Объявляет — int32 FaceA, FaceB;
725         Если (Faces[0] < Faces[1])
727           Записывает в FaceA значение Faces[0]
728           Записывает в FaceB значение Faces[1]
730         Иначе
732           Записывает в FaceA значение Faces[1]
733           Записывает в FaceB значение Faces[0]
736         Вызывает checkSlow(FaceA != FaceB)
738         Объявляет — auto& AssociationA = AssociationMap[FaceA];
739         Записывает в AssociationA->NextId значение FaceB
741         Объявляет — auto& AssociationB = AssociationMap[FaceB];
742         Записывает в AssociationB->LastId значение FaceA
750   Объявляет — int32 GroupCount = 0;
751   Объявляет — int32 LastCount = 0;
752   Объявляет — int32 NextCount = 0;
753   Перебор — for (const auto& Association : FaceToFaceAssociation)
755     Если (Association.LastId == Association.FaceId)
757       Операция — LastCount++
758       Операция — GroupCount++
760     Если (Association.NextId == Association.FaceId)
762       Операция — NextCount++
766   Вызывает checkSlow(LastCount > 0 && NextCount > 0)
771   Если (GroupCount == 1 && SharpestEdgeIdx != -1)
774     Объявляет — const auto& Faces = Adjacency.EdgeToFaces[SharpestEdgeIdx];
776     Вызывает checkSlow(Faces.Num() < 3)
778     Если (Faces.Num() == 2)
780       Объявляет — int32 FaceA, FaceB;
781       Если (Faces[0] < Faces[1])
783         Записывает в FaceA значение Faces[0]
784         Записывает в FaceB значение Faces[1]
786       Иначе
788         Записывает в FaceA значение Faces[1]
789         Записывает в FaceB значение Faces[0]
792       Вызывает checkSlow(FaceA != FaceB)
794       Объявляет — auto& AssociationA = AssociationMap[FaceA];
796       Записывает в AssociationA->NextId значение FaceA
798       Объявляет — auto& AssociationB = AssociationMap[FaceB];
800       Записывает в AssociationB->LastId значение FaceB
802       Операция — GroupCount++
812   Объявляет — ListOfFaceGroupType& FaceGroups = PerVertArrayOfFaceGroups[i];
813   Если (GroupCount > 1)
815     Перебор — for (auto& Association : FaceToFaceAssociation)
817       Если (Association.FaceId != -1)
820         Вызывает FaceGroups.Add(FaceGroupType())
822         Объявляет — FaceGroupType& FacesInGroup = FaceGroups.Last();
823         Вызывает FacesInGroup.Add(Association.FaceId)
826         Если (Association.NextId != Association.FaceId)
828           Объявляет — int32 NextId = Association.NextId;
829           Объявляет — int32 CurId = Association.FaceId;
830           Цикл с условием — while (NextId != CurId && CurId != -1)
832             Объявляет — auto& CurAssociation = AssociationMap[NextId];
833             Записывает в CurId значение CurAssociation->FaceId
834             Записывает в NextId значение CurAssociation->NextId
835             Если (CurId != -1)
835               Вызывает FacesInGroup.Add(CurId)
838             Записывает в CurAssociation->FaceId значение -1
843         Если (Association.LastId != Association.FaceId)
845           Объявляет — int32 LastId = Association.LastId;
846           Объявляет — int32 CurId = Association.FaceId;
847           Цикл с условием — while (LastId != CurId && CurId != -1)
849             Объявляет — auto& CurAssociation = AssociationMap[LastId];
850             Записывает в CurId значение CurAssociation->FaceId
851             Записывает в LastId значение CurAssociation->LastId
852             Если (CurId != -1)
852               Вызывает FacesInGroup.Add(CurId)
855             Записывает в CurAssociation->FaceId значение -1
860         Записывает в Association.FaceId значение -1
864   Иначе
866     Вызывает FaceGroups.Add(FaceGroupType())
867     Объявляет — FaceGroupType& FacesInGroup = FaceGroups.Last();
868     Перебор — for (auto& Association : FaceToFaceAssociation)
870       Вызывает FacesInGroup.Add(Association.FaceId)
```

<a id="sym-178186"></a>

## ProxyLOD::SplitHardAngles

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 929 · function

```
void ProxyLOD::SplitHardAngles(const float HardAngleDegrees,FVertexDataMesh & InOutMesh)
```

AST · строки 929–974

```
931 Объявляет — const float HardAngleRadians = FMath::Abs(FMath::DegreesToRadians(HardAngleDegrees));
935 Объявляет — const int32 NumIndices = InOutMesh.Indices.Num();
936 Объявляет — const int32 NumTriangles = NumIndices / 3;
938 Если (NumTriangles < 2)
938   Завершает вызов без значения
942 Объявляет — TArray<FVector3f> FaceNormals;
943 Вызывает ResizeArray(FaceNormals, NumTriangles)
947 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FIntRange(0, NumTriangles), [&InOutMesh, &FaceNormals](const ProxyLOD::FIntRange& Range) { const uint32* Indices = InOutMesh.Indices.GetData(); FVector3f Pos[3]; for (uint32 f = Range.begin(), F = Range.end(); f < F; ++f) { const uint32 offset = 3 * f; const uint32 ids[3] = { Indices[offset] , Indices[offset + 1] , Indices[offset + 2] }; Pos[0] = InOutMesh.Points[ids[0]]; Pos[1] = InOutMesh.Points[ids[1]]; Pos[2] = InOutMesh.Points[ids[2]]; FaceNormals[f] = ComputeNormal(Pos); } })
965 Объявляет — const int32 NumVerts = InOutMesh.Points.Num();
966 Объявляет — std::vector<uint32_t> dupVerts;
967 Вызывает ProxyLOD::SplitHardAngles(HardAngleRadians, FaceNormals, NumVerts, InOutMesh.Indices, dupVerts)
972 Вызывает SplitVertices(InOutMesh, dupVerts)
```

<a id="sym-178187"></a>

## ProxyLOD::SplitHardAngles::__anon581b04200202

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 948 · function

```
ProxyLOD::SplitHardAngles::__anon581b04200202(const ProxyLOD::FIntRange& Range)
```

Лямбда AST · строки 948–963

```
947 Захват лямбды — [&InOutMesh, &FaceNormals]
949 Объявляет — const uint32* Indices = InOutMesh.Indices.GetData();
951 Объявляет — FVector3f Pos[3];
952 Цикл — for (uint32 f = Range.begin(), F = Range.end(); f < F; ++f)
954   Объявляет — const uint32 offset = 3 * f;
955   Объявляет — const uint32 ids[3] = { Indices[offset] , Indices[offset + 1] , Indices[offset + 2] };
956   Записывает в Pos[0] значение InOutMesh.Points[ids[0]]
957   Записывает в Pos[1] значение InOutMesh.Points[ids[1]]
958   Записывает в Pos[2] значение InOutMesh.Points[ids[2]]
960   Записывает в FaceNormals[f] значение ComputeNormal(Pos)
```

<a id="sym-178188"></a>

## __anon581b04200311::RemapMeshData

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 980 · function

```
void __anon581b04200311::RemapMeshData(TArray<T> & InOutVector,int32 OldSize,const std::vector<uint32_t> & dupList)
```

AST · строки 980–1001

```
982 Объявляет — uint32 NumDup = dupList.size();
983 Если (InOutVector.Num() == OldSize && NumDup != 0)
986   Объявляет — TArray<T> Tmp;
987   Вызывает ResizeArray(Tmp, OldSize + NumDup)
989   Цикл — for (int32 i = 0; i < OldSize; ++i)
991     Записывает в Tmp[i] значение InOutVector[i]
994   Цикл — for (uint32 d = 0; d < NumDup; ++d)
996     Записывает в Tmp[OldSize + d] значение InOutVector[dupList[d]]
999   Вызывает Swap(Tmp, InOutVector)
```

<a id="sym-178189"></a>

## ProxyLOD::SplitVertices

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1006 · function

```
void ProxyLOD::SplitVertices(FVertexDataMesh & InOutMesh,const std::vector<uint32_t> & dupVerts)
```

AST · строки 1006–1033

```
1008 Объявляет — const uint32 NumDup = dupVerts.size();
1011 Если (NumDup == 0)
1011   Завершает вызов без значения
1013 Объявляет — const uint32 OldVertNum = InOutMesh.Points.Num();
1015 Вызывает RemapMeshData(InOutMesh.Points, OldVertNum, dupVerts)
1017 Вызывает RemapMeshData(InOutMesh.Normal, OldVertNum, dupVerts)
1019 Вызывает RemapMeshData(InOutMesh.Tangent, OldVertNum, dupVerts)
1021 Вызывает RemapMeshData(InOutMesh.BiTangent, OldVertNum, dupVerts)
1023 Вызывает RemapMeshData(InOutMesh.TransferNormal, OldVertNum, dupVerts)
1025 Вызывает RemapMeshData(InOutMesh.TangentHanded, OldVertNum, dupVerts)
1027 Вызывает RemapMeshData(InOutMesh.UVs, OldVertNum, dupVerts)
1029 Вызывает RemapMeshData(InOutMesh.FaceColors, OldVertNum, dupVerts)
1031 Вызывает RemapMeshData(InOutMesh.FacePartition, OldVertNum, dupVerts)
```

<a id="sym-178190"></a>

## ProxyLOD::CacheNormals

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1036 · function

```
void ProxyLOD::CacheNormals(FVertexDataMesh & InMesh)
```

AST · строки 1036–1046

```
1038 Объявляет — const int32 NumNormals = InMesh.Normal.Num();
1039 Объявляет — TArray<FVector3f>& CachedNormals = InMesh.TransferNormal;
1040 Вызывает ResizeArray(CachedNormals, NumNormals)
1042 Цикл — for (int32 i = 0; i < NumNormals; ++i)
1044   Записывает в CachedNormals[i] значение InMesh.Normal[i]
```

<a id="sym-178191"></a>

## ProxyLOD::VerifyAdjacency

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1050 · function

```
int ProxyLOD::VerifyAdjacency(const uint32 * EdgeAdjacentFaceArray,const uint32 NumEdgeAdjacentFaces)
```

AST · строки 1050–1089

```
1052 Объявляет — int FailureCount = 0;
1053 Объявляет — const uint32 NumFaces = NumEdgeAdjacentFaces / 3;
1054 Вызывает check(NumEdgeAdjacentFaces % 3 == 0)
1058 Цикл — for (uint32 f = 0; f < NumFaces; ++f)
1061   Объявляет — const uint32 FaceIdx = f * 3;
1064   Объявляет — const uint32 AdjFaces[3] = { EdgeAdjacentFaceArray[FaceIdx], EdgeAdjacentFaceArray[FaceIdx + 1], EdgeAdjacentFaceArray[FaceIdx + 2] };
1066   Цикл — for (int i = 0; i < 3; ++i)
1069     Объявляет — bool bValid = AdjFaces[i] < NumFaces;
1073     Объявляет — const uint32 AdjFaceIdx = 3 * AdjFaces[i];
1076     Объявляет — const uint32 AdjAdjFaces[3] = { EdgeAdjacentFaceArray[AdjFaceIdx], EdgeAdjacentFaceArray[AdjFaceIdx + 1], EdgeAdjacentFaceArray[AdjFaceIdx + 2] };
1079     Записывает в bValid значение bValid && (AdjAdjFaces[0] == f || AdjAdjFaces[1] == f || AdjAdjFaces[2] == f)
1081     Если (!bValid)
1083       Обновляет FailureCount операцией += с 1
1088 Возвращает FailureCount
```

<a id="sym-178192"></a>

## ProxyLOD::ComputeFaceAveragedVertexNormals

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1091 · function

```
void ProxyLOD::ComputeFaceAveragedVertexNormals(FAOSMesh & InOutMesh)
```

AST · строки 1091–1147

```
1095 Объявляет — FVertexIdToFaceIdAdjacency AdjacencyData(InOutMesh.Indexes, InOutMesh.GetNumIndexes(), InOutMesh.GetNumVertexes());
1097 Объявляет — uint32 NumFaces = InOutMesh.GetNumIndexes() / 3;
1100 Объявляет — FVector3f* FaceNormals = new FVector3f[NumFaces];
1102 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, NumFaces), [&InOutMesh, FaceNormals](const ProxyLOD::FUIntRange& Range) { FVector3f Pos[3]; for (uint32 f = Range.begin(), F = Range.end(); f < F; ++f) { const openvdb::Vec3I Tri = InOutMesh.GetFace(f); Pos[0] = InOutMesh.Vertexes[Tri[0]].GetPos(); Pos[1] = InOutMesh.Vertexes[Tri[1]].GetPos(); Pos[2] = InOutMesh.Vertexes[Tri[2]].GetPos(); FaceNormals[f] = ComputeNormal(Pos); } })
1118 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, InOutMesh.GetNumVertexes()), [&AdjacencyData, &InOutMesh, FaceNormals](const ProxyLOD::FUIntRange& Range) { // loop over vertexes in this range for (uint32 v = Range.begin(), V = Range.end(); v < V; ++v) { // This vertex auto& AOSVertex = InOutMesh.Vertexes[v]; // zero the associated normal AOSVertex.Normal = FVector3f(0.f, 0.f, 0.f); // loop over all the faces that share this vertex, accumulating the normal const auto& AdjFaces = AdjacencyData.VertexToFaces[v]; checkSlow(AdjFaces.Num() != 0); if (AdjFaces.Num() != 0) { for (auto FaceId: AdjFaces) { checkSlow(FaceId > -1); AOSVertex.Normal += FaceNormals[FaceId]; } AOSVertex.Normal.Normalize(); } } })
1146 Операция — delete[] FaceNormals
```

<a id="sym-178193"></a>

## ProxyLOD::ComputeFaceAveragedVertexNormals::__anon581b04200402

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1103 · function

```
ProxyLOD::ComputeFaceAveragedVertexNormals::__anon581b04200402(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 1103–1115

```
1102 Захват лямбды — [&InOutMesh, FaceNormals]
1104 Объявляет — FVector3f Pos[3];
1105 Цикл — for (uint32 f = Range.begin(), F = Range.end(); f < F; ++f)
1107   Объявляет — const openvdb::Vec3I Tri = InOutMesh.GetFace(f);
1108   Записывает в Pos[0] значение InOutMesh.Vertexes[Tri[0]].GetPos()
1109   Записывает в Pos[1] значение InOutMesh.Vertexes[Tri[1]].GetPos()
1110   Записывает в Pos[2] значение InOutMesh.Vertexes[Tri[2]].GetPos()
1112   Записывает в FaceNormals[f] значение ComputeNormal(Pos)
```

<a id="sym-178194"></a>

## ProxyLOD::ComputeFaceAveragedVertexNormals::__anon581b04200502

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1119 · function

```
ProxyLOD::ComputeFaceAveragedVertexNormals::__anon581b04200502(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 1119–1143

```
1118 Захват лямбды — [&AdjacencyData, &InOutMesh, FaceNormals]
1121 Цикл — for (uint32 v = Range.begin(), V = Range.end(); v < V; ++v)
1124   Объявляет — auto& AOSVertex = InOutMesh.Vertexes[v];
1127   Записывает в AOSVertex.Normal значение FVector3f(0.f, 0.f, 0.f)
1130   Объявляет — const auto& AdjFaces = AdjacencyData.VertexToFaces[v];
1131   Вызывает checkSlow(AdjFaces.Num() != 0)
1133   Если (AdjFaces.Num() != 0)
1135     Перебор — for (auto FaceId: AdjFaces)
1137       Вызывает checkSlow(FaceId > -1)
1138       Обновляет AOSVertex.Normal операцией += с FaceNormals[FaceId]
1140     Вызывает AOSVertex.Normal.Normalize()
```

<a id="sym-178195"></a>

## ProxyLOD::AddDefaultTangentSpace

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1150 · function

```
void ProxyLOD::AddDefaultTangentSpace(FVertexDataMesh & VertexDataMesh)
```

AST · строки 1150–1218

```
1155 Объявляет — const uint32 DstNumPositions = VertexDataMesh.Points.Num();
1157 Объявляет — TArray<FVector3f>& NormalArray = VertexDataMesh.Normal;
1158 Объявляет — TArray<FVector3f>& TangetArray = VertexDataMesh.Tangent;
1159 Объявляет — TArray<FVector3f>& BiTangetArray = VertexDataMesh.BiTangent;
1162 Объявляет — ProxyLOD::FTaskGroup TaskGroup;
1165 Вызывает TaskGroup.Run([&] { ResizeArray(NormalArray, DstNumPositions); })
1170 Вызывает TaskGroup.Run([&] { ResizeArray(TangetArray, DstNumPositions); })
1175 Вызывает TaskGroup.RunAndWait([&] { ResizeArray(BiTangetArray, DstNumPositions); })
1184 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, DstNumPositions), [&NormalArray](const ProxyLOD::FUIntRange& Range) { for (uint32 i = Range.begin(), I = Range.end(); i < I; ++i) { NormalArray[i] = FVector3f(0, 0, 1); } } )
1197 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, DstNumPositions), [&TangetArray](const ProxyLOD::FUIntRange& Range) { for (uint32 i = Range.begin(), I = Range.end(); i < I; ++i) { TangetArray[i] = FVector3f(1, 0, 0); } } )
1208 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, DstNumPositions), [&BiTangetArray](const ProxyLOD::FUIntRange& Range) { for (uint32 i = Range.begin(), I = Range.end(); i < I; ++i) { BiTangetArray[i] = FVector3f(0, 1, 0); } } )
```

<a id="sym-178196"></a>

## ProxyLOD::AddDefaultTangentSpace::__anon581b04200602

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1166 · function

```
ProxyLOD::AddDefaultTangentSpace::__anon581b04200602
```

Лямбда AST · строки 1166–1168

```
1165 Захват лямбды — [&]
1167 Вызывает ResizeArray(NormalArray, DstNumPositions)
```

<a id="sym-178197"></a>

## ProxyLOD::AddDefaultTangentSpace::__anon581b04200702

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1171 · function

```
ProxyLOD::AddDefaultTangentSpace::__anon581b04200702
```

Лямбда AST · строки 1171–1173

```
1170 Захват лямбды — [&]
1172 Вызывает ResizeArray(TangetArray, DstNumPositions)
```

<a id="sym-178198"></a>

## ProxyLOD::AddDefaultTangentSpace::__anon581b04200802

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1176 · function

```
ProxyLOD::AddDefaultTangentSpace::__anon581b04200802
```

Лямбда AST · строки 1176–1178

```
1175 Захват лямбды — [&]
1177 Вызывает ResizeArray(BiTangetArray, DstNumPositions)
```

<a id="sym-178199"></a>

## ProxyLOD::AddDefaultTangentSpace::__anon581b04200902

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1186 · function

```
ProxyLOD::AddDefaultTangentSpace::__anon581b04200902(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 1186–1191

```
1185 Захват лямбды — [&NormalArray]
1187 Цикл — for (uint32 i = Range.begin(), I = Range.end(); i < I; ++i)
1189   Записывает в NormalArray[i] значение FVector3f(0, 0, 1)
```

<a id="sym-178200"></a>

## ProxyLOD::AddDefaultTangentSpace::__anon581b04200a02

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1199 · function

```
ProxyLOD::AddDefaultTangentSpace::__anon581b04200a02(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 1199–1204

```
1198 Захват лямбды — [&TangetArray]
1200 Цикл — for (uint32 i = Range.begin(), I = Range.end(); i < I; ++i)
1202   Записывает в TangetArray[i] значение FVector3f(1, 0, 0)
```

<a id="sym-178201"></a>

## ProxyLOD::AddDefaultTangentSpace::__anon581b04200b02

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1210 · function

```
ProxyLOD::AddDefaultTangentSpace::__anon581b04200b02(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 1210–1215

```
1209 Захват лямбды — [&BiTangetArray]
1211 Цикл — for (uint32 i = Range.begin(), I = Range.end(); i < I; ++i)
1213   Записывает в BiTangetArray[i] значение FVector3f(0, 1, 0)
```

<a id="sym-178202"></a>

## ProxyLOD::ComputeBogusTangentAndBiTangent

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1220 · function

```
void ProxyLOD::ComputeBogusTangentAndBiTangent(FVertexDataMesh & VertexDataMesh)
```

AST · строки 1220–1242

```
1222 Объявляет — const int32 NumVerts = VertexDataMesh.Points.Num();
1224 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FIntRange(0, NumVerts), [&VertexDataMesh](const ProxyLOD::FIntRange& Range) { auto& TangentArray = VertexDataMesh.Tangent; auto& BiTangentArray = VertexDataMesh.BiTangent; auto& NormalArray = VertexDataMesh.Normal; for (int32 i = Range.begin(), I = Range.end(); i < I; ++i) { TangentArray[i] = FVector3f(1, 0, 0); BiTangentArray[i] = FVector3f::CrossProduct(NormalArray[i], TangentArray[i]); TangentArray[i] = FVector3f::CrossProduct(BiTangentArray[i], NormalArray[i]); } })
```

<a id="sym-178203"></a>

## ProxyLOD::ComputeBogusTangentAndBiTangent::__anon581b04200c02

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1226 · function

```
ProxyLOD::ComputeBogusTangentAndBiTangent::__anon581b04200c02(const ProxyLOD::FIntRange& Range)
```

Лямбда AST · строки 1226–1240

```
1225 Захват лямбды — [&VertexDataMesh]
1227 Объявляет — auto& TangentArray = VertexDataMesh.Tangent;
1228 Объявляет — auto& BiTangentArray = VertexDataMesh.BiTangent;
1229 Объявляет — auto& NormalArray = VertexDataMesh.Normal;
1231 Цикл — for (int32 i = Range.begin(), I = Range.end(); i < I; ++i)
1234   Записывает в TangentArray[i] значение FVector3f(1, 0, 0)
1235   Записывает в BiTangentArray[i] значение FVector3f::CrossProduct(NormalArray[i], TangentArray[i])
1236   Записывает в TangentArray[i] значение FVector3f::CrossProduct(BiTangentArray[i], NormalArray[i])
```

<a id="sym-178204"></a>

## ProxyLOD::ComputeBogusNormalTangentAndBiTangent

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1244 · function

```
void ProxyLOD::ComputeBogusNormalTangentAndBiTangent(FVertexDataMesh & VertexDataMesh)
```

AST · строки 1244–1273

```
1246 Объявляет — const int32 NumVerts = VertexDataMesh.Points.Num();
1247 Объявляет — auto& TangentArray = VertexDataMesh.Tangent;
1248 Объявляет — auto& BiTangentArray = VertexDataMesh.BiTangent;
1249 Объявляет — auto& NormalArray = VertexDataMesh.Normal;
1250 Объявляет — auto& H = VertexDataMesh.TangentHanded;
1252 Вызывает ResizeArray(TangentArray, NumVerts)
1253 Вызывает ResizeArray(BiTangentArray, NumVerts)
1254 Вызывает ResizeArray(NormalArray, NumVerts)
1255 Вызывает ResizeArray(H, NumVerts)
1259 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FIntRange(0, NumVerts), [&](const ProxyLOD::FIntRange& Range) { for (int32 i = Range.begin(), I = Range.end(); i < I; ++i) { TangentArray[i] = FVector3f(1, 0, 0); BiTangentArray[i] = FVector3f(0, 1, 0); NormalArray[i] = FVector3f(0, 0, 1); H[i] = 1; } })
```

<a id="sym-178205"></a>

## ProxyLOD::ComputeBogusNormalTangentAndBiTangent::__anon581b04200d02

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1261 · function

```
ProxyLOD::ComputeBogusNormalTangentAndBiTangent::__anon581b04200d02(const ProxyLOD::FIntRange& Range)
```

Лямбда AST · строки 1261–1271

```
1260 Захват лямбды — [&]
1262 Цикл — for (int32 i = Range.begin(), I = Range.end(); i < I; ++i)
1265   Записывает в TangentArray[i] значение FVector3f(1, 0, 0)
1266   Записывает в BiTangentArray[i] значение FVector3f(0, 1, 0)
1267   Записывает в NormalArray[i] значение FVector3f(0, 0, 1)
1268   Записывает в H[i] значение 1
```

<a id="sym-178206"></a>

## TAddNormals

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1277 · function

```
void TAddNormals(TAOSMesh<T> & Mesh)
```

Передаёт управление ProxyLOD::ComputeFaceAveragedVertexNormals с аргументами Mesh. Сам вызов записан как отдельная инструкция.

AST · строки 1277–1280

```
1279 Вызывает ProxyLOD::ComputeFaceAveragedVertexNormals(Mesh)
```

<a id="sym-178207"></a>

## TAddNormals

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1283 · function

```
void TAddNormals(TAOSMesh<FPositionOnlyVertex> & Mesh)
```

AST · строки 1283–1286

```
1284 Пустое тело функции.
```

<a id="sym-178208"></a>

## ProxyLOD::AddNormals

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1289 · function

```
void ProxyLOD::AddNormals(TAOSMesh<FPositionOnlyVertex> & InOutMesh)
```

AST с фрагментами · строки 1289–1294

```
1291 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::AddNormals)
1293 Вызывает TAddNormals(InOutMesh)
```

<a id="sym-178209"></a>

## CorrectCollapsedWalls

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1306 · function

```
int32 CorrectCollapsedWalls(const ProxyLOD::FkDOPTree & kDOPTree,const TArray<uint32> & IndexArray,TArray<FVector3f> & PositionArray,const float VoxelSize)
```

AST · строки 1306–1432

```
1311 Операция — typedef uint32 EdgeIdType;
1312 Операция — typedef uint32 FaceIdType;
1315 Объявляет — ProxyLOD::FUnitTransformDataProvider kDOPDataProvider(kDOPTree);
1319 Объявляет — int32 NumEdges = IndexArray.Num();
1323 Объявляет — std::unordered_map<FaceIdType, std::vector<FaceIdType>> IntersectionListMap;
1325 Объявляет — const auto* Indices = IndexArray.GetData();
1326 Объявляет — auto* Pos = PositionArray.GetData();
1329 Объявляет — auto GetFace = [Indices, Pos](int32 FaceIdx, FVector3f(&Verts)[3]) { const uint32 Idx[3] = { Indices[3 * FaceIdx], Indices[3 * FaceIdx + 1], Indices[3 * FaceIdx + 2] }; Verts[0] = Pos[Idx[0]]; Verts[1] = Pos[Idx[1]]; Verts[2] = Pos[Idx[2]]; };
1338 Объявляет — auto GetFaceNormal = [&GetFace](int32 FaceIdx)->FVector3f { FVector3f Verts[3]; GetFace(FaceIdx, Verts); return ComputeNormal(Verts); };
1346 Объявляет — int32 TestCount = 0;
1347 Цикл — for (int32 FaceIdx = 0; FaceIdx < NumEdges / 3; ++FaceIdx)
1350   Объявляет — FVector3f Verts[3];
1351   Вызывает GetFace(FaceIdx, Verts)
1353   Объявляет — const FVector3f FaceNormal = ComputeNormal(Verts);
1356   Цикл — for (int32 j = 0; j < 3; ++j)
1358     Объявляет — int32 sV = j;
1359     Объявляет — int32 eV = (j + 1) % 3;
1361     Объявляет — FkHitResult kDOPResult;
1363     Объявляет — TkDOPLineCollisionCheck<const ProxyLOD::FUnitTransformDataProvider, uint32> EdgeRay(FVector(Verts[sV]), FVector(Verts[eV]), true, kDOPDataProvider, &kDOPResult);
1365     Объявляет — bool bHit = kDOPTree.LineCheck(EdgeRay);
1367     Если (bHit)
1370       Объявляет — int32 HitTriId = kDOPResult.Item;
1373       Если (HitTriId == FaceIdx)
1375         Переходит к следующей итерации — continue;
1379       Если (kDOPResult.Time > 0.999 || kDOPResult.Time < 0.001)
1381         Переходит к следующей итерации — continue;
1385       Объявляет — const FVector3f HitFaceNormal = GetFaceNormal(HitTriId);
1386       Если (FVector3f::DotProduct(FaceNormal, HitFaceNormal) > -0.94f)
1388         Переходит к следующей итерации — continue;
1391       Операция — TestCount++
1393       Объявляет — auto Search = IntersectionListMap.find(FaceIdx);
1394       Если (Search != IntersectionListMap.end())
1396         Объявляет — auto& FaceList = Search->second;
1397         Если (std::find(FaceList.begin(), FaceList.end(), HitTriId) == FaceList.end())
1399           Вызывает FaceList.push_back(HitTriId)
1402       Иначе
1404         Объявляет — std::vector<FaceIdType> FaceList;
1405         Вызывает FaceList.push_back(HitTriId)
1406         Записывает в IntersectionListMap[FaceIdx] значение FaceList
1414 Цикл — for (auto ListMapIter = IntersectionListMap.begin(); ListMapIter != IntersectionListMap.end(); ++ListMapIter)
1416   Объявляет — int32 FaceIdx = ListMapIter->first;
1417   Объявляет — const FVector3f TriNormal = GetFaceNormal(FaceIdx);
1421   Объявляет — const FVector3f NormDisplacement = TriNormal * (VoxelSize / 7.f);
1422   Объявляет — const uint32 Idx[3] = { Indices[3 * FaceIdx], Indices[3 * FaceIdx + 1], Indices[3 * FaceIdx + 2] };
1424   Обновляет Pos[Idx[0]] операцией += с NormDisplacement
1425   Обновляет Pos[Idx[1]] операцией += с NormDisplacement
1426   Обновляет Pos[Idx[2]] операцией += с NormDisplacement
1431 Возвращает TestCount
```

<a id="sym-178210"></a>

## CorrectCollapsedWalls::__anon581b04200e02

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1330 · function

```
CorrectCollapsedWalls::__anon581b04200e02(int32 FaceIdx, FVector3f(&Verts)[3])
```

Лямбда AST · строки 1330–1336

```
1329 Захват лямбды — [Indices, Pos]
1331 Объявляет — const uint32 Idx[3] = { Indices[3 * FaceIdx], Indices[3 * FaceIdx + 1], Indices[3 * FaceIdx + 2] };
1333 Записывает в Verts[0] значение Pos[Idx[0]]
1334 Записывает в Verts[1] значение Pos[Idx[1]]
1335 Записывает в Verts[2] значение Pos[Idx[2]]
```

<a id="sym-178211"></a>

## CorrectCollapsedWalls::__anon581b04200f02

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1339 · function

```
FVector3f CorrectCollapsedWalls::__anon581b04200f02(int32 FaceIdx)
```

Лямбда AST · строки 1339–1344

```
1338 Захват лямбды — [&GetFace]
1340 Объявляет — FVector3f Verts[3];
1341 Вызывает GetFace(FaceIdx, Verts)
1343 Возвращает ComputeNormal(Verts)
```

<a id="sym-178212"></a>

## CorrectCollapsedWalls

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1442 · function

```
int32 CorrectCollapsedWalls(const ProxyLOD::FkDOPTree & kDOPTree,FMeshDescription & MeshDescription,const float VoxelSize)
```

AST · строки 1442–1569

```
1446 Операция — typedef uint32 EdgeIdType;
1447 Операция — typedef uint32 FaceIdType;
1448 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = MeshDescription.GetVertexPositions();
1450 Объявляет — ProxyLOD::FUnitTransformDataProvider kDOPDataProvider(kDOPTree);
1453 Объявляет — int32 NumTriangle = MeshDescription.Triangles().Num();
1457 Объявляет — std::unordered_map<FaceIdType, std::vector<FaceIdType>> IntersectionListMap;
1463 Объявляет — auto GetFace = [&MeshDescription, &VertexPositions](int32 FaceIdx, FVector3f(&Verts)[3]) { const FVertexID Idx[3] = { MeshDescription.GetVertexInstanceVertex(FVertexInstanceID(3 * FaceIdx)), MeshDescription.GetVertexInstanceVertex(FVertexInstanceID(3 * FaceIdx + 1)), MeshDescription.GetVertexInstanceVertex(FVertexInstanceID(3 * FaceIdx + 2)) }; Verts[0] = VertexPositions[Idx[0]]; Verts[1] = VertexPositions[Idx[1]]; Verts[2] = VertexPositions[Idx[2]]; };
1474 Объявляет — auto GetFaceNormal = [&GetFace](int32 FaceIdx)->FVector3f { FVector3f Verts[3]; GetFace(FaceIdx, Verts); return ComputeNormal(Verts); };
1482 Объявляет — int32 TestCount = 0;
1483 Цикл — for (int32 FaceIdx = 0; FaceIdx < NumTriangle; ++FaceIdx)
1485   Объявляет — FVector3f Verts[3];
1486   Вызывает GetFace(FaceIdx, Verts)
1488   Объявляет — const FVector3f FaceNormal = ComputeNormal(Verts);
1491   Цикл — for (int32 j = 0; j < 3; ++j)
1493     Объявляет — int32 sV = j;
1494     Объявляет — int32 eV = (j + 1) % 3;
1496     Объявляет — FkHitResult kDOPResult;
1498     Объявляет — TkDOPLineCollisionCheck<const ProxyLOD::FUnitTransformDataProvider, uint32> EdgeRay(FVector(Verts[sV]), FVector(Verts[eV]), true, kDOPDataProvider, &kDOPResult);
1500     Объявляет — bool bHit = kDOPTree.LineCheck(EdgeRay);
1502     Если (bHit)
1505       Объявляет — int32 HitTriId = kDOPResult.Item;
1508       Если (HitTriId == FaceIdx)
1510         Переходит к следующей итерации — continue;
1514       Если (kDOPResult.Time > 0.999 || kDOPResult.Time < 0.001)
1516         Переходит к следующей итерации — continue;
1520       Объявляет — const FVector3f HitFaceNormal = GetFaceNormal(HitTriId);
1521       Если (FVector3f::DotProduct(FaceNormal, HitFaceNormal) > -0.94f)
1523         Переходит к следующей итерации — continue;
1526       Операция — TestCount++
1528       Объявляет — auto Search = IntersectionListMap.find(FaceIdx);
1529       Если (Search != IntersectionListMap.end())
1531         Объявляет — auto& FaceList = Search->second;
1532         Если (std::find(FaceList.begin(), FaceList.end(), HitTriId) == FaceList.end())
1534           Вызывает FaceList.push_back(HitTriId)
1537       Иначе
1539         Объявляет — std::vector<FaceIdType> FaceList;
1540         Вызывает FaceList.push_back(HitTriId)
1541         Записывает в IntersectionListMap[FaceIdx] значение FaceList
1549 Цикл — for (auto ListMapIter = IntersectionListMap.begin(); ListMapIter != IntersectionListMap.end(); ++ListMapIter)
1551   Объявляет — int32 FaceIdx = ListMapIter->first;
1552   Объявляет — const FVector3f TriNormal = GetFaceNormal(FaceIdx);
1556   Объявляет — const FVector3f NormDisplacement = TriNormal * (VoxelSize / 7.f);
1558   Объявляет — const FVertexID Idx[3] = { MeshDescription.GetVertexInstanceVertex(FVertexInstanceID(3 * FaceIdx)), MeshDescription.GetVertexInstanceVertex(FVertexInstanceID(3 * FaceIdx + 1)), MeshDescription.GetVertexInstanceVertex(FVertexInstanceID(3 * FaceIdx + 2)) };
1562   Обновляет VertexPositions[Idx[0]] операцией += с NormDisplacement
1563   Обновляет VertexPositions[Idx[1]] операцией += с NormDisplacement
1564   Обновляет VertexPositions[Idx[2]] операцией += с NormDisplacement
1568 Возвращает TestCount
```

<a id="sym-178213"></a>

## CorrectCollapsedWalls::__anon581b04201002

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1464 · function

```
CorrectCollapsedWalls::__anon581b04201002(int32 FaceIdx, FVector3f(&Verts)[3])
```

Лямбда AST · строки 1464–1472

```
1463 Захват лямбды — [&MeshDescription, &VertexPositions]
1465 Объявляет — const FVertexID Idx[3] = { MeshDescription.GetVertexInstanceVertex(FVertexInstanceID(3 * FaceIdx)), MeshDescription.GetVertexInstanceVertex(FVertexInstanceID(3 * FaceIdx + 1)), MeshDescription.GetVertexInstanceVertex(FVertexInstanceID(3 * FaceIdx + 2)) };
1469 Записывает в Verts[0] значение VertexPositions[Idx[0]]
1470 Записывает в Verts[1] значение VertexPositions[Idx[1]]
1471 Записывает в Verts[2] значение VertexPositions[Idx[2]]
```

<a id="sym-178214"></a>

## CorrectCollapsedWalls::__anon581b04201102

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1475 · function

```
FVector3f CorrectCollapsedWalls::__anon581b04201102(int32 FaceIdx)
```

Лямбда AST · строки 1475–1480

```
1474 Захват лямбды — [&GetFace]
1476 Объявляет — FVector3f Verts[3];
1477 Вызывает GetFace(FaceIdx, Verts)
1479 Возвращает ComputeNormal(Verts)
```

<a id="sym-178215"></a>

## ProxyLOD::CorrectCollapsedWalls

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1571 · function

```
int32 ProxyLOD::CorrectCollapsedWalls(FMeshDescription & InOutMeshDescription,const float VoxelSize)
```

AST · строки 1571–1579

```
1575 Объявляет — FkDOPTree kDOPTree;
1576 Вызывает BuildkDOPTree(InOutMeshDescription, kDOPTree)
1578 Возвращает CorrectCollapsedWalls(kDOPTree, InOutMeshDescription, VoxelSize)
```

<a id="sym-178216"></a>

## ProxyLOD::CorrectCollapsedWalls

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1581 · function

```
int32 ProxyLOD::CorrectCollapsedWalls(FVertexDataMesh & InOutMesh,const float VoxelSize)
```

AST · строки 1581–1591

```
1587 Объявляет — FkDOPTree kDOPTree;
1588 Вызывает BuildkDOPTree(InOutMesh, kDOPTree)
1590 Возвращает CorrectCollapsedWalls(kDOPTree, InOutMesh.Indices, InOutMesh.Points, VoxelSize)
```

<a id="sym-178217"></a>

## ProxyLOD::GetBounds

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1593 · function

```
FBoxSphereBounds ProxyLOD::GetBounds(const FVertexDataMesh & InMesh)
```

AST · строки 1593–1597

```
1595 Объявляет — FBoxSphereBounds3f Bounds(InMesh.Points.GetData(), InMesh.Points.Num());
1596 Возвращает FBoxSphereBounds(Bounds)
```

<a id="sym-178218"></a>

## ProxyLOD::GetWorldSpaceArea

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1599 · function

```
double ProxyLOD::GetWorldSpaceArea(const FVertexDataMesh & InMesh)
```

AST · строки 1599–1614

```
1601 Объявляет — const uint32* Indices = InMesh.Indices.GetData();
1602 Объявляет — const FVector3f* Points = InMesh.Points.GetData();
1603 Объявляет — const int32 NumTriangles = InMesh.Indices.Num() / 3;
1605 Объявляет — double Mesh3DArea = 0;
1607 Цикл — for (int32 IdxTri = 0; IdxTri < NumTriangles; ++IdxTri)
1609   Объявляет — const uint32 Offset = 3 * IdxTri;
1610   Обновляет Mesh3DArea операцией += с UE::Geometry::VectorUtil::Area(Points[Indices[Offset + 0]], Points[Indices[Offset + 1]], Points[Indices[Offset + 2]])
1613 Возвращает Mesh3DArea
```

<a id="sym-178219"></a>

## ProxyLOD::TestUniqueVertexes

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1617 · function

```
void ProxyLOD::TestUniqueVertexes(const FMixedPolyMesh & InMesh)
```

AST · строки 1617–1636

```
1619 Объявляет — const uint32 NumVertexes = InMesh.Points.size();
1620 Объявляет — const openvdb::Vec3s* Vertexes = &InMesh.Points[0];
1622 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, NumVertexes), [&NumVertexes, &Vertexes](const ProxyLOD::FUIntRange& Range) { for (uint32 i = Range.begin(), I = Range.end(); i < I; ++i) { const auto& VertexI = Vertexes[i]; for (uint32 j = i + 1; j < NumVertexes; ++j) { const auto& VertexJ = Vertexes[j]; checkSlow(VertexI != VertexJ); } } })
```

<a id="sym-178220"></a>

## ProxyLOD::TestUniqueVertexes::__anon581b04201202

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1624 · function

```
ProxyLOD::TestUniqueVertexes::__anon581b04201202(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 1624–1634

```
1623 Захват лямбды — [&NumVertexes, &Vertexes]
1625 Цикл — for (uint32 i = Range.begin(), I = Range.end(); i < I; ++i)
1627   Объявляет — const auto& VertexI = Vertexes[i];
1628   Цикл — for (uint32 j = i + 1; j < NumVertexes; ++j)
1630     Объявляет — const auto& VertexJ = Vertexes[j];
1631     Вызывает checkSlow(VertexI != VertexJ)
```

<a id="sym-178221"></a>

## ProxyLOD::TestUniqueVertexes

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1640 · function

```
void ProxyLOD::TestUniqueVertexes(const FAOSMesh & InMesh)
```

AST · строки 1640–1660

```
1642 Объявляет — const uint32 NumVertexes = InMesh.GetNumVertexes();
1643 Объявляет — const FPositionNormalVertex* Vertexes = InMesh.Vertexes;
1645 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, NumVertexes), [&NumVertexes, &Vertexes](const ProxyLOD::FUIntRange& Range) { for (uint32 i = Range.begin(), I = Range.end(); i < I; ++i) { const FPositionNormalVertex& VertexI = Vertexes[i]; for (uint32 j = i + 1; j < NumVertexes; ++j) { const FPositionNormalVertex& VertexJ = Vertexes[j]; checkSlow(VertexI.GetPos() != VertexJ.GetPos()); checkSlow(false == VertexI.GetPos().Equals(VertexJ.GetPos(), 1.e-6f)); } } })
```

<a id="sym-178222"></a>

## ProxyLOD::TestUniqueVertexes::__anon581b04201302

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1647 · function

```
ProxyLOD::TestUniqueVertexes::__anon581b04201302(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 1647–1658

```
1646 Захват лямбды — [&NumVertexes, &Vertexes]
1648 Цикл — for (uint32 i = Range.begin(), I = Range.end(); i < I; ++i)
1650   Объявляет — const FPositionNormalVertex& VertexI = Vertexes[i];
1651   Цикл — for (uint32 j = i + 1; j < NumVertexes; ++j)
1653     Объявляет — const FPositionNormalVertex& VertexJ = Vertexes[j];
1654     Вызывает checkSlow(VertexI.GetPos() != VertexJ.GetPos())
1655     Вызывает checkSlow(false == VertexI.GetPos().Equals(VertexJ.GetPos(), 1.e-6f))
```

<a id="sym-178223"></a>

## ProxyLOD::ColorPartitions

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1663 · function

```
void ProxyLOD::ColorPartitions(FMeshDescription & InOutRawMesh,const std::vector<uint32> & partitionResults)
```

AST · строки 1663–1695

```
1667 Объявляет — FColor Range[13] = { FColor(255, 0, 0), FColor(0, 255, 0), FColor(0, 0, 255), FColor(255, 255, 0), FColor(0, 255, 255), FColor(153, 102, 0), FColor(249, 129, 162), FColor(29, 143, 177), FColor(118, 42, 145), FColor(255, 121, 75), FColor(102, 204, 51), FColor(153, 153, 255), FColor(255, 255, 255) };
1671 Объявляет — TArrayView<FVector4f> VertexInstanceColors = FStaticMeshAttributes(InOutRawMesh).GetVertexInstanceColors().GetRawArray();
1674 Объявляет — int32 TriangleIndex = 0;
1675 Объявляет — TMap<uint32, FVertexInstanceID> WedgeIndexToVertexInstanceID;
1676 Вызывает WedgeIndexToVertexInstanceID.Reserve(InOutRawMesh.VertexInstances().Num())
1677 Перебор — for (const FTriangleID TriangleID : InOutRawMesh.Triangles().GetElementIDs())
1679   Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
1681     Вызывает WedgeIndexToVertexInstanceID.Add((TriangleIndex * 3) + Corner, InOutRawMesh.GetTriangleVertexInstance(TriangleID, Corner))
1683   Операция — TriangleIndex++
1686 Цикл — for (int i = 0; i < partitionResults.size(); ++i)
1688   Объявляет — uint32 PId = partitionResults[i];
1689   Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
1691     Объявляет — FVertexInstanceID VertexInstanceID = WedgeIndexToVertexInstanceID[(i * 3) + Corner];
1692     Записывает в VertexInstanceColors[VertexInstanceID] значение FLinearColor(Range[PId % 13])
```

<a id="sym-178224"></a>

## ProxyLOD::ColorPartitions

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1700 · function

```
void ProxyLOD::ColorPartitions(FVertexDataMesh & InOutMesh,const std::vector<uint32> & PartitionResults)
```

AST · строки 1700–1716

```
1704 Объявляет — FColor Range[13] = { FColor(255, 0, 0), FColor(0, 255, 0), FColor(0, 0, 255), FColor(255, 255, 0), FColor(0, 255, 255), FColor(153, 102, 0), FColor(249, 129, 162), FColor(29, 143, 177), FColor(118, 42, 145), FColor(255, 121, 75), FColor(102, 204, 51), FColor(153, 153, 255), FColor(255, 255, 255) };
1708 Объявляет — const uint32 NumFaces = InOutMesh.Indices.Num() / 3;
1709 Вызывает ResizeArray(InOutMesh.FaceColors, NumFaces)
1711 Цикл — for (int i = 0; i < PartitionResults.size(); ++i)
1713   Объявляет — uint32 PId = PartitionResults[i];
1714   Записывает в InOutMesh.FaceColors[i] значение Range[PId % 13]
```

<a id="sym-178225"></a>

## ProxyLOD::AddWedgeColors

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1719 · function

```
void ProxyLOD::AddWedgeColors(FMeshDescription & RawMesh)
```

AST · строки 1719–1738

```
1722 Объявляет — FColor ColorRange[13] = { FColor(255, 0, 0), FColor(0, 255, 0), FColor(0, 0, 255), FColor(255, 255, 0), FColor(0, 255, 255), FColor(153, 102, 0), FColor(249, 129, 162), FColor(29, 143, 177), FColor(118, 42, 145), FColor(255, 121, 75), FColor(102, 204, 51), FColor(153, 153, 255), FColor(255, 255, 255) };
1726 Объявляет — TArrayView<FVector4f> VertexInstanceColors = FStaticMeshAttributes(RawMesh).GetVertexInstanceColors().GetRawArray();
1729 Объявляет — int32 TriangleIndex = 0;
1730 Перебор — for (const FTriangleID TriangleID : RawMesh.Triangles().GetElementIDs())
1732   Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
1734     Записывает в VertexInstanceColors[RawMesh.GetTriangleVertexInstance(TriangleID, Corner)] значение FLinearColor(ColorRange[((TriangleIndex*3) + Corner) % 13])
1736   Операция — TriangleIndex++
```

<a id="sym-178226"></a>

## TMakeCube

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1744 · function

```
void TMakeCube(TAOSMesh<T> & Mesh,float Length)
```

AST · строки 1744–1806

```
1750 Объявляет — FVector3f Pos[8];
1752 Записывает в Pos[0] значение FVector3f(0, 0, 1)
1753 Записывает в Pos[1] значение FVector3f(1, 0, 1)
1754 Записывает в Pos[2] значение FVector3f(1, 0, 0)
1755 Записывает в Pos[3] значение FVector3f(0, 0, 0)
1757 Записывает в Pos[4] значение FVector3f(0, 1, 1)
1758 Записывает в Pos[5] значение FVector3f(1, 1, 1)
1759 Записывает в Pos[6] значение FVector3f(1, 1, 0)
1760 Записывает в Pos[7] значение FVector3f(0, 1, 0)
1763 Объявляет — const uint32 IndexList[36] = { /* front */ 0, 1, 2, 2, 3, 0, /* right */ 2, 1, 5, 5, 6, 2, /* back */ 5, 4, 7, 7, 6, 5, /*left*/ 7, 4, 0, 0, 3, 7, /*top*/ 0, 4, 5, 5, 1, 0, /*bottom*/ 7, 3, 2, 2, 6, 7 };
1786 Цикл — for (int32 i = 0; i < 8; ++i)
1786   Обновляет Pos[i] операцией *= с Length
1791 Объявляет — const uint32 NumVerts = 8;
1792 Объявляет — const uint32 NumTris = 12;
1794 Вызывает Mesh.Resize(NumVerts, NumTris)
1798 Цикл — for (int32 i = 0; i < NumTris * 3; ++i)
1798   Записывает в Mesh.Indexes[i] значение IndexList[i]
1802 Цикл — for (int32 i = 0; i < NumVerts; ++i)
1802   Записывает в Mesh.Vertexes[i].GetPos() значение Pos[i]
1804 Вызывает TAddNormals(Mesh)
```

<a id="sym-178227"></a>

## ProxyLOD::MakeCube

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1808 · function

```
void ProxyLOD::MakeCube(FAOSMesh & InOutMesh,float Length)
```

Передаёт управление TMakeCube с аргументами InOutMesh, Length. Сам вызов записан как отдельная инструкция.

AST · строки 1808–1811

```
1810 Вызывает TMakeCube(InOutMesh, Length)
```

<a id="sym-178228"></a>

## ProxyLOD::MakeCube

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1813 · function

```
void ProxyLOD::MakeCube(TAOSMesh<FPositionOnlyVertex> & InOutMesh,float Length)
```

Передаёт управление TMakeCube с аргументами InOutMesh, Length. Сам вызов записан как отдельная инструкция.

AST · строки 1813–1816

```
1815 Вызывает TMakeCube(InOutMesh, Length)
```

<a id="sym-178229"></a>

## ProxyLOD::AddNormals

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.cpp, строка 1818 · function

```
void ProxyLOD::AddNormals(FAOSMesh & InOutMesh)
```

Передаёт управление TAddNormals с аргументами InOutMesh. Сам вызов записан как отдельная инструкция.

AST · строки 1818–1821

```
1820 Вызывает TAddNormals(InOutMesh)
```

<a id="sym-178230"></a>

## ProxyLOD::ComputeVertexNormals

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 31 · prototype

```
void ProxyLOD::ComputeVertexNormals(FVertexDataMesh & InOutMesh,const ENormalComputationMethod Method=ENormalComputationMethod::AngleWeighted)
```

[Разбор связанной реализации](symbols-0179.md#sym-178166)

Комментарий исходника

```
Calls into the direxXMesh library to compute the per-vertex normal, by default this will weight by area.

NB: this is different than computing on the raw mesh, which can result in per-index tangent space.

@param InOutMesh        Vertex-based mesh which will be updated by this function with with a per-vertex normal
@param Method           Determine if the normal is angle-weighted or area-weighted or equal weighted.
```

<a id="sym-178231"></a>

## ProxyLOD::ComputeTangentSpace

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 43 · prototype

```
void ProxyLOD::ComputeTangentSpace(FMeshDescription & InOutMesh,const bool bRecomputeNormals=false)
```

Комментарий исходника

```
Uses UE code in the Mesh Utilities module to compute the tangent space
The computation is a Mikk-T(angent) space version of tangent space.  

NB: This updates the FMeshDescription::TangentX and FMeshDescription::TangentY and optionally TangentZ.
    This can result in a per-wedge tangent space if the normals are split.

@param InOutMesh          FMeshDescription which will be updated by this function - adding a tangent space
@param bRecomputeNormals  Determine if the normal should be recomputed as well (defualt - no).
```

<a id="sym-178232"></a>

## ProxyLOD::ComputeTangentSpace

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 53 · prototype

```
void ProxyLOD::ComputeTangentSpace(FVertexDataMesh & InOutMesh,const bool bRecomputeNormals=false)
```

[Разбор связанной реализации](symbols-0179.md#sym-178167)

Комментарий исходника

```
Calls into the direxXMesh library to compute the per-vertex tangent and bitangent, optionally recomputes the normal.

NB: this is different than computing on the raw mesh, which can result in per-index tangent space.

@param InOutMesh          Vertex-based which will be updated by this function - adding a tangent space
@param bRecomputeNormals  Determine if the normal should be recomputed as well (defualt - no).
```

<a id="sym-178233"></a>

## ProxyLOD::ComputeFaceAveragedVertexNormals

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 61 · prototype

```
void ProxyLOD::ComputeFaceAveragedVertexNormals(FAOSMesh & InOutMesh)
```

[Разбор связанной реализации](symbols-0179.md#sym-178192)

Комментарий исходника

```
Simple routine for adding face-averaged vertex normals to an Array of Structs vertex-based triangle mesh.

@param InOutMesh  Vertex-based array of structs mesh, face averaged normals will be added.
```

<a id="sym-178234"></a>

## ProxyLOD::AddDefaultTangentSpace

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 70 · prototype

```
void ProxyLOD::AddDefaultTangentSpace(FVertexDataMesh & InOutMesh)
```

[Разбор связанной реализации](symbols-0179.md#sym-178195)

Комментарий исходника

```
Add a default tangent space that is aligned with the coordinate axes :(1, 0, 0), (0, 1, 0), (0, 0, 1) to a vertex data mesh.  

NB: This tangent space really has nothing to do with the actual geometry of the mesh!

@param InOutMesh  Vertex-based mesh to which we add the default tangent space.
```

<a id="sym-178235"></a>

## ProxyLOD::AddNormals

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 78 · prototype

```
void ProxyLOD::AddNormals(FAOSMesh & InOutMesh)
```

[Разбор связанной реализации](symbols-0179.md#sym-178229)

Комментарий исходника

```
Simple routine for adding face-averaged vertex normals to an Array of Structs vertex-based triangle mesh.

@param InOutMesh  Vertex-based array of structs mesh, face averaged normals will be added.
```

<a id="sym-178236"></a>

## ProxyLOD::AddNormals

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 79 · prototype

```
void ProxyLOD::AddNormals(TAOSMesh<FPositionOnlyVertex> & InOutMesh)
```

[Разбор связанной реализации](symbols-0179.md#sym-178208)

<a id="sym-178237"></a>

## ProxyLOD::VerifyAdjacency

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 89 · prototype

```
int ProxyLOD::VerifyAdjacency(const uint32 * EdgeAdjacentFaceArray,const uint32 NumEdgeAdjacentFaces)
```

[Разбор связанной реализации](symbols-0179.md#sym-178191)

Комментарий исходника

```
Testing function using for debugging.  Verifies that if A is adjacent to B, then B is adjacent to A.
Returns the number of failure cases ( should be zero!)

@param  EdgeAdjacentFaceArray  Each element in the array corresponds to the edge of a triangle and holds index of
                               the adjacent exterior face. 
@param  NumEdgeAdjacentFaces   Length of EdgeAdjacentFaceArray
```

<a id="sym-178238"></a>

## ProxyLOD::SplitHardAngles

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 100 · prototype

```
void ProxyLOD::SplitHardAngles(const float HardDegrees,FVertexDataMesh & InOutMesh)
```

[Разбор связанной реализации](symbols-0179.md#sym-178186)

Комментарий исходника

```
Splits vertices along hard edges (as defined by the difference in face normals).

NB: When a vertex is split, all the data is copied to the duplicate vertices - including any tangent space data.
In general you will want to compute vertex normals and tangent space after doing this.

@param HardAngleDegrees    The hard angle threshold, in degrees, used to determine if the vertices on an edge should be split.
@param InOutMesh           The mesh that may be altered by the
```

<a id="sym-178239"></a>

## ProxyLOD::SplitHardAngles

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 115 · prototype

```
void ProxyLOD::SplitHardAngles(const float HardAngleRadians,const TArray<FVector3f> & FaceNormals,const int32 NumVerts,TArray<uint32> & Indices,std::vector<uint32_t> & AdditionalVertices)
```

[Разбор связанной реализации](symbols-0179.md#sym-178184)

Комментарий исходника

```
Alters the connectivity to split vertices along hard edges (as defined by the difference in face normals).

@param HardAngleRadians    The hard angle threshold, in radians, used to determine if the vertices on an edge should be split.
@param FaceNormals         Pointer to array of face normals.  This is assumed to be of length NumIndices / 3.

@param NumVerts            Total number of verts.  Usually this will be one more than the max of the Indices[] array.

@param Indices             The index buffer.  Contents but not length maybe changed on return!

@param AdditionalVertices  On return An array that maps old vertices to new ones
                           (i.e. need to add Vertex[NumVerts + i] as a copy of VertexId = AdditionVertices[i] )
```

<a id="sym-178240"></a>

## ProxyLOD::SplitVertices

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 129 · prototype

```
void ProxyLOD::SplitVertices(FVertexDataMesh & InOutMesh,const std::vector<uint32_t> & dupVerts)
```

[Разбор связанной реализации](symbols-0179.md#sym-178189)

Комментарий исходника

```
Splits vertices in the InOutMesh according to the mapping provided by the dupVerts array
This assumes that the index buffer has already been updated to reflect the new vertices.

@param InOutMesh           The mesh to be altered.
@param dupVerts            A mapping of new vertices to old.

If N = Number of vertices on input, the resulting mesh will have N + dupVerts.size()  verts.
The vertices are duplicated with the following rule.

  Vertex[N + d] = Vertex[dupVert[d]]
```

<a id="sym-178241"></a>

## ProxyLOD::CacheNormals

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 134 · prototype

```
void ProxyLOD::CacheNormals(FVertexDataMesh & InMesh)
```

[Разбор связанной реализации](symbols-0179.md#sym-178190)

Комментарий исходника

```
Copy the data in the member Normal Array to the memeber TransferNormal Array
```

<a id="sym-178242"></a>

## ProxyLOD::CorrectCollapsedWalls

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 146 · prototype

```
int32 ProxyLOD::CorrectCollapsedWalls(FMeshDescription & InOutMeshDescription,const float LengthScale)
```

[Разбор связанной реализации](symbols-0179.md#sym-178215)

Комментарий исходника

```
Very thin walls can develop mesh interpenetration (opposing wall surfaces meet) during simplification.  This
can produce rendering artifacts ( related to distance field shadows and ao).

@param InOutMesh    Mesh that may have collapsed walls. This function attempts 
                    to slightly separate interpenetrating faces with opposing normals.
@param LengthScale  Used to in a heuristic to determine the distance to move interpenetrating verts.

@return  Number of detected inter-penetrations of opposing faced polys.
```

<a id="sym-178243"></a>

## ProxyLOD::CorrectCollapsedWalls

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 148 · prototype

```
int32 ProxyLOD::CorrectCollapsedWalls(FVertexDataMesh & InOutMesh,const float LengthScale)
```

[Разбор связанной реализации](symbols-0179.md#sym-178216)

<a id="sym-178244"></a>

## ProxyLOD::GetBounds

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 151 · prototype

```
FBoxSphereBounds ProxyLOD::GetBounds(const FVertexDataMesh & InMesh)
```

[Разбор связанной реализации](symbols-0179.md#sym-178217)

<a id="sym-178245"></a>

## ProxyLOD::GetWorldSpaceArea

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 152 · prototype

```
double ProxyLOD::GetWorldSpaceArea(const FVertexDataMesh & InMesh)
```

[Разбор связанной реализации](symbols-0179.md#sym-178218)

<a id="sym-178246"></a>

## ProxyLOD::TestUniqueVertexes

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 170 · prototype

```
void ProxyLOD::TestUniqueVertexes(const FMixedPolyMesh & InMesh)
```

[Разбор связанной реализации](symbols-0179.md#sym-178219)

Комментарий исходника

```
Test to insure that no two vertexes share the same position.

NB: Debugging function that does a checkslow.

@param  InMesh  Mesh to test
```

<a id="sym-178247"></a>

## ProxyLOD::TestUniqueVertexes

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 171 · prototype

```
void ProxyLOD::TestUniqueVertexes(const FAOSMesh & InMesh)
```

[Разбор связанной реализации](symbols-0179.md#sym-178221)

<a id="sym-178248"></a>

## ProxyLOD::ColorPartitions

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 182 · prototype

```
void ProxyLOD::ColorPartitions(FMeshDescription & InOutMesh,const std::vector<uint32> & PartitionArray)
```

[Разбор связанной реализации](symbols-0179.md#sym-178223)

Комментарий исходника

```
Add vertex (or wedge) colors according to the partition assigned to each face by the 
PartitionArray.  

NB: The partition array must have an entry for each face.  PartitionArray[FaceID] = PartitionId

@param InOutMesh       Mesh to be colored.
@param PartitionArray  Maps each face to a partition.
```

<a id="sym-178249"></a>

## ProxyLOD::ColorPartitions

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 183 · prototype

```
void ProxyLOD::ColorPartitions(FVertexDataMesh & InMesh,const std::vector<uint32> & PartitionArray)
```

[Разбор связанной реализации](symbols-0179.md#sym-178224)

<a id="sym-178250"></a>

## ProxyLOD::AddWedgeColors

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 191 · prototype

```
void ProxyLOD::AddWedgeColors(FMeshDescription & InOutMesh)
```

[Разбор связанной реализации](symbols-0179.md#sym-178225)

Комментарий исходника

```
Simply color wedge colors according to index number. 

@param InOutMesh  Mesh to be colored.
```

<a id="sym-178251"></a>

## ProxyLOD::ComputeBogusTangentAndBiTangent

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 200 · prototype

```
void ProxyLOD::ComputeBogusTangentAndBiTangent(FVertexDataMesh & InOutMesh)
```

[Разбор связанной реализации](symbols-0179.md#sym-178202)

Комментарий исходника

```
Add a default tangent and bi tangent  aligned with the coordinate axes :(1, 0, 0), (0, 1, 0) to a mesh.

NB: This tangent space really has nothing to do with the actual geometry of the mesh!

@param InOutMesh  Vertex-based mesh to which we add the tangent and bitangent
```

<a id="sym-178252"></a>

## ProxyLOD::ComputeBogusNormalTangentAndBiTangent

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 209 · prototype

```
void ProxyLOD::ComputeBogusNormalTangentAndBiTangent(FVertexDataMesh & InOutMesh)
```

[Разбор связанной реализации](symbols-0179.md#sym-178204)

Комментарий исходника

```
Add a default tangent space that is aligned with the coordinate axes :(1, 0, 0), (0, 1, 0), (0, 0, 1) to a vertex data mesh.

NB: This tangent space really has nothing to do with the actual geometry of the mesh!

@param InOutMesh  Vertex-based mesh to which we add the default tangent space.
```

<a id="sym-178253"></a>

## ProxyLOD::MakeCube

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 217 · prototype

```
void ProxyLOD::MakeCube(FAOSMesh & OutMesh,float Length)
```

[Разбор связанной реализации](symbols-0179.md#sym-178227)

Комментарий исходника

```
Make a cube, with side length "Length" and min/max corners at (0,0,0)  (L, L, L)

@param OutMesh  On return holds the desired cube.
@param Length   The length of a side of the cube.
```

<a id="sym-178254"></a>

## ProxyLOD::MakeCube

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshUtilities.h, строка 218 · prototype

```
void ProxyLOD::MakeCube(TAOSMesh<FPositionOnlyVertex> & OutMesh,float Length)
```

[Разбор связанной реализации](symbols-0179.md#sym-178228)

<a id="sym-178255"></a>

## ProxyLOD::PartitionAndSimplifyMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODParallelSimplifier.cpp, строка 7 · function

```
void ProxyLOD::PartitionAndSimplifyMesh(const FBBox & SrcBBox,const float MinFractionToRetain,const float MaxFeatureCost,const int32 NumPartitions,FAOSMesh & InOutMesh)
```

AST с фрагментами · строки 7–58

```
10 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::PartitionAndSimplifyMesh)
12 Операция — typedef FAOSMesh SimplifierMeshType;
13 Операция — typedef ProxyLOD::FQuadricMeshSimplifier FMeshSimplifier;
15 Вызывает check(NumPartitions > 0)
19 Объявляет — TArray<SimplifierMeshType> PartitionedMeshArray;
20 Вызывает PartitionedMeshArray.Empty(NumPartitions)
21 Вызывает PartitionedMeshArray.AddZeroed(NumPartitions)
25 Вызывает PartitionOnMajorAxis(InOutMesh, SrcBBox, NumPartitions, PartitionedMeshArray)
29 Вызывает InOutMesh.Empty()
33 Объявляет — TArray<int32>* SeamVertexIdArrayCollection = new TArray<int32>[NumPartitions];
36 Вызывает ParallelFor( NumPartitions, [&PartitionedMeshArray, &SeamVertexIdArrayCollection, &MinFractionToRetain, &MaxFeatureCost](int32 Index) { SimplifierMeshType& LocalMesh = PartitionedMeshArray[Index]; TArray<int32>* SeamVertexIdArray = &SeamVertexIdArrayCollection[Index]; const int32 MinTriNumToRetain = FMath::CeilToInt((LocalMesh.GetNumIndexes() / 3) * MinFractionToRetain); ProxyLOD::FSimplifierTerminatorBase Terminator(MinTriNumToRetain, MaxFeatureCost); SimplifyMesh(Terminator, LocalMesh, SeamVertexIdArray); }, EParallelForFlags::Unbalanced )
51 Вызывает MergeMeshArray(PartitionedMeshArray, SeamVertexIdArrayCollection, InOutMesh)
54 Если (SeamVertexIdArrayCollection)
56   Операция — delete[] SeamVertexIdArrayCollection
```

<a id="sym-178256"></a>

## ProxyLOD::PartitionAndSimplifyMesh::__anona14ee0d80102

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODParallelSimplifier.cpp, строка 39 · function

```
ProxyLOD::PartitionAndSimplifyMesh::__anona14ee0d80102(int32 Index)
```

Лямбда AST · строки 39–46

```
38 Захват лямбды — [&PartitionedMeshArray, &SeamVertexIdArrayCollection, &MinFractionToRetain, &MaxFeatureCost]
40 Объявляет — SimplifierMeshType& LocalMesh = PartitionedMeshArray[Index];
41 Объявляет — TArray<int32>* SeamVertexIdArray = &SeamVertexIdArrayCollection[Index];
42 Объявляет — const int32 MinTriNumToRetain = FMath::CeilToInt((LocalMesh.GetNumIndexes() / 3) * MinFractionToRetain);
44 Объявляет — ProxyLOD::FSimplifierTerminatorBase Terminator(MinTriNumToRetain, MaxFeatureCost);
45 Вызывает SimplifyMesh(Terminator, LocalMesh, SeamVertexIdArray)
```

<a id="sym-178257"></a>

## ProxyLOD::ParallelSimplifyMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODParallelSimplifier.cpp, строка 60 · function

```
void ProxyLOD::ParallelSimplifyMesh(const FClosestPolyField & SrcReference,const float MinFractionToRetain,const float MaxFeatureCost,FAOSMesh & InOutMesh)
```

AST с фрагментами · строки 60–108

```
62 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::ParallelSimplifyMesh)
65 Если (MinFractionToRetain >= 1.0f || InOutMesh.GetNumIndexes() <= 3)
67   Завершает вызов без значения
70 Объявляет — const FMeshDescriptionArrayAdapter& SrcMeshAdapter = SrcReference.MeshAdapter();
71 Объявляет — const FBBox SrcBBox = SrcMeshAdapter.GetBBox();
72 Объявляет — const size_t AOSTriNum = InOutMesh.GetNumIndexes() / 3;
73 Объявляет — const int32 AOSTriNumToRetain = FMath::CeilToInt(SrcMeshAdapter.polygonCount() * MinFractionToRetain);
74 Объявляет — const float AOSMinFractionToRetain = float(AOSTriNumToRetain) / AOSTriNum;
77 Если (AOSMinFractionToRetain >= 1.0f)
79   Завершает вызов без значения
85 Объявляет — TArray<int32> NumPartitionsSequence = { 31, 7 };
88 Вызывает NumPartitionsSequence.RemoveAll([AOSTriNum](int32 Partitions) { return AOSTriNum < Partitions*10000; })
93 Объявляет — const float FractionToRetainPerStep = FMath::Exp(FMath::Loge(AOSMinFractionToRetain) / (NumPartitionsSequence.Num()+1));
95 Перебор — for (int32 NumPartitions : NumPartitionsSequence)
102   Объявляет — const FMajorAxisPartitionFunctor PartitionFunctor(SrcBBox, NumPartitions);
103   Вызывает PartitionAndSimplifyMesh(SrcBBox, FractionToRetainPerStep, MaxFeatureCost, NumPartitions, InOutMesh)
106 Объявляет — const ProxyLOD::FSimplifierTerminatorBase Terminator(AOSTriNumToRetain, MaxFeatureCost);
107 Вызывает SimplifyMesh(Terminator, InOutMesh)
```

<a id="sym-178258"></a>

## ProxyLOD::ParallelSimplifyMesh::__anona14ee0d80202

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODParallelSimplifier.cpp, строка 88 · function

```
ProxyLOD::ParallelSimplifyMesh::__anona14ee0d80202(int32 Partitions)
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — [AOSTriNum]
88 Возвращает AOSTriNum < Partitions*10000
```

<a id="sym-178259"></a>

## ProxyLOD::SimplifyMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODParallelSimplifier.h, строка 35 · prototype

```
float ProxyLOD::SimplifyMesh(const TerminationCriterionType & Terminator,FAOSMesh & InOutMesh,TArray<int32> * OutSeamVertexArray=NULL)
```

[Разбор связанной реализации](symbols-0179.md#sym-178263)

Комментарий исходника

```
Replaces the input mesh with a simplified mesh.  
Uses edge-collapse quadric-error based mesh simplification.
The stopping criterion for mesh simplification is controlled by the Terminator

 struct TerminatorInterface
{
   // Returns true if the simplification should terminate.
   // numTris - current number in the mesh
   // error   - quadric error of the next edge to collapse.  
   bool operator()(const int32 numTris, float error);
}

@param  Terminator            Provides a stopping criterion for the simplification.
@param  InOutMesh             The mesh to simplify and on return the simplified mesh.
@param  OutSeamVertexArray    Optional pointer to array that will capture Ids of the 
                              vertices in the simplified mesh that are on mesh boundaries.
@return  the max square error of an edge collapsed.
```

<a id="sym-178260"></a>

## ProxyLOD::PartitionAndSimplifyMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODParallelSimplifier.h, строка 56 · prototype

```
void ProxyLOD::PartitionAndSimplifyMesh(const FBBox & SrcBBox,const float MinFractionToRetain,const float MaxFeatureCost,const int32 NumPartitions,FAOSMesh & InOutMesh)
```

[Разбор связанной реализации](symbols-0179.md#sym-178255)

Комментарий исходника

```
Replaces the input mesh with a simplified mesh.
Uses edge-collapse quadric-error based mesh simplification.
The stopping criterion for mesh simplification derived from the MinFractionToRetain
and MaxFeatureCost.

 ( 1 ) Partitions the mesh into NumPartitions, locks the vertices (and edges) on the partition boundaries
       and simplifies.
 ( 2 ) Merges the simplified meshes back to a single mesh.

@param  SrcBBox               Spatial region that will be partitioned into NumPartitions along the major axis.
@param  MinFractionToRetain   Fraction of original geometry to retain. Used in stopping criterion.
@param  MaxFeatureCost        Limit to the error allowed when simplifying.  Used in stopping criterion.
@param  InOutMesh             The mesh to simplify and on return the simplified mesh.
```

<a id="sym-178261"></a>

## ProxyLOD::ParallelSimplifyMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODParallelSimplifier.h, строка 80 · prototype

```
void ProxyLOD::ParallelSimplifyMesh(const FClosestPolyField & SrcPolyField,const float MinFractionToRatain,const float MaxFeatureCost,FAOSMesh & InOutMesh)
```

[Разбор связанной реализации](symbols-0179.md#sym-178257)

Комментарий исходника

```
Replaces the input mesh with a simplified mesh.
Uses edge-collapse quadric-error based mesh simplification.
The stopping criterion for mesh simplification derived from the MinFractionToRetain
and MaxFeatureCost.

This uses a fixed parallelism strategy with four waves of simplification.
each retaining a smaller percentage of polys.  The majority of the work is done
by first (higher) partition wave with subsequent waves cleaning up the seams 
that resulted from previous waves. 

@param  SrcPolyField          Container that holds the original (pre-voxelization / iso-surface extraction)
                              used to help determine the target number of triangles for the simplifier.
@param  MinFractionToRetain   Fraction of original geometry to retain. Used in stopping criterion.
@param  MaxFeatureCost        Limit to the error allowed when simplifying.  Used in stopping criterion.
@param  InOutMesh             The mesh to simplify and on return the simplified mesh.
```

<a id="sym-178262"></a>

## __anon5901f3fd0111::CannonicalFeatureCost

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODParallelSimplifier.h, строка 112 · function

```
float __anon5901f3fd0111::CannonicalFeatureCost(float LenghtScale)
```

AST · строки 112–120

```
114 Объявляет — TAOSMesh<VertexType> Cube;
115 Вызывает MakeCube(Cube, LenghtScale)
116 Объявляет — int32 SrcNumTris = Cube.GetNumIndexes() / 3;
117 Объявляет — float MaxFeatureCost = SimplifyMesh(SrcNumTris - 2, SrcNumTris, FLT_MAX, Cube);
119 Возвращает MaxFeatureCost
```

<a id="sym-178263"></a>

## ProxyLOD::SimplifyMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODParallelSimplifier.h, строка 124 · function

```
float ProxyLOD::SimplifyMesh(const TerminationCriterionType & Terminator,FAOSMesh & InOutMesh,TArray<int32> * SeamVertexArray)
```

AST с фрагментами · строки 124–176

```
126 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::SimplifyMesh)
128 Операция — typedef FAOSMesh SimplifierMeshType;
129 Операция — typedef ProxyLOD::FQuadricMeshSimplifier FMeshSimplifier;
133 Объявляет — const bool bLockAndCaptureSeams = (SeamVertexArray != NULL);
136 Объявляет — const float NormalWeights[] = { 1.f, 1.f, 1.f };
138 Объявляет — float CoAlignmentLimit = TCoAlignment<MeshVertType>::Value;
140 Если (SeamVertexArray)
140   Вызывает SeamVertexArray->Empty()
144 Если (InOutMesh.IsEmpty())
144   Возвращает 0.f
147 Объявляет — FMeshSimplifier Simplifier(InOutMesh.Vertexes, InOutMesh.GetNumVertexes(), InOutMesh.Indexes, InOutMesh.GetNumIndexes(), CoAlignmentLimit);
150 Вызывает InOutMesh.Empty()
152 Если (bLockAndCaptureSeams)
154   Вызывает Simplifier.SetBoundaryLocked()
157 Вызывает Simplifier.SetAttributeWeights(NormalWeights)
159 Вызывает Simplifier.InitCosts()
162 Объявляет — const float MaxSqrError = Simplifier.SimplifyMesh(Terminator);
165 Вызывает InOutMesh.Resize(Simplifier.GetNumVerts(), Simplifier.GetNumTris())
168 Объявляет — int NumVertices;
169 Объявляет — int NumIndices;
170 Вызывает Simplifier.OutputMesh(InOutMesh.Vertexes, InOutMesh.Indexes, SeamVertexArray, &NumVertices, &NumIndices)
173 Вызывает InOutMesh.SetVertexAndIndexCount(NumVertices, NumIndices)
175 Возвращает MaxSqrError
```

<a id="sym-178264"></a>

## FProxyLODParameterizationImpl::FProxyLODParameterizationImpl

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODParameterization.cpp, строка 16 · function

```
FProxyLODParameterizationImpl::FProxyLODParameterizationImpl()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-178265"></a>

## FProxyLODParameterizationImpl::~FProxyLODParameterizationImpl

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODParameterization.cpp, строка 18 · function

```
FProxyLODParameterizationImpl::~FProxyLODParameterizationImpl()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-178266"></a>

## FProxyLODParameterizationImpl::ParameterizeMeshDescription

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODParameterization.cpp, строка 21 · function

```
bool FProxyLODParameterizationImpl::ParameterizeMeshDescription(FMeshDescription & MeshDescription,int32 Width,int32 Height,float GutterSpace,float Stretch,int32 ChartNum,bool bUseNormals,bool bRecomputeTangentSpace,bool bPrintDebugMessages) const
```

AST · строки 21–77

```
23 Объявляет — const float MaxStretch = Stretch;
24 Объявляет — const size_t MaxChartNumber = ChartNum;
25 Объявляет — const bool bUseNormalsInUV = bUseNormals;
28 Объявляет — auto NoOpCallBack = [](float percent)->HRESULT {return S_OK; };
30 Объявляет — bool bComputeNormals = bRecomputeTangentSpace;
31 Объявляет — bool bSplitHardAngles = false;
32 Объявляет — bool bComputeTangentSpace = bRecomputeTangentSpace;
34 Объявляет — float HardAngleDegrees = 80.f;
35 Объявляет — FVertexDataMesh VertexDataMesh;
36 Вызывает ProxyLOD::ConvertMesh(MeshDescription, VertexDataMesh)
38 Если (bSplitHardAngles)
40   Вызывает ProxyLOD::SplitHardAngles(HardAngleDegrees, VertexDataMesh)
43 Если (bComputeNormals)
45   Вызывает ProxyLOD::ComputeVertexNormals(VertexDataMesh, ProxyLOD::ENormalComputationMethod::AngleWeighted)
49 Объявляет — FIntPoint UVSize(Height, Width);
50 Объявляет — ProxyLOD::FTextureAtlasDesc TextureAtlasDesc(UVSize, GutterSpace);
52 Объявляет — float MaxStretchUsed = 0.f;
53 Объявляет — size_t NumChartsMade = 0;
54 Объявляет — bool bUVGenerationSucess = ProxyLOD::GenerateUVs(VertexDataMesh, TextureAtlasDesc, false, MaxStretch, MaxChartNumber, bUseNormalsInUV, NoOpCallBack, &MaxStretchUsed, &NumChartsMade);
56 Если (bUVGenerationSucess)
58   Если (bPrintDebugMessages)
60     Вызывает UE_LOGF(LogTemp, Warning, "UV Generation: generated %zu charts, using max stretch  %f ", NumChartsMade, MaxStretchUsed)
63   Если (bComputeTangentSpace)
65     Вызывает ProxyLOD::ComputeTangentSpace(VertexDataMesh, false)
68   Вызывает MeshDescription.Empty()
69   Вызывает FStaticMeshAttributes(MeshDescription).Register()
72   Вызывает ProxyLOD::ConvertMesh(VertexDataMesh, MeshDescription)
76 Возвращает bUVGenerationSucess
```

<a id="sym-178267"></a>

## FProxyLODParameterizationImpl::ParameterizeMeshDescription::__anon016d74f60102

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODParameterization.cpp, строка 28 · function

```
HRESULT FProxyLODParameterizationImpl::ParameterizeMeshDescription::__anon016d74f60102(float percent)
```

Лямбда AST · строки 28–28

```
28 Захват лямбды — []
28 Возвращает S_OK
```

<a id="sym-178268"></a>

## FProxyLODParameterizationImpl::GenerateUVs

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODParameterization.cpp, строка 80 · function

```
bool FProxyLODParameterizationImpl::GenerateUVs(int32 Width,int32 Height,float GutterSpace,const TArray<FVector3f> & VertexBuffer,const TArray<int32> & IndexBuffer,const TArray<int32> & AdjacencyBuffer,TFunction<bool (float)> & Callback,TArray<FVector2D> & UVVertexBuffer,TArray<int32> & UVIndexBuffer,TArray<int32> & VertexRemapArray,float & MaxStretch,int32 & NumCharts) const
```

AST · строки 80–95

```
93 Объявляет — ProxyLOD::FTextureAtlasDesc TextureAtlasDesc(FIntPoint(Height, Width), GutterSpace);
94 Возвращает ProxyLOD::GenerateUVs(TextureAtlasDesc, VertexBuffer, IndexBuffer, AdjacencyBuffer, Callback, UVVertexBuffer, UVIndexBuffer, VertexRemapArray, MaxStretch, NumCharts)
```

<a id="sym-178269"></a>

## IProxyLODParameterization::CreateTool

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODParameterization.cpp, строка 100 · function

```
TUniquePtr<IProxyLODParameterization> IProxyLODParameterization::CreateTool()
```

AST · строки 100–111

```
102 Объявляет — TUniquePtr<IProxyLODParameterization> Tool = MakeUnique<FProxyLODParameterizationImpl>();
104 Если (Tool == nullptr)
106   Возвращает nullptr
109 Возвращает Tool
```

<a id="sym-178270"></a>

## FVoxelizeMeshMerging::FVoxelizeMeshMerging

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 139 · prototype

```
FVoxelizeMeshMerging::FVoxelizeMeshMerging()
```

[Разбор связанной реализации](symbols-0179.md#sym-178308)

<a id="sym-178271"></a>

## FVoxelizeMeshMerging::~FVoxelizeMeshMerging

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 141 · prototype

```
FVoxelizeMeshMerging::~FVoxelizeMeshMerging()
```

[Разбор связанной реализации](symbols-0179.md#sym-178309)

<a id="sym-178272"></a>

## FVoxelizeMeshMerging::ProxyLOD

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 146 · prototype

```
void FVoxelizeMeshMerging::ProxyLOD(const FMeshMergeDataArray & InData,const FMeshProxySettings & InProxySettings,const FFlattenMaterialArray & InputMaterials,const FGuid InJobGUID)
```

[Разбор связанной реализации](symbols-0179.md#sym-178318)

<a id="sym-178273"></a>

## FVoxelizeMeshMerging::ProxyLOD

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 151 · prototype

```
void FVoxelizeMeshMerging::ProxyLOD(const FInstancedMeshMergeDataArray & InData,const FMeshProxySettings & InProxySettings,const FFlattenMaterialArray & InputMaterials,const FGuid InJobGUID)
```

[Разбор связанной реализации](symbols-0179.md#sym-178319)

<a id="sym-178274"></a>

## FVoxelizeMeshMerging::AggregateLOD

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 156 · function

```
void FVoxelizeMeshMerging::AggregateLOD()
```

Границы Ctags · строки 156–157

```
157 Пустое тело функции.
```

<a id="sym-178275"></a>

## FVoxelizeMeshMerging::bSupportsParallelMaterialBake

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 159 · prototype

```
bool FVoxelizeMeshMerging::bSupportsParallelMaterialBake()
```

[Разбор связанной реализации](symbols-0179.md#sym-178310)

<a id="sym-178276"></a>

## FVoxelizeMeshMerging::GetName

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 162 · function

```
FString FVoxelizeMeshMerging::GetName()
```

Возвращает результат FString с аргументами "ProxyLODMeshMerging". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает FString("ProxyLODMeshMerging")
```

<a id="sym-178277"></a>

## FVoxelizeMeshMerging::CaptureCVars

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 168 · prototype

```
void FVoxelizeMeshMerging::CaptureCVars()
```

[Разбор связанной реализации](symbols-0179.md#sym-178311)

Комментарий исходника

```
Update internal options from current CVar values.
```

<a id="sym-178278"></a>

## FVoxelizeMeshMerging::ProxyLOD

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 172 · prototype

```
void FVoxelizeMeshMerging::ProxyLOD(FMeshDescriptionArrayAdapter & InSrcGeometryAdapter,FMeshDescriptionArrayAdapter & InClippingGeometryAdapter,const FMeshProxySettings & InProxySettings,const FFlattenMaterialArray & InputMaterials,const FGuid InJobGUID)
```

[Разбор связанной реализации](symbols-0179.md#sym-178320)

<a id="sym-178279"></a>

## FVoxelizeMeshMerging::RestoreDefaultParameters

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 175 · prototype

```
void FVoxelizeMeshMerging::RestoreDefaultParameters()
```

[Разбор связанной реализации](symbols-0179.md#sym-178312)

Комментарий исходника

```
Restore default parameters
```

<a id="sym-178280"></a>

## FVoxelizeMeshMerging::ComputeResolution

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 180 · prototype

```
OpenVDBTransform::Ptr FVoxelizeMeshMerging::ComputeResolution(const FMeshProxySettings & InProxySettings,float ObjectSize)
```

[Разбор связанной реализации](symbols-0179.md#sym-178313)

Комментарий исходника

```
Compute the voxel resolution and create XForm from world to voxel space
@param InProxySetting  Control setting from UI
@param ObjectSize      Major Axis length of the geometry
```

<a id="sym-178281"></a>

## FProxyLODMeshReduction::StartupModule

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 235 · prototype

```
void FProxyLODMeshReduction::StartupModule()
```

[Разбор связанной реализации](symbols-0179.md#sym-178302)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-178282"></a>

## FProxyLODMeshReduction::ShutdownModule

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 236 · prototype

```
void FProxyLODMeshReduction::ShutdownModule()
```

[Разбор связанной реализации](symbols-0179.md#sym-178303)

<a id="sym-178283"></a>

## FProxyLODMeshReduction::GetSkeletalMeshReductionInterface

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 241 · prototype

```
class:IMeshReduction * FProxyLODMeshReduction::GetSkeletalMeshReductionInterface()
```

[Разбор связанной реализации](symbols-0179.md#sym-178305)

Комментарий исходника

```
not supported !
```

<a id="sym-178284"></a>

## FProxyLODMeshReduction::GetStaticMeshReductionInterface

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 244 · prototype

```
class:IMeshReduction * FProxyLODMeshReduction::GetStaticMeshReductionInterface()
```

[Разбор связанной реализации](symbols-0179.md#sym-178304)

Комментарий исходника

```
not supported !
```

<a id="sym-178285"></a>

## FProxyLODMeshReduction::GetMeshMergingInterface

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 250 · prototype

```
class:IMeshMerging * FProxyLODMeshReduction::GetMeshMergingInterface()
```

[Разбор связанной реализации](symbols-0179.md#sym-178307)

Комментарий исходника

```
Voxel-based merging & remeshing.  
@return pointer to a member data instance of specialized IMeshMerging subclass
```

<a id="sym-178286"></a>

## FProxyLODMeshReduction::GetDistributedMeshMergingInterface

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 257 · prototype

```
class:IMeshMerging * FProxyLODMeshReduction::GetDistributedMeshMergingInterface()
```

[Разбор связанной реализации](symbols-0179.md#sym-178306)

Комментарий исходника

```
Retrieve the distributed mesh merging interface.
NB: currently not supported
@todo: add support.
```

<a id="sym-178287"></a>

## FProxyLODMeshReduction::GetName

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 260 · function

```
FString FProxyLODMeshReduction::GetName()
```

Возвращает результат FString с аргументами "ProxyLODMeshReduction". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает FString("ProxyLODMeshReduction")
```

<a id="sym-178288"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 270 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogProxyLODMeshReduction,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-178289"></a>

## FTBBThread::SetThreadPriority

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 277 · function

```
void FTBBThread::SetThreadPriority(EThreadPriority)
```

AST · строки 277–277

```
277 Пустое тело функции.
```

<a id="sym-178290"></a>

## FTBBThread::Suspend

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 278 · function

```
void FTBBThread::Suspend(bool)
```

AST · строки 278–278

```
278 Пустое тело функции.
```

<a id="sym-178291"></a>

## FTBBThread::Kill

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 279 · function

```
bool FTBBThread::Kill(bool)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 279–279

```
279 Возвращает false
```

<a id="sym-178292"></a>

## FTBBThread::WaitForCompletion

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 280 · function

```
void FTBBThread::WaitForCompletion()
```

AST · строки 280–280

```
280 Пустое тело функции.
```

<a id="sym-178293"></a>

## FTBBThread::CreateInternal

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 281 · function

```
bool FTBBThread::CreateInternal(FRunnable *,const TCHAR *,uint32,EThreadPriority,uint64,EThreadCreateFlags)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 281–281

```
281 Возвращает true
```

<a id="sym-178294"></a>

## FTBBThread::FTBBThread

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 283 · function

```
FTBBThread::FTBBThread()
```

AST · строки 283–292

```
285 Объявляет — static TAtomic<uint32> ThreadIndex(0);
286 Записывает в ThreadName значение FString::Printf(TEXT("TBB %d"), ThreadIndex++)
287 Записывает в ThreadID значение FPlatformTLS::GetCurrentThreadId()
288 Вызывает SetTls()
289 Вызывает UE::Trace::ThreadRegister(TEXT("TBB"), ThreadID, TPri_Normal)
291 Вызывает FPlatformProcess::SetThreadName(*ThreadName)
```

<a id="sym-178295"></a>

## FTBBThread::~FTBBThread

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 294 · function

```
FTBBThread::~FTBBThread()
```

Передаёт управление FreeTls без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 294–298

```
297 Вызывает FreeTls()
```

<a id="sym-178296"></a>

## FTBBThread::GetRunnableThread

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 300 · function

```
FRunnableThread * FTBBThread::GetRunnableThread()
```

Возвращает результат FRunnableThread::GetRunnableThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает FRunnableThread::GetRunnableThread()
```

<a id="sym-178297"></a>

## FTBBTaskObserver::FTBBTaskObserver

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 309 · function

```
FTBBTaskObserver::FTBBTaskObserver()
```

AST · строки 309–311

```
310 Пустое тело функции.
```

<a id="sym-178298"></a>

## FTBBTaskObserver::Initialize

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 313 · function

```
void FTBBTaskObserver::Initialize()
```

Передаёт управление observe с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 313–316

```
315 Вызывает observe(true)
```

<a id="sym-178299"></a>

## FTBBTaskObserver::Shutdown

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 318 · function

```
void FTBBTaskObserver::Shutdown()
```

Передаёт управление observe с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 318–321

```
320 Вызывает observe(false)
```

<a id="sym-178300"></a>

## FTBBTaskObserver::on_scheduler_entry

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 324 · function

```
void FTBBTaskObserver::on_scheduler_entry(bool is_worker)
```

AST · строки 324–333

```
326 Если (is_worker)
328   Если (FTBBThread::GetRunnableThread() == nullptr)
330     Операция — new FTBBThread()
```

<a id="sym-178301"></a>

## FTBBTaskObserver::on_scheduler_exit

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 335 · function

```
void FTBBTaskObserver::on_scheduler_exit(bool is_worker)
```

AST · строки 335–344

```
337 Если (is_worker)
339   Если (FTBBThread::GetRunnableThread())
341     Операция — delete FTBBThread::GetRunnableThread()
```

<a id="sym-178302"></a>

## FProxyLODMeshReduction::StartupModule

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 349 · function

```
void FProxyLODMeshReduction::StartupModule()
```

AST · строки 349–357

```
351 Вызывает TBBTaskObserver.Initialize()
354 Вызывает openvdb::initialize()
356 Вызывает IModularFeatures::Get().RegisterModularFeature(IMeshReductionModule::GetModularFeatureName(), this)
```

<a id="sym-178303"></a>

## FProxyLODMeshReduction::ShutdownModule

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 360 · function

```
void FProxyLODMeshReduction::ShutdownModule()
```

AST · строки 360–368

```
363 Вызывает openvdb::uninitialize()
365 Вызывает IModularFeatures::Get().UnregisterModularFeature(IMeshReductionModule::GetModularFeatureName(), this)
367 Вызывает TBBTaskObserver.Shutdown()
```

<a id="sym-178304"></a>

## FProxyLODMeshReduction::GetStaticMeshReductionInterface

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 371 · function

```
IMeshReduction * FProxyLODMeshReduction::GetStaticMeshReductionInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 371–374

```
373 Возвращает nullptr
```

<a id="sym-178305"></a>

## FProxyLODMeshReduction::GetSkeletalMeshReductionInterface

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 376 · function

```
IMeshReduction * FProxyLODMeshReduction::GetSkeletalMeshReductionInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 376–379

```
378 Возвращает nullptr
```

<a id="sym-178306"></a>

## FProxyLODMeshReduction::GetDistributedMeshMergingInterface

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 381 · function

```
IMeshMerging * FProxyLODMeshReduction::GetDistributedMeshMergingInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 381–384

```
383 Возвращает nullptr
```

<a id="sym-178307"></a>

## FProxyLODMeshReduction::GetMeshMergingInterface

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 386 · function

```
IMeshMerging * FProxyLODMeshReduction::GetMeshMergingInterface()
```

Применяет унарный оператор & к MeshMergingTool и возвращает результат.

AST · строки 386–390

```
389 Возвращает &MeshMergingTool
```

<a id="sym-178308"></a>

## FVoxelizeMeshMerging::FVoxelizeMeshMerging

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 393 · function

```
FVoxelizeMeshMerging::FVoxelizeMeshMerging()
```

AST · строки 393–394

```
394 Пустое тело функции.
```

<a id="sym-178309"></a>

## FVoxelizeMeshMerging::~FVoxelizeMeshMerging

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 396 · function

```
FVoxelizeMeshMerging::~FVoxelizeMeshMerging()
```

AST · строки 396–397

```
397 Пустое тело функции.
```

<a id="sym-178310"></a>

## FVoxelizeMeshMerging::bSupportsParallelMaterialBake

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 400 · function

```
bool FVoxelizeMeshMerging::bSupportsParallelMaterialBake()
```

AST · строки 400–408

```
402 Ветка препроцессора — #if PROXYLOD_USE_TEST_CVARS
403   Объявляет — bool bDoParallel = (CVarProxyLODMaterialInParallel.GetValueOnAnyThread() == 1);
404   Ветка препроцессора — #else
405     Объявляет — bool bDoParallel = true;
407 Возвращает bDoParallel
```

<a id="sym-178311"></a>

## FVoxelizeMeshMerging::CaptureCVars

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 410 · function

```
void FVoxelizeMeshMerging::CaptureCVars()
```

AST · строки 410–435

```
413 Ветка препроцессора — #if PROXYLOD_USE_TEST_CVARS
416   Объявляет — int32 RayOrder = CVarProxyLODTransfer.GetValueOnGameThread();
417   Объявляет — int32 DilationSteps = CVarProxyLODMaxDilationSteps.GetValueOnGameThread();
418   Объявляет — bool bAddChartColorVerts = (CVarProxyLODChartColorVerts.GetValueOnGameThread() == 1);
419   Объявляет — bool bUseTrueTangentSpace = (CVarProxyLODUseTangentSpace.GetValueOnGameThread() == 1);
420   Объявляет — bool bVoxelizeAndRemeshOnly = (CVarProxyLODRemeshOnly.GetValueOnGameThread() == 1);
421   Объявляет — bool bSingleThreadedSimplify = (CVarProxyLODSingleThreadSimplify.GetValueOnAnyThread() == 1);
422   Объявляет — bool bWallCorreciton = (CVarProxyLODCorrectCollapsedWalls.GetValueOnGameThread() == 1);
425   Записывает в this->RayHitOrder значение RayOrder
426   Записывает в this->bChartColorVerts значение bAddChartColorVerts
427   Записывает в this->bUseTangentSpace значение bUseTrueTangentSpace
428   Записывает в this->bRemeshOnly значение bVoxelizeAndRemeshOnly
429   Записывает в this->bMultiThreadSimplify значение !bSingleThreadedSimplify
430   Записывает в this->bCorrectCollapsedWalls значение bWallCorreciton
432   Ветка препроцессора — #else
433     Вызывает RestoreDefaultParameters()
```

<a id="sym-178312"></a>

## FVoxelizeMeshMerging::RestoreDefaultParameters

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 437 · function

```
void FVoxelizeMeshMerging::RestoreDefaultParameters()
```

AST · строки 437–445

```
439 Записывает в IsoSurfaceValue значение 0.5
440 Записывает в RayHitOrder значение 1
441 Записывает в MaxDilationSteps значение 7
442 Записывает в bChartColorVerts значение false
443 Записывает в bUseTangentSpace значение true
444 Записывает в bRemeshOnly значение false
```

<a id="sym-178313"></a>

## FVoxelizeMeshMerging::ComputeResolution

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 448 · function

```
FVoxelizeMeshMerging::OpenVDBTransform::Ptr FVoxelizeMeshMerging::ComputeResolution(const FMeshProxySettings & InProxySettings,float ObjectSize)
```

AST · строки 448–473

```
452 Объявляет — double VoxelSize = 3.;
453 Объявляет — int32 PixelCount = FMath::Max(InProxySettings.ScreenSize, (int32)50);
454 Записывает в PixelCount значение FMath::Min(PixelCount, (int32)900)
456 Если (ObjectSize > 0.f )
459   Объявляет — const double LengthPerPixel = double(ObjectSize) / double(PixelCount);
460   Записывает в VoxelSize значение ( LengthPerPixel * 1.95 / 3.)
465 Если (InProxySettings.bOverrideVoxelSize)
467   Записывает в VoxelSize значение InProxySettings.VoxelSize
470 Вызывает UE_LOGF(LogProxyLODMeshReduction, Log, "Spatial Sampling Distance Scale used %f, and the major axis for the object bbox was %f", VoxelSize, ObjectSize)
472 Возвращает OpenVDBTransform::createLinearTransform(VoxelSize)
```

<a id="sym-178314"></a>

## SimplifyMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 491 · function

```
void SimplifyMesh(const FClosestPolyField & SrcGeometryPolyField,const int32 PixelCoverage,const float PercentToRetain,FSimplifierMeshType & InOutMesh,bool bSingleThreaded)
```

AST с фрагментами · строки 491–530

```
497 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(SimplifyMesh) //SCOPE_LOG_TIME(TEXT("UE_ProxyLOD_Simplifier"), nullptr); // Compute some of the metrics that relate the desired resolution to simplifier parameters. const
502 Объявляет — FMeshDescriptionArrayAdapter& SrcGeometryAdapter = SrcGeometryPolyField.MeshAdapter();
503 Объявляет — const ProxyLOD::FBBox& SrcBBox = SrcGeometryAdapter.GetBBox();
504 Объявляет — const float MaxSide = SrcBBox.extents().length();
506 Объявляет — const float DistPerPixel = MaxSide / (float)PixelCoverage;
511 Объявляет — const float LengthScale = 170.f;
512 Объявляет — float MaxFeatureCost = DistPerPixel * DistPerPixel * DistPerPixel * LengthScale;
514 Если (!bSingleThreaded)
516   Вызывает ProxyLOD::ParallelSimplifyMesh(SrcGeometryPolyField, PercentToRetain, MaxFeatureCost, InOutMesh)
518 Иначе
524   Объявляет — const int32 MaxTriNumToRetain = (int32)SrcGeometryAdapter.polygonCount();
525   Объявляет — const int32 MinTriNumToRetain = FMath::CeilToInt(MaxTriNumToRetain * PercentToRetain);
526   Объявляет — ProxyLOD::FSimplifierTerminator Terminator(MinTriNumToRetain, MaxTriNumToRetain, MaxFeatureCost);
527   Вызывает ProxyLOD::SimplifyMesh(Terminator, InOutMesh)
```

<a id="sym-178315"></a>

## BBoxMajorAxisLength

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 532 · function

```
float BBoxMajorAxisLength(const ProxyLOD::FBBox & BBox)
```

AST · строки 532–535

```
534 Возвращает BBox.extents()[BBox.maxExtent()]
```

<a id="sym-178316"></a>

## GetTexelGridSize

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 543 · function

```
FIntPoint GetTexelGridSize(const FMaterialProxySettings & InMaterialSettings)
```

AST · строки 543–551

```
545 Объявляет — FIntPoint MaxTextureSize = InMaterialSettings.GetMaxTextureSize();
548 Объявляет — int32 MaxLength = FMath::Max(MaxTextureSize.X, MaxTextureSize.Y);
549 Записывает в MaxLength значение FMath::Max(MaxLength, 64)
550 Возвращает FIntPoint(MaxLength, MaxLength)
```

<a id="sym-178317"></a>

## GetNormalComputationMethod

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 553 · function

```
ProxyLOD::ENormalComputationMethod GetNormalComputationMethod(const FMeshProxySettings & InProxySettings)
```

AST · строки 553–576

```
555 Объявляет — ProxyLOD::ENormalComputationMethod Result = ProxyLOD::ENormalComputationMethod::AreaWeighted;
556 Объявляет — const TEnumAsByte<EProxyNormalComputationMethod::Type>& Method = InProxySettings.NormalCalculationMethod;
558 Выбор ветви — switch (InProxySettings.NormalCalculationMethod)
560   Ветка EProxyNormalComputationMethod::AngleWeighted
561     Записывает в Result значение ProxyLOD::ENormalComputationMethod::AngleWeighted
562     Выходит из ближайшего цикла или switch — break;
564   Ветка EProxyNormalComputationMethod::AreaWeighted
565     Записывает в Result значение ProxyLOD::ENormalComputationMethod::AreaWeighted
566     Выходит из ближайшего цикла или switch — break;
568   Ветка EProxyNormalComputationMethod::EqualWeighted
569     Записывает в Result значение ProxyLOD::ENormalComputationMethod::EqualWeighted
570     Выходит из ближайшего цикла или switch — break;
572   Ветка default
573     Вызывает checkSlow(0)
575 Возвращает Result
```

<a id="sym-178318"></a>

## FVoxelizeMeshMerging::ProxyLOD

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 578 · function

```
void FVoxelizeMeshMerging::ProxyLOD(const FMeshMergeDataArray & InData,const FMeshProxySettings & InProxySettings,const FFlattenMaterialArray & InputMaterials,const FGuid InJobGUID)
```

AST · строки 578–604

```
583 Объявляет — TArray<const FMeshMergeData*> InGeometry;
584 Объявляет — TArray<const FMeshMergeData*> InClippingGeometry;
586 Цикл — for (int32 i = 0; i < InData.Num(); ++i)
588   Объявляет — const FMeshMergeData& MeshMergeData = InData[i];
589   Если (MeshMergeData.bIsClippingMesh)
591     Вызывает InClippingGeometry.Add(&MeshMergeData)
593   Иначе
595     Вызывает InGeometry.Add(&MeshMergeData)
600 Объявляет — FMeshDescriptionArrayAdapter SrcGeometryAdapter(InGeometry);
601 Объявляет — FMeshDescriptionArrayAdapter ClippingGeometryAdapter(InClippingGeometry);
603 Вызывает ProxyLOD(SrcGeometryAdapter, ClippingGeometryAdapter, InProxySettings, InputMaterials, InJobGUID)
```

<a id="sym-178319"></a>

## FVoxelizeMeshMerging::ProxyLOD

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 606 · function

```
void FVoxelizeMeshMerging::ProxyLOD(const FInstancedMeshMergeDataArray & InData,const FMeshProxySettings & InProxySettings,const FFlattenMaterialArray & InputMaterials,const FGuid InJobGUID)
```

AST · строки 606–632

```
611 Объявляет — TArray<const FInstancedMeshMergeData*> InGeometry;
612 Объявляет — TArray<const FInstancedMeshMergeData*> InClippingGeometry;
614 Цикл — for (int32 i = 0; i < InData.Num(); ++i)
616   Объявляет — const FInstancedMeshMergeData& MeshMergeData = InData[i];
617   Если (MeshMergeData.bIsClippingMesh)
619     Вызывает InClippingGeometry.Add(&MeshMergeData)
621   Иначе
623     Вызывает InGeometry.Add(&MeshMergeData)
628 Объявляет — FMeshDescriptionArrayAdapter SrcGeometryAdapter(InGeometry);
629 Объявляет — FMeshDescriptionArrayAdapter ClippingGeometryAdapter(InClippingGeometry);
631 Вызывает ProxyLOD(SrcGeometryAdapter, ClippingGeometryAdapter, InProxySettings, InputMaterials, InJobGUID)
```

<a id="sym-178320"></a>

## FVoxelizeMeshMerging::ProxyLOD

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 634 · function

```
void FVoxelizeMeshMerging::ProxyLOD(FMeshDescriptionArrayAdapter & InSrcGeometryAdapter,FMeshDescriptionArrayAdapter & InClippingGeometryAdapter,const FMeshProxySettings & InProxySettings,const FFlattenMaterialArray & InputMaterials,const FGuid InJobGUID)
```

AST с фрагментами · строки 634–1146

```
636 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVoxelizeMeshMerging::ProxyLOD)
639 Вызывает CaptureCVars()
641 Если (InSrcGeometryAdapter.polygonCount() == 0)
643   Вызывает UE_LOGF(LogProxyLODMeshReduction, Warning, "No static meshes input, no output mesh will be generated.")
645   Вызывает FailedDelegate.ExecuteIfBound(InJobGUID, TEXT("ProxyLOD no input geometry"))
649   Если (BakeMaterialsDelegate.IsBound())
651     Вызывает BakeMaterialsDelegate.Unbind()
654   Завершает вызов без значения
657 Объявляет — FMaterialProxySettings MaterialSettings = InProxySettings.MaterialSettings;
664 Объявляет — FMeshDescription OutRawMesh;
665 Вызывает FStaticMeshAttributes(OutRawMesh).Register()
667 Объявляет — FFlattenMaterial OutMaterial;
668 Объявляет — const FColor UnresolvedGeometryColor = InProxySettings.UnresolvedGeometryColor;
670 Объявляет — bool bProxyGenerationSuccess = true;
673 Вложенное определение — TRACE_CPUPROFILER_EVENT_SCOPE(ComputeSimplifiedMesh)
702 Объявляет — const double VoxelSize = InSrcGeometryAdapter.GetTransform().voxelSize()[0];
705 Объявляет — ProxyLOD::FkDOPTree kDOPTree;
706 Объявляет — ProxyLOD::FTaskGroup kDOPTaskGroup;
708 Вызывает kDOPTaskGroup.Run( [&kDOPTree, &InSrcGeometryAdapter]() { ProxyLOD::BuildkDOPTree(InSrcGeometryAdapter, kDOPTree); } )
720 Объявляет — FFlattenMaterialArray LocalBakedMaterials;
721 Объявляет — const FFlattenMaterialArray* BakedMaterials = &InputMaterials;
725 Объявляет — FClosestPolyField::ConstPtr SrcGeometryPolyField;
728 Объявляет — FSimplifierMeshType AOSMeshedVolume;
729 Объявляет — FVertexDataMesh VertexDataMesh;
732 Объявляет — ProxyLOD::FTextureAtlasDesc TextureAtlasDesc;
733 Записывает в TextureAtlasDesc.Size значение FIntPoint(64, 64)
734 Записывает в TextureAtlasDesc.Gutter значение MaterialSettings.GutterSpace
743 Вложенное определение — TRACE_CPUPROFILER_EVENT_SCOPE(CreateHighPolyGeometry)
820 Вызывает ProxyLOD::TransferSrcNormals(*SrcGeometryPolyField, AOSMeshedVolume)
827 Вызывает ProxyLOD::ProjectVertexOntoSrcSurface(*SrcGeometryPolyField, AOSMeshedVolume)
831 Объявляет — bool bUVGenerationSuccess = false;
832 Объявляет — const bool bColorVertsByChart = this->bChartColorVerts;
833 Объявляет — const bool bDoCollapsedWallFix = this->bCorrectCollapsedWalls;
834 Объявляет — const bool bSingleThreadedSimplify = !(this->bMultiThreadSimplify);
836 Объявляет — const float HardAngle = InProxySettings.HardAngleThreshold;
837 Объявляет — const bool bSplitHardAngles = (HardAngle > 0.f && HardAngle < 179.f) && InProxySettings.bUseHardAngleThreshold;
839 Если (!this->bRemeshOnly)
841   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ConvertHighPolyIsoSurface)
843   Объявляет — ProxyLOD::FTaskGroup PrepGeometryAndBakeMaterialsTaskGroup;
850   Вызывает PrepGeometryAndBakeMaterialsTaskGroup.Run([&AOSMeshedVolume, &SrcGeometryPolyField, &VertexDataMesh, &TextureAtlasDesc, &MaterialSettings, &bUVGenerationSuccess, &InProxySettings, VoxelSize, bColorVertsByChart, bSingleThreadedSimplify, bDoCollapsedWallFix, bSplitHardAngles, HardAngle]() { TRACE_CPUPROFILER_EVENT_SCOPE(PrepGeometryTask) // 1) Simplified mesh and convert it to the correct format for UV generation { // Compute the number target number of polys. const int32 PixelCoverage = InProxySettings.ScreenSize; // By default, we don't want the simplifier to toss much more than 98% of the triangles.

					float PercentToRetain = 0.002f; 

					// Replaces the AOS mesh with a simplified version

					FSimplifierMeshType& SimplifierMesh = AOSMeshedVolume;
					SimplifyMesh(*SrcGeometryPolyField, PixelCoverage, PercentToRetain, SimplifierMesh, bSingleThreadedSimplify);

					// Project the verts onto the source geometry.  This helps
					// insure that single-sided objects don't become too thick. //ProjectVerticesOntoSrc(*SrcRefernce, AOSMeshedVolume); // Convert to format used by the UV generation code ProxyLOD::ConvertMesh(SimplifierMesh, VertexDataMesh); // --- Attempt to fix-up the geometry if needed --- if (bDoCollapsedWallFix) { // Use heuristics to try to improve the finial mesh by comparing with the source meshes. // Todo: try moving this to before the Correspondence creation. // ProjectVerticesOntoSrc<true /*snap to vertex*/>(*SrcGeometryPolyField, OutRawMesh); // Very thin walls may have generated inter-penetration. Attempt to fix. int32 testCount = ProxyLOD::CorrectCollapsedWalls(VertexDataMesh, VoxelSize); } } // 2) Add angle weighted vertex normals ProxyLOD::ComputeVertexNormals(VertexDataMesh, ProxyLOD::ENormalComputationMethod::AngleWeighted); // These normals will be used in making the correspondence with the original geometry ProxyLOD::CacheNormals(VertexDataMesh); if (bSplitHardAngles) { // Split the verts on the hard angles ProxyLOD::SplitHardAngles(HardAngle, VertexDataMesh); } // Compute the vertex normals using the possibly updated connectivity. const ProxyLOD::ENormalComputationMethod NormalMethod = GetNormalComputationMethod(InProxySettings); ProxyLOD::ComputeVertexNormals(VertexDataMesh, NormalMethod); // 3) Resolve texture size if required float WorldSpaceRadius = ProxyLOD::GetBounds(VertexDataMesh).SphereRadius; double WorldSpaceArea = ProxyLOD::GetWorldSpaceArea(VertexDataMesh); MaterialSettings.ResolveTextureSize(WorldSpaceRadius, WorldSpaceArea); TextureAtlasDesc.Size = GetTexelGridSize(MaterialSettings); // 4) Generate UVs for Simplified Geometry // UV Atlas create, this can fail. // NB: Vertices are split on UV seams. bUVGenerationSuccess = ProxyLOD::GenerateUVs(VertexDataMesh, TextureAtlasDesc, bColorVertsByChart); })
935   Вызывает PrepGeometryAndBakeMaterialsTaskGroup.RunAndWait( [&]()->void { TRACE_CPUPROFILER_EVENT_SCOPE(BakeMaterialTask) if (this->bSupportsParallelMaterialBake() && BakeMaterialsDelegate.IsBound()) { IMeshMerging::BakeMaterialsDelegate.Execute(LocalBakedMaterials); BakedMaterials = &LocalBakedMaterials; } } )
946   Вызывает InSrcGeometryAdapter.UpdateMaterialsID()
948 Иначе
952   Вызывает ProxyLOD::ConvertMesh(AOSMeshedVolume, VertexDataMesh)
960 Записывает в OutMaterial значение FMaterialUtilities::CreateFlattenMaterialWithSettings(MaterialSettings)
962 Если (bUVGenerationSuccess && SrcGeometryPolyField)
964   Объявляет — ProxyLOD::FRasterGrid::Ptr DstUVGrid;
965   Объявляет — ProxyLOD::FRasterGrid::Ptr DstSuperSampledUVGrid;
967   Объявляет — ProxyLOD::FTaskGroup MapTextureAtlasAndAddTangentSpaceTaskGroup;
974   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MapTextureAtlas)
978   Вызывает MapTextureAtlasAndAddTangentSpaceTaskGroup.Run( [&DstUVGrid, &VertexDataMesh, &TextureAtlasDesc]()->void { DstUVGrid = ProxyLOD::RasterizeTriangles(VertexDataMesh, TextureAtlasDesc, 2/*padding*/); } )
987   Вызывает MapTextureAtlasAndAddTangentSpaceTaskGroup.Run( [&VertexDataMesh, &TextureAtlasDesc, &DstSuperSampledUVGrid]()->void { const int32 SuperSampleNum = 16; DstSuperSampledUVGrid = ProxyLOD::RasterizeTriangles(VertexDataMesh, TextureAtlasDesc, 1/*padding*/, SuperSampleNum/* super samples*/); } )
1002   Вызывает MapTextureAtlasAndAddTangentSpaceTaskGroup.RunAndWait( [&VertexDataMesh, &OutRawMesh]()->void { TRACE_CPUPROFILER_EVENT_SCOPE(ComputeTangentSpace) const bool bDoMikkT = false; const bool bRecomputeNormals = false; // if true, the UV seams are often more apparent since verts may have been split to make uvs. if (bDoMikkT) { ProxyLOD::ConvertMesh(VertexDataMesh, OutRawMesh); // Compute Mikk-T version of tangent space. Requires the smoothing groups, and // is slower than the per-vertex tangent space computation. ProxyLOD::ComputeTangentSpace(OutRawMesh, bRecomputeNormals); } else { // Per-vertex tangent space computation ProxyLOD::ComputeTangentSpace(VertexDataMesh, bRecomputeNormals); ProxyLOD::ConvertMesh(VertexDataMesh, OutRawMesh); } } )
1033   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PopulateOutputMaterials)
1037   Если (BakedMaterials->Num())
1039     Объявляет — const auto& FirstMaterial = (*BakedMaterials)[0];
1040     Записывает в OutMaterial.BlendMode значение FirstMaterial.BlendMode
1042     Перебор — for (const FFlattenMaterial& FlatMaterial : (*BakedMaterials))
1044       Обновляет OutMaterial.bTwoSided операцией |= с FlatMaterial.bTwoSided
1045       Обновляет OutMaterial.bDitheredLODTransition операцией |= с FlatMaterial.bDitheredLODTransition
1046       Записывает в OutMaterial.EmissiveScale значение FMath::Max(OutMaterial.EmissiveScale, FlatMaterial.EmissiveScale)
1054   Объявляет — const bool bOverrideRayDist = InProxySettings.bOverrideTransferDistance;
1055   Объявляет — double RequestedMaxRay = (bOverrideRayDist) ? InProxySettings.MaxRayCastDist : 6. * VoxelSize;
1056   Объявляет — const double BBoxMajorAxisLength = InSrcGeometryAdapter.GetBBox().extents()[InSrcGeometryAdapter.GetBBox().maxExtent()];
1057   Объявляет — const double MaxRayLength = FMath::Max(VoxelSize, FMath::Min(RequestedMaxRay, BBoxMajorAxisLength));
1059   Вызывает UE_LOGF(LogProxyLODMeshReduction, Log, "Material Distance %f used to discover textures.", float(MaxRayLength))
1065   Вызывает kDOPTaskGroup.Wait()
1067   Объявляет — ProxyLOD::FSrcDataGrid::Ptr SuperSampledCorrespondenceGrid = ProxyLOD::CreateCorrespondence(InSrcGeometryAdapter, kDOPTree, VertexDataMesh, *DstSuperSampledUVGrid, this->RayHitOrder, MaxRayLength);
1071   Объявляет — const bool bUseWorldSpaceNormals = (!this->bUseTangentSpace);
1072   Если (bUseWorldSpaceNormals)
1074     Вызывает ProxyLOD::ComputeBogusNormalTangentAndBiTangent(VertexDataMesh)
1075     Вызывает ProxyLOD::ConvertMesh(VertexDataMesh, OutRawMesh)
1083   Вызывает ProxyLOD::MapFlattenMaterials(OutRawMesh, InSrcGeometryAdapter, *SuperSampledCorrespondenceGrid, *DstSuperSampledUVGrid, *DstUVGrid, *BakedMaterials, UnresolvedGeometryColor, OutMaterial)
1087   Объявляет — bool bTransferVertexColors = (!this->bChartColorVerts);
1088   Если (bTransferVertexColors)
1090     Вызывает ProxyLOD::TransferVertexColors(*SrcGeometryPolyField, OutRawMesh)
1094 Иначе
1096   Записывает в bProxyGenerationSuccess значение false
1098   Вызывает UE_LOGF(LogProxyLODMeshReduction, Warning, "UV Generation failed.")
1104   Вызывает ProxyLOD::ConvertMesh(VertexDataMesh, OutRawMesh)
1108   Объявляет — const FIntPoint DstSize = OutMaterial.GetPropertySize(EFlattenMaterialProperties::Diffuse);
1109   Объявляет — TArray<FColor>& TargetBuffer = OutMaterial.GetPropertySamples(EFlattenMaterialProperties::Diffuse);
1110   Вызывает ResizeArray(TargetBuffer, DstSize.X * DstSize.Y)
1111   Цикл — for (int32 i = 0; i < DstSize.X * DstSize.Y; ++i)
1111     Записывает в TargetBuffer[i] значение FColor::Red
1116 Записывает в bProxyGenerationSuccess значение bProxyGenerationSuccess || (this->bRemeshOnly)
1118 Если (bProxyGenerationSuccess)
1122   Объявляет — TEdgeAttributesRef<bool> EdgeHardnesses = OutRawMesh.EdgeAttributes().GetAttributesRef<bool>(MeshAttribute::Edge::IsHard);
1124   Перебор — for (const FEdgeID& EdgeID : OutRawMesh.Edges().GetElementIDs())
1126     Записывает в EdgeHardnesses[EdgeID] значение false
1131   Вызывает CompleteDelegate.ExecuteIfBound(OutRawMesh, OutMaterial, InJobGUID)
1133 Иначе
1135   Вызывает FailedDelegate.ExecuteIfBound(InJobGUID, TEXT("ProxyLOD UV Generation failed"))
1141 Если (BakeMaterialsDelegate.IsBound())
1143   Вызывает BakeMaterialsDelegate.Unbind()
```

<a id="sym-178321"></a>

## FVoxelizeMeshMerging::ProxyLOD::__anon9069c7060102

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 710 · function

```
FVoxelizeMeshMerging::ProxyLOD::__anon9069c7060102()
```

Лямбда AST · строки 710–712

```
709 Захват лямбды — [&kDOPTree, &InSrcGeometryAdapter]
711 Вызывает ProxyLOD::BuildkDOPTree(InSrcGeometryAdapter, kDOPTree)
```

<a id="sym-178322"></a>

## FVoxelizeMeshMerging::ProxyLOD::__anon9069c7060202

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 854 · function

```
FVoxelizeMeshMerging::ProxyLOD::__anon9069c7060202()
```

Лямбда AST · строки 854–925

```
850 Захват лямбды — [&AOSMeshedVolume, &SrcGeometryPolyField, &VertexDataMesh, &TextureAtlasDesc, &MaterialSettings, &bUVGenerationSuccess, &InProxySettings, VoxelSize, bColorVertsByChart, bSingleThreadedSimplify, bDoCollapsedWallFix, bSplitHardAngles, HardAngle]
855 Вложенное определение — TRACE_CPUPROFILER_EVENT_SCOPE(PrepGeometryTask)
898 Вызывает ProxyLOD::ComputeVertexNormals(VertexDataMesh, ProxyLOD::ENormalComputationMethod::AngleWeighted)
900 Вызывает ProxyLOD::CacheNormals(VertexDataMesh)
902 Если (bSplitHardAngles)
906   Вызывает ProxyLOD::SplitHardAngles(HardAngle, VertexDataMesh)
910 Объявляет — const ProxyLOD::ENormalComputationMethod NormalMethod = GetNormalComputationMethod(InProxySettings);
911 Вызывает ProxyLOD::ComputeVertexNormals(VertexDataMesh, NormalMethod)
915 Объявляет — float WorldSpaceRadius = ProxyLOD::GetBounds(VertexDataMesh).SphereRadius;
916 Объявляет — double WorldSpaceArea = ProxyLOD::GetWorldSpaceArea(VertexDataMesh);
917 Вызывает MaterialSettings.ResolveTextureSize(WorldSpaceRadius, WorldSpaceArea)
918 Записывает в TextureAtlasDesc.Size значение GetTexelGridSize(MaterialSettings)
924 Записывает в bUVGenerationSuccess значение ProxyLOD::GenerateUVs(VertexDataMesh, TextureAtlasDesc, bColorVertsByChart)
```

<a id="sym-178323"></a>

## FVoxelizeMeshMerging::ProxyLOD::__anon9069c7060302

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 937 · function

```
void FVoxelizeMeshMerging::ProxyLOD::__anon9069c7060302()
```

Лямбда AST с фрагментами · строки 937–944

```
936 Захват лямбды — [&]
938 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BakeMaterialTask)
939 Если (this->bSupportsParallelMaterialBake() && BakeMaterialsDelegate.IsBound())
941   Вызывает IMeshMerging::BakeMaterialsDelegate.Execute(LocalBakedMaterials)
942   Записывает в BakedMaterials значение &LocalBakedMaterials
```

<a id="sym-178324"></a>

## FVoxelizeMeshMerging::ProxyLOD::__anon9069c7060402

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 980 · function

```
void FVoxelizeMeshMerging::ProxyLOD::__anon9069c7060402()
```

Лямбда AST · строки 980–982

```
979 Захват лямбды — [&DstUVGrid, &VertexDataMesh, &TextureAtlasDesc]
981 Записывает в DstUVGrid значение ProxyLOD::RasterizeTriangles(VertexDataMesh, TextureAtlasDesc, 2/*padding*/)
```

<a id="sym-178325"></a>

## FVoxelizeMeshMerging::ProxyLOD::__anon9069c7060502

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 989 · function

```
void FVoxelizeMeshMerging::ProxyLOD::__anon9069c7060502()
```

Лямбда AST · строки 989–993

```
988 Захват лямбды — [&VertexDataMesh, &TextureAtlasDesc, &DstSuperSampledUVGrid]
990 Объявляет — const int32 SuperSampleNum = 16;
992 Записывает в DstSuperSampledUVGrid значение ProxyLOD::RasterizeTriangles(VertexDataMesh, TextureAtlasDesc, 1/*padding*/, SuperSampleNum/* super samples*/)
```

<a id="sym-178326"></a>

## FVoxelizeMeshMerging::ProxyLOD::__anon9069c7060602

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODPlugin.cpp, строка 1004 · function

```
void FVoxelizeMeshMerging::ProxyLOD::__anon9069c7060602()
```

Лямбда AST с фрагментами · строки 1004–1027

```
1003 Захват лямбды — [&VertexDataMesh, &OutRawMesh]
1005 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(ComputeTangentSpace) const
1007 Объявляет — bool bDoMikkT = false;
1008 Объявляет — const bool bRecomputeNormals = false;
1009 Если (bDoMikkT)
1011   Вызывает ProxyLOD::ConvertMesh(VertexDataMesh, OutRawMesh)
1016   Вызывает ProxyLOD::ComputeTangentSpace(OutRawMesh, bRecomputeNormals)
1018 Иначе
1022   Вызывает ProxyLOD::ComputeTangentSpace(VertexDataMesh, bRecomputeNormals)
1024   Вызывает ProxyLOD::ConvertMesh(VertexDataMesh, OutRawMesh)
```

<a id="sym-178327"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogProxyQuadric,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-178328"></a>

## ProxyLOD::CalcGradient

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 23 · function

```
void ProxyLOD::CalcGradient(double * __restrict GradMatrix,float a0,float a1,float a2,double OutGrad[4])
```

AST · строки 23–29

```
25 Записывает в OutGrad[0] значение -GradMatrix[0] * a0 + GradMatrix[4] * a1 + GradMatrix[ 8] * a2
26 Записывает в OutGrad[1] значение +GradMatrix[1] * a0 - GradMatrix[5] * a1 - GradMatrix[ 9] * a2
27 Записывает в OutGrad[2] значение -GradMatrix[2] * a0 + GradMatrix[6] * a1 + GradMatrix[10] * a2
28 Записывает в OutGrad[3] значение +GradMatrix[3] * a0 - GradMatrix[7] * a1 - GradMatrix[11] * a2
```

<a id="sym-178329"></a>

## ProxyLOD::NormalizeSelf

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 33 · function

```
double ProxyLOD::NormalizeSelf(double (& V)[3])
```

AST · строки 33–44

```
35 Объявляет — double Length2 = V[0] * V[0] + V[1] * V[1] + V[2] * V[2];
36 Объявляет — double Length = std::sqrt(Length2);
38 Объявляет — double InvL = 1. / Length;
39 Обновляет V[0] операцией *= с InvL
40 Обновляет V[1] операцией *= с InvL
41 Обновляет V[2] операцией *= с InvL
43 Возвращает Length
```

<a id="sym-178330"></a>

## ProxyLOD::NormalizeSelf

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 46 · function

```
double ProxyLOD::NormalizeSelf(double & Vx,double & Vy,double & Vz)
```

AST · строки 46–57

```
48 Объявляет — double Length2 = Vx * Vx + Vy * Vy + Vz * Vz;
49 Объявляет — double Length = std::sqrt(Length2);
51 Объявляет — double InvL = 1. / Length;
52 Обновляет Vx операцией *= с InvL
53 Обновляет Vy операцией *= с InvL
54 Обновляет Vz операцией *= с InvL
56 Возвращает Length
```

<a id="sym-178331"></a>

## ProxyLOD::CalcGradientMatrix

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 59 · function

```
bool ProxyLOD::CalcGradientMatrix(const double (& p0)[3],const double (& p1)[3],const double (& p2)[3],const double (& n)[3],double * __restrict OutGradMatrix)
```

AST · строки 59–138

```
67 Объявляет — double det, invDet;
70 Объявляет — double det2_01_01 = p0[0] * p1[1] - p0[1] * p1[0];
71 Объявляет — double det2_01_02 = p0[0] * p1[2] - p0[2] * p1[0];
72 Объявляет — double det2_01_03 = p0[0] - p1[0];
73 Объявляет — double det2_01_12 = p0[1] * p1[2] - p0[2] * p1[1];
74 Объявляет — double det2_01_13 = p0[1] - p1[1];
75 Объявляет — double det2_01_23 = p0[2] - p1[2];
78 Объявляет — double det3_201_013 = p2[0] * det2_01_13 - p2[1] * det2_01_03 + det2_01_01;
79 Объявляет — double det3_201_023 = p2[0] * det2_01_23 - p2[2] * det2_01_03 + det2_01_02;
80 Объявляет — double det3_201_123 = p2[1] * det2_01_23 - p2[2] * det2_01_13 + det2_01_12;
82 Записывает в det значение -det3_201_123 * n[0] + det3_201_023 * n[1] - det3_201_013 * n[2]
84 Если (FMath::Abs(det) < SINGULAR_QUADRIC_DET)
86   Возвращает false
89 Записывает в invDet значение 1.0 / det
92 Объявляет — double det2_03_01 = p0[0] * n[1] - p0[1] * n[0];
93 Объявляет — double det2_03_02 = p0[0] * n[2] - p0[2] * n[0];
94 Объявляет — double det2_03_12 = p0[1] * n[2] - p0[2] * n[1];
95 Объявляет — double det2_03_03 = -n[0];
96 Объявляет — double det2_03_13 = -n[1];
97 Объявляет — double det2_03_23 = -n[2];
99 Объявляет — double det2_13_01 = p1[0] * n[1] - p1[1] * n[0];
100 Объявляет — double det2_13_02 = p1[0] * n[2] - p1[2] * n[0];
101 Объявляет — double det2_13_12 = p1[1] * n[2] - p1[2] * n[1];
102 Объявляет — double det2_13_03 = -n[0];
103 Объявляет — double det2_13_13 = -n[1];
104 Объявляет — double det2_13_23 = -n[2];
107 Объявляет — double det3_203_012 = p2[0] * det2_03_12 - p2[1] * det2_03_02 + p2[2] * det2_03_01;
108 Объявляет — double det3_203_013 = p2[0] * det2_03_13 - p2[1] * det2_03_03 + det2_03_01;
109 Объявляет — double det3_203_023 = p2[0] * det2_03_23 - p2[2] * det2_03_03 + det2_03_02;
110 Объявляет — double det3_203_123 = p2[1] * det2_03_23 - p2[2] * det2_03_13 + det2_03_12;
112 Объявляет — double det3_213_012 = p2[0] * det2_13_12 - p2[1] * det2_13_02 + p2[2] * det2_13_01;
113 Объявляет — double det3_213_013 = p2[0] * det2_13_13 - p2[1] * det2_13_03 + det2_13_01;
114 Объявляет — double det3_213_023 = p2[0] * det2_13_23 - p2[2] * det2_13_03 + det2_13_02;
115 Объявляет — double det3_213_123 = p2[1] * det2_13_23 - p2[2] * det2_13_13 + det2_13_12;
117 Объявляет — double det3_301_012 = n[0] * det2_01_12 - n[1] * det2_01_02 + n[2] * det2_01_01;
118 Объявляет — double det3_301_013 = n[0] * det2_01_13 - n[1] * det2_01_03;
119 Объявляет — double det3_301_023 = n[0] * det2_01_23 - n[2] * det2_01_03;
120 Объявляет — double det3_301_123 = n[1] * det2_01_23 - n[2] * det2_01_13;
122 Записывает в OutGradMatrix[0] значение det3_213_123 * invDet
123 Записывает в OutGradMatrix[1] значение det3_213_023 * invDet
124 Записывает в OutGradMatrix[2] значение det3_213_013 * invDet
125 Записывает в OutGradMatrix[3] значение det3_213_012 * invDet
127 Записывает в OutGradMatrix[4] значение det3_203_123 * invDet
128 Записывает в OutGradMatrix[5] значение det3_203_023 * invDet
129 Записывает в OutGradMatrix[6] значение det3_203_013 * invDet
130 Записывает в OutGradMatrix[7] значение det3_203_012 * invDet
132 Записывает в OutGradMatrix[8] значение det3_301_123 * invDet
133 Записывает в OutGradMatrix[9] значение det3_301_023 * invDet
134 Записывает в OutGradMatrix[10] значение det3_301_013 * invDet
135 Записывает в OutGradMatrix[11] значение det3_301_012 * invDet
137 Возвращает true
```

<a id="sym-178332"></a>

## ProxyLOD::FQuadric::FQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 145 · function

```
ProxyLOD::FQuadric::FQuadric()
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-178333"></a>

## ProxyLOD::FQuadric::FQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 148 · prototype

```
ProxyLOD::FQuadric::FQuadric(const FVector & p0,const FVector & p1,const FVector & p2)
```

[Разбор связанной реализации](symbols-0179.md#sym-178338)

Комментарий исходника

```
Quadric for triangle
```

<a id="sym-178334"></a>

## ProxyLOD::FQuadric::FQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 150 · prototype

```
ProxyLOD::FQuadric::FQuadric(const FVector & p0,const FVector & p1,const FVector & faceNormal,const float edgeWeight)
```

[Разбор связанной реализации](symbols-0179.md#sym-178339)

Комментарий исходника

```
Quadric for boundary edge
```

<a id="sym-178335"></a>

## ProxyLOD::FQuadric::Zero

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 152 · prototype

```
void ProxyLOD::FQuadric::Zero()
```

[Разбор связанной реализации](symbols-0179.md#sym-178340)

<a id="sym-178336"></a>

## ProxyLOD::FQuadric::operator +=

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 154 · prototype

```
FQuadric & ProxyLOD::FQuadric::operator +=(const FQuadric & q)
```

[Разбор связанной реализации](symbols-0179.md#sym-178341)

<a id="sym-178337"></a>

## ProxyLOD::FQuadric::Evaluate

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 157 · prototype

```
float ProxyLOD::FQuadric::Evaluate(const FVector & p) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178342)

Комментарий исходника

```
Evaluate error at point
```

<a id="sym-178338"></a>

## ProxyLOD::FQuadric::FQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 176 · function

```
ProxyLOD::FQuadric::FQuadric(const FVector & fp0,const FVector & fp1,const FVector & fp2)
```

AST · строки 176–246

```
180 Объявляет — const double p0[3] = { fp0[0], fp0[1], fp0[2] };
181 Объявляет — const double p1[3] = { fp1[0], fp1[1], fp1[2] };
182 Объявляет — const double p2[3] = { fp2[0], fp2[1], fp2[2] };
187 Объявляет — double nX, nY, nZ;
189 Объявляет — double tmpA[3] = { p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2] };
190 Объявляет — double tmpB[3] = { p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2] };
192 Записывает в nX значение tmpA[1] * tmpB[2] - tmpA[2] * tmpB[1]
193 Записывает в nY значение tmpA[2] * tmpB[0] - tmpA[0] * tmpB[2]
194 Записывает в nZ значение tmpA[0] * tmpB[1] - tmpA[1] * tmpB[0]
199 Объявляет — double Length = NormalizeSelf(nX, nY, nZ);
200 Если (Length < double(SMALL_NUMBER))
202   Вызывает Zero()
203   Завершает вызов без значения
206 Вызывает checkSlow(FMath::IsFinite(nX))
207 Вызывает checkSlow(FMath::IsFinite(nY))
208 Вызывает checkSlow(FMath::IsFinite(nZ))
210 Объявляет — const double area = 0.5 * Length;
211 Объявляет — const double dist = -(nX * p0[0] + nY * p0[1] + nZ * p0[2]);
213 Записывает в nxx значение nX * nX
214 Записывает в nyy значение nY * nY
215 Записывает в nzz значение nZ * nZ
217 Записывает в nxy значение nX * nY
218 Записывает в nxz значение nX * nZ
219 Записывает в nyz значение nY * nZ
221 Записывает в dnx значение dist * nX
222 Записывает в dny значение dist * nY
223 Записывает в dnz значение dist * nZ
225 Записывает в d2 значение dist * dist
227 Ветка препроцессора — #if PROXYLOD_WEIGHT_BY_AREA
228   Обновляет nxx операцией *= с area
229   Обновляет nyy операцией *= с area
230   Обновляет nzz операцией *= с area
232   Обновляет nxy операцией *= с area
233   Обновляет nxz операцией *= с area
234   Обновляет nyz операцией *= с area
236   Обновляет dnx операцией *= с area
237   Обновляет dny операцией *= с area
238   Обновляет dnz операцией *= с area
240   Обновляет d2 операцией *= с area
242   Записывает в a значение area
243   Ветка препроцессора — #else
244     Записывает в a значение 1.0
```

<a id="sym-178339"></a>

## ProxyLOD::FQuadric::FQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 248 · function

```
ProxyLOD::FQuadric::FQuadric(const FVector & fp0,const FVector & fp1,const FVector & faceNormal,const float edgeWeight)
```

AST · строки 248–309

```
250 Если (!faceNormal.IsNormalized())
252   Вызывает Zero()
253   Завершает вызов без значения
258 Объявляет — const double p0[3] = { fp0[0], fp0[1], fp0[2] };
259 Объявляет — const double p1[3] = { fp1[0], fp1[1], fp1[2] };
264 Объявляет — double nX, nY, nZ;
265 Объявляет — double edgeSize;
268 Объявляет — double tmpA[3] = { p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2] };
269 Объявляет — double tmpB[3] = { faceNormal.X, faceNormal.Y, faceNormal.Z };
271 Записывает в nX значение tmpA[1] * tmpB[2] - tmpA[2] * tmpB[1]
272 Записывает в nY значение tmpA[2] * tmpB[0] - tmpA[0] * tmpB[2]
273 Записывает в nZ значение tmpA[0] * tmpB[1] - tmpA[1] * tmpB[0]
275 Записывает в edgeSize значение std::sqrt(tmpA[0] * tmpA[0] + tmpA[1] * tmpA[1] + tmpA[2] * tmpA[2])
280 Объявляет — const double Length = NormalizeSelf(nX, nY, nZ);
281 Если (Length < double(SMALL_NUMBER))
283   Вызывает Zero()
284   Завершает вызов без значения
287 Вызывает checkSlow(FMath::IsFinite(nX))
288 Вызывает checkSlow(FMath::IsFinite(nY))
289 Вызывает checkSlow(FMath::IsFinite(nZ))
291 Объявляет — double dist = -(nX * p0[0] + nY * p0[1] + nZ * p0[2]);
292 Объявляет — double weight = edgeWeight * edgeSize;
294 Записывает в nxx значение weight * nX * nX
295 Записывает в nyy значение weight * nY * nY
296 Записывает в nzz значение weight * nZ * nZ
298 Записывает в nxy значение weight * nX * nY
299 Записывает в nxz значение weight * nX * nZ
300 Записывает в nyz значение weight * nY * nZ
302 Записывает в dnx значение weight * dist * nX
303 Записывает в dny значение weight * dist * nY
304 Записывает в dnz значение weight * dist * nZ
306 Записывает в d2 значение weight * dist * dist
308 Записывает в a значение 0.0
```

<a id="sym-178340"></a>

## ProxyLOD::FQuadric::Zero

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 311 · function

```
void ProxyLOD::FQuadric::Zero()
```

AST · строки 311–328

```
313 Записывает в nxx значение 0.0
314 Записывает в nyy значение 0.0
315 Записывает в nzz значение 0.0
317 Записывает в nxy значение 0.0
318 Записывает в nxz значение 0.0
319 Записывает в nyz значение 0.0
321 Записывает в dnx значение 0.0
322 Записывает в dny значение 0.0
323 Записывает в dnz значение 0.0
325 Записывает в d2 значение 0.0
327 Записывает в a значение 0.0
```

<a id="sym-178341"></a>

## ProxyLOD::FQuadric::operator +=

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 330 · function

```
FQuadric & ProxyLOD::FQuadric::operator +=(const FQuadric & q)
```

Границы Ctags · строки 330–349

```
332 Обновляет nxx операцией += с q.nxx
333 Обновляет nyy операцией += с q.nyy
334 Обновляет nzz операцией += с q.nzz
336 Обновляет nxy операцией += с q.nxy
337 Обновляет nxz операцией += с q.nxz
338 Обновляет nyz операцией += с q.nyz
340 Обновляет dnx операцией += с q.dnx
341 Обновляет dny операцией += с q.dny
342 Обновляет dnz операцией += с q.dnz
344 Обновляет d2 операцией += с q.d2
346 Обновляет a операцией += с q.a
348 Возвращает *this
```

<a id="sym-178342"></a>

## ProxyLOD::FQuadric::Evaluate

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 351 · function

```
float ProxyLOD::FQuadric::Evaluate(const FVector & Point) const
```

AST · строки 351–400

```
369 Объявляет — double px = Point.X;
370 Объявляет — double py = Point.Y;
371 Объявляет — double pz = Point.Z;
377 Объявляет — double x = px * nxx + py * nxy + pz * nxz;
378 Объявляет — double y = px * nxy + py * nyy + pz * nyz;
379 Объявляет — double z = px * nxz + py * nyz + pz * nzz;
384 Объявляет — double vAv = px * x + py * y + pz * z;
387 Объявляет — double btv = px * dnx + py * dny + pz * dnz;
390 Объявляет — double Q = vAv + 2.0 * btv + d2;
393 Если (!FMath::IsFinite(Q))
395   Вызывает UE_LOGF(LogProxyQuadric, Warning, "Quadric point evaluate detected possible degenerate. Returning 0.")
396   Записывает в Q значение 0
399 Возвращает Q
```

<a id="sym-178343"></a>

## ProxyLOD::TQuadricAttr::TQuadricAttr

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 408 · function

```
ProxyLOD::TQuadricAttr::TQuadricAttr()
```

AST · строки 408–408

```
408 Пустое тело функции.
```

<a id="sym-178344"></a>

## ProxyLOD::TQuadricAttr::TQuadricAttr

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 409 · prototype

```
ProxyLOD::TQuadricAttr::TQuadricAttr(const FVector & p0,const FVector & p1,const FVector & p2,const float * a0,const float * a1,const float * a2,const float * AttributeWeights)
```

[Разбор связанной реализации](symbols-0179.md#sym-178350)

<a id="sym-178345"></a>

## ProxyLOD::TQuadricAttr::Zero

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 415 · prototype

```
void ProxyLOD::TQuadricAttr::Zero()
```

[Разбор связанной реализации](symbols-0179.md#sym-178351)

<a id="sym-178346"></a>

## ProxyLOD::TQuadricAttr::operator +=

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 417 · prototype

```
TQuadricAttr<NumAttributes> & ProxyLOD::TQuadricAttr::operator +=(const FQuadric & q)
```

[Разбор связанной реализации](symbols-0179.md#sym-178352)

<a id="sym-178347"></a>

## ProxyLOD::TQuadricAttr::operator +=

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 418 · prototype

```
TQuadricAttr<NumAttributes> & ProxyLOD::TQuadricAttr::operator +=(const TQuadricAttr<NumAttributes> & q)
```

[Разбор связанной реализации](symbols-0179.md#sym-178353)

<a id="sym-178348"></a>

## ProxyLOD::TQuadricAttr::Evaluate

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 421 · prototype

```
float ProxyLOD::TQuadricAttr::Evaluate(const FVector & Point,const float * Attributes,const float * AttributeWeights) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178354)

Комментарий исходника

```
Evaluate error at point with attributes and weights
```

<a id="sym-178349"></a>

## ProxyLOD::TQuadricAttr::CalcAttributes

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 424 · prototype

```
void ProxyLOD::TQuadricAttr::CalcAttributes(const FVector & Point,float * Attributes,const float * AttributeWeights) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178355)

Комментарий исходника

```
Calculate attributes for point
```

<a id="sym-178350"></a>

## ProxyLOD::TQuadricAttr::TQuadricAttr

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 454 · function

```
ProxyLOD::TQuadricAttr::TQuadricAttr(const FVector & fp0,const FVector & fp1,const FVector & fp2,const float * attr0,const float * attr1,const float * attr2,const float * AttributeWeights)
```

AST · строки 454–616

```
461 Объявляет — const double p0[3] = { fp0[0], fp0[1], fp0[2] };
462 Объявляет — const double p1[3] = { fp1[0], fp1[1], fp1[2] };
463 Объявляет — const double p2[3] = { fp2[0], fp2[1], fp2[2] };
468 Объявляет — double n[3];
470 Объявляет — double tmpA[3] = { p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2] };
471 Объявляет — double tmpB[3] = { p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2] };
473 Записывает в n[0] значение tmpA[1] * tmpB[2] - tmpA[2] * tmpB[1]
474 Записывает в n[1] значение tmpA[2] * tmpB[0] - tmpA[0] * tmpB[2]
475 Записывает в n[2] значение tmpA[0] * tmpB[1] - tmpA[1] * tmpB[0]
480 Объявляет — double Length = NormalizeSelf(n);
481 Если (Length < double(SMALL_NUMBER))
483   Вызывает Zero()
484   Завершает вызов без значения
487 Вызывает checkSlow(FMath::IsFinite(n[0]))
488 Вызывает checkSlow(FMath::IsFinite(n[1]))
489 Вызывает checkSlow(FMath::IsFinite(n[2]))
491 Объявляет — const double area = 0.5 * Length;
492 Объявляет — const double dist = -(n[0] * p0[0] + n[1] * p0[1] + n[2] * p0[2]);
494 Объявляет — const double nX = n[0];
495 Объявляет — const double nY = n[1];
496 Объявляет — const double nZ = n[2];
498 Записывает в nxx значение nX * nX
499 Записывает в nyy значение nY * nY
500 Записывает в nzz значение nZ * nZ
502 Записывает в nxy значение nX * nY
503 Записывает в nxz значение nX * nZ
504 Записывает в nyz значение nY * nZ
506 Записывает в dnx значение dist * nX
507 Записывает в dny значение dist * nY
508 Записывает в dnz значение dist * nZ
510 Записывает в d2 значение dist * dist
512 Ветка препроцессора — #if PROXYLOD_VOLUME_CONSTRAINT
513   Записывает в nvx значение nX * (area / 3.0)
514   Записывает в nvy значение nY * (area / 3.0)
515   Записывает в nvz значение nZ * (area / 3.0)
516   Записывает в dv значение dist * (area / 3.0)
519 Объявляет — double GradMatrix[12];
520 Объявляет — bool bInvertable = CalcGradientMatrix(p0, p1, p2, n, GradMatrix);
522 Цикл — for (uint32 i = 0; i < NumAttributes; i++)
524   Если (AttributeWeights[i] == 0.0f)
526     Записывает в g[i][0] значение 0.0
527     Записывает в g[i][1] значение 0.0
528     Записывает в g[i][2] значение 0.0
529     Записывает в d[i] значение 0.0
530     Переходит к следующей итерации — continue;
533   Объявляет — float a0 = AttributeWeights[i] * attr0[i];
534   Объявляет — float a1 = AttributeWeights[i] * attr1[i];
535   Объявляет — float a2 = AttributeWeights[i] * attr2[i];
537   Записывает в a0 значение FMath::IsFinite(a0) ? a0 : 0.0f
538   Записывает в a1 значение FMath::IsFinite(a1) ? a1 : 0.0f
539   Записывает в a2 значение FMath::IsFinite(a2) ? a2 : 0.0f
541   Объявляет — double grad[4] = { 0., 0., 0., (a0 + a1 + a2) / 3.0 };
542   Если (bInvertable)
544     Вызывает CalcGradient(GradMatrix, a0, a1, a2, grad)
547   Иначе
549     Записывает в a0 значение FMath::IsFinite(a0) ? a0 : 0.0f
550     Записывает в a1 значение FMath::IsFinite(a1) ? a1 : 0.0f
551     Записывает в a2 значение FMath::IsFinite(a2) ? a2 : 0.0f
553     Вызывает CalcGradient(GradMatrix, a0, a1, a2, grad)
556   Вызывает checkSlow(!FMath::IsNaN(grad[0]))
557   Вызывает checkSlow(!FMath::IsNaN(grad[1]))
558   Вызывает checkSlow(!FMath::IsNaN(grad[2]))
559   Вызывает checkSlow(!FMath::IsNaN(grad[3]))
569   Записывает в g[i][0] значение grad[0]
570   Записывает в g[i][1] значение grad[1]
571   Записывает в g[i][2] значение grad[2]
572   Записывает в d[i] значение grad[3]
574   Обновляет nxx операцией += с g[i][0] * g[i][0]
575   Обновляет nyy операцией += с g[i][1] * g[i][1]
576   Обновляет nzz операцией += с g[i][2] * g[i][2]
578   Обновляет nxy операцией += с g[i][0] * g[i][1]
579   Обновляет nxz операцией += с g[i][0] * g[i][2]
580   Обновляет nyz операцией += с g[i][1] * g[i][2]
582   Обновляет dnx операцией += с d[i] * g[i][0]
583   Обновляет dny операцией += с d[i] * g[i][1]
584   Обновляет dnz операцией += с d[i] * g[i][2]
586   Обновляет d2 операцией += с d[i] * d[i]
589 Ветка препроцессора — #if PROXYLOD_WEIGHT_BY_AREA
590   Обновляет nxx операцией *= с area
591   Обновляет nyy операцией *= с area
592   Обновляет nzz операцией *= с area
594   Обновляет nxy операцией *= с area
595   Обновляет nxz операцией *= с area
596   Обновляет nyz операцией *= с area
598   Обновляет dnx операцией *= с area
599   Обновляет dny операцией *= с area
600   Обновляет dnz операцией *= с area
602   Обновляет d2 операцией *= с area
604   Цикл — for (int i = 0; i < NumAttributes; i++)
606     Обновляет g[i][0] операцией *= с area
607     Обновляет g[i][1] операцией *= с area
608     Обновляет g[i][2] операцией *= с area
609     Обновляет d[i] операцией *= с area
612   Записывает в a значение area
613   Ветка препроцессора — #else
614     Записывает в a значение 1.0
```

<a id="sym-178351"></a>

## ProxyLOD::TQuadricAttr::Zero

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 619 · function

```
void ProxyLOD::TQuadricAttr::Zero()
```

AST · строки 619–651

```
621 Записывает в nxx значение 0.0
622 Записывает в nyy значение 0.0
623 Записывает в nzz значение 0.0
625 Записывает в nxy значение 0.0
626 Записывает в nxz значение 0.0
627 Записывает в nyz значение 0.0
629 Записывает в dnx значение 0.0
630 Записывает в dny значение 0.0
631 Записывает в dnz значение 0.0
633 Записывает в d2 значение 0.0
635 Цикл — for (uint32 i = 0; i < NumAttributes; i++)
637   Записывает в g[i][0] значение 0.0
638   Записывает в g[i][1] значение 0.0
639   Записывает в g[i][2] значение 0.0
640   Записывает в d[i] значение 0.0
643 Записывает в a значение 0.0
645 Ветка препроцессора — #if PROXYLOD_VOLUME_CONSTRAINT
646   Записывает в nvx значение 0.0
647   Записывает в nvy значение 0.0
648   Записывает в nvz значение 0.0
649   Записывает в dv значение 0.0
```

<a id="sym-178352"></a>

## ProxyLOD::TQuadricAttr::operator +=

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 654 · function

```
TQuadricAttr<NumAttributes> & ProxyLOD::TQuadricAttr::operator +=(const FQuadric & q)
```

Границы Ctags · строки 654–673

```
656 Обновляет nxx операцией += с q.nxx
657 Обновляет nyy операцией += с q.nyy
658 Обновляет nzz операцией += с q.nzz
660 Обновляет nxy операцией += с q.nxy
661 Обновляет nxz операцией += с q.nxz
662 Обновляет nyz операцией += с q.nyz
664 Обновляет dnx операцией += с q.dnx
665 Обновляет dny операцией += с q.dny
666 Обновляет dnz операцией += с q.dnz
668 Обновляет d2 операцией += с q.d2
670 Обновляет a операцией += с q.a
672 Возвращает *this
```

<a id="sym-178353"></a>

## ProxyLOD::TQuadricAttr::operator +=

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 676 · function

```
TQuadricAttr<NumAttributes> & ProxyLOD::TQuadricAttr::operator +=(const TQuadricAttr<NumAttributes> & q)
```

Границы Ctags · строки 676–710

```
678 Обновляет nxx операцией += с q.nxx
679 Обновляет nyy операцией += с q.nyy
680 Обновляет nzz операцией += с q.nzz
682 Обновляет nxy операцией += с q.nxy
683 Обновляет nxz операцией += с q.nxz
684 Обновляет nyz операцией += с q.nyz
686 Обновляет dnx операцией += с q.dnx
687 Обновляет dny операцией += с q.dny
688 Обновляет dnz операцией += с q.dnz
690 Обновляет d2 операцией += с q.d2
692 Цикл — for (uint32 i = 0; i < NumAttributes; i++)
694   Обновляет g[i][0] операцией += с q.g[i][0]
695   Обновляет g[i][1] операцией += с q.g[i][1]
696   Обновляет g[i][2] операцией += с q.g[i][2]
697   Обновляет d[i] операцией += с q.d[i]
700 Обновляет a операцией += с q.a
702 Ветка препроцессора — #if PROXYLOD_VOLUME_CONSTRAINT
703   Обновляет nvx операцией += с q.nvx
704   Обновляет nvy операцией += с q.nvy
705   Обновляет nvz операцией += с q.nvz
706   Обновляет dv операцией += с q.dv
709 Возвращает *this
```

<a id="sym-178354"></a>

## ProxyLOD::TQuadricAttr::Evaluate

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 713 · function

```
float ProxyLOD::TQuadricAttr::Evaluate(const FVector & Point,const float * Attributes,const float * AttributeWeights) const
```

AST · строки 713–786

```
731 Объявляет — double px = Point.X;
732 Объявляет — double py = Point.Y;
733 Объявляет — double pz = Point.Z;
735 Объявляет — double s[NumAttributes];
736 Цикл — for (uint32 i = 0; i < NumAttributes; i++)
738   Записывает в s[i] значение AttributeWeights[i] * Attributes[i]
745 Объявляет — double x = px * nxx + py * nxy + pz * nxz;
746 Объявляет — double y = px * nxy + py * nyy + pz * nyz;
747 Объявляет — double z = px * nxz + py * nyz + pz * nzz;
750 Цикл — for (uint32 i = 0; i < NumAttributes; i++)
752   Обновляет x операцией -= с g[i][0] * s[i]
753   Обновляет y операцией -= с g[i][1] * s[i]
754   Обновляет z операцией -= с g[i][2] * s[i]
760 Объявляет — double vAv = px * x + py * y + pz * z;
763 Цикл — for (uint32 i = 0; i < NumAttributes; i++)
765   Обновляет vAv операцией += с s[i] * (a * s[i] - g[i][0] * px - g[i][1] * py - g[i][2] * pz)
769 Объявляет — double btv = px * dnx + py * dny + pz * dnz;
770 Цикл — for (uint32 i = 0; i < NumAttributes; i++)
772   Обновляет btv операцией -= с d[i] * s[i]
776 Объявляет — double Q = vAv + 2.0 * btv + d2;
779 Если (!FMath::IsFinite(Q))
781   Вызывает UE_LOGF(LogProxyQuadric, Warning, "Quadric point+attributes evaluate detected possible degenerate. Returning 0.")
782   Записывает в Q значение 0
785 Возвращает Q
```

<a id="sym-178355"></a>

## ProxyLOD::TQuadricAttr::CalcAttributes

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 789 · function

```
void ProxyLOD::TQuadricAttr::CalcAttributes(const FVector & Point,float * Attributes,const float * AttributeWeights) const
```

AST · строки 789–807

```
791 Объявляет — double px = Point.X;
792 Объявляет — double py = Point.Y;
793 Объявляет — double pz = Point.Z;
795 Цикл — for (uint32 i = 0; i < NumAttributes; i++)
797   Если (AttributeWeights[i] != 0.0f)
799     Объявляет — double s = g[i][0] * px + g[i][1] * py + g[i][2] * pz + d[i];
800     Записывает в Attributes[i] значение s / (a * AttributeWeights[i])
802   Иначе
804     Записывает в Attributes[i] значение 0.0f
```

<a id="sym-178356"></a>

## ProxyLOD::TQuadricAttrOptimizer::TQuadricAttrOptimizer

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 814 · prototype

```
ProxyLOD::TQuadricAttrOptimizer::TQuadricAttrOptimizer()
```

[Разбор связанной реализации](symbols-0179.md#sym-178360)

<a id="sym-178357"></a>

## ProxyLOD::TQuadricAttrOptimizer::AddQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 816 · prototype

```
void ProxyLOD::TQuadricAttrOptimizer::AddQuadric(const FQuadric & q)
```

[Разбор связанной реализации](symbols-0179.md#sym-178361)

<a id="sym-178358"></a>

## ProxyLOD::TQuadricAttrOptimizer::AddQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 817 · prototype

```
void ProxyLOD::TQuadricAttrOptimizer::AddQuadric(const TQuadricAttr<NumAttributes> & q)
```

[Разбор связанной реализации](symbols-0179.md#sym-178362)

<a id="sym-178359"></a>

## ProxyLOD::TQuadricAttrOptimizer::Optimize

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 820 · prototype

```
bool ProxyLOD::TQuadricAttrOptimizer::Optimize(FVector & p) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178363)

Комментарий исходника

```
Find optimal point for minimal error
```

<a id="sym-178360"></a>

## ProxyLOD::TQuadricAttrOptimizer::TQuadricAttrOptimizer

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 857 · function

```
ProxyLOD::TQuadricAttrOptimizer::TQuadricAttrOptimizer()
```

AST · строки 857–890

```
859 Записывает в nxx значение 0.0
860 Записывает в nyy значение 0.0
861 Записывает в nzz значение 0.0
863 Записывает в nxy значение 0.0
864 Записывает в nxz значение 0.0
865 Записывает в nyz значение 0.0
867 Записывает в dnx значение 0.0
868 Записывает в dny значение 0.0
869 Записывает в dnz значение 0.0
871 Записывает в a значение 0.0
873 Ветка препроцессора — #if PROXYLOD_VOLUME_CONSTRAINT
874   Записывает в nvx значение 0.0
875   Записывает в nvy значение 0.0
876   Записывает в nvz значение 0.0
877   Записывает в dv значение 0.0
880 Записывает в BBtxx значение 0.0
881 Записывает в BBtyy значение 0.0
882 Записывает в BBtzz значение 0.0
883 Записывает в BBtxy значение 0.0
884 Записывает в BBtxz значение 0.0
885 Записывает в BBtyz значение 0.0
887 Записывает в Bdx значение 0.0
888 Записывает в Bdy значение 0.0
889 Записывает в Bdz значение 0.0
```

<a id="sym-178361"></a>

## ProxyLOD::TQuadricAttrOptimizer::AddQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 893 · function

```
void ProxyLOD::TQuadricAttrOptimizer::AddQuadric(const FQuadric & q)
```

AST · строки 893–908

```
895 Обновляет nxx операцией += с q.nxx
896 Обновляет nyy операцией += с q.nyy
897 Обновляет nzz операцией += с q.nzz
899 Обновляет nxy операцией += с q.nxy
900 Обновляет nxz операцией += с q.nxz
901 Обновляет nyz операцией += с q.nyz
903 Обновляет dnx операцией += с q.dnx
904 Обновляет dny операцией += с q.dny
905 Обновляет dnz операцией += с q.dnz
907 Обновляет a операцией += с q.a
```

<a id="sym-178362"></a>

## ProxyLOD::TQuadricAttrOptimizer::AddQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 911 · function

```
void ProxyLOD::TQuadricAttrOptimizer::AddQuadric(const TQuadricAttr<NumAttributes> & q)
```

AST · строки 911–953

```
913 Обновляет nxx операцией += с q.nxx
914 Обновляет nyy операцией += с q.nyy
915 Обновляет nzz операцией += с q.nzz
917 Обновляет nxy операцией += с q.nxy
918 Обновляет nxz операцией += с q.nxz
919 Обновляет nyz операцией += с q.nyz
921 Обновляет dnx операцией += с q.dnx
922 Обновляет dny операцией += с q.dny
923 Обновляет dnz операцией += с q.dnz
925 Обновляет a операцией += с q.a
927 Ветка препроцессора — #if PROXYLOD_VOLUME_CONSTRAINT
928   Обновляет nvx операцией += с q.nvx
929   Обновляет nvy операцией += с q.nvy
930   Обновляет nvz операцией += с q.nvz
931   Обновляет dv операцией += с q.dv
935 Цикл — for (uint32 i = 0; i < NumAttributes; i++)
937   Обновляет BBtxx операцией += с q.g[i][0] * q.g[i][0]
938   Обновляет BBtyy операцией += с q.g[i][1] * q.g[i][1]
939   Обновляет BBtzz операцией += с q.g[i][2] * q.g[i][2]
941   Обновляет BBtxy операцией += с q.g[i][0] * q.g[i][1]
942   Обновляет BBtxz операцией += с q.g[i][0] * q.g[i][2]
943   Обновляет BBtyz операцией += с q.g[i][1] * q.g[i][2]
947 Цикл — for (int i = 0; i < NumAttributes; i++)
949   Обновляет Bdx операцией += с q.g[i][0] * q.d[i]
950   Обновляет Bdy операцией += с q.g[i][1] * q.d[i]
951   Обновляет Bdz операцией += с q.g[i][2] * q.d[i]
```

<a id="sym-178363"></a>

## ProxyLOD::TQuadricAttrOptimizer::Optimize

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODQuadric.h, строка 956 · function

```
bool ProxyLOD::TQuadricAttrOptimizer::Optimize(FVector & Point) const
```

AST с фрагментами · строки 956–1093

```
974 Вызывает checkSlow(a != 0.0)
977 Объявляет — double ia = 1.0 / a;
978 Объявляет — double Mxx = nxx - ia * BBtxx;
979 Объявляет — double Myy = nyy - ia * BBtyy;
980 Объявляет — double Mzz = nzz - ia * BBtzz;
982 Объявляет — double Mxy = nxy - ia * BBtxy;
983 Объявляет — double Mxz = nxz - ia * BBtxz;
984 Объявляет — double Myz = nyz - ia * BBtyz;
987 Объявляет — double aBddnx = ia * Bdx - dnx;
988 Объявляет — double aBddny = ia * Bdy - dny;
989 Объявляет — double aBddnz = ia * Bdz - dnz;
991 Ветка препроцессора — #if PROXYLOD_VOLUME_CONSTRAINT
993   Если (nvx*nvx + nvy*nvy + nvz*nvz > 1e-8)
1010     Объявляет — double det2_01_01 = Mxx * Myy - Mxy * Mxy;
1011     Объявляет — double det2_01_02 = Mxx * Myz - Mxz * Mxy;
1012     Объявляет — double det2_01_12 = Mxy * Myz - Mxz * Myy;
1013     Объявляет — double det2_01_03 = Mxx * nvy - nvx * Mxy;
1014     Объявляет — double det2_01_13 = Mxy * nvy - nvx * Myy;
1015     Объявляет — double det2_01_23 = Mxz * nvy - nvx * Myz;
1018     Объявляет — double iNvx = Mzz * det2_01_13 - Myz * det2_01_23 - nvz * det2_01_12;
1019     Объявляет — double iNvy = Mxz * det2_01_23 - Mzz * det2_01_03 + nvz * det2_01_02;
1020     Объявляет — double iNvz = Myz * det2_01_03 - Mxz * det2_01_13 - nvz * det2_01_01;
1022     Объявляет — double det = iNvx * nvx + iNvy * nvy + iNvz * nvz;
1024     Если (FMath::Abs(det) < 1e-8)
1026       Возвращает false
1029     Объявляет — double invDet = 1.0 / det;
1032     Объявляет — double det2_03_02 = Mxx * nvz - Mxz * nvx;
1033     Объявляет — double det2_03_12 = Mxy * nvz - Mxz * nvy;
1034     Объявляет — double det2_13_12 = Myy * nvz - Myz * nvy;
1036     Объявляет — double det2_03_03 = -nvx * nvx;
1037     Объявляет — double det2_03_13 = -nvx * nvy;
1038     Объявляет — double det2_03_23 = -nvx * nvz;
1040     Объявляет — double det2_13_13 = -nvy * nvy;
1041     Объявляет — double det2_13_23 = -nvy * nvz;
1044     Объявляет — double iMxx = Mzz * det2_13_13 - Myz * det2_13_23 - nvz * det2_13_12;
1045     Объявляет — double iMxy = Myz * det2_03_23 - Mzz * det2_03_13 + nvz * det2_03_12;
1046     Объявляет — double iMyy = Mzz * det2_03_03 - Mxz * det2_03_23 - nvz * det2_03_02;
1048     Объявляет — double iMxz = nvy * det2_01_23 - nvz * det2_01_13;
1049     Объявляет — double iMyz = nvz * det2_01_03 - nvx * det2_01_23;
1050     Объявляет — double iMzz = nvx * det2_01_13 - nvy * det2_01_03;
1052     Записывает в Point.X значение invDet * (aBddnx * iMxx + aBddny * iMxy + aBddnz * iMxz - iNvx * dv)
1053     Записывает в Point.Y значение invDet * (aBddnx * iMxy + aBddny * iMyy + aBddnz * iMyz - iNvy * dv)
1054     Записывает в Point.Z значение invDet * (aBddnx * iMxz + aBddny * iMyz + aBddnz * iMzz - iNvz * dv)
1056   Фрагмент с неоднозначным синтаксисом — else
1070 Объявляет — double iMxx = Myy * Mzz - Myz * Myz;
1071 Объявляет — double iMxy = Mxz * Myz - Mzz * Mxy;
1072 Объявляет — double iMxz = Mxy * Myz - Myy * Mxz;
1074 Объявляет — double det = Mxx * iMxx + Mxy * iMxy + Mxz * iMxz;
1076 Если (FMath::Abs(det) < 1e-8)
1078   Возвращает false
1081 Объявляет — double invDet = 1.0 / det;
1083 Объявляет — double iMyy = Mxx * Mzz - Mxz * Mxz;
1084 Объявляет — double iMyz = Mxy * Mxz - Mxx * Myz;
1085 Объявляет — double iMzz = Mxx * Myy - Mxy * Mxy;
1087 Записывает в Point.X значение invDet * (aBddnx * iMxx + aBddny * iMxy + aBddnz * iMxz)
1088 Записывает в Point.Y значение invDet * (aBddnx * iMxy + aBddny * iMyy + aBddnz * iMyz)
1089 Записывает в Point.Z значение invDet * (aBddnx * iMxz + aBddny * iMyz + aBddnz * iMzz)
1092 Возвращает true
```

<a id="sym-178364"></a>

## ProxyLOD::RasterizeTriangles

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODRasterizer.cpp, строка 18 · function

```
FRasterGrid::Ptr ProxyLOD::RasterizeTriangles(const FVertexDataMesh & TriangleMesh,const FTextureAtlasDesc & TextureAtlasDesc,const int32 Padding,const int32 SuperSampleCount)
```

AST · строки 18–215

```
21 Операция — typedef std::array<int32, 2> IntArray2;
25 Объявляет — const int32 SuperSamples = FMath::CeilToInt(FMath::Sqrt(float(SuperSampleCount)));
27 Объявляет — const FIntPoint& TextureSize = TextureAtlasDesc.Size;
29 Объявляет — const double Lx = TextureSize.X * SuperSamples;
30 Объявляет — const double Ly = TextureSize.Y * SuperSamples;
34 Объявляет — FRasterGrid::Ptr RasterGridPtr = FRasterGrid::Create(TextureSize.X * SuperSamples, TextureSize.Y * SuperSamples);
35 Объявляет — FIntPoint GridSize = RasterGridPtr->Size();
36 Объявляет — FRasterGrid& RasterGrid = *RasterGridPtr;
40 Объявляет — const double DeltaX = 1. / Lx;
41 Объявляет — const double DeltaY = 1. / Ly;
45 Объявляет — const auto& UVArray = TriangleMesh.UVs;
46 Объявляет — const auto& Indices = TriangleMesh.Indices;
47 Объявляет — const uint32 NumTriangles = Indices.Num() / 3;
49 Объявляет — TArray<float> TriangleAreaSqrArray;
50 Вызывает ResizeArray(TriangleAreaSqrArray, NumTriangles)
52 Вызывает Parallel_For(FIntRange(0, NumTriangles), [&TriangleMesh, &TriangleAreaSqrArray](const FIntRange& Range) { const auto& Position = TriangleMesh.Points; const auto& Indices = TriangleMesh.Indices; for (int32 i = Range.begin(), I = Range.end(); i < I; ++i) { int32 offset = i * 3; const FVector E10 = FVector(Position[Indices[offset + 1]] - Position[Indices[offset]]); const FVector E20 = FVector(Position[Indices[offset + 2]] - Position[Indices[offset]]); const FVector Wedge = FVector::CrossProduct(E10, E20); // This is really 4 * the area squared. TriangleAreaSqrArray[i] = Wedge.SizeSquared(); } })
73 Объявляет — TGrid<tbb::spin_mutex> MutexGrid(Lx, Ly);
75 Вызывает Parallel_For(FUIntRange(0, NumTriangles), [&](const FUIntRange& Range) { for (uint32 TriangleId = Range.begin(); TriangleId < Range.end(); ++TriangleId) { // Skip degenerate triangles. I think these were added by the UV // generation. const bool bDegenerate = (TriangleAreaSqrArray[TriangleId] < 1.e-6); if (bDegenerate) continue; // Get the vertices DTriangle2d TriangleUV; for (uint32 V = 0, Idx = 3 * TriangleId; V < 3; ++V) { uint32 VertexId = Indices[Idx + V]; TriangleUV[V] = { UVArray[VertexId][0], UVArray[VertexId][1] }; } // Compute the bounding box for this triangle in Texel space IntArray2 MinTexel; IntArray2 MaxTexel; { // Compute the Bounding Box for this triangle in UV space DVec2d MinUV; DVec2d MaxUV; ComputeBBox(TriangleUV, MinUV, MaxUV); // Convert to Texture space Bounding Box MinTexel[0] = FMath::FloorToInt(MinUV[0] * Lx) - Padding; MinTexel[1] = FMath::FloorToInt(MinUV[1] * Ly) - Padding; MaxTexel[0] = FMath::CeilToInt(MaxUV[0] * Lx) + Padding; MaxTexel[1] = FMath::CeilToInt(MaxUV[1] * Ly) + Padding; // Clip against the texture size MinTexel[0] = FMath::Max(MinTexel[0], 0); MinTexel[1] = FMath::Max(MinTexel[1], 0); MaxTexel[0] = FMath::Min(MaxTexel[0], GridSize.X); MaxTexel[1] = FMath::Min(MaxTexel[1], GridSize.Y); } // Iterate over the texel bbox for this triangle for (int32 i = MinTexel[0]; i < MaxTexel[0]; ++i) { for (int32 j = MinTexel[1]; j < MaxTexel[1]; ++j) { // The texel FRasterGrid::ValueType& TexelData = RasterGrid(i, j); // This texel has already been marked 'inside' a different triangle. // Implicit assumption: no triangles overlap. // NB: what about the case where an edge intersects the texel center? // then it would be 'inside' the two triangles. Currently the first one wins. if (TexelData.SignedDistance < 0.) continue; // This texel is [i, i+1) x [j, j+1) // The UV of this texel center const DVec2d TexelCenterUV = { DeltaX * (i + 0.5), DeltaY * (j + 0.5) }; //const DVec2d TexelCenterUV = { DeltaX * (i), DeltaY * (j) }; // Compute the Scaled Distances for a quick inside / outside test applied to the texel center. DArray3d ScaledDistances; ComputeScaledDistances(TriangleUV, TexelCenterUV, ScaledDistances); //ConvertScaledDistanceToBarycentric(TriangleUV, ScaledDistances); // This assumes the polygon was given in a counter clockwise orientation. // If the orientation were clockwise, these would all become <= instead. const bool bInside = (ScaledDistances[0] >= 0. && ScaledDistances[1] >= 0. && ScaledDistances[2] >= 0.); { // Only one thread is allowed to compute data for this texel at a time.. tbb::spin_mutex::scoped_lock(MutexGrid(i, j)); // verify that another thread hasn't already identified this texel as interior to a triangle. if (TexelData.SignedDistance < 0.) continue; if (bInside) { // Store interior information in the texel ConvertScaledDistanceToBarycentric(TriangleUV, ScaledDistances); TexelData.TriangleId = TriangleId; TexelData.SignedDistance = -1.; TexelData.BarycentricCoords = ScaledDistances; } else { // Outside the triangle, but we compute the signed distance and record triangle data // if this is the closest triangle so far DVec2d ClosestPointUV; // Point in UV space projected onto closest point on the triangle double DstSqr = std::numeric_limits<double>::max(); SqrDistanceToSegment(TriangleUV[0], TriangleUV[1], TexelCenterUV, ClosestPointUV, DstSqr); SqrDistanceToSegment(TriangleUV[1], TriangleUV[2], TexelCenterUV, ClosestPointUV, DstSqr); SqrDistanceToSegment(TriangleUV[2], TriangleUV[0], TexelCenterUV, ClosestPointUV, DstSqr); double Dst = FMath::Sqrt(DstSqr); // Are we closer than any previous triangle to this texel? // If so, update with info from this triangle. if (Dst < TexelData.SignedDistance) { // Compute the barycentric coords of the closest point on the triangle. // NB: at least one of the coords should be zero since the point lies on // the boundary of the triangle ComputeScaledDistances(TriangleUV, ClosestPointUV, ScaledDistances); ConvertScaledDistanceToBarycentric(TriangleUV, ScaledDistances); TexelData.TriangleId = TriangleId; TexelData.SignedDistance = Dst; TexelData.BarycentricCoords = ScaledDistances; } }// in vs out } // scope lock }// j }//i } // triangle })
214 Возвращает RasterGridPtr
```

<a id="sym-178365"></a>

## ProxyLOD::RasterizeTriangles::__anon25a0c2820102

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODRasterizer.cpp, строка 54 · function

```
ProxyLOD::RasterizeTriangles::__anon25a0c2820102(const FIntRange& Range)
```

Лямбда AST · строки 54–70

```
53 Захват лямбды — [&TriangleMesh, &TriangleAreaSqrArray]
55 Объявляет — const auto& Position = TriangleMesh.Points;
56 Объявляет — const auto& Indices = TriangleMesh.Indices;
58 Цикл — for (int32 i = Range.begin(), I = Range.end(); i < I; ++i)
60   Объявляет — int32 offset = i * 3;
61   Объявляет — const FVector E10 = FVector(Position[Indices[offset + 1]] - Position[Indices[offset]]);
62   Объявляет — const FVector E20 = FVector(Position[Indices[offset + 2]] - Position[Indices[offset]]);
64   Объявляет — const FVector Wedge = FVector::CrossProduct(E10, E20);
67   Записывает в TriangleAreaSqrArray[i] значение Wedge.SizeSquared()
```

<a id="sym-178366"></a>

## ProxyLOD::RasterizeTriangles::__anon25a0c2820202

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODRasterizer.cpp, строка 77 · function

```
ProxyLOD::RasterizeTriangles::__anon25a0c2820202(const FUIntRange& Range)
```

Лямбда AST · строки 77–212

```
76 Захват лямбды — [&]
78 Цикл — for (uint32 TriangleId = Range.begin(); TriangleId < Range.end(); ++TriangleId)
84   Объявляет — const bool bDegenerate = (TriangleAreaSqrArray[TriangleId] < 1.e-6);
85   Если (bDegenerate)
85     Переходит к следующей итерации — continue;
88   Объявляет — DTriangle2d TriangleUV;
89   Цикл — for (uint32 V = 0, Idx = 3 * TriangleId; V < 3; ++V)
91     Объявляет — uint32 VertexId = Indices[Idx + V];
92     Записывает в TriangleUV[V] значение { UVArray[VertexId][0], UVArray[VertexId][1] }
97   Объявляет — IntArray2 MinTexel;
98   Объявляет — IntArray2 MaxTexel;
103   Объявляет — DVec2d MinUV;
104   Объявляет — DVec2d MaxUV;
105   Вызывает ComputeBBox(TriangleUV, MinUV, MaxUV)
111   Записывает в MinTexel[0] значение FMath::FloorToInt(MinUV[0] * Lx) - Padding
111   Записывает в MinTexel[1] значение FMath::FloorToInt(MinUV[1] * Ly) - Padding
112   Записывает в MaxTexel[0] значение FMath::CeilToInt(MaxUV[0] * Lx) + Padding
112   Записывает в MaxTexel[1] значение FMath::CeilToInt(MaxUV[1] * Ly) + Padding
116   Записывает в MinTexel[0] значение FMath::Max(MinTexel[0], 0)
116   Записывает в MinTexel[1] значение FMath::Max(MinTexel[1], 0)
117   Записывает в MaxTexel[0] значение FMath::Min(MaxTexel[0], GridSize.X)
117   Записывает в MaxTexel[1] значение FMath::Min(MaxTexel[1], GridSize.Y)
124   Цикл — for (int32 i = MinTexel[0]; i < MaxTexel[0]; ++i)
126     Цикл — for (int32 j = MinTexel[1]; j < MaxTexel[1]; ++j)
132       Объявляет — FRasterGrid::ValueType& TexelData = RasterGrid(i, j);
139       Если (TexelData.SignedDistance < 0.)
139         Переходит к следующей итерации — continue;
144       Объявляет — const DVec2d TexelCenterUV = { DeltaX * (i + 0.5), DeltaY * (j + 0.5) };
148       Объявляет — DArray3d ScaledDistances;
149       Вызывает ComputeScaledDistances(TriangleUV, TexelCenterUV, ScaledDistances)
156       Объявляет — const bool bInside = (ScaledDistances[0] >= 0. && ScaledDistances[1] >= 0. && ScaledDistances[2] >= 0.);
161       Вызывает tbb::spin_mutex::scoped_lock(MutexGrid(i, j))
165       Если (TexelData.SignedDistance < 0.)
165         Переходит к следующей итерации — continue;
168       Если (bInside)
172         Вызывает ConvertScaledDistanceToBarycentric(TriangleUV, ScaledDistances)
174         Записывает в TexelData.TriangleId значение TriangleId
175         Записывает в TexelData.SignedDistance значение -1.
176         Записывает в TexelData.BarycentricCoords значение ScaledDistances
178       Иначе
183         Объявляет — DVec2d ClosestPointUV;
184         Объявляет — double DstSqr = std::numeric_limits<double>::max();
185         Вызывает SqrDistanceToSegment(TriangleUV[0], TriangleUV[1], TexelCenterUV, ClosestPointUV, DstSqr)
186         Вызывает SqrDistanceToSegment(TriangleUV[1], TriangleUV[2], TexelCenterUV, ClosestPointUV, DstSqr)
187         Вызывает SqrDistanceToSegment(TriangleUV[2], TriangleUV[0], TexelCenterUV, ClosestPointUV, DstSqr)
189         Объявляет — double Dst = FMath::Sqrt(DstSqr);
194         Если (Dst < TexelData.SignedDistance)
199           Вызывает ComputeScaledDistances(TriangleUV, ClosestPointUV, ScaledDistances)
200           Вызывает ConvertScaledDistanceToBarycentric(TriangleUV, ScaledDistances)
202           Записывает в TexelData.TriangleId значение TriangleId
203           Записывает в TexelData.SignedDistance значение Dst
204           Записывает в TexelData.BarycentricCoords значение ScaledDistances
```

<a id="sym-178367"></a>

## ProxyLOD::InterpolateWedgeColors

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODRasterizer.cpp, строка 217 · function

```
void ProxyLOD::InterpolateWedgeColors(const FMeshDescription & RawMesh,const ProxyLOD::FRasterGrid & DstUVGrid,FFlattenMaterial & OutMaterial)
```

AST · строки 217–252

```
219 Объявляет — TArray<FColor>& ColorBuffer = OutMaterial.GetPropertySamples(EFlattenMaterialProperties::Diffuse);
220 Объявляет — FIntPoint Size = OutMaterial.GetPropertySize(EFlattenMaterialProperties::Diffuse);
221 Вызывает ResizeArray(ColorBuffer, Size.X * Size.Y)
223 Объявляет — TArrayView<const FVector4f> VertexInstanceColors = FStaticMeshConstAttributes(RawMesh).GetVertexInstanceColors().GetRawArray();
225 Цикл — for (int j = 0; j < Size.Y; ++j)
227   Цикл — for (int i = 0; i < Size.X; ++i)
229     Объявляет — const auto& Data = DstUVGrid(i, j);
230     Объявляет — int32 TriangleId = Data.TriangleId;
232     Если (TriangleId > -1 || Data.SignedDistance < 0.)
234       Объявляет — const auto& BarycentericCoords = Data.BarycentricCoords;
236       Объявляет — const FVertexInstanceID Indexes[3] = { FVertexInstanceID(TriangleId * 3), FVertexInstanceID(TriangleId * 3 + 1), FVertexInstanceID(TriangleId * 3 + 2) };
237       Объявляет — FLinearColor ColorSamples[3];
238       Записывает в ColorSamples[0] значение FLinearColor(VertexInstanceColors[Indexes[0]])
239       Записывает в ColorSamples[1] значение FLinearColor(VertexInstanceColors[Indexes[1]])
240       Записывает в ColorSamples[2] значение FLinearColor(VertexInstanceColors[Indexes[2]])
241       Объявляет — FLinearColor AvgColor = ProxyLOD::InterpolateVertexData(BarycentericCoords, ColorSamples);
243       Записывает в ColorBuffer[i + j * Size.X] значение AvgColor.ToFColor(true)
245     Иначе
247       Записывает в ColorBuffer[i + j * Size.X] значение FColor(0, 0, 0)
```

<a id="sym-178368"></a>

## ProxyLOD::DebugVertexAndTextureColors

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODRasterizer.cpp, строка 254 · function

```
void ProxyLOD::DebugVertexAndTextureColors(FMeshDescription & RawMesh,const ProxyLOD::FRasterGrid & DstUVGrid,FFlattenMaterial & OutMaterial)
```

AST · строки 254–261

```
258 Вызывает AddWedgeColors(RawMesh)
260 Вызывает InterpolateWedgeColors(RawMesh, DstUVGrid, OutMaterial)
```

<a id="sym-178369"></a>

## ProxyLOD::TDilateGrid

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODRasterizer.cpp, строка 269 · function

```
bool ProxyLOD::TDilateGrid(GridOrWrapperType & RasterGrid,TGrid<int32> & TopologyGrid)
```

AST · строки 269–575

```
271 Вызывает checkSlow(TopologyGrid.Size() == RasterGrid.Size())
273 Операция — typedef typename GridOrWrapperType::ValueType ValueType;
275 Объявляет — const FIntPoint Size = RasterGrid.Size();
276 Объявляет — const int32 TexelCount = Size.X * Size.Y;
280 Объявляет — int32 FullCount = Parallel_Reduce(FIntRange(0, TexelCount), 0, [&TopologyGrid](const FIntRange& Range, const int32& InSum)->int32 { const int32* TopologyData = TopologyGrid.GetData(); int32 LocalSum = 0; for (int32 r = Range.begin(), R = Range.end(); r < R; ++r) { LocalSum += TopologyData[r]; } return LocalSum + InSum; }, [](int32 SumA, int32 SumB)->int32 { return SumA + SumB; });
297 Объявляет — int32 InActiveCount = TexelCount - FullCount;
300 Если (InActiveCount == 0)
300   Возвращает false
305 Объявляет — TGrid<int32> IterationGrid(Size.X, Size.Y);
308 Вызывает Parallel_For(FIntRange(0, Size.X * Size.Y), [&TopologyGrid, &IterationGrid](const FIntRange& Range) { const int32* TopologyData = TopologyGrid.GetData(); int32* IterationData = IterationGrid.GetData(); for (int32 i = Range.begin(), I = Range.end(); i < I; ++i) { IterationData[i] = TopologyData[i]; } })
321 Объявляет — const auto& DotColor = [](const int32(&Mask)[4], const ValueType(&Samples)[4])->ValueType { ValueType Result = float(Mask[0]) * Samples[0] + float(Mask[1]) * Samples[1] + float(Mask[2]) * Samples[2] + float(Mask[3]) * Samples[3]; return Result; };
329 Вызывает Parallel_For(FIntRange2d(1, Size.X - 1, 1, Size.Y - 1), [&IterationGrid, &TopologyGrid, &RasterGrid, &DotColor](const FIntRange2d& Range) { for (int i = Range.rows().begin(), I = Range.rows().end(); i < I; ++i) { for (int j = Range.cols().begin(), J = Range.cols().end(); j < J; ++j) { if (IterationGrid(i, j) == 0) { // probe all the neighbors const int32 Mask[4] = { IterationGrid(i - 1, j), IterationGrid(i + 1, j), IterationGrid(i, j - 1), IterationGrid(i, j + 1) }; const int32 Weight = Mask[0] + Mask[1] + Mask[2] + Mask[3]; if (Weight != 0) { const ValueType ValueSamples[4] = { RasterGrid(i - 1, j), RasterGrid(i + 1, j), RasterGrid(i, j - 1), RasterGrid(i, j + 1) }; const ValueType AverageValue = DotColor(Mask, ValueSamples) / float(Weight); RasterGrid(i, j) = AverageValue; // mark this texel as occupied for the next iteration of dilate() TopologyGrid(i, j) = 1; } } } } })
361 Вызывает Parallel_For(FIntRange(1, Size.X - 1), [&IterationGrid, &TopologyGrid, &RasterGrid, &DotColor](const FIntRange& Range) { { // do the top const int32 j = 0; for (int32 i = Range.begin(), I = Range.end(); i < I; ++i) { if (IterationGrid(i, j) == 0) { // probe all the neighbors const int32 Mask[4] = { IterationGrid(i - 1, j), IterationGrid(i + 1, j), 0, IterationGrid(i, j + 1) }; const int32 Weight = Mask[0] + Mask[1] + Mask[2] + Mask[3]; if (Weight != 0) { const ValueType ValueSamples[4] = { RasterGrid(i - 1, j), RasterGrid(i + 1, j), ValueType(ForceInitToZero), RasterGrid(i, j + 1) }; const ValueType AverageValue = DotColor(Mask, ValueSamples) / float(Weight); RasterGrid(i, j) = AverageValue; // mark this texel as occupied for the next iteration of dilate() TopologyGrid(i, j) = 1; } } } } })
392 Вызывает Parallel_For(FIntRange(1, Size.X - 1), [&IterationGrid, &TopologyGrid, &RasterGrid, &Size, &DotColor](const FIntRange& Range) { { // do the bottom const int32 j = Size.Y - 1; for (int32 i = Range.begin(), I = Range.end(); i < I; ++i) { // this is an empty cell ValueType Result(ForceInitToZero); if (IterationGrid(i, j) == 0) { // probe all the neighbors const int32 Mask[4] = { IterationGrid(i - 1, j), IterationGrid(i + 1, j), IterationGrid(i, j - 1), 0 }; const int32 Weight = Mask[0] + Mask[1] + Mask[2] + Mask[3]; if (Weight != 0) { const ValueType ValueSamples[4] = { RasterGrid(i - 1, j), RasterGrid(i + 1, j), RasterGrid(i, j - 1), ValueType(ForceInitToZero) }; const ValueType AverageValue = DotColor(Mask, ValueSamples) / float(Weight); RasterGrid(i, j) = AverageValue; // mark this texel as occupied for the next iteration of dilate() TopologyGrid(i, j) = 1; } } } } })
426 Вызывает Parallel_For(FIntRange(1, Size.Y - 1), [&IterationGrid, &TopologyGrid, &RasterGrid, &DotColor](const FIntRange& Range) { { // do the left side const int32 i = 0; for (int32 j = Range.begin(), J = Range.end(); j < J; ++j) { if (IterationGrid(i, j) == 0) { // probe all the neighbors const int32 Mask[4] = { 0, IterationGrid(i + 1, j), IterationGrid(i, j - 1), IterationGrid(i, j + 1) }; const int32 Weight = Mask[0] + Mask[1] + Mask[2] + Mask[3]; if (Weight != 0) { const ValueType ValueSamples[4] = { ValueType(ForceInitToZero), RasterGrid(i + 1, j), RasterGrid(i, j - 1), RasterGrid(i, j + 1) }; const ValueType AverageValue = DotColor(Mask, ValueSamples) / float(Weight); RasterGrid(i, j) = AverageValue; // mark this texel as occupied for the next iteration of dilate() TopologyGrid(i, j) = 1; } } } } })
457 Вызывает Parallel_For(FIntRange(1, Size.Y - 1), [&IterationGrid, &TopologyGrid, &RasterGrid, &Size, &DotColor](const FIntRange& Range) { { // do the right side const int32 i = Size.X - 1; for (int32 j = Range.begin(), J = Range.end(); j < J; ++j) { if (IterationGrid(i, j) == 0) { // probe all the neighbors const int32 Mask[4] = { IterationGrid(i - 1, j), 0, IterationGrid(i, j - 1), IterationGrid(i, j + 1) }; const int32 Weight = Mask[0] + Mask[1] + Mask[2] + Mask[3]; if (Weight != 0) { const ValueType ValueSamples[4] = { RasterGrid(i - 1, j), ValueType(ForceInitToZero), RasterGrid(i, j - 1), RasterGrid(i, j + 1) }; const ValueType AverageValue = DotColor(Mask, ValueSamples) / float(Weight); RasterGrid(i, j) = AverageValue; // mark this texel as occupied for the next iteration of dilate() TopologyGrid(i, j) = 1; } } } } })
490 Объявляет — int32 i = 0;
491 Объявляет — int32 j = 0;
493 Если (IterationGrid(i, j) == 0)
495   Объявляет — const int32 Mask[4] = { 0, IterationGrid(i + 1, j) , 0, IterationGrid(i, j + 1) };
496   Объявляет — const int32 Weight = Mask[0] + Mask[1] + Mask[2] + Mask[3];
498   Если (Weight != 0)
500     Объявляет — const ValueType ValueSamples[4] = { ValueType(ForceInitToZero), RasterGrid(i + 1, j), ValueType(ForceInitToZero), RasterGrid(i, j + 1) };
501     Объявляет — const ValueType AverageValue = DotColor(Mask, ValueSamples) / float(Weight);
503     Записывает в RasterGrid(i, j) значение AverageValue
506     Записывает в TopologyGrid(i, j) значение 1
510 Записывает в i значение Size.X - 1
511 Записывает в j значение 0
513 Если (IterationGrid(i, j) == 0)
516   Объявляет — const int32 Mask[4] = { IterationGrid(i - 1, j), 0, 0, IterationGrid(i, j + 1) };
517   Объявляет — const int32 Weight = Mask[0] + Mask[1] + Mask[2] + Mask[3];
519   Если (Weight != 0)
521     Объявляет — const ValueType ValueSamples[4] = { RasterGrid(i - 1, j), ValueType(ForceInitToZero), ValueType(ForceInitToZero), RasterGrid(i, j + 1) };
522     Объявляет — const ValueType AverageValue = DotColor(Mask, ValueSamples) / float(Weight);
524     Записывает в RasterGrid(i, j) значение AverageValue
527     Записывает в TopologyGrid(i, j) значение 1
531 Записывает в i значение Size.X - 1
532 Записывает в j значение Size.Y - 1
534 Если (IterationGrid(i, j) == 0)
537   Объявляет — const int32 Mask[4] = { IterationGrid(i - 1, j), 0, IterationGrid(i, j - 1), 0 };
538   Объявляет — const int32 Weight = Mask[0] + Mask[1] + Mask[2] + Mask[3];
540   Если (Weight != 0)
542     Объявляет — const ValueType ValueSamples[4] = { RasterGrid(i - 1, j), ValueType(ForceInitToZero), RasterGrid(i, j - 1), ValueType(ForceInitToZero) };
543     Объявляет — const ValueType AverageValue = DotColor(Mask, ValueSamples) / float(Weight);
545     Записывает в RasterGrid(i, j) значение AverageValue
548     Записывает в TopologyGrid(i, j) значение 1
552 Записывает в i значение 0
553 Записывает в j значение Size.Y - 1
554 Если (IterationGrid(i, j) == 0)
557   Объявляет — const int32 Mask[4] = { 0, IterationGrid(i + 1, j), IterationGrid(i, j - 1), 0 };
558   Объявляет — const int32 Weight = Mask[0] + Mask[1] + Mask[2] + Mask[3];
560   Если (Weight != 0)
562     Объявляет — const ValueType ValueSamples[4] = { ValueType(ForceInitToZero), RasterGrid(i + 1, j), RasterGrid(i, j - 1), ValueType(ForceInitToZero) };
563     Объявляет — const ValueType AverageValue = DotColor(Mask, ValueSamples) / float(Weight);
565     Записывает в RasterGrid(i, j) значение AverageValue
568     Записывает в TopologyGrid(i, j) значение 1
574 Возвращает true
```

<a id="sym-178370"></a>

## ProxyLOD::TDilateGrid::__anon25a0c2820302

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODRasterizer.cpp, строка 282 · function

```
int32 ProxyLOD::TDilateGrid::__anon25a0c2820302(const FIntRange& Range, const int32& InSum)
```

Лямбда AST · строки 282–291

```
281 Захват лямбды — [&TopologyGrid]
283 Объявляет — const int32* TopologyData = TopologyGrid.GetData();
284 Объявляет — int32 LocalSum = 0;
285 Цикл — for (int32 r = Range.begin(), R = Range.end(); r < R; ++r)
287   Обновляет LocalSum операцией += с TopologyData[r]
290 Возвращает LocalSum + InSum
```

<a id="sym-178371"></a>

## ProxyLOD::TDilateGrid::__anon25a0c2820402

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODRasterizer.cpp, строка 293 · function

```
int32 ProxyLOD::TDilateGrid::__anon25a0c2820402(int32 SumA, int32 SumB)
```

Лямбда AST · строки 293–295

```
292 Захват лямбды — []
294 Возвращает SumA + SumB
```

<a id="sym-178372"></a>

## ProxyLOD::TDilateGrid::__anon25a0c2820502

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODRasterizer.cpp, строка 310 · function

```
ProxyLOD::TDilateGrid::__anon25a0c2820502(const FIntRange& Range)
```

Лямбда AST · строки 310–319

```
309 Захват лямбды — [&TopologyGrid, &IterationGrid]
311 Объявляет — const int32* TopologyData = TopologyGrid.GetData();
312 Объявляет — int32* IterationData = IterationGrid.GetData();
314 Цикл — for (int32 i = Range.begin(), I = Range.end(); i < I; ++i)
316   Записывает в IterationData[i] значение TopologyData[i]
```

<a id="sym-178373"></a>

## ProxyLOD::TDilateGrid::__anon25a0c2820602

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODRasterizer.cpp, строка 322 · function

```
ValueType ProxyLOD::TDilateGrid::__anon25a0c2820602(const int32(&Mask)[4], const ValueType(&Samples)[4])
```

Лямбда AST · строки 322–325

```
321 Захват лямбды — []
323 Объявляет — ValueType Result = float(Mask[0]) * Samples[0] + float(Mask[1]) * Samples[1] + float(Mask[2]) * Samples[2] + float(Mask[3]) * Samples[3];
324 Возвращает Result
```

<a id="sym-178374"></a>

## ProxyLOD::TDilateGrid::__anon25a0c2820702

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODRasterizer.cpp, строка 331 · function

```
ProxyLOD::TDilateGrid::__anon25a0c2820702(const FIntRange2d& Range)
```

Лямбда AST · строки 331–358

```
330 Захват лямбды — [&IterationGrid, &TopologyGrid, &RasterGrid, &DotColor]
333 Цикл — for (int i = Range.rows().begin(), I = Range.rows().end(); i < I; ++i)
335   Цикл — for (int j = Range.cols().begin(), J = Range.cols().end(); j < J; ++j)
339     Если (IterationGrid(i, j) == 0)
342       Объявляет — const int32 Mask[4] = { IterationGrid(i - 1, j), IterationGrid(i + 1, j), IterationGrid(i, j - 1), IterationGrid(i, j + 1) };
343       Объявляет — const int32 Weight = Mask[0] + Mask[1] + Mask[2] + Mask[3];
345       Если (Weight != 0)
347         Объявляет — const ValueType ValueSamples[4] = { RasterGrid(i - 1, j), RasterGrid(i + 1, j), RasterGrid(i, j - 1), RasterGrid(i, j + 1) };
348         Объявляет — const ValueType AverageValue = DotColor(Mask, ValueSamples) / float(Weight);
350         Записывает в RasterGrid(i, j) значение AverageValue
353         Записывает в TopologyGrid(i, j) значение 1
```

<a id="sym-178375"></a>

## ProxyLOD::TDilateGrid::__anon25a0c2820802

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODRasterizer.cpp, строка 363 · function

```
ProxyLOD::TDilateGrid::__anon25a0c2820802(const FIntRange& Range)
```

Лямбда AST · строки 363–390

```
362 Захват лямбды — [&IterationGrid, &TopologyGrid, &RasterGrid, &DotColor]
366 Объявляет — const int32 j = 0;
368 Цикл — for (int32 i = Range.begin(), I = Range.end(); i < I; ++i)
371   Если (IterationGrid(i, j) == 0)
374     Объявляет — const int32 Mask[4] = { IterationGrid(i - 1, j), IterationGrid(i + 1, j), 0, IterationGrid(i, j + 1) };
375     Объявляет — const int32 Weight = Mask[0] + Mask[1] + Mask[2] + Mask[3];
377     Если (Weight != 0)
379       Объявляет — const ValueType ValueSamples[4] = { RasterGrid(i - 1, j), RasterGrid(i + 1, j), ValueType(ForceInitToZero), RasterGrid(i, j + 1) };
380       Объявляет — const ValueType AverageValue = DotColor(Mask, ValueSamples) / float(Weight);
382       Записывает в RasterGrid(i, j) значение AverageValue
385       Записывает в TopologyGrid(i, j) значение 1
```

<a id="sym-178376"></a>

## ProxyLOD::TDilateGrid::__anon25a0c2820902

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODRasterizer.cpp, строка 394 · function

```
ProxyLOD::TDilateGrid::__anon25a0c2820902(const FIntRange& Range)
```

Лямбда AST · строки 394–423

```
393 Захват лямбды — [&IterationGrid, &TopologyGrid, &RasterGrid, &Size, &DotColor]
397 Объявляет — const int32 j = Size.Y - 1;
399 Цикл — for (int32 i = Range.begin(), I = Range.end(); i < I; ++i)
403   Объявляет — ValueType Result(ForceInitToZero);
404   Если (IterationGrid(i, j) == 0)
407     Объявляет — const int32 Mask[4] = { IterationGrid(i - 1, j), IterationGrid(i + 1, j), IterationGrid(i, j - 1), 0 };
408     Объявляет — const int32 Weight = Mask[0] + Mask[1] + Mask[2] + Mask[3];
410     Если (Weight != 0)
412       Объявляет — const ValueType ValueSamples[4] = { RasterGrid(i - 1, j), RasterGrid(i + 1, j), RasterGrid(i, j - 1), ValueType(ForceInitToZero) };
413       Объявляет — const ValueType AverageValue = DotColor(Mask, ValueSamples) / float(Weight);
415       Записывает в RasterGrid(i, j) значение AverageValue
418       Записывает в TopologyGrid(i, j) значение 1
```

<a id="sym-178377"></a>

## ProxyLOD::TDilateGrid::__anon25a0c2820a02

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODRasterizer.cpp, строка 428 · function

```
ProxyLOD::TDilateGrid::__anon25a0c2820a02(const FIntRange& Range)
```

Лямбда AST · строки 428–456

```
427 Захват лямбды — [&IterationGrid, &TopologyGrid, &RasterGrid, &DotColor]
432 Объявляет — const int32 i = 0;
433 Цикл — for (int32 j = Range.begin(), J = Range.end(); j < J; ++j)
435   Если (IterationGrid(i, j) == 0)
438     Объявляет — const int32 Mask[4] = { 0, IterationGrid(i + 1, j), IterationGrid(i, j - 1), IterationGrid(i, j + 1) };
439     Объявляет — const int32 Weight = Mask[0] + Mask[1] + Mask[2] + Mask[3];
441     Если (Weight != 0)
443       Объявляет — const ValueType ValueSamples[4] = { ValueType(ForceInitToZero), RasterGrid(i + 1, j), RasterGrid(i, j - 1), RasterGrid(i, j + 1) };
444       Объявляет — const ValueType AverageValue = DotColor(Mask, ValueSamples) / float(Weight);
446       Записывает в RasterGrid(i, j) значение AverageValue
449       Записывает в TopologyGrid(i, j) значение 1
```

<a id="sym-178378"></a>

## ProxyLOD::TDilateGrid::__anon25a0c2820b02

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODRasterizer.cpp, строка 459 · function

```
ProxyLOD::TDilateGrid::__anon25a0c2820b02(const FIntRange& Range)
```

Лямбда AST · строки 459–485

```
458 Захват лямбды — [&IterationGrid, &TopologyGrid, &RasterGrid, &Size, &DotColor]
462 Объявляет — const int32 i = Size.X - 1;
463 Цикл — for (int32 j = Range.begin(), J = Range.end(); j < J; ++j)
465   Если (IterationGrid(i, j) == 0)
468     Объявляет — const int32 Mask[4] = { IterationGrid(i - 1, j), 0, IterationGrid(i, j - 1), IterationGrid(i, j + 1) };
469     Объявляет — const int32 Weight = Mask[0] + Mask[1] + Mask[2] + Mask[3];
471     Если (Weight != 0)
473       Объявляет — const ValueType ValueSamples[4] = { RasterGrid(i - 1, j), ValueType(ForceInitToZero), RasterGrid(i, j - 1), RasterGrid(i, j + 1) };
474       Объявляет — const ValueType AverageValue = DotColor(Mask, ValueSamples) / float(Weight);
476       Записывает в RasterGrid(i, j) значение AverageValue
479       Записывает в TopologyGrid(i, j) значение 1
```

<a id="sym-178379"></a>

## ProxyLOD::DilateGrid

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODRasterizer.cpp, строка 578 · function

```
bool ProxyLOD::DilateGrid(FLinearColorGrid & RasterGrid,TGrid<int32> & TopologyGrid)
```

Возвращает результат TDilateGrid с аргументами RasterGrid, TopologyGrid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–581

```
580 Возвращает TDilateGrid(RasterGrid, TopologyGrid)
```

<a id="sym-178380"></a>

## ProxyLOD::FRasterizerData::FRasterizerData

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODRasterizer.h, строка 50 · function

```
ProxyLOD::FRasterizerData::FRasterizerData()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-178381"></a>

## ProxyLOD::FRasterizerData::FRasterizerData

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODRasterizer.h, строка 52 · function

```
ProxyLOD::FRasterizerData::FRasterizerData(const FRasterizerData & other)
```

AST · строки 52–57

```
52 Инициализирует — : SignedDistance(other.SignedDistance), TriangleId(other.TriangleId)
56 Записывает в BarycentricCoords значение other.BarycentricCoords
```

<a id="sym-178382"></a>

## ProxyLOD::RasterizeTriangles

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODRasterizer.h, строка 94 · prototype

```
FRasterGrid::Ptr ProxyLOD::RasterizeTriangles(const FVertexDataMesh & TriangleMesh,const FTextureAtlasDesc & TextureAtlasDesc,const int32 Padding,const int32 SuperSampleCount=1)
```

[Разбор связанной реализации](symbols-0179.md#sym-178364)

Комментарий исходника

```
Raterize the UVs from the input TriangleMesh into a 2d grid.
The cells of the resulting grid may be put in correspondence with texels
in a texture.

@param TriangleMesh      Mesh with well defined UVs ( TriangleMesh.UVs )
@param TextureAtlasDesc  A description of the texture atlas used in the proxylod pipeline
                         Primarily used to define the shape (IMax, JMax) of the resulting 2d Grid.
@param Padding           In grid cells.  The bounding box for a UV triangle can be padded when 
                         rasterizing the triangle into the 2d grid.
@param SuperSampleCount  Scales the TextureAtlas.Size to produce the RasterGrid.Size().
                         E.g. if   TextureAtlas.Size = 10,10 and SuperSampleCount = 4
                              then RasterGid.Size() = 20,20 

@return Two-Dimensional grid of FRasterizerData used to map grid cells to mesh triangles and UV-barycenteric coords within the triangle.
```

<a id="sym-178383"></a>

## ProxyLOD::DebugVertexAndTextureColors

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODRasterizer.h, строка 109 · prototype

```
void ProxyLOD::DebugVertexAndTextureColors(FMeshDescription & InOutRawMesh,const ProxyLOD::FRasterGrid & InUVGrid,FFlattenMaterial & OutMaterial)
```

[Разбор связанной реализации](symbols-0179.md#sym-178368)

Комментарий исходника

```
A Debug function that adds wedge colors to the input RawMesh and uses the texel map for the UVs of that RawMesh 
to make a material that holds the Barycentric-averaged vertex colors at each texel.
It is assumed that UVGrid is the restult of rasterizing the UV triangles of the raw mesh.

 @param InOutRawMesh  Mesh with UVs - on return, wedge colors will have been added to the mesh
 @param InUVGrid      Rasterization of the UV triangles of the InOutGrid.
 @param OutMaterial   Material that, on return has the Barycenteric-averaged vertex colors.
```

<a id="sym-178384"></a>

## ProxyLOD::DilateGrid

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODRasterizer.h, строка 134 · prototype

```
bool ProxyLOD::DilateGrid(FLinearColorGrid & InOutRasterGrid,TGrid<int32> & InOutTopologyGrid)
```

[Разбор связанной реализации](symbols-0179.md#sym-178379)

Комментарий исходника

```
This function performs a single step of color dilation, where previously marked "valid" cells in the input
RasterGrid allow their values to spread to neighboring, "invalid" cells.

On return, previously invalid cells that had at least one valid neighbor will be filled with
the average value of valid neighbors and the Topology grid will be updated to indicate the new (valid)
state of such cells.
 TopologyGrid(i, j) .ne. 0 then RasterGrid(i, j) is assumed to have a valid value.

NB:  @param InOutToplogyGrid must have the same shape as @param InOutRasterGrid

@param InOutRasterGrid     A 2d grid of linear colors, with valid values in a subset of grid cells.
                          
@param InOutTopologyGrid   Grid that implicitly labels RasterGrid cells as valid or invalid.


@return Bool value indicating if any grid cells were actually updated during the Dilate
```

<a id="sym-178385"></a>

## ProxyLOD::FQuadricMeshSimplifier::FQuadricMeshSimplifier

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 17 · function

```
ProxyLOD::FQuadricMeshSimplifier::FQuadricMeshSimplifier(const MeshVertType * Verts,uint32 NumVerts,const uint32 * Indexes,uint32 NumIndexes,float CoAlignmentLimit)
```

Границы Ctags · строки 17–142

```
28 Записывает в vertFlagLock значение 0
29 Записывает в triFlagLock значение 0
31 Цикл — for (uint32 i = 0; i < NumAttributes; i++)
33   Записывает в attributeWeights[i] значение 1.0f
36 Записывает в sVerts значение new SimpVertType[numSVerts]
37 Записывает в sTris значение new SimpTriType[numSTris]
41 Вызывает quadricCache.RegisterCache(sVerts, sTris)
45 Вызывает Parallel_For(FIntRange(0, NumVerts), [&Verts, this](const FIntRange& Range) { for (int32 i = Range.begin(), I = Range.end(); i < I; ++i) { sVerts[i].vert = Verts[i]; } })
55 Вызывает Parallel_For(FIntRange(0, numSTris), [&Indexes, this](const FIntRange& Range) { for (int32 i = Range.begin(), I = Range.end(); i < I; ++i) { for (int j = 0; j < 3; j++) { sTris[i].verts[j] = &sVerts[Indexes[3 * i + j]]; } } })
71 Цикл — for (int32 i = 0; i < numSTris; ++i)
73   Цикл — for (int32 j = 0; j < 3; ++j)
75     Вызывает sTris[i].verts[j]->adjTris.Add(&sTris[i])
84 Вызывает GroupVerts()
88 Объявляет — int maxEdgeSize = FMath::Min(3 * numSTris, 3 * numSVerts - 6);
89 Вызывает edges.Empty(maxEdgeSize)
90 Цикл — for (int i = 0; i < numSVerts; i++)
92   Вызывает InitVert(&sVerts[i])
97 Если (edges.Num() > maxEdgeSize)
99   Вызывает Parallel_For(FIntRange(0, edges.Num()), [this](const FIntRange& Range) { for (int32 i = Range.begin(), I = Range.end(); i < I; ++i) { SimpEdgeType& edge = edges[i]; edge.next = &edge; edge.prev = &edge; } })
110 Объявляет — FTaskGroup TaskGroup;
112 Вызывает TaskGroup.Run([&, this] { GroupEdges(); })
117 Вызывает TaskGroup.RunAndWait([&, this] { this->edgeHash.Resize(this->edges.Num()); { TArray<int32> HashValues; ResizeArray(HashValues, this->edges.Num()); Parallel_For(FIntRange(0, this->edges.Num()), [&HashValues, this](const FIntRange& Range) { for (int32 i = Range.begin(), I = Range.end(); i < I; ++i) { HashValues[i] = HashEdge(this->edges[i].v0, this->edges[i].v1); } }); for (int i = 0; i < this->edges.Num(); i++) { this->edgeHash.Add(HashValues[i], i); } } this->edgeHeap.Resize(this->edges.Num(), this->edges.Num()); })
```

<a id="sym-178386"></a>

## ProxyLOD::FQuadricMeshSimplifier::FQuadricMeshSimplifier::__anonc338ba4b0102

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 46 · function

```
ProxyLOD::FQuadricMeshSimplifier::FQuadricMeshSimplifier::__anonc338ba4b0102(const FIntRange& Range)
```

Лямбда AST · строки 46–51

```
45 Захват лямбды — [&Verts, this]
47 Цикл — for (int32 i = Range.begin(), I = Range.end(); i < I; ++i)
49   Записывает в sVerts[i].vert значение Verts[i]
```

<a id="sym-178387"></a>

## ProxyLOD::FQuadricMeshSimplifier::FQuadricMeshSimplifier::__anonc338ba4b0202

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 56 · function

```
ProxyLOD::FQuadricMeshSimplifier::FQuadricMeshSimplifier::__anonc338ba4b0202(const FIntRange& Range)
```

Лямбда AST · строки 56–64

```
55 Захват лямбды — [&Indexes, this]
57 Цикл — for (int32 i = Range.begin(), I = Range.end(); i < I; ++i)
59   Цикл — for (int j = 0; j < 3; j++)
61     Записывает в sTris[i].verts[j] значение &sVerts[Indexes[3 * i + j]]
```

<a id="sym-178388"></a>

## ProxyLOD::FQuadricMeshSimplifier::FQuadricMeshSimplifier::__anonc338ba4b0302

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 100 · function

```
ProxyLOD::FQuadricMeshSimplifier::FQuadricMeshSimplifier::__anonc338ba4b0302(const FIntRange& Range)
```

Лямбда AST · строки 100–107

```
99 Захват лямбды — [this]
101 Цикл — for (int32 i = Range.begin(), I = Range.end(); i < I; ++i)
103   Объявляет — SimpEdgeType& edge = edges[i];
104   Записывает в edge.next значение &edge
105   Записывает в edge.prev значение &edge
```

<a id="sym-178389"></a>

## ProxyLOD::FQuadricMeshSimplifier::FQuadricMeshSimplifier::__anonc338ba4b0402

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 113 · function

```
ProxyLOD::FQuadricMeshSimplifier::FQuadricMeshSimplifier::__anonc338ba4b0402
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [&, this]
114 Вызывает GroupEdges()
```

<a id="sym-178390"></a>

## ProxyLOD::FQuadricMeshSimplifier::FQuadricMeshSimplifier::__anonc338ba4b0502

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 118 · function

```
ProxyLOD::FQuadricMeshSimplifier::FQuadricMeshSimplifier::__anonc338ba4b0502
```

Лямбда AST · строки 118–140

```
117 Захват лямбды — [&, this]
119 Вызывает this->edgeHash.Resize(this->edges.Num())
121 Объявляет — TArray<int32> HashValues;
122 Вызывает ResizeArray(HashValues, this->edges.Num())
124 Вызывает Parallel_For(FIntRange(0, this->edges.Num()), [&HashValues, this](const FIntRange& Range) { for (int32 i = Range.begin(), I = Range.end(); i < I; ++i) { HashValues[i] = HashEdge(this->edges[i].v0, this->edges[i].v1); } })
133 Цикл — for (int i = 0; i < this->edges.Num(); i++)
135   Вызывает this->edgeHash.Add(HashValues[i], i)
139 Вызывает this->edgeHeap.Resize(this->edges.Num(), this->edges.Num())
```

<a id="sym-178391"></a>

## ProxyLOD::FQuadricMeshSimplifier::FQuadricMeshSimplifier::__anonc338ba4b0502::__anonc338ba4b0602

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 126 · function

```
ProxyLOD::FQuadricMeshSimplifier::FQuadricMeshSimplifier::__anonc338ba4b0502::__anonc338ba4b0602(const FIntRange& Range)
```

Лямбда AST · строки 126–131

```
125 Захват лямбды — [&HashValues, this]
127 Цикл — for (int32 i = Range.begin(), I = Range.end(); i < I; ++i)
129   Записывает в HashValues[i] значение HashEdge(this->edges[i].v0, this->edges[i].v1)
```

<a id="sym-178392"></a>

## ProxyLOD::FQuadricMeshSimplifier::~FQuadricMeshSimplifier

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 146 · function

```
ProxyLOD::FQuadricMeshSimplifier::~FQuadricMeshSimplifier()
```

Границы Ctags · строки 146–150

```
148 Операция — delete[] sVerts
149 Операция — delete[] sTris
```

<a id="sym-178393"></a>

## ProxyLOD::FQuadricMeshSimplifier::SetAttributeWeights

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 153 · function

```
void ProxyLOD::FQuadricMeshSimplifier::SetAttributeWeights(const float * weights)
```

Границы Ctags · строки 153–159

```
155 Цикл — for (uint32 i = 0; i < NumAttributes; i++)
157   Записывает в attributeWeights[i] значение weights[i]
```

<a id="sym-178394"></a>

## ProxyLOD::FQuadricMeshSimplifier::SetBoundaryLocked

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 163 · function

```
void ProxyLOD::FQuadricMeshSimplifier::SetBoundaryLocked()
```

Границы Ctags · строки 163–213

```
165 Объявляет — TArray< SimpVertType*, TInlineAllocator<64> > adjVerts;
167 Цикл — for (int i = 0; i < numSVerts; i++)
170   Объявляет — SimpVertType* v0 = &sVerts[i];
171   Вызывает checkSlow(v0 != NULL)
172   Вызывает check(v0->adjTris.Num() > 0)
174   Вызывает adjVerts.Reset()
175   Вызывает v0->FindAdjacentVertsGroup(adjVerts)
177   Перебор — for (SimpVertType* v1 : adjVerts)
179     Если (v0 < v1)
181       Вызывает LockTriFlags(SIMP_MARK1)
185       Вызывает v0->EnableAdjTriFlagsGroup(SIMP_MARK1)
186       Вызывает v1->DisableAdjTriFlagsGroup(SIMP_MARK1)
188       Объявляет — int faceCount = 0;
189       Объявляет — SimpVertType* vert = v0;
190       Тело цикла — do
192         Цикл — for (TriIterator j = vert->adjTris.Begin(); j != vert->adjTris.End(); ++j)
194           Объявляет — SimpTriType* tri = *j;
195           Обновляет faceCount операцией += с tri->TestFlags(SIMP_MARK1) ? 0 : 1
197         Записывает в vert значение vert->next
190       Условие продолжения — (vert != v0)
200       Вызывает v0->DisableAdjTriFlagsGroup(SIMP_MARK1)
202       Если (faceCount == 1)
205         Вызывает v0->EnableFlagsGroup(SIMP_LOCKED)
206         Вызывает v1->EnableFlagsGroup(SIMP_LOCKED)
209       Вызывает UnlockTriFlags(SIMP_MARK1)
```

<a id="sym-178395"></a>

## ProxyLOD::FQuadricMeshSimplifier::InitVert

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 215 · function

```
void ProxyLOD::FQuadricMeshSimplifier::InitVert(SimpVertType * v)
```

Границы Ctags · строки 215–234

```
217 Вызывает checkSlow(v->adjTris.Num() > 0)
219 Объявляет — TArray< SimpVertType*, TInlineAllocator<64> > adjVerts;
220 Вызывает v->FindAdjacentVerts(adjVerts)
222 Объявляет — SimpVertType* v0 = v;
223 Перебор — for (SimpVertType* v1 : adjVerts)
225   Если (v0 < v1)
228     Вызывает edges.AddDefaulted()
229     Объявляет — SimpEdgeType& edge = edges.Last();
230     Записывает в edge.v0 значение v0
231     Записывает в edge.v1 значение v1
```

<a id="sym-178396"></a>

## ProxyLOD::FQuadricMeshSimplifier::GroupVerts

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 236 · function

```
void ProxyLOD::FQuadricMeshSimplifier::GroupVerts()
```

Границы Ctags с фрагментами · строки 236–299

```
238 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::FQuadricMeshSimplifier::GroupVerts)
241 Объявляет — FHashTable HashTable(1 << FMath::Min(16u, FMath::FloorLog2(numSVerts / 2)), numSVerts);
243 Объявляет — TArray<uint32> HashValues;
244 Вызывает ResizeArray(HashValues, numSVerts)
248 Вызывает Parallel_For(FIntRange(0, numSVerts), [&HashValues, this](const FIntRange& Range) { const auto& Verts = this->sVerts; for (int32 i = Range.begin(), I = Range.end(); i < I; ++i) { HashValues[i] = HashPoint((FVector)Verts[i].GetPos()); } } )
260 Цикл — for (int i = 0; i < numSVerts; i++)
262   Вызывает HashTable.Add(HashValues[i], i)
266 Цикл — for (int i = 0; i < numSVerts; i++)
269   Если (sVerts[i].next != &sVerts[i])
271     Переходит к следующей итерации — continue;
275   Объявляет — const uint32 hash = HashValues[i];
276   Объявляет — SimpVertType* v1 = &sVerts[i];
278   Цикл — for (int j = HashTable.First(hash); HashTable.IsValid(j); j = HashTable.Next(j))
281     Объявляет — SimpVertType* v2 = &sVerts[j];
283     Если (v1 == v2)
284       Переходит к следующей итерации — continue;
287     Если (v1->GetPos() == v2->GetPos())
289       Вызывает checkSlow(v2->next == v2)
290       Вызывает checkSlow(v2->prev == v2)
292       Записывает в v2->next значение v1->next
293       Записывает в v2->prev значение v1
294       Записывает в v2->next->prev значение v2
295       Записывает в v2->prev->next значение v2
```

<a id="sym-178397"></a>

## ProxyLOD::FQuadricMeshSimplifier::GroupVerts::__anonc338ba4b0702

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 250 · function

```
ProxyLOD::FQuadricMeshSimplifier::GroupVerts::__anonc338ba4b0702(const FIntRange& Range)
```

Лямбда AST · строки 250–256

```
249 Захват лямбды — [&HashValues, this]
251 Объявляет — const auto& Verts = this->sVerts;
252 Цикл — for (int32 i = Range.begin(), I = Range.end(); i < I; ++i)
254   Записывает в HashValues[i] значение HashPoint((FVector)Verts[i].GetPos())
```

<a id="sym-178398"></a>

## ProxyLOD::FQuadricMeshSimplifier::GroupEdges

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 301 · function

```
void ProxyLOD::FQuadricMeshSimplifier::GroupEdges()
```

Границы Ctags с фрагментами · строки 301–379

```
303 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::FQuadricMeshSimplifier::GroupEdges)
305 Объявляет — FHashTable HashTable(1 << FMath::Min(16u, FMath::FloorLog2(edges.Num() / 2)), edges.Num());
307 Объявляет — TArray<uint32> HashValues;
308 Вызывает ResizeArray(HashValues, edges.Num())
310 Вызывает Parallel_For(FIntRange(0, edges.Num()), [&HashValues, this](const FIntRange& Range) { const auto& Edges = this->edges; for (int32 i = Range.begin(), I = Range.end(); i < I; ++i) { uint32 Hash0 = HashPoint((FVector)Edges[i].v0->GetPos()); uint32 Hash1 = HashPoint((FVector)Edges[i].v1->GetPos()); HashValues[i] = Murmur32({ FMath::Min(Hash0, Hash1), FMath::Max(Hash0, Hash1) }); } })
323 Цикл — for (int i = 0; i < edges.Num(); i++)
325   Вызывает HashTable.Add(HashValues[i], i)
328 Цикл — for (int i = 0; i < edges.Num(); i++)
331   Если (edges[i].next != &edges[i])
333     Переходит к следующей итерации — continue;
337   Объявляет — uint32 Hash = HashValues[i];
338   Цикл — for (uint32 j = HashTable.First(Hash); HashTable.IsValid(j); j = HashTable.Next(j))
340     Объявляет — SimpEdgeType* e1 = &edges[i];
341     Объявляет — SimpEdgeType* e2 = &edges[j];
343     Если (e1 == e2)
344       Переходит к следующей итерации — continue;
346     Объявляет — bool m1 = (e1->v0 == e2->v0 && e1->v1 == e2->v1) || (e1->v0->GetPos() == e2->v0->GetPos() && e1->v1->GetPos() == e2->v1->GetPos());
353     Объявляет — bool m2 = (e1->v0 == e2->v1 && e1->v1 == e2->v0) || (e1->v0->GetPos() == e2->v1->GetPos() && e1->v1->GetPos() == e2->v0->GetPos());
361     Если (m2)
363       Вызывает Swap(e2->v0, e2->v1)
367     Если (m1 || m2)
369       Вызывает checkSlow(e2->next == e2)
370       Вызывает checkSlow(e2->prev == e2)
372       Записывает в e2->next значение e1->next
373       Записывает в e2->prev значение e1
374       Записывает в e2->next->prev значение e2
375       Записывает в e2->prev->next значение e2
```

<a id="sym-178399"></a>

## ProxyLOD::FQuadricMeshSimplifier::GroupEdges::__anonc338ba4b0802

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 312 · function

```
ProxyLOD::FQuadricMeshSimplifier::GroupEdges::__anonc338ba4b0802(const FIntRange& Range)
```

Лямбда AST · строки 312–321

```
311 Захват лямбды — [&HashValues, this]
313 Объявляет — const auto& Edges = this->edges;
314 Цикл — for (int32 i = Range.begin(), I = Range.end(); i < I; ++i)
316   Объявляет — uint32 Hash0 = HashPoint((FVector)Edges[i].v0->GetPos());
317   Объявляет — uint32 Hash1 = HashPoint((FVector)Edges[i].v1->GetPos());
318   Записывает в HashValues[i] значение Murmur32({ FMath::Min(Hash0, Hash1), FMath::Max(Hash0, Hash1) })
```

<a id="sym-178400"></a>

## ProxyLOD::FQuadricMeshSimplifier::InitCosts

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 381 · function

```
void ProxyLOD::FQuadricMeshSimplifier::InitCosts()
```

Границы Ctags с фрагментами · строки 381–392

```
383 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::FQuadricMeshSimplifier::InitCosts)
386 Цикл — for (int i = 0; i < edges.Num(); i++)
388   Объявляет — float cost = ComputeEdgeCollapseCost(&edges[i]);
389   Вызывает checkSlow(FMath::IsFinite(cost))
390   Вызывает edgeHeap.Add(cost, i)
```

<a id="sym-178401"></a>

## ProxyLOD::FQuadricMeshSimplifier::RemoveEdge

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 395 · function

```
void ProxyLOD::FQuadricMeshSimplifier::RemoveEdge(SimpEdgeType * edge)
```

Границы Ctags · строки 395–423

```
397 Если (edge->TestFlags(SIMP_REMOVED))
399   Вызывает checkSlow(edge->next == edge)
400   Вызывает checkSlow(edge->prev == edge)
401   Завершает вызов без значения
404 Объявляет — uint32 hash = HashEdge(edge->v0, edge->v1);
405 Цикл — for (uint32 i = edgeHash.First(hash); edgeHash.IsValid(i); i = edgeHash.Next(i))
407   Если (&edges[i] == edge)
409     Вызывает edgeHash.Remove(hash, i)
410     Вызывает edgeHeap.Remove(i)
411     Выходит из ближайшего цикла или switch — break;
416 Вызывает edge->EnableFlags(SIMP_REMOVED)
419 Записывает в edge->prev->next значение edge->next
420 Записывает в edge->next->prev значение edge->prev
421 Записывает в edge->next значение edge
422 Записывает в edge->prev значение edge
```

<a id="sym-178402"></a>

## ProxyLOD::FQuadricMeshSimplifier::ReplaceEdgeVert

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 425 · function

```
void ProxyLOD::FQuadricMeshSimplifier::ReplaceEdgeVert(const SimpVertType * oldV,const SimpVertType * otherV,SimpVertType * newV)
```

Границы Ctags · строки 425–470

```
427 Объявляет — uint32 hash = HashEdge(oldV, otherV);
428 Объявляет — uint32 index;
429 Цикл — for (index = edgeHash.First(hash); edgeHash.IsValid(index); index = edgeHash.Next(index))
431   Если ((edges[index].v0 == oldV && edges[index].v1 == otherV) || (edges[index].v1 == oldV && edges[index].v0 == otherV))
433     Выходит из ближайшего цикла или switch — break;
436 Вызывает checkSlow(index != -1)
437 Объявляет — SimpEdgeType* edge = &edges[index];
439 Вызывает edgeHash.Remove(hash, index)
441 Объявляет — SimpEdgeType* ExistingEdge = FindEdge(newV, otherV);
442 Если (ExistingEdge)
445   Вызывает RemoveEdge(ExistingEdge)
448 Если (newV)
450   Вызывает edgeHash.Add(HashEdge(newV, otherV), index)
452   Если (edge->v0 == oldV)
453     Записывает в edge->v0 значение newV
454   Иначе
455     Записывает в edge->v1 значение newV
457 Иначе
460   Вызывает edge->EnableFlags(SIMP_REMOVED)
463   Записывает в edge->prev->next значение edge->next
464   Записывает в edge->next->prev значение edge->prev
465   Записывает в edge->next значение edge
466   Записывает в edge->prev значение edge
468   Вызывает edgeHeap.Remove(index)
```

<a id="sym-178403"></a>

## ProxyLOD::FQuadricMeshSimplifier::CollapseEdgeVert

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 473 · function

```
void ProxyLOD::FQuadricMeshSimplifier::CollapseEdgeVert(const SimpVertType * oldV,const SimpVertType * otherV,SimpVertType * newV)
```

Границы Ctags · строки 473–498

```
475 Объявляет — uint32 hash = HashEdge(oldV, otherV);
476 Объявляет — uint32 index;
477 Цикл — for (index = edgeHash.First(hash); edgeHash.IsValid(index); index = edgeHash.Next(index))
479   Если ((edges[index].v0 == oldV && edges[index].v1 == otherV) || (edges[index].v1 == oldV && edges[index].v0 == otherV))
481     Выходит из ближайшего цикла или switch — break;
484 Вызывает checkSlow(index != -1)
485 Объявляет — SimpEdgeType* edge = &edges[index];
487 Вызывает edgeHash.Remove(hash, index)
488 Вызывает edgeHeap.Remove(index)
491 Вызывает edge->EnableFlags(SIMP_REMOVED)
494 Записывает в edge->prev->next значение edge->next
495 Записывает в edge->next->prev значение edge->prev
496 Записывает в edge->next значение edge
497 Записывает в edge->prev значение edge
```

<a id="sym-178404"></a>

## ProxyLOD::FQuadricMeshSimplifier::GatherUpdates

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 501 · function

```
void ProxyLOD::FQuadricMeshSimplifier::GatherUpdates(SimpVertType * v)
```

Границы Ctags · строки 501–545

```
504 Цикл — for (TriIterator i = v->adjTris.Begin(); i != v->adjTris.End(); ++i)
506   Вызывает updateTris.AddUnique(*i)
509 Объявляет — TArray< SimpVertType*, TInlineAllocator<64> > adjVerts;
510 Вызывает v->FindAdjacentVerts(adjVerts)
512 Вызывает LockVertFlags(SIMP_MARK1 | SIMP_MARK2)
515 Цикл — for (int i = 0, Num = adjVerts.Num(); i < Num; i++)
517   Вызывает updateVerts.AddUnique(adjVerts[i])
519   Вызывает adjVerts[i]->EnableFlags(SIMP_MARK2)
523 Цикл — for (int i = 0, Num = adjVerts.Num(); i < Num; i++)
525   Вызывает adjVerts[i]->EnableAdjVertFlags(SIMP_MARK1)
527   Цикл — for (TriIterator j = adjVerts[i]->adjTris.Begin(); j != adjVerts[i]->adjTris.End(); ++j)
529     Объявляет — SimpTriType* tri = *j;
530     Цикл — for (int k = 0; k < 3; k++)
532       Объявляет — SimpVertType* vert = tri->verts[k];
533       Если (vert->TestFlags(SIMP_MARK1) && !vert->TestFlags(SIMP_MARK2))
535         Объявляет — SimpEdgeType* edge = FindEdge(adjVerts[i], vert);
536         Вызывает updateEdges.AddUnique(edge)
538       Вызывает vert->DisableFlags(SIMP_MARK1)
541   Вызывает adjVerts[i]->DisableFlags(SIMP_MARK2)
544 Вызывает UnlockVertFlags(SIMP_MARK1 | SIMP_MARK2)
```

<a id="sym-178405"></a>

## ProxyLOD::FQuadricMeshSimplifier::ComputeNewVertsPos

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 555 · function

```
FVector ProxyLOD::FQuadricMeshSimplifier::ComputeNewVertsPos(SimpEdgeType * edge,TArray<MeshVertType,TInlineAllocator<16>> & newVerts,TArray<QuadricType,TInlineAllocator<16>> & quadrics,FQuadric & edgeQuadric)
```

Границы Ctags · строки 555–674

```
557 Объявляет — SimpEdgeType* e;
558 Объявляет — SimpVertType* v;
561 Объявляет — typename OptimizerTrait<MeshVertType>::OptimizerType optimizer;
564 Вызывает LockVertFlags(SIMP_MARK1)
566 Вызывает edge->v0->EnableFlagsGroup(SIMP_MARK1)
567 Вызывает edge->v1->EnableFlagsGroup(SIMP_MARK1)
570 Записывает в e значение edge
571 Тело цикла — do
572   Вызывает checkSlow(e == FindEdge(e->v0, e->v1))
573   Вызывает checkSlow(e->v0->adjTris.Num() > 0)
574   Вызывает checkSlow(e->v1->adjTris.Num() > 0)
576   Вызывает newVerts.Add(e->v0->vert)
578   Объявляет — QuadricType quadric;
579   Записывает в quadric значение GetQuadric(e->v0)
580   Обновляет quadric операцией += с GetQuadric(e->v1)
581   Вызывает quadrics.Add(quadric)
582   Вызывает optimizer.AddQuadric(quadric)
584   Вызывает e->v0->DisableFlags(SIMP_MARK1)
585   Вызывает e->v1->DisableFlags(SIMP_MARK1)
587   Записывает в e значение e->next
571 Условие продолжения — (e != edge)
591 Записывает в v значение edge->v0
592 Тело цикла — do
593   Если (v->TestFlags(SIMP_MARK1))
595     Вызывает newVerts.Add(v->vert)
597     Объявляет — QuadricType quadric;
598     Записывает в quadric значение GetQuadric(v)
599     Вызывает quadrics.Add(quadric)
600     Вызывает optimizer.AddQuadric(quadric)
602     Вызывает v->DisableFlags(SIMP_MARK1)
604   Записывает в v значение v->next
592 Условие продолжения — (v != edge->v0)
607 Записывает в v значение edge->v1
608 Тело цикла — do
609   Если (v->TestFlags(SIMP_MARK1))
611     Вызывает newVerts.Add(v->vert)
613     Объявляет — QuadricType quadric;
614     Записывает в quadric значение GetQuadric(v)
615     Вызывает quadrics.Add(quadric)
616     Вызывает optimizer.AddQuadric(quadric)
618     Вызывает v->DisableFlags(SIMP_MARK1)
620   Записывает в v значение v->next
608 Условие продолжения — (v != edge->v1)
623 Вызывает UnlockVertFlags(SIMP_MARK1)
625 Вызывает check(quadrics.Num() <= 256)
627 Вызывает edgeQuadric.Zero()
629 Записывает в v значение edge->v0
630 Тело цикла — do
631   Обновляет edgeQuadric операцией += с GetEdgeQuadric(v)
632   Записывает в v значение v->next
630 Условие продолжения — (v != edge->v0)
635 Записывает в v значение edge->v1
636 Тело цикла — do
637   Обновляет edgeQuadric операцией += с GetEdgeQuadric(v)
638   Записывает в v значение v->next
636 Условие продолжения — (v != edge->v1)
641 Вызывает optimizer.AddQuadric(edgeQuadric)
643 Объявляет — FVector newPos;
645 Объявляет — bool bLocked0 = edge->v0->TestFlags(SIMP_LOCKED);
646 Объявляет — bool bLocked1 = edge->v1->TestFlags(SIMP_LOCKED);
650 Если (bLocked0)
653   Записывает в newPos значение (FVector)edge->v0->GetPos()
655 Иначе
655   Если (bLocked1)
658     Записывает в newPos значение (FVector)edge->v1->GetPos()
660   Иначе
663     Объявляет — bool valid = optimizer.Optimize(newPos);
664     Если (!valid)
667       Записывает в newPos значение (FVector)(edge->v0->GetPos() + edge->v1->GetPos()) * 0.5f
672 Возвращает newPos
```

<a id="sym-178406"></a>

## ProxyLOD::FQuadricMeshSimplifier::ComputeNewVerts

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 677 · function

```
float ProxyLOD::FQuadricMeshSimplifier::ComputeNewVerts(SimpEdgeType * edge,TArray<MeshVertType,TInlineAllocator<16>> & newVerts)
```

Границы Ctags · строки 677–705

```
680 Объявляет — FQuadric edgeQuadric;
681 Объявляет — TArray< QuadricType, TInlineAllocator<16> > quadrics;
682 Объявляет — FVector newPos = ComputeNewVertsPos(edge, newVerts, quadrics, edgeQuadric);
685 Объявляет — float cost = 0.0f;
687 Цикл — for (int i = 0; i < quadrics.Num(); i++)
689   Записывает в newVerts[i].GetPos() значение (FVector3f)newPos
691   Если (quadrics[i].a > 1e-8)
694     Вызывает quadrics[i].CalcAttributes((FVector)newVerts[i].GetPos(), newVerts[i].GetAttributes(), attributeWeights)
695     Вызывает newVerts[i].Correct()
699   Обновляет cost операцией += с quadrics[i].Evaluate((FVector)newVerts[i].GetPos(), newVerts[i].GetAttributes(), attributeWeights)
702 Обновляет cost операцией += с edgeQuadric.Evaluate(newPos)
704 Возвращает cost
```

<a id="sym-178407"></a>

## ProxyLOD::FQuadricMeshSimplifier::ComputeEdgeCollapseCost

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 709 · function

```
float ProxyLOD::FQuadricMeshSimplifier::ComputeEdgeCollapseCost(SimpEdgeType * edge)
```

Границы Ctags · строки 709–812

```
711 Объявляет — TArray< MeshVertType, TInlineAllocator<16> > newVerts;
713 Ветка препроцессора — #if 1
716   Если (edge->v0->TestFlags(SIMP_LOCKED) && edge->v1->TestFlags(SIMP_LOCKED))
718     Возвращает FLT_MAX
721 Объявляет — float cost = ComputeNewVerts(edge, newVerts);
723 Объявляет — const FVector& newPos = (FVector)newVerts[0].GetPos();
727 Объявляет — SimpVertType* u = edge->v0;
728 Объявляет — SimpVertType* v = edge->v1;
729 Объявляет — SimpVertType* vert;
731 Объявляет — float penalty = 0.0f;
737 Объявляет — int degree = 0;
740 Записывает в vert значение u
741 Тело цикла — do
742   Обновляет degree операцией += с vert->adjTris.Num()
743   Записывает в vert значение vert->next
741 Условие продолжения — (vert != u)
747 Записывает в vert значение v
748 Тело цикла — do
749   Обновляет degree операцией += с vert->adjTris.Num()
750   Записывает в vert значение vert->next
748 Условие продолжения — (vert != v)
753 Если (degree > degreeLimit)
754   Обновляет penalty операцией += с degreePenalty * (degree - degreeLimit)
760 Объявляет — const float penaltyToPreventEdgeFolding = invalidPenalty;
762 Вызывает LockTriFlags(SIMP_MARK1)
764 Вызывает v->EnableAdjTriFlagsGroup(SIMP_MARK1)
768 Записывает в vert значение u
769 Тело цикла — do
770   Цикл — for (TriIterator i = vert->adjTris.Begin(); i != vert->adjTris.End(); ++i)
772     Объявляет — SimpTriType* tri = *i;
773     Если (!tri->TestFlags(SIMP_MARK1))
776       Если (!tri->ReplaceVertexIsValid(vert, (FVector3f)newPos))
778         Обновляет penalty операцией += с penaltyToPreventEdgeFolding
783     Вызывает tri->DisableFlags(SIMP_MARK1)
785   Записывает в vert значение vert->next
769 Условие продолжения — (vert != u)
789 Записывает в vert значение v
790 Тело цикла — do
791   Цикл — for (TriIterator i = vert->adjTris.Begin(); i != vert->adjTris.End(); ++i)
793     Объявляет — SimpTriType* tri = *i;
794     Если (tri->TestFlags(SIMP_MARK1))
796       Если (!tri->ReplaceVertexIsValid(vert, (FVector3f)newPos))
798         Обновляет penalty операцией += с penaltyToPreventEdgeFolding
803     Вызывает tri->DisableFlags(SIMP_MARK1)
805   Записывает в vert значение vert->next
790 Условие продолжения — (vert != v)
808 Вызывает UnlockTriFlags(SIMP_MARK1)
811 Возвращает cost + penalty
```

<a id="sym-178408"></a>

## ProxyLOD::FQuadricMeshSimplifier::Collapse

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 814 · function

```
void ProxyLOD::FQuadricMeshSimplifier::Collapse(SimpEdgeType * edge)
```

Границы Ctags · строки 814–937

```
816 Объявляет — SimpVertType* u = edge->v0;
817 Объявляет — SimpVertType* v = edge->v1;
820 Вызывает checkSlow(u && v)
821 Вызывает checkSlow(edge == FindEdge(u, v))
822 Вызывает checkSlow(u->adjTris.Num() > 0)
823 Вызывает checkSlow(v->adjTris.Num() > 0)
824 Вызывает checkSlow(!u->TestFlags(SIMP_LOCKED) || !v->TestFlags(SIMP_LOCKED))
827 Если (u->TestFlags(SIMP_LOCKED))
828   Вызывает v->EnableFlags(SIMP_LOCKED)
830 Вызывает LockVertFlags(SIMP_MARK1)
833 Вызывает u->EnableAdjVertFlags(SIMP_MARK1)
834 Вызывает v->DisableAdjVertFlags(SIMP_MARK1)
836 Если (u->TestFlags(SIMP_MARK1))
840   Вызывает u->DisableAdjVertFlags(SIMP_MARK1)
841   Вызывает UnlockVertFlags(SIMP_MARK1)
842   Завершает вызов без значения
845 Цикл — for (TriIterator i = u->adjTris.Begin(); i != u->adjTris.End(); ++i)
847   Объявляет — SimpTriType* tri = *i;
848   Цикл — for (int j = 0; j < 3; j++)
850     Объявляет — SimpVertType* vert = tri->verts[j];
851     Если (vert->TestFlags(SIMP_MARK1))
853       Вызывает ReplaceEdgeVert(u, vert, v)
854       Вызывает vert->DisableFlags(SIMP_MARK1)
860 Вызывает u->EnableAdjVertFlags(SIMP_MARK1)
861 Вызывает u->DisableFlags(SIMP_MARK1)
862 Вызывает v->DisableFlags(SIMP_MARK1)
864 Цикл — for (TriIterator i = v->adjTris.Begin(); i != v->adjTris.End(); ++i)
866   Объявляет — SimpTriType* tri = *i;
867   Цикл — for (int j = 0; j < 3; j++)
869     Объявляет — SimpVertType* vert = tri->verts[j];
870     Если (vert->TestFlags(SIMP_MARK1))
872       Вызывает ReplaceEdgeVert(u, vert, NULL)
873       Вызывает vert->DisableFlags(SIMP_MARK1)
878 Вызывает u->DisableAdjVertFlags(SIMP_MARK1)
881 Цикл — for (TriIterator i = u->adjTris.Begin(); i != u->adjTris.End(); ++i)
883   Объявляет — SimpTriType* tri = *i;
884   Вызывает checkSlow(!tri->TestFlags(SIMP_REMOVED))
885   Вызывает checkSlow(tri->HasVertex(u))
887   Если (tri->HasVertex(v))
890     Операция — numTris--
891     Вызывает tri->EnableFlags(SIMP_REMOVED)
892     Вызывает quadricCache.DirtyTriQuadric(tri)
895     Цикл — for (int j = 0; j < 3; j++)
897       Объявляет — SimpVertType* vert = tri->verts[j];
898       Вызывает checkSlow(!vert->TestFlags(SIMP_REMOVED))
899       Если (vert != u)
901         Вызывает vert->adjTris.Remove(tri)
905   Иначе
908     Вызывает tri->ReplaceVertex(u, v)
909     Вызывает v->adjTris.Add(tri)
914 Вызывает v->EnableAdjVertFlags(SIMP_MARK1)
915 Цикл — for (TriIterator i = v->adjTris.Begin(); i != v->adjTris.End(); ++i)
917   Объявляет — SimpTriType* tri = *i;
918   Вызывает quadricCache.DirtyTriQuadric(tri)
920   Цикл — for (int j = 0; j < 3; j++)
922     Объявляет — SimpVertType* vert = tri->verts[j];
923     Если (vert->TestFlags(SIMP_MARK1))
925       Вызывает quadricCache.DirtyVertQuadric(vert)
926       Вызывает vert->DisableFlags(SIMP_MARK1)
932 Вызывает UnlockVertFlags(SIMP_MARK1)
934 Вызывает u->adjTris.Clear()
935 Вызывает u->EnableFlags(SIMP_REMOVED)
936 Операция — numVerts--
```

<a id="sym-178409"></a>

## ProxyLOD::FQuadricMeshSimplifier::UpdateTris

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 940 · function

```
void ProxyLOD::FQuadricMeshSimplifier::UpdateTris()
```

Границы Ctags · строки 940–971

```
944 Перебор — for (SimpTriType* tri : updateTris)
946   Если (tri->TestFlags(SIMP_REMOVED))
947     Переходит к следующей итерации — continue;
949   Вызывает quadricCache.DirtyTriQuadric(tri)
951   Объявляет — const FVector& p0 = (FVector)tri->verts[0]->GetPos();
952   Объявляет — const FVector& p1 = (FVector)tri->verts[1]->GetPos();
953   Объявляет — const FVector& p2 = (FVector)tri->verts[2]->GetPos();
954   Объявляет — const FVector n = (p2 - p0) ^ (p1 - p0);
956   Если (n.SizeSquared() == 0.0f)
958     Операция — numTris--
959     Вызывает tri->EnableFlags(SIMP_REMOVED)
962     Цикл — for (int j = 0; j < 3; j++)
964       Объявляет — SimpVertType* vert = tri->verts[j];
965       Вызывает vert->adjTris.Remove(tri)
970 Вызывает updateTris.Reset()
```

<a id="sym-178410"></a>

## ProxyLOD::FQuadricMeshSimplifier::UpdateVerts

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 974 · function

```
void ProxyLOD::FQuadricMeshSimplifier::UpdateVerts()
```

Границы Ctags · строки 974–999

```
977 Перебор — for (SimpVertType* vert : updateVerts)
979   Если (vert->TestFlags(SIMP_REMOVED))
980     Переходит к следующей итерации — continue;
982   Вызывает quadricCache.DirtyVertQuadric(vert)
983   Вызывает quadricCache.DirtEdgeQuadric(vert)
986   Если (vert->adjTris.Num() == 0)
988     Операция — numVerts--
989     Вызывает vert->EnableFlags(SIMP_REMOVED)
992     Записывает в vert->prev->next значение vert->next
993     Записывает в vert->next->prev значение vert->prev
994     Записывает в vert->next значение vert
995     Записывает в vert->prev значение vert
998 Вызывает updateVerts.Reset()
```

<a id="sym-178411"></a>

## ProxyLOD::FQuadricMeshSimplifier::UpdateEdges

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 1002 · function

```
void ProxyLOD::FQuadricMeshSimplifier::UpdateEdges()
```

Границы Ctags · строки 1002–1131

```
1004 Объявляет — const uint32 NumEdges = updateEdges.Num();
1007 Цикл — for (uint32 i = 0; i < NumEdges; i++)
1009   Объявляет — SimpEdgeType* edge = updateEdges[i];
1011   Если (edge->TestFlags(SIMP_REMOVED))
1012     Переходит к следующей итерации — continue;
1014   Объявляет — SimpEdgeType* e = edge;
1015   Тело цикла — do
1016     Вызывает updateEdges.AddUnique(e)
1017     Записывает в e значение e->next
1015   Условие продолжения — (e != edge)
1022 Цикл — for (uint32 i = 0, Num = updateEdges.Num(); i < Num; i++)
1024   Объявляет — SimpEdgeType* edge = updateEdges[i];
1026   Если (edge->TestFlags(SIMP_REMOVED))
1027     Переходит к следующей итерации — continue;
1029   Если (edge->v0->TestFlags(SIMP_REMOVED) || edge->v1->TestFlags(SIMP_REMOVED))
1032     Вызывает RemoveEdge(edge)
1038 Объявляет — FHashTable HashTable(128, NumEdges);
1041 Цикл — for (uint32 i = 0, Num = updateEdges.Num(); i < Num; i++)
1043   Объявляет — SimpEdgeType* edge = updateEdges[i];
1045   Если (edge->TestFlags(SIMP_REMOVED))
1046     Переходит к следующей итерации — continue;
1048   Записывает в edge->next значение edge
1049   Записывает в edge->prev значение edge
1051   Вызывает HashTable.Add(HashPoint((FVector)edge->v0->GetPos()) ^ HashPoint((FVector)edge->v1->GetPos()), i)
1055 Цикл — for (uint32 i = 0, Num = updateEdges.Num(); i < Num; i++)
1057   Объявляет — SimpEdgeType* edge = updateEdges[i];
1059   Если (edge->TestFlags(SIMP_REMOVED))
1060     Переходит к следующей итерации — continue;
1063   Если (edge->next != edge)
1064     Переходит к следующей итерации — continue;
1067   Объявляет — uint32 hash = HashPoint((FVector)edge->v0->GetPos()) ^ HashPoint((FVector)edge->v1->GetPos());
1068   Объявляет — SimpEdgeType* e1 = updateEdges[i];
1069   Цикл — for (uint32 j = HashTable.First(hash); HashTable.IsValid(j); j = HashTable.Next(j))
1072     Объявляет — SimpEdgeType* e2 = updateEdges[j];
1074     Если (e1 == e2)
1075       Переходит к следующей итерации — continue;
1077     Объявляет — bool m1 = (e1->v0 == e2->v0 && e1->v1 == e2->v1) || (e1->v0->GetPos() == e2->v0->GetPos() && e1->v1->GetPos() == e2->v1->GetPos());
1084     Объявляет — bool m2 = (e1->v0 == e2->v1 && e1->v1 == e2->v0) || (e1->v0->GetPos() == e2->v1->GetPos() && e1->v1->GetPos() == e2->v0->GetPos());
1092     Если (m2)
1093       Вызывает Swap(e2->v0, e2->v1)
1096     Если (m1 || m2)
1098       Вызывает checkSlow(e2->next == e2)
1099       Вызывает checkSlow(e2->prev == e2)
1101       Записывает в e2->next значение e1->next
1102       Записывает в e2->prev значение e1
1103       Записывает в e2->next->prev значение e2
1104       Записывает в e2->prev->next значение e2
1111 Цикл — for (uint32 i = 0; i < NumEdges; i++)
1113   Объявляет — SimpEdgeType* edge = updateEdges[i];
1115   Если (edge->TestFlags(SIMP_REMOVED))
1116     Переходит к следующей итерации — continue;
1118   Объявляет — float cost = ComputeEdgeCollapseCost(edge);
1120   Объявляет — SimpEdgeType* e = edge;
1121   Тело цикла — do
1122     Объявляет — uint32 EdgeIndex = GetEdgeIndex(e);
1123     Если (edgeHeap.IsPresent(EdgeIndex))
1125       Вызывает edgeHeap.Update(cost, EdgeIndex)
1127     Записывает в e значение e->next
1121   Условие продолжения — (e != edge)
1130 Вызывает updateEdges.Reset()
```

<a id="sym-178412"></a>

## ProxyLOD::FQuadricMeshSimplifier::CountDegenerates

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 1133 · function

```
int32 ProxyLOD::FQuadricMeshSimplifier::CountDegenerates() const
```

Границы Ctags · строки 1133–1157

```
1135 Объявляет — int32 DegenerateCount = 0;
1138 Цикл — for (int i = 0; i < numSTris; i++)
1140   Объявляет — SimpTriType* tri = &sTris[i];
1142   Если (tri->TestFlags(SIMP_REMOVED))
1143     Переходит к следующей итерации — continue;
1145   Объявляет — const FVector& p0 = (FVector)tri->verts[0]->GetPos();
1146   Объявляет — const FVector& p1 = (FVector)tri->verts[1]->GetPos();
1147   Объявляет — const FVector& p2 = (FVector)tri->verts[2]->GetPos();
1148   Объявляет — const FVector n = (p2 - p0) ^ (p1 - p0);
1150   Если (n.SizeSquared() == 0.0f)
1152     Операция — DegenerateCount++
1156 Возвращает DegenerateCount
```

<a id="sym-178413"></a>

## ProxyLOD::FQuadricMeshSimplifier::OutputMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.cpp, строка 1160 · function

```
void ProxyLOD::FQuadricMeshSimplifier::OutputMesh(MeshVertType * verts,uint32 * indexes,TArray<int32> * LockedVerts,int * OutNumVertices,int * OutNumIndices) const
```

Границы Ctags · строки 1160–1227

```
1162 Объявляет — FHashTable HashTable(4096, GetNumVerts());
1164 Ветка препроцессора — #if 1
1165   Объявляет — int count = 0;
1166   Цикл — for (int i = 0; i < numSVerts; i++)
1167     Обновляет count операцией += с sVerts[i].TestFlags(SIMP_REMOVED) ? 0 : 1
1169   Вызывает check(numVerts == count)
1172 Объявляет — int numV = 0;
1173 Объявляет — int numI = 0;
1175 Цикл — for (int i = 0; i < numSTris; i++)
1177   Если (sTris[i].TestFlags(SIMP_REMOVED))
1178     Переходит к следующей итерации — continue;
1181   Цикл — for (int j = 0; j < 3; j++)
1183     Объявляет — SimpVertType* vert = sTris[i].verts[j];
1184     Вызывает checkSlow(!vert->TestFlags(SIMP_REMOVED))
1185     Вызывает checkSlow(vert->adjTris.Num() != 0)
1187     Объявляет — const FVector& p = (FVector)vert->GetPos();
1188     Объявляет — uint32 hash = HashPoint(p);
1189     Объявляет — uint32 f;
1190     Цикл — for (f = HashTable.First(hash); HashTable.IsValid(f); f = HashTable.Next(f))
1192       Если (vert->vert == verts[f])
1193         Выходит из ближайшего цикла или switch — break;
1195     Если (!HashTable.IsValid(f))
1198       Если (LockedVerts != NULL && vert->TestFlags(SIMP_LOCKED))
1200         Вызывает LockedVerts->Push(numV)
1203       Вызывает HashTable.Add(hash, numV)
1204       Записывает в verts[numV] значение vert->vert
1205       Записывает в indexes[numI++] значение numV
1206       Операция — numV++
1208     Иначе
1210       Записывает в indexes[numI++] значение f
1215 Вызывает check(numV <= numVerts)
1216 Вызывает check(numI <= numTris * 3)
1218 Если (OutNumVertices)
1220   Записывает в *OutNumVertices значение numV
1223 Если (OutNumIndices)
1225   Записывает в *OutNumIndices значение numI
```

<a id="sym-178414"></a>

## ProxyLOD::TQuadricCache::TQuadricCache

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 39 · prototype

```
ProxyLOD::TQuadricCache::TQuadricCache(int32 NumSVerts,int32 NumSTris)
```

[Разбор связанной реализации](symbols-0179.md#sym-178480)

<a id="sym-178415"></a>

## ProxyLOD::TQuadricCache::RegisterCache

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 48 · prototype

```
void ProxyLOD::TQuadricCache::RegisterCache(const SimpVertType * VertOffset,const SimpTriType * TriOffset)
```

[Разбор связанной реализации](symbols-0179.md#sym-178481)

Комментарий исходника

```
Associate the cache with the simplifier vert and triangle arrays.
This must be done before the cache can be used.

@param VertOffset  Pointer to the array of verts used by the simplifier
@param TriOffset   Pointer to the array of Tris  used by the simplifier.
```

<a id="sym-178416"></a>

## ProxyLOD::TQuadricCache::GetQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 61 · prototype

```
QuadricType ProxyLOD::TQuadricCache::GetQuadric(SimpVertType * v,const TriQuadricFatoryType & TriQuadricFactory)
```

[Разбор связанной реализации](symbols-0179.md#sym-178482)

Комментарий исходника

```
Get the Quadric.
If the quadric for the requested SimplfierVert is out of date (dirty) then use
the supplied TriQuadricFactor functor to compute a new quadric (and add it to the cache)

QuadricType  TriQuadricFactor(SimpTriType& Tri);

@param v                  The vert
@param TriQuadricFactor   Method to compute new quadric from a triangle
```

<a id="sym-178417"></a>

## ProxyLOD::TQuadricCache::GetEdgeQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 75 · prototype

```
ProxyLOD::FQuadric ProxyLOD::TQuadricCache::GetEdgeQuadric(SimpVertType * v,const EdgeQuadricFatoryType & EdgeQuadricFatory)
```

[Разбор связанной реализации](symbols-0179.md#sym-178483)

Комментарий исходника

```
Get the Edge Quadric.
If the edge quadric for the requested SimplfierVert is out of date (dirty) then use
the supplied EdgeQuadricFatory functor to compute a new quadric (and add it to the cache)

FQuadric  EdgeQuadricFatory(v->GetPos(), vert->GetPos(), face->GetNormal());

@param v                  The vert
@param EdgeQuadricFatory   Method to compute new quadric from a triangle
```

<a id="sym-178418"></a>

## ProxyLOD::TQuadricCache::DirtyVertQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 81 · prototype

```
void ProxyLOD::TQuadricCache::DirtyVertQuadric(const SimpVertType * v)
```

[Разбор связанной реализации](symbols-0179.md#sym-178484)

Комментарий исходника

```
Mark the associated vertex quadric as dirty in the cache.
```

<a id="sym-178419"></a>

## ProxyLOD::TQuadricCache::DirtyTriQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 86 · prototype

```
void ProxyLOD::TQuadricCache::DirtyTriQuadric(const SimpTriType * tri)
```

[Разбор связанной реализации](symbols-0179.md#sym-178485)

Комментарий исходника

```
Mark the associated triangle quadric as dirty in the cache.
```

<a id="sym-178420"></a>

## ProxyLOD::TQuadricCache::DirtEdgeQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 91 · prototype

```
void ProxyLOD::TQuadricCache::DirtEdgeQuadric(const SimpVertType * v)
```

[Разбор связанной реализации](symbols-0179.md#sym-178486)

Комментарий исходника

```
Mark the associated edge quadric as dirty in the cache.
```

<a id="sym-178421"></a>

## ProxyLOD::TQuadricCache::GetVertIndex

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 95 · prototype

```
uint32 ProxyLOD::TQuadricCache::GetVertIndex(const SimpVertType * vert) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178487)

<a id="sym-178422"></a>

## ProxyLOD::TQuadricCache::GetTriIndex

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 97 · prototype

```
uint32 ProxyLOD::TQuadricCache::GetTriIndex(const SimpTriType * tri) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178488)

<a id="sym-178423"></a>

## ProxyLOD::TQuadricCache::TQuadricCache

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 103 · prototype

```
ProxyLOD::TQuadricCache::TQuadricCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-178424"></a>

## ProxyLOD::FSimplifierTerminatorBase::FSimplifierTerminatorBase

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 144 · function

```
ProxyLOD::FSimplifierTerminatorBase::FSimplifierTerminatorBase(int32 MinTri,float MaxCost)
```

AST · строки 144–145

```
145 Инициализирует — : MaxFeatureCost(MaxCost), MinTriNumToRetain(MinTri)
145 Пустое тело функции.
```

<a id="sym-178425"></a>

## ProxyLOD::FSimplifierTerminatorBase::operator ()

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 148 · function

```
bool ProxyLOD::FSimplifierTerminatorBase::operator ()(const int32 TriNum,const float SqrError)
```

AST · строки 148–155

```
150 Если (TriNum < MinTriNumToRetain || SqrError > MaxFeatureCost)
152   Возвращает true
154 Возвращает false
```

<a id="sym-178426"></a>

## ProxyLOD::FSimplifierTerminator::FSimplifierTerminator

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 167 · function

```
ProxyLOD::FSimplifierTerminator::FSimplifierTerminator(int32 MinTri,int32 MaxTri,float MaxCost)
```

AST · строки 167–168

```
168 Инициализирует — : FSimplifierTerminatorBase(MinTri, MaxCost), MaxTriNumToRetain(MaxTri)
168 Пустое тело функции.
```

<a id="sym-178427"></a>

## ProxyLOD::FSimplifierTerminator::operator ()

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 171 · function

```
bool ProxyLOD::FSimplifierTerminator::operator ()(const int32 TriNum,const float SqrError)
```

AST · строки 171–181

```
173 Если (FSimplifierTerminatorBase::operator()(TriNum, SqrError) && TriNum < MaxTriNumToRetain)
175   Возвращает true
177 Иначе
179   Возвращает false
```

<a id="sym-178428"></a>

## ProxyLOD::FQuadricMeshSimplifier::FQuadricMeshSimplifier

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 200 · prototype

```
ProxyLOD::FQuadricMeshSimplifier::FQuadricMeshSimplifier(const MeshVertType * Verts,uint32 NumVerts,const uint32 * Indexes,uint32 NumIndexes,float CoAlignmentLimit)
```

[Разбор связанной реализации](symbols-0179.md#sym-178385)

<a id="sym-178429"></a>

## ProxyLOD::FQuadricMeshSimplifier::~FQuadricMeshSimplifier

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 201 · prototype

```
ProxyLOD::FQuadricMeshSimplifier::~FQuadricMeshSimplifier()
```

[Разбор связанной реализации](symbols-0179.md#sym-178392)

<a id="sym-178430"></a>

## ProxyLOD::FQuadricMeshSimplifier::SetAttributeWeights

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 203 · prototype

```
void ProxyLOD::FQuadricMeshSimplifier::SetAttributeWeights(const float * weights)
```

[Разбор связанной реализации](symbols-0179.md#sym-178393)

<a id="sym-178431"></a>

## ProxyLOD::FQuadricMeshSimplifier::SetBoundaryLocked

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 204 · prototype

```
void ProxyLOD::FQuadricMeshSimplifier::SetBoundaryLocked()
```

[Разбор связанной реализации](symbols-0179.md#sym-178394)

<a id="sym-178432"></a>

## ProxyLOD::FQuadricMeshSimplifier::InitCosts

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 206 · prototype

```
void ProxyLOD::FQuadricMeshSimplifier::InitCosts()
```

[Разбор связанной реализации](symbols-0179.md#sym-178400)

<a id="sym-178433"></a>

## ProxyLOD::FQuadricMeshSimplifier::SimplifyMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 209 · prototype

```
float ProxyLOD::FQuadricMeshSimplifier::SimplifyMesh(TerminationCriterionType TerminationCriterion)
```

[Разбор связанной реализации](symbols-0179.md#sym-178479)

<a id="sym-178434"></a>

## ProxyLOD::FQuadricMeshSimplifier::GetNumVerts

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 211 · function

```
int ProxyLOD::FQuadricMeshSimplifier::GetNumVerts() const
```

AST · строки 211–211

```
211 Возвращает numVerts
```

<a id="sym-178435"></a>

## ProxyLOD::FQuadricMeshSimplifier::GetNumTris

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 212 · function

```
int ProxyLOD::FQuadricMeshSimplifier::GetNumTris() const
```

AST · строки 212–212

```
212 Возвращает numTris
```

<a id="sym-178436"></a>

## ProxyLOD::FQuadricMeshSimplifier::OutputMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 214 · prototype

```
void ProxyLOD::FQuadricMeshSimplifier::OutputMesh(MeshVertType * Verts,uint32 * Indexes,TArray<int32> * LockedVerts=NULL,int * OutNumVerts=NULL,int * OutNumIndexes=NULL) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178413)

<a id="sym-178437"></a>

## ProxyLOD::FQuadricMeshSimplifier::LockVertFlags

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 217 · prototype

```
void ProxyLOD::FQuadricMeshSimplifier::LockVertFlags(uint32 flag)
```

[Разбор связанной реализации](symbols-0179.md#sym-178465)

<a id="sym-178438"></a>

## ProxyLOD::FQuadricMeshSimplifier::UnlockVertFlags

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 218 · prototype

```
void ProxyLOD::FQuadricMeshSimplifier::UnlockVertFlags(uint32 flag)
```

[Разбор связанной реализации](symbols-0179.md#sym-178466)

<a id="sym-178439"></a>

## ProxyLOD::FQuadricMeshSimplifier::LockTriFlags

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 220 · prototype

```
void ProxyLOD::FQuadricMeshSimplifier::LockTriFlags(uint32 flag)
```

[Разбор связанной реализации](symbols-0179.md#sym-178467)

<a id="sym-178440"></a>

## ProxyLOD::FQuadricMeshSimplifier::UnlockTriFlags

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 221 · prototype

```
void ProxyLOD::FQuadricMeshSimplifier::UnlockTriFlags(uint32 flag)
```

[Разбор связанной реализации](symbols-0179.md#sym-178468)

<a id="sym-178441"></a>

## ProxyLOD::FQuadricMeshSimplifier::GatherUpdates

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 223 · prototype

```
void ProxyLOD::FQuadricMeshSimplifier::GatherUpdates(SimpVertType * v)
```

[Разбор связанной реализации](symbols-0179.md#sym-178404)

<a id="sym-178442"></a>

## ProxyLOD::FQuadricMeshSimplifier::GroupVerts

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 225 · prototype

```
void ProxyLOD::FQuadricMeshSimplifier::GroupVerts()
```

[Разбор связанной реализации](symbols-0179.md#sym-178396)

<a id="sym-178443"></a>

## ProxyLOD::FQuadricMeshSimplifier::GroupEdges

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 226 · prototype

```
void ProxyLOD::FQuadricMeshSimplifier::GroupEdges()
```

[Разбор связанной реализации](symbols-0179.md#sym-178398)

<a id="sym-178444"></a>

## ProxyLOD::FQuadricMeshSimplifier::InitVert

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 228 · prototype

```
void ProxyLOD::FQuadricMeshSimplifier::InitVert(SimpVertType * v)
```

[Разбор связанной реализации](symbols-0179.md#sym-178395)

<a id="sym-178445"></a>

## ProxyLOD::FQuadricMeshSimplifier::GetQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 230 · prototype

```
QuadricType ProxyLOD::FQuadricMeshSimplifier::GetQuadric(SimpVertType * v)
```

[Разбор связанной реализации](symbols-0179.md#sym-178469)

<a id="sym-178446"></a>

## ProxyLOD::FQuadricMeshSimplifier::GetEdgeQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 231 · prototype

```
ProxyLOD::FQuadric ProxyLOD::FQuadricMeshSimplifier::GetEdgeQuadric(SimpVertType * v)
```

[Разбор связанной реализации](symbols-0179.md#sym-178471)

<a id="sym-178447"></a>

## ProxyLOD::FQuadricMeshSimplifier::GetVertIndex

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 234 · prototype

```
uint32 ProxyLOD::FQuadricMeshSimplifier::GetVertIndex(const SimpVertType * vert) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178473)

Комментарий исходника

```
TODO move away from pointers and remove these functions
```

<a id="sym-178448"></a>

## ProxyLOD::FQuadricMeshSimplifier::GetTriIndex

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 235 · prototype

```
uint32 ProxyLOD::FQuadricMeshSimplifier::GetTriIndex(const SimpTriType * tri) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178474)

<a id="sym-178449"></a>

## ProxyLOD::FQuadricMeshSimplifier::GetEdgeIndex

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 236 · prototype

```
uint32 ProxyLOD::FQuadricMeshSimplifier::GetEdgeIndex(const SimpEdgeType * edge) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178475)

<a id="sym-178450"></a>

## ProxyLOD::FQuadricMeshSimplifier::HashPoint

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 238 · prototype

```
uint32 ProxyLOD::FQuadricMeshSimplifier::HashPoint(const FVector & p) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178476)

<a id="sym-178451"></a>

## ProxyLOD::FQuadricMeshSimplifier::HashEdge

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 239 · prototype

```
uint32 ProxyLOD::FQuadricMeshSimplifier::HashEdge(const SimpVertType * u,const SimpVertType * v) const
```

[Разбор связанной реализации](symbols-0179.md#sym-178477)

<a id="sym-178452"></a>

## ProxyLOD::FQuadricMeshSimplifier::FindEdge

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 240 · prototype

```
SimpEdgeType * ProxyLOD::FQuadricMeshSimplifier::FindEdge(const SimpVertType * u,const SimpVertType * v)
```

[Разбор связанной реализации](symbols-0179.md#sym-178478)

<a id="sym-178453"></a>

## ProxyLOD::FQuadricMeshSimplifier::RemoveEdge

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 242 · prototype

```
void ProxyLOD::FQuadricMeshSimplifier::RemoveEdge(SimpEdgeType * edge)
```

[Разбор связанной реализации](symbols-0179.md#sym-178401)

<a id="sym-178454"></a>

## ProxyLOD::FQuadricMeshSimplifier::ReplaceEdgeVert

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 243 · prototype

```
void ProxyLOD::FQuadricMeshSimplifier::ReplaceEdgeVert(const SimpVertType * oldV,const SimpVertType * otherV,SimpVertType * newV)
```

[Разбор связанной реализации](symbols-0179.md#sym-178402)

<a id="sym-178455"></a>

## ProxyLOD::FQuadricMeshSimplifier::CollapseEdgeVert

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 244 · prototype

```
void ProxyLOD::FQuadricMeshSimplifier::CollapseEdgeVert(const SimpVertType * oldV,const SimpVertType * otherV,SimpVertType * newV)
```

[Разбор связанной реализации](symbols-0179.md#sym-178403)

<a id="sym-178456"></a>

## ProxyLOD::FQuadricMeshSimplifier::ComputeNewVerts

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 246 · prototype

```
float ProxyLOD::FQuadricMeshSimplifier::ComputeNewVerts(SimpEdgeType * edge,TArray<MeshVertType,TInlineAllocator<16>> & newVerts)
```

[Разбор связанной реализации](symbols-0179.md#sym-178406)

<a id="sym-178457"></a>

## ProxyLOD::FQuadricMeshSimplifier::ComputeNewVertsPos

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 247 · prototype

```
FVector ProxyLOD::FQuadricMeshSimplifier::ComputeNewVertsPos(SimpEdgeType * edge,TArray<MeshVertType,TInlineAllocator<16>> & newVerts,TArray<QuadricType,TInlineAllocator<16>> & quadrics,ProxyLOD::FQuadric & edgeQuadric)
```

Реализация для этой записи пока не установлена.

<a id="sym-178458"></a>

## ProxyLOD::FQuadricMeshSimplifier::ComputeEdgeCollapseCost

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 249 · prototype

```
float ProxyLOD::FQuadricMeshSimplifier::ComputeEdgeCollapseCost(SimpEdgeType * edge)
```

[Разбор связанной реализации](symbols-0179.md#sym-178407)

<a id="sym-178459"></a>

## ProxyLOD::FQuadricMeshSimplifier::Collapse

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 250 · prototype

```
void ProxyLOD::FQuadricMeshSimplifier::Collapse(SimpEdgeType * edge)
```

[Разбор связанной реализации](symbols-0179.md#sym-178408)

<a id="sym-178460"></a>

## ProxyLOD::FQuadricMeshSimplifier::UpdateTris

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 252 · prototype

```
void ProxyLOD::FQuadricMeshSimplifier::UpdateTris()
```

[Разбор связанной реализации](symbols-0179.md#sym-178409)

<a id="sym-178461"></a>

## ProxyLOD::FQuadricMeshSimplifier::UpdateVerts

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 253 · prototype

```
void ProxyLOD::FQuadricMeshSimplifier::UpdateVerts()
```

[Разбор связанной реализации](symbols-0179.md#sym-178410)

<a id="sym-178462"></a>

## ProxyLOD::FQuadricMeshSimplifier::UpdateEdges

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 254 · prototype

```
void ProxyLOD::FQuadricMeshSimplifier::UpdateEdges()
```

[Разбор связанной реализации](symbols-0179.md#sym-178411)

<a id="sym-178463"></a>

## ProxyLOD::FQuadricMeshSimplifier::CountDegenerates

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 257 · prototype

```
int32 ProxyLOD::FQuadricMeshSimplifier::CountDegenerates() const
```

[Разбор связанной реализации](symbols-0179.md#sym-178412)

<a id="sym-178464"></a>

## ProxyLOD::FQuadricMeshSimplifier::FQuadricMeshSimplifier

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 297 · prototype

```
ProxyLOD::FQuadricMeshSimplifier::FQuadricMeshSimplifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-178465"></a>

## ProxyLOD::FQuadricMeshSimplifier::LockVertFlags

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 303 · function

```
void ProxyLOD::FQuadricMeshSimplifier::LockVertFlags(uint32 f)
```

AST · строки 303–307

```
305 Вызывает checkSlow((vertFlagLock & f) == 0)
306 Обновляет vertFlagLock операцией |= с f
```

<a id="sym-178466"></a>

## ProxyLOD::FQuadricMeshSimplifier::UnlockVertFlags

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 309 · function

```
void ProxyLOD::FQuadricMeshSimplifier::UnlockVertFlags(uint32 f)
```

AST · строки 309–312

```
311 Обновляет vertFlagLock операцией &= с ~f
```

<a id="sym-178467"></a>

## ProxyLOD::FQuadricMeshSimplifier::LockTriFlags

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 314 · function

```
void ProxyLOD::FQuadricMeshSimplifier::LockTriFlags(uint32 f)
```

AST · строки 314–318

```
316 Вызывает checkSlow((triFlagLock & f) == 0)
317 Обновляет triFlagLock операцией |= с f
```

<a id="sym-178468"></a>

## ProxyLOD::FQuadricMeshSimplifier::UnlockTriFlags

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 320 · function

```
void ProxyLOD::FQuadricMeshSimplifier::UnlockTriFlags(uint32 f)
```

AST · строки 320–323

```
322 Обновляет triFlagLock операцией &= с ~f
```

<a id="sym-178469"></a>

## ProxyLOD::FQuadricMeshSimplifier::GetQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 329 · function

```
FQuadricMeshSimplifier::QuadricType ProxyLOD::FQuadricMeshSimplifier::GetQuadric(SimpVertType * v)
```

Границы Ctags · строки 329–341

```
332 Объявляет — const auto TriQuadricFatory = [this](const SimpTriType& tri)->QuadricType { return QuadricType( (FVector)tri.verts[0]->GetPos(), (FVector)tri.verts[1]->GetPos(), (FVector)tri.verts[2]->GetPos(), tri.verts[0]->GetAttributes(), tri.verts[1]->GetAttributes(), tri.verts[2]->GetAttributes(), this->attributeWeights); };
340 Возвращает quadricCache.GetQuadric(v, TriQuadricFatory)
```

<a id="sym-178470"></a>

## ProxyLOD::FQuadricMeshSimplifier::GetQuadric::__anon13b0d4b00202

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 333 · function

```
QuadricType ProxyLOD::FQuadricMeshSimplifier::GetQuadric::__anon13b0d4b00202(const SimpTriType& tri)
```

Лямбда AST · строки 333–338

```
332 Захват лямбды — [this]
334 Возвращает QuadricType( (FVector)tri.verts[0]->GetPos(), (FVector)tri.verts[1]->GetPos(), (FVector)tri.verts[2]->GetPos(), tri.verts[0]->GetAttributes(), tri.verts[1]->GetAttributes(), tri.verts[2]->GetAttributes(), this->attributeWeights)
```

<a id="sym-178471"></a>

## ProxyLOD::FQuadricMeshSimplifier::GetEdgeQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 344 · function

```
ProxyLOD::FQuadric ProxyLOD::FQuadricMeshSimplifier::GetEdgeQuadric(SimpVertType * v)
```

Границы Ctags · строки 344–355

```
347 Объявляет — const auto EdgeQuadricFactory = [this](const FVector& Pos0, const FVector& Pos1, const FVector& Normal)->ProxyLOD::FQuadric { return ProxyLOD::FQuadric(Pos0, Pos1, Normal, 256.f); };
351 Вызывает LockTriFlags(SIMP_MARK1)
352 Объявляет — ProxyLOD::FQuadric Quadric = quadricCache.GetEdgeQuadric(v, EdgeQuadricFactory);
353 Вызывает UnlockTriFlags(SIMP_MARK1)
354 Возвращает Quadric
```

<a id="sym-178472"></a>

## ProxyLOD::FQuadricMeshSimplifier::GetEdgeQuadric::__anon13b0d4b00302

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 348 · function

```
ProxyLOD::FQuadric ProxyLOD::FQuadricMeshSimplifier::GetEdgeQuadric::__anon13b0d4b00302(const FVector& Pos0, const FVector& Pos1, const FVector& Normal)
```

Лямбда AST · строки 348–350

```
347 Захват лямбды — [this]
349 Возвращает ProxyLOD::FQuadric(Pos0, Pos1, Normal, 256.f)
```

<a id="sym-178473"></a>

## ProxyLOD::FQuadricMeshSimplifier::GetVertIndex

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 357 · function

```
uint32 ProxyLOD::FQuadricMeshSimplifier::GetVertIndex(const SimpVertType * vert) const
```

AST · строки 357–361

```
359 Объявляет — ptrdiff_t Index = vert - &sVerts[0];
360 Возвращает (uint32)Index
```

<a id="sym-178474"></a>

## ProxyLOD::FQuadricMeshSimplifier::GetTriIndex

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 363 · function

```
uint32 ProxyLOD::FQuadricMeshSimplifier::GetTriIndex(const SimpTriType * tri) const
```

AST · строки 363–367

```
365 Объявляет — ptrdiff_t Index = tri - &sTris[0];
366 Возвращает (uint32)Index
```

<a id="sym-178475"></a>

## ProxyLOD::FQuadricMeshSimplifier::GetEdgeIndex

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 370 · function

```
uint32 ProxyLOD::FQuadricMeshSimplifier::GetEdgeIndex(const SimpEdgeType * edge) const
```

AST · строки 370–374

```
372 Объявляет — ptrdiff_t Index = edge - &edges[0];
373 Возвращает (uint32)Index
```

<a id="sym-178476"></a>

## ProxyLOD::FQuadricMeshSimplifier::HashPoint

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 376 · function

```
uint32 ProxyLOD::FQuadricMeshSimplifier::HashPoint(const FVector & p) const
```

AST · строки 376–387

```
378 Объявляет — union { float f; uint32 i; } x;
379 Объявляет — union { float f; uint32 i; } y;
380 Объявляет — union { float f; uint32 i; } z;
382 Записывает в x.f значение p.X
383 Записывает в y.f значение p.Y
384 Записывает в z.f значение p.Z
386 Возвращает Murmur32({ x.i, y.i, z.i })
```

<a id="sym-178477"></a>

## ProxyLOD::FQuadricMeshSimplifier::HashEdge

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 390 · function

```
uint32 ProxyLOD::FQuadricMeshSimplifier::HashEdge(const SimpVertType * u,const SimpVertType * v) const
```

AST · строки 390–396

```
392 Объявляет — uint32 ui = GetVertIndex(u);
393 Объявляет — uint32 vi = GetVertIndex(v);
395 Возвращает Murmur32({ FMath::Min(ui, vi), FMath::Max(ui, vi) })
```

<a id="sym-178478"></a>

## ProxyLOD::FQuadricMeshSimplifier::FindEdge

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 399 · function

```
SimpEdgeType * ProxyLOD::FQuadricMeshSimplifier::FindEdge(const SimpVertType * u,const SimpVertType * v)
```

AST · строки 399–412

```
401 Объявляет — uint32 hash = HashEdge(u, v);
402 Цикл — for (uint32 i = edgeHash.First(hash); edgeHash.IsValid(i); i = edgeHash.Next(i))
404   Если ((edges[i].v0 == u && edges[i].v1 == v) || (edges[i].v0 == v && edges[i].v1 == u))
407     Возвращает &edges[i]
411 Возвращает NULL
```

<a id="sym-178479"></a>

## ProxyLOD::FQuadricMeshSimplifier::SimplifyMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 416 · function

```
float ProxyLOD::FQuadricMeshSimplifier::SimplifyMesh(TerminationCriterionType TerminationCriterion)
```

AST с фрагментами · строки 416–681

```
418 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FQuadricMeshSimplifier::SimplifyMesh)
420 Объявляет — SimpVertType* v;
421 Объявляет — SimpEdgeType* e;
423 Объявляет — float maxError = 0.0f;
425 Объявляет — const int32 BatchSize = 4096;
427 Цикл с условием — while (edgeHeap.Num() > 0)
429   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SimplifyMeshBatch)
431   Объявляет — int32 Batch = 0;
432   Цикл — for ( ; Batch < BatchSize && edgeHeap.Num() > 0; ++Batch)
435     Объявляет — uint32 TopIndex = edgeHeap.Top();
437     Объявляет — const float error = edgeHeap.GetKey(TopIndex);
439     Если (TerminationCriterion(numTris, error))
439       Выходит из ближайшего цикла или switch — break;
442     Записывает в maxError значение FMath::Max(maxError, error)
444     Вызывает edgeHeap.Pop()
446     Объявляет — SimpEdgeType* top = &edges[TopIndex];
447     Вызывает check(top)
449     Объявляет — int numEdges = 0;
450     Объявляет — SimpEdgeType* edgeList[32];
452     Объявляет — SimpEdgeType* edge = top;
453     Тело цикла — do
454       Записывает в edgeList[numEdges++] значение edge
455       Записывает в edge значение edge->next
453     Условие продолжения — (edge != top)
460     Объявляет — bool locked = false;
461     Цикл — for (int i = 0; i < numEdges; i++)
463       Записывает в edge значение edgeList[i]
464       Если (edge->v0->TestFlags(SIMP_LOCKED) && edge->v1->TestFlags(SIMP_LOCKED))
466         Записывает в locked значение true
469     Если (locked)
471       Переходит к следующей итерации — continue;
475     Записывает в v значение top->v0
476     Тело цикла — do
477       Вызывает GatherUpdates(v)
478       Записывает в v значение v->next
476     Условие продолжения — (v != top->v0)
481     Записывает в v значение top->v1
482     Тело цикла — do
483       Вызывает GatherUpdates(v)
484       Записывает в v значение v->next
482     Условие продолжения — (v != top->v1)
487     Ветка препроцессора — #if 1
490       Цикл — for (int i = 0; i < numEdges; i++)
492         Если (edgeList[i]->v0->adjTris.Num() == 0 || edgeList[i]->v1->adjTris.Num() == 0)
495           Вызывает RemoveEdge(edgeList[i])
496           Записывает в edgeList[i] значение NULL
498         Иначе
500           Вызывает checkSlow(!edgeList[i]->TestFlags(SIMP_REMOVED))
503       Если (top->v0->adjTris.Num() == 0 || top->v1->adjTris.Num() == 0)
504         Переходит к следующей итерации — continue;
509     Записывает в edge значение top
511     Объявляет — TArray< MeshVertType, TInlineAllocator<16> > newVerts;
512     Вызывает ComputeNewVerts(edge, newVerts)
514     Объявляет — uint32 i = 0;
516     Вызывает LockVertFlags(SIMP_MARK1)
518     Вызывает edge->v0->EnableFlagsGroup(SIMP_MARK1)
519     Вызывает edge->v1->EnableFlagsGroup(SIMP_MARK1)
522     Записывает в e значение edge
523     Тело цикла — do
524       Вызывает checkSlow(e == FindEdge(e->v0, e->v1))
525       Вызывает checkSlow(e->v0->adjTris.Num() > 0)
526       Вызывает checkSlow(e->v1->adjTris.Num() > 0)
528       Записывает в e->v1->vert значение newVerts[i++]
529       Вызывает e->v0->DisableFlags(SIMP_MARK1)
530       Вызывает e->v1->DisableFlags(SIMP_MARK1)
532       Записывает в e значение e->next
523     Условие продолжения — (e != edge)
536     Записывает в v значение edge->v0
537     Тело цикла — do
538       Если (v->TestFlags(SIMP_MARK1))
540         Записывает в v->vert значение newVerts[i++]
541         Вызывает v->DisableFlags(SIMP_MARK1)
543       Записывает в v значение v->next
537     Условие продолжения — (v != edge->v0)
546     Записывает в v значение edge->v1
547     Тело цикла — do
548       Если (v->TestFlags(SIMP_MARK1))
549         Записывает в v->vert значение newVerts[i++]
550         Вызывает v->DisableFlags(SIMP_MARK1)
552       Записывает в v значение v->next
547     Условие продолжения — (v != edge->v1)
555     Вызывает UnlockVertFlags(SIMP_MARK1)
559     Цикл — for (int i = 0; i < numEdges; i++)
561       Записывает в edge значение edgeList[i]
562       Если (!edge)
563         Переходит к следующей итерации — continue;
564       Если (edge->TestFlags(SIMP_REMOVED))
565         Переходит к следующей итерации — continue;
566       Если (edge->v0->adjTris.Num() == 0)
567         Переходит к следующей итерации — continue;
568       Если (edge->v1->adjTris.Num() == 0)
569         Переходит к следующей итерации — continue;
571       Вызывает Collapse(edge)
572       Вызывает RemoveEdge(edge)
578     Записывает в top->v0->next->prev значение top->v1->prev
579     Записывает в top->v1->prev->next значение top->v0->next
580     Записывает в top->v0->next значение top->v1
581     Записывает в top->v1->prev значение top->v0
584     Объявляет — uint32 vertListNum = 0;
585     Объявляет — SimpVertType* vertList[256];
587     Записывает в v значение top->v1
588     Тело цикла — do
589       Записывает в vertList[vertListNum++] значение v
590       Записывает в v значение v->next
588     Условие продолжения — (v != top->v1)
593     Вызывает check(vertListNum <= 256)
595     Цикл — for (uint32 i = 0; i < vertListNum; i++)
597       Записывает в v значение vertList[i]
598       Если (v->TestFlags(SIMP_REMOVED))
601         Записывает в v->prev->next значение v->next
602         Записывает в v->next->prev значение v->prev
603         Записывает в v->next значение v
604         Записывает в v->prev значение v
611     Объявляет — uint32 flags = 0;
613     Записывает в v значение top->v1
614     Тело цикла — do
615       Обновляет flags операцией |= с v->flags & SIMP_LOCKED
616       Записывает в v значение v->next
614     Условие продолжения — (v != top->v1)
619     Записывает в v значение top->v1
620     Тело цикла — do
621       Обновляет v->flags операцией |= с flags
622       Записывает в v значение v->next
620     Условие продолжения — (v != top->v1)
626     Вызывает UpdateTris()
627     Вызывает UpdateVerts()
628     Вызывает UpdateEdges()
631   Если (Batch < BatchSize)
633     Выходит из ближайшего цикла или switch — break;
638 Цикл — for (int i = 0; i < numSTris; i++)
640   Объявляет — SimpTriType* tri = &sTris[i];
642   Если (tri->TestFlags(SIMP_REMOVED))
643     Переходит к следующей итерации — continue;
645   Объявляет — const FVector& p0 = (FVector)tri->verts[0]->GetPos();
646   Объявляет — const FVector& p1 = (FVector)tri->verts[1]->GetPos();
647   Объявляет — const FVector& p2 = (FVector)tri->verts[2]->GetPos();
648   Объявляет — const FVector n = (p2 - p0) ^ (p1 - p0);
650   Если (n.SizeSquared() == 0.0f)
652     Операция — numTris--
653     Вызывает tri->EnableFlags(SIMP_REMOVED)
656     Цикл — for (int j = 0; j < 3; j++)
658       Объявляет — SimpVertType* vert = tri->verts[j];
659       Вызывает vert->adjTris.Remove(tri)
666 Цикл — for (int i = 0; i < numSVerts; i++)
668   Объявляет — SimpVertType* vert = &sVerts[i];
670   Если (vert->TestFlags(SIMP_REMOVED))
671     Переходит к следующей итерации — continue;
673   Если (vert->adjTris.Num() == 0)
675     Операция — numVerts--
676     Вызывает vert->EnableFlags(SIMP_REMOVED)
680 Возвращает maxError
```

<a id="sym-178480"></a>

## ProxyLOD::TQuadricCache::TQuadricCache

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 690 · function

```
ProxyLOD::TQuadricCache::TQuadricCache(int32 NumSVerts,int32 NumSTris)
```

AST · строки 690–700

```
692 Вызывает VertQuadricsValid.Init(false, NumSVerts)
693 Вызывает VertQuadrics.SetNum(NumSVerts)
695 Вызывает TriQuadricsValid.Init(false, NumSTris)
696 Вызывает TriQuadrics.SetNum(NumSTris)
698 Вызывает EdgeQuadricsValid.Init(false, NumSVerts)
699 Вызывает EdgeQuadrics.SetNum(NumSVerts)
```

<a id="sym-178481"></a>

## ProxyLOD::TQuadricCache::RegisterCache

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 704 · function

```
void ProxyLOD::TQuadricCache::RegisterCache(const SimpVertType * VertOffset,const SimpTriType * TriOffset)
```

AST · строки 704–708

```
706 Записывает в sVerts значение VertOffset
707 Записывает в sTris значение TriOffset
```

<a id="sym-178482"></a>

## ProxyLOD::TQuadricCache::GetQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 715 · function

```
QuadricType ProxyLOD::TQuadricCache::GetQuadric(SimpVertType * v,const TriQuadricFatoryType & TriQuadricFactory)
```

AST · строки 715–750

```
718 Объявляет — uint32 VertIndex = GetVertIndex(v);
719 Если (VertQuadricsValid[VertIndex])
721   Возвращает VertQuadrics[VertIndex]
724 Объявляет — QuadricType vertQuadric;
725 Вызывает vertQuadric.Zero()
728 Цикл — for (auto i = v->adjTris.Begin(); i != v->adjTris.End(); ++i)
730   Объявляет — SimpTriType* tri = *i;
731   Объявляет — uint32 TriIndex = GetTriIndex(tri);
732   Если (TriQuadricsValid[TriIndex])
734     Обновляет vertQuadric операцией += с TriQuadrics[TriIndex]
736   Иначе
738     Объявляет — QuadricType triQuadric = TriQuadricFactory(*tri);
739     Обновляет vertQuadric операцией += с triQuadric
741     Записывает в TriQuadricsValid[TriIndex] значение true
742     Записывает в TriQuadrics[TriIndex] значение triQuadric
746 Записывает в VertQuadricsValid[VertIndex] значение true
747 Записывает в VertQuadrics[VertIndex] значение vertQuadric
749 Возвращает vertQuadric
```

<a id="sym-178483"></a>

## ProxyLOD::TQuadricCache::GetEdgeQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 756 · function

```
ProxyLOD::FQuadric ProxyLOD::TQuadricCache::GetEdgeQuadric(SimpVertType * v,const EdgeQuadricFatoryType & EdgeQuadricFatory)
```

AST · строки 756–804

```
759 Объявляет — uint32 VertIndex = GetVertIndex(v);
760 Если (EdgeQuadricsValid[VertIndex])
762   Возвращает EdgeQuadrics[VertIndex]
765 Объявляет — ProxyLOD::FQuadric vertQuadric;
766 Вызывает vertQuadric.Zero()
768 Объявляет — TArray< SimpVertType*, TInlineAllocator<64> > adjVerts;
769 Вызывает v->FindAdjacentVerts(adjVerts)
773 Вызывает v->EnableAdjTriFlags(SIMP_MARK1)
775 Перебор — for (SimpVertType* vert : adjVerts)
777   Объявляет — SimpTriType* face = NULL;
778   Объявляет — int faceCount = 0;
779   Цикл — for (auto j = vert->adjTris.Begin(); j != vert->adjTris.End(); ++j)
781     Объявляет — SimpTriType* tri = *j;
782     Если (tri->TestFlags(SIMP_MARK1))
784       Записывает в face значение tri
785       Операция — faceCount++
789   Если (faceCount == 1)
792     Обновляет vertQuadric операцией += с EdgeQuadricFatory((FVector)v->GetPos(), (FVector)vert->GetPos(), (FVector)face->GetNormal())
797 Вызывает v->DisableAdjTriFlags(SIMP_MARK1)
800 Записывает в EdgeQuadricsValid[VertIndex] значение true
801 Записывает в EdgeQuadrics[VertIndex] значение vertQuadric
803 Возвращает vertQuadric
```

<a id="sym-178484"></a>

## ProxyLOD::TQuadricCache::DirtyVertQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 808 · function

```
void ProxyLOD::TQuadricCache::DirtyVertQuadric(const SimpVertType * v)
```

AST · строки 808–811

```
810 Записывает в VertQuadricsValid[GetVertIndex(v)] значение false
```

<a id="sym-178485"></a>

## ProxyLOD::TQuadricCache::DirtyTriQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 814 · function

```
void ProxyLOD::TQuadricCache::DirtyTriQuadric(const SimpTriType * tri)
```

AST · строки 814–817

```
816 Записывает в TriQuadricsValid[GetTriIndex(tri)] значение false
```

<a id="sym-178486"></a>

## ProxyLOD::TQuadricCache::DirtEdgeQuadric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 820 · function

```
void ProxyLOD::TQuadricCache::DirtEdgeQuadric(const SimpVertType * v)
```

AST · строки 820–823

```
822 Записывает в EdgeQuadricsValid[GetVertIndex(v)] значение false
```

<a id="sym-178487"></a>

## ProxyLOD::TQuadricCache::GetVertIndex

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 826 · function

```
uint32 ProxyLOD::TQuadricCache::GetVertIndex(const SimpVertType * vert) const
```

AST · строки 826–830

```
828 Объявляет — ptrdiff_t Index = vert - &sVerts[0];
829 Возвращает (uint32)Index
```

<a id="sym-178488"></a>

## ProxyLOD::TQuadricCache::GetTriIndex

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODSimplifier.h, строка 833 · function

```
uint32 ProxyLOD::TQuadricCache::GetTriIndex(const SimpTriType * tri) const
```

AST · строки 833–837

```
835 Объявляет — ptrdiff_t Index = tri - &sTris[0];
836 Возвращает (uint32)Index
```

<a id="sym-178489"></a>

## ProxyLOD::Parallel_For

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODThreadedWrappers.h, строка 76 · function

```
void ProxyLOD::Parallel_For(const RangeType & Range,const FunctorType & Functor,const bool bParallel=true)
```

AST с фрагментами · строки 76–94

```
78 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::Parallel_For)
79 Если (bParallel)
82   Вызывает tbb::parallel_for(Range, [&Functor](const RangeType& Range) { // #TODO Investigate why Insights stops working when used //TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::Parallel_For) Functor(Range); })
90 Иначе
92   Вызывает Functor(Range)
```

<a id="sym-178490"></a>

## ProxyLOD::Parallel_For::__anon3ade90f10102

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODThreadedWrappers.h, строка 84 · function

```
ProxyLOD::Parallel_For::__anon3ade90f10102(const RangeType& Range)
```

Лямбда AST · строки 84–88

```
83 Захват лямбды — [&Functor]
87 Вызывает Functor(Range)
```

<a id="sym-178491"></a>

## ProxyLOD::Parallel_Reduce

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODThreadedWrappers.h, строка 129 · function

```
ValueType ProxyLOD::Parallel_Reduce(const RangeType & Range,const ValueType & IdentityValue,const FunctorType & Functor,const ReduceFunctorType & ReduceFunctor,const bool bParallel=true)
```

AST с фрагментами · строки 129–147

```
131 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::Parallel_Reduce)
132 Если (bParallel)
135   Возвращает tbb::parallel_reduce(Range, IdentityValue, [&Functor](const RangeType& Range, ValueType InitialValue) { // #TODO Investigate why Insights stops working when used //TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::Parallel_Reduce) return Functor(Range, InitialValue); }, ReduceFunctor)
143 Иначе
145   Возвращает Functor(Range, IdentityValue)
```

<a id="sym-178492"></a>

## ProxyLOD::Parallel_Reduce::__anon3ade90f10202

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODThreadedWrappers.h, строка 137 · function

```
ProxyLOD::Parallel_Reduce::__anon3ade90f10202(const RangeType& Range, ValueType InitialValue)
```

Лямбда AST · строки 137–141

```
136 Захват лямбды — [&Functor]
140 Возвращает Functor(Range, InitialValue)
```

<a id="sym-178493"></a>

## ProxyLOD::FTaskGroup::FTaskGroup

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODThreadedWrappers.h, строка 166 · function

```
ProxyLOD::FTaskGroup::FTaskGroup()
```

AST · строки 166–166

```
166 Пустое тело функции.
```

<a id="sym-178494"></a>

## ProxyLOD::FTaskGroup::FTaskGroup

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODThreadedWrappers.h, строка 174 · function

```
ProxyLOD::FTaskGroup::FTaskGroup(bool Parallel)
```

AST · строки 174–176

```
175 Инициализирует — :bParallel(Parallel)
176 Пустое тело функции.
```

<a id="sym-178495"></a>

## ProxyLOD::FTaskGroup::Run

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODThreadedWrappers.h, строка 186 · prototype

```
void ProxyLOD::FTaskGroup::Run(const FunctorType & Functor)
```

[Разбор связанной реализации](symbols-0179.md#sym-178498)

Комментарий исходника

```
Enqueue a functor in the task manager. 

NB: The functor will directly run if this task group was constructed with Parallel=false;

@param Functor  - task to run.
```

<a id="sym-178496"></a>

## ProxyLOD::FTaskGroup::RunAndWait

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODThreadedWrappers.h, строка 196 · prototype

```
void ProxyLOD::FTaskGroup::RunAndWait(const FunctorType & Functor)
```

[Разбор связанной реализации](symbols-0179.md#sym-178500)

Комментарий исходника

```
Run the functor on the current thread and wait for any other tasks enqueued by this task group to finish.

NB: The functor will directly run if this task group was constructed with Parallel=false;

@param Functor  - task to run.
```

<a id="sym-178497"></a>

## ProxyLOD::FTaskGroup::Wait

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODThreadedWrappers.h, строка 203 · function

```
void ProxyLOD::FTaskGroup::Wait()
```

AST с фрагментами · строки 203–210

```
205 Если (bParallel)
207   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTaskGroup::Wait)
208   Вызывает TBBTaskGroup.wait()
```

<a id="sym-178498"></a>

## ProxyLOD::FTaskGroup::Run

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODThreadedWrappers.h, строка 218 · function

```
void ProxyLOD::FTaskGroup::Run(const FunctorType & Functor)
```

AST с фрагментами · строки 218–236

```
220 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTaskGroup::Run)
221 Если (bParallel)
224   Вызывает TBBTaskGroup.run( [Functor]() { TRACE_CPUPROFILER_EVENT_SCOPE(FTaskGroup::Run) Functor(); } )
232 Иначе
234   Вызывает Functor()
```

<a id="sym-178499"></a>

## ProxyLOD::FTaskGroup::Run::__anon3ade90f10302

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODThreadedWrappers.h, строка 226 · function

```
ProxyLOD::FTaskGroup::Run::__anon3ade90f10302()
```

Лямбда AST с фрагментами · строки 226–229

```
225 Захват лямбды — [Functor]
227 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTaskGroup::Run)
228 Вызывает Functor()
```

<a id="sym-178500"></a>

## ProxyLOD::FTaskGroup::RunAndWait

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODThreadedWrappers.h, строка 239 · function

```
void ProxyLOD::FTaskGroup::RunAndWait(const FunctorType & Functor)
```

AST с фрагментами · строки 239–256

```
241 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTaskGroup::RunAndWait)
242 Если (bParallel)
245   Вызывает TBBTaskGroup.run_and_wait( [&Functor]() { TRACE_CPUPROFILER_EVENT_SCOPE(FTaskGroup::RunAndWait) Functor(); })
252 Иначе
254   Вызывает Functor()
```

<a id="sym-178501"></a>

## ProxyLOD::FTaskGroup::RunAndWait::__anon3ade90f10402

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODThreadedWrappers.h, строка 247 · function

```
ProxyLOD::FTaskGroup::RunAndWait::__anon3ade90f10402()
```

Лямбда AST с фрагментами · строки 247–250

```
246 Захват лямбды — [&Functor]
248 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTaskGroup::RunAndWait)
249 Вызывает Functor()
```

<a id="sym-178502"></a>

## ProxyLOD::Dot

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 31 · prototype

```
double ProxyLOD::Dot(const DVec2d & V0,const DVec2d & V1)
```

Комментарий исходника

```
Vetor-like fucnctions.
```

<a id="sym-178503"></a>

## ProxyLOD::LengthSqr

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 32 · prototype

```
double ProxyLOD::LengthSqr(const DVec2d & V)
```

[Разбор связанной реализации](symbols-0179.md#sym-178515)

<a id="sym-178504"></a>

## ProxyLOD::Length

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 33 · prototype

```
double ProxyLOD::Length(const DVec2d & V)
```

[Разбор связанной реализации](symbols-0179.md#sym-178516)

<a id="sym-178505"></a>

## ProxyLOD::Normalize

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 34 · prototype

```
void ProxyLOD::Normalize(DVec2d & V)
```

[Разбор связанной реализации](symbols-0179.md#sym-178517)

<a id="sym-178506"></a>

## ProxyLOD::Scale

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 35 · prototype

```
DVec2d ProxyLOD::Scale(const double ScaleValue,const DVec2d & InV)
```

Реализация для этой записи пока не установлена.

<a id="sym-178507"></a>

## ProxyLOD::Scale

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 36 · prototype

```
DVec2d ProxyLOD::Scale(const DVec2d & InV,const double ScaleValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-178508"></a>

## ProxyLOD::Subtract

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 37 · prototype

```
DVec2d ProxyLOD::Subtract(const DVec2d & V0,const DVec2d & V1)
```

Реализация для этой записи пока не установлена.

<a id="sym-178509"></a>

## ProxyLOD::Add

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 38 · prototype

```
DVec2d ProxyLOD::Add(const DVec2d & V0,const DVec2d & V1)
```

Реализация для этой записи пока не установлена.

<a id="sym-178510"></a>

## ProxyLOD::ComputeBBox

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 49 · prototype

```
void ProxyLOD::ComputeBBox(const DTriangle2d & Triangle,DVec2d & OutBBMin,DVec2d & OutBBMax)
```

Комментарий исходника

```
Compute the axis aligned bounding box of a two-dimensional triangle.  Returned in the form of min and max corners.

 @param  Triangle      The input 2d triangle.
 @param  OutMin        Resulting Min corner
 @param  OutMax        Resulting Max cornner
```

<a id="sym-178511"></a>

## ProxyLOD::SqrDistanceToSegment

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 61 · prototype

```
double ProxyLOD::SqrDistanceToSegment(const DVec2d & VertA,const DVec2d & VertB,const DVec2d & Position)
```

Комментарий исходника

```
Compute the square distance from the input Position to the line segment defined by the two vertices (A and B)

 @param  VertA     The start of the line segment.
 @param  VertB     The end of the line segment.
 @param  Position  Location of point from which to measure the square distance.

 @return The shortest distance between the location of Position and the line segment.
```

<a id="sym-178512"></a>

## ProxyLOD::SqrDistanceToSegment

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 75 · prototype

```
void ProxyLOD::SqrDistanceToSegment(const DVec2d & VertA,const DVec2d & VertB,const DVec2d & Position,DVec2d & OutProjectedPoint,double & OutDstSqr)
```

Комментарий исходника

```
Compute the square distance to a line segment and the closest point on the segment
```

<a id="sym-178513"></a>

## ProxyLOD::ScaledDistanceToLine

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 90 · prototype

```
double ProxyLOD::ScaledDistanceToLine(const DVec2d & A,const DVec2d & B,const DVec2d & Point)
```

[Разбор связанной реализации](symbols-0179.md#sym-178525)

Комментарий исходника

```
Compute the scaled, signed distance from the line  defined by the segment AB to the point P.  Will be positive if P is
to the left of the line, and negative if to the right.
This is the implicit function for a line between A and B, evaluated at Point.  The units of the result are length
of the original line segment ( hence the "scaled" aspect of the result).

@param   A, 2-d point that defines the start of the segment.
@param   B, 2-d point that defines the end of the segment.
@param   Point, location from which to measure the shortest distance.

@return  Scaled, signed distance.
```

<a id="sym-178514"></a>

## ProxyLOD::Dot

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 97 · function

```
double ProxyLOD::Dot(const ProxyLOD::DVec2d & V0,const ProxyLOD::DVec2d & V1)
```

AST · строки 97–101

```
99 Объявляет — double Result = V0[0] * V1[0] + V0[1] * V1[1];
100 Возвращает Result
```

<a id="sym-178515"></a>

## ProxyLOD::LengthSqr

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 103 · function

```
double ProxyLOD::LengthSqr(const DVec2d & V)
```

Возвращает результат Dot с аргументами V, V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает Dot(V, V)
```

<a id="sym-178516"></a>

## ProxyLOD::Length

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 107 · function

```
double ProxyLOD::Length(const DVec2d & V)
```

AST · строки 107–111

```
109 Объявляет — double LengthSqrValue = LengthSqr(V);
110 Возвращает FMath::Sqrt(LengthSqrValue)
```

<a id="sym-178517"></a>

## ProxyLOD::Normalize

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 112 · function

```
void ProxyLOD::Normalize(DVec2d & V)
```

AST · строки 112–117

```
114 Объявляет — double LengthValue = Length(V);
115 Обновляет V[0] операцией /= с LengthValue
116 Обновляет V[1] операцией /= с LengthValue
```

<a id="sym-178518"></a>

## ProxyLOD::Scale

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 119 · function

```
ProxyLOD::DVec2d ProxyLOD::Scale(const double ScaleValue,const ProxyLOD::DVec2d & InV)
```

AST · строки 119–125

```
121 Объявляет — DVec2d V = InV;
122 Обновляет V[0] операцией *= с ScaleValue
123 Обновляет V[1] операцией *= с ScaleValue
124 Возвращает V
```

<a id="sym-178519"></a>

## ProxyLOD::Scale

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 126 · function

```
ProxyLOD::DVec2d ProxyLOD::Scale(const ProxyLOD::DVec2d & InV,const double ScaleValue)
```

Возвращает результат Scale с аргументами ScaleValue, InV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает Scale(ScaleValue, InV)
```

<a id="sym-178520"></a>

## ProxyLOD::Subtract

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 131 · function

```
ProxyLOD::DVec2d ProxyLOD::Subtract(const ProxyLOD::DVec2d & V0,const ProxyLOD::DVec2d & V1)
```

AST · строки 131–135

```
133 Объявляет — DVec2d Result{ { V0[0] - V1[0], V0[1] - V1[1] } };
134 Возвращает Result
```

<a id="sym-178521"></a>

## ProxyLOD::Add

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 137 · function

```
ProxyLOD::DVec2d ProxyLOD::Add(const ProxyLOD::DVec2d & V0,const ProxyLOD::DVec2d & V1)
```

AST · строки 137–141

```
139 Объявляет — DVec2d Result{ { V0[0] + V1[0], V0[1] + V1[1] } };
140 Возвращает Result
```

<a id="sym-178522"></a>

## ProxyLOD::ComputeBBox

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 143 · function

```
void ProxyLOD::ComputeBBox(const ProxyLOD::DTriangle2d & Triangle,ProxyLOD::DVec2d & OutBBMin,ProxyLOD::DVec2d & OutBBMax)
```

AST · строки 143–159

```
145 Записывает в OutBBMin значение { std::numeric_limits<double>::max(), std::numeric_limits<double>::max() }
146 Записывает в OutBBMax значение { std::numeric_limits<double>::lowest(), std::numeric_limits<double>::lowest() }
148 Цикл — for (uint32 V = 0; V < 3; ++V)
150   Объявляет — const DVec2d& Vertex = Triangle[V];
152   Записывает в OutBBMin[0] значение FMath::Min(OutBBMin[0], Vertex[0])
153   Записывает в OutBBMin[1] значение FMath::Min(OutBBMin[1], Vertex[1])
155   Записывает в OutBBMax[0] значение FMath::Max(OutBBMax[0], Vertex[0])
156   Записывает в OutBBMax[1] значение FMath::Max(OutBBMax[1], Vertex[1])
```

<a id="sym-178523"></a>

## ProxyLOD::SqrDistanceToSegment

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 161 · function

```
double ProxyLOD::SqrDistanceToSegment(const ProxyLOD::DVec2d & VertA,const ProxyLOD::DVec2d & VertB,const ProxyLOD::DVec2d & Position)
```

AST · строки 161–203

```
163 Объявляет — double OutDstSqr = std::numeric_limits<double>::max();
168 Объявляет — DVec2d TmpVector = Subtract(Position, VertA);
169 Объявляет — double TmpOutDstSqr = LengthSqr(TmpVector);
170 Записывает в OutDstSqr значение FMath::Min(TmpOutDstSqr, OutDstSqr)
172 Записывает в TmpVector значение Subtract(Position, VertB)
173 Записывает в TmpOutDstSqr значение LengthSqr(TmpVector)
174 Записывает в OutDstSqr значение FMath::Min(TmpOutDstSqr, OutDstSqr)
181 Объявляет — DVec2d Edge = Subtract(VertB, VertA);
182 Объявляет — const double EdgeLength = Length(Edge);
183 Вызывает Normalize(Edge)
187 Объявляет — DVec2d Ray = Subtract(Position, VertA);
189 Объявляет — double RayDotEdge = Dot(Ray, Edge);
192 Если (RayDotEdge > 0. && RayDotEdge < EdgeLength)
195   Объявляет — const DVec2d TangentToEdge = Scale(Edge, RayDotEdge);
196   Объявляет — const DVec2d NormalToEdge = Subtract(Ray, TangentToEdge);
197   Объявляет — double DstToEdgeSqr = LengthSqr(NormalToEdge);
198   Записывает в OutDstSqr значение FMath::Min(OutDstSqr, DstToEdgeSqr)
202 Возвращает OutDstSqr
```

<a id="sym-178524"></a>

## ProxyLOD::SqrDistanceToSegment

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 205 · function

```
void ProxyLOD::SqrDistanceToSegment(const ProxyLOD::DVec2d & VertA,const ProxyLOD::DVec2d & VertB,const ProxyLOD::DVec2d & Position,ProxyLOD::DVec2d & OutProjectedPoint,double & OutDstSqr)
```

AST · строки 205–258

```
210 Объявляет — DVec2d TmpVector = Subtract(Position, VertA);
211 Объявляет — double TmpOutDstSqr = LengthSqr(TmpVector);
213 Если (TmpOutDstSqr < OutDstSqr)
215   Записывает в OutDstSqr значение TmpOutDstSqr
216   Записывает в OutProjectedPoint значение VertA
219 Записывает в TmpVector значение Subtract(Position, VertB)
220 Записывает в TmpOutDstSqr значение LengthSqr(TmpVector)
222 Если (TmpOutDstSqr < OutDstSqr)
224   Записывает в OutDstSqr значение TmpOutDstSqr
225   Записывает в OutProjectedPoint значение VertB
233 Объявляет — DVec2d Edge = Subtract(VertB, VertA);
234 Объявляет — const double EdgeLength = Length(Edge);
235 Вызывает Normalize(Edge)
239 Объявляет — DVec2d Ray = Subtract(Position, VertA);
241 Объявляет — double RayDotEdge = Dot(Ray, Edge);
244 Если (RayDotEdge > 0. && RayDotEdge < EdgeLength)
247   Объявляет — const DVec2d TangentToEdge = Scale(Edge, RayDotEdge);
248   Объявляет — const DVec2d NormalToEdge = Subtract(Ray, TangentToEdge);
249   Объявляет — double DstToEdgeSqr = LengthSqr(NormalToEdge);
251   Если (DstToEdgeSqr < OutDstSqr)
253     Записывает в OutDstSqr значение DstToEdgeSqr
254     Записывает в OutProjectedPoint значение Add(TangentToEdge, VertA)
```

<a id="sym-178525"></a>

## ProxyLOD::ScaledDistanceToLine

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODTwoDTriangleUtilities.h, строка 260 · function

```
double ProxyLOD::ScaledDistanceToLine(const DVec2d & A,const DVec2d & B,const DVec2d & Point)
```

AST · строки 260–263

```
262 Возвращает (Point[0] - A[0]) * (A[1] - B[1]) + (B[0] - A[0]) * (Point[1] - A[1])
```

<a id="sym-178526"></a>

## FPositionOnlyVertex::FPositionOnlyVertex

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 21 · function

```
FPositionOnlyVertex::FPositionOnlyVertex()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-178527"></a>

## FPositionOnlyVertex::FPositionOnlyVertex

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 26 · function

```
FPositionOnlyVertex::FPositionOnlyVertex(const FPositionOnlyVertex & OtherVert)
```

AST · строки 26–29

```
26 Инициализирует — : MaterialIndex(OtherVert.MaterialIndex), Position(OtherVert.Position)
29 Пустое тело функции.
```

<a id="sym-178528"></a>

## FPositionOnlyVertex::NumAttributes

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 33 · function

```
uint32 FPositionOnlyVertex::NumAttributes()
```

AST · строки 33–35

```
34 Возвращает FPositionOnlyVertex::NumAttributesValue
```

<a id="sym-178529"></a>

## FPositionOnlyVertex::GetPos

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 38 · function

```
FVector3f & FPositionOnlyVertex::GetPos()
```

Границы Ctags · строки 38–38

```
38 Возвращает Position
```

<a id="sym-178530"></a>

## FPositionOnlyVertex::GetPos

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 39 · function

```
const FVector3f & FPositionOnlyVertex::GetPos() const
```

Границы Ctags · строки 39–39

```
39 Возвращает Position
```

<a id="sym-178531"></a>

## FPositionOnlyVertex::GetAttributes

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 42 · function

```
float * FPositionOnlyVertex::GetAttributes()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 42–42

```
42 Возвращает nullptr
```

<a id="sym-178532"></a>

## FPositionOnlyVertex::GetAttributes

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 43 · function

```
const float * FPositionOnlyVertex::GetAttributes() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 43–43

```
43 Возвращает nullptr
```

<a id="sym-178533"></a>

## FPositionOnlyVertex::Correct

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 46 · function

```
void FPositionOnlyVertex::Correct()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-178534"></a>

## FPositionOnlyVertex::operator ==

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 49 · function

```
bool FPositionOnlyVertex::operator ==(const VertType & OtherVert) const
```

AST · строки 49–58

```
51 Объявляет — bool Result = true;
52 Если (Position != OtherVert.Position)
54   Записывает в Result значение false
57 Возвращает Result
```

<a id="sym-178535"></a>

## FPositionOnlyVertex::operator !=

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 59 · function

```
bool FPositionOnlyVertex::operator !=(const VertType & OtherVert)
```

AST · строки 59–62

```
61 Возвращает !(*this == OtherVert)
```

<a id="sym-178536"></a>

## FPositionOnlyVertex::operator +

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 64 · function

```
VertType FPositionOnlyVertex::operator +(const VertType & OtherVert) const
```

AST · строки 64–71

```
66 Объявляет — VertType Result(*this);
68 Обновляет Result.Position операцией += с OtherVert.Position
70 Возвращает Result
```

<a id="sym-178537"></a>

## FPositionOnlyVertex::operator -

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 74 · function

```
VertType FPositionOnlyVertex::operator -(const VertType & OtherVert) const
```

AST · строки 74–81

```
76 Объявляет — VertType Result(*this);
78 Обновляет Result.Position операцией -= с OtherVert.Position
80 Возвращает Result
```

<a id="sym-178538"></a>

## FPositionOnlyVertex::operator *

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 84 · function

```
VertType FPositionOnlyVertex::operator *(const float Scalar) const
```

AST · строки 84–90

```
86 Объявляет — VertType Result(*this);
87 Обновляет Result.Position операцией *= с Scalar
89 Возвращает Result
```

<a id="sym-178539"></a>

## FPositionOnlyVertex::operator /

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 93 · function

```
VertType FPositionOnlyVertex::operator /(const float Scalar) const
```

AST · строки 93–97

```
95 Объявляет — float ia = 1.0f / Scalar;
96 Возвращает (*this) * ia
```

<a id="sym-178540"></a>

## FPositionNormalVertex::FPositionNormalVertex

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 109 · function

```
FPositionNormalVertex::FPositionNormalVertex()
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-178541"></a>

## FPositionNormalVertex::NumAttributes

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 121 · function

```
uint32 FPositionNormalVertex::NumAttributes()
```

AST · строки 121–125

```
124 Возвращает (sizeof(VertType) - sizeof(uint32) - sizeof(FVector3f)) / sizeof(float)
```

<a id="sym-178542"></a>

## FPositionNormalVertex::GetMaterialIndex

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 128 · function

```
uint32 FPositionNormalVertex::GetMaterialIndex() const
```

AST · строки 128–128

```
128 Возвращает MaterialIndex
```

<a id="sym-178543"></a>

## FPositionNormalVertex::GetPos

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 129 · function

```
FVector3f & FPositionNormalVertex::GetPos()
```

Границы Ctags · строки 129–129

```
129 Возвращает Position
```

<a id="sym-178544"></a>

## FPositionNormalVertex::GetPos

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 130 · function

```
const FVector3f & FPositionNormalVertex::GetPos() const
```

Границы Ctags · строки 130–130

```
130 Возвращает Position
```

<a id="sym-178545"></a>

## FPositionNormalVertex::GetAttributes

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 131 · function

```
float * FPositionNormalVertex::GetAttributes()
```

AST · строки 131–131

```
131 Возвращает (float*)&Normal
```

<a id="sym-178546"></a>

## FPositionNormalVertex::GetAttributes

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 132 · function

```
const float * FPositionNormalVertex::GetAttributes() const
```

AST · строки 132–132

```
132 Возвращает (const float*)&Normal
```

<a id="sym-178547"></a>

## FPositionNormalVertex::Correct

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 135 · function

```
void FPositionNormalVertex::Correct()
```

Передаёт управление Normal.Normalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–135

```
135 Вызывает Normal.Normalize()
```

<a id="sym-178548"></a>

## FPositionNormalVertex::operator ==

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 138 · function

```
bool FPositionNormalVertex::operator ==(const VertType & OtherVert) const
```

AST · строки 138–149

```
140 Объявляет — bool Result = true;
141 Если (MaterialIndex != OtherVert.MaterialIndex || Position != OtherVert.Position || Normal != OtherVert.Normal)
145   Записывает в Result значение false
148 Возвращает Result
```

<a id="sym-178549"></a>

## FPositionNormalVertex::operator !=

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 150 · function

```
bool FPositionNormalVertex::operator !=(const VertType & OtherVert)
```

AST · строки 150–153

```
152 Возвращает !(*this == OtherVert)
```

<a id="sym-178550"></a>

## FPositionNormalVertex::operator +

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 158 · function

```
VertType FPositionNormalVertex::operator +(const VertType & OtherVert) const
```

AST · строки 158–166

```
160 Объявляет — VertType Result(*this);
162 Обновляет Result.Position операцией += с OtherVert.Position
163 Обновляет Result.Normal операцией += с OtherVert.Normal
165 Возвращает Result
```

<a id="sym-178551"></a>

## FPositionNormalVertex::operator -

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 169 · function

```
VertType FPositionNormalVertex::operator -(const VertType & OtherVert) const
```

AST · строки 169–177

```
171 Объявляет — VertType Result(*this);
173 Обновляет Result.Position операцией -= с OtherVert.Position
174 Обновляет Result.Normal операцией -= с OtherVert.Normal
176 Возвращает Result
```

<a id="sym-178552"></a>

## FPositionNormalVertex::operator *

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 180 · function

```
VertType FPositionNormalVertex::operator *(const float Scalar) const
```

AST · строки 180–187

```
182 Объявляет — VertType Result(*this);
183 Обновляет Result.Position операцией *= с Scalar
184 Обновляет Result.Normal операцией *= с Scalar
186 Возвращает Result
```

<a id="sym-178553"></a>

## FPositionNormalVertex::operator /

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVertexTypes.h, строка 190 · function

```
VertType FPositionNormalVertex::operator /(const float Scalar) const
```

AST · строки 190–194

```
192 Объявляет — float ia = 1.0f / Scalar;
193 Возвращает (*this) * ia
```

<a id="sym-178554"></a>

## FProxyLODVolumeImpl::FProxyLODVolumeImpl

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 29 · function

```
FProxyLODVolumeImpl::FProxyLODVolumeImpl()
```

AST · строки 29–32

```
30 Инициализирует — : VoxelSize(0.0)
31 Пустое тело функции.
```

<a id="sym-178555"></a>

## FProxyLODVolumeImpl::~FProxyLODVolumeImpl

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 34 · function

```
FProxyLODVolumeImpl::~FProxyLODVolumeImpl()
```

AST · строки 34–39

```
36 Вызывает SDFVolume.reset()
37 Вызывает SrcPolyIndexGrid.reset()
38 Вызывает Sampler.reset()
```

<a id="sym-178556"></a>

## FProxyLODVolumeImpl::Initialize

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 41 · function

```
bool FProxyLODVolumeImpl::Initialize(const TArray<FMeshMergeData> & Geometry,float Accuracy)
```

AST · строки 41–45

```
43 Объявляет — FMeshDescriptionArrayAdapter SrcGeometryAdapter(Geometry);
44 Возвращает Initialize(SrcGeometryAdapter, Accuracy)
```

<a id="sym-178557"></a>

## FProxyLODVolumeImpl::Initialize

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 47 · function

```
bool FProxyLODVolumeImpl::Initialize(const TArray<FInstancedMeshMergeData> & Geometry,float Accuracy)
```

AST · строки 47–51

```
49 Объявляет — FMeshDescriptionArrayAdapter SrcGeometryAdapter(Geometry);
50 Возвращает Initialize(SrcGeometryAdapter, Accuracy)
```

<a id="sym-178558"></a>

## FProxyLODVolumeImpl::GetVoxelSize

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 53 · function

```
double FProxyLODVolumeImpl::GetVoxelSize() const
```

AST · строки 53–56

```
55 Возвращает VoxelSize
```

<a id="sym-178559"></a>

## FProxyLODVolumeImpl::GetBBoxSize

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 58 · function

```
FVector3i FProxyLODVolumeImpl::GetBBoxSize() const
```

AST · строки 58–68

```
60 Если (SDFVolume == nullptr)
62   Возвращает FVector3i(0,0,0)
65 Объявляет — openvdb::math::Coord VolumeBBoxSize = SDFVolume->evalActiveVoxelDim();
67 Возвращает FVector3i(VolumeBBoxSize.x(), VolumeBBoxSize.y(), VolumeBBoxSize.z())
```

<a id="sym-178560"></a>

## FProxyLODVolumeImpl::CloseGaps

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 70 · function

```
void FProxyLODVolumeImpl::CloseGaps(const double GapRadius,const int32 MaxDilations)
```

Передаёт управление ProxyLOD::CloseGaps с аргументами SDFVolume, GapRadius, MaxDilations. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает ProxyLOD::CloseGaps(SDFVolume, GapRadius, MaxDilations)
```

<a id="sym-178561"></a>

## FProxyLODVolumeImpl::QueryDistance

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 75 · function

```
float FProxyLODVolumeImpl::QueryDistance(const FVector & Point) const
```

AST · строки 75–78

```
77 Возвращает Sampler->wsSample(openvdb::Vec3R(Point.X, Point.Y, Point.Z))
```

<a id="sym-178562"></a>

## FProxyLODVolumeImpl::ConvertToRawMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 80 · function

```
void FProxyLODVolumeImpl::ConvertToRawMesh(FMeshDescription & OutRawMesh) const
```

AST · строки 80–86

```
83 Объявляет — FAOSMesh AOSMeshedVolume;
84 Вызывает ProxyLOD::SDFVolumeToMesh(SDFVolume, 0.0, 0.0, AOSMeshedVolume)
85 Вызывает ProxyLOD::ConvertMesh(AOSMeshedVolume, OutRawMesh)
```

<a id="sym-178563"></a>

## FProxyLODVolumeImpl::ExpandNarrowBand

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 88 · function

```
void FProxyLODVolumeImpl::ExpandNarrowBand(float ExteriorWidth,float InteriorWidth)
```

AST · строки 88–119

```
90 Объявляет — using namespace openvdb::tools;
92 Объявляет — FMeshDescription RawMesh;
93 Вызывает FStaticMeshAttributes(RawMesh).Register()
94 Вызывает ConvertToRawMesh(RawMesh)
95 Объявляет — FMeshDescriptionAdapter MeshAdapter(RawMesh, SDFVolume->transform());
97 Объявляет — openvdb::FloatGrid::Ptr NewSDFVolume;
98 Объявляет — openvdb::Int32Grid::Ptr NewSrcPolyIndexGrid;
100 Защищённый блок — try
102   Записывает в NewSrcPolyIndexGrid значение openvdb::Int32Grid::create()
103   Записывает в NewSDFVolume значение openvdb::tools::meshToVolume<openvdb::FloatGrid>(MeshAdapter, MeshAdapter.GetTransform(), ExteriorWidth / VoxelSize, InteriorWidth / VoxelSize, 0, NewSrcPolyIndexGrid.get())
105   Записывает в SDFVolume значение NewSDFVolume
106   Записывает в SrcPolyIndexGrid значение NewSrcPolyIndexGrid
109   Вызывает openvdb::tools::pruneLevelSet(SDFVolume->tree(), float(ExteriorWidth / VoxelSize), float(-InteriorWidth / VoxelSize))
111   Обработчик исключения — catch (std::bad_alloc&)
113     Вызывает NewSDFVolume.reset()
114     Вызывает NewSrcPolyIndexGrid.reset()
115     Завершает вызов без значения
118 Вызывает Sampler.reset(new openvdb::tools::GridSampler<openvdb::FloatGrid, openvdb::tools::PointSampler>(*SDFVolume))
```

<a id="sym-178564"></a>

## FProxyLODVolumeImpl::Initialize

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 122 · function

```
bool FProxyLODVolumeImpl::Initialize(FMeshDescriptionArrayAdapter & InSrcGeometryAdapter,float Accuracy)
```

AST · строки 122–140

```
124 Объявляет — OpenVDBTransform::Ptr XForm = OpenVDBTransform::createLinearTransform(Accuracy);
125 Вызывает InSrcGeometryAdapter.SetTransform(XForm)
127 Записывает в VoxelSize значение InSrcGeometryAdapter.GetTransform().voxelSize()[0]
129 Записывает в SrcPolyIndexGrid значение openvdb::Int32Grid::create()
131 Если (!ProxyLOD::MeshToSDFVolume(InSrcGeometryAdapter, InSrcGeometryAdapter.GetTransform(), SDFVolume, SrcPolyIndexGrid.get()))
133   Вызывает SrcPolyIndexGrid.reset()
134   Возвращает false
137 Вызывает Sampler.reset(new openvdb::tools::GridSampler<openvdb::FloatGrid, openvdb::tools::PointSampler>(*SDFVolume))
139 Возвращает true
```

<a id="sym-178565"></a>

## IProxyLODVolume::FVector3i::MinIndex

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 148 · function

```
int32 IProxyLODVolume::FVector3i::MinIndex() const
```

Границы Ctags · строки 148–151

```
150 Возвращает (int32)openvdb::math::MinIndex(openvdb::math::Coord(X, Y, X))
```

<a id="sym-178566"></a>

## IProxyLODVolume::CreateSDFVolumeFromMeshArray

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 153 · function

```
TUniquePtr<IProxyLODVolume> IProxyLODVolume::CreateSDFVolumeFromMeshArray(const TArray<FMeshMergeData> & Geometry,float Step)
```

AST · строки 153–163

```
155 Объявляет — TUniquePtr<FProxyLODVolumeImpl> Volume = MakeUnique<FProxyLODVolumeImpl>();
157 Если (Volume == nullptr || !Volume->Initialize(Geometry, Step))
159   Возвращает nullptr
162 Возвращает Volume
```

<a id="sym-178567"></a>

## IProxyLODVolume::CreateSDFVolumeFromMeshArray

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 165 · function

```
TUniquePtr<IProxyLODVolume> IProxyLODVolume::CreateSDFVolumeFromMeshArray(const TArray<FInstancedMeshMergeData> & Geometry,float Step)
```

AST · строки 165–175

```
167 Объявляет — TUniquePtr<FProxyLODVolumeImpl> Volume = MakeUnique<FProxyLODVolumeImpl>();
169 Если (Volume == nullptr || !Volume->Initialize(Geometry, Step))
171   Возвращает nullptr
174 Возвращает Volume
```

<a id="sym-178568"></a>

## FPolygonSoup::FPolygonSoup

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 180 · prototype

```
FPolygonSoup::FPolygonSoup(const TArray<FMeshDescriptionAdapter> & AdapterArray,double VoxelSize)
```

[Разбор связанной реализации](symbols-0179.md#sym-178575)

<a id="sym-178569"></a>

## FPolygonSoup::polygonCount

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 183 · function

```
size_t FPolygonSoup::polygonCount() const
```

AST · строки 183–183

```
183 Возвращает NumPolys
```

<a id="sym-178570"></a>

## FPolygonSoup::pointCount

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 186 · function

```
size_t FPolygonSoup::pointCount() const
```

AST · строки 186–186

```
186 Возвращает NumVerts
```

<a id="sym-178571"></a>

## FPolygonSoup::vertexCount

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 189 · function

```
size_t FPolygonSoup::vertexCount(size_t n) const
```

AST · строки 189–189

```
189 Возвращает 3
```

<a id="sym-178572"></a>

## FPolygonSoup::getIndexSpacePoint

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 192 · function

```
void FPolygonSoup::getIndexSpacePoint(size_t FaceNumber,size_t CornerNumber,openvdb::Vec3d & pos) const
```

AST · строки 192–198

```
194 Объявляет — int32 AdapterIdx = PolyIdxToAdapter[FaceNumber];
195 Объявляет — int32 Offset = AdapterToOffset[AdapterIdx];
197 Вызывает Adapters[AdapterIdx].getIndexSpacePoint(FaceNumber - Offset, CornerNumber, pos)
```

<a id="sym-178573"></a>

## FPolygonSoup::Transform

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 200 · function

```
const OpenVDBTransform & FPolygonSoup::Transform() const
```

Границы Ctags · строки 200–200

```
200 Возвращает *Xform
```

<a id="sym-178574"></a>

## FPolygonSoup::FPolygonSoup

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 204 · prototype

```
FPolygonSoup::FPolygonSoup()
```

Реализация для этой записи пока не установлена.

<a id="sym-178575"></a>

## FPolygonSoup::FPolygonSoup

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 216 · function

```
FPolygonSoup::FPolygonSoup(const TArray<FMeshDescriptionAdapter> & AdapterArray,double VoxelSize)
```

AST · строки 216–248

```
219 Записывает в Xform значение OpenVDBTransform::createLinearTransform(VoxelSize)
221 Объявляет — int32 NumMeshes = AdapterArray.Num();
222 Вызывает Adapters.Reserve(NumMeshes)
224 Записывает в NumPolys значение 0
225 Записывает в NumVerts значение 0
226 Перебор — for (auto& Adapter : AdapterArray)
228   Вызывает Adapters.Add(Adapter)
229   Обновляет NumPolys операцией += с Adapter.polygonCount()
230   Обновляет NumVerts операцией += с Adapter.pointCount()
233 Вызывает AdapterToOffset.AddZeroed(NumMeshes + 1)
234 Цикл — for (int32 i = 1; i < NumMeshes + 1; ++i)
236   Записывает в AdapterToOffset[i] значение AdapterToOffset[i-1] + AdapterArray[i - 1].polygonCount()
239 Вызывает PolyIdxToAdapter.Reserve(NumPolys)
240 Цикл — for (int32 i = 0; i < NumMeshes; ++i)
242   Объявляет — int32 np = AdapterArray[i].polygonCount();
243   Цикл — for (int32 j = 0; j < np; ++j)
245     Вызывает PolyIdxToAdapter.Add(i)
```

<a id="sym-178576"></a>

## FVoxelBasedCSGImpl::FVoxelBasedCSGImpl

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 257 · function

```
FVoxelBasedCSGImpl::FVoxelBasedCSGImpl()
```

AST · строки 257–263

```
259 Вызывает openvdb::initialize()
261 Объявляет — double VoxelSize = 0.1;
262 Записывает в XForm значение OpenVDBTransform::createLinearTransform(VoxelSize)
```

<a id="sym-178577"></a>

## FVoxelBasedCSGImpl::FVoxelBasedCSGImpl

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 265 · function

```
FVoxelBasedCSGImpl::FVoxelBasedCSGImpl(double VoxelSize)
```

AST · строки 265–270

```
267 Вызывает openvdb::initialize()
269 Записывает в XForm значение OpenVDBTransform::createLinearTransform(VoxelSize)
```

<a id="sym-178578"></a>

## FVoxelBasedCSGImpl::~FVoxelBasedCSGImpl

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 272 · function

```
FVoxelBasedCSGImpl::~FVoxelBasedCSGImpl()
```

Передаёт управление XForm.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает XForm.reset()
```

<a id="sym-178579"></a>

## FVoxelBasedCSGImpl::GetVoxelSize

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 277 · function

```
double FVoxelBasedCSGImpl::GetVoxelSize() const
```

AST · строки 277–280

```
279 Возвращает XForm->voxelSize()[0]
```

<a id="sym-178580"></a>

## FVoxelBasedCSGImpl::SetVoxelSize

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 282 · function

```
void FVoxelBasedCSGImpl::SetVoxelSize(double VoxelSize)
```

AST · строки 282–285

```
284 Записывает в XForm значение OpenVDBTransform::createLinearTransform(VoxelSize)
```

<a id="sym-178581"></a>

## FVoxelBasedCSGImpl::ComputeUnion

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 289 · function

```
FVector FVoxelBasedCSGImpl::ComputeUnion(const TArray<IVoxelBasedCSG::FPlacedMesh> & PlacedMeshArray,FMeshDescription & ResultMesh,double Adaptivity,double IsoSurface) const
```

AST · строки 289–295

```
291 Объявляет — FInterrupter NullInterrupter;
292 Объявляет — FVector AverageTranslation;
293 Вызывает ComputeUnion(NullInterrupter, PlacedMeshArray, ResultMesh, AverageTranslation, Adaptivity, IsoSurface)
294 Возвращает AverageTranslation
```

<a id="sym-178582"></a>

## FVoxelBasedCSGImpl::ComputeUnion

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 298 · function

```
bool FVoxelBasedCSGImpl::ComputeUnion(IVoxelBasedCSG::FInterrupter & Interrupter,const TArray<IVoxelBasedCSG::FPlacedMesh> & PlacedMeshArray,FMeshDescription & ResultMesh,FVector & AverageTranslation,double Adaptivity,double IsoSurface) const
```

AST · строки 298–385

```
304 Объявляет — const double VoxelSize = GetVoxelSize();
306 Объявляет — const double IsoSurfaceInVoxels = IsoSurface / VoxelSize;
308 Объявляет — const double ExteriorVoxelWidth = FMath::Max( 2., IsoSurfaceInVoxels + 1.);
309 Объявляет — const double InteriorVoxelWidth = -FMath::Min(-2., IsoSurfaceInVoxels - 1);
311 Записывает в AverageTranslation значение FVector(0.f, 0.f, 0.f)
313 Объявляет — const int32 NumMeshes = PlacedMeshArray.Num();
314 Если (NumMeshes == 0)
316   Возвращает false
321 Цикл — for (int32 i = 0; i < NumMeshes; ++i)
323   Обновляет AverageTranslation операцией += с PlacedMeshArray[i].Transform.GetTranslation()
325 Обновляет AverageTranslation операцией /= с (float)NumMeshes
333 Объявляет — FMatrix44f LocalToVoxel = FMatrix44f::Identity;
334 Записывает в LocalToVoxel.M[0][0] значение VoxelSize
335 Записывает в LocalToVoxel.M[1][1] значение VoxelSize
336 Записывает в LocalToVoxel.M[2][2] значение VoxelSize
338 Объявляет — TArray<FMeshDescriptionAdapter> Adapters;
339 Цикл — for (int32 i = 0, I = PlacedMeshArray.Num(); i < I; ++i)
341   Объявляет — const FPlacedMesh& PlacedMesh = PlacedMeshArray[i];
342   Объявляет — const FMeshDescription* MeshPtr = PlacedMesh.Mesh;
343   Если (MeshPtr)
347     Объявляет — FTransform MeshTransform = PlacedMesh.Transform;
348     Вызывает MeshTransform.AddToTranslation(-AverageTranslation)
349     Объявляет — FMatrix44f TransformMatrix = FMatrix44f(MeshTransform.ToMatrixWithScale().Inverse());
352     Записывает в TransformMatrix значение LocalToVoxel * TransformMatrix
353     Объявляет — float* data = &TransformMatrix.M[0][0];
354     Объявляет — openvdb::math::Mat4<float> VDBMatFloat(data);
356     Объявляет — openvdb::Mat4R VDBMatDouble(VDBMatFloat);
359     Вызывает VDBMatDouble.setCol(3, openvdb::Vec4R(0, 0, 0, 1))
361     Объявляет — OpenVDBTransform::Ptr LocalXForm = OpenVDBTransform::createLinearTransform(VDBMatDouble);
365     Объявляет — FMeshDescriptionAdapter MeshAdapter(*MeshPtr, *LocalXForm);
367     Вызывает Adapters.Add(MeshAdapter)
372 Объявляет — FPolygonSoup PolySoup(Adapters, VoxelSize);
373 Объявляет — openvdb::FloatGrid::Ptr SDFUnionVolume = openvdb::tools::meshToVolume<openvdb::FloatGrid>(Interrupter, PolySoup, PolySoup.Transform(), ExteriorVoxelWidth, InteriorVoxelWidth);
375 Объявляет — const bool bSuccess = !Interrupter.wasInterrupted();
376 Если (bSuccess)
380   Вызывает ConvertSDFToMesh(SDFUnionVolume, Adaptivity, IsoSurface, ResultMesh)
383 Возвращает bSuccess
```

<a id="sym-178583"></a>

## FVoxelBasedCSGImpl::ComputeDifference

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 388 · function

```
FVector FVoxelBasedCSGImpl::ComputeDifference(const FPlacedMesh & PlacedMeshA,const FPlacedMesh & PlacedMeshB,FMeshDescription & ResultMesh,double Adaptivity,double IsoSurface) const
```

AST · строки 388–394

```
390 Объявляет — IVoxelBasedCSG::FInterrupter NullInterrupter;
391 Объявляет — FVector AverageTranslation;
392 Вызывает ComputeDifference(NullInterrupter, PlacedMeshA, PlacedMeshB, ResultMesh, AverageTranslation, Adaptivity, IsoSurface)
393 Возвращает AverageTranslation
```

<a id="sym-178584"></a>

## FVoxelBasedCSGImpl::ComputeDifference

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 396 · function

```
bool FVoxelBasedCSGImpl::ComputeDifference(IVoxelBasedCSG::FInterrupter & Interrupter,const FPlacedMesh & PlacedMeshA,const FPlacedMesh & PlacedMeshB,FMeshDescription & ResultMesh,FVector & AverageTranslation,double Adaptivity,double IsoSurface) const
```

AST · строки 396–419

```
400 Объявляет — openvdb::FloatGrid::Ptr SDFVolumeA;
401 Объявляет — openvdb::FloatGrid::Ptr SDFVolumeB;
403 Объявляет — bool bSuccess = GenerateVolumes(Interrupter, IsoSurface, PlacedMeshA, PlacedMeshB, SDFVolumeA, SDFVolumeB, AverageTranslation);
405 Записывает в bSuccess значение bSuccess && !Interrupter.wasInterrupted()
406 Если (bSuccess)
409   Вызывает openvdb::tools::csgDifference(*SDFVolumeA, *SDFVolumeB)
413 Записывает в bSuccess значение bSuccess && !Interrupter.wasInterrupted()
414 Если (bSuccess)
416   Вызывает ConvertSDFToMesh(SDFVolumeA, Adaptivity, IsoSurface, ResultMesh)
418 Возвращает bSuccess
```

<a id="sym-178585"></a>

## FVoxelBasedCSGImpl::ComputeIntersection

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 422 · function

```
FVector FVoxelBasedCSGImpl::ComputeIntersection(const FPlacedMesh & PlacedMeshA,const FPlacedMesh & PlacedMeshB,FMeshDescription & ResultMesh,double Adaptivity,double IsoSurface) const
```

AST · строки 422–428

```
424 Объявляет — IVoxelBasedCSG::FInterrupter NullInterrupter;
425 Объявляет — FVector AverageTranslation;
426 Вызывает ComputeIntersection(NullInterrupter, PlacedMeshA, PlacedMeshB, ResultMesh, AverageTranslation, Adaptivity, IsoSurface)
427 Возвращает AverageTranslation
```

<a id="sym-178586"></a>

## FVoxelBasedCSGImpl::ComputeIntersection

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 430 · function

```
bool FVoxelBasedCSGImpl::ComputeIntersection(IVoxelBasedCSG::FInterrupter & Interrupter,const FPlacedMesh & PlacedMeshA,const FPlacedMesh & PlacedMeshB,FMeshDescription & ResultMesh,FVector & AverageTranslation,double Adaptivity,double IsoSurface) const
```

AST · строки 430–454

```
434 Объявляет — openvdb::FloatGrid::Ptr SDFVolumeA;
435 Объявляет — openvdb::FloatGrid::Ptr SDFVolumeB;
437 Объявляет — bool bSuccess = GenerateVolumes(Interrupter, IsoSurface, PlacedMeshA, PlacedMeshB, SDFVolumeA, SDFVolumeB, AverageTranslation);
438 Записывает в bSuccess значение bSuccess && !Interrupter.wasInterrupted()
439 Если (bSuccess)
442   Вызывает openvdb::tools::csgIntersection(*SDFVolumeA, *SDFVolumeB)
446 Записывает в bSuccess значение bSuccess && !Interrupter.wasInterrupted()
447 Если (bSuccess)
450   Вызывает ConvertSDFToMesh(SDFVolumeA, Adaptivity, IsoSurface, ResultMesh)
453 Возвращает bSuccess
```

<a id="sym-178587"></a>

## FVoxelBasedCSGImpl::ComputeUnion

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 458 · function

```
FVector FVoxelBasedCSGImpl::ComputeUnion(const FPlacedMesh & PlacedMeshA,const FPlacedMesh & PlacedMeshB,FMeshDescription & ResultMesh,double Adaptivity,double IsoSurface) const
```

AST · строки 458–464

```
460 Объявляет — FInterrupter NullInterrupter;
461 Объявляет — FVector AverageTranslation;
462 Вызывает ComputeUnion(NullInterrupter, PlacedMeshA, PlacedMeshB, ResultMesh, AverageTranslation, Adaptivity, IsoSurface)
463 Возвращает AverageTranslation
```

<a id="sym-178588"></a>

## FVoxelBasedCSGImpl::ComputeUnion

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 466 · function

```
bool FVoxelBasedCSGImpl::ComputeUnion(IVoxelBasedCSG::FInterrupter & Interrupter,const FPlacedMesh & PlacedMeshA,const FPlacedMesh & PlacedMeshB,FMeshDescription & ResultMesh,FVector & AverageTranslation,double Adaptivity,double IsoSurface) const
```

AST · строки 466–488

```
470 Объявляет — openvdb::FloatGrid::Ptr SDFVolumeA;
471 Объявляет — openvdb::FloatGrid::Ptr SDFVolumeB;
473 Объявляет — bool bSuccess = GenerateVolumes(Interrupter, IsoSurface, PlacedMeshA, PlacedMeshB, SDFVolumeA, SDFVolumeB, AverageTranslation);
474 Записывает в bSuccess значение bSuccess && !Interrupter.wasInterrupted()
475 Если (bSuccess)
478   Вызывает openvdb::tools::csgUnion(*SDFVolumeA, *SDFVolumeB)
482 Записывает в bSuccess значение bSuccess && !Interrupter.wasInterrupted()
483 Если (bSuccess)
485   Вызывает ConvertSDFToMesh(SDFVolumeA, Adaptivity, IsoSurface, ResultMesh)
487 Возвращает bSuccess
```

<a id="sym-178589"></a>

## FVoxelBasedCSGImpl::ConvertSDFToMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 494 · function

```
void FVoxelBasedCSGImpl::ConvertSDFToMesh(openvdb::FloatGrid::Ptr SDFVolume,double Adaptivity,double IsoSurface,FMeshDescription & ResultMesh) const
```

AST · строки 494–504

```
497 Объявляет — FAOSMesh AOSMeshedVolume;
498 Вызывает ProxyLOD::ExtractIsosurfaceWithNormals(SDFVolume, IsoSurface, Adaptivity, AOSMeshedVolume)
503 Вызывает ProxyLOD::ConvertMesh(AOSMeshedVolume, ResultMesh)
```

<a id="sym-178590"></a>

## FVoxelBasedCSGImpl::GenerateVolumes

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 506 · function

```
bool FVoxelBasedCSGImpl::GenerateVolumes(IVoxelBasedCSG::FInterrupter & Interrupter,const double IsoSurface,const FPlacedMesh & PlacedMeshA,const FPlacedMesh & PlacedMeshB,openvdb::FloatGrid::Ptr & VolumeA,openvdb::FloatGrid::Ptr & VolumeB,FVector & AverageTranslation) const
```

AST · строки 506–567

```
508 Объявляет — const FMeshDescription& MeshA = *PlacedMeshA.Mesh;
509 Объявляет — const FMeshDescription& MeshB = *PlacedMeshB.Mesh;
511 Объявляет — const double VoxelSize = GetVoxelSize();
513 Объявляет — const double IsoSurfaceInVoxels = IsoSurface / VoxelSize;
516 Объявляет — const double ExteriorVoxelWidth = FMath::Max(2., IsoSurfaceInVoxels + 1.);
517 Объявляет — const double InteriorVoxelWidth = -FMath::Min(-2., IsoSurfaceInVoxels - 1);
520 Записывает в AverageTranslation значение PlacedMeshA.Transform.GetTranslation() + PlacedMeshB.Transform.GetTranslation()
521 Обновляет AverageTranslation операцией *= с 0.5f
524 Объявляет — FMatrix LocalToVoxel = FMatrix::Identity;
525 Записывает в LocalToVoxel.M[0][0] значение VoxelSize
526 Записывает в LocalToVoxel.M[1][1] значение VoxelSize
527 Записывает в LocalToVoxel.M[2][2] значение VoxelSize
529 Объявляет — auto TransformGenerator = [&LocalToVoxel, &AverageTranslation](const FPlacedMesh& PlacedMesh)->openvdb::Mat4R { FTransform MeshXForm = PlacedMesh.Transform; MeshXForm.AddToTranslation(-AverageTranslation); FMatrix TransformMatrix = MeshXForm.ToMatrixWithScale().Inverse(); TransformMatrix = LocalToVoxel * TransformMatrix; double* data = &TransformMatrix.M[0][0]; openvdb::Mat4R VDBMatDouble(data); // NB: rounding errors in the inverse may have resulted in error in this col. // openvdb explicitly checks this matrix row to insure the transform is affine and will throw VDBMatDouble.setCol(3, openvdb::Vec4R(0, 0, 0, 1)); return VDBMatDouble; };
544 Объявляет — openvdb::Mat4R XFormA = TransformGenerator(PlacedMeshA);
545 Объявляет — OpenVDBTransform::Ptr VDBXFormA = OpenVDBTransform::createLinearTransform(XFormA);
547 Объявляет — openvdb::Mat4R XFormB = TransformGenerator(PlacedMeshB);
548 Объявляет — OpenVDBTransform::Ptr VDBXFormB = OpenVDBTransform::createLinearTransform(XFormB);
551 Объявляет — FMeshDescriptionAdapter AdapterA(MeshA, *VDBXFormA);
552 Объявляет — FMeshDescriptionAdapter AdapterB(MeshB, *VDBXFormB);
555 Объявляет — OpenVDBTransform::Ptr TargetXForm = OpenVDBTransform::createLinearTransform(VoxelSize);
558 Объявляет — openvdb::FloatGrid::Ptr SDFVolumeA = openvdb::tools::meshToVolume<openvdb::FloatGrid>(Interrupter, AdapterA, *TargetXForm, ExteriorVoxelWidth, InteriorVoxelWidth);
559 Объявляет — openvdb::FloatGrid::Ptr SDFVolumeB = openvdb::tools::meshToVolume<openvdb::FloatGrid>(Interrupter, AdapterB, *TargetXForm, ExteriorVoxelWidth, InteriorVoxelWidth);
561 Записывает в VolumeA значение SDFVolumeA
562 Записывает в VolumeB значение SDFVolumeB
564 Объявляет — const bool bSuccess = !Interrupter.wasInterrupted();
565 Возвращает bSuccess
```

<a id="sym-178591"></a>

## FVoxelBasedCSGImpl::GenerateVolumes::__anonf62f1d6f0102

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 530 · function

```
openvdb::Mat4R FVoxelBasedCSGImpl::GenerateVolumes::__anonf62f1d6f0102(const FPlacedMesh& PlacedMesh)
```

Лямбда AST · строки 530–542

```
529 Захват лямбды — [&LocalToVoxel, &AverageTranslation]
531 Объявляет — FTransform MeshXForm = PlacedMesh.Transform;
532 Вызывает MeshXForm.AddToTranslation(-AverageTranslation)
533 Объявляет — FMatrix TransformMatrix = MeshXForm.ToMatrixWithScale().Inverse();
535 Записывает в TransformMatrix значение LocalToVoxel * TransformMatrix
536 Объявляет — double* data = &TransformMatrix.M[0][0];
537 Объявляет — openvdb::Mat4R VDBMatDouble(data);
540 Вызывает VDBMatDouble.setCol(3, openvdb::Vec4R(0, 0, 0, 1))
541 Возвращает VDBMatDouble
```

<a id="sym-178592"></a>

## FVoxelBasedCSGImpl::GenerateVolumes

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 570 · function

```
FVector FVoxelBasedCSGImpl::GenerateVolumes(const double IsoSurface,const FPlacedMesh & PlacedMeshA,const FPlacedMesh & PlacedMeshB,openvdb::FloatGrid::Ptr & VolumeA,openvdb::FloatGrid::Ptr & VolumeB) const
```

AST · строки 570–576

```
572 Объявляет — FVector AverageTranslation;
573 Объявляет — IVoxelBasedCSG::FInterrupter NullInterrupter;
574 Вызывает GenerateVolumes(NullInterrupter, IsoSurface, PlacedMeshA, PlacedMeshB, VolumeA, VolumeB, AverageTranslation)
575 Возвращает AverageTranslation
```

<a id="sym-178593"></a>

## IVoxelBasedCSG::CreateCSGTool

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODVolume.cpp, строка 581 · function

```
TUniquePtr<IVoxelBasedCSG> IVoxelBasedCSG::CreateCSGTool(float VoxelSize)
```

AST · строки 581–595

```
583 Объявляет — TUniquePtr<FVoxelBasedCSGImpl> CSGTool = MakeUnique<FVoxelBasedCSGImpl>();
585 Если (CSGTool == nullptr)
587   Возвращает nullptr
589 Иначе
591   Вызывает CSGTool->SetVoxelSize(VoxelSize)
594 Возвращает CSGTool
```

<a id="sym-178594"></a>

## ProxyLOD::FUnitTransformDataProvider::FUnitTransformDataProvider

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODkDOPInterface.h, строка 24 · function

```
ProxyLOD::FUnitTransformDataProvider::FUnitTransformDataProvider(const TkDOPTree<const FUnitTransformDataProvider,kDopIndexType> & InkDopTree)
```

AST · строки 24–27

```
25 Инициализирует — : kDopTree(InkDopTree)
27 Пустое тело функции.
```

<a id="sym-178595"></a>

## ProxyLOD::FUnitTransformDataProvider::GetkDOPTree

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODkDOPInterface.h, строка 31 · function

```
const TkDOPTree<const FUnitTransformDataProvider,kDopIndexType> & ProxyLOD::FUnitTransformDataProvider::GetkDOPTree(void) const
```

Границы Ctags · строки 31–34

```
33 Возвращает kDopTree
```

<a id="sym-178596"></a>

## ProxyLOD::FUnitTransformDataProvider::GetLocalToWorld

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODkDOPInterface.h, строка 36 · function

```
const FMatrix & ProxyLOD::FUnitTransformDataProvider::GetLocalToWorld(void) const
```

Границы Ctags · строки 36–39

```
38 Возвращает FMatrix::Identity
```

<a id="sym-178597"></a>

## ProxyLOD::FUnitTransformDataProvider::GetWorldToLocal

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODkDOPInterface.h, строка 41 · function

```
const FMatrix & ProxyLOD::FUnitTransformDataProvider::GetWorldToLocal(void) const
```

Границы Ctags · строки 41–44

```
43 Возвращает FMatrix::Identity
```

<a id="sym-178598"></a>

## ProxyLOD::FUnitTransformDataProvider::GetLocalToWorldTransposeAdjoint

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODkDOPInterface.h, строка 46 · function

```
FMatrix ProxyLOD::FUnitTransformDataProvider::GetLocalToWorldTransposeAdjoint(void) const
```

AST · строки 46–49

```
48 Возвращает FMatrix::Identity
```

<a id="sym-178599"></a>

## ProxyLOD::FUnitTransformDataProvider::GetDeterminant

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODkDOPInterface.h, строка 51 · function

```
float ProxyLOD::FUnitTransformDataProvider::GetDeterminant(void) const
```

AST · строки 51–54

```
53 Возвращает 1.0f
```

<a id="sym-178600"></a>

## ProxyLOD::BuildkDOPTree

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODkDOPInterface.h, строка 78 · prototype

```
void ProxyLOD::BuildkDOPTree(const FMeshDescription & MeshDescription,FkDOPTree & kDOPTree)
```

[Разбор связанной реализации](symbols-0179.md#sym-178605)

Комментарий исходника

```
Build the k-dop acceleration structure from various triangular mesh formats.  Only the location of the 
triangles is important. 

NB: Internally these are partially threaded.

@param InMesh     Input triangle mesh
@param kDOPTree   The resulting acceleration structure.
```

<a id="sym-178601"></a>

## ProxyLOD::BuildkDOPTree

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODkDOPInterface.h, строка 79 · prototype

```
void ProxyLOD::BuildkDOPTree(const FVertexDataMesh & InMesh,FkDOPTree & kDOPTree)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1576](symbols-0179.md#sym-178215) · [строка 1588](symbols-0179.md#sym-178216) · [строка 711](symbols-0179.md#sym-178321)

<a id="sym-178602"></a>

## ProxyLOD::BuildkDOPTree

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODkDOPInterface.h, строка 80 · prototype

```
void ProxyLOD::BuildkDOPTree(const FMeshDescriptionArrayAdapter & InMesh,FkDOPTree & kDOPTree)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1576](symbols-0179.md#sym-178215) · [строка 1588](symbols-0179.md#sym-178216) · [строка 711](symbols-0179.md#sym-178321)

<a id="sym-178603"></a>

## ProxyLOD::BuildkDOPTree

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODkDOPUtils.cpp, строка 12 · function

```
void ProxyLOD::BuildkDOPTree(const FMeshDescriptionArrayAdapter & SrcGeometry,ProxyLOD::FkDOPTree & kDOPTree)
```

AST с фрагментами · строки 12–37

```
14 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::BuildkDOPTree) const
16 Объявляет — auto NumSrcPoly = SrcGeometry.polygonCount();
18 Объявляет — TArray<FkDOPBuildTriangle> BuildTriangleArray;
21 Вызывает ResizeArray(BuildTriangleArray, NumSrcPoly)
23 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, NumSrcPoly), [&BuildTriangleArray, &SrcGeometry](const ProxyLOD::FUIntRange& Range) { FkDOPBuildTriangle* BuildTriangles = BuildTriangleArray.GetData(); for (uint32 r = Range.begin(), R = Range.end(); r < R; ++r) { const auto& Poly = SrcGeometry.GetRawPoly(r); BuildTriangles[r] = FkDOPBuildTriangle(r, FVector(Poly.VertexPositions[0]), FVector(Poly.VertexPositions[1]), FVector(Poly.VertexPositions[2])); } })
36 Вызывает kDOPTree.Build(BuildTriangleArray)
```

<a id="sym-178604"></a>

## ProxyLOD::BuildkDOPTree::__anon63c58cf60102

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODkDOPUtils.cpp, строка 25 · function

```
ProxyLOD::BuildkDOPTree::__anon63c58cf60102(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 25–33

```
24 Захват лямбды — [&BuildTriangleArray, &SrcGeometry]
26 Объявляет — FkDOPBuildTriangle* BuildTriangles = BuildTriangleArray.GetData();
27 Цикл — for (uint32 r = Range.begin(), R = Range.end(); r < R; ++r)
29   Объявляет — const auto& Poly = SrcGeometry.GetRawPoly(r);
30   Записывает в BuildTriangles[r] значение FkDOPBuildTriangle(r, FVector(Poly.VertexPositions[0]), FVector(Poly.VertexPositions[1]), FVector(Poly.VertexPositions[2]))
```

<a id="sym-178605"></a>

## ProxyLOD::BuildkDOPTree

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODkDOPUtils.cpp, строка 39 · function

```
void ProxyLOD::BuildkDOPTree(const FMeshDescription & MeshDescription,FkDOPTree & kDOPTree)
```

AST с фрагментами · строки 39–70

```
41 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::BuildkDOPTree)
43 Объявляет — TArrayView<const FVector3f> VertexPositions = MeshDescription.GetVertexPositions().GetRawArray();
45 Объявляет — uint32 NumSrcPoly = MeshDescription.Triangles().Num();
47 Объявляет — TArray<FkDOPBuildTriangle> BuildTriangleArray;
50 Вызывает ResizeArray(BuildTriangleArray, NumSrcPoly)
52 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, NumSrcPoly), [&BuildTriangleArray, &MeshDescription, &VertexPositions](const ProxyLOD::FUIntRange& Range) { FkDOPBuildTriangle* BuildTriangles = BuildTriangleArray.GetData(); for (uint32 r = Range.begin(), R = Range.end(); r < R; ++r) { FVector Pos[3] = { (FVector)VertexPositions[MeshDescription.GetVertexInstanceVertex(FVertexInstanceID(3 * r))], (FVector)VertexPositions[MeshDescription.GetVertexInstanceVertex(FVertexInstanceID(3 * r + 1))], (FVector)VertexPositions[MeshDescription.GetVertexInstanceVertex(FVertexInstanceID(3 * r + 2))] }; BuildTriangles[r] = FkDOPBuildTriangle(r, Pos[0], Pos[1], Pos[2]); } })
69 Вызывает kDOPTree.Build(BuildTriangleArray)
```

<a id="sym-178606"></a>

## ProxyLOD::BuildkDOPTree::__anon63c58cf60202

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODkDOPUtils.cpp, строка 54 · function

```
ProxyLOD::BuildkDOPTree::__anon63c58cf60202(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 54–66

```
53 Захват лямбды — [&BuildTriangleArray, &MeshDescription, &VertexPositions]
55 Объявляет — FkDOPBuildTriangle* BuildTriangles = BuildTriangleArray.GetData();
57 Цикл — for (uint32 r = Range.begin(), R = Range.end(); r < R; ++r)
60   Объявляет — FVector Pos[3] = { (FVector)VertexPositions[MeshDescription.GetVertexInstanceVertex(FVertexInstanceID(3 * r))], (FVector)VertexPositions[MeshDescription.GetVertexInstanceVertex(FVertexInstanceID(3 * r + 1))], (FVector)VertexPositions[MeshDescription.GetVertexInstanceVertex(FVertexInstanceID(3 * r + 2))] };
63   Записывает в BuildTriangles[r] значение FkDOPBuildTriangle(r, Pos[0], Pos[1], Pos[2])
```

<a id="sym-178607"></a>

## ProxyLOD::BuildkDOPTree

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODkDOPUtils.cpp, строка 72 · function

```
void ProxyLOD::BuildkDOPTree(const FVertexDataMesh & SrcVertexDataMesh,ProxyLOD::FkDOPTree & kDOPTree)
```

AST с фрагментами · строки 72–100

```
74 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::BuildkDOPTree) const
76 Объявляет — auto NumSrcPoly = SrcVertexDataMesh.Indices.Num() / 3;
78 Объявляет — TArray<FkDOPBuildTriangle> BuildTriangleArray;
81 Вызывает ResizeArray(BuildTriangleArray, NumSrcPoly)
83 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, NumSrcPoly), [&BuildTriangleArray, &SrcVertexDataMesh](const ProxyLOD::FUIntRange& Range) { FkDOPBuildTriangle* BuildTriangles = BuildTriangleArray.GetData(); const uint32* Idxs = SrcVertexDataMesh.Indices.GetData(); const FVector3f* Positions = SrcVertexDataMesh.Points.GetData(); for (uint32 r = Range.begin(), R = Range.end(); r < R; ++r) { FVector Pos[3] = { (FVector)Positions[Idxs[3 * r]], (FVector)Positions[Idxs[3 * r + 1]], (FVector)Positions[Idxs[3 * r + 2]] }; BuildTriangles[r] = FkDOPBuildTriangle(r, Pos[0], Pos[1], Pos[2]); } })
99 Вызывает kDOPTree.Build(BuildTriangleArray)
```

<a id="sym-178608"></a>

## ProxyLOD::BuildkDOPTree::__anon63c58cf60302

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODkDOPUtils.cpp, строка 85 · function

```
ProxyLOD::BuildkDOPTree::__anon63c58cf60302(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 85–96

```
84 Захват лямбды — [&BuildTriangleArray, &SrcVertexDataMesh]
86 Объявляет — FkDOPBuildTriangle* BuildTriangles = BuildTriangleArray.GetData();
87 Объявляет — const uint32* Idxs = SrcVertexDataMesh.Indices.GetData();
88 Объявляет — const FVector3f* Positions = SrcVertexDataMesh.Points.GetData();
90 Цикл — for (uint32 r = Range.begin(), R = Range.end(); r < R; ++r)
92   Объявляет — FVector Pos[3] = { (FVector)Positions[Idxs[3 * r]], (FVector)Positions[Idxs[3 * r + 1]], (FVector)Positions[Idxs[3 * r + 2]] };
93   Записывает в BuildTriangles[r] значение FkDOPBuildTriangle(r, Pos[0], Pos[1], Pos[2])
```

<a id="sym-178609"></a>

## IProxyLODMeshReduction::Get

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/IProxyLODPlugin.h, строка 27 · function

```
IProxyLODMeshReduction & IProxyLODMeshReduction::Get()
```

Границы Ctags · строки 27–30

```
29 Возвращает FModuleManager::LoadModuleChecked< IProxyLODMeshReduction >( "ProxyLODMeshReduction" )
```

<a id="sym-178610"></a>

## IProxyLODMeshReduction::IsAvailable

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/IProxyLODPlugin.h, строка 37 · function

```
bool IProxyLODMeshReduction::IsAvailable()
```

AST · строки 37–40

```
39 Возвращает FModuleManager::Get().IsModuleLoaded( "ProxyLODMeshReduction" )
```

<a id="sym-178611"></a>

## IProxyLODMeshReduction::GetName

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/IProxyLODPlugin.h, строка 42 · function

```
FString IProxyLODMeshReduction::GetName()
```

Возвращает результат FString с аргументами "ProxyLODMeshReduction". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает FString("ProxyLODMeshReduction")
```

<a id="sym-178612"></a>

## IProxyLODParameterization::CreateTool

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODParameterization.h, строка 15 · prototype

```
UE_API TUniquePtr<IProxyLODParameterization> IProxyLODParameterization::CreateTool()
```

[Разбор связанной реализации](symbols-0179.md#sym-178269)

<a id="sym-178613"></a>

## IProxyLODParameterization::~IProxyLODParameterization

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODParameterization.h, строка 16 · prototype

```
IProxyLODParameterization::~IProxyLODParameterization()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-178614"></a>

## IProxyLODParameterization::ParameterizeMeshDescription

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODParameterization.h, строка 18 · prototype

```
bool IProxyLODParameterization::ParameterizeMeshDescription(FMeshDescription & MeshDescription,int32 Width,int32 Height,float GutterSpace,float Stretch,int32 ChartNum,bool bUseNormals,bool bRecomputeTangentSpace,bool bPrintDebugMessages) const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-178615"></a>

## IProxyLODParameterization::GenerateUVs

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODParameterization.h, строка 52 · prototype

```
bool IProxyLODParameterization::GenerateUVs(int32 Width,int32 Height,float GutterSpace,const TArray<FVector3f> & VertexBuffer,const TArray<int32> & IndexBuffer,const TArray<int32> & AdjacencyBuffer,TFunction<bool (float)> & Callback,TArray<FVector2D> & UVVertexBuffer,TArray<int32> & UVIndexBuffer,TArray<int32> & VertexRemapArray,float & MaxStretch,int32 & NumCharts) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-178616"></a>

## IProxyLODVolume::FVector3i::FVector3i

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 24 · function

```
IProxyLODVolume::FVector3i::FVector3i(int32 InX,int32 InY,int32 InZ)
```

AST · строки 24–27

```
25 Инициализирует — : X(InX), Y(InY), Z(InZ)
26 Пустое тело функции.
```

<a id="sym-178617"></a>

## IProxyLODVolume::FVector3i::operator []

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 29 · function

```
int32 IProxyLODVolume::FVector3i::operator [](int32 Index) const
```

AST · строки 29–32

```
31 Возвращает Index == 0 ? X : (Index == 1 ? Y : (Index == 2 ? Z : 0))
```

<a id="sym-178618"></a>

## IProxyLODVolume::FVector3i::MinIndex

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 34 · prototype

```
UE_API int32 IProxyLODVolume::FVector3i::MinIndex() const
```

[Разбор связанной реализации](symbols-0179.md#sym-178565)

<a id="sym-178619"></a>

## IProxyLODVolume::CreateSDFVolumeFromMeshArray

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 38 · prototype

```
UE_API TUniquePtr<IProxyLODVolume> IProxyLODVolume::CreateSDFVolumeFromMeshArray(const TArray<FMeshMergeData> & Geometry,float Step)
```

[Разбор связанной реализации](symbols-0179.md#sym-178566)

Комментарий исходника

```
Create OpenVDB volume from input geometry
```

<a id="sym-178620"></a>

## IProxyLODVolume::CreateSDFVolumeFromMeshArray

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 39 · prototype

```
UE_API TUniquePtr<IProxyLODVolume> IProxyLODVolume::CreateSDFVolumeFromMeshArray(const TArray<FInstancedMeshMergeData> & Geometry,float Step)
```

[Разбор связанной реализации](symbols-0179.md#sym-178567)

<a id="sym-178621"></a>

## IProxyLODVolume::~IProxyLODVolume

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 41 · prototype

```
IProxyLODVolume::~IProxyLODVolume()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-178622"></a>

## IProxyLODVolume::GetVoxelSize

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 44 · prototype

```
double IProxyLODVolume::GetVoxelSize() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-178623"></a>

## IProxyLODVolume::GetBBoxSize

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 47 · prototype

```
FVector3i IProxyLODVolume::GetBBoxSize() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-178624"></a>

## IProxyLODVolume::CloseGaps

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 50 · prototype

```
void IProxyLODVolume::CloseGaps(const double GapRadius,const int32 MaxDilations)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-178625"></a>

## IProxyLODVolume::ConvertToRawMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 53 · prototype

```
void IProxyLODVolume::ConvertToRawMesh(FMeshDescription & OutRawMesh) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-178626"></a>

## IProxyLODVolume::ExpandNarrowBand

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 56 · prototype

```
void IProxyLODVolume::ExpandNarrowBand(float ExteriorWidth,float InteriorWidth)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-178627"></a>

## IProxyLODVolume::QueryDistance

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 62 · prototype

```
float IProxyLODVolume::QueryDistance(const FVector & Point) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-178628"></a>

## IVoxelBasedCSG::CreateCSGTool

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 71 · prototype

```
UE_API TUniquePtr<IVoxelBasedCSG> IVoxelBasedCSG::CreateCSGTool(float VoxelSize)
```

[Разбор связанной реализации](symbols-0179.md#sym-178593)

<a id="sym-178629"></a>

## IVoxelBasedCSG::~IVoxelBasedCSG

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 73 · prototype

```
IVoxelBasedCSG::~IVoxelBasedCSG()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-178630"></a>

## IVoxelBasedCSG::FPlacedMesh::FPlacedMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 78 · function

```
IVoxelBasedCSG::FPlacedMesh::FPlacedMesh()
```

AST · строки 78–80

```
79 Инициализирует — : Mesh(nullptr)
80 Пустое тело функции.
```

<a id="sym-178631"></a>

## IVoxelBasedCSG::FPlacedMesh::FPlacedMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 82 · function

```
IVoxelBasedCSG::FPlacedMesh::FPlacedMesh(const FMeshDescription * MeshIn,const FTransform & TransformIn=FTransform::Identity)
```

AST · строки 82–84

```
83 Инициализирует — : Mesh(MeshIn), Transform(TransformIn)
84 Пустое тело функции.
```

<a id="sym-178632"></a>

## IVoxelBasedCSG::FPlacedMesh::FPlacedMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 86 · function

```
IVoxelBasedCSG::FPlacedMesh::FPlacedMesh(const FPlacedMesh & other)
```

AST · строки 86–89

```
87 Инициализирует — : Mesh(other.Mesh) , Transform(other.Transform)
89 Пустое тело функции.
```

<a id="sym-178633"></a>

## IVoxelBasedCSG::FPlacedMesh::operator =

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 91 · function

```
FPlacedMesh & IVoxelBasedCSG::FPlacedMesh::operator =(const FPlacedMesh & other)
```

Границы Ctags · строки 91–96

```
93 Записывает в Mesh значение other.Mesh
94 Записывает в Transform значение other.Transform
95 Возвращает *this
```

<a id="sym-178634"></a>

## IVoxelBasedCSG::FInterrupter::FInterrupter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 106 · prototype

```
IVoxelBasedCSG::FInterrupter::FInterrupter()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-178635"></a>

## IVoxelBasedCSG::FInterrupter::~FInterrupter

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 107 · prototype

```
IVoxelBasedCSG::FInterrupter::~FInterrupter()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-178636"></a>

## IVoxelBasedCSG::FInterrupter::start

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 109 · function

```
void IVoxelBasedCSG::FInterrupter::start(const char * name=nullptr)
```

AST · строки 109–109

```
109 Операция — (void)name
```

<a id="sym-178637"></a>

## IVoxelBasedCSG::FInterrupter::end

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 110 · function

```
void IVoxelBasedCSG::FInterrupter::end()
```

Границы Ctags · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-178638"></a>

## IVoxelBasedCSG::FInterrupter::wasInterrupted

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 111 · function

```
bool IVoxelBasedCSG::FInterrupter::wasInterrupted(int percent=-1)
```

AST · строки 111–111

```
111 Операция — (void)percent
111 Возвращает false
```

<a id="sym-178639"></a>

## IVoxelBasedCSG::GetVoxelSize

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 114 · prototype

```
double IVoxelBasedCSG::GetVoxelSize() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-178640"></a>

## IVoxelBasedCSG::SetVoxelSize

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 115 · prototype

```
void IVoxelBasedCSG::SetVoxelSize(double VolexSize)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-178641"></a>

## IVoxelBasedCSG::ComputeUnion

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 118 · prototype

```
FVector IVoxelBasedCSG::ComputeUnion(const TArray<IVoxelBasedCSG::FPlacedMesh> & MeshArray,FMeshDescription & ResultMesh,double Adaptivity=0.1,double IsoSurfcae=0.) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-178642"></a>

## IVoxelBasedCSG::ComputeDifference

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 120 · prototype

```
FVector IVoxelBasedCSG::ComputeDifference(const FPlacedMesh & PlacedMeshA,const FPlacedMesh & PlacedMeshB,FMeshDescription & ResultMesh,double Adaptivity,double IsoSurface) const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-178643"></a>

## IVoxelBasedCSG::ComputeIntersection

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 121 · prototype

```
FVector IVoxelBasedCSG::ComputeIntersection(const FPlacedMesh & PlacedMeshA,const FPlacedMesh & PlacedMeshB,FMeshDescription & ResultMesh,double Adaptivity,double IsoSurface) const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-178644"></a>

## IVoxelBasedCSG::ComputeUnion

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 122 · prototype

```
FVector IVoxelBasedCSG::ComputeUnion(const FPlacedMesh & PlacedMeshA,const FPlacedMesh & PlacedMeshB,FMeshDescription & ResultMesh,double Adaptivity,double IsoSurface) const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-178645"></a>

## IVoxelBasedCSG::ComputeUnion

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 126 · prototype

```
bool IVoxelBasedCSG::ComputeUnion(IVoxelBasedCSG::FInterrupter & Interrupter,const TArray<IVoxelBasedCSG::FPlacedMesh> & MeshArray,FMeshDescription & ResultMesh,FVector & AverageTranslation,double Adaptivity,double IsoSurfcae) const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-178646"></a>

## IVoxelBasedCSG::ComputeDifference

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 128 · prototype

```
bool IVoxelBasedCSG::ComputeDifference(IVoxelBasedCSG::FInterrupter & Interrupter,const FPlacedMesh & PlacedMeshA,const FPlacedMesh & PlacedMeshB,FMeshDescription & ResultMesh,FVector & AverageTranslation,double Adaptivity,double IsoSurface) const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-178647"></a>

## IVoxelBasedCSG::ComputeIntersection

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 129 · prototype

```
bool IVoxelBasedCSG::ComputeIntersection(IVoxelBasedCSG::FInterrupter & Interrupter,const FPlacedMesh & PlacedMeshA,const FPlacedMesh & PlacedMeshB,FMeshDescription & ResultMesh,FVector & AverageTranslation,double Adaptivity,double IsoSurface) const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-178648"></a>

## IVoxelBasedCSG::ComputeUnion

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Public/ProxyLODVolume.h, строка 130 · prototype

```
bool IVoxelBasedCSG::ComputeUnion(IVoxelBasedCSG::FInterrupter & Interrupter,const FPlacedMesh & PlacedMeshA,const FPlacedMesh & PlacedMeshB,FMeshDescription & ResultMesh,FVector & AverageTranslation,double Adaptivity,double IsoSurface) const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-178649"></a>

## DirectX::IsValidVB

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 41 · prototype

```
bool __cdecl DirectX::IsValidVB(_In_ DXGI_FORMAT fmt)
```

Комментарий исходника

```
---------------------------------------------------------------------------------
DXGI Format Utilities
```

<a id="sym-178650"></a>

## DirectX::IsValidIB

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 42 · prototype

```
bool __cdecl DirectX::IsValidIB(_In_ DXGI_FORMAT fmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-178651"></a>

## DirectX::BytesPerElement

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 43 · prototype

```
size_t __cdecl DirectX::BytesPerElement(_In_ DXGI_FORMAT fmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-178652"></a>

## DirectX::IsValid

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 49 · prototype

```
bool __cdecl DirectX::IsValid(_In_reads_ (nDecl)const D3D11_INPUT_ELEMENT_DESC * vbDecl,_In_ size_t nDecl)
```

Реализация для этой записи пока не установлена.

<a id="sym-178653"></a>

## DirectX::ComputeInputLayout

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 50 · prototype

```
void __cdecl DirectX::ComputeInputLayout(_In_reads_ (nDecl)const D3D11_INPUT_ELEMENT_DESC * vbDecl,_In_ size_t nDecl,_Out_writes_opt_ (nDecl)uint32_t * offsets,_Out_writes_opt_ (D3D11_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT)uint32_t * strides)
```

Реализация для этой записи пока не установлена.

<a id="sym-178654"></a>

## DirectX::IsValid

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 56 · prototype

```
bool __cdecl DirectX::IsValid(const D3D12_INPUT_LAYOUT_DESC & vbDecl)
```

Реализация для этой записи пока не установлена.

<a id="sym-178655"></a>

## DirectX::ComputeSubsets

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 64 · prototype

```
std::vector<std::pair<size_t,size_t>> __cdecl DirectX::ComputeSubsets(_In_reads_opt_ (nFaces)const uint32_t * attributes,_In_ size_t nFaces)
```

Комментарий исходника

```
---------------------------------------------------------------------------------
Attribute Utilities
```

<a id="sym-178656"></a>

## DirectX::VBReader::VBReader

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 81 · prototype

```
DirectX::VBReader::VBReader()
```

[Разбор связанной реализации](symbols-0179.md#sym-178811)

<a id="sym-178657"></a>

## DirectX::VBReader::VBReader

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 82 · prototype

```
DirectX::VBReader::VBReader(VBReader && moveFrom)
```

[Разбор связанной реализации](symbols-0179.md#sym-178812)

<a id="sym-178658"></a>

## DirectX::VBReader::operator =

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 83 · prototype

```
VBReader & DirectX::VBReader::operator =(VBReader && moveFrom)
```

[Разбор связанной реализации](symbols-0179.md#sym-178813)

<a id="sym-178659"></a>

## DirectX::VBReader::VBReader

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 85 · prototype

```
DirectX::VBReader::VBReader(VBReader const &)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-178660"></a>

## DirectX::VBReader::operator =

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 86 · prototype

```
VBReader & DirectX::VBReader::operator =(VBReader const &)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-178661"></a>

## DirectX::VBReader::~VBReader

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 88 · prototype

```
DirectX::VBReader::~VBReader()
```

[Разбор связанной реализации](symbols-0179.md#sym-178814)

<a id="sym-178662"></a>

## DirectX::VBReader::Initialize

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 91 · prototype

```
HRESULT __cdecl DirectX::VBReader::Initialize(_In_reads_ (nDecl)const D3D11_INPUT_ELEMENT_DESC * vbDecl,_In_ size_t nDecl)
```

Реализация для этой записи пока не установлена.

<a id="sym-178663"></a>

## DirectX::VBReader::Initialize

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 96 · prototype

```
HRESULT __cdecl DirectX::VBReader::Initialize(const D3D12_INPUT_LAYOUT_DESC & vbDecl)
```

Реализация для этой записи пока не установлена.

<a id="sym-178664"></a>

## DirectX::VBReader::AddStream

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 100 · prototype

```
HRESULT __cdecl DirectX::VBReader::AddStream(_In_reads_bytes_ (stride * nVerts)const void * vb,_In_ size_t nVerts,_In_ size_t inputSlot,_In_ size_t stride=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-178665"></a>

## DirectX::VBReader::Read

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 103 · prototype

```
HRESULT __cdecl DirectX::VBReader::Read(_Out_writes_ (count)XMVECTOR * buffer,_In_z_ const char * semanticName,_In_ unsigned int semanticIndex,_In_ size_t count,bool x2bias=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-178666"></a>

## DirectX::VBReader::Read

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 106 · prototype

```
HRESULT __cdecl DirectX::VBReader::Read(_Out_writes_ (count)float * buffer,_In_z_ const char * semanticName,_In_ unsigned int semanticIndex,_In_ size_t count,bool x2bias=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-178667"></a>

## DirectX::VBReader::Read

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 107 · prototype

```
HRESULT __cdecl DirectX::VBReader::Read(_Out_writes_ (count)XMFLOAT2 * buffer,_In_z_ const char * semanticName,_In_ unsigned int semanticIndex,_In_ size_t count,bool x2bias=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-178668"></a>

## DirectX::VBReader::Read

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 108 · prototype

```
HRESULT __cdecl DirectX::VBReader::Read(_Out_writes_ (count)XMFLOAT3 * buffer,_In_z_ const char * semanticName,_In_ unsigned int semanticIndex,_In_ size_t count,bool x2bias=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-178669"></a>

## DirectX::VBReader::Read

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 109 · prototype

```
HRESULT __cdecl DirectX::VBReader::Read(_Out_writes_ (count)XMFLOAT4 * buffer,_In_z_ const char * semanticName,_In_ unsigned int semanticIndex,_In_ size_t count,bool x2bias=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-178670"></a>

## DirectX::VBReader::Release

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 112 · prototype

```
void __cdecl DirectX::VBReader::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-178671"></a>

## DirectX::VBReader::GetElement

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 115 · function

```
const D3D11_INPUT_ELEMENT_DESC * DirectX::VBReader::GetElement(_In_z_ const char * semanticName,_In_ unsigned int semanticIndex) const
```

Возвращает результат GetElement11 с аргументами semanticName, semanticIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает GetElement11(semanticName, semanticIndex)
```

<a id="sym-178672"></a>

## DirectX::VBReader::GetElement11

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 120 · prototype

```
const D3D11_INPUT_ELEMENT_DESC * __cdecl DirectX::VBReader::GetElement11(_In_z_ const char * semanticName,_In_ unsigned int semanticIndex) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 117](symbols-0179.md#sym-178671)

<a id="sym-178673"></a>

## DirectX::VBReader::GetElement12

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 124 · prototype

```
const D3D12_INPUT_ELEMENT_DESC * __cdecl DirectX::VBReader::GetElement12(_In_z_ const char * semanticName,_In_ unsigned int semanticIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-178674"></a>

## DirectX::VBWriter::VBWriter

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 137 · prototype

```
DirectX::VBWriter::VBWriter()
```

[Разбор связанной реализации](symbols-0179.md#sym-178836)

<a id="sym-178675"></a>

## DirectX::VBWriter::VBWriter

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 138 · prototype

```
DirectX::VBWriter::VBWriter(VBWriter && moveFrom)
```

[Разбор связанной реализации](symbols-0179.md#sym-178837)

<a id="sym-178676"></a>

## DirectX::VBWriter::operator =

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 139 · prototype

```
VBWriter & DirectX::VBWriter::operator =(VBWriter && moveFrom)
```

[Разбор связанной реализации](symbols-0179.md#sym-178838)

<a id="sym-178677"></a>

## DirectX::VBWriter::VBWriter

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 141 · prototype

```
DirectX::VBWriter::VBWriter(VBWriter const &)
```

Явное объявление · строки 141–141

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-178678"></a>

## DirectX::VBWriter::operator =

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 142 · prototype

```
VBWriter & DirectX::VBWriter::operator =(VBWriter const &)
```

Явное объявление · строки 142–142

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-178679"></a>

## DirectX::VBWriter::~VBWriter

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 144 · prototype

```
DirectX::VBWriter::~VBWriter()
```

[Разбор связанной реализации](symbols-0179.md#sym-178839)

<a id="sym-178680"></a>

## DirectX::VBWriter::Initialize

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 147 · prototype

```
HRESULT __cdecl DirectX::VBWriter::Initialize(_In_reads_ (nDecl)const D3D11_INPUT_ELEMENT_DESC * vbDecl,_In_ size_t nDecl)
```

Реализация для этой записи пока не установлена.

<a id="sym-178681"></a>

## DirectX::VBWriter::Initialize

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 152 · prototype

```
HRESULT __cdecl DirectX::VBWriter::Initialize(const D3D12_INPUT_LAYOUT_DESC & vbDecl)
```

Реализация для этой записи пока не установлена.

<a id="sym-178682"></a>

## DirectX::VBWriter::AddStream

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 156 · prototype

```
HRESULT __cdecl DirectX::VBWriter::AddStream(_Out_writes_bytes_ (stride * nVerts)void * vb,_In_ size_t nVerts,_In_ size_t inputSlot,_In_ size_t stride=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-178683"></a>

## DirectX::VBWriter::Write

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 159 · prototype

```
HRESULT __cdecl DirectX::VBWriter::Write(_In_reads_ (count)const XMVECTOR * buffer,_In_z_ const char * semanticName,_In_ unsigned int semanticIndex,_In_ size_t count,bool x2bias=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-178684"></a>

## DirectX::VBWriter::Write

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 162 · prototype

```
HRESULT __cdecl DirectX::VBWriter::Write(_In_reads_ (count)const float * buffer,_In_z_ const char * semanticName,_In_ unsigned int semanticIndex,_In_ size_t count,bool x2bias=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-178685"></a>

## DirectX::VBWriter::Write

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 163 · prototype

```
HRESULT __cdecl DirectX::VBWriter::Write(_In_reads_ (count)const XMFLOAT2 * buffer,_In_z_ const char * semanticName,_In_ unsigned int semanticIndex,_In_ size_t count,bool x2bias=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-178686"></a>

## DirectX::VBWriter::Write

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 164 · prototype

```
HRESULT __cdecl DirectX::VBWriter::Write(_In_reads_ (count)const XMFLOAT3 * buffer,_In_z_ const char * semanticName,_In_ unsigned int semanticIndex,_In_ size_t count,bool x2bias=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-178687"></a>

## DirectX::VBWriter::Write

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 165 · prototype

```
HRESULT __cdecl DirectX::VBWriter::Write(_In_reads_ (count)const XMFLOAT4 * buffer,_In_z_ const char * semanticName,_In_ unsigned int semanticIndex,_In_ size_t count,bool x2bias=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-178688"></a>

## DirectX::VBWriter::Release

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 168 · prototype

```
void __cdecl DirectX::VBWriter::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-178689"></a>

## DirectX::VBWriter::GetElement

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 171 · function

```
const D3D11_INPUT_ELEMENT_DESC * __cdecl DirectX::VBWriter::GetElement(_In_z_ const char * semanticName,_In_ unsigned int semanticIndex) const
```

Возвращает результат GetElement11 с аргументами semanticName,semanticIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает GetElement11(semanticName,semanticIndex)
```

<a id="sym-178690"></a>

## DirectX::VBWriter::GetElement11

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 176 · prototype

```
const D3D11_INPUT_ELEMENT_DESC * __cdecl DirectX::VBWriter::GetElement11(_In_z_ const char * semanticName,_In_ unsigned int semanticIndex) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 173](symbols-0179.md#sym-178689)

<a id="sym-178691"></a>

## DirectX::VBWriter::GetElement12

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 180 · prototype

```
const D3D12_INPUT_ELEMENT_DESC * __cdecl DirectX::VBWriter::GetElement12(_In_z_ const char * semanticName,_In_ unsigned int semanticIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-178692"></a>

## DirectX::AttributeSort

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 333 · prototype

```
HRESULT __cdecl DirectX::AttributeSort(_In_ size_t nFaces,_Inout_updates_all_ (nFaces)uint32_t * attributes,_Out_writes_ (nFaces)uint32_t * faceRemap)
```

Реализация для этой записи пока не установлена.

<a id="sym-178693"></a>

## DirectX::_In_reads_bytes_

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 418 · prototype

```
HRESULT __cdecl FinalizeVB (const void * vbin,_In_ size_t stride,_In_ size_t nVerts,_In_reads_opt_ (nDupVerts)const uint32_t * dupVerts,_In_ size_t nDupVerts,_In_reads_opt_ (nVerts+nDupVerts)const uint32_t * vertexRemap,_Out_writes_bytes_ ((nVerts+nDupVerts)* stride)void * vbout) DirectX::_In_reads_bytes_(nVerts * stride) const
```

[Одноимённые определения макроса](macros.md#macro-2066)

<a id="sym-178694"></a>

## DirectX::FinalizeVB

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 422 · prototype

```
HRESULT __cdecl DirectX::FinalizeVB(_Inout_updates_bytes_all_ (nVerts * stride)void * vb,_In_ size_t stride,_In_ size_t nVerts,_In_reads_ (nVerts)const uint32_t * vertexRemap)
```

Реализация для этой записи пока не установлена.

<a id="sym-178695"></a>

## DirectX::_In_reads_bytes_

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 426 · prototype

```
HRESULT __cdecl FinalizeVBAndPointReps (const void * vbin,_In_ size_t stride,_In_ size_t nVerts,_In_reads_ (nVerts)const uint32_t * prin,_In_reads_opt_ (nDupVerts)const uint32_t * dupVerts,_In_ size_t nDupVerts,_In_reads_opt_ (nVerts+nDupVerts)const uint32_t * vertexRemap,_Out_writes_bytes_ ((nVerts+nDupVerts)* stride)void * vbout,_Out_writes_ (nVerts+nDupVerts)uint32_t * prout) DirectX::_In_reads_bytes_(nVerts * stride) const
```

[Одноимённые определения макроса](macros.md#macro-2066)

<a id="sym-178696"></a>

## DirectX::FinalizeVBAndPointReps

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.h, строка 432 · prototype

```
HRESULT __cdecl DirectX::FinalizeVBAndPointReps(_Inout_updates_bytes_all_ (nVerts * stride)void * vb,_In_ size_t stride,_In_ size_t nVerts,_Inout_updates_all_ (nVerts)uint32_t * pointRep,_In_reads_ (nVerts)const uint32_t * vertexRemap)
```

Реализация для этой записи пока не установлена.

<a id="sym-178697"></a>

## IsValidVB

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.inl, строка 22 · function

```
_Use_decl_annotations_ bool __cdecl IsValidVB(DXGI_FORMAT fmt)
```

AST · строки 22–25

```
24 Возвращает BytesPerElement( fmt ) != 0
```

<a id="sym-178698"></a>

## IsValidIB

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMesh.inl, строка 28 · function

```
_Use_decl_annotations_ bool __cdecl IsValidIB(DXGI_FORMAT fmt)
```

AST · строки 28–31

```
30 Возвращает ( fmt == DXGI_FORMAT_R32_UINT || fmt == DXGI_FORMAT_R16_UINT ) != 0
```

<a id="sym-178699"></a>

## __anona1440bb10111::MakeXHeap

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshAdjacency.cpp, строка 43 · function

```
void __anona1440bb10111::MakeXHeap(_Out_writes_ (nVerts)uint32_t * index,_In_reads_ (nVerts)const XMFLOAT3 * positions,size_t nVerts)
```

AST · строки 43–124

```
45 Цикл — for( uint32_t vert = 0; vert < nVerts; ++vert )
47   Записывает в index[ vert ] значение vert
50 Если (nVerts > 1)
53   Объявляет — uint32_t iulLim = uint32_t( nVerts );
55   Цикл — for( uint32_t vert = uint32_t( nVerts >> 1 ); --vert != -1; )
58     Объявляет — uint32_t iulI = vert;
59     Объявляет — uint32_t iulJ = vert + vert + 1;
60     Объявляет — uint32_t ulT = index[iulI];
62     Цикл с условием — while(iulJ < iulLim)
64       Объявляет — uint32_t ulJ = index[iulJ];
66       Если (iulJ + 1 < iulLim)
68         Объявляет — uint32_t ulJ1 = index[iulJ + 1];
69         Если (positions[ulJ1].x <= positions[ulJ].x)
71           Операция — iulJ++
72           Записывает в ulJ значение ulJ1
76       Если (positions[ulJ].x > positions[ulT].x)
77         Выходит из ближайшего цикла или switch — break;
79       Записывает в index[iulI] значение index[iulJ]
80       Записывает в iulI значение iulJ
81       Обновляет iulJ операцией += с iulJ + 1
84     Записывает в index[iulI] значение ulT
88   Цикл с условием — while(--iulLim != -1)
90     Объявляет — uint32_t ulT = index[iulLim];
91     Записывает в index[iulLim] значение index[0]
94     Объявляет — uint32_t iulI = 0;
95     Объявляет — uint32_t iulJ = 1;
97     Цикл с условием — while(iulJ < iulLim)
99       Объявляет — uint32_t ulJ = index[iulJ];
101       Если (iulJ + 1 < iulLim)
103         Объявляет — uint32_t ulJ1 = index[iulJ + 1];
104         Если (positions[ulJ1].x <= positions[ulJ].x)
106           Операция — iulJ++
107           Записывает в ulJ значение ulJ1
111       Если (positions[ulJ].x > positions[ulT].x)
112         Выходит из ближайшего цикла или switch — break;
114       Записывает в index[iulI] значение index[iulJ]
115       Записывает в iulI значение iulJ
116       Обновляет iulJ операцией += с iulJ + 1
119     Вызывает assert( iulI < nVerts )
120     Вызывает _Analysis_assume_( iulI < nVerts )
121     Записывает в index[iulI] значение ulT
```

<a id="sym-178700"></a>

## __anona1440bb10111::temp

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshAdjacency.cpp, строка 136 · prototype

```
std::unique_ptr<uint32_t[]> __anona1440bb10111::temp(new (std::nothrow)uint32_t[nVerts+nFaces * 3])
```

Реализация для этой записи пока не установлена.

<a id="sym-178701"></a>

## __anona1440bb10111::hashTable

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshAdjacency.cpp, строка 164 · prototype

```
std::unique_ptr<vertexHashEntry * []> __anona1440bb10111::hashTable(new (std::nothrow)vertexHashEntry * [hashSize])
```

Реализация для этой записи пока не установлена.

<a id="sym-178702"></a>

## __anona1440bb10111::hashEntries

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshAdjacency.cpp, строка 170 · prototype

```
std::unique_ptr<vertexHashEntry[]> __anona1440bb10111::hashEntries(new (std::nothrow)vertexHashEntry[nVerts])
```

Реализация для этой записи пока не установлена.

<a id="sym-178703"></a>

## __anona1440bb10111::xorder

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshAdjacency.cpp, строка 246 · prototype

```
std::unique_ptr<uint32_t[]> __anona1440bb10111::xorder(new uint32_t[nVerts])
```

Реализация для этой записи пока не установлена.

<a id="sym-178704"></a>

## __anona1440bb10111::hashTable

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshAdjacency.cpp, строка 341 · prototype

```
std::unique_ptr<edgeHashEntry * []> __anona1440bb10111::hashTable(new (std::nothrow)edgeHashEntry * [hashSize])
```

Реализация для этой записи пока не установлена.

<a id="sym-178705"></a>

## __anona1440bb10111::hashEntries

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshAdjacency.cpp, строка 347 · prototype

```
std::unique_ptr<edgeHashEntry[]> __anona1440bb10111::hashEntries(new (std::nothrow)edgeHashEntry[3* nFaces])
```

Реализация для этой записи пока не установлена.

<a id="sym-178706"></a>

## DirectX::GenerateAdjacencyAndPointReps

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshAdjacency.cpp, строка 630 · function

```
_Use_decl_annotations_ HRESULT DirectX::GenerateAdjacencyAndPointReps(const uint16_t * indices,size_t nFaces,const XMFLOAT3 * positions,size_t nVerts,float epsilon,uint32_t * pointRep,uint32_t * adjacency)
```

AST · строки 630–665

```
635 Если ( !indices || !nFaces || !positions || !nVerts )
636   Возвращает E_INVALIDARG
638 Если ( !pointRep && !adjacency )
639   Возвращает E_INVALIDARG
641 Если ( nVerts >= UINT16_MAX )
642   Возвращает E_INVALIDARG
644 Если ( ( uint64_t(nFaces) * 3 ) >= UINT32_MAX )
645   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
647 Объявляет — std::unique_ptr<uint32_t[]> temp;
648 Если ( !pointRep )
650   Вызывает temp.reset( new (std::nothrow) uint32_t[ nVerts ] )
651   Если ( !temp )
652     Возвращает E_OUTOFMEMORY
654   Записывает в pointRep значение temp.get()
657 Объявляет — HRESULT hr = GeneratePointReps<uint16_t>( indices, nFaces, positions, nVerts, epsilon, pointRep );
658 Если ( FAILED(hr) )
659   Возвращает hr
661 Если ( !adjacency )
662   Возвращает S_OK
664 Возвращает _ConvertPointRepsToAdjacency<uint16_t>( indices, nFaces, positions, nVerts, pointRep, adjacency )
```

<a id="sym-178707"></a>

## DirectX::GenerateAdjacencyAndPointReps

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshAdjacency.cpp, строка 668 · function

```
_Use_decl_annotations_ HRESULT DirectX::GenerateAdjacencyAndPointReps(const uint32_t * indices,size_t nFaces,const XMFLOAT3 * positions,size_t nVerts,float epsilon,uint32_t * pointRep,uint32_t * adjacency)
```

AST · строки 668–703

```
673 Если ( !indices || !nFaces || !positions || !nVerts )
674   Возвращает E_INVALIDARG
676 Если ( !pointRep && !adjacency )
677   Возвращает E_INVALIDARG
679 Если ( nVerts >= UINT32_MAX )
680   Возвращает E_INVALIDARG
682 Если ( ( uint64_t(nFaces) * 3 ) >= UINT32_MAX )
683   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
685 Объявляет — std::unique_ptr<uint32_t[]> temp;
686 Если ( !pointRep )
688   Вызывает temp.reset( new (std::nothrow) uint32_t[ nVerts ] )
689   Если ( !temp )
690     Возвращает E_OUTOFMEMORY
692   Записывает в pointRep значение temp.get()
695 Объявляет — HRESULT hr = GeneratePointReps<uint32_t>( indices, nFaces, positions, nVerts, epsilon, pointRep );
696 Если ( FAILED(hr) )
697   Возвращает hr
699 Если ( !adjacency )
700   Возвращает S_OK
702 Возвращает _ConvertPointRepsToAdjacency<uint32_t>( indices, nFaces, positions, nVerts, pointRep, adjacency )
```

<a id="sym-178708"></a>

## DirectX::ConvertPointRepsToAdjacency

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshAdjacency.cpp, строка 708 · function

```
_Use_decl_annotations_ HRESULT DirectX::ConvertPointRepsToAdjacency(const uint16_t * indices,size_t nFaces,const XMFLOAT3 * positions,size_t nVerts,const uint32_t * pointRep,uint32_t * adjacency)
```

AST · строки 708–738

```
713 Если ( !indices || !nFaces || !positions || !nVerts || !adjacency )
714   Возвращает E_INVALIDARG
716 Если ( nVerts >= UINT16_MAX )
717   Возвращает E_INVALIDARG
719 Если ( ( uint64_t(nFaces) * 3 ) >= UINT32_MAX )
720   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
722 Объявляет — std::unique_ptr<uint32_t[]> temp;
723 Если ( !pointRep )
725   Вызывает temp.reset( new (std::nothrow) uint32_t[ nVerts ] )
726   Если ( !temp )
727     Возвращает E_OUTOFMEMORY
729   Цикл — for( size_t j = 0; j < nVerts; ++j )
731     Записывает в temp[ j ] значение uint32_t( j )
734   Записывает в pointRep значение temp.get()
737 Возвращает _ConvertPointRepsToAdjacency<uint16_t>( indices, nFaces, positions, nVerts, pointRep, adjacency )
```

<a id="sym-178709"></a>

## DirectX::ConvertPointRepsToAdjacency

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshAdjacency.cpp, строка 741 · function

```
_Use_decl_annotations_ HRESULT DirectX::ConvertPointRepsToAdjacency(const uint32_t * indices,size_t nFaces,const XMFLOAT3 * positions,size_t nVerts,const uint32_t * pointRep,uint32_t * adjacency)
```

AST · строки 741–771

```
746 Если ( !indices || !nFaces || !positions || !nVerts || !adjacency )
747   Возвращает E_INVALIDARG
749 Если ( nVerts >= UINT32_MAX )
750   Возвращает E_INVALIDARG
752 Если ( ( uint64_t(nFaces) * 3 ) >= UINT32_MAX )
753   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
755 Объявляет — std::unique_ptr<uint32_t[]> temp;
756 Если ( !pointRep )
758   Вызывает temp.reset( new (std::nothrow) uint32_t[ nVerts ] )
759   Если ( !temp )
760     Возвращает E_OUTOFMEMORY
762   Цикл — for( size_t j = 0; j < nVerts; ++j )
764     Записывает в temp[ j ] значение uint32_t( j )
767   Записывает в pointRep значение temp.get()
770 Возвращает _ConvertPointRepsToAdjacency<uint32_t>( indices, nFaces, positions, nVerts, pointRep, adjacency )
```

<a id="sym-178710"></a>

## __anon41a10f120111::clear

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshClean.cpp, строка 36 · prototype

```
dupVerts. __anon41a10f120111::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-178711"></a>

## __anon41a10f120111::temp

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshClean.cpp, строка 40 · prototype

```
std::unique_ptr<uint8_t[]> __anon41a10f120111::temp(new (std::nothrow)uint8_t[tsize])
```

Реализация для этой записи пока не установлена.

<a id="sym-178712"></a>

## __anon41a10f120111::ovi

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshClean.cpp, строка 227 · prototype

```
orbit_iterator<index_t> __anon41a10f120111::ovi(adjacency,indices,nFaces)
```

Реализация для этой записи пока не установлена.

<a id="sym-178713"></a>

## __anon41a10f120111::initialize

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshClean.cpp, строка 274 · prototype

```
ovi. __anon41a10f120111::initialize(face,i,orbit_iterator<index_t>::ALL)
```

Реализация для этой записи пока не установлена.

<a id="sym-178714"></a>

## __anon41a10f120111::moveToCCW

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshClean.cpp, строка 275 · prototype

```
ovi. __anon41a10f120111::moveToCCW()
```

Реализация для этой записи пока не установлена.

<a id="sym-178715"></a>

## __anon41a10f120111::push_back

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshClean.cpp, строка 314 · prototype

```
dupVerts. __anon41a10f120111::push_back(j)
```

Реализация для этой записи пока не установлена.

<a id="sym-178716"></a>

## __anon41a10f120111::push_back

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshClean.cpp, строка 332 · prototype

```
dupAttr. __anon41a10f120111::push_back(UNUSED32)
```

Реализация для этой записи пока не установлена.

<a id="sym-178717"></a>

## __anon41a10f120111::insert

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshClean.cpp, строка 372 · prototype

```
dups. __anon41a10f120111::insert(std::pair<uint32_t,size_t> (j,curNewVert))
```

Комментарий исходника

```
Duplicate the vert
```

<a id="sym-178718"></a>

## __anon41a10f120111::push_back

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshClean.cpp, строка 379 · prototype

```
dupVerts. __anon41a10f120111::push_back(dupVerts[j-nVerts])
```

Реализация для этой записи пока не установлена.

<a id="sym-178719"></a>

## __anon41a10f120111::push_back

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshClean.cpp, строка 383 · prototype

```
dupVerts. __anon41a10f120111::push_back(j)
```

Реализация для этой записи пока не установлена.

<a id="sym-178720"></a>

## __anon41a10f120111::push_back

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshClean.cpp, строка 386 · prototype

```
dupAttr. __anon41a10f120111::push_back(a)
```

Реализация для этой записи пока не установлена.

<a id="sym-178721"></a>

## DirectX::Clean

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshClean.cpp, строка 426 · function

```
_Use_decl_annotations_ HRESULT DirectX::Clean(uint16_t * indices,size_t nFaces,size_t nVerts,uint32_t * adjacency,const uint32_t * attributes,std::vector<uint32_t> & dupVerts,bool breakBowties)
```

AST · строки 426–434

```
429 Объявляет — HRESULT hr = Validate( indices, nFaces, nVerts, adjacency, VALIDATE_DEFAULT );
430 Если ( FAILED(hr) )
431   Возвращает hr
433 Возвращает _Clean<uint16_t>( indices, nFaces, nVerts, adjacency, attributes, dupVerts, breakBowties )
```

<a id="sym-178722"></a>

## DirectX::Clean

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshClean.cpp, строка 439 · function

```
_Use_decl_annotations_ HRESULT DirectX::Clean(uint32_t * indices,size_t nFaces,size_t nVerts,uint32_t * adjacency,const uint32_t * attributes,std::vector<uint32_t> & dupVerts,bool breakBowties)
```

AST · строки 439–447

```
442 Объявляет — HRESULT hr = Validate( indices, nFaces, nVerts, adjacency, VALIDATE_DEFAULT );
443 Если ( FAILED(hr) )
444   Возвращает hr
446 Возвращает _Clean<uint32_t>( indices, nFaces, nVerts, adjacency, attributes, dupVerts, breakBowties )
```

<a id="sym-178723"></a>

## DirectX::GenerateGSAdjacency

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshGSAdjacency.cpp, строка 138 · function

```
_Use_decl_annotations_ HRESULT DirectX::GenerateGSAdjacency(const uint16_t * indices,size_t nFaces,const uint32_t * pointRep,const uint32_t * adjacency,size_t nVerts,uint16_t * indicesAdj)
```

AST · строки 138–142

```
141 Возвращает _GenerateGSAdjacency<uint16_t>( indices, nFaces, pointRep, adjacency, nVerts, indicesAdj )
```

<a id="sym-178724"></a>

## DirectX::GenerateGSAdjacency

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshGSAdjacency.cpp, строка 147 · function

```
_Use_decl_annotations_ HRESULT DirectX::GenerateGSAdjacency(const uint32_t * indices,size_t nFaces,const uint32_t * pointRep,const uint32_t * adjacency,size_t nVerts,uint32_t * indicesAdj)
```

AST · строки 147–151

```
150 Возвращает _GenerateGSAdjacency<uint32_t>( indices, nFaces, pointRep, adjacency, nVerts, indicesAdj )
```

<a id="sym-178725"></a>

## DirectX::ComputeNormals

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshNormals.cpp, строка 274 · function

```
_Use_decl_annotations_ HRESULT DirectX::ComputeNormals(const uint16_t * indices,size_t nFaces,const XMFLOAT3 * positions,size_t nVerts,DWORD flags,XMFLOAT3 * normals)
```

AST · строки 274–302

```
279 Если ( !indices || !positions || !nFaces || !nVerts || !normals )
280   Возвращает E_INVALIDARG
282 Если ( nVerts >= UINT16_MAX )
283   Возвращает E_INVALIDARG
285 Если ( ( uint64_t(nFaces) * 3 ) >= UINT32_MAX )
286   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
288 Объявляет — bool cw = (flags & CNORM_WIND_CW) ? true : false;
290 Если ( flags & CNORM_WEIGHT_BY_AREA )
292   Возвращает ComputeNormalsWeightedByArea<uint16_t>( indices, nFaces, positions, nVerts, cw, normals )
294 Иначе
294   Если ( flags & CNORM_WEIGHT_EQUAL )
296     Возвращает ComputeNormalsEqualWeight<uint16_t>( indices, nFaces, positions, nVerts, cw, normals )
298   Иначе
300     Возвращает ComputeNormalsWeightedByAngle<uint16_t>( indices, nFaces, positions, nVerts, cw, normals )
```

<a id="sym-178726"></a>

## DirectX::ComputeNormals

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshNormals.cpp, строка 305 · function

```
_Use_decl_annotations_ HRESULT DirectX::ComputeNormals(const uint32_t * indices,size_t nFaces,const XMFLOAT3 * positions,size_t nVerts,DWORD flags,XMFLOAT3 * normals)
```

AST · строки 305–333

```
310 Если ( !indices || !positions || !nFaces || !nVerts || !normals )
311   Возвращает E_INVALIDARG
313 Если ( nVerts >= UINT32_MAX )
314   Возвращает E_INVALIDARG
316 Если ( ( uint64_t(nFaces) * 3 ) >= UINT32_MAX )
317   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
319 Объявляет — bool cw = (flags & CNORM_WIND_CW) ? true : false;
321 Если ( flags & CNORM_WEIGHT_BY_AREA )
323   Возвращает ComputeNormalsWeightedByArea<uint32_t>( indices, nFaces, positions, nVerts, cw, normals )
325 Иначе
325   Если ( flags & CNORM_WEIGHT_EQUAL )
327     Возвращает ComputeNormalsEqualWeight<uint32_t>( indices, nFaces, positions, nVerts, cw, normals )
329   Иначе
331     Возвращает ComputeNormalsWeightedByAngle<uint32_t>( indices, nFaces, positions, nVerts, cw, normals )
```

<a id="sym-178727"></a>

## __anon39c913e00111::mesh_status::mesh_status

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 30 · function

```
__anon39c913e00111::mesh_status::mesh_status()
```

AST · строки 30–37

```
30 Инициализирует — : mUnprocessed{}, mFaceOffset(0), mFaceCount(0), mMaxSubset(0), mTotalFaces(0)
36 Пустое тело функции.
```

<a id="sym-178728"></a>

## __anon39c913e00111::mesh_status::reset

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 46 · prototype

```
mPhysicalNeighbors. __anon39c913e00111::mesh_status::reset(new (std::nothrow)neighborInfo[nFaces])
```

Комментарий исходника

```
Convert adjacency to 'physical' adjacency
```

<a id="sym-178729"></a>

## __anon39c913e00111::mesh_status::reset

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 159 · prototype

```
mListElements. __anon39c913e00111::mesh_status::reset(new (std::nothrow)listElement[mMaxSubset])
```

Реализация для этой записи пока не установлена.

<a id="sym-178730"></a>

## __anon39c913e00111::mesh_status::push_front

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 224 · prototype

```
__anon39c913e00111::mesh_status::push_front(faceIndex)
```

Вхождение вызова · строки 224–224

```
224 В теле другой функции вызывается push_front( faceIndex ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-178731"></a>

## __anon39c913e00111::mesh_status::isprocessed

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 230 · function

```
bool __anon39c913e00111::mesh_status::isprocessed(uint32_t face) const
```

AST · строки 230–235

```
232 Вызывает assert( face < mTotalFaces )
233 Вызывает assert( ( face >= mFaceOffset ) || ( face < ( mFaceOffset + mFaceCount ) ) )
234 Возвращает mListElements[ face - mFaceOffset ].processed
```

<a id="sym-178732"></a>

## __anon39c913e00111::mesh_status::unprocessed_count

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 237 · function

```
uint32_t __anon39c913e00111::mesh_status::unprocessed_count(uint32_t face) const
```

AST · строки 237–242

```
239 Вызывает assert( face < mTotalFaces )
240 Вызывает assert( ( face >= mFaceOffset ) || ( face < ( mFaceOffset + mFaceCount ) ) )
241 Возвращает mListElements[ face - mFaceOffset ].unprocessed
```

<a id="sym-178733"></a>

## __anon39c913e00111::mesh_status::find_initial

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 244 · function

```
uint32_t __anon39c913e00111::mesh_status::find_initial() const
```

AST · строки 244–253

```
246 Цикл — for( size_t j = 0; j < 4; ++j )
248   Если ( mUnprocessed[j] != UNUSED32 )
249     Возвращает uint32_t( mUnprocessed[ j ] + mFaceOffset )
252 Возвращает UNUSED32
```

<a id="sym-178734"></a>

## __anon39c913e00111::mesh_status::mark

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 255 · function

```
void __anon39c913e00111::mesh_status::mark(uint32_t face)
```

AST · строки 255–275

```
257 Вызывает assert( face < mTotalFaces )
258 Вызывает assert( ( face >= mFaceOffset ) || ( face < ( mFaceOffset + mFaceCount ) ) )
260 Объявляет — uint32_t faceIndex = uint32_t( face - mFaceOffset );
262 Вызывает assert( !mListElements[ faceIndex ].processed )
263 Записывает в mListElements[ faceIndex ].processed значение true
265 Вызывает remove( faceIndex )
267 Цикл — for( uint32_t n = 0; n < 3; ++n )
269   Объявляет — uint32_t neighbor = mPhysicalNeighbors[ face ].neighbors[ n ];
270   Если ( ( neighbor != UNUSED32 ) && !isprocessed( neighbor ) )
272     Вызывает decrement( neighbor )
```

<a id="sym-178735"></a>

## __anon39c913e00111::mesh_status::find_next

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 277 · function

```
uint32_t __anon39c913e00111::mesh_status::find_next(uint32_t face) const
```

AST · строки 277–327

```
279 Вызывает assert( face < mTotalFaces )
280 Вызывает assert( ( face >= mFaceOffset ) || ( face < ( mFaceOffset + mFaceCount ) ) )
282 Объявляет — uint32_t iret = 3;
283 Объявляет — uint32_t minNeighbor = UNUSED32;
284 Объявляет — uint32_t minNextNeighbor = 0;
286 Цикл — for( uint32_t n = 0; n < 3; ++n )
288   Объявляет — uint32_t neighbor = mPhysicalNeighbors[ face ].neighbors[ n ];
290   Если ( ( neighbor == UNUSED32 ) || isprocessed( neighbor ) )
291     Переходит к следующей итерации — continue;
293   Объявляет — uint32_t unprocessed = unprocessed_count( neighbor );
294   Вызывает assert( unprocessed < 3 )
296   Объявляет — uint32_t mintemp = UNUSED32;
298   Цикл — for( uint32_t nt = 0; nt < 3; ++nt )
300     Объявляет — uint32_t neighborTemp = mPhysicalNeighbors[ neighbor ].neighbors[ nt ];
302     Если ( ( neighborTemp == UNUSED32 ) || isprocessed( neighborTemp ) )
303       Переходит к следующей итерации — continue;
305     Объявляет — uint32_t next_count = unprocessed_count( neighborTemp );
306     Если ( next_count < mintemp )
307       Записывает в mintemp значение next_count
310   Если ( mintemp == UNUSED32 )
311     Записывает в mintemp значение 0
313   Если ( unprocessed < minNeighbor )
315     Записывает в iret значение n
316     Записывает в minNeighbor значение unprocessed
317     Записывает в minNextNeighbor значение mintemp
319   Иначе
319     Если ( ( unprocessed == minNeighbor ) && ( mintemp < minNextNeighbor ) )
321       Записывает в iret значение n
322       Записывает в minNextNeighbor значение mintemp
326 Возвращает iret
```

<a id="sym-178736"></a>

## __anon39c913e00111::mesh_status::get_neighbors

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 329 · function

```
const uint32_t __anon39c913e00111::mesh_status::get_neighbors(uint32_t face,uint32_t n) const
```

AST · строки 329–336

```
331 Вызывает assert( face < mTotalFaces )
332 Вызывает assert( n < 3 )
333 Вызывает _Analysis_assume_( face < mTotalFaces )
334 Вызывает _Analysis_assume_( n < 3 )
335 Возвращает mPhysicalNeighbors[ face ].neighbors[ n ]
```

<a id="sym-178737"></a>

## __anon39c913e00111::mesh_status::get_neighborsPtr

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 338 · function

```
const uint32_t * __anon39c913e00111::mesh_status::get_neighborsPtr(uint32_t face) const
```

AST · строки 338–342

```
340 Вызывает assert( face < mTotalFaces )
341 Возвращает &mPhysicalNeighbors[ face ].neighbors[ 0 ]
```

<a id="sym-178738"></a>

## __anon39c913e00111::mesh_status::push_front

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 345 · function

```
void __anon39c913e00111::mesh_status::push_front(uint32_t faceIndex)
```

AST · строки 345–360

```
347 Вызывает assert( faceIndex < mFaceCount )
349 Объявляет — uint32_t unprocessed = mListElements[ faceIndex ].unprocessed;
351 Объявляет — uint32_t head = mUnprocessed[ unprocessed ];
352 Записывает в mListElements[ faceIndex ].next значение head
354 Если ( head != UNUSED32 )
355   Записывает в mListElements[ head ].prev значение faceIndex
357 Записывает в mUnprocessed[ unprocessed ] значение faceIndex
359 Записывает в mListElements[ faceIndex ].prev значение UNUSED32
```

<a id="sym-178739"></a>

## __anon39c913e00111::mesh_status::remove

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 362 · function

```
void __anon39c913e00111::mesh_status::remove(uint32_t faceIndex)
```

AST · строки 362–397

```
364 Вызывает assert( faceIndex < mFaceCount )
366 Если ( mListElements[ faceIndex ].prev != UNUSED32 )
368   Вызывает assert( mUnprocessed[ mListElements[ faceIndex ].unprocessed ] != faceIndex )
370   Объявляет — uint32_t prev = mListElements[ faceIndex ].prev;
371   Объявляет — uint32_t next = mListElements[ faceIndex ].next;
373   Записывает в mListElements[ prev ].next значение next
375   Если ( next != UNUSED32 )
377     Записывает в mListElements[ next ].prev значение prev
380 Иначе
383   Вызывает assert( mUnprocessed[ mListElements[ faceIndex ].unprocessed ] == faceIndex )
385   Объявляет — uint32_t unprocessed = mListElements[ faceIndex ].unprocessed;
387   Записывает в mUnprocessed[ unprocessed ] значение mListElements[ faceIndex ].next
389   Если ( mUnprocessed[ unprocessed ] != UNUSED32 )
391     Записывает в mListElements[ mUnprocessed[ unprocessed ] ].prev значение UNUSED32
395 Записывает в mListElements[ faceIndex ].prev значение mListElements[ faceIndex ].next = UNUSED32
```

<a id="sym-178740"></a>

## __anon39c913e00111::mesh_status::decrement

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 399 · function

```
void __anon39c913e00111::mesh_status::decrement(uint32_t face)
```

AST · строки 399–414

```
401 Вызывает assert( face < mTotalFaces )
402 Вызывает assert( ( face >= mFaceOffset ) || ( face < ( mFaceOffset + mFaceCount ) ) )
403 Вызывает assert( !isprocessed(face) )
405 Объявляет — uint32_t faceIndex = uint32_t( face - mFaceOffset );
407 Вызывает assert( (mListElements[faceIndex].unprocessed >= 1) && (mListElements[faceIndex].unprocessed <= 3) )
409 Вызывает remove( faceIndex )
411 Обновляет mListElements[ faceIndex ].unprocessed операцией -= с 1
413 Вызывает push_front( faceIndex )
```

<a id="sym-178741"></a>

## __anon39c913e00111::counterclockwise_corner

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 443 · function

```
facecorner_t __anon39c913e00111::counterclockwise_corner(facecorner_t corner,mesh_status<index_t> & status)
```

AST · строки 443–450

```
445 Вызывает assert( corner.second != UNUSED32 )
446 Объявляет — uint32_t edge = ( corner.second + 2 ) % 3;
447 Объявляет — uint32_t neighbor = status.get_neighbors( corner.first, edge );
448 Объявляет — uint32_t point = ( neighbor == UNUSED32 ) ? UNUSED32 : find_edge( status.get_neighborsPtr( neighbor ), corner.first );
449 Возвращает facecorner_t( neighbor, point )
```

<a id="sym-178742"></a>

## __anon39c913e00111::sim_vcache::sim_vcache

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 457 · function

```
__anon39c913e00111::sim_vcache::sim_vcache()
```

AST · строки 457–457

```
457 Инициализирует — : mTail(0), mCacheSize(0)
457 Пустое тело функции.
```

<a id="sym-178743"></a>

## __anon39c913e00111::sim_vcache::initialize

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 459 · function

```
HRESULT __anon39c913e00111::sim_vcache::initialize(uint32_t cacheSize)
```

AST · строки 459–473

```
461 Если ( !cacheSize )
462   Возвращает E_INVALIDARG
464 Вызывает mFIFO.reset( new (std::nothrow) uint32_t[ cacheSize ] )
465 Если ( !mFIFO )
466   Возвращает E_OUTOFMEMORY
468 Записывает в mCacheSize значение cacheSize
470 Вызывает clear()
472 Возвращает S_OK
```

<a id="sym-178744"></a>

## __anon39c913e00111::sim_vcache::clear

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 475 · function

```
void __anon39c913e00111::sim_vcache::clear()
```

AST · строки 475–480

```
477 Вызывает assert( mFIFO != 0 )
478 Записывает в mTail значение 0
479 Вызывает memset( mFIFO.get(), 0xff, sizeof(uint32_t) * mCacheSize )
```

<a id="sym-178745"></a>

## __anon39c913e00111::sim_vcache::access

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 482 · function

```
bool __anon39c913e00111::sim_vcache::access(uint32_t vertex)
```

AST · строки 482–501

```
484 Вызывает assert( vertex != UNUSED32 )
485 Вызывает assert( mFIFO != 0 )
487 Цикл — for( size_t ptr = 0; ptr < mCacheSize; ++ptr )
489   Если ( mFIFO[ ptr ] == vertex )
491     Возвращает true
495 Записывает в mFIFO[ mTail ] значение vertex
496 Обновляет mTail операцией += с 1
497 Если ( mTail == mCacheSize )
498   Записывает в mTail значение 0
500 Возвращает false
```

<a id="sym-178746"></a>

## __anon39c913e00111::faceRemapInverse

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 526 · prototype

```
std::unique_ptr<uint32_t[]> __anon39c913e00111::faceRemapInverse(new (std::nothrow)uint32_t[nFaces])
```

Реализация для этой записи пока не установлена.

<a id="sym-178747"></a>

## __anon39c913e00111::mark

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 546 · prototype

```
status. __anon39c913e00111::mark(face)
```

Реализация для этой записи пока не установлена.

<a id="sym-178748"></a>

## __anon39c913e00111::mark

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 563 · prototype

```
status. __anon39c913e00111::mark(face)
```

Реализация для этой записи пока не установлена.

<a id="sym-178749"></a>

## __anon39c913e00111::faceRemapInverse

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 608 · prototype

```
std::unique_ptr<uint32_t[]> __anon39c913e00111::faceRemapInverse(new (std::nothrow)uint32_t[nFaces])
```

Реализация для этой записи пока не установлена.

<a id="sym-178750"></a>

## __anon39c913e00111::clear

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 623 · prototype

```
vcache. __anon39c913e00111::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-178751"></a>

## __anon39c913e00111::nextCorner

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 626 · prototype

```
facecorner_t __anon39c913e00111::nextCorner(UNUSED32,UNUSED32)
```

Реализация для этой записи пока не установлена.

<a id="sym-178752"></a>

## __anon39c913e00111::curCorner

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 627 · prototype

```
facecorner_t __anon39c913e00111::curCorner(UNUSED32,UNUSED32)
```

Реализация для этой записи пока не установлена.

<a id="sym-178753"></a>

## __anon39c913e00111::tempRemap

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 779 · prototype

```
std::unique_ptr<uint32_t[]> __anon39c913e00111::tempRemap(new (std::nothrow)uint32_t[nVerts])
```

Реализация для этой записи пока не установлена.

<a id="sym-178754"></a>

## DirectX::AttributeSort

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 831 · function

```
_Use_decl_annotations_ HRESULT DirectX::AttributeSort(size_t nFaces,uint32_t * attributes,uint32_t * faceRemap)
```

AST · строки 831–861

```
833 Если ( !nFaces || !attributes || !faceRemap )
834   Возвращает E_INVALIDARG
836 Если ( ( uint64_t(nFaces) * 3 ) >= UINT32_MAX )
837   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
839 Операция — typedef std::pair<uint32_t,uint32_t> intpair_t;
841 Объявляет — std::vector<intpair_t> list;
842 Вызывает list.reserve( nFaces )
843 Цикл — for( uint32_t j=0; j < nFaces; ++j )
845   Вызывает list.emplace_back( intpair_t( attributes[ j ], j ) )
848 Вызывает std::stable_sort( list.begin(), list.end(), [](const intpair_t& a, const intpair_t& b ) -> bool { return (a.first < b.first); })
853 Объявляет — auto it = list.begin();
854 Цикл — for( uint32_t j = 0; j < nFaces; ++j, ++it )
856   Записывает в attributes[ j ] значение it->first
857   Записывает в faceRemap[ j ] значение it->second
860 Возвращает S_OK
```

<a id="sym-178755"></a>

## DirectX::AttributeSort::__anon39c913e00202

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 849 · function

```
bool DirectX::AttributeSort::__anon39c913e00202(const intpair_t& a, const intpair_t& b )
```

Лямбда AST · строки 849–851

```
848 Захват лямбды — []
850 Возвращает (a.first < b.first)
```

<a id="sym-178756"></a>

## DirectX::OptimizeFaces

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 866 · function

```
_Use_decl_annotations_ HRESULT DirectX::OptimizeFaces(const uint16_t * indices,size_t nFaces,const uint32_t * adjacency,uint32_t * faceRemap,uint32_t vertexCache,uint32_t restart)
```

AST · строки 866–886

```
869 Если ( !indices || !nFaces || !adjacency || !faceRemap )
870   Возвращает E_INVALIDARG
872 Если ( ( uint64_t(nFaces) * 3 ) >= UINT32_MAX )
873   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
875 Если ( vertexCache == OPTFACES_V_STRIPORDER )
877   Возвращает _StripReorder<uint16_t>( indices, nFaces, adjacency, nullptr, faceRemap )
879 Иначе
881   Если ( restart > vertexCache )
882     Возвращает E_INVALIDARG
884   Возвращает _VertexCacheStripReorder<uint16_t>( indices, nFaces, adjacency, nullptr, faceRemap, vertexCache, restart )
```

<a id="sym-178757"></a>

## DirectX::OptimizeFaces

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 889 · function

```
_Use_decl_annotations_ HRESULT DirectX::OptimizeFaces(const uint32_t * indices,size_t nFaces,const uint32_t * adjacency,uint32_t * faceRemap,uint32_t vertexCache,uint32_t restart)
```

AST · строки 889–909

```
892 Если ( !indices || !nFaces || !adjacency || !faceRemap )
893   Возвращает E_INVALIDARG
895 Если ( ( uint64_t(nFaces) * 3 ) >= UINT32_MAX )
896   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
898 Если ( vertexCache == OPTFACES_V_STRIPORDER )
900   Возвращает _StripReorder<uint32_t>( indices, nFaces, adjacency, nullptr, faceRemap )
902 Иначе
904   Если ( restart > vertexCache )
905     Возвращает E_INVALIDARG
907   Возвращает _VertexCacheStripReorder<uint32_t>( indices, nFaces, adjacency, nullptr, faceRemap, vertexCache, restart )
```

<a id="sym-178758"></a>

## DirectX::OptimizeFacesEx

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 914 · function

```
_Use_decl_annotations_ HRESULT DirectX::OptimizeFacesEx(const uint16_t * indices,size_t nFaces,const uint32_t * adjacency,const uint32_t * attributes,uint32_t * faceRemap,uint32_t vertexCache,uint32_t restart)
```

AST · строки 914–934

```
917 Если ( !indices || !nFaces || !adjacency || !attributes || !faceRemap )
918   Возвращает E_INVALIDARG
920 Если ( ( uint64_t(nFaces) * 3 ) >= UINT32_MAX )
921   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
923 Если ( vertexCache == OPTFACES_V_STRIPORDER )
925   Возвращает _StripReorder<uint16_t>( indices, nFaces, adjacency, attributes, faceRemap )
927 Иначе
929   Если ( restart > vertexCache )
930     Возвращает E_INVALIDARG
932   Возвращает _VertexCacheStripReorder<uint16_t>( indices, nFaces, adjacency, attributes, faceRemap, vertexCache, restart )
```

<a id="sym-178759"></a>

## DirectX::OptimizeFacesEx

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 937 · function

```
_Use_decl_annotations_ HRESULT DirectX::OptimizeFacesEx(const uint32_t * indices,size_t nFaces,const uint32_t * adjacency,const uint32_t * attributes,uint32_t * faceRemap,uint32_t vertexCache,uint32_t restart)
```

AST · строки 937–957

```
940 Если ( !indices || !nFaces || !adjacency || !attributes || !faceRemap )
941   Возвращает E_INVALIDARG
943 Если ( ( uint64_t(nFaces) * 3 ) >= UINT32_MAX )
944   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
946 Если ( vertexCache == OPTFACES_V_STRIPORDER )
948   Возвращает _StripReorder<uint32_t>( indices, nFaces, adjacency, attributes, faceRemap )
950 Иначе
952   Если ( restart > vertexCache )
953     Возвращает E_INVALIDARG
955   Возвращает _VertexCacheStripReorder<uint32_t>( indices, nFaces, adjacency, attributes, faceRemap, vertexCache, restart )
```

<a id="sym-178760"></a>

## DirectX::OptimizeVertices

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 962 · function

```
_Use_decl_annotations_ HRESULT DirectX::OptimizeVertices(const uint16_t * indices,size_t nFaces,size_t nVerts,uint32_t * vertexRemap)
```

AST · строки 962–965

```
964 Возвращает _OptimizeVertices<uint16_t>( indices, nFaces, nVerts, vertexRemap )
```

<a id="sym-178761"></a>

## DirectX::OptimizeVertices

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshOptimize.cpp, строка 968 · function

```
_Use_decl_annotations_ HRESULT DirectX::OptimizeVertices(const uint32_t * indices,size_t nFaces,size_t nVerts,uint32_t * vertexRemap)
```

AST · строки 968–971

```
970 Возвращает _OptimizeVertices<uint32_t>( indices, nFaces, nVerts, vertexRemap )
```

<a id="sym-178762"></a>

## DirectX::orbit_iterator::initialize

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshP.h, строка 113 · function

```
void DirectX::orbit_iterator::initialize(uint32_t face,uint32_t point,WalkType wtype)
```

AST · строки 113–130

```
115 Записывает в m_face значение m_currentFace = face
116 Записывает в m_pointIndex значение point
117 Записывает в m_clockWise значение ( wtype != CCW )
118 Записывает в m_stopOnBoundary значение ( wtype != ALL )
120 Записывает в m_nextEdge значение find( face, point )
121 Вызывает assert( m_nextEdge < 3 )
122 Вызывает _Analysis_assume_( m_nextEdge < 3 )
124 Если ( !m_clockWise )
126   Записывает в m_nextEdge значение ( m_nextEdge + 2 ) % 3
129 Записывает в m_currentEdge значение m_nextEdge
```

<a id="sym-178763"></a>

## DirectX::orbit_iterator::find

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshP.h, строка 132 · function

```
uint32_t DirectX::orbit_iterator::find(uint32_t face,uint32_t point)
```

AST · строки 132–146

```
134 Вызывает assert( face < m_nFaces )
135 Вызывает _Analysis_assume_( face < m_nFaces )
137 Если ( m_indices[ face*3 ] == point )
138   Возвращает 0
139 Иначе
139   Если ( m_indices[ face*3 + 1 ] == point )
140     Возвращает 1
141   Иначе
143     Вызывает assert( m_indices[ face*3 + 2 ] == point )
144     Возвращает 2
```

<a id="sym-178764"></a>

## DirectX::orbit_iterator::nextFace

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshP.h, строка 148 · function

```
uint32_t DirectX::orbit_iterator::nextFace()
```

AST · строки 148–219

```
150 Вызывает assert( !done() )
152 Объявляет — uint32_t ret = m_currentFace;
153 Записывает в m_currentEdge значение m_nextEdge
155 Цикл — for(;;)
157   Объявляет — uint32_t prevFace = m_currentFace;
159   Вызывает assert( ( m_currentFace * 3 + m_nextEdge ) < ( m_nFaces * 3) )
160   Вызывает _Analysis_assume_( ( m_currentFace * 3 + m_nextEdge ) < ( m_nFaces * 3) )
162   Записывает в m_currentFace значение m_adjacency[ m_currentFace * 3 + m_nextEdge ]
164   Если ( m_currentFace == m_face )
167     Записывает в m_currentFace значение UNUSED32
168     Выходит из ближайшего цикла или switch — break;
170   Иначе
170     Если ( m_currentFace != UNUSED32 )
172       Вызывает assert( ( m_currentFace * 3 + 2 ) < ( m_nFaces * 3) )
173       Вызывает _Analysis_assume_( ( m_currentFace * 3 + 2 ) < ( m_nFaces * 3) )
175       Если ( m_adjacency[ m_currentFace * 3 ] == prevFace )
176         Записывает в m_nextEdge значение 0
177       Иначе
177         Если ( m_adjacency[ m_currentFace * 3 + 1 ] == prevFace )
178           Записывает в m_nextEdge значение 1
179         Иначе
181           Вызывает assert( m_adjacency[ m_currentFace * 3 + 2 ] == prevFace )
182           Записывает в m_nextEdge значение 2
185       Если ( m_clockWise )
187         Записывает в m_nextEdge значение ( m_nextEdge + 1 ) % 3
189       Иначе
191         Записывает в m_nextEdge значение ( m_nextEdge + 2 ) % 3
194       Выходит из ближайшего цикла или switch — break;
196     Иначе
196       Если ( m_clockWise && !m_stopOnBoundary )
199         Записывает в m_clockWise значение false
200         Записывает в m_currentFace значение m_face
202         Записывает в m_nextEdge значение find( m_face, m_pointIndex )
203         Вызывает assert( m_nextEdge < 3 )
204         Вызывает _Analysis_assume_( m_nextEdge < 3 )
206         Записывает в m_nextEdge значение ( m_nextEdge + 2 ) % 3
207         Записывает в m_currentEdge значение ( m_currentEdge + 2 ) %3
211       Иначе
214         Выходит из ближайшего цикла или switch — break;
218 Возвращает ret
```

<a id="sym-178765"></a>

## DirectX::orbit_iterator::moveToCCW

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshP.h, строка 221 · function

```
bool DirectX::orbit_iterator::moveToCCW()
```

AST · строки 221–275

```
223 Записывает в m_currentFace значение m_face
225 Записывает в m_nextEdge значение find( m_currentFace, m_pointIndex )
226 Объявляет — uint32_t initialNextEdge = m_nextEdge;
227 Вызывает assert( m_nextEdge < 3 )
228 Вызывает _Analysis_assume_( m_nextEdge < 3 )
230 Записывает в m_nextEdge значение ( m_nextEdge + 2 ) % 3
232 Объявляет — bool ret = false;
234 Объявляет — uint32_t prevFace;
235 Тело цикла — do
237   Записывает в prevFace значение m_currentFace
238   Записывает в m_currentFace значение m_adjacency[ m_currentFace * 3 + m_nextEdge ]
240   Если ( m_currentFace != UNUSED32 )
242     Если ( m_adjacency[ m_currentFace * 3 ] == prevFace )
243       Записывает в m_nextEdge значение 0
244     Иначе
244       Если ( m_adjacency[ m_currentFace * 3 + 1 ] == prevFace )
245         Записывает в m_nextEdge значение 1
246       Иначе
248         Вызывает assert( m_adjacency[ m_currentFace * 3 + 2 ] == prevFace )
249         Записывает в m_nextEdge значение 2
252     Записывает в m_nextEdge значение ( m_nextEdge + 2 ) % 3
235 Условие продолжения — ( (m_currentFace != m_face) && (m_currentFace != UNUSED32 ) )
257 Если ( m_currentFace == UNUSED32 )
259   Записывает в m_currentFace значение prevFace
260   Записывает в m_nextEdge значение ( m_nextEdge + 1 ) % 3
262   Записывает в m_pointIndex значение m_indices[ m_currentFace * 3 + m_nextEdge ]
264   Записывает в ret значение true
266 Иначе
268   Записывает в m_nextEdge значение initialNextEdge
271 Записывает в m_clockWise значение true
272 Записывает в m_currentEdge значение m_nextEdge
273 Записывает в m_face значение m_currentFace
274 Возвращает ret
```

<a id="sym-178766"></a>

## DirectX::orbit_iterator::done

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshP.h, строка 277 · function

```
bool DirectX::orbit_iterator::done() const
```

AST · строки 277–277

```
277 Возвращает ( m_currentFace == UNUSED32 )
```

<a id="sym-178767"></a>

## DirectX::orbit_iterator::getpoint

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshP.h, строка 278 · function

```
uint32_t DirectX::orbit_iterator::getpoint() const
```

AST · строки 278–278

```
278 Возвращает m_clockWise ? m_currentEdge : ( ( m_currentEdge + 1 ) % 3 )
```

<a id="sym-178768"></a>

## __anon0714f3040111::temp

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshRemap.cpp, строка 79 · prototype

```
std::unique_ptr<uint8_t[]> __anon0714f3040111::temp(new (std::nothrow)uint8_t[(sizeof (bool)+sizeof (uint32_t))* nFaces])
```

Реализация для этой записи пока не установлена.

<a id="sym-178769"></a>

## __anon0714f3040111::SwapVertices

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshRemap.cpp, строка 154 · function

```
HRESULT __anon0714f3040111::SwapVertices(_Inout_updates_bytes_all_ (nVerts * stride)void * vb,size_t stride,size_t nVerts,_Inout_updates_all_opt_ (nVerts)uint32_t * pointRep,_In_reads_ (nVerts)const uint32_t * vertexRemap)
```

AST · строки 154–243

```
157 Если ( !vb || !stride || !nVerts || !vertexRemap )
158   Возвращает E_INVALIDARG
160 Если ( stride > D3D11_REQ_MULTI_ELEMENT_STRUCTURE_SIZE_IN_BYTES )
161   Возвращает E_INVALIDARG
163 Объявляет — std::unique_ptr<uint8_t[]> temp( new (std::nothrow) uint8_t[ ( sizeof(bool) * nVerts ) + stride ] );
164 Если ( !temp )
165   Возвращает E_OUTOFMEMORY
167 Объявляет — auto moved = reinterpret_cast<bool*>( temp.get() );
168 Вызывает memset( moved, 0, sizeof(bool) * nVerts )
170 Объявляет — auto vbtemp = temp.get() + sizeof(bool) * nVerts;
172 Объявляет — auto ptr = reinterpret_cast<uint8_t*>( vb );
174 Цикл — for( size_t j = 0; j < nVerts; ++j )
176   Если ( moved[j] )
177     Переходит к следующей итерации — continue;
179   Объявляет — uint32_t dest = vertexRemap[ j ];
181   Если ( dest == UNUSED32 )
182     Переходит к следующей итерации — continue;
184   Если ( dest >= nVerts )
185     Возвращает E_UNEXPECTED
187   Объявляет — bool next = false;
189   Цикл с условием — while( dest != j )
192     Ветка препроцессора — #ifdef _PREFAST_
193       Операция — #pragma prefast(push)
194       Операция — #pragma prefast(disable : 26019, "PREfast noise: Esp:1307")
196     Вызывает memcpy( vbtemp, ptr + dest*stride, stride )
197     Вызывает memcpy( ptr + dest*stride, ptr + j*stride, stride )
198     Вызывает memcpy( ptr + j*stride, vbtemp, stride )
199     Ветка препроцессора — #ifdef _PREFAST_
200       Операция — #pragma prefast(pop)
203     Если ( pointRep )
205       Вызывает std::swap( pointRep[ dest ], pointRep[ j ] )
207       Объявляет — uint32_t pr = pointRep[ dest ];
208       Если ( pr < nVerts )
210         Записывает в pointRep[ dest ] значение vertexRemap[ pr ]
214     Записывает в moved[ dest ] значение true
216     Записывает в dest значение vertexRemap[ dest ]
218     Если ( dest == UNUSED32 || moved[dest] )
220       Записывает в next значение true
221       Выходит из ближайшего цикла или switch — break;
224     Если ( dest >= nVerts )
225       Возвращает E_FAIL
228   Если ( next )
229     Переходит к следующей итерации — continue;
231   Если ( pointRep )
234     Объявляет — uint32_t pr = pointRep[ j ];
235     Если ( pr < nVerts )
237       Записывает в pointRep[ j ] значение vertexRemap[ pr ]
242 Возвращает S_OK
```

<a id="sym-178770"></a>

## DirectX::ReorderIB

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshRemap.cpp, строка 338 · function

```
_Use_decl_annotations_ HRESULT DirectX::ReorderIB(const uint16_t * ibin,size_t nFaces,const uint32_t * faceRemap,uint16_t * ibout)
```

AST · строки 338–350

```
340 Если ( !ibin || !nFaces || !faceRemap || !ibout )
341   Возвращает E_INVALIDARG
343 Если ( ( uint64_t(nFaces) * 3 ) >= UINT32_MAX )
344   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
346 Если ( ibin == ibout )
347   Возвращает HRESULT_FROM_WIN32( ERROR_NOT_SUPPORTED )
349 Возвращает ReorderFaces<uint16_t>( ibin, nFaces, nullptr, faceRemap, ibout, nullptr )
```

<a id="sym-178771"></a>

## DirectX::ReorderIB

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshRemap.cpp, строка 353 · function

```
_Use_decl_annotations_ HRESULT DirectX::ReorderIB(uint16_t * ib,size_t nFaces,const uint32_t * faceRemap)
```

AST · строки 353–362

```
355 Если ( !ib || !nFaces || !faceRemap )
356   Возвращает E_INVALIDARG
358 Если ( ( uint64_t(nFaces) * 3 ) >= UINT32_MAX )
359   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
361 Возвращает SwapFaces<uint16_t>( ib, nFaces, nullptr, faceRemap )
```

<a id="sym-178772"></a>

## DirectX::ReorderIB

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshRemap.cpp, строка 367 · function

```
_Use_decl_annotations_ HRESULT DirectX::ReorderIB(const uint32_t * ibin,size_t nFaces,const uint32_t * faceRemap,uint32_t * ibout)
```

AST · строки 367–379

```
369 Если ( !ibin || !nFaces || !faceRemap || !ibout )
370   Возвращает E_INVALIDARG
372 Если ( ( uint64_t(nFaces) * 3 ) >= UINT32_MAX )
373   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
375 Если ( ibin == ibout )
376   Возвращает HRESULT_FROM_WIN32( ERROR_NOT_SUPPORTED )
378 Возвращает ReorderFaces<uint32_t>( ibin, nFaces, nullptr, faceRemap, ibout, nullptr )
```

<a id="sym-178773"></a>

## DirectX::ReorderIB

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshRemap.cpp, строка 382 · function

```
_Use_decl_annotations_ HRESULT DirectX::ReorderIB(uint32_t * ib,size_t nFaces,const uint32_t * faceRemap)
```

AST · строки 382–391

```
384 Если ( !ib || !nFaces || !faceRemap )
385   Возвращает E_INVALIDARG
387 Если ( ( uint64_t(nFaces) * 3 ) >= UINT32_MAX )
388   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
390 Возвращает SwapFaces<uint32_t>( ib, nFaces, nullptr, faceRemap )
```

<a id="sym-178774"></a>

## DirectX::ReorderIBAndAdjacency

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshRemap.cpp, строка 398 · function

```
_Use_decl_annotations_ HRESULT DirectX::ReorderIBAndAdjacency(const uint16_t * ibin,size_t nFaces,const uint32_t * adjin,const uint32_t * faceRemap,uint16_t * ibout,uint32_t * adjout)
```

AST · строки 398–411

```
401 Если ( !ibin || !nFaces || !adjin || !faceRemap || !ibout || !adjout )
402   Возвращает E_INVALIDARG
404 Если ( ( uint64_t(nFaces) * 3 ) >= UINT32_MAX )
405   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
407 Если ( ( ibin == ibout ) || ( adjin == adjout ) )
408   Возвращает HRESULT_FROM_WIN32( ERROR_NOT_SUPPORTED )
410 Возвращает ReorderFaces<uint16_t>( ibin, nFaces, adjin, faceRemap, ibout, adjout )
```

<a id="sym-178775"></a>

## DirectX::ReorderIBAndAdjacency

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshRemap.cpp, строка 414 · function

```
_Use_decl_annotations_ HRESULT DirectX::ReorderIBAndAdjacency(uint16_t * ib,size_t nFaces,uint32_t * adj,const uint32_t * faceRemap)
```

AST · строки 414–423

```
416 Если ( !ib || !nFaces || !adj || !faceRemap )
417   Возвращает E_INVALIDARG
419 Если ( ( uint64_t(nFaces) * 3 ) >= UINT32_MAX )
420   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
422 Возвращает SwapFaces<uint16_t>( ib, nFaces, adj, faceRemap )
```

<a id="sym-178776"></a>

## DirectX::ReorderIBAndAdjacency

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshRemap.cpp, строка 428 · function

```
_Use_decl_annotations_ HRESULT DirectX::ReorderIBAndAdjacency(const uint32_t * ibin,size_t nFaces,const uint32_t * adjin,const uint32_t * faceRemap,uint32_t * ibout,uint32_t * adjout)
```

AST · строки 428–441

```
431 Если ( !ibin || !nFaces || !adjin || !faceRemap || !ibout || !adjout )
432   Возвращает E_INVALIDARG
434 Если ( ( uint64_t(nFaces) * 3 ) >= UINT32_MAX )
435   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
437 Если ( ( ibin == ibout ) || ( adjin == adjout ) )
438   Возвращает HRESULT_FROM_WIN32( ERROR_NOT_SUPPORTED )
440 Возвращает ReorderFaces<uint32_t>( ibin, nFaces, adjin, faceRemap, ibout, adjout )
```

<a id="sym-178777"></a>

## DirectX::ReorderIBAndAdjacency

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshRemap.cpp, строка 444 · function

```
_Use_decl_annotations_ HRESULT DirectX::ReorderIBAndAdjacency(uint32_t * ib,size_t nFaces,uint32_t * adj,const uint32_t * faceRemap)
```

AST · строки 444–453

```
446 Если ( !ib || !nFaces || !adj || !faceRemap )
447   Возвращает E_INVALIDARG
449 Если ( ( uint64_t(nFaces) * 3 ) >= UINT32_MAX )
450   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
452 Возвращает SwapFaces<uint32_t>( ib, nFaces, adj, faceRemap )
```

<a id="sym-178778"></a>

## DirectX::FinalizeIB

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshRemap.cpp, строка 460 · function

```
_Use_decl_annotations_ HRESULT DirectX::FinalizeIB(const uint16_t * ibin,size_t nFaces,const uint32_t * vertexRemap,size_t nVerts,uint16_t * ibout)
```

AST · строки 460–463

```
462 Возвращает _FinalizeIB<uint16_t>( ibin, nFaces, vertexRemap, nVerts, ibout )
```

<a id="sym-178779"></a>

## DirectX::FinalizeIB

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshRemap.cpp, строка 466 · function

```
_Use_decl_annotations_ HRESULT DirectX::FinalizeIB(uint16_t * ib,size_t nFaces,const uint32_t * vertexRemap,size_t nVerts)
```

AST · строки 466–469

```
468 Возвращает _FinalizeIB<uint16_t>( ib, nFaces, vertexRemap, nVerts )
```

<a id="sym-178780"></a>

## DirectX::FinalizeIB

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshRemap.cpp, строка 474 · function

```
_Use_decl_annotations_ HRESULT DirectX::FinalizeIB(const uint32_t * ibin,size_t nFaces,const uint32_t * vertexRemap,size_t nVerts,uint32_t * ibout)
```

AST · строки 474–477

```
476 Возвращает _FinalizeIB<uint32_t>( ibin, nFaces, vertexRemap, nVerts, ibout )
```

<a id="sym-178781"></a>

## DirectX::FinalizeIB

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshRemap.cpp, строка 480 · function

```
_Use_decl_annotations_ HRESULT DirectX::FinalizeIB(uint32_t * ib,size_t nFaces,const uint32_t * vertexRemap,size_t nVerts)
```

AST · строки 480–483

```
482 Возвращает _FinalizeIB<uint32_t>( ib, nFaces, vertexRemap, nVerts )
```

<a id="sym-178782"></a>

## DirectX::FinalizeVB

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshRemap.cpp, строка 493 · function

```
_Use_decl_annotations_ HRESULT DirectX::FinalizeVB(const void * vbin,size_t stride,size_t nVerts,const uint32_t * dupVerts,size_t nDupVerts,const uint32_t * vertexRemap,void * vbout)
```

AST · строки 493–570

```
497 Если ( !vbin || !stride || !nVerts || !vbout )
498   Возвращает E_INVALIDARG
500 Если ( !dupVerts && !vertexRemap )
501   Возвращает E_INVALIDARG
503 Если ( dupVerts && !nDupVerts )
504   Возвращает E_INVALIDARG
506 Если ( !dupVerts && nDupVerts > 0 )
507   Возвращает E_INVALIDARG
509 Если ( nVerts >= UINT32_MAX )
510   Возвращает E_INVALIDARG
512 Если ( stride > D3D11_REQ_MULTI_ELEMENT_STRUCTURE_SIZE_IN_BYTES )
513   Возвращает E_INVALIDARG
515 Если ( (uint64_t(nVerts) + uint64_t(nDupVerts) ) >= UINT32_MAX )
516   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
518 Если ( vbin == vbout )
519   Возвращает HRESULT_FROM_WIN32( ERROR_NOT_SUPPORTED )
521 Объявляет — size_t newVerts = nVerts + nDupVerts;
523 Объявляет — auto sptr = reinterpret_cast<const uint8_t*>( vbin );
524 Объявляет — auto dptr = reinterpret_cast<uint8_t*>( vbout );
526 Ветка препроцессора — #ifdef _DEBUG
527   Вызывает memset( vbout, 0, newVerts * stride )
530 Цикл — for( size_t j = 0; j < nVerts; ++j )
532   Объявляет — uint32_t dest = ( vertexRemap ) ? vertexRemap[ j ] : uint32_t(j);
534   Если ( dest == UNUSED32 )
538   Иначе
538     Если ( dest < newVerts )
540       Вызывает memcpy( dptr + dest * stride, sptr, stride )
542     Иначе
543       Возвращает E_FAIL
545   Обновляет sptr операцией += с stride
548 Если ( dupVerts )
550   Цикл — for( size_t j = 0; j < nDupVerts; ++j )
552     Объявляет — uint32_t dup = dupVerts[ j ];
553     Объявляет — uint32_t dest = ( vertexRemap ) ? vertexRemap[ nVerts + j ] : uint32_t( nVerts + j );
555     Если ( dest == UNUSED32 )
559     Иначе
559       Если ( dup < nVerts && dest < newVerts )
561         Записывает в sptr значение reinterpret_cast<const uint8_t*>( vbin ) + dup * stride
562         Вызывает memcpy( dptr + dest * stride, sptr, stride )
564       Иначе
565         Возвращает E_FAIL
569 Возвращает S_OK
```

<a id="sym-178783"></a>

## DirectX::FinalizeVB

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshRemap.cpp, строка 575 · function

```
_Use_decl_annotations_ HRESULT DirectX::FinalizeVB(void * vb,size_t stride,size_t nVerts,const uint32_t * vertexRemap)
```

AST · строки 575–581

```
577 Если ( nVerts >= UINT32_MAX )
578   Возвращает E_INVALIDARG
580 Возвращает SwapVertices( vb, stride, nVerts, nullptr, vertexRemap )
```

<a id="sym-178784"></a>

## DirectX::FinalizeVBAndPointReps

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshRemap.cpp, строка 592 · function

```
_Use_decl_annotations_ HRESULT DirectX::FinalizeVBAndPointReps(const void * vbin,size_t stride,size_t nVerts,const uint32_t * prin,const uint32_t * dupVerts,size_t nDupVerts,const uint32_t * vertexRemap,void * vbout,uint32_t * prout)
```

AST · строки 592–712

```
596 Если ( !vbin || !stride || !nVerts || !prin || !vbout || !prout )
597   Возвращает E_INVALIDARG
599 Если ( !dupVerts && !vertexRemap )
600   Возвращает E_INVALIDARG
602 Если ( dupVerts && !nDupVerts )
603   Возвращает E_INVALIDARG
605 Если ( !dupVerts && nDupVerts > 0 )
606   Возвращает E_INVALIDARG
608 Если ( nVerts >= UINT32_MAX )
609   Возвращает E_INVALIDARG
611 Если ( stride > D3D11_REQ_MULTI_ELEMENT_STRUCTURE_SIZE_IN_BYTES )
612   Возвращает E_INVALIDARG
614 Если ( (uint64_t(nVerts) + uint64_t(nDupVerts) ) >= UINT32_MAX )
615   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
617 Если ( vbin == vbout )
618   Возвращает HRESULT_FROM_WIN32( ERROR_NOT_SUPPORTED )
620 Объявляет — size_t newVerts = nVerts + nDupVerts;
622 Объявляет — auto sptr = reinterpret_cast<const uint8_t*>( vbin );
623 Объявляет — auto dptr = reinterpret_cast<uint8_t*>( vbout );
625 Ветка препроцессора — #ifdef _DEBUG
626   Вызывает memset( vbout, 0, newVerts * stride )
629 Объявляет — std::unique_ptr<uint32_t[]> pointRep( new uint32_t[ nVerts + nDupVerts ] );
630 Вызывает memcpy( pointRep.get(), prin, sizeof(uint32_t) * nVerts )
631 Цикл — for( size_t i = 0; i < nDupVerts; ++i )
633   Записывает в pointRep[ i + nVerts ] значение prin[ dupVerts[ i ] ]
636 Если ( vertexRemap )
639   Цикл — for( uint32_t i = 0; i < newVerts; ++i )
641     Если ( vertexRemap[ i ] != UNUSED32 )
643       Объявляет — uint32_t old = pointRep[ i ];
644       Если ( ( old != UNUSED32 ) && ( vertexRemap[old] == UNUSED32 ) )
646         Записывает в pointRep[ i ] значение i
648         Цикл — for( size_t k = (i+1); k < newVerts; ++k )
650           Если ( pointRep[ k ] == old )
651             Записывает в pointRep[ k ] значение i
658 Объявляет — size_t j = 0;
660 Цикл — for( ; j < nVerts; ++j )
662   Объявляет — uint32_t dest = ( vertexRemap ) ? vertexRemap[ j ] : uint32_t(j);
664   Если ( dest == UNUSED32 )
668   Иначе
668     Если ( dest < newVerts )
670       Вызывает memcpy( dptr + dest * stride, sptr, stride )
672       Объявляет — uint32_t pr = pointRep[ j ];
673       Если ( pr < newVerts )
675         Записывает в prout[ dest ] значение ( vertexRemap ) ? vertexRemap[ pr ] : pr
678     Иначе
679       Возвращает E_FAIL
681   Обновляет sptr операцией += с stride
684 Если ( dupVerts )
686   Цикл — for( size_t k = 0; k < nDupVerts; ++k )
688     Объявляет — uint32_t dup = dupVerts[ k ];
689     Объявляет — uint32_t dest = ( vertexRemap ) ? vertexRemap[ nVerts + k ] : uint32_t( nVerts + k );
691     Если ( dest == UNUSED32 )
695     Иначе
695       Если ( dup < nVerts && dest < newVerts )
697         Записывает в sptr значение reinterpret_cast<const uint8_t*>( vbin ) + dup * stride
698         Вызывает memcpy( dptr + dest * stride, sptr, stride )
700         Объявляет — uint32_t pr = pointRep[ nVerts + k ];
701         Если (pr < (nVerts + nDupVerts) )
703           Записывает в prout[ dest ] значение ( vertexRemap ) ? vertexRemap[ pr ] : pr
706       Иначе
707         Возвращает E_FAIL
711 Возвращает S_OK
```

<a id="sym-178785"></a>

## DirectX::FinalizeVBAndPointReps

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshRemap.cpp, строка 717 · function

```
_Use_decl_annotations_ HRESULT DirectX::FinalizeVBAndPointReps(void * vb,size_t stride,size_t nVerts,uint32_t * pointRep,const uint32_t * vertexRemap)
```

AST · строки 717–745

```
719 Если ( nVerts >= UINT32_MAX )
720   Возвращает E_INVALIDARG
722 Если ( !pointRep || !vertexRemap )
723   Возвращает E_INVALIDARG
726 Цикл — for( uint32_t i = 0; i < nVerts; ++i )
728   Если ( vertexRemap[ i ] != UNUSED32 )
730     Объявляет — uint32_t old = pointRep[ i ];
731     Если ( ( old != UNUSED32 ) && ( vertexRemap[old] == UNUSED32 ) )
733       Записывает в pointRep[ i ] значение i
735       Цикл — for( size_t k = (i+1); k < nVerts; ++k )
737         Если ( pointRep[ k ] == old )
738           Записывает в pointRep[ k ] значение i
744 Возвращает SwapVertices( vb, stride, nVerts, pointRep, vertexRemap )
```

<a id="sym-178786"></a>

## DirectX::ComputeTangentFrame

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshTangentFrame.cpp, строка 202 · function

```
_Use_decl_annotations_ HRESULT DirectX::ComputeTangentFrame(const uint16_t * indices,size_t nFaces,const XMFLOAT3 * positions,const XMFLOAT3 * normals,const XMFLOAT2 * texcoords,size_t nVerts,XMFLOAT3 * tangents,XMFLOAT3 * bitangents)
```

AST · строки 202–210

```
206 Если ( !tangents && !bitangents )
207   Возвращает E_INVALIDARG
209 Возвращает _ComputeTangentFrame<uint16_t>( indices, nFaces, positions, normals, texcoords, nVerts, tangents, nullptr, bitangents )
```

<a id="sym-178787"></a>

## DirectX::ComputeTangentFrame

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshTangentFrame.cpp, строка 215 · function

```
_Use_decl_annotations_ HRESULT DirectX::ComputeTangentFrame(const uint32_t * indices,size_t nFaces,const XMFLOAT3 * positions,const XMFLOAT3 * normals,const XMFLOAT2 * texcoords,size_t nVerts,XMFLOAT3 * tangents,XMFLOAT3 * bitangents)
```

AST · строки 215–223

```
219 Если ( !tangents && !bitangents )
220   Возвращает E_INVALIDARG
222 Возвращает _ComputeTangentFrame<uint32_t>( indices, nFaces, positions, normals, texcoords, nVerts, tangents, nullptr, bitangents )
```

<a id="sym-178788"></a>

## DirectX::ComputeTangentFrame

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshTangentFrame.cpp, строка 228 · function

```
_Use_decl_annotations_ HRESULT DirectX::ComputeTangentFrame(const uint16_t * indices,size_t nFaces,const XMFLOAT3 * positions,const XMFLOAT3 * normals,const XMFLOAT2 * texcoords,size_t nVerts,XMFLOAT4 * tangents,XMFLOAT3 * bitangents)
```

AST · строки 228–236

```
232 Если ( !tangents && !bitangents )
233   Возвращает E_INVALIDARG
235 Возвращает _ComputeTangentFrame<uint16_t>( indices, nFaces, positions, normals, texcoords, nVerts, nullptr, tangents, bitangents )
```

<a id="sym-178789"></a>

## DirectX::ComputeTangentFrame

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshTangentFrame.cpp, строка 241 · function

```
_Use_decl_annotations_ HRESULT DirectX::ComputeTangentFrame(const uint32_t * indices,size_t nFaces,const XMFLOAT3 * positions,const XMFLOAT3 * normals,const XMFLOAT2 * texcoords,size_t nVerts,XMFLOAT4 * tangents,XMFLOAT3 * bitangents)
```

AST · строки 241–249

```
245 Если ( !tangents && !bitangents )
246   Возвращает E_INVALIDARG
248 Возвращает _ComputeTangentFrame<uint32_t>( indices, nFaces, positions, normals, texcoords, nVerts, nullptr, tangents, bitangents )
```

<a id="sym-178790"></a>

## DirectX::ComputeTangentFrame

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshTangentFrame.cpp, строка 254 · function

```
_Use_decl_annotations_ HRESULT DirectX::ComputeTangentFrame(const uint16_t * indices,size_t nFaces,const XMFLOAT3 * positions,const XMFLOAT3 * normals,const XMFLOAT2 * texcoords,size_t nVerts,XMFLOAT4 * tangents)
```

AST · строки 254–262

```
258 Если ( !tangents )
259   Возвращает E_INVALIDARG
261 Возвращает _ComputeTangentFrame<uint16_t>( indices, nFaces, positions, normals, texcoords, nVerts, nullptr, tangents, nullptr )
```

<a id="sym-178791"></a>

## DirectX::ComputeTangentFrame

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshTangentFrame.cpp, строка 267 · function

```
_Use_decl_annotations_ HRESULT DirectX::ComputeTangentFrame(const uint32_t * indices,size_t nFaces,const XMFLOAT3 * positions,const XMFLOAT3 * normals,const XMFLOAT2 * texcoords,size_t nVerts,XMFLOAT4 * tangents)
```

AST · строки 267–275

```
271 Если ( !tangents )
272   Возвращает E_INVALIDARG
274 Возвращает _ComputeTangentFrame<uint32_t>( indices, nFaces, positions, normals, texcoords, nVerts, nullptr, tangents, nullptr )
```

<a id="sym-178792"></a>

## DirectX::BytesPerElement

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshUtil.cpp, строка 36 · function

```
_Use_decl_annotations_ size_t DirectX::BytesPerElement(DXGI_FORMAT fmt)
```

AST · строки 36–108

```
40 Выбор ветви — switch( static_cast<int>(fmt) )
42   Ветка DXGI_FORMAT_R32G32B32A32_FLOAT
43   Ветка DXGI_FORMAT_R32G32B32A32_UINT
44   Ветка DXGI_FORMAT_R32G32B32A32_SINT
45     Возвращает 16
47   Ветка DXGI_FORMAT_R32G32B32_FLOAT
48   Ветка DXGI_FORMAT_R32G32B32_UINT
49   Ветка DXGI_FORMAT_R32G32B32_SINT
50     Возвращает 12
52   Ветка DXGI_FORMAT_R16G16B16A16_FLOAT
53   Ветка DXGI_FORMAT_R16G16B16A16_UNORM
54   Ветка DXGI_FORMAT_R16G16B16A16_UINT
55   Ветка DXGI_FORMAT_R16G16B16A16_SNORM
56   Ветка DXGI_FORMAT_R16G16B16A16_SINT
57   Ветка DXGI_FORMAT_R32G32_FLOAT
58   Ветка DXGI_FORMAT_R32G32_UINT
59   Ветка DXGI_FORMAT_R32G32_SINT
60     Возвращает 8
62   Ветка DXGI_FORMAT_R10G10B10A2_UNORM
63   Ветка DXGI_FORMAT_R10G10B10A2_UINT
64   Ветка DXGI_FORMAT_R11G11B10_FLOAT
65   Ветка DXGI_FORMAT_R8G8B8A8_UNORM
66   Ветка DXGI_FORMAT_R8G8B8A8_UINT
67   Ветка DXGI_FORMAT_R8G8B8A8_SNORM
68   Ветка DXGI_FORMAT_R8G8B8A8_SINT
69   Ветка DXGI_FORMAT_R16G16_FLOAT
70   Ветка DXGI_FORMAT_R16G16_UNORM
71   Ветка DXGI_FORMAT_R16G16_UINT
72   Ветка DXGI_FORMAT_R16G16_SNORM
73   Ветка DXGI_FORMAT_R16G16_SINT
74   Ветка DXGI_FORMAT_R32_FLOAT
75   Ветка DXGI_FORMAT_R32_UINT
76   Ветка DXGI_FORMAT_R32_SINT
77   Ветка DXGI_FORMAT_B8G8R8A8_UNORM
78   Ветка DXGI_FORMAT_B8G8R8X8_UNORM
79   Ветка XBOX_DXGI_FORMAT_R10G10B10_SNORM_A2_UNORM
80     Возвращает 4
82   Ветка DXGI_FORMAT_R8G8_UNORM
83   Ветка DXGI_FORMAT_R8G8_UINT
84   Ветка DXGI_FORMAT_R8G8_SNORM
85   Ветка DXGI_FORMAT_R8G8_SINT
86   Ветка DXGI_FORMAT_R16_FLOAT
87   Ветка DXGI_FORMAT_R16_UNORM
88   Ветка DXGI_FORMAT_R16_UINT
89   Ветка DXGI_FORMAT_R16_SNORM
90   Ветка DXGI_FORMAT_R16_SINT
91   Ветка DXGI_FORMAT_B5G6R5_UNORM
92   Ветка DXGI_FORMAT_B5G5R5A1_UNORM
93     Возвращает 2
95   Ветка DXGI_FORMAT_R8_UNORM
96   Ветка DXGI_FORMAT_R8_UINT
97   Ветка DXGI_FORMAT_R8_SNORM
98   Ветка DXGI_FORMAT_R8_SINT
99     Возвращает 1
101   Ветка DXGI_FORMAT_B4G4R4A4_UNORM
102     Возвращает 2
104   Ветка default
106     Возвращает 0
```

<a id="sym-178793"></a>

## DirectX::IsValid

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshUtil.cpp, строка 121 · function

```
_Use_decl_annotations_ bool DirectX::IsValid(const D3D11_INPUT_ELEMENT_DESC * vbDecl,size_t nDecl)
```

AST · строки 121–192

```
123 Если ( !vbDecl || !nDecl )
126   Возвращает false
129 Если ( nDecl > D3D11_IA_VERTEX_INPUT_STRUCTURE_ELEMENT_COUNT )
132   Возвращает false
135 Цикл — for( size_t j = 0; j < nDecl; ++j )
137   Объявляет — size_t bpe = BytesPerElement( vbDecl[ j ].Format );
138   Если ( !bpe )
141     Возвращает false
144   Объявляет — uint32_t alignment;
146   Если ( bpe == 1 )
147     Записывает в alignment значение 1
148   Иначе
148     Если ( bpe == 2 )
149       Записывает в alignment значение 2
150     Иначе
151       Записывает в alignment значение 4
153   Если ( ( vbDecl[ j ].AlignedByteOffset != D3D11_APPEND_ALIGNED_ELEMENT ) && ( vbDecl[ j ].AlignedByteOffset % alignment ) != 0 )
157     Возвращает false
160   Если ( vbDecl[ j ].InputSlot >= D3D11_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT )
163     Возвращает false
166   Выбор ветви — switch( vbDecl[ j ].InputSlotClass )
168     Ветка D3D11_INPUT_PER_VERTEX_DATA
169       Если ( vbDecl[ j ].InstanceDataStepRate != 0 )
171         Возвращает false
173       Выходит из ближайшего цикла или switch — break;
175     Ветка D3D11_INPUT_PER_INSTANCE_DATA
176       Выходит из ближайшего цикла или switch — break;
178     Ветка default
179       Возвращает false
182   Если ( !vbDecl[ j ].SemanticName )
184     Возвращает false
191 Возвращает true
```

<a id="sym-178794"></a>

## DirectX::IsValid

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshUtil.cpp, строка 196 · function

```
bool DirectX::IsValid(const D3D12_INPUT_LAYOUT_DESC & vbDecl)
```

AST · строки 196–266

```
198 Если ( !vbDecl.pInputElementDescs || !vbDecl.NumElements )
201   Возвращает false
204 Если ( vbDecl.NumElements > D3D12_IA_VERTEX_INPUT_STRUCTURE_ELEMENT_COUNT )
206   Возвращает false
209 Цикл — for( size_t j = 0; j < vbDecl.NumElements; ++j )
211   Объявляет — size_t bpe = BytesPerElement( vbDecl.pInputElementDescs[ j ].Format );
212   Если ( !bpe )
215     Возвращает false
218   Объявляет — uint32_t alignment;
220   Если ( bpe == 1 )
221     Записывает в alignment значение 1
222   Иначе
222     Если ( bpe == 2 )
223       Записывает в alignment значение 2
224     Иначе
225       Записывает в alignment значение 4
227   Если ( ( vbDecl.pInputElementDescs[ j ].AlignedByteOffset != D3D12_APPEND_ALIGNED_ELEMENT ) && ( vbDecl.pInputElementDescs[ j ].AlignedByteOffset % alignment ) != 0 )
231     Возвращает false
234   Если ( vbDecl.pInputElementDescs[ j ].InputSlot >= D3D12_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT )
237     Возвращает false
240   Выбор ветви — switch( vbDecl.pInputElementDescs[ j ].InputSlotClass )
242     Ветка D3D12_INPUT_CLASSIFICATION_PER_VERTEX_DATA
243       Если ( vbDecl.pInputElementDescs[ j ].InstanceDataStepRate != 0 )
245         Возвращает false
247       Выходит из ближайшего цикла или switch — break;
249     Ветка D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA
250       Выходит из ближайшего цикла или switch — break;
252     Ветка default
253       Возвращает false
256   Если ( !vbDecl.pInputElementDescs[ j ].SemanticName )
258     Возвращает false
265 Возвращает true
```

<a id="sym-178795"></a>

## DirectX::ComputeInputLayout

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshUtil.cpp, строка 275 · function

```
_Use_decl_annotations_ void DirectX::ComputeInputLayout(const D3D11_INPUT_ELEMENT_DESC * vbDecl,size_t nDecl,uint32_t * offsets,uint32_t * strides)
```

AST · строки 275–333

```
277 Вызывает assert( IsValid( vbDecl, nDecl ) )
279 Если ( offsets )
280   Вызывает memset( offsets, 0, sizeof(uint32_t) * nDecl )
282 Если ( strides )
283   Вызывает memset( strides, 0, sizeof(uint32_t) * D3D11_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT )
285 Объявляет — uint32_t prevABO[ D3D11_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT ];
286 Вызывает memset( prevABO, 0, sizeof(uint32_t) * D3D11_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT )
288 Цикл — for( size_t j = 0; j < nDecl; ++j )
290   Объявляет — uint32_t slot = vbDecl[ j ].InputSlot;
291   Если ( slot >= D3D11_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT )
294     Переходит к следующей итерации — continue;
297   Объявляет — size_t bpe = BytesPerElement( vbDecl[ j ].Format );
298   Если ( !bpe )
301     Переходит к следующей итерации — continue;
304   Объявляет — uint32_t alignment;
306   Если ( bpe == 1 )
307     Записывает в alignment значение 1
308   Иначе
308     Если ( bpe == 2 )
309       Записывает в alignment значение 2
310     Иначе
311       Записывает в alignment значение 4
313   Объявляет — uint32_t alignedByteOffset = vbDecl[ j ].AlignedByteOffset;
315   Если ( alignedByteOffset == D3D11_APPEND_ALIGNED_ELEMENT )
317     Записывает в alignedByteOffset значение prevABO[ slot ]
320   Если ( offsets )
322     Записывает в offsets[ j ] значение alignedByteOffset
325   Если ( strides )
327     Объявляет — uint32_t istride = uint32_t( alignedByteOffset + bpe );
328     Записывает в strides[ slot ] значение std::max<uint32_t>( strides[ slot ], istride )
331   Записывает в prevABO[ slot ] значение uint32_t( alignedByteOffset + bpe + ( bpe % alignment ) )
```

<a id="sym-178796"></a>

## DirectX::ComputeInputLayout

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshUtil.cpp, строка 338 · function

```
_Use_decl_annotations_ void DirectX::ComputeInputLayout(const D3D12_INPUT_LAYOUT_DESC & vbDecl,uint32_t * offsets,uint32_t * strides)
```

AST · строки 338–396

```
340 Вызывает assert( IsValid( vbDecl ) )
342 Если ( offsets )
343   Вызывает memset( offsets, 0, sizeof(uint32_t) * vbDecl.NumElements)
345 Если ( strides )
346   Вызывает memset( strides, 0, sizeof(uint32_t) * D3D12_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT )
348 Объявляет — uint32_t prevABO[ D3D12_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT ];
349 Вызывает memset( prevABO, 0, sizeof(uint32_t) * D3D12_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT )
351 Цикл — for( size_t j = 0; j < vbDecl.NumElements; ++j )
353   Объявляет — uint32_t slot = vbDecl.pInputElementDescs[ j ].InputSlot;
354   Если ( slot >= D3D12_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT )
357     Переходит к следующей итерации — continue;
360   Объявляет — size_t bpe = BytesPerElement( vbDecl.pInputElementDescs[ j ].Format );
361   Если ( !bpe )
364     Переходит к следующей итерации — continue;
367   Объявляет — uint32_t alignment;
369   Если ( bpe == 1 )
370     Записывает в alignment значение 1
371   Иначе
371     Если ( bpe == 2 )
372       Записывает в alignment значение 2
373     Иначе
374       Записывает в alignment значение 4
376   Объявляет — uint32_t alignedByteOffset = vbDecl.pInputElementDescs[ j ].AlignedByteOffset;
378   Если ( alignedByteOffset == D3D12_APPEND_ALIGNED_ELEMENT )
380     Записывает в alignedByteOffset значение prevABO[ slot ]
383   Если ( offsets )
385     Записывает в offsets[ j ] значение alignedByteOffset
388   Если ( strides )
390     Объявляет — uint32_t istride = uint32_t( alignedByteOffset + bpe );
391     Записывает в strides[ slot ] значение std::max<uint32_t>( strides[ slot ], istride )
394   Записывает в prevABO[ slot ] значение uint32_t( alignedByteOffset + bpe + ( bpe % alignment ) )
```

<a id="sym-178797"></a>

## DirectX::ComputeSubsets

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshUtil.cpp, строка 403 · function

```
_Use_decl_annotations_ std::vector<std::pair<size_t,size_t>> DirectX::ComputeSubsets(const uint32_t * attributes,size_t nFaces)
```

AST · строки 403–441

```
405 Объявляет — std::vector<std::pair<size_t,size_t>> subsets;
407 Если ( !nFaces )
408   Возвращает subsets
410 Если ( !attributes )
412   Вызывает subsets.emplace_back( std::pair<size_t,size_t>( 0, nFaces ) )
413   Возвращает subsets
416 Объявляет — uint32_t lastAttr = attributes[ 0 ];
417 Объявляет — size_t offset = 0;
418 Объявляет — size_t count = 1;
420 Цикл — for( size_t j = 1; j < nFaces; ++j )
422   Если ( attributes[ j ] != lastAttr )
424     Вызывает subsets.emplace_back( std::pair<size_t,size_t>( offset, count ) )
425     Записывает в lastAttr значение attributes[ j ]
426     Записывает в offset значение j
427     Записывает в count значение 1
429   Иначе
431     Обновляет count операцией += с 1
435 Если ( count > 0 )
437   Вызывает subsets.emplace_back( std::pair<size_t,size_t>( offset, count ) )
440 Возвращает subsets
```

<a id="sym-178798"></a>

## __anon3ef51b2d0111::fifo

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshUtil.cpp, строка 471 · prototype

```
std::unique_ptr<uint32_t[]> __anon3ef51b2d0111::fifo(new uint32_t[cacheSize])
```

Реализация для этой записи пока не установлена.

<a id="sym-178799"></a>

## DirectX::ComputeVertexCacheMissRate

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshUtil.cpp, строка 515 · function

```
_Use_decl_annotations_ void DirectX::ComputeVertexCacheMissRate(const uint16_t * indices,size_t nFaces,size_t nVerts,size_t cacheSize,float & acmr,float & atvr)
```

AST · строки 515–519

```
518 Вызывает _ComputeVertexCacheMissRate<uint16_t>( indices, nFaces, nVerts, cacheSize, acmr, atvr )
```

<a id="sym-178800"></a>

## DirectX::ComputeVertexCacheMissRate

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshUtil.cpp, строка 522 · function

```
_Use_decl_annotations_ void DirectX::ComputeVertexCacheMissRate(const uint32_t * indices,size_t nFaces,size_t nVerts,size_t cacheSize,float & acmr,float & atvr)
```

AST · строки 522–526

```
525 Вызывает _ComputeVertexCacheMissRate<uint32_t>( indices, nFaces, nVerts, cacheSize, acmr, atvr )
```

<a id="sym-178801"></a>

## DirectX::VBReader::Impl::Impl

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 67 · function

```
DirectX::VBReader::Impl::Impl()
```

AST · строки 67–72

```
67 Инициализирует — : mStrides{}, mBuffers{}, mVerts{}, mDefaultStrides{}, mTempSize(0)
72 Пустое тело функции.
```

<a id="sym-178802"></a>

## DirectX::VBReader::Impl::Initialize

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 74 · prototype

```
HRESULT DirectX::VBReader::Impl::Initialize(_In_reads_ (nDecl)const InputElementDesc * vbDecl,size_t nDecl)
```

Реализация для этой записи пока не установлена.

<a id="sym-178803"></a>

## DirectX::VBReader::Impl::AddStream

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 75 · prototype

```
HRESULT DirectX::VBReader::Impl::AddStream(_In_reads_bytes_ (stride * nVerts)const void * vb,size_t nVerts,size_t inputSlot,size_t stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-178804"></a>

## DirectX::VBReader::Impl::Read

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 76 · prototype

```
HRESULT DirectX::VBReader::Impl::Read(_Out_writes_ (count)XMVECTOR * buffer,_In_z_ const char * semanticName,unsigned int semanticIndex,size_t count,bool x2bias) const
```

Реализация для этой записи пока не установлена.

<a id="sym-178805"></a>

## DirectX::VBReader::Impl::Release

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 78 · function

```
void DirectX::VBReader::Impl::Release()
```

AST · строки 78–87

```
80 Вызывает mInputDesc.clear()
81 Вызывает mSemantics.clear()
82 Вызывает memset( mStrides, 0, sizeof(mStrides) )
83 Вызывает memset( mBuffers, 0, sizeof(mBuffers) )
84 Вызывает memset( mVerts, 0, sizeof(mVerts) )
85 Вызывает memset( mDefaultStrides, 0, sizeof(mDefaultStrides) )
86 Вызывает mTempBuffer.reset()
```

<a id="sym-178806"></a>

## DirectX::VBReader::Impl::GetElement

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 89 · function

```
const InputElementDesc * DirectX::VBReader::Impl::GetElement(_In_z_ const char * semanticName,_In_ unsigned int semanticIndex) const
```

AST · строки 89–104

```
91 Объявляет — auto range = mSemantics.equal_range(semanticName);
93 Объявляет — auto it = range.first;
94 Цикл — for (; it != range.second; ++it)
96   Если (mInputDesc[it->second].SemanticIndex == semanticIndex)
97     Выходит из ближайшего цикла или switch — break;
100 Если (it == range.second)
101   Возвращает nullptr
103 Возвращает &mInputDesc[it->second]
```

<a id="sym-178807"></a>

## DirectX::VBReader::Impl::GetTemporaryBuffer

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 106 · function

```
XMVECTOR * DirectX::VBReader::Impl::GetTemporaryBuffer(size_t count) const
```

AST · строки 106–124

```
108 Если ( !mTempBuffer || ( mTempSize < count ) )
110   Записывает в mTempSize значение count
112   Цикл — for( size_t j = 0; j < c_MaxSlot; ++j )
114     Если ( mVerts[ j ] > mTempSize )
115       Записывает в mTempSize значение mVerts[ j ]
118   Вызывает mTempBuffer.reset( reinterpret_cast<XMVECTOR*>( _aligned_malloc( sizeof(XMVECTOR) * mTempSize, 16 ) ) )
119   Если ( !mTempBuffer )
120     Записывает в mTempSize значение 0
123 Возвращает mTempBuffer.get()
```

<a id="sym-178808"></a>

## DirectX::VBReader::Impl::Initialize

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 142 · function

```
_Use_decl_annotations_ HRESULT DirectX::VBReader::Impl::Initialize(const InputElementDesc * vbDecl,size_t nDecl)
```

Границы Ctags · строки 142–196

```
144 Вызывает Release()
146 Объявляет — uint32_t offsets[c_MaxSlot];
148 Ветка препроцессора — #if defined(__d3d12_h__) || defined(__d3d12_x_h__)
150   Если (nDecl > D3D12_IA_VERTEX_INPUT_STRUCTURE_ELEMENT_COUNT)
151     Возвращает E_INVALIDARG
153   Объявляет — D3D12_INPUT_LAYOUT_DESC desc = { reinterpret_cast<const D3D12_INPUT_ELEMENT_DESC*>(vbDecl), UINT(nDecl) };
154   Если (!IsValid(desc))
155     Возвращает E_INVALIDARG
157   Вызывает ComputeInputLayout(desc, offsets, mDefaultStrides)
159   Ветка препроцессора — #else
160     Если (!IsValid(reinterpret_cast<const D3D11_INPUT_ELEMENT_DESC*>(vbDecl), nDecl))
161       Возвращает E_INVALIDARG
163     Вызывает assert(nDecl <= D3D11_IA_VERTEX_INPUT_STRUCTURE_ELEMENT_COUNT)
164     Вызывает _Analysis_assume_(nDecl <= D3D11_IA_VERTEX_INPUT_STRUCTURE_ELEMENT_COUNT)
166     Вызывает ComputeInputLayout(reinterpret_cast<const D3D11_INPUT_ELEMENT_DESC*>(vbDecl), nDecl, offsets, mDefaultStrides)
169 Цикл — for( uint32_t j = 0; j < nDecl; ++j )
171   Если ( vbDecl[ j ].InputSlotClass == PER_INSTANCE_DATA )
174     Вызывает Release()
175     Возвращает HRESULT_FROM_WIN32( ERROR_NOT_SUPPORTED )
178   Вызывает mInputDesc.push_back( vbDecl[ j ] )
180   Записывает в mInputDesc[ j ].AlignedByteOffset значение offsets[ j ]
182   Вызывает mSemantics.insert( SemanticMap::value_type( vbDecl[ j ].SemanticName, j ) )
185   Если ( _stricmp( vbDecl[ j ].SemanticName, "POSITION" ) == 0 )
187     Вызывает mSemantics.insert( SemanticMap::value_type( "SV_Position", j ) )
189   Иначе
189     Если ( _stricmp( vbDecl[ j ].SemanticName, "SV_Position" ) == 0 )
191       Вызывает mSemantics.insert( SemanticMap::value_type( "POSITION", j ) )
195 Возвращает S_OK
```

<a id="sym-178809"></a>

## DirectX::VBReader::Impl::AddStream

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 201 · function

```
_Use_decl_annotations_ HRESULT DirectX::VBReader::Impl::AddStream(const void * vb,size_t nVerts,size_t inputSlot,size_t stride)
```

Границы Ctags · строки 201–220

```
203 Если ( !vb || !nVerts )
204   Возвращает E_INVALIDARG
206 Если ( nVerts >= UINT32_MAX )
207   Возвращает E_INVALIDARG
209 Если ( inputSlot >= c_MaxSlot )
210   Возвращает E_INVALIDARG
212 Если ( stride > c_MaxStride )
213   Возвращает E_INVALIDARG
215 Записывает в mStrides[ inputSlot ] значение ( stride > 0 ) ? uint32_t( stride ) : mDefaultStrides[ inputSlot ]
216 Записывает в mBuffers[ inputSlot ] значение vb
217 Записывает в mVerts[ inputSlot ] значение nVerts
219 Возвращает S_OK
```

<a id="sym-178810"></a>

## DirectX::VBReader::Impl::Read

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 282 · function

```
_Use_decl_annotations_ HRESULT DirectX::VBReader::Impl::Read(XMVECTOR * buffer,const char * semanticName,unsigned int semanticIndex,size_t count,bool x2bias) const
```

Границы Ctags с фрагментами · строки 282–643

```
284 Если ( !buffer || !semanticName || !count )
285   Возвращает E_INVALIDARG
287 Объявляет — auto range = mSemantics.equal_range( semanticName );
289 Объявляет — auto it = range.first;
290 Цикл — for( ; it != range.second; ++it )
292   Если ( mInputDesc[ it->second ].SemanticIndex == semanticIndex )
293     Выходит из ближайшего цикла или switch — break;
296 Если ( it == range.second )
297   Возвращает HRESULT_FROM_WIN32( ERROR_INVALID_NAME )
299 Объявляет — uint32_t inputSlot = mInputDesc[ it->second ].InputSlot;
301 Объявляет — auto vb = reinterpret_cast<const uint8_t*>( mBuffers[ inputSlot ] );
302 Если ( !vb )
303   Возвращает E_FAIL
305 Если ( count > mVerts[ inputSlot ] )
306   Возвращает E_BOUNDS
308 Объявляет — uint32_t stride = mStrides[ inputSlot ];
309 Если ( !stride )
310   Возвращает E_UNEXPECTED
312 Объявляет — const uint8_t* eptr = vb + stride * mVerts[ inputSlot ];
313 Объявляет — const uint8_t* ptr = vb + mInputDesc[ it->second ].AlignedByteOffset;
315 Выбор ветви — switch( static_cast<int>(mInputDesc[ it->second ].Format) )
317   Ветка DXGI_FORMAT_R32G32B32A32_FLOAT
318     Вызывает LOAD_VERTS( XMFLOAT4, XMLoadFloat4 )
320   Ветка DXGI_FORMAT_R32G32B32A32_UINT
321     Вызывает LOAD_VERTS( XMUINT4, XMLoadUInt4 )
323   Ветка DXGI_FORMAT_R32G32B32A32_SINT
324     Вызывает LOAD_VERTS( XMINT4, XMLoadSInt4 )
326   Ветка DXGI_FORMAT_R32G32B32_FLOAT
327     Вызывает LOAD_VERTS( XMFLOAT3, XMLoadFloat3 )
329   Ветка DXGI_FORMAT_R32G32B32_UINT
330     Вызывает LOAD_VERTS( XMUINT3, XMLoadUInt3 )
332   Ветка DXGI_FORMAT_R32G32B32_SINT
333     Вызывает LOAD_VERTS( XMINT3, XMLoadSInt3 )
335   Ветка DXGI_FORMAT_R16G16B16A16_FLOAT
336     Вызывает LOAD_VERTS( XMHALF4, XMLoadHalf4 )
338   Ветка DXGI_FORMAT_R16G16B16A16_UNORM
339     Вызывает LOAD_VERTS4_X2( XMUSHORTN4, XMLoadUShortN4, x2bias )
341   Ветка DXGI_FORMAT_R16G16B16A16_UINT
342     Вызывает LOAD_VERTS( XMUSHORT4, XMLoadUShort4 )
344   Ветка DXGI_FORMAT_R16G16B16A16_SNORM
345     Вызывает LOAD_VERTS( XMSHORTN4, XMLoadShortN4 )
347   Ветка DXGI_FORMAT_R16G16B16A16_SINT
348     Вызывает LOAD_VERTS( XMSHORT4, XMLoadShort4 )
350   Ветка DXGI_FORMAT_R32G32_FLOAT
351     Вызывает LOAD_VERTS( XMFLOAT2, XMLoadFloat2 )
353   Ветка DXGI_FORMAT_R32G32_UINT
354     Вызывает LOAD_VERTS( XMUINT2, XMLoadUInt2 )
356   Ветка DXGI_FORMAT_R32G32_SINT
357     Вызывает LOAD_VERTS( XMINT2, XMLoadSInt2 )
359   Ветка DXGI_FORMAT_R10G10B10A2_UNORM
360     Вызывает LOAD_VERTS3_X2(XMUDECN4, XMLoadUDecN4, x2bias)
362   Ветка DXGI_FORMAT_R10G10B10A2_UINT
363     Вызывает LOAD_VERTS( XMUDEC4, XMLoadUDec4 )
365   Ветка DXGI_FORMAT_R11G11B10_FLOAT
366     Вызывает LOAD_VERTS3_X2(XMFLOAT3PK, XMLoadFloat3PK, x2bias)
368   Ветка DXGI_FORMAT_R8G8B8A8_UNORM
369     Вызывает LOAD_VERTS4_X2( XMUBYTEN4, XMLoadUByteN4, x2bias )
371   Ветка DXGI_FORMAT_R8G8B8A8_UINT
372     Вызывает LOAD_VERTS( XMUBYTE4, XMLoadUByte4 )
374   Ветка DXGI_FORMAT_R8G8B8A8_SNORM
375     Вызывает LOAD_VERTS( XMBYTEN4, XMLoadByteN4 )
377   Ветка DXGI_FORMAT_R8G8B8A8_SINT
378     Вызывает LOAD_VERTS( XMBYTE4, XMLoadByte4 )
380   Ветка DXGI_FORMAT_R16G16_FLOAT
381     Вызывает LOAD_VERTS( XMHALF2, XMLoadHalf2 )
383   Ветка DXGI_FORMAT_R16G16_UNORM
384     Вызывает LOAD_VERTS2_X2(XMUSHORTN2, XMLoadUShortN2, x2bias)
386   Ветка DXGI_FORMAT_R16G16_UINT
387     Вызывает LOAD_VERTS( XMUSHORT2, XMLoadUShort2 )
389   Ветка DXGI_FORMAT_R16G16_SNORM
390     Вызывает LOAD_VERTS( XMSHORTN2, XMLoadShortN2 )
392   Ветка DXGI_FORMAT_R16G16_SINT
393     Вызывает LOAD_VERTS( XMSHORT2, XMLoadShort2 )
395   Ветка DXGI_FORMAT_R32_FLOAT
396     Вызывает LOAD_VERTS( float, XMLoadFloat )
398   Ветка DXGI_FORMAT_R32_UINT
399     Цикл — for( size_t icount = 0; icount < count; ++icount )
401       Если ( ( ptr + sizeof(uint32_t) ) > eptr )
402         Возвращает E_UNEXPECTED
403       Объявляет — XMVECTOR v = XMLoadInt( reinterpret_cast<const uint32_t*>(ptr) );
404       Записывает в *buffer++ значение XMConvertVectorUIntToFloat( v, 0 )
405       Обновляет ptr операцией += с stride
407     Выходит из ближайшего цикла или switch — break;
409   Ветка DXGI_FORMAT_R32_SINT
410     Цикл — for( size_t icount = 0; icount < count; ++icount )
412       Если ( ( ptr + sizeof(int32_t) ) > eptr )
413         Возвращает E_UNEXPECTED
414       Объявляет — XMVECTOR v = XMLoadInt( reinterpret_cast<const uint32_t*>(ptr) );
415       Записывает в *buffer++ значение XMConvertVectorIntToFloat( v, 0 )
416       Обновляет ptr операцией += с stride
418     Выходит из ближайшего цикла или switch — break;
420   Ветка DXGI_FORMAT_R8G8_UNORM
421     Вызывает LOAD_VERTS2_X2( XMUBYTEN2, XMLoadUByteN2, x2bias )
423   Ветка DXGI_FORMAT_R8G8_UINT
424     Вызывает LOAD_VERTS( XMUBYTE2, XMLoadUByte2 )
426   Ветка DXGI_FORMAT_R8G8_SNORM
427     Вызывает LOAD_VERTS( XMBYTEN2, XMLoadByteN2 )
429   Ветка DXGI_FORMAT_R8G8_SINT
430     Вызывает LOAD_VERTS( XMBYTE2, XMLoadByte2 )
432   Ветка DXGI_FORMAT_R16_FLOAT
433     Цикл — for( size_t icount = 0; icount < count; ++icount )
435       Если ( ( ptr + sizeof(HALF) ) > eptr )
436         Возвращает E_UNEXPECTED
437       Объявляет — float v = XMConvertHalfToFloat( *reinterpret_cast<const HALF*>(ptr) );
438       Записывает в *buffer++ значение XMVectorSet( v, 0.f, 0.f, 0.f )
439       Обновляет ptr операцией += с stride
441     Выходит из ближайшего цикла или switch — break;
443   Ветка DXGI_FORMAT_R16_UNORM
444     Цикл — for( size_t icount = 0; icount < count; ++icount )
446       Если ( ( ptr + sizeof(uint16_t) ) > eptr )
447         Возвращает E_UNEXPECTED
448       Объявляет — auto i = *reinterpret_cast<const uint16_t*>(ptr);
449       Объявляет — float f = static_cast<float>(i) / 65535.f;
450       Если (x2bias)
452         Записывает в f значение f*2.f - 1.f
454       Объявляет — XMVECTOR v = XMVectorSet(f, 0.f, 0.f, 0.f);
455       Записывает в *buffer++ значение v
456       Обновляет ptr операцией += с stride
458     Выходит из ближайшего цикла или switch — break;
460   Ветка DXGI_FORMAT_R16_UINT
461     Цикл — for( size_t icount = 0; icount < count; ++icount )
463       Если ( ( ptr + sizeof(uint16_t) ) > eptr )
464         Возвращает E_UNEXPECTED
465       Объявляет — auto i = *reinterpret_cast<const uint16_t*>(ptr);
466       Записывает в *buffer++ значение XMVectorSet( static_cast<float>(i), 0.f, 0.f, 0.f )
467       Обновляет ptr операцией += с stride
469     Выходит из ближайшего цикла или switch — break;
471   Ветка DXGI_FORMAT_R16_SNORM
472     Цикл — for( size_t icount = 0; icount < count; ++icount )
474       Если ( ( ptr + sizeof(int16_t) ) > eptr )
475         Возвращает E_UNEXPECTED
476       Объявляет — auto i = *reinterpret_cast<const int16_t*>(ptr);
477       Записывает в *buffer++ значение XMVectorSet( static_cast<float>(i) / 32767.f, 0.f, 0.f, 0.f )
478       Обновляет ptr операцией += с stride
480     Выходит из ближайшего цикла или switch — break;
482   Ветка DXGI_FORMAT_R16_SINT
483     Цикл — for( size_t icount = 0; icount < count; ++icount )
485       Если ( ( ptr + sizeof(int16_t) ) > eptr )
486         Возвращает E_UNEXPECTED
487       Объявляет — auto i = *reinterpret_cast<const int16_t*>(ptr);
488       Записывает в *buffer++ значение XMVectorSet( static_cast<float>(i), 0.f, 0.f, 0.f )
489       Обновляет ptr операцией += с stride
491     Выходит из ближайшего цикла или switch — break;
493   Ветка DXGI_FORMAT_R8_UNORM
494     Цикл — for( size_t icount = 0; icount < count; ++icount )
496       Если ( ( ptr + sizeof(uint8_t) ) > eptr )
497         Возвращает E_UNEXPECTED
498       Объявляет — auto i = *reinterpret_cast<const uint8_t*>(ptr);
499       Объявляет — float f = static_cast<float>(i) / 255.f;
500       Если (x2bias)
502         Записывает в f значение f*2.f - 1.f
504       Объявляет — XMVECTOR v = XMVectorSet(f, 0.f, 0.f, 0.f);
505       Записывает в *buffer++ значение v
506       Обновляет ptr операцией += с stride
508     Выходит из ближайшего цикла или switch — break;
510   Ветка DXGI_FORMAT_R8_UINT
511     Цикл — for( size_t icount = 0; icount < count; ++icount )
513       Если ( ( ptr + sizeof(uint8_t) ) > eptr )
514         Возвращает E_UNEXPECTED
515       Объявляет — auto i = *reinterpret_cast<const uint8_t*>(ptr);
516       Записывает в *buffer++ значение XMVectorSet( static_cast<float>(i), 0.f, 0.f, 0.f )
517       Обновляет ptr операцией += с stride
519     Выходит из ближайшего цикла или switch — break;
521   Ветка DXGI_FORMAT_R8_SNORM
522     Цикл — for( size_t icount = 0; icount < count; ++icount )
524       Если ( ( ptr + sizeof(int8_t) ) > eptr )
525         Возвращает E_UNEXPECTED
526       Объявляет — auto i = *reinterpret_cast<const int8_t*>(ptr);
527       Записывает в *buffer++ значение XMVectorSet( static_cast<float>(i) / 127.f, 0.f, 0.f, 0.f )
528       Обновляет ptr операцией += с stride
530     Выходит из ближайшего цикла или switch — break;
532   Ветка DXGI_FORMAT_R8_SINT
533     Цикл — for( size_t icount = 0; icount < count; ++icount )
535       Если ( ( ptr + sizeof(int8_t) ) > eptr )
536         Возвращает E_UNEXPECTED
537       Объявляет — auto i = *reinterpret_cast<const int8_t*>(ptr);
538       Записывает в *buffer++ значение XMVectorSet( static_cast<float>(i), 0.f, 0.f, 0.f )
539       Обновляет ptr операцией += с stride
541     Выходит из ближайшего цикла или switch — break;
543   Ветка DXGI_FORMAT_B5G6R5_UNORM
545     Объявляет — static const XMVECTORF32 s_Scale = { { { 1.f / 31.f, 1.f / 63.f, 1.f / 31.f, 1.f } } };
546     Цикл — for( size_t icount = 0; icount < count; ++icount )
548       Если ( ( ptr + sizeof(XMU565) ) > eptr )
549         Возвращает E_UNEXPECTED
550       Объявляет — XMVECTOR v = XMLoadU565( reinterpret_cast<const XMU565*>(ptr) );
551       Записывает в v значение XMVectorMultiply( v, s_Scale )
552       Если (x2bias)
554         Объявляет — XMVECTOR v2 = XMVectorMultiplyAdd(v, g_XMTwo, g_XMNegativeOne);
555         Записывает в v значение XMVectorSelect(v, v2, g_XMSelect1110)
557       Записывает в *buffer++ значение XMVectorSwizzle<2, 1, 0, 3>( v )
558       Обновляет ptr операцией += с stride
561     Выходит из ближайшего цикла или switch — break;
563   Ветка DXGI_FORMAT_B5G5R5A1_UNORM
565     Объявляет — static const XMVECTORF32 s_Scale = { { { 1.f / 31.f, 1.f / 31.f, 1.f / 31.f, 1.f } } };
566     Цикл — for( size_t icount = 0; icount < count; ++icount )
568       Если ( ( ptr + sizeof(XMU555) ) > eptr )
569         Возвращает E_UNEXPECTED
570       Объявляет — XMVECTOR v = XMLoadU555( reinterpret_cast<const XMU555*>(ptr) );
571       Записывает в v значение XMVectorMultiply( v, s_Scale )
572       Если (x2bias)
574         Объявляет — XMVECTOR v2 = XMVectorMultiplyAdd(v, g_XMTwo, g_XMNegativeOne);
575         Записывает в v значение XMVectorSelect(v, v2, g_XMSelect1110)
577       Записывает в *buffer++ значение XMVectorSwizzle<2, 1, 0, 3>( v )
578       Обновляет ptr операцией += с stride
581     Выходит из ближайшего цикла или switch — break;
583   Ветка DXGI_FORMAT_B8G8R8A8_UNORM
584     Цикл — for( size_t icount = 0; icount < count; ++icount )
586       Если ( ( ptr + sizeof(XMUBYTEN4) ) > eptr )
587         Возвращает E_UNEXPECTED
588       Объявляет — XMVECTOR v = XMLoadUByteN4( reinterpret_cast<const XMUBYTEN4*>(ptr) );
589       Если (x2bias)
591         Записывает в v значение XMVectorMultiplyAdd(v, g_XMTwo, g_XMNegativeOne)
593       Записывает в *buffer++ значение XMVectorSwizzle<2, 1, 0, 3>( v )
594       Обновляет ptr операцией += с stride
596     Выходит из ближайшего цикла или switch — break;
598   Ветка DXGI_FORMAT_B8G8R8X8_UNORM
599     Цикл — for( size_t icount = 0; icount < count; ++icount )
601       Если ( ( ptr + sizeof(XMUBYTEN4) ) > eptr )
602         Возвращает E_UNEXPECTED
603       Объявляет — XMVECTOR v = XMLoadUByteN4( reinterpret_cast<const XMUBYTEN4*>(ptr) );
604       Если (x2bias)
606         Объявляет — XMVECTOR v2 = XMVectorMultiplyAdd(v, g_XMTwo, g_XMNegativeOne);
607         Записывает в v значение XMVectorSelect(v, v2, g_XMSelect1110)
609       Записывает в v значение XMVectorSwizzle<2, 1, 0, 3>( v )
610       Записывает в *buffer++ значение XMVectorSelect( g_XMZero, v, g_XMSelect1110 )
611       Обновляет ptr операцией += с stride
613     Выходит из ближайшего цикла или switch — break;
615   Ветка DXGI_FORMAT_B4G4R4A4_UNORM
617     Объявляет — static const XMVECTORF32 s_Scale = { { { 1.f / 15.f, 1.f / 15.f, 1.f / 15.f, 1.f / 15.f } } };
618     Цикл — for( size_t icount = 0; icount < count; ++icount )
620       Если ( ( ptr + sizeof(XMUNIBBLE4) ) > eptr )
621         Возвращает E_UNEXPECTED
622       Объявляет — XMVECTOR v = XMLoadUNibble4( reinterpret_cast<const XMUNIBBLE4*>(ptr) );
623       Записывает в v значение XMVectorMultiply( v, s_Scale )
624       Если (x2bias)
626         Записывает в v значение XMVectorMultiplyAdd(v, g_XMTwo, g_XMNegativeOne)
628       Записывает в *buffer++ значение XMVectorSwizzle<2, 1, 0, 3>( v )
629       Обновляет ptr операцией += с stride
632     Выходит из ближайшего цикла или switch — break;
634   Ветка XBOX_DXGI_FORMAT_R10G10B10_SNORM_A2_UNORM
636     Вызывает LOAD_VERTS( XMXDECN4, XMLoadXDecN4 )
638   Ветка default
639     Возвращает E_FAIL
642 Возвращает S_OK
```

<a id="sym-178811"></a>

## DirectX::VBReader::VBReader

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 651 · function

```
DirectX::VBReader::VBReader()
```

AST · строки 651–654

```
652 Инициализирует — : pImpl( new Impl() )
653 Пустое тело функции.
```

<a id="sym-178812"></a>

## DirectX::VBReader::VBReader

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 658 · function

```
DirectX::VBReader::VBReader(VBReader && moveFrom)
```

AST · строки 658–661

```
659 Инициализирует — : pImpl(std::move(moveFrom.pImpl))
660 Пустое тело функции.
```

<a id="sym-178813"></a>

## DirectX::VBReader::operator =

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 665 · function

```
VBReader & DirectX::VBReader::operator =(VBReader && moveFrom)
```

Границы Ctags · строки 665–669

```
667 Записывает в pImpl значение std::move(moveFrom.pImpl)
668 Возвращает *this
```

<a id="sym-178814"></a>

## DirectX::VBReader::~VBReader

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 673 · function

```
DirectX::VBReader::~VBReader()
```

AST · строки 673–675

```
674 Пустое тело функции.
```

<a id="sym-178815"></a>

## DirectX::VBReader::Initialize

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 681 · function

```
_Use_decl_annotations_ HRESULT DirectX::VBReader::Initialize(const D3D11_INPUT_ELEMENT_DESC * vbDecl,size_t nDecl)
```

AST · строки 681–684

```
683 Возвращает pImpl->Initialize(reinterpret_cast<const InputElementDesc*>(vbDecl), nDecl)
```

<a id="sym-178816"></a>

## DirectX::VBReader::Initialize

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 688 · function

```
HRESULT DirectX::VBReader::Initialize(const D3D12_INPUT_LAYOUT_DESC & vbDecl)
```

AST · строки 688–691

```
690 Возвращает pImpl->Initialize(reinterpret_cast<const InputElementDesc*>(vbDecl.pInputElementDescs), vbDecl.NumElements)
```

<a id="sym-178817"></a>

## DirectX::VBReader::AddStream

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 697 · function

```
_Use_decl_annotations_ HRESULT DirectX::VBReader::AddStream(const void * vb,size_t nVerts,size_t inputSlot,size_t stride)
```

Возвращает результат pImpl->AddStream с аргументами  vb, nVerts, inputSlot, stride . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 697–700

```
699 Возвращает pImpl->AddStream( vb, nVerts, inputSlot, stride )
```

<a id="sym-178818"></a>

## DirectX::VBReader::Read

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 705 · function

```
_Use_decl_annotations_ HRESULT DirectX::VBReader::Read(XMVECTOR * buffer,const char * semanticName,unsigned int semanticIndex,size_t count,bool x2bias) const
```

Возвращает результат pImpl->Read с аргументами  buffer, semanticName, semanticIndex, count, x2bias . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 705–708

```
707 Возвращает pImpl->Read( buffer, semanticName, semanticIndex, count, x2bias )
```

<a id="sym-178819"></a>

## DirectX::VBReader::Read

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 713 · function

```
_Use_decl_annotations_ HRESULT DirectX::VBReader::Read(float * buffer,const char * semanticName,unsigned int semanticIndex,size_t count,bool x2bias) const
```

AST · строки 713–731

```
715 Объявляет — XMVECTOR* temp = pImpl->GetTemporaryBuffer( count );
716 Если ( !temp )
717   Возвращает E_OUTOFMEMORY
719 Объявляет — HRESULT hr = pImpl->Read( temp, semanticName, semanticIndex, count, x2bias );
720 Если ( FAILED(hr) )
721   Возвращает hr
723 Объявляет — float* dptr = buffer;
724 Цикл — for( size_t j = 0; j < count; ++j )
726   Объявляет — XMVECTOR v = *(temp)++;
727   Вызывает XMStoreFloat( dptr++, v )
730 Возвращает S_OK
```

<a id="sym-178820"></a>

## DirectX::VBReader::Read

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 734 · function

```
_Use_decl_annotations_ HRESULT DirectX::VBReader::Read(XMFLOAT2 * buffer,const char * semanticName,unsigned int semanticIndex,size_t count,bool x2bias) const
```

AST · строки 734–752

```
736 Объявляет — XMVECTOR* temp = pImpl->GetTemporaryBuffer( count );
737 Если ( !temp )
738   Возвращает E_OUTOFMEMORY
740 Объявляет — HRESULT hr = pImpl->Read( temp, semanticName, semanticIndex, count, x2bias );
741 Если ( FAILED(hr) )
742   Возвращает hr
744 Объявляет — XMFLOAT2* dptr = buffer;
745 Цикл — for( size_t j = 0; j < count; ++j )
747   Объявляет — XMVECTOR v = *(temp)++;
748   Вызывает XMStoreFloat2( dptr++, v )
751 Возвращает S_OK
```

<a id="sym-178821"></a>

## DirectX::VBReader::Read

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 755 · function

```
_Use_decl_annotations_ HRESULT DirectX::VBReader::Read(XMFLOAT3 * buffer,const char * semanticName,unsigned int semanticIndex,size_t count,bool x2bias) const
```

AST · строки 755–773

```
757 Объявляет — XMVECTOR* temp = pImpl->GetTemporaryBuffer( count );
758 Если ( !temp )
759   Возвращает E_OUTOFMEMORY
761 Объявляет — HRESULT hr = pImpl->Read( temp, semanticName, semanticIndex, count, x2bias );
762 Если ( FAILED(hr) )
763   Возвращает hr
765 Объявляет — XMFLOAT3* dptr = buffer;
766 Цикл — for( size_t j = 0; j < count; ++j )
768   Объявляет — XMVECTOR v = *(temp)++;
769   Вызывает XMStoreFloat3( dptr++, v )
772 Возвращает S_OK
```

<a id="sym-178822"></a>

## DirectX::VBReader::Read

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 776 · function

```
_Use_decl_annotations_ HRESULT DirectX::VBReader::Read(XMFLOAT4 * buffer,const char * semanticName,unsigned int semanticIndex,size_t count,bool x2bias) const
```

AST · строки 776–794

```
778 Объявляет — XMVECTOR* temp = pImpl->GetTemporaryBuffer( count );
779 Если ( !temp )
780   Возвращает E_OUTOFMEMORY
782 Объявляет — HRESULT hr = pImpl->Read( temp, semanticName, semanticIndex, count, x2bias );
783 Если ( FAILED(hr) )
784   Возвращает hr
786 Объявляет — XMFLOAT4* dptr = buffer;
787 Цикл — for( size_t j = 0; j < count; ++j )
789   Объявляет — XMVECTOR v = *(temp)++;
790   Вызывает XMStoreFloat4( dptr++, v )
793 Возвращает S_OK
```

<a id="sym-178823"></a>

## DirectX::VBReader::Release

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 798 · function

```
void DirectX::VBReader::Release()
```

Передаёт управление pImpl->Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 798–801

```
800 Вызывает pImpl->Release()
```

<a id="sym-178824"></a>

## DirectX::VBReader::GetElement11

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 807 · function

```
_Use_decl_annotations_ const D3D11_INPUT_ELEMENT_DESC * DirectX::VBReader::GetElement11(const char * semanticName,unsigned int semanticIndex) const
```

AST · строки 807–810

```
809 Возвращает reinterpret_cast<const D3D11_INPUT_ELEMENT_DESC*>(pImpl->GetElement(semanticName, semanticIndex))
```

<a id="sym-178825"></a>

## DirectX::VBReader::GetElement12

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBReader.cpp, строка 815 · function

```
_Use_decl_annotations_ const D3D12_INPUT_ELEMENT_DESC * DirectX::VBReader::GetElement12(const char * semanticName,unsigned int semanticIndex) const
```

AST · строки 815–818

```
817 Возвращает reinterpret_cast<const D3D12_INPUT_ELEMENT_DESC*>(pImpl->GetElement(semanticName, semanticIndex))
```

<a id="sym-178826"></a>

## DirectX::VBWriter::Impl::Impl

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 67 · function

```
DirectX::VBWriter::Impl::Impl()
```

AST · строки 67–72

```
67 Инициализирует — : mStrides{}, mBuffers{}, mVerts{}, mDefaultStrides{}, mTempSize(0)
72 Пустое тело функции.
```

<a id="sym-178827"></a>

## DirectX::VBWriter::Impl::Initialize

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 74 · prototype

```
HRESULT DirectX::VBWriter::Impl::Initialize(_In_reads_ (nDecl)const InputElementDesc * vbDecl,size_t nDecl)
```

Реализация для этой записи пока не установлена.

<a id="sym-178828"></a>

## DirectX::VBWriter::Impl::AddStream

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 75 · prototype

```
HRESULT DirectX::VBWriter::Impl::AddStream(_Out_writes_bytes_ (stride * nVerts)void * vb,size_t nVerts,size_t inputSlot,size_t stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-178829"></a>

## DirectX::VBWriter::Impl::Write

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 76 · prototype

```
HRESULT DirectX::VBWriter::Impl::Write(_In_reads_ (count)const XMVECTOR * buffer,_In_z_ const char * semanticName,unsigned int semanticIndex,size_t count,bool x2bias) const
```

Реализация для этой записи пока не установлена.

<a id="sym-178830"></a>

## DirectX::VBWriter::Impl::Release

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 78 · function

```
void DirectX::VBWriter::Impl::Release()
```

AST · строки 78–87

```
80 Вызывает mInputDesc.clear()
81 Вызывает mSemantics.clear()
82 Вызывает memset( mStrides, 0, sizeof(mStrides) )
83 Вызывает memset( mBuffers, 0, sizeof(mBuffers) )
84 Вызывает memset( mVerts, 0, sizeof(mVerts) )
85 Вызывает memset( mDefaultStrides, 0, sizeof(mDefaultStrides) )
86 Вызывает mTempBuffer.reset()
```

<a id="sym-178831"></a>

## DirectX::VBWriter::Impl::GetElement

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 89 · function

```
const InputElementDesc * DirectX::VBWriter::Impl::GetElement(_In_z_ const char * semanticName,_In_ unsigned int semanticIndex) const
```

AST · строки 89–104

```
91 Объявляет — auto range = mSemantics.equal_range(semanticName);
93 Объявляет — auto it = range.first;
94 Цикл — for (; it != range.second; ++it)
96   Если (mInputDesc[it->second].SemanticIndex == semanticIndex)
97     Выходит из ближайшего цикла или switch — break;
100 Если (it == range.second)
101   Возвращает nullptr
103 Возвращает &mInputDesc[ it->second ]
```

<a id="sym-178832"></a>

## DirectX::VBWriter::Impl::GetTemporaryBuffer

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 106 · function

```
XMVECTOR * DirectX::VBWriter::Impl::GetTemporaryBuffer(size_t count) const
```

AST · строки 106–124

```
108 Если ( !mTempBuffer || ( mTempSize < count ) )
110   Записывает в mTempSize значение count
112   Цикл — for( size_t j = 0; j < c_MaxSlot; ++j )
114     Если ( mVerts[ j ] > mTempSize )
115       Записывает в mTempSize значение mVerts[ j ]
118   Вызывает mTempBuffer.reset( reinterpret_cast<XMVECTOR*>( _aligned_malloc( sizeof(XMVECTOR) * mTempSize, 16 ) ) )
119   Если ( !mTempBuffer )
120     Записывает в mTempSize значение 0
123 Возвращает mTempBuffer.get()
```

<a id="sym-178833"></a>

## DirectX::VBWriter::Impl::Initialize

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 142 · function

```
_Use_decl_annotations_ HRESULT DirectX::VBWriter::Impl::Initialize(const InputElementDesc * vbDecl,size_t nDecl)
```

Границы Ctags · строки 142–196

```
144 Вызывает Release()
146 Объявляет — uint32_t offsets[c_MaxSlot];
148 Ветка препроцессора — #if defined(__d3d12_h__) || defined(__d3d12_x_h__)
150   Если (nDecl > D3D12_IA_VERTEX_INPUT_STRUCTURE_ELEMENT_COUNT)
151     Возвращает E_INVALIDARG
153   Объявляет — D3D12_INPUT_LAYOUT_DESC desc = { reinterpret_cast<const D3D12_INPUT_ELEMENT_DESC*>(vbDecl), UINT(nDecl) };
154   Если (!IsValid(desc))
155     Возвращает E_INVALIDARG
157   Вызывает ComputeInputLayout(desc, offsets, mDefaultStrides)
159   Ветка препроцессора — #else
160     Если (!IsValid(reinterpret_cast<const D3D11_INPUT_ELEMENT_DESC*>(vbDecl), nDecl))
161       Возвращает E_INVALIDARG
163     Вызывает assert(nDecl <= D3D11_IA_VERTEX_INPUT_STRUCTURE_ELEMENT_COUNT)
164     Вызывает _Analysis_assume_(nDecl <= D3D11_IA_VERTEX_INPUT_STRUCTURE_ELEMENT_COUNT)
166     Вызывает ComputeInputLayout(reinterpret_cast<const D3D11_INPUT_ELEMENT_DESC*>(vbDecl), nDecl, offsets, mDefaultStrides)
169 Цикл — for( uint32_t j = 0; j < nDecl; ++j )
171   Если ( vbDecl[ j ].InputSlotClass == PER_INSTANCE_DATA )
174     Вызывает Release()
175     Возвращает HRESULT_FROM_WIN32( ERROR_NOT_SUPPORTED )
178   Вызывает mInputDesc.push_back( vbDecl[ j ] )
180   Записывает в mInputDesc[ j ].AlignedByteOffset значение offsets[ j ]
182   Вызывает mSemantics.insert( SemanticMap::value_type( vbDecl[ j ].SemanticName, j ) )
185   Если ( _stricmp( vbDecl[ j ].SemanticName, "POSITION" ) == 0 )
187     Вызывает mSemantics.insert( SemanticMap::value_type( "SV_Position", j ) )
189   Иначе
189     Если ( _stricmp( vbDecl[ j ].SemanticName, "SV_Position" ) == 0 )
191       Вызывает mSemantics.insert( SemanticMap::value_type( "POSITION", j ) )
195 Возвращает S_OK
```

<a id="sym-178834"></a>

## DirectX::VBWriter::Impl::AddStream

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 201 · function

```
_Use_decl_annotations_ HRESULT DirectX::VBWriter::Impl::AddStream(void * vb,size_t nVerts,size_t inputSlot,size_t stride)
```

Границы Ctags · строки 201–220

```
203 Если ( !vb || !nVerts )
204   Возвращает E_INVALIDARG
206 Если ( nVerts >= UINT32_MAX )
207   Возвращает E_INVALIDARG
209 Если ( inputSlot >= c_MaxSlot )
210   Возвращает E_INVALIDARG
212 Если ( stride > c_MaxStride )
213   Возвращает E_INVALIDARG
215 Записывает в mStrides[ inputSlot ] значение ( stride > 0 ) ? uint32_t( stride ) : mDefaultStrides[ inputSlot ]
216 Записывает в mBuffers[ inputSlot ] значение vb
217 Записывает в mVerts[ inputSlot ] значение nVerts
219 Возвращает S_OK
```

<a id="sym-178835"></a>

## DirectX::VBWriter::Impl::Write

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 251 · function

```
_Use_decl_annotations_ HRESULT DirectX::VBWriter::Impl::Write(const XMVECTOR * buffer,const char * semanticName,unsigned int semanticIndex,size_t count,bool x2bias) const
```

Границы Ctags с фрагментами · строки 251–642

```
253 Если ( !buffer || !semanticName || !count )
254   Возвращает E_INVALIDARG
256 Объявляет — auto range = mSemantics.equal_range( semanticName );
258 Объявляет — auto it = range.first;
259 Цикл — for( ; it != range.second; ++it )
261   Если ( mInputDesc[ it->second ].SemanticIndex == semanticIndex )
262     Выходит из ближайшего цикла или switch — break;
265 Если ( it == range.second )
266   Возвращает HRESULT_FROM_WIN32( ERROR_INVALID_NAME )
268 Объявляет — uint32_t inputSlot = mInputDesc[ it->second ].InputSlot;
270 Объявляет — auto vb = reinterpret_cast<uint8_t*>( mBuffers[ inputSlot ] );
271 Если ( !vb )
272   Возвращает E_FAIL
274 Если ( count > mVerts[ inputSlot ] )
275   Возвращает E_BOUNDS
277 Объявляет — uint32_t stride = mStrides[ inputSlot ];
278 Если ( !stride )
279   Возвращает E_UNEXPECTED
281 Объявляет — const uint8_t* eptr = vb + stride * mVerts[ inputSlot ];
282 Объявляет — uint8_t* ptr = vb + mInputDesc[ it->second ].AlignedByteOffset;
284 Выбор ветви — switch( static_cast<int>( mInputDesc[ it->second ].Format ) )
286   Ветка DXGI_FORMAT_R32G32B32A32_FLOAT
287     Вызывает STORE_VERTS( XMFLOAT4, XMStoreFloat4 )
289   Ветка DXGI_FORMAT_R32G32B32A32_UINT
290     Вызывает STORE_VERTS( XMUINT4, XMStoreUInt4 )
292   Ветка DXGI_FORMAT_R32G32B32A32_SINT
293     Вызывает STORE_VERTS( XMINT4, XMStoreSInt4 )
295   Ветка DXGI_FORMAT_R32G32B32_FLOAT
296     Вызывает STORE_VERTS( XMFLOAT3, XMStoreFloat3 )
298   Ветка DXGI_FORMAT_R32G32B32_UINT
299     Вызывает STORE_VERTS( XMUINT3, XMStoreUInt3 )
301   Ветка DXGI_FORMAT_R32G32B32_SINT
302     Вызывает STORE_VERTS( XMINT3, XMStoreSInt3 )
304   Ветка DXGI_FORMAT_R16G16B16A16_FLOAT
305     Вызывает STORE_VERTS( XMHALF4, XMStoreHalf4 )
307   Ветка DXGI_FORMAT_R16G16B16A16_UNORM
308     Вызывает STORE_VERTS_X2( XMUSHORTN4, XMStoreUShortN4, x2bias )
310   Ветка DXGI_FORMAT_R16G16B16A16_UINT
311     Вызывает STORE_VERTS( XMUSHORT4, XMStoreUShort4 )
313   Ветка DXGI_FORMAT_R16G16B16A16_SNORM
314     Вызывает STORE_VERTS( XMSHORTN4, XMStoreShortN4 )
316   Ветка DXGI_FORMAT_R16G16B16A16_SINT
317     Вызывает STORE_VERTS( XMSHORT4, XMStoreShort4 )
319   Ветка DXGI_FORMAT_R32G32_FLOAT
320     Вызывает STORE_VERTS( XMFLOAT2, XMStoreFloat2 )
322   Ветка DXGI_FORMAT_R32G32_UINT
323     Вызывает STORE_VERTS( XMUINT2, XMStoreUInt2 )
325   Ветка DXGI_FORMAT_R32G32_SINT
326     Вызывает STORE_VERTS( XMINT2, XMStoreSInt2 )
328   Ветка DXGI_FORMAT_R10G10B10A2_UNORM
329     Цикл — for (size_t icount = 0; icount < count; ++icount)
331       Если ((ptr + sizeof(XMUDECN4)) > eptr)
332         Возвращает E_UNEXPECTED
333       Объявляет — XMVECTOR v = *buffer++;
334       Если (x2bias)
336         Объявляет — XMVECTOR v2 = XMVectorClamp(v, g_XMNegativeOne, g_XMOne);
337         Записывает в v2 значение XMVectorMultiplyAdd(v2, g_XMOneHalf, g_XMOneHalf)
338         Записывает в v значение XMVectorSelect(v, v2, g_XMSelect1110)
340       Вызывает XMStoreUDecN4(reinterpret_cast<XMUDECN4*>(ptr), v)
341       Обновляет ptr операцией += с stride
343     Выходит из ближайшего цикла или switch — break;
345   Ветка DXGI_FORMAT_R10G10B10A2_UINT
346     Вызывает STORE_VERTS( XMUDEC4, XMStoreUDec4 )
348   Ветка DXGI_FORMAT_R11G11B10_FLOAT
349     Вызывает STORE_VERTS_X2( XMFLOAT3PK, XMStoreFloat3PK, x2bias )
351   Ветка DXGI_FORMAT_R8G8B8A8_UNORM
352     Вызывает STORE_VERTS_X2( XMUBYTEN4, XMStoreUByteN4, x2bias )
354   Ветка DXGI_FORMAT_R8G8B8A8_UINT
355     Вызывает STORE_VERTS( XMUBYTE4, XMStoreUByte4 )
357   Ветка DXGI_FORMAT_R8G8B8A8_SNORM
358     Вызывает STORE_VERTS( XMBYTEN4, XMStoreByteN4 )
360   Ветка DXGI_FORMAT_R8G8B8A8_SINT
361     Вызывает STORE_VERTS( XMBYTE4, XMStoreByte4 )
363   Ветка DXGI_FORMAT_R16G16_FLOAT
364     Вызывает STORE_VERTS( XMHALF2, XMStoreHalf2 )
366   Ветка DXGI_FORMAT_R16G16_UNORM
367     Вызывает STORE_VERTS_X2( XMUSHORTN2, XMStoreUShortN2, x2bias )
369   Ветка DXGI_FORMAT_R16G16_UINT
370     Вызывает STORE_VERTS( XMUSHORT2, XMStoreUShort2 )
372   Ветка DXGI_FORMAT_R16G16_SNORM
373     Вызывает STORE_VERTS( XMSHORTN2, XMStoreShortN2 )
375   Ветка DXGI_FORMAT_R16G16_SINT
376     Вызывает STORE_VERTS( XMSHORT2, XMStoreShort2 )
378   Ветка DXGI_FORMAT_R32_FLOAT
379     Вызывает STORE_VERTS( float, XMStoreFloat )
381   Ветка DXGI_FORMAT_R32_UINT
382     Цикл — for( size_t icount = 0; icount < count; ++icount )
384       Если ( ( ptr + sizeof(uint32_t) ) > eptr )
385         Возвращает E_UNEXPECTED
386       Объявляет — XMVECTOR v = XMConvertVectorFloatToUInt( *buffer++, 0 );
387       Вызывает XMStoreInt( reinterpret_cast<uint32_t*>(ptr), v )
388       Обновляет ptr операцией += с stride
390     Выходит из ближайшего цикла или switch — break;
392   Ветка DXGI_FORMAT_R32_SINT
393     Цикл — for( size_t icount = 0; icount < count; ++icount )
395       Если ( ( ptr + sizeof(int32_t) ) > eptr )
396         Возвращает E_UNEXPECTED
397       Объявляет — XMVECTOR v = XMConvertVectorFloatToInt( *buffer++, 0 );
398       Вызывает XMStoreInt( reinterpret_cast<uint32_t*>(ptr), v )
399       Обновляет ptr операцией += с stride
401     Выходит из ближайшего цикла или switch — break;
403   Ветка DXGI_FORMAT_R8G8_UNORM
404     Вызывает STORE_VERTS_X2( XMUBYTEN2, XMStoreUByteN2, x2bias )
406   Ветка DXGI_FORMAT_R8G8_UINT
407     Вызывает STORE_VERTS( XMUBYTE2, XMStoreUByte2 )
409   Ветка DXGI_FORMAT_R8G8_SNORM
410     Вызывает STORE_VERTS( XMBYTEN2, XMStoreByteN2 )
412   Ветка DXGI_FORMAT_R8G8_SINT
413     Вызывает STORE_VERTS( XMBYTE2, XMStoreByte2 )
415   Ветка DXGI_FORMAT_R16_FLOAT
416     Цикл — for( size_t icount = 0; icount < count; ++icount )
418       Если ( ( ptr + sizeof(HALF) ) > eptr )
419         Возвращает E_UNEXPECTED
420       Объявляет — float f = XMVectorGetX( *buffer++ );
421       Записывает в *reinterpret_cast<HALF*>(ptr) значение XMConvertFloatToHalf(f)
422       Обновляет ptr операцией += с stride
424     Выходит из ближайшего цикла или switch — break;
426   Ветка DXGI_FORMAT_R16_UNORM
427     Цикл — for( size_t icount = 0; icount < count; ++icount )
429       Если ( ( ptr + sizeof(uint16_t) ) > eptr )
430         Возвращает E_UNEXPECTED
431       Объявляет — float f = XMVectorGetX( *buffer++ );
432       Если (x2bias)
434         Записывает в f значение std::max<float>(std::min<float>(f, 1.f), -1.f)
435         Записывает в f значение f * 0.5f + 0.5f
437       Иначе
439         Записывает в f значение std::max<float>(std::min<float>(f, 1.f), 0.f)
441       Записывает в *reinterpret_cast<uint16_t*>(ptr) значение static_cast<uint16_t>( f*65535.f + 0.5f )
442       Обновляет ptr операцией += с stride
444     Выходит из ближайшего цикла или switch — break;
446   Ветка DXGI_FORMAT_R16_UINT
447     Цикл — for( size_t icount = 0; icount < count; ++icount )
449       Если ( ( ptr + sizeof(uint16_t) ) > eptr )
450         Возвращает E_UNEXPECTED
451       Объявляет — float f = XMVectorGetX( *buffer++ );
452       Записывает в f значение std::max<float>( std::min<float>( f, 65535.f ), 0.f )
453       Записывает в *reinterpret_cast<uint16_t*>(ptr) значение static_cast<uint16_t>( f )
454       Обновляет ptr операцией += с stride
456     Выходит из ближайшего цикла или switch — break;
458   Ветка DXGI_FORMAT_R16_SNORM
459     Цикл — for( size_t icount = 0; icount < count; ++icount )
461       Если ( ( ptr + sizeof(int16_t) ) > eptr )
462         Возвращает E_UNEXPECTED
463       Объявляет — float f = XMVectorGetX( *buffer++ );
464       Записывает в f значение std::max<float>( std::min<float>( f, 1.f ), -1.f )
465       Записывает в *reinterpret_cast<int16_t*>(ptr) значение static_cast<int16_t>( f * 32767.f )
466       Обновляет ptr операцией += с stride
468     Выходит из ближайшего цикла или switch — break;
470   Ветка DXGI_FORMAT_R16_SINT
471     Цикл — for( size_t icount = 0; icount < count; ++icount )
473       Если ( ( ptr + sizeof(int16_t) ) > eptr )
474         Возвращает E_UNEXPECTED
475       Объявляет — float f = XMVectorGetX( *buffer++ );
476       Записывает в f значение std::max<float>( std::min<float>( f, 32767.f ), -32767.f )
477       Записывает в *reinterpret_cast<int16_t*>(ptr) значение static_cast<int16_t>(f)
478       Обновляет ptr операцией += с stride
480     Выходит из ближайшего цикла или switch — break;
482   Ветка DXGI_FORMAT_R8_UNORM
483     Цикл — for( size_t icount = 0; icount < count; ++icount )
485       Если ( ( ptr + sizeof(uint8_t) ) > eptr )
486         Возвращает E_UNEXPECTED
487       Объявляет — float f = XMVectorGetX( *buffer++ );
488       Если (x2bias)
490         Записывает в f значение std::max<float>(std::min<float>(f, 1.f), -1.f)
491         Записывает в f значение f * 0.5f + 0.5f
493       Иначе
495         Записывает в f значение std::max<float>(std::min<float>(f, 1.f), 0.f)
497       Записывает в *reinterpret_cast<uint8_t*>(ptr) значение static_cast<uint8_t>( f * 255.f )
498       Обновляет ptr операцией += с stride
500     Выходит из ближайшего цикла или switch — break;
502   Ветка DXGI_FORMAT_R8_UINT
503     Цикл — for( size_t icount = 0; icount < count; ++icount )
505       Если ( ( ptr + sizeof(uint8_t) ) > eptr )
506         Возвращает E_UNEXPECTED
507       Объявляет — float f = XMVectorGetX( *buffer++ );
508       Записывает в f значение std::max<float>( std::min<float>( f, 255.f ), 0.f )
509       Записывает в *reinterpret_cast<uint8_t*>(ptr) значение static_cast<uint8_t>( f )
510       Обновляет ptr операцией += с stride
512     Выходит из ближайшего цикла или switch — break;
514   Ветка DXGI_FORMAT_R8_SNORM
515     Цикл — for( size_t icount = 0; icount < count; ++icount )
517       Если ( ( ptr + sizeof(int8_t) ) > eptr )
518         Возвращает E_UNEXPECTED
519       Объявляет — float f = XMVectorGetX( *buffer++ );
520       Записывает в f значение std::max<float>( std::min<float>( f, 1.f ), -1.f )
521       Записывает в *reinterpret_cast<int8_t*>(ptr) значение static_cast<int8_t>( f * 127.f )
522       Обновляет ptr операцией += с stride
524     Выходит из ближайшего цикла или switch — break;
526   Ветка DXGI_FORMAT_R8_SINT
527     Цикл — for( size_t icount = 0; icount < count; ++icount )
529       Если ( ( ptr + sizeof(int8_t) ) > eptr )
530         Возвращает E_UNEXPECTED
531       Объявляет — float f = XMVectorGetX( *buffer++ );
532       Записывает в f значение std::max<float>( std::min<float>( f, 127.f ), -127.f )
533       Записывает в *reinterpret_cast<int8_t*>(ptr) значение static_cast<int8_t>(f)
534       Обновляет ptr операцией += с stride
536     Выходит из ближайшего цикла или switch — break;
538   Ветка DXGI_FORMAT_B5G6R5_UNORM
540     Объявляет — static const XMVECTORF32 s_Scale = { { { 31.f, 63.f, 31.f, 1.f } } };
541     Цикл — for( size_t icount = 0; icount < count; ++icount )
543       Если ( ( ptr + sizeof(XMU565) ) > eptr )
544         Возвращает E_UNEXPECTED
545       Объявляет — XMVECTOR v = XMVectorSwizzle<2, 1, 0, 3>( *buffer++ );
546       Если (x2bias)
548         Записывает в v значение XMVectorClamp(v, g_XMNegativeOne, g_XMOne)
549         Записывает в v значение XMVectorMultiplyAdd(v, g_XMOneHalf, g_XMOneHalf)
551       Записывает в v значение XMVectorMultiply( v, s_Scale )
552       Вызывает XMStoreU565( reinterpret_cast<XMU565*>(ptr), v )
553       Обновляет ptr операцией += с stride
556     Выходит из ближайшего цикла или switch — break;
558   Ветка DXGI_FORMAT_B5G5R5A1_UNORM
560     Объявляет — static const XMVECTORF32 s_Scale = { { { 31.f, 31.f, 31.f, 1.f } } };
561     Цикл — for( size_t icount = 0; icount < count; ++icount )
563       Если ( ( ptr + sizeof(XMU555) ) > eptr )
564         Возвращает E_UNEXPECTED
565       Объявляет — XMVECTOR v = XMVectorSwizzle<2, 1, 0, 3>( *buffer++ );
566       Если (x2bias)
568         Объявляет — XMVECTOR v2 = XMVectorClamp(v, g_XMNegativeOne, g_XMOne);
569         Записывает в v2 значение XMVectorMultiplyAdd(v2, g_XMOneHalf, g_XMOneHalf)
570         Записывает в v значение XMVectorSelect(v, v2, g_XMSelect1110)
572       Записывает в v значение XMVectorMultiply(v, s_Scale)
573       Вызывает XMStoreU555( reinterpret_cast<XMU555*>(ptr), v )
574       Записывает в reinterpret_cast<XMU555*>(ptr)->w значение ( XMVectorGetW( v ) > 0.5f ) ? 1 : 0
575       Обновляет ptr операцией += с stride
578     Выходит из ближайшего цикла или switch — break;
580   Ветка DXGI_FORMAT_B8G8R8A8_UNORM
581     Цикл — for( size_t icount = 0; icount < count; ++icount )
583       Если ( ( ptr + sizeof(XMUBYTEN4) ) > eptr )
584         Возвращает E_UNEXPECTED
585       Объявляет — XMVECTOR v = XMVectorSwizzle<2, 1, 0, 3>( *buffer++ );
586       Если (x2bias)
588         Записывает в v значение XMVectorClamp(v, g_XMNegativeOne, g_XMOne)
589         Записывает в v значение XMVectorMultiplyAdd(v, g_XMOneHalf, g_XMOneHalf)
591       Вызывает XMStoreUByteN4( reinterpret_cast<XMUBYTEN4*>(ptr), v )
592       Обновляет ptr операцией += с stride
594     Выходит из ближайшего цикла или switch — break;
596   Ветка DXGI_FORMAT_B8G8R8X8_UNORM
597     Цикл — for( size_t icount = 0; icount < count; ++icount )
599       Если ( ( ptr + sizeof(XMUBYTEN4) ) > eptr )
600         Возвращает E_UNEXPECTED
601       Объявляет — XMVECTOR v = XMVectorSwizzle<2, 1, 0, 3>( *buffer++ );
602       Если (x2bias)
604         Записывает в v значение XMVectorClamp(v, g_XMNegativeOne, g_XMOne)
605         Записывает в v значение XMVectorMultiplyAdd(v, g_XMOneHalf, g_XMOneHalf)
607       Записывает в v значение XMVectorSelect(g_XMZero, v, g_XMSelect1110)
608       Вызывает XMStoreUByteN4( reinterpret_cast<XMUBYTEN4*>(ptr), v )
609       Обновляет ptr операцией += с stride
611     Выходит из ближайшего цикла или switch — break;
613   Ветка DXGI_FORMAT_B4G4R4A4_UNORM
615     Объявляет — static const XMVECTORF32 s_Scale = { { { 15.f, 15.f, 15.f, 15.f } } };
616     Цикл — for( size_t icount = 0; icount < count; ++icount )
618       Если ( ( ptr + sizeof(XMUNIBBLE4) ) > eptr )
619         Возвращает E_UNEXPECTED
620       Объявляет — XMVECTOR v = XMVectorSwizzle<2, 1, 0, 3>( *buffer++ );
621       Если (x2bias)
623         Записывает в v значение XMVectorClamp(v, g_XMNegativeOne, g_XMOne)
624         Записывает в v значение XMVectorMultiplyAdd(v, g_XMOneHalf, g_XMOneHalf)
626       Записывает в v значение XMVectorMultiply(v, s_Scale)
627       Вызывает XMStoreUNibble4( reinterpret_cast<XMUNIBBLE4*>(ptr), v )
628       Обновляет ptr операцией += с stride
631     Выходит из ближайшего цикла или switch — break;
633   Ветка XBOX_DXGI_FORMAT_R10G10B10_SNORM_A2_UNORM
635     Вызывает STORE_VERTS( XMXDECN4, XMStoreXDecN4 )
637   Ветка default
638     Возвращает E_FAIL
641 Возвращает S_OK
```

<a id="sym-178836"></a>

## DirectX::VBWriter::VBWriter

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 650 · function

```
DirectX::VBWriter::VBWriter()
```

AST · строки 650–653

```
651 Инициализирует — : pImpl( new Impl() )
652 Пустое тело функции.
```

<a id="sym-178837"></a>

## DirectX::VBWriter::VBWriter

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 657 · function

```
DirectX::VBWriter::VBWriter(VBWriter && moveFrom)
```

AST · строки 657–660

```
658 Инициализирует — : pImpl(std::move(moveFrom.pImpl))
659 Пустое тело функции.
```

<a id="sym-178838"></a>

## DirectX::VBWriter::operator =

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 664 · function

```
VBWriter & DirectX::VBWriter::operator =(VBWriter && moveFrom)
```

Границы Ctags · строки 664–668

```
666 Записывает в pImpl значение std::move(moveFrom.pImpl)
667 Возвращает *this
```

<a id="sym-178839"></a>

## DirectX::VBWriter::~VBWriter

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 672 · function

```
DirectX::VBWriter::~VBWriter()
```

AST · строки 672–674

```
673 Пустое тело функции.
```

<a id="sym-178840"></a>

## DirectX::VBWriter::Initialize

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 680 · function

```
_Use_decl_annotations_ HRESULT DirectX::VBWriter::Initialize(const D3D11_INPUT_ELEMENT_DESC * vbDecl,size_t nDecl)
```

AST · строки 680–683

```
682 Возвращает pImpl->Initialize(reinterpret_cast<const InputElementDesc*>(vbDecl), nDecl)
```

<a id="sym-178841"></a>

## DirectX::VBWriter::Initialize

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 687 · function

```
HRESULT DirectX::VBWriter::Initialize(const D3D12_INPUT_LAYOUT_DESC & vbDecl)
```

AST · строки 687–690

```
689 Возвращает pImpl->Initialize(reinterpret_cast<const InputElementDesc*>(vbDecl.pInputElementDescs), vbDecl.NumElements)
```

<a id="sym-178842"></a>

## DirectX::VBWriter::AddStream

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 696 · function

```
_Use_decl_annotations_ HRESULT DirectX::VBWriter::AddStream(void * vb,size_t nVerts,size_t inputSlot,size_t stride)
```

Возвращает результат pImpl->AddStream с аргументами  vb, nVerts, inputSlot, stride . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 696–699

```
698 Возвращает pImpl->AddStream( vb, nVerts, inputSlot, stride )
```

<a id="sym-178843"></a>

## DirectX::VBWriter::Write

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 704 · function

```
_Use_decl_annotations_ HRESULT DirectX::VBWriter::Write(const XMVECTOR * buffer,const char * semanticName,unsigned int semanticIndex,size_t count,bool x2bias) const
```

Возвращает результат pImpl->Write с аргументами  buffer, semanticName, semanticIndex, count, x2bias . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 704–707

```
706 Возвращает pImpl->Write( buffer, semanticName, semanticIndex, count, x2bias )
```

<a id="sym-178844"></a>

## DirectX::VBWriter::Write

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 712 · function

```
_Use_decl_annotations_ HRESULT DirectX::VBWriter::Write(const float * buffer,const char * semanticName,unsigned int semanticIndex,size_t count,bool x2bias) const
```

AST · строки 712–727

```
714 Объявляет — XMVECTOR* temp = pImpl->GetTemporaryBuffer( count );
715 Если ( !temp )
716   Возвращает E_OUTOFMEMORY
718 Объявляет — XMVECTOR* dptr = temp;
719 Объявляет — const float* sptr = buffer;
720 Цикл — for( size_t j = 0; j < count; ++j )
722   Объявляет — XMVECTOR v = XMLoadFloat( sptr++ );
723   Записывает в *(dptr)++ значение v
726 Возвращает pImpl->Write( temp, semanticName, semanticIndex, count, x2bias )
```

<a id="sym-178845"></a>

## DirectX::VBWriter::Write

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 730 · function

```
_Use_decl_annotations_ HRESULT DirectX::VBWriter::Write(const XMFLOAT2 * buffer,const char * semanticName,unsigned int semanticIndex,size_t count,bool x2bias) const
```

AST · строки 730–745

```
732 Объявляет — XMVECTOR* temp = pImpl->GetTemporaryBuffer( count );
733 Если ( !temp )
734   Возвращает E_OUTOFMEMORY
736 Объявляет — XMVECTOR* dptr = temp;
737 Объявляет — const XMFLOAT2* sptr = buffer;
738 Цикл — for( size_t j = 0; j < count; ++j )
740   Объявляет — XMVECTOR v = XMLoadFloat2( sptr++ );
741   Записывает в *(dptr)++ значение v
744 Возвращает pImpl->Write( temp, semanticName, semanticIndex, count, x2bias )
```

<a id="sym-178846"></a>

## DirectX::VBWriter::Write

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 748 · function

```
_Use_decl_annotations_ HRESULT DirectX::VBWriter::Write(const XMFLOAT3 * buffer,const char * semanticName,unsigned int semanticIndex,size_t count,bool x2bias) const
```

AST · строки 748–763

```
750 Объявляет — XMVECTOR* temp = pImpl->GetTemporaryBuffer( count );
751 Если ( !temp )
752   Возвращает E_OUTOFMEMORY
754 Объявляет — XMVECTOR* dptr = temp;
755 Объявляет — const XMFLOAT3* sptr = buffer;
756 Цикл — for( size_t j = 0; j < count; ++j )
758   Объявляет — XMVECTOR v = XMLoadFloat3( sptr++ );
759   Записывает в *(dptr)++ значение v
762 Возвращает pImpl->Write( temp, semanticName, semanticIndex, count, x2bias )
```

<a id="sym-178847"></a>

## DirectX::VBWriter::Write

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 766 · function

```
_Use_decl_annotations_ HRESULT DirectX::VBWriter::Write(const XMFLOAT4 * buffer,const char * semanticName,unsigned int semanticIndex,size_t count,bool x2bias) const
```

AST · строки 766–781

```
768 Объявляет — XMVECTOR* temp = pImpl->GetTemporaryBuffer( count );
769 Если ( !temp )
770   Возвращает E_OUTOFMEMORY
772 Объявляет — XMVECTOR* dptr = temp;
773 Объявляет — const XMFLOAT4* sptr = buffer;
774 Цикл — for( size_t j = 0; j < count; ++j )
776   Объявляет — XMVECTOR v = XMLoadFloat4( sptr++ );
777   Записывает в *(dptr)++ значение v
780 Возвращает pImpl->Write( temp, semanticName, semanticIndex, count, x2bias )
```

<a id="sym-178848"></a>

## DirectX::VBWriter::Release

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 785 · function

```
void DirectX::VBWriter::Release()
```

Передаёт управление pImpl->Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 785–788

```
787 Вызывает pImpl->Release()
```

<a id="sym-178849"></a>

## DirectX::VBWriter::GetElement11

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 794 · function

```
_Use_decl_annotations_ const D3D11_INPUT_ELEMENT_DESC * DirectX::VBWriter::GetElement11(const char * semanticName,unsigned int semanticIndex) const
```

AST · строки 794–797

```
796 Возвращает reinterpret_cast<const D3D11_INPUT_ELEMENT_DESC*>(pImpl->GetElement(semanticName, semanticIndex))
```

<a id="sym-178850"></a>

## DirectX::VBWriter::GetElement12

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshVBWriter.cpp, строка 802 · function

```
_Use_decl_annotations_ const D3D12_INPUT_ELEMENT_DESC * DirectX::VBWriter::GetElement12(const char * semanticName,unsigned int semanticIndex) const
```

AST · строки 802–805

```
804 Возвращает reinterpret_cast<const D3D12_INPUT_ELEMENT_DESC*>(pImpl->GetElement(semanticName, semanticIndex))
```

<a id="sym-178851"></a>

## __anondb8c23f90111::temp

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshValidate.cpp, строка 261 · prototype

```
std::unique_ptr<uint8_t[]> __anondb8c23f90111::temp(new (std::nothrow)uint8_t[tsize])
```

Реализация для этой записи пока не установлена.

<a id="sym-178852"></a>

## __anondb8c23f90111::ovi

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshValidate.cpp, строка 275 · prototype

```
orbit_iterator<index_t> __anondb8c23f90111::ovi(adjacency,indices,nFaces)
```

Реализация для этой записи пока не установлена.

<a id="sym-178853"></a>

## __anondb8c23f90111::initialize

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshValidate.cpp, строка 304 · prototype

```
ovi. __anondb8c23f90111::initialize(face,i,orbit_iterator<index_t>::ALL)
```

Реализация для этой записи пока не установлена.

<a id="sym-178854"></a>

## __anondb8c23f90111::moveToCCW

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshValidate.cpp, строка 305 · prototype

```
ovi. __anondb8c23f90111::moveToCCW()
```

Реализация для этой записи пока не установлена.

<a id="sym-178855"></a>

## DirectX::Validate

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshValidate.cpp, строка 365 · function

```
_Use_decl_annotations_ HRESULT DirectX::Validate(const uint16_t * indices,size_t nFaces,size_t nVerts,const uint32_t * adjacency,DWORD flags,std::wstring * msgs)
```

AST · строки 365–392

```
368 Если ( !indices || !nFaces || !nVerts )
369   Возвращает E_INVALIDARG
371 Если ( nVerts >= UINT16_MAX )
372   Возвращает E_INVALIDARG
374 Если ( ( uint64_t(nFaces) * 3 ) >= UINT32_MAX )
375   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
377 Если ( msgs )
378   Вызывает msgs->clear()
380 Объявляет — HRESULT hr = ValidateIndices<uint16_t>( indices, nFaces, nVerts, adjacency, flags, msgs );
381 Если ( FAILED(hr) )
382   Возвращает hr
384 Если ( flags & VALIDATE_BOWTIES )
386   Записывает в hr значение ValidateNoBowties<uint16_t>( indices, nFaces, nVerts, adjacency, msgs )
387   Если ( FAILED(hr) )
388     Возвращает hr
391 Возвращает S_OK
```

<a id="sym-178856"></a>

## DirectX::Validate

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/DirectXMeshValidate.cpp, строка 397 · function

```
_Use_decl_annotations_ HRESULT DirectX::Validate(const uint32_t * indices,size_t nFaces,size_t nVerts,const uint32_t * adjacency,DWORD flags,std::wstring * msgs)
```

AST · строки 397–424

```
400 Если ( !indices || !nFaces || !nVerts )
401   Возвращает E_INVALIDARG
403 Если ( nVerts >= UINT32_MAX )
404   Возвращает E_INVALIDARG
406 Если ( ( uint64_t(nFaces) * 3 ) >= UINT32_MAX )
407   Возвращает HRESULT_FROM_WIN32( ERROR_ARITHMETIC_OVERFLOW )
409 Если ( msgs )
410   Вызывает msgs->clear()
412 Объявляет — HRESULT hr = ValidateIndices<uint32_t>( indices, nFaces, nVerts, adjacency, flags, msgs );
413 Если ( FAILED(hr) )
414   Возвращает hr
416 Если ( flags & VALIDATE_BOWTIES )
418   Записывает в hr значение ValidateNoBowties<uint32_t>( indices, nFaces, nVerts, adjacency, msgs )
419   Если ( FAILED(hr) )
420     Возвращает hr
423 Возвращает S_OK
```

<a id="sym-178857"></a>

## aligned_deleter::operator ()

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/scoped.h, строка 21 · function

```
void aligned_deleter::operator ()(void * p)
```

Передаёт управление _aligned_free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 21–21

```
21 Вызывает _aligned_free(p)
```

<a id="sym-178858"></a>

## handle_closer::operator ()

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/scoped.h, строка 28 · function

```
void handle_closer::operator ()(HANDLE h)
```

AST · строки 28–28

```
28 Вызывает assert(h != INVALID_HANDLE_VALUE)
28 Если (h)
28   Вызывает CloseHandle(h)
```

<a id="sym-178859"></a>

## safe_handle

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/DirectXMesh/scoped.h, строка 32 · function

```
HANDLE safe_handle(HANDLE h)
```

AST · строки 32–32

```
32 Возвращает (h == INVALID_HANDLE_VALUE) ? 0 : h
```

<a id="sym-178860"></a>

## __anona127186a0211::handle_closer::operator ()

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.cpp, строка 28 · function

```
void __anona127186a0211::handle_closer::operator ()(HANDLE h)
```

AST · строки 28–28

```
28 Если (h)
28   Вызывает CloseHandle(h)
```

<a id="sym-178861"></a>

## Mesh::Mesh

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 38 · function

```
Mesh::Mesh()
```

AST · строки 38–38

```
38 Инициализирует — : mnFaces(0), mnVerts(0)
38 Пустое тело функции.
```

<a id="sym-178862"></a>

## Mesh::Mesh

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 39 · prototype

```
Mesh::Mesh(Mesh && moveFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-178863"></a>

## Mesh::operator =

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 40 · prototype

```
Mesh & Mesh::operator =(Mesh && moveFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-178864"></a>

## Mesh::Mesh

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 42 · prototype

```
Mesh::Mesh(Mesh const &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-178865"></a>

## Mesh::operator =

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 43 · prototype

```
Mesh & Mesh::operator =(Mesh const &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-178866"></a>

## Mesh::Clear

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 46 · prototype

```
void Mesh::Clear()
```

Комментарий исходника

```
Methods
```

<a id="sym-178867"></a>

## Mesh::SetVertexData

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 51 · prototype

```
HRESULT Mesh::SetVertexData(_Inout_ DirectX::VBReader & reader,_In_ size_t nVerts)
```

Реализация для этой записи пока не установлена.

<a id="sym-178868"></a>

## Mesh::Validate

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 53 · prototype

```
HRESULT Mesh::Validate(_In_ DWORD flags,_In_opt_ std::wstring * msgs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-178869"></a>

## Mesh::Clean

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 55 · prototype

```
HRESULT Mesh::Clean()
```

Реализация для этой записи пока не установлена.

<a id="sym-178870"></a>

## Mesh::GenerateAdjacency

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 57 · prototype

```
HRESULT Mesh::GenerateAdjacency(_In_ float epsilon)
```

Реализация для этой записи пока не установлена.

<a id="sym-178871"></a>

## Mesh::ComputeNormals

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 59 · prototype

```
HRESULT Mesh::ComputeNormals(_In_ DWORD flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-178872"></a>

## Mesh::ComputeTangentFrame

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 61 · prototype

```
HRESULT Mesh::ComputeTangentFrame(_In_ bool bitangents)
```

Реализация для этой записи пока не установлена.

<a id="sym-178873"></a>

## Mesh::Optimize

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 63 · prototype

```
HRESULT Mesh::Optimize(_In_ uint32_t vertexCache=DirectX::OPTFACES_V_DEFAULT,_In_ uint32_t restart=DirectX::OPTFACES_R_DEFAULT)
```

Реализация для этой записи пока не установлена.

<a id="sym-178874"></a>

## Mesh::ReverseWinding

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 65 · prototype

```
HRESULT Mesh::ReverseWinding()
```

Реализация для этой записи пока не установлена.

<a id="sym-178875"></a>

## Mesh::InvertUTexCoord

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 67 · prototype

```
HRESULT Mesh::InvertUTexCoord()
```

Реализация для этой записи пока не установлена.

<a id="sym-178876"></a>

## Mesh::InvertVTexCoord

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 68 · prototype

```
HRESULT Mesh::InvertVTexCoord()
```

Реализация для этой записи пока не установлена.

<a id="sym-178877"></a>

## Mesh::ReverseHandedness

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 70 · prototype

```
HRESULT Mesh::ReverseHandedness()
```

Реализация для этой записи пока не установлена.

<a id="sym-178878"></a>

## Mesh::GetAttributeBuffer

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 73 · function

```
const uint32_t * Mesh::GetAttributeBuffer() const
```

Возвращает результат mAttributes.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает mAttributes.get()
```

<a id="sym-178879"></a>

## Mesh::GetAdjacencyBuffer

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 74 · function

```
const uint32_t * Mesh::GetAdjacencyBuffer() const
```

Возвращает результат mAdjacency.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает mAdjacency.get()
```

<a id="sym-178880"></a>

## Mesh::GetPositionBuffer

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 75 · function

```
const DirectX::XMFLOAT3 * Mesh::GetPositionBuffer() const
```

Возвращает результат mPositions.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает mPositions.get()
```

<a id="sym-178881"></a>

## Mesh::GetNormalBuffer

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 76 · function

```
const DirectX::XMFLOAT3 * Mesh::GetNormalBuffer() const
```

Возвращает результат mNormals.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает mNormals.get()
```

<a id="sym-178882"></a>

## Mesh::GetTexCoordBuffer

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 77 · function

```
const DirectX::XMFLOAT2 * Mesh::GetTexCoordBuffer() const
```

Возвращает результат mTexCoords.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает mTexCoords.get()
```

<a id="sym-178883"></a>

## Mesh::GetTangentBuffer

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 78 · function

```
const DirectX::XMFLOAT4 * Mesh::GetTangentBuffer() const
```

Возвращает результат mTangents.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает mTangents.get()
```

<a id="sym-178884"></a>

## Mesh::GetFaceCount

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 80 · function

```
size_t Mesh::GetFaceCount() const
```

AST · строки 80–80

```
80 Возвращает mnFaces
```

<a id="sym-178885"></a>

## Mesh::GetVertexCount

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 81 · function

```
size_t Mesh::GetVertexCount() const
```

AST · строки 81–81

```
81 Возвращает mnVerts
```

<a id="sym-178886"></a>

## Mesh::Is16BitIndexBuffer

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 83 · prototype

```
bool Mesh::Is16BitIndexBuffer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-178887"></a>

## Mesh::GetIndexBuffer

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 85 · function

```
const uint32_t * Mesh::GetIndexBuffer() const
```

Возвращает результат mIndices.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает mIndices.get()
```

<a id="sym-178888"></a>

## Mesh::GetIndexBuffer16

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 86 · prototype

```
std::unique_ptr<uint16_t[]> Mesh::GetIndexBuffer16() const
```

Реализация для этой записи пока не установлена.

<a id="sym-178889"></a>

## Mesh::GetVertexBuffer

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 88 · prototype

```
HRESULT Mesh::GetVertexBuffer(_Inout_ DirectX::VBWriter & writer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-178890"></a>

## Mesh::ExportToVBO

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 104 · prototype

```
HRESULT Mesh::ExportToVBO(_In_z_ const wchar_t * szFileName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-178891"></a>

## Mesh::ExportToCMO

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 105 · prototype

```
HRESULT Mesh::ExportToCMO(_In_z_ const wchar_t * szFileName,_In_ size_t nMaterials,_In_reads_opt_ (nMaterials)const Material * materials) const
```

Реализация для этой записи пока не установлена.

<a id="sym-178892"></a>

## Mesh::ExportToSDKMESH

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 106 · prototype

```
HRESULT Mesh::ExportToSDKMESH(_In_z_ const wchar_t * szFileName,_In_ size_t nMaterials,_In_reads_opt_ (nMaterials)const Material * materials) const
```

Реализация для этой записи пока не установлена.

<a id="sym-178893"></a>

## Mesh::CreateFromVBO

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Mesh.h, строка 109 · prototype

```
HRESULT Mesh::CreateFromVBO(_In_z_ const wchar_t * szFileName,_Inout_ std::unique_ptr<Mesh> & result)
```

Комментарий исходника

```
Create mesh from file
```

<a id="sym-178894"></a>

## __anonccb4c42b0211::safe_handle

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Meshconvert.cpp, строка 112 · function

```
HANDLE __anonccb4c42b0211::safe_handle(HANDLE h)
```

AST · строки 112–112

```
112 Возвращает (h == INVALID_HANDLE_VALUE) ? 0 : h
```

<a id="sym-178895"></a>

## __anonccb4c42b0211::find_closer::operator ()

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Meshconvert/Meshconvert.cpp, строка 114 · function

```
void __anonccb4c42b0211::find_closer::operator ()(HANDLE h)
```

AST · строки 114–114

```
114 Вызывает assert(h != INVALID_HANDLE_VALUE)
114 Если (h)
114   Вызывает FindClose(h)
```

<a id="sym-178896"></a>

## WaveFrontReader::WaveFrontReader

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Utilities/WaveFrontReader.h, строка 57 · function

```
WaveFrontReader::WaveFrontReader()
```

AST · строки 57–57

```
57 Инициализирует — : hasNormals(false), hasTexcoords(false)
57 Пустое тело функции.
```

<a id="sym-178897"></a>

## WaveFrontReader::Load

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Utilities/WaveFrontReader.h, строка 59 · function

```
HRESULT WaveFrontReader::Load(_In_z_ const wchar_t * szFileName,bool ccw=true)
```

AST с фрагментами · строки 59–333

```
61 Вызывает Clear()
63 Объявляет — static const size_t MAX_POLY = 64;
65 Объявляет — using namespace DirectX;
67 Объявляет — std::wifstream InFile( szFileName );
68 Если ( !InFile )
69   Возвращает HRESULT_FROM_WIN32( ERROR_FILE_NOT_FOUND )
71 Объявляет — wchar_t fname[_MAX_FNAME];
72 Вызывает _wsplitpath_s( szFileName, nullptr, 0, nullptr, 0, fname, _MAX_FNAME, nullptr, 0 )
74 Записывает в name значение fname
76 Объявляет — std::vector<XMFLOAT3> positions;
77 Объявляет — std::vector<XMFLOAT3> normals;
78 Объявляет — std::vector<XMFLOAT2> texCoords;
80 Объявляет — VertexCache vertexCache;
82 Объявляет — Material defmat;
84 Вызывает wcscpy_s( defmat.strName, L"default" )
85 Вызывает materials.push_back( defmat )
87 Объявляет — uint32_t curSubset = 0;
89 Объявляет — wchar_t strCommand[256] = {};
90 Объявляет — wchar_t strMaterialFilename[MAX_PATH] = {};
91 Цикл — for( ;; )
93   Операция — InFile >> strCommand
94   Если ( !InFile )
95     Выходит из ближайшего цикла или switch — break;
97   Если ( *strCommand == L'#' )
101   Иначе
101     Если ( 0 == wcscmp( strCommand, L"o" ) )
105     Иначе
105       Если ( 0 == wcscmp( strCommand, L"g" ) )
109       Иначе
109         Если ( 0 == wcscmp( strCommand, L"s" ) )
113         Иначе
113           Если ( 0 == wcscmp( strCommand, L"v" ) )
116             Объявляет — float x, y, z;
117             Операция — InFile >> x >> y >> z
118             Вызывает positions.push_back( XMFLOAT3( x, y, z ) )
120           Иначе
120             Если ( 0 == wcscmp( strCommand, L"vt" ) )
123               Объявляет — float u, v;
124               Операция — InFile >> u >> v
125               Вызывает texCoords.push_back( XMFLOAT2( u, v ) )
127               Записывает в hasTexcoords значение true
129             Иначе
129               Если ( 0 == wcscmp( strCommand, L"vn" ) )
132                 Объявляет — float x, y, z;
133                 Операция — InFile >> x >> y >> z
134                 Вызывает normals.push_back( XMFLOAT3( x, y, z ) )
136                 Записывает в hasNormals значение true
138               Иначе
138                 Если ( 0 == wcscmp( strCommand, L"f" ) )
141                   Объявляет — UINT iPosition, iTexCoord, iNormal;
142                   Объявляет — Vertex vertex;
144                   Объявляет — DWORD faceIndex[ MAX_POLY ];
145                   Объявляет — size_t iFace = 0;
146                   Цикл — for(;;)
148                     Если ( iFace >= MAX_POLY )
151                       Возвращает E_FAIL
154                     Вызывает memset( &vertex, 0, sizeof( vertex ) )
157                     Операция — InFile >> iPosition
158                     Если ( iPosition > positions.size() )
159                       Возвращает E_FAIL
161                     Записывает в vertex.position значение positions[ iPosition - 1 ]
163                     Если ( '/' == InFile.peek() )
165                       Вызывает InFile.ignore()
167                       Если ( '/' != InFile.peek() )
170                         Операция — InFile >> iTexCoord
171                         Если ( iTexCoord > texCoords.size() )
172                           Возвращает E_FAIL
174                         Записывает в vertex.textureCoordinate значение texCoords[ iTexCoord - 1 ]
177                       Если ( '/' == InFile.peek() )
179                         Вызывает InFile.ignore()
182                         Операция — InFile >> iNormal
183                         Если ( iNormal > normals.size() )
184                           Возвращает E_FAIL
186                         Записывает в vertex.normal значение normals[ iNormal - 1 ]
194                     Объявляет — DWORD index = AddVertex( iPosition, &vertex, vertexCache );
195                     Если ( index == (DWORD)-1 )
196                       Возвращает E_OUTOFMEMORY
198                     Операция — #pragma warning( suppress : 4127 )
199                     Если ( sizeof(index_t) == 2 && ( index >= 0xFFFF ) )
202                       Возвращает E_FAIL
204                     Операция — #pragma warning( suppress : 4127 )
205                     Объявляет — else if ( sizeof(index_t) == 4 && ( index >= 0xFFFFFFFF ) )
208                     Возвращает E_FAIL
211                     Записывает в faceIndex[ iFace ] значение index
212                     Операция — ++iFace
215                     Объявляет — bool faceEnd = false;
216                     Цикл — for(;;)
218                       Объявляет — wchar_t p = InFile.peek();
220                       Если ( '\n' == p || !InFile )
222                         Записывает в faceEnd значение true
223                         Выходит из ближайшего цикла или switch — break;
225                       Иначе
225                         Если ( isdigit( p ) )
226                           Выходит из ближайшего цикла или switch — break;
228                       Вызывает InFile.ignore()
231                     Если ( faceEnd )
232                       Выходит из ближайшего цикла или switch — break;
235                   Если ( iFace < 3 )
238                     Возвращает E_FAIL
242                   Объявляет — DWORD i0 = faceIndex[0];
243                   Объявляет — DWORD i1 = faceIndex[1];
245                   Цикл — for( size_t j = 2; j < iFace; ++ j )
247                     Объявляет — DWORD index = faceIndex[ j ];
248                     Вызывает indices.push_back( static_cast<index_t>( i0 ) )
249                     Если ( ccw )
251                       Вызывает indices.push_back( static_cast<index_t>( i1 ) )
252                       Вызывает indices.push_back( static_cast<index_t>( index ) )
254                     Иначе
256                       Вызывает indices.push_back( static_cast<index_t>( index ) )
257                       Вызывает indices.push_back( static_cast<index_t>( i1 ) )
260                     Вызывает attributes.push_back( curSubset )
262                     Записывает в i1 значение index
265                   Вызывает assert( attributes.size()*3 == indices.size() )
267                 Иначе
267                   Если ( 0 == wcscmp( strCommand, L"mtllib" ) )
270                     Операция — InFile >> strMaterialFilename
272                   Иначе
272                     Если ( 0 == wcscmp( strCommand, L"usemtl" ) )
275                       Объявляет — wchar_t strName[MAX_PATH] = {};
276                       Операция — InFile >> strName
278                       Объявляет — bool bFound = false;
279                       Объявляет — uint32_t count = 0;
280                       Цикл — for( auto it = materials.cbegin(); it != materials.cend(); ++it, ++count )
282                         Если ( 0 == wcscmp( it->strName, strName ) )
284                           Записывает в bFound значение true
285                           Записывает в curSubset значение count
286                           Выходит из ближайшего цикла или switch — break;
290                       Если ( !bFound )
292                         Объявляет — Material mat;
293                         Записывает в curSubset значение static_cast<uint32_t>( materials.size() )
294                         Вызывает wcscpy_s( mat.strName, MAX_PATH - 1, strName )
295                         Вызывает materials.push_back( mat )
298                     Иначе
300                       Ветка препроцессора — #ifdef _DEBUG
302                         Вызывает OutputDebugStringW( strCommand )
306   Вызывает InFile.ignore( 1000, '\n' )
310 Вызывает InFile.close()
312 Вызывает BoundingBox::CreateFromPoints( bounds, positions.size(), positions.data(), sizeof(XMFLOAT3) )
315 Если ( *strMaterialFilename )
317   Объявляет — wchar_t ext[_MAX_EXT];
318   Вызывает _wsplitpath_s( strMaterialFilename, nullptr, 0, nullptr, 0, fname, _MAX_FNAME, ext, _MAX_EXT )
320   Объявляет — wchar_t drive[_MAX_DRIVE];
321   Объявляет — wchar_t dir[_MAX_DIR];
322   Вызывает _wsplitpath_s( szFileName, drive, _MAX_DRIVE, dir, _MAX_DIR, nullptr, 0, nullptr, 0 )
324   Объявляет — wchar_t szPath[ MAX_PATH ];
325   Вызывает _wmakepath_s( szPath, MAX_PATH, drive, dir, fname, ext )
327   Объявляет — HRESULT hr = LoadMTL( szPath );
328   Если ( FAILED(hr) )
329     Возвращает hr
332 Возвращает S_OK
```

<a id="sym-178898"></a>

## WaveFrontReader::LoadMTL

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Utilities/WaveFrontReader.h, строка 335 · function

```
HRESULT WaveFrontReader::LoadMTL(_In_z_ const wchar_t * szFileName)
```

AST · строки 335–433

```
338 Объявляет — std::wifstream InFile( szFileName );
339 Если ( !InFile )
340   Возвращает HRESULT_FROM_WIN32( ERROR_FILE_NOT_FOUND )
342 Объявляет — auto curMaterial = materials.end();
344 Объявляет — wchar_t strCommand[256] = {};
345 Цикл — for( ;; )
347   Операция — InFile >> strCommand
348   Если ( !InFile )
349     Выходит из ближайшего цикла или switch — break;
351   Если ( 0 == wcscmp( strCommand, L"newmtl" ) )
354     Объявляет — wchar_t strName[MAX_PATH] = {};
355     Операция — InFile >> strName
357     Записывает в curMaterial значение materials.end()
358     Цикл — for( auto it = materials.begin(); it != materials.end(); ++it )
360       Если ( 0 == wcscmp( it->strName, strName ) )
362         Записывает в curMaterial значение it
363         Выходит из ближайшего цикла или switch — break;
369   Если ( curMaterial == materials.end() )
370     Переходит к следующей итерации — continue;
372   Если ( 0 == wcscmp( strCommand, L"#" ) )
376   Иначе
376     Если ( 0 == wcscmp( strCommand, L"Ka" ) )
379       Объявляет — float r, g, b;
380       Операция — InFile >> r >> g >> b
381       Записывает в curMaterial->vAmbient значение XMFLOAT3( r, g, b )
383     Иначе
383       Если ( 0 == wcscmp( strCommand, L"Kd" ) )
386         Объявляет — float r, g, b;
387         Операция — InFile >> r >> g >> b
388         Записывает в curMaterial->vDiffuse значение XMFLOAT3( r, g, b )
390       Иначе
390         Если ( 0 == wcscmp( strCommand, L"Ks" ) )
393           Объявляет — float r, g, b;
394           Операция — InFile >> r >> g >> b
395           Записывает в curMaterial->vSpecular значение XMFLOAT3( r, g, b )
397         Иначе
397           Если ( 0 == wcscmp( strCommand, L"d" ) || 0 == wcscmp( strCommand, L"Tr" ) )
401             Операция — InFile >> curMaterial->fAlpha
403           Иначе
403             Если ( 0 == wcscmp( strCommand, L"Ns" ) )
406               Объявляет — int nShininess;
407               Операция — InFile >> nShininess
408               Записывает в curMaterial->nShininess значение nShininess
410             Иначе
410               Если ( 0 == wcscmp( strCommand, L"illum" ) )
413                 Объявляет — int illumination;
414                 Операция — InFile >> illumination
415                 Записывает в curMaterial->bSpecular значение ( illumination == 2 )
417               Иначе
417                 Если ( 0 == wcscmp( strCommand, L"map_Kd" ) )
420                   Операция — InFile >> curMaterial->strTexture
422                 Иначе
427   Вызывает InFile.ignore( 1000, L'\n' )
430 Вызывает InFile.close()
432 Возвращает S_OK
```

<a id="sym-178899"></a>

## WaveFrontReader::Clear

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Utilities/WaveFrontReader.h, строка 435 · function

```
void WaveFrontReader::Clear()
```

AST · строки 435–447

```
437 Вызывает vertices.clear()
438 Вызывает indices.clear()
439 Вызывает attributes.clear()
440 Вызывает materials.clear()
441 Вызывает name.clear()
442 Записывает в hasNormals значение false
443 Записывает в hasTexcoords значение false
445 Записывает в bounds.Center.x значение bounds.Center.y = bounds.Center.z = 0.f
446 Записывает в bounds.Extents.x значение bounds.Extents.y = bounds.Extents.z = 0.f
```

<a id="sym-178900"></a>

## WaveFrontReader::LoadVBO

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Utilities/WaveFrontReader.h, строка 449 · function

```
HRESULT WaveFrontReader::LoadVBO(_In_z_ const wchar_t * szFileName)
```

AST · строки 449–506

```
451 Вызывает Clear()
453 Объявляет — wchar_t fname[_MAX_FNAME];
454 Вызывает _wsplitpath_s( szFileName, nullptr, 0, nullptr, 0, fname, _MAX_FNAME, nullptr, 0 )
456 Записывает в name значение fname
458 Объявляет — Material defmat;
459 Вызывает wcscpy_s( defmat.strName, L"default" )
460 Вызывает materials.push_back( defmat )
462 Объявляет — std::ifstream vboFile(szFileName, std::ifstream::in | std::ifstream::binary);
463 Если ( !vboFile.is_open() )
464   Возвращает HRESULT_FROM_WIN32( ERROR_FILE_NOT_FOUND )
466 Записывает в hasNormals значение hasTexcoords = true
468 Объявляет — uint32_t numVertices = 0;
469 Объявляет — uint32_t numIndices = 0;
471 Вызывает vboFile.read( reinterpret_cast<char*>( &numVertices ), sizeof(uint32_t ) )
472 Если ( !numVertices )
473   Возвращает E_FAIL
475 Вызывает vboFile.read( reinterpret_cast<char*>( &numIndices ), sizeof(uint32_t ) )
476 Если ( !numIndices )
477   Возвращает E_FAIL
479 Вызывает vertices.resize( numVertices )
480 Вызывает vboFile.read( reinterpret_cast<char*>( vertices.data() ), sizeof(Vertex) * numVertices )
482 Операция — #pragma warning( suppress : 4127 )
483 Если ( sizeof( index_t ) == 2 )
485   Вызывает indices.resize( numIndices )
486   Вызывает vboFile.read( reinterpret_cast<char*>( indices.data() ), sizeof(uint16_t) * numIndices )
488 Иначе
490   Объявляет — std::vector<uint16_t> tmp;
491   Вызывает tmp.resize( numIndices )
492   Вызывает vboFile.read( reinterpret_cast<char*>( tmp.data() ), sizeof(uint16_t) * numIndices )
494   Вызывает indices.reserve( numIndices )
495   Цикл — for( auto it = tmp.cbegin(); it != tmp.cend(); ++it )
497     Вызывает indices.push_back( *it )
501 Вызывает BoundingBox::CreateFromPoints( bounds, vertices.size(), reinterpret_cast<const XMFLOAT3*>( vertices.data() ), sizeof(Vertex) )
503 Вызывает vboFile.close()
505 Возвращает S_OK
```

<a id="sym-178901"></a>

## WaveFrontReader::Material::Material

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Utilities/WaveFrontReader.h, строка 521 · function

```
WaveFrontReader::Material::Material()
```

AST · строки 521–528

```
521 Инициализирует — : vAmbient( 0.2f, 0.2f, 0.2f ), vDiffuse( 0.8f, 0.8f, 0.8f ), vSpecular( 1.0f, 1.0f, 1.0f ), nShininess( 0 ), fAlpha( 1.f ), bSpecular( false )
528 Вызывает memset(strName, 0, sizeof(strName))
528 Вызывает memset(strTexture, 0, sizeof(strTexture))
```

<a id="sym-178902"></a>

## WaveFrontReader::AddVertex

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMeshCode/Utilities/WaveFrontReader.h, строка 545 · function

```
DWORD WaveFrontReader::AddVertex(UINT hash,Vertex * pVertex,VertexCache & cache)
```

AST · строки 545–565

```
547 Объявляет — auto f = cache.equal_range( hash );
549 Цикл — for( auto it = f.first; it != f.second; ++it )
551   Объявляет — auto& tv = vertices[ it->second ];
553   Если ( 0 == memcmp( pVertex, &tv, sizeof(Vertex) ) )
555     Возвращает it->second
559 Объявляет — DWORD index = static_cast<UINT>( vertices.size() );
560 Вызывает vertices.push_back( *pVertex )
562 Объявляет — VertexCache::value_type entry( hash, index );
563 Вызывает cache.insert( entry )
564 Возвращает index
```

<a id="sym-178903"></a>

## CApproximateOneToAll::CutHeapTopData

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/ApproximateOneToAll.cpp, строка 21 · function

```
void CApproximateOneToAll::CutHeapTopData(EdgeWindow & EdgeWindowOut)
```

AST · строки 21–371

```
23 Цикл — for (;;)
25   Объявляет — TypeEdgeWindowsHeap::item_type *pItem = m_EdgeWindowsHeap.cutTop() ;
27   Объявляет — uint32_t dwIdxSelf = FLAG_INVALIDDWORD ;
28   Цикл — for (uint32_t i = 0; i < pItem->m_data.pEdge->WindowsList.size(); ++i)
30     Если ( !pItem->m_data.pEdge->WindowsList[i].pHeapItem )
32       Переходит к следующей итерации — continue ;
35     Если ( pItem->m_data.pEdge->WindowsList[i].pHeapItem == pItem )
38       Записывает в dwIdxSelf значение i
41       Переходит к следующей итерации — continue ;
45     Объявляет — EdgeWindow *pWindowLeft = &(pItem->m_data) ;
46     Объявляет — EdgeWindow *pWindowRight = &(pItem->m_data.pEdge->WindowsList[i].theWindow) ;
48     Если ( (pWindowLeft->b0 == pWindowRight->b1 || pWindowLeft->b1 == pWindowRight->b0) /*&& (pWindowLeft->dwFaceIdxPropagatedFrom == pWindowRight->dwFaceIdxPropagatedFrom)*/ )
53       Если ( pWindowLeft->b0 == pWindowRight->b1 )
55         Вызывает std::swap( pWindowLeft, pWindowRight )
58       Объявляет — double b1pie = pWindowRight->b1 ;
59       Объявляет — double b0pie = pWindowLeft->b0 ;
60       Объявляет — double D1 = pWindowRight->dPseuSrcToSrcDistance + SqrtMin0( SquredD2Dist(DVector2(b1pie, 0), pWindowRight->dv2Src) ) ;
61       Объявляет — double D0 = pWindowLeft->dPseuSrcToSrcDistance + SqrtMin0( SquredD2Dist(DVector2(b0pie, 0), pWindowLeft->dv2Src) ) ;
63       Если (fabs(D1 - D0) < DBL_EPSILON)
65         Переходит к следующей итерации — continue;
68       Объявляет — double alpha = (b1pie - b0pie) / (D1 - D0) ;
69       Объявляет — double beta = ( SQR(b0pie) - SQR(b1pie) - SQR(D0) + SQR(D1) ) / ( 2*(D1 - D0) ) ;
70       Объявляет — double A = SQR( alpha ) - 1 ;
71       Объявляет — double B = 2 * alpha * (beta - D0) + 2*b0pie ;
72       Объявляет — double C = SQR(D0 - beta) - SQR(b0pie) ;
74       Объявляет — DVector2 ptRes ;
75       Объявляет — bool bTmp;
76       Вызывает GetCommonPointOf2Lines( pWindowLeft->dv2Src, DVector2(pWindowLeft->b0, 0), pWindowRight->dv2Src, DVector2(pWindowRight->b1, 0), ptRes, bTmp )
79       Объявляет — double sigma = FLT_MAX ;
80       Объявляет — DVector2 spie ;
82       Объявляет — double x1, x2, x3;
84       Записывает в x1 значение -beta /alpha
85       Записывает в x2 значение (D0 - beta) /alpha
86       Записывает в x3 значение (D1 - beta)/alpha
88       Если (alpha < 0)
90         Если (x3 > x2)
91           Записывает в x2 значение x3
93         Если (x2 > x1)
94           Переходит к следующей итерации — continue;
96       Иначе
98         Если (x3 < x2)
99           Записывает в x2 значение x3
101         Если (x1 > x2)
102           Переходит к следующей итерации — continue;
105       Объявляет — DVector2 spietmp ;
106       Записывает в spietmp.x значение (x1 + x2)*0.5
108       Записывает в spietmp.y значение A * SQR(spietmp.x) + B * spietmp.x + C
109       Если ( spietmp.y < 0 )
111         Переходит к следующей итерации — continue ;
113       Записывает в spietmp.y значение sqrt( spietmp.y )
115       Объявляет — DVector2 P0, Q0, P1, Q1 ;
116       Вызывает DVector2Minus( pWindowLeft->dv2Src, DVector2(pWindowLeft->b0, 0), P0 )
117       Вызывает DVector2Minus( spietmp, DVector2(pWindowLeft->b0, 0), Q0 )
118       Вызывает DVector2Minus( pWindowRight->dv2Src, DVector2(pWindowRight->b1, 0), P1 )
119       Вызывает DVector2Minus( spietmp, DVector2(pWindowRight->b1, 0), Q1 )
121       Объявляет — DVector3 tmpv0, tmpv1 ;
122       Вызывает DVector3Cross( DVector3(Q0), DVector3(P0), tmpv0 )
123       Вызывает DVector3Cross( DVector3(Q1), DVector3(P1), tmpv1 )
126       Записывает в bTmp значение true
127       Если ( (ptRes.x < FLT_MAX) && (ptRes.y > 0) )
129         Если ( spietmp.y > ptRes.y )
130           Записывает в bTmp значение false
134       Если ( ((SQN(tmpv0.z) != SQN(tmpv1.z)) || (tmpv0.z == 0) || (tmpv1.z == 0)) && bTmp )
136         Записывает в sigma значение alpha * spietmp.x + beta
137         Записывает в spie значение spietmp
140       Если ( sigma == FLT_MAX )
143         Переходит к следующей итерации — continue ;
146       Объявляет — double diflargest = 0 ;
147       Объявляет — double Dp = FLT_MAX ;
148       Цикл — for (size_t ca = 0; ca < 6; ++ca)
150         Объявляет — DVector2 tmpp ;
151         Записывает в tmpp.y значение 0
153         Объявляет — double tmpdif = 0 ;
154         Объявляет — double tmpDp = 0 ;
156         Выбор ветви — switch ( ca )
158           Ветка 0
159             Записывает в tmpp.x значение pWindowLeft->b0
160             Записывает в tmpDp значение pWindowLeft->dPseuSrcToSrcDistance + pWindowLeft->d0
161             Записывает в tmpdif значение fabs( sigma + SqrtMin0( SquredD2Dist(spie, tmpp) ) - tmpDp )
162             Выходит из ближайшего цикла или switch — break ;
164           Ветка 1
165             Записывает в tmpp.x значение pWindowLeft->b1
166             Записывает в tmpDp значение pWindowLeft->dPseuSrcToSrcDistance + pWindowLeft->d1
167             Записывает в tmpdif значение fabs( sigma + SqrtMin0( SquredD2Dist(spie, tmpp) ) - tmpDp )
168             Выходит из ближайшего цикла или switch — break ;
170           Ветка 2
171             Записывает в tmpp.x значение pWindowRight->b0
172             Записывает в tmpDp значение pWindowRight->dPseuSrcToSrcDistance + pWindowRight->d0
173             Записывает в tmpdif значение fabs( sigma + SqrtMin0( SquredD2Dist(spie, tmpp) ) - tmpDp )
174             Выходит из ближайшего цикла или switch — break ;
176           Ветка 3
177             Записывает в tmpp.x значение pWindowRight->b1
178             Записывает в tmpDp значение pWindowRight->dPseuSrcToSrcDistance + pWindowRight->d1
179             Записывает в tmpdif значение fabs( sigma + SqrtMin0( SquredD2Dist(spie, tmpp) ) - tmpDp )
180             Выходит из ближайшего цикла или switch — break ;
182           Ветка 4
184             Объявляет — double A0 = SQR(spie.y) - SQR(pWindowLeft->dv2Src.y) ;
185             Объявляет — double B0 = 2 * (spie.x * SQR(pWindowLeft->dv2Src.y) - pWindowLeft->dv2Src.x * SQR(spie.y)) ;
186             Объявляет — double C0 = SQR(pWindowLeft->dv2Src.x) * SQR(spie.y) - SQR(spie.x) * SQR(pWindowLeft->dv2Src.y) ;
188             Если ( A0 > FLT_EPSILON || A0 < -FLT_EPSILON )
190               Объявляет — double discriminant = SQR(B0)-4*A0*C0;
192               Если ( discriminant > 0 )
194                 Записывает в tmpp.x значение (-B0+SqrtMin0(discriminant))/(2*A0)
196                 Если ( tmpp.x < pWindowLeft->b0 || tmpp.x > pWindowLeft->b1 )
198                   Записывает в tmpp.x значение (-B0-SqrtMin0(discriminant))/(2*A0)
200                   Если ( tmpp.x < pWindowLeft->b0 || tmpp.x > pWindowLeft->b1 )
202                     Переходит к следующей итерации — continue ;
205               Иначе
207                 Переходит к следующей итерации — continue ;
209             Иначе
211               Если ( B0 != 0 )
213                 Записывает в tmpp.x значение -C0/B0
215                 Если ( tmpp.x < pWindowLeft->b0 || tmpp.x > pWindowLeft->b1 )
217                   Переходит к следующей итерации — continue ;
219               Иначе
221                 Переходит к следующей итерации — continue ;
225             Записывает в tmpDp значение pWindowLeft->dPseuSrcToSrcDistance + SqrtMin0( SquredD2Dist(pWindowLeft->dv2Src, tmpp) )
226             Записывает в tmpdif значение fabs( sigma + SqrtMin0( SquredD2Dist(spie, tmpp) ) - tmpDp )
228             Выходит из ближайшего цикла или switch — break ;
230           Ветка 5
232             Объявляет — double A0 = SQR(spie.y) - SQR(pWindowRight->dv2Src.y) ;
233             Объявляет — double B0 = 2 * (spie.x * SQR(pWindowRight->dv2Src.y) - pWindowRight->dv2Src.x * SQR(spie.y)) ;
234             Объявляет — double C0 = SQR(pWindowRight->dv2Src.x) * SQR(spie.y) - SQR(spie.x) * SQR(pWindowRight->dv2Src.y) ;
236             Если ( A0 > FLT_EPSILON || A0 < -FLT_EPSILON )
238               Объявляет — double discriminant = SQR(B0)-4*A0*C0;
240               Если ( discriminant > 0 )
242                 Записывает в tmpp.x значение (-B0+SqrtMin0(discriminant))/(2*A0)
244                 Если ( tmpp.x < pWindowRight->b0 || tmpp.x > pWindowRight->b1 )
246                   Записывает в tmpp.x значение (-B0-SqrtMin0(discriminant))/(2*A0)
248                   Если ( tmpp.x < pWindowRight->b0 || tmpp.x > pWindowRight->b1 )
250                     Переходит к следующей итерации — continue ;
253               Иначе
255                 Переходит к следующей итерации — continue ;
257             Иначе
259               Если ( B0 != 0 )
261                 Записывает в tmpp.x значение -C0/B0
263                 Если ( tmpp.x < pWindowRight->b0 || tmpp.x > pWindowRight->b1 )
265                   Переходит к следующей итерации — continue ;
267               Иначе
269                 Переходит к следующей итерации — continue ;
273             Записывает в tmpDp значение pWindowRight->dPseuSrcToSrcDistance + SqrtMin0( SquredD2Dist(pWindowRight->dv2Src, tmpp) )
274             Записывает в tmpdif значение fabs( sigma + SqrtMin0( SquredD2Dist(spie, tmpp) ) - tmpDp )
276             Выходит из ближайшего цикла или switch — break ;
279         Если ( tmpdif > diflargest )
281           Записывает в diflargest значение tmpdif
282           Записывает в Dp значение tmpDp
286       Объявляет — double ksi ;
287       Записывает в ksi значение std::max(pWindowRight->ksi, pWindowLeft->ksi) + diflargest
291       Если ( ksi/Dp < 0.01 && diflargest/Dp < 0.01*0.1)
295         Если ( dwIdxSelf == FLAG_INVALIDDWORD )
300           Цикл — for (uint32_t t = i + 1; t < pItem->m_data.pEdge->WindowsList.size(); ++t)
301             Если ( pItem->m_data.pEdge->WindowsList[t].pHeapItem == pItem )
303               Записывает в dwIdxSelf значение t
305               Выходит из ближайшего цикла или switch — break ;
310         Вызывает m_EdgeWindowsHeap.remove( pItem->m_data.pEdge->WindowsList[i].pHeapItem )
311         Операция — delete pItem->m_data.pEdge->WindowsList[i].pHeapItem
312         Вызывает pItem->m_data.pEdge->WindowsList.erase(pItem->m_data.pEdge->WindowsList.begin() + i)
313         Если ( dwIdxSelf > i )
315           Операция — --dwIdxSelf
318         Объявляет — EdgeWindow *pTheWindow = &(pItem->m_data.pEdge->WindowsList[dwIdxSelf].theWindow) ;
320         Записывает в pTheWindow->b0 значение b0pie
321         Записывает в pTheWindow->b1 значение b1pie
322         Записывает в pTheWindow->dPseuSrcToSrcDistance значение sigma
323         Записывает в pTheWindow->dv2Src значение spie
324         Записывает в pTheWindow->d0 значение SqrtMin0( SquredD2Dist(DVector2(b0pie, 0), spie) )
325         Записывает в pTheWindow->d1 значение SqrtMin0( SquredD2Dist(DVector2(b1pie, 0), spie) )
326         Записывает в pTheWindow->ksi значение ksi
327         Записывает в pTheWindow->dwPseuSrcVertexIdx значение FLAG_INVALIDDWORD
328         Записывает в pTheWindow->pPseuSrcVertex значение nullptr
335         Записывает в pItem->m_data.pEdge->WindowsList[dwIdxSelf].pHeapItem значение new TypeEdgeWindowsHeap::item_type( std::min(pTheWindow->d0, pTheWindow->d1)+pTheWindow->dPseuSrcToSrcDistance, *pTheWindow )
337         Вызывает m_EdgeWindowsHeap.insert( pItem->m_data.pEdge->WindowsList[dwIdxSelf].pHeapItem )
338         Операция — delete pItem
341         Переходит к метке — goto l_outter_while_again ;
346   Если ( dwIdxSelf == FLAG_INVALIDDWORD )
348     Цикл — for (size_t i = 0; i < pItem->m_data.pEdge->WindowsList.size(); ++i)
350       Если ( pItem->m_data.pEdge->WindowsList[i].pHeapItem == pItem )
352         Записывает в pItem->m_data.pEdge->WindowsList[i].pHeapItem значение nullptr
353         Выходит из ближайшего цикла или switch — break ;
357     Записывает в EdgeWindowOut значение pItem->m_data
358     Операция — delete pItem
359     Завершает вызов без значения
362   Записывает в pItem->m_data.pEdge->WindowsList[dwIdxSelf].pHeapItem значение nullptr
363   Записывает в EdgeWindowOut значение pItem->m_data
364   Операция — delete pItem
366   Завершает вызов без значения
368   Операция — l_outter_while_again: ;
```

<a id="sym-178904"></a>

## GeodesicDist::CApproximateOneToAll::CutHeapTopData

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/ApproximateOneToAll.h, строка 24 · prototype

```
void GeodesicDist::CApproximateOneToAll::CutHeapTopData(EdgeWindow & EdgeWindowOut)
```

[Разбор связанной реализации](symbols-0179.md#sym-178903)

<a id="sym-178905"></a>

## CExactOneToAll::CExactOneToAll

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/ExactOneToAll.cpp, строка 21 · function

```
CExactOneToAll::CExactOneToAll()
```

Передаёт управление m_EdgeWindowsHeap.SetManageMode с аргументами  Isochart::AUTOMATIC . Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает m_EdgeWindowsHeap.SetManageMode( Isochart::AUTOMATIC )
```

<a id="sym-178906"></a>

## CExactOneToAll::SetSrcVertexIdx

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/ExactOneToAll.cpp, строка 26 · function

```
void CExactOneToAll::SetSrcVertexIdx(const uint32_t dwSrcVertexIdx)
```

AST · строки 26–79

```
28 Записывает в m_dwSrcVertexIdx значение dwSrcVertexIdx
30 Цикл с условием — while ( !m_EdgeWindowsHeap.empty() )
32   Операция — delete m_EdgeWindowsHeap.cutTop()
35 Цикл — for (size_t i = 0; i < m_VertexList.size(); ++i)
37   Записывает в m_VertexList[i].dGeoDistanceToSrc значение FLT_MAX
38   Записывает в m_VertexList[i].dLengthOfWindowEdgeToThisVertex значение FLT_MAX
39   Записывает в m_VertexList[i].pEdgeReportedGeoDist значение nullptr
40   Записывает в m_VertexList[i].bShadowBoundary значение false
43 Цикл — for (uint32_t i = 0; i < m_EdgeList.size(); ++i)
45   Объявляет — Edge &thisEdge = m_EdgeList[i] ;
47   Вызывает thisEdge.WindowsList.clear()
49   Если ( !thisEdge.HasVertexIdx(dwSrcVertexIdx) && ( (thisEdge.pAdjFace0 && thisEdge.pAdjFace0->HasVertexIdx(dwSrcVertexIdx) ) || (thisEdge.pAdjFace1 && thisEdge.pAdjFace1->HasVertexIdx(dwSrcVertexIdx) ) ) )
57     Объявляет — EdgeWindow tmpEdgeWindow ;
60     Вызывает tmpEdgeWindow.SetEdgeIdx( m_EdgeList, i )
61     Записывает в tmpEdgeWindow.dPseuSrcToSrcDistance значение 0
62     Записывает в tmpEdgeWindow.b0 значение 0
63     Записывает в tmpEdgeWindow.b1 значение tmpEdgeWindow.pEdge->dEdgeLength
64     Записывает в tmpEdgeWindow.d0 значение sqrt( SquredD3Dist( *tmpEdgeWindow.pEdge->pVertex0, m_VertexList[dwSrcVertexIdx] ) )
65     Записывает в tmpEdgeWindow.d1 значение sqrt( SquredD3Dist( *tmpEdgeWindow.pEdge->pVertex1, m_VertexList[dwSrcVertexIdx] ) )
66     Вызывает ParameterizePt3ToPt2( *tmpEdgeWindow.pEdge->pVertex0, *tmpEdgeWindow.pEdge->pVertex1, m_VertexList[dwSrcVertexIdx], tmpEdgeWindow.dv2Src )
67     Вызывает tmpEdgeWindow.SetPseuSrcVertexIdx( m_VertexList, dwSrcVertexIdx )
68     Вызывает tmpEdgeWindow.SetMarkFromEdgeVertexIdx( m_VertexList, tmpEdgeWindow.pEdge->dwVertexIdx0 )
69     Если ( tmpEdgeWindow.pEdge->pAdjFace0->HasVertexIdx(dwSrcVertexIdx) )
70       Вызывает tmpEdgeWindow.SetFaceIdxPropagatedFrom( m_FaceList, tmpEdgeWindow.pEdge->dwAdjFaceIdx0 )
71     Иначе
72       Вызывает tmpEdgeWindow.SetFaceIdxPropagatedFrom( m_FaceList, tmpEdgeWindow.pEdge->dwAdjFaceIdx1 )
74     Вызывает AddWindowToHeapAndEdge( tmpEdgeWindow )
78 Записывает в m_VertexList[m_dwSrcVertexIdx].dGeoDistanceToSrc значение 0
```

<a id="sym-178907"></a>

## CExactOneToAll::AddWindowToHeapAndEdge

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/ExactOneToAll.cpp, строка 81 · function

```
void CExactOneToAll::AddWindowToHeapAndEdge(const EdgeWindow & WindowToAdd)
```

AST · строки 81–106

```
84 Объявляет — TypeEdgeWindowsHeap::item_type *pItem = new TypeEdgeWindowsHeap::item_type(std::min(WindowToAdd.d0, WindowToAdd.d1) + WindowToAdd.dPseuSrcToSrcDistance, WindowToAdd);
87 Вызывает m_EdgeWindowsHeap.insert( pItem )
88 Вызывает WindowToAdd.pEdge->WindowsList.push_back(Edge::WindowListElement(pItem, WindowToAdd))
91 Записывает в WindowToAdd.pMarkFromEdgeVertex->dGeoDistanceToSrc значение std::min(WindowToAdd.pMarkFromEdgeVertex->dGeoDistanceToSrc, WindowToAdd.d0 + WindowToAdd.dPseuSrcToSrcDistance)
93 Записывает в WindowToAdd.pMarkFromEdgeVertex->dLengthOfWindowEdgeToThisVertex значение 0
94 Если ( WindowToAdd.pMarkFromEdgeVertex->dGeoDistanceToSrc == (WindowToAdd.d0 + WindowToAdd.dPseuSrcToSrcDistance) )
96   Записывает в WindowToAdd.pMarkFromEdgeVertex->pEdgeReportedGeoDist значение WindowToAdd.pEdge
99 Записывает в WindowToAdd.pEdge->GetAnotherVertex( WindowToAdd.dwMarkFromEdgeVertexIdx )->dGeoDistanceToSrc значение std::min(WindowToAdd.pEdge->GetAnotherVertex(WindowToAdd.dwMarkFromEdgeVertexIdx)->dGeoDistanceToSrc, WindowToAdd.d1 + WindowToAdd.dPseuSrcToSrcDistance)
101 Записывает в WindowToAdd.pEdge->GetAnotherVertex( WindowToAdd.dwMarkFromEdgeVertexIdx )->dLengthOfWindowEdgeToThisVertex значение 0
102 Если ( WindowToAdd.pEdge->GetAnotherVertex( WindowToAdd.dwMarkFromEdgeVertexIdx )->dGeoDistanceToSrc == (WindowToAdd.d1 + WindowToAdd.dPseuSrcToSrcDistance) )
104   Записывает в WindowToAdd.pEdge->GetAnotherVertex( WindowToAdd.dwMarkFromEdgeVertexIdx )->pEdgeReportedGeoDist значение WindowToAdd.pEdge
```

<a id="sym-178908"></a>

## CExactOneToAll::CutHeapTopData

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/ExactOneToAll.cpp, строка 109 · function

```
void CExactOneToAll::CutHeapTopData(EdgeWindow & EdgeWindowOut)
```

AST · строки 109–123

```
111 Объявляет — TypeEdgeWindowsHeap::item_type *pItem = m_EdgeWindowsHeap.cutTop() ;
113 Цикл — for (size_t i = 0; i < pItem->m_data.pEdge->WindowsList.size(); ++i)
114   Если ( pItem->m_data.pEdge->WindowsList[i].pHeapItem == pItem )
116     Записывает в pItem->m_data.pEdge->WindowsList[i].pHeapItem значение nullptr
117     Выходит из ближайшего цикла или switch — break ;
120 Записывает в EdgeWindowOut значение pItem->m_data
122 Операция — delete pItem
```

<a id="sym-178909"></a>

## CExactOneToAll::Run

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/ExactOneToAll.cpp, строка 125 · function

```
void CExactOneToAll::Run()
```

Передаёт управление InternalRun без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает InternalRun()
```

<a id="sym-178910"></a>

## CExactOneToAll::InternalRun

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/ExactOneToAll.cpp, строка 130 · function

```
void CExactOneToAll::InternalRun()
```

AST · строки 130–595

```
132 Объявляет — DVector2 w0, w1, w2, e0, e1, e2 ;
133 Объявляет — uint32_t dwFacePropagateTo, dwThirdPtIdxOnFacePropagateTo, dwEdgeIdxPropagateTo0, dwEdgeIdxPropagateTo1, dwPtE1Idx ;
134 Объявляет — Face *pFacePropageteTo ;
135 Объявляет — Edge *pEdge0, *pEdge1 ;
136 Объявляет — Vertex *pThridPtOnFacePropagateTo, *pPtE1 ;
137 Объявляет — DVector2 w0_to_e0_e2, w0_to_e1_e2, w1_to_e0_e2, w1_to_e1_e2 ;
138 Объявляет — bool bW2W0OnE0E2, bW2W0OnE1E2, bW2W1OnE0E2, bW2W1OnE1E2 ;
141 Цикл с условием — while ( !m_EdgeWindowsHeap.empty() )
143   Записывает в tmpWindow0.dwEdgeIdx значение FLAG_INVALIDDWORD
145   Вызывает CutHeapTopData( WindowToBePropagated )
147   Если ( !WindowToBePropagated.pEdge->pAdjFace0 || !WindowToBePropagated.pEdge->pAdjFace1 )
150     Переходит к следующей итерации — continue ;
153   Если ( fabs(WindowToBePropagated.b0 - WindowToBePropagated.b1) <= FLT_EPSILON )
156     Переходит к следующей итерации — continue ;
161   Записывает в dwFacePropagateTo значение WindowToBePropagated.pEdge->GetAnotherFaceIdx( WindowToBePropagated.dwFaceIdxPropagatedFrom )
162   Записывает в pFacePropageteTo значение &m_FaceList[dwFacePropagateTo]
164   Вызывает pFacePropageteTo->GetOtherTwoEdges( WindowToBePropagated.dwEdgeIdx, &pEdge0, &pEdge1 )
165   Вызывает pFacePropageteTo->GetOtherTwoEdgesIdx( WindowToBePropagated.dwEdgeIdx, dwEdgeIdxPropagateTo0, dwEdgeIdxPropagateTo1 )
166   Если ( !pEdge0->HasVertexIdx(WindowToBePropagated.dwMarkFromEdgeVertexIdx) )
168     Вызывает std::swap( pEdge0, pEdge1 )
169     Вызывает std::swap(dwEdgeIdxPropagateTo0, dwEdgeIdxPropagateTo1)
172   Записывает в dwThirdPtIdxOnFacePropagateTo значение pEdge0->GetAnotherVertexIdx( WindowToBePropagated.dwMarkFromEdgeVertexIdx )
173   Записывает в pThridPtOnFacePropagateTo значение &m_VertexList[dwThirdPtIdxOnFacePropagateTo]
175   Записывает в dwPtE1Idx значение WindowToBePropagated.pEdge->GetAnotherVertexIdx( WindowToBePropagated.dwMarkFromEdgeVertexIdx )
176   Записывает в pPtE1 значение &m_VertexList[dwPtE1Idx]
178   Записывает в w0.x значение WindowToBePropagated.b0
179   Записывает в w0.y значение 0
180   Записывает в w1.x значение WindowToBePropagated.b1
181   Записывает в w1.y значение 0
187   Записывает в w2 значение WindowToBePropagated.dv2Src
189   Записывает в e0.x значение e0.y = 0
190   Записывает в e1.x значение WindowToBePropagated.pEdge->dEdgeLength
191   Записывает в e1.y значение 0
192   Если ( w1.x > e1.x )
194     Записывает в w1.x значение e1.x
196   Вызывает ParameterizePt3ToPt2( *WindowToBePropagated.pMarkFromEdgeVertex, *pPtE1, *pThridPtOnFacePropagateTo, e2 )
199   Записывает в e2.y значение -e2.y
201   Вызывает GetCommonPointOf2Lines( e0, e2, w2, w0, w0_to_e0_e2, bW2W0OnE0E2 )
202   Если ( w0_to_e0_e2.x == FLT_MAX && fabs(w0.x-e0.x) < FLT_EPSILON )
204     Записывает в bW2W0OnE0E2 значение true
205     Записывает в w0_to_e0_e2 значение e0
208   Вызывает GetCommonPointOf2Lines( e1, e2, w2, w0, w0_to_e1_e2, bW2W0OnE1E2 )
209   Вызывает GetCommonPointOf2Lines( e0, e2, w2, w1, w1_to_e0_e2, bW2W1OnE0E2 )
211   Вызывает GetCommonPointOf2Lines( e1, e2, w2, w1, w1_to_e1_e2, bW2W1OnE1E2 )
212   Если ( w1_to_e1_e2.x == FLT_MAX && fabs(e1.x - w1.x) < FLT_EPSILON )
214     Записывает в bW2W1OnE1E2 значение true
215     Записывает в w1_to_e1_e2 значение e1
219   Если ( bW2W0OnE0E2 && bW2W1OnE1E2 && !bW2W1OnE0E2 && !bW2W0OnE1E2 )
222     Если ( (tmpWindow0.b1 = sqrt( SquredD2Dist( w0_to_e0_e2, e2 ) )) > FLT_EPSILON )
224       Если ( w0.x == e0.x )
225         Записывает в tmpWindow0.b1 значение pEdge0->dEdgeLength
227       Вызывает tmpWindow0.SetPseuSrcVertexIdx( m_VertexList, WindowToBePropagated.dwPseuSrcVertexIdx )
228       Вызывает tmpWindow0.SetEdgeIdx( m_EdgeList, dwEdgeIdxPropagateTo0 )
229       Записывает в tmpWindow0.dPseuSrcToSrcDistance значение WindowToBePropagated.dPseuSrcToSrcDistance
230       Вызывает tmpWindow0.SetFaceIdxPropagatedFrom( m_FaceList, dwFacePropagateTo )
231       Записывает в tmpWindow0.b0 значение 0
232       Записывает в tmpWindow0.d0 значение sqrt( SquredD2Dist( w2, e2) )
233       Если ( w0.x == e0.x )
235         Записывает в tmpWindow0.d1 значение sqrt( SquredD2Dist( e0, w2 ) )
236       Иначе
238         Записывает в tmpWindow0.d1 значение sqrt( SquredD2Dist( w0_to_e0_e2, w2 ) )
240       Вызывает ParameterizePt2ToPt2( e2, e0, w2, tmpWindow0.dv2Src )
241       Вызывает tmpWindow0.SetMarkFromEdgeVertexIdx( m_VertexList, dwThirdPtIdxOnFacePropagateTo )
243       Записывает в tmpWindow0.ksi значение WindowToBePropagated.ksi
244       Записывает в tmpWindow0.pEdgePropagatedFrom значение WindowToBePropagated.pEdge
246       Если ( tmpWindow0.b1 - tmpWindow0.b0 > FLT_EPSILON )
248         Вызывает ProcessNewWindow( &tmpWindow0 )
253     Если ( (tmpWindow0.b1 = sqrt( SquredD2Dist( w1_to_e1_e2, e2 ) )) > FLT_EPSILON )
255       Если ( w1.x == e1.x )
256         Записывает в tmpWindow0.b1 значение pEdge1->dEdgeLength
258       Вызывает tmpWindow0.SetPseuSrcVertexIdx( m_VertexList, WindowToBePropagated.dwPseuSrcVertexIdx )
259       Вызывает tmpWindow0.SetEdgeIdx( m_EdgeList, dwEdgeIdxPropagateTo1 )
260       Записывает в tmpWindow0.dPseuSrcToSrcDistance значение WindowToBePropagated.dPseuSrcToSrcDistance
261       Вызывает tmpWindow0.SetFaceIdxPropagatedFrom( m_FaceList, dwFacePropagateTo )
262       Записывает в tmpWindow0.b0 значение 0
263       Записывает в tmpWindow0.d0 значение sqrt( SquredD2Dist( w2, e2) )
264       Если ( w1.x == e1.x )
266         Записывает в tmpWindow0.d1 значение sqrt( SquredD2Dist( e1, w2 ) )
267       Иначе
269         Записывает в tmpWindow0.d1 значение sqrt( SquredD2Dist( w1_to_e1_e2, w2 ) )
271       Вызывает ParameterizePt2ToPt2( e2, e1, w2, tmpWindow0.dv2Src )
272       Вызывает tmpWindow0.SetMarkFromEdgeVertexIdx( m_VertexList, dwThirdPtIdxOnFacePropagateTo )
274       Записывает в tmpWindow0.ksi значение WindowToBePropagated.ksi
275       Записывает в tmpWindow0.pEdgePropagatedFrom значение WindowToBePropagated.pEdge
277       Если ( tmpWindow0.b1 - tmpWindow0.b0 > FLT_EPSILON )
279         Вызывает ProcessNewWindow( &tmpWindow0 )
282   Иначе
285     Если ( bW2W0OnE1E2 && bW2W1OnE1E2 )
287       Вызывает tmpWindow0.SetPseuSrcVertexIdx( m_VertexList, WindowToBePropagated.dwPseuSrcVertexIdx )
288       Вызывает tmpWindow0.SetEdgeIdx( m_EdgeList, dwEdgeIdxPropagateTo1 )
289       Вызывает tmpWindow0.SetFaceIdxPropagatedFrom( m_FaceList, dwFacePropagateTo )
290       Записывает в tmpWindow0.dPseuSrcToSrcDistance значение WindowToBePropagated.dPseuSrcToSrcDistance
291       Записывает в tmpWindow0.b0 значение sqrt( SquredD2Dist( w0_to_e1_e2, e2 ) )
292       Если ( tmpWindow0.b0 < FLT_EPSILON )
294         Записывает в tmpWindow0.b0 значение 0
296       Если ( w1.x == e1.x )
298         Записывает в tmpWindow0.b1 значение pEdge1->dEdgeLength
299         Записывает в tmpWindow0.d1 значение sqrt( SquredD2Dist( e1, w2 ) )
300       Иначе
302         Записывает в tmpWindow0.b1 значение sqrt( SquredD2Dist( w1_to_e1_e2, e2 ) )
303         Записывает в tmpWindow0.d1 значение sqrt( SquredD2Dist( w1_to_e1_e2, w2 ) )
305       Вызывает ParameterizePt2ToPt2( e2, e1, w2, tmpWindow0.dv2Src )
306       Записывает в tmpWindow0.d0 значение sqrt( SquredD2Dist( w0_to_e1_e2, w2 ) )
307       Вызывает tmpWindow0.SetMarkFromEdgeVertexIdx( m_VertexList, dwThirdPtIdxOnFacePropagateTo )
309       Записывает в tmpWindow0.ksi значение WindowToBePropagated.ksi
310       Записывает в tmpWindow0.pEdgePropagatedFrom значение WindowToBePropagated.pEdge
312       Если ( tmpWindow0.b1 - tmpWindow0.b0 > FLT_EPSILON )
314         Вызывает ProcessNewWindow( &tmpWindow0 )
317       Если ( w0.x == e0.x && WindowToBePropagated.pMarkFromEdgeVertex->IsSaddleBoundary() )
319         Вызывает tmpWindow0.SetPseuSrcVertexIdx( m_VertexList, WindowToBePropagated.dwMarkFromEdgeVertexIdx )
320         Вызывает tmpWindow0.SetEdgeIdx( m_EdgeList, dwEdgeIdxPropagateTo1 )
321         Записывает в tmpWindow0.dPseuSrcToSrcDistance значение WindowToBePropagated.dPseuSrcToSrcDistance + WindowToBePropagated.d0
322         Вызывает tmpWindow0.SetFaceIdxPropagatedFrom( m_FaceList, dwFacePropagateTo )
323         Записывает в tmpWindow0.b0 значение 0
324         Записывает в tmpWindow0.b1 значение sqrt( SquredD2Dist( w0_to_e1_e2, e2 ) )
325         Записывает в tmpWindow0.d0 значение pEdge0->dEdgeLength
326         Записывает в tmpWindow0.d1 значение sqrt( SquredD2Dist( w0_to_e1_e2, e0 ) )
327         Вызывает tmpWindow0.SetMarkFromEdgeVertexIdx( m_VertexList, dwThirdPtIdxOnFacePropagateTo )
329         Вызывает ParameterizePt3ToPt2( *pThridPtOnFacePropagateTo, *pPtE1, *WindowToBePropagated.pMarkFromEdgeVertex, tmpWindow0.dv2Src )
331         Записывает в tmpWindow0.ksi значение WindowToBePropagated.ksi
332         Записывает в tmpWindow0.pEdgePropagatedFrom значение WindowToBePropagated.pEdge
334         Если ( tmpWindow0.b1 - tmpWindow0.b0 > FLT_EPSILON )
336           Вызывает ProcessNewWindow( &tmpWindow0 )
340         Если ( !pThridPtOnFacePropagateTo->bShadowBoundary && !pEdge0->IsBoundary() )
342           Записывает в pThridPtOnFacePropagateTo->bShadowBoundary значение true
344           Объявляет — Edge *pBridgeEdge = pEdge0 ;
345           Объявляет — Face *pShadowFace = pBridgeEdge->GetAnotherFace( dwFacePropagateTo ) ;
346           Объявляет — uint32_t dwShadowFace = pBridgeEdge->GetAnotherFaceIdx( dwFacePropagateTo ) ;
347           Объявляет — Edge *pShadowEdge = pShadowFace->GetOpposingEdge( WindowToBePropagated.dwMarkFromEdgeVertexIdx ) ;
348           Объявляет — uint32_t dwShadowEdge = pShadowFace->GetOpposingEdgeIdx( WindowToBePropagated.dwMarkFromEdgeVertexIdx ) ;
350           Объявляет — uint32_t dwThisShadowVertex = dwThirdPtIdxOnFacePropagateTo ;
351           Объявляет — Vertex *pNextShadowVertex = pShadowEdge->GetAnotherVertex( dwThirdPtIdxOnFacePropagateTo ) ;
353           Объявляет — std::vector<uint32_t> shadowEdges;
354           Объявляет — std::vector<uint32_t> shadowFaces;
355           Цикл — for (;;)
357             Вызывает shadowEdges.push_back(dwShadowEdge)
358             Вызывает shadowFaces.push_back(dwShadowFace)
360             Если ( pNextShadowVertex == pThridPtOnFacePropagateTo || pNextShadowVertex->bShadowBoundary /*|| pBridgeEdge->IsBoundary()*/ )
364               Выходит из ближайшего цикла или switch — break ;
366             Записывает в pBridgeEdge значение pShadowFace->GetOpposingEdge( dwThisShadowVertex )
367             Если ( pBridgeEdge->IsBoundary() )
368               Выходит из ближайшего цикла или switch — break ;
370             Записывает в dwThisShadowVertex значение pShadowEdge->GetAnotherVertexIdx( dwThisShadowVertex )
371             Записывает в pShadowFace значение pBridgeEdge->GetAnotherFace( pShadowFace )
372             Записывает в dwShadowFace значение pBridgeEdge->GetAnotherFaceIdx( dwShadowFace )
373             Записывает в pShadowEdge значение pShadowFace->GetOpposingEdge( WindowToBePropagated.dwMarkFromEdgeVertexIdx )
374             Записывает в dwShadowEdge значение pShadowFace->GetOpposingEdgeIdx( WindowToBePropagated.dwMarkFromEdgeVertexIdx )
375             Записывает в pNextShadowVertex значение pShadowEdge->GetAnotherVertex( dwThisShadowVertex )
378           Если ( pNextShadowVertex != pThridPtOnFacePropagateTo && (pNextShadowVertex->bShadowBoundary || pBridgeEdge->IsBoundary()) )
382             Цикл — for (size_t v = 0; v < shadowEdges.size(); ++v)
386               Вызывает tmpWindow0.SetEdgeIdx( m_EdgeList, shadowEdges[v] )
387               Вызывает tmpWindow0.SetFaceIdxPropagatedFrom( m_FaceList, shadowFaces[v] )
388               Вызывает tmpWindow0.SetMarkFromEdgeVertexIdx( m_VertexList, tmpWindow0.pEdge->dwVertexIdx0 )
389               Вызывает tmpWindow0.SetPseuSrcVertexIdx( m_VertexList, WindowToBePropagated.dwMarkFromEdgeVertexIdx )
390               Записывает в tmpWindow0.b0 значение 0
391               Записывает в tmpWindow0.b1 значение tmpWindow0.pEdge->dEdgeLength
392               Записывает в tmpWindow0.d0 значение sqrt( SquredD3Dist(*tmpWindow0.pEdge->pVertex0, *WindowToBePropagated.pMarkFromEdgeVertex) )
393               Записывает в tmpWindow0.d1 значение sqrt( SquredD3Dist(*tmpWindow0.pEdge->pVertex1, *WindowToBePropagated.pMarkFromEdgeVertex) )
394               Записывает в tmpWindow0.dPseuSrcToSrcDistance значение WindowToBePropagated.dPseuSrcToSrcDistance + WindowToBePropagated.d0
395               Вызывает ParameterizePt3ToPt2( *tmpWindow0.pEdge->pVertex0, *tmpWindow0.pEdge->pVertex1, *tmpWindow0.pPseuSrcVertex, tmpWindow0.dv2Src )
396               Записывает в tmpWindow0.pEdgePropagatedFrom значение WindowToBePropagated.pEdge
397               Записывает в tmpWindow0.ksi значение WindowToBePropagated.ksi
399               Если ( tmpWindow0.b1 - tmpWindow0.b0 > FLT_EPSILON )
401                 Вызывает ProcessNewWindow( &tmpWindow0 )
410     Иначе
413       Если ( bW2W0OnE0E2 && bW2W1OnE0E2 )
415         Вызывает tmpWindow0.SetPseuSrcVertexIdx( m_VertexList, WindowToBePropagated.dwPseuSrcVertexIdx )
416         Вызывает tmpWindow0.SetEdgeIdx( m_EdgeList, dwEdgeIdxPropagateTo0 )
417         Вызывает tmpWindow0.SetFaceIdxPropagatedFrom( m_FaceList, dwFacePropagateTo )
418         Записывает в tmpWindow0.dPseuSrcToSrcDistance значение WindowToBePropagated.dPseuSrcToSrcDistance
419         Записывает в tmpWindow0.b0 значение sqrt( SquredD2Dist( w1_to_e0_e2, e2 ) )
420         Если ( tmpWindow0.b0 < FLT_EPSILON )
422           Записывает в tmpWindow0.b0 значение 0
424         Если ( w0.x == e0.x )
426           Записывает в tmpWindow0.b1 значение pEdge0->dEdgeLength
427           Записывает в tmpWindow0.d1 значение sqrt( SquredD2Dist( e0, w2 ) )
428         Иначе
430           Записывает в tmpWindow0.b1 значение sqrt( SquredD2Dist( w0_to_e0_e2, e2 ) )
431           Записывает в tmpWindow0.d1 значение sqrt( SquredD2Dist( w0_to_e0_e2, w2 ) )
433         Вызывает ParameterizePt2ToPt2( e2, e0, w2, tmpWindow0.dv2Src )
434         Записывает в tmpWindow0.d0 значение sqrt( SquredD2Dist( w1_to_e0_e2, w2 ) )
435         Вызывает tmpWindow0.SetMarkFromEdgeVertexIdx( m_VertexList, dwThirdPtIdxOnFacePropagateTo )
437         Записывает в tmpWindow0.ksi значение WindowToBePropagated.ksi
438         Записывает в tmpWindow0.pEdgePropagatedFrom значение WindowToBePropagated.pEdge
440         Если ( tmpWindow0.b1 - tmpWindow0.b0 > FLT_EPSILON )
442           Вызывает ProcessNewWindow( &tmpWindow0 )
445         Если ( w1.x == e1.x && pPtE1->IsSaddleBoundary() )
447           Вызывает tmpWindow0.SetPseuSrcVertexIdx( m_VertexList, dwPtE1Idx )
448           Вызывает tmpWindow0.SetEdgeIdx( m_EdgeList, dwEdgeIdxPropagateTo0 )
449           Вызывает tmpWindow0.SetFaceIdxPropagatedFrom( m_FaceList, dwFacePropagateTo )
450           Записывает в tmpWindow0.dPseuSrcToSrcDistance значение WindowToBePropagated.dPseuSrcToSrcDistance + WindowToBePropagated.d1
451           Записывает в tmpWindow0.b0 значение 0
452           Записывает в tmpWindow0.b1 значение sqrt( SquredD2Dist( w1_to_e0_e2, e2 ) )
453           Записывает в tmpWindow0.d0 значение pEdge1->dEdgeLength
454           Записывает в tmpWindow0.d1 значение sqrt( SquredD2Dist( w1_to_e0_e2, e1 ) )
455           Вызывает tmpWindow0.SetMarkFromEdgeVertexIdx( m_VertexList, dwThirdPtIdxOnFacePropagateTo )
456           Вызывает ParameterizePt3ToPt2( *pThridPtOnFacePropagateTo, *WindowToBePropagated.pMarkFromEdgeVertex, *pPtE1, tmpWindow0.dv2Src )
458           Записывает в tmpWindow0.ksi значение WindowToBePropagated.ksi
459           Записывает в tmpWindow0.pEdgePropagatedFrom значение WindowToBePropagated.pEdge
461           Если ( tmpWindow0.b1 - tmpWindow0.b0 > FLT_EPSILON )
463             Вызывает ProcessNewWindow( &tmpWindow0 )
467           Если ( !pThridPtOnFacePropagateTo->bShadowBoundary && !pEdge1->IsBoundary() )
469             Записывает в pThridPtOnFacePropagateTo->bShadowBoundary значение true
471             Объявляет — Edge *pBridgeEdge = pEdge1 ;
472             Объявляет — Face *pShadowFace = pBridgeEdge->GetAnotherFace( dwFacePropagateTo ) ;
473             Объявляет — uint32_t dwShadowFace = pBridgeEdge->GetAnotherFaceIdx( dwFacePropagateTo ) ;
474             Объявляет — uint32_t dwE1 = WindowToBePropagated.pEdge->GetAnotherVertexIdx(WindowToBePropagated.dwMarkFromEdgeVertexIdx) ;
475             Объявляет — Edge *pShadowEdge = pShadowFace->GetOpposingEdge( dwE1 ) ;
476             Объявляет — uint32_t dwShadowEdge = pShadowFace->GetOpposingEdgeIdx( dwE1 ) ;
478             Объявляет — uint32_t dwThisShadowVertex = dwThirdPtIdxOnFacePropagateTo ;
479             Объявляет — Vertex *pNextShadowVertex = pShadowEdge->GetAnotherVertex( dwThirdPtIdxOnFacePropagateTo ) ;
481             Объявляет — std::vector<uint32_t> shadowEdges;
482             Объявляет — std::vector<uint32_t> shadowFaces;
483             Цикл — for (;;)
485               Вызывает shadowEdges.push_back(dwShadowEdge)
486               Вызывает shadowFaces.push_back(dwShadowFace)
488               Если ( pNextShadowVertex == pThridPtOnFacePropagateTo || pNextShadowVertex->bShadowBoundary /*|| pBridgeEdge->IsBoundary()*/ )
492                 Выходит из ближайшего цикла или switch — break ;
494               Записывает в pBridgeEdge значение pShadowFace->GetOpposingEdge( dwThisShadowVertex )
495               Если ( pBridgeEdge->IsBoundary() )
496                 Выходит из ближайшего цикла или switch — break ;
498               Записывает в dwThisShadowVertex значение pShadowEdge->GetAnotherVertexIdx( dwThisShadowVertex )
499               Записывает в pShadowFace значение pBridgeEdge->GetAnotherFace( pShadowFace )
500               Записывает в dwShadowFace значение pBridgeEdge->GetAnotherFaceIdx( dwShadowFace )
501               Записывает в pShadowEdge значение pShadowFace->GetOpposingEdge( dwE1 )
502               Записывает в dwShadowEdge значение pShadowFace->GetOpposingEdgeIdx( dwE1 )
503               Записывает в pNextShadowVertex значение pShadowEdge->GetAnotherVertex( dwThisShadowVertex )
506             Если ( pNextShadowVertex != pThridPtOnFacePropagateTo && (pNextShadowVertex->bShadowBoundary || pBridgeEdge->IsBoundary()) )
510               Цикл — for (size_t v = 0; v < shadowEdges.size(); ++v)
514                 Вызывает tmpWindow0.SetEdgeIdx( m_EdgeList, shadowEdges[v] )
515                 Вызывает tmpWindow0.SetFaceIdxPropagatedFrom( m_FaceList, shadowFaces[v] )
516                 Вызывает tmpWindow0.SetMarkFromEdgeVertexIdx( m_VertexList, tmpWindow0.pEdge->dwVertexIdx0 )
517                 Вызывает tmpWindow0.SetPseuSrcVertexIdx( m_VertexList, dwE1 )
518                 Записывает в tmpWindow0.b0 значение 0
519                 Записывает в tmpWindow0.b1 значение tmpWindow0.pEdge->dEdgeLength
520                 Записывает в tmpWindow0.d0 значение sqrt( SquredD3Dist(*tmpWindow0.pEdge->pVertex0, m_VertexList[dwE1]) )
521                 Записывает в tmpWindow0.d1 значение sqrt( SquredD3Dist(*tmpWindow0.pEdge->pVertex1, m_VertexList[dwE1]) )
522                 Записывает в tmpWindow0.dPseuSrcToSrcDistance значение WindowToBePropagated.dPseuSrcToSrcDistance + WindowToBePropagated.d1
523                 Вызывает ParameterizePt3ToPt2( *tmpWindow0.pEdge->pVertex0, *tmpWindow0.pEdge->pVertex1, *tmpWindow0.pPseuSrcVertex, tmpWindow0.dv2Src )
524                 Записывает в tmpWindow0.pEdgePropagatedFrom значение WindowToBePropagated.pEdge
525                 Записывает в tmpWindow0.ksi значение WindowToBePropagated.ksi
527                 Если ( tmpWindow0.b1 - tmpWindow0.b0 > FLT_EPSILON )
529                   Вызывает ProcessNewWindow( &tmpWindow0 )
538 Цикл — for (size_t i = 0; i < m_VertexList.size(); ++i)
540   Если ( m_VertexList[i].bUsed )
542     Если ( m_VertexList[i].dGeoDistanceToSrc == FLT_MAX )
544       Цикл — for (size_t j = 0; j < m_VertexList[i].edgesAdj.size(); ++j)
546         Объявляет — Edge *pEdge ;
547         Записывает в pEdge значение m_VertexList[i].edgesAdj[j]
549         Цикл — for (size_t l = 0; l < pEdge->WindowsList.size(); ++l)
551           Объявляет — EdgeWindow &theWindow = pEdge->WindowsList[l].theWindow ;
553           Если ( theWindow.dwMarkFromEdgeVertexIdx == i )
555             Если ( theWindow.b0 < theWindow.pMarkFromEdgeVertex->dLengthOfWindowEdgeToThisVertex )
557               Записывает в theWindow.pMarkFromEdgeVertex->dLengthOfWindowEdgeToThisVertex значение theWindow.b0
558               Записывает в theWindow.pMarkFromEdgeVertex->dGeoDistanceToSrc значение theWindow.d0 + theWindow.dPseuSrcToSrcDistance
559             Иначе
560               Если ( theWindow.b0 == theWindow.pMarkFromEdgeVertex->dLengthOfWindowEdgeToThisVertex )
562                 Записывает в theWindow.pMarkFromEdgeVertex->dGeoDistanceToSrc значение std::min(theWindow.pMarkFromEdgeVertex->dGeoDistanceToSrc, theWindow.d0 + theWindow.dPseuSrcToSrcDistance)
566             Если ( theWindow.pMarkFromEdgeVertex->dGeoDistanceToSrc == (theWindow.d0 + theWindow.dPseuSrcToSrcDistance) )
568               Записывает в theWindow.pMarkFromEdgeVertex->pEdgeReportedGeoDist значение theWindow.pEdge
571           Иначе
573             Объявляет — Vertex *pAnotherPt = &m_VertexList[i] ;
574             Если ( theWindow.b1 > (theWindow.pEdge->dEdgeLength - pAnotherPt->dLengthOfWindowEdgeToThisVertex) )
576               Записывает в pAnotherPt->dLengthOfWindowEdgeToThisVertex значение theWindow.pEdge->dEdgeLength - theWindow.b1
577               Записывает в pAnotherPt->dGeoDistanceToSrc значение theWindow.d1 + theWindow.dPseuSrcToSrcDistance
579             Иначе
579               Если ( theWindow.b1 == (theWindow.pEdge->dEdgeLength - pAnotherPt->dLengthOfWindowEdgeToThisVertex) )
581                 Записывает в pAnotherPt->dGeoDistanceToSrc значение std::min(pAnotherPt->dGeoDistanceToSrc, theWindow.d1 + theWindow.dPseuSrcToSrcDistance)
585             Если ( pAnotherPt->dGeoDistanceToSrc == theWindow.d1 + theWindow.dPseuSrcToSrcDistance )
587               Записывает в pAnotherPt->pEdgeReportedGeoDist значение theWindow.pEdge
```

<a id="sym-178911"></a>

## CExactOneToAll::ProcessNewWindow

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/ExactOneToAll.cpp, строка 597 · function

```
void CExactOneToAll::ProcessNewWindow(EdgeWindow * pNewEdgeWindow)
```

AST · строки 597–774

```
599 Объявляет — std::vector<EdgeWindow> NewWindowsList;
600 Вызывает NewWindowsList.push_back(*pNewEdgeWindow)
602 Объявляет — size_t j = 0;
604 Цикл с условием — while ( j < NewWindowsList.size() )
606   Записывает в pNewEdgeWindow значение &NewWindowsList[j]
608   Объявляет — size_t i;
609   Объявляет — bool bExistingWindowChanged, bNewWindowChanged, bExistingWindowNotAvailable, bNewWindowNotAvailable ;
610   Объявляет — EdgeWindow WindowToBeInserted ;
612   Записывает в bNewWindowNotAvailable значение false
614   Цикл — for ( i = 0; i < pNewEdgeWindow->pEdge->WindowsList.size(); ++i )
616     Объявляет — TypeEdgeWindowsHeap::item_type *pExistingWindowItem ;
618     Записывает в bExistingWindowChanged значение false
619     Записывает в bNewWindowChanged значение false
620     Записывает в bExistingWindowNotAvailable значение false
623     Записывает в pExistingWindowItem значение new TypeEdgeWindowsHeap::item_type( std::min(pNewEdgeWindow->pEdge->WindowsList[i].theWindow.d0, pNewEdgeWindow->pEdge->WindowsList[i].theWindow.d1) + pNewEdgeWindow->pEdge->WindowsList[i].theWindow.dPseuSrcToSrcDistance, pNewEdgeWindow->pEdge->WindowsList[i].theWindow )
631     Вызывает IntersectWindow( &pExistingWindowItem->m_data, pNewEdgeWindow, &bExistingWindowChanged, &bNewWindowChanged, &bExistingWindowNotAvailable, &bNewWindowNotAvailable )
634     Если ( m_NewExistingWindow.b1 - m_NewExistingWindow.b0 > 0 )
635       Записывает в WindowToBeInserted значение m_NewExistingWindow
636     Если ( m_AnotherNewWindow.b1 - m_AnotherNewWindow.b0 > 0 )
638       Вызывает NewWindowsList.push_back(m_AnotherNewWindow)
640       Записывает в pNewEdgeWindow значение &NewWindowsList[j]
643     Объявляет — bool bDontDelete ;
644     Записывает в bDontDelete значение false
648     Если ( bExistingWindowChanged )
651       Если ( pNewEdgeWindow->pEdge->WindowsList[i].pHeapItem )
654         Объявляет — TypeEdgeWindowsHeap::item_type *pHeapItem = pNewEdgeWindow->pEdge->WindowsList[i].pHeapItem ;
656         Вызывает m_EdgeWindowsHeap.remove( pHeapItem )
657         Операция — delete pHeapItem
661         Если ( !bExistingWindowNotAvailable )
663           Записывает в pNewEdgeWindow->pEdge->WindowsList[i].theWindow значение pExistingWindowItem->m_data
664           Записывает в pExistingWindowItem->m_weight значение std::min(pExistingWindowItem->m_data.d0, pExistingWindowItem->m_data.d1) + pExistingWindowItem->m_data.dPseuSrcToSrcDistance
665           Вызывает m_EdgeWindowsHeap.insert( pExistingWindowItem )
666           Записывает в pNewEdgeWindow->pEdge->WindowsList[i].pHeapItem значение pExistingWindowItem
667           Записывает в bDontDelete значение true
668         Иначе
671           Записывает в pNewEdgeWindow->pEdge->WindowsList[i].pHeapItem значение (TypeEdgeWindowsHeap::item_type*)FLAG_INVALID_SIZE_T
673       Иначе
676         Если ( !bExistingWindowNotAvailable )
678           Записывает в pNewEdgeWindow->pEdge->WindowsList[i].theWindow значение pExistingWindowItem->m_data
679         Иначе
680           Записывает в pNewEdgeWindow->pEdge->WindowsList[i].pHeapItem значение (TypeEdgeWindowsHeap::item_type*)FLAG_INVALID_SIZE_T
684     Если ( !bDontDelete )
685       Операция — delete pExistingWindowItem
688     Если ( bNewWindowNotAvailable )
689       Выходит из ближайшего цикла или switch — break ;
692   Записывает в i значение 0
693   Цикл с условием — while ( i < pNewEdgeWindow->pEdge->WindowsList.size() )
696     Если ( (size_t)(pNewEdgeWindow->pEdge->WindowsList[i].pHeapItem) == FLAG_INVALID_SIZE_T )
698       Вызывает pNewEdgeWindow->pEdge->WindowsList.erase(pNewEdgeWindow->pEdge->WindowsList.begin() + i)
700     Иначе
702       Операция — ++i
706   Если ( WindowToBeInserted.b1 - WindowToBeInserted.b0 > 0 )
708     Объявляет — TypeEdgeWindowsHeap::item_type *pNewWindowItem = new TypeEdgeWindowsHeap::item_type(std::min(WindowToBeInserted.d0, WindowToBeInserted.d1)+WindowToBeInserted.dPseuSrcToSrcDistance, WindowToBeInserted);
711     Вызывает m_EdgeWindowsHeap.insert( pNewWindowItem )
713     Вызывает WindowToBeInserted.pEdge->WindowsList.push_back(Edge::WindowListElement(pNewWindowItem, pNewWindowItem->m_data))
716     Если ( WindowToBeInserted.b0 < 0.01 )
718       Если ( (WindowToBeInserted.d0 + WindowToBeInserted.dPseuSrcToSrcDistance) < WindowToBeInserted.pMarkFromEdgeVertex->dGeoDistanceToSrc )
720         Записывает в WindowToBeInserted.pMarkFromEdgeVertex->dGeoDistanceToSrc значение WindowToBeInserted.d0 + WindowToBeInserted.dPseuSrcToSrcDistance
721         Записывает в WindowToBeInserted.pMarkFromEdgeVertex->dLengthOfWindowEdgeToThisVertex значение WindowToBeInserted.b0
722         Записывает в WindowToBeInserted.pMarkFromEdgeVertex->pEdgeReportedGeoDist значение WindowToBeInserted.pEdge
726     Объявляет — Vertex *pAnotherPt = WindowToBeInserted.pEdge->GetAnotherVertex( WindowToBeInserted.dwMarkFromEdgeVertexIdx ) ;
727     Если ( WindowToBeInserted.b1 > (WindowToBeInserted.pEdge->dEdgeLength - 0.01) )
729       Если ( (WindowToBeInserted.d1 + WindowToBeInserted.dPseuSrcToSrcDistance) < pAnotherPt->dGeoDistanceToSrc )
731         Записывает в pAnotherPt->dGeoDistanceToSrc значение WindowToBeInserted.d1 + WindowToBeInserted.dPseuSrcToSrcDistance
732         Записывает в pAnotherPt->dLengthOfWindowEdgeToThisVertex значение WindowToBeInserted.pEdge->dEdgeLength - WindowToBeInserted.b1
733         Записывает в pAnotherPt->pEdgeReportedGeoDist значение WindowToBeInserted.pEdge
740   Если ( !bNewWindowNotAvailable/*pNewEdgeWindow->b0 < pNewEdgeWindow->b1*/ )
742     Объявляет — TypeEdgeWindowsHeap::item_type *pNewWindowItem = new TypeEdgeWindowsHeap::item_type( std::min(pNewEdgeWindow->d0, pNewEdgeWindow->d1)+pNewEdgeWindow->dPseuSrcToSrcDistance, *pNewEdgeWindow );
745     Вызывает m_EdgeWindowsHeap.insert( pNewWindowItem )
747     Вызывает pNewEdgeWindow->pEdge->WindowsList.push_back(Edge::WindowListElement(pNewWindowItem, pNewWindowItem->m_data))
750     Если ( pNewEdgeWindow->b0 < 0.01 )
752       Если ( (pNewEdgeWindow->d0 + pNewEdgeWindow->dPseuSrcToSrcDistance) < pNewEdgeWindow->pMarkFromEdgeVertex->dGeoDistanceToSrc )
754         Записывает в pNewEdgeWindow->pMarkFromEdgeVertex->dGeoDistanceToSrc значение pNewEdgeWindow->d0 + pNewEdgeWindow->dPseuSrcToSrcDistance
755         Записывает в pNewEdgeWindow->pMarkFromEdgeVertex->dLengthOfWindowEdgeToThisVertex значение pNewEdgeWindow->b0
756         Записывает в pNewEdgeWindow->pMarkFromEdgeVertex->pEdgeReportedGeoDist значение pNewEdgeWindow->pEdge
760     Объявляет — Vertex *pAnotherPt = pNewEdgeWindow->pEdge->GetAnotherVertex( pNewEdgeWindow->dwMarkFromEdgeVertexIdx ) ;
761     Если ( pNewEdgeWindow->b1 > (pNewEdgeWindow->pEdge->dEdgeLength - 0.01) )
763       Если ( (pNewEdgeWindow->d1 + pNewEdgeWindow->dPseuSrcToSrcDistance) < pAnotherPt->dGeoDistanceToSrc )
765         Записывает в pAnotherPt->dGeoDistanceToSrc значение pNewEdgeWindow->d1 + pNewEdgeWindow->dPseuSrcToSrcDistance
766         Записывает в pAnotherPt->dLengthOfWindowEdgeToThisVertex значение pNewEdgeWindow->pEdge->dEdgeLength - pNewEdgeWindow->b1
767         Записывает в pAnotherPt->pEdgeReportedGeoDist значение pNewEdgeWindow->pEdge
772   Операция — ++j
```

<a id="sym-178912"></a>

## CExactOneToAll::IntersectWindow

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/ExactOneToAll.cpp, строка 777 · function

```
void CExactOneToAll::IntersectWindow(EdgeWindow * pExistingWindow,EdgeWindow * pNewWindow,bool * pExistingWindowChanged,bool * pNewWindowChanged,bool * pExistingWindowNotAvailable,bool * pNewWindowNotAvailable)
```

AST · строки 777–1066

```
784 Вызывает memset( &m_NewExistingWindow, 0, sizeof(EdgeWindow) )
785 Вызывает memset( &m_AnotherNewWindow, 0, sizeof(EdgeWindow) )
787 Если ( pNewWindow->b1 <= pNewWindow->b0 )
788   Завершает вызов без значения
791 Записывает в *pExistingWindowChanged значение false
792 Записывает в *pNewWindowChanged значение false
793 Записывает в *pExistingWindowNotAvailable значение false
794 Записывает в *pNewWindowNotAvailable значение false
801 Если ( pExistingWindow->dwMarkFromEdgeVertexIdx != pNewWindow->dwMarkFromEdgeVertexIdx )
803   Записывает в pNewWindow->dwMarkFromEdgeVertexIdx значение pExistingWindow->dwMarkFromEdgeVertexIdx
804   Записывает в pNewWindow->pMarkFromEdgeVertex значение pExistingWindow->pMarkFromEdgeVertex
805   Вызывает std::swap(pNewWindow->d0, pNewWindow->d1)
806   Вызывает std::swap(pNewWindow->b0, pNewWindow->b1)
807   Записывает в pNewWindow->b0 значение std::max<double>(pNewWindow->pEdge->dEdgeLength - pNewWindow->b0, 0)
808   Если ( pNewWindow->b0 < FLT_EPSILON )
810     Записывает в pNewWindow->b0 значение 0
812   Записывает в pNewWindow->b1 значение pNewWindow->pEdge->dEdgeLength - pNewWindow->b1
813   Записывает в pNewWindow->dv2Src.x значение pNewWindow->pEdge->dEdgeLength - pNewWindow->dv2Src.x
816 Объявляет — double a = std::min(std::min(std::min(pExistingWindow->b0, pExistingWindow->b1), pNewWindow->b0), pNewWindow->b1);
817 Объявляет — double b = std::max(std::max(std::max(pExistingWindow->b0, pExistingWindow->b1), pNewWindow->b0), pNewWindow->b1);
820 Объявляет — double IntersectionLength = (pExistingWindow->b1 - pExistingWindow->b0 + pNewWindow->b1 - pNewWindow->b0) - (b - a) ;
825 Если ( IntersectionLength <= 0 )
827   Завершает вызов без значения
831 Объявляет — DVector2 ExistingWindowSrc ;
832 Объявляет — DVector2 NewWindowSrc ;
834 Записывает в ExistingWindowSrc значение pExistingWindow->dv2Src
835 Записывает в NewWindowSrc значение pNewWindow->dv2Src
838 Если ( SquredD2Dist(ExistingWindowSrc, NewWindowSrc) < FLT_EPSILON && fabs(pExistingWindow->b0-pNewWindow->b0) < FLT_EPSILON && fabs(pExistingWindow->b1-pNewWindow->b1) < FLT_EPSILON && fabs(pExistingWindow->dPseuSrcToSrcDistance-pNewWindow->dPseuSrcToSrcDistance) < FLT_EPSILON )
843   Записывает в *pNewWindowChanged значение true
844   Записывает в *pNewWindowNotAvailable значение true
846   Завершает вызов без значения
849 Объявляет — const double dErrorOverlapLength = 0.00001 ;
852 Если ( pNewWindow->b0 > pExistingWindow->b0 && pNewWindow->b1 < pExistingWindow->b1 )
854   Если ( pNewWindow->b0 - pExistingWindow->b0 > dErrorOverlapLength )
856     Записывает в m_NewExistingWindow.b0 значение pExistingWindow->b0
857     Записывает в m_NewExistingWindow.b1 значение pNewWindow->b0
858     Записывает в m_NewExistingWindow.dv2Src значение pExistingWindow->dv2Src
859     Записывает в m_NewExistingWindow.d0 значение pExistingWindow->d0
860     Вызывает m_NewExistingWindow.SetEdgeIdx( m_EdgeList, pExistingWindow->dwEdgeIdx )
861     Вызывает m_NewExistingWindow.SetFaceIdxPropagatedFrom( m_FaceList, pExistingWindow->dwFaceIdxPropagatedFrom )
862     Вызывает m_NewExistingWindow.SetMarkFromEdgeVertexIdx( m_VertexList, pExistingWindow->dwMarkFromEdgeVertexIdx )
863     Вызывает m_NewExistingWindow.SetPseuSrcVertexIdx( m_VertexList, pExistingWindow->dwPseuSrcVertexIdx )
864     Записывает в m_NewExistingWindow.d1 значение sqrt( SquredD2Dist( DVector2(m_NewExistingWindow.b1, 0), m_NewExistingWindow.dv2Src ) )
865     Записывает в m_NewExistingWindow.dPseuSrcToSrcDistance значение pExistingWindow->dPseuSrcToSrcDistance
867     Записывает в m_NewExistingWindow.ksi значение pExistingWindow->ksi
868     Записывает в m_NewExistingWindow.pEdgePropagatedFrom значение pExistingWindow->pEdgePropagatedFrom
870     Записывает в pExistingWindow->b0 значение pNewWindow->b0
871     Записывает в pExistingWindow->d0 значение sqrt( SquredD2Dist( DVector2(pExistingWindow->b0, 0), ExistingWindowSrc ) )
873     Записывает в *pExistingWindowChanged значение true
874   Иначе
876     Записывает в pExistingWindow->b0 значение pNewWindow->b0
877     Записывает в pExistingWindow->d0 значение sqrt( SquredD2Dist( DVector2(pExistingWindow->b0, 0), ExistingWindowSrc ) )
879     Записывает в *pExistingWindowChanged значение true
884 Если ( pExistingWindow->b0 > pNewWindow->b0 && pExistingWindow->b1 < pNewWindow->b1 )
886   Если ( pExistingWindow->b0 - pNewWindow->b0 > dErrorOverlapLength )
888     Записывает в m_AnotherNewWindow.b0 значение pNewWindow->b0
889     Записывает в m_AnotherNewWindow.b1 значение pExistingWindow->b0
890     Записывает в m_AnotherNewWindow.dv2Src значение pNewWindow->dv2Src
891     Записывает в m_AnotherNewWindow.d0 значение pNewWindow->d0
892     Вызывает m_AnotherNewWindow.SetEdgeIdx( m_EdgeList, pNewWindow->dwEdgeIdx )
893     Вызывает m_AnotherNewWindow.SetFaceIdxPropagatedFrom( m_FaceList, pNewWindow->dwFaceIdxPropagatedFrom )
894     Вызывает m_AnotherNewWindow.SetMarkFromEdgeVertexIdx( m_VertexList, pNewWindow->dwMarkFromEdgeVertexIdx )
895     Вызывает m_AnotherNewWindow.SetPseuSrcVertexIdx( m_VertexList, pNewWindow->dwPseuSrcVertexIdx )
896     Записывает в m_AnotherNewWindow.d1 значение sqrt( SquredD2Dist( DVector2(m_AnotherNewWindow.b1, 0), m_AnotherNewWindow.dv2Src ) )
897     Записывает в m_AnotherNewWindow.dPseuSrcToSrcDistance значение pNewWindow->dPseuSrcToSrcDistance
899     Записывает в m_AnotherNewWindow.ksi значение pNewWindow->ksi
900     Записывает в m_AnotherNewWindow.pEdgePropagatedFrom значение pNewWindow->pEdgePropagatedFrom
902     Записывает в pNewWindow->b0 значение pExistingWindow->b0
903     Записывает в pNewWindow->d0 значение sqrt( SquredD2Dist( DVector2(pNewWindow->b0, 0), NewWindowSrc ) )
905     Записывает в *pNewWindowChanged значение true
906   Иначе
908     Записывает в pNewWindow->b0 значение pExistingWindow->b0
909     Записывает в pNewWindow->d0 значение sqrt( SquredD2Dist( DVector2(pNewWindow->b0, 0), NewWindowSrc ) )
911     Записывает в *pNewWindowChanged значение true
919 Объявляет — double IntersectionStart ;
920 Объявляет — bool bStartFromNewWindowB0 = false ;
923 Если ( pNewWindow->b0 > pExistingWindow->b0 && pNewWindow->b0 < pExistingWindow->b1 )
925   Записывает в IntersectionStart значение pNewWindow->b0
926   Записывает в bStartFromNewWindowB0 значение true
927 Иначе
930   Если ( pExistingWindow->b0 > pNewWindow->b0 && pExistingWindow->b0 < pNewWindow->b1 )
932     Записывает в IntersectionStart значение pExistingWindow->b0
933     Записывает в bStartFromNewWindowB0 значение false
934   Иначе
938     Записывает в IntersectionStart значение pNewWindow->b0
939     Записывает в bStartFromNewWindowB0 значение true
941     Если ( pNewWindow->b1 < pExistingWindow->b1 )
943       Записывает в IntersectionStart значение pExistingWindow->b0
944       Записывает в bStartFromNewWindowB0 значение false
949 Если ( IntersectionLength > 0 && IntersectionLength <= dErrorOverlapLength/*0*/ )
952   Если ( bStartFromNewWindowB0 )
954     Обновляет pNewWindow->b0 операцией += с IntersectionLength
955     Записывает в pNewWindow->d0 значение sqrt( SquredD2Dist( DVector2(pNewWindow->b0, 0), NewWindowSrc) )
957     Если ( pNewWindow->b0 >= pNewWindow->b1 )
959       Записывает в *pNewWindowNotAvailable значение true
962     Записывает в *pNewWindowChanged значение true
963     Завершает вызов без значения
964   Иначе
966     Обновляет pNewWindow->b1 операцией -= с IntersectionLength
967     Записывает в pNewWindow->d1 значение sqrt( SquredD2Dist( DVector2(pNewWindow->b1, 0), NewWindowSrc) )
969     Если ( pNewWindow->b0 >= pNewWindow->b1 )
971       Записывает в *pNewWindowNotAvailable значение true
974     Записывает в *pNewWindowChanged значение true
975     Завершает вызов без значения
979 Объявляет — bool bNoSolution = false ;
981 Записывает в bNoSolution значение true
983 Если ( bNoSolution )
986   Если ( (sqrt(SquredD2Dist( DVector2(IntersectionStart+IntersectionLength/2, 0), NewWindowSrc )) + pNewWindow->dPseuSrcToSrcDistance) > (sqrt(SquredD2Dist( DVector2(IntersectionStart+IntersectionLength/2, 0), ExistingWindowSrc )) + pExistingWindow->dPseuSrcToSrcDistance) )
989     Если ( pNewWindow->b0 == pExistingWindow->b0 && pNewWindow->b1 == pExistingWindow->b1 )
991       Записывает в *pNewWindowNotAvailable значение true
992       Записывает в *pNewWindowChanged значение true
994       Завершает вызов без значения
997     Если ( !bStartFromNewWindowB0 )
999       Обновляет pNewWindow->b1 операцией -= с IntersectionLength
1000       Если ( pNewWindow->b1 <= pNewWindow->b0 )
1003         Записывает в *pNewWindowNotAvailable значение true
1004         Записывает в *pNewWindowChanged значение true
1006         Завершает вызов без значения
1007       Иначе
1009         Записывает в pNewWindow->d1 значение sqrt( SquredD2Dist( DVector2(pNewWindow->b1, 0), NewWindowSrc ) )
1011     Иначе
1013       Обновляет pNewWindow->b0 операцией += с IntersectionLength
1014       Если ( pNewWindow->b0 >= pNewWindow->b1 )
1017         Записывает в *pNewWindowNotAvailable значение true
1018         Записывает в *pNewWindowChanged значение true
1020         Завершает вызов без значения
1021       Иначе
1023         Записывает в pNewWindow->d0 значение sqrt( SquredD2Dist( DVector2(pNewWindow->b0, 0), NewWindowSrc ) )
1026     Записывает в *pNewWindowChanged значение true
1027   Иначе
1030     Если ( pNewWindow->b0 == pExistingWindow->b0 && pNewWindow->b1 == pExistingWindow->b1 )
1032       Записывает в *pExistingWindowNotAvailable значение true
1033       Записывает в *pExistingWindowChanged значение true
1035       Завершает вызов без значения
1038     Если ( bStartFromNewWindowB0 )
1040       Обновляет pExistingWindow->b1 операцией -= с IntersectionLength
1041       Если ( pExistingWindow->b1 <= pExistingWindow->b0 )
1044         Записывает в *pExistingWindowNotAvailable значение true
1045         Записывает в *pExistingWindowChanged значение true
1046       Иначе
1048         Записывает в pExistingWindow->d1 значение sqrt( SquredD2Dist( DVector2(pExistingWindow->b1, 0), ExistingWindowSrc ) )
1050     Иначе
1052       Обновляет pExistingWindow->b0 операцией += с IntersectionLength
1053       Если ( pExistingWindow->b0 >= pExistingWindow->b1 )
1056         Записывает в *pExistingWindowNotAvailable значение true
1057         Записывает в *pExistingWindowChanged значение true
1058       Иначе
1060         Записывает в pExistingWindow->d0 значение sqrt( SquredD2Dist( DVector2(pExistingWindow->b0, 0), ExistingWindowSrc ) )
1063     Записывает в *pExistingWindowChanged значение true
```

<a id="sym-178913"></a>

## CExactOneToAll::GenerateWindowsAroundSaddleOrBoundaryVertex

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/ExactOneToAll.cpp, строка 1068 · function

```
void CExactOneToAll::GenerateWindowsAroundSaddleOrBoundaryVertex(const EdgeWindow & iwindow,const uint32_t dwSaddleOrBoundaryVertexId,std::vector<EdgeWindow> & WindowsOut)
```

AST · строки 1068–1097

```
1072 Вызывает WindowsOut.clear()
1074 Цикл — for (size_t i = 0; i < m_VertexList[dwSaddleOrBoundaryVertexId].facesAdj.size(); ++i)
1076   Объявляет — EdgeWindow tmpWindow ;
1078   Вызывает tmpWindow.SetEdgeIdx( m_EdgeList, m_VertexList[dwSaddleOrBoundaryVertexId].facesAdj[i]->GetOpposingEdgeIdx(dwSaddleOrBoundaryVertexId) )
1079   Вызывает tmpWindow.SetFaceIdxPropagatedFrom(m_FaceList, (uint32_t) ((intptr_t) m_VertexList[dwSaddleOrBoundaryVertexId].facesAdj[i] - (intptr_t) &m_FaceList[0]) / sizeof(Face))
1080   Вызывает tmpWindow.SetMarkFromEdgeVertexIdx( m_VertexList, tmpWindow.pEdge->dwVertexIdx0 )
1081   Вызывает tmpWindow.SetPseuSrcVertexIdx( m_VertexList, dwSaddleOrBoundaryVertexId )
1082   Записывает в tmpWindow.b0 значение 0
1083   Записывает в tmpWindow.b1 значение tmpWindow.pEdge->dEdgeLength
1084   Записывает в tmpWindow.d0 значение sqrt( SquredD3Dist(*tmpWindow.pEdge->pVertex0, m_VertexList[dwSaddleOrBoundaryVertexId]) )
1085   Записывает в tmpWindow.d1 значение sqrt( SquredD3Dist(*tmpWindow.pEdge->pVertex1, m_VertexList[dwSaddleOrBoundaryVertexId]) )
1086   Записывает в tmpWindow.dPseuSrcToSrcDistance значение (iwindow.dwMarkFromEdgeVertexIdx == dwSaddleOrBoundaryVertexId ? iwindow.d0 : iwindow.d1) + iwindow.dPseuSrcToSrcDistance
1088   Вызывает ParameterizePt3ToPt2( *tmpWindow.pEdge->pVertex0, *tmpWindow.pEdge->pVertex1, m_VertexList[dwSaddleOrBoundaryVertexId], tmpWindow.dv2Src )
1090   Записывает в tmpWindow.ksi значение iwindow.ksi
1091   Записывает в tmpWindow.pEdgePropagatedFrom значение iwindow.pEdge
1093   Записывает в tmpWindow.dwTag значение 1
1095   Вызывает WindowsOut.push_back(tmpWindow)
```

<a id="sym-178914"></a>

## GeodesicDist::CExactOneToAll::CutHeapTopData

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/ExactOneToAll.h, строка 37 · prototype

```
void GeodesicDist::CExactOneToAll::CutHeapTopData(EdgeWindow & EdgeWindowOut)
```

[Разбор связанной реализации](symbols-0179.md#sym-178908)

<a id="sym-178915"></a>

## GeodesicDist::CExactOneToAll::ProcessNewWindow

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/ExactOneToAll.h, строка 38 · prototype

```
void GeodesicDist::CExactOneToAll::ProcessNewWindow(EdgeWindow * pNewEdgeWindow)
```

[Разбор связанной реализации](symbols-0179.md#sym-178911)

<a id="sym-178916"></a>

## GeodesicDist::CExactOneToAll::IntersectWindow

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/ExactOneToAll.h, строка 39 · prototype

```
void GeodesicDist::CExactOneToAll::IntersectWindow(EdgeWindow * pExistingWindow,EdgeWindow * pNewWindow,bool * pExistingWindowChanged,bool * pNewWindowChanged,bool * pExistingWindowNotAvailable,bool * pNewWindowNotAvailable)
```

[Разбор связанной реализации](symbols-0179.md#sym-178912)

<a id="sym-178917"></a>

## GeodesicDist::CExactOneToAll::GenerateWindowsAroundSaddleOrBoundaryVertex

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/ExactOneToAll.h, строка 45 · prototype

```
void GeodesicDist::CExactOneToAll::GenerateWindowsAroundSaddleOrBoundaryVertex(const EdgeWindow & WindowToBePropagated,const uint32_t dwSaddleOrBoundaryVertexId,std::vector<EdgeWindow> & WindowsOut)
```

[Разбор связанной реализации](symbols-0179.md#sym-178913)

<a id="sym-178918"></a>

## GeodesicDist::CExactOneToAll::InternalRun

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/ExactOneToAll.h, строка 48 · prototype

```
void GeodesicDist::CExactOneToAll::InternalRun()
```

[Разбор связанной реализации](symbols-0179.md#sym-178910)

<a id="sym-178919"></a>

## GeodesicDist::CExactOneToAll::AddWindowToHeapAndEdge

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/ExactOneToAll.h, строка 49 · prototype

```
void GeodesicDist::CExactOneToAll::AddWindowToHeapAndEdge(const EdgeWindow & WindowToAdd)
```

[Разбор связанной реализации](symbols-0179.md#sym-178907)

<a id="sym-178920"></a>

## GeodesicDist::CExactOneToAll::CExactOneToAll

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/ExactOneToAll.h, строка 59 · prototype

```
GeodesicDist::CExactOneToAll::CExactOneToAll()
```

[Разбор связанной реализации](symbols-0179.md#sym-178905)

<a id="sym-178921"></a>

## GeodesicDist::CExactOneToAll::~CExactOneToAll

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/ExactOneToAll.h, строка 60 · function

```
GeodesicDist::CExactOneToAll::~CExactOneToAll()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-178922"></a>

## GeodesicDist::CExactOneToAll::SetSrcVertexIdx

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/ExactOneToAll.h, строка 63 · prototype

```
void GeodesicDist::CExactOneToAll::SetSrcVertexIdx(const uint32_t dwSrcVertexIdx)
```

[Разбор связанной реализации](symbols-0179.md#sym-178906)

Комментарий исходника

```
set the source vertex index before run
```

<a id="sym-178923"></a>

## GeodesicDist::CExactOneToAll::Run

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/ExactOneToAll.h, строка 66 · prototype

```
void GeodesicDist::CExactOneToAll::Run()
```

[Разбор связанной реализации](symbols-0179.md#sym-178909)

Комментарий исходника

```
run the algorithm
```

<a id="sym-178924"></a>

## GeodesicDist::DVector2::DVector2

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 41 · function

```
GeodesicDist::DVector2::DVector2(const double & x,const double & y)
```

AST · строки 41–45

```
43 Записывает в this->x значение x
44 Записывает в this->y значение y
```

<a id="sym-178925"></a>

## GeodesicDist::DVector2::DVector2

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 46 · function

```
GeodesicDist::DVector2::DVector2()
```

AST · строки 46–49

```
48 Записывает в x значение y = 0
```

<a id="sym-178926"></a>

## GeodesicDist::DVector2::Length

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 50 · function

```
double GeodesicDist::DVector2::Length()
```

Возвращает результат sqrt с аргументами  x*x + y*y . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает sqrt( x*x + y*y )
```

<a id="sym-178927"></a>

## GeodesicDist::DVector2Minus

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 57 · function

```
void GeodesicDist::DVector2Minus(const DVector2 & L,const DVector2 & R,DVector2 & Res)
```

AST · строки 57–61

```
59 Записывает в Res.x значение L.x - R.x
60 Записывает в Res.y значение L.y - R.y
```

<a id="sym-178928"></a>

## GeodesicDist::DVector2Add

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 63 · function

```
void GeodesicDist::DVector2Add(const DVector2 & L,const DVector2 & R,DVector2 & Res)
```

AST · строки 63–67

```
65 Записывает в Res.x значение L.x + R.x
66 Записывает в Res.y значение L.y + R.y
```

<a id="sym-178929"></a>

## GeodesicDist::DVector2ScalarMul

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 69 · function

```
void GeodesicDist::DVector2ScalarMul(DVector2 & L,double R)
```

AST · строки 69–73

```
71 Обновляет L.x операцией *= с R
72 Обновляет L.y операцией *= с R
```

<a id="sym-178930"></a>

## GeodesicDist::DVector2CrossModulus

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 75 · function

```
double GeodesicDist::DVector2CrossModulus(const DVector2 & L,const DVector2 & R)
```

Возвращает результат fabs с аргументами  L.x * R.y - L.y * R.x . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает fabs( L.x * R.y - L.y * R.x )
```

<a id="sym-178931"></a>

## GeodesicDist::DVector2Dot

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 80 · function

```
double GeodesicDist::DVector2Dot(const DVector2 & L,const DVector2 & R)
```

AST · строки 80–83

```
82 Возвращает L.x*R.x + L.y*R.y
```

<a id="sym-178932"></a>

## GeodesicDist::EdgeWindow::EdgeWindow

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 129 · function

```
GeodesicDist::EdgeWindow::EdgeWindow()
```

AST · строки 129–132

```
131 Вызывает memset( this, 0, sizeof(EdgeWindow) )
```

<a id="sym-178933"></a>

## GeodesicDist::EdgeWindow::EdgeWindow

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 133 · function

```
GeodesicDist::EdgeWindow::EdgeWindow(const EdgeWindow & R)
```

AST · строки 133–136

```
135 Вызывает memcpy( this, &R, sizeof(EdgeWindow) )
```

<a id="sym-178934"></a>

## GeodesicDist::EdgeWindow::EdgeWindow

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 138 · function

```
GeodesicDist::EdgeWindow::EdgeWindow(const uint32_t R)
```

AST · строки 138–142

```
140 Если ( R == 0 )
141   Вызывает memset( this, 0, sizeof(EdgeWindow) )
```

<a id="sym-178935"></a>

## GeodesicDist::EdgeWindow::SetEdgeIdx

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 145 · function

```
void GeodesicDist::EdgeWindow::SetEdgeIdx(TypeEdgeList & EdgeList,const uint32_t index)
```

AST · строки 145–149

```
147 Записывает в this->dwEdgeIdx значение index
148 Записывает в this->pEdge значение &(EdgeList[index])
```

<a id="sym-178936"></a>

## GeodesicDist::EdgeWindow::SetPseuSrcVertexIdx

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 150 · function

```
void GeodesicDist::EdgeWindow::SetPseuSrcVertexIdx(TypeVertexList & VertexList,const uint32_t index)
```

AST · строки 150–154

```
152 Записывает в this->dwPseuSrcVertexIdx значение index
153 Записывает в this->pPseuSrcVertex значение (index < VertexList.size()) ? &(VertexList[index]) : nullptr
```

<a id="sym-178937"></a>

## GeodesicDist::EdgeWindow::SetMarkFromEdgeVertexIdx

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 155 · function

```
void GeodesicDist::EdgeWindow::SetMarkFromEdgeVertexIdx(TypeVertexList & VertexList,const uint32_t index)
```

AST · строки 155–159

```
157 Записывает в this->dwMarkFromEdgeVertexIdx значение index
158 Записывает в this->pMarkFromEdgeVertex значение &(VertexList[index])
```

<a id="sym-178938"></a>

## GeodesicDist::EdgeWindow::SetFaceIdxPropagatedFrom

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 160 · function

```
void GeodesicDist::EdgeWindow::SetFaceIdxPropagatedFrom(TypeFaceList & FaceList,const uint32_t index)
```

AST · строки 160–164

```
162 Записывает в this->dwFaceIdxPropagatedFrom значение index
163 Записывает в this->pFacePropagatedFrom значение &(FaceList[index])
```

<a id="sym-178939"></a>

## GeodesicDist::Edge::GetVertexByIdx

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 183 · function

```
Vertex * GeodesicDist::Edge::GetVertexByIdx(const uint32_t dwIdx)
```

AST · строки 183–191

```
185 Если ( dwIdx == dwVertexIdx0 )
186   Возвращает pVertex0
187 Иначе
187   Если ( dwIdx == dwVertexIdx1 )
188     Возвращает pVertex1
189   Иначе
190     Возвращает (Vertex*)FLAG_INVALID_SIZE_T
```

<a id="sym-178940"></a>

## GeodesicDist::Edge::GetAnotherVertexIdx

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 193 · function

```
uint32_t GeodesicDist::Edge::GetAnotherVertexIdx(const uint32_t dwThisVertexIdx)
```

AST · строки 193–199

```
195 Если ( dwThisVertexIdx != dwVertexIdx0 && dwThisVertexIdx != dwVertexIdx1 )
196   Возвращает FLAG_INVALIDDWORD
198 Возвращает (dwVertexIdx0 ^ dwVertexIdx1 ^ dwThisVertexIdx)
```

<a id="sym-178941"></a>

## GeodesicDist::Edge::GetAnotherVertex

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 200 · function

```
Vertex * GeodesicDist::Edge::GetAnotherVertex(const Vertex * pThisVertex)
```

AST · строки 200–206

```
202 Если ( pThisVertex != pVertex0 && pThisVertex != pVertex1 )
203   Возвращает (Vertex*)FLAG_INVALID_SIZE_T
205 Возвращает (Vertex*) ((intptr_t) pVertex0 ^ (intptr_t) pVertex1 ^ (intptr_t) pThisVertex)
```

<a id="sym-178942"></a>

## GeodesicDist::Edge::GetAnotherVertex

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 207 · function

```
Vertex * GeodesicDist::Edge::GetAnotherVertex(const uint32_t dwThisVertexIdx)
```

AST · строки 207–213

```
209 Если ( dwThisVertexIdx != dwVertexIdx0 && dwThisVertexIdx != dwVertexIdx1 )
210   Возвращает (Vertex*)FLAG_INVALID_SIZE_T
212 Возвращает (dwThisVertexIdx == dwVertexIdx0 ? pVertex1 : pVertex0)
```

<a id="sym-178943"></a>

## GeodesicDist::Edge::GetFace

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 215 · function

```
Face * GeodesicDist::Edge::GetFace(const uint32_t idx) const
```

AST · строки 215–221

```
217 Если ( idx != 0 && idx != 1 )
218   Возвращает (Face*)FLAG_INVALID_SIZE_T
220 Возвращает ( idx == 0 ? pAdjFace0 : pAdjFace1 )
```

<a id="sym-178944"></a>

## GeodesicDist::Edge::GetFaceIdx

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 223 · function

```
uint32_t GeodesicDist::Edge::GetFaceIdx(const uint32_t idx)
```

AST · строки 223–229

```
225 Если ( idx != 0 && idx != 1 )
226   Возвращает FLAG_INVALIDDWORD
228 Возвращает ( idx == 0 ? dwAdjFaceIdx0 : dwAdjFaceIdx1 )
```

<a id="sym-178945"></a>

## GeodesicDist::Edge::GetAnotherFaceIdx

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 231 · function

```
uint32_t GeodesicDist::Edge::GetAnotherFaceIdx(const uint32_t dwThisFaceIdx)
```

AST · строки 231–237

```
233 Если ( dwThisFaceIdx != dwAdjFaceIdx0 && dwThisFaceIdx != dwAdjFaceIdx1 )
234   Возвращает FLAG_INVALIDDWORD
236 Возвращает ( dwAdjFaceIdx0 ^ dwAdjFaceIdx1 ^ dwThisFaceIdx )
```

<a id="sym-178946"></a>

## GeodesicDist::Edge::GetAnotherFace

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 238 · function

```
Face * GeodesicDist::Edge::GetAnotherFace(const Face * pThisFace)
```

AST · строки 238–244

```
240 Если ( pThisFace != pAdjFace0 && pThisFace != pAdjFace1 )
241   Возвращает (Face*)FLAG_INVALID_SIZE_T
243 Возвращает (Face*) ((intptr_t) pAdjFace0 ^ (intptr_t) pAdjFace1 ^ (intptr_t) pThisFace)
```

<a id="sym-178947"></a>

## GeodesicDist::Edge::GetAnotherFace

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 245 · function

```
Face * GeodesicDist::Edge::GetAnotherFace(const uint32_t dwThisFaceIdx)
```

AST · строки 245–250

```
247 Если ( dwThisFaceIdx != dwAdjFaceIdx0 && dwThisFaceIdx != dwAdjFaceIdx1 )
248   Возвращает (Face*)FLAG_INVALID_SIZE_T
249 Возвращает (dwThisFaceIdx == dwAdjFaceIdx0 ? pAdjFace1 : pAdjFace0)
```

<a id="sym-178948"></a>

## GeodesicDist::Edge::HasVertexIdx

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 252 · function

```
bool GeodesicDist::Edge::HasVertexIdx(const uint32_t idx)
```

AST · строки 252–255

```
254 Возвращает ( dwVertexIdx0 == idx || dwVertexIdx1 == idx )
```

<a id="sym-178949"></a>

## GeodesicDist::Edge::IsBoundary

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 257 · function

```
bool GeodesicDist::Edge::IsBoundary() const
```

AST · строки 257–260

```
259 Возвращает ( (!pAdjFace0) || (!pAdjFace1) )
```

<a id="sym-178950"></a>

## GeodesicDist::Edge::WindowListElement::WindowListElement

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 267 · function

```
GeodesicDist::Edge::WindowListElement::WindowListElement(const TypeEdgeWindowsHeap::item_type * pHeapItem,const EdgeWindow & theWindow)
```

AST · строки 267–271

```
269 Записывает в this->pHeapItem значение const_cast<TypeEdgeWindowsHeap::item_type *>(pHeapItem)
270 Записывает в this->theWindow значение theWindow
```

<a id="sym-178951"></a>

## GeodesicDist::Edge::WindowListElement::WindowListElement

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 272 · function

```
GeodesicDist::Edge::WindowListElement::WindowListElement()
```

AST · строки 272–272

```
272 Инициализирует — : pHeapItem(nullptr)
272 Пустое тело функции.
```

<a id="sym-178952"></a>

## GeodesicDist::Face::GetOpposingEdge

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 300 · function

```
Edge * GeodesicDist::Face::GetOpposingEdge(const uint32_t dwVertexIdx)
```

AST · строки 300–311

```
302 Если ( dwVertexIdx != dwVertexIdx0 && dwVertexIdx != dwVertexIdx1 && dwVertexIdx != dwVertexIdx2 )
303   Возвращает (Edge*)FLAG_INVALID_SIZE_T
305 Если ( !pEdge0->HasVertexIdx(dwVertexIdx) )
306   Возвращает pEdge0
307 Иначе
307   Если ( !pEdge1->HasVertexIdx(dwVertexIdx) )
308     Возвращает pEdge1
309   Иначе
310     Возвращает pEdge2
```

<a id="sym-178953"></a>

## GeodesicDist::Face::GetOpposingEdgeIdx

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 313 · function

```
uint32_t GeodesicDist::Face::GetOpposingEdgeIdx(const uint32_t dwVertexIdx) const
```

AST · строки 313–324

```
315 Если ( dwVertexIdx != dwVertexIdx0 && dwVertexIdx != dwVertexIdx1 && dwVertexIdx != dwVertexIdx2 )
316   Возвращает FLAG_INVALIDDWORD
318 Если ( !pEdge0->HasVertexIdx(dwVertexIdx) )
319   Возвращает dwEdgeIdx0
320 Иначе
320   Если ( !pEdge1->HasVertexIdx(dwVertexIdx) )
321     Возвращает dwEdgeIdx1
322   Иначе
323     Возвращает dwEdgeIdx2
```

<a id="sym-178954"></a>

## GeodesicDist::Face::GetOpposingVertex

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 326 · function

```
Vertex * GeodesicDist::Face::GetOpposingVertex(const Edge * pEdge)
```

AST · строки 326–329

```
328 Возвращает (Vertex*) ((intptr_t) pVertex0 ^ (intptr_t) pVertex1 ^ (intptr_t) pVertex2 ^ (intptr_t) pEdge->pVertex0 ^ (intptr_t) pEdge->pVertex1)
```

<a id="sym-178955"></a>

## GeodesicDist::Face::GetOpposingVertexIdx

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 331 · function

```
uint32_t GeodesicDist::Face::GetOpposingVertexIdx(TypeEdgeList & EdgeList,const uint32_t dwEdge)
```

AST · строки 331–334

```
333 Возвращает dwVertexIdx0 ^ dwVertexIdx1 ^ dwVertexIdx2 ^ EdgeList[dwEdge].dwVertexIdx0 ^ EdgeList[dwEdge].dwVertexIdx1
```

<a id="sym-178956"></a>

## GeodesicDist::Face::GetOtherTwoEdgesIdx

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 336 · function

```
void GeodesicDist::Face::GetOtherTwoEdgesIdx(const uint32_t dwThisEdgeIdx,uint32_t & dwResEdgeIdx1,uint32_t & dwResEdgeIdx2)
```

AST · строки 336–356

```
338 Если ( dwThisEdgeIdx == dwEdgeIdx0 )
340   Записывает в dwResEdgeIdx1 значение dwEdgeIdx1
341   Записывает в dwResEdgeIdx2 значение dwEdgeIdx2
342 Иначе
343   Если ( dwThisEdgeIdx == dwEdgeIdx1 )
345     Записывает в dwResEdgeIdx1 значение dwEdgeIdx0
346     Записывает в dwResEdgeIdx2 значение dwEdgeIdx2
347   Иначе
348     Если ( dwThisEdgeIdx == dwEdgeIdx2 )
350       Записывает в dwResEdgeIdx1 значение dwEdgeIdx0
351       Записывает в dwResEdgeIdx2 значение dwEdgeIdx1
352     Иначе
354       Записывает в dwResEdgeIdx1 значение dwResEdgeIdx2 = FLAG_INVALIDDWORD
```

<a id="sym-178957"></a>

## GeodesicDist::Face::GetOtherTwoEdges

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 357 · function

```
void GeodesicDist::Face::GetOtherTwoEdges(const uint32_t dwThisEdgeIdx,Edge ** ppResEdge1,Edge ** ppResEdge2) const
```

AST · строки 357–377

```
359 Если ( dwThisEdgeIdx == dwEdgeIdx0 )
361   Записывает в *ppResEdge1 значение pEdge1
362   Записывает в *ppResEdge2 значение pEdge2
363 Иначе
364   Если ( dwThisEdgeIdx == dwEdgeIdx1 )
366     Записывает в *ppResEdge1 значение pEdge0
367     Записывает в *ppResEdge2 значение pEdge2
368   Иначе
369     Если ( dwThisEdgeIdx == dwEdgeIdx2 )
371       Записывает в *ppResEdge1 значение pEdge0
372       Записывает в *ppResEdge2 значение pEdge1
373     Иначе
375       Записывает в *ppResEdge1 значение *ppResEdge2 = (Edge*)FLAG_INVALID_SIZE_T
```

<a id="sym-178958"></a>

## GeodesicDist::Face::Face

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 379 · function

```
GeodesicDist::Face::Face()
```

AST · строки 379–387

```
381 Записывает в dwEdgeIdx0 значение FLAG_INVALIDDWORD
382 Записывает в pEdge0 значение nullptr
383 Записывает в dwEdgeIdx1 значение FLAG_INVALIDDWORD
384 Записывает в pEdge1 значение nullptr
385 Записывает в dwEdgeIdx2 значение FLAG_INVALIDDWORD
386 Записывает в pEdge2 значение nullptr
```

<a id="sym-178959"></a>

## GeodesicDist::Face::GetVertexIdx

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 389 · function

```
uint32_t & GeodesicDist::Face::GetVertexIdx(const uint32_t idx)
```

Границы Ctags · строки 389–400

```
391 Если ( idx == 0 )
392   Возвращает dwVertexIdx0
393 Иначе
393   Если ( idx == 1 )
394     Возвращает dwVertexIdx1
395   Иначе
395     Если ( idx == 2 )
396       Возвращает dwVertexIdx2
397     Иначе
399       Возвращает (uint32_t&) FLAG_INVALIDDWORD
```

<a id="sym-178960"></a>

## GeodesicDist::Face::GetEdgeIdx

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 402 · function

```
uint32_t & GeodesicDist::Face::GetEdgeIdx(const uint32_t idx)
```

Границы Ctags · строки 402–413

```
404 Если ( idx == 0 )
405   Возвращает dwEdgeIdx0
406 Иначе
406   Если ( idx == 1 )
407     Возвращает dwEdgeIdx1
408   Иначе
408     Если ( idx == 2 )
409       Возвращает dwEdgeIdx2
410     Иначе
412       Возвращает (uint32_t&) FLAG_INVALIDDWORD
```

<a id="sym-178961"></a>

## GeodesicDist::Face::GetEdge

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 415 · function

```
Edge * GeodesicDist::Face::GetEdge(const uint32_t idx)
```

AST · строки 415–426

```
417 Если ( idx == 0 )
418   Возвращает pEdge0
419 Иначе
419   Если ( idx == 1 )
420     Возвращает pEdge1
421   Иначе
421     Если ( idx == 2 )
422       Возвращает pEdge2
423     Иначе
425       Возвращает (Edge*)FLAG_INVALID_SIZE_T
```

<a id="sym-178962"></a>

## GeodesicDist::Face::HasVertexIdx

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 428 · function

```
bool GeodesicDist::Face::HasVertexIdx(const uint32_t idx)
```

AST · строки 428–431

```
430 Возвращает ( dwVertexIdx0 == idx || dwVertexIdx1 == idx || dwVertexIdx2 == idx )
```

<a id="sym-178963"></a>

## GeodesicDist::DVector3::DVector3

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 439 · function

```
GeodesicDist::DVector3::DVector3(const DVector3 & R)
```

AST · строки 439–444

```
441 Записывает в x значение R.x
442 Записывает в y значение R.y
443 Записывает в z значение R.z
```

<a id="sym-178964"></a>

## GeodesicDist::DVector3::DVector3

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 445 · function

```
GeodesicDist::DVector3::DVector3()
```

AST · строки 445–448

```
447 Записывает в x значение y = z = 0
```

<a id="sym-178965"></a>

## GeodesicDist::DVector3::DVector3

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 449 · function

```
GeodesicDist::DVector3::DVector3(const DVector2 & R)
```

AST · строки 449–454

```
451 Записывает в x значение R.x
452 Записывает в y значение R.y
453 Записывает в z значение 0
```

<a id="sym-178966"></a>

## GeodesicDist::DVector3::Length

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 456 · function

```
double GeodesicDist::DVector3::Length()
```

Возвращает результат sqrt с аргументами  x*x + y*y + z*z . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–459

```
458 Возвращает sqrt( x*x + y*y + z*z )
```

<a id="sym-178967"></a>

## GeodesicDist::DVector3Minus

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 462 · function

```
void GeodesicDist::DVector3Minus(const DVector3 & L,const DVector3 & R,DVector3 & Res)
```

AST · строки 462–467

```
464 Записывает в Res.x значение L.x - R.x
465 Записывает в Res.y значение L.y - R.y
466 Записывает в Res.z значение L.z - R.z
```

<a id="sym-178968"></a>

## GeodesicDist::DVector3Add

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 469 · function

```
void GeodesicDist::DVector3Add(const DVector3 & L,const DVector3 & R,DVector3 & Res)
```

AST · строки 469–474

```
471 Записывает в Res.x значение L.x + R.x
472 Записывает в Res.y значение L.y + R.y
473 Записывает в Res.z значение L.z + R.z
```

<a id="sym-178969"></a>

## GeodesicDist::DVector3ScalarMul

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 476 · function

```
void GeodesicDist::DVector3ScalarMul(DVector3 & L,double R)
```

AST · строки 476–481

```
478 Обновляет L.x операцией *= с R
479 Обновляет L.y операцией *= с R
480 Обновляет L.z операцией *= с R
```

<a id="sym-178970"></a>

## GeodesicDist::DVector3Cross

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 483 · function

```
void GeodesicDist::DVector3Cross(const DVector3 & L,const DVector3 & R,DVector3 & Res)
```

AST · строки 483–488

```
485 Записывает в Res.x значение L.y * R.z - L.z * R.y
486 Записывает в Res.y значение L.z * R.x - L.x * R.z
487 Записывает в Res.z значение L.x * R.y - L.y * R.x
```

<a id="sym-178971"></a>

## GeodesicDist::DVector3Dot

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 490 · function

```
double GeodesicDist::DVector3Dot(const DVector3 & L,const DVector3 & R)
```

AST · строки 490–493

```
492 Возвращает L.x*R.x + L.y*R.y + L.z*R.z
```

<a id="sym-178972"></a>

## GeodesicDist::Vertex::Vertex

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 511 · function

```
GeodesicDist::Vertex::Vertex()
```

AST · строки 511–520

```
513 Записывает в bBoundary значение false
514 Записывает в dAngle значение 0
515 Записывает в dGeoDistanceToSrc значение FLT_MAX
516 Записывает в dLengthOfWindowEdgeToThisVertex значение FLT_MAX
517 Записывает в pEdgeReportedGeoDist значение nullptr
518 Записывает в bShadowBoundary значение false
519 Записывает в bUsed значение false
```

<a id="sym-178973"></a>

## GeodesicDist::Vertex::GetIdx

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 523 · function

```
size_t GeodesicDist::Vertex::GetIdx(TypeVertexList & VertexList)
```

AST · строки 523–526

```
525 Возвращает ((intptr_t)this - (intptr_t) &(VertexList[0])) / sizeof(Vertex)
```

<a id="sym-178974"></a>

## GeodesicDist::Vertex::IsSaddleBoundary

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/datatypes.h, строка 529 · function

```
bool GeodesicDist::Vertex::IsSaddleBoundary()
```

AST · строки 529–532

```
531 Возвращает (bBoundary || (dAngle > (2*DirectX::XM_PI)))
```

<a id="sym-178975"></a>

## GeodesicDist::SqrtWithAssert

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/mathutils.cpp, строка 19 · function

```
double GeodesicDist::SqrtWithAssert(const double & x)
```

AST · строки 19–23

```
21 Вызывает assert(x>=0)
22 Возвращает sqrt(x)
```

<a id="sym-178976"></a>

## GeodesicDist::SqrtMin0

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/mathutils.cpp, строка 25 · function

```
double GeodesicDist::SqrtMin0(const double & x)
```

AST · строки 25–28

```
27 Возвращает sqrt(std::max<double>(x, 0))
```

<a id="sym-178977"></a>

## GeodesicDist::ComputeVertexAngleOnFace

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/mathutils.cpp, строка 30 · function

```
double GeodesicDist::ComputeVertexAngleOnFace(const Face & face,const uint32_t dwVertexIdx)
```

AST · строки 30–42

```
32 Объявляет — uint32_t dwOpposingEdge = face.GetOpposingEdgeIdx(dwVertexIdx);
34 Объявляет — Edge *pEdge1, *pEdge2 ;
35 Вызывает face.GetOtherTwoEdges( dwOpposingEdge, &pEdge1, &pEdge2 )
37 Объявляет — Vertex *pThisVertex = pEdge1->GetVertexByIdx( dwVertexIdx ) ;
38 Объявляет — Vertex *pEndVertex1 = pEdge1->GetAnotherVertex( dwVertexIdx ) ;
39 Объявляет — Vertex *pEndVertex2 = pEdge2->GetAnotherVertex( dwVertexIdx ) ;
41 Возвращает ComputeAngleBetween2Lines( *pThisVertex, *pEndVertex1, *pEndVertex2 )
```

<a id="sym-178978"></a>

## GeodesicDist::ParameterizePt3ToPt2

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/mathutils.cpp, строка 44 · function

```
void GeodesicDist::ParameterizePt3ToPt2(const DVector3 & v3Origin,const DVector3 & v3OnePositivePt,const DVector3 & v3Pt,DVector2 & ptRes)
```

AST · строки 44–62

```
49 Объявляет — DVector3 P;
50 Вызывает DVector3Minus( v3Pt, v3Origin, P )
52 Объявляет — DVector3 Q;
53 Вызывает DVector3Minus( v3OnePositivePt, v3Origin, Q )
55 Объявляет — double lengthQ = Q.Length() ;
57 Объявляет — DVector3 PCrossQ ;
58 Вызывает DVector3Cross( P, Q, PCrossQ )
60 Записывает в ptRes.x значение DVector3Dot( P, Q ) / lengthQ
61 Записывает в ptRes.y значение PCrossQ.Length() / lengthQ
```

<a id="sym-178979"></a>

## GeodesicDist::ParameterizePt2ToPt2

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/mathutils.cpp, строка 64 · function

```
void GeodesicDist::ParameterizePt2ToPt2(const DVector2 & v2Origin,const DVector2 & v2OnePositivePt,const DVector2 & v2Pt,DVector2 & ptRes)
```

AST · строки 64–79

```
69 Объявляет — DVector2 P;
70 Вызывает DVector2Minus( v2Pt, v2Origin, P )
72 Объявляет — DVector2 Q;
73 Вызывает DVector2Minus( v2OnePositivePt, v2Origin, Q )
75 Объявляет — double lengthQ = Q.Length() ;
77 Записывает в ptRes.x значение DVector2Dot( P, Q ) / lengthQ
78 Записывает в ptRes.y значение DVector2CrossModulus( P, Q ) / lengthQ
```

<a id="sym-178980"></a>

## GeodesicDist::GetCommonPointOf2Lines

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/mathutils.cpp, строка 81 · function

```
void GeodesicDist::GetCommonPointOf2Lines(const DVector2 & pt1Line1,const DVector2 & pt2Line1,const DVector2 & pt1Line2,const DVector2 & pt2Line2,DVector2 & ptResult,bool & bResultPtWithinLineSeg1)
```

AST · строки 81–107

```
88 Объявляет — double d = (pt1Line1.y-pt2Line1.y)*(pt1Line2.x-pt2Line2.x)-(pt1Line1.x-pt2Line1.x)*(pt1Line2.y-pt2Line2.y) ;
91 Если ( fabs(d) < FLT_EPSILON )
93   Записывает в ptResult.x значение FLT_MAX
94   Записывает в ptResult.y значение FLT_MAX
96   Записывает в bResultPtWithinLineSeg1 значение false
98   Завершает вызов без значения
101 Объявляет — double t = (-pt1Line2.y*pt2Line2.x+pt1Line1.y*(-pt1Line2.x+pt2Line2.x)+pt1Line1.x*(pt1Line2.y-pt2Line2.y)+pt1Line2.x*pt2Line2.y) / -d ;
103 Записывает в ptResult.x значение (pt2Line1.x-pt1Line1.x)*t+pt1Line1.x
104 Записывает в ptResult.y значение (pt2Line1.y-pt1Line1.y)*t+pt1Line1.y
106 Записывает в bResultPtWithinLineSeg1 значение (t >= 0 && t <= 1.0)
```

<a id="sym-178981"></a>

## GeodesicDist::ComputePtOnLineWithDistance

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/mathutils.cpp, строка 109 · function

```
void GeodesicDist::ComputePtOnLineWithDistance(const DVector3 & v3Pt1,const DVector3 & v3Pt2,const double & dDistanceAwayFromPt1,DVector3 & v3Result)
```

AST · строки 109–119

```
114 Объявляет — DVector3 tmp ;
116 Вызывает DVector3Minus( v3Pt2, v3Pt1, tmp )
117 Вызывает DVector3ScalarMul( tmp, 1/tmp.Length()*dDistanceAwayFromPt1 )
118 Вызывает DVector3Add( tmp, v3Pt1, v3Result )
```

<a id="sym-178982"></a>

## GeodesicDist::ComputeAngleBetween2Lines

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/mathutils.cpp, строка 121 · function

```
double GeodesicDist::ComputeAngleBetween2Lines(const DVector3 & v3PtCommon,const DVector3 & v3Pt1,const DVector3 & v3Pt2)
```

AST · строки 121–132

```
125 Объявляет — DVector3 P ;
126 Объявляет — DVector3 Q ;
128 Вызывает DVector3Minus( v3Pt1, v3PtCommon, P )
129 Вызывает DVector3Minus( v3Pt2, v3PtCommon, Q )
131 Возвращает acos( DVector3Dot( P, Q ) / ( P.Length() * Q.Length() ) )
```

<a id="sym-178983"></a>

## GeodesicDist::SqrtWithAssert

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/mathutils.h, строка 28 · prototype

```
double GeodesicDist::SqrtWithAssert(const double & x)
```

[Разбор связанной реализации](symbols-0179.md#sym-178975)

<a id="sym-178984"></a>

## GeodesicDist::SqrtMin0

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/mathutils.h, строка 30 · prototype

```
double GeodesicDist::SqrtMin0(const double & x)
```

[Разбор связанной реализации](symbols-0179.md#sym-178976)

<a id="sym-178985"></a>

## GeodesicDist::ComputeVertexAngleOnFace

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/mathutils.h, строка 32 · prototype

```
double GeodesicDist::ComputeVertexAngleOnFace(const Face & face,const uint32_t dwVertexIdx)
```

[Разбор связанной реализации](symbols-0179.md#sym-178977)

<a id="sym-178986"></a>

## GeodesicDist::ComputeSrcPtFromb0b1d0d1

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/mathutils.h, строка 34 · function

```
void GeodesicDist::ComputeSrcPtFromb0b1d0d1(const double & b0,const double & b1,const double & d0,const double & d1,DVector2 & res)
```

AST · строки 34–42

```
40 Записывает в res.x значение (-SQR(d0) + SQR(d1) + SQR(b0) - SQR(b1)) / (2 * (b0 - b1))
41 Записывает в res.y значение SqrtMin0( SQR(d0) - SQR(res.x-b0) )
```

<a id="sym-178987"></a>

## GeodesicDist::ParameterizePt3ToPt2

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/mathutils.h, строка 44 · prototype

```
void GeodesicDist::ParameterizePt3ToPt2(const DVector3 & v3Origin,const DVector3 & v3OnePositivePt,const DVector3 & v3Pt,DVector2 & ptRes)
```

[Разбор связанной реализации](symbols-0179.md#sym-178978)

<a id="sym-178988"></a>

## GeodesicDist::ParameterizePt2ToPt2

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/mathutils.h, строка 49 · prototype

```
void GeodesicDist::ParameterizePt2ToPt2(const DVector2 & v2Origin,const DVector2 & v2OnePositivePt,const DVector2 & v2Pt,DVector2 & ptRes)
```

[Разбор связанной реализации](symbols-0179.md#sym-178979)

<a id="sym-178989"></a>

## GeodesicDist::GetCommonPointOf2Lines

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/mathutils.h, строка 54 · prototype

```
void GeodesicDist::GetCommonPointOf2Lines(const DVector2 & pt1Line1,const DVector2 & pt2Line1,const DVector2 & pt1Line2,const DVector2 & pt2Line2,DVector2 & ptResult,bool & bResultPtWithinLineSeg1)
```

[Разбор связанной реализации](symbols-0179.md#sym-178980)

<a id="sym-178990"></a>

## GeodesicDist::ComputePtOnLineWithDistance

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/mathutils.h, строка 58 · prototype

```
void GeodesicDist::ComputePtOnLineWithDistance(const DVector3 & v3Pt1,const DVector3 & v3Pt2,const double & dDistanceAwayFromPt1,DVector3 & v3Result)
```

[Разбор связанной реализации](symbols-0179.md#sym-178981)

<a id="sym-178991"></a>

## GeodesicDist::ComputeAngleBetween2Lines

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/mathutils.h, строка 63 · prototype

```
double GeodesicDist::ComputeAngleBetween2Lines(const DVector3 & v3PtCommon,const DVector3 & v3Pt1,const DVector3 & v3Pt2)
```

[Разбор связанной реализации](symbols-0179.md#sym-178982)

<a id="sym-178992"></a>

## _ReverseComparison::_ReverseComparison

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/minheap.hpp, строка 22 · function

```
_ReverseComparison::_ReverseComparison()
```

AST · строки 22–25

```
24 Вызывает memset( &m_data, 0, sizeof(_Ty1) )
```

<a id="sym-178993"></a>

## _ReverseComparison::_ReverseComparison

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/minheap.hpp, строка 26 · function

```
_ReverseComparison::_ReverseComparison(const _Ty1 & R)
```

Выполняет присваивание m_data из R. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в m_data значение R
```

<a id="sym-178994"></a>

## _ReverseComparison::operator =

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/minheap.hpp, строка 31 · function

```
_ReverseComparison & _ReverseComparison::operator =(const _ReverseComparison & R)
```

Границы Ctags · строки 31–35

```
33 Записывает в m_data значение R.m_data
34 Возвращает *this
```

<a id="sym-178995"></a>

## _ReverseComparison::operator >

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/minheap.hpp, строка 36 · function

```
bool _ReverseComparison::operator >(const _ReverseComparison & R)
```

Результат определяет оператор < для левого операнда m_data и правого операнда R.m_data.

AST · строки 36–39

```
38 Возвращает m_data < R.m_data
```

<a id="sym-178996"></a>

## _ReverseComparison::operator <

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/geodesics/minheap.hpp, строка 40 · function

```
bool _ReverseComparison::operator <(const _ReverseComparison & R)
```

Результат определяет оператор > для левого операнда m_data и правого операнда R.m_data.

AST · строки 40–43

```
42 Возвращает m_data > R.m_data
```

<a id="sym-178997"></a>

## DirectX::_In_reads_

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/inc/UVAtlas.h, строка 135 · prototype

```
HRESULT __cdecl UVAtlasCreate (const XMFLOAT3 * positions,_In_ size_t nVerts,_When_ (indexFormat==DXGI_FORMAT_R16_UINT,_In_reads_bytes_ (nFaces * sizeof (uint16_t)))_When_ (indexFormat!=DXGI_FORMAT_R16_UINT,_In_reads_bytes_ (nFaces * sizeof (uint32_t)))const void * indices,_In_ DXGI_FORMAT indexFormat,_In_ size_t nFaces,_In_ size_t maxChartNumber,_In_ float maxStretch,_In_ size_t width,_In_ size_t height,_In_ float gutter,_In_reads_ (nFaces * 3)const uint32_t * adjacency,_In_reads_opt_ (nFaces * 3)const uint32_t * falseEdgeAdjacency,_In_reads_opt_ (nFaces * 3)const float * pIMTArray,_In_opt_ std::function<HRESULT __cdecl (float percentComplete)> statusCallBack,_In_ float callbackFrequency,_In_ DWORD options,_Inout_ std::vector<UVAtlasVertex> & vMeshOutVertexBuffer,_Inout_ std::vector<uint8_t> & vMeshOutIndexBuffer,_Inout_opt_ std::vector<uint32_t> * pvFacePartitioning=nullptr,_Inout_opt_ std::vector<uint32_t> * pvVertexRemapArray=nullptr,_Out_opt_ float * maxStretchOut=nullptr,_Out_opt_ size_t * numChartsOut=nullptr) DirectX::_In_reads_(nVerts) const
```

[Одноимённые определения макроса](macros.md#macro-2065)

<a id="sym-178998"></a>

## DirectX::_In_reads_

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/inc/UVAtlas.h, строка 184 · prototype

```
HRESULT __cdecl UVAtlasPartition (const XMFLOAT3 * positions,_In_ size_t nVerts,_When_ (indexFormat==DXGI_FORMAT_R16_UINT,_In_reads_bytes_ (nFaces * sizeof (uint16_t)))_When_ (indexFormat!=DXGI_FORMAT_R16_UINT,_In_reads_bytes_ (nFaces * sizeof (uint32_t)))const void * indices,_In_ DXGI_FORMAT indexFormat,_In_ size_t nFaces,_In_ size_t maxChartNumber,_In_ float maxStretch,_In_reads_ (nFaces * 3)const uint32_t * adjacency,_In_reads_opt_ (nFaces * 3)const uint32_t * falseEdgeAdjacency,_In_reads_opt_ (nFaces * 3)const float * pIMTArray,_In_opt_ std::function<HRESULT __cdecl (float percentComplete)> statusCallBack,_In_ float callbackFrequency,_In_ DWORD options,_Inout_ std::vector<UVAtlasVertex> & vMeshOutVertexBuffer,_Inout_ std::vector<uint8_t> & vMeshOutIndexBuffer,_Inout_opt_ std::vector<uint32_t> * pvFacePartitioning,_Inout_opt_ std::vector<uint32_t> * pvVertexRemapArray,_Inout_ std::vector<uint32_t> & vPartitionResultAdjacency,_Out_opt_ float * maxStretchOut=nullptr,_Out_opt_ size_t * numChartsOut=nullptr) DirectX::_In_reads_(nVerts) const
```

[Одноимённые определения макроса](macros.md#macro-2065)

<a id="sym-178999"></a>

## DirectX::UVAtlasPack

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/inc/UVAtlas.h, строка 209 · prototype

```
HRESULT __cdecl DirectX::UVAtlasPack(_Inout_ std::vector<UVAtlasVertex> & vMeshVertexBuffer,_Inout_ std::vector<uint8_t> & vMeshIndexBuffer,_In_ DXGI_FORMAT indexFormat,_In_ size_t width,_In_ size_t height,_In_ float gutter,_In_ const std::vector<uint32_t> & vPartitionResultAdjacency,_In_opt_ std::function<HRESULT __cdecl (float percentComplete)> statusCallBack,_In_ float callbackFrequency)
```

Комментарий исходника

```
This takes the face partitioning result from Partition and packs it into an
atlas of the given size. pPartitionResultAdjacency should be derived from
the adjacency returned from the partition step.
```

<a id="sym-179000"></a>

## DirectX::_In_reads_

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlasCode/UVAtlas/inc/UVAtlas.h, строка 250 · prototype

```
HRESULT __cdecl UVAtlasComputeIMTFromPerVertexSignal (const XMFLOAT3 * positions,_In_ size_t nVerts,_When_ (indexFormat==DXGI_FORMAT_R16_UINT,_In_reads_bytes_ (nFaces * sizeof (uint16_t)))_When_ (indexFormat!=DXGI_FORMAT_R16_UINT,_In_reads_bytes_ (nFaces * sizeof (uint32_t)))const void * indices,_In_ DXGI_FORMAT indexFormat,_In_ size_t nFaces,_In_reads_ (signalStride * nVerts)const float * pVertexSignal,_In_ size_t signalDimension,_In_ size_t signalStride,_In_opt_ std::function<HRESULT __cdecl (float percentComplete)> statusCallBack,_Out_writes_ (nFaces * 3)float * pIMTArray) DirectX::_In_reads_(nVerts) const
```

[Одноимённые определения макроса](macros.md#macro-2065)

