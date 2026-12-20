# Записи 649001–650000

[По модулям](README.md) · [Предыдущий том](symbols-0649.md) · [Следующий том](symbols-0651.md)

<a id="sym-649001"></a>

## UGeometryScriptLibrary_MeshMaterialFunctions::GetTriangleMaterialID

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshMaterialFunctions.h, строка 103 · prototype

```
UE_API int32 UGeometryScriptLibrary_MeshMaterialFunctions::GetTriangleMaterialID(UDynamicMesh * TargetMesh,int TriangleID,bool & bIsValidTriangle)
```

[Разбор связанной реализации](symbols-0648.md#sym-647807)

<a id="sym-649002"></a>

## UGeometryScriptLibrary_MeshMaterialFunctions::GetMaterialIDsOfTriangles

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshMaterialFunctions.h, строка 112 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshMaterialFunctions::GetMaterialIDsOfTriangles(UDynamicMesh * TargetMesh,FGeometryScriptIndexList TriangleIDList,FGeometryScriptIndexList & MaterialIDList,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647803)

<a id="sym-649003"></a>

## UGeometryScriptLibrary_MeshMaterialFunctions::GetAllTriangleMaterialIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshMaterialFunctions.h, строка 125 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshMaterialFunctions::GetAllTriangleMaterialIDs(UDynamicMesh * TargetMesh,FGeometryScriptIndexList & MaterialIDList,bool & bHasMaterialIDs)
```

[Разбор связанной реализации](symbols-0648.md#sym-647809)

<a id="sym-649004"></a>

## UGeometryScriptLibrary_MeshMaterialFunctions::GetTrianglesByMaterialID

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshMaterialFunctions.h, строка 132 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshMaterialFunctions::GetTrianglesByMaterialID(UDynamicMesh * TargetMesh,int MaterialID,FGeometryScriptIndexList & TriangleIDList,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647811)

<a id="sym-649005"></a>

## UGeometryScriptLibrary_MeshMaterialFunctions::SetTriangleMaterialID

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshMaterialFunctions.h, строка 144 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshMaterialFunctions::SetTriangleMaterialID(UDynamicMesh * TargetMesh,int TriangleID,int MaterialID,bool & bIsValidTriangle,bool bDeferChangeNotifications=false)
```

[Разбор связанной реализации](symbols-0648.md#sym-647813)

<a id="sym-649006"></a>

## UGeometryScriptLibrary_MeshMaterialFunctions::SetAllTriangleMaterialIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshMaterialFunctions.h, строка 158 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshMaterialFunctions::SetAllTriangleMaterialIDs(UDynamicMesh * TargetMesh,FGeometryScriptIndexList TriangleMaterialIDList,bool bDeferChangeNotifications=false,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647815)

<a id="sym-649007"></a>

## UGeometryScriptLibrary_MeshMaterialFunctions::SetMaterialIDOnTriangles

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshMaterialFunctions.h, строка 172 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshMaterialFunctions::SetMaterialIDOnTriangles(UDynamicMesh * TargetMesh,FGeometryScriptIndexList TriangleIDList,int MaterialID,bool bDeferChangeNotifications=false,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647817)

<a id="sym-649008"></a>

## UGeometryScriptLibrary_MeshMaterialFunctions::SetMaterialIDForMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshMaterialFunctions.h, строка 186 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshMaterialFunctions::SetMaterialIDForMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,int MaterialID,bool bDeferChangeNotifications=false,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647819)

<a id="sym-649009"></a>

## UGeometryScriptLibrary_MeshMaterialFunctions::SetPolygroupMaterialID

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshMaterialFunctions.h, строка 202 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshMaterialFunctions::SetPolygroupMaterialID(UDynamicMesh * TargetMesh,FGeometryScriptGroupLayer GroupLayer,int PolygroupID,int MaterialID,bool & bIsValidPolygroupID,bool bDeferChangeNotifications=false,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647822)

<a id="sym-649010"></a>

## UGeometryScriptLibrary_MeshMaterialFunctions::DeleteTrianglesByMaterialID

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshMaterialFunctions.h, строка 217 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshMaterialFunctions::DeleteTrianglesByMaterialID(UDynamicMesh * TargetMesh,int MaterialID,int & NumDeleted,bool bDeferChangeNotifications=false,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647824)

<a id="sym-649011"></a>

## UGeometryScriptLibrary_MeshMaterialFunctions::CompactMaterialIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshMaterialFunctions.h, строка 233 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshMaterialFunctions::CompactMaterialIDs(UDynamicMesh * TargetMesh,TArray<UMaterialInterface * > SourceMaterialList,TArray<UMaterialInterface * > & CompactedMaterialList,bool bRemoveDuplicateMaterials=false,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647826)

<a id="sym-649012"></a>

## UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshDisconnectFaces

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshModelingFunctions.h, строка 305 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshDisconnectFaces(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,bool bAllowBowtiesInOutput=true,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647840)

<a id="sym-649013"></a>

## UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshDisconnectFacesAlongEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshModelingFunctions.h, строка 320 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshDisconnectFacesAlongEdges(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647842)

<a id="sym-649014"></a>

## UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshDuplicateFaces

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshModelingFunctions.h, строка 332 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshDuplicateFaces(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FGeometryScriptMeshSelection & NewTriangles,FGeometryScriptMeshEditPolygroupOptions GroupOptions=FGeometryScriptMeshEditPolygroupOptions (),UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647844)

<a id="sym-649015"></a>

## UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshOffset

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshModelingFunctions.h, строка 346 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshOffset(UDynamicMesh * TargetMesh,FGeometryScriptMeshOffsetOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647846)

<a id="sym-649016"></a>

## UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshShell

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshModelingFunctions.h, строка 357 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshShell(UDynamicMesh * TargetMesh,FGeometryScriptMeshOffsetOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647848)

<a id="sym-649017"></a>

## UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshLinearExtrudeFaces

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshModelingFunctions.h, строка 369 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshLinearExtrudeFaces(UDynamicMesh * TargetMesh,FGeometryScriptMeshLinearExtrudeOptions Options,FGeometryScriptMeshSelection Selection,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647851)

<a id="sym-649018"></a>

## UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshOffsetFaces

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshModelingFunctions.h, строка 381 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshOffsetFaces(UDynamicMesh * TargetMesh,FGeometryScriptMeshOffsetFacesOptions Options,FGeometryScriptMeshSelection Selection,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647855)

<a id="sym-649019"></a>

## UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshInsetOutsetFaces

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshModelingFunctions.h, строка 392 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshInsetOutsetFaces(UDynamicMesh * TargetMesh,FGeometryScriptMeshInsetOutsetFacesOptions Options,FGeometryScriptMeshSelection Selection,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647859)

<a id="sym-649020"></a>

## UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshBevelEdgeSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshModelingFunctions.h, строка 405 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshBevelEdgeSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FGeometryScriptMeshBevelSelectionOptions BevelOptions,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647862)

<a id="sym-649021"></a>

## UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshBevelSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshModelingFunctions.h, строка 419 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshBevelSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,EGeometryScriptMeshBevelSelectionMode BevelMode,FGeometryScriptMeshBevelSelectionOptions BevelOptions,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647863)

<a id="sym-649022"></a>

## UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshPolygroupBevel

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshModelingFunctions.h, строка 432 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshPolygroupBevel(UDynamicMesh * TargetMesh,FGeometryScriptMeshBevelOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647867)

<a id="sym-649023"></a>

## UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshExtrude_Compatibility_5p0

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshModelingFunctions.h, строка 454 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshExtrude_Compatibility_5p0(UDynamicMesh * TargetMesh,FGeometryScriptMeshExtrudeOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647850)

<a id="sym-649024"></a>

## UGeometryScriptLibrary_MeshNormalsFunctions::FlipNormals

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshNormalsFunctions.h, строка 83 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshNormalsFunctions::FlipNormals(UDynamicMesh * TargetMesh,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647871)

<a id="sym-649025"></a>

## UGeometryScriptLibrary_MeshNormalsFunctions::FlipTriangleSelectionNormals

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshNormalsFunctions.h, строка 95 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshNormalsFunctions::FlipTriangleSelectionNormals(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,bool bFlipTriangleOrientation=true,bool bFlipNormalDirection=true,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647873)

<a id="sym-649026"></a>

## UGeometryScriptLibrary_MeshNormalsFunctions::AutoRepairNormals

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshNormalsFunctions.h, строка 111 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshNormalsFunctions::AutoRepairNormals(UDynamicMesh * TargetMesh,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647876)

<a id="sym-649027"></a>

## UGeometryScriptLibrary_MeshNormalsFunctions::SetPerVertexNormals

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshNormalsFunctions.h, строка 121 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshNormalsFunctions::SetPerVertexNormals(UDynamicMesh * TargetMesh,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647878)

<a id="sym-649028"></a>

## UGeometryScriptLibrary_MeshNormalsFunctions::SetPerFaceNormals

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshNormalsFunctions.h, строка 131 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshNormalsFunctions::SetPerFaceNormals(UDynamicMesh * TargetMesh,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647880)

<a id="sym-649029"></a>

## UGeometryScriptLibrary_MeshNormalsFunctions::RecomputeNormals

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshNormalsFunctions.h, строка 142 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshNormalsFunctions::RecomputeNormals(UDynamicMesh * TargetMesh,FGeometryScriptCalculateNormalsOptions CalculateOptions,bool bDeferChangeNotifications=false,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647882)

<a id="sym-649030"></a>

## UGeometryScriptLibrary_MeshNormalsFunctions::RecomputeNormalsForMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshNormalsFunctions.h, строка 155 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshNormalsFunctions::RecomputeNormalsForMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FGeometryScriptCalculateNormalsOptions CalculateOptions,bool bDeferChangeNotifications=false,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647884)

<a id="sym-649031"></a>

## UGeometryScriptLibrary_MeshNormalsFunctions::ComputeSplitNormals

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshNormalsFunctions.h, строка 169 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshNormalsFunctions::ComputeSplitNormals(UDynamicMesh * TargetMesh,FGeometryScriptSplitNormalsOptions SplitOptions,FGeometryScriptCalculateNormalsOptions CalculateOptions,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647892)

<a id="sym-649032"></a>

## UGeometryScriptLibrary_MeshNormalsFunctions::SetSplitNormalsAlongSelectedEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshNormalsFunctions.h, строка 186 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshNormalsFunctions::SetSplitNormalsAlongSelectedEdges(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,bool bSplit=true,bool bRecalculateNormals=true,FGeometryScriptCalculateNormalsOptions CalculateOptions=FGeometryScriptCalculateNormalsOptions (),bool bDeferChangeNotifications=false,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647888)

<a id="sym-649033"></a>

## UGeometryScriptLibrary_MeshNormalsFunctions::SetMeshTriangleNormals

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshNormalsFunctions.h, строка 204 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshNormalsFunctions::SetMeshTriangleNormals(UDynamicMesh * TargetMesh,int TriangleID,FGeometryScriptTriangle Normals,bool & bIsValidTriangle,bool bDeferChangeNotifications=false)
```

[Разбор связанной реализации](symbols-0648.md#sym-647901)

<a id="sym-649034"></a>

## UGeometryScriptLibrary_MeshNormalsFunctions::SetMeshPerVertexNormals

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshNormalsFunctions.h, строка 217 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshNormalsFunctions::SetMeshPerVertexNormals(UDynamicMesh * TargetMesh,FGeometryScriptVectorList VertexNormalList,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647903)

<a id="sym-649035"></a>

## UGeometryScriptLibrary_MeshNormalsFunctions::GetMeshPerVertexNormals

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshNormalsFunctions.h, строка 234 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshNormalsFunctions::GetMeshPerVertexNormals(UDynamicMesh * TargetMesh,FGeometryScriptVectorList & NormalList,bool & bIsValidNormalSet,bool & bHasVertexIDGaps,bool bAverageSplitVertexValues=true)
```

[Разбор связанной реализации](symbols-0648.md#sym-647905)

<a id="sym-649036"></a>

## UGeometryScriptLibrary_MeshNormalsFunctions::GetMeshHasTangents

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshNormalsFunctions.h, строка 248 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshNormalsFunctions::GetMeshHasTangents(UDynamicMesh * TargetMesh,bool & bHasTangents,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647895)

<a id="sym-649037"></a>

## UGeometryScriptLibrary_MeshNormalsFunctions::DiscardTangents

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshNormalsFunctions.h, строка 258 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshNormalsFunctions::DiscardTangents(UDynamicMesh * TargetMesh,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647897)

<a id="sym-649038"></a>

## UGeometryScriptLibrary_MeshNormalsFunctions::ComputeTangents

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshNormalsFunctions.h, строка 268 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshNormalsFunctions::ComputeTangents(UDynamicMesh * TargetMesh,FGeometryScriptTangentsOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647899)

<a id="sym-649039"></a>

## UGeometryScriptLibrary_MeshNormalsFunctions::SetMeshPerVertexTangents

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshNormalsFunctions.h, строка 282 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshNormalsFunctions::SetMeshPerVertexTangents(UDynamicMesh * TargetMesh,FGeometryScriptVectorList TangentXList,FGeometryScriptVectorList TangentYList,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647907)

<a id="sym-649040"></a>

## UGeometryScriptLibrary_MeshNormalsFunctions::GetMeshPerVertexTangents

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshNormalsFunctions.h, строка 300 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshNormalsFunctions::GetMeshPerVertexTangents(UDynamicMesh * TargetMesh,FGeometryScriptVectorList & TangentXList,FGeometryScriptVectorList & TangentYList,bool & bIsValidTangentSet,bool & bHasVertexIDGaps,bool bAverageSplitVertexValues=true)
```

[Разбор связанной реализации](symbols-0648.md#sym-647909)

<a id="sym-649041"></a>

## UGeometryScriptLibrary_MeshNormalsFunctions::UpdateVertexNormal

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshNormalsFunctions.h, строка 330 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshNormalsFunctions::UpdateVertexNormal(UDynamicMesh * TargetMesh,int VertexID,bool bUpdateNormal,FVector NewNormal,bool bUpdateTangents,FVector NewTangentX,FVector NewTangentY,bool & bIsValidVertex,bool bMergeSplitValues,bool bDeferChangeNotifications=false)
```

[Разбор связанной реализации](symbols-0648.md#sym-647911)

<a id="sym-649042"></a>

## UGeometryScriptLibrary_MeshPolygroupFunctions::EnablePolygroups

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPolygroupFunctions.h, строка 26 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPolygroupFunctions::EnablePolygroups(UDynamicMesh * TargetMesh,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647921)

<a id="sym-649043"></a>

## UGeometryScriptLibrary_MeshPolygroupFunctions::SetNumExtendedPolygroupLayers

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPolygroupFunctions.h, строка 33 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPolygroupFunctions::SetNumExtendedPolygroupLayers(UDynamicMesh * TargetMesh,int NumLayers,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647923)

<a id="sym-649044"></a>

## UGeometryScriptLibrary_MeshPolygroupFunctions::AddNamedPolygroupLayer

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPolygroupFunctions.h, строка 48 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPolygroupFunctions::AddNamedPolygroupLayer(UDynamicMesh * TargetMesh,FName LayerName,FGeometryScriptGroupLayer & GroupLayer,bool & bAlreadyExisted,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647925)

<a id="sym-649045"></a>

## UGeometryScriptLibrary_MeshPolygroupFunctions::FindExtendedPolygroupLayerByName

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPolygroupFunctions.h, строка 65 · prototype

```
UE_API const UDynamicMesh * UGeometryScriptLibrary_MeshPolygroupFunctions::FindExtendedPolygroupLayerByName(const UDynamicMesh * TargetMesh,FName LayerName,FGeometryScriptGroupLayer & GroupLayer,EGeometryScriptSearchOutcomePins & Outcome,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647927)

<a id="sym-649046"></a>

## UGeometryScriptLibrary_MeshPolygroupFunctions::ClearPolygroups

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPolygroupFunctions.h, строка 80 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPolygroupFunctions::ClearPolygroups(UDynamicMesh * TargetMesh,FGeometryScriptGroupLayer GroupLayer,int ClearValue=0,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647929)

<a id="sym-649047"></a>

## UGeometryScriptLibrary_MeshPolygroupFunctions::CopyPolygroupsLayer

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPolygroupFunctions.h, строка 92 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPolygroupFunctions::CopyPolygroupsLayer(UDynamicMesh * TargetMesh,FGeometryScriptGroupLayer FromGroupLayer,FGeometryScriptGroupLayer ToGroupLayer,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647931)

<a id="sym-649048"></a>

## UGeometryScriptLibrary_MeshPolygroupFunctions::ConvertUVIslandsToPolygroups

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPolygroupFunctions.h, строка 106 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPolygroupFunctions::ConvertUVIslandsToPolygroups(UDynamicMesh * TargetMesh,FGeometryScriptGroupLayer GroupLayer,int UVLayer=0,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647933)

<a id="sym-649049"></a>

## UGeometryScriptLibrary_MeshPolygroupFunctions::ConvertComponentsToPolygroups

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPolygroupFunctions.h, строка 119 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPolygroupFunctions::ConvertComponentsToPolygroups(UDynamicMesh * TargetMesh,FGeometryScriptGroupLayer GroupLayer,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647935)

<a id="sym-649050"></a>

## UGeometryScriptLibrary_MeshPolygroupFunctions::ComputePolygroupsFromAngleThreshold

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPolygroupFunctions.h, строка 133 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPolygroupFunctions::ComputePolygroupsFromAngleThreshold(UDynamicMesh * TargetMesh,FGeometryScriptGroupLayer GroupLayer,float CreaseAngle=15,int MinGroupSize=2,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647937)

<a id="sym-649051"></a>

## UGeometryScriptLibrary_MeshPolygroupFunctions::ComputePolygroupsFromPolygonDetection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPolygroupFunctions.h, строка 145 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPolygroupFunctions::ComputePolygroupsFromPolygonDetection(UDynamicMesh * TargetMesh,FGeometryScriptGroupLayer GroupLayer,bool bRespectUVSeams=true,bool bRespectHardNormals=false,double QuadAdjacencyWeight=1.0,double QuadMetricClamp=1.0,int MaxSearchRounds=1,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647939)

<a id="sym-649052"></a>

## UGeometryScriptLibrary_MeshPolygroupFunctions::GetTrianglePolygroupID

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPolygroupFunctions.h, строка 164 · prototype

```
UE_API int32 UGeometryScriptLibrary_MeshPolygroupFunctions::GetTrianglePolygroupID(UDynamicMesh * TargetMesh,FGeometryScriptGroupLayer GroupLayer,int TriangleID,bool & bIsValidTriangle)
```

[Разбор связанной реализации](symbols-0648.md#sym-647941)

<a id="sym-649053"></a>

## UGeometryScriptLibrary_MeshPolygroupFunctions::DeleteTrianglesInPolygroup

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPolygroupFunctions.h, строка 178 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPolygroupFunctions::DeleteTrianglesInPolygroup(UDynamicMesh * TargetMesh,FGeometryScriptGroupLayer GroupLayer,int PolygroupID,int & NumDeleted,bool bDeferChangeNotifications=false,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647943)

<a id="sym-649054"></a>

## UGeometryScriptLibrary_MeshPolygroupFunctions::GetAllTrianglePolygroupIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPolygroupFunctions.h, строка 192 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPolygroupFunctions::GetAllTrianglePolygroupIDs(UDynamicMesh * TargetMesh,FGeometryScriptGroupLayer GroupLayer,FGeometryScriptIndexList & PolygroupIDsOut)
```

[Разбор связанной реализации](symbols-0648.md#sym-647945)

<a id="sym-649055"></a>

## UGeometryScriptLibrary_MeshPolygroupFunctions::GetPolygroupIDsInMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPolygroupFunctions.h, строка 202 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPolygroupFunctions::GetPolygroupIDsInMesh(UDynamicMesh * TargetMesh,FGeometryScriptGroupLayer GroupLayer,FGeometryScriptIndexList & PolygroupIDsOut)
```

[Разбор связанной реализации](symbols-0648.md#sym-647947)

<a id="sym-649056"></a>

## UGeometryScriptLibrary_MeshPolygroupFunctions::GetPolyGroupBoundingBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPolygroupFunctions.h, строка 216 · prototype

```
UE_API const UDynamicMesh * UGeometryScriptLibrary_MeshPolygroupFunctions::GetPolyGroupBoundingBox(const UDynamicMesh * TargetMesh,FGeometryScriptGroupLayer GroupLayer,int32 GroupID,FBox & Bounds)
```

[Разбор связанной реализации](symbols-0648.md#sym-647949)

<a id="sym-649057"></a>

## UGeometryScriptLibrary_MeshPolygroupFunctions::GetPolyGroupUVBoundingBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPolygroupFunctions.h, строка 231 · prototype

```
UE_API const UDynamicMesh * UGeometryScriptLibrary_MeshPolygroupFunctions::GetPolyGroupUVBoundingBox(const UDynamicMesh * TargetMesh,FGeometryScriptGroupLayer GroupLayer,int32 GroupID,int32 UVChannel,FBox2D & UVBounds)
```

[Разбор связанной реализации](symbols-0648.md#sym-647951)

<a id="sym-649058"></a>

## UGeometryScriptLibrary_MeshPolygroupFunctions::GetPolyGroupUVCentroid

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPolygroupFunctions.h, строка 248 · prototype

```
UE_API const UDynamicMesh * UGeometryScriptLibrary_MeshPolygroupFunctions::GetPolyGroupUVCentroid(const UDynamicMesh * TargetMesh,FGeometryScriptGroupLayer GroupLayer,int32 GroupID,int32 UVChannel,FVector2D & Centroid,bool & bIsValid)
```

[Разбор связанной реализации](symbols-0648.md#sym-647953)

<a id="sym-649059"></a>

## UGeometryScriptLibrary_MeshPolygroupFunctions::GetTrianglesInPolygroup

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPolygroupFunctions.h, строка 260 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPolygroupFunctions::GetTrianglesInPolygroup(UDynamicMesh * TargetMesh,FGeometryScriptGroupLayer GroupLayer,int PolygroupID,FGeometryScriptIndexList & TriangleIDsOut)
```

[Разбор связанной реализации](symbols-0648.md#sym-647955)

<a id="sym-649060"></a>

## UGeometryScriptLibrary_MeshPolygroupFunctions::SetPolygroupForMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPolygroupFunctions.h, строка 276 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPolygroupFunctions::SetPolygroupForMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptGroupLayer GroupLayer,FGeometryScriptMeshSelection Selection,int & SetPolygroupIDOut,int SetPolygroupID=0,bool bGenerateNewPolygroup=false,bool bDeferChangeNotifications=false)
```

[Разбор связанной реализации](symbols-0648.md#sym-647957)

<a id="sym-649061"></a>

## UGeometryScriptLibrary_MeshPoolFunctions::GetGlobalMeshPool

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPoolFunctions.h, строка 23 · prototype

```
UE_API UDynamicMeshPool * UGeometryScriptLibrary_MeshPoolFunctions::GetGlobalMeshPool()
```

[Разбор связанной реализации](symbols-0648.md#sym-647961)

<a id="sym-649062"></a>

## UGeometryScriptLibrary_MeshPoolFunctions::DiscardGlobalMeshPool

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPoolFunctions.h, строка 27 · prototype

```
UE_API void UGeometryScriptLibrary_MeshPoolFunctions::DiscardGlobalMeshPool()
```

[Разбор связанной реализации](symbols-0648.md#sym-647962)

Комментарий исходника

```
Fully clear/destroy the current global mesh pool, allowing it and all its meshes to be garbage collected
```

<a id="sym-649063"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 168 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendBox(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float DimensionX=100,float DimensionY=100,float DimensionZ=100,int32 StepsX=0,int32 StepsY=0,int32 StepsZ=0,EGeometryScriptPrimitiveOriginMode Origin=EGeometryScriptPrimitiveOriginMode::Base,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647981)

<a id="sym-649064"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendBoxWithCollision

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 187 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendBoxWithCollision(UDynamicMesh * TargetMesh,FGeometryScriptSimpleCollision & SimpleCollision,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float DimensionX=100,float DimensionY=100,float DimensionZ=100,int32 StepsX=0,int32 StepsY=0,int32 StepsZ=0,EGeometryScriptPrimitiveOriginMode Origin=EGeometryScriptPrimitiveOriginMode::Base,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647982)

<a id="sym-649065"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendBoundingBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 206 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendBoundingBox(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,FBox Box,int32 StepsX=0,int32 StepsY=0,int32 StepsZ=0,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647983)

<a id="sym-649066"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendOrientedBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 221 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendOrientedBox(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,FOrientedBox Box,int32 StepsX=0,int32 StepsY=0,int32 StepsZ=0,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647985)

<a id="sym-649067"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendOrientedBoxWithCollision

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 237 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendOrientedBoxWithCollision(UDynamicMesh * TargetMesh,FGeometryScriptSimpleCollision & SimpleCollision,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,FOrientedBox Box,int32 StepsX=0,int32 StepsY=0,int32 StepsZ=0,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647986)

<a id="sym-649068"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendBoundingBoxWithCollision

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 254 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendBoundingBoxWithCollision(UDynamicMesh * TargetMesh,FGeometryScriptSimpleCollision & SimpleCollision,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,FBox Box,int32 StepsX=0,int32 StepsY=0,int32 StepsZ=0,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647984)

<a id="sym-649069"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSphereLatLong

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 271 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSphereLatLong(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float Radius=50,int32 StepsPhi=10,int32 StepsTheta=16,EGeometryScriptPrimitiveOriginMode Origin=EGeometryScriptPrimitiveOriginMode::Center,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647987)

<a id="sym-649070"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSphereLatLongWithCollision

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 288 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSphereLatLongWithCollision(UDynamicMesh * TargetMesh,FGeometryScriptSimpleCollision & SimpleCollision,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float Radius=50,int32 StepsPhi=10,int32 StepsTheta=16,EGeometryScriptPrimitiveOriginMode Origin=EGeometryScriptPrimitiveOriginMode::Center,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647988)

<a id="sym-649071"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSphereBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 304 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSphereBox(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float Radius=50,int32 StepsX=6,int32 StepsY=6,int32 StepsZ=6,EGeometryScriptPrimitiveOriginMode Origin=EGeometryScriptPrimitiveOriginMode::Center,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647989)

<a id="sym-649072"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSphereBoxWithCollision

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 322 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSphereBoxWithCollision(UDynamicMesh * TargetMesh,FGeometryScriptSimpleCollision & SimpleCollision,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float Radius=50,int32 StepsX=6,int32 StepsY=6,int32 StepsZ=6,EGeometryScriptPrimitiveOriginMode Origin=EGeometryScriptPrimitiveOriginMode::Center,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647990)

<a id="sym-649073"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendCapsule

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 339 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendCapsule(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float Radius=30,float LineLength=75,int32 HemisphereSteps=5,int32 CircleSteps=8,int32 SegmentSteps=0,EGeometryScriptPrimitiveOriginMode Origin=EGeometryScriptPrimitiveOriginMode::Base,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647991)

<a id="sym-649074"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendCapsuleWithCollision

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 358 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendCapsuleWithCollision(UDynamicMesh * TargetMesh,FGeometryScriptSimpleCollision & SimpleCollision,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float Radius=30,float LineLength=75,int32 HemisphereSteps=5,int32 CircleSteps=8,int32 SegmentSteps=0,EGeometryScriptPrimitiveOriginMode Origin=EGeometryScriptPrimitiveOriginMode::Base,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647992)

<a id="sym-649075"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendCapsule

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 373 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendCapsule(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float Radius=30,float LineLength=75,int32 HemisphereSteps=5,int32 CircleSteps=8,EGeometryScriptPrimitiveOriginMode Origin=EGeometryScriptPrimitiveOriginMode::Base,UGeometryScriptDebug * Debug=nullptr)
```

Возвращает результат AppendCapsule с аргументами TargetMesh, PrimitiveOptions, Transform, Radius, LineLength, HemisphereSteps, CircleSteps, 0, Origin, Debug. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–385

```
384 Возвращает AppendCapsule(TargetMesh, PrimitiveOptions, Transform, Radius, LineLength, HemisphereSteps, CircleSteps, 0, Origin, Debug)
```

<a id="sym-649076"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendCylinder

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 392 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendCylinder(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float Radius=50,float Height=100,int32 RadialSteps=12,int32 HeightSteps=0,bool bCapped=true,EGeometryScriptPrimitiveOriginMode Origin=EGeometryScriptPrimitiveOriginMode::Base,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647993)

<a id="sym-649077"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendCone

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 409 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendCone(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float BaseRadius=50,float TopRadius=5,float Height=100,int32 RadialSteps=12,int32 HeightSteps=4,bool bCapped=true,EGeometryScriptPrimitiveOriginMode Origin=EGeometryScriptPrimitiveOriginMode::Base,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647994)

<a id="sym-649078"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendTorus

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 427 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendTorus(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,FGeometryScriptRevolveOptions RevolveOptions,float MajorRadius=50,float MinorRadius=25,int32 MajorSteps=16,int32 MinorSteps=8,EGeometryScriptPrimitiveOriginMode Origin=EGeometryScriptPrimitiveOriginMode::Base,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647995)

<a id="sym-649079"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRevolvePolygon

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 446 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRevolvePolygon(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const TArray<FVector2D> & PolygonVertices,FGeometryScriptRevolveOptions RevolveOptions,float Radius=100,int32 Steps=8,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647996)

<a id="sym-649080"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSpiralRevolvePolygon

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 461 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSpiralRevolvePolygon(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const TArray<FVector2D> & PolygonVertices,FGeometryScriptRevolveOptions RevolveOptions,float Radius=100,int Steps=18,float RisePerRevolution=50,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-647998)

<a id="sym-649081"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRevolvePath

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 477 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRevolvePath(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const TArray<FVector2D> & PathVertices,FGeometryScriptRevolveOptions RevolveOptions,int32 Steps=8,bool bCapped=true,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0648.md#sym-648000)

<a id="sym-649082"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSweepPolyline

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 503 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSweepPolyline(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const TArray<FVector2D> & PolylineVertices,const TArray<FTransform> & SweepPath,const TArray<float> & PolylineTexParamU,const TArray<float> & SweepPathTexParamV,bool bLoop=false,float StartScale=1.0f,float EndScale=1.0f,float RotationAngleDeg=0.0f,float MiterLimit=1.0f,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648002)

<a id="sym-649083"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSimpleExtrudePolygon

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 524 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSimpleExtrudePolygon(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const TArray<FVector2D> & PolygonVertices,float Height=100,int32 HeightSteps=0,bool bCapped=true,EGeometryScriptPrimitiveOriginMode Origin=EGeometryScriptPrimitiveOriginMode::Base,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648003)

<a id="sym-649084"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSimpleSweptPolygon

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 548 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSimpleSweptPolygon(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const TArray<FVector2D> & PolygonVertices,const TArray<FVector> & SweepPath,bool bLoop=false,bool bCapped=true,float StartScale=1.0f,float EndScale=1.0f,float RotationAngleDeg=0.0f,float MiterLimit=1.0f,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648004)

<a id="sym-649085"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSweepPolygon

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 577 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSweepPolygon(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const TArray<FVector2D> & PolygonVertices,const TArray<FTransform> & SweepPath,bool bLoop=false,bool bCapped=true,float StartScale=1.0f,float EndScale=1.0f,float RotationAngleDeg=0.0f,float MiterLimit=1.0f,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648005)

<a id="sym-649086"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRectangleXY

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 597 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRectangleXY(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float DimensionX=100,float DimensionY=100,int32 StepsWidth=0,int32 StepsHeight=0,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648006)

<a id="sym-649087"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRoundRectangleXY

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 612 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRoundRectangleXY(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float DimensionX=100,float DimensionY=100,float CornerRadius=5,int32 StepsWidth=0,int32 StepsHeight=0,int32 StepsRound=4,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648008)

<a id="sym-649088"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendDisc

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 629 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendDisc(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float Radius=50,int32 AngleSteps=16,int32 SpokeSteps=0,float StartAngle=0,float EndAngle=360,float HoleRadius=0,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648010)

<a id="sym-649089"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendTriangulatedPolygon

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 648 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendTriangulatedPolygon(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const TArray<FVector2D> & PolygonVertices,bool bAllowSelfIntersections=true,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648012)

<a id="sym-649090"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendTriangulatedPolygon3D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 664 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendTriangulatedPolygon3D(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const TArray<FVector> & PolygonVertices3D,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648011)

<a id="sym-649091"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendLinearStairs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 676 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendLinearStairs(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float StepWidth=100.0f,float StepHeight=20.0f,float StepDepth=30.0f,int NumSteps=8,bool bFloating=false,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648014)

<a id="sym-649092"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendCurvedStairs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 692 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendCurvedStairs(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float StepWidth=100.0f,float StepHeight=20.0f,float InnerRadius=150.0f,float CurveAngle=90.0f,int NumSteps=8,bool bFloating=false,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648015)

<a id="sym-649093"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendVoronoiDiagram2D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 709 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendVoronoiDiagram2D(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const TArray<FVector2D> & VoronoiSites,FGeometryScriptVoronoiOptions VoronoiOptions,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648016)

<a id="sym-649094"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendDelaunayTriangulation2D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 725 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendDelaunayTriangulation2D(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const TArray<FVector2D> & VertexPositions,const TArray<FIntPoint> & ConstrainedEdges,FGeometryScriptConstrainedDelaunayTriangulationOptions TriangulationOptions,TArray<int32> & PositionsToVertexIDs,bool & bHasDuplicateVertices,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648018)

<a id="sym-649095"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::CreateConstrainedEdgesLoop

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 742 · prototype

```
UE_API TArray<FIntPoint> UGeometryScriptLibrary_MeshPrimitiveFunctions::CreateConstrainedEdgesLoop(int32 NumVertices,int32 Start=0)
```

[Разбор связанной реализации](symbols-0649.md#sym-648020)

Комментарий исходника

```
Intended for use with AppendDelaunayTriangulation2D:
Create a loop of edges through sequential vertices
e.g., a Loop(3,0) will construct edges (2,0), (0,1) and (1,2)
```

<a id="sym-649096"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::CreateConstrainedEdgesChain

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 750 · prototype

```
UE_API TArray<FIntPoint> UGeometryScriptLibrary_MeshPrimitiveFunctions::CreateConstrainedEdgesChain(int32 NumVertices,int32 Start=0)
```

[Разбор связанной реализации](symbols-0649.md#sym-648021)

Комментарий исходника

```
Intended for use with AppendDelaunayTriangulation2D:
Create a chain of edges through sequential vertices
e.g., a Chain(3,0) will construct edges (0,1) and (1,2)
```

<a id="sym-649097"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendPolygonListTriangulation

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 760 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendPolygonListTriangulation(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,FGeometryScriptGeneralPolygonList PolygonList,FGeometryScriptPolygonsTriangulationOptions TriangulationOptions,bool & bTriangulationError,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648022)

<a id="sym-649098"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSimpleCollisionShapes

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 776 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSimpleCollisionShapes(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const FGeometryScriptSimpleCollision & SimpleCollision,FGeometryScriptSimpleCollisionTriangulationOptions TriangulationOptions,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648023)

<a id="sym-649099"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSphereCovering

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 790 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSphereCovering(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,const FGeometryScriptSphereCovering & SphereCovering,int32 StepsX=6,int32 StepsY=6,int32 StepsZ=6,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648025)

<a id="sym-649100"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRectangle_Compatibility_5_0

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 821 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRectangle_Compatibility_5_0(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float DimensionX=100,float DimensionY=100,int32 StepsWidth=0,int32 StepsHeight=0,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648007)

<a id="sym-649101"></a>

## UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRoundRectangle_Compatibility_5_0

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshPrimitiveFunctions.h, строка 839 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRoundRectangle_Compatibility_5_0(UDynamicMesh * TargetMesh,FGeometryScriptPrimitiveOptions PrimitiveOptions,FTransform Transform,float DimensionX=100,float DimensionY=100,float CornerRadius=5,int32 StepsWidth=0,int32 StepsHeight=0,int32 StepsRound=4,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648009)

<a id="sym-649102"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetMeshInfoString

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 25 · prototype

```
UE_API FString UGeometryScriptLibrary_MeshQueryFunctions::GetMeshInfoString(UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0649.md#sym-648032)

Комментарий исходника

```
Returns information about the Target Mesh, such as the vertex and triangle count as well as some attribute information.
```

<a id="sym-649103"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetIsDenseMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 32 · prototype

```
UE_API bool UGeometryScriptLibrary_MeshQueryFunctions::GetIsDenseMesh(UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0649.md#sym-648034)

Комментарий исходника

```
Returns true if the mesh is dense. For example, no gaps in Vertex IDs or Triangle IDs.
Note if a mesh is not dense, the Compact Mesh node can be used to removed the gaps.
```

<a id="sym-649104"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetMeshHasAttributeSet

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 38 · prototype

```
UE_API bool UGeometryScriptLibrary_MeshQueryFunctions::GetMeshHasAttributeSet(UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0649.md#sym-648036)

Комментарий исходника

```
Returns true if the Target Mesh has attributes enabled.
```

<a id="sym-649105"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetMeshBoundingBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 44 · prototype

```
UE_API FBox UGeometryScriptLibrary_MeshQueryFunctions::GetMeshBoundingBox(UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0649.md#sym-648038)

Комментарий исходника

```
Computes the bounding box of the mesh vertices in the local space of the mesh.
```

<a id="sym-649106"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetMeshVolumeArea

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 50 · prototype

```
UE_API void UGeometryScriptLibrary_MeshQueryFunctions::GetMeshVolumeArea(UDynamicMesh * TargetMesh,float & SurfaceArea,float & Volume)
```

[Разбор связанной реализации](symbols-0649.md#sym-648040)

Комментарий исходника

```
Computes the volume and area of the mesh.
```

<a id="sym-649107"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetMeshVolumeAreaCenter

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 56 · prototype

```
UE_API void UGeometryScriptLibrary_MeshQueryFunctions::GetMeshVolumeAreaCenter(UDynamicMesh * TargetMesh,float & SurfaceArea,float & Volume,FVector & CenterOfMass)
```

[Разбор связанной реализации](symbols-0649.md#sym-648042)

Комментарий исходника

```
Computes the volume, area and center-of-mass of the mesh.
```

<a id="sym-649108"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetIsClosedMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 62 · prototype

```
UE_API bool UGeometryScriptLibrary_MeshQueryFunctions::GetIsClosedMesh(UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0649.md#sym-648044)

Комментарий исходника

```
Returns true if the mesh is closed, such as no topological boundary edges.
```

<a id="sym-649109"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumOpenBorderLoops

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 68 · prototype

```
UE_API int32 UGeometryScriptLibrary_MeshQueryFunctions::GetNumOpenBorderLoops(UDynamicMesh * TargetMesh,bool & bAmbiguousTopologyFound)
```

[Разбор связанной реализации](symbols-0649.md#sym-648048)

Комментарий исходника

```
Returns the number of open border loops, such as "holes" in the mesh.
```

<a id="sym-649110"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumOpenBorderEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 74 · prototype

```
UE_API int32 UGeometryScriptLibrary_MeshQueryFunctions::GetNumOpenBorderEdges(UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0649.md#sym-648046)

Комментарий исходника

```
Returns the number of topological boundary edges in the mesh, i.e counts edges that only have one adjacent triangle.
```

<a id="sym-649111"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumConnectedComponents

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 80 · prototype

```
UE_API int32 UGeometryScriptLibrary_MeshQueryFunctions::GetNumConnectedComponents(UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0649.md#sym-648050)

Комментарий исходника

```
Returns the number of separate connected islands (components) in the mesh, such as "triangle patches" internally connected by shared edges.
```

<a id="sym-649112"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumTriangleIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 90 · prototype

```
UE_API int32 UGeometryScriptLibrary_MeshQueryFunctions::GetNumTriangleIDs(UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0649.md#sym-648052)

Комментарий исходника

```
Gets the number of Triangle IDs in the mesh. This may be larger than the Triangle Count if the mesh is not dense, even after deleting triangles.
```

<a id="sym-649113"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetHasTriangleIDGaps

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 96 · prototype

```
UE_API bool UGeometryScriptLibrary_MeshQueryFunctions::GetHasTriangleIDGaps(UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0649.md#sym-648054)

Комментарий исходника

```
Returns true if there are gaps in the Triangle ID list, such that Get Num Triangle IDs is greater than Get Triangle Count.
```

<a id="sym-649114"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::IsValidTriangleID

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 102 · prototype

```
UE_API bool UGeometryScriptLibrary_MeshQueryFunctions::IsValidTriangleID(UDynamicMesh * TargetMesh,int32 TriangleID)
```

[Разбор связанной реализации](symbols-0649.md#sym-648056)

Комментарий исходника

```
Returns true if Triangle ID refers to a valid Triangle in the Target Mesh.
```

<a id="sym-649115"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllTriangleIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 110 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetAllTriangleIDs(UDynamicMesh * TargetMesh,FGeometryScriptIndexList & TriangleIDList,bool & bHasTriangleIDGaps)
```

[Разбор связанной реализации](symbols-0649.md#sym-648058)

<a id="sym-649116"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleIndices

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 118 · prototype

```
UE_API FIntVector UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleIndices(UDynamicMesh * TargetMesh,int32 TriangleID,bool & bIsValidTriangle)
```

[Разбор связанной реализации](symbols-0649.md#sym-648060)

Комментарий исходника

```
Returns the Vertex ID triplet for the specified Triangle.
@param TriangleID indicates the triangle to query on the Target Mesh.
@param bIsValidTriangle will be false on return if the Triangle ID does not exist in the Target Mesh, in that case the returned vertex triplet will be (-1, -1, -1).
```

<a id="sym-649117"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllTriangleIndices

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 127 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetAllTriangleIndices(UDynamicMesh * TargetMesh,FGeometryScriptTriangleList & TriangleList,bool bSkipGaps,bool & bHasTriangleIDGaps)
```

[Разбор связанной реализации](symbols-0649.md#sym-648062)

<a id="sym-649118"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetTrianglePositions

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 134 · prototype

```
UE_API void UGeometryScriptLibrary_MeshQueryFunctions::GetTrianglePositions(UDynamicMesh * TargetMesh,int32 TriangleID,bool & bIsValidTriangle,FVector & Vertex1,FVector & Vertex2,FVector & Vertex3)
```

[Разбор связанной реализации](symbols-0649.md#sym-648064)

Комментарий исходника

```
Returns the 3D positions (in the mesh local space) of the three vertices of the requested triangle.
If the Triangle ID is not an element of the Target Mesh, all three vertices will be returned as (0, 0, 0) and bIsValidTriangle will be set to false.
```

<a id="sym-649119"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTrianglePosition

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 143 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTrianglePosition(UDynamicMesh * TargetMesh,int32 TriangleID,FVector BarycentricCoords,bool & bIsValidTriangle,FVector & InterpolatedPosition)
```

[Разбор связанной реализации](symbols-0649.md#sym-648066)

<a id="sym-649120"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleFaceNormal

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 152 · prototype

```
UE_API FVector UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleFaceNormal(UDynamicMesh * TargetMesh,int32 TriangleID,bool & bIsValidTriangle)
```

[Разбор связанной реализации](symbols-0649.md#sym-648068)

<a id="sym-649121"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::ComputeTriangleBarycentricCoords

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 164 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::ComputeTriangleBarycentricCoords(UDynamicMesh * TargetMesh,int32 TriangleID,bool & bIsValidTriangle,FVector Point,FVector & Vertex1,FVector & Vertex2,FVector & Vertex3,FVector & BarycentricCoords)
```

[Разбор связанной реализации](symbols-0649.md#sym-648070)

<a id="sym-649122"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetVertexCount

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 179 · prototype

```
UE_API int32 UGeometryScriptLibrary_MeshQueryFunctions::GetVertexCount(UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0649.md#sym-648072)

Комментарий исходника

```
Gets the number of vertices in the mesh. Note this may be less than the number of Vertex IDs used as some vertices may have been deleted.
```

<a id="sym-649123"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumVertexIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 185 · prototype

```
UE_API int32 UGeometryScriptLibrary_MeshQueryFunctions::GetNumVertexIDs(UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0649.md#sym-648074)

Комментарий исходника

```
Gets the number of Vertex IDs in the mesh, which may be larger than the Vertex Count, if the mesh is not dense (e.g.  after deleting vertices).
```

<a id="sym-649124"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetHasVertexIDGaps

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 191 · prototype

```
UE_API bool UGeometryScriptLibrary_MeshQueryFunctions::GetHasVertexIDGaps(UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0649.md#sym-648076)

Комментарий исходника

```
Returns true if there are gaps in the Vertex ID list. For example, Get Number of Vertex IDs is greater than Get Vertex Count.
```

<a id="sym-649125"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::IsValidVertexID

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 197 · prototype

```
UE_API bool UGeometryScriptLibrary_MeshQueryFunctions::IsValidVertexID(UDynamicMesh * TargetMesh,int32 VertexID)
```

[Разбор связанной реализации](symbols-0649.md#sym-648078)

Комментарий исходника

```
Returns true if Vertex ID refers to a valid vertex in the Target Mesh.
```

<a id="sym-649126"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllVertexIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 204 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetAllVertexIDs(UDynamicMesh * TargetMesh,FGeometryScriptIndexList & VertexIDList,bool & bHasVertexIDGaps)
```

[Разбор связанной реализации](symbols-0649.md#sym-648080)

<a id="sym-649127"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetVertexPosition

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 210 · prototype

```
UE_API FVector UGeometryScriptLibrary_MeshQueryFunctions::GetVertexPosition(UDynamicMesh * TargetMesh,int32 VertexID,bool & bIsValidVertex)
```

[Разбор связанной реализации](symbols-0649.md#sym-648082)

Комментарий исходника

```
Gets the 3D position of a mesh vertex in the mesh local space, by Vertex ID.
```

<a id="sym-649128"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllVertexPositions

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 220 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetAllVertexPositions(UDynamicMesh * TargetMesh,FGeometryScriptVectorList & PositionList,bool bSkipGaps,bool & bHasVertexIDGaps)
```

[Разбор связанной реализации](symbols-0649.md#sym-648084)

<a id="sym-649129"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllVertexPositionsAtEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 233 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetAllVertexPositionsAtEdges(UDynamicMesh * TargetMesh,const FGeometryScriptIndexList & EdgeIDs,FGeometryScriptVectorList & Start,FGeometryScriptVectorList & End)
```

[Разбор связанной реализации](symbols-0649.md#sym-648091)

<a id="sym-649130"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetVertexConnectedTriangles

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 240 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetVertexConnectedTriangles(UDynamicMesh * TargetMesh,int32 VertexID,TArray<int32> & Triangles)
```

[Разбор связанной реализации](symbols-0649.md#sym-648086)

<a id="sym-649131"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetVertexConnectedVertices

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 247 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetVertexConnectedVertices(UDynamicMesh * TargetMesh,int32 VertexID,TArray<int32> & Vertices)
```

[Разбор связанной реализации](symbols-0649.md#sym-648088)

<a id="sym-649132"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumUVSets

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 257 · prototype

```
UE_API int32 UGeometryScriptLibrary_MeshQueryFunctions::GetNumUVSets(UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0649.md#sym-648093)

Комментарий исходника

```
Gets the number of UV Channels on the Target Mesh.
```

<a id="sym-649133"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetUVSetBoundingBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 263 · prototype

```
UE_API FBox2D UGeometryScriptLibrary_MeshQueryFunctions::GetUVSetBoundingBox(UDynamicMesh * TargetMesh,int UVSetIndex,bool & bIsValidUVSet,bool & bUVSetIsEmpty)
```

[Разбор связанной реализации](symbols-0649.md#sym-648095)

Комментарий исходника

```
Gets the 2D bounding box of all UVs in the UV Channel.  If the UV Channel does not exist, or if the UV Channel is empty, the resulting box will be invalid.
```

<a id="sym-649134"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetMeshUVArea

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 277 · prototype

```
UE_API double UGeometryScriptLibrary_MeshQueryFunctions::GetMeshUVArea(UDynamicMesh * TargetMesh,int UVChannel,bool & bIsValidUVChannel)
```

[Разбор связанной реализации](symbols-0649.md#sym-648097)

Комментарий исходника

```
Gets the area of triangles in UV space for the given UV Channel.

@param TargetMesh The mesh to query.
@param UVChannel The UV channel to query
@param bIsValidUVChannel True, if the mesh has UVs for the given UVSetIndex.
@return The number of UV islands
```

<a id="sym-649135"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 286 · prototype

```
UE_API void UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleUVs(UDynamicMesh * TargetMesh,int32 UVSetIndex,int32 TriangleID,FVector2D & UV1,FVector2D & UV2,FVector2D & UV3,bool & bHaveValidUVs)
```

[Разбор связанной реализации](symbols-0649.md#sym-648099)

Комментарий исходника

```
Returns the UV values associated with the three vertices of the triangle in the specified UV Channel.
If the Triangle does not exist in the mesh or if no UVs are set in the specified UV Channel for the triangle, the resulting values will be (0,0) and bHaveValidUVs will be set to false.
```

<a id="sym-649136"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllSplitUVsAtVertex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 295 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetAllSplitUVsAtVertex(UDynamicMesh * TargetMesh,int32 UVSetIndex,int32 VertexID,TArray<int32> & ElementIDs,TArray<FVector2D> & ElementUVs,bool & bHaveValidUVs)
```

[Разбор связанной реализации](symbols-0649.md#sym-648101)

<a id="sym-649137"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleUV

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 304 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleUV(UDynamicMesh * TargetMesh,int32 UVSetIndex,int32 TriangleID,FVector BarycentricCoords,bool & bTriHasValidUVs,FVector2D & InterpolatedUV)
```

[Разбор связанной реализации](symbols-0649.md#sym-648104)

<a id="sym-649138"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetAllUVSeamEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 324 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetAllUVSeamEdges(UDynamicMesh * TargetMesh,int32 UVSetIndex,bool & bHaveValidUVs,FGeometryScriptIndexList & ElementIDs)
```

[Разбор связанной реализации](symbols-0649.md#sym-648106)

<a id="sym-649139"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumUVIslands

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 335 · prototype

```
UE_API int32 UGeometryScriptLibrary_MeshQueryFunctions::GetNumUVIslands(UDynamicMesh * TargetMesh,int32 UVChannel,bool & bIsValidUVChannel)
```

[Разбор связанной реализации](symbols-0649.md#sym-648108)

Комментарий исходника

```
Returns the number of UV islands in a given UV channel.

@param TargetMesh The mesh to query.
@param UVChannel The UV channel to query
@param bIsValidUVChannel True, if the mesh has UVs for the given UVSetIndex.
@return The number of UV islands
```

<a id="sym-649140"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetHasTriangleNormals

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 349 · prototype

```
UE_API bool UGeometryScriptLibrary_MeshQueryFunctions::GetHasTriangleNormals(UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0649.md#sym-648111)

Комментарий исходника

```
@return true if the TargetMesh has the Normals Attribute enabled (which allows for storing split normals)
```

<a id="sym-649141"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleNormals

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 358 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleNormals(UDynamicMesh * TargetMesh,int32 TriangleID,FVector & Normal1,FVector & Normal2,FVector & Normal3,bool & bTriHasValidNormals)
```

[Разбор связанной реализации](symbols-0649.md#sym-648113)

<a id="sym-649142"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleNormal

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 373 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleNormal(UDynamicMesh * TargetMesh,int32 TriangleID,FVector BarycentricCoords,bool & bTriHasValidNormals,FVector & InterpolatedNormal)
```

[Разбор связанной реализации](symbols-0649.md#sym-648115)

<a id="sym-649143"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleNormalTangents

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 387 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleNormalTangents(UDynamicMesh * TargetMesh,int32 TriangleID,bool & bTriHasValidElements,FGeometryScriptTriangle & Normals,FGeometryScriptTriangle & Tangents,FGeometryScriptTriangle & BiTangents)
```

[Разбор связанной реализации](symbols-0649.md#sym-648117)

<a id="sym-649144"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleNormalTangents

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 401 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleNormalTangents(UDynamicMesh * TargetMesh,int32 TriangleID,FVector BarycentricCoords,bool & bTriHasValidElements,FVector & InterpolatedNormal,FVector & InterpolatedTangent,FVector & InterpolatedBiTangent)
```

[Разбор связанной реализации](symbols-0649.md#sym-648119)

<a id="sym-649145"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetHasVertexColors

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 420 · prototype

```
UE_API bool UGeometryScriptLibrary_MeshQueryFunctions::GetHasVertexColors(UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0649.md#sym-648121)

Комментарий исходника

```
@return true if the TargetMesh has the Vertex Colors attribute enabled
```

<a id="sym-649146"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleVertexColors

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 429 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleVertexColors(UDynamicMesh * TargetMesh,int32 TriangleID,FLinearColor & Color1,FLinearColor & Color2,FLinearColor & Color3,bool & bTriHasValidVertexColors)
```

[Разбор связанной реализации](symbols-0649.md#sym-648123)

<a id="sym-649147"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleVertexColor

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 444 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleVertexColor(UDynamicMesh * TargetMesh,int32 TriangleID,FVector BarycentricCoords,FLinearColor DefaultColor,bool & bTriHasValidVertexColors,FLinearColor & InterpolatedColor)
```

[Разбор связанной реализации](symbols-0649.md#sym-648125)

<a id="sym-649148"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetHasMaterialIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 461 · prototype

```
UE_API bool UGeometryScriptLibrary_MeshQueryFunctions::GetHasMaterialIDs(UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0649.md#sym-648127)

Комментарий исходника

```
Returns true if the mesh has Material IDs available/enabled.
```

<a id="sym-649149"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetHasPolygroups

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 472 · prototype

```
UE_API bool UGeometryScriptLibrary_MeshQueryFunctions::GetHasPolygroups(UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0649.md#sym-648129)

Комментарий исходника

```
Returns true if the mesh has a standard PolyGroup Layer.
```

<a id="sym-649150"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetNumExtendedPolygroupLayers

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 478 · prototype

```
UE_API int UGeometryScriptLibrary_MeshQueryFunctions::GetNumExtendedPolygroupLayers(UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0649.md#sym-648131)

Комментарий исходника

```
Returns the count of extended PolyGroup Layers.
```

<a id="sym-649151"></a>

## UGeometryScriptLibrary_MeshQueryFunctions::GetWeightMapHandle

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshQueryFunctions.h, строка 486 · prototype

```
UE_API FGeometryScriptWeightMapHandle UGeometryScriptLibrary_MeshQueryFunctions::GetWeightMapHandle(UDynamicMesh * TargetMesh,FName Name,EGeometryScriptSearchOutcomePins & FoundWeights)
```

[Разбор связанной реализации](symbols-0649.md#sym-648133)

<a id="sym-649152"></a>

## UGeometryScriptLibrary_RemeshingFunctions::ApplyUniformRemesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshRemeshFunctions.h, строка 182 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_RemeshingFunctions::ApplyUniformRemesh(UDynamicMesh * TargetMesh,FGeometryScriptRemeshOptions RemeshOptions,FGeometryScriptUniformRemeshOptions UniformOptions,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648137)

<a id="sym-649153"></a>

## UGeometryScriptLibrary_RemeshingFunctions::ApplyAdaptiveRemesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshRemeshFunctions.h, строка 190 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_RemeshingFunctions::ApplyAdaptiveRemesh(UDynamicMesh * TargetMesh,FGeometryScriptRemeshOptions RemeshOptions,FGeometryScriptAdaptiveRemeshOptions AdaptiveOptions,FGeometryScriptWeightMapHandle WeightMapHandle,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648139)

<a id="sym-649154"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::CompactMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshRepairFunctions.h, строка 225 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::CompactMesh(UDynamicMesh * TargetMesh,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648142)

<a id="sym-649155"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::RemoveUnusedVertices

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshRepairFunctions.h, строка 234 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::RemoveUnusedVertices(UDynamicMesh * TargetMesh,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648144)

<a id="sym-649156"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::SnapMeshOpenBoundaries

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshRepairFunctions.h, строка 244 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::SnapMeshOpenBoundaries(UDynamicMesh * TargetMesh,FGeometryScriptSnapBoundariesOptions SnapOptions,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648146)

<a id="sym-649157"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::ResolveMeshTJunctions

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshRepairFunctions.h, строка 255 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::ResolveMeshTJunctions(UDynamicMesh * TargetMesh,FGeometryScriptResolveTJunctionOptions ResolveOptions,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648148)

<a id="sym-649158"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::WeldMeshEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshRepairFunctions.h, строка 265 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::WeldMeshEdges(UDynamicMesh * TargetMesh,FGeometryScriptWeldEdgesOptions WeldOptions,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648150)

<a id="sym-649159"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::FillAllMeshHoles

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshRepairFunctions.h, строка 278 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::FillAllMeshHoles(UDynamicMesh * TargetMesh,FGeometryScriptFillHolesOptions FillOptions,int32 & NumFilledHoles,int32 & NumFailedHoleFills,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648152)

<a id="sym-649160"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::RemoveSmallComponents

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshRepairFunctions.h, строка 291 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::RemoveSmallComponents(UDynamicMesh * TargetMesh,FGeometryScriptRemoveSmallComponentOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648154)

<a id="sym-649161"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::RemoveHiddenTriangles

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshRepairFunctions.h, строка 302 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::RemoveHiddenTriangles(UDynamicMesh * TargetMesh,FGeometryScriptRemoveHiddenTrianglesOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648156)

<a id="sym-649162"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::SelectHiddenTrianglesFromOutside

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshRepairFunctions.h, строка 316 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::SelectHiddenTrianglesFromOutside(UDynamicMesh * TargetMesh,FGeometryScriptSelectHiddenTrianglesFromOutsideOptions Options,FGeometryScriptMeshSelection IgnoreSelection,FGeometryScriptMeshSelection TransparentSelection,FGeometryScriptMeshSelection & ResultSelection,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648158)

<a id="sym-649163"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::SplitMeshBowties

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshRepairFunctions.h, строка 330 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::SplitMeshBowties(UDynamicMesh * TargetMesh,bool bMeshBowties=true,bool bAttributeBowties=true,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648163)

<a id="sym-649164"></a>

## UGeometryScriptLibrary_MeshRepairFunctions::RepairMeshDegenerateGeometry

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshRepairFunctions.h, строка 341 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshRepairFunctions::RepairMeshDegenerateGeometry(UDynamicMesh * TargetMesh,FGeometryScriptDegenerateTriangleOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648165)

<a id="sym-649165"></a>

## UGeometryScriptLibrary_MeshSamplingFunctions::ComputeUniformRandomPointSampling

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSamplingFunctions.h, строка 120 · prototype

```
UE_API const UDynamicMesh * UGeometryScriptLibrary_MeshSamplingFunctions::ComputeUniformRandomPointSampling(const UDynamicMesh * TargetMesh,int32 NumSamples,TArray<FTransform> & Samples,FGeometryScriptIndexList & TriangleIDs,int RandomSeed=0,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648169)

<a id="sym-649166"></a>

## UGeometryScriptLibrary_MeshSamplingFunctions::ComputePointSampling

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSamplingFunctions.h, строка 137 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSamplingFunctions::ComputePointSampling(UDynamicMesh * TargetMesh,FGeometryScriptMeshPointSamplingOptions Options,TArray<FTransform> & Samples,FGeometryScriptIndexList & TriangleIDs,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648171)

<a id="sym-649167"></a>

## UGeometryScriptLibrary_MeshSamplingFunctions::ComputeNonUniformPointSampling

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSamplingFunctions.h, строка 151 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSamplingFunctions::ComputeNonUniformPointSampling(UDynamicMesh * TargetMesh,FGeometryScriptMeshPointSamplingOptions Options,FGeometryScriptNonUniformPointSamplingOptions NonUniformOptions,TArray<FTransform> & Samples,TArray<double> & SampleRadii,FGeometryScriptIndexList & TriangleIDs,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648173)

<a id="sym-649168"></a>

## UGeometryScriptLibrary_MeshSamplingFunctions::ComputeVertexWeightedPointSampling

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSamplingFunctions.h, строка 168 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSamplingFunctions::ComputeVertexWeightedPointSampling(UDynamicMesh * TargetMesh,FGeometryScriptMeshPointSamplingOptions Options,FGeometryScriptNonUniformPointSamplingOptions NonUniformOptions,FGeometryScriptScalarList VertexWeights,TArray<FTransform> & Samples,TArray<double> & SampleRadii,FGeometryScriptIndexList & TriangleIDs,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648175)

<a id="sym-649169"></a>

## UGeometryScriptLibrary_MeshSamplingFunctions::ComputeRenderCaptureCamerasForBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSamplingFunctions.h, строка 186 · prototype

```
UE_API void UGeometryScriptLibrary_MeshSamplingFunctions::ComputeRenderCaptureCamerasForBox(TArray<FGeometryScriptRenderCaptureCamera> & Cameras,FBox Box,const FGeometryScriptRenderCaptureCamerasForBoxOptions & Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648177)

<a id="sym-649170"></a>

## UGeometryScriptLibrary_MeshSamplingFunctions::ComputeRenderCapturePointSampling

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSamplingFunctions.h, строка 198 · prototype

```
UE_API void UGeometryScriptLibrary_MeshSamplingFunctions::ComputeRenderCapturePointSampling(TArray<FTransform> & Samples,const TArray<AActor * > & Actors,const TArray<FGeometryScriptRenderCaptureCamera> & Cameras,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648178)

<a id="sym-649171"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::EnableSculptLayers

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSculptLayersFunctions.h, строка 36 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSculptLayersFunctions::EnableSculptLayers(UDynamicMesh * TargetMesh,int32 NumLayers,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648182)

<a id="sym-649172"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::SetActiveSculptLayer

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSculptLayersFunctions.h, строка 44 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSculptLayersFunctions::SetActiveSculptLayer(UDynamicMesh * TargetMesh,int32 LayerIndex,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648190)

<a id="sym-649173"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::SetSculptLayerWeight

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSculptLayersFunctions.h, строка 52 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSculptLayersFunctions::SetSculptLayerWeight(UDynamicMesh * TargetMesh,int32 LayerIndex,double Weight,FGeometryScriptSculptLayerUpdateOptions Options=FGeometryScriptSculptLayerUpdateOptions (),UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648184)

<a id="sym-649174"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::SetSculptLayerWeightsArray

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSculptLayersFunctions.h, строка 63 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSculptLayersFunctions::SetSculptLayerWeightsArray(UDynamicMesh * TargetMesh,TArray<double> Weights,FGeometryScriptSculptLayerUpdateOptions Options=FGeometryScriptSculptLayerUpdateOptions (),UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648186)

<a id="sym-649175"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::GetSculptLayerWeightsArray

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSculptLayersFunctions.h, строка 72 · prototype

```
UE_API TArray<double> UGeometryScriptLibrary_MeshSculptLayersFunctions::GetSculptLayerWeightsArray(UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0649.md#sym-648188)

<a id="sym-649176"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::GetNumSculptLayers

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSculptLayersFunctions.h, строка 76 · prototype

```
UE_API int32 UGeometryScriptLibrary_MeshSculptLayersFunctions::GetNumSculptLayers(const UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0649.md#sym-648192)

Комментарий исходника

```
Get the number of sculpting layers active on the mesh
```

<a id="sym-649177"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::GetActiveSculptLayer

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSculptLayersFunctions.h, строка 80 · prototype

```
UE_API int32 UGeometryScriptLibrary_MeshSculptLayersFunctions::GetActiveSculptLayer(const UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0649.md#sym-648194)

Комментарий исходника

```
Get the current sculpting layers active on the mesh, or -1 if the mesh does not have sculpting layers
```

<a id="sym-649178"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::DiscardSculptLayers

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSculptLayersFunctions.h, строка 85 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSculptLayersFunctions::DiscardSculptLayers(UDynamicMesh * TargetMesh,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648196)

<a id="sym-649179"></a>

## UGeometryScriptLibrary_MeshSculptLayersFunctions::MergeSculptLayers

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSculptLayersFunctions.h, строка 96 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSculptLayersFunctions::MergeSculptLayers(UDynamicMesh * TargetMesh,int32 & OutActiveLayer,int32 MergeLayerStart,int32 MergeLayerNum,bool bUseWeights=true,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648198)

<a id="sym-649180"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::GetMeshSelectionInfo

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 41 · prototype

```
UE_API void UGeometryScriptLibrary_MeshSelectionFunctions::GetMeshSelectionInfo(FGeometryScriptMeshSelection Selection,EGeometryScriptMeshSelectionType & SelectionType,int & NumSelected)
```

[Разбор связанной реализации](symbols-0649.md#sym-648208)

<a id="sym-649181"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::GetMeshUniqueSelectionInfo

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 51 · prototype

```
UE_API void UGeometryScriptLibrary_MeshSelectionFunctions::GetMeshUniqueSelectionInfo(const UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,EGeometryScriptMeshSelectionType & SelectionType,int & NumSelected)
```

[Разбор связанной реализации](symbols-0649.md#sym-648209)

<a id="sym-649182"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::DebugPrintMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 63 · prototype

```
UE_API void UGeometryScriptLibrary_MeshSelectionFunctions::DebugPrintMeshSelection(FGeometryScriptMeshSelection Selection,bool bDisable=false)
```

[Разбор связанной реализации](symbols-0649.md#sym-648211)

<a id="sym-649183"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::CreateSelectAllMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 72 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::CreateSelectAllMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection & Selection,EGeometryScriptMeshSelectionType SelectionType=EGeometryScriptMeshSelectionType::Triangles)
```

[Разбор связанной реализации](symbols-0649.md#sym-648212)

<a id="sym-649184"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByMaterialID

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 82 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByMaterialID(UDynamicMesh * TargetMesh,int MaterialID,FGeometryScriptMeshSelection & Selection,EGeometryScriptMeshSelectionType SelectionType=EGeometryScriptMeshSelectionType::Triangles)
```

[Разбор связанной реализации](symbols-0649.md#sym-648214)

<a id="sym-649185"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByPolygroup

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 93 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByPolygroup(UDynamicMesh * TargetMesh,FGeometryScriptGroupLayer GroupLayer,int PolygroupID,FGeometryScriptMeshSelection & Selection,EGeometryScriptMeshSelectionType SelectionType=EGeometryScriptMeshSelectionType::Triangles)
```

[Разбор связанной реализации](symbols-0649.md#sym-648217)

<a id="sym-649186"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 113 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection FromSelection,FGeometryScriptMeshSelection & ToSelection,EGeometryScriptMeshSelectionType NewType=EGeometryScriptMeshSelectionType::Triangles,bool bAllowPartialInclusion=true)
```

[Разбор связанной реализации](symbols-0649.md#sym-648222)

<a id="sym-649187"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::CombineMeshSelections

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 127 · prototype

```
UE_API void UGeometryScriptLibrary_MeshSelectionFunctions::CombineMeshSelections(FGeometryScriptMeshSelection SelectionA,FGeometryScriptMeshSelection SelectionB,FGeometryScriptMeshSelection & ResultSelection,EGeometryScriptCombineSelectionMode CombineMode=EGeometryScriptCombineSelectionMode::Add)
```

[Разбор связанной реализации](symbols-0649.md#sym-648221)

<a id="sym-649188"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexArrayToMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 140 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexArrayToMeshSelection(UDynamicMesh * TargetMesh,const TArray<int32> & IndexArray,EGeometryScriptMeshSelectionType SelectionType,FGeometryScriptMeshSelection & Selection)
```

[Разбор связанной реализации](symbols-0649.md#sym-648252)

<a id="sym-649189"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexSetToMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 152 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexSetToMeshSelection(UDynamicMesh * TargetMesh,const TSet<int32> & IndexSet,EGeometryScriptMeshSelectionType SelectionType,FGeometryScriptMeshSelection & Selection)
```

[Разбор связанной реализации](symbols-0649.md#sym-648255)

<a id="sym-649190"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelectionToIndexArray

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 164 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelectionToIndexArray(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,TArray<int32> & IndexArray,EGeometryScriptMeshSelectionType & SelectionType)
```

[Разбор связанной реализации](symbols-0649.md#sym-648258)

<a id="sym-649191"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexListToMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 177 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::ConvertIndexListToMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptIndexList IndexList,EGeometryScriptMeshSelectionType SelectionType,FGeometryScriptMeshSelection & Selection)
```

[Разбор связанной реализации](symbols-0649.md#sym-648260)

<a id="sym-649192"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelectionToIndexList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 189 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::ConvertMeshSelectionToIndexList(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FGeometryScriptIndexList & IndexList,EGeometryScriptIndexType & ResultListType,EGeometryScriptIndexType ConvertToType=EGeometryScriptIndexType::Any)
```

[Разбор связанной реализации](symbols-0649.md#sym-648262)

<a id="sym-649193"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsInBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 204 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsInBox(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection & Selection,FBox Box,EGeometryScriptMeshSelectionType SelectionType=EGeometryScriptMeshSelectionType::Triangles,bool bInvert=false,int MinNumTrianglePoints=3)
```

[Разбор связанной реализации](symbols-0649.md#sym-648264)

<a id="sym-649194"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsInSphere

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 221 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsInSphere(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection & Selection,FVector SphereOrigin=FVector::ZeroVector,double SphereRadius=100.0,EGeometryScriptMeshSelectionType SelectionType=EGeometryScriptMeshSelectionType::Triangles,bool bInvert=false,int MinNumTrianglePoints=3)
```

[Разбор связанной реализации](symbols-0649.md#sym-648266)

<a id="sym-649195"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsWithPlane

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 239 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsWithPlane(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection & Selection,FVector PlaneOrigin=FVector::ZeroVector,FVector PlaneNormal=FVector::UpVector,EGeometryScriptMeshSelectionType SelectionType=EGeometryScriptMeshSelectionType::Triangles,bool bInvert=false,int MinNumTrianglePoints=3)
```

[Разбор связанной реализации](symbols-0649.md#sym-648268)

<a id="sym-649196"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByNormalAngle

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 259 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsByNormalAngle(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection & Selection,FVector Normal=FVector::UpVector,double MaxAngleDeg=1.0,EGeometryScriptMeshSelectionType SelectionType=EGeometryScriptMeshSelectionType::Triangles,bool bInvert=false,int MinNumTrianglePoints=3)
```

[Разбор связанной реализации](symbols-0649.md#sym-648270)

<a id="sym-649197"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshSharpEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 273 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshSharpEdges(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection & Selection,double MinAngleDeg=20.0)
```

[Разбор связанной реализации](symbols-0649.md#sym-648272)

<a id="sym-649198"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshSplitNormalEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 284 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshSplitNormalEdges(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection & Selection)
```

[Разбор связанной реализации](symbols-0649.md#sym-648275)

<a id="sym-649199"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshBoundaryEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 294 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshBoundaryEdges(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection & Selection)
```

[Разбор связанной реализации](symbols-0649.md#sym-648278)

<a id="sym-649200"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectSelectionBoundaryEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 305 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectSelectionBoundaryEdges(UDynamicMesh * TargetMesh,const FGeometryScriptMeshSelection & Selection,FGeometryScriptMeshSelection & BoundarySelection,bool bExcludeMeshBoundaryEdges=false)
```

[Разбор связанной реализации](symbols-0649.md#sym-648280)

<a id="sym-649201"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshUVSeamEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 321 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshUVSeamEdges(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection & Selection,int32 UVChannel,bool & bHaveValidUVs,bool bExcludeMeshBoundaryEdges=false)
```

[Разбор связанной реализации](symbols-0649.md#sym-648284)

<a id="sym-649202"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshPolyGroupBoundaryEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 334 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshPolyGroupBoundaryEdges(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection & Selection,FGeometryScriptGroupLayer GroupLayer,bool bExcludeMeshBoundaryEdges=false)
```

[Разбор связанной реализации](symbols-0649.md#sym-648287)

<a id="sym-649203"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsInsideMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 352 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsInsideMesh(UDynamicMesh * TargetMesh,UDynamicMesh * SelectionMesh,FGeometryScriptMeshSelection & Selection,FTransform SelectionMeshTransform,EGeometryScriptMeshSelectionType SelectionType=EGeometryScriptMeshSelectionType::Triangles,bool bInvert=false,double ShellDistance=0.0,double WindingThreshold=0.5,int MinNumTrianglePoints=3)
```

[Разбор связанной реализации](symbols-0649.md#sym-648291)

<a id="sym-649204"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::InvertMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 370 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::InvertMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FGeometryScriptMeshSelection & NewSelection,bool bOnlyToConnected=false)
```

[Разбор связанной реализации](symbols-0649.md#sym-648294)

<a id="sym-649205"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 383 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::ExpandMeshSelectionToConnected(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FGeometryScriptMeshSelection & NewSelection,EGeometryScriptTopologyConnectionType ConnectionType=EGeometryScriptTopologyConnectionType::Geometric)
```

[Разбор связанной реализации](symbols-0649.md#sym-648295)

<a id="sym-649206"></a>

## UGeometryScriptLibrary_MeshSelectionFunctions::ExpandContractMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionFunctions.h, строка 401 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionFunctions::ExpandContractMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FGeometryScriptMeshSelection & NewSelection,int32 Iterations=1,bool bContract=false,bool bOnlyExpandToFaceNeighbours=false)
```

[Разбор связанной реализации](symbols-0649.md#sym-648305)

<a id="sym-649207"></a>

## UGeometryScriptLibrary_MeshSelectionQueryFunctions::GetMeshSelectionBoundingBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionQueryFunctions.h, строка 25 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionQueryFunctions::GetMeshSelectionBoundingBox(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FBox & SelectionBounds,bool & bIsEmpty,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648314)

<a id="sym-649208"></a>

## UGeometryScriptLibrary_MeshSelectionQueryFunctions::GetMeshSelectionBoundaryLoops

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSelectionQueryFunctions.h, строка 43 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSelectionQueryFunctions::GetMeshSelectionBoundaryLoops(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,TArray<FGeometryScriptIndexList> & IndexLoops,TArray<FGeometryScriptPolyPath> & PathLoops,int & NumLoops,bool & bFoundErrors,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648319)

<a id="sym-649209"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToPlanar

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSimplifyFunctions.h, строка 238 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToPlanar(UDynamicMesh * TargetMesh,FGeometryScriptPlanarSimplifyOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648322)

<a id="sym-649210"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToPolygroupTopology

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSimplifyFunctions.h, строка 249 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToPolygroupTopology(UDynamicMesh * TargetMesh,FGeometryScriptPolygroupSimplifyOptions Options,FGeometryScriptGroupLayer GroupLayer,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648324)

<a id="sym-649211"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToTriangleCount

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSimplifyFunctions.h, строка 260 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToTriangleCount(UDynamicMesh * TargetMesh,int32 TriangleCount,FGeometryScriptSimplifyMeshOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648338)

<a id="sym-649212"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToVertexCount

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSimplifyFunctions.h, строка 271 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToVertexCount(UDynamicMesh * TargetMesh,int32 VertexCount,FGeometryScriptSimplifyMeshOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648340)

<a id="sym-649213"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyEditorSimplifyToTriangleCount

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSimplifyFunctions.h, строка 282 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyEditorSimplifyToTriangleCount(UDynamicMesh * TargetMesh,int32 TriangleCount,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648334)

<a id="sym-649214"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyEditorSimplifyToVertexCount

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSimplifyFunctions.h, строка 292 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyEditorSimplifyToVertexCount(UDynamicMesh * TargetMesh,int32 VertexCount,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648336)

<a id="sym-649215"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToTolerance

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSimplifyFunctions.h, строка 303 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToTolerance(UDynamicMesh * TargetMesh,float Tolerance,FGeometryScriptSimplifyMeshOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648342)

<a id="sym-649216"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToEdgeLength

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSimplifyFunctions.h, строка 315 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToEdgeLength(UDynamicMesh * TargetMesh,double EdgeLength,FGeometryScriptSimplifyMeshOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648344)

<a id="sym-649217"></a>

## UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyClusterSimplifyToEdgeLength

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSimplifyFunctions.h, строка 327 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSimplifyFunctions::ApplyClusterSimplifyToEdgeLength(UDynamicMesh * TargetMesh,double EdgeLength,FGeometryScriptClusterSimplifyMeshOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648346)

<a id="sym-649218"></a>

## UGeometryScriptLibrary_MeshSpatial::ResetBVH

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSpatialFunctions.h, строка 69 · prototype

```
UE_API void UGeometryScriptLibrary_MeshSpatial::ResetBVH(FGeometryScriptDynamicMeshBVH & ResetBVH)
```

[Разбор связанной реализации](symbols-0649.md#sym-648350)

Комментарий исходника

```
Reset the Bounding Volume Hierarchy (BVH) by clearing all the internal data.
```

<a id="sym-649219"></a>

## UGeometryScriptLibrary_MeshSpatial::BuildBVHForMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSpatialFunctions.h, строка 76 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSpatial::BuildBVHForMesh(UDynamicMesh * TargetMesh,FGeometryScriptDynamicMeshBVH & OutputBVH,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648351)

<a id="sym-649220"></a>

## UGeometryScriptLibrary_MeshSpatial::IsBVHValidForMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSpatialFunctions.h, строка 86 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSpatial::IsBVHValidForMesh(UDynamicMesh * TargetMesh,const FGeometryScriptDynamicMeshBVH & TestBVH,bool & bIsValid,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648353)

<a id="sym-649221"></a>

## UGeometryScriptLibrary_MeshSpatial::RebuildBVHForMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSpatialFunctions.h, строка 97 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSpatial::RebuildBVHForMesh(UDynamicMesh * TargetMesh,FGeometryScriptDynamicMeshBVH & UpdateBVH,bool bOnlyIfInvalid=true,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648355)

<a id="sym-649222"></a>

## UGeometryScriptLibrary_MeshSpatial::FindNearestPointOnMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSpatialFunctions.h, строка 113 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSpatial::FindNearestPointOnMesh(UDynamicMesh * TargetMesh,const FGeometryScriptDynamicMeshBVH & QueryBVH,FVector QueryPoint,FGeometryScriptSpatialQueryOptions Options,FGeometryScriptTrianglePoint & NearestResult,EGeometryScriptSearchOutcomePins & Outcome,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648357)

<a id="sym-649223"></a>

## UGeometryScriptLibrary_MeshSpatial::FindNearestRayIntersectionWithMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSpatialFunctions.h, строка 129 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSpatial::FindNearestRayIntersectionWithMesh(UDynamicMesh * TargetMesh,const FGeometryScriptDynamicMeshBVH & QueryBVH,FVector RayOrigin,FVector RayDirection,FGeometryScriptSpatialQueryOptions Options,FGeometryScriptRayHitResult & HitResult,EGeometryScriptSearchOutcomePins & Outcome,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648360)

<a id="sym-649224"></a>

## UGeometryScriptLibrary_MeshSpatial::IsPointInsideMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSpatialFunctions.h, строка 147 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSpatial::IsPointInsideMesh(UDynamicMesh * TargetMesh,const FGeometryScriptDynamicMeshBVH & QueryBVH,FVector QueryPoint,FGeometryScriptSpatialQueryOptions Options,bool & bIsInside,EGeometryScriptContainmentOutcomePins & Outcome,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648363)

<a id="sym-649225"></a>

## UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSpatialFunctions.h, строка 170 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSpatial::SelectMeshElementsInBoxWithBVH(UDynamicMesh * TargetMesh,const FGeometryScriptDynamicMeshBVH & QueryBVH,FBox QueryBox,FGeometryScriptSpatialQueryOptions Options,FGeometryScriptMeshSelection & Selection,EGeometryScriptMeshSelectionType SelectionType=EGeometryScriptMeshSelectionType::Vertices,int MinNumTrianglePoints=3,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648366)

<a id="sym-649226"></a>

## UGeometryScriptLibrary_MeshSubdivideFunctions::ApplyPNTessellation

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSubdivideFunctions.h, строка 65 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSubdivideFunctions::ApplyPNTessellation(UDynamicMesh * TargetMesh,FGeometryScriptPNTessellateOptions Options,int TessellationLevel=3,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648378)

<a id="sym-649227"></a>

## UGeometryScriptLibrary_MeshSubdivideFunctions::ApplyUniformTessellation

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSubdivideFunctions.h, строка 76 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSubdivideFunctions::ApplyUniformTessellation(UDynamicMesh * TargetMesh,int TessellationLevel=3,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648380)

<a id="sym-649228"></a>

## UGeometryScriptLibrary_MeshSubdivideFunctions::ApplySelectiveTessellation

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshSubdivideFunctions.h, строка 90 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshSubdivideFunctions::ApplySelectiveTessellation(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FGeometryScriptSelectiveTessellateOptions Options,int TessellationLevel=1,ESelectiveTessellatePatternType PatternType=ESelectiveTessellatePatternType::ConcentricRings,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648382)

<a id="sym-649229"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::TransformMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshTransformFunctions.h, строка 27 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshTransformFunctions::TransformMesh(UDynamicMesh * TargetMesh,FTransform Transform,bool bFixOrientationForNegativeScale=true,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648384)

<a id="sym-649230"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::InverseTransformMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshTransformFunctions.h, строка 38 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshTransformFunctions::InverseTransformMesh(UDynamicMesh * TargetMesh,FTransform Transform,bool bFixOrientationForNegativeScale=true,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648386)

<a id="sym-649231"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::TranslateMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshTransformFunctions.h, строка 49 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshTransformFunctions::TranslateMesh(UDynamicMesh * TargetMesh,FVector Translation,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648388)

<a id="sym-649232"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::RotateMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshTransformFunctions.h, строка 59 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshTransformFunctions::RotateMesh(UDynamicMesh * TargetMesh,FRotator Rotation,FVector RotationOrigin=FVector (0,0,0),UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648390)

<a id="sym-649233"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::ScaleMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshTransformFunctions.h, строка 70 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshTransformFunctions::ScaleMesh(UDynamicMesh * TargetMesh,FVector Scale=FVector (1,1,1),FVector ScaleOrigin=FVector (0,0,0),bool bFixOrientationForNegativeScale=true,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648392)

<a id="sym-649234"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::TransformMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshTransformFunctions.h, строка 84 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshTransformFunctions::TransformMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FTransform Transform,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648394)

<a id="sym-649235"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::InverseTransformMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshTransformFunctions.h, строка 95 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshTransformFunctions::InverseTransformMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FTransform Transform,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648396)

<a id="sym-649236"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::TranslateMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshTransformFunctions.h, строка 106 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshTransformFunctions::TranslateMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FVector Translation,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648398)

<a id="sym-649237"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::RotateMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshTransformFunctions.h, строка 117 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshTransformFunctions::RotateMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FRotator Rotation,FVector RotationOrigin=FVector (0,0,0),UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648400)

<a id="sym-649238"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::ScaleMeshSelection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshTransformFunctions.h, строка 129 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshTransformFunctions::ScaleMeshSelection(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FVector Scale=FVector (1,1,1),FVector ScaleOrigin=FVector (0,0,0),UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648402)

<a id="sym-649239"></a>

## UGeometryScriptLibrary_MeshTransformFunctions::TranslatePivotToLocation

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshTransformFunctions.h, строка 143 · function

```
UDynamicMesh * UGeometryScriptLibrary_MeshTransformFunctions::TranslatePivotToLocation(UDynamicMesh * TargetMesh,FVector PivotLocation,UGeometryScriptDebug * Debug=nullptr)
```

Возвращает результат TranslateMesh с аргументами TargetMesh, -PivotLocation, Debug. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–151

```
150 Возвращает TranslateMesh(TargetMesh, -PivotLocation, Debug)
```

<a id="sym-649240"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetNumUVSets

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 268 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::SetNumUVSets(UDynamicMesh * TargetMesh,int NumUVSets,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648404)

<a id="sym-649241"></a>

## UGeometryScriptLibrary_MeshUVFunctions::ClearUVChannel

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 275 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::ClearUVChannel(UDynamicMesh * TargetMesh,int UVChannel,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648406)

<a id="sym-649242"></a>

## UGeometryScriptLibrary_MeshUVFunctions::CopyUVSet

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 285 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::CopyUVSet(UDynamicMesh * TargetMesh,int FromUVSet,int ToUVSet,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648408)

<a id="sym-649243"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshTriangleUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 298 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::SetMeshTriangleUVs(UDynamicMesh * TargetMesh,int UVSetIndex,int TriangleID,FGeometryScriptUVTriangle UVs,bool & bIsValidTriangle,bool bDeferChangeNotifications=false)
```

[Разбор связанной реализации](symbols-0649.md#sym-648410)

<a id="sym-649244"></a>

## UGeometryScriptLibrary_MeshUVFunctions::AddUVElementToMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 312 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::AddUVElementToMesh(UDynamicMesh * TargetMesh,int32 UVSetIndex,FVector2D NewUVPosition,int & NewUVElementID,bool & bIsValidUVSet,bool bDeferChangeNotifications=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-649245"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshTriangleUVElementIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 330 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::SetMeshTriangleUVElementIDs(UDynamicMesh * TargetMesh,int UVSetIndex,int TriangleID,FIntVector TriangleUVElements,bool & bIsValidTriangle,bool bDeferChangeNotifications=false)
```

[Разбор связанной реализации](symbols-0649.md#sym-648414)

<a id="sym-649246"></a>

## UGeometryScriptLibrary_MeshUVFunctions::GetMeshTriangleUVElementIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 345 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::GetMeshTriangleUVElementIDs(UDynamicMesh * TargetMesh,int32 UVSetIndex,int32 TriangleID,FIntVector & TriangleUVElements,bool & bHaveValidUVs)
```

Реализация для этой записи пока не установлена.

<a id="sym-649247"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetUVSeamsAlongSelectedEdges

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 363 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::SetUVSeamsAlongSelectedEdges(UDynamicMesh * TargetMesh,int UVChannel,FGeometryScriptMeshSelection Selection,bool bInsertSeams=true,bool bDeferChangeNotifications=false,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648426)

<a id="sym-649248"></a>

## UGeometryScriptLibrary_MeshUVFunctions::GetMeshUVElementPosition

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 377 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::GetMeshUVElementPosition(UDynamicMesh * TargetMesh,int32 UVSetIndex,int32 ElementID,FVector2D & UVPosition,bool & bIsValidElementID)
```

Реализация для этой записи пока не установлена.

<a id="sym-649249"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVElementPosition

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 390 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVElementPosition(UDynamicMesh * TargetMesh,int UVSetIndex,int ElementID,FVector2D NewUVPosition,bool & bIsValidElementID,bool bDeferChangeNotifications=false)
```

[Разбор связанной реализации](symbols-0649.md#sym-648420)

<a id="sym-649250"></a>

## UGeometryScriptLibrary_MeshUVFunctions::TranslateMeshUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 404 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::TranslateMeshUVs(UDynamicMesh * TargetMesh,int UVSetIndex,FVector2D Translation,FGeometryScriptMeshSelection Selection,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648428)

<a id="sym-649251"></a>

## UGeometryScriptLibrary_MeshUVFunctions::ScaleMeshUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 417 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::ScaleMeshUVs(UDynamicMesh * TargetMesh,int UVSetIndex,FVector2D Scale,FVector2D ScaleOrigin,FGeometryScriptMeshSelection Selection,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648431)

<a id="sym-649252"></a>

## UGeometryScriptLibrary_MeshUVFunctions::RotateMeshUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 431 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::RotateMeshUVs(UDynamicMesh * TargetMesh,int UVSetIndex,float RotationAngle,FVector2D RotationOrigin,FGeometryScriptMeshSelection Selection,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648434)

<a id="sym-649253"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromPlanarProjection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 445 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromPlanarProjection(UDynamicMesh * TargetMesh,int UVSetIndex,FTransform PlaneTransform,FGeometryScriptMeshSelection Selection,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648437)

<a id="sym-649254"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromBoxProjection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 458 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromBoxProjection(UDynamicMesh * TargetMesh,int UVSetIndex,FTransform BoxTransform,FGeometryScriptMeshSelection Selection,int MinIslandTriCount=2,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648441)

<a id="sym-649255"></a>

## UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromCylinderProjection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 471 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromCylinderProjection(UDynamicMesh * TargetMesh,int UVSetIndex,FTransform CylinderTransform,FGeometryScriptMeshSelection Selection,float SplitAngle=45.0,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648445)

<a id="sym-649256"></a>

## UGeometryScriptLibrary_MeshUVFunctions::TransferMeshUVsByProjection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 500 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::TransferMeshUVsByProjection(UDynamicMesh * TargetMesh,int TargetUVChannel,FGeometryScriptMeshSelection TargetSelection,FTransform TargetTransform,const UDynamicMesh * SourceMesh,FGeometryScriptDynamicMeshBVH SourceMeshOptionalBVH,int SourceUVChannel,FGeometryScriptMeshSelection SourceSelection,FTransform SourceTransform,FGeometryScriptMeshProjectionSettings Settings,FVector ProjectionDirection=FVector (0,0,-1),double ProjectionOffset=0,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648449)

<a id="sym-649257"></a>

## UGeometryScriptLibrary_MeshUVFunctions::ApplyTexelDensityUVScaling

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 522 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::ApplyTexelDensityUVScaling(UDynamicMesh * TargetMesh,int UVSetIndex,FGeometryScriptUVTexelDensityOptions Options,FGeometryScriptMeshSelection Selection,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648457)

<a id="sym-649258"></a>

## UGeometryScriptLibrary_MeshUVFunctions::RecomputeMeshUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 535 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::RecomputeMeshUVs(UDynamicMesh * TargetMesh,int UVSetIndex,FGeometryScriptRecomputeUVsOptions Options,FGeometryScriptMeshSelection Selection,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648459)

<a id="sym-649259"></a>

## UGeometryScriptLibrary_MeshUVFunctions::RepackMeshUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 547 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::RepackMeshUVs(UDynamicMesh * TargetMesh,int UVSetIndex,FGeometryScriptRepackUVsOptions RepackOptions,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648465)

<a id="sym-649260"></a>

## UGeometryScriptLibrary_MeshUVFunctions::LayoutMeshUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 558 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::LayoutMeshUVs(UDynamicMesh * TargetMesh,int UVSetIndex,FGeometryScriptLayoutUVsOptions LayoutOptions,FGeometryScriptMeshSelection Selection,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648469)

<a id="sym-649261"></a>

## UGeometryScriptLibrary_MeshUVFunctions::AutoGeneratePatchBuilderMeshUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 570 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::AutoGeneratePatchBuilderMeshUVs(UDynamicMesh * TargetMesh,int UVSetIndex,FGeometryScriptPatchBuilderOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648471)

<a id="sym-649262"></a>

## UGeometryScriptLibrary_MeshUVFunctions::AutoGenerateXAtlasMeshUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 581 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::AutoGenerateXAtlasMeshUVs(UDynamicMesh * TargetMesh,int UVSetIndex,FGeometryScriptXAtlasOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648473)

<a id="sym-649263"></a>

## UGeometryScriptLibrary_MeshUVFunctions::GetMeshUVSizeInfo

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 601 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::GetMeshUVSizeInfo(UDynamicMesh * TargetMesh,int UVSetIndex,FGeometryScriptMeshSelection Selection,double & MeshArea,double & UVArea,FBox & MeshBounds,FBox2D & UVBounds,bool & bIsValidUVSet,bool & bFoundUnsetUVs,bool bOnlyIncludeValidUVTris=true,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648475)

<a id="sym-649264"></a>

## UGeometryScriptLibrary_MeshUVFunctions::GetMeshPerVertexUVs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 627 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::GetMeshPerVertexUVs(UDynamicMesh * TargetMesh,int UVSetIndex,FGeometryScriptUVList & UVList,bool & bIsValidUVSet,bool & bHasVertexIDGaps,bool & bHasSplitUVs,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648478)

<a id="sym-649265"></a>

## UGeometryScriptLibrary_MeshUVFunctions::CopyMeshUVLayerToMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 652 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::CopyMeshUVLayerToMesh(UDynamicMesh * CopyFromMesh,int UVSetIndex,UDynamicMesh * CopyToUVMesh,UDynamicMesh * & CopyToUVMeshOut,bool & bInvalidTopology,bool & bIsValidUVSet,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648480)

<a id="sym-649266"></a>

## UGeometryScriptLibrary_MeshUVFunctions::CopyMeshToMeshUVLayer

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 675 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::CopyMeshToMeshUVLayer(UDynamicMesh * CopyFromUVMesh,int ToUVSetIndex,UDynamicMesh * CopyToMesh,UDynamicMesh * & CopyToMeshOut,bool & bFoundTopologyErrors,bool & bIsValidUVSet,bool bOnlyUVPositions=true,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648482)

<a id="sym-649267"></a>

## UGeometryScriptLibrary_MeshUVFunctions::ComputeMeshLocalUVParam

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 700 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshUVFunctions::ComputeMeshLocalUVParam(UDynamicMesh * TargetMesh,FVector CenterPoint,int32 CenterPointTriangleID,TArray<int> & VertexIDs,TArray<FVector2D> & VertexUVs,double Radius=1,bool bUseInterpolatedNormal=false,FVector TangentYDirection=FVector (0,0,0),double UVRotationDeg=0.0,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648485)

<a id="sym-649268"></a>

## UGeometryScriptLibrary_MeshUVFunctions::IntersectsUVBox2D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshUVFunctions.h, строка 721 · prototype

```
UE_API bool UGeometryScriptLibrary_MeshUVFunctions::IntersectsUVBox2D(FBox2D A,FBox2D B,bool bWrappedToUnitRange=false)
```

[Разбор связанной реализации](symbols-0649.md#sym-648488)

Комментарий исходника

```
Test two Box2D bounds for intersection, with optional support for working in a wrapped space

@param A First box
@param B Second box
@param bWrappedCoordinates Whether to test the boxes for intersection in a space wrapped to unit range of [0, 1]
@return Whether the boxes intersect
```

<a id="sym-649269"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshConstantVertexColor

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshVertexColorFunctions.h, строка 123 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshConstantVertexColor(UDynamicMesh * TargetMesh,FLinearColor Color,FGeometryScriptColorFlags Flags,bool bClearExisting=false,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648492)

<a id="sym-649270"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshSelectionVertexColor

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshVertexColorFunctions.h, строка 141 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshSelectionVertexColor(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,FLinearColor Color,FGeometryScriptColorFlags Flags,bool bCreateColorSeam=false,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648494)

<a id="sym-649271"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshPerVertexColors

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshVertexColorFunctions.h, строка 156 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshVertexColorFunctions::SetMeshPerVertexColors(UDynamicMesh * TargetMesh,FGeometryScriptColorList VertexColorList,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648499)

<a id="sym-649272"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::GetMeshPerVertexColors

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshVertexColorFunctions.h, строка 172 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshVertexColorFunctions::GetMeshPerVertexColors(UDynamicMesh * TargetMesh,FGeometryScriptColorList & ColorList,bool & bIsValidColorSet,bool & bHasVertexIDGaps,bool bBlendSplitVertexValues=true)
```

[Разбор связанной реализации](symbols-0649.md#sym-648501)

<a id="sym-649273"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::ConvertMeshVertexColorsSRGBToLinear

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshVertexColorFunctions.h, строка 185 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshVertexColorFunctions::ConvertMeshVertexColorsSRGBToLinear(UDynamicMesh * TargetMesh,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648503)

<a id="sym-649274"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::ConvertMeshVertexColorsLinearToSRGB

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshVertexColorFunctions.h, строка 195 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshVertexColorFunctions::ConvertMeshVertexColorsLinearToSRGB(UDynamicMesh * TargetMesh,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648505)

<a id="sym-649275"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::BlurMeshVertexColors

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshVertexColorFunctions.h, строка 211 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshVertexColorFunctions::BlurMeshVertexColors(UDynamicMesh * TargetMesh,FGeometryScriptMeshSelection Selection,int NumIterations=1,double Strength=0.5,EGeometryScriptBlurColorMode BlurMode=EGeometryScriptBlurColorMode::Uniform,FGeometryScriptBlurMeshVertexColorsOptions Options=FGeometryScriptBlurMeshVertexColorsOptions (),UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648507)

<a id="sym-649276"></a>

## UGeometryScriptLibrary_MeshVertexColorFunctions::TransferVertexColorsFromMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshVertexColorFunctions.h, строка 232 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshVertexColorFunctions::TransferVertexColorsFromMesh(UDynamicMesh * SourceMesh,UDynamicMesh * TargetMesh,FGeometryScriptTransferMeshVertexColorsOptions Options=FGeometryScriptTransferMeshVertexColorsOptions (),FGeometryScriptMeshSelection Selection=FGeometryScriptMeshSelection (),UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648510)

<a id="sym-649277"></a>

## UGeometryScriptLibrary_MeshVoxelFunctions::ApplyMeshSolidify

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshVoxelFunctions.h, строка 143 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshVoxelFunctions::ApplyMeshSolidify(UDynamicMesh * TargetMesh,FGeometryScriptSolidifyOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648515)

<a id="sym-649278"></a>

## UGeometryScriptLibrary_MeshVoxelFunctions::ApplyMeshMorphology

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshVoxelFunctions.h, строка 153 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshVoxelFunctions::ApplyMeshMorphology(UDynamicMesh * TargetMesh,FGeometryScriptMorphologyOptions Options,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648517)

<a id="sym-649279"></a>

## UGeometryScriptLibrary_MeshWeightMapFunctions::FindOrAddMeshWeightMap

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshWeightMapFunctions.h, строка 24 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshWeightMapFunctions::FindOrAddMeshWeightMap(UDynamicMesh * TargetMesh,FName Name,FGeometryScriptWeightMapHandle & WeightMapHandle,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648522)

Комментарий исходника

```
Find or add a weight layer with the requested name.
```

<a id="sym-649280"></a>

## UGeometryScriptLibrary_MeshWeightMapFunctions::RemoveMeshWeightMap

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshWeightMapFunctions.h, строка 32 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshWeightMapFunctions::RemoveMeshWeightMap(UDynamicMesh * TargetMesh,FGeometryScriptWeightMapHandle WeightMapHandle,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648525)

Комментарий исходника

```
Remove the requested weight layer, if present.
```

<a id="sym-649281"></a>

## UGeometryScriptLibrary_MeshWeightMapFunctions::GetMeshWeightMapValues

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshWeightMapFunctions.h, строка 44 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshWeightMapFunctions::GetMeshWeightMapValues(UDynamicMesh * TargetMesh,FGeometryScriptScalarList & WeightValues,FGeometryScriptWeightMapHandle WeightMapHandle,bool bSkipGaps,bool & bHasVertexIDGaps,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648527)

<a id="sym-649282"></a>

## UGeometryScriptLibrary_MeshWeightMapFunctions::SetMeshWeightMapValues

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshWeightMapFunctions.h, строка 55 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshWeightMapFunctions::SetMeshWeightMapValues(UDynamicMesh * TargetMesh,FGeometryScriptScalarList WeightValues,FGeometryScriptWeightMapHandle WeightMapHandle,bool bSkipGaps,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648529)

<a id="sym-649283"></a>

## UGeometryScriptLibrary_MeshWeightMapFunctions::SetMeshConstantWeightMapValue

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshWeightMapFunctions.h, строка 64 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshWeightMapFunctions::SetMeshConstantWeightMapValue(UDynamicMesh * TargetMesh,FGeometryScriptWeightMapHandle WeightMapHandle,float Weight,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648531)

<a id="sym-649284"></a>

## UGeometryScriptLibrary_MeshWeightMapFunctions::SetMeshSelectionWeightMapValue

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/MeshWeightMapFunctions.h, строка 77 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_MeshWeightMapFunctions::SetMeshSelectionWeightMapValue(UDynamicMesh * TargetMesh,FGeometryScriptWeightMapHandle WeightMapHandle,FGeometryScriptMeshSelection Selection,float Weight,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648533)

<a id="sym-649285"></a>

## UGeometryScriptLibrary_PointSetSamplingFunctions::KMeansClusterToIDs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PointSetFunctions.h, строка 92 · prototype

```
UE_API void UGeometryScriptLibrary_PointSetSamplingFunctions::KMeansClusterToIDs(const TArray<FVector> & Points,const FGeometryScriptPointClusteringOptions & Options,TArray<int32> & PointClusterIndices)
```

[Разбор связанной реализации](symbols-0649.md#sym-648538)

Комментарий исходника

```
Use K-Means clustering to cluster the given points into a target number of clusters,
and return an array with a cluster index per point.
```

<a id="sym-649286"></a>

## UGeometryScriptLibrary_PointSetSamplingFunctions::KMeansClusterToArrays

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PointSetFunctions.h, строка 102 · prototype

```
UE_API void UGeometryScriptLibrary_PointSetSamplingFunctions::KMeansClusterToArrays(const TArray<FVector> & Points,const FGeometryScriptPointClusteringOptions & Options,TArray<FGeometryScriptIndexList> & ClusterIDToLists)
```

[Разбор связанной реализации](symbols-0649.md#sym-648539)

Комментарий исходника

```
Use K-Means clustering to cluster the given points into a target number of clusters,
and return the clusters as an array of lists of point indices.
```

<a id="sym-649287"></a>

## UGeometryScriptLibrary_PointSetSamplingFunctions::DownsamplePoints

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PointSetFunctions.h, строка 116 · prototype

```
UE_API void UGeometryScriptLibrary_PointSetSamplingFunctions::DownsamplePoints(const TArray<FVector> & Points,const FGeometryScriptPointPriorityOptions & Options,FGeometryScriptIndexList & DownsampledIndices,int32 KeepNumPoints=100,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648541)

Комментарий исходника

```
Find a subset of the given Points of a specified size.
Can optionally specify a priorty weighting and/or request uniform spacing for the downsampled points.
Note: Ordering of the result will balance:
(1) if weights are provided, higher weight points come earlier and
(2) if uniform spacing is requested, points will be ordered to have an octree-style coverage --
    so the first 8 points will cover the 8 octants (where samples are available) and the subsequent points will progressively fill in the space
```

<a id="sym-649288"></a>

## UGeometryScriptLibrary_PointSetSamplingFunctions::TransformsToPoints

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PointSetFunctions.h, строка 127 · prototype

```
UE_API void UGeometryScriptLibrary_PointSetSamplingFunctions::TransformsToPoints(const TArray<FTransform> & Transforms,TArray<FVector> & Points)
```

[Разбор связанной реализации](symbols-0649.md#sym-648540)

Комментарий исходника

```
Create an array of the positions of the input Transforms
```

<a id="sym-649289"></a>

## UGeometryScriptLibrary_PointSetSamplingFunctions::OffsetTransforms

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PointSetFunctions.h, строка 137 · prototype

```
UE_API void UGeometryScriptLibrary_PointSetSamplingFunctions::OffsetTransforms(TArray<FTransform> & Transforms,double Offset,FVector Direction=FVector::UpVector,EGeometryScriptCoordinateSpace Space=EGeometryScriptCoordinateSpace::Local)
```

[Разбор связанной реализации](symbols-0649.md#sym-648543)

Комментарий исходника

```
Offset the location of all Transforms by Offset in the given Direction, either locally in the space of the transform or in world space.
For example, this can offset mesh surface samples along the surface normal direction.
```

<a id="sym-649290"></a>

## UGeometryScriptLibrary_PointSetSamplingFunctions::FlattenPoints

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PointSetFunctions.h, строка 149 · prototype

```
UE_API void UGeometryScriptLibrary_PointSetSamplingFunctions::FlattenPoints(const TArray<FVector> & PointsIn3D,TArray<FVector2D> & PointsIn2D,const FGeometryScriptPointFlatteningOptions & Options)
```

[Разбор связанной реализации](symbols-0649.md#sym-648544)

Комментарий исходника

```
Convert an array of points from 3D to 2D, by transforming into the given ReferenceFrame and taking the X,Y coordinates
Note that to transform into the ReferenceFrame, we apply the inverse of the ReferenceFrame's transform.
```

<a id="sym-649291"></a>

## UGeometryScriptLibrary_PointSetSamplingFunctions::UnflattenPoints

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PointSetFunctions.h, строка 159 · prototype

```
UE_API void UGeometryScriptLibrary_PointSetSamplingFunctions::UnflattenPoints(const TArray<FVector2D> & PointsIn2D,TArray<FVector> & PointsIn3D,const FGeometryScriptPointFlatteningOptions & Options,double Height=0.0)
```

[Разбор связанной реализации](symbols-0649.md#sym-648545)

Комментарий исходника

```
Convert an array of points from 2D to 3D, by transforming out of the given ReferenceFrame, with the given Height for the non-flat axis (default Z).
```

<a id="sym-649292"></a>

## UGeometryScriptLibrary_PointSetSamplingFunctions::MakeBoundingBoxFromPoints

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PointSetFunctions.h, строка 170 · prototype

```
UE_API FBox UGeometryScriptLibrary_PointSetSamplingFunctions::MakeBoundingBoxFromPoints(const TArray<FVector> & Points,double ExpandBy=0.0)
```

[Разбор связанной реализации](symbols-0649.md#sym-648546)

Комментарий исходника

```
Make a Axis Aligned Bounding Box that bounds the given Points, optionally expanded by some additional amount on each side
```

<a id="sym-649293"></a>

## UGeometryScriptLibrary_PointSetSamplingFunctions::GetPointsFromIndexList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PointSetFunctions.h, строка 176 · prototype

```
UE_API void UGeometryScriptLibrary_PointSetSamplingFunctions::GetPointsFromIndexList(const TArray<FVector> & AllPoints,const FGeometryScriptIndexList & Indices,TArray<FVector> & SelectedPoints)
```

[Разбор связанной реализации](symbols-0649.md#sym-648542)

Комментарий исходника

```
Create an array of the subset of AllPoints indicated by the Indices list
```

<a id="sym-649294"></a>

## UGeometryScriptLibrary_PolyPathFunctions::GetPolyPathNumVertices

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolyPathFunctions.h, строка 77 · prototype

```
UE_API int UGeometryScriptLibrary_PolyPathFunctions::GetPolyPathNumVertices(FGeometryScriptPolyPath PolyPath)
```

[Разбор связанной реализации](symbols-0649.md#sym-648547)

Комментарий исходника

```
Returns the number of vertices in the the PolyPath.
```

<a id="sym-649295"></a>

## UGeometryScriptLibrary_PolyPathFunctions::GetPolyPathLastIndex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolyPathFunctions.h, строка 83 · prototype

```
UE_API int UGeometryScriptLibrary_PolyPathFunctions::GetPolyPathLastIndex(FGeometryScriptPolyPath PolyPath)
```

[Разбор связанной реализации](symbols-0649.md#sym-648548)

Комментарий исходника

```
Returns the index of the last vertex in the PolyPath.
```

<a id="sym-649296"></a>

## UGeometryScriptLibrary_PolyPathFunctions::GetPolyPathVertex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolyPathFunctions.h, строка 92 · prototype

```
UE_API FVector UGeometryScriptLibrary_PolyPathFunctions::GetPolyPathVertex(FGeometryScriptPolyPath PolyPath,int Index,bool & bIsValidIndex)
```

[Разбор связанной реализации](symbols-0649.md#sym-648549)

Комментарий исходника

```
Returns the 3D position of the requested vertex in the PolyPath.
If the Index does not correspond to a vertex in the PolyPath, a Zero Vector (0,0,0) will be returned. 
@param Index specifies a vertex in the PolyPath.
@param bIsValidIndex will be false on return if the Index is not included in the PolyPath.
```

<a id="sym-649297"></a>

## UGeometryScriptLibrary_PolyPathFunctions::GetPolyPathTangent

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolyPathFunctions.h, строка 101 · prototype

```
UE_API FVector UGeometryScriptLibrary_PolyPathFunctions::GetPolyPathTangent(FGeometryScriptPolyPath PolyPath,int Index,bool & bIsValidIndex)
```

[Разбор связанной реализации](symbols-0649.md#sym-648550)

Комментарий исходника

```
Returns the local tangent vector of the PolyPath at the specified vertex index.
If the Index does not correspond to a vertex in the PolyPath, a Zero Vector (0,0,0) will be returned. 
@param Index specifies a vertex in the PolyPath
@param bIsValidIndex will be false on return if the Index is not included in the PolyPath
```

<a id="sym-649298"></a>

## UGeometryScriptLibrary_PolyPathFunctions::GetPolyPathArcLength

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolyPathFunctions.h, строка 107 · prototype

```
UE_API double UGeometryScriptLibrary_PolyPathFunctions::GetPolyPathArcLength(FGeometryScriptPolyPath PolyPath)
```

[Разбор связанной реализации](symbols-0649.md#sym-648551)

Комментарий исходника

```
Returns the length of the PolyPath.
```

<a id="sym-649299"></a>

## UGeometryScriptLibrary_PolyPathFunctions::GetNearestVertexIndex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolyPathFunctions.h, строка 111 · prototype

```
UE_API int32 UGeometryScriptLibrary_PolyPathFunctions::GetNearestVertexIndex(FGeometryScriptPolyPath PolyPath,FVector Point)
```

[Разбор связанной реализации](symbols-0649.md#sym-648552)

Комментарий исходника

```
Find the index of the vertex closest to a given point.  Returns -1 if the PolyPath has no vertices.
```

<a id="sym-649300"></a>

## UGeometryScriptLibrary_PolyPathFunctions::FlattenTo2DOnAxis

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolyPathFunctions.h, строка 115 · prototype

```
UE_API FGeometryScriptPolyPath UGeometryScriptLibrary_PolyPathFunctions::FlattenTo2DOnAxis(FGeometryScriptPolyPath PolyPath,EGeometryScriptAxis DropAxis=EGeometryScriptAxis::Z)
```

[Разбор связанной реализации](symbols-0649.md#sym-648553)

Комментарий исходника

```
Create a 2D, flattened copy of the path by dropping the given axis, and using the other two coordinates as the new X, Y coordinates.
```

<a id="sym-649301"></a>

## UGeometryScriptLibrary_PolyPathFunctions::CreateCirclePath3D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolyPathFunctions.h, строка 122 · prototype

```
UE_API FGeometryScriptPolyPath UGeometryScriptLibrary_PolyPathFunctions::CreateCirclePath3D(FTransform Transform,float Radius=10,int NumPoints=10)
```

[Разбор связанной реализации](symbols-0649.md#sym-648555)

Комментарий исходника

```
Create a closed circle around the origin on the XY plane, then transformed by Transform.
By our convention for closed paths, the end vertex is *not* a duplicate of the start vertex.
```

<a id="sym-649302"></a>

## UGeometryScriptLibrary_PolyPathFunctions::CreateArcPath3D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolyPathFunctions.h, строка 129 · prototype

```
UE_API FGeometryScriptPolyPath UGeometryScriptLibrary_PolyPathFunctions::CreateArcPath3D(FTransform Transform,float Radius=10,int NumPoints=10,float StartAngle=0,float EndAngle=90)
```

[Разбор связанной реализации](symbols-0649.md#sym-648556)

Комментарий исходника

```
Create an open arc around the origin on the XY plane, then transformed by Transform.
As it is an open path, the end vertex exactly hits the target EndAngle (so will be positioned on the start vertex if the end aligns to the start)
```

<a id="sym-649303"></a>

## UGeometryScriptLibrary_PolyPathFunctions::CreateCirclePath2D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolyPathFunctions.h, строка 136 · prototype

```
UE_API FGeometryScriptPolyPath UGeometryScriptLibrary_PolyPathFunctions::CreateCirclePath2D(FVector2D Center=FVector2D (0,0),float Radius=10,int NumPoints=10)
```

[Разбор связанной реализации](symbols-0649.md#sym-648557)

Комментарий исходника

```
Create a closed circle on the XY plane around the given Center.
By our convention for closed paths, the end vertex is *not* a duplicate of the start vertex.
```

<a id="sym-649304"></a>

## UGeometryScriptLibrary_PolyPathFunctions::CreateArcPath2D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolyPathFunctions.h, строка 143 · prototype

```
UE_API FGeometryScriptPolyPath UGeometryScriptLibrary_PolyPathFunctions::CreateArcPath2D(FVector2D Center=FVector2D (0,0),float Radius=10,int NumPoints=10,float StartAngle=0,float EndAngle=90)
```

[Разбор связанной реализации](symbols-0649.md#sym-648558)

Комментарий исходника

```
Create an open arc on the XY plane around the given Center.
As it is an open path, the end vertex exactly hits the target EndAngle (so will be positioned on the start vertex if the end aligns to the start)
```

<a id="sym-649305"></a>

## UGeometryScriptLibrary_PolyPathFunctions::ConvertSplineToPolyPath

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolyPathFunctions.h, строка 149 · prototype

```
UE_API void UGeometryScriptLibrary_PolyPathFunctions::ConvertSplineToPolyPath(const USplineComponent * Spline,FGeometryScriptPolyPath & PolyPath,FGeometryScriptSplineSamplingOptions SamplingOptions)
```

[Разбор связанной реализации](symbols-0649.md#sym-648570)

Комментарий исходника

```
Sample positions from a USplineComponent into a PolyPath, based on the given SamplingOptions
```

<a id="sym-649306"></a>

## UGeometryScriptLibrary_PolyPathFunctions::SampleSplineToTransforms

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolyPathFunctions.h, строка 160 · prototype

```
UE_API bool UGeometryScriptLibrary_PolyPathFunctions::SampleSplineToTransforms(const USplineComponent * Spline,TArray<FTransform> & Frames,TArray<double> & FrameTimes,FGeometryScriptSplineSamplingOptions SamplingOptions,FTransform RelativeTransform,bool bIncludeScale=true)
```

[Разбор связанной реализации](symbols-0649.md#sym-648573)

Комментарий исходника

```
Sample a USplineComponent into a list of FTransforms, based on the given SamplingOptions.
@param Frames Transforms are returned here, with X axis oriented along spline Tangent and Z as the 'Up' vector.
@param FrameTimes the spline Time value used for each Frame. Note the Times Use Constant Velocity output indicates whether these times are w.r.t. to a constant-speed parameterization of the spline.
@param RelativeTransform a constant Transform applied to each sample Transform in its local frame of reference. So, eg, an X Rotation will rotate each frame around the local spline Tangent vector
@param bIncludeScale if true, the Scale of each FTransform is taken from the Spline, otherwise the Transforms have unit scale
@return whether the FrameTimes are w.r.t. a 'constant speed' traversal of the spline
```

<a id="sym-649307"></a>

## UGeometryScriptLibrary_PolyPathFunctions::ConvertPolyPathToArray

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolyPathFunctions.h, строка 173 · prototype

```
UE_API void UGeometryScriptLibrary_PolyPathFunctions::ConvertPolyPathToArray(FGeometryScriptPolyPath PolyPath,TArray<FVector> & VertexArray)
```

[Разбор связанной реализации](symbols-0649.md#sym-648559)

Комментарий исходника

```
Populates an array of 3D vectors with the PolyPath vertex locations.
```

<a id="sym-649308"></a>

## UGeometryScriptLibrary_PolyPathFunctions::ConvertArrayToPolyPath

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolyPathFunctions.h, строка 179 · prototype

```
UE_API void UGeometryScriptLibrary_PolyPathFunctions::ConvertArrayToPolyPath(const TArray<FVector> & VertexArray,FGeometryScriptPolyPath & PolyPath)
```

[Разбор связанной реализации](symbols-0649.md#sym-648560)

Комментарий исходника

```
Creates a PolyPath from an array of 3D position vectors.
```

<a id="sym-649309"></a>

## UGeometryScriptLibrary_PolyPathFunctions::ConvertPolyPathToArrayOfVector2D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolyPathFunctions.h, строка 185 · prototype

```
UE_API void UGeometryScriptLibrary_PolyPathFunctions::ConvertPolyPathToArrayOfVector2D(FGeometryScriptPolyPath PolyPath,TArray<FVector2D> & VertexArray)
```

[Разбор связанной реализации](symbols-0649.md#sym-648561)

Комментарий исходника

```
Creates an array of 2D Vectors with the PolyPath vertex locations projected onto the XY plane.
```

<a id="sym-649310"></a>

## UGeometryScriptLibrary_PolyPathFunctions::ConvertArrayOfVector2DToPolyPath

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolyPathFunctions.h, строка 191 · prototype

```
UE_API void UGeometryScriptLibrary_PolyPathFunctions::ConvertArrayOfVector2DToPolyPath(const TArray<FVector2D> & VertexArray,FGeometryScriptPolyPath & PolyPath)
```

[Разбор связанной реализации](symbols-0649.md#sym-648562)

Комментарий исходника

```
Creates a PolyPath from an array of 2D position vectors. The Z-coordinate of the corresponding PolyPath vertices will be zero.
```

<a id="sym-649311"></a>

## UGeometryScriptLibrary_PolyPathFunctions::Conv_GeometryScriptPolyPathToArray

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolyPathFunctions.h, строка 197 · prototype

```
UE_API TArray<FVector> UGeometryScriptLibrary_PolyPathFunctions::Conv_GeometryScriptPolyPathToArray(FGeometryScriptPolyPath PolyPath)
```

[Разбор связанной реализации](symbols-0649.md#sym-648577)

Комментарий исходника

```
Returns an array of 3D vectors with the PolyPath vertex locations.
```

<a id="sym-649312"></a>

## UGeometryScriptLibrary_PolyPathFunctions::Conv_GeometryScriptPolyPathToArrayOfVector2D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolyPathFunctions.h, строка 203 · prototype

```
UE_API TArray<FVector2D> UGeometryScriptLibrary_PolyPathFunctions::Conv_GeometryScriptPolyPathToArrayOfVector2D(FGeometryScriptPolyPath PolyPath)
```

[Разбор связанной реализации](symbols-0649.md#sym-648578)

Комментарий исходника

```
Returns an array of 2D Vectors with the PolyPath vertex locations projected onto the XY plane.
```

<a id="sym-649313"></a>

## UGeometryScriptLibrary_PolyPathFunctions::Conv_ArrayToGeometryScriptPolyPath

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolyPathFunctions.h, строка 209 · prototype

```
UE_API FGeometryScriptPolyPath UGeometryScriptLibrary_PolyPathFunctions::Conv_ArrayToGeometryScriptPolyPath(const TArray<FVector> & PathVertices)
```

[Разбор связанной реализации](symbols-0649.md#sym-648579)

Комментарий исходника

```
Returns a PolyPath created from an array of 3D position vectors.
```

<a id="sym-649314"></a>

## UGeometryScriptLibrary_PolyPathFunctions::Conv_ArrayOfVector2DToGeometryScriptPolyPath

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolyPathFunctions.h, строка 215 · prototype

```
UE_API FGeometryScriptPolyPath UGeometryScriptLibrary_PolyPathFunctions::Conv_ArrayOfVector2DToGeometryScriptPolyPath(const TArray<FVector2D> & PathVertices)
```

[Разбор связанной реализации](symbols-0649.md#sym-648580)

Комментарий исходника

```
Returns a PolyPath created from an array of 2D position vectors. The Z-coordinate of the corresponding PolyPath vertices will be zero.
```

<a id="sym-649315"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonVertexCount

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 104 · prototype

```
UE_API int32 UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonVertexCount(FGeometryScriptSimplePolygon Polygon)
```

[Разбор связанной реализации](symbols-0649.md#sym-648585)

Комментарий исходника

```
Returns the number of vertices in a Simple Polygon
```

<a id="sym-649316"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonVertex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 111 · prototype

```
UE_API FVector2D UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonVertex(FGeometryScriptSimplePolygon Polygon,int32 VertexIndex,bool & bPolygonIsEmpty)
```

[Разбор связанной реализации](symbols-0649.md#sym-648586)

Комментарий исходника

```
Returns the specified vertex of a Simple Polygon. VertexIndex loops around, so e.g., -1 gives the last vertex in the polygon.
If Polygon has no vertices, returns the zero vector.
```

<a id="sym-649317"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::SetPolygonVertex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 118 · prototype

```
UE_API void UGeometryScriptLibrary_SimplePolygonFunctions::SetPolygonVertex(FGeometryScriptSimplePolygon Polygon,int32 VertexIndex,FVector2D Position,bool & bPolygonIsEmpty)
```

[Разбор связанной реализации](symbols-0649.md#sym-648587)

Комментарий исходника

```
Set the specified vertex of a Simple Polygon. VertexIndex loops around, so e.g., -1 gives the last vertex in the polygon.
Does nothing if Polygon has no vertices.
```

<a id="sym-649318"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::AddPolygonVertex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 124 · prototype

```
UE_API int32 UGeometryScriptLibrary_SimplePolygonFunctions::AddPolygonVertex(FGeometryScriptSimplePolygon & Polygon,FVector2D Position)
```

[Разбор связанной реализации](symbols-0649.md#sym-648588)

Комментарий исходника

```
Set the specified vertex of a Simple Polygon. Returns the index of the added vertex.
```

<a id="sym-649319"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonTangent

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 131 · prototype

```
UE_API FVector2D UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonTangent(FGeometryScriptSimplePolygon Polygon,int32 VertexIndex,bool & bPolygonIsEmpty)
```

[Разбор связанной реализации](symbols-0649.md#sym-648589)

Комментарий исходника

```
Returns a vertex's tangent of a Simple Polygon. VertexIndex loops around, so e.g., -1 gives the tangent of the last vertex in the polygon.
If Polygon has no vertices, returns the zero vector.
```

<a id="sym-649320"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonArcLength

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 137 · prototype

```
UE_API double UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonArcLength(FGeometryScriptSimplePolygon Polygon)
```

[Разбор связанной реализации](symbols-0649.md#sym-648590)

Комментарий исходника

```
Returns the arc length of a Simple Polygon
```

<a id="sym-649321"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonArea

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 143 · prototype

```
UE_API double UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonArea(FGeometryScriptSimplePolygon Polygon)
```

[Разбор связанной реализации](symbols-0649.md#sym-648591)

Комментарий исходника

```
Returns the area enclosed by a Simple Polygon
```

<a id="sym-649322"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonBounds

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 149 · prototype

```
UE_API FBox2D UGeometryScriptLibrary_SimplePolygonFunctions::GetPolygonBounds(FGeometryScriptSimplePolygon Polygon)
```

[Разбор связанной реализации](symbols-0649.md#sym-648592)

Комментарий исходника

```
Returns the bounding box of a Simple Polygon
```

<a id="sym-649323"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::ConvertSplineToPolygon

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 155 · prototype

```
UE_API void UGeometryScriptLibrary_SimplePolygonFunctions::ConvertSplineToPolygon(const USplineComponent * Spline,FGeometryScriptSimplePolygon & Polygon,FGeometryScriptSplineSamplingOptions SamplingOptions,EGeometryScriptAxis DropAxis=EGeometryScriptAxis::Z)
```

[Разбор связанной реализации](symbols-0649.md#sym-648593)

Комментарий исходника

```
Sample positions from a USplineComponent into a Simple Polyon, based on the given SamplingOptions
```

<a id="sym-649324"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::Conv_GeometryScriptSimplePolygonToArray

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 161 · prototype

```
UE_API TArray<FVector> UGeometryScriptLibrary_SimplePolygonFunctions::Conv_GeometryScriptSimplePolygonToArray(FGeometryScriptSimplePolygon Polygon)
```

[Разбор связанной реализации](symbols-0649.md#sym-648595)

Комментарий исходника

```
Returns an array of 3D vectors with the Polygon vertex locations, with Z coordinate set to zero.
```

<a id="sym-649325"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::Conv_GeometryScriptSimplePolygonToArrayOfVector2D

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 167 · prototype

```
UE_API TArray<FVector2D> UGeometryScriptLibrary_SimplePolygonFunctions::Conv_GeometryScriptSimplePolygonToArrayOfVector2D(FGeometryScriptSimplePolygon Polygon)
```

[Разбор связанной реализации](symbols-0649.md#sym-648596)

Комментарий исходника

```
Returns an array of 2D Vectors with the Polygon vertex locations.
```

<a id="sym-649326"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::Conv_ArrayToGeometryScriptSimplePolygon

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 173 · prototype

```
UE_API FGeometryScriptSimplePolygon UGeometryScriptLibrary_SimplePolygonFunctions::Conv_ArrayToGeometryScriptSimplePolygon(const TArray<FVector> & PathVertices)
```

[Разбор связанной реализации](symbols-0649.md#sym-648597)

Комментарий исходника

```
Returns a Polygon created from an array of 3D position vectors, ignoring the Z coordinate.
```

<a id="sym-649327"></a>

## UGeometryScriptLibrary_SimplePolygonFunctions::Conv_ArrayOfVector2DToGeometryScriptSimplePolygon

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 179 · prototype

```
UE_API FGeometryScriptSimplePolygon UGeometryScriptLibrary_SimplePolygonFunctions::Conv_ArrayOfVector2DToGeometryScriptSimplePolygon(const TArray<FVector2D> & PathVertices)
```

[Разбор связанной реализации](symbols-0649.md#sym-648598)

Комментарий исходника

```
Returns a Polygon created from an array of 2D position vectors.
```

<a id="sym-649328"></a>

## UGeometryScriptLibrary_PolygonListFunctions::GetPolygonCount

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 193 · prototype

```
UE_API int32 UGeometryScriptLibrary_PolygonListFunctions::GetPolygonCount(FGeometryScriptGeneralPolygonList PolygonList)
```

Комментарий исходника

```
Returns the number of polygons in the Polygon List
```

<a id="sym-649329"></a>

## UGeometryScriptLibrary_PolygonListFunctions::GetPolygonHoleCount

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 199 · prototype

```
UE_API int32 UGeometryScriptLibrary_PolygonListFunctions::GetPolygonHoleCount(FGeometryScriptGeneralPolygonList PolygonList,bool & bValidIndex,int32 PolygonIndex)
```

Комментарий исходника

```
Returns the number of holes in a Polygon. Returns zero for an invalid PolygonIndex.
```

<a id="sym-649330"></a>

## UGeometryScriptLibrary_PolygonListFunctions::GetPolygonVertexCount

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 206 · prototype

```
UE_API int32 UGeometryScriptLibrary_PolygonListFunctions::GetPolygonVertexCount(FGeometryScriptGeneralPolygonList PolygonList,bool & bValidIndices,int32 PolygonIndex,int32 HoleIndex=-1)
```

Комментарий исходника

```
Returns the number of vertices in a Polygon's outer shape, if HoleIndex is -1, or in the specified inner hole.
Returns 0 for invalid Polygon or Hole indices.
```

<a id="sym-649331"></a>

## UGeometryScriptLibrary_PolygonListFunctions::GetPolygonVertices

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 213 · prototype

```
UE_API void UGeometryScriptLibrary_PolygonListFunctions::GetPolygonVertices(FGeometryScriptGeneralPolygonList PolygonList,TArray<FVector2D> & OutVertices,bool & bValidIndices,int32 PolygonIndex,int32 HoleIndex=-1)
```

Комментарий исходника

```
Returns the vertices of a Polygon -- either of the outer polygon, if HoleIndex is -1, or specified inner hole.
OutVertices will be empty for invalid Polygon or Hole indices.
```

<a id="sym-649332"></a>

## UGeometryScriptLibrary_PolygonListFunctions::GetSimplePolygon

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 220 · prototype

```
UE_API FGeometryScriptSimplePolygon UGeometryScriptLibrary_PolygonListFunctions::GetSimplePolygon(FGeometryScriptGeneralPolygonList PolygonList,bool & bValidIndices,int32 PolygonIndex,int32 HoleIndex=-1)
```

[Разбор связанной реализации](symbols-0649.md#sym-648603)

Комментарий исходника

```
Returns a specified Simple Polygon from a Polygon List -- either the outer polygon, if HoleIndex is -1, or specified inner hole.
Polygon will be empty for invalid Polygon or Hole indices.
```

<a id="sym-649333"></a>

## UGeometryScriptLibrary_PolygonListFunctions::GetPolygonVertex

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 227 · prototype

```
UE_API FVector2D UGeometryScriptLibrary_PolygonListFunctions::GetPolygonVertex(FGeometryScriptGeneralPolygonList PolygonList,bool & bIsValidVertex,int32 VertexIndex,int32 PolygonIndex,int32 HoleIndex=-1)
```

Комментарий исходника

```
Returns the specified vertex of a Polygon -- either of the outer polygon, if HoleIndex is -1, or specified inner hole.
Vertex will be the zero vector for invalid Polygon or Hole indices, or if the polygon is empty. VertexIndex will loop.
```

<a id="sym-649334"></a>

## UGeometryScriptLibrary_PolygonListFunctions::GetPolygonArea

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 233 · prototype

```
UE_API double UGeometryScriptLibrary_PolygonListFunctions::GetPolygonArea(FGeometryScriptGeneralPolygonList PolygonList,bool & bValidIndex,int32 PolygonIndex)
```

Комментарий исходника

```
Returns the area enclosed by a specified Polygon in a Polygon List. Returns zero for an invalid PolygonIndex.
```

<a id="sym-649335"></a>

## UGeometryScriptLibrary_PolygonListFunctions::GetPolygonBounds

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 239 · prototype

```
UE_API FBox2D UGeometryScriptLibrary_PolygonListFunctions::GetPolygonBounds(FGeometryScriptGeneralPolygonList PolygonList,bool & bValidIndex,int32 PolygonIndex)
```

Комментарий исходника

```
Returns the bounding box of a Polygon. Returns an empty, invalid box for an invalid PolygonIndex.
```

<a id="sym-649336"></a>

## UGeometryScriptLibrary_PolygonListFunctions::GetPolygonListArea

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 245 · prototype

```
UE_API double UGeometryScriptLibrary_PolygonListFunctions::GetPolygonListArea(FGeometryScriptGeneralPolygonList PolygonList)
```

[Разбор связанной реализации](symbols-0649.md#sym-648606)

Комментарий исходника

```
Returns the area enclosed by a Polygon List
```

<a id="sym-649337"></a>

## UGeometryScriptLibrary_PolygonListFunctions::GetPolygonListBounds

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 251 · prototype

```
UE_API FBox2D UGeometryScriptLibrary_PolygonListFunctions::GetPolygonListBounds(FGeometryScriptGeneralPolygonList PolygonList)
```

[Разбор связанной реализации](symbols-0649.md#sym-648608)

Комментарий исходника

```
Returns the bounding box of a Polygon List
```

<a id="sym-649338"></a>

## UGeometryScriptLibrary_PolygonListFunctions::CreatePolygonListFromSinglePolygon

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 257 · prototype

```
UE_API FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::CreatePolygonListFromSinglePolygon(FGeometryScriptSimplePolygon OuterPolygon,const TArray<FGeometryScriptSimplePolygon> & HolePolygons,bool bFixHoleOrientations=true)
```

[Разбор связанной реализации](symbols-0649.md#sym-648609)

Комментарий исходника

```
Create a Polygon List of a single Polygon, with optional holes
```

<a id="sym-649339"></a>

## UGeometryScriptLibrary_PolygonListFunctions::AddPolygonToList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 263 · prototype

```
UE_API int32 UGeometryScriptLibrary_PolygonListFunctions::AddPolygonToList(FGeometryScriptGeneralPolygonList & PolygonList,FGeometryScriptSimplePolygon OuterPolygon,const TArray<FGeometryScriptSimplePolygon> & HolePolygons,bool bFixHoleOrientations=true)
```

[Разбор связанной реализации](symbols-0649.md#sym-648610)

Комментарий исходника

```
Add Polygon to a Polygon List, with optional holes. Returns index of the added polygon.
```

<a id="sym-649340"></a>

## UGeometryScriptLibrary_PolygonListFunctions::CreatePolygonListFromSimplePolygons

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 269 · prototype

```
UE_API FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::CreatePolygonListFromSimplePolygons(const TArray<FGeometryScriptSimplePolygon> & OuterPolygons)
```

[Разбор связанной реализации](symbols-0649.md#sym-648611)

Комментарий исходника

```
Create a Polygon List from an array of Simple Polygons
```

<a id="sym-649341"></a>

## UGeometryScriptLibrary_PolygonListFunctions::AppendPolygonList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 275 · prototype

```
UE_API void UGeometryScriptLibrary_PolygonListFunctions::AppendPolygonList(FGeometryScriptGeneralPolygonList & PolygonList,FGeometryScriptGeneralPolygonList PolygonsToAppend)
```

[Разбор связанной реализации](symbols-0649.md#sym-648612)

Комментарий исходника

```
Append the polygons in 'Polygons to Append' to Polygon List
```

<a id="sym-649342"></a>

## UGeometryScriptLibrary_PolygonListFunctions::PolygonsUnion

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 279 · prototype

```
UE_API FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::PolygonsUnion(FGeometryScriptGeneralPolygonList PolygonList,bool bCopyInputOnFailure=true)
```

[Разбор связанной реализации](symbols-0649.md#sym-648613)

Комментарий исходника

```
Compute union of all polygons in Polygon List. Also resolves self-intersections within each polygon.
```

<a id="sym-649343"></a>

## UGeometryScriptLibrary_PolygonListFunctions::PolygonsDifference

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 283 · prototype

```
UE_API FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::PolygonsDifference(FGeometryScriptGeneralPolygonList PolygonList,FGeometryScriptGeneralPolygonList PolygonsToSubtract)
```

[Разбор связанной реализации](symbols-0649.md#sym-648614)

Комментарий исходника

```
Compute difference of Polygon List and Polygons to Subtract
```

<a id="sym-649344"></a>

## UGeometryScriptLibrary_PolygonListFunctions::PolygonsIntersection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 287 · prototype

```
UE_API FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::PolygonsIntersection(FGeometryScriptGeneralPolygonList PolygonList,FGeometryScriptGeneralPolygonList PolygonsToIntersect)
```

[Разбор связанной реализации](symbols-0649.md#sym-648615)

Комментарий исходника

```
Compute intersection of Polygon List and Polygons to Intersect
```

<a id="sym-649345"></a>

## UGeometryScriptLibrary_PolygonListFunctions::PolygonsExclusiveOr

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 291 · prototype

```
UE_API FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::PolygonsExclusiveOr(FGeometryScriptGeneralPolygonList PolygonList,FGeometryScriptGeneralPolygonList PolygonsToExclusiveOr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648616)

Комментарий исходника

```
Compute exclusive or of Polygon List and Polygons to Exclusive Or
```

<a id="sym-649346"></a>

## UGeometryScriptLibrary_PolygonListFunctions::PolygonsOffset

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 295 · prototype

```
UE_API FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::PolygonsOffset(FGeometryScriptGeneralPolygonList PolygonList,FGeometryScriptPolygonOffsetOptions OffsetOptions,double Offset,bool & bOperationSuccess,bool bCopyInputOnFailure=true)
```

[Разбор связанной реализации](symbols-0649.md#sym-648619)

Комментарий исходника

```
Apply a single offset to a list of closed polygons
```

<a id="sym-649347"></a>

## UGeometryScriptLibrary_PolygonListFunctions::PolygonsOffsets

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 300 · prototype

```
UE_API FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::PolygonsOffsets(FGeometryScriptGeneralPolygonList PolygonList,FGeometryScriptPolygonOffsetOptions OffsetOptions,double FirstOffset,double SecondOffset,bool & bOperationSuccess,bool bCopyInputOnFailure=true)
```

[Разбор связанной реализации](symbols-0649.md#sym-648620)

Комментарий исходника

```
Apply two offsets in sequence to a list of closed polygons
```

<a id="sym-649348"></a>

## UGeometryScriptLibrary_PolygonListFunctions::PolygonsMorphologyOpen

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 305 · prototype

```
UE_API FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::PolygonsMorphologyOpen(FGeometryScriptGeneralPolygonList PolygonList,FGeometryScriptPolygonOffsetOptions OffsetOptions,double Offset,bool & bOperationSuccess,bool bCopyInputOnFailure=true)
```

[Разбор связанной реализации](symbols-0649.md#sym-648621)

Комментарий исходника

```
Apply a morphological "open" operator to a list of closed polygons -- first offsetting by -Offset, then by +Offset. If Offset is negative, this will instead function as a 'Close' operation
```

<a id="sym-649349"></a>

## UGeometryScriptLibrary_PolygonListFunctions::PolygonsMorphologyClose

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 310 · prototype

```
UE_API FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::PolygonsMorphologyClose(FGeometryScriptGeneralPolygonList PolygonList,FGeometryScriptPolygonOffsetOptions OffsetOptions,double Offset,bool & bOperationSuccess,bool bCopyInputOnFailure=true)
```

[Разбор связанной реализации](symbols-0649.md#sym-648622)

Комментарий исходника

```
Apply a morphological "close" operator to a list of closed polygons -- first offsetting by +Offset, then by -Offset. If Offset is negative, this will instead function as an 'Open' operation
```

<a id="sym-649350"></a>

## UGeometryScriptLibrary_PolygonListFunctions::CreatePolygonsFromPathOffset

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 315 · prototype

```
UE_API FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::CreatePolygonsFromPathOffset(TArray<FVector2D> Path,FGeometryScriptOpenPathOffsetOptions OffsetOptions,double Offset,bool & bOperationSuccess,bool bCopyInputOnFailure=true)
```

[Разбор связанной реализации](symbols-0649.md#sym-648623)

Комментарий исходника

```
Apply an offset to a single open 2D path, generating closed polygons as a result
```

<a id="sym-649351"></a>

## UGeometryScriptLibrary_PolygonListFunctions::CreatePolygonsFromOpenPolyPathsOffset

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/PolygonFunctions.h, строка 320 · prototype

```
UE_API FGeometryScriptGeneralPolygonList UGeometryScriptLibrary_PolygonListFunctions::CreatePolygonsFromOpenPolyPathsOffset(TArray<FGeometryScriptPolyPath> PolyPaths,FGeometryScriptOpenPathOffsetOptions OffsetOptions,double Offset,bool & bOperationSuccess,bool bCopyInputOnFailure=true)
```

[Разбор связанной реализации](symbols-0649.md#sym-648624)

Комментарий исходника

```
Apply an offset to a set of open 2D PolyPaths, generating closed polygons as a result
```

<a id="sym-649352"></a>

## UGeometryScriptLibrary_SceneUtilityFunctions::CreateDynamicMeshPool

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/SceneUtilityFunctions.h, строка 68 · prototype

```
UE_API UDynamicMeshPool * UGeometryScriptLibrary_SceneUtilityFunctions::CreateDynamicMeshPool()
```

[Разбор связанной реализации](symbols-0649.md#sym-648625)

<a id="sym-649353"></a>

## UGeometryScriptLibrary_SceneUtilityFunctions::CopyMeshFromComponent

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/SceneUtilityFunctions.h, строка 82 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_SceneUtilityFunctions::CopyMeshFromComponent(USceneComponent * Component,UDynamicMesh * ToDynamicMesh,FGeometryScriptCopyMeshFromComponentOptions Options,bool bTransformToWorld,FTransform & LocalToWorld,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648626)

<a id="sym-649354"></a>

## UGeometryScriptLibrary_SceneUtilityFunctions::SetComponentMaterialList

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/SceneUtilityFunctions.h, строка 98 · prototype

```
UE_API void UGeometryScriptLibrary_SceneUtilityFunctions::SetComponentMaterialList(UPrimitiveComponent * Component,const TArray<UMaterialInterface * > & MaterialList,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648628)

<a id="sym-649355"></a>

## UGeometryScriptLibrary_SceneUtilityFunctions::CopyCollisionMeshesFromObject

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/SceneUtilityFunctions.h, строка 115 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_SceneUtilityFunctions::CopyCollisionMeshesFromObject(UObject * FromObject,UDynamicMesh * ToDynamicMesh,bool bTransformToWorld,FTransform & LocalToWorld,EGeometryScriptOutcomePins & Outcome,bool bUseComplexCollision=false,int SphereResolution=16,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648629)

<a id="sym-649356"></a>

## UGeometryScriptLibrary_SceneUtilityFunctions::DetermineMeshOcclusion

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/SceneUtilityFunctions.h, строка 140 · prototype

```
UE_API void UGeometryScriptLibrary_SceneUtilityFunctions::DetermineMeshOcclusion(const TArray<UDynamicMesh * > & SourceMeshes,const TArray<FTransform> & SourceMeshTransforms,TArray<bool> & OutMeshIsHidden,const TArray<UDynamicMesh * > & TransparentMeshes,const TArray<FTransform> & TransparentMeshTransforms,TArray<bool> & OutTransparentMeshIsHidden,const TArray<UDynamicMesh * > & OccludeMeshes,const TArray<FTransform> & OccludeMeshTransforms,const FGeometryScriptDetermineMeshOcclusionOptions & OcclusionOptions,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648632)

Комментарий исходника

```
Determine which meshes are entirely hidden by other meshes in the set, when viewed from outside.

@param SourceMeshes			Meshes to test for occlusion. Note: The same mesh may appear multiple times in this array, if it is instanced with different transforms.
@param SourceMeshTransforms	A transform for each source mesh. Array must have the same length as SourceMeshes.
@param OutMeshIsHidden		Array will be filled with a bool per source mesh, indicating whether that mesh is hidden (true) or visible (false)
@param TransparentMeshes		Transparent source meshes, to test for occlusion but which do not occlude.
@param TransparentMeshTransforms		Array of transforms for each transparent mesh
@param OutTransparentMeshIsHidden	Array will be filled with a bool per transparent mesh, indicating whether that mesh is hidden (true) or visible (false)
@param OccludeMeshes			Array of optional meshes which can occlude SourceMeshes, but for which we will not test occlusion.
@param OccludeMeshTransforms	Array of transforms for each occlude mesh. Array must have the same length as OccludeMeshes.
@param Options				Settings to control how occlusion is tested
```

<a id="sym-649357"></a>

## UGeometryScriptLibrary_TransformFunctions::MakeTransformFromZAxis

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 26 · prototype

```
UE_API FTransform UGeometryScriptLibrary_TransformFunctions::MakeTransformFromZAxis(FVector Location,FVector ZAxis)
```

[Разбор связанной реализации](symbols-0649.md#sym-648634)

<a id="sym-649358"></a>

## UGeometryScriptLibrary_TransformFunctions::MakeTransformFromAxes

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 35 · prototype

```
UE_API FTransform UGeometryScriptLibrary_TransformFunctions::MakeTransformFromAxes(FVector Location,FVector ZAxis,FVector TangentAxis,bool bTangentIsX=true)
```

[Разбор связанной реализации](symbols-0649.md#sym-648635)

<a id="sym-649359"></a>

## UGeometryScriptLibrary_TransformFunctions::GetTransformAxisVector

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 43 · prototype

```
UE_API FVector UGeometryScriptLibrary_TransformFunctions::GetTransformAxisVector(FTransform Transform,EGeometryScriptAxis Axis=EGeometryScriptAxis::X)
```

[Разбор связанной реализации](symbols-0649.md#sym-648636)

<a id="sym-649360"></a>

## UGeometryScriptLibrary_TransformFunctions::GetTransformAxisRay

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 51 · prototype

```
UE_API FRay UGeometryScriptLibrary_TransformFunctions::GetTransformAxisRay(FTransform Transform,EGeometryScriptAxis Axis=EGeometryScriptAxis::X)
```

[Разбор связанной реализации](symbols-0649.md#sym-648637)

<a id="sym-649361"></a>

## UGeometryScriptLibrary_TransformFunctions::GetTransformAxisPlane

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 59 · prototype

```
UE_API FPlane UGeometryScriptLibrary_TransformFunctions::GetTransformAxisPlane(FTransform Transform,EGeometryScriptAxis Axis=EGeometryScriptAxis::X)
```

[Разбор связанной реализации](symbols-0649.md#sym-648638)

<a id="sym-649362"></a>

## UGeometryScriptLibrary_RayFunctions::MakeRayFromPoints

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 75 · prototype

```
UE_API FRay UGeometryScriptLibrary_RayFunctions::MakeRayFromPoints(FVector A,FVector B)
```

[Разбор связанной реализации](symbols-0649.md#sym-648639)

<a id="sym-649363"></a>

## UGeometryScriptLibrary_RayFunctions::MakeRayFromPointDirection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 82 · prototype

```
UE_API FRay UGeometryScriptLibrary_RayFunctions::MakeRayFromPointDirection(FVector Origin,FVector Direction,bool bDirectionIsNormalized=true)
```

[Разбор связанной реализации](symbols-0649.md#sym-648640)

<a id="sym-649364"></a>

## UGeometryScriptLibrary_RayFunctions::GetTransformedRay

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 89 · prototype

```
UE_API FRay UGeometryScriptLibrary_RayFunctions::GetTransformedRay(FRay Ray,FTransform Transform,bool bInvert=false)
```

[Разбор связанной реализации](symbols-0649.md#sym-648641)

<a id="sym-649365"></a>

## UGeometryScriptLibrary_RayFunctions::GetRayPoint

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 96 · prototype

```
UE_API FVector UGeometryScriptLibrary_RayFunctions::GetRayPoint(FRay Ray,double Distance)
```

[Разбор связанной реализации](symbols-0649.md#sym-648642)

<a id="sym-649366"></a>

## UGeometryScriptLibrary_RayFunctions::GetRayStartEnd

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 105 · prototype

```
UE_API void UGeometryScriptLibrary_RayFunctions::GetRayStartEnd(FRay Ray,double StartDistance,double EndDistance,FVector & StartPoint,FVector & EndPoint)
```

[Разбор связанной реализации](symbols-0649.md#sym-648643)

<a id="sym-649367"></a>

## UGeometryScriptLibrary_RayFunctions::GetRayParameter

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 112 · prototype

```
UE_API double UGeometryScriptLibrary_RayFunctions::GetRayParameter(FRay Ray,FVector Point)
```

[Разбор связанной реализации](symbols-0649.md#sym-648644)

<a id="sym-649368"></a>

## UGeometryScriptLibrary_RayFunctions::GetRayPointDistance

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 119 · prototype

```
UE_API double UGeometryScriptLibrary_RayFunctions::GetRayPointDistance(FRay Ray,FVector Point)
```

[Разбор связанной реализации](symbols-0649.md#sym-648645)

<a id="sym-649369"></a>

## UGeometryScriptLibrary_RayFunctions::GetRayClosestPoint

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 126 · prototype

```
UE_API FVector UGeometryScriptLibrary_RayFunctions::GetRayClosestPoint(FRay Ray,FVector Point)
```

[Разбор связанной реализации](symbols-0649.md#sym-648646)

<a id="sym-649370"></a>

## UGeometryScriptLibrary_RayFunctions::GetRaySphereIntersection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 140 · prototype

```
UE_API bool UGeometryScriptLibrary_RayFunctions::GetRaySphereIntersection(FRay Ray,FVector SphereCenter,double SphereRadius,double & Distance1,double & Distance2)
```

[Разбор связанной реализации](symbols-0649.md#sym-648647)

<a id="sym-649371"></a>

## UGeometryScriptLibrary_RayFunctions::GetRayBoxIntersection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 149 · prototype

```
UE_API bool UGeometryScriptLibrary_RayFunctions::GetRayBoxIntersection(FRay Ray,FBox Box,double & HitDistance)
```

[Разбор связанной реализации](symbols-0649.md#sym-648648)

<a id="sym-649372"></a>

## UGeometryScriptLibrary_RayFunctions::GetRayPlaneIntersection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 158 · prototype

```
UE_API bool UGeometryScriptLibrary_RayFunctions::GetRayPlaneIntersection(FRay Ray,FPlane Plane,double & HitDistance)
```

[Разбор связанной реализации](symbols-0649.md#sym-648649)

<a id="sym-649373"></a>

## UGeometryScriptLibrary_RayFunctions::GetRayLineClosestPoint

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 171 · prototype

```
UE_API double UGeometryScriptLibrary_RayFunctions::GetRayLineClosestPoint(FRay Ray,FVector LineOrigin,FVector LineDirection,double & RayParameter,FVector & RayPoint,double & LineParameter,FVector & LinePoint)
```

[Разбор связанной реализации](symbols-0649.md#sym-648650)

<a id="sym-649374"></a>

## UGeometryScriptLibrary_RayFunctions::GetRaySegmentClosestPoint

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 183 · prototype

```
UE_API double UGeometryScriptLibrary_RayFunctions::GetRaySegmentClosestPoint(FRay Ray,FVector SegStartPoint,FVector SegEndPoint,double & RayParameter,FVector & RayPoint,FVector & SegPoint)
```

[Разбор связанной реализации](symbols-0649.md#sym-648651)

<a id="sym-649375"></a>

## UGeometryScriptLibrary_BoxFunctions::MakeBoxFromCenterSize

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 199 · prototype

```
UE_API FBox UGeometryScriptLibrary_BoxFunctions::MakeBoxFromCenterSize(FVector Center,FVector Dimensions)
```

[Разбор связанной реализации](symbols-0649.md#sym-648652)

<a id="sym-649376"></a>

## UGeometryScriptLibrary_BoxFunctions::MakeBoxFromCenterExtents

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 206 · prototype

```
UE_API FBox UGeometryScriptLibrary_BoxFunctions::MakeBoxFromCenterExtents(FVector Center,FVector Extents)
```

[Разбор связанной реализации](symbols-0649.md#sym-648653)

<a id="sym-649377"></a>

## UGeometryScriptLibrary_BoxFunctions::GetBoxCenterSize

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 212 · prototype

```
UE_API void UGeometryScriptLibrary_BoxFunctions::GetBoxCenterSize(FBox Box,FVector & Center,FVector & Dimensions)
```

[Разбор связанной реализации](symbols-0649.md#sym-648654)

Комментарий исходника

```
Get the Center point and X/Y/Z Dimensions of a Box (full dimensions, not Extents)
```

<a id="sym-649378"></a>

## UGeometryScriptLibrary_BoxFunctions::GetBoxCorner

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 222 · prototype

```
UE_API FVector UGeometryScriptLibrary_BoxFunctions::GetBoxCorner(FBox Box,int CornerIndex)
```

[Разбор связанной реализации](symbols-0649.md#sym-648655)

<a id="sym-649379"></a>

## UGeometryScriptLibrary_BoxFunctions::GetBoxFaceCenter

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 231 · prototype

```
UE_API FVector UGeometryScriptLibrary_BoxFunctions::GetBoxFaceCenter(FBox Box,int FaceIndex,FVector & FaceNormal)
```

[Разбор связанной реализации](symbols-0649.md#sym-648656)

<a id="sym-649380"></a>

## UGeometryScriptLibrary_BoxFunctions::GetBoxVolumeArea

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 237 · prototype

```
UE_API void UGeometryScriptLibrary_BoxFunctions::GetBoxVolumeArea(FBox Box,double & Volume,double & SurfaceArea)
```

[Разбор связанной реализации](symbols-0649.md#sym-648657)

Комментарий исходника

```
Get the Volume and Surface Area of a Box
```

<a id="sym-649381"></a>

## UGeometryScriptLibrary_BoxFunctions::GetExpandedBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 245 · prototype

```
UE_API FBox UGeometryScriptLibrary_BoxFunctions::GetExpandedBox(FBox Box,FVector ExpandBy)
```

[Разбор связанной реализации](symbols-0649.md#sym-648658)

<a id="sym-649382"></a>

## UGeometryScriptLibrary_BoxFunctions::GetTransformedBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 252 · prototype

```
UE_API FBox UGeometryScriptLibrary_BoxFunctions::GetTransformedBox(FBox Box,FTransform Transform)
```

[Разбор связанной реализации](symbols-0649.md#sym-648659)

<a id="sym-649383"></a>

## UGeometryScriptLibrary_BoxFunctions::TestBoxBoxIntersection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 259 · prototype

```
UE_API bool UGeometryScriptLibrary_BoxFunctions::TestBoxBoxIntersection(FBox Box1,FBox Box2)
```

[Разбор связанной реализации](symbols-0649.md#sym-648660)

<a id="sym-649384"></a>

## UGeometryScriptLibrary_BoxFunctions::FindBoxBoxIntersection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 267 · prototype

```
UE_API FBox UGeometryScriptLibrary_BoxFunctions::FindBoxBoxIntersection(FBox Box1,FBox Box2,bool & bIsIntersecting)
```

[Разбор связанной реализации](symbols-0649.md#sym-648661)

<a id="sym-649385"></a>

## UGeometryScriptLibrary_BoxFunctions::GetBoxBoxDistance

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 274 · prototype

```
UE_API double UGeometryScriptLibrary_BoxFunctions::GetBoxBoxDistance(FBox Box1,FBox Box2)
```

[Разбор связанной реализации](symbols-0649.md#sym-648662)

<a id="sym-649386"></a>

## UGeometryScriptLibrary_BoxFunctions::TestPointInsideBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 282 · prototype

```
UE_API bool UGeometryScriptLibrary_BoxFunctions::TestPointInsideBox(FBox Box,FVector Point,bool bConsiderOnBoxAsInside=true)
```

[Разбор связанной реализации](symbols-0649.md#sym-648663)

<a id="sym-649387"></a>

## UGeometryScriptLibrary_BoxFunctions::FindClosestPointOnBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 291 · prototype

```
UE_API FVector UGeometryScriptLibrary_BoxFunctions::FindClosestPointOnBox(FBox Box,FVector Point,bool & bIsInside)
```

[Разбор связанной реализации](symbols-0649.md#sym-648664)

<a id="sym-649388"></a>

## UGeometryScriptLibrary_BoxFunctions::GetBoxPointDistance

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 298 · prototype

```
UE_API double UGeometryScriptLibrary_BoxFunctions::GetBoxPointDistance(FBox Box,FVector Point)
```

[Разбор связанной реализации](symbols-0649.md#sym-648665)

<a id="sym-649389"></a>

## UGeometryScriptLibrary_BoxFunctions::TestBoxSphereIntersection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 305 · prototype

```
UE_API bool UGeometryScriptLibrary_BoxFunctions::TestBoxSphereIntersection(FBox Box,FVector SphereCenter,double SphereRadius)
```

[Разбор связанной реализации](symbols-0649.md#sym-648666)

<a id="sym-649390"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::MakeOrientedBoxFromBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 321 · prototype

```
UE_API FOrientedBox UGeometryScriptLibrary_OrientedBoxFunctions::MakeOrientedBoxFromBox(FBox Box,FTransform Transform)
```

[Разбор связанной реализации](symbols-0649.md#sym-648667)

<a id="sym-649391"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::GetOrientedBoxOrientation

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 327 · prototype

```
UE_API FRotator UGeometryScriptLibrary_OrientedBoxFunctions::GetOrientedBoxOrientation(FOrientedBox Box)
```

[Разбор связанной реализации](symbols-0649.md#sym-648668)

Комментарий исходника

```
Get the orientation of an Oriented Box
```

<a id="sym-649392"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::GetOrientedBoxCorner

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 336 · prototype

```
UE_API FVector UGeometryScriptLibrary_OrientedBoxFunctions::GetOrientedBoxCorner(FOrientedBox Box,int CornerIndex)
```

[Разбор связанной реализации](symbols-0649.md#sym-648669)

<a id="sym-649393"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::GetOrientedBoxFaceCenter

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 345 · prototype

```
UE_API FVector UGeometryScriptLibrary_OrientedBoxFunctions::GetOrientedBoxFaceCenter(FOrientedBox Box,int FaceIndex,FVector & FaceNormal)
```

[Разбор связанной реализации](symbols-0649.md#sym-648671)

<a id="sym-649394"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::GetOrientedBoxVolumeArea

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 351 · prototype

```
UE_API void UGeometryScriptLibrary_OrientedBoxFunctions::GetOrientedBoxVolumeArea(FOrientedBox Box,double & Volume,double & SurfaceArea)
```

[Разбор связанной реализации](symbols-0649.md#sym-648672)

Комментарий исходника

```
Get the Volume and Surface Area of an Oriented Box
```

<a id="sym-649395"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::GetExpandedOrientedBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 359 · prototype

```
UE_API FOrientedBox UGeometryScriptLibrary_OrientedBoxFunctions::GetExpandedOrientedBox(FOrientedBox OrientedBox,FVector ExpandBy,double MinExtent=0)
```

[Разбор связанной реализации](symbols-0649.md#sym-648673)

<a id="sym-649396"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::GetTransformedOrientedBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 366 · prototype

```
UE_API FOrientedBox UGeometryScriptLibrary_OrientedBoxFunctions::GetTransformedOrientedBox(FOrientedBox OrientedBox,FTransform Transform)
```

[Разбор связанной реализации](symbols-0649.md#sym-648674)

<a id="sym-649397"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::ConvertOrientedBoxToAxisAlignedBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 373 · prototype

```
UE_API FBox UGeometryScriptLibrary_OrientedBoxFunctions::ConvertOrientedBoxToAxisAlignedBox(FOrientedBox Box)
```

[Разбор связанной реализации](symbols-0649.md#sym-648675)

<a id="sym-649398"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::TestPointInsideOrOnOrientedBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 380 · prototype

```
UE_API bool UGeometryScriptLibrary_OrientedBoxFunctions::TestPointInsideOrOnOrientedBox(FOrientedBox Box,FVector Point)
```

[Разбор связанной реализации](symbols-0649.md#sym-648676)

<a id="sym-649399"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::FindClosestPointOnOrientedBox

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 389 · prototype

```
UE_API FVector UGeometryScriptLibrary_OrientedBoxFunctions::FindClosestPointOnOrientedBox(FOrientedBox Box,FVector Point,bool & bIsInsideOrOn)
```

[Разбор связанной реализации](symbols-0649.md#sym-648677)

<a id="sym-649400"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::TestOrientedBoxOrientedBoxIntersection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 396 · prototype

```
UE_API bool UGeometryScriptLibrary_OrientedBoxFunctions::TestOrientedBoxOrientedBoxIntersection(FOrientedBox Box1,FOrientedBox Box2)
```

[Разбор связанной реализации](symbols-0649.md#sym-648678)

<a id="sym-649401"></a>

## UGeometryScriptLibrary_OrientedBoxFunctions::TestBoxOrientedBoxIntersection

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/ShapeFunctions.h, строка 403 · prototype

```
UE_API bool UGeometryScriptLibrary_OrientedBoxFunctions::TestBoxOrientedBoxIntersection(FBox Box,FOrientedBox OrientedBox)
```

[Разбор связанной реализации](symbols-0649.md#sym-648679)

<a id="sym-649402"></a>

## UGeometryScriptLibrary_TextureMapFunctions::SampleTexture2DAtUVPositions

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/TextureMapFunctions.h, строка 55 · prototype

```
UE_API void UGeometryScriptLibrary_TextureMapFunctions::SampleTexture2DAtUVPositions(FGeometryScriptUVList UVList,UTexture2D * Texture,FGeometryScriptSampleTextureOptions SampleOptions,FGeometryScriptColorList & ColorList,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648681)

<a id="sym-649403"></a>

## UGeometryScriptLibrary_TextureMapFunctions::SampleTextureRenderTarget2DAtUVPositions

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/TextureMapFunctions.h, строка 68 · prototype

```
UE_API void UGeometryScriptLibrary_TextureMapFunctions::SampleTextureRenderTarget2DAtUVPositions(FGeometryScriptUVList UVList,UTextureRenderTarget2D * Texture,FGeometryScriptSampleTextureOptions SampleOptions,FGeometryScriptColorList & ColorList,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0649.md#sym-648682)

<a id="sym-649404"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorLength

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 27 · prototype

```
UE_API FGeometryScriptScalarList UGeometryScriptLibrary_VectorMathFunctions::VectorLength(FGeometryScriptVectorList VectorList)
```

[Разбор связанной реализации](symbols-0649.md#sym-648685)

<a id="sym-649405"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorDot

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 34 · prototype

```
UE_API FGeometryScriptScalarList UGeometryScriptLibrary_VectorMathFunctions::VectorDot(FGeometryScriptVectorList VectorListA,FGeometryScriptVectorList VectorListB)
```

[Разбор связанной реализации](symbols-0649.md#sym-648687)

<a id="sym-649406"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorCross

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 41 · prototype

```
UE_API FGeometryScriptVectorList UGeometryScriptLibrary_VectorMathFunctions::VectorCross(FGeometryScriptVectorList VectorListA,FGeometryScriptVectorList VectorListB)
```

[Разбор связанной реализации](symbols-0649.md#sym-648689)

<a id="sym-649407"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorNormalizeInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 49 · prototype

```
UE_API void UGeometryScriptLibrary_VectorMathFunctions::VectorNormalizeInPlace(FGeometryScriptVectorList & VectorList,FVector SetOnFailure=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-0649.md#sym-648691)

<a id="sym-649408"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorTransformInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 57 · prototype

```
UE_API void UGeometryScriptLibrary_VectorMathFunctions::VectorTransformInPlace(FGeometryScriptVectorList & VectorList,FTransform Transform,bool bAsPosition=true)
```

[Разбор связанной реализации](symbols-0649.md#sym-648693)

<a id="sym-649409"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorInverseTransformInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 65 · prototype

```
UE_API void UGeometryScriptLibrary_VectorMathFunctions::VectorInverseTransformInPlace(FGeometryScriptVectorList & VectorList,FTransform Transform,bool bAsPosition=true)
```

[Разбор связанной реализации](symbols-0649.md#sym-648694)

<a id="sym-649410"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorPlaneProjectInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 72 · prototype

```
UE_API void UGeometryScriptLibrary_VectorMathFunctions::VectorPlaneProjectInPlace(FGeometryScriptVectorList & VectorList,FPlane Plane)
```

[Разбор связанной реализации](symbols-0649.md#sym-648695)

<a id="sym-649411"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorBlend

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 81 · prototype

```
UE_API FGeometryScriptVectorList UGeometryScriptLibrary_VectorMathFunctions::VectorBlend(FGeometryScriptVectorList VectorListA,FGeometryScriptVectorList VectorListB,double ConstantA=1.0,double ConstantB=1.0)
```

[Разбор связанной реализации](symbols-0649.md#sym-648696)

<a id="sym-649412"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorBlendInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 90 · prototype

```
UE_API void UGeometryScriptLibrary_VectorMathFunctions::VectorBlendInPlace(FGeometryScriptVectorList VectorListA,FGeometryScriptVectorList & VectorListB,double ConstantA=1.0,double ConstantB=1.0)
```

[Разбор связанной реализации](symbols-0649.md#sym-648698)

<a id="sym-649413"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarVectorMultiply

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 97 · prototype

```
UE_API FGeometryScriptVectorList UGeometryScriptLibrary_VectorMathFunctions::ScalarVectorMultiply(FGeometryScriptScalarList ScalarList,FGeometryScriptVectorList VectorList,double ScalarMultiplier=1.0)
```

[Разбор связанной реализации](symbols-0649.md#sym-648700)

<a id="sym-649414"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarVectorMultiplyInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 104 · prototype

```
UE_API void UGeometryScriptLibrary_VectorMathFunctions::ScalarVectorMultiplyInPlace(FGeometryScriptScalarList ScalarList,FGeometryScriptVectorList & VectorList,double ScalarMultiplier=1.0)
```

[Разбор связанной реализации](symbols-0649.md#sym-648702)

<a id="sym-649415"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ConstantVectorMultiply

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 111 · prototype

```
UE_API FGeometryScriptVectorList UGeometryScriptLibrary_VectorMathFunctions::ConstantVectorMultiply(double Constant,FGeometryScriptVectorList VectorList)
```

[Разбор связанной реализации](symbols-0649.md#sym-648704)

<a id="sym-649416"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ConstantVectorMultiplyInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 118 · prototype

```
UE_API void UGeometryScriptLibrary_VectorMathFunctions::ConstantVectorMultiplyInPlace(double Constant,FGeometryScriptVectorList & VectorList)
```

[Разбор связанной реализации](symbols-0649.md#sym-648706)

<a id="sym-649417"></a>

## UGeometryScriptLibrary_VectorMathFunctions::VectorToScalar

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 127 · prototype

```
UE_API FGeometryScriptScalarList UGeometryScriptLibrary_VectorMathFunctions::VectorToScalar(FGeometryScriptVectorList VectorList,double ConstantX=1.0,double ConstantY=0.0,double ConstantZ=0.0)
```

[Разбор связанной реализации](symbols-0649.md#sym-648708)

<a id="sym-649418"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarInvert

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 137 · prototype

```
UE_API FGeometryScriptScalarList UGeometryScriptLibrary_VectorMathFunctions::ScalarInvert(FGeometryScriptScalarList ScalarList,double Numerator=1.0,double SetOnFailure=0.0,double Epsilon=0.0)
```

[Разбор связанной реализации](symbols-0649.md#sym-648710)

<a id="sym-649419"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarInvertInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 145 · prototype

```
UE_API void UGeometryScriptLibrary_VectorMathFunctions::ScalarInvertInPlace(FGeometryScriptScalarList & ScalarList,double Numerator=1.0,double SetOnFailure=0.0,double Epsilon=0.0)
```

[Разбор связанной реализации](symbols-0649.md#sym-648712)

<a id="sym-649420"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarBlend

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 154 · prototype

```
UE_API FGeometryScriptScalarList UGeometryScriptLibrary_VectorMathFunctions::ScalarBlend(FGeometryScriptScalarList ScalarListA,FGeometryScriptScalarList ScalarListB,double ConstantA=1.0,double ConstantB=1.0)
```

[Разбор связанной реализации](symbols-0649.md#sym-648714)

<a id="sym-649421"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarBlendInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 163 · prototype

```
UE_API void UGeometryScriptLibrary_VectorMathFunctions::ScalarBlendInPlace(FGeometryScriptScalarList ScalarListA,FGeometryScriptScalarList & ScalarListB,double ConstantA=1.0,double ConstantB=1.0)
```

[Разбор связанной реализации](symbols-0649.md#sym-648716)

<a id="sym-649422"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarMultiply

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 172 · prototype

```
UE_API FGeometryScriptScalarList UGeometryScriptLibrary_VectorMathFunctions::ScalarMultiply(FGeometryScriptScalarList ScalarListA,FGeometryScriptScalarList ScalarListB,double ConstantMultiplier=1.0)
```

[Разбор связанной реализации](symbols-0649.md#sym-648718)

<a id="sym-649423"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ScalarMultiplyInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 181 · prototype

```
UE_API void UGeometryScriptLibrary_VectorMathFunctions::ScalarMultiplyInPlace(FGeometryScriptScalarList ScalarListA,FGeometryScriptScalarList & ScalarListB,double ConstantMultiplier=1.0)
```

[Разбор связанной реализации](symbols-0649.md#sym-648720)

<a id="sym-649424"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ConstantScalarMultiply

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 189 · prototype

```
UE_API FGeometryScriptScalarList UGeometryScriptLibrary_VectorMathFunctions::ConstantScalarMultiply(double Constant,FGeometryScriptScalarList ScalarList)
```

[Разбор связанной реализации](symbols-0649.md#sym-648722)

<a id="sym-649425"></a>

## UGeometryScriptLibrary_VectorMathFunctions::ConstantScalarMultiplyInPlace

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VectorMathFunctions.h, строка 196 · prototype

```
UE_API void UGeometryScriptLibrary_VectorMathFunctions::ConstantScalarMultiplyInPlace(double Constant,FGeometryScriptScalarList & ScalarList)
```

[Разбор связанной реализации](symbols-0649.md#sym-648724)

<a id="sym-649426"></a>

## UGeometryScriptLibrary_VolumeTextureBakeFunctions::BakeSignedDistanceToVolumeTexture

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScript/VolumeTextureBakeFunctions.h, строка 87 · prototype

```
UE_API bool UGeometryScriptLibrary_VolumeTextureBakeFunctions::BakeSignedDistanceToVolumeTexture(const UDynamicMesh * TargetMesh,UVolumeTexture * VolumeTexture,FComputeDistanceFieldSettings DistanceSettings,FDistanceFieldToTextureSettings TextureSettings)
```

[Разбор связанной реализации](symbols-0649.md#sym-648730)

Комментарий исходника

```
Write a distance field to the given existing volume texture
```

<a id="sym-649427"></a>

## FGeometryScriptingCoreModule::StartupModule

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScriptingCoreModule.h, строка 13 · prototype

```
void FGeometryScriptingCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-0648.md#sym-647424)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-649428"></a>

## FGeometryScriptingCoreModule::ShutdownModule

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/Public/GeometryScriptingCoreModule.h, строка 14 · prototype

```
void FGeometryScriptingCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0648.md#sym-647425)

<a id="sym-649429"></a>

## CreateReferenceSkeletonFromMeshLods

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/CreateNewAssetUtilityFunctions.cpp, строка 48 · function

```
bool CreateReferenceSkeletonFromMeshLods(const TArray<FDynamicMesh3> & MeshLods,FReferenceSkeleton & RefSkeleton,bool & bOrderChanged)
```

AST · строки 48–67

```
50 Объявляет — TArray<FName> BoneNames;
51 Объявляет — TArray<int32> BoneParentIdx;
52 Объявляет — TArray<FTransform> BonePose;
54 Если (!FMeshBones::CombineLodBonesToReferenceSkeleton(MeshLods, BoneNames, BoneParentIdx, BonePose, bOrderChanged))
56   Возвращает false
59 Объявляет — FReferenceSkeletonModifier Modifier(RefSkeleton, nullptr);
61 Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNames.Num(); ++BoneIdx)
63   Вызывает Modifier.Add(FMeshBoneInfo(BoneNames[BoneIdx], BoneNames[BoneIdx].ToString(), BoneParentIdx[BoneIdx]), BonePose[BoneIdx])
66 Возвращает true
```

<a id="sym-649430"></a>

## UE::CreateNewAssetUtilityFunctionsLocals::IsAssetPathValid

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/CreateNewAssetUtilityFunctions.cpp, строка 71 · function

```
bool UE::CreateNewAssetUtilityFunctionsLocals::IsAssetPathValid(const FString & Path,bool bLogFailureReason=true)
```

AST · строки 71–86

```
73 Объявляет — FText BadPackageNameReason;
74 Если (!FPackageName::IsValidTextForLongPackageName(Path, &BadPackageNameReason))
76   Если (bLogFailureReason)
78     Вызывает MakeScriptError(EGeometryScriptErrorType::InvalidInputs, FText::Format(LOCTEXT("GeometryScript_BadPackageName", "Invalid Package Name '{0}' (Reason: {1})"), FText::FromString(Path), BadPackageNameReason) )
83   Возвращает false
85 Возвращает true
```

<a id="sym-649431"></a>

## UGeometryScriptLibrary_CreateNewAssetFunctions::CreateUniqueNewAssetPathName

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/CreateNewAssetUtilityFunctions.cpp, строка 90 · function

```
void UGeometryScriptLibrary_CreateNewAssetFunctions::CreateUniqueNewAssetPathName(FString AssetFolderPath,FString BaseAssetName,FString & UniqueAssetPathAndName,FString & UniqueAssetName,FGeometryScriptUniqueAssetNameOptions Options,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug)
```

AST · строки 90–124

```
99 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
101 Записывает в Outcome значение EGeometryScriptOutcomePins::Failure
102 Объявляет — int Attempts = 0;
103 Цикл с условием — while (Attempts++ < 10)
105   Объявляет — FString UUID = UE::Modeling::GenerateRandomShortHexString(Options.UniqueIDDigits);
106   Записывает в UniqueAssetName значение FString::Printf(TEXT("%s_%s"), *BaseAssetName, *UUID)
107   Записывает в UniqueAssetPathAndName значение UPackageTools::SanitizePackageName(FPaths::Combine(AssetFolderPath, UniqueAssetName))
108   Если (!UE::CreateNewAssetUtilityFunctionsLocals::IsAssetPathValid(UniqueAssetPathAndName))
111     Завершает вызов без значения
115   Объявляет — FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(UniqueAssetPathAndName));
116   Если (AssetData.IsValid() == false)
118     Записывает в Outcome значение EGeometryScriptOutcomePins::Success
119     Завершает вызов без значения
123 Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("CreateUniqueNewAssetPathName_Failed", "Failed to find available unique Asset Path/Name"))
```

<a id="sym-649432"></a>

## UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewVolumeFromMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/CreateNewAssetUtilityFunctions.cpp, строка 127 · function

```
AVolume * UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewVolumeFromMesh(UDynamicMesh * FromDynamicMesh,UWorld * CreateInWorld,FTransform ActorTransform,FString BaseActorName,FGeometryScriptCreateNewVolumeFromMeshOptions Options,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug)
```

AST · строки 127–205

```
136 Записывает в Outcome значение EGeometryScriptOutcomePins::Failure
138 Если (FromDynamicMesh == nullptr)
140   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CreateNewVolumeFromMesh_InvalidInput1", "CreateNewVolumeFromMesh: FromDynamicMesh is Null"))
141   Возвращает nullptr
143 Если (CreateInWorld == nullptr)
145   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CreateNewVolumeFromMesh_InvalidInput2", "CreateNewVolumeFromMesh: CreateInWorld is Null"))
146   Возвращает nullptr
148 Если (FromDynamicMesh->GetTriangleCount() < 4)
150   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CreateNewVolumeFromMesh_InvalidInput3", "CreateNewVolumeFromMesh: FromDynamicMesh does not define a valid Volume"))
151   Возвращает nullptr
157 Объявляет — UClass* VolumeClass = ABlockingVolume::StaticClass();
158 Если (Options.VolumeType != nullptr && Cast<AVolume>(Options.VolumeType->GetDefaultObject(false)) != nullptr )
161   Записывает в VolumeClass значение Options.VolumeType
164 Вызывает GEditor->BeginTransaction(LOCTEXT("CreateNewVolumeFromMesh_Transaction", "Create Volume"))
166 Объявляет — FTransform NewActorTransform = FTransform::Identity;
167 Объявляет — AVolume* const NewVolumeActor = [VolumeClass, CreateInWorld, &NewActorTransform]() -> AVolume* { if (UActorFactory* const VolumeFactory = FActorFactoryAssetProxy::GetFactoryForAssetObject(VolumeClass)) { AActor* const Actor = VolumeFactory->CreateActor(VolumeClass, CreateInWorld->GetCurrentLevel(), NewActorTransform); return Cast<AVolume>(Actor); } return nullptr; }();
177 Если (!NewVolumeActor)
179   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CreateNewVolumeFromMesh_FailedSpawn", "CreateNewVolumeFromMesh: Failed to spawn new volume actor."))
180   Возвращает nullptr
183 Записывает в NewVolumeActor->BrushType значение EBrushType::Brush_Add
184 Объявляет — UModel* Model = NewObject<UModel>(NewVolumeActor);
185 Записывает в NewVolumeActor->Brush значение Model
186 Записывает в NewVolumeActor->GetBrushComponent()->Brush значение NewVolumeActor->Brush
188 Объявляет — UE::Conversion::FMeshToVolumeOptions ConvertOptions;
189 Записывает в ConvertOptions.bAutoSimplify значение true
190 Записывает в ConvertOptions.MaxTriangles значение FMath::Max(1, Options.MaxTriangles)
192 Вызывает FromDynamicMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { UE::Conversion::DynamicMeshToVolume(ReadMesh, NewVolumeActor, ConvertOptions); })
197 Вызывает NewVolumeActor->SetActorTransform(ActorTransform)
198 Вызывает FActorLabelUtilities::SetActorLabelUnique(NewVolumeActor, BaseActorName)
199 Вызывает NewVolumeActor->PostEditChange()
201 Вызывает GEditor->EndTransaction()
203 Записывает в Outcome значение EGeometryScriptOutcomePins::Success
204 Возвращает NewVolumeActor
```

<a id="sym-649433"></a>

## UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewVolumeFromMesh::__anon874010d20102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/CreateNewAssetUtilityFunctions.cpp, строка 168 · function

```
AVolume * UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewVolumeFromMesh::__anon874010d20102()
```

Лямбда AST · строки 168–175

```
167 Захват лямбды — [VolumeClass, CreateInWorld, &NewActorTransform]
169 Если (UActorFactory* const VolumeFactory = FActorFactoryAssetProxy::GetFactoryForAssetObject(VolumeClass))
171   Объявляет — AActor* const Actor = VolumeFactory->CreateActor(VolumeClass, CreateInWorld->GetCurrentLevel(), NewActorTransform);
172   Возвращает Cast<AVolume>(Actor)
174 Возвращает nullptr
```

<a id="sym-649434"></a>

## UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewVolumeFromMesh::__anon874010d20202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/CreateNewAssetUtilityFunctions.cpp, строка 193 · function

```
UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewVolumeFromMesh::__anon874010d20202(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [&]
194 Вызывает UE::Conversion::DynamicMeshToVolume(ReadMesh, NewVolumeActor, ConvertOptions)
```

<a id="sym-649435"></a>

## UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewVolumeFromMesh_WorldContext

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/CreateNewAssetUtilityFunctions.cpp, строка 208 · function

```
AVolume * UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewVolumeFromMesh_WorldContext(UObject * WorldContextObject,UDynamicMesh * FromDynamicMesh,FTransform ActorTransform,FString BaseActorName,FGeometryScriptCreateNewVolumeFromMeshOptions Options,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug)
```

AST · строки 208–227

```
217 Если (!GEngine)
219   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CreateNewVolumeFromMesh_NoEngine", "CreateNewVolumeFromMesh: Engine is not available. Cannot get world context object"))
220   Возвращает nullptr
222 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
224   Возвращает CreateNewVolumeFromMesh(FromDynamicMesh, World, ActorTransform, BaseActorName, Options, Outcome, Debug)
226 Возвращает nullptr
```

<a id="sym-649436"></a>

## UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewStaticMeshAssetFromMeshLODs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/CreateNewAssetUtilityFunctions.cpp, строка 231 · function

```
UStaticMesh * UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewStaticMeshAssetFromMeshLODs(TArray<UDynamicMesh * > FromDynamicMeshLODs,FString AssetPathAndName,FGeometryScriptCreateNewStaticMeshAssetOptions Options,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug)
```

AST · строки 231–327

```
238 Записывает в Outcome значение EGeometryScriptOutcomePins::Failure
239 Если (FromDynamicMeshLODs.IsEmpty())
241   Вызывает AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CreateNewStaticMeshAssetFromMeshLODs_EmptyLODArray", "CreateNewStaticMeshAssetFromMeshLODs: LOD array is empty"))
242   Возвращает nullptr
245 Цикл — for (int LodIdx = 0; LodIdx < FromDynamicMeshLODs.Num(); ++LodIdx)
247   Объявляет — const UDynamicMesh* FromDynamicMesh = FromDynamicMeshLODs[LodIdx];
248   Если (FromDynamicMesh == nullptr)
250     Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, FText::Format(LOCTEXT("CreateNewStaticMeshAssetFromMeshLODs_LODIsNull", "CreateNewStaticMeshAssetFromMeshLODs: LOD {0} is Null"), FText::AsNumber(LodIdx)))
251     Возвращает nullptr
253   Если (FromDynamicMesh->GetTriangleCount() == 0)
255     Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, FText::Format(LOCTEXT("CreateNewStaticMeshAssetFromMeshLODs_ZeroTriangles", "CreateNewStaticMeshAssetFromMeshLODs: LOD {0} has no triangles"), FText::AsNumber(LodIdx)))
256     Возвращает nullptr
259 Записывает в AssetPathAndName значение UPackageTools::SanitizePackageName(AssetPathAndName)
260 Если (!UE::CreateNewAssetUtilityFunctionsLocals::IsAssetPathValid(AssetPathAndName))
262   Возвращает nullptr
266 Вызывает GEditor->BeginTransaction(LOCTEXT("CreateNewStaticMeshAssetFromMeshLODs_Transaction", "Create StaticMesh"))
268 Объявляет — UE::AssetUtils::FStaticMeshAssetOptions AssetOptions;
269 Записывает в AssetOptions.NewAssetPath значение AssetPathAndName
271 Записывает в AssetOptions.NumSourceModels значение FromDynamicMeshLODs.Num()
278 Записывает в AssetOptions.bEnableRecomputeNormals значение Options.bEnableRecomputeNormals
279 Записывает в AssetOptions.bEnableRecomputeTangents значение Options.bEnableRecomputeTangents
280 Записывает в AssetOptions.bGenerateNaniteEnabledMesh значение Options.bEnableNanite
281 Записывает в AssetOptions.NaniteSettings значение Options.NaniteSettings
283 Записывает в AssetOptions.bCreatePhysicsBody значение Options.bEnableCollision
284 Записывает в AssetOptions.CollisionType значение Options.CollisionMode
286 Записывает в AssetOptions.bConvertBackToNonManifold значение Options.bUseOriginalVertexOrder
292 Объявляет — TArray<FDynamicMesh3> CopyFromDynamicMeshLODs;
293 Вызывает CopyFromDynamicMeshLODs.SetNum(FromDynamicMeshLODs.Num())
295 Цикл — for (int LodIdx = 0; LodIdx < FromDynamicMeshLODs.Num(); ++LodIdx)
297   Объявляет — const UDynamicMesh* LODMesh = FromDynamicMeshLODs[LodIdx];
298   Объявляет — FDynamicMesh3* CopyLODMesh = &CopyFromDynamicMeshLODs[LodIdx];
300   Вызывает LODMesh->ProcessMesh([CopyLODMesh](const FDynamicMesh3& ReadMesh) { *CopyLODMesh = ReadMesh; })
305   Вызывает AssetOptions.SourceMeshes.DynamicMeshes.Add(CopyLODMesh)
308 Объявляет — UE::AssetUtils::FStaticMeshResults ResultData;
309 Объявляет — UE::AssetUtils::ECreateStaticMeshResult AssetResult = UE::AssetUtils::CreateStaticMeshAsset(AssetOptions, ResultData);
311 Если (AssetResult != UE::AssetUtils::ECreateStaticMeshResult::Ok)
313   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("CreateNewStaticMeshAssetFromMeshLODs_Failed", "CreateNewStaticMeshAssetFromMeshLODs: Failed to create new Asset"))
314   Возвращает nullptr
317 Объявляет — UStaticMesh* NewStaticMesh = ResultData.StaticMesh;
318 Вызывает NewStaticMesh->PostEditChange()
320 Вызывает GEditor->EndTransaction()
323 Вызывает FAssetRegistryModule::AssetCreated(NewStaticMesh)
325 Записывает в Outcome значение EGeometryScriptOutcomePins::Success
326 Возвращает NewStaticMesh
```

<a id="sym-649437"></a>

## UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewStaticMeshAssetFromMeshLODs::__anon874010d20302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/CreateNewAssetUtilityFunctions.cpp, строка 301 · function

```
UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewStaticMeshAssetFromMeshLODs::__anon874010d20302(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 301–303

```
300 Захват лямбды — [CopyLODMesh]
302 Записывает в *CopyLODMesh значение ReadMesh
```

<a id="sym-649438"></a>

## UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewStaticMeshAssetFromMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/CreateNewAssetUtilityFunctions.cpp, строка 329 · function

```
UStaticMesh * UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewStaticMeshAssetFromMesh(UDynamicMesh * FromDynamicMesh,FString AssetPathAndName,FGeometryScriptCreateNewStaticMeshAssetOptions Options,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug)
```

Возвращает результат CreateNewStaticMeshAssetFromMeshLODs с аргументами {FromDynamicMesh}, AssetPathAndName, Options, Outcome, Debug. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–337

```
336 Возвращает CreateNewStaticMeshAssetFromMeshLODs({FromDynamicMesh}, AssetPathAndName, Options, Outcome, Debug)
```

<a id="sym-649439"></a>

## UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewSkeletalMeshAssetFromMeshLODs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/CreateNewAssetUtilityFunctions.cpp, строка 340 · function

```
USkeletalMesh * UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewSkeletalMeshAssetFromMeshLODs(TArray<UDynamicMesh * > FromDynamicMeshLODs,USkeleton * InSkeleton,FString AssetPathAndName,FGeometryScriptCreateNewSkeletalMeshAssetOptions Options,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug)
```

AST · строки 340–564

```
348 Объявляет — using namespace UE::AssetUtils;
350 Записывает в Outcome значение EGeometryScriptOutcomePins::Failure
351 Если (FromDynamicMeshLODs.IsEmpty())
353   Вызывает AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CreateNewSkeletalMeshAssetFromMeshLODs_EmptyLODArray", "CreateNewSkeletalMeshAssetFromMeshLODs: FromDynamicMesh array is empty"))
354   Возвращает nullptr
357 Цикл — for (int32 LodIdx = 0; LodIdx < FromDynamicMeshLODs.Num(); ++LodIdx)
359   Объявляет — const UDynamicMesh* FromDynamicMesh = FromDynamicMeshLODs[LodIdx];
360   Если (FromDynamicMesh == nullptr)
362     Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, FText::Format(LOCTEXT("CreateNewSkeletalMeshAssetFromMeshLODs_LODIsNull", "CreateNewSkeletalMeshAssetFromMeshLODs: LOD {0} is Null"), FText::AsNumber(LodIdx)))
363     Возвращает nullptr
365   Если (FromDynamicMesh->GetTriangleCount() == 0)
367     Вызывает AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, FText::Format(LOCTEXT("CreateNewSkeletalMeshAssetFromMeshLODs_ZeroTriangles", "CreateNewSkeletalMeshAssetFromMeshLODs: LOD {0} has no triangles"), FText::AsNumber(LodIdx)))
368     Возвращает nullptr
370   Если (FromDynamicMesh->GetMeshRef().HasAttributes() == false || FromDynamicMesh->GetMeshRef().Attributes()->GetSkinWeightsAttributes().Num() == 0)
372     Вызывает AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, FText::Format(LOCTEXT("CreateNewSkeletalMeshAssetFromMeshLODs_NoSkinWeights", "CreateNewSkeletalMeshAssetFromMeshLODs: LOD {0} has no skin weight attributes"), FText::AsNumber(LodIdx)))
373     Возвращает nullptr
375   Если (InSkeleton == nullptr)
377     Вызывает AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CreateNewSkeletalMeshAssetFromMeshLODs_NullSkeleton", "CreateNewSkeletalMeshAssetFromMeshLODs: Skeleton is Null"))
378     Возвращает nullptr
381 Записывает в AssetPathAndName значение UPackageTools::SanitizePackageName(AssetPathAndName)
382 Если (!UE::CreateNewAssetUtilityFunctionsLocals::IsAssetPathValid(AssetPathAndName))
384   Возвращает nullptr
388 Вызывает GEditor->BeginTransaction(LOCTEXT("CreateNewSkeletalMeshAssetFromMeshLODs_Transaction", "Create SkeletalMesh"))
390 Объявляет — FSkeletalMeshAssetOptions AssetOptions;
391 Записывает в AssetOptions.NewAssetPath значение AssetPathAndName
392 Записывает в AssetOptions.Skeleton значение InSkeleton
394 Записывает в AssetOptions.NumSourceModels значение FromDynamicMeshLODs.Num()
396 Если (!Options.Materials.IsEmpty())
398   Объявляет — TArray<FSkeletalMaterial> Materials;
400   Перебор — for (const TPair<FName, TObjectPtr<UMaterialInterface>>& Item : Options.Materials)
402     Вызывает Materials.Add(FSkeletalMaterial{Item.Value, Item.Key})
404   Записывает в AssetOptions.SkeletalMaterials значение MoveTemp(Materials)
405   Записывает в AssetOptions.NumMaterialSlots значение AssetOptions.SkeletalMaterials.Num()
407 Иначе
409   Записывает в AssetOptions.NumMaterialSlots значение 1
412 Записывает в AssetOptions.bEnableRecomputeNormals значение Options.bEnableRecomputeNormals
413 Записывает в AssetOptions.bEnableRecomputeTangents значение Options.bEnableRecomputeTangents
414 Записывает в AssetOptions.bApplyNaniteSettings значение Options.bApplyNaniteSettings
415 Записывает в AssetOptions.NaniteSettings значение Options.NaniteSettings
421 Объявляет — TArray<FDynamicMesh3> CopyFromDynamicMeshLODs;
422 Вызывает CopyFromDynamicMeshLODs.SetNum(FromDynamicMeshLODs.Num())
424 Цикл — for (int32 LodIdx = 0; LodIdx < FromDynamicMeshLODs.Num(); ++LodIdx)
426   Объявляет — const UDynamicMesh* LODMesh = FromDynamicMeshLODs[LodIdx];
427   Объявляет — FDynamicMesh3* CopyLODMesh = &CopyFromDynamicMeshLODs[LodIdx];
429   Вызывает LODMesh->ProcessMesh([CopyLODMesh](const FDynamicMesh3& ReadMesh) { *CopyLODMesh = ReadMesh; })
436 Объявляет — int32 LODWithoutBoneAttrib = -1;
437 Цикл — for (int32 Idx = 0; Idx < CopyFromDynamicMeshLODs.Num(); ++Idx)
439   Если (!CopyFromDynamicMeshLODs[Idx].Attributes()->HasBones())
441     Записывает в LODWithoutBoneAttrib значение Idx
442     Выходит из ближайшего цикла или switch — break;
446 Объявляет — TUniquePtr<FReferenceSkeleton> RefSkeleton = nullptr;
447 Если (LODWithoutBoneAttrib >= 0)
449   Перебор — for (const FDynamicMesh3& FromDynamicMesh : CopyFromDynamicMeshLODs)
451     Вызывает AssetOptions.SourceMeshes.DynamicMeshes.Add(&FromDynamicMesh)
454   Если (Options.bUseMeshBoneProportions)
456     Вызывает AppendWarning(Debug, EGeometryScriptErrorType::InvalidInputs, FText::Format(LOCTEXT("CreateNewSkeletalMeshAssetFromMeshLODs_MissingBoneAttributes", "CreateNewSkeletalMeshAssetFromMeshLODs: Mesh bone proportions were requested, but the LOD {0} has no bone attributes. Proportions will be ignored."), FText::AsNumber(LODWithoutBoneAttrib)))
459 Иначе
461   Объявляет — TArray<FName> ToSkeleton;
462   Объявляет — bool bNeedToReindex = true;
463   Если (Options.bUseMeshBoneProportions)
468     Записывает в RefSkeleton значение MakeUnique<FReferenceSkeleton>()
469     Если (CreateReferenceSkeletonFromMeshLods(CopyFromDynamicMeshLODs, *RefSkeleton, bNeedToReindex))
471       Записывает в ToSkeleton значение RefSkeleton->GetRawRefBoneNames()
474       Записывает в AssetOptions.RefSkeleton значение RefSkeleton.Get()
476     Иначе
479       Записывает в ToSkeleton значение InSkeleton->GetReferenceSkeleton().GetRawRefBoneNames()
480       Вызывает AppendWarning(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CreateNewSkeletalMeshAssetFromMeshLODs_FailedToCombineBoneAttributesForLods", "CreateNewSkeletalMeshAssetFromMeshLODs: Failed to combine the bone attributes for the Lods. Skeleton asset will be used instead."))
483   Иначе
485     Записывает в ToSkeleton значение InSkeleton->GetReferenceSkeleton().GetRawRefBoneNames()
488   Цикл — for (int32 LodIdx = 0; LodIdx < CopyFromDynamicMeshLODs.Num(); ++LodIdx)
490     Объявляет — FDynamicMesh3& FromDynamicMesh = CopyFromDynamicMeshLODs[LodIdx];
492     Если (bNeedToReindex)
494       Объявляет — FDynamicMeshAttributeSet* AttribSet = FromDynamicMesh.Attributes();
497       Объявляет — const TArray<FName>& FromSkeleton = AttribSet->GetBoneNames()->GetAttribValues();
499       Если (FromSkeleton != ToSkeleton)
501         Перебор — for (const TPair<FName, TUniquePtr<FDynamicMeshVertexSkinWeightsAttribute>>& Entry : AttribSet->GetSkinWeightsAttributes())
503           Объявляет — FDynamicMeshVertexSkinWeightsAttribute* SkinWeightAttrib = Entry.Value.Get();
506           Если (SkinWeightAttrib->ReindexBoneIndicesToSkeleton(FromSkeleton, ToSkeleton) == false)
508             Вызывает AppendError(Debug, EGeometryScriptErrorType::OperationFailed, FText::Format(LOCTEXT("CreateNewSkeletalMeshAssetFromMeshLODs_FailedReindexing", "CreateNewSkeletalMeshAssetFromMeshLODs: LOD {0} has invalid skinning data or the bone data is not compatible with the specified skeleton."), FText::AsNumber(LodIdx)))
509             Возвращает nullptr
515         Объявляет — TMap<FName, FVector4f> BoneColors;
516         Если (AttribSet->GetBoneNames() && AttribSet->GetBoneColors())
518           Цикл — for (int32 BoneIndex = 0; BoneIndex < AttribSet->GetNumBones(); BoneIndex++)
520             Вызывает BoneColors.Add(AttribSet->GetBoneNames()->GetValue(BoneIndex), AttribSet->GetBoneColors()->GetValue(BoneIndex))
523         Объявляет — const FReferenceSkeleton* ToRefSkeleton = AssetOptions.RefSkeleton ? AssetOptions.RefSkeleton : &InSkeleton->GetReferenceSkeleton();
525         Вызывает AttribSet->EnableBones(ToRefSkeleton->GetRawBoneNum())
526         Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = ToRefSkeleton->GetRawRefBoneInfo();
527         Объявляет — const TArray<FTransform>& BonePoses = ToRefSkeleton->GetRawRefBonePose();
529         Цикл — for (int32 BoneIndex = 0; BoneIndex < ToRefSkeleton->GetRawBoneNum(); BoneIndex++)
531           Вызывает AttribSet->GetBoneNames()->SetValue(BoneIndex, BoneInfos[BoneIndex].Name)
532           Вызывает AttribSet->GetBoneParentIndices()->SetValue(BoneIndex, BoneInfos[BoneIndex].ParentIndex)
533           Вызывает AttribSet->GetBonePoses()->SetValue(BoneIndex, BonePoses[BoneIndex])
535           Если (const FVector4f* BoneColor = BoneColors.Find(BoneInfos[BoneIndex].Name))
537             Вызывает AttribSet->GetBoneColors()->SetValue(BoneIndex, *BoneColor)
543     Вызывает AssetOptions.SourceMeshes.DynamicMeshes.Add(&FromDynamicMesh)
548 Объявляет — FSkeletalMeshResults ResultData;
549 Объявляет — const ECreateSkeletalMeshResult AssetResult = CreateSkeletalMeshAsset(AssetOptions, ResultData);
551 Если (AssetResult != ECreateSkeletalMeshResult::Ok)
553   Вызывает AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("CreateNewSkeletalMeshAssetFromMeshLODs_Failed", "CreateNewSkeletalMeshAssetFromMeshLODs: Failed to create new Asset"))
554   Возвращает nullptr
557 Вызывает GEditor->EndTransaction()
560 Вызывает FAssetRegistryModule::AssetCreated(ResultData.SkeletalMesh)
562 Записывает в Outcome значение EGeometryScriptOutcomePins::Success
563 Возвращает ResultData.SkeletalMesh
```

<a id="sym-649440"></a>

## UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewSkeletalMeshAssetFromMeshLODs::__anon874010d20402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/CreateNewAssetUtilityFunctions.cpp, строка 430 · function

```
UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewSkeletalMeshAssetFromMeshLODs::__anon874010d20402(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 430–432

```
429 Захват лямбды — [CopyLODMesh]
431 Записывает в *CopyLODMesh значение ReadMesh
```

<a id="sym-649441"></a>

## UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewSkeletalMeshAssetFromMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/CreateNewAssetUtilityFunctions.cpp, строка 567 · function

```
USkeletalMesh * UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewSkeletalMeshAssetFromMesh(UDynamicMesh * FromDynamicMeshLODs,USkeleton * InSkeleton,FString AssetPathAndName,FGeometryScriptCreateNewSkeletalMeshAssetOptions Options,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug)
```

Возвращает результат CreateNewSkeletalMeshAssetFromMeshLODs с аргументами {FromDynamicMeshLODs}, InSkeleton, AssetPathAndName, Options, Outcome, Debug. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–576

```
575 Возвращает CreateNewSkeletalMeshAssetFromMeshLODs({FromDynamicMeshLODs}, InSkeleton, AssetPathAndName, Options, Outcome, Debug)
```

<a id="sym-649442"></a>

## UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewTexture2DAsset

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/CreateNewAssetUtilityFunctions.cpp, строка 578 · function

```
UTexture2D * UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewTexture2DAsset(UTexture2D * FromTexture,FString AssetPathAndName,FGeometryScriptCreateNewTexture2DAssetOptions Options,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug)
```

AST · строки 578–639

```
585 Записывает в Outcome значение EGeometryScriptOutcomePins::Failure
586 Если (FromTexture == nullptr)
588   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("CreateNewTexture2DAsset_InvalidInput1", "CreateNewTexture2DAsset: FromTexture is Null"))
589   Возвращает nullptr
591 Записывает в AssetPathAndName значение UPackageTools::SanitizePackageName(AssetPathAndName)
592 Если (!UE::CreateNewAssetUtilityFunctionsLocals::IsAssetPathValid(AssetPathAndName))
594   Возвращает nullptr
597 Объявляет — UE::AssetUtils::FTexture2DAssetOptions AssetOptions;
598 Записывает в AssetOptions.NewAssetPath значение AssetPathAndName
599 Записывает в AssetOptions.bOverwriteIfExists значение Options.bOverwriteIfExists
601 Объявляет — UE::AssetUtils::FTexture2DAssetResults ResultData;
602 Объявляет — UE::AssetUtils::ECreateTexture2DResult AssetResult = UE::AssetUtils::SaveGeneratedTexture2DAsset( FromTexture, AssetOptions, ResultData);
605 Выбор ветви — switch (AssetResult)
607   Ветка UE::AssetUtils::ECreateTexture2DResult::NameError
609     Объявляет — const FText Error = FText::Format(LOCTEXT("CreateNewTexture2DAsset_InvalidInputName", "CreateNewTexture2DAsset: AssetPathAndName '{0}' already exists."), FText::FromString(AssetPathAndName));
610     Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, Error)
611     Выходит из ближайшего цикла или switch — break;
613   Ветка UE::AssetUtils::ECreateTexture2DResult::OverwriteTypeError
615     Объявляет — const FText Error = FText::Format(LOCTEXT("CreateNewTexture2DAsset_InvalidOverwriteType", "CreateNewTexture2DAsset: AssetPathAndName '{0}' already exists and is not a UTexture2D."), FText::FromString(AssetPathAndName));
616     Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, Error)
617     Выходит из ближайшего цикла или switch — break;
619   Ветка UE::AssetUtils::ECreateTexture2DResult::InvalidInputTexture
621     Объявляет — const FText Error = FText::Format(LOCTEXT("CreateNewTexture2DAsset_InvalidInputPackage", "CreateNewTexture2DAsset: Failed to read input texture '{0}'."), FText::FromString(FromTexture->GetPathName()));
622     Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, Error)
623     Выходит из ближайшего цикла или switch — break;
625   Ветка UE::AssetUtils::ECreateTexture2DResult::InvalidPackage
626   Ветка UE::AssetUtils::ECreateTexture2DResult::UnknownError
628     Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("CreateNewTexture2DAsset_Failed", "CreateNewTexture2DAsset: Failed to create new Asset."))
629     Выходит из ближайшего цикла или switch — break;
631   Ветка UE::AssetUtils::ECreateTexture2DResult::Ok
633     Записывает в Outcome значение EGeometryScriptOutcomePins::Success
634     Выходит из ближайшего цикла или switch — break;
638 Возвращает ResultData.Texture
```

<a id="sym-649443"></a>

## UGeometryScriptLibrary_EditorDynamicMeshFunctions::BeginTrackedMeshChange

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/EditorDynamicMeshUtilityFunctions.cpp, строка 30 · function

```
UDynamicMesh * UGeometryScriptLibrary_EditorDynamicMeshFunctions::BeginTrackedMeshChange(UDynamicMesh * TargetMesh,FDynamicMeshChangeContainer & ChangeContainer)
```

AST · строки 30–51

```
32 Если ( TargetMesh == nullptr )
34   Вызывает UE_LOGF(LogGeometry, Warning, "BeginTrackedMeshChange: TargetMesh was null")
35   Возвращает TargetMesh
37 Если (ChangeContainer.bIsActive)
39   Вызывает UE_LOGF(LogGeometry, Warning, "BeginTrackedMeshChange: ChangeContainer was marked as active, discarding previous change")
44 Записывает в ChangeContainer.ChangeInternals значение MakeShared<UE::Geometry::FDynamicMeshChangeContainerInternals>()
45 Записывает в ChangeContainer.ChangeInternals->InitialMesh значение MakeShared<UE::Geometry::FDynamicMesh3>(TargetMesh->GetMeshRef())
47 Записывает в ChangeContainer.bIsActive значение true
48 Записывает в ChangeContainer.TargetMesh значение TargetMesh
50 Возвращает TargetMesh
```

<a id="sym-649444"></a>

## UGeometryScriptLibrary_EditorDynamicMeshFunctions::EmitTrackedMeshChange

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/EditorDynamicMeshUtilityFunctions.cpp, строка 53 · function

```
UDynamicMesh * UGeometryScriptLibrary_EditorDynamicMeshFunctions::EmitTrackedMeshChange(UDynamicMesh * TargetMesh,FDynamicMeshChangeContainer & ChangeContainer)
```

AST · строки 53–89

```
55 Если ( TargetMesh == nullptr )
57   Вызывает UE_LOGF(LogGeometry, Warning, "BeginTrackedMeshChange: TargetMesh was null")
58   Возвращает TargetMesh
61 Если (GUndo == nullptr)
63   Вызывает UE_LOGF(LogGeometry, Warning, "EmitTrackedMeshChange: No Transaction is actively open, ignoring.")
64   Возвращает TargetMesh
67 Если (ChangeContainer.bIsActive == false || ChangeContainer.ChangeInternals.IsValid() == false)
69   Вызывает UE_LOGF(LogGeometry, Warning, "EmitTrackedMeshChange: ChangeContainer was not active, ignoring")
70   Возвращает TargetMesh
72 Если (ChangeContainer.TargetMesh != TargetMesh)
74   Вызывает UE_LOGF(LogGeometry, Warning, "EmitTrackedMeshChange: ChangeContainer was created for a different UDynamicMesh, ignoring")
75   Возвращает TargetMesh
78 Объявляет — TUniquePtr<FMeshReplacementChange> Change = MakeUnique<FMeshReplacementChange>( ChangeContainer.ChangeInternals->InitialMesh, MakeShared<FDynamicMesh3>(TargetMesh->GetMeshRef()) );
82 Записывает в ChangeContainer.bIsActive значение false
83 Записывает в ChangeContainer.TargetMesh значение nullptr
84 Вызывает ChangeContainer.ChangeInternals.Reset()
86 Вызывает GUndo->StoreUndo(TargetMesh, MoveTemp(Change))
88 Возвращает TargetMesh
```

<a id="sym-649445"></a>

## UGeometryScriptLibrary_EditorDynamicMeshFunctions::StashDebugMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/EditorDynamicMeshUtilityFunctions.cpp, строка 93 · function

```
UDynamicMesh * UGeometryScriptLibrary_EditorDynamicMeshFunctions::StashDebugMesh(UDynamicMesh * TargetMesh,FString DebugMeshName)
```

AST · строки 93–100

```
95 Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { UE::Geometry::Debug::StashDebugMesh(ReadMesh, DebugMeshName); })
99 Возвращает TargetMesh
```

<a id="sym-649446"></a>

## UGeometryScriptLibrary_EditorDynamicMeshFunctions::StashDebugMesh::__anon9c7ced4d0102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/EditorDynamicMeshUtilityFunctions.cpp, строка 96 · function

```
UGeometryScriptLibrary_EditorDynamicMeshFunctions::StashDebugMesh::__anon9c7ced4d0102(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [&]
97 Вызывает UE::Geometry::Debug::StashDebugMesh(ReadMesh, DebugMeshName)
```

<a id="sym-649447"></a>

## UGeometryScriptLibrary_EditorDynamicMeshFunctions::FetchDebugMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/EditorDynamicMeshUtilityFunctions.cpp, строка 103 · function

```
UDynamicMesh * UGeometryScriptLibrary_EditorDynamicMeshFunctions::FetchDebugMesh(FString DebugMeshName,UDynamicMesh * ToTargetMesh,bool bClearDebugMesh,bool & bDebugMeshExists)
```

AST · строки 103–117

```
105 Записывает в bDebugMeshExists значение false
106 Объявляет — FDynamicMesh3 ResultMesh;
107 Если (UE::Geometry::Debug::FetchDebugMesh(DebugMeshName, ResultMesh, bClearDebugMesh))
109   Вызывает ToTargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { EditMesh = MoveTemp(ResultMesh); })
113   Записывает в bDebugMeshExists значение true
116 Возвращает ToTargetMesh
```

<a id="sym-649448"></a>

## UGeometryScriptLibrary_EditorDynamicMeshFunctions::FetchDebugMesh::__anon9c7ced4d0202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/EditorDynamicMeshUtilityFunctions.cpp, строка 110 · function

```
UGeometryScriptLibrary_EditorDynamicMeshFunctions::FetchDebugMesh::__anon9c7ced4d0202(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [&]
111 Записывает в EditMesh значение MoveTemp(ResultMesh)
```

<a id="sym-649449"></a>

## UGeometryScriptLibrary_EditorTextureMapFunctions::ChannelPack

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/EditorTextureMapFunctions.cpp, строка 22 · function

```
FGeometryScriptChannelPackResult UGeometryScriptLibrary_EditorTextureMapFunctions::ChannelPack(FGeometryScriptChannelPackSource RChannelSource,FGeometryScriptChannelPackSource GChannelSource,FGeometryScriptChannelPackSource BChannelSource,FGeometryScriptChannelPackSource AChannelSource,bool bOutputSRGB,UGeometryScriptDebug * Debug)
```

AST · строки 22–639

```
30 Объявляет — FGeometryScriptChannelPackResult Result;
32 Операция — struct FInputInfo { FImage Image; FGeometryScriptChannelPackSource Source; FText NoValidChannelError; FText InvalidChannelError; FText CouldNotReadTextureError; }
41 Объявляет — FInputInfo Infos[4] = { { {}, // Filled in later RChannelSource, LOCTEXT("ChannelPack_NoValidChannelError_R", "ChannelPack: RChannelSource given a Texture which has no readable source Channel"), LOCTEXT("ChannelPack_InvalidChannelError_R", "ChannelPack: RChannelSource given a Channel incompatible with the Texture's pixel format"), LOCTEXT("ChannelPack_TexReadFailed_R", "ChannelPack: RChannelSource Texture could not be read."), }, { {}, // Filled in later GChannelSource, LOCTEXT("ChannelPack_NoValidChannelError_G", "ChannelPack: GChannelSource given a Texture which has no readable source Channel"), LOCTEXT("ChannelPack_InvalidChannelError_G", "ChannelPack: GChannelSource given a Channel incompatible with the Texture's pixel format"), LOCTEXT("ChannelPack_TexReadFailed_G", "ChannelPack: GChannelSource Texture could not be read."), }, { {}, // Filled in later BChannelSource, LOCTEXT("ChannelPack_NoValidChannelError_B", "ChannelPack: BChannelSource given a Texture which has no readable source Channel"), LOCTEXT("ChannelPack_InvalidChannelError_B", "ChannelPack: BChannelSource given a Channel incompatible with the Texture's pixel format"), LOCTEXT("ChannelPack_TexReadFailed_B", "ChannelPack: BChannelSource Texture could not be read."), }, { {}, // Filled in later AChannelSource, LOCTEXT("ChannelPack_NoValidChannelError_A", "ChannelPack: AChannelSource given a Texture which has no readable source Channel"), LOCTEXT("ChannelPack_InvalidChannelError_A", "ChannelPack: AChannelSource given a Channel incompatible with the Texture's pixel format"), LOCTEXT("ChannelPack_TexReadFailed_A", "ChannelPack: AChannelSource Texture could not be read."), }, };
85 Объявляет — const FText AllInputTexturesNullError = LOCTEXT("ChannelPack_AllInputTexturesNull", "ChannelPack: All input textures were null, this node requires at least one non-null input texture");
87 Объявляет — const FText FailedToFindValidTextureSource = LOCTEXT("ChannelPack_FailedToFindValidTextureSource", "ChannelPack: Failed to find a valid source format for input textures. Sources may be cooked assets / lacking source data");
89 Объявляет — const FText MismatchingResolutionError = LOCTEXT("ChannelPack_MismatchingResolution", "ChannelPack: All non-null source textures must have matching sizes/resolutions");
91 Объявляет — const FText NoValidChannelsForOutputError = LOCTEXT("ChannelPack_NoValidChannelsForOutput", "ChannelPack: Deduced an output texture which has no valid channels");
93 Объявляет — const FText CouldNotCreateOutputError = LOCTEXT("ChannelPack_CouldNotCreateOutput", "ChannelPack: Could not create output texture");
95 Объявляет — const FText CouldNotCopyDataToOutputError = LOCTEXT("ChannelPack_CouldNotCopyDataToOutput", "ChannelPack: Could not copy platform data to source data in the output texture");
102 Объявляет — ETextureSourceFormat OutputSourceFormat = TSF_Invalid;
103 Объявляет — FImageDimensions Dimensions(0, 0);
104 Объявляет — bool bAllInputTexturesNull = true;
106 Цикл — for (int InfoIndex = 0; InfoIndex < 4; ++InfoIndex)
108   Объявляет — const FInputInfo& Info = Infos[InfoIndex];
109   Объявляет — const TObjectPtr<UTexture2D> Texture = Info.Source.Texture;
110   Если (!Texture)
112     Переходит к следующей итерации — continue;
115   Записывает в bAllInputTexturesNull значение false
118   Вызывает FTextureCompilingManager::Get().FinishCompilation({ Texture })
122   Объявляет — FImageDimensions TextureDimensions(Texture->GetSizeX(), Texture->GetSizeY());
123   Если (Dimensions == FImageDimensions(0, 0))
125     Записывает в Dimensions значение TextureDimensions
127   Иначе
127     Если (Dimensions != TextureDimensions)
129       Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, MismatchingResolutionError)
130       Возвращает Result
135   Если (OutputSourceFormat == TSF_Invalid)
137     Записывает в OutputSourceFormat значение Texture->Source.GetFormat()
139   Иначе
141     Записывает в OutputSourceFormat значение FImageCoreUtils::GetCommonSourceFormat(OutputSourceFormat, Texture->Source.GetFormat())
146   Объявляет — EPixelFormatChannelFlags ValidChannels = GetPixelFormatValidChannels(Texture->GetPixelFormat());
148   Если (ValidChannels == EPixelFormatChannelFlags::None)
150     Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, Info.NoValidChannelError)
151     Возвращает Result
154   Объявляет — const auto InvalidChannel = [&Info, ValidChannels] (EGeometryScriptRGBAChannel Test, EPixelFormatChannelFlags Required) { if (Info.Source.Channel == Test) { return !EnumHasAnyFlags(ValidChannels, Required); } return false; };
163   Если (InvalidChannel(EGeometryScriptRGBAChannel::R, EPixelFormatChannelFlags::R) || InvalidChannel(EGeometryScriptRGBAChannel::G, EPixelFormatChannelFlags::G) || InvalidChannel(EGeometryScriptRGBAChannel::B, EPixelFormatChannelFlags::B) || InvalidChannel(EGeometryScriptRGBAChannel::A, EPixelFormatChannelFlags::A))
168     Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, Info.InvalidChannelError)
169     Возвращает Result
173 Если (bAllInputTexturesNull)
175   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, AllInputTexturesNullError)
176   Возвращает Result
179 Если (OutputSourceFormat == TSF_Invalid)
181   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, FailedToFindValidTextureSource)
182   Возвращает Result
189 Объявляет — ERawImageFormat::Type OutEquivalentFormat;
190 Объявляет — const ERawImageFormat::Type OutputRawImageFormat = FImageCoreUtils::ConvertToRawImageFormat(OutputSourceFormat);
192 Объявляет — const EPixelFormat OutputPixelFormat = FImageCoreUtils::GetPixelFormatForRawImageFormat(OutputRawImageFormat, &OutEquivalentFormat);
195 Объявляет — EPixelFormatChannelFlags OutputValidChannels = GetPixelFormatValidChannels(OutputPixelFormat);
201 Если (OutputValidChannels == EPixelFormatChannelFlags::None)
203   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, NoValidChannelsForOutputError)
204   Возвращает Result
211 Цикл — for (int InfoIndex = 0; InfoIndex < 4; InfoIndex++)
213   Объявляет — FInputInfo& Info = Infos[InfoIndex];
214   Объявляет — const TObjectPtr<UTexture2D> Texture = Info.Source.Texture;
215   Если (Texture)
218     Объявляет — bool bSuccess = FImageUtils::GetTexture2DSourceImage(Texture, Info.Image);
219     Если (!bSuccess)
221       Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, Info.CouldNotReadTextureError)
222       Возвращает Result
225     Выбор ветви — switch (Info.Source.ReadGammaSpace)
227       Ветка EGeometryScriptReadGammaSpace::FromTextureSettings
228         Вызывает Info.Image.ChangeFormat(OutputRawImageFormat, Texture->SRGB ? EGammaSpace::sRGB : EGammaSpace::Linear)
229         Выходит из ближайшего цикла или switch — break;
230       Ветка EGeometryScriptReadGammaSpace::Linear
231         Вызывает Info.Image.ChangeFormat(OutputRawImageFormat, EGammaSpace::Linear)
232         Выходит из ближайшего цикла или switch — break;
233       Ветка EGeometryScriptReadGammaSpace::SRGB
234         Вызывает Info.Image.ChangeFormat(OutputRawImageFormat, EGammaSpace::sRGB)
235         Выходит из ближайшего цикла или switch — break;
236       Ветка default
237         Вызывает ensure(false)
242 Объявляет — FImage OutputImage;
243 Вызывает OutputImage.Init( Dimensions.GetWidth(), Dimensions.GetHeight(), OutputRawImageFormat, bOutputSRGB ? EGammaSpace::sRGB : EGammaSpace::Linear)
249 Выбор ветви — switch (OutputImage.Format)
251   Ветка ERawImageFormat::G8
254     Вызывает ensure(EnumHasAnyFlags(OutputValidChannels, EPixelFormatChannelFlags::R))
255     Объявляет — const FImage& RChannelImage = Infos[0].Image;
257     Объявляет — TArrayView64<uint8> Pixels = OutputImage.AsG8();
258     Цикл — for (int PixelIndex = 0; PixelIndex < Pixels.Num(); ++PixelIndex)
260       Объявляет — uint8& Pixel = Pixels[PixelIndex];
261       Записывает в Pixel значение RChannelSource.Texture ? RChannelImage.AsG8()[PixelIndex] : static_cast<uint8>(RChannelSource.DefaultValue)
265     Выходит из ближайшего цикла или switch — break;
267   Ветка ERawImageFormat::G16
272     Вызывает ensure(EnumHasAnyFlags(OutputValidChannels, EPixelFormatChannelFlags::R))
273     Объявляет — const FImage& RChannelImage = Infos[0].Image;
275     Объявляет — TArrayView64<uint16> Pixels = OutputImage.AsG16();
276     Цикл — for (int PixelIndex = 0; PixelIndex < Pixels.Num(); ++PixelIndex)
278       Объявляет — uint16& Pixel = Pixels[PixelIndex];
279       Записывает в Pixel значение RChannelSource.Texture ? RChannelImage.AsG16()[PixelIndex] : static_cast<uint16>(RChannelSource.DefaultValue)
283     Выходит из ближайшего цикла или switch — break;
285   Ветка ERawImageFormat::BGRA8
287     Вызывает ensure(OutputValidChannels == EPixelFormatChannelFlags::RGBA)
289     Объявляет — auto GetValue = [&Infos](EGeometryScriptRGBAChannel OutChannel, int PixelIndex) -> uint8 { const FImage& Image = Infos[static_cast<int>(OutChannel)].Image; const FGeometryScriptChannelPackSource& Source = Infos[static_cast<int>(OutChannel)].Source; if (Source.Texture) { switch (Source.Channel) { case EGeometryScriptRGBAChannel::R: return Image.AsBGRA8()[PixelIndex].R; case EGeometryScriptRGBAChannel::G: return Image.AsBGRA8()[PixelIndex].G; case EGeometryScriptRGBAChannel::B: return Image.AsBGRA8()[PixelIndex].B; case EGeometryScriptRGBAChannel::A: return Image.AsBGRA8()[PixelIndex].A; } } return static_cast<uint8>(Source.DefaultValue); };
310     Объявляет — TArrayView64<FColor> Pixels = OutputImage.AsBGRA8();
311     Цикл — for (int PixelIndex = 0; PixelIndex < Pixels.Num(); ++PixelIndex)
313       Объявляет — FColor& Pixel = Pixels[PixelIndex];
314       Записывает в Pixel.R значение GetValue(EGeometryScriptRGBAChannel::R, PixelIndex)
315       Записывает в Pixel.G значение GetValue(EGeometryScriptRGBAChannel::G, PixelIndex)
316       Записывает в Pixel.B значение GetValue(EGeometryScriptRGBAChannel::B, PixelIndex)
317       Записывает в Pixel.A значение GetValue(EGeometryScriptRGBAChannel::A, PixelIndex)
319     Выходит из ближайшего цикла или switch — break;
321   Ветка ERawImageFormat::BGRE8
323     Вызывает ensure(OutputValidChannels == EPixelFormatChannelFlags::RGBA)
325     Объявляет — auto GetValue = [&Infos](EGeometryScriptRGBAChannel OutChannel, int PixelIndex) -> uint8 { const FImage& Image = Infos[static_cast<int>(OutChannel)].Image; const FGeometryScriptChannelPackSource& Source = Infos[static_cast<int>(OutChannel)].Source; if (Source.Texture) { switch (Source.Channel) { case EGeometryScriptRGBAChannel::R: return Image.AsBGRE8()[PixelIndex].R; case EGeometryScriptRGBAChannel::G: return Image.AsBGRE8()[PixelIndex].G; case EGeometryScriptRGBAChannel::B: return Image.AsBGRE8()[PixelIndex].B; case EGeometryScriptRGBAChannel::A: return Image.AsBGRE8()[PixelIndex].A; } } return static_cast<uint8>(Source.DefaultValue); };
346     Объявляет — TArrayView64<FColor> Pixels = OutputImage.AsBGRE8();
347     Цикл — for (int PixelIndex = 0; PixelIndex < Pixels.Num(); ++PixelIndex)
349       Объявляет — FColor& Pixel = Pixels[PixelIndex];
350       Записывает в Pixel.R значение GetValue(EGeometryScriptRGBAChannel::R, PixelIndex)
351       Записывает в Pixel.G значение GetValue(EGeometryScriptRGBAChannel::G, PixelIndex)
352       Записывает в Pixel.B значение GetValue(EGeometryScriptRGBAChannel::B, PixelIndex)
353       Записывает в Pixel.A значение GetValue(EGeometryScriptRGBAChannel::A, PixelIndex)
355     Выходит из ближайшего цикла или switch — break;
357   Ветка ERawImageFormat::RGBA16
359     Вызывает ensure(OutputValidChannels == EPixelFormatChannelFlags::RGBA)
361     Объявляет — auto GetValue = [&Infos](EGeometryScriptRGBAChannel OutChannel, int PixelIndex) -> uint16 { const FImage& Image = Infos[static_cast<int>(OutChannel)].Image; const FGeometryScriptChannelPackSource& Source = Infos[static_cast<int>(OutChannel)].Source; if (Source.Texture) { switch (Source.Channel) { case EGeometryScriptRGBAChannel::R: return Image.AsRGBA16()[PixelIndex * 4 + 0]; case EGeometryScriptRGBAChannel::G: return Image.AsRGBA16()[PixelIndex * 4 + 1]; case EGeometryScriptRGBAChannel::B: return Image.AsRGBA16()[PixelIndex * 4 + 2]; case EGeometryScriptRGBAChannel::A: return Image.AsRGBA16()[PixelIndex * 4 + 3]; } } return static_cast<uint16>(Source.DefaultValue); };
382     Объявляет — TArrayView64<uint16> Texels = OutputImage.AsRGBA16();
383     Цикл — for (int PixelIndex = 0; PixelIndex < Texels.Num() / 4; ++PixelIndex)
385       Записывает в Texels[PixelIndex * 4 + 0] значение GetValue(EGeometryScriptRGBAChannel::R, PixelIndex)
386       Записывает в Texels[PixelIndex * 4 + 1] значение GetValue(EGeometryScriptRGBAChannel::G, PixelIndex)
387       Записывает в Texels[PixelIndex * 4 + 2] значение GetValue(EGeometryScriptRGBAChannel::B, PixelIndex)
388       Записывает в Texels[PixelIndex * 4 + 3] значение GetValue(EGeometryScriptRGBAChannel::A, PixelIndex)
390     Выходит из ближайшего цикла или switch — break;
392   Ветка ERawImageFormat::RGBA16F
394     Вызывает ensure(OutputValidChannels == EPixelFormatChannelFlags::RGBA)
396     Объявляет — auto GetValue = [&Infos](EGeometryScriptRGBAChannel OutChannel, int PixelIndex) -> FFloat16 { const FImage& Image = Infos[static_cast<int>(OutChannel)].Image; const FGeometryScriptChannelPackSource& Source = Infos[static_cast<int>(OutChannel)].Source; if (Source.Texture) { switch (Source.Channel) { case EGeometryScriptRGBAChannel::R: return Image.AsRGBA16F()[PixelIndex].R; case EGeometryScriptRGBAChannel::G: return Image.AsRGBA16F()[PixelIndex].G; case EGeometryScriptRGBAChannel::B: return Image.AsRGBA16F()[PixelIndex].B; case EGeometryScriptRGBAChannel::A: return Image.AsRGBA16F()[PixelIndex].A; } } return FFloat16(Source.DefaultValue); };
417     Объявляет — TArrayView64<FFloat16Color> Pixels = OutputImage.AsRGBA16F();
418     Цикл — for (int PixelIndex = 0; PixelIndex < Pixels.Num(); ++PixelIndex)
420       Объявляет — FFloat16Color& Pixel = Pixels[PixelIndex];
421       Записывает в Pixel.R значение GetValue(EGeometryScriptRGBAChannel::R, PixelIndex)
422       Записывает в Pixel.G значение GetValue(EGeometryScriptRGBAChannel::G, PixelIndex)
423       Записывает в Pixel.B значение GetValue(EGeometryScriptRGBAChannel::B, PixelIndex)
424       Записывает в Pixel.A значение GetValue(EGeometryScriptRGBAChannel::A, PixelIndex)
426     Выходит из ближайшего цикла или switch — break;
428   Ветка ERawImageFormat::RGBA32F
430     Вызывает ensure(OutputValidChannels == EPixelFormatChannelFlags::RGBA)
432     Объявляет — auto GetValue = [&Infos](EGeometryScriptRGBAChannel OutChannel, int PixelIndex) -> float { const FImage& Image = Infos[static_cast<int>(OutChannel)].Image; const FGeometryScriptChannelPackSource& Source = Infos[static_cast<int>(OutChannel)].Source; if (Source.Texture) { switch (Source.Channel) { case EGeometryScriptRGBAChannel::R: return Image.AsRGBA32F()[PixelIndex].R; case EGeometryScriptRGBAChannel::G: return Image.AsRGBA32F()[PixelIndex].G; case EGeometryScriptRGBAChannel::B: return Image.AsRGBA32F()[PixelIndex].B; case EGeometryScriptRGBAChannel::A: return Image.AsRGBA32F()[PixelIndex].A; } } return Source.DefaultValue; };
453     Объявляет — TArrayView64<FLinearColor> Pixels = OutputImage.AsRGBA32F();
454     Цикл — for (int PixelIndex = 0; PixelIndex < Pixels.Num(); ++PixelIndex)
456       Объявляет — FLinearColor& Pixel = Pixels[PixelIndex];
457       Записывает в Pixel.R значение GetValue(EGeometryScriptRGBAChannel::R, PixelIndex)
458       Записывает в Pixel.G значение GetValue(EGeometryScriptRGBAChannel::G, PixelIndex)
459       Записывает в Pixel.B значение GetValue(EGeometryScriptRGBAChannel::B, PixelIndex)
460       Записывает в Pixel.A значение GetValue(EGeometryScriptRGBAChannel::A, PixelIndex)
462     Выходит из ближайшего цикла или switch — break;
464   Ветка ERawImageFormat::R16F
466     Вызывает ensure(OutputValidChannels == EPixelFormatChannelFlags::R)
467     Объявляет — const FImage& RChannelImage = Infos[0].Image;
469     Объявляет — TArrayView64<FFloat16> Pixels = OutputImage.AsR16F();
470     Цикл — for (int PixelIndex = 0; PixelIndex < Pixels.Num(); ++PixelIndex)
472       Объявляет — FFloat16& Pixel = Pixels[PixelIndex];
473       Записывает в Pixel значение RChannelSource.Texture ? RChannelImage.AsR16F()[PixelIndex] : FFloat16(RChannelSource.DefaultValue)
477     Выходит из ближайшего цикла или switch — break;
479   Ветка ERawImageFormat::R32F
481     Вызывает ensure(OutputValidChannels == EPixelFormatChannelFlags::R)
482     Объявляет — const FImage& RChannelImage = Infos[0].Image;
484     Объявляет — TArrayView64<float> Pixels = OutputImage.AsR32F();
485     Цикл — for (int PixelIndex = 0; PixelIndex < Pixels.Num(); ++PixelIndex)
487       Объявляет — float& Pixel = Pixels[PixelIndex];
488       Записывает в Pixel значение RChannelSource.Texture ? RChannelImage.AsR32F()[PixelIndex] : RChannelSource.DefaultValue
492     Выходит из ближайшего цикла или switch — break;
494   Ветка default
496     Вызывает ensure(false)
497     Выходит из ближайшего цикла или switch — break;
500 Если (OutEquivalentFormat != OutputRawImageFormat)
512   Объявляет — FImage OutputImageConverted;
513   Вызывает OutputImage.CopyTo(OutputImageConverted, OutEquivalentFormat, bOutputSRGB ? EGammaSpace::sRGB : EGammaSpace::Linear)
514   Записывает в Result.Output значение FImageUtils::CreateTexture2DFromImage(OutputImageConverted)
516 Иначе
518   Записывает в Result.Output значение FImageUtils::CreateTexture2DFromImage(OutputImage)
521 Если (Result.Output == nullptr)
523   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, CouldNotCreateOutputError)
524   Возвращает Result
532 Вызывает Result.Output->WaitForPendingInitOrStreaming()
533 Вызывает Result.Output->PreEditChange(nullptr)
536 Записывает в Result.Output->SRGB значение bOutputSRGB
537 Записывает в Result.Output->CompressionNone значение true
538 Записывает в Result.Output->MipGenSettings значение TMGS_NoMipmaps
539 Записывает в Result.Output->CompressionSettings значение TC_Default
541 Объявляет — const int32 SizeX = Dimensions.GetWidth();
542 Объявляет — const int32 SizeY = Dimensions.GetHeight();
544 Объявляет — void* RawMipData = Result.Output->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_ONLY);
545 Если (RawMipData == nullptr)
547   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, CouldNotCopyDataToOutputError)
548   Возвращает Result
551 Выбор ветви — switch (OutEquivalentFormat)
553   Ветка ERawImageFormat::G8
555     Объявляет — const uint8* SourceMipData = reinterpret_cast<const uint8*>(RawMipData);
556     Вызывает Result.Output->Source.Init2DWithMipChain(SizeX, SizeY, TSF_G8)
557     Объявляет — uint8* DestData = Result.Output->Source.LockMip(0);
558     Вызывает FMemory::Memcpy(DestData, SourceMipData, SizeX * SizeY * sizeof(uint8))
559     Выходит из ближайшего цикла или switch — break;
561   Ветка ERawImageFormat::G16
563     Объявляет — const uint16* SourceMipData = reinterpret_cast<const uint16*>(RawMipData);
564     Вызывает Result.Output->Source.Init2DWithMipChain(SizeX, SizeY, TSF_G16)
565     Объявляет — uint8* DestData = Result.Output->Source.LockMip(0);
566     Вызывает FMemory::Memcpy(DestData, SourceMipData, SizeX * SizeY * sizeof(uint16))
567     Выходит из ближайшего цикла или switch — break;
569   Ветка ERawImageFormat::BGRA8
571     Объявляет — const FColor* SourceMipData = reinterpret_cast<const FColor*>(RawMipData);
572     Вызывает Result.Output->Source.Init2DWithMipChain(SizeX, SizeY, TSF_BGRA8)
573     Объявляет — uint8* DestData = Result.Output->Source.LockMip(0);
574     Вызывает FMemory::Memcpy(DestData, SourceMipData, Result.Output->Source.CalcMipSize(0))
575     Выходит из ближайшего цикла или switch — break;
577   Ветка ERawImageFormat::BGRE8
579     Объявляет — const FColor* SourceMipData = reinterpret_cast<const FColor*>(RawMipData);
580     Вызывает Result.Output->Source.Init2DWithMipChain(SizeX, SizeY, TSF_BGRE8)
581     Объявляет — uint8* DestData = Result.Output->Source.LockMip(0);
582     Вызывает FMemory::Memcpy(DestData, SourceMipData, Result.Output->Source.CalcMipSize(0))
583     Выходит из ближайшего цикла или switch — break;
585   Ветка ERawImageFormat::RGBA16
587     Объявляет — const uint16* SourceMipData = reinterpret_cast<const uint16*>(RawMipData);
588     Вызывает Result.Output->Source.Init2DWithMipChain(SizeX, SizeY, TSF_RGBA16)
589     Объявляет — uint8* DestData = Result.Output->Source.LockMip(0);
590     Вызывает FMemory::Memcpy(DestData, SourceMipData, Result.Output->Source.CalcMipSize(0))
591     Выходит из ближайшего цикла или switch — break;
593   Ветка ERawImageFormat::RGBA16F
595     Объявляет — const FFloat16* SourceMipData = reinterpret_cast<const FFloat16*>(RawMipData);
596     Вызывает Result.Output->Source.Init2DWithMipChain(SizeX, SizeY, TSF_RGBA16F)
597     Объявляет — uint8* DestData = Result.Output->Source.LockMip(0);
598     Вызывает FMemory::Memcpy(DestData, SourceMipData, Result.Output->Source.CalcMipSize(0))
599     Выходит из ближайшего цикла или switch — break;
601   Ветка ERawImageFormat::RGBA32F
603     Объявляет — const FLinearColor* SourceMipData = reinterpret_cast<const FLinearColor*>(RawMipData);
604     Вызывает Result.Output->Source.Init2DWithMipChain(SizeX, SizeY, TSF_RGBA32F)
605     Объявляет — uint8* DestData = Result.Output->Source.LockMip(0);
606     Вызывает FMemory::Memcpy(DestData, SourceMipData, Result.Output->Source.CalcMipSize(0))
607     Выходит из ближайшего цикла или switch — break;
609   Ветка ERawImageFormat::R16F
611     Объявляет — const FFloat16* SourceMipData = reinterpret_cast<const FFloat16*>(RawMipData);
612     Вызывает Result.Output->Source.Init2DWithMipChain(SizeX, SizeY, TSF_R16F)
613     Объявляет — uint8* DestData = Result.Output->Source.LockMip(0);
614     Вызывает FMemory::Memcpy(DestData, SourceMipData, Result.Output->Source.CalcMipSize(0))
615     Выходит из ближайшего цикла или switch — break;
617   Ветка ERawImageFormat::R32F
619     Объявляет — const float* SourceMipData = reinterpret_cast<const float*>(RawMipData);
620     Вызывает Result.Output->Source.Init2DWithMipChain(SizeX, SizeY, TSF_R32F)
621     Объявляет — uint8* DestData = Result.Output->Source.LockMip(0);
622     Вызывает FMemory::Memcpy(DestData, SourceMipData, Result.Output->Source.CalcMipSize(0))
623     Выходит из ближайшего цикла или switch — break;
625   Ветка default
627     Вызывает ensure(false)
628     Выходит из ближайшего цикла или switch — break;
631 Вызывает Result.Output->Source.UnlockMip(0)
632 Вызывает Result.Output->GetPlatformData()->Mips[0].BulkData.Unlock()
633 Вызывает Result.Output->UpdateResource()
636 Вызывает Result.Output->PostEditChange()
638 Возвращает Result
```

<a id="sym-649450"></a>

## UGeometryScriptLibrary_EditorTextureMapFunctions::ChannelPack::__anonad5f73760102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/EditorTextureMapFunctions.cpp, строка 155 · function

```
UGeometryScriptLibrary_EditorTextureMapFunctions::ChannelPack::__anonad5f73760102(EGeometryScriptRGBAChannel Test, EPixelFormatChannelFlags Required)
```

Лямбда AST · строки 155–161

```
154 Захват лямбды — [&Info, ValidChannels]
156 Если (Info.Source.Channel == Test)
158   Возвращает !EnumHasAnyFlags(ValidChannels, Required)
160 Возвращает false
```

<a id="sym-649451"></a>

## UGeometryScriptLibrary_EditorTextureMapFunctions::ChannelPack::__anonad5f73760202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/EditorTextureMapFunctions.cpp, строка 290 · function

```
uint8 UGeometryScriptLibrary_EditorTextureMapFunctions::ChannelPack::__anonad5f73760202(EGeometryScriptRGBAChannel OutChannel, int PixelIndex)
```

Лямбда AST · строки 290–308

```
289 Захват лямбды — [&Infos]
291 Объявляет — const FImage& Image = Infos[static_cast<int>(OutChannel)].Image;
292 Объявляет — const FGeometryScriptChannelPackSource& Source = Infos[static_cast<int>(OutChannel)].Source;
293 Если (Source.Texture)
295   Выбор ветви — switch (Source.Channel)
297     Ветка EGeometryScriptRGBAChannel::R
298       Возвращает Image.AsBGRA8()[PixelIndex].R
299     Ветка EGeometryScriptRGBAChannel::G
300       Возвращает Image.AsBGRA8()[PixelIndex].G
301     Ветка EGeometryScriptRGBAChannel::B
302       Возвращает Image.AsBGRA8()[PixelIndex].B
303     Ветка EGeometryScriptRGBAChannel::A
304       Возвращает Image.AsBGRA8()[PixelIndex].A
307 Возвращает static_cast<uint8>(Source.DefaultValue)
```

<a id="sym-649452"></a>

## UGeometryScriptLibrary_EditorTextureMapFunctions::ChannelPack::__anonad5f73760302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/EditorTextureMapFunctions.cpp, строка 326 · function

```
uint8 UGeometryScriptLibrary_EditorTextureMapFunctions::ChannelPack::__anonad5f73760302(EGeometryScriptRGBAChannel OutChannel, int PixelIndex)
```

Лямбда AST · строки 326–344

```
325 Захват лямбды — [&Infos]
327 Объявляет — const FImage& Image = Infos[static_cast<int>(OutChannel)].Image;
328 Объявляет — const FGeometryScriptChannelPackSource& Source = Infos[static_cast<int>(OutChannel)].Source;
329 Если (Source.Texture)
331   Выбор ветви — switch (Source.Channel)
333     Ветка EGeometryScriptRGBAChannel::R
334       Возвращает Image.AsBGRE8()[PixelIndex].R
335     Ветка EGeometryScriptRGBAChannel::G
336       Возвращает Image.AsBGRE8()[PixelIndex].G
337     Ветка EGeometryScriptRGBAChannel::B
338       Возвращает Image.AsBGRE8()[PixelIndex].B
339     Ветка EGeometryScriptRGBAChannel::A
340       Возвращает Image.AsBGRE8()[PixelIndex].A
343 Возвращает static_cast<uint8>(Source.DefaultValue)
```

<a id="sym-649453"></a>

## UGeometryScriptLibrary_EditorTextureMapFunctions::ChannelPack::__anonad5f73760402

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/EditorTextureMapFunctions.cpp, строка 362 · function

```
uint16 UGeometryScriptLibrary_EditorTextureMapFunctions::ChannelPack::__anonad5f73760402(EGeometryScriptRGBAChannel OutChannel, int PixelIndex)
```

Лямбда AST · строки 362–380

```
361 Захват лямбды — [&Infos]
363 Объявляет — const FImage& Image = Infos[static_cast<int>(OutChannel)].Image;
364 Объявляет — const FGeometryScriptChannelPackSource& Source = Infos[static_cast<int>(OutChannel)].Source;
365 Если (Source.Texture)
367   Выбор ветви — switch (Source.Channel)
369     Ветка EGeometryScriptRGBAChannel::R
370       Возвращает Image.AsRGBA16()[PixelIndex * 4 + 0]
371     Ветка EGeometryScriptRGBAChannel::G
372       Возвращает Image.AsRGBA16()[PixelIndex * 4 + 1]
373     Ветка EGeometryScriptRGBAChannel::B
374       Возвращает Image.AsRGBA16()[PixelIndex * 4 + 2]
375     Ветка EGeometryScriptRGBAChannel::A
376       Возвращает Image.AsRGBA16()[PixelIndex * 4 + 3]
379 Возвращает static_cast<uint16>(Source.DefaultValue)
```

<a id="sym-649454"></a>

## UGeometryScriptLibrary_EditorTextureMapFunctions::ChannelPack::__anonad5f73760502

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/EditorTextureMapFunctions.cpp, строка 397 · function

```
FFloat16 UGeometryScriptLibrary_EditorTextureMapFunctions::ChannelPack::__anonad5f73760502(EGeometryScriptRGBAChannel OutChannel, int PixelIndex)
```

Лямбда AST · строки 397–415

```
396 Захват лямбды — [&Infos]
398 Объявляет — const FImage& Image = Infos[static_cast<int>(OutChannel)].Image;
399 Объявляет — const FGeometryScriptChannelPackSource& Source = Infos[static_cast<int>(OutChannel)].Source;
400 Если (Source.Texture)
402   Выбор ветви — switch (Source.Channel)
404     Ветка EGeometryScriptRGBAChannel::R
405       Возвращает Image.AsRGBA16F()[PixelIndex].R
406     Ветка EGeometryScriptRGBAChannel::G
407       Возвращает Image.AsRGBA16F()[PixelIndex].G
408     Ветка EGeometryScriptRGBAChannel::B
409       Возвращает Image.AsRGBA16F()[PixelIndex].B
410     Ветка EGeometryScriptRGBAChannel::A
411       Возвращает Image.AsRGBA16F()[PixelIndex].A
414 Возвращает FFloat16(Source.DefaultValue)
```

<a id="sym-649455"></a>

## UGeometryScriptLibrary_EditorTextureMapFunctions::ChannelPack::__anonad5f73760602

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/EditorTextureMapFunctions.cpp, строка 433 · function

```
float UGeometryScriptLibrary_EditorTextureMapFunctions::ChannelPack::__anonad5f73760602(EGeometryScriptRGBAChannel OutChannel, int PixelIndex)
```

Лямбда AST · строки 433–451

```
432 Захват лямбды — [&Infos]
434 Объявляет — const FImage& Image = Infos[static_cast<int>(OutChannel)].Image;
435 Объявляет — const FGeometryScriptChannelPackSource& Source = Infos[static_cast<int>(OutChannel)].Source;
436 Если (Source.Texture)
438   Выбор ветви — switch (Source.Channel)
440     Ветка EGeometryScriptRGBAChannel::R
441       Возвращает Image.AsRGBA32F()[PixelIndex].R
442     Ветка EGeometryScriptRGBAChannel::G
443       Возвращает Image.AsRGBA32F()[PixelIndex].G
444     Ветка EGeometryScriptRGBAChannel::B
445       Возвращает Image.AsRGBA32F()[PixelIndex].B
446     Ветка EGeometryScriptRGBAChannel::A
447       Возвращает Image.AsRGBA32F()[PixelIndex].A
450 Возвращает Source.DefaultValue
```

<a id="sym-649456"></a>

## UEditorGeometryGenerationManager::Tick

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/EditorGeometryGenerationSubsystem.cpp, строка 10 · function

```
void UEditorGeometryGenerationManager::Tick(float DeltaTime)
```

AST · строки 10–26

```
14 Объявляет — TArray<AGeneratedDynamicMeshActor*> ToRebuild;
15 Перебор — for (AGeneratedDynamicMeshActor* Actor : ActiveGeneratedActors)
17   Если (Actor->IsValidLowLevel() && IsValid(Actor) && !Actor->IsUnreachable() && Actor->GetLevel() != nullptr && Actor->WantsRebuild())
19     Вызывает ToRebuild.Add(Actor)
22 Перебор — for (AGeneratedDynamicMeshActor* Actor : ToRebuild)
24   Вызывает Actor->ExecuteRebuildGeneratedMeshIfPending()
```

<a id="sym-649457"></a>

## UEditorGeometryGenerationManager::IsTickable

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/EditorGeometryGenerationSubsystem.cpp, строка 28 · function

```
bool UEditorGeometryGenerationManager::IsTickable() const
```

AST · строки 28–31

```
30 Возвращает (ActiveGeneratedActors.Num() > 0)
```

<a id="sym-649458"></a>

## UEditorGeometryGenerationManager::GetStatId

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/EditorGeometryGenerationSubsystem.cpp, строка 33 · function

```
TStatId UEditorGeometryGenerationManager::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UEditorGeometryGenerationManager, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UEditorGeometryGenerationManager, STATGROUP_Tickables)
```

<a id="sym-649459"></a>

## UEditorGeometryGenerationManager::Shutdown

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/EditorGeometryGenerationSubsystem.cpp, строка 39 · function

```
void UEditorGeometryGenerationManager::Shutdown()
```

Передаёт управление ActiveGeneratedActors.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает ActiveGeneratedActors.Reset()
```

<a id="sym-649460"></a>

## UEditorGeometryGenerationManager::RegisterGeneratedMeshActor

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/EditorGeometryGenerationSubsystem.cpp, строка 44 · function

```
void UEditorGeometryGenerationManager::RegisterGeneratedMeshActor(AGeneratedDynamicMeshActor * Actor)
```

Передаёт управление ActiveGeneratedActors.Add с аргументами Actor. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает ActiveGeneratedActors.Add(Actor)
```

<a id="sym-649461"></a>

## UEditorGeometryGenerationManager::UnregisterGeneratedMeshActor

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/EditorGeometryGenerationSubsystem.cpp, строка 49 · function

```
void UEditorGeometryGenerationManager::UnregisterGeneratedMeshActor(AGeneratedDynamicMeshActor * Actor)
```

Передаёт управление ActiveGeneratedActors.Remove с аргументами Actor. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает ActiveGeneratedActors.Remove(Actor)
```

<a id="sym-649462"></a>

## UEditorGeometryGenerationSubsystem::Initialize

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/EditorGeometryGenerationSubsystem.cpp, строка 60 · function

```
void UEditorGeometryGenerationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 60–66

```
62 Записывает в GenerationManager значение NewObject<UEditorGeometryGenerationManager>(this)
64 Вызывает GEditor->OnEditorClose().AddUObject(this, &UEditorGeometryGenerationSubsystem::OnShutdown)
65 Вызывает FCoreDelegates::OnEnginePreExit.AddUObject(this, &UEditorGeometryGenerationSubsystem::OnShutdown)
```

<a id="sym-649463"></a>

## UEditorGeometryGenerationSubsystem::Deinitialize

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/EditorGeometryGenerationSubsystem.cpp, строка 68 · function

```
void UEditorGeometryGenerationSubsystem::Deinitialize()
```

AST · строки 68–79

```
70 Вызывает GEditor->OnEditorClose().RemoveAll(this)
71 Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
72 Записывает в bIsShuttingDown значение true
74 Если (GenerationManager)
76   Вызывает GenerationManager->Shutdown()
77   Записывает в GenerationManager значение nullptr
```

<a id="sym-649464"></a>

## UEditorGeometryGenerationSubsystem::OnShutdown

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/EditorGeometryGenerationSubsystem.cpp, строка 82 · function

```
void UEditorGeometryGenerationSubsystem::OnShutdown()
```

Выполняет присваивание bIsShuttingDown из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–85

```
84 Записывает в bIsShuttingDown значение true
```

<a id="sym-649465"></a>

## UEditorGeometryGenerationSubsystem::RegisterGeneratedMeshActor

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/EditorGeometryGenerationSubsystem.cpp, строка 89 · function

```
bool UEditorGeometryGenerationSubsystem::RegisterGeneratedMeshActor(AGeneratedDynamicMeshActor * Actor)
```

AST · строки 89–103

```
91 Если (bIsShuttingDown || GEditor == nullptr)
93   Возвращает false
96 Объявляет — UEditorGeometryGenerationSubsystem* Subsystem = GEditor->GetEditorSubsystem<UEditorGeometryGenerationSubsystem>();
97 Если (ensure(Subsystem))
99   Вызывает Subsystem->GenerationManager->RegisterGeneratedMeshActor(Actor)
100   Возвращает true
102 Возвращает false
```

<a id="sym-649466"></a>

## UEditorGeometryGenerationSubsystem::UnregisterGeneratedMeshActor

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/EditorGeometryGenerationSubsystem.cpp, строка 105 · function

```
void UEditorGeometryGenerationSubsystem::UnregisterGeneratedMeshActor(AGeneratedDynamicMeshActor * Actor)
```

AST · строки 105–117

```
107 Если (bIsShuttingDown || GEditor == nullptr)
109   Завершает вызов без значения
112 Объявляет — UEditorGeometryGenerationSubsystem* Subsystem = GEditor->GetEditorSubsystem<UEditorGeometryGenerationSubsystem>();
113 Если (ensure(Subsystem))
115   Вызывает Subsystem->GenerationManager->UnregisterGeneratedMeshActor(Actor)
```

<a id="sym-649467"></a>

## AGeneratedDynamicMeshActor::AGeneratedDynamicMeshActor

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/GeneratedDynamicMeshActor.cpp, строка 17 · function

```
AGeneratedDynamicMeshActor::AGeneratedDynamicMeshActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–20

```
18 Инициализирует — : Super(ObjectInitializer)
19 Пустое тело функции.
```

<a id="sym-649468"></a>

## AGeneratedDynamicMeshActor::~AGeneratedDynamicMeshActor

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/GeneratedDynamicMeshActor.cpp, строка 22 · function

```
AGeneratedDynamicMeshActor::~AGeneratedDynamicMeshActor()
```

Передаёт управление UnregisterWithGenerationManager без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–26

```
25 Вызывает UnregisterWithGenerationManager()
```

<a id="sym-649469"></a>

## AGeneratedDynamicMeshActor::OnConstruction

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/GeneratedDynamicMeshActor.cpp, строка 29 · function

```
void AGeneratedDynamicMeshActor::OnConstruction(const FTransform & Transform)
```

AST · строки 29–38

```
31 Вызывает Super::OnConstruction(Transform)
37 Записывает в bGeneratedMeshRebuildPending значение true
```

<a id="sym-649470"></a>

## AGeneratedDynamicMeshActor::PostLoad

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/GeneratedDynamicMeshActor.cpp, строка 40 · function

```
void AGeneratedDynamicMeshActor::PostLoad()
```

AST · строки 40–44

```
42 Вызывает Super::PostLoad()
43 Вызывает RegisterWithGenerationManager()
```

<a id="sym-649471"></a>

## AGeneratedDynamicMeshActor::PostActorCreated

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/GeneratedDynamicMeshActor.cpp, строка 46 · function

```
void AGeneratedDynamicMeshActor::PostActorCreated()
```

AST · строки 46–56

```
48 Вызывает Super::PostActorCreated()
49 Вызывает RegisterWithGenerationManager()
52 Если (UDynamicMeshComponent* Component = GetDynamicMeshComponent())
54   Вызывает Component->SetAllowsGeometrySelection(false)
```

<a id="sym-649472"></a>

## AGeneratedDynamicMeshActor::Destroyed

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/GeneratedDynamicMeshActor.cpp, строка 58 · function

```
void AGeneratedDynamicMeshActor::Destroyed()
```

AST · строки 58–62

```
60 Вызывает UnregisterWithGenerationManager()
61 Вызывает Super::Destroyed()
```

<a id="sym-649473"></a>

## AGeneratedDynamicMeshActor::PreRegisterAllComponents

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/GeneratedDynamicMeshActor.cpp, строка 66 · function

```
void AGeneratedDynamicMeshActor::PreRegisterAllComponents()
```

AST · строки 66–79

```
68 Вызывает Super::PreRegisterAllComponents()
71 Если (const ULevel* Level = GetLevel())
74   Если (Level->bIsAssociatingLevel)
76     Вызывает RegisterWithGenerationManager()
```

<a id="sym-649474"></a>

## AGeneratedDynamicMeshActor::PostUnregisterAllComponents

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/GeneratedDynamicMeshActor.cpp, строка 81 · function

```
void AGeneratedDynamicMeshActor::PostUnregisterAllComponents()
```

AST · строки 81–94

```
84 Если (const ULevel* Level = GetLevel())
87   Если (Level->bIsDisassociatingLevel)
89     Вызывает UnregisterWithGenerationManager()
93 Вызывает Super::PostUnregisterAllComponents()
```

<a id="sym-649475"></a>

## AGeneratedDynamicMeshActor::PostEditUndo

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/GeneratedDynamicMeshActor.cpp, строка 99 · function

```
void AGeneratedDynamicMeshActor::PostEditUndo()
```

AST · строки 99–115

```
101 Вызывает Super::PostEditUndo()
107 Если (IsActorBeingDestroyed() || !IsValidChecked(this))
109   Вызывает UnregisterWithGenerationManager()
111 Иначе
113   Вызывает RegisterWithGenerationManager()
```

<a id="sym-649476"></a>

## AGeneratedDynamicMeshActor::PostEditUndo

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/GeneratedDynamicMeshActor.cpp, строка 117 · function

```
void AGeneratedDynamicMeshActor::PostEditUndo(TSharedPtr<ITransactionObjectAnnotation> TransactionAnnotation)
```

AST · строки 117–133

```
119 Вызывает Super::PostEditUndo(TransactionAnnotation)
125 Если (IsActorBeingDestroyed() || !IsValidChecked(this))
127   Вызывает UnregisterWithGenerationManager()
129 Иначе
131   Вызывает RegisterWithGenerationManager()
```

<a id="sym-649477"></a>

## AGeneratedDynamicMeshActor::RegisterWithGenerationManager

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/GeneratedDynamicMeshActor.cpp, строка 138 · function

```
void AGeneratedDynamicMeshActor::RegisterWithGenerationManager()
```

AST · строки 138–158

```
141 Если (HasAnyFlags(RF_ClassDefaultObject))
143   Завершает вызов без значения
148 Если (GetPackage()->GetPIEInstanceID() != INDEX_NONE)
150   Завершает вызов без значения
153 Если (bIsRegisteredWithGenerationManager == false)
156   Записывает в bIsRegisteredWithGenerationManager значение UEditorGeometryGenerationSubsystem::RegisterGeneratedMeshActor(this)
```

<a id="sym-649478"></a>

## AGeneratedDynamicMeshActor::UnregisterWithGenerationManager

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/GeneratedDynamicMeshActor.cpp, строка 161 · function

```
void AGeneratedDynamicMeshActor::UnregisterWithGenerationManager()
```

AST · строки 161–169

```
163 Если (bIsRegisteredWithGenerationManager)
165   Вызывает UEditorGeometryGenerationSubsystem::UnregisterGeneratedMeshActor(this)
166   Записывает в bIsRegisteredWithGenerationManager значение false
167   Записывает в bGeneratedMeshRebuildPending значение false
```

<a id="sym-649479"></a>

## AGeneratedDynamicMeshActor::WantsRebuild

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/GeneratedDynamicMeshActor.cpp, строка 171 · function

```
bool AGeneratedDynamicMeshActor::WantsRebuild()
```

AST · строки 171–183

```
173 Если (bFrozen)
175   Возвращает false
177 Если (bGeneratedMeshRebuildPending == false)
179   Возвращает false
182 Возвращает true
```

<a id="sym-649480"></a>

## AGeneratedDynamicMeshActor::ExecuteRebuildGeneratedMeshIfPending

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/GeneratedDynamicMeshActor.cpp, строка 186 · function

```
void AGeneratedDynamicMeshActor::ExecuteRebuildGeneratedMeshIfPending()
```

AST с фрагментами · строки 186–245

```
188 Если (!WantsRebuild())
190   Завершает вызов без значения
193 Объявляет — UDynamicMeshComponent* Component = GetDynamicMeshComponent();
194 Если (Component == nullptr)
196   Завершает вызов без значения
199 Если (!ensure(!bIsCurrentlyRebuilding))
201   Завершает вызов без значения
203 Записывает в bIsCurrentlyRebuilding значение true
204 Операция — ON_SCOPE_EXIT { bIsCurrentlyRebuilding = false; }
211 Объявляет — bool bEnabledDeferredCollision = false;
212 Если (Component->bDeferCollisionUpdates == false)
214   Вызывает Component->SetDeferredCollisionUpdatesEnabled(true, false)
215   Записывает в bEnabledDeferredCollision значение true
218 Если (bResetOnRebuild && Component->GetDynamicMesh())
220   Вызывает Component->GetDynamicMesh()->Reset()
223 Объявляет — FEditorScriptExecutionGuard Guard;
225 Если (bEnableRebuildProgress)
227   Объявляет — FScopedSlowTask Progress(this->NumProgressSteps, FText::FromString(this->ProgressMessage));
228   Вызывает Progress.MakeDialogDelayed(this->DialogDelay, true)
229   Записывает в ActiveSlowTask значение &Progress
230   Записывает в CurProgressAccumSteps значение 0
231   Вызывает RebuildGeneratedMesh(Component->GetDynamicMesh())
232   Записывает в ActiveSlowTask значение nullptr
234 Иначе
236   Вызывает RebuildGeneratedMesh(Component->GetDynamicMesh())
239 Записывает в bGeneratedMeshRebuildPending значение false
241 Если (bEnabledDeferredCollision)
243   Вызывает Component->SetDeferredCollisionUpdatesEnabled(false, true)
```

<a id="sym-649481"></a>

## AGeneratedDynamicMeshActor::RebuildGeneratedMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/GeneratedDynamicMeshActor.cpp, строка 247 · function

```
void AGeneratedDynamicMeshActor::RebuildGeneratedMesh(UDynamicMesh * TargetMesh)
```

Передаёт управление OnRebuildGeneratedMesh с аргументами TargetMesh. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает OnRebuildGeneratedMesh(TargetMesh)
```

<a id="sym-649482"></a>

## AGeneratedDynamicMeshActor::MarkForMeshRebuild

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/GeneratedDynamicMeshActor.cpp, строка 252 · function

```
void AGeneratedDynamicMeshActor::MarkForMeshRebuild(bool bImmediate,bool bImmediateEvenIfFrozen)
```

AST · строки 252–272

```
255 Если (bImmediate && !bIsCurrentlyRebuilding)
257   Объявляет — bool bRestoreFrozenState = bFrozen;
258   Если (bImmediateEvenIfFrozen && bFrozen)
260     Записывает в bFrozen значение false
263   Записывает в bGeneratedMeshRebuildPending значение true
264   Вызывает ExecuteRebuildGeneratedMeshIfPending()
266   Записывает в bFrozen значение bRestoreFrozenState
268 Иначе
270   Записывает в bGeneratedMeshRebuildPending значение true
```

<a id="sym-649483"></a>

## AGeneratedDynamicMeshActor::IncrementProgress

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/GeneratedDynamicMeshActor.cpp, строка 274 · function

```
void AGeneratedDynamicMeshActor::IncrementProgress(int NumSteps,FString Message)
```

AST · строки 274–282

```
276 Если (ActiveSlowTask)
278   Объявляет — int NextProgressAccumSteps = FMath::Min(CurProgressAccumSteps + NumSteps, NumProgressSteps);
279   Вызывает ActiveSlowTask->EnterProgressFrame((float)(NextProgressAccumSteps - CurProgressAccumSteps), FText::FromString(Message))
280   Записывает в CurProgressAccumSteps значение NextProgressAccumSteps
```

<a id="sym-649484"></a>

## AGeneratedDynamicMeshActor::CopyPropertiesToStaticMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/GeneratedDynamicMeshActor.cpp, строка 285 · function

```
void AGeneratedDynamicMeshActor::CopyPropertiesToStaticMesh(AStaticMeshActor * StaticMeshActor,bool bCopyComponentMaterials)
```

AST · строки 285–307

```
287 Вызывает StaticMeshActor->Modify()
288 Вызывает StaticMeshActor->UnregisterAllComponents()
289 Вызывает UEditorEngine::CopyPropertiesForUnrelatedObjects(this, StaticMeshActor)
291 Если (bCopyComponentMaterials)
293   Если (UStaticMeshComponent* SMComponent = StaticMeshActor->GetStaticMeshComponent())
295     Если (UDynamicMeshComponent* DMComponent = this->GetDynamicMeshComponent())
297       Объявляет — TArray<UMaterialInterface*> Materials = DMComponent->GetMaterials();
298       Цикл — for (int32 k = 0; k < Materials.Num(); ++k)
300         Вызывает SMComponent->SetMaterial(k, Materials[k])
306 Вызывает StaticMeshActor->ReregisterAllComponents()
```

<a id="sym-649485"></a>

## AGeneratedDynamicMeshActor::CopyPropertiesFromStaticMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryActors/GeneratedDynamicMeshActor.cpp, строка 310 · function

```
void AGeneratedDynamicMeshActor::CopyPropertiesFromStaticMesh(AStaticMeshActor * StaticMeshActor,bool bCopyComponentMaterials)
```

AST · строки 310–329

```
312 Вызывает this->Modify()
313 Вызывает this->UnregisterAllComponents()
314 Вызывает UEditorEngine::CopyPropertiesForUnrelatedObjects(StaticMeshActor, this)
316 Если (bCopyComponentMaterials)
318   Если (UStaticMeshComponent* SMComponent = StaticMeshActor->GetStaticMeshComponent())
320     Если (UDynamicMeshComponent* DMComponent = this->GetDynamicMeshComponent())
322       Объявляет — TArray<UMaterialInterface*> Materials = SMComponent->GetMaterials();
323       Вызывает DMComponent->ConfigureMaterialSet(Materials)
328 Вызывает this->ReregisterAllComponents()
```

<a id="sym-649486"></a>

## FGeometryScriptingEditorModule::StartupModule

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryScriptingCoreModule.cpp, строка 7 · function

```
void FGeometryScriptingEditorModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-649487"></a>

## FGeometryScriptingEditorModule::ShutdownModule

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/GeometryScriptingCoreModule.cpp, строка 12 · function

```
void FGeometryScriptingEditorModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-649488"></a>

## UGeometryScriptLibrary_OpenSubdivFunctions::ApplyPolygroupCatmullClarkSubD

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/OpenSubdivUtilityFunctions.cpp, строка 18 · function

```
UDynamicMesh * UGeometryScriptLibrary_OpenSubdivFunctions::ApplyPolygroupCatmullClarkSubD(UDynamicMesh * TargetMesh,int32 Subdivisions,FGeometryScriptGroupLayer GroupLayer,UGeometryScriptDebug * Debug)
```

AST · строки 18–89

```
24 Если (TargetMesh == nullptr)
26   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyPolygroupCatmullClarkSubD_InvalidInput", "ApplyPolygroupCatmullClarkSubD: TargetMesh is Null"))
27   Возвращает TargetMesh
29 Если (Subdivisions <= 0)
31   Возвращает TargetMesh
33 Если (Subdivisions > 6)
35   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyPolygroupCatmullClarkSubD_MaxSubdivisions", "ApplyPolygroupCatmullClarkSubD: Clamping Subdivision to 6 levels to avoid catastrophic memory usage. Use repeated Subdivisions if higher levels are necessary."))
36   Записывает в Subdivisions значение 6
39 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { FPolygroupLayer InputGroupLayer{ GroupLayer.bDefaultLayer, GroupLayer.ExtendedLayerIndex }; if (InputGroupLayer.CheckExists(&EditMesh) == false) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyPolygroupCatmullClarkSubD_MissingGroups", "ApplyPolygroupCatmullClarkSubD: Target Polygroup Layer does not exist")); return; } constexpr bool bAutoBuild = false; TUniquePtr<FGroupTopology> Topo = GroupLayer.bDefaultLayer ? MakeUnique<FGroupTopology>(&EditMesh, bAutoBuild) : MakeUnique<FGroupTopology>(&EditMesh, EditMesh.Attributes()->GetPolygroupLayer(GroupLayer.ExtendedLayerIndex), bAutoBuild); Topo->ShouldAddExtraCornerAtVert = [&EditMesh](const FGroupTopology& GroupTopology, int32 Vid, const FIndex2i& AttachedGroupEdgeEids) { // Help avoid creating group boundary with only 2 group edges return EditMesh.IsBoundaryVertex(Vid); }; Topo->RebuildTopology(); FSubdividePoly SubD(*Topo, EditMesh, Subdivisions); FSubdividePoly::ETopologyCheckResult CheckResult = SubD.ValidateTopology(); if (CheckResult != FSubdividePoly::ETopologyCheckResult::Ok) { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyPolygroupCatmullClarkSubD_NoPolygons", "ApplyPolygroupCatmullClarkSubD: Target Polygroup Layer does not define valid Polygons for Subdivision")); return; } SubD.SubdivisionScheme = ESubdivisionScheme::CatmullClark; SubD.NormalComputationMethod = ESubdivisionOutputNormals::Interpolated; SubD.UVComputationMethod = ESubdivisionOutputUVs::Interpolated; FDynamicMesh3 SubDMesh; bool bOK = SubD.ComputeTopologySubdivision(); bOK = bOK && SubD.ComputeSubdividedMesh(SubDMesh); if (bOK) { EditMesh = MoveTemp(SubDMesh); } else { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("ApplyPolygroupCatmullClarkSubD_Failed", "ApplyPolygroupCatmullClarkSubD: Subdivision Failed")); } })
88 Возвращает TargetMesh
```

<a id="sym-649489"></a>

## UGeometryScriptLibrary_OpenSubdivFunctions::ApplyPolygroupCatmullClarkSubD::__anon44dcb0f30102

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/OpenSubdivUtilityFunctions.cpp, строка 40 · function

```
UGeometryScriptLibrary_OpenSubdivFunctions::ApplyPolygroupCatmullClarkSubD::__anon44dcb0f30102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 40–86

```
39 Захват лямбды — [&]
41 Объявляет — FPolygroupLayer InputGroupLayer{ GroupLayer.bDefaultLayer, GroupLayer.ExtendedLayerIndex };
42 Если (InputGroupLayer.CheckExists(&EditMesh) == false)
44   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyPolygroupCatmullClarkSubD_MissingGroups", "ApplyPolygroupCatmullClarkSubD: Target Polygroup Layer does not exist"))
45   Завершает вызов без значения
48 Объявляет — constexpr bool bAutoBuild = false;
49 Объявляет — TUniquePtr<FGroupTopology> Topo = GroupLayer.bDefaultLayer ? MakeUnique<FGroupTopology>(&EditMesh, bAutoBuild) : MakeUnique<FGroupTopology>(&EditMesh, EditMesh.Attributes()->GetPolygroupLayer(GroupLayer.ExtendedLayerIndex), bAutoBuild);
53 Записывает в Topo->ShouldAddExtraCornerAtVert значение [&EditMesh](const FGroupTopology& GroupTopology, int32 Vid, const FIndex2i& AttachedGroupEdgeEids) { // Help avoid creating group boundary with only 2 group edges return EditMesh.IsBoundaryVertex(Vid); }
60 Вызывает Topo->RebuildTopology()
62 Объявляет — FSubdividePoly SubD(*Topo, EditMesh, Subdivisions);
64 Объявляет — FSubdividePoly::ETopologyCheckResult CheckResult = SubD.ValidateTopology();
65 Если (CheckResult != FSubdividePoly::ETopologyCheckResult::Ok)
67   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyPolygroupCatmullClarkSubD_NoPolygons", "ApplyPolygroupCatmullClarkSubD: Target Polygroup Layer does not define valid Polygons for Subdivision"))
68   Завершает вызов без значения
71 Записывает в SubD.SubdivisionScheme значение ESubdivisionScheme::CatmullClark
72 Записывает в SubD.NormalComputationMethod значение ESubdivisionOutputNormals::Interpolated
73 Записывает в SubD.UVComputationMethod значение ESubdivisionOutputUVs::Interpolated
75 Объявляет — FDynamicMesh3 SubDMesh;
76 Объявляет — bool bOK = SubD.ComputeTopologySubdivision();
77 Записывает в bOK значение bOK && SubD.ComputeSubdividedMesh(SubDMesh)
78 Если (bOK)
80   Записывает в EditMesh значение MoveTemp(SubDMesh)
82 Иначе
84   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("ApplyPolygroupCatmullClarkSubD_Failed", "ApplyPolygroupCatmullClarkSubD: Subdivision Failed"))
```

<a id="sym-649490"></a>

## UGeometryScriptLibrary_OpenSubdivFunctions::ApplyPolygroupCatmullClarkSubD::__anon44dcb0f30102::__anon44dcb0f30202

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/OpenSubdivUtilityFunctions.cpp, строка 55 · function

```
UGeometryScriptLibrary_OpenSubdivFunctions::ApplyPolygroupCatmullClarkSubD::__anon44dcb0f30102::__anon44dcb0f30202(const FGroupTopology& GroupTopology, int32 Vid, const FIndex2i& AttachedGroupEdgeEids)
```

Лямбда AST · строки 55–58

```
54 Захват лямбды — [&EditMesh]
57 Возвращает EditMesh.IsBoundaryVertex(Vid)
```

<a id="sym-649491"></a>

## UGeometryScriptLibrary_OpenSubdivFunctions::ApplyTriangleLoopSubD

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/OpenSubdivUtilityFunctions.cpp, строка 94 · function

```
UDynamicMesh * UGeometryScriptLibrary_OpenSubdivFunctions::ApplyTriangleLoopSubD(UDynamicMesh * TargetMesh,int32 Subdivisions,UGeometryScriptDebug * Debug)
```

AST · строки 94–136

```
99 Если (TargetMesh == nullptr)
101   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyTriangleLoopSubD_InvalidInput", "ApplyTriangleLoopSubD: TargetMesh is Null"))
102   Возвращает TargetMesh
104 Если (Subdivisions <= 0)
106   Возвращает TargetMesh
108 Если (Subdivisions > 6)
110   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::InvalidInputs, LOCTEXT("ApplyTriangleLoopSubD_MaxSubdivisions", "ApplyTriangleLoopSubD: Clamping Subdivision to 6 levels to avoid catastrophic memory usage. Use repeated Subdivisions if higher levels are necessary."))
111   Записывает в Subdivisions значение 6
114 Вызывает TargetMesh->EditMesh([&](FDynamicMesh3& EditMesh) { FGroupTopology Topo; FSubdividePoly SubD(Topo, EditMesh, Subdivisions); SubD.SubdivisionScheme = ESubdivisionScheme::Loop; SubD.NormalComputationMethod = ESubdivisionOutputNormals::Interpolated; SubD.UVComputationMethod = ESubdivisionOutputUVs::Interpolated; FDynamicMesh3 SubDMesh; bool bOK = SubD.ComputeTopologySubdivision(); bOK = bOK && SubD.ComputeSubdividedMesh(SubDMesh); if (bOK) { EditMesh = MoveTemp(SubDMesh); } else { UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("ApplyTriangleLoopSubD_Failed", "ApplyTriangleLoopSubD: Subdivision Failed")); } })
135 Возвращает TargetMesh
```

<a id="sym-649492"></a>

## UGeometryScriptLibrary_OpenSubdivFunctions::ApplyTriangleLoopSubD::__anon44dcb0f30302

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Private/OpenSubdivUtilityFunctions.cpp, строка 115 · function

```
UGeometryScriptLibrary_OpenSubdivFunctions::ApplyTriangleLoopSubD::__anon44dcb0f30302(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 115–133

```
114 Захват лямбды — [&]
116 Объявляет — FGroupTopology Topo;
117 Объявляет — FSubdividePoly SubD(Topo, EditMesh, Subdivisions);
118 Записывает в SubD.SubdivisionScheme значение ESubdivisionScheme::Loop
119 Записывает в SubD.NormalComputationMethod значение ESubdivisionOutputNormals::Interpolated
120 Записывает в SubD.UVComputationMethod значение ESubdivisionOutputUVs::Interpolated
122 Объявляет — FDynamicMesh3 SubDMesh;
123 Объявляет — bool bOK = SubD.ComputeTopologySubdivision();
124 Записывает в bOK значение bOK && SubD.ComputeSubdividedMesh(SubDMesh)
125 Если (bOK)
127   Записывает в EditMesh значение MoveTemp(SubDMesh)
129 Иначе
131   Вызывает UE::Geometry::AppendError(Debug, EGeometryScriptErrorType::OperationFailed, LOCTEXT("ApplyTriangleLoopSubD_Failed", "ApplyTriangleLoopSubD: Subdivision Failed"))
```

<a id="sym-649493"></a>

## UEditorGeometryGenerationSubsystem::Initialize

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/EditorGeometryGenerationSubsystem.h, строка 33 · prototype

```
UE_API void UEditorGeometryGenerationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0650.md#sym-649462)

<a id="sym-649494"></a>

## UEditorGeometryGenerationSubsystem::Deinitialize

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/EditorGeometryGenerationSubsystem.h, строка 34 · prototype

```
UE_API void UEditorGeometryGenerationSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0650.md#sym-649463)

<a id="sym-649495"></a>

## UEditorGeometryGenerationSubsystem::RegisterGeneratedMeshActor

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/EditorGeometryGenerationSubsystem.h, строка 45 · prototype

```
UE_API bool UEditorGeometryGenerationSubsystem::RegisterGeneratedMeshActor(AGeneratedDynamicMeshActor * Actor)
```

[Разбор связанной реализации](symbols-0650.md#sym-649465)

<a id="sym-649496"></a>

## UEditorGeometryGenerationSubsystem::UnregisterGeneratedMeshActor

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/EditorGeometryGenerationSubsystem.h, строка 46 · prototype

```
UE_API void UEditorGeometryGenerationSubsystem::UnregisterGeneratedMeshActor(AGeneratedDynamicMeshActor * Actor)
```

[Разбор связанной реализации](symbols-0650.md#sym-649466)

<a id="sym-649497"></a>

## UEditorGeometryGenerationSubsystem::OnShutdown

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/EditorGeometryGenerationSubsystem.h, строка 51 · prototype

```
UE_API void UEditorGeometryGenerationSubsystem::OnShutdown()
```

[Разбор связанной реализации](symbols-0650.md#sym-649464)

Комментарий исходника

```
callback connected to engine/editor shutdown events to set bIsShuttingDown, which disables the subsystem static functions above
```

<a id="sym-649498"></a>

## UEditorGeometryGenerationManager::Shutdown

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/EditorGeometryGenerationSubsystem.h, строка 70 · prototype

```
UE_API void UEditorGeometryGenerationManager::Shutdown()
```

[Разбор связанной реализации](symbols-0650.md#sym-649459)

<a id="sym-649499"></a>

## UEditorGeometryGenerationManager::RegisterGeneratedMeshActor

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/EditorGeometryGenerationSubsystem.h, строка 72 · prototype

```
UE_API void UEditorGeometryGenerationManager::RegisterGeneratedMeshActor(AGeneratedDynamicMeshActor * Actor)
```

[Разбор связанной реализации](symbols-0650.md#sym-649460)

<a id="sym-649500"></a>

## UEditorGeometryGenerationManager::UnregisterGeneratedMeshActor

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/EditorGeometryGenerationSubsystem.h, строка 73 · prototype

```
UE_API void UEditorGeometryGenerationManager::UnregisterGeneratedMeshActor(AGeneratedDynamicMeshActor * Actor)
```

[Разбор связанной реализации](symbols-0650.md#sym-649461)

<a id="sym-649501"></a>

## UEditorGeometryGenerationManager::Tick

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/EditorGeometryGenerationSubsystem.h, строка 78 · prototype

```
UE_API void UEditorGeometryGenerationManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0650.md#sym-649456)

Комментарий исходника

```
~ Begin FTickableEditorObject interface
```

<a id="sym-649502"></a>

## UEditorGeometryGenerationManager::GetTickableTickType

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/EditorGeometryGenerationSubsystem.h, строка 79 · function

```
ETickableTickType UEditorGeometryGenerationManager::GetTickableTickType() const
```

AST · строки 79–79

```
79 Возвращает ETickableTickType::Conditional
```

<a id="sym-649503"></a>

## UEditorGeometryGenerationManager::IsTickable

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/EditorGeometryGenerationSubsystem.h, строка 80 · prototype

```
UE_API bool UEditorGeometryGenerationManager::IsTickable() const
```

[Разбор связанной реализации](symbols-0650.md#sym-649457)

<a id="sym-649504"></a>

## UEditorGeometryGenerationManager::GetStatId

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/EditorGeometryGenerationSubsystem.h, строка 81 · prototype

```
UE_API TStatId UEditorGeometryGenerationManager::GetStatId() const
```

[Разбор связанной реализации](symbols-0650.md#sym-649458)

<a id="sym-649505"></a>

## AGeneratedDynamicMeshActor::~AGeneratedDynamicMeshActor

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/GeneratedDynamicMeshActor.h, строка 32 · prototype

```
UE_API AGeneratedDynamicMeshActor::~AGeneratedDynamicMeshActor()
```

[Разбор связанной реализации](symbols-0650.md#sym-649468)

<a id="sym-649506"></a>

## AGeneratedDynamicMeshActor::OnRebuildGeneratedMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/GeneratedDynamicMeshActor.h, строка 50 · prototype

```
UE_API void AGeneratedDynamicMeshActor::OnRebuildGeneratedMesh(UDynamicMesh * TargetMesh)
```

Явное объявление · строки 50–50

```
50 Объявляет событие AGeneratedDynamicMeshActor::OnRebuildGeneratedMesh для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-649507"></a>

## AGeneratedDynamicMeshActor::MarkForMeshRebuild

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/GeneratedDynamicMeshActor.h, строка 56 · prototype

```
UE_API void AGeneratedDynamicMeshActor::MarkForMeshRebuild(bool bImmediate=false,bool bImmediateEvenIfFrozen=false)
```

[Разбор связанной реализации](symbols-0650.md#sym-649482)

Комментарий исходника

```
Mark this Actor as modified so that OnRebuildGeneratedMesh runs
```

<a id="sym-649508"></a>

## AGeneratedDynamicMeshActor::ExecuteRebuildGeneratedMeshIfPending

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/GeneratedDynamicMeshActor.h, строка 63 · prototype

```
UE_API void AGeneratedDynamicMeshActor::ExecuteRebuildGeneratedMeshIfPending()
```

[Разбор связанной реализации](symbols-0650.md#sym-649480)

Комментарий исходника

```
This function will fire the RebuildGeneratedMesh function if the actor has been
marked for a pending rebuild (eg via OnConstruction)
```

<a id="sym-649509"></a>

## AGeneratedDynamicMeshActor::WantsRebuild

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/GeneratedDynamicMeshActor.h, строка 65 · prototype

```
UE_API bool AGeneratedDynamicMeshActor::WantsRebuild()
```

[Разбор связанной реализации](symbols-0650.md#sym-649479)

<a id="sym-649510"></a>

## AGeneratedDynamicMeshActor::RebuildGeneratedMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/GeneratedDynamicMeshActor.h, строка 73 · prototype

```
UE_API void AGeneratedDynamicMeshActor::RebuildGeneratedMesh(UDynamicMesh * TargetMesh)
```

[Разбор связанной реализации](symbols-0650.md#sym-649481)

Комментарий исходника

```
Overridable native event for when the generated Mesh should be rebuilt.
This function will fire the OnRebuildGeneratedMesh event to the BP.
```

<a id="sym-649511"></a>

## AGeneratedDynamicMeshActor::CopyPropertiesToStaticMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/GeneratedDynamicMeshActor.h, строка 84 · prototype

```
UE_API void AGeneratedDynamicMeshActor::CopyPropertiesToStaticMesh(AStaticMeshActor * StaticMeshActor,bool bCopyComponentMaterials=false)
```

[Разбор связанной реализации](symbols-0650.md#sym-649484)

Комментарий исходника

```
Attempt to copy Actor Properties to a StaticMeshActor. Optionally copy DynamicMeshComponent material list to the StaticMeshComponent.
This function is useful when (eg) swapping from a DynamicMeshActor to a StaticMeshActor as it will allow
many configured Actor settings to be preserved (like assigned DataLayers, etc)
```

<a id="sym-649512"></a>

## AGeneratedDynamicMeshActor::CopyPropertiesFromStaticMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/GeneratedDynamicMeshActor.h, строка 92 · prototype

```
UE_API void AGeneratedDynamicMeshActor::CopyPropertiesFromStaticMesh(AStaticMeshActor * StaticMeshActor,bool bCopyComponentMaterials=false)
```

[Разбор связанной реализации](symbols-0650.md#sym-649485)

Комментарий исходника

```
Attempt to copy Actor Properties from a StaticMeshActor. Optionally copy DynamicMeshComponent material list to the StaticMeshComponent.
This function is useful when (eg) swapping from a StaticMeshActor to a DynamicMeshActor as it will allow
many configured Actor settings to be preserved (like assigned DataLayers, etc)
```

<a id="sym-649513"></a>

## AGeneratedDynamicMeshActor::PostLoad

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/GeneratedDynamicMeshActor.h, строка 99 · prototype

```
UE_API void AGeneratedDynamicMeshActor::PostLoad()
```

[Разбор связанной реализации](symbols-0650.md#sym-649470)

Комментарий исходника

```
~ Begin UObject/AActor Interface
```

<a id="sym-649514"></a>

## AGeneratedDynamicMeshActor::PostActorCreated

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/GeneratedDynamicMeshActor.h, строка 100 · prototype

```
UE_API void AGeneratedDynamicMeshActor::PostActorCreated()
```

[Разбор связанной реализации](symbols-0650.md#sym-649471)

<a id="sym-649515"></a>

## AGeneratedDynamicMeshActor::OnConstruction

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/GeneratedDynamicMeshActor.h, строка 101 · prototype

```
UE_API void AGeneratedDynamicMeshActor::OnConstruction(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0650.md#sym-649469)

<a id="sym-649516"></a>

## AGeneratedDynamicMeshActor::Destroyed

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/GeneratedDynamicMeshActor.h, строка 102 · prototype

```
UE_API void AGeneratedDynamicMeshActor::Destroyed()
```

[Разбор связанной реализации](symbols-0650.md#sym-649472)

<a id="sym-649517"></a>

## AGeneratedDynamicMeshActor::PreRegisterAllComponents

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/GeneratedDynamicMeshActor.h, строка 105 · prototype

```
UE_API void AGeneratedDynamicMeshActor::PreRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0650.md#sym-649473)

Комментарий исходника

```
these are called when Actor exists in a sublevel that is hidden/shown
```

<a id="sym-649518"></a>

## AGeneratedDynamicMeshActor::PostUnregisterAllComponents

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/GeneratedDynamicMeshActor.h, строка 106 · prototype

```
UE_API void AGeneratedDynamicMeshActor::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-0650.md#sym-649474)

<a id="sym-649519"></a>

## AGeneratedDynamicMeshActor::PostEditUndo

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/GeneratedDynamicMeshActor.h, строка 109 · prototype

```
UE_API void AGeneratedDynamicMeshActor::PostEditUndo()
```

[Разбор связанной реализации](symbols-0650.md#sym-649475)

<a id="sym-649520"></a>

## AGeneratedDynamicMeshActor::PostEditUndo

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/GeneratedDynamicMeshActor.h, строка 110 · prototype

```
UE_API void AGeneratedDynamicMeshActor::PostEditUndo(TSharedPtr<ITransactionObjectAnnotation> TransactionAnnotation)
```

[Разбор связанной реализации](symbols-0650.md#sym-649476)

<a id="sym-649521"></a>

## AGeneratedDynamicMeshActor::RegisterWithGenerationManager

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/GeneratedDynamicMeshActor.h, строка 128 · prototype

```
UE_API void AGeneratedDynamicMeshActor::RegisterWithGenerationManager()
```

[Разбор связанной реализации](symbols-0650.md#sym-649477)

<a id="sym-649522"></a>

## AGeneratedDynamicMeshActor::UnregisterWithGenerationManager

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/GeneratedDynamicMeshActor.h, строка 129 · prototype

```
UE_API void AGeneratedDynamicMeshActor::UnregisterWithGenerationManager()
```

[Разбор связанной реализации](symbols-0650.md#sym-649478)

<a id="sym-649523"></a>

## AGeneratedDynamicMeshActor::IncrementProgress

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryActors/GeneratedDynamicMeshActor.h, строка 159 · prototype

```
UE_API void AGeneratedDynamicMeshActor::IncrementProgress(int NumSteps,FString Message)
```

[Разбор связанной реализации](symbols-0650.md#sym-649483)

Комментарий исходника

```
Call this function from within OnRebuildGeneratedMesh to update progress tracking.
```

<a id="sym-649524"></a>

## UGeometryScriptLibrary_CreateNewAssetFunctions::CreateUniqueNewAssetPathName

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryScript/CreateNewAssetUtilityFunctions.h, строка 134 · prototype

```
UE_API void UGeometryScriptLibrary_CreateNewAssetFunctions::CreateUniqueNewAssetPathName(FString AssetFolderPath,FString BaseAssetName,FString & UniqueAssetPathAndName,FString & UniqueAssetName,FGeometryScriptUniqueAssetNameOptions Options,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0650.md#sym-649431)

<a id="sym-649525"></a>

## UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewVolumeFromMesh_WorldContext

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryScript/CreateNewAssetUtilityFunctions.h, строка 149 · prototype

```
UE_API AVolume * UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewVolumeFromMesh_WorldContext(UObject * WorldContextObject,UDynamicMesh * FromDynamicMesh,FTransform ActorTransform,FString BaseActorName,FGeometryScriptCreateNewVolumeFromMeshOptions Options,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0650.md#sym-649435)

<a id="sym-649526"></a>

## UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewVolumeFromMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryScript/CreateNewAssetUtilityFunctions.h, строка 163 · prototype

```
UE_API AVolume * UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewVolumeFromMesh(UDynamicMesh * FromDynamicMesh,UWorld * CreateInWorld,FTransform ActorTransform,FString BaseActorName,FGeometryScriptCreateNewVolumeFromMeshOptions Options,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0650.md#sym-649432)

<a id="sym-649527"></a>

## UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewStaticMeshAssetFromMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryScript/CreateNewAssetUtilityFunctions.h, строка 177 · prototype

```
UE_API UStaticMesh * UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewStaticMeshAssetFromMesh(UDynamicMesh * FromDynamicMesh,FString AssetPathAndName,FGeometryScriptCreateNewStaticMeshAssetOptions Options,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0650.md#sym-649438)

<a id="sym-649528"></a>

## UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewStaticMeshAssetFromMeshLODs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryScript/CreateNewAssetUtilityFunctions.h, строка 190 · prototype

```
UE_API UStaticMesh * UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewStaticMeshAssetFromMeshLODs(TArray<UDynamicMesh * > FromDynamicMesh,FString AssetPathAndName,FGeometryScriptCreateNewStaticMeshAssetOptions Options,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0650.md#sym-649436)

<a id="sym-649529"></a>

## UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewSkeletalMeshAssetFromMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryScript/CreateNewAssetUtilityFunctions.h, строка 203 · prototype

```
UE_API USkeletalMesh * UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewSkeletalMeshAssetFromMesh(UDynamicMesh * FromDynamicMesh,USkeleton * InSkeleton,FString AssetPathAndName,FGeometryScriptCreateNewSkeletalMeshAssetOptions Options,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0650.md#sym-649441)

<a id="sym-649530"></a>

## UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewSkeletalMeshAssetFromMeshLODs

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryScript/CreateNewAssetUtilityFunctions.h, строка 217 · prototype

```
UE_API USkeletalMesh * UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewSkeletalMeshAssetFromMeshLODs(TArray<UDynamicMesh * > FromDynamicMeshLODs,USkeleton * InSkeleton,FString AssetPathAndName,FGeometryScriptCreateNewSkeletalMeshAssetOptions Options,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0650.md#sym-649439)

<a id="sym-649531"></a>

## UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewTexture2DAsset

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryScript/CreateNewAssetUtilityFunctions.h, строка 227 · prototype

```
UE_API UTexture2D * UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewTexture2DAsset(UTexture2D * FromTexture,FString AssetPathAndName,FGeometryScriptCreateNewTexture2DAssetOptions Options,EGeometryScriptOutcomePins & Outcome,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0650.md#sym-649442)

<a id="sym-649532"></a>

## UGeometryScriptLibrary_EditorDynamicMeshFunctions::BeginTrackedMeshChange

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryScript/EditorDynamicMeshUtilityFunctions.h, строка 56 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_EditorDynamicMeshFunctions::BeginTrackedMeshChange(UDynamicMesh * TargetMesh,FDynamicMeshChangeContainer & ChangeTracker)
```

[Разбор связанной реализации](symbols-0650.md#sym-649443)

<a id="sym-649533"></a>

## UGeometryScriptLibrary_EditorDynamicMeshFunctions::EmitTrackedMeshChange

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryScript/EditorDynamicMeshUtilityFunctions.h, строка 65 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_EditorDynamicMeshFunctions::EmitTrackedMeshChange(UDynamicMesh * TargetMesh,FDynamicMeshChangeContainer & ChangeTracker)
```

[Разбор связанной реализации](symbols-0650.md#sym-649444)

<a id="sym-649534"></a>

## UGeometryScriptLibrary_EditorDynamicMeshFunctions::StashDebugMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryScript/EditorDynamicMeshUtilityFunctions.h, строка 75 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_EditorDynamicMeshFunctions::StashDebugMesh(UDynamicMesh * TargetMesh,FString DebugMeshName)
```

[Разбор связанной реализации](symbols-0650.md#sym-649445)

<a id="sym-649535"></a>

## UGeometryScriptLibrary_EditorDynamicMeshFunctions::FetchDebugMesh

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryScript/EditorDynamicMeshUtilityFunctions.h, строка 86 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_EditorDynamicMeshFunctions::FetchDebugMesh(FString DebugMeshName,UDynamicMesh * ToTargetMesh,bool bClearDebugMesh,bool & bDebugMeshExists)
```

[Разбор связанной реализации](symbols-0650.md#sym-649447)

<a id="sym-649536"></a>

## UGeometryScriptLibrary_EditorTextureMapFunctions::ChannelPack

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryScript/EditorTextureMapFunctions.h, строка 76 · prototype

```
UE_API FGeometryScriptChannelPackResult UGeometryScriptLibrary_EditorTextureMapFunctions::ChannelPack(FGeometryScriptChannelPackSource RChannelSource,FGeometryScriptChannelPackSource GChannelSource,FGeometryScriptChannelPackSource BChannelSource,FGeometryScriptChannelPackSource AChannelSource,bool OutputSRGB,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0650.md#sym-649449)

<a id="sym-649537"></a>

## UGeometryScriptLibrary_OpenSubdivFunctions::ApplyPolygroupCatmullClarkSubD

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryScript/OpenSubdivUtilityFunctions.h, строка 21 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_OpenSubdivFunctions::ApplyPolygroupCatmullClarkSubD(UDynamicMesh * FromDynamicMesh,int32 Subdivisions,FGeometryScriptGroupLayer GroupLayer,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0650.md#sym-649488)

<a id="sym-649538"></a>

## UGeometryScriptLibrary_OpenSubdivFunctions::ApplyTriangleLoopSubD

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryScript/OpenSubdivUtilityFunctions.h, строка 30 · prototype

```
UE_API UDynamicMesh * UGeometryScriptLibrary_OpenSubdivFunctions::ApplyTriangleLoopSubD(UDynamicMesh * FromDynamicMesh,int32 Subdivisions,UGeometryScriptDebug * Debug=nullptr)
```

[Разбор связанной реализации](symbols-0650.md#sym-649491)

<a id="sym-649539"></a>

## FGeometryScriptingEditorModule::StartupModule

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryScriptingEditorModule.h, строка 13 · prototype

```
void FGeometryScriptingEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0650.md#sym-649486)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-649540"></a>

## FGeometryScriptingEditorModule::ShutdownModule

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/Public/GeometryScriptingEditorModule.h, строка 14 · prototype

```
void FGeometryScriptingEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0650.md#sym-649487)

<a id="sym-649541"></a>

## IGoogleCloudMessagingModuleInterface::StartupModule

Plugins/Runtime/GoogleCloudMessaging/Source/GoogleCloudMessaging/Private/GoogleCloudMessaging.cpp, строка 5 · function

```
void IGoogleCloudMessagingModuleInterface::StartupModule()
```

AST · строки 5–8

```
6 Пустое тело функции.
```

<a id="sym-649542"></a>

## IGoogleCloudMessagingModuleInterface::ShutdownModule

Plugins/Runtime/GoogleCloudMessaging/Source/GoogleCloudMessaging/Private/GoogleCloudMessaging.cpp, строка 11 · function

```
void IGoogleCloudMessagingModuleInterface::ShutdownModule()
```

AST · строки 11–15

```
12 Пустое тело функции.
```

<a id="sym-649543"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/GoogleCloudMessaging/Source/GoogleCloudMessaging/Private/GoogleCloudMessaging.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogGoogleCloudMessaging)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-649544"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/GoogleCloudMessaging/Source/GoogleCloudMessaging/Private/GoogleCloudMessagingAndroid.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogGoogleCloudMessaging)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-649545"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/GoogleCloudMessaging/Source/GoogleCloudMessaging/Private/GoogleCloudMessagingAndroid.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE(FAndroidGoogleCloudMessaging,GoogleCloudMessaging)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-649546"></a>

## Java_com_epicgames_unreal_GameActivity_nativeGCMRegisteredForRemoteNotifications

Plugins/Runtime/GoogleCloudMessaging/Source/GoogleCloudMessaging/Private/GoogleCloudMessagingAndroid.cpp, строка 27 · function

```
JNI_METHOD void Java_com_epicgames_unreal_GameActivity_nativeGCMRegisteredForRemoteNotifications(JNIEnv * jenv,jobject thiz,jstring jGCMToken)
```

AST · строки 27–47

```
29 Объявляет — auto GCMTokenLength = jenv->GetStringUTFLength( jGCMToken );
30 Объявляет — const char* GCMTokenChars = jenv->GetStringUTFChars( jGCMToken, 0 );
32 Объявляет — TArray<uint8> TokenBytes;
33 Вызывает TokenBytes.AddUninitialized( GCMTokenLength )
34 Вызывает FMemory::Memcpy( TokenBytes.GetData(), GCMTokenChars, GCMTokenLength * sizeof( uint8 ) )
36 Объявляет — FString GCMToken;
37 Записывает в GCMToken значение FString( UTF8_TO_TCHAR( GCMTokenChars ) )
39 Вызывает jenv->ReleaseStringUTFChars( jGCMToken, GCMTokenChars )
41 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateLambda( [=]() { UE_LOGF(LogGoogleCloudMessaging, Display, "GCM Registration Token: %ls", *GCMToken); GCMTokenBytes = TokenBytes; FCoreDelegates::ApplicationRegisteredForRemoteNotificationsDelegate.Broadcast( GCMTokenBytes ); }), TStatId(), nullptr, ENamedThreads::GameThread )
```

<a id="sym-649547"></a>

## Java_com_epicgames_unreal_GameActivity_nativeGCMRegisteredForRemoteNotifications::__anon2dede3f90102

Plugins/Runtime/GoogleCloudMessaging/Source/GoogleCloudMessaging/Private/GoogleCloudMessagingAndroid.cpp, строка 41 · function

```
Java_com_epicgames_unreal_GameActivity_nativeGCMRegisteredForRemoteNotifications::__anon2dede3f90102()
```

Лямбда AST · строки 41–46

```
41 Захват лямбды — [=]
42 Вызывает UE_LOGF(LogGoogleCloudMessaging, Display, "GCM Registration Token: %ls", *GCMToken)
44 Записывает в GCMTokenBytes значение TokenBytes
45 Вызывает FCoreDelegates::ApplicationRegisteredForRemoteNotificationsDelegate.Broadcast( GCMTokenBytes )
```

<a id="sym-649548"></a>

## Java_com_epicgames_unreal_GameActivity_nativeGCMFailedToRegisterForRemoteNotifications

Plugins/Runtime/GoogleCloudMessaging/Source/GoogleCloudMessaging/Private/GoogleCloudMessagingAndroid.cpp, строка 50 · function

```
JNI_METHOD void Java_com_epicgames_unreal_GameActivity_nativeGCMFailedToRegisterForRemoteNotifications(JNIEnv * jenv,jobject thiz,jstring jErrorMessage)
```

AST · строки 50–63

```
52 Объявляет — FString ErrorMessage;
53 Объявляет — const char* GCMErrorMessageChars = jenv->GetStringUTFChars( jErrorMessage, 0 );
54 Записывает в GCMErrorMessage значение FString( UTF8_TO_TCHAR( GCMErrorMessageChars ) )
55 Вызывает jenv->ReleaseStringUTFChars( jErrorMessage, GCMErrorMessageChars )
57 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateLambda( [=]() { UE_LOGF(LogGoogleCloudMessaging, Display, "GCM Registration Error: %ls", *ErrorMessage); GCMErrorMessage = ErrorMessage; FCoreDelegates::ApplicationFailedToRegisterForRemoteNotificationsDelegate.Broadcast( GCMErrorMessage ); }), TStatId(), nullptr, ENamedThreads::GameThread )
```

<a id="sym-649549"></a>

## Java_com_epicgames_unreal_GameActivity_nativeGCMFailedToRegisterForRemoteNotifications::__anon2dede3f90202

Plugins/Runtime/GoogleCloudMessaging/Source/GoogleCloudMessaging/Private/GoogleCloudMessagingAndroid.cpp, строка 57 · function

```
Java_com_epicgames_unreal_GameActivity_nativeGCMFailedToRegisterForRemoteNotifications::__anon2dede3f90202()
```

Лямбда AST · строки 57–62

```
57 Захват лямбды — [=]
58 Вызывает UE_LOGF(LogGoogleCloudMessaging, Display, "GCM Registration Error: %ls", *ErrorMessage)
60 Записывает в GCMErrorMessage значение ErrorMessage
61 Вызывает FCoreDelegates::ApplicationFailedToRegisterForRemoteNotificationsDelegate.Broadcast( GCMErrorMessage )
```

<a id="sym-649550"></a>

## Java_com_epicgames_unreal_GameActivity_nativeGCMReceivedRemoteNotification

Plugins/Runtime/GoogleCloudMessaging/Source/GoogleCloudMessaging/Private/GoogleCloudMessagingAndroid.cpp, строка 66 · function

```
JNI_METHOD void Java_com_epicgames_unreal_GameActivity_nativeGCMReceivedRemoteNotification(JNIEnv * jenv,jobject thiz,jstring jMessage)
```

AST · строки 66–88

```
68 Объявляет — auto Message = FJavaHelper::FStringFromParam(jenv, jMessage);
70 Объявляет — int AppState = 3;
71 Если (FAppEventManager::GetInstance()->IsGamePaused())
73   Если (FAppEventManager::GetInstance()->IsGameInFocus())
75     Записывает в AppState значение 1
77   Иначе
79     Записывает в AppState значение 2
83 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateLambda( [=]() { UE_LOGF(LogGoogleCloudMessaging, Display, "GCM AppState = %d, Message : %ls", AppState, *Message); FCoreDelegates::ApplicationReceivedRemoteNotificationDelegate.Broadcast( Message, AppState ); }), TStatId(), nullptr, ENamedThreads::GameThread )
```

<a id="sym-649551"></a>

## Java_com_epicgames_unreal_GameActivity_nativeGCMReceivedRemoteNotification::__anon2dede3f90302

Plugins/Runtime/GoogleCloudMessaging/Source/GoogleCloudMessaging/Private/GoogleCloudMessagingAndroid.cpp, строка 83 · function

```
Java_com_epicgames_unreal_GameActivity_nativeGCMReceivedRemoteNotification::__anon2dede3f90302()
```

Лямбда AST · строки 83–87

```
83 Захват лямбды — [=]
84 Вызывает UE_LOGF(LogGoogleCloudMessaging, Display, "GCM AppState = %d, Message : %ls", AppState, *Message)
86 Вызывает FCoreDelegates::ApplicationReceivedRemoteNotificationDelegate.Broadcast( Message, AppState )
```

<a id="sym-649552"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/GoogleCloudMessaging/Source/GoogleCloudMessaging/Public/GoogleCloudMessaging.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGoogleCloudMessaging,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-649553"></a>

## IGoogleCloudMessagingModuleInterface::Get

Plugins/Runtime/GoogleCloudMessaging/Source/GoogleCloudMessaging/Public/GoogleCloudMessaging.h, строка 25 · function

```
IGoogleCloudMessagingModuleInterface & IGoogleCloudMessagingModuleInterface::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked< IGoogleCloudMessagingModuleInterface >( "GoogleCloudMessaging" )
```

<a id="sym-649554"></a>

## IGoogleCloudMessagingModuleInterface::IsAvailable

Plugins/Runtime/GoogleCloudMessaging/Source/GoogleCloudMessaging/Public/GoogleCloudMessaging.h, строка 35 · function

```
bool IGoogleCloudMessagingModuleInterface::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "GoogleCloudMessaging" )
```

<a id="sym-649555"></a>

## IGoogleCloudMessagingModuleInterface::StartupModule

Plugins/Runtime/GoogleCloudMessaging/Source/GoogleCloudMessaging/Public/GoogleCloudMessaging.h, строка 41 · prototype

```
void IGoogleCloudMessagingModuleInterface::StartupModule()
```

[Разбор связанной реализации](symbols-0650.md#sym-649541)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-649556"></a>

## IGoogleCloudMessagingModuleInterface::ShutdownModule

Plugins/Runtime/GoogleCloudMessaging/Source/GoogleCloudMessaging/Public/GoogleCloudMessaging.h, строка 42 · prototype

```
void IGoogleCloudMessagingModuleInterface::ShutdownModule()
```

[Разбор связанной реализации](symbols-0650.md#sym-649542)

<a id="sym-649557"></a>

## UGooglePADFunctionLibrary::RequestInfo

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 177 · prototype

```
EGooglePADErrorCode UGooglePADFunctionLibrary::RequestInfo(const TArray<FString> AssetPacks)
```

[Разбор связанной реализации](symbols-0650.md#sym-649600)

Комментарий исходника

```
Request information about a set of asset packs
```

<a id="sym-649558"></a>

## UGooglePADFunctionLibrary::RequestDownload

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 181 · prototype

```
EGooglePADErrorCode UGooglePADFunctionLibrary::RequestDownload(const TArray<FString> AssetPacks)
```

[Разбор связанной реализации](symbols-0650.md#sym-649601)

Комментарий исходника

```
Request download of a set of asset packs
```

<a id="sym-649559"></a>

## UGooglePADFunctionLibrary::CancelDownload

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 185 · prototype

```
EGooglePADErrorCode UGooglePADFunctionLibrary::CancelDownload(const TArray<FString> AssetPacks)
```

[Разбор связанной реализации](symbols-0650.md#sym-649602)

Комментарий исходника

```
Cancel download of a set of asset packs
```

<a id="sym-649560"></a>

## UGooglePADFunctionLibrary::GetDownloadState

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 189 · prototype

```
EGooglePADErrorCode UGooglePADFunctionLibrary::GetDownloadState(const FString & Name,int32 & State)
```

[Разбор связанной реализации](symbols-0650.md#sym-649603)

Комментарий исходника

```
Get download state handle of an asset pack (release when done)
```

<a id="sym-649561"></a>

## UGooglePADFunctionLibrary::ReleaseDownloadState

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 193 · prototype

```
void UGooglePADFunctionLibrary::ReleaseDownloadState(const int32 State)
```

[Разбор связанной реализации](symbols-0650.md#sym-649604)

Комментарий исходника

```
Release download state resources
```

<a id="sym-649562"></a>

## UGooglePADFunctionLibrary::GetDownloadStatus

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 197 · prototype

```
EGooglePADDownloadStatus UGooglePADFunctionLibrary::GetDownloadStatus(const int32 State)
```

[Разбор связанной реализации](symbols-0650.md#sym-649605)

Комментарий исходника

```
Get download status from a download state
```

<a id="sym-649563"></a>

## UGooglePADFunctionLibrary::GetBytesDownloaded

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 201 · prototype

```
int32 UGooglePADFunctionLibrary::GetBytesDownloaded(const int32 State)
```

[Разбор связанной реализации](symbols-0650.md#sym-649606)

Комментарий исходника

```
Get the number of bytes downloaded from a download state
```

<a id="sym-649564"></a>

## UGooglePADFunctionLibrary::GetTotalBytesToDownload

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 205 · prototype

```
int32 UGooglePADFunctionLibrary::GetTotalBytesToDownload(const int32 State)
```

[Разбор связанной реализации](symbols-0650.md#sym-649607)

Комментарий исходника

```
Get the total number of bytes to download from a download state
```

<a id="sym-649565"></a>

## UGooglePADFunctionLibrary::RequestRemoval

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 209 · prototype

```
EGooglePADErrorCode UGooglePADFunctionLibrary::RequestRemoval(const FString & Name)
```

[Разбор связанной реализации](symbols-0650.md#sym-649608)

Комментарий исходника

```
Request removal of an asset pack
```

<a id="sym-649566"></a>

## UGooglePADFunctionLibrary::ShowCellularDataConfirmation

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 213 · prototype

```
EGooglePADErrorCode UGooglePADFunctionLibrary::ShowCellularDataConfirmation()
```

[Разбор связанной реализации](symbols-0650.md#sym-649609)

Комментарий исходника

```
Show confirmation dialog requesting data download over cellular network (DEPRECIATED)
```

<a id="sym-649567"></a>

## UGooglePADFunctionLibrary::GetShowCellularDataConfirmationStatus

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 217 · prototype

```
EGooglePADErrorCode UGooglePADFunctionLibrary::GetShowCellularDataConfirmationStatus(EGooglePADCellularDataConfirmStatus & Status)
```

[Разбор связанной реализации](symbols-0650.md#sym-649610)

Комментарий исходника

```
Get status of cellular confirmation dialog (DEPRECIATED)
```

<a id="sym-649568"></a>

## UGooglePADFunctionLibrary::ShowConfirmationDialog

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 221 · prototype

```
EGooglePADErrorCode UGooglePADFunctionLibrary::ShowConfirmationDialog()
```

[Разбор связанной реализации](symbols-0650.md#sym-649611)

Комментарий исходника

```
Show confirmation dialog to start all asset pack downloads in either REQUIRES_USER_CONFIRMATION or WAITING_FOR_WIFI state.
```

<a id="sym-649569"></a>

## UGooglePADFunctionLibrary::GetShowConfirmationDialogStatus

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 225 · prototype

```
EGooglePADErrorCode UGooglePADFunctionLibrary::GetShowConfirmationDialogStatus(EGooglePADConfirmationDialogStatus & Status)
```

[Разбор связанной реализации](symbols-0650.md#sym-649612)

Комментарий исходника

```
Gets the status of confirmation dialog requests
```

<a id="sym-649570"></a>

## UGooglePADFunctionLibrary::GetAssetPackLocation

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 229 · prototype

```
EGooglePADErrorCode UGooglePADFunctionLibrary::GetAssetPackLocation(const FString & Name,int32 & Location)
```

[Разбор связанной реализации](symbols-0650.md#sym-649613)

Комментарий исходника

```
Get location handle of requested asset pack (release when done)
```

<a id="sym-649571"></a>

## UGooglePADFunctionLibrary::ReleaseAssetPackLocation

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 233 · prototype

```
void UGooglePADFunctionLibrary::ReleaseAssetPackLocation(const int32 Location)
```

[Разбор связанной реализации](symbols-0650.md#sym-649614)

Комментарий исходника

```
Release location resources
```

<a id="sym-649572"></a>

## UGooglePADFunctionLibrary::GetStorageMethod

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 237 · prototype

```
EGooglePADStorageMethod UGooglePADFunctionLibrary::GetStorageMethod(const int32 Location)
```

[Разбор связанной реализации](symbols-0650.md#sym-649615)

Комментарий исходника

```
Get storage method from location
```

<a id="sym-649573"></a>

## UGooglePADFunctionLibrary::GetAssetsPath

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 241 · prototype

```
FString UGooglePADFunctionLibrary::GetAssetsPath(const int32 Location)
```

[Разбор связанной реализации](symbols-0650.md#sym-649616)

Комментарий исходника

```
Get asset path from from location
```

<a id="sym-649574"></a>

## UGooglePADFunctionLibrary::Initialize

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 245 · prototype

```
void UGooglePADFunctionLibrary::Initialize()
```

[Разбор связанной реализации](symbols-0650.md#sym-649588)

Комментарий исходника

```
initialize java objects and cache them for further usage. called when the module is loaded
```

<a id="sym-649575"></a>

## UGooglePADFunctionLibrary::Shutdown

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 248 · prototype

```
void UGooglePADFunctionLibrary::Shutdown()
```

[Разбор связанной реализации](symbols-0650.md#sym-649589)

Комментарий исходника

```
releases resources. called when the module is shut down
```

<a id="sym-649576"></a>

## UGooglePADFunctionLibrary::ConvertErrorCode

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 253 · prototype

```
EGooglePADErrorCode UGooglePADFunctionLibrary::ConvertErrorCode(AssetPackErrorCode Code)
```

[Разбор связанной реализации](symbols-0650.md#sym-649592)

Комментарий исходника

```
Conversion functions between enum types
```

<a id="sym-649577"></a>

## UGooglePADFunctionLibrary::ConvertDownloadStatus

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 254 · prototype

```
EGooglePADDownloadStatus UGooglePADFunctionLibrary::ConvertDownloadStatus(AssetPackDownloadStatus Status)
```

[Разбор связанной реализации](symbols-0650.md#sym-649593)

<a id="sym-649578"></a>

## UGooglePADFunctionLibrary::ConvertCellarDataConfirmStatus

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 255 · prototype

```
EGooglePADCellularDataConfirmStatus UGooglePADFunctionLibrary::ConvertCellarDataConfirmStatus(ShowCellularDataConfirmationStatus Status)
```

[Разбор связанной реализации](symbols-0650.md#sym-649594)

<a id="sym-649579"></a>

## UGooglePADFunctionLibrary::ConvertConfirmationDialogStatus

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 256 · prototype

```
EGooglePADConfirmationDialogStatus UGooglePADFunctionLibrary::ConvertConfirmationDialogStatus(ShowConfirmationDialogStatus Status)
```

[Разбор связанной реализации](symbols-0650.md#sym-649595)

<a id="sym-649580"></a>

## UGooglePADFunctionLibrary::ConvertStorageMethod

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 257 · prototype

```
EGooglePADStorageMethod UGooglePADFunctionLibrary::ConvertStorageMethod(AssetPackStorageMethod Code)
```

[Разбор связанной реализации](symbols-0650.md#sym-649596)

<a id="sym-649581"></a>

## UGooglePADFunctionLibrary::ConvertAssetPackNames

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 261 · prototype

```
char ** UGooglePADFunctionLibrary::ConvertAssetPackNames(TArray<FString> AssetPacks)
```

[Разбор связанной реализации](symbols-0650.md#sym-649598)

Комментарий исходника

```
Helper functions for dealing with asset name arrays
```

<a id="sym-649582"></a>

## UGooglePADFunctionLibrary::ReleaseAssetPackNames

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 262 · prototype

```
void UGooglePADFunctionLibrary::ReleaseAssetPackNames(const char ** AssetPackNames,int32 NumAssetPacks)
```

[Разбор связанной реализации](symbols-0650.md#sym-649599)

<a id="sym-649583"></a>

## UGooglePADFunctionLibrary::HandleApplicationHasEnteredForeground

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 266 · prototype

```
void UGooglePADFunctionLibrary::HandleApplicationHasEnteredForeground()
```

[Разбор связанной реализации](symbols-0650.md#sym-649590)

Комментарий исходника

```
Callback for when the application resumed in the foreground.
```

<a id="sym-649584"></a>

## UGooglePADFunctionLibrary::HandleApplicationWillEnterBackground

Plugins/Runtime/GooglePAD/Source/GooglePAD/Classes/GooglePADFunctionLibrary.h, строка 269 · prototype

```
void UGooglePADFunctionLibrary::HandleApplicationWillEnterBackground()
```

[Разбор связанной реализации](symbols-0650.md#sym-649591)

Комментарий исходника

```
Callback for when the application is being paused in the background.
```

<a id="sym-649585"></a>

## FGooglePADModule::StartupModule

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePAD.cpp, строка 12 · function

```
void FGooglePADModule::StartupModule()
```

Передаёт управление UGooglePADFunctionLibrary::Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–16

```
15 Вызывает UGooglePADFunctionLibrary::Initialize()
```

<a id="sym-649586"></a>

## FGooglePADModule::ShutdownModule

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePAD.cpp, строка 18 · function

```
void FGooglePADModule::ShutdownModule()
```

Передаёт управление UGooglePADFunctionLibrary::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–23

```
22 Вызывает UGooglePADFunctionLibrary::Shutdown()
```

<a id="sym-649587"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogGooglePAD)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-649588"></a>

## UGooglePADFunctionLibrary::Initialize

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 27 · function

```
void UGooglePADFunctionLibrary::Initialize()
```

AST · строки 27–72

```
29 Ветка препроцессора — #if SUPPORTED_PLATFORM
30   Объявляет — bool UseGooglePAD = false;
31   Вызывает GConfig->GetBool(TEXT("/Script/GooglePADEditor.GooglePADRuntimeSettings"), TEXT("bEnablePlugin"), UseGooglePAD, GEngineIni)
33   Если (UseGooglePAD)
35     Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
37       Объявляет — static jmethodID IsGooglePADAvailableFunc = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_GooglePAD_Available", "()Z", false);
38       Если (IsGooglePADAvailableFunc != nullptr)
40         Записывает в UseGooglePAD значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, IsGooglePADAvailableFunc)
42       Иначе
44         Записывает в UseGooglePAD значение false
47     Иначе
49       Записывает в UseGooglePAD значение false
53   Если (UseGooglePAD)
55     Объявляет — AssetPackErrorCode result = AssetPackManager_init(GJavaVM, FJavaWrapper::GameActivityThis);
56     Если (result == ASSET_PACK_NO_ERROR)
58       Записывает в ResumeHandle значение FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddStatic(&UGooglePADFunctionLibrary::HandleApplicationHasEnteredForeground)
59       Записывает в PauseHandle значение FCoreDelegates::ApplicationWillEnterBackgroundDelegate.AddStatic(&UGooglePADFunctionLibrary::HandleApplicationWillEnterBackground)
60       Вызывает UE_LOGF(LogGooglePAD, Display, "AssetPackManager initialized.")
62     Иначе
64       Вызывает UE_LOGF(LogGooglePAD, Error, "Unable to initialize AssetPackManager!")
67   Иначе
69     Вызывает UE_LOGF(LogGooglePAD, Display, "GooglePAD disabled.")
```

<a id="sym-649589"></a>

## UGooglePADFunctionLibrary::Shutdown

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 74 · function

```
void UGooglePADFunctionLibrary::Shutdown()
```

AST · строки 74–89

```
76 Ветка препроцессора — #if SUPPORTED_PLATFORM
77   Если (ResumeHandle.IsValid())
79     Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.Remove(ResumeHandle)
80     Вызывает ResumeHandle.Reset()
82   Если (PauseHandle.IsValid())
84     Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.Remove(PauseHandle)
85     Вызывает PauseHandle.Reset()
87   Вызывает AssetPackManager_destroy()
```

<a id="sym-649590"></a>

## UGooglePADFunctionLibrary::HandleApplicationHasEnteredForeground

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 91 · function

```
void UGooglePADFunctionLibrary::HandleApplicationHasEnteredForeground()
```

AST · строки 91–96

```
93 Ветка препроцессора — #if SUPPORTED_PLATFORM
94   Объявляет — AssetPackErrorCode result = AssetPackManager_onResume();
```

<a id="sym-649591"></a>

## UGooglePADFunctionLibrary::HandleApplicationWillEnterBackground

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 98 · function

```
void UGooglePADFunctionLibrary::HandleApplicationWillEnterBackground()
```

AST · строки 98–103

```
100 Ветка препроцессора — #if SUPPORTED_PLATFORM
101   Объявляет — AssetPackErrorCode result = AssetPackManager_onPause();
```

<a id="sym-649592"></a>

## UGooglePADFunctionLibrary::ConvertErrorCode

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 106 · function

```
EGooglePADErrorCode UGooglePADFunctionLibrary::ConvertErrorCode(AssetPackErrorCode Code)
```

AST · строки 106–146

```
108 Выбор ветви — switch (Code)
110   Ветка ASSET_PACK_NO_ERROR
111     Возвращает EGooglePADErrorCode::AssetPack_NO_ERROR
112   Ветка ASSET_PACK_APP_UNAVAILABLE
113     Возвращает EGooglePADErrorCode::AssetPack_APP_UNAVAILABLE
114   Ветка ASSET_PACK_UNAVAILABLE
115     Возвращает EGooglePADErrorCode::AssetPack_UNAVAILABLE
116   Ветка ASSET_PACK_INVALID_REQUEST
117     Возвращает EGooglePADErrorCode::AssetPack_INVALID_REQUEST
118   Ветка ASSET_PACK_DOWNLOAD_NOT_FOUND
119     Возвращает EGooglePADErrorCode::AssetPack_DOWNLOAD_NOT_FOUND
120   Ветка ASSET_PACK_API_NOT_AVAILABLE
121     Возвращает EGooglePADErrorCode::AssetPack_API_NOT_AVAILABLE
122   Ветка ASSET_PACK_NETWORK_ERROR
123     Возвращает EGooglePADErrorCode::AssetPack_NETWORK_ERROR
124   Ветка ASSET_PACK_ACCESS_DENIED
125     Возвращает EGooglePADErrorCode::AssetPack_ACCESS_DENIED
126   Ветка ASSET_PACK_INSUFFICIENT_STORAGE
127     Возвращает EGooglePADErrorCode::AssetPack_INSUFFICIENT_STORAGE
128   Ветка ASSET_PACK_PLAY_STORE_NOT_FOUND
129     Возвращает EGooglePADErrorCode::AssetPack_PLAY_STORE_NOT_FOUND
130   Ветка ASSET_PACK_NETWORK_UNRESTRICTED
131     Возвращает EGooglePADErrorCode::AssetPack_NETWORK_UNRESTRICTED
132   Ветка ASSET_PACK_APP_NOT_OWNED
133     Возвращает EGooglePADErrorCode::AssetPack_APP_NOT_OWNED
134   Ветка ASSET_PACK_CONFIRMATION_NOT_REQUIRED
135     Возвращает EGooglePADErrorCode::AssetPack_CONFIRMATION_NOT_REQUIRED
136   Ветка ASSET_PACK_UNRECOGNIZED_INSTALLATION
137     Возвращает EGooglePADErrorCode::AssetPack_UNRECOGNIZED_INSTALLATION
138   Ветка ASSET_PACK_INTERNAL_ERROR
139     Возвращает EGooglePADErrorCode::AssetPack_INTERNAL_ERROR
140   Ветка ASSET_PACK_INITIALIZATION_NEEDED
141     Возвращает EGooglePADErrorCode::AssetPack_INITIALIZATION_NEEDED
142   Ветка ASSET_PACK_INITIALIZATION_FAILED
143     Возвращает EGooglePADErrorCode::AssetPack_INITIALIZATION_FAILED
145 Возвращает EGooglePADErrorCode::AssetPack_APP_UNAVAILABLE
```

<a id="sym-649593"></a>

## UGooglePADFunctionLibrary::ConvertDownloadStatus

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 148 · function

```
EGooglePADDownloadStatus UGooglePADFunctionLibrary::ConvertDownloadStatus(AssetPackDownloadStatus Status)
```

AST · строки 148–182

```
150 Выбор ветви — switch (Status)
152   Ветка ASSET_PACK_UNKNOWN
153     Возвращает EGooglePADDownloadStatus::AssetPack_UNKNOWN
154   Ветка ASSET_PACK_DOWNLOAD_PENDING
155     Возвращает EGooglePADDownloadStatus::AssetPack_DOWNLOAD_PENDING
156   Ветка ASSET_PACK_DOWNLOADING
157     Возвращает EGooglePADDownloadStatus::AssetPack_DOWNLOADING
158   Ветка ASSET_PACK_TRANSFERRING
159     Возвращает EGooglePADDownloadStatus::AssetPack_TRANSFERRING
160   Ветка ASSET_PACK_DOWNLOAD_COMPLETED
161     Возвращает EGooglePADDownloadStatus::AssetPack_DOWNLOAD_COMPLETED
162   Ветка ASSET_PACK_DOWNLOAD_FAILED
163     Возвращает EGooglePADDownloadStatus::AssetPack_DOWNLOAD_FAILED
164   Ветка ASSET_PACK_DOWNLOAD_CANCELED
165     Возвращает EGooglePADDownloadStatus::AssetPack_DOWNLOAD_CANCELED
166   Ветка ASSET_PACK_WAITING_FOR_WIFI
167     Возвращает EGooglePADDownloadStatus::AssetPack_WAITING_FOR_WIFI
168   Ветка ASSET_PACK_NOT_INSTALLED
169     Возвращает EGooglePADDownloadStatus::AssetPack_NOT_INSTALLED
170   Ветка ASSET_PACK_REQUIRES_USER_CONFIRMATION
171     Возвращает EGooglePADDownloadStatus::AssetPack_REQUIRES_USER_CONFIRMATION
172   Ветка ASSET_PACK_INFO_PENDING
173     Возвращает EGooglePADDownloadStatus::AssetPack_INFO_PENDING
174   Ветка ASSET_PACK_INFO_FAILED
175     Возвращает EGooglePADDownloadStatus::AssetPack_INFO_FAILED
176   Ветка ASSET_PACK_REMOVAL_PENDING
177     Возвращает EGooglePADDownloadStatus::AssetPack_REMOVAL_PENDING
178   Ветка ASSET_PACK_REMOVAL_FAILED
179     Возвращает EGooglePADDownloadStatus::AssetPack_REMOVAL_FAILED
181 Возвращает EGooglePADDownloadStatus::AssetPack_UNKNOWN
```

<a id="sym-649594"></a>

## UGooglePADFunctionLibrary::ConvertCellarDataConfirmStatus

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 184 · function

```
EGooglePADCellularDataConfirmStatus UGooglePADFunctionLibrary::ConvertCellarDataConfirmStatus(ShowCellularDataConfirmationStatus Status)
```

AST · строки 184–198

```
186 Выбор ветви — switch (Status)
188   Ветка ASSET_PACK_CONFIRM_UNKNOWN
189     Возвращает EGooglePADCellularDataConfirmStatus::AssetPack_CONFIRM_UNKNOWN
190   Ветка ASSET_PACK_CONFIRM_PENDING
191     Возвращает EGooglePADCellularDataConfirmStatus::AssetPack_CONFIRM_PENDING
192   Ветка ASSET_PACK_CONFIRM_USER_APPROVED
193     Возвращает EGooglePADCellularDataConfirmStatus::AssetPack_CONFIRM_USER_APPROVED
194   Ветка ASSET_PACK_CONFIRM_USER_CANCELED
195     Возвращает EGooglePADCellularDataConfirmStatus::AssetPack_CONFIRM_USER_CANCELED
197 Возвращает EGooglePADCellularDataConfirmStatus::AssetPack_CONFIRM_UNKNOWN
```

<a id="sym-649595"></a>

## UGooglePADFunctionLibrary::ConvertConfirmationDialogStatus

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 200 · function

```
EGooglePADConfirmationDialogStatus UGooglePADFunctionLibrary::ConvertConfirmationDialogStatus(ShowConfirmationDialogStatus Status)
```

AST · строки 200–214

```
202 Выбор ветви — switch (Status)
204   Ветка ASSET_PACK_CONFIRMATION_DIALOG_UNKNOWN
205     Возвращает EGooglePADConfirmationDialogStatus::AssetPack_CONFIRMATION_DIALOG_UNKNOWN
206   Ветка ASSET_PACK_CONFIRMATION_DIALOG_PENDING
207     Возвращает EGooglePADConfirmationDialogStatus::AssetPack_CONFIRMATION_DIALOG_PENDING
208   Ветка ASSET_PACK_CONFIRMATION_DIALOG_APPROVED
209     Возвращает EGooglePADConfirmationDialogStatus::AssetPack_CONFIRMATION_DIALOG_APPROVED
210   Ветка ASSET_PACK_CONFIRMATION_DIALOG_CANCELED
211     Возвращает EGooglePADConfirmationDialogStatus::AssetPack_CONFIRMATION_DIALOG_CANCELED
213 Возвращает EGooglePADConfirmationDialogStatus::AssetPack_CONFIRMATION_DIALOG_UNKNOWN
```

<a id="sym-649596"></a>

## UGooglePADFunctionLibrary::ConvertStorageMethod

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 216 · function

```
EGooglePADStorageMethod UGooglePADFunctionLibrary::ConvertStorageMethod(AssetPackStorageMethod Code)
```

AST · строки 216–230

```
218 Выбор ветви — switch (Code)
220   Ветка ASSET_PACK_STORAGE_FILES
221     Возвращает EGooglePADStorageMethod::AssetPack_STORAGE_FILES
222   Ветка ASSET_PACK_STORAGE_APK
223     Возвращает EGooglePADStorageMethod::AssetPack_STORAGE_APK
224   Ветка ASSET_PACK_STORAGE_UNKNOWN
225     Возвращает EGooglePADStorageMethod::AssetPack_STORAGE_UNKNOWN
226   Ветка ASSET_PACK_STORAGE_NOT_INSTALLED
227     Возвращает EGooglePADStorageMethod::AssetPack_STORAGE_NOT_INSTALLED
229 Возвращает EGooglePADStorageMethod::AssetPack_STORAGE_UNKNOWN
```

<a id="sym-649597"></a>

## AllocateAndCopy

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 235 · function

```
char * AllocateAndCopy(char * InString)
```

AST · строки 235–246

```
237 Если (InString == nullptr)
239   Возвращает nullptr
242 Объявляет — int InLength = strlen(InString) + 1;
243 Объявляет — char *OutString = (char *)FMemory::Malloc(sizeof(char) * InLength);
244 Вызывает FMemory::Memcpy(OutString, InString, InLength)
245 Возвращает OutString
```

<a id="sym-649598"></a>

## UGooglePADFunctionLibrary::ConvertAssetPackNames

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 248 · function

```
char ** UGooglePADFunctionLibrary::ConvertAssetPackNames(const TArray<FString> AssetPacks)
```

AST · строки 248–257

```
250 Объявляет — int32 NumAssetPacks = AssetPacks.Num();
251 Объявляет — char **AssetPackNames = (char **)FMemory::Malloc(sizeof(char *) * NumAssetPacks);
252 Цикл — for (int32 Index = 0; Index < NumAssetPacks; Index++)
254   Записывает в AssetPackNames[Index] значение AllocateAndCopy(TCHAR_TO_UTF8(*AssetPacks[Index]))
256 Возвращает AssetPackNames
```

<a id="sym-649599"></a>

## UGooglePADFunctionLibrary::ReleaseAssetPackNames

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 259 · function

```
void UGooglePADFunctionLibrary::ReleaseAssetPackNames(const char ** AssetPackNames,int32 NumAssetPacks)
```

AST · строки 259–272

```
261 Если (AssetPackNames != nullptr)
263   Цикл — for (int32 Index = 0; Index < NumAssetPacks; Index++)
265     Если (AssetPackNames[Index] != nullptr)
267       Вызывает FMemory::Free((void *)AssetPackNames[Index])
270   Вызывает FMemory::Free(AssetPackNames)
```

<a id="sym-649600"></a>

## UGooglePADFunctionLibrary::RequestInfo

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 274 · function

```
EGooglePADErrorCode UGooglePADFunctionLibrary::RequestInfo(const TArray<FString> AssetPacks)
```

AST · строки 274–284

```
276 Объявляет — EGooglePADErrorCode result = EGooglePADErrorCode::AssetPack_UNAVAILABLE;
277 Ветка препроцессора — #if SUPPORTED_PLATFORM
278   Объявляет — const char **AssetPackNames = (const char **)ConvertAssetPackNames(AssetPacks);
279   Объявляет — AssetPackErrorCode ErrorCode = AssetPackManager_requestInfo(AssetPackNames, AssetPacks.Num());
280   Вызывает ReleaseAssetPackNames(AssetPackNames, AssetPacks.Num())
281   Записывает в result значение ConvertErrorCode(ErrorCode)
283 Возвращает result
```

<a id="sym-649601"></a>

## UGooglePADFunctionLibrary::RequestDownload

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 286 · function

```
EGooglePADErrorCode UGooglePADFunctionLibrary::RequestDownload(const TArray<FString> AssetPacks)
```

AST · строки 286–296

```
288 Объявляет — EGooglePADErrorCode result = EGooglePADErrorCode::AssetPack_UNAVAILABLE;
289 Ветка препроцессора — #if SUPPORTED_PLATFORM
290   Объявляет — const char **AssetPackNames = (const char **)ConvertAssetPackNames(AssetPacks);
291   Объявляет — AssetPackErrorCode ErrorCode = AssetPackManager_requestDownload(AssetPackNames, AssetPacks.Num());
292   Вызывает ReleaseAssetPackNames(AssetPackNames, AssetPacks.Num())
293   Записывает в result значение ConvertErrorCode(ErrorCode)
295 Возвращает result
```

<a id="sym-649602"></a>

## UGooglePADFunctionLibrary::CancelDownload

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 298 · function

```
EGooglePADErrorCode UGooglePADFunctionLibrary::CancelDownload(const TArray<FString> AssetPacks)
```

AST · строки 298–308

```
300 Объявляет — EGooglePADErrorCode result = EGooglePADErrorCode::AssetPack_UNAVAILABLE;
301 Ветка препроцессора — #if SUPPORTED_PLATFORM
302   Объявляет — const char **AssetPackNames = (const char **)ConvertAssetPackNames(AssetPacks);
303   Объявляет — AssetPackErrorCode ErrorCode = AssetPackManager_cancelDownload(AssetPackNames, AssetPacks.Num());
304   Вызывает ReleaseAssetPackNames(AssetPackNames, AssetPacks.Num())
305   Записывает в result значение ConvertErrorCode(ErrorCode)
307 Возвращает result
```

<a id="sym-649603"></a>

## UGooglePADFunctionLibrary::GetDownloadState

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 310 · function

```
EGooglePADErrorCode UGooglePADFunctionLibrary::GetDownloadState(const FString & Name,int32 & State)
```

AST · строки 310–335

```
312 Объявляет — EGooglePADErrorCode result = EGooglePADErrorCode::AssetPack_UNAVAILABLE;
313 Записывает в State значение 0
314 Ветка препроцессора — #if SUPPORTED_PLATFORM
315   Объявляет — AssetPackDownloadState *DownloadState = nullptr;
316   Объявляет — AssetPackErrorCode ErrorCode = AssetPackManager_getDownloadState(TCHAR_TO_UTF8(*Name), &DownloadState);
317   Записывает в result значение ConvertErrorCode(ErrorCode)
318   Если (DownloadState != nullptr)
321     Объявляет — int StartIndex = DownloadStateMapIndex++;
322     Цикл с условием — while (!DownloadStateMapIndex || DownloadStateMap.Find(DownloadStateMapIndex) != nullptr)
324       Если (++DownloadStateMapIndex == StartIndex)
326         Вызывает UE_LOGF(LogGooglePAD, Error, "Out of handles in UGooglePADFunctionLibrary::GetDownloadState; make sure these are released when done!")
327         Возвращает EGooglePADErrorCode::AssetPack_UNAVAILABLE
330     Вызывает DownloadStateMap.Add(DownloadStateMapIndex, DownloadState)
331     Записывает в State значение DownloadStateMapIndex
334 Возвращает result
```

<a id="sym-649604"></a>

## UGooglePADFunctionLibrary::ReleaseDownloadState

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 337 · function

```
void UGooglePADFunctionLibrary::ReleaseDownloadState(const int32 State)
```

AST · строки 337–347

```
339 Ветка препроцессора — #if SUPPORTED_PLATFORM
340   Объявляет — AssetPackDownloadState** DownloadState;
341   Если (State && (DownloadState = (AssetPackDownloadState**)DownloadStateMap.Find(State)))
343     Вызывает AssetPackDownloadState_destroy(*DownloadState)
344     Вызывает DownloadStateMap.Remove(State)
```

<a id="sym-649605"></a>

## UGooglePADFunctionLibrary::GetDownloadStatus

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 349 · function

```
EGooglePADDownloadStatus UGooglePADFunctionLibrary::GetDownloadStatus(const int32 State)
```

AST · строки 349–361

```
351 Объявляет — EGooglePADDownloadStatus result = EGooglePADDownloadStatus::AssetPack_UNKNOWN;
352 Ветка препроцессора — #if SUPPORTED_PLATFORM
353   Объявляет — AssetPackDownloadState** DownloadState;
354   Если (State && (DownloadState = (AssetPackDownloadState**)DownloadStateMap.Find(State)))
356     Объявляет — AssetPackDownloadStatus Status = AssetPackDownloadState_getStatus(*DownloadState);
357     Записывает в result значение ConvertDownloadStatus(Status)
360 Возвращает result
```

<a id="sym-649606"></a>

## UGooglePADFunctionLibrary::GetBytesDownloaded

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 363 · function

```
int32 UGooglePADFunctionLibrary::GetBytesDownloaded(const int32 State)
```

AST · строки 363–373

```
365 Ветка препроцессора — #if SUPPORTED_PLATFORM
366   Объявляет — AssetPackDownloadState** DownloadState;
367   Если (State && (DownloadState = (AssetPackDownloadState**)DownloadStateMap.Find(State)))
369     Возвращает (int32)AssetPackDownloadState_getBytesDownloaded(*DownloadState)
372 Возвращает 0
```

<a id="sym-649607"></a>

## UGooglePADFunctionLibrary::GetTotalBytesToDownload

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 375 · function

```
int32 UGooglePADFunctionLibrary::GetTotalBytesToDownload(const int32 State)
```

AST · строки 375–385

```
377 Ветка препроцессора — #if SUPPORTED_PLATFORM
378   Объявляет — AssetPackDownloadState** DownloadState;
379   Если (State && (DownloadState = (AssetPackDownloadState**)DownloadStateMap.Find(State)))
381     Возвращает (int32)AssetPackDownloadState_getTotalBytesToDownload(*DownloadState)
384 Возвращает 0
```

<a id="sym-649608"></a>

## UGooglePADFunctionLibrary::RequestRemoval

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 387 · function

```
EGooglePADErrorCode UGooglePADFunctionLibrary::RequestRemoval(const FString & Name)
```

AST · строки 387–395

```
389 Объявляет — EGooglePADErrorCode result = EGooglePADErrorCode::AssetPack_UNAVAILABLE;
390 Ветка препроцессора — #if SUPPORTED_PLATFORM
391   Объявляет — AssetPackErrorCode ErrorCode = AssetPackManager_requestRemoval(TCHAR_TO_UTF8(*Name));
392   Записывает в result значение ConvertErrorCode(ErrorCode)
394 Возвращает result
```

<a id="sym-649609"></a>

## UGooglePADFunctionLibrary::ShowCellularDataConfirmation

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 397 · function

```
EGooglePADErrorCode UGooglePADFunctionLibrary::ShowCellularDataConfirmation()
```

AST · строки 397–405

```
399 Объявляет — EGooglePADErrorCode result = EGooglePADErrorCode::AssetPack_UNAVAILABLE;
400 Ветка препроцессора — #if SUPPORTED_PLATFORM
401   Вызывает UE_LOGF(LogGooglePAD, Warning, "ShowCellularDataConfirmation is deprecated; redirecting to ShowConfirmationDialog!")
402   Записывает в result значение ShowConfirmationDialog()
404 Возвращает result
```

<a id="sym-649610"></a>

## UGooglePADFunctionLibrary::GetShowCellularDataConfirmationStatus

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 407 · function

```
EGooglePADErrorCode UGooglePADFunctionLibrary::GetShowCellularDataConfirmationStatus(EGooglePADCellularDataConfirmStatus & Status)
```

AST · строки 407–418

```
409 Объявляет — EGooglePADErrorCode result = EGooglePADErrorCode::AssetPack_UNAVAILABLE;
410 Записывает в Status значение EGooglePADCellularDataConfirmStatus::AssetPack_CONFIRM_UNKNOWN
411 Ветка препроцессора — #if SUPPORTED_PLATFORM
412   Объявляет — EGooglePADConfirmationDialogStatus ConfirmStatus;
413   Вызывает UE_LOGF(LogGooglePAD, Warning, "GetShowCellularDataConfirmation is deprecated; redirecting to GetShowConfirmationDialog!")
414   Записывает в result значение GetShowConfirmationDialogStatus(ConfirmStatus)
415   Записывает в Status значение static_cast<EGooglePADCellularDataConfirmStatus>(ConfirmStatus)
417 Возвращает result
```

<a id="sym-649611"></a>

## UGooglePADFunctionLibrary::ShowConfirmationDialog

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 420 · function

```
EGooglePADErrorCode UGooglePADFunctionLibrary::ShowConfirmationDialog()
```

AST · строки 420–428

```
422 Объявляет — EGooglePADErrorCode result = EGooglePADErrorCode::AssetPack_UNAVAILABLE;
423 Ветка препроцессора — #if SUPPORTED_PLATFORM
424   Объявляет — AssetPackErrorCode ErrorCode = AssetPackManager_showConfirmationDialog(FJavaWrapper::GameActivityThis);
425   Записывает в result значение ConvertErrorCode(ErrorCode)
427 Возвращает result
```

<a id="sym-649612"></a>

## UGooglePADFunctionLibrary::GetShowConfirmationDialogStatus

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 430 · function

```
EGooglePADErrorCode UGooglePADFunctionLibrary::GetShowConfirmationDialogStatus(EGooglePADConfirmationDialogStatus & Status)
```

AST · строки 430–441

```
432 Объявляет — EGooglePADErrorCode result = EGooglePADErrorCode::AssetPack_UNAVAILABLE;
433 Записывает в Status значение EGooglePADConfirmationDialogStatus::AssetPack_CONFIRMATION_DIALOG_UNKNOWN
434 Ветка препроцессора — #if SUPPORTED_PLATFORM
435   Объявляет — ShowConfirmationDialogStatus ReturnStatus = ASSET_PACK_CONFIRMATION_DIALOG_UNKNOWN;
436   Объявляет — AssetPackErrorCode ErrorCode = AssetPackManager_getShowConfirmationDialogStatus(&ReturnStatus);
437   Записывает в result значение ConvertErrorCode(ErrorCode)
438   Записывает в Status значение ConvertConfirmationDialogStatus(ReturnStatus)
440 Возвращает result
```

<a id="sym-649613"></a>

## UGooglePADFunctionLibrary::GetAssetPackLocation

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 443 · function

```
EGooglePADErrorCode UGooglePADFunctionLibrary::GetAssetPackLocation(const FString & Name,int32 & Location)
```

AST · строки 443–468

```
445 Объявляет — EGooglePADErrorCode result = EGooglePADErrorCode::AssetPack_UNAVAILABLE;
446 Записывает в Location значение 0
447 Ветка препроцессора — #if SUPPORTED_PLATFORM
448   Объявляет — AssetPackLocation *PackLocation = nullptr;
449   Объявляет — AssetPackErrorCode ErrorCode = AssetPackManager_getAssetPackLocation(TCHAR_TO_UTF8(*Name), &PackLocation);
450   Записывает в result значение ConvertErrorCode(ErrorCode)
451   Если (PackLocation != nullptr)
454     Объявляет — int StartIndex = LocationMapIndex++;
455     Цикл с условием — while (!LocationMapIndex || LocationMap.Find(LocationMapIndex) != nullptr)
457       Если (++LocationMapIndex == StartIndex)
459         Вызывает UE_LOGF(LogGooglePAD, Error, "Out of handles in UGooglePADFunctionLibrary::GetAssetPackLocation; make sure these are released when done!")
460         Возвращает EGooglePADErrorCode::AssetPack_UNAVAILABLE
463     Вызывает LocationMap.Add(LocationMapIndex, PackLocation)
464     Записывает в Location значение LocationMapIndex
467 Возвращает result
```

<a id="sym-649614"></a>

## UGooglePADFunctionLibrary::ReleaseAssetPackLocation

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 470 · function

```
void UGooglePADFunctionLibrary::ReleaseAssetPackLocation(int32 Location)
```

AST · строки 470–480

```
472 Ветка препроцессора — #if SUPPORTED_PLATFORM
473   Объявляет — AssetPackLocation** PackLocation;
474   Если (Location && (PackLocation = (AssetPackLocation**)LocationMap.Find(Location)))
476     Вызывает AssetPackLocation_destroy(*PackLocation)
477     Вызывает LocationMap.Remove(Location)
```

<a id="sym-649615"></a>

## UGooglePADFunctionLibrary::GetStorageMethod

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 482 · function

```
EGooglePADStorageMethod UGooglePADFunctionLibrary::GetStorageMethod(const int32 Location)
```

AST · строки 482–494

```
484 Объявляет — EGooglePADStorageMethod result = EGooglePADStorageMethod::AssetPack_STORAGE_UNKNOWN;
485 Ветка препроцессора — #if SUPPORTED_PLATFORM
486   Объявляет — AssetPackLocation** PackLocation;
487   Если (Location && (PackLocation = (AssetPackLocation**)LocationMap.Find(Location)))
489     Объявляет — AssetPackStorageMethod StorageMethod = AssetPackLocation_getStorageMethod(*PackLocation);
490     Записывает в result значение ConvertStorageMethod(StorageMethod)
493 Возвращает result
```

<a id="sym-649616"></a>

## UGooglePADFunctionLibrary::GetAssetsPath

Plugins/Runtime/GooglePAD/Source/GooglePAD/Private/GooglePADFunctionLibrary.cpp, строка 496 · function

```
FString UGooglePADFunctionLibrary::GetAssetsPath(const int32 Location)
```

AST · строки 496–508

```
498 Объявляет — FString result = TEXT("");
499 Ветка препроцессора — #if SUPPORTED_PLATFORM
500   Объявляет — AssetPackLocation** PackLocation;
501   Если (Location && (PackLocation = (AssetPackLocation**)LocationMap.Find(Location)))
503     Объявляет — const char *Path = AssetPackLocation_getAssetsPath(*PackLocation);
504     Записывает в result значение FString(UTF8_TO_TCHAR(Path))
507 Возвращает result
```

<a id="sym-649617"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/GooglePAD/Source/GooglePAD/Public/GooglePAD.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGooglePAD,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-649618"></a>

## FGooglePADModule::StartupModule

Plugins/Runtime/GooglePAD/Source/GooglePAD/Public/GooglePAD.h, строка 12 · prototype

```
void FGooglePADModule::StartupModule()
```

[Разбор связанной реализации](symbols-0650.md#sym-649585)

<a id="sym-649619"></a>

## FGooglePADModule::ShutdownModule

Plugins/Runtime/GooglePAD/Source/GooglePAD/Public/GooglePAD.h, строка 13 · prototype

```
void FGooglePADModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0650.md#sym-649586)

<a id="sym-649620"></a>

## FGooglePADEditorModule::StartupModule

Plugins/Runtime/GooglePAD/Source/GooglePADEditor/Private/GooglePADModule.cpp, строка 14 · function

```
void FGooglePADEditorModule::StartupModule()
```

AST · строки 14–27

```
17 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
19 Если (SettingsModule != nullptr)
21   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "GooglePAD", LOCTEXT("GooglePADSettingsName", "GooglePAD"), LOCTEXT("GooglePADSettingsDescription", "Project settings for GooglePAD plugin"), GetMutableDefault<UGooglePADRuntimeSettings>() )
```

<a id="sym-649621"></a>

## FGooglePADEditorModule::ShutdownModule

Plugins/Runtime/GooglePAD/Source/GooglePADEditor/Private/GooglePADModule.cpp, строка 29 · function

```
void FGooglePADEditorModule::ShutdownModule()
```

AST · строки 29–38

```
32 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
34 Если (SettingsModule != nullptr)
36   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "GooglePAD")
```

<a id="sym-649622"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/GooglePAD/Source/GooglePADEditor/Private/GooglePADModule.cpp, строка 41 · prototype

```
IMPLEMENT_MODULE(FGooglePADEditorModule,GooglePADEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-649623"></a>

## UGooglePADRuntimeSettings::UGooglePADRuntimeSettings

Plugins/Runtime/GooglePAD/Source/GooglePADEditor/Private/GooglePADRuntimeSettings.cpp, строка 10 · function

```
UGooglePADRuntimeSettings::UGooglePADRuntimeSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–16

```
11 Инициализирует — : Super(ObjectInitializer) , bEnablePlugin(false) , bOnlyDistribution(true) , bOnlyShipping(false)
15 Пустое тело функции.
```

<a id="sym-649624"></a>

## FGooglePADEditorModule::StartupModule

Plugins/Runtime/GooglePAD/Source/GooglePADEditor/Public/GooglePADEditor.h, строка 17 · prototype

```
void FGooglePADEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0650.md#sym-649620)

<a id="sym-649625"></a>

## FGooglePADEditorModule::ShutdownModule

Plugins/Runtime/GooglePAD/Source/GooglePADEditor/Public/GooglePADEditor.h, строка 18 · prototype

```
void FGooglePADEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0650.md#sym-649621)

<a id="sym-649626"></a>

## AppUpdateManager_init

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 154 · prototype

```
AppUpdateErrorCode AppUpdateManager_init(JavaVM * jvm,jobject android_context)
```

Комментарий исходника

```
Initialize the in-app update API, making the other functions available to
call.
@param jvm The app's single JavaVM, which can be obtained from
ANativeActivity's "vm" field.
@param android_context An Android Context, which can be obtained from
ANativeActivity's "clazz" field.
@return APP_UPDATE_NO_ERROR if initialization succeeded, or an error if not.
@see AppUpdateManager_destroy
```

<a id="sym-649627"></a>

## AppUpdateManager_destroy

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 158 · prototype

```
void AppUpdateManager_destroy()
```

Комментарий исходника

```
Frees up memory allocated for the in-app update API. Does nothing if
AppUpdateManager_init() hasn't been called.
```

<a id="sym-649628"></a>

## AppUpdateManager_onResume

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 163 · prototype

```
AppUpdateErrorCode AppUpdateManager_onResume()
```

Комментарий исходника

```
Registers an internal update status listener. Must be called in
ANativeActivity ANativeActivityCallbacks's onResume, or equivalent.
@return APP_UPDATE_NO_ERROR if the call succeeded, or an error if not.
```

<a id="sym-649629"></a>

## AppUpdateManager_onPause

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 168 · prototype

```
AppUpdateErrorCode AppUpdateManager_onPause()
```

Комментарий исходника

```
Deregisters an internal update status listener. Must be called in
ANativeActivity ANativeActivityCallbacks's onPause, or equivalent.
@return APP_UPDATE_NO_ERROR if the call succeeded, or an error if not.
```

<a id="sym-649630"></a>

## AppUpdateManager_requestInfo

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 179 · prototype

```
AppUpdateErrorCode AppUpdateManager_requestInfo()
```

Комментарий исходника

```
Asynchronously requests information about an update. Needs to be called once
before AppUpdateManager_requestStartUpdate() to obtain an AppUpdateInfo,
which is required to launch the in-app update flow.

Use AppUpdateManager_getInfo() to poll for the result.

Note: this function isn't idempotent and restarts the request on every call.
@return APP_UPDATE_NO_ERROR if the request started successfully, or an error
if not.
```

<a id="sym-649631"></a>

## AppUpdateManager_requestStartUpdate

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 190 · prototype

```
AppUpdateErrorCode AppUpdateManager_requestStartUpdate(AppUpdateInfo * info,AppUpdateOptions * options,jobject android_activity)
```

Комментарий исходника

```
Asynchronously requests to start the in-app update flow. Use
AppUpdateManager_getInfo() to monitor the current status and
download progress of the ongoing asynchronous update operation.
@param info The AppUpdateInfo containing information needed for an update.
@param options The AppUpdateOptions specifying the update flow type.
@param android_activity An Android Activity, which can be obtained from
ANativeActivity's "clazz" field.
@return APP_UPDATE_NO_ERROR if the request started successfully, or an error
if not.
```

<a id="sym-649632"></a>

## AppUpdateManager_requestCompleteUpdate

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 201 · prototype

```
AppUpdateErrorCode AppUpdateManager_requestCompleteUpdate()
```

Комментарий исходника

```
Asynchronously requests to complete a flexible in-app update flow that was
started via AppUpdateManager_requestStartUpdate().
This function can be called after the update reaches the
APP_UPDATE_DOWNLOADED status.
After calling this function the system installer will close the app,
perform the update, and then restart the app at the updated version.
@return APP_UPDATE_NO_ERROR if the update completion request started
successfully, or an error if not.
```

<a id="sym-649633"></a>

## AppUpdateManager_getInfo

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 211 · prototype

```
AppUpdateErrorCode AppUpdateManager_getInfo(AppUpdateInfo ** out_info)
```

Комментарий исходника

```
Gets the result of an ongoing or completed call to
AppUpdateManager_requestInfo(), AppUpdateManager_requestStartUpdate(), or
AppUpdateManager_requestCompleteUpdate(). This function doesn't make JNI
calls and can be called every frame to monitor progress.
@param out_info An out parameter for receiving the result.
@return APP_UPDATE_NO_ERROR if the request is ongoing or successful, or an
error indicating why in-app update may not currently be possible.
@see AppUpdateInfo_destroy
```

<a id="sym-649634"></a>

## AppUpdateInfo_destroy

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 217 · prototype

```
void AppUpdateInfo_destroy(AppUpdateInfo * info)
```

Комментарий исходника

```
Releases the specified AppUpdateInfo and any references it holds. Except for
rare cases, this function doesn't make JNI calls and can be called every
frame.
@param info The AppUpdateInfo to free.
```

<a id="sym-649635"></a>

## AppUpdateInfo_getAvailableVersionCode

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 222 · prototype

```
uint32_t AppUpdateInfo_getAvailableVersionCode(AppUpdateInfo * info)
```

Комментарий исходника

```
Returns the latest available version code for the specified AppUpdateInfo.
@param info The AppUpdateInfo for which to get available version code.
@return The available version code for the update, or 0 if unknown.
```

<a id="sym-649636"></a>

## AppUpdateInfo_getAvailability

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 227 · prototype

```
AppUpdateAvailability AppUpdateInfo_getAvailability(AppUpdateInfo * info)
```

Комментарий исходника

```
Returns the update availability for the specified AppUpdateInfo.
@param info The AppUpdateInfo for which to get update availability.
@return The update availability, for example APP_UPDATE_AVAILABLE.
```

<a id="sym-649637"></a>

## AppUpdateInfo_getStatus

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 232 · prototype

```
AppUpdateStatus AppUpdateInfo_getStatus(AppUpdateInfo * info)
```

Комментарий исходника

```
Returns the update status for the specified AppUpdateInfo.
@param info The AppUpdateInfo for which to get update status.
@return The update status, for example APP_UPDATE_REQUEST_INFO_PENDING.
```

<a id="sym-649638"></a>

## AppUpdateInfo_getClientVersionStalenessDays

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 239 · prototype

```
int32_t AppUpdateInfo_getClientVersionStalenessDays(AppUpdateInfo * info)
```

Комментарий исходника

```
Returns the number of days that the Google Play Store app on the user's
device has known about an available update.
@param info The AppUpdateInfo for which to get client version staleness.
@return The number of days an app update has been available, or -1 if
unknown or unavailable.
```

<a id="sym-649639"></a>

## AppUpdateInfo_getPriority

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 245 · prototype

```
int32_t AppUpdateInfo_getPriority(AppUpdateInfo * info)
```

Комментарий исходника

```
Returns the priority for this update, as defined by the developer in the
Google Play Developer API.
@param info The AppUpdateInfo for which to get update priority.
@return The update priority, or 0 if unknown or unavailable.
```

<a id="sym-649640"></a>

## AppUpdateInfo_getBytesDownloaded

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 251 · prototype

```
uint64_t AppUpdateInfo_getBytesDownloaded(AppUpdateInfo * info)
```

Комментарий исходника

```
Returns the total number in bytes already downloaded for the specified
AppUpdateInfo.
@param info The AppUpdateInfo for which to get bytes downloaded.
@return The total number of bytes already downloaded.
```

<a id="sym-649641"></a>

## AppUpdateInfo_getTotalBytesToDownload

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 256 · prototype

```
uint64_t AppUpdateInfo_getTotalBytesToDownload(AppUpdateInfo * info)
```

Комментарий исходника

```
Returns the total bytes to download for the specified AppUpdateInfo.
@param info The AppUpdateInfo for which to get the total bytes to download.
@return The total size in bytes for the update, or 0 if unknown.
```

<a id="sym-649642"></a>

## AppUpdateInfo_isUpdateTypeAllowed

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 266 · prototype

```
bool AppUpdateInfo_isUpdateTypeAllowed(AppUpdateInfo * info,AppUpdateOptions * options)
```

Комментарий исходника

```
Returns whether an update is allowed for the specified AppUpdateInfo and
AppUpdateOptions. This function's result can be checked prior to calling
AppUpdateManager_requestStartUpdate().
@param info An AppUpdateInfo to check for whether an update is allowed.
@param options The AppUpdateOptions specifying the update flow type.
@return True if the specified update options are allowed, or false if either
the update isn't allowed or if there is an error, for example due to invalid
parameters.
```

<a id="sym-649643"></a>

## AppUpdateOptions_createOptions

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 275 · prototype

```
AppUpdateErrorCode AppUpdateOptions_createOptions(AppUpdateType type,AppUpdateOptions ** out_options)
```

Комментарий исходника

```
Creates a new AppUpdateOptions with the specified AppUpdateType.
@param type The AppUpdateType specifying the update flow type.
@param out_options An out parameter to store the created AppUpdateOptions.
@return APP_UPDATE_NO_ERROR if an AppUpdateOptions is created successfully,
or an error if not.
@see AppUpdateOptions_destroy
```

<a id="sym-649644"></a>

## AppUpdateOptions_destroy

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 280 · prototype

```
void AppUpdateOptions_destroy(AppUpdateOptions * options)
```

Комментарий исходника

```
Releases the specified AppUpdateOptions and any references it holds.
@param options The AppUpdateOptions to free.
```

<a id="sym-649645"></a>

## AppUpdateOptions_getAppUpdateType

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 285 · prototype

```
AppUpdateType AppUpdateOptions_getAppUpdateType(AppUpdateOptions * options)
```

Комментарий исходника

```
Returns the update type for the specified AppUpdateOptions.
@param options The AppUpdateOptions for which to get the update type.
@return The type of app update flow.
```

<a id="sym-649646"></a>

## AppUpdateOptions_isAssetPackDeletionAllowed

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 293 · prototype

```
bool AppUpdateOptions_isAssetPackDeletionAllowed(AppUpdateOptions * options)
```

Комментарий исходника

```
Returns whether the app installer should be allowed to delete some asset
packs from the app's storage before attempting to update the app, for
example if disk space is limited.
@param options The AppUpdateOptions specifying the update flow type.
@return Bool indicating whether the app installer should be allowed to
delete asset packs (if necessary) during an app update.
```

<a id="sym-649647"></a>

## AppUpdateOptions_setAssetPackDeletionAllowed

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/app_update.h, строка 302 · prototype

```
AppUpdateErrorCode AppUpdateOptions_setAssetPackDeletionAllowed(AppUpdateOptions * options,bool allow)
```

Комментарий исходника

```
Indicates whether the app installer is allowed to delete existing asset
packs while updating the app, for example if disk space is limited.
@param options The AppUpdateOptions on which to configure this setting.
@param allow Boolean indicating whether the app installer is allowed to
delete asset packs (if necessary) during an app update.
@return APP_UPDATE_NO_ERROR if the value is set successfully, or an error if
not.
```

<a id="sym-649648"></a>

## AssetPackManager_init

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/asset_pack.h, строка 226 · prototype

```
AssetPackErrorCode AssetPackManager_init(JavaVM * jvm,jobject android_context)
```

Комментарий исходника

```
Initialize the Asset Pack API, making the other functions available to call.

In case of failure the Asset Pack API is unavailable, and there will be an
error in logcat. The most common reason for failure is that the PlayCore AAR
is missing or some of its classes/methods weren't retained by ProGuard.
@param jvm The app's single JavaVM, for example  from ANativeActivity's "vm"
field.
@param android_context An Android Context, for example  from
ANativeActivity's "clazz" field.
@return ASSET_PACK_NO_ERROR if initialization succeeded.
@see AssetPackManager_destroy
```

<a id="sym-649649"></a>

## AssetPackManager_destroy

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/asset_pack.h, строка 230 · prototype

```
void AssetPackManager_destroy()
```

Комментарий исходника

```
Frees up memory allocated for the Asset Pack API. Does nothing if
AssetPackManager_init() hasn't been called.
```

<a id="sym-649650"></a>

## AssetPackManager_onResume

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/asset_pack.h, строка 235 · prototype

```
AssetPackErrorCode AssetPackManager_onResume()
```

Комментарий исходника

```
Registers an internal state update listener. Must be called in
ANativeActivity ANativeActivityCallbacks's onResume, or equivalent.
@return ASSET_PACK_NO_ERROR if the call succeeded, or an error if not.
```

<a id="sym-649651"></a>

## AssetPackManager_onPause

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/asset_pack.h, строка 240 · prototype

```
AssetPackErrorCode AssetPackManager_onPause()
```

Комментарий исходника

```
Deregisters an internal state update listener. Must be called in
ANativeActivity ANativeActivityCallbacks's onPause, or equivalent.
@return ASSET_PACK_NO_ERROR if the call succeeded, or an error if not.
```

<a id="sym-649652"></a>

## AssetPackManager_requestInfo

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/asset_pack.h, строка 247 · prototype

```
AssetPackErrorCode AssetPackManager_requestInfo(const char ** asset_packs,size_t num_asset_packs)
```

Комментарий исходника

```
Asynchronously requests download info about the specified asset packs. Use
AssetPackManager_getDownloadState() to monitor progress and get the result.
@param asset_packs An array of asset pack names.
@param num_asset_packs The length of the asset_packs array.
@return ASSET_PACK_NO_ERROR if the request started successfully.
```

<a id="sym-649653"></a>

## AssetPackManager_requestDownload

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/asset_pack.h, строка 256 · prototype

```
AssetPackErrorCode AssetPackManager_requestDownload(const char ** asset_packs,size_t num_asset_packs)
```

Комментарий исходника

```
Asynchronously requests to start downloading the specified asset packs.
Use AssetPackManager_getDownloadState() to monitor download progress.
This request will fail if the app isn't in the foreground.
@param asset_packs An array of asset pack names.
@param num_asset_packs The length of the asset_packs array.
@return ASSET_PACK_NO_ERROR if the request started successfully.
```

<a id="sym-649654"></a>

## AssetPackManager_cancelDownload

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/asset_pack.h, строка 268 · prototype

```
AssetPackErrorCode AssetPackManager_cancelDownload(const char ** asset_packs,size_t num_asset_packs)
```

Комментарий исходника

```
Cancels downloading the specified asset packs.

Note: Only active downloads will be canceled. Asset packs with a status of
ASSET_PACK_DOWNLOAD_COMPLETED or ASSET_PACK_NOT_INSTALLED are unaffected by
this method.
@param asset_packs An array of asset pack names.
@param num_asset_packs The length of the asset_packs array.
@return Always ASSET_PACK_NO_ERROR, except in the case of an invalid call
such as ASSET_PACK_INITIALIZATION_NEEDED or ASSET_PACK_INVALID_REQUEST.
```

<a id="sym-649655"></a>

## AssetPackManager_requestRemoval

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/asset_pack.h, строка 282 · prototype

```
AssetPackErrorCode AssetPackManager_requestRemoval(const char * name)
```

Комментарий исходника

```
Asynchronously requests to delete the specified asset pack from internal
storage. Use AssetPackManager_getDownloadState() to check deletion progress.

Use this function to delete asset packs instead of deleting the files
manually. This ensures that the asset pack won't be re-downloaded during an
app update.

If the asset pack is currently being downloaded or installed, this function
won't cancel that operation.
@param name An asset pack name.
@return ASSET_PACK_NO_ERROR if the request started successfully.
```

<a id="sym-649656"></a>

## AssetPackManager_getDownloadState

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/asset_pack.h, строка 298 · prototype

```
AssetPackErrorCode AssetPackManager_getDownloadState(const char * name,AssetPackDownloadState ** out_state)
```

Комментарий исходника

```
Gets the download state of the specified asset pack.

The last known error code is returned directly, whereas other state can be
obtained via the AssetPackDownloadState out parameter by using functions
such as AssetPackDownloadState_getStatus().

This function can be used to monitor progress or get the final result of a
call to AssetPackManager_requestInfo(), AssetPackManager_requestDownload(),
or AssetPackManager_requestRemoval(). This method does not make any JNI
calls and can be called every frame.
@param name An asset pack name.
@param out_state An out parameter for receiving the result.
@return ASSET_PACK_NO_ERROR if the request started successfully.
@see AssetPackDownloadState_destroy
```

<a id="sym-649657"></a>

## AssetPackDownloadState_destroy

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/asset_pack.h, строка 303 · prototype

```
void AssetPackDownloadState_destroy(AssetPackDownloadState * state)
```

Комментарий исходника

```
Releases the specified AssetPackDownloadState and any references it holds.
@param state The state to free.
```

<a id="sym-649658"></a>

## AssetPackDownloadState_getStatus

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/asset_pack.h, строка 308 · prototype

```
AssetPackDownloadStatus AssetPackDownloadState_getStatus(AssetPackDownloadState * state)
```

Комментарий исходника

```
Gets the AssetPackDownloadStatus for the specified AssetPackDownloadState.
@param state The state for which to get status.
@return The AssetPackDownloadStatus.
```

<a id="sym-649659"></a>

## AssetPackDownloadState_getBytesDownloaded

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/asset_pack.h, строка 315 · prototype

```
uint64_t AssetPackDownloadState_getBytesDownloaded(AssetPackDownloadState * state)
```

Комментарий исходника

```
Gets the total number of bytes already downloaded for the asset pack
associated with the specified AssetPackDownloadState.
@param state The state for which to get bytes downloaded.
@return The total number of bytes already downloaded.
```

<a id="sym-649660"></a>

## AssetPackDownloadState_getTotalBytesToDownload

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/asset_pack.h, строка 322 · prototype

```
uint64_t AssetPackDownloadState_getTotalBytesToDownload(AssetPackDownloadState * state)
```

Комментарий исходника

```
Gets the total size in bytes for the asset pack associated with the
specified AssetPackDownloadState.
@param state The state for which to get total bytes to download.
@return The total size in bytes for the asset pack.
```

<a id="sym-649661"></a>

## AssetPackManager_showCellularDataConfirmation

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/asset_pack.h, строка 344 · prototype

```
AssetPackErrorCode AssetPackManager_showCellularDataConfirmation(jobject android_activity)
```

Реализация для этой записи пока не установлена.

<a id="sym-649662"></a>

## AssetPackManager_getShowCellularDataConfirmationStatus

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/asset_pack.h, строка 357 · prototype

```
AssetPackErrorCode AssetPackManager_getShowCellularDataConfirmationStatus(ShowCellularDataConfirmationStatus * out_status)
```

Реализация для этой записи пока не установлена.

<a id="sym-649663"></a>

## AssetPackManager_showConfirmationDialog

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/asset_pack.h, строка 384 · prototype

```
AssetPackErrorCode AssetPackManager_showConfirmationDialog(jobject android_activity)
```

Комментарий исходника

```
Shows a confirmation dialog to start all asset pack downloads that are
currently in either the ASSET_PACK_REQUIRES_USER_CONFIRMATION state or the
ASSET_PACK_WAITING_FOR_WIFI state.

The status of an asset pack is set to ASSET_PACK_REQUIRES_USER_CONFIRMATION
if the download cannot proceed without user consent. By showing this dialog,
your app can ask the user for consent to download the asset pack from
Google Play. If the app has not been installed by Play, an update may be
triggered to ensure that a valid version is installed. This will cause the
app to restart and all asset requests to be cancelled. These assets should
be requested again after the app restarts.

The status of an asset pack is set to ASSET_PACK_WAITING_FOR_WIFI if the
user is currently not on a Wi-Fi connection and the asset pack is large or
the user has set their download preference in the Play Store to only
download apps over Wi-Fi. By showing this dialog, your app can ask the user
if they accept downloading the asset pack over cellular data instead of
waiting for Wi-Fi.

@param android_activity An Android Activity, for example from
ANativeActivity's "clazz" field.
@return ASSET_PACK_NO_ERROR if the dialog is shown. Call
AssetPackManager_getShowConfirmationDialogStatus() to get the dialog
result.
```

<a id="sym-649664"></a>

## AssetPackManager_getShowConfirmationDialogStatus

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/asset_pack.h, строка 393 · prototype

```
AssetPackErrorCode AssetPackManager_getShowConfirmationDialogStatus(ShowConfirmationDialogStatus * out_status)
```

Комментарий исходника

```
Gets the status of AssetPackManager_showConfirmationDialog() requests.

This function does not make any JNI calls and can be called every frame.
@param out_status An out parameter for receiving the result.
@return An AssetPackErrorCode, which if not ASSET_PACK_NO_ERROR indicates
that the out parameter should not be used.
```

<a id="sym-649665"></a>

## AssetPackManager_getAssetPackLocation

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/asset_pack.h, строка 403 · prototype

```
AssetPackErrorCode AssetPackManager_getAssetPackLocation(const char * name,AssetPackLocation ** out_location)
```

Комментарий исходника

```
Obtains an AssetPackLocation for the specified asset pack that can be used
to query how and where the asset pack's assets are stored on the device.
@param name An asset pack name.
@param out_location An out parameter for receiving the result.
@return An AssetPackErrorCode, which if not ASSET_PACK_NO_ERROR indicates
that the out parameter shouldn't be used.
@see AssetPackLocation_destroy
```

<a id="sym-649666"></a>

## AssetPackLocation_destroy

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/asset_pack.h, строка 408 · prototype

```
void AssetPackLocation_destroy(AssetPackLocation * location)
```

Комментарий исходника

```
Releases the specified AssetPackLocation and any references it holds.
@param location The location to free.
```

<a id="sym-649667"></a>

## AssetPackLocation_getStorageMethod

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/asset_pack.h, строка 413 · prototype

```
AssetPackStorageMethod AssetPackLocation_getStorageMethod(AssetPackLocation * location)
```

Комментарий исходника

```
Gets the AssetPackStorageMethod for the specified asset pack.
@param location The location for which to get a storage method.
@return The AssetPackStorageMethod for the specified asset pack.
```

<a id="sym-649668"></a>

## AssetPackLocation_getAssetsPath

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/asset_pack.h, строка 425 · prototype

```
const char * AssetPackLocation_getAssetsPath(AssetPackLocation * location)
```

Комментарий исходника

```
Gets a file path to the directory containing the asset pack's unpackaged
assets. The files found in this path should not be modified.

The string returned here is owned by the AssetPackManager implementation and
will be freed by calling AssetPackLocation_destroy().
@param location The location from which to obtain the assets path.
@return A file path to the directory containing the asset pack's unpackaged
assets, provided that the asset pack's storage method is
ASSET_PACK_STORAGE_FILES. Otherwise, returns a null pointer.
```

<a id="sym-649669"></a>

## IntegrityManager_init

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 337 · prototype

```
IntegrityErrorCode IntegrityManager_init(JavaVM * jvm,jobject android_context)
```

Комментарий исходника

```
Initialize the Play Integrity API, making the other functions available to
call.

In case of failure the Play Integrity API is unavailable, and there will be
an error in logcat. The most common reason for failure is that the PlayCore
AAR is missing or some of its classes/methods weren't retained by ProGuard.
@param jvm The app's single JavaVM, for example  from ANativeActivity's "vm"
field.
@param android_context An Android Context, for example  from
ANativeActivity's "clazz" field.
@return INTEGRITY_NO_ERROR if initialization succeeded, or an error if
failed.
@see IntegrityManager_destroy
```

<a id="sym-649670"></a>

## IntegrityManager_destroy

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 341 · prototype

```
void IntegrityManager_destroy()
```

Комментарий исходника

```
Frees up memory allocated for the Integrity API. Does nothing if
IntegrityManager_init() hasn't been called.
```

<a id="sym-649671"></a>

## IntegrityManager_requestIntegrityToken

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 356 · prototype

```
IntegrityErrorCode IntegrityManager_requestIntegrityToken(IntegrityTokenRequest * request,IntegrityTokenResponse ** out_response)
```

Комментарий исходника

```
Starts an asynchronous operation to obtain a Play Integrity API token.

For an ongoing asynchronous operation, use
IntegrityTokenResponse_getStatus() to poll for the status of the
IntegrityTokenResponse. When the status reaches
INTEGRITY_RESPONSE_COMPLETED with INTEGRITY_NO_ERROR, use
IntegrityTokenResponse_getToken() to acquire the resulting token.

@param request The request containing the nonce.
@param out_response An out parameter for receiving the result.
@return INTEGRITY_NO_ERROR if the request started successfully,
corresponding error if failed.
@see IntegrityTokenResponse_destroy
```

<a id="sym-649672"></a>

## IntegrityTokenResponse_getStatus

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 371 · prototype

```
IntegrityErrorCode IntegrityTokenResponse_getStatus(IntegrityTokenResponse * response,IntegrityResponseStatus * out_status)
```

Комментарий исходника

```
Gets the status of an ongoing IntegrityManager_requestIntegrityToken()
asynchronous operation.

This function can be used to poll for the completion of a call to
IntegrityManager_requestIntegrityToken(). This function does not make any
JNI calls and can be called every frame.

@param response The IntegrityTokenResponse for which to get status.
@param out_status An out parameter for receiving the
IntegrityResponseStatus.
@return An IntegrityErrorCode indicating the error associated with the given
IntegrityTokenResponse.
```

<a id="sym-649673"></a>

## IntegrityTokenResponse_getToken

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 405 · prototype

```
const char * IntegrityTokenResponse_getToken(IntegrityTokenResponse * response)
```

Комментарий исходника

```
Gets the token retrieved by a successful
IntegrityManager_requestIntegrityToken() asynchronous operation, returns
null pointer otherwise.

<p>The JSON payload is signed and encrypted as a nested JWT, that is <a
href="https://tools.ietf.org/html/rfc7516">JWE</a> of <a
href="https://tools.ietf.org/html/rfc7515">JWS</a>.

<p>JWE uses <a
href="https://tools.ietf.org/html/rfc7518#section-4.4">A256KW</a> as a key
wrapping algorithm and <a
href="https://tools.ietf.org/html/rfc7518#section-5.3">A256GCM</a> as a
content encryption algorithm. JWS uses <a
href="https://tools.ietf.org/html/rfc7518#section-3.4">ES256</a> as a
signing algorithm.

<p>All decryption and verification should be done within a secure server
environment. Do not decrypt or verify the received token from within the
client app. In particular, never expose any decryption keys to the client
app.

<p>See
https://developer.android.com/google/play/integrity/verdict#token-format.

The string returned here is owned by the API, and the pointer will be valid
until the corresponding IntegrityTokenResponse is freed by calling
IntegrityTokenResponse_destroy().
@param response The IntegrityTokenResponse specifying the asynchronous
operation.
@return A token which contains the response for the integrity related
enquiries.
```

<a id="sym-649674"></a>

## IntegrityTokenRequest_create

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 412 · prototype

```
IntegrityErrorCode IntegrityTokenRequest_create(IntegrityTokenRequest ** out_request)
```

Комментарий исходника

```
Creates a new IntegrityTokenRequest opaque struct.
@param out_request An out parameter for receiving the result.
@return An IntegrityErrorCode, which if not INTEGRITY_NO_ERROR indicates
that the out parameter shouldn't be used.
@see IntegrityTokenRequest_destroy
```

<a id="sym-649675"></a>

## IntegrityTokenRequest_setNonce

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 426 · prototype

```
IntegrityErrorCode IntegrityTokenRequest_setNonce(IntegrityTokenRequest * request,const char * nonce)
```

Комментарий исходника

```
Sets the nonce in an IntegrityTokenRequest with a given string.

<p>It must be base64 encoded in web-safe no-wrap form.

<p>See https://developer.android.com/google/play/integrity/verdict#nonce
for details about the nonce requirements and recommendations.

@param request The IntegrityTokenRequest for which to set token.
@param nonce The nonce for the request.
@return An IntegrityErrorCode, which if not INTEGRITY_NO_ERROR indicates
that this operation has failed.
```

<a id="sym-649676"></a>

## IntegrityTokenRequest_setCloudProjectNumber

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 450 · prototype

```
IntegrityErrorCode IntegrityTokenRequest_setCloudProjectNumber(IntegrityTokenRequest * request,int64_t cloudProjectNumber)
```

Комментарий исходника

```
Sets the cloud project number to link to the integrity token.

<p>This field is required for <a
href="https://developer.android.com/google/play/integrity/setup#apps-exclusively-distributed-outside-google-play">
apps exclusively distributed outside of Google Play</a> and <a
href="https://developer.android.com/google/play/integrity/setup#sdks">SDKs</a>.
For apps distributed on Google Play, the cloud project number is configured
in the Play Console and need not be set on the request.

<p>Cloud project number can be found in Project info in your Google Cloud
Console for the cloud project where Play Integrity API is enabled.

<p>Calls to <a
href="https://developer.android.com/google/play/integrity/verdict#decrypt-verify-google-servers">
decrypt the token on Google's server</a> must be authenticated using the
cloud account that was linked to the token in this request.

@param request The IntegrityTokenRequest to set cloudProjectNumber.
@param cloudProjectNumber The cloudProjectNumber for the request.
@return An IntegrityErrorCode, which if not INTEGRITY_NO_ERROR indicates
that this operation has failed.
```

<a id="sym-649677"></a>

## IntegrityTokenResponse_showDialog

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 463 · prototype

```
IntegrityErrorCode IntegrityTokenResponse_showDialog(IntegrityTokenResponse * token_response,jobject android_activity,int type_code)
```

Комментарий исходника

```
Displays a dialog to the user. This method can only be called once per
Integrity API response.
@param token_response The IntegrityTokenResponse for which to show the
dialog.
@param android_activity The Android Activity to show the dialog on.
@param type_code determines which Integrity Dialog type should be shown. See
https://developer.android.com/google/play/integrity/reference/com/google/android/play/core/integrity/model/IntegrityDialogTypeCode
for the supported types.
@return A IntegrityErrorCode representing the result of the operation.
@see IntegrityTokenResponse_getDialogResponseCode
```

<a id="sym-649678"></a>

## IntegrityTokenResponse_getDialogResponseCode

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 476 · prototype

```
IntegrityErrorCode IntegrityTokenResponse_getDialogResponseCode(IntegrityTokenResponse * token_response,IntegrityDialogResponseCode * out_response_code)
```

Комментарий исходника

```
Gets the response code for the dialog shown by
IntegrityTokenResponse_showDialog.
@param token_response The IntegrityTokenResponse for which to get status.
@param out_response_code An out parameter for receiving the
IntegrityDialogResponseCode. This is set if the call to
IntegrityTokenResponse_showDialog was successful.
@return INTEGRITY_NO_ERROR if IntegrityTokenResponse_showDialog was
successful; any other value indicates an error that has occurred while
requesting the dialog response code.
```

<a id="sym-649679"></a>

## IntegrityTokenRequest_destroy

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 482 · prototype

```
void IntegrityTokenRequest_destroy(IntegrityTokenRequest * request)
```

Комментарий исходника

```
Releases the specified IntegrityTokenRequest and any references it holds.
@param request The request to free.
```

<a id="sym-649680"></a>

## IntegrityTokenResponse_destroy

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 486 · prototype

```
void IntegrityTokenResponse_destroy(IntegrityTokenResponse * response)
```

Комментарий исходника

```
Releases the specified IntegrityTokenResponse and any references it holds.
@param response The response to free.
```

<a id="sym-649681"></a>

## PrepareIntegrityTokenRequest_create

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 494 · prototype

```
StandardIntegrityErrorCode PrepareIntegrityTokenRequest_create(PrepareIntegrityTokenRequest ** out_request)
```

Комментарий исходника

```
Creates a new PrepareIntegrityTokenRequest opaque struct.
@param out_request An out parameter for receiving the result.
@return STANDARD_INTEGRITY_NO_ERROR if initialized successfully; any other
value indicates that an error has occurred and the out parameter shouldn't
be used.
@see PrepareIntegrityTokenRequest_destroy
```

<a id="sym-649682"></a>

## PrepareIntegrityTokenRequest_setCloudProjectNumber

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 505 · prototype

```
StandardIntegrityErrorCode PrepareIntegrityTokenRequest_setCloudProjectNumber(PrepareIntegrityTokenRequest * request,int64_t cloud_project_number)
```

Комментарий исходника

```
Sets the given cloud project number in PrepareIntegrityTokenRequest.
This method should be called after initialising the request via
PrepareIntegrityTokenRequest_create method.
@param request A PrepareIntegrityTokenRequest for which to set the cloud
project number.
@param cloud_project_number The cloud project number.
@return STANDARD_INTEGRITY_NO_ERROR on success; any other
value indicates that an error has occurred due to invalid arguments.
```

<a id="sym-649683"></a>

## PrepareIntegrityTokenRequest_destroy

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 511 · prototype

```
void PrepareIntegrityTokenRequest_destroy(PrepareIntegrityTokenRequest * request)
```

Комментарий исходника

```
Releases the specified PrepareIntegrityTokenRequest and any references it
holds.
@param request A PrepareIntegrityTokenRequest to free.
```

<a id="sym-649684"></a>

## StandardIntegrityManager_init

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 528 · prototype

```
StandardIntegrityErrorCode StandardIntegrityManager_init(JavaVM * jvm,jobject android_context)
```

Комментарий исходника

```
Initialize the Standard Integrity Manager, making the other methods
available to call.

In case of failure, the Standard Integrity API is unavailable, and there
will be an error in logcat. The most common reason for failure is that the
PlayCore AAR is missing or some of its classes/methods weren't retained by
ProGuard.
@param jvm The app's single JavaVM. For example, from ANativeActivity's "vm"
field.
@param android_context An Android Context. For example, from
ANativeActivity's "clazz" field.
@return STANDARD_INTEGRITY_NO_ERROR if initialization succeeded, or an error
on failure.
@see StandardIntegrityManager_destroy
```

<a id="sym-649685"></a>

## StandardIntegrityManager_prepareIntegrityToken

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 545 · prototype

```
StandardIntegrityErrorCode StandardIntegrityManager_prepareIntegrityToken(PrepareIntegrityTokenRequest * request,StandardIntegrityTokenProvider ** out_provider)
```

Комментарий исходника

```
Asynchronously prepares the integrity token and makes it available for
requesting via StandardIntegrityTokenProvider. This method can be called
from time to time to refresh the resulting StandardIntegrityTokenProvider.
Note that this API makes a call to Google servers and hence
requires a network connection.

Note that the API is in beta mode.

@param request The request containing the cloud project number.
@param out_provider An out parameter for receiving the token provider.
@return STANDARD_INTEGRITY_NO_ERROR if request started successfully; any
other value indicates that an error has occurred and the out parameter
shouldn't be used.
@see StandardIntegrityTokenProvider_destroy
```

<a id="sym-649686"></a>

## StandardIntegrityManager_destroy

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 551 · prototype

```
void StandardIntegrityManager_destroy()
```

Комментарий исходника

```
Frees up memory allocated for the Standard Integrity Manager. Does nothing
if StandardIntegrityManager_init() hasn't been called.
```

<a id="sym-649687"></a>

## StandardIntegrityTokenRequest_create

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 559 · prototype

```
StandardIntegrityErrorCode StandardIntegrityTokenRequest_create(StandardIntegrityTokenRequest ** out_request)
```

Комментарий исходника

```
Creates a new StandardIntegrityTokenRequest opaque struct.
@param out_request An out parameter for receiving the result.
@return STANDARD_INTEGRITY_NO_ERROR if initialized successfully; any other
value indicates that an error has occurred and the out parameter shouldn't
be used.
@see StandardIntegrityTokenRequest_destroy
```

<a id="sym-649688"></a>

## StandardIntegrityTokenRequest_setRequestHash

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 570 · prototype

```
StandardIntegrityErrorCode StandardIntegrityTokenRequest_setRequestHash(StandardIntegrityTokenRequest * request,const char * request_hash)
```

Комментарий исходника

```
Sets a request hash in a StandardIntegrityTokenRequest; the integrity token
will be bound to this request hash. It is recommended but not required.
@param request The StandardIntegrityTokenRequest for which to set the
request hash.
@param request_hash A request hash to bind the integrity token to.
string.
@return STANDARD_INTEGRITY_NO_ERROR on success; any other
value indicates that an error has occurred due to invalid arguments.
```

<a id="sym-649689"></a>

## StandardIntegrityTokenRequest_setVerdictOptOut

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 584 · prototype

```
StandardIntegrityErrorCode StandardIntegrityTokenRequest_setVerdictOptOut(StandardIntegrityTokenRequest * request,std::set<int> verdict_opt_out)
```

Комментарий исходника

```
Sets a set of verdicts that should be opted out when requesting the token.
Any verdicts specified here will be unevaluated.
@param request The StandardIntegrityTokenRequest for which to set the
verdict opt out.
@param verdict_opt_out A set of integrity token verdicts that should be
opted-out. See
https://developer.android.com/google/play/integrity/reference/com/google/android/play/core/integrity/model/StandardIntegrityVerdictOptOut.html
for more information about the supported codes for opting out from verdicts.
set<int>.
@return STANDARD_INTEGRITY_NO_ERROR on success; any other
value indicates that an error has occurred due to invalid arguments.
```

<a id="sym-649690"></a>

## StandardIntegrityTokenRequest_destroy

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 590 · prototype

```
void StandardIntegrityTokenRequest_destroy(StandardIntegrityTokenRequest * request)
```

Комментарий исходника

```
Releases the specified StandardIntegrityTokenRequest and any references it
holds.
@param request A StandardIntegrityTokenRequest to free.
```

<a id="sym-649691"></a>

## StandardIntegrityTokenProvider_getStatus

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 601 · prototype

```
StandardIntegrityErrorCode StandardIntegrityTokenProvider_getStatus(StandardIntegrityTokenProvider * provider,IntegrityResponseStatus * out_status)
```

Комментарий исходника

```
Gets the status of an ongoing
StandardIntegrityManager_prepareIntegrityToken() asynchronous operation.
@param provider The StandardIntegrityTokenProvider for which to get status.
@param out_status An out parameter for receiving the
IntegrityResponseStatus.
@return STANDARD_INTEGRITY_NO_ERROR if the request is successful or in
progress; any other value indicates an error that has occurred while
requesting token provider.
```

<a id="sym-649692"></a>

## StandardIntegrityTokenProvider_request

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 619 · prototype

```
StandardIntegrityErrorCode StandardIntegrityTokenProvider_request(StandardIntegrityTokenProvider * provider,StandardIntegrityTokenRequest * request,StandardIntegrityToken ** out_token)
```

Комментарий исходника

```
Asynchronously generates and returns a token for integrity-related
enquiries. This must be called after
StandardIntegrityManager_prepareIntegrityToken completes.

Note that the API is in beta mode.

@param provider A StandardIntegrityTokenProvider used to request token.
@param request A StandardIntegrityTokenRequest containing an optional
request hash.
@param out_token An out parameter for receiving the result.
@return STANDARD_INTEGRITY_NO_ERROR if the token request was initiated
successfully; any other value indicates that an error has occurred and the
out parameter shouldn't be used.
@see StandardIntegrityToken_destroy
```

<a id="sym-649693"></a>

## StandardIntegrityTokenProvider_destroy

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 626 · prototype

```
void StandardIntegrityTokenProvider_destroy(StandardIntegrityTokenProvider * provider)
```

Комментарий исходника

```
Releases the specified StandardIntegrityTokenProvider and any references it
holds.
@param provider The provider object to free.
```

<a id="sym-649694"></a>

## StandardIntegrityToken_getStatus

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 637 · prototype

```
StandardIntegrityErrorCode StandardIntegrityToken_getStatus(StandardIntegrityToken * token,IntegrityResponseStatus * out_status)
```

Комментарий исходника

```
Gets the status of an ongoing StandardIntegrityTokenProvider_request
asynchronous operation.
@param token The StandardIntegrityToken for which to get status.
@param out_status An out parameter for receiving the
IntegrityResponseStatus.
@return STANDARD_INTEGRITY_NO_ERROR if the request is successful or in
progress; any other value indicates an error that has occurred while
requesting token.
```

<a id="sym-649695"></a>

## StandardIntegrityToken_getToken

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 648 · prototype

```
const char * StandardIntegrityToken_getToken(StandardIntegrityToken * token)
```

Комментарий исходника

```
Gets the token retrieved by a completed
StandardIntegrityTokenProvider_request asynchronous operation, returns null
pointer otherwise. The string returned here is owned by the API, and the
pointer will be valid until the corresponding StandardIntegrityToken is
freed by calling StandardIntegrityToken_destroy.
@param token A StandardIntegrityToken response to retrieve token from.
@return A token which contains the response for the integrity related
enquiries.
```

<a id="sym-649696"></a>

## StandardIntegrityToken_showDialog

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 660 · prototype

```
StandardIntegrityErrorCode StandardIntegrityToken_showDialog(StandardIntegrityToken * token,jobject android_activity,int typeCode)
```

Комментарий исходника

```
Displays a dialog to the user. This method can only be called once per
Integrity API response.
@param token The StandardIntegrityToken for which to show the dialog.
@param android_activity The Android Activity to show the dialog on.
@param typeCode determines which Integrity Dialog type should be shown. See
https://developer.android.com/google/play/integrity/reference/com/google/android/play/core/integrity/model/IntegrityDialogTypeCode
for the supported types.
@return A StandardIntegrityErrorCode representing the result of the
operation.
@see StandardIntegrityToken_getDialogResponseCode
```

<a id="sym-649697"></a>

## StandardIntegrityToken_getDialogResponseCode

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 672 · prototype

```
StandardIntegrityErrorCode StandardIntegrityToken_getDialogResponseCode(StandardIntegrityToken * token,IntegrityDialogResponseCode * out_response_code)
```

Комментарий исходника

```
Gets the response code for the dialog shown by
StandardIntegrityToken_showDialog.
@param token The StandardIntegrityToken for which to get status.
@param out_response_code An out parameter for receiving the
IntegrityDialogResponseCode. This is set if the call to
StandardIntegrityToken_showDialog was successful.
@return STANDARD_INTEGRITY_NO_ERROR if StandardIntegrityToken_showDialog was
successful; any other value indicates an error that has occurred while
requesting the dialog response code.
```

<a id="sym-649698"></a>

## StandardIntegrityToken_destroy

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/integrity.h, строка 678 · prototype

```
void StandardIntegrityToken_destroy(StandardIntegrityToken * token)
```

Комментарий исходника

```
Releases the specified StandardIntegrityToken and any references it holds.
@param token A StandardIntegrityToken response to free.
```

<a id="sym-649699"></a>

## ReviewManager_init

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/review.h, строка 82 · prototype

```
ReviewErrorCode ReviewManager_init(JavaVM * jvm,jobject android_context)
```

Комментарий исходника

```
Initialize the in-app review API, making the other functions available to
call.
@param jvm The app's single JavaVM, for example from ANativeActivity's "vm"
field.
@param android_context An Android Context, for example from
ANativeActivity's "clazz" field.
@return REVIEW_NO_ERROR if initialization succeeded, or an error if it
failed. In case of failure the in-app review API is unavailable, and there
will be an error in logcat. The most common reason for failure is that the
PlayCore AAR is missing or some of its classes/methods weren't retained by
ProGuard.
@see ReviewManager_destroy()
```

<a id="sym-649700"></a>

## ReviewManager_destroy

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/review.h, строка 86 · prototype

```
void ReviewManager_destroy()
```

Комментарий исходника

```
Frees up memory allocated for the in-app review API. Does nothing if
ReviewManager_init() hasn't been called.
```

<a id="sym-649701"></a>

## ReviewManager_requestReviewFlow

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/review.h, строка 97 · prototype

```
ReviewErrorCode ReviewManager_requestReviewFlow()
```

Комментарий исходника

```
Asynchronously requests the information needed to launch the in-app review
flow. Use ReviewManager_getReviewStatus() to monitor progress and get the
result.

Note: ReviewManager_requestReviewFlow() and ReviewManager_launchReviewFlow()
should not be called simultaneously from multiple threads.

@return REVIEW_NO_ERROR if the request started successfully, or an error
if it failed.
```

<a id="sym-649702"></a>

## ReviewManager_launchReviewFlow

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/review.h, строка 114 · prototype

```
ReviewErrorCode ReviewManager_launchReviewFlow(jobject android_activity)
```

Комментарий исходника

```
Asynchronously requests to display the in-app review flow to the user. Use
ReviewManager_getReviewStatus() to monitor progress and get the result.

Note: ReviewManager_requestReviewFlow() and ReviewManager_launchReviewFlow()
should not be called simultaneously from multiple threads.

Note: in some circumstances the review flow will not be shown to the user,
for example if they have already seen it recently. Don't assume that calling
this function will always display the review dialog.

@param android_activity An Android Activity object parameter, it can be
obtained from ANativeActivity's "clazz" field, and it will be used for
launching the review dialog as part of the Android Activity stack.
@return REVIEW_NO_ERROR if the request started successfully, or an error
if it failed.
```

<a id="sym-649703"></a>

## ReviewManager_getReviewStatus

Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/include/play/review.h, строка 137 · prototype

```
ReviewErrorCode ReviewManager_getReviewStatus(ReviewStatus * out_status)
```

Комментарий исходника

```
Gets the state of an ongoing asynchronous operation: requesting or launching
the flow.

ReviewManager_requestReviewFlow() and ReviewManager_launchReviewFlow()
execute an asynchronous operation, and this function helps to keep track of
the current status of their asynchronous operation.

When using ReviewManager_requestReviewFlow(), the possible
ReviewStatus values are:
* REVIEW_REQUEST_FLOW_PENDING
* REVIEW_REQUEST_FLOW_COMPLETED
* REVIEW_STATUS_UNKNOWN - in case of failure

When using ReviewManager_launchReviewFlow(), the possible
ReviewStatus values are:
* REVIEW_LAUNCH_FLOW_PENDING
* REVIEW_LAUNCH_FLOW_COMPLETED

@param out_status An out parameter for receiving the review status result.
@return A ReviewErrorCode indicating an error associated with the most
recent asynchronous operation request.
```

<a id="sym-649704"></a>

## FHDRIBackdropModule::StartupModule

Plugins/Runtime/HDRIBackdrop/Source/HDRIBackdrop/Private/HDRIBackdrop.cpp, строка 10 · function

```
void FHDRIBackdropModule::StartupModule()
```

AST · строки 10–14

```
12 Вызывает FHDRIBackdropStyle::Initialize()
13 Вызывает FHDRIBackdropPlacement::RegisterPlacement()
```

<a id="sym-649705"></a>

## FHDRIBackdropModule::ShutdownModule

Plugins/Runtime/HDRIBackdrop/Source/HDRIBackdrop/Private/HDRIBackdrop.cpp, строка 16 · function

```
void FHDRIBackdropModule::ShutdownModule()
```

Передаёт управление FHDRIBackdropStyle::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает FHDRIBackdropStyle::Shutdown()
```

<a id="sym-649706"></a>

## FHDRIBackdropPlacement::RegisterPlacement

Plugins/Runtime/HDRIBackdrop/Source/HDRIBackdrop/Private/HDRIBackdropPlacement.cpp, строка 10 · function

```
void FHDRIBackdropPlacement::RegisterPlacement()
```

AST · строки 10–32

```
12 Объявляет — UBlueprint* HDRIBackdrop = Cast<UBlueprint>(FSoftObjectPath(TEXT("/HDRIBackdrop/Blueprints/HDRIBackdrop.HDRIBackdrop")).TryLoad());
13 Если (HDRIBackdrop == nullptr)
15   Завершает вызов без значения
18 Объявляет — IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
19 Объявляет — FPlacementCategoryInfo Info = *PlacementModeModule.GetRegisteredPlacementCategory(FBuiltInPlacementCategories::Lights());
21 Объявляет — FPlaceableItem* BPPlacement = new FPlaceableItem( *UActorFactoryBlueprint::StaticClass(), FAssetData(HDRIBackdrop, true), FName("HDRIBackdrop.ModesThumbnail"), FName("HDRIBackdrop.ModesIcon"), TOptional<FLinearColor>(), TOptional<int32>(), NSLOCTEXT("PlacementMode", "HDRI Backdrop", "HDRI Backdrop") );
31 Вызывает IPlacementModeModule::Get().RegisterPlaceableItem( Info.UniqueHandle, MakeShareable(BPPlacement) )
```

<a id="sym-649707"></a>

## FHDRIBackdropStyle::Initialize

Plugins/Runtime/HDRIBackdrop/Source/HDRIBackdrop/Private/HDRIBackdropStyle.cpp, строка 11 · function

```
void FHDRIBackdropStyle::Initialize()
```

AST · строки 11–28

```
13 Если (StyleSet.IsValid())
15   Завершает вызов без значения
18 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(FName("HDRIBackdropStyle"))
20 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
21 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
23 Объявляет — FString IconPath = IPluginManager::Get().FindPlugin(TEXT("HDRIBackdrop"))->GetBaseDir() + TEXT("/Resources/HDRIBackdrop.png");
24 Вызывает StyleSet->Set("HDRIBackdrop.ModesThumbnail", new FSlateImageBrush(IconPath, FVector2D(40.0f, 40.0f)))
25 Вызывает StyleSet->Set("HDRIBackdrop.ModesIcon", new FSlateImageBrush(IconPath, FVector2D(16.0f, 16.0f)))
27 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-649708"></a>

## FHDRIBackdropStyle::Shutdown

Plugins/Runtime/HDRIBackdrop/Source/HDRIBackdrop/Private/HDRIBackdropStyle.cpp, строка 30 · function

```
void FHDRIBackdropStyle::Shutdown()
```

AST · строки 30–38

```
32 Если (StyleSet.IsValid())
34   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
35   Вызывает ensure(StyleSet.IsUnique())
36   Вызывает StyleSet.Reset()
```

<a id="sym-649709"></a>

## FHDRIBackdropModule::StartupModule

Plugins/Runtime/HDRIBackdrop/Source/HDRIBackdrop/Public/HDRIBackdrop.h, строка 13 · prototype

```
void FHDRIBackdropModule::StartupModule()
```

[Разбор связанной реализации](symbols-0650.md#sym-649704)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-649710"></a>

## FHDRIBackdropModule::ShutdownModule

Plugins/Runtime/HDRIBackdrop/Source/HDRIBackdrop/Public/HDRIBackdrop.h, строка 14 · prototype

```
void FHDRIBackdropModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0650.md#sym-649705)

<a id="sym-649711"></a>

## FHDRIBackdropPlacement::RegisterPlacement

Plugins/Runtime/HDRIBackdrop/Source/HDRIBackdrop/Public/HDRIBackdropPlacement.h, строка 10 · prototype

```
void FHDRIBackdropPlacement::RegisterPlacement()
```

[Разбор связанной реализации](symbols-0650.md#sym-649706)

<a id="sym-649712"></a>

## FHDRIBackdropStyle::Initialize

Plugins/Runtime/HDRIBackdrop/Source/HDRIBackdrop/Public/HDRIBackdropStyle.h, строка 11 · prototype

```
void FHDRIBackdropStyle::Initialize()
```

[Разбор связанной реализации](symbols-0650.md#sym-649707)

<a id="sym-649713"></a>

## FHDRIBackdropStyle::Shutdown

Plugins/Runtime/HDRIBackdrop/Source/HDRIBackdrop/Public/HDRIBackdropStyle.h, строка 12 · prototype

```
void FHDRIBackdropStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0650.md#sym-649708)

<a id="sym-649714"></a>

## FHDRIBackdropStyle::Get

Plugins/Runtime/HDRIBackdrop/Source/HDRIBackdrop/Public/HDRIBackdropStyle.h, строка 13 · function

```
TSharedPtr<ISlateStyle> FHDRIBackdropStyle::Get()
```

AST · строки 13–13

```
13 Возвращает StyleSet
```

<a id="sym-649715"></a>

## FHPMotionControllerModule::StartupModule

Plugins/Runtime/HPMotionController/Source/HPMotionController/Private/HPMotionController.cpp, строка 36 · function

```
void FHPMotionControllerModule::StartupModule()
```

AST · строки 36–106

```
38 Вызывает RegisterOpenXRExtensionModularFeature()
40 Вызывает EKeys::AddMenuCategoryDisplayInfo("HPMixedRealityController", LOCTEXT("HPMixedRealityControllerSubCategory", "HP Mixed Reality Controller"), TEXT("GraphEditor.PadEvent_16x"))
44 Вызывает EKeys::AddKey(FKeyDetails(HPMixedRealityController_Left_X_Click, LOCTEXT("HPMixedRealityController_Left_X_Click", "HP Mixed Reality (L) X Press"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "HPMixedRealityController"))
47 Вызывает EKeys::AddKey(FKeyDetails(HPMixedRealityController_Left_Y_Click, LOCTEXT("HPMixedRealityController_Left_Y_Click", "HP Mixed Reality (L) Y Press"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "HPMixedRealityController"))
50 Вызывает EKeys::AddKey(FKeyDetails(HPMixedRealityController_Left_Menu_Click, LOCTEXT("HPMixedRealityController_Left_Menu_Click", "HP Mixed Reality (L) Menu"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "HPMixedRealityController"))
53 Вызывает EKeys::AddKey(FKeyDetails(HPMixedRealityController_Left_Grip, LOCTEXT("HPMixedRealityController_Left_Grip_Click", "HP Mixed Reality (L) Grip"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "HPMixedRealityController"))
56 Вызывает EKeys::AddKey(FKeyDetails(HPMixedRealityController_Left_Grip_Axis, LOCTEXT("HPMixedRealityController_Left_Grip_Axis", "HP Mixed Reality (L) Grip Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "HPMixedRealityController"))
59 Вызывает EKeys::AddKey(FKeyDetails(HPMixedRealityController_Left_Trigger, LOCTEXT("HPMixedRealityController_Left_Trigger_Click", "HP Mixed Reality (L) Trigger"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "HPMixedRealityController"))
62 Вызывает EKeys::AddKey(FKeyDetails(HPMixedRealityController_Left_Trigger_Axis, LOCTEXT("HPMixedRealityController_Left_Trigger_Axis", "HP Mixed Reality (L) Trigger Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "HPMixedRealityController"))
65 Вызывает EKeys::AddKey(FKeyDetails(HPMixedRealityController_Left_Thumbstick_X, LOCTEXT("HPMixedRealityController_Left_Thumbstick_X", "HP Mixed Reality (L) Thumbstick X"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "HPMixedRealityController"))
68 Вызывает EKeys::AddKey(FKeyDetails(HPMixedRealityController_Left_Thumbstick_Y, LOCTEXT("HPMixedRealityController_Left_Thumbstick_Y", "HP Mixed Reality (L) Thumbstick Y"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "HPMixedRealityController"))
71 Вызывает EKeys::AddKey(FKeyDetails(HPMixedRealityController_Left_Thumbstick, LOCTEXT("HPMixedRealityController_Left_Thumbstick_Click", "HP Mixed Reality (L) Thumbstick"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "HPMixedRealityController"))
76 Вызывает EKeys::AddKey(FKeyDetails(HPMixedRealityController_Right_A_Click, LOCTEXT("HPMixedRealityController_Right_A_Click", "HP Mixed Reality (R) A Press"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "HPMixedRealityController"))
79 Вызывает EKeys::AddKey(FKeyDetails(HPMixedRealityController_Right_B_Click, LOCTEXT("HPMixedRealityController_Right_B_Click", "HP Mixed Reality (R) B Press"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "HPMixedRealityController"))
82 Вызывает EKeys::AddKey(FKeyDetails(HPMixedRealityController_Right_Menu_Click, LOCTEXT("HPMixedRealityController_Right_Menu_Click", "HP Mixed Reality (R) Menu"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "HPMixedRealityController"))
85 Вызывает EKeys::AddKey(FKeyDetails(HPMixedRealityController_Right_Grip, LOCTEXT("HPMixedRealityController_Right_Grip_Click", "HP Mixed Reality (R) Grip"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "HPMixedRealityController"))
88 Вызывает EKeys::AddKey(FKeyDetails(HPMixedRealityController_Right_Grip_Axis, LOCTEXT("HPMixedRealityController_Right_Grip_Axis", "HP Mixed Reality (R) Grip Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "HPMixedRealityController"))
91 Вызывает EKeys::AddKey(FKeyDetails(HPMixedRealityController_Right_Trigger, LOCTEXT("HPMixedRealityController_Right_Trigger_Click", "HP Mixed Reality (R) Trigger"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "HPMixedRealityController"))
94 Вызывает EKeys::AddKey(FKeyDetails(HPMixedRealityController_Right_Trigger_Axis, LOCTEXT("HPMixedRealityController_Right_Trigger_Axis", "HP Mixed Reality (R) Trigger Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "HPMixedRealityController"))
97 Вызывает EKeys::AddKey(FKeyDetails(HPMixedRealityController_Right_Thumbstick_X, LOCTEXT("HPMixedRealityController_Right_Thumbstick_X", "HP Mixed Reality (R) Thumbstick X"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "HPMixedRealityController"))
100 Вызывает EKeys::AddKey(FKeyDetails(HPMixedRealityController_Right_Thumbstick_Y, LOCTEXT("HPMixedRealityController_Right_Thumbstick_Y", "HP Mixed Reality (R) Thumbstick Y"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "HPMixedRealityController"))
103 Вызывает EKeys::AddKey(FKeyDetails(HPMixedRealityController_Right_Thumbstick, LOCTEXT("HPMixedRealityController_Right_Thumbstick_Click", "HP Mixed Reality (R) Thumbstick"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "HPMixedRealityController"))
```

<a id="sym-649716"></a>

## FHPMotionControllerModule::ShutdownModule

Plugins/Runtime/HPMotionController/Source/HPMotionController/Private/HPMotionController.cpp, строка 108 · function

```
void FHPMotionControllerModule::ShutdownModule()
```

AST · строки 108–111

```
110 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-649717"></a>

## FHPMotionControllerModule::GetRequiredExtensions

Plugins/Runtime/HPMotionController/Source/HPMotionController/Private/HPMotionController.cpp, строка 113 · function

```
bool FHPMotionControllerModule::GetRequiredExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

AST · строки 113–118

```
116 Вызывает OutExtensions.Add(XR_EXT_HP_MIXED_REALITY_CONTROLLER_EXTENSION_NAME)
117 Возвращает true
```

<a id="sym-649718"></a>

## FHPMotionControllerModule::PostCreateInstance

Plugins/Runtime/HPMotionController/Source/HPMotionController/Private/HPMotionController.cpp, строка 120 · function

```
void FHPMotionControllerModule::PostCreateInstance(XrInstance InInstance)
```

AST · строки 120–133

```
122 Объявляет — XrResult Result = xrStringToPath(InInstance, "/interaction_profiles/hp/mixed_reality_controller", &InteractionProfile);
123 Вызывает check(XR_SUCCEEDED(Result))
125 Объявляет — XrPath Path;
126 Записывает в Result значение xrStringToPath(InInstance, "/user/hand/left", &Path)
127 Вызывает check(XR_SUCCEEDED(Result))
128 Вызывает ControllerModels.Add(Path, FOpenXRAssetDirectory::HPMixedRealityLeft)
130 Записывает в Result значение xrStringToPath(InInstance, "/user/hand/right", &Path)
131 Вызывает check(XR_SUCCEEDED(Result))
132 Вызывает ControllerModels.Add(Path, FOpenXRAssetDirectory::HPMixedRealityRight)
```

<a id="sym-649719"></a>

## FHPMotionControllerModule::GetInteractionProfiles

Plugins/Runtime/HPMotionController/Source/HPMotionController/Private/HPMotionController.cpp, строка 135 · function

```
bool FHPMotionControllerModule::GetInteractionProfiles(XrInstance InInstance,TArray<FString> & OutKeyPrefixes,TArray<XrPath> & OutPaths,TArray<bool> & OutHasHaptics)
```

AST · строки 135–142

```
137 Вызывает OutKeyPrefixes.Add("HPMixedRealityController")
138 Вызывает OutPaths.Add(InteractionProfile)
139 Вызывает OutHasHaptics.Add(true)
141 Возвращает true
```

<a id="sym-649720"></a>

## FHPMotionControllerModule::GetControllerModel

Plugins/Runtime/HPMotionController/Source/HPMotionController/Private/HPMotionController.cpp, строка 144 · function

```
bool FHPMotionControllerModule::GetControllerModel(XrInstance InInstance,XrPath InInteractionProfile,XrPath InDevicePath,FSoftObjectPath & OutPath)
```

AST · строки 144–153

```
146 Если (InInteractionProfile == InteractionProfile)
148   Записывает в OutPath значение ControllerModels[InDevicePath]
149   Возвращает true
152 Возвращает false
```

<a id="sym-649721"></a>

## FHPMotionControllerModule::GetControllerModelsForCooking

Plugins/Runtime/HPMotionController/Source/HPMotionController/Private/HPMotionController.cpp, строка 155 · function

```
void FHPMotionControllerModule::GetControllerModelsForCooking(TArray<FSoftObjectPath> & OutPaths)
```

AST · строки 155–159

```
157 Вызывает OutPaths.Add(FOpenXRAssetDirectory::HPMixedRealityLeft)
158 Вызывает OutPaths.Add(FOpenXRAssetDirectory::HPMixedRealityRight)
```

<a id="sym-649722"></a>

## FHPMotionControllerModule::FHPMotionControllerModule

Plugins/Runtime/HPMotionController/Source/HPMotionController/Private/HPMotionController.h, строка 13 · function

```
FHPMotionControllerModule::FHPMotionControllerModule()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-649723"></a>

## FHPMotionControllerModule::StartupModule

Plugins/Runtime/HPMotionController/Source/HPMotionController/Private/HPMotionController.h, строка 15 · prototype

```
void FHPMotionControllerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0650.md#sym-649715)

<a id="sym-649724"></a>

## FHPMotionControllerModule::ShutdownModule

Plugins/Runtime/HPMotionController/Source/HPMotionController/Private/HPMotionController.h, строка 16 · prototype

```
void FHPMotionControllerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0650.md#sym-649716)

<a id="sym-649725"></a>

## FHPMotionControllerModule::GetDisplayName

Plugins/Runtime/HPMotionController/Source/HPMotionController/Private/HPMotionController.h, строка 18 · function

```
FString FHPMotionControllerModule::GetDisplayName()
```

AST · строки 18–21

```
20 Возвращает FString(TEXT("HP Motion Controller"))
```

<a id="sym-649726"></a>

## FHPMotionControllerModule::GetRequiredExtensions

Plugins/Runtime/HPMotionController/Source/HPMotionController/Private/HPMotionController.h, строка 23 · prototype

```
bool FHPMotionControllerModule::GetRequiredExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

[Разбор связанной реализации](symbols-0650.md#sym-649717)

<a id="sym-649727"></a>

## FHPMotionControllerModule::PostCreateInstance

Plugins/Runtime/HPMotionController/Source/HPMotionController/Private/HPMotionController.h, строка 24 · prototype

```
void FHPMotionControllerModule::PostCreateInstance(XrInstance InInstance)
```

[Разбор связанной реализации](symbols-0650.md#sym-649718)

<a id="sym-649728"></a>

## FHPMotionControllerModule::GetInteractionProfiles

Plugins/Runtime/HPMotionController/Source/HPMotionController/Private/HPMotionController.h, строка 25 · prototype

```
bool FHPMotionControllerModule::GetInteractionProfiles(XrInstance InInstance,TArray<FString> & OutKeyPrefixes,TArray<XrPath> & OutPaths,TArray<bool> & OutHasHaptics)
```

[Разбор связанной реализации](symbols-0650.md#sym-649719)

<a id="sym-649729"></a>

## FHPMotionControllerModule::GetControllerModel

Plugins/Runtime/HPMotionController/Source/HPMotionController/Private/HPMotionController.h, строка 26 · prototype

```
bool FHPMotionControllerModule::GetControllerModel(XrInstance InInstance,XrPath InInteractionProfile,XrPath InDevicePath,FSoftObjectPath & OutPath)
```

[Разбор связанной реализации](symbols-0650.md#sym-649720)

<a id="sym-649730"></a>

## FHPMotionControllerModule::GetControllerModelsForCooking

Plugins/Runtime/HPMotionController/Source/HPMotionController/Private/HPMotionController.h, строка 27 · prototype

```
void FHPMotionControllerModule::GetControllerModelsForCooking(TArray<FSoftObjectPath> & OutPaths)
```

[Разбор связанной реализации](symbols-0650.md#sym-649721)

<a id="sym-649731"></a>

## GetBuildPatchServices

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 21 · function

```
IBuildPatchServicesModule * GetBuildPatchServices()
```

AST · строки 21–29

```
23 Объявляет — static IBuildPatchServicesModule* BuildPatchServices = nullptr;
24 Если (BuildPatchServices == nullptr)
26   Записывает в BuildPatchServices значение &FModuleManager::LoadModuleChecked<IBuildPatchServicesModule>(TEXT("BuildPatchServices"))
28 Возвращает BuildPatchServices
```

<a id="sym-649732"></a>

## FTitleFileHttpAsyncLoadAndVerify::FTitleFileHttpAsyncLoadAndVerify

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 54 · function

```
FTitleFileHttpAsyncLoadAndVerify::FTitleFileHttpAsyncLoadAndVerify(const FString & InOriginalFileName,const FString & InFileName,const FString & InExpectedHash,const FName InHashType,FThreadSafeCounter64 * InBytesReadCounter)
```

AST · строки 54–63

```
54 Инициализирует — : BytesRead(InBytesReadCounter), OriginalFileName(InOriginalFileName), FileName(InFileName), ExpectedHash(InExpectedHash), HashType(InHashType), bHashesMatched(false)
61 Пустое тело функции.
```

<a id="sym-649733"></a>

## FTitleFileHttpAsyncLoadAndVerify::DoWork

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 68 · function

```
void FTitleFileHttpAsyncLoadAndVerify::DoWork()
```

AST · строки 68–121

```
71 Объявляет — bool bLoadedFile = false;
73 Объявляет — FArchive* Reader = IFileManager::Get().CreateFileReader(*FileName, FILEREAD_Silent);
74 Если (Reader)
76   Объявляет — int64 SizeToRead = Reader->TotalSize();
77   Вызывает FileData.Reset(SizeToRead)
78   Вызывает FileData.AddUninitialized(SizeToRead)
80   Объявляет — uint8* FileDataPtr = FileData.GetData();
82   Объявляет — static const int64 ChunkSize = 100 * 1024;
84   Объявляет — int64 TotalBytesRead = 0;
85   Цикл с условием — while (SizeToRead > 0)
87     Объявляет — int64 Val = FMath::Min(SizeToRead, ChunkSize);
88     Вызывает Reader->Serialize(FileDataPtr + TotalBytesRead, Val)
89     Вызывает BytesRead->Add(Val)
90     Обновляет TotalBytesRead операцией += с Val
91     Обновляет SizeToRead операцией -= с Val
94   Вызывает ensure(SizeToRead == 0 && Reader->TotalSize() == TotalBytesRead)
95   Записывает в bLoadedFile значение Reader->Close()
96   Операция — delete Reader
100 Если (bLoadedFile)
102   Вызывает UE_LOGF(LogHTTPChunkInstaller, Verbose, "ReadFile request. Local file read from cache =%ls", *FileName)
103   Если (HashType == NAME_SHA1)
105     Записывает в bHashesMatched значение IsValidSHA1(ExpectedHash, FileData)
107   Иначе
107     Если (HashType == NAME_SHA256)
109       Записывает в bHashesMatched значение IsValidSHA256(ExpectedHash, FileData)
112 Иначе
114   Вызывает UE_LOGF(LogHTTPChunkInstaller, Verbose, "Local file (%ls) not cached locally", *FileName)
116 Если (!bHashesMatched)
119   Вызывает FileData.Empty()
```

<a id="sym-649734"></a>

## FTitleFileHttpAsyncLoadAndVerify::GetStatId

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 123 · function

```
TStatId FTitleFileHttpAsyncLoadAndVerify::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FTitleFileHttpAsyncLoadAndVerify, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FTitleFileHttpAsyncLoadAndVerify, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-649735"></a>

## FTitleFileHttpAsyncLoadAndVerify::IsValidSHA1

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 130 · function

```
bool FTitleFileHttpAsyncLoadAndVerify::IsValidSHA1(const FString & Hash,const TArray<uint8> & Source) const
```

AST · строки 130–141

```
132 Объявляет — uint8 LocalHash[20];
133 Вызывает FSHA1::HashBuffer(Source.GetData(), Source.Num(), LocalHash)
135 Объявляет — FString LocalHashStr;
136 Цикл — for (int Idx = 0; Idx < 20; Idx++)
138   Обновляет LocalHashStr операцией += с FString::Printf(TEXT("%02x"), LocalHash[Idx])
140 Возвращает Hash == LocalHashStr
```

<a id="sym-649736"></a>

## FTitleFileHttpAsyncLoadAndVerify::IsValidSHA256

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 142 · function

```
bool FTitleFileHttpAsyncLoadAndVerify::IsValidSHA256(const FString & Hash,const TArray<uint8> & Source) const
```

AST · строки 142–150

```
144 Объявляет — FSHA256Signature Signature;
145 Если (FPlatformMisc::GetSHA256Signature(Source.GetData(), Source.Num(), Signature))
147   Возвращает Signature.ToString() == Hash
149 Возвращает false
```

<a id="sym-649737"></a>

## FOnlineTitleFileHttp::FOnlineTitleFileHttp

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 162 · function

```
FOnlineTitleFileHttp::FOnlineTitleFileHttp(const FString & InBaseUrl)
```

AST · строки 162–170

```
163 Инициализирует — : EnumerateFilesUrl(TEXT("")) , BaseUrl(InBaseUrl)
166 Вызывает GConfig->GetString(TEXT("HTTPOnlineTitleFile"), TEXT("BaseUrl"), BaseUrl, GEngineIni)
167 Вызывает GConfig->GetString(TEXT("HTTPOnlineTitleFile"), TEXT("EnumerateFilesUrl"), EnumerateFilesUrl, GEngineIni)
168 Записывает в bCacheFiles значение true
169 Записывает в bPlatformSupportsSHA256 значение false
```

<a id="sym-649738"></a>

## FOnlineTitleFileHttp::~FOnlineTitleFileHttp

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 175 · function

```
FOnlineTitleFileHttp::~FOnlineTitleFileHttp()
```

AST · строки 175–176

```
176 Пустое тело функции.
```

<a id="sym-649739"></a>

## FOnlineTitleFileHttp::GetFileContents

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 186 · function

```
bool FOnlineTitleFileHttp::GetFileContents(const FString & FileName,TArray<uint8> & FileContents)
```

AST · строки 186–201

```
188 Объявляет — const TArray<FCloudEntry>* FilesPtr = &Files;
189 Если (FilesPtr != NULL)
191   Цикл — for (TArray<FCloudEntry>::TConstIterator It(*FilesPtr); It; ++It)
193     Если (It->FileName == FileName)
195       Записывает в FileContents значение It->Data
196       Возвращает true
200 Возвращает false
```

<a id="sym-649740"></a>

## FOnlineTitleFileHttp::ClearFiles

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 208 · function

```
bool FOnlineTitleFileHttp::ClearFiles()
```

AST · строки 208–221

```
210 Цикл — for (int Idx = 0; Idx < Files.Num(); Idx++)
212   Если (Files[Idx].AsyncState == ECloudAsyncTaskState::InProgress)
214     Вызывает UE_LOGF(LogHTTPChunkInstaller, Warning, "Cant clear files. Pending file op for %ls", *Files[Idx].FileName)
215     Возвращает false
219 Вызывает Files.Empty()
220 Возвращает true
```

<a id="sym-649741"></a>

## FOnlineTitleFileHttp::ClearFile

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 230 · function

```
bool FOnlineTitleFileHttp::ClearFile(const FString & FileName)
```

AST · строки 230–249

```
232 Цикл — for (int Idx = 0; Idx < Files.Num(); Idx++)
234   Если (Files[Idx].FileName == FileName)
236     Если (Files[Idx].AsyncState == ECloudAsyncTaskState::InProgress)
238       Вызывает UE_LOGF(LogHTTPChunkInstaller, Warning, "Cant clear file. Pending file op for %ls", *Files[Idx].FileName)
239       Возвращает false
241     Иначе
243       Вызывает Files.RemoveAt(Idx)
244       Возвращает true
248 Возвращает false
```

<a id="sym-649742"></a>

## FOnlineTitleFileHttp::DeleteCachedFiles

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 256 · function

```
void FOnlineTitleFileHttp::DeleteCachedFiles(bool bSkipEnumerated)
```

AST · строки 256–269

```
258 Объявляет — TArray<FString> CachedFiles;
259 Вызывает IFileManager::Get().FindFiles(CachedFiles, *(GetLocalCachePath() / TEXT("*")), true, false)
261 Перебор — for (auto CachedFile : CachedFiles)
263   Объявляет — bool bSkip = bSkipEnumerated && GetCloudFileHeader(CachedFile);
264   Если (!bSkip)
266     Вызывает IFileManager::Get().Delete(*GetLocalFilePath(CachedFile), false, true)
```

<a id="sym-649743"></a>

## FOnlineTitleFileHttp::EnumerateFiles

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 276 · function

```
bool FOnlineTitleFileHttp::EnumerateFiles(const FCloudPagedQuery & Page=FCloudPagedQuery ())
```

AST · строки 276–303

```
278 Объявляет — FString ErrorStr;
279 Объявляет — bool bStarted = false;
282 Если (EnumerateFilesRequests.Num() > 0)
284   Записывает в ErrorStr значение TEXT("Request already in progress.")
286 Иначе
289   Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
290   Вызывает EnumerateFilesRequests.Add(HttpRequest, Page)
292   Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOnlineTitleFileHttp::EnumerateFiles_HttpRequestComplete)
293   Вызывает HttpRequest->SetURL(GetBaseUrl()+EnumerateFilesUrl+TEXT("/Master.manifest"))
294   Вызывает HttpRequest->SetVerb(TEXT("GET"))
295   Записывает в bStarted значение HttpRequest->ProcessRequest()
297 Если (!bStarted)
299   Вызывает UE_LOGF(LogHTTPChunkInstaller, Warning, "EnumerateFiles request failed. %ls", *ErrorStr)
300   Вызывает TriggerOnEnumerateFilesCompleteDelegates(false)
302 Возвращает bStarted
```

<a id="sym-649744"></a>

## FOnlineTitleFileHttp::GetFileList

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 311 · function

```
void FOnlineTitleFileHttp::GetFileList(TArray<FCloudHeader> & OutFiles)
```

AST · строки 311–322

```
313 Объявляет — TArray<FCloudHeader>* FilesPtr = &FileHeaders;
314 Если (FilesPtr != NULL)
316   Записывает в OutFiles значение *FilesPtr
318 Иначе
320   Вызывает OutFiles.Empty()
```

<a id="sym-649745"></a>

## FOnlineTitleFileHttp::ReadFile

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 331 · function

```
bool FOnlineTitleFileHttp::ReadFile(const FString & FileName)
```

AST · строки 331–383

```
333 Объявляет — bool bStarted = false;
335 Объявляет — FCloudHeader* CloudFileHeader = GetCloudFileHeader(FileName);
338 Если (FileName.IsEmpty() || FileName.Contains(TEXT(" ")))
340   Вызывает UE_LOGF(LogHTTPChunkInstaller, Warning, "Invalid filename filename=%ls", *FileName)
341   Вызывает TriggerOnReadFileCompleteDelegates(false, FileName)
342   Возвращает false
346 Перебор — for (const auto& Pair : FileRequests)
348   Если (Pair.Value == FPendingFileRequest(FileName))
350     Вызывает UE_LOGF(LogHTTPChunkInstaller, Verbose, "ReadFileRemote is already in progress for (%ls)", *FileName)
351     Возвращает true
355 Объявляет — FCloudEntry* CloudFile = GetCloudFile(FileName, true);
356 Если (CloudFile->AsyncState == ECloudAsyncTaskState::InProgress)
358   Вызывает UE_LOGF(LogHTTPChunkInstaller, Verbose, "ReadFile is already in progress for (%ls)", *FileName)
359   Возвращает true
362 Если (bCacheFiles)
365   Записывает в bStarted значение StartReadFileLocal(FileName)
367 Если (!bStarted)
370   Записывает в bStarted значение ReadFileRemote(FileName)
373 Если (!bStarted || CloudFile->AsyncState == ECloudAsyncTaskState::Failed)
375   Вызывает UE_LOGF(LogHTTPChunkInstaller, Warning, "ReadFile request failed for file (%ls)", *FileName)
376   Вызывает TriggerOnReadFileCompleteDelegates(false, FileName)
378 Иначе
378   Если (CloudFile->AsyncState == ECloudAsyncTaskState::Done)
380     Вызывает TriggerOnReadFileCompleteDelegates(true, FileName)
382 Возвращает bStarted
```

<a id="sym-649746"></a>

## FOnlineTitleFileHttp::Tick

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 386 · function

```
void FOnlineTitleFileHttp::Tick(float DeltaTime)
```

AST · строки 386–423

```
388 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineTitleFileHttp_Tick)
390 Объявляет — TArray<int32> ItemsToRemove;
391 Вызывает ItemsToRemove.Reserve(AsyncLocalReads.Num())
394 Цикл — for (int32 TaskIdx = 0; TaskIdx < AsyncLocalReads.Num(); TaskIdx++)
396   Объявляет — FTitleAsyncReadData& Task = AsyncLocalReads[TaskIdx];
397   Если (Task.AsyncTask->IsDone())
399     Вызывает FinishReadFileLocal(Task.AsyncTask->GetTask())
400     Вызывает ItemsToRemove.Add(TaskIdx)
401     Вызывает UE_LOGF(LogHTTPChunkInstaller, VeryVerbose, "Title Task Complete: %ls", *Task.Filename)
403   Иначе
405     Объявляет — const int64 NewValue = Task.BytesRead.GetValue();
406     Если (NewValue != Task.LastBytesRead)
408       Записывает в Task.LastBytesRead значение NewValue
409       Вызывает TriggerOnReadFileProgressDelegates(Task.Filename, NewValue)
415 Цикл — for (int32 ItemIdx = ItemsToRemove.Num() - 1; ItemIdx >= 0; ItemIdx--)
417   Объявляет — const int32 TaskIdx = ItemsToRemove[ItemIdx];
418   Объявляет — FTitleAsyncReadData& TaskToDelete = AsyncLocalReads[TaskIdx];
419   Вызывает UE_LOGF(LogHTTPChunkInstaller, VeryVerbose, "Title Task Removal: %ls read: %lld", *TaskToDelete.Filename, TaskToDelete.BytesRead.GetValue())
420   Операция — delete TaskToDelete.AsyncTask
421   Вызывает AsyncLocalReads.RemoveAtSwap(TaskIdx)
```

<a id="sym-649747"></a>

## FOnlineTitleFileHttp::Shutdown

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 425 · function

```
void FOnlineTitleFileHttp::Shutdown()
```

AST · строки 425–428

```
426 Пустое тело функции.
```

<a id="sym-649748"></a>

## FOnlineTitleFileHttp::StartReadFileLocal

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 433 · function

```
bool FOnlineTitleFileHttp::StartReadFileLocal(const FString & FileName)
```

AST · строки 433–459

```
435 Вызывает UE_LOGF(LogHTTPChunkInstaller, VeryVerbose, "StartReadFile %ls", *FileName)
436 Объявляет — bool bStarted = false;
437 Объявляет — FCloudHeader* CloudFileHeader = GetCloudFileHeader(FileName);
438 Если (CloudFileHeader != nullptr)
441   Объявляет — FCloudEntry* CloudFile = GetCloudFile(FileName, true);
442   Записывает в CloudFile->AsyncState значение ECloudAsyncTaskState::InProgress
443   Если (CloudFileHeader->Hash.IsEmpty())
445     Вызывает UE_LOGF(LogHTTPChunkInstaller, Warning, "Requested file (%ls) is missing a hash, so can't be verified", *FileName)
447   Объявляет — FTitleAsyncReadData* NewItem = new FTitleAsyncReadData();
448   Записывает в NewItem->Filename значение FileName
451   Записывает в NewItem->AsyncTask значение new FAsyncTask<FTitleFileHttpAsyncLoadAndVerify>(FileName, GetLocalFilePath(FileName), CloudFileHeader->Hash, CloudFileHeader->HashType, &NewItem->BytesRead)
454   Вызывает AsyncLocalReads.Add(NewItem)
455   Вызывает NewItem->AsyncTask->StartBackgroundTask()
456   Записывает в bStarted значение true
458 Возвращает bStarted
```

<a id="sym-649749"></a>

## FOnlineTitleFileHttp::FinishReadFileLocal

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 461 · function

```
void FOnlineTitleFileHttp::FinishReadFileLocal(FTitleFileHttpAsyncLoadAndVerify & AsyncLoad)
```

AST · строки 461–488

```
463 Вызывает UE_LOGF(LogHTTPChunkInstaller, VeryVerbose, "FinishReadFileLocal %ls", *AsyncLoad.OriginalFileName)
464 Объявляет — FCloudHeader* CloudFileHeader = GetCloudFileHeader(AsyncLoad.OriginalFileName);
465 Объявляет — FCloudEntry* CloudFile = GetCloudFile(AsyncLoad.OriginalFileName, true);
466 Если (CloudFileHeader != nullptr && CloudFile != nullptr)
469   Если (AsyncLoad.bHashesMatched)
471     Вызывает UE_LOGF(LogHTTPChunkInstaller, Verbose, "Local file hash matches cloud header. No need to download for filename=%ls", *AsyncLoad.OriginalFileName)
472     Записывает в CloudFile->Data значение AsyncLoad.FileData
473     Записывает в CloudFile->AsyncState значение ECloudAsyncTaskState::Done
474     Вызывает TriggerOnReadFileProgressDelegates(AsyncLoad.OriginalFileName, static_cast<uint64>(AsyncLoad.BytesRead->GetValue()))
475     Вызывает TriggerOnReadFileCompleteDelegates(true, AsyncLoad.OriginalFileName)
477   Иначе
480     Вызывает ReadFileRemote(AsyncLoad.OriginalFileName)
483 Иначе
485   Вызывает UE_LOGF(LogHTTPChunkInstaller, Warning, "ReadFile request failed for file (%ls)", *AsyncLoad.OriginalFileName)
486   Вызывает TriggerOnReadFileCompleteDelegates(false, AsyncLoad.OriginalFileName)
```

<a id="sym-649750"></a>

## FOnlineTitleFileHttp::ReadFileRemote

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 490 · function

```
bool FOnlineTitleFileHttp::ReadFileRemote(const FString & FileName)
```

AST · строки 490–533

```
492 Вызывает UE_LOGF(LogHTTPChunkInstaller, VeryVerbose, "ReadFileRemote %ls", *FileName)
494 Объявляет — bool bStarted = false;
495 Объявляет — FCloudHeader* CloudFileHeader = GetCloudFileHeader(FileName);
496 Если (CloudFileHeader != nullptr)
498   Объявляет — FCloudEntry* CloudFile = GetCloudFile(FileName, true);
499   Вызывает CloudFile->Data.Empty()
500   Записывает в CloudFile->AsyncState значение ECloudAsyncTaskState::InProgress
503   Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
504   Вызывает FileRequests.Add(HttpRequest, FPendingFileRequest(FileName))
505   Вызывает FileProgressRequestsMap.Add(HttpRequest, FPendingFileRequest(FileName))
507   Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOnlineTitleFileHttp::ReadFile_HttpRequestComplete)
508   Вызывает HttpRequest->OnRequestProgress64().BindRaw(this, &FOnlineTitleFileHttp::ReadFile_HttpRequestProgress)
509   Объявляет — FString RequestUrl;
511   Если (CloudFileHeader != nullptr && !CloudFileHeader->URL.IsEmpty())
513     Записывает в RequestUrl значение CloudFileHeader->URL
515   Иначе
517     Записывает в RequestUrl значение GetBaseUrl() + FileName
519   Вызывает HttpRequest->SetURL(RequestUrl)
520   Вызывает HttpRequest->SetVerb(TEXT("GET"))
521   Записывает в bStarted значение HttpRequest->ProcessRequest()
523   Если (!bStarted)
525     Вызывает UE_LOGF(LogHTTPChunkInstaller, Error, "Unable to start the HTTP request to fetch file (%ls)", *FileName)
528 Иначе
530   Вызывает UE_LOGF(LogHTTPChunkInstaller, Error, "No cloud file header entry for filename=%ls.", *FileName)
532 Возвращает bStarted
```

<a id="sym-649751"></a>

## FOnlineTitleFileHttp::EnumerateFiles_HttpRequestComplete

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 538 · function

```
void FOnlineTitleFileHttp::EnumerateFiles_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 538–700

```
540 Объявляет — const FCloudPagedQuery& PendingOp = EnumerateFilesRequests.FindRef(HttpRequest);
541 Вызывает EnumerateFilesRequests.Remove(HttpRequest)
543 Объявляет — bool bResult = false;
544 Объявляет — FString ResponseStr, ErrorStr;
546 Если (HttpResponse.IsValid() && EHttpResponseCodes::IsOk(HttpResponse->GetResponseCode()))
548   Записывает в ResponseStr значение HttpResponse->GetContentAsString()
549   Вызывает UE_LOGF(LogHTTPChunkInstaller, Verbose, "EnumerateFiles request complete. url=%ls code=%d response=%ls", *HttpRequest->GetURL(), HttpResponse->GetResponseCode(), *ResponseStr)
552   Если (PendingOp.Start == 0)
554     Вызывает FileHeaders.Empty()
558   Если (ResponseStr.StartsWith(TEXT("<!DOCTYPE")))
560     Объявляет — TArray<FString> Lines;
561     Вызывает ResponseStr.ParseIntoArrayLines(Lines)
562     Цикл — for (int Index = 0; Index < Lines.Num(); ++Index)
564       Если (Lines[Index].StartsWith(TEXT("<li>")))
566         Объявляет — TArray<FString> Elements;
567         Вызывает Lines[Index].ParseIntoArray(Elements, TEXT(">"))
568         Если (!Elements[2].StartsWith(TEXT("Chunks")))
570           Объявляет — FString File = Elements[2].Replace(TEXT("</a"), TEXT(""));
571           Объявляет — FCloudHeader FileHeader;
572           Записывает в FileHeader.DLName значение File
573           Записывает в FileHeader.FileName значение File
574           Записывает в FileHeader.URL значение GetBaseUrl() + EnumerateFilesUrl + TEXT("/") + File
575           Вызывает FileHeader.Hash.Empty()
576           Записывает в FileHeader.FileSize значение 0
577           Вызывает FileHeaders.Add(FileHeader)
581     Записывает в bResult значение true
583   Иначе
586     Объявляет — TSharedPtr<FJsonObject> JsonObject;
587     Объявляет — TSharedRef<TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(ResponseStr);
589     Если (FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid())
593       Объявляет — TArray<TSharedPtr<FJsonValue> > JsonFileHeaders = JsonObject->GetArrayField(TEXT("files"));
594       Цикл — for (TArray<TSharedPtr<FJsonValue> >::TConstIterator It(JsonFileHeaders); It; ++It)
596         Объявляет — TSharedPtr<FJsonObject> JsonFileHeader = (*It)->AsObject();
597         Если (JsonFileHeader.IsValid())
599           Объявляет — FCloudHeader FileHeader;
600           Если (JsonFileHeader->HasField(TEXT("hash")))
602             Записывает в FileHeader.Hash значение JsonFileHeader->GetStringField(TEXT("hash"))
603             Записывает в FileHeader.HashType значение FileHeader.Hash.IsEmpty() ? NAME_None : NAME_SHA1
606           Если (bPlatformSupportsSHA256 && JsonFileHeader->HasField(TEXT("hash256")))
608             Объявляет — FString Hash256 = JsonFileHeader->GetStringField(TEXT("hash256"));
609             Если (!Hash256.IsEmpty())
611               Записывает в FileHeader.Hash значение Hash256
612               Записывает в FileHeader.HashType значение FileHeader.Hash.IsEmpty() ? NAME_None : NAME_SHA256
615           Если (JsonFileHeader->HasField(TEXT("uniqueFilename")))
617             Записывает в FileHeader.DLName значение JsonFileHeader->GetStringField(TEXT("uniqueFilename"))
619           Если (JsonFileHeader->HasField(TEXT("filename")))
621             Записывает в FileHeader.FileName значение JsonFileHeader->GetStringField(TEXT("filename"))
623           Если (JsonFileHeader->HasField(TEXT("length")))
625             Записывает в FileHeader.FileSize значение FMath::TruncToInt(JsonFileHeader->GetNumberField(TEXT("length")))
627           Если (JsonFileHeader->HasField(TEXT("URL")))
629             Записывает в FileHeader.URL значение GetBaseUrl() + EnumerateFilesUrl + TEXT("/") + JsonFileHeader->GetStringField(TEXT("URL"))
632           Если (FileHeader.FileName.IsEmpty())
634             Записывает в FileHeader.FileName значение FileHeader.DLName
637           Если (FileHeader.Hash.IsEmpty() || (FileHeader.DLName.IsEmpty() && FileHeader.URL.IsEmpty()) || FileHeader.HashType == NAME_None)
641             Вызывает UE_LOGF(LogHTTPChunkInstaller, Warning, "Invalid file entry hash=%ls hashType=%ls dlname=%ls filename=%ls URL=%ls", *FileHeader.Hash, *FileHeader.HashType.ToString(), *FileHeader.DLName, *FileHeader.FileName, *FileHeader.URL)
648           Иначе
650             Объявляет — int32 FoundIdx = INDEX_NONE;
651             Цикл — for (int32 Idx = 0; Idx < FileHeaders.Num(); Idx++)
653               Объявляет — const FCloudHeader& ExistingFile = FileHeaders[Idx];
654               Если (ExistingFile.DLName == FileHeader.DLName)
656                 Записывает в FoundIdx значение Idx
657                 Выходит из ближайшего цикла или switch — break;
660             Если (FoundIdx != INDEX_NONE)
662               Записывает в FileHeaders[FoundIdx] значение FileHeader
664             Иначе
666               Вызывает FileHeaders.Add(FileHeader)
672     Записывает в bResult значение true
675 Иначе
677   Если (HttpResponse.IsValid())
679     Записывает в ErrorStr значение FText::Format(LOCTEXT("HttpResponseFromUrl", "HTTP {0} response from {1}"), FText::AsNumber(HttpResponse->GetResponseCode()), FText::FromString(HttpResponse->GetURL())).ToString()
683   Иначе
685     Записывает в ErrorStr значение FText::Format(LOCTEXT("HttpResponse_Failed", "Connection to {0} failed"), FText::FromString(HttpRequest->GetURL())).ToString()
689 Если (!ErrorStr.IsEmpty())
691   Вызывает UE_LOGF(LogHTTPChunkInstaller, Warning, "EnumerateFiles request failed. %ls", *ErrorStr)
693 Иначе
696   Вызывает DeleteCachedFiles(true)
699 Вызывает TriggerOnEnumerateFilesCompleteDelegates(bResult)
```

<a id="sym-649752"></a>

## FOnlineTitleFileHttp::ReadFile_HttpRequestComplete

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 705 · function

```
void FOnlineTitleFileHttp::ReadFile_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 705–758

```
707 Объявляет — bool bResult = false;
708 Объявляет — FString ResponseStr, ErrorStr;
711 Объявляет — FPendingFileRequest PendingRequest = FileRequests.FindChecked(HttpRequest);
712 Вызывает FileRequests.Remove(HttpRequest)
714 Вызывает FileProgressRequestsMap.Remove(HttpRequest)
715 Вызывает HttpRequest->OnRequestProgress64().Unbind()
718 Объявляет — FCloudEntry* CloudFile = GetCloudFile(PendingRequest.FileName, true);
719 Записывает в CloudFile->AsyncState значение ECloudAsyncTaskState::Failed
720 Вызывает CloudFile->Data.Empty()
722 Если (HttpResponse.IsValid() && EHttpResponseCodes::IsOk(HttpResponse->GetResponseCode()))
724   Вызывает UE_LOGF(LogHTTPChunkInstaller, Verbose, "ReadFile request complete. url=%ls code=%d", *HttpRequest->GetURL(), HttpResponse->GetResponseCode())
728   Записывает в CloudFile->AsyncState значение ECloudAsyncTaskState::Done
729   Записывает в CloudFile->Data значение HttpResponse->GetContent()
731   Если (bCacheFiles)
734     Вызывает SaveCloudFileToDisk(CloudFile->FileName, CloudFile->Data)
737   Записывает в bResult значение true
739 Иначе
741   Если (HttpResponse.IsValid())
743     Записывает в ErrorStr значение FText::Format(LOCTEXT("HttpResponseFromUrl", "HTTP {0} response from {1}"), FText::AsNumber(HttpResponse->GetResponseCode()), FText::FromString(HttpResponse->GetURL())).ToString()
747   Иначе
749     Записывает в ErrorStr значение FText::Format(LOCTEXT("HttpResponse_Failed", "Connection to {0} failed"), FText::FromString(HttpRequest->GetURL())).ToString()
753 Если (!ErrorStr.IsEmpty())
755   Вызывает UE_LOGF(LogHTTPChunkInstaller, Warning, "EnumerateFiles request failed. %ls", *ErrorStr)
757 Вызывает TriggerOnReadFileCompleteDelegates(bResult, PendingRequest.FileName)
```

<a id="sym-649753"></a>

## FOnlineTitleFileHttp::ReadFile_HttpRequestProgress

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 763 · function

```
void FOnlineTitleFileHttp::ReadFile_HttpRequestProgress(FHttpRequestPtr HttpRequest,uint64 BytesSent,uint64 BytesReceived)
```

AST · строки 763–768

```
765 Объявляет — FPendingFileRequest PendingRequest = FileProgressRequestsMap.FindChecked(HttpRequest);
767 Вызывает TriggerOnReadFileProgressDelegates(PendingRequest.FileName, BytesReceived)
```

<a id="sym-649754"></a>

## FOnlineTitleFileHttp::GetCloudFile

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 778 · function

```
FCloudEntry * FOnlineTitleFileHttp::GetCloudFile(const FString & FileName,bool bCreateIfMissing)
```

AST · строки 778–794

```
780 Объявляет — FCloudEntry* CloudFile = NULL;
781 Цикл — for (int Idx = 0; Idx < Files.Num(); Idx++)
783   Если (Files[Idx].FileName == FileName)
785     Записывает в CloudFile значение &Files[Idx]
786     Выходит из ближайшего цикла или switch — break;
789 Если (CloudFile == NULL && bCreateIfMissing)
791   Записывает в CloudFile значение new(Files)FCloudEntry(FileName)
793 Возвращает CloudFile
```

<a id="sym-649755"></a>

## FOnlineTitleFileHttp::GetCloudFileHeader

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 803 · function

```
FCloudHeader * FOnlineTitleFileHttp::GetCloudFileHeader(const FString & FileName)
```

AST · строки 803–817

```
805 Объявляет — FCloudHeader* CloudFileHeader = NULL;
807 Цикл — for (int Idx = 0; Idx < FileHeaders.Num(); Idx++)
809   Если (FileHeaders[Idx].DLName == FileName)
811     Записывает в CloudFileHeader значение &FileHeaders[Idx]
812     Выходит из ближайшего цикла или switch — break;
816 Возвращает CloudFileHeader
```

<a id="sym-649756"></a>

## FOnlineTitleFileHttp::GetLocalFilePath

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 826 · function

```
FString FOnlineTitleFileHttp::GetLocalFilePath(const FString & FileName)
```

AST · строки 826–829

```
828 Возвращает GetLocalCachePath() + FileName
```

<a id="sym-649757"></a>

## FOnlineTitleFileHttp::GetLocalCachePath

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 834 · function

```
FString FOnlineTitleFileHttp::GetLocalCachePath()
```

AST · строки 834–837

```
836 Возвращает FPaths::ProjectPersistentDownloadDir() / TEXT("EMS/")
```

<a id="sym-649758"></a>

## FOnlineTitleFileHttp::SaveCloudFileToDisk

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 845 · function

```
void FOnlineTitleFileHttp::SaveCloudFileToDisk(const FString & Filename,const TArray<uint8> & Data)
```

AST · строки 845–860

```
848 Объявляет — FString LocalFilePath = GetLocalFilePath(Filename);
849 Объявляет — bool bSavedLocal = FFileHelper::SaveArrayToFile(Data, *LocalFilePath);
850 Если (bSavedLocal)
852   Вызывает UE_LOGF(LogHTTPChunkInstaller, Verbose, "WriteUserFile request complete. Local file cache updated =%ls", *LocalFilePath)
855 Иначе
857   Вызывает UE_LOGF(LogHTTPChunkInstaller, Warning, "WriteUserFile request complete. Local file cache failed to update =%ls", *LocalFilePath)
```

<a id="sym-649759"></a>

## FOnlineTitleFileHttp::FOnlineTitleFileHttp

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 865 · prototype

```
FOnlineTitleFileHttp::FOnlineTitleFileHttp()
```

Явное объявление · строки 865–865

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-649760"></a>

## FOnlineTitleFileHttp::GetBaseUrl

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 872 · function

```
FString FOnlineTitleFileHttp::GetBaseUrl()
```

AST · строки 872–875

```
874 Возвращает TEXT("http://") + BaseUrl + TEXT("/")
```

<a id="sym-649761"></a>

## FOnlineTitleFileHttp::FPendingFileRequest::FPendingFileRequest

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 886 · function

```
FOnlineTitleFileHttp::FPendingFileRequest::FPendingFileRequest(const FString & InFileName=FString (TEXT ("")))
```

AST · строки 886–890

```
887 Инициализирует — : FileName(InFileName)
888 Пустое тело функции.
```

<a id="sym-649762"></a>

## FOnlineTitleFileHttp::FPendingFileRequest::operator ==

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 895 · function

```
bool FOnlineTitleFileHttp::FPendingFileRequest::operator ==(const FPendingFileRequest & Other) const
```

Результат определяет оператор == для левого операнда FileName и правого операнда Other.FileName.

AST · строки 895–898

```
897 Возвращает FileName == Other.FileName
```

<a id="sym-649763"></a>

## FOnlineTitleFileHttp::FTitleAsyncReadData::FTitleAsyncReadData

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 924 · function

```
FOnlineTitleFileHttp::FTitleAsyncReadData::FTitleAsyncReadData()
```

AST · строки 924–927

```
924 Инициализирует — : LastBytesRead(0), AsyncTask(nullptr)
927 Пустое тело функции.
```

<a id="sym-649764"></a>

## FOnlineTitleFileHttp::FTitleAsyncReadData::operator ==

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 929 · function

```
bool FOnlineTitleFileHttp::FTitleAsyncReadData::operator ==(const FTitleAsyncReadData & Other) const
```

AST · строки 929–932

```
931 Возвращает Filename == Other.Filename && AsyncTask == Other.AsyncTask
```

<a id="sym-649765"></a>

## FChunkSearchVisitor::FChunkSearchVisitor

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 944 · function

```
FChunkSearchVisitor::FChunkSearchVisitor()
```

AST · строки 944–945

```
945 Пустое тело функции.
```

<a id="sym-649766"></a>

## FChunkSearchVisitor::Visit

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 947 · function

```
bool FChunkSearchVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 947–958

```
949 Если (bIsDirectory == false)
951   Объявляет — FString Filename(FilenameOrDirectory);
952   Если (FPaths::GetBaseFilename(Filename).MatchesWildcard("*.manifest"))
954     Вызывает PakManifests.AddUnique(Filename)
957 Возвращает true
```

<a id="sym-649767"></a>

## FHTTPChunkInstall::FHTTPChunkInstall

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 962 · function

```
FHTTPChunkInstall::FHTTPChunkInstall()
```

AST · строки 962–973

```
963 Инициализирует — : InstallingChunkID(-1) , InstallerState(ChunkInstallState::Setup) , InstallSpeed(EChunkInstallSpeed::Fast) , bFirstRun(true) , bSystemInitialised(false) #if !UE_BUILD_SHIPPING , bDebugNoInstalledRequired(false)
971 Пустое тело функции.
```

<a id="sym-649768"></a>

## FHTTPChunkInstall::~FHTTPChunkInstall

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 976 · function

```
FHTTPChunkInstall::~FHTTPChunkInstall()
```

AST · строки 976–983

```
978 Если (InstallService.IsValid())
980   Вызывает InstallService->CancelInstall()
981   Вызывает InstallService.Reset()
```

<a id="sym-649769"></a>

## FHTTPChunkInstall::Tick

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 985 · function

```
bool FHTTPChunkInstall::Tick(float DeltaSeconds)
```

AST · строки 985–1192

```
987 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHTTPChunkInstall_Tick)
989 Если (!bSystemInitialised)
991   Вызывает InitialiseSystem()
994 Выбор ветви — switch (InstallerState)
996   Ветка ChunkInstallState::Setup
998     Вызывает check(OnlineTitleFile.IsValid())
999     Записывает в EnumFilesCompleteHandle значение OnlineTitleFile->AddOnEnumerateFilesCompleteDelegate_Handle(FOnEnumerateFilesCompleteDelegate::CreateRaw(this,&FHTTPChunkInstall::OSSEnumerateFilesComplete))
1000     Записывает в ReadFileCompleteHandle значение OnlineTitleFile->AddOnReadFileCompleteDelegate_Handle(FOnReadFileCompleteDelegate::CreateRaw(this,&FHTTPChunkInstall::OSSReadFileComplete))
1001     Вызывает ChunkSetupTask.SetupWork(BPSModule, InstallDir, ContentDir, HoldingDir, MountedPaks)
1002     Вызывает ChunkSetupTaskThread.Reset(FRunnableThread::Create(&ChunkSetupTask, TEXT("Chunk discovery thread")))
1003     Записывает в InstallerState значение ChunkInstallState::SetupWait
1004     Выходит из ближайшего цикла или switch — break;
1005   Ветка ChunkInstallState::SetupWait
1007     Если (ChunkSetupTask.IsDone())
1009       Вызывает ChunkSetupTaskThread->WaitForCompletion()
1010       Вызывает ChunkSetupTaskThread.Reset()
1011       Цикл — for (auto It = ChunkSetupTask.InstalledChunks.CreateConstIterator(); It; ++It)
1013         Вызывает UE_LOGF(LogHTTPChunkInstaller, Log, "Adding Chunk %d to installed manifests", It.Key())
1014         Вызывает InstalledManifests.Add(It.Key(), It.Value())
1016       Цикл — for (auto It = ChunkSetupTask.HoldingChunks.CreateConstIterator(); It; ++It)
1018         Вызывает UE_LOGF(LogHTTPChunkInstaller, Log, "Adding Chunk %d to holding manifests", It.Key())
1019         Вызывает PrevInstallManifests.Add(It.Key(), It.Value())
1021       Вызывает MountedPaks.Append(ChunkSetupTask.MountedPaks)
1022       Записывает в InstallerState значение ChunkInstallState::QueryRemoteManifests
1024     Выходит из ближайшего цикла или switch — break;
1025   Ветка ChunkInstallState::QueryRemoteManifests
1028     Вызывает check(OnlineTitleFile.IsValid())
1029     Вызывает OnlineTitleFile->ClearFiles()
1030     Записывает в InstallerState значение ChunkInstallState::RequestingTitleFiles
1031     Вызывает UE_LOGF(LogHTTPChunkInstaller, Log, "Enumerating manifest files")
1032     Вызывает OnlineTitleFile->EnumerateFiles()
1033     Выходит из ближайшего цикла или switch — break;
1034   Ветка ChunkInstallState::SearchTitleFiles
1036     Объявляет — FString CleanName;
1037     Объявляет — TArray<FCloudHeader> FileList;
1038     Вызывает TitleFilesToRead.Reset()
1039     Вызывает RemoteManifests.Reset()
1040     Вызывает ExpectedChunks.Empty()
1041     Вызывает OnlineTitleFile->GetFileList(FileList)
1042     Цикл — for (int32 FileIndex = 0, FileCount = FileList.Num(); FileIndex < FileCount; ++FileIndex)
1044       Если (FileList[FileIndex].FileName.MatchesWildcard(TEXT("*.manifest")))
1046         Вызывает UE_LOGF(LogHTTPChunkInstaller, Log, "Found manifest %ls", *FileList[FileIndex].FileName)
1047         Вызывает TitleFilesToRead.Add(FileList[FileIndex])
1050     Записывает в InstallerState значение ChunkInstallState::ReadTitleFiles
1051     Выходит из ближайшего цикла или switch — break;
1052   Ветка ChunkInstallState::ReadTitleFiles
1054     Если (TitleFilesToRead.Num() > 0 && InstallSpeed != EChunkInstallSpeed::Paused)
1056       Если (!IsDataInFileCache(TitleFilesToRead[0].Hash))
1058         Вызывает UE_LOGF(LogHTTPChunkInstaller, Log, "Reading manifest %ls from remote source", *TitleFilesToRead[0].FileName)
1059         Записывает в InstallerState значение ChunkInstallState::WaitingOnRead
1060         Вызывает OnlineTitleFile->ReadFile(TitleFilesToRead[0].DLName)
1062       Иначе
1064         Записывает в InstallerState значение ChunkInstallState::ReadComplete
1067     Иначе
1069       Записывает в InstallerState значение ChunkInstallState::PostSetup
1071     Выходит из ближайшего цикла или switch — break;
1072   Ветка ChunkInstallState::ReadComplete
1074     Вызывает FileContentBuffer.Reset()
1075     Объявляет — bool bReadOK = false;
1076     Объявляет — bool bAlreadyLoaded = ManifestsInMemory.Contains(TitleFilesToRead[0].Hash);
1077     Если (!IsDataInFileCache(TitleFilesToRead[0].Hash))
1079       Записывает в bReadOK значение OnlineTitleFile->GetFileContents(TitleFilesToRead[0].DLName, FileContentBuffer)
1080       Если (bReadOK)
1082         Вызывает AddDataToFileCache(TitleFilesToRead[0].Hash, FileContentBuffer)
1085     Иначе
1085       Если (!bAlreadyLoaded)
1087         Записывает в bReadOK значение GetDataFromFileCache(TitleFilesToRead[0].Hash, FileContentBuffer)
1088         Если (!bReadOK)
1090           Вызывает RemoveDataFromFileCache(TitleFilesToRead[0].Hash)
1093     Если (bReadOK)
1095       Если (!bAlreadyLoaded)
1097         Вызывает ParseTitleFileManifest(TitleFilesToRead[0].Hash)
1100       Вызывает TitleFilesToRead.RemoveAt(0)
1102     Если (TitleFilesToRead.Num() == 0)
1104       Если (bFirstRun)
1106         Вызывает ChunkMountTask.SetupWork(BPSModule, ContentDir, MountedPaks, ExpectedChunks)
1107         Вызывает ChunkMountTaskThread.Reset(FRunnableThread::Create(&ChunkMountTask, TEXT("Chunk mounting thread")))
1109       Записывает в InstallerState значение ChunkInstallState::PostSetup
1111     Иначе
1113       Записывает в InstallerState значение ChunkInstallState::ReadTitleFiles
1115     Выходит из ближайшего цикла или switch — break;
1116   Ветка ChunkInstallState::EnterOfflineMode
1118     Цикл — for (auto It = InstalledManifests.CreateConstIterator(); It; ++It)
1120       Вызывает ExpectedChunks.Add(It.Key())
1122     Вызывает ChunkMountTask.SetupWork(BPSModule, ContentDir, MountedPaks, ExpectedChunks)
1123     Вызывает ChunkMountTaskThread.Reset(FRunnableThread::Create(&ChunkMountTask, TEXT("Chunk mounting thread")))
1124     Записывает в InstallerState значение ChunkInstallState::PostSetup
1125     Выходит из ближайшего цикла или switch — break;
1126   Ветка ChunkInstallState::PostSetup
1128     Если (bFirstRun)
1130       Если (ChunkMountTask.IsDone())
1132         Вызывает ChunkMountTaskThread->WaitForCompletion()
1133         Вызывает ChunkMountTaskThread.Reset()
1134         Вызывает MountedPaks.Append(ChunkMountTask.MountedPaks)
1135         Вызывает UE_LOGF(LogHTTPChunkInstaller, Log, "Completed First Run")
1136         Записывает в bFirstRun значение false
1137         Если (PriorityQueue.Num() == 0)
1139           Вызывает SetInstallSpeed(EChunkInstallSpeed::Paused)
1143     Иначе
1145       Записывает в InstallerState значение ChunkInstallState::Idle
1147     Выходит из ближайшего цикла или switch — break;
1148   Ветка ChunkInstallState::Idle
1150     Вызывает UpdatePendingInstallQueue()
1151     Выходит из ближайшего цикла или switch — break;
1152   Ветка ChunkInstallState::CopyToContent
1154     Если (!ChunkCopyInstall.IsDone() || !InstallService->IsComplete())
1156       Выходит из ближайшего цикла или switch — break;
1158     Вызывает check(InstallingChunkID != -1)
1159     Если (InstallService.IsValid())
1161       Вызывает InstallService.Reset()
1163     Вызывает ChunkCopyInstallThread.Reset()
1164     Вызывает check(RemoteManifests.Find(InstallingChunkID))
1165     Вызывает UE_LOGF(LogHTTPChunkInstaller, Log, "Adding Chunk %d to installed manifests", InstallingChunkID)
1166     Вызывает InstalledManifests.Add(InstallingChunkID, InstallingChunkManifest)
1167     Вызывает UE_LOGF(LogHTTPChunkInstaller, Log, "Removing Chunk %d from remote manifests", InstallingChunkID)
1168     Вызывает RemoteManifests.Remove(InstallingChunkID, InstallingChunkManifest)
1169     Вызывает MountedPaks.Append(ChunkCopyInstall.MountedPaks)
1170     Если (!RemoteManifests.Contains(InstallingChunkID))
1174       Вызывает InstallDelegate.Broadcast(InstallingChunkID, true)
1176     Вызывает EndInstall()
1178     Выходит из ближайшего цикла или switch — break;
1179   Ветка ChunkInstallState::Installing
1180   Ветка ChunkInstallState::RequestingTitleFiles
1181   Ветка ChunkInstallState::WaitingOnRead
1182   Ветка default
1183     Выходит из ближайшего цикла или switch — break;
1186 Если (OnlineTitleFileHttp.IsValid())
1188   Вызывает static_cast<FOnlineTitleFileHttp*>(OnlineTitleFileHttp.Get())->Tick(DeltaSeconds)
1191 Возвращает true
```

<a id="sym-649770"></a>

## FHTTPChunkInstall::UpdatePendingInstallQueue

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 1194 · function

```
void FHTTPChunkInstall::UpdatePendingInstallQueue()
```

AST с фрагментами · строки 1194–1247

```
1196 Если (InstallingChunkID != -1 #if !UE_BUILD_SHIPPING || bDebugNoInstalledRequired #endif )
1202   Завершает вызов без значения
1205 Вызывает check(!InstallService.IsValid())
1206 Объявляет — bool bPatch = false;
1207 Цикл с условием — while (PriorityQueue.Num() > 0 && InstallerState != ChunkInstallState::Installing)
1209   Объявляет — const FChunkPrio& NextChunk = PriorityQueue[0];
1210   Объявляет — TArray<IBuildManifestPtr> FoundChunkManifests;
1211   Вызывает RemoteManifests.MultiFind(NextChunk.ChunkID, FoundChunkManifests)
1212   Если (FoundChunkManifests.Num() > 0)
1214     Объявляет — auto ChunkManifest = FoundChunkManifests[0];
1215     Объявляет — auto ChunkIDField = ChunkManifest->GetCustomField(TEXT("ChunkID"));
1216     Если (ChunkIDField.IsValid())
1218       Вызывает BeginChunkInstall(NextChunk.ChunkID, ChunkManifest, FindPreviousInstallManifest(ChunkManifest))
1220     Иначе
1222       Вызывает PriorityQueue.RemoveAt(0)
1225   Иначе
1227     Вызывает PriorityQueue.RemoveAt(0)
1230 Если (InstallingChunkID == -1)
1233   Цикл — for (auto It = RemoteManifests.CreateConstIterator(); It; ++It)
1235     Если (It)
1237       Объявляет — IBuildManifestPtr ChunkManifest = It.Value();
1238       Объявляет — auto ChunkIDField = ChunkManifest->GetCustomField(TEXT("ChunkID"));
1239       Если (ChunkIDField.IsValid())
1241         Вызывает BeginChunkInstall(ChunkIDField->AsInteger(), ChunkManifest, FindPreviousInstallManifest(ChunkManifest))
1242         Завершает вызов без значения
```

<a id="sym-649771"></a>

## FHTTPChunkInstall::GetChunkLocation

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 1250 · function

```
EChunkLocation::Type FHTTPChunkInstall::GetChunkLocation(uint32 ChunkID)
```

AST · строки 1250–1284

```
1252 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1253   Если (bDebugNoInstalledRequired)
1255     Возвращает EChunkLocation::BestLocation
1260 Если (ChunkID == 0)
1262   Возвращает EChunkLocation::BestLocation
1265 Если (bFirstRun || !bSystemInitialised)
1268   Возвращает EChunkLocation::NotAvailable
1270 Объявляет — TArray<IBuildManifestPtr> FoundManifests;
1271 Вызывает RemoteManifests.MultiFind(ChunkID, FoundManifests)
1272 Если (FoundManifests.Num() > 0)
1274   Возвращает EChunkLocation::NotAvailable
1277 Вызывает InstalledManifests.MultiFind(ChunkID, FoundManifests)
1278 Если (FoundManifests.Num() > 0)
1280   Возвращает EChunkLocation::BestLocation
1283 Возвращает EChunkLocation::DoesNotExist
```

<a id="sym-649772"></a>

## FHTTPChunkInstall::GetChunkProgress

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 1287 · function

```
float FHTTPChunkInstall::GetChunkProgress(uint32 ChunkID,EChunkProgressReportingType::Type ReportType)
```

AST · строки 1287–1326

```
1289 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1290   Если (bDebugNoInstalledRequired)
1292     Возвращает 100.f
1297 Если (ChunkID == 0)
1299   Возвращает 100.f
1302 Если (bFirstRun || !bSystemInitialised)
1305   Возвращает 0.f
1307 Объявляет — TArray<IBuildManifestPtr> FoundManifests;
1308 Вызывает RemoteManifests.MultiFind(ChunkID, FoundManifests)
1309 Если (FoundManifests.Num() > 0)
1311   Объявляет — float Progress = 0;
1312   Если (InstallingChunkID == ChunkID && InstallService.IsValid())
1314     Записывает в Progress значение InstallService->GetUpdateProgress()
1316   Возвращает Progress / FoundManifests.Num()
1319 Вызывает InstalledManifests.MultiFind(ChunkID, FoundManifests)
1320 Если (FoundManifests.Num() > 0)
1322   Возвращает 100.f
1325 Возвращает 0.f
```

<a id="sym-649773"></a>

## FHTTPChunkInstall::OSSEnumerateFilesComplete

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 1328 · function

```
void FHTTPChunkInstall::OSSEnumerateFilesComplete(bool bSuccess)
```

AST · строки 1328–1331

```
1330 Записывает в InstallerState значение bSuccess ? ChunkInstallState::SearchTitleFiles : ChunkInstallState::EnterOfflineMode
```

<a id="sym-649774"></a>

## FHTTPChunkInstall::OSSReadFileComplete

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 1333 · function

```
void FHTTPChunkInstall::OSSReadFileComplete(bool bSuccess,const FString & Filename)
```

AST · строки 1333–1336

```
1335 Записывает в InstallerState значение bSuccess ? ChunkInstallState::ReadComplete : ChunkInstallState::EnterOfflineMode
```

<a id="sym-649775"></a>

## FHTTPChunkInstall::OSSInstallComplete

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 1338 · function

```
void FHTTPChunkInstall::OSSInstallComplete(const IBuildInstallerRef & Installer)
```

AST · строки 1338–1389

```
1340 Если (Installer->CompletedSuccessfully())
1342   Если (!ensure(Installer->GetConfiguration().InstallerActions.Num() > 0))
1344     Вызывает EndInstall()
1345     Завершает вызов без значения
1348   Объявляет — IBuildManifestRef BuildManifest = Installer->GetConfiguration().InstallerActions[0].GetInstallManifest();
1352   Объявляет — FString ManifestName;
1353   Объявляет — FString ChunkFdrName;
1354   Объявляет — uint32 ChunkID;
1355   Объявляет — bool bIsPatch;
1356   Если (!BuildChunkFolderName(BuildManifest, ChunkFdrName, ManifestName, ChunkID, bIsPatch))
1359     Вызывает EndInstall()
1360     Завершает вызов без значения
1362   Вызывает UE_LOGF(LogHTTPChunkInstaller, Log, "Chunk %d install complete, preparing to copy to content directory", ChunkID)
1363   Объявляет — FString ManifestPath = FPaths::Combine(*InstallDir, *ChunkFdrName, *ManifestName);
1364   Объявляет — FString HoldingManifestPath = FPaths::Combine(*HoldingDir, *ChunkFdrName, *ManifestName);
1365   Объявляет — FString SrcDir = FPaths::Combine(*InstallDir, *ChunkFdrName);
1366   Объявляет — FString DestDir = FPaths::Combine(*ContentDir, *ChunkFdrName);
1367   Объявляет — bool bCopyDir = InstallDir != ContentDir;
1368   Объявляет — TArray<IBuildManifestPtr> FoundManifests;
1369   Вызывает InstalledManifests.MultiFind(ChunkID, FoundManifests)
1370   Перебор — for (const auto& It : FoundManifests)
1372     Объявляет — auto FoundPatchField = It->GetCustomField(TEXT("bIsPatch"));
1373     Объявляет — bool bFoundPatch = FoundPatchField.IsValid() ? FoundPatchField->AsString() == TEXT("true") : false;
1374     Если (bFoundPatch == bIsPatch)
1376       Записывает в bCopyDir значение false
1379   Вызывает ChunkCopyInstall.SetupWork(ManifestPath, HoldingManifestPath, SrcDir, DestDir, BPSModule, BuildManifest, MountedPaks, bCopyDir)
1380   Вызывает UE_LOGF(LogHTTPChunkInstaller, Log, "Copying Chunk %d to content directory", ChunkID)
1381   Вызывает ChunkCopyInstallThread.Reset(FRunnableThread::Create(&ChunkCopyInstall, TEXT("Chunk Install Copy Thread")))
1382   Записывает в InstallerState значение ChunkInstallState::CopyToContent
1384 Иначе
1387   Вызывает EndInstall()
```

<a id="sym-649776"></a>

## FHTTPChunkInstall::ParseTitleFileManifest

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 1391 · function

```
void FHTTPChunkInstall::ParseTitleFileManifest(const FString & ManifestFileHash)
```

AST · строки 1391–1469

```
1393 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1394   Если (bDebugNoInstalledRequired)
1397     Завершает вызов без значения
1400 Объявляет — auto RemoteManifest = BPSModule->MakeManifestFromData(FileContentBuffer);
1401 Если (!RemoteManifest.IsValid())
1403   Вызывает UE_LOGF(LogHTTPChunkInstaller, Warning, "Manifest was invalid")
1404   Завершает вызов без значения
1406 Объявляет — auto RemoteChunkIDField = RemoteManifest->GetCustomField(TEXT("ChunkID"));
1407 Если (!RemoteChunkIDField.IsValid())
1409   Вызывает UE_LOGF(LogHTTPChunkInstaller, Warning, "Manifest ChunkID was invalid or missing")
1410   Завершает вызов без значения
1413 Объявляет — uint32 ChunkID = (uint32)RemoteChunkIDField->AsInteger();
1414 Вызывает ExpectedChunks.Add(ChunkID)
1415 Объявляет — TArray<IBuildManifestPtr> FoundManifests;
1416 Вызывает InstalledManifests.MultiFind(ChunkID, FoundManifests)
1417 Объявляет — uint32 FoundCount = FoundManifests.Num();
1418 Если (FoundCount > 0)
1420   Объявляет — auto RemotePatchManifest = RemoteManifest->GetCustomField(TEXT("bIsPatch"));
1421   Объявляет — auto RemoteVersion = RemoteManifest->GetVersionString();
1422   Объявляет — bool bRemoteIsPatch = RemotePatchManifest.IsValid() ? RemotePatchManifest->AsString() == TEXT("true") : false;
1423   Цикл — for (uint32 FoundIndex = 0; FoundIndex < FoundCount; ++FoundIndex)
1425     Объявляет — const auto& InstalledManifest = FoundManifests[FoundIndex];
1426     Объявляет — auto InstalledVersion = InstalledManifest->GetVersionString();
1427     Объявляет — auto InstallPatchManifest = InstalledManifest->GetCustomField(TEXT("bIsPatch"));
1428     Объявляет — bool bInstallIsPatch = InstallPatchManifest.IsValid() ? InstallPatchManifest->AsString() == TEXT("true") : false;
1429     Если (InstalledVersion != RemoteVersion && bInstallIsPatch == bRemoteIsPatch)
1431       Вызывает UE_LOGF(LogHTTPChunkInstaller, Log, "Adding Chunk %d to remote manifests", ChunkID)
1432       Вызывает RemoteManifests.Add(ChunkID, RemoteManifest)
1433       Если (!ManifestFileHash.IsEmpty())
1435         Вызывает ManifestsInMemory.Add(ManifestFileHash)
1438       Если (bFirstRun)
1441         Объявляет — FString ChunkFdrName;
1442         Объявляет — FString ManifestName;
1443         Объявляет — bool bIsPatch;
1444         Если (BuildChunkFolderName(InstalledManifest.ToSharedRef(), ChunkFdrName, ManifestName, ChunkID, bIsPatch))
1446           Объявляет — FString ManifestPath = FPaths::Combine(*ContentDir, *ChunkFdrName, *ManifestName);
1447           Объявляет — FString HoldingPath = FPaths::Combine(*HoldingDir, *ChunkFdrName, *ManifestName);
1448           Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
1449           Вызывает PlatformFile.CreateDirectoryTree(*FPaths::Combine(*HoldingDir, *ChunkFdrName))
1450           Вызывает PlatformFile.MoveFile(*HoldingPath, *ManifestPath)
1452         Вызывает UE_LOGF(LogHTTPChunkInstaller, Log, "Adding Chunk %d to previous installed manifests", ChunkID)
1453         Вызывает PrevInstallManifests.Add(ChunkID, InstalledManifest)
1454         Вызывает UE_LOGF(LogHTTPChunkInstaller, Log, "Removing Chunk %d from installed manifests", ChunkID)
1455         Вызывает InstalledManifests.Remove(ChunkID, InstalledManifest)
1460 Иначе
1462   Вызывает UE_LOGF(LogHTTPChunkInstaller, Log, "Adding Chunk %d to remote manifests", ChunkID)
1463   Вызывает RemoteManifests.Add(ChunkID, RemoteManifest)
1464   Если (!ManifestFileHash.IsEmpty())
1466     Вызывает ManifestsInMemory.Add(ManifestFileHash)
```

<a id="sym-649777"></a>

## FHTTPChunkInstall::BuildChunkFolderName

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 1471 · function

```
bool FHTTPChunkInstall::BuildChunkFolderName(IBuildManifestRef Manifest,FString & ChunkFdrName,FString & ManifestName,uint32 & ChunkID,bool & bIsPatch)
```

AST · строки 1471–1490

```
1473 Объявляет — auto ChunkIDField = Manifest->GetCustomField(TEXT("ChunkID"));
1474 Объявляет — auto ChunkPatchField = Manifest->GetCustomField(TEXT("bIsPatch"));
1476 Если (!ChunkIDField.IsValid())
1478   Возвращает false
1480 Записывает в ChunkID значение ChunkIDField->AsInteger()
1481 Записывает в bIsPatch значение ChunkPatchField.IsValid() ? ChunkPatchField->AsString() == TEXT("true") : false
1482 Записывает в ManifestName значение FString::Printf(TEXT("chunk_%u"), ChunkID)
1483 Если (bIsPatch)
1485   Обновляет ManifestName операцией += с TEXT("_patch")
1487 Обновляет ManifestName операцией += с TEXT(".manifest")
1488 Записывает в ChunkFdrName значение FString::Printf(TEXT("%s%d"), !bIsPatch ? TEXT("base") : TEXT("patch"), ChunkID)
1489 Возвращает true
```

<a id="sym-649778"></a>

## FHTTPChunkInstall::PrioritizeChunk

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 1492 · function

```
bool FHTTPChunkInstall::PrioritizeChunk(uint32 ChunkID,EChunkPriority::Type Priority)
```

AST · строки 1492–1507

```
1494 Объявляет — int32 FoundIndex;
1495 Вызывает PriorityQueue.Find(FChunkPrio(ChunkID, Priority), FoundIndex)
1496 Если (FoundIndex != INDEX_NONE)
1498   Вызывает PriorityQueue.RemoveAt(FoundIndex)
1501 Если (Priority != EChunkPriority::Low)
1503   Вызывает PriorityQueue.AddUnique(FChunkPrio(ChunkID, Priority))
1504   Вызывает PriorityQueue.Sort()
1506 Возвращает true
```

<a id="sym-649779"></a>

## FHTTPChunkInstall::BeginChunkInstall

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 1509 · function

```
void FHTTPChunkInstall::BeginChunkInstall(uint32 ChunkID,IBuildManifestPtr ChunkManifest,IBuildManifestPtr PrevInstallChunkManifest)
```

AST · строки 1509–1546

```
1511 Вызывает check(ChunkManifest->GetCustomField(TEXT("ChunkID")).IsValid())
1512 Записывает в InstallingChunkID значение ChunkID
1513 Вызывает check(ChunkID > 0)
1514 Записывает в InstallingChunkManifest значение ChunkManifest
1515 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
1516 Объявляет — auto PatchField = ChunkManifest->GetCustomField(TEXT("bIsPatch"));
1517 Объявляет — bool bIsPatch = PatchField.IsValid() ? PatchField->AsString() == TEXT("true") : false;
1518 Объявляет — auto ChunkFolderName = FString::Printf(TEXT("%s%d"),!bIsPatch ? TEXT("base") : TEXT("patch"), InstallingChunkID);
1519 Объявляет — auto ChunkInstallDir = FPaths::Combine(*InstallDir,*ChunkFolderName);
1520 Объявляет — auto ChunkStageDir = FPaths::Combine(*StageDir,*ChunkFolderName);
1521 Если (!PlatformFile.DirectoryExists(*ChunkStageDir))
1523   Вызывает PlatformFile.CreateDirectoryTree(*ChunkStageDir)
1525 Если (!PlatformFile.DirectoryExists(*ChunkInstallDir))
1527   Вызывает PlatformFile.CreateDirectoryTree(*ChunkInstallDir)
1530 Объявляет — TArray<BuildPatchServices::FInstallerAction> InstallerActions;
1531 Вызывает InstallerActions.Add(BuildPatchServices::FInstallerAction::MakeInstallOrUpdate(PrevInstallChunkManifest, ChunkManifest.ToSharedRef(), TSet<FString>()))
1533 Объявляет — BuildPatchServices::FBuildInstallerConfiguration Configuration(MoveTemp(InstallerActions));
1534 Записывает в Configuration.StagingDirectory значение ChunkStageDir
1535 Записывает в Configuration.CloudDirectories значение { CloudDir + TEXT("/") + CloudDirectory }
1536 Записывает в Configuration.InstallDirectory значение ChunkInstallDir
1538 Вызывает UE_LOGF(LogHTTPChunkInstaller,Log,"Starting Chunk %d install",InstallingChunkID)
1539 Записывает в InstallService значение BPSModule->CreateBuildInstaller(Configuration, FBuildPatchInstallerDelegate::CreateRaw(this, &FHTTPChunkInstall::OSSInstallComplete))
1540 Вызывает InstallService->StartInstallation()
1541 Если (InstallSpeed == EChunkInstallSpeed::Paused && !InstallService->IsPaused())
1543   Вызывает InstallService->TogglePauseInstall()
1545 Записывает в InstallerState значение ChunkInstallState::Installing
```

<a id="sym-649780"></a>

## FHTTPChunkInstall::AddDataToFileCache

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 1551 · function

```
bool FHTTPChunkInstall::AddDataToFileCache(const FString & ManifestHash,const TArray<uint8> & Data)
```

AST · строки 1551–1559

```
1553 Если (ManifestHash.IsEmpty())
1555   Возвращает false
1557 Вызывает UE_LOGF(LogHTTPChunkInstaller, Log, "Adding data hash %ls to file cache", *ManifestHash)
1558 Возвращает FFileHelper::SaveArrayToFile(Data, *FPaths::Combine(*CacheDir, *ManifestHash))
```

<a id="sym-649781"></a>

## FHTTPChunkInstall::IsDataInFileCache

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 1561 · function

```
bool FHTTPChunkInstall::IsDataInFileCache(const FString & ManifestHash)
```

AST · строки 1561–1569

```
1563 Если (ManifestHash.IsEmpty())
1565   Возвращает false
1567 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
1568 Возвращает PlatformFile.FileExists(*FPaths::Combine(*CacheDir, *ManifestHash))
```

<a id="sym-649782"></a>

## FHTTPChunkInstall::GetDataFromFileCache

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 1571 · function

```
bool FHTTPChunkInstall::GetDataFromFileCache(const FString & ManifestHash,TArray<uint8> & Data)
```

AST · строки 1571–1579

```
1573 Если (ManifestHash.IsEmpty())
1575   Возвращает false
1577 Вызывает UE_LOGF(LogHTTPChunkInstaller, Log, "Reading data hash %ls from file cache", *ManifestHash)
1578 Возвращает FFileHelper::LoadFileToArray(Data, *FPaths::Combine(*CacheDir, *ManifestHash))
```

<a id="sym-649783"></a>

## FHTTPChunkInstall::RemoveDataFromFileCache

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 1581 · function

```
bool FHTTPChunkInstall::RemoveDataFromFileCache(const FString & ManifestHash)
```

AST · строки 1581–1595

```
1583 Если (ManifestHash.IsEmpty())
1585   Возвращает false
1587 Вызывает UE_LOGF(LogHTTPChunkInstaller, Log, "Removing data hash %ls from file cache", *ManifestHash)
1588 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
1589 Объявляет — auto ManifestPath = FPaths::Combine(*CacheDir, *ManifestHash);
1590 Если (PlatformFile.FileExists(*ManifestPath))
1592   Возвращает PlatformFile.DeleteFile(*ManifestPath)
1594 Возвращает false
```

<a id="sym-649784"></a>

## FHTTPChunkInstall::InitialiseSystem

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 1597 · function

```
void FHTTPChunkInstall::InitialiseSystem()
```

AST · строки 1597–1671

```
1599 Записывает в BPSModule значение GetBuildPatchServices()
1601 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1602   Объявляет — const TCHAR* CmdLine = FCommandLine::Get();
1603   Если (!FPlatformProperties::RequiresCookedData() || FParse::Param(CmdLine, TEXT("NoPak")) || FParse::Param(CmdLine, TEXT("NoChunkInstall")))
1605     Записывает в bDebugNoInstalledRequired значение true
1610 Объявляет — FString TitleFileSource;
1611 Объявляет — bool bValidTitleFileSource = GConfig->GetString(TEXT("HTTPChunkInstall"), TEXT("TitleFileSource"), TitleFileSource, GEngineIni);
1612 Если (bValidTitleFileSource && TitleFileSource == TEXT("Http"))
1614   Записывает в OnlineTitleFile значение OnlineTitleFileHttp = MakeShareable(new FOnlineTitleFileHttp(CloudDir))
1620 Иначе
1622   Объявляет — FString LocalTileFileDirectory = FPaths::ProjectConfigDir();
1623   Объявляет — auto bGetConfigDir = GConfig->GetString(TEXT("HTTPChunkInstall"), TEXT("LocalTitleFileDirectory"), LocalTileFileDirectory, GEngineIni);
1624   Записывает в OnlineTitleFile значение MakeShareable(new FLocalTitleFile(LocalTileFileDirectory))
1625   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1626     Записывает в bDebugNoInstalledRequired значение !bGetConfigDir
1629 Записывает в CloudDirectory значение TEXT("")
1630 Записывает в CloudDir значение FPaths::Combine(*FPaths::ProjectContentDir(), TEXT("Cloud"))
1631 Записывает в StageDir значение FPaths::Combine(*FPaths::ProjectSavedDir(), TEXT("Chunks"), TEXT("Staged"))
1632 Записывает в InstallDir значение FPaths::Combine(*FPaths::ProjectSavedDir(), TEXT("Chunks"), TEXT("Installed"))
1633 Записывает в BackupDir значение FPaths::Combine(*FPaths::ProjectSavedDir(), TEXT("Chunks"), TEXT("Backup"))
1634 Записывает в CacheDir значение FPaths::Combine(*FPaths::ProjectSavedDir(), TEXT("Chunks"), TEXT("Cache"))
1635 Записывает в HoldingDir значение FPaths::Combine(*FPaths::ProjectSavedDir(), TEXT("Chunks"), TEXT("Hold"))
1636 Записывает в ContentDir значение FPaths::Combine(*FPaths::ProjectSavedDir(), TEXT("Chunks"), TEXT("Installed"))
1638 Объявляет — FString TmpString1;
1639 Объявляет — FString TmpString2;
1640 Если (GConfig->GetString(TEXT("HTTPChunkInstall"), TEXT("CloudDirectory"), TmpString1, GEngineIni))
1642   Записывает в CloudDirectory значение CloudDir = TmpString1
1644 Если ((GConfig->GetString(TEXT("HTTPChunkInstall"), TEXT("CloudProtocol"), TmpString1, GEngineIni)) && (GConfig->GetString(TEXT("HTTPChunkInstall"), TEXT("CloudDomain"), TmpString2, GEngineIni)))
1646   Записывает в CloudDir значение FString::Printf(TEXT("%s://%s"), *TmpString1, *TmpString2)
1648 Если (GConfig->GetString(TEXT("HTTPChunkInstall"), TEXT("StageDirectory"), TmpString1, GEngineIni))
1650   Записывает в StageDir значение TmpString1
1652 Если (GConfig->GetString(TEXT("HTTPChunkInstall"), TEXT("InstallDirectory"), TmpString1, GEngineIni))
1654   Записывает в InstallDir значение TmpString1
1656 Если (GConfig->GetString(TEXT("HTTPChunkInstall"), TEXT("BackupDirectory"), TmpString1, GEngineIni))
1658   Записывает в BackupDir значение TmpString1
1660 Если (GConfig->GetString(TEXT("HTTPChunkInstall"), TEXT("ContentDirectory"), TmpString1, GEngineIni))
1662   Записывает в ContentDir значение TmpString1
1664 Если (GConfig->GetString(TEXT("HTTPChunkInstall"), TEXT("HoldingDirectory"), TmpString1, GEngineIni))
1666   Записывает в HoldingDir значение TmpString1
1669 Записывает в bFirstRun значение true
1670 Записывает в bSystemInitialised значение true
```

<a id="sym-649785"></a>

## FHTTPChunkInstall::FindPreviousInstallManifest

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 1673 · function

```
IBuildManifestPtr FHTTPChunkInstall::FindPreviousInstallManifest(const IBuildManifestPtr & ChunkManifest)
```

AST · строки 1673–1684

```
1675 Объявляет — auto ChunkIDField = ChunkManifest->GetCustomField(TEXT("ChunkID"));
1676 Если (!ChunkIDField.IsValid())
1678   Возвращает IBuildManifestPtr()
1680 Объявляет — auto ChunkID = ChunkIDField->AsInteger();
1681 Объявляет — TArray<IBuildManifestPtr> FoundManifests;
1682 Вызывает PrevInstallManifests.MultiFind(ChunkID, FoundManifests)
1683 Возвращает FoundManifests.Num() == 0 ? IBuildManifestPtr() : FoundManifests[0]
```

<a id="sym-649786"></a>

## FHTTPChunkInstall::EndInstall

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 1686 · function

```
void FHTTPChunkInstall::EndInstall()
```

AST · строки 1686–1696

```
1688 Если (InstallService.IsValid())
1691   Вызывает InstallService.Reset()
1693 Записывает в InstallingChunkID значение -1
1694 Вызывает InstallingChunkManifest.Reset()
1695 Записывает в InstallerState значение ChunkInstallState::Idle
```

<a id="sym-649787"></a>

## FHTTPChunkInstallerModule::FHTTPChunkInstallerModule

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 1706 · function

```
FHTTPChunkInstallerModule::FHTTPChunkInstallerModule()
```

AST · строки 1706–1710

```
1707 Инициализирует — : ChunkInstaller(new FHTTPChunkInstall())
1708 Пустое тело функции.
```

<a id="sym-649788"></a>

## FHTTPChunkInstallerModule::GetPlatformChunkInstall

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 1712 · function

```
IPlatformChunkInstall * FHTTPChunkInstallerModule::GetPlatformChunkInstall()
```

Возвращает результат ChunkInstaller.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1712–1715

```
1714 Возвращает ChunkInstaller.Get()
```

<a id="sym-649789"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstaller.cpp, строка 1720 · prototype

```
IMPLEMENT_MODULE(FHTTPChunkInstallerModule,HTTPChunkInstaller)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-649790"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/HTTPChunkInstaller/Source/Private/HTTPChunkInstallerLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogHTTPChunkInstaller)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-649791"></a>

## FLocalTitleFile::FLocalTitleFile

Plugins/Runtime/HTTPChunkInstaller/Source/Private/LocalTitleFile.cpp, строка 7 · function

```
FLocalTitleFile::FLocalTitleFile(const FString & InRootDirectory)
```

AST · строки 7–15

```
8 Инициализирует — : RootDirectory(InRootDirectory)
10 Вызывает RootDirectory.ReplaceInline(TEXT("\\"), TEXT("/"))
11 Если (!RootDirectory.EndsWith(TEXT("/")))
13   Вызывает RootDirectory.Append(TEXT("/"))
```

<a id="sym-649792"></a>

## FLocalTitleFile::GetFileContents

Plugins/Runtime/HTTPChunkInstaller/Source/Private/LocalTitleFile.cpp, строка 18 · function

```
bool FLocalTitleFile::GetFileContents(const FString & DLName,TArray<uint8> & FileContents)
```

AST · строки 18–30

```
20 Объявляет — const TArray< uint8 >* ExistingFileContents = DLNameToFileContents.Find(DLName);
22 Если (ExistingFileContents == nullptr)
24   Возвращает false
27 Вызывает FileContents.Append(*ExistingFileContents)
29 Возвращает true
```

<a id="sym-649793"></a>

## FLocalTitleFile::ClearFiles

Plugins/Runtime/HTTPChunkInstaller/Source/Private/LocalTitleFile.cpp, строка 33 · function

```
bool FLocalTitleFile::ClearFiles()
```

AST · строки 33–39

```
35 Вызывает FileHeaders.Empty()
36 Вызывает DLNameToFileContents.Empty()
38 Возвращает true
```

<a id="sym-649794"></a>

## FLocalTitleFile::ClearFile

Plugins/Runtime/HTTPChunkInstaller/Source/Private/LocalTitleFile.cpp, строка 42 · function

```
bool FLocalTitleFile::ClearFile(const FString & DLName)
```

AST · строки 42–59

```
44 Объявляет — bool ClearedFile = false;
45 Объявляет — const FString FileName = GetFileNameFromDLName(DLName);
47 Цикл — for (int Index = 0; Index < FileHeaders.Num(); Index++)
49   Если (FileHeaders[Index].DLName == DLName)
51     Вызывает FileHeaders.RemoveAt(Index)
52     Записывает в ClearedFile значение true
56 Вызывает DLNameToFileContents.Remove(DLName)
58 Возвращает ClearedFile
```

<a id="sym-649795"></a>

## FLocalTitleFile::DeleteCachedFiles

Plugins/Runtime/HTTPChunkInstaller/Source/Private/LocalTitleFile.cpp, строка 61 · function

```
void FLocalTitleFile::DeleteCachedFiles(bool bSkipEnumerated)
```

AST · строки 61–64

```
62 Пустое тело функции.
```

<a id="sym-649796"></a>

## FLocalTitleFile::EnumerateFiles

Plugins/Runtime/HTTPChunkInstaller/Source/Private/LocalTitleFile.cpp, строка 66 · function

```
bool FLocalTitleFile::EnumerateFiles(const FCloudPagedQuery & Page)
```

AST · строки 66–89

```
68 Объявляет — const FString WildCard = FPaths::Combine(*RootDirectory, TEXT("*"));
70 Объявляет — TArray<FString> Filenames;
71 Вызывает IFileManager::Get().FindFiles(Filenames, *WildCard, true, false)
73 Цикл — for(int32 FileIdx = 0; FileIdx < Filenames.Num(); ++FileIdx)
75   Объявляет — const FString Filename = Filenames[FileIdx];
77   Объявляет — FCloudHeader NewHeader;
78   Записывает в NewHeader.FileName значение Filename
79   Записывает в NewHeader.DLName значение Filename + FString::Printf(TEXT("%d"),FileIdx)
80   Записывает в NewHeader.FileSize значение 0
81   Вызывает NewHeader.Hash.Empty()
83   Вызывает FileHeaders.Add(NewHeader)
86 Вызывает TriggerOnEnumerateFilesCompleteDelegates(true)
88 Возвращает true
```

<a id="sym-649797"></a>

## FLocalTitleFile::GetFileList

Plugins/Runtime/HTTPChunkInstaller/Source/Private/LocalTitleFile.cpp, строка 91 · function

```
void FLocalTitleFile::GetFileList(TArray<FCloudHeader> & InFileHeaders)
```

Передаёт управление InFileHeaders.Append с аргументами FileHeaders. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает InFileHeaders.Append(FileHeaders)
```

<a id="sym-649798"></a>

## FLocalTitleFile::ReadFile

Plugins/Runtime/HTTPChunkInstaller/Source/Private/LocalTitleFile.cpp, строка 97 · function

```
bool FLocalTitleFile::ReadFile(const FString & DLName)
```

AST · строки 97–123

```
99 Объявляет — const TArray< uint8 >* ExistingFileContents = DLNameToFileContents.Find(DLName);
101 Если (ExistingFileContents != nullptr)
103   Вызывает TriggerOnReadFileCompleteDelegates(true, DLName)
105   Возвращает true
108 Объявляет — const FString FileName = GetFileNameFromDLName(DLName);
110 Объявляет — TArray<uint8> FileContents;
112 Если (!FFileHelper::LoadFileToArray(FileContents, *(RootDirectory + FileName)))
114   Вызывает TriggerOnReadFileCompleteDelegates(false, DLName)
116   Возвращает false
119 Вызывает DLNameToFileContents.Add(DLName, FileContents)
120 Вызывает TriggerOnReadFileCompleteDelegates(true, DLName)
122 Возвращает true
```

<a id="sym-649799"></a>

## FLocalTitleFile::GetFileNameFromDLName

Plugins/Runtime/HTTPChunkInstaller/Source/Private/LocalTitleFile.cpp, строка 126 · function

```
FString FLocalTitleFile::GetFileNameFromDLName(const FString & DLName) const
```

AST · строки 126–137

```
128 Цикл — for (int Index = 0; Index < FileHeaders.Num(); Index++)
130   Если (FileHeaders[Index].DLName == DLName)
132     Возвращает FileHeaders[Index].FileName
136 Возвращает FString()
```

<a id="sym-649800"></a>

## FChunkInstallTask::FChunkInstallTask

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkInstall.h, строка 34 · function

```
FChunkInstallTask::FChunkInstallTask()
```

AST · строки 34–37

```
36 Записывает в CompleteEvent значение FPlatformProcess::GetSynchEventFromPool(true)
```

<a id="sym-649801"></a>

## FChunkInstallTask::~FChunkInstallTask

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkInstall.h, строка 39 · function

```
FChunkInstallTask::~FChunkInstallTask()
```

AST · строки 39–43

```
41 Вызывает FPlatformProcess::ReturnSynchEventToPool(CompleteEvent)
42 Записывает в CompleteEvent значение nullptr
```

<a id="sym-649802"></a>

## FChunkInstallTask::SetupWork

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkInstall.h, строка 45 · function

```
void FChunkInstallTask::SetupWork(FString InManifestPath,FString InHoldingManifestPath,FString InSrcDir,FString InDestDir,IBuildPatchServicesModule * InBPSModule,IBuildManifestRef InBuildManifest,const TArray<FString> & InCurrentMountedPaks,bool bInCopy)
```

AST · строки 45–58

```
47 Записывает в ManifestPath значение InManifestPath
48 Записывает в HoldingManifestPath значение InHoldingManifestPath
49 Записывает в SrcDir значение InSrcDir
50 Записывает в DestDir значение InDestDir
51 Записывает в BPSModule значение InBPSModule
52 Записывает в BuildManifest значение InBuildManifest
53 Записывает в CurrentMountPaks значение &InCurrentMountedPaks
54 Записывает в bCopy значение bInCopy
56 Вызывает MountedPaks.Reset()
57 Вызывает CompleteEvent->Reset()
```

<a id="sym-649803"></a>

## FChunkInstallTask::DoWork

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkInstall.h, строка 60 · function

```
void FChunkInstallTask::DoWork()
```

AST · строки 60–139

```
63 Операция — class FPakSearchVisitor : public IPlatformFile::FDirectoryVisitor { TArray<FString>& FoundPakFiles; public: FPakSearchVisitor(TArray<FString>& InFoundPakFiles) : FoundPakFiles(InFoundPakFiles) {} virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (bIsDirectory == false) { FString Filename(FilenameOrDirectory); if (FPaths::GetExtension(Filename) == TEXT("pak")) { FoundPakFiles.Add(Filename); } } return true; } }
84 Вызывает check(CurrentMountPaks)
86 Объявляет — TArray<FString> PakFiles;
87 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
88 Вызывает BPSModule->SaveManifestToFile(ManifestPath, BuildManifest.ToSharedRef())
89 Если (PlatformFile.FileExists(*HoldingManifestPath))
91   Вызывает PlatformFile.DeleteFile(*HoldingManifestPath)
93 Если (bCopy)
95   Если (PlatformFile.DirectoryExists(*DestDir))
97     Вызывает PlatformFile.DeleteDirectoryRecursively(*DestDir)
99   Вызывает PlatformFile.CreateDirectoryTree(*DestDir)
100   Если (PlatformFile.CopyDirectoryTree(*DestDir, *SrcDir, true))
102     Вызывает PlatformFile.DeleteDirectoryRecursively(*SrcDir)
106 Объявляет — FPakSearchVisitor Visitor(PakFiles);
107 Вызывает PlatformFile.IterateDirectoryRecursively(*DestDir, Visitor)
108 Объявляет — auto PakReadOrderField = BuildManifest->GetCustomField(TEXT("PakReadOrdering"));
109 Объявляет — uint32 PakReadOrder = PakReadOrderField.IsValid() ? (uint32)PakReadOrderField->AsInteger() : 0;
110 Цикл — for (uint32 PakIndex = 0, PakCount = PakFiles.Num(); PakIndex < PakCount; ++PakIndex)
112   Если (!CurrentMountPaks->Contains(PakFiles[PakIndex]) && !MountedPaks.Contains(PakFiles[PakIndex]))
120     Если (FCoreDelegates::MountPak.IsBound())
122       Объявляет — auto bSuccess = FCoreDelegates::MountPak.Execute(PakFiles[PakIndex], PakReadOrder);
123       Ветка препроцессора — #if !UE_BUILD_SHIPPING
124         Если (!bSuccess)
127           Объявляет — auto SandboxedPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*PakFiles[PakIndex]);
128           Записывает в bSuccess значение FCoreDelegates::MountPak.Execute(SandboxedPath, PakReadOrder)
131       Вызывает MountedPaks.Add(PakFiles[PakIndex])
136 Вызывает BPSModule->RegisterAppInstallation(BuildManifest.ToSharedRef(), DestDir)
138 Вызывает CompleteEvent->Trigger()
```

<a id="sym-649804"></a>

## FChunkInstallTask::DoWork::FPakSearchVisitor::FPakSearchVisitor

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkInstall.h, строка 67 · function

```
FChunkInstallTask::DoWork::FPakSearchVisitor::FPakSearchVisitor(TArray<FString> & InFoundPakFiles)
```

AST · строки 67–69

```
68 Инициализирует — : FoundPakFiles(InFoundPakFiles)
69 Пустое тело функции.
```

<a id="sym-649805"></a>

## FChunkInstallTask::DoWork::FPakSearchVisitor::Visit

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkInstall.h, строка 70 · function

```
bool FChunkInstallTask::DoWork::FPakSearchVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 70–81

```
72 Если (bIsDirectory == false)
74   Объявляет — FString Filename(FilenameOrDirectory);
75   Если (FPaths::GetExtension(Filename) == TEXT("pak"))
77     Вызывает FoundPakFiles.Add(Filename)
80 Возвращает true
```

<a id="sym-649806"></a>

## FChunkInstallTask::Run

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkInstall.h, строка 141 · function

```
uint32 FChunkInstallTask::Run()
```

AST · строки 141–145

```
143 Вызывает DoWork()
144 Возвращает 0
```

<a id="sym-649807"></a>

## FChunkInstallTask::IsDone

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkInstall.h, строка 147 · function

```
bool FChunkInstallTask::IsDone()
```

AST · строки 147–150

```
149 Возвращает CompleteEvent->Wait(FTimespan::Zero())
```

<a id="sym-649808"></a>

## FChunkInstallTask::Name

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkInstall.h, строка 152 · function

```
const TCHAR * FChunkInstallTask::Name()
```

Возвращает результат TEXT с аргументами "FChunkDescovery". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает TEXT("FChunkDescovery")
```

<a id="sym-649809"></a>

## FChunkInstallTask::GetStatId

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkInstall.h, строка 157 · function

```
TStatId FChunkInstallTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FChunkInstallTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FChunkInstallTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-649810"></a>

## FFileSearchVisitor::FFileSearchVisitor

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkSetup.h, строка 22 · function

```
FFileSearchVisitor::FFileSearchVisitor(FString InFileWildcard,TArray<FString> & InFoundFiles)
```

AST · строки 22–25

```
23 Инициализирует — : FileWildcard(InFileWildcard) , FoundFiles(InFoundFiles)
25 Пустое тело функции.
```

<a id="sym-649811"></a>

## FFileSearchVisitor::Visit

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkSetup.h, строка 26 · function

```
bool FFileSearchVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 26–37

```
28 Если (bIsDirectory == false)
30   Объявляет — FString Filename(FilenameOrDirectory);
31   Если (Filename.MatchesWildcard(FileWildcard))
33     Вызывает FoundFiles.Add(Filename)
36 Возвращает true
```

<a id="sym-649812"></a>

## FChunkSetupTask::FChunkSetupTask

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkSetup.h, строка 64 · function

```
FChunkSetupTask::FChunkSetupTask()
```

AST · строки 64–71

```
65 Инициализирует — : BPSModule(nullptr) , CurrentMountPaks(nullptr) , PakVisitor(TEXT("*.pak"), FoundPaks) , ManifestVisitor(TEXT("*.manifest"), FoundManifests)
70 Записывает в CompleteEvent значение FPlatformProcess::GetSynchEventFromPool(true)
```

<a id="sym-649813"></a>

## FChunkSetupTask::~FChunkSetupTask

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkSetup.h, строка 73 · function

```
FChunkSetupTask::~FChunkSetupTask()
```

Передаёт управление FPlatformProcess::ReturnSynchEventToPool с аргументами CompleteEvent. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает FPlatformProcess::ReturnSynchEventToPool(CompleteEvent)
```

<a id="sym-649814"></a>

## FChunkSetupTask::SetupWork

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkSetup.h, строка 78 · function

```
void FChunkSetupTask::SetupWork(IBuildPatchServicesModule * InBPSModule,FString InInstallDir,FString InContentDir,FString InHoldingDir,const TArray<FString> & InCurrentMountedPaks)
```

AST · строки 78–94

```
80 Записывает в BPSModule значение InBPSModule
81 Записывает в InstallDir значение InInstallDir
82 Записывает в ContentDir значение InContentDir
83 Записывает в HoldingDir значение InHoldingDir
84 Записывает в CurrentMountPaks значение &InCurrentMountedPaks
86 Записывает в Pass значение 0
87 Вызывает InstalledChunks.Reset()
88 Вызывает MountedPaks.Reset()
89 Вызывает FoundManifests.Reset()
90 Вызывает FoundPaks.Reset()
91 Вызывает ManifestsToRemove.Reset()
93 Вызывает CompleteEvent->Reset()
```

<a id="sym-649815"></a>

## FChunkSetupTask::DoWork

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkSetup.h, строка 96 · function

```
void FChunkSetupTask::DoWork()
```

AST · строки 96–109

```
98 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
99 Вызывает PlatformFile.IterateDirectory(*InstallDir, *this)
100 Перебор — for (const auto& ToRemove : ManifestsToRemove)
102   Вызывает PlatformFile.DeleteFile(*ToRemove)
104 Операция — ++Pass
105 Вызывает PlatformFile.IterateDirectory(*ContentDir, *this)
106 Операция — ++Pass
107 Вызывает PlatformFile.IterateDirectory(*HoldingDir, *this)
108 Вызывает CompleteEvent->Trigger()
```

<a id="sym-649816"></a>

## FChunkSetupTask::Visit

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkSetup.h, строка 111 · function

```
bool FChunkSetupTask::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 111–175

```
113 Если (!bIsDirectory)
115   Возвращает true
117 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
119 Вызывает FoundManifests.Reset()
120 Вызывает PlatformFile.IterateDirectory(FilenameOrDirectory, ManifestVisitor)
121 Если (FoundManifests.Num() == 0)
123   Возвращает true
127 Если (FoundManifests.Num() > 1)
129   Вызывает ManifestsToRemove.Append(FoundManifests)
130   Возвращает true
133 Объявляет — auto Manifest = BPSModule->LoadManifestFromFile(FoundManifests[0]);
134 Если (!Manifest.IsValid())
137   Вызывает ManifestsToRemove.Append(FoundManifests)
138   Возвращает true
140 Объявляет — auto ChunkIDField = Manifest->GetCustomField(TEXT("ChunkID"));
141 Если (!ChunkIDField.IsValid())
144   Вызывает ManifestsToRemove.Append(FoundManifests)
145   Возвращает true
147 Объявляет — auto ChunkPatchField = Manifest->GetCustomField(TEXT("bIsPatch"));
148 Объявляет — bool bIsPatch = ChunkPatchField.IsValid() ? ChunkPatchField->AsString() == TEXT("true") : false;
149 Объявляет — uint32 ChunkID = (uint32)ChunkIDField->AsInteger();
151 Если (Pass == 1)
153   Вызывает InstalledChunks.AddUnique(ChunkID, Manifest)
155 Иначе
155   Если (Pass == 0 && ContentDir != InstallDir)
157     Объявляет — FString ChunkFdrName = FString::Printf(TEXT("%s%d"), !bIsPatch ? TEXT("base") : TEXT("patch"), ChunkID);
158     Объявляет — FString DestDir = *FPaths::Combine(*ContentDir, *ChunkFdrName);
159     Если (PlatformFile.DirectoryExists(*DestDir))
161       Вызывает PlatformFile.DeleteDirectoryRecursively(*DestDir)
163     Вызывает PlatformFile.CreateDirectoryTree(*DestDir)
164     Если (PlatformFile.CopyDirectoryTree(*DestDir, FilenameOrDirectory, true))
166       Вызывает ManifestsToRemove.Add(FilenameOrDirectory)
169   Иначе
169     Если (Pass == 2)
171       Вызывает HoldingChunks.AddUnique(ChunkID, Manifest)
174 Возвращает true
```

<a id="sym-649817"></a>

## FChunkSetupTask::Name

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkSetup.h, строка 177 · function

```
const TCHAR * FChunkSetupTask::Name()
```

Возвращает результат TEXT с аргументами "FChunkSetup". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает TEXT("FChunkSetup")
```

<a id="sym-649818"></a>

## FChunkSetupTask::GetStatId

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkSetup.h, строка 182 · function

```
TStatId FChunkSetupTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FChunkSetupTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FChunkSetupTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-649819"></a>

## FChunkSetupTask::Run

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkSetup.h, строка 187 · function

```
uint32 FChunkSetupTask::Run()
```

AST · строки 187–191

```
189 Вызывает DoWork()
190 Возвращает 0
```

<a id="sym-649820"></a>

## FChunkSetupTask::IsDone

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkSetup.h, строка 193 · function

```
bool FChunkSetupTask::IsDone()
```

AST · строки 193–196

```
195 Возвращает CompleteEvent->Wait(FTimespan::Zero())
```

<a id="sym-649821"></a>

## FChunkMountTask::FChunkMountTask

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkSetup.h, строка 217 · function

```
FChunkMountTask::FChunkMountTask()
```

AST · строки 217–224

```
218 Инициализирует — : BPSModule(nullptr) , CurrentMountPaks(nullptr) , PakVisitor(TEXT("*.pak"), FoundPaks) , ManifestVisitor(TEXT("*.manifest"), FoundManifests)
223 Записывает в CompleteEvent значение FPlatformProcess::GetSynchEventFromPool(true)
```

<a id="sym-649822"></a>

## FChunkMountTask::~FChunkMountTask

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkSetup.h, строка 226 · function

```
FChunkMountTask::~FChunkMountTask()
```

Передаёт управление FPlatformProcess::ReturnSynchEventToPool с аргументами CompleteEvent. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает FPlatformProcess::ReturnSynchEventToPool(CompleteEvent)
```

<a id="sym-649823"></a>

## FChunkMountTask::SetupWork

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkSetup.h, строка 231 · function

```
void FChunkMountTask::SetupWork(IBuildPatchServicesModule * InBPSModule,FString InContentDir,const TArray<FString> & InCurrentMountedPaks,const TSet<uint32> & InExpectedChunks)
```

AST · строки 231–244

```
233 Записывает в BPSModule значение InBPSModule
234 Записывает в ContentDir значение InContentDir
235 Записывает в CurrentMountPaks значение &InCurrentMountedPaks
236 Записывает в ExpectedChunks значение &InExpectedChunks
238 Вызывает MountedPaks.Reset()
239 Вызывает FoundManifests.Reset()
240 Вызывает FoundPaks.Reset()
241 Вызывает ChunkInstallToDestroy.Reset()
243 Вызывает CompleteEvent->Reset()
```

<a id="sym-649824"></a>

## FChunkMountTask::DoWork

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkSetup.h, строка 246 · function

```
void FChunkMountTask::DoWork()
```

AST · строки 246–255

```
248 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
249 Вызывает PlatformFile.IterateDirectory(*ContentDir, *this)
250 Перебор — for (const auto& Dir : ChunkInstallToDestroy)
252   Вызывает PlatformFile.DeleteDirectoryRecursively(*Dir)
254 Вызывает CompleteEvent->Trigger()
```

<a id="sym-649825"></a>

## FChunkMountTask::Visit

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkSetup.h, строка 257 · function

```
bool FChunkMountTask::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 257–328

```
259 Если (!bIsDirectory)
261   Возвращает true
263 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
265 Вызывает FoundManifests.Reset()
266 Вызывает PlatformFile.IterateDirectory(FilenameOrDirectory, ManifestVisitor)
267 Если (FoundManifests.Num() == 0)
269   Возвращает true
272 Если (FoundManifests.Num() > 1)
274   Возвращает true
277 Объявляет — auto Manifest = BPSModule->LoadManifestFromFile(FoundManifests[0]);
278 Если (!Manifest.IsValid())
281   Возвращает true
283 Объявляет — auto ChunkIDField = Manifest->GetCustomField(TEXT("ChunkID"));
284 Если (!ChunkIDField.IsValid())
287   Возвращает true
290 Если (!ExpectedChunks->Find(ChunkIDField->AsInteger()))
293   Вызывает ChunkInstallToDestroy.Add(FilenameOrDirectory)
294   Возвращает true
297 Вызывает FoundPaks.Reset()
298 Вызывает PlatformFile.IterateDirectoryRecursively(FilenameOrDirectory, PakVisitor)
299 Если (FoundPaks.Num() == 0)
301   Возвращает true
303 Объявляет — auto PakReadOrderField = Manifest->GetCustomField(TEXT("PakReadOrdering"));
304 Объявляет — uint32 PakReadOrder = PakReadOrderField.IsValid() ? (uint32)PakReadOrderField->AsInteger() : 0;
305 Перебор — for (const auto& PakPath : FoundPaks)
309   Если (!CurrentMountPaks->Contains(PakPath) && !MountedPaks.Contains(PakPath))
311     Если (FCoreDelegates::MountPak.IsBound())
313       Объявляет — auto bSuccess = FCoreDelegates::MountPak.Execute(PakPath, PakReadOrder);
314       Ветка препроцессора — #if !UE_BUILD_SHIPPING
315         Если (!bSuccess)
318           Объявляет — auto SandboxedPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*PakPath);
319           Записывает в bSuccess значение FCoreDelegates::MountPak.Execute(SandboxedPath, PakReadOrder)
323       Вызывает BPSModule->RegisterAppInstallation(Manifest.ToSharedRef(), FilenameOrDirectory)
327 Возвращает true
```

<a id="sym-649826"></a>

## FChunkMountTask::Name

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkSetup.h, строка 330 · function

```
const TCHAR * FChunkMountTask::Name()
```

Возвращает результат TEXT с аргументами "FChunkSetup". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает TEXT("FChunkSetup")
```

<a id="sym-649827"></a>

## FChunkMountTask::GetStatId

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkSetup.h, строка 335 · function

```
TStatId FChunkMountTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FChunkMountTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 335–338

```
337 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FChunkMountTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-649828"></a>

## FChunkMountTask::Run

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkSetup.h, строка 340 · function

```
uint32 FChunkMountTask::Run()
```

AST · строки 340–344

```
342 Вызывает DoWork()
343 Возвращает 0
```

<a id="sym-649829"></a>

## FChunkMountTask::IsDone

Plugins/Runtime/HTTPChunkInstaller/Source/Public/ChunkSetup.h, строка 346 · function

```
bool FChunkMountTask::IsDone()
```

AST · строки 346–349

```
348 Возвращает CompleteEvent->Wait(FTimespan::Zero())
```

<a id="sym-649830"></a>

## FCloudPagedQuery::FCloudPagedQuery

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 14 · function

```
FCloudPagedQuery::FCloudPagedQuery(int32 InStart=0,int32 InCount=-1)
```

AST · строки 14–17

```
15 Инициализирует — : Start(InStart) , Count(InCount)
17 Пустое тело функции.
```

<a id="sym-649831"></a>

## FCloudPagedQuery::IsValidRange

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 20 · function

```
bool FCloudPagedQuery::IsValidRange() const
```

AST · строки 20–23

```
22 Возвращает Start >= 0 && Count >= 0
```

<a id="sym-649832"></a>

## FCloudHeader::FCloudHeader

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 50 · function

```
FCloudHeader::FCloudHeader()
```

AST · строки 50–53

```
50 Инициализирует — : FileSize(0), ChunkID(0)
53 Пустое тело функции.
```

<a id="sym-649833"></a>

## FCloudHeader::FCloudHeader

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 55 · function

```
FCloudHeader::FCloudHeader(const FString & InFileName,const FString & InDLName,int32 InFileSize)
```

AST · строки 55–60

```
55 Инициализирует — : DLName(InDLName), FileName(InFileName), FileSize(InFileSize), ChunkID(0)
60 Пустое тело функции.
```

<a id="sym-649834"></a>

## FCloudHeader::operator ==

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 62 · function

```
bool FCloudHeader::operator ==(const FCloudHeader & Other) const
```

AST · строки 62–71

```
64 Возвращает FileSize == Other.FileSize && Hash == Other.Hash && HashType == Other.HashType && DLName == Other.DLName && FileName == Other.FileName && URL == Other.URL && ChunkID == Other.ChunkID
```

<a id="sym-649835"></a>

## FCloudHeader::operator <

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 73 · function

```
bool FCloudHeader::operator <(const FCloudHeader & Other) const
```

AST · строки 73–76

```
75 Возвращает FileName.Compare(Other.FileName, ESearchCase::IgnoreCase) < 0
```

<a id="sym-649836"></a>

## ECloudAsyncTaskState::ToString

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 95 · function

```
const TCHAR * ECloudAsyncTaskState::ToString(ECloudAsyncTaskState::Type EnumVal)
```

AST · строки 95–117

```
97 Выбор ветви — switch (EnumVal)
99   Ветка NotStarted
101     Возвращает TEXT("NotStarted")
103   Ветка InProgress
105     Возвращает TEXT("InProgress")
107   Ветка Done
109     Возвращает TEXT("Done")
111   Ветка Failed
113     Возвращает TEXT("Failed")
116 Возвращает TEXT("")
```

<a id="sym-649837"></a>

## FCloudEntry::FCloudEntry

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 131 · function

```
FCloudEntry::FCloudEntry()
```

AST · строки 131–134

```
131 Инициализирует — : AsyncState(ECloudAsyncTaskState::NotStarted)
133 Пустое тело функции.
```

<a id="sym-649838"></a>

## FCloudEntry::FCloudEntry

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 136 · function

```
FCloudEntry::FCloudEntry(const FString & InFileName)
```

AST · строки 136–140

```
136 Инициализирует — : FileName(InFileName), AsyncState(ECloudAsyncTaskState::NotStarted)
139 Пустое тело функции.
```

<a id="sym-649839"></a>

## FCloudEntry::~FCloudEntry

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 142 · function

```
FCloudEntry::~FCloudEntry()
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-649840"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 151 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnEnumerateFilesComplete,bool)
```

Явное объявление · строки 151–151

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEnumerateFilesComplete,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-649841"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 160 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnReadFileProgress,const FString &,uint64)
```

Явное объявление · строки 160–160

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReadFileProgress,const FString &,uint64). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-649842"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 170 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnReadFileComplete,bool,const FString &)
```

Явное объявление · строки 170–170

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReadFileComplete,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-649843"></a>

## ICloudTitleFile::ICloudTitleFile

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 176 · function

```
ICloudTitleFile::ICloudTitleFile()
```

AST · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-649844"></a>

## ICloudTitleFile::~ICloudTitleFile

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 179 · function

```
ICloudTitleFile::~ICloudTitleFile()
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-649845"></a>

## ICloudTitleFile::GetFileContents

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 189 · prototype

```
bool ICloudTitleFile::GetFileContents(const FString & FileName,TArray<uint8> & FileContents)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-649846"></a>

## ICloudTitleFile::ClearFiles

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 196 · prototype

```
bool ICloudTitleFile::ClearFiles()
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-649847"></a>

## ICloudTitleFile::ClearFile

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 205 · prototype

```
bool ICloudTitleFile::ClearFile(const FString & FileName)
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-649848"></a>

## ICloudTitleFile::DeleteCachedFiles

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 212 · prototype

```
void ICloudTitleFile::DeleteCachedFiles(bool bSkipEnumerated)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-649849"></a>

## ICloudTitleFile::EnumerateFiles

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 221 · prototype

```
bool ICloudTitleFile::EnumerateFiles(const FCloudPagedQuery & Page=FCloudPagedQuery ())
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-649850"></a>

## ICloudTitleFile::DEFINE_CLOUD_DELEGATE_ONE_PARAM

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 229 · prototype

```
ICloudTitleFile::DEFINE_CLOUD_DELEGATE_ONE_PARAM(OnEnumerateFilesComplete,bool)
```

[Одноимённые определения макроса](macros.md#macro-395)

Комментарий исходника

```
Delegate fired when the list of files has been returned from the network store

@param bWasSuccessful whether the file list was successful or not
```

<a id="sym-649851"></a>

## ICloudTitleFile::GetFileList

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 237 · prototype

```
void ICloudTitleFile::GetFileList(TArray<FCloudHeader> & Files)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-649852"></a>

## ICloudTitleFile::ReadFile

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 246 · prototype

```
bool ICloudTitleFile::ReadFile(const FString & FileName)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-649853"></a>

## ICloudTitleFile::DEFINE_CLOUD_DELEGATE_TWO_PARAM

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 255 · prototype

```
ICloudTitleFile::DEFINE_CLOUD_DELEGATE_TWO_PARAM(OnReadFileComplete,bool,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-396)

Комментарий исходника

```
Delegate fired when a file read from the network platform's storage is complete

@param bWasSuccessful whether the file read was successful or not
@param FileName the name of the file this was for
```

<a id="sym-649854"></a>

## ICloudTitleFile::DEFINE_CLOUD_DELEGATE_TWO_PARAM

Plugins/Runtime/HTTPChunkInstaller/Source/Public/CloudTitleFileInterface.h, строка 263 · prototype

```
ICloudTitleFile::DEFINE_CLOUD_DELEGATE_TWO_PARAM(OnReadFileProgress,const FString &,uint64)
```

[Одноимённые определения макроса](macros.md#macro-396)

Комментарий исходника

```
Delegate fired when as file read from the network platform's storage progresses

@param FileName the name of the file this was for
@param NumBytes the number of bytes read so far
```

<a id="sym-649855"></a>

## FHTTPChunkInstall::FHTTPChunkInstall

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 18 · prototype

```
FHTTPChunkInstall::FHTTPChunkInstall()
```

[Разбор связанной реализации](symbols-0650.md#sym-649767)

<a id="sym-649856"></a>

## FHTTPChunkInstall::~FHTTPChunkInstall

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 19 · prototype

```
FHTTPChunkInstall::~FHTTPChunkInstall()
```

[Разбор связанной реализации](symbols-0650.md#sym-649768)

<a id="sym-649857"></a>

## FHTTPChunkInstall::GetProgressReportingTypeSupported

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 21 · function

```
bool FHTTPChunkInstall::GetProgressReportingTypeSupported(EChunkProgressReportingType::Type ReportType)
```

AST · строки 21–29

```
23 Если (ReportType == EChunkProgressReportingType::PercentageComplete)
25   Возвращает true
28 Возвращает false
```

<a id="sym-649858"></a>

## FHTTPChunkInstall::GetChunkProgress

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 31 · prototype

```
float FHTTPChunkInstall::GetChunkProgress(uint32 ChunkID,EChunkProgressReportingType::Type ReportType)
```

[Разбор связанной реализации](symbols-0650.md#sym-649772)

<a id="sym-649859"></a>

## FHTTPChunkInstall::GetInstallSpeed

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 33 · function

```
EChunkInstallSpeed::Type FHTTPChunkInstall::GetInstallSpeed()
```

AST · строки 33–36

```
35 Возвращает InstallSpeed
```

<a id="sym-649860"></a>

## FHTTPChunkInstall::SetInstallSpeed

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 38 · function

```
bool FHTTPChunkInstall::SetInstallSpeed(EChunkInstallSpeed::Type InInstallSpeed)
```

AST · строки 38–50

```
40 Если (InstallSpeed != InInstallSpeed)
42   Записывает в InstallSpeed значение InInstallSpeed
43   Если (InstallService.IsValid() && ((InstallSpeed == EChunkInstallSpeed::Paused && !InstallService->IsPaused()) || (InstallSpeed != EChunkInstallSpeed::Paused && InstallService->IsPaused())))
46     Вызывает InstallService->TogglePauseInstall()
49 Возвращает true
```

<a id="sym-649861"></a>

## FHTTPChunkInstall::PrioritizeChunk

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 52 · prototype

```
bool FHTTPChunkInstall::PrioritizeChunk(uint32 ChunkID,EChunkPriority::Type Priority)
```

[Разбор связанной реализации](symbols-0650.md#sym-649778)

<a id="sym-649862"></a>

## FHTTPChunkInstall::DebugStartNextChunk

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 54 · function

```
bool FHTTPChunkInstall::DebugStartNextChunk()
```

AST · строки 54–59

```
57 Записывает в InstallerState значение ChunkInstallState::ReadTitleFiles
58 Возвращает false
```

<a id="sym-649863"></a>

## FHTTPChunkInstall::Tick

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 61 · prototype

```
bool FHTTPChunkInstall::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0650.md#sym-649769)

<a id="sym-649864"></a>

## FHTTPChunkInstall::EndInstall

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 63 · prototype

```
void FHTTPChunkInstall::EndInstall()
```

[Разбор связанной реализации](symbols-0650.md#sym-649786)

<a id="sym-649865"></a>

## FHTTPChunkInstall::InitialiseSystem

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 67 · prototype

```
void FHTTPChunkInstall::InitialiseSystem()
```

[Разбор связанной реализации](symbols-0650.md#sym-649784)

<a id="sym-649866"></a>

## FHTTPChunkInstall::AddDataToFileCache

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 68 · prototype

```
bool FHTTPChunkInstall::AddDataToFileCache(const FString & ManifestHash,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-0650.md#sym-649780)

<a id="sym-649867"></a>

## FHTTPChunkInstall::IsDataInFileCache

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 69 · prototype

```
bool FHTTPChunkInstall::IsDataInFileCache(const FString & ManifestHash)
```

[Разбор связанной реализации](symbols-0650.md#sym-649781)

<a id="sym-649868"></a>

## FHTTPChunkInstall::GetDataFromFileCache

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 70 · prototype

```
bool FHTTPChunkInstall::GetDataFromFileCache(const FString & ManifestHash,TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-0650.md#sym-649782)

<a id="sym-649869"></a>

## FHTTPChunkInstall::RemoveDataFromFileCache

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 71 · prototype

```
bool FHTTPChunkInstall::RemoveDataFromFileCache(const FString & ManifestHash)
```

[Разбор связанной реализации](symbols-0650.md#sym-649783)

<a id="sym-649870"></a>

## FHTTPChunkInstall::UpdatePendingInstallQueue

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 72 · prototype

```
void FHTTPChunkInstall::UpdatePendingInstallQueue()
```

[Разбор связанной реализации](symbols-0650.md#sym-649770)

<a id="sym-649871"></a>

## FHTTPChunkInstall::FindPreviousInstallManifest

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 73 · prototype

```
IBuildManifestPtr FHTTPChunkInstall::FindPreviousInstallManifest(const IBuildManifestPtr & ChunkManifest)
```

[Разбор связанной реализации](symbols-0650.md#sym-649785)

<a id="sym-649872"></a>

## FHTTPChunkInstall::BeginChunkInstall

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 74 · prototype

```
void FHTTPChunkInstall::BeginChunkInstall(uint32 NextChunkID,IBuildManifestPtr ChunkManifest,IBuildManifestPtr PrevInstallChunkManifest)
```

[Разбор связанной реализации](symbols-0650.md#sym-649779)

<a id="sym-649873"></a>

## FHTTPChunkInstall::ParseTitleFileManifest

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 75 · prototype

```
void FHTTPChunkInstall::ParseTitleFileManifest(const FString & ManifestFileHash)
```

[Разбор связанной реализации](symbols-0650.md#sym-649776)

<a id="sym-649874"></a>

## FHTTPChunkInstall::BuildChunkFolderName

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 76 · prototype

```
bool FHTTPChunkInstall::BuildChunkFolderName(IBuildManifestRef Manifest,FString & ChunkFdrName,FString & ManifestName,uint32 & ChunkID,bool & bIsPatch)
```

[Разбор связанной реализации](symbols-0650.md#sym-649777)

<a id="sym-649875"></a>

## FHTTPChunkInstall::OSSEnumerateFilesComplete

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 77 · prototype

```
void FHTTPChunkInstall::OSSEnumerateFilesComplete(bool bSuccess)
```

[Разбор связанной реализации](symbols-0650.md#sym-649773)

<a id="sym-649876"></a>

## FHTTPChunkInstall::OSSReadFileComplete

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 78 · prototype

```
void FHTTPChunkInstall::OSSReadFileComplete(bool bSuccess,const FString & Filename)
```

[Разбор связанной реализации](symbols-0650.md#sym-649774)

<a id="sym-649877"></a>

## FHTTPChunkInstall::OSSInstallComplete

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 79 · prototype

```
void FHTTPChunkInstall::OSSInstallComplete(const IBuildInstallerRef & Installer)
```

[Разбор связанной реализации](symbols-0650.md#sym-649775)

<a id="sym-649878"></a>

## FHTTPChunkInstall::GetChunkLocation

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 81 · prototype

```
EChunkLocation::Type FHTTPChunkInstall::GetChunkLocation(uint32 ChunkID)
```

[Разбор связанной реализации](symbols-0650.md#sym-649771)

<a id="sym-649879"></a>

## FHTTPChunkInstall::FChunkPrio::FChunkPrio

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 103 · function

```
FHTTPChunkInstall::FChunkPrio::FChunkPrio(uint32 InChunkID,EChunkPriority::Type InChunkPrio)
```

AST · строки 103–108

```
104 Инициализирует — : ChunkID(InChunkID) , ChunkPrio(InChunkPrio)
106 Пустое тело функции.
```

<a id="sym-649880"></a>

## FHTTPChunkInstall::FChunkPrio::operator ==

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 113 · function

```
bool FHTTPChunkInstall::FChunkPrio::operator ==(const FChunkPrio & RHS) const
```

Результат определяет оператор == для левого операнда ChunkID и правого операнда RHS.ChunkID.

AST · строки 113–116

```
115 Возвращает ChunkID == RHS.ChunkID
```

<a id="sym-649881"></a>

## FHTTPChunkInstall::FChunkPrio::operator <

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstaller.h, строка 118 · function

```
bool FHTTPChunkInstall::FChunkPrio::operator <(const FChunkPrio & RHS) const
```

Результат определяет оператор < для левого операнда ChunkPrio и правого операнда RHS.ChunkPrio.

AST · строки 118–121

```
120 Возвращает ChunkPrio < RHS.ChunkPrio
```

<a id="sym-649882"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/HTTPChunkInstaller/Source/Public/HTTPChunkInstallerLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHTTPChunkInstaller,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-649883"></a>

## FLocalTitleFile::FLocalTitleFile

Plugins/Runtime/HTTPChunkInstaller/Source/Public/LocalTitleFile.h, строка 11 · prototype

```
FLocalTitleFile::FLocalTitleFile(const FString & InRootDirectory)
```

[Разбор связанной реализации](symbols-0650.md#sym-649791)

<a id="sym-649884"></a>

## FLocalTitleFile::GetFileContents

Plugins/Runtime/HTTPChunkInstaller/Source/Public/LocalTitleFile.h, строка 15 · prototype

```
bool FLocalTitleFile::GetFileContents(const FString & DLName,TArray<uint8> & FileContents)
```

[Разбор связанной реализации](symbols-0650.md#sym-649792)

<a id="sym-649885"></a>

## FLocalTitleFile::ClearFiles

Plugins/Runtime/HTTPChunkInstaller/Source/Public/LocalTitleFile.h, строка 16 · prototype

```
bool FLocalTitleFile::ClearFiles()
```

[Разбор связанной реализации](symbols-0650.md#sym-649793)

<a id="sym-649886"></a>

## FLocalTitleFile::ClearFile

Plugins/Runtime/HTTPChunkInstaller/Source/Public/LocalTitleFile.h, строка 17 · prototype

```
bool FLocalTitleFile::ClearFile(const FString & DLName)
```

[Разбор связанной реализации](symbols-0650.md#sym-649794)

<a id="sym-649887"></a>

## FLocalTitleFile::DeleteCachedFiles

Plugins/Runtime/HTTPChunkInstaller/Source/Public/LocalTitleFile.h, строка 18 · prototype

```
void FLocalTitleFile::DeleteCachedFiles(bool bSkipEnumerated)
```

[Разбор связанной реализации](symbols-0650.md#sym-649795)

<a id="sym-649888"></a>

## FLocalTitleFile::EnumerateFiles

Plugins/Runtime/HTTPChunkInstaller/Source/Public/LocalTitleFile.h, строка 19 · prototype

```
bool FLocalTitleFile::EnumerateFiles(const FCloudPagedQuery & Page=FCloudPagedQuery ())
```

[Разбор связанной реализации](symbols-0650.md#sym-649796)

<a id="sym-649889"></a>

## FLocalTitleFile::GetFileList

Plugins/Runtime/HTTPChunkInstaller/Source/Public/LocalTitleFile.h, строка 20 · prototype

```
void FLocalTitleFile::GetFileList(TArray<FCloudHeader> & InFileHeaders)
```

[Разбор связанной реализации](symbols-0650.md#sym-649797)

<a id="sym-649890"></a>

## FLocalTitleFile::ReadFile

Plugins/Runtime/HTTPChunkInstaller/Source/Public/LocalTitleFile.h, строка 21 · prototype

```
bool FLocalTitleFile::ReadFile(const FString & DLName)
```

[Разбор связанной реализации](symbols-0650.md#sym-649798)

<a id="sym-649891"></a>

## FLocalTitleFile::GetFileNameFromDLName

Plugins/Runtime/HTTPChunkInstaller/Source/Public/LocalTitleFile.h, строка 25 · prototype

```
FString FLocalTitleFile::GetFileNameFromDLName(const FString & DLName) const
```

[Разбор связанной реализации](symbols-0650.md#sym-649799)

<a id="sym-649892"></a>

## BuildRigidTransform

Plugins/Runtime/HairStrands/Shaders/Private/Deformers/DeformerGroomGuidesRead.ush, строка 24 · function

```
float3x4 BuildRigidTransform(float4x4 RigidTransform)
```

Возвращает результат float3x4 с аргументами RigidTransform[0], RigidTransform[1], RigidTransform[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает float3x4(RigidTransform[0], RigidTransform[1], RigidTransform[2])
```

<a id="sym-649893"></a>

## BuildGuidesSkinnedTransform

Plugins/Runtime/HairStrands/Shaders/Private/Deformers/DeformerGroomGuidesRead.ush, строка 35 · function

```
float3x4 BuildGuidesSkinnedTransform(uint CurveIndex,Buffer<float4> TrianglePositions,Buffer<uint> BarycentricCoordinates,Buffer<uint> TriangleIndices)
```

AST · строки 35–46

```
38 Объявляет — const float3 BarycentricCoord = UnpackBarycentrics(BarycentricCoordinates[CurveIndex]);
39 Объявляет — const uint TriangleIndex = TriangleIndices[CurveIndex];
41 Объявляет — const FHairMeshBasis MeshBasis = GetHairMeshBasis(TriangleIndex, TrianglePositions, BarycentricCoord);
43 Возвращает float3x4(MeshBasis.BaseT.x, MeshBasis.BaseB.x, MeshBasis.BaseN.x, MeshBasis.BaseO.x, MeshBasis.BaseT.y, MeshBasis.BaseB.y, MeshBasis.BaseN.y, MeshBasis.BaseO.y, MeshBasis.BaseT.z, MeshBasis.BaseB.z, MeshBasis.BaseN.z, MeshBasis.BaseO.z)
```

<a id="sym-649894"></a>

## BuildRigidTransform

Plugins/Runtime/HairStrands/Shaders/Private/Deformers/DeformerGroomStrandsRead.ush, строка 26 · function

```
float3x4 BuildRigidTransform(float4x4 RigidTransform)
```

Возвращает результат float3x4 с аргументами RigidTransform[0], RigidTransform[1], RigidTransform[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает float3x4(RigidTransform[0], RigidTransform[1], RigidTransform[2])
```

<a id="sym-649895"></a>

## BuildStrandsSkinnedTransform

Plugins/Runtime/HairStrands/Shaders/Private/Deformers/DeformerGroomStrandsRead.ush, строка 38 · function

```
float3x4 BuildStrandsSkinnedTransform(uint CurveIndex,Buffer<float4> TrianglePositions,Buffer<uint> CurveBarycentricCoordinates,Buffer<uint> CurveTriangleIndices)
```

AST · строки 38–49

```
41 Объявляет — const float3 BarycentricCoord = UnpackBarycentrics(CurveBarycentricCoordinates[CurveIndex]);
42 Объявляет — const uint TriangleIndex = CurveTriangleIndices[CurveIndex];
44 Объявляет — const FHairMeshBasis MeshBasis = GetHairMeshBasis(TriangleIndex, TrianglePositions, BarycentricCoord);
46 Возвращает float3x4(MeshBasis.BaseT.x, MeshBasis.BaseB.x, MeshBasis.BaseN.x, MeshBasis.BaseO.x, MeshBasis.BaseT.y, MeshBasis.BaseB.y, MeshBasis.BaseN.y, MeshBasis.BaseO.y, MeshBasis.BaseT.z, MeshBasis.BaseB.z, MeshBasis.BaseN.z, MeshBasis.BaseO.z)
```

<a id="sym-649896"></a>

## ReadPointData

Plugins/Runtime/HairStrands/Shaders/Private/Deformers/DeformerGroomStrandsRead.ush, строка 55 · function

```
FHairControlPoint ReadPointData(uint PointIndex)
```

AST с фрагментами · строки 55–71

```
57 Объявляет — const uint MaxControlPoints = {DataInterfaceName}
57 Операция — _PointCount
58 Если (PointIndex >= MaxControlPoints)
60   Возвращает (FHairControlPoint)0
64 Возвращает ReadHairControlPoint( {DataInterfaceName}_PositionBuffer, PointIndex, {DataInterfaceName}_GetHairInstancePositionOffset(), {DataInterfaceName}_Radius, {DataInterfaceName}
69 Операция — _RootScale, {DataInterfaceName}
```

<a id="sym-649897"></a>

## ReadCurveData

Plugins/Runtime/HairStrands/Shaders/Private/Deformers/DeformerGroomStrandsRead.ush, строка 73 · function

```
FHairCurve ReadCurveData(uint CurveIndex)
```

AST с фрагментами · строки 73–82

```
75 Объявляет — const uint MaxCurve = {DataInterfaceName}
75 Операция — _CurveCount
76 Если (CurveIndex >= MaxCurve)
78   Возвращает (FHairCurve)0
81 Возвращает ReadHairCurve({DataInterfaceName}_CurveBuffer, CurveIndex)
```

<a id="sym-649898"></a>

## InternalSetHairStrandsAttributes

Plugins/Runtime/HairStrands/Shaders/Private/Deformers/DeformerGroomStrandsWrite.ush, строка 22 · function

```
void InternalSetHairStrandsAttributes(uint Index,uint AttributeOffsetInBytes,uint AttributeStrideInBytes,RWByteAddressBuffer InAttributeBuffer,uint In,uint InIndexToChunkDivAsShift,uint InChunkElementCount,uint InChunkStrideInBytes)
```

AST · строки 22–42

```
25 Объявляет — const uint ChunkIndex = Index >> InIndexToChunkDivAsShift;
26 Обновляет Index операцией -= с ChunkIndex * InChunkElementCount
27 Обновляет AttributeOffsetInBytes операцией += с ChunkIndex * InChunkStrideInBytes
30 Объявляет — const uint Address = AttributeOffsetInBytes + Index * AttributeStrideInBytes;
31 Объявляет — const uint Address_4BytesAligned = Address & (~0x3);
32 Объявляет — const uint ElementIndex = Address - Address_4BytesAligned;
35 Объявляет — const uint Mask = (1u<<(AttributeStrideInBytes*8u))-1u;
36 Объявляет — const uint AttributeMask = Mask << (ElementIndex*8);
37 Объявляет — const uint AttributeValue = In << (ElementIndex*8);
40 Вызывает InAttributeBuffer.InterlockedAnd(Address_4BytesAligned, ~AttributeMask)
41 Вызывает InAttributeBuffer.InterlockedOr(Address_4BytesAligned, AttributeValue)
```

<a id="sym-649899"></a>

## InternalSetHairStrandsAttributes32

Plugins/Runtime/HairStrands/Shaders/Private/Deformers/DeformerGroomStrandsWrite.ush, строка 44 · function

```
void InternalSetHairStrandsAttributes32(uint Index,uint AttributeOffsetInBytes,uint AttributeStrideInBytes,RWByteAddressBuffer InAttributeBuffer,uint In,uint InIndexToChunkDivAsShift,uint InChunkElementCount,uint InChunkStrideInBytes)
```

AST · строки 44–57

```
47 Объявляет — const uint ChunkIndex = Index >> InIndexToChunkDivAsShift;
48 Обновляет Index операцией -= с ChunkIndex * InChunkElementCount
49 Обновляет AttributeOffsetInBytes операцией += с ChunkIndex * InChunkStrideInBytes
52 Объявляет — const uint Address = AttributeOffsetInBytes + Index * AttributeStrideInBytes;
53 Объявляет — const uint Address_4BytesAligned = Address & (~0x3);
56 Вызывает InAttributeBuffer.Store(Address_4BytesAligned, In)
```

<a id="sym-649900"></a>

## ComputeMaterialFrame

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraAngularSpringMaterial.ush, строка 10 · function

```
void ComputeMaterialFrame(in int StrandsSize)
```

AST · строки 10–31

```
12 Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
13 Если ( LocalIndex == 0 )
15   Объявляет — float4 NodeQuaternion = SharedNodeOrientation[GGroupThreadId.x];
16   Объявляет — float3 TangentPrev = normalize(SharedNodePosition[GGroupThreadId.x+1] - SharedNodePosition[GGroupThreadId.x]);
17   Объявляет — float3 TangentNext = TangentPrev;
19   Цикл — for (int EdgeIndex = 1, EdgeEnd = StrandsSize-1; EdgeIndex < EdgeEnd; ++EdgeIndex)
21     Записывает в TangentPrev значение TangentNext
22     Записывает в TangentNext значение normalize(SharedNodePosition[GGroupThreadId.x+EdgeIndex+1] - SharedNodePosition[GGroupThreadId.x+EdgeIndex])
24     Записывает в NodeQuaternion значение NormalizeQuat( MultiplyQuat( FindQuatBetweenNormals(TangentPrev,TangentNext), NodeQuaternion ) )
25     Записывает в SharedNodeOrientation[GGroupThreadId.x+EdgeIndex] значение NodeQuaternion
26     Вызывает GroupMemoryBarrier()
28   Вызывает GroupMemoryBarrier()
30 Вызывает GroupMemoryBarrier()
```

<a id="sym-649901"></a>

## UpdateMaterialFrame

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraAngularSpringMaterial.ush, строка 33 · function

```
void UpdateMaterialFrame(in int StrandsSize)
```

AST · строки 33–45

```
35 Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
36 Если ( (LocalIndex > 0) && (LocalIndex < StrandsSize-1) )
38   Объявляет — float4 NodeQuaternion = SharedNodeOrientation[GGroupThreadId.x];
39   Объявляет — float3 TangentPrev = RotateVectorByQuat( float3(0,0,1), NodeQuaternion);
40   Объявляет — float3 TangentNext = normalize(SharedNodePosition[GGroupThreadId.x+1] - SharedNodePosition[GGroupThreadId.x]);
42   Записывает в SharedNodeOrientation[GGroupThreadId.x] значение NormalizeQuat( MultiplyQuat( FindQuatBetweenNormals(TangentPrev,TangentNext), NodeQuaternion) )
44 Вызывает GroupMemoryBarrier()
```

<a id="sym-649902"></a>

## SetupAngularSpringMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraAngularSpringMaterial.ush, строка 74 · function

```
void SetupAngularSpringMaterial(in int StrandsSize,in float YoungModulus,in float RodThickness,in float RestLength,in float DeltaTime,in bool ProjectConstraint,in float MaterialDamping,out float OutMaterialCompliance,out float OutMaterialWeight,out float3 OutMaterialMultiplier)
```

AST · строки 74–83

```
77 Записывает в OutMaterialCompliance значение 0.0
78 Записывает в OutMaterialWeight значение 0.0
79 Записывает в OutMaterialMultiplier значение float3(0,0,0)
81 Объявляет — float MaterialMultiplier = 0;
82 Вызывает SetupStretchSpringMaterial(StrandsSize,YoungModulus,RodThickness,RestLength,DeltaTime,ProjectConstraint,MaterialDamping,OutMaterialCompliance,OutMaterialWeight,MaterialMultiplier)
```

<a id="sym-649903"></a>

## UpdateAngularSpringMultiplier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraAngularSpringMaterial.ush, строка 85 · function

```
void UpdateAngularSpringMultiplier(in float RestLength,in float3 RestDirection,in float DeltaTime,in bool ProjectConstraint,in float MaterialDamping,in float InMaterialCompliance,in float InMaterialWeight,inout float3 OutMaterialMultiplier)
```

AST · строки 85–109

```
87 Объявляет — const float3 EdgeDirection = SharedNodePosition[GGroupThreadId.x] - SharedNodePosition[GGroupThreadId.x-1];
88 Объявляет — const float3 DeltaVelocity = (EdgeDirection - ( SharedPreviousPosition[GGroupThreadId.x] - SharedPreviousPosition[GGroupThreadId.x-1] ) ) / DeltaTime;
90 Объявляет — const float4 ParentFrame = SlerpQuat(SharedNodeOrientation[GGroupThreadId.x-2],SharedNodeOrientation[GGroupThreadId.x-2],0.5);
91 Объявляет — const float3 TargetDirection = RotateVectorByQuat(RestDirection,ParentFrame);
94 Объявляет — const float3 DeltaLambda = -((EdgeDirection - TargetDirection)/RestLength + OutMaterialMultiplier * InMaterialCompliance + MaterialDamping * DeltaVelocity /RestLength) * InMaterialWeight;
98 Обновляет OutMaterialMultiplier операцией += с DeltaLambda
101 Объявляет — const float3 PositionDelta = DeltaLambda/RestLength;
104 Обновляет SharedNodePosition[GGroupThreadId.x] операцией += с PositionDelta * SharedInverseMass[GGroupThreadId.x]
105 Если (!ProjectConstraint)
107   Обновляет SharedNodePosition[GGroupThreadId.x-1] операцией -= с PositionDelta * SharedInverseMass[GGroupThreadId.x-1]
```

<a id="sym-649904"></a>

## SolveAngularSpringMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraAngularSpringMaterial.ush, строка 111 · function

```
void SolveAngularSpringMaterial(in bool EnableConstraint,in int StrandsSize,in float RestLength,in float3 RestDirection,in float DeltaTime,in float MaterialDamping,in float MaterialCompliance,in float MaterialWeight,in float3 MaterialMultiplier,out float3 OutMaterialMultiplier)
```

AST · строки 111–136

```
114 Записывает в OutMaterialMultiplier значение MaterialMultiplier
116 Если (EnableConstraint)
118   Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
119   Если ( LocalIndex > 1)
121     Объявляет — const int IsRed = (GGroupThreadId.x % 2) == 0;
123     Если (!IsRed)
125       Вызывает UpdateAngularSpringMultiplier(RestLength,RestDirection,DeltaTime,false,MaterialDamping,MaterialCompliance,MaterialWeight,OutMaterialMultiplier)
127     Вызывает GroupMemoryBarrier()
129     Если (IsRed)
131       Вызывает UpdateAngularSpringMultiplier(RestLength,RestDirection,DeltaTime,false,MaterialDamping,MaterialCompliance,MaterialWeight,OutMaterialMultiplier)
133     Вызывает GroupMemoryBarrier()
```

<a id="sym-649905"></a>

## ProjectAngularSpringMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraAngularSpringMaterial.ush, строка 138 · function

```
void ProjectAngularSpringMaterial(in bool EnableConstraint,in int StrandsSize,in float YoungModulus,in float RodThickness,in float RestLength,in float3 RestDirection,in float DeltaTime,out float3 OutNodePosition)
```

AST · строки 138–164

```
140 Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
141 Если (DeltaTime != 0.0 && EnableConstraint)
143   Объявляет — float MaterialCompliance = 0.0;
144   Объявляет — float MaterialWeight = 0.0;
145   Объявляет — float3 MaterialMultiplier = float3(0,0,0);
147   Вызывает SetupAngularSpringMaterial(StrandsSize, YoungModulus, RodThickness, RestLength, DeltaTime, true, 0.0, MaterialCompliance, MaterialWeight, MaterialMultiplier)
150   Цикл — for(int i = 2; i < StrandsSize; ++i)
153     Если ( LocalIndex == i )
155       Вызывает UpdateAngularSpringMultiplier(RestLength,RestDirection,DeltaTime,true,0.0,MaterialCompliance,MaterialWeight,MaterialMultiplier)
157     Вызывает GroupMemoryBarrier()
162 Вызывает GroupMemoryBarrier()
163 Записывает в OutNodePosition значение SharedNodePosition[GGroupThreadId.x]
```

<a id="sym-649906"></a>

## SetupVolumeSpringMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraConstantVolumeMaterial.ush, строка 10 · function

```
void SetupVolumeSpringMaterial(in int StrandsSize,in float YoungModulus,in float RestVolume,in float DeltaTime,in bool ProjectConstraint,in float MaterialDamping,out float OutMaterialCompliance,out float OutMaterialWeight,out float OutMaterialMultiplier)
```

AST · строки 10–25

```
13 Записывает в OutMaterialCompliance значение 0.0
14 Записывает в OutMaterialWeight значение 0.0
15 Записывает в OutMaterialMultiplier значение 0.0
17 Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
18 Если ( LocalIndex > 2 )
23   Записывает в OutMaterialCompliance значение RestVolume/(YoungModulus*DeltaTime*DeltaTime)
```

<a id="sym-649907"></a>

## UpdateVolumeSpringMultiplier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraConstantVolumeMaterial.ush, строка 27 · function

```
void UpdateVolumeSpringMultiplier(in float RestVolume,in float DeltaTime,in bool ProjectConstraint,in float MaterialDamping,in float MaterialCompliance,in float MaterialWeight,inout float OutMaterialMultiplier)
```

AST · строки 27–75

```
29 Объявляет — const int NodeIndexA = GGroupThreadId.x;
30 Объявляет — const int NodeIndexB = GGroupThreadId.x-1;
31 Объявляет — const int NodeIndexC = GGroupThreadId.x-2;
32 Объявляет — const int NodeIndexD = GGroupThreadId.x-3;
34 Объявляет — const float3 EdgeVectorA = SharedNodePosition[NodeIndexB] - SharedNodePosition[NodeIndexA];
35 Объявляет — const float3 EdgeVectorB = SharedNodePosition[NodeIndexC] - SharedNodePosition[NodeIndexA];
36 Объявляет — const float3 EdgeVectorC = SharedNodePosition[NodeIndexD] - SharedNodePosition[NodeIndexA];
38 Объявляет — const float NodesVolume = dot(cross(EdgeVectorB,EdgeVectorC),EdgeVectorA);
40 Объявляет — const float3 ConstraintGradB = cross(EdgeVectorB,EdgeVectorC);
41 Объявляет — const float3 ConstraintGradC = cross(EdgeVectorC,EdgeVectorA);
42 Объявляет — const float3 ConstraintGradD = cross(EdgeVectorA,EdgeVectorB);
43 Объявляет — const float3 ConstraintGradA = -ConstraintGradB-ConstraintGradC-ConstraintGradD;
45 Объявляет — const float3 NodeVelocityA = ( SharedNodePosition[NodeIndexA] - SharedPreviousPosition[NodeIndexA] ) / DeltaTime;
46 Объявляет — const float3 NodeVelocityB = ( SharedNodePosition[NodeIndexB] - SharedPreviousPosition[NodeIndexB] ) / DeltaTime;
47 Объявляет — const float3 NodeVelocityC = ( SharedNodePosition[NodeIndexC] - SharedPreviousPosition[NodeIndexC] ) / DeltaTime;
48 Объявляет — const float3 NodeVelocityD = ( SharedNodePosition[NodeIndexD] - SharedPreviousPosition[NodeIndexD] ) / DeltaTime;
50 Объявляет — const float SumInverseMass = !ProjectConstraint ? ( dot(ConstraintGradA,ConstraintGradA) * SharedInverseMass[NodeIndexA] + dot(ConstraintGradB,ConstraintGradB) * SharedInverseMass[NodeIndexB] + dot(ConstraintGradC,ConstraintGradC) * SharedInverseMass[NodeIndexC] + dot(ConstraintGradD,ConstraintGradD) * SharedInverseMass[NodeIndexD] ) : dot(ConstraintGradA,ConstraintGradA) * SharedInverseMass[NodeIndexA] ;
56 Объявляет — const float SchurDiagonal = (1.0 + MaterialDamping) * SumInverseMass + MaterialCompliance;
57 Объявляет — const float ConstraintWeight = ( SchurDiagonal != 0.0 ) ? 1.0 / SchurDiagonal : 0.0;
60 Объявляет — const float DeltaLambda = -((NodesVolume - RestVolume) + OutMaterialMultiplier * MaterialCompliance + MaterialDamping * (dot(ConstraintGradA,NodeVelocityA)+dot(ConstraintGradB,NodeVelocityB)+dot(ConstraintGradC,NodeVelocityC)+dot(ConstraintGradD,NodeVelocityD) ) ) * ConstraintWeight;
65 Записывает в OutMaterialMultiplier значение NodesVolume
68 Обновляет SharedNodePosition[NodeIndexA] операцией += с ConstraintGradA * DeltaLambda * SharedInverseMass[NodeIndexA]
69 Если (!ProjectConstraint)
71   Обновляет SharedNodePosition[NodeIndexB] операцией += с ConstraintGradB * DeltaLambda * SharedInverseMass[NodeIndexB]
72   Обновляет SharedNodePosition[NodeIndexC] операцией += с ConstraintGradC * DeltaLambda * SharedInverseMass[NodeIndexC]
73   Обновляет SharedNodePosition[NodeIndexD] операцией += с ConstraintGradD * DeltaLambda * SharedInverseMass[NodeIndexD]
```

<a id="sym-649908"></a>

## SolveVolumeSpringMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraConstantVolumeMaterial.ush, строка 77 · function

```
void SolveVolumeSpringMaterial(in bool EnableConstraint,in int StrandsSize,in float RestVolume,in float DeltaTime,in float MaterialDamping,in float MaterialCompliance,in float MaterialWeight,in float MaterialMultiplier,out float OutMaterialMultiplier)
```

AST · строки 77–98

```
80 Записывает в OutMaterialMultiplier значение MaterialMultiplier
81 Если (EnableConstraint)
83   Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
84   Если ( LocalIndex > 2)
86     Цикл — for(int i = 3; i < StrandsSize; ++i)
88       Если ( LocalIndex == i )
91         Вызывает UpdateVolumeSpringMultiplier(RestVolume,DeltaTime,false,0.0,0.0,MaterialWeight,OutMaterialMultiplier)
93       Вызывает GroupMemoryBarrier()
97 Вызывает GroupMemoryBarrier()
```

<a id="sym-649909"></a>

## FloatToUint

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraCopyBoundingBox.usf, строка 9 · function

```
uint FloatToUint(in float FloatValue)
```

AST · строки 9–15

```
11 Объявляет — uint3 UnsignedValue = asuint(FloatValue);
12 Обновляет UnsignedValue операцией ^= с (1+~(UnsignedValue >> 31) | 0x80000000)
14 Возвращает UnsignedValue
```

<a id="sym-649910"></a>

## SetupAlignRodMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraCosseratRodMaterial.ush, строка 10 · function

```
void SetupAlignRodMaterial(in int StrandsSize,in float YoungModulus,in float RodThickness,in float RestLength,in float DeltaTime,in bool ProjectConstraint,in float MaterialDamping,out float OutMaterialCompliance,out float OutMaterialWeight,out float3 OutMaterialMultiplier)
```

AST · строки 10–31

```
13 Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
15 Записывает в OutMaterialMultiplier значение float3(0, 0, 0)
16 Записывает в OutMaterialCompliance значение 0.0
17 Записывает в OutMaterialWeight значение 0.0
19 Если ( LocalIndex > 1 )
24   Записывает в OutMaterialCompliance значение 4.0/(YoungModulus*PI*RodThickness*RestLength*RodThickness*DeltaTime*DeltaTime)
26   Объявляет — const float SumInverseMass = SharedInverseInertia[GGroupThreadId.x-1]*4.0;
28   Объявляет — const float SchurDiagonal = ( (1.0 + MaterialDamping / DeltaTime ) * SumInverseMass + OutMaterialCompliance );
29   Записывает в OutMaterialWeight значение ( SchurDiagonal != 0.0 ) ? 1.0 / SchurDiagonal : 0.0
```

<a id="sym-649911"></a>

## UpdateAlignRodMultiplier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraCosseratRodMaterial.ush, строка 33 · function

```
void UpdateAlignRodMultiplier(in float RestLength,in float DeltaTime,in bool ProjectConstraint,in float MaterialDamping,in float MaterialCompliance,in float MaterialWeight,inout float3 OutMaterialMultiplier)
```

AST · строки 33–65

```
35 Объявляет — float3 TargetDirection;
36 Объявляет — float4 q0 = SharedNodeOrientation[GGroupThreadId.x-1];
37 Записывает в TargetDirection[0] значение 2.0 * (q0.x * q0.z + q0.w * q0.y)
38 Записывает в TargetDirection[1] значение 2.0 * (q0.y * q0.z - q0.w * q0.x)
39 Записывает в TargetDirection[2] значение q0.w * q0.w - q0.x * q0.x - q0.y * q0.y + q0.z * q0.z
41 Объявляет — const float4 qebar = float4(-q0.y, q0.x, -q0.w, q0.z);
42 Объявляет — const float3 EdgeDirection = SharedNodePosition[GGroupThreadId.x] - SharedNodePosition[GGroupThreadId.x-1];
44 Объявляет — const float3 DeltaVelocity = (EdgeDirection - ( SharedPreviousPosition[GGroupThreadId.x] - SharedPreviousPosition[GGroupThreadId.x-1] ) ) / DeltaTime;
45 Объявляет — const float4 DeltaQuat = (SharedNodeOrientation[GGroupThreadId.x-1] - SharedPreviousOrientation[GGroupThreadId.x-1]) / DeltaTime;
47 Объявляет — const float4 eqbar = InverseQuat(qebar);
48 Объявляет — const float3 QuatDamping = -2.0 * ( eqbar.xyz * DeltaQuat.w + eqbar.w * DeltaQuat.xyz - cross(eqbar.xyz,DeltaQuat.xyz) );
51 Объявляет — const float3 DeltaLambda = -( EdgeDirection / RestLength - TargetDirection + OutMaterialMultiplier * MaterialCompliance + MaterialDamping * QuatDamping ) * MaterialWeight;
55 Обновляет OutMaterialMultiplier операцией += с DeltaLambda
59 Объявляет — const float4 QuaternionDelta = -2.0 * float4( DeltaLambda.xyz * qebar.w + cross(DeltaLambda.xyz, qebar.xyz), - dot(DeltaLambda.xyz, qebar.xyz) );
63 Обновляет q0 операцией += с QuaternionDelta * SharedInverseInertia[GGroupThreadId.x-1]
64 Записывает в SharedNodeOrientation[GGroupThreadId.x-1] значение NormalizeQuat(q0)
```

<a id="sym-649912"></a>

## SolveAlignRodMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraCosseratRodMaterial.ush, строка 67 · function

```
void SolveAlignRodMaterial(in bool EnableConstraint,in int StrandsSize,in float RestLength,in float DeltaTime,in float MaterialDamping,in float MaterialCompliance,in float MaterialWeight,in float3 MaterialMultiplier,out float3 OutMaterialMultiplier)
```

AST · строки 67–91

```
70 Записывает в OutMaterialMultiplier значение MaterialMultiplier
71 Если (DeltaTime != 0.0 && EnableConstraint)
73   Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
74   Если ( LocalIndex > 1)
76     Объявляет — const int IsRed = (GGroupThreadId.x % 2) == 0;
78     Если (IsRed)
80       Вызывает UpdateAlignRodMultiplier(RestLength,DeltaTime,false,MaterialDamping,MaterialCompliance,MaterialWeight,OutMaterialMultiplier)
83     Вызывает GroupMemoryBarrier()
84     Если (!IsRed)
86       Вызывает UpdateAlignRodMultiplier(RestLength,DeltaTime,false,MaterialDamping,MaterialCompliance,MaterialWeight,OutMaterialMultiplier)
88     Вызывает GroupMemoryBarrier()
```

<a id="sym-649913"></a>

## ProjectAlignRodMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraCosseratRodMaterial.ush, строка 93 · function

```
void ProjectAlignRodMaterial(in bool EnableConstraint,in int StrandsSize,in float YoungModulus,in float RodThickness,in float RestLength,in float DeltaTime,out float4 OutNodeOrientation)
```

AST · строки 93–118

```
95 Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
96 Если (DeltaTime != 0.0 && EnableConstraint)
98   Объявляет — float MaterialCompliance = 0.0;
99   Объявляет — float MaterialWeight = 0.0;
100   Объявляет — float3 MaterialMultiplier = float3(0,0,0);
102   Вызывает SetupAlignRodMaterial(StrandsSize, YoungModulus, RodThickness, RestLength, DeltaTime, true, 0.0, MaterialCompliance, MaterialWeight, MaterialMultiplier)
104   Если ( LocalIndex > 1 )
106     Цикл — for(int i = 2; i < StrandsSize; ++i)
108       Если ( LocalIndex == i)
110         Вызывает UpdateAlignRodMultiplier(RestLength,DeltaTime,true,0.0,MaterialCompliance,MaterialWeight,MaterialMultiplier)
112       Вызывает GroupMemoryBarrier()
116 Вызывает GroupMemoryBarrier()
117 Записывает в OutNodeOrientation значение SharedNodeOrientation[GGroupThreadId.x]
```

<a id="sym-649914"></a>

## SetupStretchRodMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraCosseratRodMaterial.ush, строка 125 · function

```
void SetupStretchRodMaterial(in int StrandsSize,in float YoungModulus,in float RodThickness,in float RestLength,in float DeltaTime,in bool ProjectConstraint,in float MaterialDamping,out float OutMaterialCompliance,out float OutMaterialWeight,out float3 OutMaterialMultiplier)
```

AST · строки 125–147

```
128 Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
130 Записывает в OutMaterialMultiplier значение float3(0, 0, 0)
131 Записывает в OutMaterialWeight значение 0.0
132 Записывает в OutMaterialCompliance значение 0.0
134 Если ( LocalIndex > 1 )
139   Записывает в OutMaterialCompliance значение 4.0/(YoungModulus*PI*RodThickness*RestLength*RodThickness*DeltaTime*DeltaTime)
141   Объявляет — const float SumInverseMass = !ProjectConstraint ? ( SharedInverseMass[GGroupThreadId.x] + SharedInverseMass[GGroupThreadId.x-1] ) / (RestLength*RestLength) : SharedInverseMass[GGroupThreadId.x] / (RestLength*RestLength) ;
144   Объявляет — const float SchurDiagonal = ( (1.0 + MaterialDamping / DeltaTime ) * SumInverseMass + OutMaterialCompliance );
145   Записывает в OutMaterialWeight значение ( SchurDiagonal != 0.0 ) ? 1.0 / SchurDiagonal : 0.0
```

<a id="sym-649915"></a>

## UpdateStretchRodMultiplier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraCosseratRodMaterial.ush, строка 149 · function

```
void UpdateStretchRodMultiplier(in float RestLength,in float DeltaTime,in bool ProjectConstraint,in float MaterialDamping,in float MaterialCompliance,in float MaterialWeight,inout float3 OutMaterialMultiplier)
```

AST · строки 149–178

```
151 Объявляет — float3 TargetDirection;
152 Объявляет — float4 q0 = SharedNodeOrientation[GGroupThreadId.x-1];
153 Записывает в TargetDirection[0] значение 2.0 * (q0.x * q0.z + q0.w * q0.y)
154 Записывает в TargetDirection[1] значение 2.0 * (q0.y * q0.z - q0.w * q0.x)
155 Записывает в TargetDirection[2] значение q0.w * q0.w - q0.x * q0.x - q0.y * q0.y + q0.z * q0.z
157 Объявляет — const float4 qebar = float4(-q0.y, q0.x, -q0.w, q0.z);
158 Объявляет — const float3 EdgeDirection = SharedNodePosition[GGroupThreadId.x] - SharedNodePosition[GGroupThreadId.x-1];
160 Объявляет — const float3 DeltaVelocity = (EdgeDirection - ( SharedPreviousPosition[GGroupThreadId.x] - SharedPreviousPosition[GGroupThreadId.x-1] ) ) / DeltaTime;
163 Объявляет — const float3 DeltaLambda = -( EdgeDirection / RestLength - TargetDirection + OutMaterialMultiplier * MaterialCompliance + MaterialDamping * DeltaVelocity/RestLength ) * MaterialWeight;
167 Обновляет OutMaterialMultiplier операцией += с DeltaLambda
170 Объявляет — const float3 PositionDelta = DeltaLambda/RestLength;
173 Обновляет SharedNodePosition[GGroupThreadId.x] операцией += с PositionDelta * SharedInverseMass[GGroupThreadId.x]
174 Если (!ProjectConstraint)
176   Обновляет SharedNodePosition[GGroupThreadId.x-1] операцией -= с PositionDelta * SharedInverseMass[GGroupThreadId.x-1]
```

<a id="sym-649916"></a>

## SolveStretchRodMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraCosseratRodMaterial.ush, строка 180 · function

```
void SolveStretchRodMaterial(in bool EnableConstraint,in int StrandsSize,in float RestLength,in float DeltaTime,in float MaterialDamping,in float MaterialCompliance,in float MaterialWeight,in float3 MaterialMultiplier,out float3 OutMaterialMultiplier)
```

AST · строки 180–204

```
183 Записывает в OutMaterialMultiplier значение MaterialMultiplier
184 Если (DeltaTime != 0.0 && EnableConstraint)
186   Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
187   Если ( LocalIndex > 1)
189     Объявляет — const int IsRed = (GGroupThreadId.x % 2) == 0;
191     Если (IsRed)
193       Вызывает UpdateStretchRodMultiplier(RestLength,DeltaTime,false,MaterialDamping,MaterialCompliance,MaterialWeight,OutMaterialMultiplier)
196     Вызывает GroupMemoryBarrier()
197     Если (!IsRed)
199       Вызывает UpdateStretchRodMultiplier(RestLength,DeltaTime,false,MaterialDamping,MaterialCompliance,MaterialWeight,OutMaterialMultiplier)
201     Вызывает GroupMemoryBarrier()
```

<a id="sym-649917"></a>

## ProjectStretchRodMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraCosseratRodMaterial.ush, строка 206 · function

```
void ProjectStretchRodMaterial(in bool EnableConstraint,in int StrandsSize,in float YoungModulus,in float RodThickness,in float RestLength,in float DeltaTime,out float3 OutNodePosition)
```

AST · строки 206–231

```
208 Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
209 Если (DeltaTime != 0.0 && EnableConstraint)
211   Объявляет — float MaterialCompliance = 0.0;
212   Объявляет — float MaterialWeight = 0.0;
213   Объявляет — float3 MaterialMultiplier = float3(0,0,0);
215   Вызывает SetupStretchRodMaterial(StrandsSize, YoungModulus, RodThickness, RestLength, DeltaTime, true, 0.0, MaterialCompliance, MaterialWeight, MaterialMultiplier)
217   Если ( LocalIndex > 1 )
219     Цикл — for(int i = 2; i < StrandsSize; ++i)
221       Если ( LocalIndex == i)
223         Вызывает UpdateStretchRodMultiplier(RestLength,DeltaTime,true,0.0,MaterialCompliance,MaterialWeight,MaterialMultiplier)
225       Вызывает GroupMemoryBarrier()
229 Вызывает GroupMemoryBarrier()
230 Записывает в OutNodePosition значение SharedNodePosition[GGroupThreadId.x]
```

<a id="sym-649918"></a>

## SetupBendRodMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraCosseratRodMaterial.ush, строка 238 · function

```
void SetupBendRodMaterial(in int StrandsSize,in float YoungModulus,in float RodThickness,in float RestLength,in float DeltaTime,in bool ProjectConstraint,in float MaterialDamping,out float OutMaterialCompliance,out float OutMaterialWeight,out float3 OutMaterialMultiplier)
```

AST · строки 238–263

```
241 Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
243 Записывает в OutMaterialMultiplier значение float3(0, 0, 0)
244 Записывает в OutMaterialWeight значение 0.0
245 Записывает в OutMaterialCompliance значение 0.0
247 Если ( LocalIndex > 0 )
252   Объявляет — const float InverseMoment = SharedInverseInertia[GGroupThreadId.x];
253   Записывает в OutMaterialCompliance значение InverseMoment / (YoungModulus*DeltaTime*DeltaTime)
257   Объявляет — const float SumInverseMass = !ProjectConstraint ? ( SharedInverseInertia[GGroupThreadId.x] + SharedInverseInertia[GGroupThreadId.x-1] ) * 4.0 / (RestLength*RestLength) : SharedInverseInertia[GGroupThreadId.x] * 4.0 / (RestLength*RestLength);
260   Объявляет — const float SchurDiagonal = ( (1.0 + MaterialDamping / DeltaTime ) * SumInverseMass + OutMaterialCompliance );
261   Записывает в OutMaterialWeight значение ( SchurDiagonal != 0.0 ) ? 1.0 / SchurDiagonal : 0.0
```

<a id="sym-649919"></a>

## UpdateBendRodMultiplier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraCosseratRodMaterial.ush, строка 265 · function

```
void UpdateBendRodMultiplier(in float RestLength,in float4 RestDarboux,in float DeltaTime,in bool ProjectConstraint,in float MaterialDamping,in float MaterialCompliance,in float MaterialWeight,inout float3 OutMaterialMultiplier)
```

AST · строки 265–300

```
267 Объявляет — float4 q0 = SharedNodeOrientation[GGroupThreadId.x-1];
268 Объявляет — float4 q1 = SharedNodeOrientation[GGroupThreadId.x];
269 Объявляет — const float4 CurrentDarboux = float4( q1.xyz * q0.w - q0.xyz * q1.w + cross(-q0.xyz, q1.xyz), q0.w * q1.w - dot(-q0.xyz, q1.xyz));
272 Объявляет — const float InverseRestLength = 2.0 / RestLength;
274 Объявляет — const float4 OmegaPlus = (CurrentDarboux + RestDarboux) * InverseRestLength;
275 Объявляет — const float4 OmegaMinus = (CurrentDarboux - RestDarboux) * InverseRestLength;
277 Объявляет — const float4 DeltaQuat0 = (SharedNodeOrientation[GGroupThreadId.x-1] - SharedPreviousOrientation[GGroupThreadId.x-1]) / DeltaTime;
278 Объявляет — const float4 DeltaQuat1 = (SharedNodeOrientation[GGroupThreadId.x] - SharedPreviousOrientation[GGroupThreadId.x]) / DeltaTime;
280 Объявляет — const float3 QuatDamping = - q0.xyz * DeltaQuat1.w + q0.w * DeltaQuat1.xyz - cross(q0.xyz,DeltaQuat1.xyz) + q1.xyz * DeltaQuat0.w - q1.w * DeltaQuat0.xyz + cross(q1.xyz,DeltaQuat0.xyz);
283 Объявляет — float4 DeltaOmega = (dot(OmegaPlus,OmegaPlus) > dot(OmegaMinus,OmegaMinus) ) ? OmegaMinus : OmegaPlus;
284 Обновляет DeltaOmega.xyz операцией += с OutMaterialMultiplier * MaterialCompliance + MaterialDamping * QuatDamping * InverseRestLength
285 Записывает в DeltaOmega.w значение 0
286 Обновляет DeltaOmega операцией *= с -MaterialWeight
288 Обновляет OutMaterialMultiplier операцией += с DeltaOmega.xyz
290 Обновляет SharedNodeOrientation[GGroupThreadId.x] операцией += с SharedInverseInertia[GGroupThreadId.x] * float4( DeltaOmega.xyz * q0.w + cross(q0.xyz, DeltaOmega.xyz), - dot(q0.xyz, DeltaOmega.xyz)) * InverseRestLength
292 Записывает в SharedNodeOrientation[GGroupThreadId.x] значение NormalizeQuat(SharedNodeOrientation[GGroupThreadId.x])
294 Если (!ProjectConstraint)
296   Обновляет SharedNodeOrientation[GGroupThreadId.x-1] операцией -= с SharedInverseInertia[GGroupThreadId.x-1] * float4( DeltaOmega.xyz * q1.w + cross(q1.xyz, DeltaOmega.xyz), - dot(q1.xyz, DeltaOmega.xyz)) * InverseRestLength
298   Записывает в SharedNodeOrientation[GGroupThreadId.x-1] значение NormalizeQuat(SharedNodeOrientation[GGroupThreadId.x-1])
```

<a id="sym-649920"></a>

## SolveBendRodMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraCosseratRodMaterial.ush, строка 302 · function

```
void SolveBendRodMaterial(in bool EnableConstraint,in int StrandsSize,in float RestLength,in float4 RestDarboux,in float DeltaTime,in float MaterialDamping,in float MaterialCompliance,in float MaterialWeight,in float3 MaterialMultiplier,out float3 OutMaterialMultiplier)
```

AST · строки 302–328

```
305 Записывает в OutMaterialMultiplier значение MaterialMultiplier
307 Вызывает UpdateMaterialFrame(StrandsSize)
308 Если (DeltaTime != 0.0 && EnableConstraint)
310   Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
311   Если ( LocalIndex > 0)
313     Объявляет — const int IsRed = (GGroupThreadId.x % 2) == 0;
315     Если (IsRed)
317       Вызывает UpdateBendRodMultiplier(RestLength,RestDarboux,DeltaTime,false,MaterialDamping,MaterialCompliance,MaterialWeight,OutMaterialMultiplier)
320     Вызывает GroupMemoryBarrier()
321     Если (!IsRed)
323       Вызывает UpdateBendRodMultiplier(RestLength,RestDarboux,DeltaTime,false,MaterialDamping,MaterialCompliance,MaterialWeight,OutMaterialMultiplier)
325     Вызывает GroupMemoryBarrier()
```

<a id="sym-649921"></a>

## ProjectBendRodMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraCosseratRodMaterial.ush, строка 330 · function

```
void ProjectBendRodMaterial(in bool EnableConstraint,in int StrandsSize,in float YoungModulus,in float RodThickness,in float RestLength,in float4 RestDarboux,in float DeltaTime,out float4 OutNodeOrientation)
```

AST · строки 330–357

```
332 Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
334 Вызывает UpdateMaterialFrame(StrandsSize)
335 Если (DeltaTime != 0.0 && EnableConstraint)
337   Объявляет — float MaterialCompliance = 0.0;
338   Объявляет — float MaterialWeight = 0.0;
339   Объявляет — float3 MaterialMultiplier = float3(0,0,0);
341   Вызывает SetupBendRodMaterial(StrandsSize, YoungModulus, RodThickness, RestLength, DeltaTime, true, 0.0, MaterialCompliance, MaterialWeight, MaterialMultiplier)
343   Если ( LocalIndex > 0 )
345     Цикл — for(int i = 1; i < StrandsSize; ++i)
347       Если ( LocalIndex == i)
349         Вызывает UpdateBendRodMultiplier(RestLength,RestDarboux,DeltaTime,true,0.0,MaterialCompliance,MaterialWeight,MaterialMultiplier)
351       Вызывает GroupMemoryBarrier()
355 Вызывает GroupMemoryBarrier()
356 Записывает в OutNodeOrientation значение SharedNodeOrientation[GGroupThreadId.x]
```

<a id="sym-649922"></a>

## Uint3ToFloat3

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrands.ush, строка 12 · function

```
float3 Uint3ToFloat3(in uint3 Uint3Vector)
```

AST · строки 12–20

```
14 Объявляет — uint3 SignedVector = Uint3Vector;
15 Обновляет SignedVector.x операцией ^= с (((SignedVector.x >> 31)-1) | 0x80000000)
16 Обновляет SignedVector.y операцией ^= с (((SignedVector.y >> 31)-1) | 0x80000000)
17 Обновляет SignedVector.z операцией ^= с (((SignedVector.z >> 31)-1) | 0x80000000)
19 Возвращает float3(asfloat(SignedVector.x),asfloat(SignedVector.y),asfloat(SignedVector.z))
```

<a id="sym-649923"></a>

## Float3ToUint3

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrands.ush, строка 22 · function

```
uint3 Float3ToUint3(in float3 Float3Vector)
```

AST · строки 22–30

```
24 Объявляет — uint3 UnsignedVector = uint3(asuint(Float3Vector.x),asuint(Float3Vector.y),asuint(Float3Vector.z));
25 Обновляет UnsignedVector.x операцией ^= с (1+~(UnsignedVector.x >> 31) | 0x80000000)
26 Обновляет UnsignedVector.y операцией ^= с (1+~(UnsignedVector.y >> 31) | 0x80000000)
27 Обновляет UnsignedVector.z операцией ^= с (1+~(UnsignedVector.z >> 31) | 0x80000000)
29 Возвращает UnsignedVector
```

<a id="sym-649924"></a>

## FloatToUint

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrands.ush, строка 32 · function

```
uint FloatToUint(in float FloatValue)
```

AST · строки 32–38

```
34 Объявляет — uint UnsignedValue = asuint(FloatValue);
35 Обновляет UnsignedValue операцией ^= с (1+~(UnsignedValue >> 31) | 0x80000000)
37 Возвращает UnsignedValue
```

<a id="sym-649925"></a>

## DeviceMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 88 · prototype

```
DeviceMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649926"></a>

## DeviceMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 111 · prototype

```
DeviceMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649927"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 263 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649928"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 285 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649929"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 291 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649930"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 311 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649931"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 326 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649932"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 334 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649933"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 355 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649934"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 408 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649935"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 433 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649936"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 445 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649937"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 475 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649938"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 486 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649939"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 496 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649940"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 517 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649941"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 522 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649942"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 533 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649943"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 538 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649944"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 541 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649945"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 545 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649946"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 658 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649947"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 663 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649948"></a>

## GroupMemoryBarrier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDataInterfaceHairStrandsTemplate.ush, строка 879 · prototype

```
GroupMemoryBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-649949"></a>

## SolveTridiagSerial2

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDirectSolver.ush, строка 17 · function

```
void SolveTridiagSerial2()
```

AST · строки 17–48

```
19 Если (GGroupThreadId.x == 0)
22   Записывает в SharedTridiagValues[0].z значение SharedTridiagValues[0].z / SharedTridiagValues[0].y
23   Вызывает GroupMemoryBarrier()
24   Записывает в SharedTridiagValues[0].w значение SharedTridiagValues[0].w / SharedTridiagValues[0].y
25   Вызывает GroupMemoryBarrier()
27   Цикл — for(int i = 1; i < THREADGROUP_SIZE; ++i)
29     Если (i < (THREADGROUP_SIZE-1))
31       Записывает в SharedTridiagValues[i].z значение SharedTridiagValues[i].z / ( SharedTridiagValues[i].y - SharedTridiagValues[i-1].z * SharedTridiagValues[i-1].x)
32       Вызывает GroupMemoryBarrier()
35     Записывает в SharedTridiagValues[i].w значение (SharedTridiagValues[i].w -SharedTridiagValues[i-1].w * SharedTridiagValues[i].x) / ( SharedTridiagValues[i].y - SharedTridiagValues[i-1].z * SharedTridiagValues[i-1].x)
36     Вызывает GroupMemoryBarrier()
40   Цикл — for(int i = THREADGROUP_SIZE-2; i >= 0; --i)
42     Записывает в SharedTridiagValues[i].w значение SharedTridiagValues[i].w - SharedTridiagValues[i].z * SharedTridiagValues[i+1].w
43     Вызывает GroupMemoryBarrier()
47 Вызывает GroupMemoryBarrier()
```

<a id="sym-649950"></a>

## SolveTridiagSerial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDirectSolver.ush, строка 50 · function

```
void SolveTridiagSerial()
```

AST · строки 50–76

```
52 Если (GGroupThreadId.x == 0)
55   Цикл — for(int i = 1; i < THREADGROUP_SIZE; ++i)
57     Объявляет — const float W = SharedTridiagValues[i].x / SharedTridiagValues[i-1].y;
58     Обновляет SharedTridiagValues[i].y операцией -= с W * SharedTridiagValues[i-1].z
59     Вызывает GroupMemoryBarrier()
61     Обновляет SharedTridiagValues[i].w операцией -= с W * SharedTridiagValues[i-1].w
62     Вызывает GroupMemoryBarrier()
65   Записывает в SharedTridiagValues[THREADGROUP_SIZE-1].w значение SharedTridiagValues[THREADGROUP_SIZE-1].w / SharedTridiagValues[THREADGROUP_SIZE-1].y
66   Вызывает GroupMemoryBarrier()
68   Цикл — for(int i = THREADGROUP_SIZE-2; i >= 0; --i)
70     Записывает в SharedTridiagValues[i].w значение (SharedTridiagValues[i].w - SharedTridiagValues[i].z * SharedTridiagValues[i+1].w) / SharedTridiagValues[i].y
71     Вызывает GroupMemoryBarrier()
75 Вызывает GroupMemoryBarrier()
```

<a id="sym-649951"></a>

## SolveConjugateResidual

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDirectSolver.ush, строка 78 · function

```
void SolveConjugateResidual()
```

AST с фрагментами · строки 78–144

```
80 Объявляет — float X = 0.0;
82 Записывает в SharedTridiagResult[GGroupThreadId.x] значение float4(0.0,0.0,0.0,0.0)
83 Вызывает GroupMemoryBarrier()
85 Объявляет — const int PrevIdx = (GGroupThreadId.x == 0) ? GGroupThreadId.x : GGroupThreadId.x-1;
86 Объявляет — const int NextIdx = (GGroupThreadId.x == THREADGROUP_SIZE-1) ? GGroupThreadId.x : GGroupThreadId.x+1;
88 Записывает в SharedTridiagResult[GGroupThreadId.x].y значение SharedTridiagValues[GGroupThreadId.x].w
89 Вызывает GroupMemoryBarrier()
91 Записывает в SharedTridiagResult[GGroupThreadId.x].z значение SharedTridiagResult[GGroupThreadId.x].y / SharedTridiagValues[GGroupThreadId.x].y
92 Записывает в SharedTridiagResult[GGroupThreadId.x].w значение SharedTridiagResult[GGroupThreadId.x].z
93 Вызывает GroupMemoryBarrier()
96 Цикл — for(int ii = 0; ii < 10; ++ii)
98   Записывает в SharedTridiagResult[GGroupThreadId.x].x значение SharedTridiagValues[GGroupThreadId.x].x * SharedTridiagResult[PrevIdx].w+ SharedTridiagValues[GGroupThreadId.x].y * SharedTridiagResult[GGroupThreadId.x].w+ SharedTridiagValues[GGroupThreadId.x].z * SharedTridiagResult[NextIdx].w
101   Вызывает GroupMemoryBarrier()
103   Записывает в SharedTridiagResult[GGroupThreadId.x].y значение SharedTridiagValues[GGroupThreadId.x].x * SharedTridiagResult[PrevIdx].z+ SharedTridiagValues[GGroupThreadId.x].y * SharedTridiagResult[GGroupThreadId.x].z+ SharedTridiagValues[GGroupThreadId.x].z * SharedTridiagResult[NextIdx].z
106   Вызывает GroupMemoryBarrier()
108   Объявляет — float rkArk = 0.0;
109   Объявляет — float ApMAp = 0.0;
111   Фрагмент с неоднозначным синтаксисом — [unroll]
112   Цикл — for(int kk = 0; kk < THREADGROUP_SIZE; ++kk)
114     Обновляет rkArk операцией += с SharedTridiagResult[kk].z * SharedTridiagResult[kk].y
115     Обновляет ApMAp операцией += с SharedTridiagResult[kk].x * SharedTridiagResult[kk].x / SharedTridiagValues[kk].y
118   Объявляет — float Alpha = (ApMAp != 0.0) ? rkArk / ApMAp : 0.0;
119   Обновляет X операцией += с Alpha * SharedTridiagResult[GGroupThreadId.x].w
121   Обновляет SharedTridiagResult[GGroupThreadId.x].z операцией -= с Alpha * SharedTridiagResult[GGroupThreadId.x].x / SharedTridiagValues[GGroupThreadId.x].y
122   Вызывает GroupMemoryBarrier()
124   Записывает в SharedTridiagResult[GGroupThreadId.x].y значение SharedTridiagValues[GGroupThreadId.x].x * SharedTridiagResult[PrevIdx].z+ SharedTridiagValues[GGroupThreadId.x].y * SharedTridiagResult[GGroupThreadId.x].z+ SharedTridiagValues[GGroupThreadId.x].z * SharedTridiagResult[NextIdx].z
127   Вызывает GroupMemoryBarrier()
129   Объявляет — float rkArkn = 0.0;
131   Фрагмент с неоднозначным синтаксисом — [unroll]
132   Цикл — for(int ll = 0; ll < THREADGROUP_SIZE; ++ll)
134     Обновляет rkArkn операцией += с SharedTridiagResult[ll].z * SharedTridiagResult[ll].y
136   Объявляет — float Beta = (rkArk != 0.0) ? rkArkn / rkArk : 0.0;
137   Записывает в SharedTridiagResult[GGroupThreadId.x].w значение SharedTridiagResult[GGroupThreadId.x].z + Beta * SharedTridiagResult[GGroupThreadId.x].w
139   Вызывает GroupMemoryBarrier()
143 Записывает в SharedTridiagValues[GGroupThreadId.x].w значение X
```

<a id="sym-649952"></a>

## SolveConjugateGradient

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDirectSolver.ush, строка 147 · function

```
void SolveConjugateGradient()
```

AST с фрагментами · строки 147–204

```
149 Объявляет — float X = 0.0;
151 Записывает в SharedTridiagResult[GGroupThreadId.x] значение float4(0.0,0.0,0.0,0.0)
152 Вызывает GroupMemoryBarrier()
154 Объявляет — const int PrevIdx = (GGroupThreadId.x == 0) ? GGroupThreadId.x : GGroupThreadId.x-1;
155 Объявляет — const int NextIdx = (GGroupThreadId.x == THREADGROUP_SIZE-1) ? GGroupThreadId.x : GGroupThreadId.x+1;
157 Записывает в SharedTridiagResult[GGroupThreadId.x].y значение SharedTridiagValues[GGroupThreadId.x].w
158 Вызывает GroupMemoryBarrier()
160 Записывает в SharedTridiagResult[GGroupThreadId.x].z значение SharedTridiagResult[GGroupThreadId.x].y / SharedTridiagValues[GGroupThreadId.x].y
161 Записывает в SharedTridiagResult[GGroupThreadId.x].w значение SharedTridiagResult[GGroupThreadId.x].z
162 Вызывает GroupMemoryBarrier()
165 Цикл — for(int ii = 0; ii < 10; ++ii)
167   Записывает в SharedTridiagResult[GGroupThreadId.x].x значение SharedTridiagValues[GGroupThreadId.x].x * SharedTridiagResult[PrevIdx].w+ SharedTridiagValues[GGroupThreadId.x].y * SharedTridiagResult[GGroupThreadId.x].w+ SharedTridiagValues[GGroupThreadId.x].z * SharedTridiagResult[NextIdx].w
170   Вызывает GroupMemoryBarrier()
172   Объявляет — float rkzko = 0.0;
173   Объявляет — float pkApk = 0.0;
175   Фрагмент с неоднозначным синтаксисом — [unroll]
176   Цикл — for(int kk = 0; kk < THREADGROUP_SIZE; ++kk)
178     Обновляет rkzko операцией += с SharedTridiagResult[kk].y * SharedTridiagResult[kk].z
179     Обновляет pkApk операцией += с SharedTridiagResult[kk].x * SharedTridiagResult[kk].w
182   Объявляет — float Alpha = (pkApk != 0.0) ? rkzko / pkApk : 0.0;
183   Обновляет X операцией += с Alpha * SharedTridiagResult[GGroupThreadId.x].w
185   Обновляет SharedTridiagResult[GGroupThreadId.x].y операцией -= с Alpha * SharedTridiagResult[GGroupThreadId.x].x
186   Вызывает GroupMemoryBarrier()
187   Записывает в SharedTridiagResult[GGroupThreadId.x].z значение SharedTridiagResult[GGroupThreadId.x].y / SharedTridiagValues[GGroupThreadId.x].y
188   Вызывает GroupMemoryBarrier()
190   Объявляет — float rkzkn = 0.0;
192   Фрагмент с неоднозначным синтаксисом — [unroll]
193   Цикл — for(int ll = 0; ll < THREADGROUP_SIZE; ++ll)
195     Обновляет rkzkn операцией += с SharedTridiagResult[ll].y * SharedTridiagResult[ll].z
197   Объявляет — float Beta = (rkzko != 0.0) ? rkzkn / rkzko : 0.0;
198   Записывает в SharedTridiagResult[GGroupThreadId.x].w значение SharedTridiagResult[GGroupThreadId.x].z + Beta * SharedTridiagResult[GGroupThreadId.x].w
199   Вызывает GroupMemoryBarrier()
203 Записывает в SharedTridiagValues[GGroupThreadId.x].w значение X
```

<a id="sym-649953"></a>

## SolveTridiagSystem

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDirectSolver.ush, строка 206 · function

```
void SolveTridiagSystem()
```

AST с фрагментами · строки 206–250

```
208 Объявляет — float lTemp = 0.0, uTemp = 0.0, hTemp = 0.0;
210 Фрагмент с неоднозначным синтаксисом — [unroll]
211 Цикл — for(int span = 1; span < THREADGROUP_SIZE; span *= 2)
213   Если ( (GGroupThreadId.x - span) >= 0)
215     Записывает в lTemp значение (SharedTridiagValues[GGroupThreadId.x - span].y != 0.0) ? -SharedTridiagValues[GGroupThreadId.x].x / SharedTridiagValues[GGroupThreadId.x - span].y : 0.0
217   Иначе
219     Записывает в lTemp значение 0.0
221   Если ( (GGroupThreadId.x + span) < THREADGROUP_SIZE)
223     Записывает в uTemp значение (SharedTridiagValues[GGroupThreadId.x + span].y != 0.0) ? -SharedTridiagValues[GGroupThreadId.x].z / SharedTridiagValues[GGroupThreadId.x + span].y : 0.0
225   Иначе
227     Записывает в uTemp значение 0.0
229   Вызывает GroupMemoryBarrier()
230   Если ( (GGroupThreadId.x - span) >= 0)
232     Обновляет SharedTridiagValues[GGroupThreadId.x].y операцией += с lTemp * SharedTridiagValues[GGroupThreadId.x - span].z
233     Обновляет hTemp операцией += с lTemp * SharedTridiagValues[GGroupThreadId.x - span].w
234     Обновляет lTemp операцией *= с SharedTridiagValues[GGroupThreadId.x - span].x
236   Если ( (GGroupThreadId.x + span) < THREADGROUP_SIZE)
238     Обновляет SharedTridiagValues[GGroupThreadId.x].y операцией += с uTemp * SharedTridiagValues[GGroupThreadId.x + span].x
239     Обновляет hTemp операцией += с uTemp * SharedTridiagValues[GGroupThreadId.x + span].w
240     Обновляет uTemp операцией *= с SharedTridiagValues[GGroupThreadId.x + span].z
242   Вызывает GroupMemoryBarrier()
243   Записывает в SharedTridiagValues[GGroupThreadId.x].x значение hTemp
244   Записывает в SharedTridiagValues[GGroupThreadId.x].z значение uTemp
245   Записывает в SharedTridiagValues[GGroupThreadId.x].w значение hTemp
246   Вызывает GroupMemoryBarrier()
248 Обновляет SharedTridiagValues[GGroupThreadId.x].w операцией /= с SharedTridiagValues[GGroupThreadId.x].y
249 Вызывает GroupMemoryBarrier()
```

<a id="sym-649954"></a>

## SolveTridiag

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraDirectSolver.ush, строка 252 · function

```
float SolveTridiag()
```

AST с фрагментами · строки 252–298

```
254 Объявляет — const int NumIteration = log2(THREADGROUP_SIZE/2);
256 Объявляет — uint DataStride = 1;
258 Объявляет — float4 DataNew = {0,0,0,0};
260 Фрагмент с неоднозначным синтаксисом — [unroll]
261 Цикл — for(int i = 0; i < NumIteration; ++i)
263   Объявляет — int RightIdx = GGroupThreadId.x + DataStride;
264   Записывает в RightIdx значение RightIdx & (THREADGROUP_SIZE-1)
266   Объявляет — int LeftIdx = GGroupThreadId.x - DataStride;
267   Записывает в LeftIdx значение LeftIdx & (THREADGROUP_SIZE-1)
269   Объявляет — const float DataLeft = SharedTridiagValues[GGroupThreadId.x].x / SharedTridiagValues[LeftIdx].y;
270   Объявляет — const float DataRight = SharedTridiagValues[GGroupThreadId.x].z / SharedTridiagValues[RightIdx].y;
272   Записывает в DataNew.y значение SharedTridiagValues[GGroupThreadId.x].y - SharedTridiagValues[LeftIdx].z * DataLeft - SharedTridiagValues[RightIdx].x * DataRight
274   Записывает в DataNew.w значение SharedTridiagValues[GGroupThreadId.x].w - SharedTridiagValues[LeftIdx].w * DataLeft - SharedTridiagValues[RightIdx].w * DataRight
276   Записывает в DataNew.x значение -SharedTridiagValues[LeftIdx].x * DataLeft
277   Записывает в DataNew.z значение -SharedTridiagValues[RightIdx].z * DataRight
279   Вызывает GroupMemoryBarrier()
281   Записывает в SharedTridiagValues[GGroupThreadId.x] значение DataNew
282   Обновляет DataStride операцией *= с 2
284   Вызывает GroupMemoryBarrier()
287 Объявляет — const int LeftIdx = GGroupThreadId.x & (DataStride-1);
288 Объявляет — const int RightIdx = LeftIdx + DataStride;
290 Объявляет — const float DataValue = SharedTridiagValues[RightIdx].y * SharedTridiagValues[LeftIdx].y - SharedTridiagValues[LeftIdx].z * SharedTridiagValues[RightIdx].x;
293 Возвращает (GGroupThreadId.x < DataStride) ? (SharedTridiagValues[RightIdx].y * SharedTridiagValues[LeftIdx].w - SharedTridiagValues[LeftIdx].z * SharedTridiagValues[RightIdx].w) / DataValue : (SharedTridiagValues[RightIdx].w * SharedTridiagValues[LeftIdx].y - SharedTridiagValues[LeftIdx].w * SharedTridiagValues[RightIdx].x) / DataValue
```

<a id="sym-649955"></a>

## AddTwistRotation

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraElasticRodMaterial.ush, строка 10 · function

```
float4 AddTwistRotation(in float4 RefOrientation,in float TwistAngle)
```

AST файла с фрагментами · строки 10–14

```
12 Объявляет — const float HalfTwist = 0.5 * TwistAngle;
13 Возвращает NormalizeQuat( MultiplyQuat( RefOrientation, float4(0,0,sin(HalfTwist),cos(HalfTwist))
```

<a id="sym-649956"></a>

## DIHairStrands_ComputeProjectionTriangle

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraGroomInterpolationUtils.ush, строка 12 · function

```
void DIHairStrands_ComputeProjectionTriangle(in float2 ProjectionUV,in float3 PA,in float3 PB,in float3 PC,in float3 Offset,out float3 OutTrianglePosition,out float4 OutTriangleRotation)
```

AST · строки 12–26

```
15 Записывает в OutTrianglePosition значение PA * ProjectionUV.x + PB * ProjectionUV.y + PC * (1.0 - ProjectionUV.x - ProjectionUV.y) + Offset
17 Объявляет — float3 TangentU = PB - PA;
18 Объявляет — float3 TangentV = PC - PA;
20 Объявляет — const float3 Normal = normalize(cross(TangentU, TangentV));
21 Записывает в TangentV значение normalize(TangentV)
22 Записывает в TangentU значение normalize(cross(TangentV, Normal))
24 Объявляет — const float3 RotationMatrix[3] = { TangentU, TangentV, Normal };
25 Записывает в OutTriangleRotation значение QuatFromMatrix(RotationMatrix)
```

<a id="sym-649957"></a>

## DIHairStrands_TriangleLocalPosition

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraGroomInterpolationUtils.ush, строка 29 · function

```
float3 DIHairStrands_TriangleLocalPosition(in float3 TrianglePosition,in float4 TriangleRotation,in float3 WorldPosition)
```

AST · строки 29–32

```
31 Возвращает RotateVectorByQuat(WorldPosition - TrianglePosition, InverseQuat(TriangleRotation))
```

<a id="sym-649958"></a>

## DIHairStrands_TriangleLocalOrientation

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraGroomInterpolationUtils.ush, строка 35 · function

```
float4 DIHairStrands_TriangleLocalOrientation(in float3 TrianglePosition,in float4 TriangleRotation,in float4 WorldOrientation)
```

AST · строки 35–38

```
37 Возвращает NormalizeQuat(MultiplyQuat(InverseQuat(TriangleRotation), WorldOrientation))
```

<a id="sym-649959"></a>

## DIHairStrands_TriangleWorldPosition

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraGroomInterpolationUtils.ush, строка 41 · function

```
float3 DIHairStrands_TriangleWorldPosition(in float3 TrianglePosition,in float4 TriangleRotation,in float3 LocalPosition)
```

AST · строки 41–44

```
43 Возвращает RotateVectorByQuat(LocalPosition, TriangleRotation) + TrianglePosition
```

<a id="sym-649960"></a>

## DIHairStrands_TriangleWorldOrientation

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraGroomInterpolationUtils.ush, строка 47 · function

```
float4 DIHairStrands_TriangleWorldOrientation(in float3 TrianglePosition,in float4 TriangleRotation,in float4 LocalOrientation)
```

AST · строки 47–50

```
49 Возвращает NormalizeQuat(MultiplyQuat(TriangleRotation, LocalOrientation))
```

<a id="sym-649961"></a>

## ResetStretchSpringMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraHookeSpringMaterial.ush, строка 10 · function

```
void ResetStretchSpringMaterial(in int StrandsSize,in float YoungModulus,in float RodThickness,in float RestLength,in float DeltaTime,in bool ProjectConstraint,in float MaterialDamping,out float OutMaterialCompliance,out float OutMaterialWeight,out float OutMaterialMultiplier,in int NodeOffset)
```

AST · строки 10–25

```
16 Записывает в OutMaterialCompliance значение 4.0/(YoungModulus*PI*RodThickness*RestLength*RodThickness*DeltaTime*DeltaTime)
18 Объявляет — const float SumInverseMass = !ProjectConstraint ? ( SharedInverseMass[GGroupThreadId.x] + SharedInverseMass[GGroupThreadId.x-1-NodeOffset] ) / (RestLength*RestLength) : SharedInverseMass[GGroupThreadId.x] / (RestLength*RestLength);
21 Объявляет — const float SchurDiagonal = ( (1.0 + MaterialDamping / DeltaTime ) * SumInverseMass + OutMaterialCompliance );
22 Записывает в OutMaterialWeight значение ( SchurDiagonal != 0.0 ) ? 1.0 / SchurDiagonal : 0.0
24 Записывает в OutMaterialMultiplier значение 0
```

<a id="sym-649962"></a>

## UpdateStretchSpringMultiplier

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraHookeSpringMaterial.ush, строка 28 · function

```
void UpdateStretchSpringMultiplier(in float RestLength,in float DeltaTime,in bool ProjectConstraint,in float MaterialDamping,in float MaterialCompliance,in float MaterialWeight,inout float OutMaterialMultiplier,in int NodeOffset)
```

AST · строки 28–52

```
30 Объявляет — const int PreviousIndex = GGroupThreadId.x-1-NodeOffset;
31 Объявляет — float3 EdgeDirection = SharedNodePosition[GGroupThreadId.x] - SharedNodePosition[PreviousIndex];
32 Объявляет — const float3 DeltaVelocity = (EdgeDirection - ( SharedPreviousPosition[GGroupThreadId.x] - SharedPreviousPosition[PreviousIndex] ) ) / DeltaTime;
34 Объявляет — const float EdgeLength = length(EdgeDirection);
35 Обновляет EdgeDirection операцией /= с EdgeLength
38 Объявляет — const float DeltaLambda = -((EdgeLength-RestLength)/RestLength + OutMaterialMultiplier * MaterialCompliance + MaterialDamping * dot(EdgeDirection,DeltaVelocity)/RestLength ) * MaterialWeight;
41 Обновляет OutMaterialMultiplier операцией += с DeltaLambda
44 Объявляет — const float3 PositionDelta = EdgeDirection * DeltaLambda / RestLength;
47 Обновляет SharedNodePosition[GGroupThreadId.x] операцией += с PositionDelta * SharedInverseMass[GGroupThreadId.x]
48 Если (!ProjectConstraint)
50   Обновляет SharedNodePosition[PreviousIndex] операцией -= с PositionDelta * SharedInverseMass[PreviousIndex]
```

<a id="sym-649963"></a>

## SetupStretchSpringMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraHookeSpringMaterial.ush, строка 54 · function

```
void SetupStretchSpringMaterial(in int StrandsSize,in float YoungModulus,in float RodThickness,in float RestLength,in float DeltaTime,in bool ProjectConstraint,in float MaterialDamping,out float OutMaterialCompliance,out float OutMaterialWeight,out float OutMaterialMultiplier)
```

AST · строки 54–65

```
57 Записывает в OutMaterialCompliance значение 0.0
58 Записывает в OutMaterialWeight значение 0.0
59 Записывает в OutMaterialMultiplier значение 0.0
60 Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
61 Если ( LocalIndex > 1 )
63   Вызывает ResetStretchSpringMaterial(StrandsSize,YoungModulus,RodThickness,RestLength,DeltaTime,ProjectConstraint,MaterialDamping,OutMaterialCompliance,OutMaterialWeight,OutMaterialMultiplier,0)
```

<a id="sym-649964"></a>

## SolveStretchSpringMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraHookeSpringMaterial.ush, строка 67 · function

```
void SolveStretchSpringMaterial(in bool EnableConstraint,in int StrandsSize,in float RestLength,in float DeltaTime,in float MaterialDamping,in float MaterialCompliance,in float MaterialWeight,in float MaterialMultiplier,out float OutMaterialMultiplier)
```

AST · строки 67–91

```
70 Записывает в OutMaterialMultiplier значение MaterialMultiplier
71 Если (EnableConstraint)
73   Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
74   Если ( LocalIndex > 1)
76     Объявляет — const int IsRed = (GGroupThreadId.x % 2) == 0;
78     Если (IsRed)
80       Вызывает UpdateStretchSpringMultiplier(RestLength,DeltaTime,false,MaterialDamping,MaterialCompliance,MaterialWeight,OutMaterialMultiplier,0)
83     Вызывает GroupMemoryBarrier()
84     Если (!IsRed)
86       Вызывает UpdateStretchSpringMultiplier(RestLength,DeltaTime,false,MaterialDamping,MaterialCompliance,MaterialWeight,OutMaterialMultiplier,0)
88     Вызывает GroupMemoryBarrier()
```

<a id="sym-649965"></a>

## ProjectStretchSpringMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraHookeSpringMaterial.ush, строка 93 · function

```
void ProjectStretchSpringMaterial(in bool EnableConstraint,in int StrandsSize,in float YoungModulus,in float RodThickness,in float RestLength,in float DeltaTime,out float3 OutNodePosition)
```

AST · строки 93–119

```
95 Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
96 Если (DeltaTime != 0.0 && EnableConstraint)
98   Объявляет — float MaterialCompliance = 0.0;
99   Объявляет — float MaterialWeight = 0.0;
100   Объявляет — float MaterialMultiplier = 0.0;
102   Если ( LocalIndex > 1 )
104     Вызывает ResetStretchSpringMaterial(StrandsSize,YoungModulus,RodThickness,RestLength,DeltaTime,true,0.0,MaterialCompliance,MaterialWeight,MaterialMultiplier,0)
106     Цикл — for(int i = 2; i < StrandsSize; ++i)
108       Если ( LocalIndex == i )
110         Вызывает UpdateStretchSpringMultiplier(RestLength,DeltaTime,true,0.0,MaterialCompliance,MaterialWeight,MaterialMultiplier,0)
112       Вызывает GroupMemoryBarrier()
117 Вызывает GroupMemoryBarrier()
118 Записывает в OutNodePosition значение SharedNodePosition[GGroupThreadId.x]
```

<a id="sym-649966"></a>

## SetupBendSpringMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraHookeSpringMaterial.ush, строка 126 · function

```
void SetupBendSpringMaterial(in int StrandsSize,in float YoungModulus,in float RodThickness,in float RestLength,in float DeltaTime,in bool ProjectConstraint,in float MaterialDamping,out float OutMaterialCompliance,out float OutMaterialWeight,out float OutMaterialMultiplier)
```

AST · строки 126–137

```
129 Записывает в OutMaterialCompliance значение 0.0
130 Записывает в OutMaterialWeight значение 0.0
131 Записывает в OutMaterialMultiplier значение 0.0
132 Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
133 Если ( LocalIndex > 1 )
135   Вызывает ResetStretchSpringMaterial(StrandsSize,YoungModulus,RodThickness,RestLength,DeltaTime,ProjectConstraint,MaterialDamping,OutMaterialCompliance,OutMaterialWeight,OutMaterialMultiplier,1)
```

<a id="sym-649967"></a>

## SolveBendSpringMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraHookeSpringMaterial.ush, строка 139 · function

```
void SolveBendSpringMaterial(in bool EnableConstraint,in int StrandsSize,in float RestLength,in float DeltaTime,in float MaterialDamping,in float MaterialCompliance,in float MaterialWeight,in float MaterialMultiplier,out float OutMaterialMultiplier)
```

AST · строки 139–163

```
142 Записывает в OutMaterialMultiplier значение MaterialMultiplier
143 Если (EnableConstraint)
145   Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
146   Если ( LocalIndex > 1)
148     Объявляет — const int IsRed = ((GGroupThreadId.x/2) % 2) == 0;
150     Если (IsRed)
152       Вызывает UpdateStretchSpringMultiplier(RestLength,DeltaTime,false,MaterialDamping,MaterialCompliance,MaterialWeight,OutMaterialMultiplier,1)
155     Вызывает GroupMemoryBarrier()
156     Если (!IsRed)
158       Вызывает UpdateStretchSpringMultiplier(RestLength,DeltaTime,false,MaterialDamping,MaterialCompliance,MaterialWeight,OutMaterialMultiplier,1)
160     Вызывает GroupMemoryBarrier()
```

<a id="sym-649968"></a>

## ProjectBendSpringMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraHookeSpringMaterial.ush, строка 165 · function

```
void ProjectBendSpringMaterial(in bool EnableConstraint,in int StrandsSize,in float YoungModulus,in float RodThickness,in float RestLength,in float DeltaTime,out float3 OutNodePosition)
```

AST · строки 165–190

```
167 Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
168 Если (DeltaTime != 0.0 && EnableConstraint)
170   Объявляет — float MaterialCompliance = 0.0;
171   Объявляет — float MaterialWeight = 0.0;
172   Объявляет — float MaterialMultiplier = 0.0;
174   Если ( LocalIndex > 1 )
176     Вызывает ResetStretchSpringMaterial(StrandsSize,YoungModulus,RodThickness,RestLength,DeltaTime,true,0.0,MaterialCompliance,MaterialWeight,MaterialMultiplier,1)
178     Цикл — for(int i = 2; i < StrandsSize; ++i)
180       Если ( LocalIndex == i )
182         Вызывает UpdateStretchSpringMultiplier(RestLength,DeltaTime,true,0.0,MaterialCompliance,MaterialWeight,MaterialMultiplier,1)
184       Вызывает GroupMemoryBarrier()
188 Вызывает GroupMemoryBarrier()
189 Записывает в OutNodePosition значение SharedNodePosition[GGroupThreadId.x]
```

<a id="sym-649969"></a>

## SetupTwistSpringMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraHookeSpringMaterial.ush, строка 197 · function

```
void SetupTwistSpringMaterial(in int StrandsSize,in float YoungModulus,in float RodThickness,in float RestLength,in float DeltaTime,in bool ProjectConstraint,in float MaterialDamping,out float OutMaterialCompliance,out float OutMaterialWeight,out float OutMaterialMultiplier)
```

AST · строки 197–208

```
200 Записывает в OutMaterialCompliance значение 0.0
201 Записывает в OutMaterialWeight значение 0.0
202 Записывает в OutMaterialMultiplier значение 0.0
203 Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
204 Если ( LocalIndex > 2 )
206   Вызывает ResetStretchSpringMaterial(StrandsSize,YoungModulus,RodThickness,RestLength,DeltaTime,ProjectConstraint,MaterialDamping,OutMaterialCompliance,OutMaterialWeight,OutMaterialMultiplier,2)
```

<a id="sym-649970"></a>

## SolveTwistSpringMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraHookeSpringMaterial.ush, строка 210 · function

```
void SolveTwistSpringMaterial(in bool EnableConstraint,in int StrandsSize,in float RestLength,in float DeltaTime,in float MaterialDamping,in float MaterialCompliance,in float MaterialWeight,in float MaterialMultiplier,out float OutMaterialMultiplier)
```

AST · строки 210–234

```
213 Записывает в OutMaterialMultiplier значение MaterialMultiplier
214 Если (EnableConstraint)
216   Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
217   Если ( LocalIndex > 2)
219     Объявляет — const int IsRed = ((GGroupThreadId.x/3) % 2) == 0;
221     Если (IsRed)
223       Вызывает UpdateStretchSpringMultiplier(RestLength,DeltaTime,false,MaterialDamping,MaterialCompliance,MaterialWeight,OutMaterialMultiplier,2)
226     Вызывает GroupMemoryBarrier()
227     Если (!IsRed)
229       Вызывает UpdateStretchSpringMultiplier(RestLength,DeltaTime,false,MaterialDamping,MaterialCompliance,MaterialWeight,OutMaterialMultiplier,2)
231     Вызывает GroupMemoryBarrier()
```

<a id="sym-649971"></a>

## ProjectTwistSpringMaterial

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraHookeSpringMaterial.ush, строка 236 · function

```
void ProjectTwistSpringMaterial(in bool EnableConstraint,in int StrandsSize,in float YoungModulus,in float RodThickness,in float RestLength,in float DeltaTime,out float3 OutNodePosition)
```

AST · строки 236–262

```
238 Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
240 Если (DeltaTime != 0.0 && EnableConstraint)
242   Объявляет — float MaterialCompliance = 0.0;
243   Объявляет — float MaterialWeight = 0.0;
244   Объявляет — float MaterialMultiplier = 0.0;
246   Если ( LocalIndex > 2 )
248     Вызывает ResetStretchSpringMaterial(StrandsSize,YoungModulus,RodThickness,RestLength,DeltaTime,true,0.0,MaterialCompliance,MaterialWeight,MaterialMultiplier,2)
250     Цикл — for(int i = 3; i < StrandsSize; ++i)
252       Если ( LocalIndex == i )
254         Вызывает UpdateStretchSpringMultiplier(RestLength,DeltaTime,true,0.0,MaterialCompliance,MaterialWeight,MaterialMultiplier,2)
256       Вызывает GroupMemoryBarrier()
260 Вызывает GroupMemoryBarrier()
261 Записывает в OutNodePosition значение SharedNodePosition[GGroupThreadId.x]
```

<a id="sym-649972"></a>

## DIHairStrands_BuildDeformedTriangle

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraInterpolateGroomGuides.usf, строка 46 · function

```
void DIHairStrands_BuildDeformedTriangle(in float2 ProjectionUV,in uint TriangleIndex,in int StrandIndex,out float3 OutTrianglePosition,out float4 OutTriangleRotation)
```

AST · строки 46–54

```
48 Вызывает DIHairStrands_ComputeProjectionTriangle( ProjectionUV, DeformedTrianglePositionBuffer[TriangleIndex * 3 + 0].xyz, DeformedTrianglePositionBuffer[TriangleIndex * 3 + 1].xyz, DeformedTrianglePositionBuffer[TriangleIndex * 3 + 2].xyz, float3(0,0,0), OutTrianglePosition, OutTriangleRotation)
```

<a id="sym-649973"></a>

## DIHairStrands_BuildRestTriangle

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraInterpolateGroomGuides.usf, строка 57 · function

```
void DIHairStrands_BuildRestTriangle(in float2 ProjectionUV,in uint TriangleIndex,in int StrandIndex,out float3 OutTrianglePosition,out float4 OutTriangleRotation)
```

AST · строки 57–65

```
59 Вызывает DIHairStrands_ComputeProjectionTriangle( ProjectionUV, RestTrianglePositionBuffer[TriangleIndex * 3 + 0].xyz, RestTrianglePositionBuffer[TriangleIndex * 3 + 1].xyz, RestTrianglePositionBuffer[TriangleIndex * 3 + 2].xyz, float3(0,0,0), OutTrianglePosition, OutTriangleRotation)
```

<a id="sym-649974"></a>

## DIHairStrands_BuildRestTriangle

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraInterpolateGroomGuides.usf, строка 122 · prototype

```
DIHairStrands_BuildRestTriangle(ProjectionUV,TriangleIndex,StrandIndex,RestTrianglePosition,RestTriangleOrientation)
```

Вхождение вызова · строки 122–122

```
122 В теле другой функции вызывается DIHairStrands_BuildRestTriangle(ProjectionUV, TriangleIndex, StrandIndex, RestTrianglePosition, RestTriangleOrientation). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-649975"></a>

## DIHairStrands_BuildDeformedTriangle

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraInterpolateGroomGuides.usf, строка 123 · prototype

```
DIHairStrands_BuildDeformedTriangle(ProjectionUV,TriangleIndex,StrandIndex,DeformedTrianglePosition,DeformedTriangleOrientation)
```

Вхождение вызова · строки 123–123

```
123 В теле другой функции вызывается DIHairStrands_BuildDeformedTriangle(ProjectionUV, TriangleIndex, StrandIndex, DeformedTrianglePosition, DeformedTriangleOrientation). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-649976"></a>

## ComputeCollisionDatas

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraStaticCollisionConstraint.ush, строка 10 · function

```
bool ComputeCollisionDatas(in float3 DeltaPosition,in float3 DeltaVelocity,in float3 CollisionNormal,in float PenetrationDepth,in float StaticFriction,in float KineticFriction,in bool IsProjection,inout float DeltaFNormal,inout float AlphaTangentA,inout float DeltaVTangentA,inout float3 CollisionTangentA,inout float AlphaTangentB,inout float DeltaVTangentB,inout float3 CollisionTangentB)
```

AST · строки 10–49

```
15 Объявляет — const float DeltaVNormal = dot(DeltaVelocity,CollisionNormal);
16 Объявляет — const float DeltaPNormal = dot(DeltaPosition,CollisionNormal)-PenetrationDepth;
18 Если (DeltaPNormal < 0.0)
20   Записывает в DeltaFNormal значение IsProjection ? DeltaPNormal : DeltaVNormal
21   Объявляет — const float NormDeltaFN = abs(DeltaFNormal);
23   Объявляет — const float3 CollisionTangent = DeltaVelocity - DeltaVNormal * CollisionNormal;
24   Объявляет — const float TangentLength = length(CollisionTangent);
26   Записывает в CollisionTangentA значение (TangentLength > 0.0) ? CollisionTangent/TangentLength : (abs(CollisionNormal.x-1.0f) > 0.0) ? float3(1,0,0) : (abs(CollisionNormal.y-1.0f) > 0.0) ? float3(0,1,0) : float3(0,0,1)
29   Записывает в CollisionTangentB значение cross(CollisionNormal,CollisionTangentA)
30   Записывает в CollisionTangentA значение cross(CollisionTangentB,CollisionNormal)
32   Объявляет — const float TangentLengthA = length(CollisionTangentA);
33   Объявляет — const float TangentLengthB = length(CollisionTangentB);
35   Записывает в CollisionTangentA значение (TangentLengthA > 0.0) ? CollisionTangentA/TangentLengthA : float3(0,0,0)
36   Записывает в CollisionTangentB значение (TangentLengthB > 0.0) ? CollisionTangentB/TangentLengthB : float3(0,0,0)
38   Записывает в DeltaVTangentA значение dot( DeltaVelocity, CollisionTangentA)
39   Записывает в DeltaVTangentB значение dot( DeltaVelocity, CollisionTangentB)
41   Объявляет — const float NormDeltaVTA = abs(DeltaVTangentA);
42   Объявляет — const float NormDeltaVTB = abs(DeltaVTangentB);
44   Записывает в AlphaTangentA значение ( NormDeltaVTA < StaticFriction * NormDeltaFN ) ? 1.0 : (KineticFriction > 0.0) ? min(KineticFriction*NormDeltaFN/NormDeltaVTA, 1.0) : 0.0
45   Записывает в AlphaTangentB значение ( NormDeltaVTB < StaticFriction * NormDeltaFN ) ? 1.0 : (KineticFriction > 0.0) ? min(KineticFriction*NormDeltaFN/NormDeltaVTB, 1.0) : 0.0
46   Возвращает true
48 Возвращает false
```

<a id="sym-649977"></a>

## UpdateHardCollisionConstraint

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraStaticCollisionConstraint.ush, строка 56 · function

```
void UpdateHardCollisionConstraint(in float3 DeltaPosition,in float3 DeltaVelocity,in float3 CollisionNormal,in float PenetrationDepth,in float StaticFriction,in float KineticFriction,in bool IsProjection)
```

AST · строки 56–74

```
59 Объявляет — float DeltaFNormal = 0.0;
61 Объявляет — float AlphaTangentA = 0.0;
62 Объявляет — float DeltaVTangentA = 0.0;
63 Объявляет — float3 CollisionTangentA = float3(0,0,0);
65 Объявляет — float AlphaTangentB = 0.0;
66 Объявляет — float DeltaVTangentB = 0.0;
67 Объявляет — float3 CollisionTangentB = float3(0,0,0);
69 Если ( ComputeCollisionDatas(DeltaPosition,DeltaVelocity,CollisionNormal,PenetrationDepth,StaticFriction,KineticFriction,IsProjection, DeltaFNormal,AlphaTangentA,DeltaVTangentA,CollisionTangentA,AlphaTangentB,DeltaVTangentB,CollisionTangentB))
72   Обновляет SharedNodePosition[GGroupThreadId.x] операцией -= с DeltaFNormal * CollisionNormal + AlphaTangentA * CollisionTangentA * DeltaVTangentA + AlphaTangentB * CollisionTangentB * DeltaVTangentB
```

<a id="sym-649978"></a>

## SolveHardCollisionConstraint

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraStaticCollisionConstraint.ush, строка 76 · function

```
void SolveHardCollisionConstraint(in bool EnableConstraint,in int StrandsSize,in float PenetrationDepth,in float3 CollisionPosition,in float3 CollisionVelocity,in float3 CollisionNormal,in float StaticFriction,in float KineticFriction,in bool IsProjection,in float DeltaTime)
```

AST · строки 76–88

```
79 Если ( GGroupThreadId.x % StrandsSize > 1 && EnableConstraint)
81   Объявляет — const float3 NodeVelocity = (SharedNodePosition[GGroupThreadId.x] - SharedPreviousPosition[GGroupThreadId.x])/DeltaTime;
82   Объявляет — const float3 DeltaPosition = SharedNodePosition[GGroupThreadId.x] - CollisionPosition;
83   Объявляет — const float3 DeltaVelocity = (NodeVelocity - CollisionVelocity) * DeltaTime;
85   Вызывает UpdateHardCollisionConstraint(DeltaPosition,DeltaVelocity,CollisionNormal,PenetrationDepth,StaticFriction,KineticFriction,IsProjection)
86   Вызывает GroupMemoryBarrier()
```

<a id="sym-649979"></a>

## ProjectHardCollisionConstraint

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraStaticCollisionConstraint.ush, строка 90 · function

```
void ProjectHardCollisionConstraint(in bool EnableConstraint,in int StrandsSize,in float PenetrationDepth,in float3 CollisionPosition,in float3 CollisionVelocity,in float3 CollisionNormal,in float StaticFriction,in float KineticFriction,in float DeltaTime,out float3 OutNodePosition)
```

AST · строки 90–101

```
93 Если (DeltaTime != 0.0)
95   Вызывает SolveHardCollisionConstraint(EnableConstraint,StrandsSize,PenetrationDepth,CollisionPosition,CollisionVelocity, CollisionNormal,StaticFriction,KineticFriction,true,DeltaTime)
99 Вызывает GroupMemoryBarrier()
100 Записывает в OutNodePosition значение SharedNodePosition[GGroupThreadId.x]
```

<a id="sym-649980"></a>

## UpdateSoftCollisionConstraint

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraStaticCollisionConstraint.ush, строка 109 · function

```
void UpdateSoftCollisionConstraint(in float3 DeltaPosition,in float3 DeltaVelocity,in float3 CollisionNormal,in float PenetrationDepth,in float StaticFriction,in float KineticFriction,in bool IsProjection,in float DeltaTime,in float MaterialDamping,in float MaterialCompliance,in float MaterialWeight,inout float3 OutMaterialMultiplier)
```

AST · строки 109–150

```
114 Объявляет — float DeltaFNormal = 0.0;
116 Объявляет — float AlphaTangentA = 0.0;
117 Объявляет — float DeltaVTangentA = 0.0;
118 Объявляет — float3 CollisionTangentA = float3(0,0,0);
120 Объявляет — float AlphaTangentB = 0.0;
121 Объявляет — float DeltaVTangentB = 0.0;
122 Объявляет — float3 CollisionTangentB = float3(0,0,0);
124 Если ( ComputeCollisionDatas(DeltaPosition,DeltaVelocity,CollisionNormal,PenetrationDepth,StaticFriction,KineticFriction,IsProjection, DeltaFNormal,AlphaTangentA,DeltaVTangentA,CollisionTangentA,AlphaTangentB,DeltaVTangentB,CollisionTangentB))
127   Объявляет — const float LocalCompliance = ((PenetrationDepth <= 0.0) || ( PenetrationDepth > 0.0 && dot(DeltaPosition,CollisionNormal) < 0.0)) ? 0.0 : MaterialCompliance;
130   Объявляет — const float ScaledInverseMass = ( (1.0 + MaterialDamping / DeltaTime ) * SharedInverseMass[GGroupThreadId.x] );
132   Объявляет — const float3 SchurDiagonal = float3(ScaledInverseMass + LocalCompliance, ScaledInverseMass + LocalCompliance, ScaledInverseMass + LocalCompliance );
133   Объявляет — const float MaterialWeightN = ( SchurDiagonal.x != 0.0 ) ? 1.0 / SchurDiagonal.x : 0.0;
134   Объявляет — const float MaterialWeightA = ( SchurDiagonal.y != 0.0 ) ? 1.0 / SchurDiagonal.y : 0.0;
135   Объявляет — const float MaterialWeightB = ( SchurDiagonal.z != 0.0 ) ? 1.0 / SchurDiagonal.z : 0.0;
137   Объявляет — const float3 DeltaLambda = float3( -( DeltaFNormal + OutMaterialMultiplier.x * LocalCompliance + MaterialDamping * dot(DeltaVelocity,CollisionNormal) / DeltaTime ) * MaterialWeightN, -( DeltaVTangentA + OutMaterialMultiplier.y * LocalCompliance + MaterialDamping * DeltaVTangentA / DeltaTime ) * MaterialWeightA * AlphaTangentA, -( DeltaVTangentB + OutMaterialMultiplier.z * LocalCompliance + MaterialDamping * DeltaVTangentB / DeltaTime ) * MaterialWeightB * AlphaTangentB);
142   Обновляет OutMaterialMultiplier операцией += с DeltaLambda
144   Обновляет SharedNodePosition[GGroupThreadId.x] операцией += с SharedInverseMass[GGroupThreadId.x] * (DeltaLambda.x * CollisionNormal + DeltaLambda.y * CollisionTangentA + DeltaLambda.z * CollisionTangentB )
146 Иначе
148   Записывает в OutMaterialMultiplier значение float3(0,0,0)
```

<a id="sym-649981"></a>

## SetupSoftCollisionConstraint

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraStaticCollisionConstraint.ush, строка 152 · function

```
void SetupSoftCollisionConstraint(in int StrandsSize,in float ConstraintStiffness,in float DeltaTime,in float MaterialDamping,out float OutMaterialCompliance,out float OutMaterialWeight,out float3 OutMaterialMultiplier)
```

AST · строки 152–164

```
155 Записывает в OutMaterialCompliance значение 0.0
156 Записывает в OutMaterialWeight значение 0.0
157 Записывает в OutMaterialMultiplier значение float3(0.0,0.0,0.0)
159 Объявляет — const int LocalIndex = (GGroupThreadId.x % StrandsSize);
160 Если ( LocalIndex > 1 )
162   Записывает в OutMaterialCompliance значение (ConstraintStiffness > 0.0) ? 1.0/(ConstraintStiffness*DeltaTime*DeltaTime) : 0.0
```

<a id="sym-649982"></a>

## SolveSoftCollisionConstraint

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraStaticCollisionConstraint.ush, строка 166 · function

```
void SolveSoftCollisionConstraint(in bool EnableConstraint,in int StrandsSize,in float PenetrationDepth,in float3 CollisionPosition,in float3 CollisionVelocity,in float3 CollisionNormal,in float StaticFriction,in float KineticFriction,in bool IsProjection,in float DeltaTime,in float MaterialDamping,in float MaterialCompliance,in float MaterialWeight,in float3 MaterialMultiplier,out float3 OutMaterialMultiplier)
```

AST · строки 166–183

```
170 Записывает в OutMaterialMultiplier значение MaterialMultiplier
171 Если ( GGroupThreadId.x % StrandsSize > 1 && EnableConstraint)
173   Объявляет — const float3 NodeVelocity = (SharedNodePosition[GGroupThreadId.x] - SharedPreviousPosition[GGroupThreadId.x])/DeltaTime;
174   Объявляет — const float3 DeltaPosition = SharedNodePosition[GGroupThreadId.x] - CollisionPosition;
175   Объявляет — const float3 DeltaVelocity = (NodeVelocity - CollisionVelocity) * DeltaTime;
177   Объявляет — const float LocalDamping = IsProjection ? 0.0 : MaterialDamping;
178   Вызывает UpdateSoftCollisionConstraint(DeltaPosition,DeltaVelocity,CollisionNormal,PenetrationDepth, StaticFriction,KineticFriction,IsProjection,DeltaTime,LocalDamping,MaterialCompliance,MaterialWeight,OutMaterialMultiplier)
181   Вызывает GroupMemoryBarrier()
```

<a id="sym-649983"></a>

## ProjectSoftCollisionConstraint

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraStaticCollisionConstraint.ush, строка 185 · function

```
void ProjectSoftCollisionConstraint(in bool EnableConstraint,in int StrandsSize,in float ConstraintStiffness,in float PenetrationDepth,in float3 CollisionPosition,in float3 CollisionVelocity,in float3 CollisionNormal,in float StaticFriction,in float KineticFriction,in float DeltaTime,out float3 OutNodePosition)
```

AST · строки 185–203

```
188 Объявляет — float MaterialCompliance = 0.0;
189 Объявляет — float MaterialWeight = 0.0;
190 Объявляет — float3 MaterialMultiplier = float3(0.0,0.0,0.0);
191 Объявляет — float3 OutMaterialMultiplier = float3(0.0,0.0,0.0);
193 Если (DeltaTime != 0.0)
195   Вызывает SetupSoftCollisionConstraint(StrandsSize,ConstraintStiffness,DeltaTime,0.0,MaterialCompliance,MaterialWeight,MaterialMultiplier)
197   Вызывает SolveSoftCollisionConstraint(EnableConstraint,StrandsSize,PenetrationDepth,CollisionPosition,CollisionVelocity, CollisionNormal,StaticFriction,KineticFriction,true,DeltaTime,0.0,MaterialCompliance,MaterialWeight,MaterialMultiplier,OutMaterialMultiplier)
201 Вызывает GroupMemoryBarrier()
202 Записывает в OutNodePosition значение SharedNodePosition[GGroupThreadId.x]
```

<a id="sym-649984"></a>

## ComputeAirDragForce

Plugins/Runtime/HairStrands/Shaders/Private/NiagaraStrandsExternalForce.ush, строка 17 · function

```
void ComputeAirDragForce(in int StrandSize,in float AirDensity,in float AirViscosity,in float AirDrag,in float3 AirVelocity,in float NodeThickness,in float3 NodePosition,in float3 NodeVelocity,out float3 OutAirDrag,out float3 OutForceGradient)
```

AST · строки 17–59

```
20 Объявляет — const float3 DeltaVelocity = NodeVelocity - AirVelocity;
21 Объявляет — const float DeltaVNorm = length(DeltaVelocity);
23 Записывает в SharedNodePosition[GGroupThreadId.x] значение NodePosition
24 Вызывает GroupMemoryBarrier()
26 Объявляет — float AlignedTangent = 0.0;
27 Объявляет — float TangentLength = 0.0;
28 Если ( DeltaVNorm > 1e-6)
30   Объявляет — const int LocalIndex = GGroupThreadId.x % StrandSize;
31   Объявляет — float3 NodeTangent = (LocalIndex == 0) ? SharedNodePosition[GGroupThreadId.x+1] - SharedNodePosition[GGroupThreadId.x] : SharedNodePosition[GGroupThreadId.x] - SharedNodePosition[GGroupThreadId.x-1];
33   Записывает в TangentLength значение length(NodeTangent)
34   Записывает в NodeTangent значение normalize(NodeTangent)
36   Записывает в AlignedTangent значение abs(dot(NodeTangent,DeltaVelocity)/DeltaVNorm)
38 Объявляет — const float NodeDiameter = NodeThickness * (1.0 - AlignedTangent) + TangentLength * AlignedTangent;
39 Объявляет — const float NodeArea = NodeDiameter * NodeThickness;
45 Объявляет — const float LinearDrag = 3.0 * PI * NodeDiameter * AirViscosity * AirDrag;
46 Объявляет — const float QuadraticDrag = 0.5 * AirDensity * NodeArea * AirDrag;
48 Объявляет — const float DragCoeff = LinearDrag + QuadraticDrag * DeltaVNorm;
50 Записывает в OutAirDrag значение - DragCoeff * DeltaVelocity
52 Записывает в OutForceGradient значение - float3(DragCoeff,DragCoeff,DragCoeff)
53 Если ( DeltaVNorm > 1e-6)
55   Обновляет OutForceGradient операцией -= с QuadraticDrag * float3(DeltaVelocity.x*DeltaVelocity.x, DeltaVelocity.y*DeltaVelocity.y, DeltaVelocity.z*DeltaVelocity.z) / DeltaVNorm
```

<a id="sym-649985"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/HairStrands/Source/HairCardGeneratorFramework/Private/HairCardGeneratorFramework.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,HairCardGeneratorFramework)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-649986"></a>

## IHairCardGenerator::GenerateHairCardsForLOD

Plugins/Runtime/HairStrands/Source/HairCardGeneratorFramework/Public/IHairCardGenerator.h, строка 19 · prototype

```
bool IHairCardGenerator::GenerateHairCardsForLOD(UGroomAsset * Groom,FHairGroupsCardsSourceDescription & CardsDesc)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-649987"></a>

## IHairCardGenerator::IsCompatibleSettings

Plugins/Runtime/HairStrands/Source/HairCardGeneratorFramework/Public/IHairCardGenerator.h, строка 21 · prototype

```
bool IHairCardGenerator::IsCompatibleSettings(UHairCardGenerationSettings * OldSettings)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-649988"></a>

## HairCardGenerator_Utils::RegisterModularHairCardGenerator

Plugins/Runtime/HairStrands/Source/HairCardGeneratorFramework/Public/IHairCardGenerator.h, строка 26 · function

```
void HairCardGenerator_Utils::RegisterModularHairCardGenerator(IHairCardGenerator * Generator)
```

AST · строки 26–29

```
28 Вызывает IModularFeatures::Get().RegisterModularFeature(IHairCardGenerator::ModularFeatureName, Generator)
```

<a id="sym-649989"></a>

## HairCardGenerator_Utils::UnregisterModularHairCardGenerator

Plugins/Runtime/HairStrands/Source/HairCardGeneratorFramework/Public/IHairCardGenerator.h, строка 31 · function

```
void HairCardGenerator_Utils::UnregisterModularHairCardGenerator(IHairCardGenerator * Generator)
```

AST · строки 31–34

```
33 Вызывает IModularFeatures::Get().UnregisterModularFeature(IHairCardGenerator::ModularFeatureName, Generator)
```

<a id="sym-649990"></a>

## AGroomActor::AGroomActor

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/GroomActor.cpp, строка 13 · function

```
AGroomActor::AGroomActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–54

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в GroomComponent значение CreateDefaultSubobject<UGroomComponent>(TEXT("GroomComponent0"))
17 Записывает в RootComponent значение GroomComponent
21 Ветка препроцессора — #if WITH_EDITOR
22   Ветка препроцессора — #if 0
23     Операция — struct FConstructorStatics { FName ID_Sprite; FText NAME_Sprite; FColor SceneBaseColor; FVector SceneBaseSize; FConstructorStatics() : ID_Sprite(TEXT("GroomActor")) , NAME_Sprite(LOCTEXT("RootSpriteInfo", "Groom Actor")) , SceneBaseColor(100, 255, 255, 255) , SceneBaseSize(600.0f, 600.0f, 400.0f) { } }
37     Объявляет — static FConstructorStatics ConstructorStatics;
39     Записывает в SpriteComponent значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"))
40     Если (SpriteComponent)
42       Объявляет — ConstructorHelpers::FObjectFinderOptional<UTexture2D> RootTextureObject = TEXT("/HairStrands/Icons/S_GroomActor");
44       Записывает в SpriteComponent->Sprite значение RootTextureObject.Get()
45       Вызывает SpriteComponent->SetRelativeScale3D_Direct(FVector(1.0f, 1.0f, 1.0f))
46       Записывает в SpriteComponent->bHiddenInGame значение false
47       Записывает в SpriteComponent->SpriteInfo.Category значение ConstructorStatics.ID_Sprite
48       Записывает в SpriteComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Sprite
49       Записывает в SpriteComponent->bIsScreenSizeScaled значение true
50       Вызывает SpriteComponent->SetupAttachment(RootComponent)
```

<a id="sym-649991"></a>

## AGroomActor::GetReferencedContentObjects

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/GroomActor.cpp, строка 57 · function

```
bool AGroomActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 57–66

```
59 Вызывает Super::GetReferencedContentObjects(Objects)
61 Если (GroomComponent->GroomAsset)
63   Вызывает Objects.Add(GroomComponent->GroomAsset)
65 Возвращает true
```

<a id="sym-649992"></a>

## LLM_DEFINE_TAG

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/GroomAsset.cpp, строка 70 · prototype

```
LLM_DEFINE_TAG(Groom)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-649993"></a>

## UpdateHairStrandsVerbosity

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/GroomAsset.cpp, строка 84 · prototype

```
void UpdateHairStrandsVerbosity(IConsoleVariable * InCVarVerbosity)
```

[Разбор связанной реализации](symbols-0651.md#sym-650025)

<a id="sym-649994"></a>

## InternalGetHairStrandsLODMode

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/GroomAsset.cpp, строка 97 · function

```
EGroomLODMode InternalGetHairStrandsLODMode()
```

AST · строки 97–100

```
99 Возвращает GetHairStrandsLODMode() > 0 ? EGroomLODMode::Auto : EGroomLODMode::Manual
```

<a id="sym-649995"></a>

## DoesHairStrandsSupportCompressedPosition

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/GroomAsset.cpp, строка 105 · function

```
bool DoesHairStrandsSupportCompressedPosition()
```

Результат определяет оператор > для левого операнда GHairStrandsSupportCompressedPosition и правого операнда 0.

AST · строки 105–108

```
107 Возвращает GHairStrandsSupportCompressedPosition > 0
```

<a id="sym-649996"></a>

## IsHairStrandsDDCLogEnable

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/GroomAsset.cpp, строка 110 · function

```
bool IsHairStrandsDDCLogEnable()
```

Результат определяет оператор > для левого операнда GHairStrandsDDCLogEnable и правого операнда 0.

AST · строки 110–113

```
112 Возвращает GHairStrandsDDCLogEnable > 0
```

<a id="sym-649997"></a>

## GetAssetNameHash

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/GroomAsset.cpp, строка 115 · function

```
uint32 GetAssetNameHash(const FString & In)
```

AST · строки 115–118

```
117 Возвращает CityHash32((const char*)*In, In.Len() * sizeof(FString::ElementType))
```

<a id="sym-649998"></a>

## IsHairLODSimulationEnabled

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/GroomAsset.cpp, строка 122 · function

```
bool IsHairLODSimulationEnabled(const int32 LODIndex)
```

AST · строки 122–122

```
122 Возвращает (LODIndex >= 0 && (GHairMaxSimulatedLOD < 0 || (GHairMaxSimulatedLOD >= 0 && LODIndex <= GHairMaxSimulatedLOD)))
```

<a id="sym-649999"></a>

## UsesNaniteGroom

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/GroomAsset.cpp, строка 126 · function

```
bool UsesNaniteGroom()
```

AST · строки 126–129

```
128 Возвращает NaniteCurvesSupported() && GHairStrandsUsesNaniteGroom > 0
```

<a id="sym-650000"></a>

## UGroomAsset::UsesNanite

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/GroomAsset.cpp, строка 133 · function

```
bool UGroomAsset::UsesNanite() const
```

AST · строки 133–136

```
135 Возвращает GetRenderData() != nullptr
```

