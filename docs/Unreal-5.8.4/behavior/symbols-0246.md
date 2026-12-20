# Записи 245001–246000

[По модулям](README.md) · [Предыдущий том](symbols-0245.md) · [Следующий том](symbols-0247.md)

<a id="sym-245001"></a>

## FVoronoiPartitioner::GenerateBounds

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 50 · prototype

```
UE_API FBox FVoronoiPartitioner::GenerateBounds(const FGeometryCollection * GeometryCollection,int32 TransformIndex)
```

[Разбор связанной реализации](symbols-0245.md#sym-244849)

<a id="sym-245002"></a>

## FVoronoiPartitioner::GenerateConnectivity

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 53 · prototype

```
UE_API void FVoronoiPartitioner::GenerateConnectivity(const FGeometryCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-0245.md#sym-244844)

<a id="sym-245003"></a>

## FVoronoiPartitioner::CollectConnections

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 54 · prototype

```
UE_API void FVoronoiPartitioner::CollectConnections(const FGeometryCollection * GeometryCollection,int32 Index,int32 OperatingLevel,TSet<int32> & OutConnections) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244845)

<a id="sym-245004"></a>

## FVoronoiPartitioner::GenerateCentroids

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 55 · prototype

```
UE_API void FVoronoiPartitioner::GenerateCentroids(const FGeometryCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-0245.md#sym-244846)

<a id="sym-245005"></a>

## FVoronoiPartitioner::GenerateCentroid

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 56 · prototype

```
UE_API FVector FVoronoiPartitioner::GenerateCentroid(const FGeometryCollection * GeometryCollection,int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244848)

<a id="sym-245006"></a>

## FVoronoiPartitioner::InitializePartitions

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 57 · prototype

```
UE_API void FVoronoiPartitioner::InitializePartitions(TArrayView<const FVector> InitialCenters=TArrayView<const FVector> ())
```

[Разбор связанной реализации](symbols-0245.md#sym-244850)

<a id="sym-245007"></a>

## FVoronoiPartitioner::Refine

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 58 · prototype

```
UE_API bool FVoronoiPartitioner::Refine()
```

[Разбор связанной реализации](symbols-0245.md#sym-244851)

<a id="sym-245008"></a>

## FVoronoiPartitioner::FindClosestPartitionCenter

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 59 · prototype

```
UE_API int32 FVoronoiPartitioner::FindClosestPartitionCenter(const FVector & Location) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244852)

<a id="sym-245009"></a>

## FVoronoiPartitioner::MarkVisited

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 60 · prototype

```
UE_API void FVoronoiPartitioner::MarkVisited(int32 Index,int32 PartitionIndex)
```

[Разбор связанной реализации](symbols-0245.md#sym-244842)

<a id="sym-245010"></a>

## FFractureEngineClustering::AutoCluster

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 91 · prototype

```
UE_API void FFractureEngineClustering::AutoCluster(FGeometryCollection & GeometryCollection,const TArray<int32> & BoneIndices,const EFractureEngineClusterSizeMethod ClusterSizeMethod,const uint32 SiteCount,const float SiteCountFraction,const float SiteSize,const bool bEnforceConnectivity,const bool bAvoidIsolated,const bool bEnforceSiteParameters,const int32 GridX=2,const int32 GridY=2,const int32 GridZ=2,const float MinimumClusterSize=0,const int32 KMeansIterations=500,const bool bPreferConvexity=false,const float ConcavityErrorTolerance=0)
```

[Разбор связанной реализации](symbols-0245.md#sym-244865)

<a id="sym-245011"></a>

## FFractureEngineClustering::AutoCluster

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 108 · prototype

```
UE_API void FFractureEngineClustering::AutoCluster(FGeometryCollection & GeometryCollection,const int32 ClusterIndex,const EFractureEngineClusterSizeMethod ClusterSizeMethod,const uint32 SiteCount,const float SiteCountFraction,const float SiteSize,const bool bEnforceConnectivity,const bool bAvoidIsolated,const bool bEnforceSiteParameters,const int32 GridX=2,const int32 GridY=2,const int32 GridZ=2,const float MinimumClusterSize=0,const int32 KMeansIterations=500,const bool bPreferConvexity=false,const float ConcavityErrorTolerance=0)
```

[Разбор связанной реализации](symbols-0245.md#sym-244872)

<a id="sym-245012"></a>

## FFractureEngineClustering::ConvexityBasedCluster

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 126 · prototype

```
UE_API void FFractureEngineClustering::ConvexityBasedCluster(FGeometryCollection & GeometryCollection,int32 ClusterIndex,uint32 SiteCount,bool bEnforceConnectivity,bool bAvoidIsolated,float ConcavityErrorTolerance)
```

[Разбор связанной реализации](symbols-0245.md#sym-244866)

Комментарий исходника

```
Autoclustering that favors convex-shaped clusters
```

<a id="sym-245013"></a>

## FFractureEngineClustering::GenerateGridSites

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 133 · prototype

```
UE_API TArray<FVector> FFractureEngineClustering::GenerateGridSites(const FGeometryCollection & GeometryCollection,const TArray<int32> & BoneIndices,const int32 GridX,const int32 GridY,const int32 GridZ)
```

[Разбор связанной реализации](symbols-0245.md#sym-244873)

<a id="sym-245014"></a>

## FFractureEngineClustering::GenerateGridSites

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 140 · prototype

```
UE_API TArray<FVector> FFractureEngineClustering::GenerateGridSites(const FGeometryCollection & GeometryCollection,const int32 ClusterIndex,const int32 GridX,const int32 GridY,const int32 GridZ,FBox * OutBounds=nullptr)
```

[Разбор связанной реализации](symbols-0245.md#sym-244874)

<a id="sym-245015"></a>

## FFractureEngineClustering::ClusterSelected

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 150 · prototype

```
UE_API bool FFractureEngineClustering::ClusterSelected(FGeometryCollection & GeometryCollection,TArray<int32> & InOutSelection)
```

[Разбор связанной реализации](symbols-0245.md#sym-244876)

Комментарий исходника

```
Cluster the chosen transform indices (and update the selection array to remove any that were not clustered, i.e. invalid or root transforms)
@return true if the GeometryCollection was updated
```

<a id="sym-245016"></a>

## FFractureEngineClustering::MergeSelectedClusters

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 157 · prototype

```
UE_API bool FFractureEngineClustering::MergeSelectedClusters(FGeometryCollection & GeometryCollection,TArray<int32> & InOutSelection)
```

[Разбор связанной реализации](symbols-0245.md#sym-244877)

Комментарий исходника

```
Merge selected clusters. Non-clusters in the selection are converted to the closest (parent) clusters.
On success, returns true and InOutSelection holds the index of the cluster to which the selection was merged.
```

<a id="sym-245017"></a>

## FFractureEngineClustering::ClusterMagnet

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 163 · prototype

```
UE_API bool FFractureEngineClustering::ClusterMagnet(FGeometryCollection & GeometryCollection,TArray<int32> & InOutSelection,int32 Iterations)
```

[Разбор связанной реализации](symbols-0245.md#sym-244878)

Комментарий исходника

```
Merge neighbors, and neighbors of neighbors (out to the Iterations number) to the selected clusters.
```

<a id="sym-245018"></a>

## UE::FractureEngine::Convex::GetConvexHullsAsDynamicMesh

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineConvex.h, строка 44 · prototype

```
bool UE::FractureEngine::Convex::GetConvexHullsAsDynamicMesh(const FManagedArrayCollection & Collection,UE::Geometry::FDynamicMesh3 & UpdateMesh,bool bRestrictToSelection=false,const TArrayView<const int32> TransformSelection=TArrayView<const int32> (),bool bRecomputeHulls=false)
```

[Разбор связанной реализации](symbols-0245.md#sym-244882)

Комментарий исходника

```
Get the convex hulls on the given Collection as a Dynamic Mesh. Optionally only include the hulls on the transforms in TransformSelection.
@return true if the collection has convex hulls, the bone selection (if present) was valid, and all requested convex hulls were included in the mesh
```

<a id="sym-245019"></a>

## UE::FractureEngine::Convex::GetConvexHullsAsDynamicMeshes

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineConvex.h, строка 50 · prototype

```
bool UE::FractureEngine::Convex::GetConvexHullsAsDynamicMeshes(const FManagedArrayCollection & Collection,TArray<UE::Geometry::FDynamicMesh3> & UpdateMeshes,bool bRestrictToSelection=false,const TArrayView<const int32> TransformSelection=TArrayView<const int32> (),bool bRecomputeHulls=false)
```

[Разбор связанной реализации](symbols-0245.md#sym-244884)

Комментарий исходника

```
Get the convex hulls on the given Collection as an array of dynamic meshes. Optionally only include the hulls on the transforms in TransformSelection.
@return true if the collection has convex hulls, the bone selection (if present) was valid, and all requested convex hulls were included in the mesh array
```

<a id="sym-245020"></a>

## UE::FractureEngine::Convex::SimplifyConvexHulls

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineConvex.h, строка 56 · prototype

```
bool UE::FractureEngine::Convex::SimplifyConvexHulls(FManagedArrayCollection & Collection,const FSimplifyHullSettings & Settings,bool bRestrictToSelection=false,const TArrayView<const int32> TransformSelection=TArrayView<const int32> ())
```

[Разбор связанной реализации](symbols-0245.md#sym-244886)

Комментарий исходника

```
Simplify the convex hulls on the given Collection. Optionally only simplify the hulls on the transforms in TransformSelection.
@return true if the collection has convex hulls and the hulls were either simplified or did not need to be
```

<a id="sym-245021"></a>

## UE::FractureEngine::Convex::SimplifyConvexHull

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineConvex.h, строка 62 · prototype

```
bool UE::FractureEngine::Convex::SimplifyConvexHull(const::Chaos::FConvex * InConvexHull,::Chaos::FConvex * OutConvexHull,const FSimplifyHullSettings & Settings)
```

[Разбор связанной реализации](symbols-0245.md#sym-244888)

Комментарий исходника

```
Simplify a convex hull using the given Settings.OutConvexHull can optionally be the same pointer as InConvexHull.
@return true if the hull had valid data and either was simplified or did not need to be (e.g. already had few enough triangles)
```

<a id="sym-245022"></a>

## UE::FractureEngine::Convex::ComputeConvexHullsNegativeSpace

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineConvex.h, строка 68 · prototype

```
bool UE::FractureEngine::Convex::ComputeConvexHullsNegativeSpace(FManagedArrayCollection & Collection,UE::Geometry::FSphereCovering & OutNegativeSpace,const UE::Geometry::FNegativeSpaceSampleSettings & Settings,bool bRestrictToSelection=false,const TArrayView<const int32> TransformSelection=TArrayView<const int32> (),bool bFromRigidTransforms=true)
```

[Разбор связанной реализации](symbols-0245.md#sym-244890)

Комментарий исходника

```
Compute negative space for the convex hulls on a geometry collection
@return true if any negative space was found
```

<a id="sym-245023"></a>

## FFractureEngineEdit::DeleteBranch

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineEdit.h, строка 16 · prototype

```
UE_API void FFractureEngineEdit::DeleteBranch(FGeometryCollection & GeometryCollection,const TArray<int32> & InBoneSelection)
```

[Разбор связанной реализации](symbols-0245.md#sym-244892)

<a id="sym-245024"></a>

## FFractureEngineEdit::SetVisibilityInCollectionFromTransformSelection

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineEdit.h, строка 18 · prototype

```
UE_API void FFractureEngineEdit::SetVisibilityInCollectionFromTransformSelection(FManagedArrayCollection & InCollection,const TArray<int32> & InTransformSelection,bool bVisible)
```

[Разбор связанной реализации](symbols-0245.md#sym-244893)

<a id="sym-245025"></a>

## FFractureEngineEdit::SetVisibilityInCollectionFromFaceSelection

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineEdit.h, строка 20 · prototype

```
UE_API void FFractureEngineEdit::SetVisibilityInCollectionFromFaceSelection(FManagedArrayCollection & InCollection,const TArray<int32> & InFaceSelection,bool bVisible)
```

[Разбор связанной реализации](symbols-0245.md#sym-244894)

<a id="sym-245026"></a>

## FFractureEngineEdit::Merge

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineEdit.h, строка 22 · prototype

```
UE_API void FFractureEngineEdit::Merge(FGeometryCollection & GeometryCollection,const TArray<int32> & InBoneSelection)
```

[Разбор связанной реализации](symbols-0245.md#sym-244895)

<a id="sym-245027"></a>

## FFractureEngineFracturing::GenerateExplodedViewAttribute

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 88 · prototype

```
UE_API void FFractureEngineFracturing::GenerateExplodedViewAttribute(FManagedArrayCollection & InOutCollection,const FVector & InScale,const float InUniformScale,const int32 InViewFractureLevel=-1,const int32 InMaxFractureLevel=-1)
```

[Разбор связанной реализации](symbols-0245.md#sym-244906)

<a id="sym-245028"></a>

## FFractureEngineFracturing::VoronoiFracture

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 95 · prototype

```
UE_API int32 FFractureEngineFracturing::VoronoiFracture(FManagedArrayCollection & InOutCollection,FDataflowTransformSelection InTransformSelection,TArray<FVector> InSites,const FTransform & InTransform,int32 InRandomSeed,float InChanceToFracture,FIslandSplitSettings IslandSplitSettings,float InGrout,float InAmplitude,float InFrequency,float InPersistence,float InLacunarity,int32 InOctaveNumber,float InPointSpacing,bool InAddSamplesForCollision,float InCollisionSampleSpacing)
```

[Разбор связанной реализации](symbols-0245.md#sym-244909)

<a id="sym-245029"></a>

## FFractureEngineFracturing::GenerateSliceTransforms

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 112 · prototype

```
UE_API void FFractureEngineFracturing::GenerateSliceTransforms(const FBox & InBoundingBox,const int32 InRandomSeed,const int32 InNumPlanes,TArray<FTransform> & OutCuttingPlaneTransforms)
```

[Разбор связанной реализации](symbols-0245.md#sym-244910)

<a id="sym-245030"></a>

## FFractureEngineFracturing::PlaneCutter

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 118 · prototype

```
UE_API int32 FFractureEngineFracturing::PlaneCutter(FManagedArrayCollection & InOutCollection,FDataflowTransformSelection InTransformSelection,const FBox & InBoundingBox,const FTransform & InTransform,int32 InNumPlanes,int32 InRandomSeed,float InChanceToFracture,FIslandSplitSettings IslandSplitSettings,float InGrout,float InAmplitude,float InFrequency,float InPersistence,float InLacunarity,int32 InOctaveNumber,float InPointSpacing,bool InAddSamplesForCollision,float InCollisionSampleSpacing,TConstArrayView<FTransform> InCutPlaneTransforms=TConstArrayView<FTransform> ())
```

[Разбор связанной реализации](symbols-0245.md#sym-244911)

<a id="sym-245031"></a>

## FFractureEngineFracturing::GenerateSliceTransforms

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 137 · prototype

```
UE_API void FFractureEngineFracturing::GenerateSliceTransforms(TArray<FTransform> & InOutCuttingPlaneTransforms,const FBox & InBoundingBox,int32 InSlicesX,int32 InSlicesY,int32 InSlicesZ,int32 InRandomSeed,float InSliceAngleVariation,float InSliceOffsetVariation)
```

[Разбор связанной реализации](symbols-0245.md#sym-244912)

<a id="sym-245032"></a>

## FFractureEngineFracturing::SliceCutter

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 146 · prototype

```
UE_API int32 FFractureEngineFracturing::SliceCutter(FManagedArrayCollection & InOutCollection,FDataflowTransformSelection InTransformSelection,const FBox & InBoundingBox,int32 InSlicesX,int32 InSlicesY,int32 InSlicesZ,float InSliceAngleVariation,float InSliceOffsetVariation,int32 InRandomSeed,float InChanceToFracture,FIslandSplitSettings IslandSplitSettings,float InGrout,float InAmplitude,float InFrequency,float InPersistence,float InLacunarity,int32 InOctaveNumber,float InPointSpacing,bool InAddSamplesForCollision,float InCollisionSampleSpacing)
```

[Разбор связанной реализации](symbols-0245.md#sym-244914)

<a id="sym-245033"></a>

## FFractureEngineFracturing::AddBoxEdges

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 167 · prototype

```
UE_API void FFractureEngineFracturing::AddBoxEdges(TArray<TTuple<FVector,FVector>> & InOutEdges,const FVector & InMin,const FVector & InMax)
```

[Разбор связанной реализации](symbols-0245.md#sym-244917)

<a id="sym-245034"></a>

## FFractureEngineFracturing::GenerateBrickTransforms

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 171 · prototype

```
UE_API void FFractureEngineFracturing::GenerateBrickTransforms(const FBox & InBounds,TArray<FTransform> & InOutBrickTransforms,const EFractureBrickBondEnum InBond,const float InBrickLength,const float InBrickHeight,const float InBrickDepth,TArray<TTuple<FVector,FVector>> & InOutEdges)
```

[Разбор связанной реализации](symbols-0245.md#sym-244918)

<a id="sym-245035"></a>

## FFractureEngineFracturing::BrickCutter

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 179 · prototype

```
UE_API int32 FFractureEngineFracturing::BrickCutter(FManagedArrayCollection & InOutCollection,FDataflowTransformSelection InTransformSelection,const FBox & InBoundingBox,const FTransform & InTransform,EFractureBrickBondEnum InBond,float InBrickLength,float InBrickHeight,float InBrickDepth,int32 InRandomSeed,float InChanceToFracture,FIslandSplitSettings IslandSplitSettings,float InGrout,float InAmplitude,float InFrequency,float InPersistence,float InLacunarity,int32 InOctaveNumber,float InPointSpacing,bool InAddSamplesForCollision,float InCollisionSampleSpacing)
```

[Разбор связанной реализации](symbols-0245.md#sym-244919)

<a id="sym-245036"></a>

## FFractureEngineFracturing::GenerateMeshTransforms

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 200 · prototype

```
UE_API void FFractureEngineFracturing::GenerateMeshTransforms(TArray<FTransform> & MeshTransforms,const FBox & InBoundingBox,const int32 InRandomSeed,const EMeshCutterCutDistribution InCutDistribution,const int32 InNumberToScatter,const int32 InGridX,const int32 InGridY,const int32 InGridZ,const float InVariability,const float InMinScaleFactor,const float InMaxScaleFactor,const bool InRandomOrientation,const float InRollRange,const float InPitchRange,const float InYawRange)
```

[Разбор связанной реализации](symbols-0245.md#sym-244920)

<a id="sym-245037"></a>

## FFractureEngineFracturing::MeshCutter

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 216 · prototype

```
UE_API int32 FFractureEngineFracturing::MeshCutter(TArray<FTransform> & MeshTransforms,FManagedArrayCollection & InOutCollection,const FDataflowTransformSelection & InTransformSelection,const UE::Geometry::FDynamicMesh3 & InDynCuttingMesh,const int32 InRandomSeed,const float InChanceToFracture,const FIslandSplitSettings IslandSplitSettings,const float InCollisionSampleSpacing)
```

[Разбор связанной реализации](symbols-0245.md#sym-244925)

<a id="sym-245038"></a>

## FFractureEngineFracturing::MeshArrayCutter

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 225 · prototype

```
UE_API int32 FFractureEngineFracturing::MeshArrayCutter(TArray<FTransform> & MeshTransforms,FManagedArrayCollection & InOutCollection,const FDataflowTransformSelection & InTransformSelection,TArrayView<const UE::Geometry::FDynamicMesh3 * > InDynCuttingMeshes,const EMeshCutterPerCutMeshSelection PerCutMeshSelection,const int32 InRandomSeed,const float InChanceToFracture,const FIslandSplitSettings IslandSplitSettings,const float InCollisionSampleSpacing)
```

[Разбор связанной реализации](symbols-0245.md#sym-244922)

<a id="sym-245039"></a>

## FFractureEngineFracturing::UniformFracture

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 235 · prototype

```
UE_API int32 FFractureEngineFracturing::UniformFracture(FManagedArrayCollection & InOutCollection,FDataflowTransformSelection InTransformSelection,const FUniformFractureSettings & InUniformFractureSettings)
```

[Разбор связанной реализации](symbols-0245.md#sym-244926)

<a id="sym-245040"></a>

## FFractureEngineFracturing::InitColors

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 240 · prototype

```
UE_API void FFractureEngineFracturing::InitColors(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0245.md#sym-244929)

<a id="sym-245041"></a>

## FFractureEngineFracturing::TransferBoneColorToVertexColor

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 242 · prototype

```
UE_API void FFractureEngineFracturing::TransferBoneColorToVertexColor(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0245.md#sym-244930)

<a id="sym-245042"></a>

## FFractureEngineFracturing::SetBoneColorByParent

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 244 · prototype

```
UE_API void FFractureEngineFracturing::SetBoneColorByParent(FManagedArrayCollection & InCollection,const FRandomStream & InRandomStream,int32 InLevel,const int32 InColorRangeMin=40,const int32 InColorRangeMax=190)
```

[Разбор связанной реализации](symbols-0245.md#sym-244931)

<a id="sym-245043"></a>

## FFractureEngineFracturing::SetBoneColorByLevel

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 251 · prototype

```
UE_API void FFractureEngineFracturing::SetBoneColorByLevel(FManagedArrayCollection & InCollection,int32 InLevel)
```

[Разбор связанной реализации](symbols-0245.md#sym-244932)

<a id="sym-245044"></a>

## FFractureEngineFracturing::SetBoneColorByCluster

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 255 · prototype

```
UE_API void FFractureEngineFracturing::SetBoneColorByCluster(FManagedArrayCollection & InCollection,const FRandomStream & InRandomStream,int32 InLevel,const int32 InColorRangeMin,const int32 InColorRangeMax)
```

[Разбор связанной реализации](symbols-0245.md#sym-244933)

<a id="sym-245045"></a>

## FFractureEngineFracturing::SetBoneColorByLeafLevel

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 262 · prototype

```
UE_API void FFractureEngineFracturing::SetBoneColorByLeafLevel(FManagedArrayCollection & InCollection,int32 InLevel)
```

[Разбор связанной реализации](symbols-0245.md#sym-244934)

<a id="sym-245046"></a>

## FFractureEngineFracturing::SetBoneColorByLeaf

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 266 · prototype

```
UE_API void FFractureEngineFracturing::SetBoneColorByLeaf(FManagedArrayCollection & InCollection,const FRandomStream & InRandomStream,int32 InLevel,const int32 InColorRangeMin,const int32 InColorRangeMax)
```

[Разбор связанной реализации](symbols-0245.md#sym-244935)

<a id="sym-245047"></a>

## FFractureEngineFracturing::SetBoneColorByAttr

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 273 · prototype

```
UE_API void FFractureEngineFracturing::SetBoneColorByAttr(FManagedArrayCollection & InCollection,const FString InAttribute,const float InMinAttrValue,float InMaxAttrValue,const FLinearColor InMinColor,const FLinearColor InMaxColor)
```

[Разбор связанной реализации](symbols-0245.md#sym-244936)

<a id="sym-245048"></a>

## FFractureEngineFracturing::SetBoneColorRandom

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineFracturing.h, строка 281 · prototype

```
UE_API void FFractureEngineFracturing::SetBoneColorRandom(FManagedArrayCollection & InCollection,const FRandomStream & InRandomStream)
```

[Разбор связанной реализации](symbols-0245.md#sym-244937)

<a id="sym-245049"></a>

## FFractureEngineMaterials::SetMaterial

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineMaterials.h, строка 23 · prototype

```
UE_API void FFractureEngineMaterials::SetMaterial(FManagedArrayCollection & InCollection,const TArray<int32> & InBoneSelection,ETargetFaces TargetFaces,int32 MaterialID)
```

[Разбор связанной реализации](symbols-0245.md#sym-244939)

<a id="sym-245050"></a>

## FFractureEngineMaterials::SetMaterialOnGeometryAfter

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineMaterials.h, строка 25 · prototype

```
UE_API void FFractureEngineMaterials::SetMaterialOnGeometryAfter(FManagedArrayCollection & InCollection,int32 FirstGeometryIndex,ETargetFaces TargetFaces,int32 MaterialID)
```

[Разбор связанной реализации](symbols-0245.md#sym-244940)

<a id="sym-245051"></a>

## FFractureEngineMaterials::SetMaterialOnAllGeometry

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineMaterials.h, строка 27 · function

```
void FFractureEngineMaterials::SetMaterialOnAllGeometry(FManagedArrayCollection & InCollection,ETargetFaces TargetFaces,int32 MaterialID)
```

Передаёт управление SetMaterialOnGeometryAfter с аргументами InCollection, 0, TargetFaces, MaterialID. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает SetMaterialOnGeometryAfter(InCollection, 0, TargetFaces, MaterialID)
```

<a id="sym-245052"></a>

## IFractureEnginePlugin::Get

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEnginePlugin.h, строка 22 · function

```
IFractureEnginePlugin & IFractureEnginePlugin::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked< IFractureEnginePlugin >( "FractureEnginePlugin" )
```

<a id="sym-245053"></a>

## IFractureEnginePlugin::IsAvailable

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEnginePlugin.h, строка 32 · function

```
bool IFractureEnginePlugin::IsAvailable()
```

AST · строки 32–35

```
34 Возвращает FModuleManager::Get().IsModuleLoaded( "FractureEnginePlugin" )
```

<a id="sym-245054"></a>

## FFractureEngineSampling::ComputeUniformPointSampling

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSampling.h, строка 52 · prototype

```
void FFractureEngineSampling::ComputeUniformPointSampling(const UE::Geometry::FDynamicMesh3 & InMesh,const float InSamplingRadius,const int32 InMaxNumSamples,const float InSubSampleDensity,const int32 InRandomSeed,TArray<FTransform> & OutSamples,TArray<int32> & OutTriangleIDs,TArray<FVector> & OutBarycentricCoords)
```

[Разбор связанной реализации](symbols-0245.md#sym-244945)

Комментарий исходника

```
Computes a Poisson sampling on the InMesh
```

<a id="sym-245055"></a>

## FFractureEngineSampling::ComputeNonUniformPointSampling

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSampling.h, строка 64 · prototype

```
void FFractureEngineSampling::ComputeNonUniformPointSampling(const UE::Geometry::FDynamicMesh3 & InMesh,const float InSamplingRadius,const int32 InMaxNumSamples,const float InSubSampleDensity,const int32 InRandomSeed,const float InMaxSamplingRadius,const ENonUniformSamplingDistributionMode InSizeDistribution,const float InSizeDistributionPower,TArray<FTransform> & OutSamples,TArray<float> & OutSampleRadii,TArray<int32> & OutTriangleIDs,TArray<FVector> & OutBarycentricCoords)
```

[Разбор связанной реализации](symbols-0245.md#sym-244946)

Комментарий исходника

```
Computes a NonUniform sampling on the InMesh
```

<a id="sym-245056"></a>

## FFractureEngineSampling::ComputeVertexWeightedPointSampling

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSampling.h, строка 80 · prototype

```
void FFractureEngineSampling::ComputeVertexWeightedPointSampling(const UE::Geometry::FDynamicMesh3 & InMesh,const TArray<float> & InVertexWeights,const float InSamplingRadius,const int32 InMaxNumSamples,const float InSubSampleDensity,const int32 InRandomSeed,const float InMaxSamplingRadius,const ENonUniformSamplingDistributionMode InSizeDistribution,const float InSizeDistributionPower,const ENonUniformSamplingWeightMode InWeightMode,const bool InInvertWeights,TArray<FTransform> & OutSamples,TArray<float> & OutSampleRadii,TArray<int32> & OutTriangleIDs,TArray<FVector> & OutBarycentricCoords)
```

[Разбор связанной реализации](symbols-0245.md#sym-244947)

Комментарий исходника

```
Computes a vertex weighted sampling on the InMesh
```

<a id="sym-245057"></a>

## FFractureEngineSelection::GetRootBones

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 17 · prototype

```
UE_API void FFractureEngineSelection::GetRootBones(const FManagedArrayCollection & Collection,TArray<int32> & RootBonesOut)
```

[Разбор связанной реализации](symbols-0245.md#sym-244951)

<a id="sym-245058"></a>

## FFractureEngineSelection::GetRootBones

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 18 · prototype

```
UE_API void FFractureEngineSelection::GetRootBones(const FManagedArrayCollection & Collection,FDataflowTransformSelection & TransformSelection)
```

[Разбор связанной реализации](symbols-0245.md#sym-244952)

<a id="sym-245059"></a>

## FFractureEngineSelection::SelectParent

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 20 · prototype

```
UE_API void FFractureEngineSelection::SelectParent(const FManagedArrayCollection & Collection,TArray<int32> & SelectedBones)
```

[Разбор связанной реализации](symbols-0245.md#sym-244953)

<a id="sym-245060"></a>

## FFractureEngineSelection::SelectParent

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 21 · prototype

```
UE_API void FFractureEngineSelection::SelectParent(const FManagedArrayCollection & Collection,FDataflowTransformSelection & TransformSelection)
```

[Разбор связанной реализации](symbols-0245.md#sym-244954)

<a id="sym-245061"></a>

## FFractureEngineSelection::SelectChildren

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 23 · prototype

```
UE_API void FFractureEngineSelection::SelectChildren(const FManagedArrayCollection & Collection,TArray<int32> & SelectedBones)
```

[Разбор связанной реализации](symbols-0245.md#sym-244955)

<a id="sym-245062"></a>

## FFractureEngineSelection::SelectChildren

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 24 · prototype

```
UE_API void FFractureEngineSelection::SelectChildren(const FManagedArrayCollection & Collection,FDataflowTransformSelection & TransformSelection)
```

[Разбор связанной реализации](symbols-0245.md#sym-244956)

<a id="sym-245063"></a>

## FFractureEngineSelection::SelectSiblings

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 26 · prototype

```
UE_API void FFractureEngineSelection::SelectSiblings(const FManagedArrayCollection & Collection,TArray<int32> & SelectedBones)
```

[Разбор связанной реализации](symbols-0245.md#sym-244957)

<a id="sym-245064"></a>

## FFractureEngineSelection::SelectSiblings

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 27 · prototype

```
UE_API void FFractureEngineSelection::SelectSiblings(const FManagedArrayCollection & Collection,FDataflowTransformSelection & TransformSelection)
```

[Разбор связанной реализации](symbols-0245.md#sym-244958)

<a id="sym-245065"></a>

## FFractureEngineSelection::SelectLevel

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 29 · prototype

```
UE_API void FFractureEngineSelection::SelectLevel(const FManagedArrayCollection & Collection,TArray<int32> & SelectedBones)
```

[Разбор связанной реализации](symbols-0245.md#sym-244959)

<a id="sym-245066"></a>

## FFractureEngineSelection::SelectLevel

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 30 · prototype

```
UE_API void FFractureEngineSelection::SelectLevel(const FManagedArrayCollection & Collection,FDataflowTransformSelection & TransformSelection)
```

[Разбор связанной реализации](symbols-0245.md#sym-244960)

<a id="sym-245067"></a>

## FFractureEngineSelection::SelectContact

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 32 · prototype

```
UE_API void FFractureEngineSelection::SelectContact(FGeometryCollection & GeometryCollection,TArray<int32> & SelectedBones)
```

[Разбор связанной реализации](symbols-0245.md#sym-244961)

<a id="sym-245068"></a>

## FFractureEngineSelection::SelectContact

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 33 · prototype

```
UE_API void FFractureEngineSelection::SelectContact(FGeometryCollection & GeometryCollection,FDataflowTransformSelection & TransformSelection)
```

[Разбор связанной реализации](symbols-0245.md#sym-244962)

<a id="sym-245069"></a>

## FFractureEngineSelection::SelectLeaf

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 35 · prototype

```
UE_API void FFractureEngineSelection::SelectLeaf(const FGeometryCollection & GeometryCollection,TArray<int32> & SelectedBones)
```

[Разбор связанной реализации](symbols-0245.md#sym-244963)

<a id="sym-245070"></a>

## FFractureEngineSelection::SelectLeaf

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 36 · prototype

```
UE_API void FFractureEngineSelection::SelectLeaf(const FGeometryCollection & GeometryCollection,FDataflowTransformSelection & TransformSelection)
```

[Разбор связанной реализации](symbols-0245.md#sym-244965)

<a id="sym-245071"></a>

## FFractureEngineSelection::SelectCluster

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 38 · prototype

```
UE_API void FFractureEngineSelection::SelectCluster(const FGeometryCollection & GeometryCollection,TArray<int32> & SelectedBones)
```

[Разбор связанной реализации](symbols-0245.md#sym-244966)

<a id="sym-245072"></a>

## FFractureEngineSelection::SelectCluster

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 39 · prototype

```
UE_API void FFractureEngineSelection::SelectCluster(const FGeometryCollection & GeometryCollection,FDataflowTransformSelection & TransformSelection)
```

[Разбор связанной реализации](symbols-0245.md#sym-244968)

<a id="sym-245073"></a>

## FFractureEngineSelection::SelectByPercentage

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 41 · prototype

```
UE_API void FFractureEngineSelection::SelectByPercentage(TArray<int32> & SelectedBones,const int32 Percentage,const bool Deterministic,const float RandomSeed)
```

[Разбор связанной реализации](symbols-0245.md#sym-244970)

<a id="sym-245074"></a>

## FFractureEngineSelection::SelectByPercentage

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 42 · prototype

```
UE_API void FFractureEngineSelection::SelectByPercentage(FDataflowTransformSelection & TransformSelection,const int32 Percentage,const bool Deterministic,const float RandomSeed)
```

[Разбор связанной реализации](symbols-0245.md#sym-244971)

<a id="sym-245075"></a>

## FFractureEngineSelection::SelectBySize

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 44 · prototype

```
UE_API void FFractureEngineSelection::SelectBySize(FGeometryCollection & GeometryCollection,TArray<int32> & SelectedBones,const float SizeMin,const float SizeMax)
```

[Разбор связанной реализации](symbols-0245.md#sym-244972)

<a id="sym-245076"></a>

## FFractureEngineSelection::SelectBySize

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 45 · prototype

```
UE_API void FFractureEngineSelection::SelectBySize(FGeometryCollection & GeometryCollection,FDataflowTransformSelection & TransformSelection,const float SizeMin,const float SizeMax)
```

[Разбор связанной реализации](symbols-0245.md#sym-244973)

<a id="sym-245077"></a>

## FFractureEngineSelection::SelectByVolume

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 47 · prototype

```
UE_API void FFractureEngineSelection::SelectByVolume(FGeometryCollection & GeometryCollection,TArray<int32> & SelectedBones,const float VolumeMin,const float VolumeMax)
```

[Разбор связанной реализации](symbols-0245.md#sym-244974)

<a id="sym-245078"></a>

## FFractureEngineSelection::SelectByVolume

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 48 · prototype

```
UE_API void FFractureEngineSelection::SelectByVolume(FGeometryCollection & GeometryCollection,FDataflowTransformSelection & TransformSelection,const float VolumeMin,const float VolumeMax)
```

[Разбор связанной реализации](symbols-0245.md#sym-244975)

<a id="sym-245079"></a>

## FFractureEngineSelection::IsBoneSelectionValid

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 50 · prototype

```
UE_API bool FFractureEngineSelection::IsBoneSelectionValid(const FManagedArrayCollection & Collection,const TArray<int32> & SelectedBones)
```

[Разбор связанной реализации](symbols-0245.md#sym-244949)

<a id="sym-245080"></a>

## FFractureEngineSelection::IsSelectionValid

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineSelection.h, строка 51 · prototype

```
UE_API bool FFractureEngineSelection::IsSelectionValid(const FManagedArrayCollection & Collection,const TArray<int32> & SelectedItems,const FName ItemGroup)
```

[Разбор связанной реализации](symbols-0245.md#sym-244950)

<a id="sym-245081"></a>

## FFractureEngineUtility::ConvertBoxToVertexAndTriangleData

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineUtility.h, строка 57 · prototype

```
UE_API void FFractureEngineUtility::ConvertBoxToVertexAndTriangleData(const FBox & InBox,TArray<FVector3f> & OutVertices,TArray<FIntVector> & OutTriangles)
```

[Разбор связанной реализации](symbols-0245.md#sym-244976)

Комментарий исходника

```
Outputs the vertex and triangle data of a FBox into OutVertices and OutTriangles
```

<a id="sym-245082"></a>

## FFractureEngineUtility::ConstructMesh

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineUtility.h, строка 62 · prototype

```
UE_API void FFractureEngineUtility::ConstructMesh(UE::Geometry::FDynamicMesh3 & OutMesh,const TArray<FVector3f> & InVertices,const TArray<FIntVector> & InTriangles)
```

[Разбор связанной реализации](symbols-0245.md#sym-244977)

Комментарий исходника

```
Creates a mesh from vertex and triangle data
```

<a id="sym-245083"></a>

## FFractureEngineUtility::DeconstructMesh

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineUtility.h, строка 67 · prototype

```
UE_API void FFractureEngineUtility::DeconstructMesh(const UE::Geometry::FDynamicMesh3 & InMesh,TArray<FVector3f> & OutVertices,TArray<FIntVector> & OutTriangles)
```

[Разбор связанной реализации](symbols-0245.md#sym-244978)

Комментарий исходника

```
Outputs the vertex and triangle data of a mesh into OutVertices and OutTriangles
```

<a id="sym-245084"></a>

## FFractureEngineUtility::FixTinyGeo

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineUtility.h, строка 69 · prototype

```
UE_API void FFractureEngineUtility::FixTinyGeo(FManagedArrayCollection & InOutCollection,FDataflowTransformSelection InTransformSelection,const EFixTinyGeoMergeType InMergeType,const bool InOnFractureLevel,const EFixTinyGeoGeometrySelectionMethod InSelectionMethod,const float InMinVolumeCubeRoot,const float InRelativeVolume,const EFixTinyGeoUseBoneSelection InUseBoneSelection,const bool InOnlyClusters,const EFixTinyGeoNeighborSelectionMethod InNeighborSelection,const bool InOnlyToConnected,const bool InOnlySameParent,const bool bUseCollectionProximity=true)
```

[Разбор связанной реализации](symbols-0245.md#sym-244984)

<a id="sym-245085"></a>

## FFractureEngineUtility::RecomputeNormalsInGeometryCollection

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineUtility.h, строка 83 · prototype

```
UE_API void FFractureEngineUtility::RecomputeNormalsInGeometryCollection(FManagedArrayCollection & InOutCollection,FDataflowTransformSelection InTransformSelection,const bool InOnlyTangents,const bool InRecomputeSharpEdges,const float InSharpEdgeAngleThreshold,const bool InOnlyInternalSurfaces)
```

[Разбор связанной реализации](symbols-0245.md#sym-244985)

<a id="sym-245086"></a>

## FFractureEngineUtility::ResampleGeometryCollection

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineUtility.h, строка 90 · prototype

```
UE_API int32 FFractureEngineUtility::ResampleGeometryCollection(FManagedArrayCollection & InOutCollection,FDataflowTransformSelection InTransformSelection,const float InCollisionSampleSpacing)
```

[Разбор связанной реализации](symbols-0245.md#sym-244986)

<a id="sym-245087"></a>

## FFractureEngineUtility::ValidateGeometryCollection

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineUtility.h, строка 94 · prototype

```
UE_API void FFractureEngineUtility::ValidateGeometryCollection(FManagedArrayCollection & InOutCollection,const bool InRemoveUnreferencedGeometry,const bool InRemoveClustersOfOne,const bool InRemoveDanglingClusters)
```

[Разбор связанной реализации](symbols-0245.md#sym-244990)

<a id="sym-245088"></a>

## FFractureEngineUtility::SplitIslands

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineUtility.h, строка 99 · prototype

```
UE_API void FFractureEngineUtility::SplitIslands(FManagedArrayCollection & InOutCollection,FDataflowTransformSelection InTransformSelection,const float InCloseVertexDistance,const float InVertexToSurfaceBridgeDistance)
```

[Разбор связанной реализации](symbols-0245.md#sym-244991)

<a id="sym-245089"></a>

## FPositionLimitConstraint::ApplyConstraint

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/FBIKConstraint.cpp, строка 7 · function

```
bool FPositionLimitConstraint::ApplyConstraint(TArray<FFBIKLinkData> & InOutLinkData,TArray<FTransform> & InOutLocalTransforms)
```

AST · строки 7–59

```
9 Если (ensure(InOutLinkData.IsValidIndex(ConstrainedIndex) && InOutLinkData.IsValidIndex(BaseIndex)))
11   Объявляет — FTransform LocalTransform = InOutLocalTransforms[ConstrainedIndex];
13   Объявляет — bool bPositionChanged = false;
15   Объявляет — auto SetLimitedPos = [&](float InDeltaPos, float InLimit) -> float { bPositionChanged = InDeltaPos < -InLimit || InDeltaPos > InLimit; return FMath::Clamp(InDeltaPos, -InLimit, InLimit); };
21   Объявляет — FVector LocalPosition = LocalTransform.GetLocation();
22   Объявляет — FVector LocalRefPosition = RelativelRefPose.GetLocation();
24   Если (bXLimitSet)
26     Записывает в LocalPosition.X значение SetLimitedPos(LocalPosition.X-LocalRefPosition.X, Limit.X)
29   Если (bYLimitSet)
31     Записывает в LocalPosition.Y значение SetLimitedPos(LocalPosition.Y - LocalRefPosition.Y, Limit.Y)
34   Если (bZLimitSet)
36     Записывает в LocalPosition.Z значение SetLimitedPos(LocalPosition.Z - LocalRefPosition.Z, Limit.Z)
39   Если (bPositionChanged)
41     Вызывает LocalTransform.SetLocation(LocalPosition)
44     Записывает в InOutLocalTransforms[ConstrainedIndex] значение LocalTransform
45     Вызывает InOutLinkData[ConstrainedIndex].SetTransform(LocalTransform * InOutLinkData[BaseIndex].GetTransform())
48     Цикл — for (int32 ChildIndex = ConstrainedIndex + 1; ChildIndex < InOutLinkData.Num(); ++ChildIndex)
50       Объявляет — const int32 ParentIndex = InOutLinkData[ChildIndex].ParentLinkIndex;
51       Вызывает InOutLinkData[ChildIndex].SetTransform(InOutLocalTransforms[ChildIndex] * InOutLinkData[ParentIndex].GetTransform())
55   Возвращает true
58 Возвращает false
```

<a id="sym-245090"></a>

## FPositionLimitConstraint::ApplyConstraint::__anon5558c9b70102

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/FBIKConstraint.cpp, строка 16 · function

```
float FPositionLimitConstraint::ApplyConstraint::__anon5558c9b70102(float InDeltaPos, float InLimit)
```

Лямбда AST · строки 16–19

```
15 Захват лямбды — [&]
17 Записывает в bPositionChanged значение InDeltaPos < -InLimit || InDeltaPos > InLimit
18 Возвращает FMath::Clamp(InDeltaPos, -InLimit, InLimit)
```

<a id="sym-245091"></a>

## FRotationLimitConstraint::ApplyConstraint

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/FBIKConstraint.cpp, строка 61 · function

```
bool FRotationLimitConstraint::ApplyConstraint(TArray<FFBIKLinkData> & InOutLinkData,TArray<FTransform> & InOutLocalTransforms)
```

AST · строки 61–138

```
63 Если (ensure(InOutLinkData.IsValidIndex(ConstrainedIndex) && InOutLinkData.IsValidIndex(BaseIndex)))
65   Объявляет — FTransform LocalTransform = InOutLocalTransforms[ConstrainedIndex];
68   Объявляет — FQuat LocalRotation = BaseFrameOffset.Inverse() * LocalTransform.GetRotation();
69   Вызывает LocalRotation.Normalize()
70   Объявляет — FQuat LocalRefRotation = BaseFrameOffset.Inverse() * RelativelRefPose.GetRotation();
71   Вызывает LocalRefRotation.Normalize()
72   Объявляет — bool bRotationChanged = false;
74   Объявляет — auto SetLimitedQuat = [&](EAxis::Type InAxis, float InLimtAngle) { FQuat DeltaQuat = LocalRefRotation.Inverse() * LocalRotation; FVector RefTwistAxis = FMatrix::Identity.GetUnitAxis(InAxis); FQuat Twist, Swing; DeltaQuat.ToSwingTwist(RefTwistAxis, Swing, Twist); float SwingAngle = Swing.GetAngle(); float TwistAngle = Twist.GetAngle(); UE_LOGF(LogIKSolver, Log, "Delta Decomposition : Swing %ls (%f), Twist %ls (%f)", *Swing.GetRotationAxis().ToString(), FMath::RadiansToDegrees(SwingAngle), *Twist.GetRotationAxis().ToString(), FMath::RadiansToDegrees(TwistAngle)); // we deal with the extra ones left LocalRotation = LocalRefRotation * Swing * FQuat(Twist.GetRotationAxis(), FMath::Clamp(TwistAngle, -InLimtAngle, InLimtAngle)); LocalRotation.Normalize(); bRotationChanged = true; };
94   Если (bXLimitSet)
96     Вызывает SetLimitedQuat(EAxis::X, Limit.X)
99   Если (bYLimitSet)
101     Вызывает SetLimitedQuat(EAxis::Y, Limit.Y)
104   Если (bZLimitSet)
106     Вызывает SetLimitedQuat(EAxis::Z, Limit.Z)
110   Если (bRotationChanged)
112     Записывает в LocalRotation значение BaseFrameOffset * LocalRotation
114     Если ((LocalRotation | LocalTransform.GetRotation()) < 0.f)
116       Обновляет LocalRotation операцией *= с -1.f
119     Вызывает LocalTransform.SetRotation(LocalRotation)
120     Вызывает LocalRotation.Normalize()
123     Записывает в InOutLocalTransforms[ConstrainedIndex] значение LocalTransform
124     Вызывает InOutLinkData[ConstrainedIndex].SetTransform(LocalTransform * InOutLinkData[BaseIndex].GetTransform())
127     Цикл — for (int32 ChildIndex = ConstrainedIndex + 1; ChildIndex < InOutLinkData.Num(); ++ChildIndex)
129       Объявляет — const int32 ParentIndex = InOutLinkData[ChildIndex].ParentLinkIndex;
130       Вызывает InOutLinkData[ChildIndex].SetTransform(InOutLocalTransforms[ChildIndex] * InOutLinkData[ParentIndex].GetTransform())
134   Возвращает true
137 Возвращает false
```

<a id="sym-245092"></a>

## FRotationLimitConstraint::ApplyConstraint::__anon5558c9b70202

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/FBIKConstraint.cpp, строка 75 · function

```
FRotationLimitConstraint::ApplyConstraint::__anon5558c9b70202(EAxis::Type InAxis, float InLimtAngle)
```

Лямбда AST · строки 75–92

```
74 Захват лямбды — [&]
76 Объявляет — FQuat DeltaQuat = LocalRefRotation.Inverse() * LocalRotation;
78 Объявляет — FVector RefTwistAxis = FMatrix::Identity.GetUnitAxis(InAxis);
79 Объявляет — FQuat Twist, Swing;
80 Вызывает DeltaQuat.ToSwingTwist(RefTwistAxis, Swing, Twist)
81 Объявляет — float SwingAngle = Swing.GetAngle();
82 Объявляет — float TwistAngle = Twist.GetAngle();
84 Вызывает UE_LOGF(LogIKSolver, Log, "Delta Decomposition : Swing %ls (%f), Twist %ls (%f)", *Swing.GetRotationAxis().ToString(), FMath::RadiansToDegrees(SwingAngle), *Twist.GetRotationAxis().ToString(), FMath::RadiansToDegrees(TwistAngle))
89 Записывает в LocalRotation значение LocalRefRotation * Swing * FQuat(Twist.GetRotationAxis(), FMath::Clamp(TwistAngle, -InLimtAngle, InLimtAngle))
90 Вызывает LocalRotation.Normalize()
91 Записывает в bRotationChanged значение true
```

<a id="sym-245093"></a>

## FPoleVectorConstraint::CalculateCurrentPoleVectorDir

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/FBIKConstraint.cpp, строка 140 · function

```
FVector FPoleVectorConstraint::CalculateCurrentPoleVectorDir(const FTransform & ParentTransform,const FTransform & JointTransform,const FTransform & ChildTransform,const FQuat & LocalFrame) const
```

AST · строки 140–152

```
145 Объявляет — FTransform JointLocalTransform = JointTransform.GetRelativeTransform(ParentTransform);
147 Объявляет — FVector LocalTrDir = JointLocalTransform.TransformVector(PoleVector);
149 Объявляет — FVector LocalJointTarget = JointLocalTransform.GetLocation() + LocalTrDir * 100.f;
151 Возвращает ParentTransform.TransformPosition(LocalJointTarget)
```

<a id="sym-245094"></a>

## FPoleVectorConstraint::ApplyConstraint

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/FBIKConstraint.cpp, строка 155 · function

```
bool FPoleVectorConstraint::ApplyConstraint(TArray<FFBIKLinkData> & InOutLinkData,TArray<FTransform> & InOutLocalTransforms)
```

AST · строки 155–204

```
157 Если (ensure(InOutLinkData.IsValidIndex(BoneIndex) && InOutLinkData.IsValidIndex(ParentBoneIndex) && InOutLinkData.IsValidIndex(ChildBoneIndex)))
159   Объявляет — FTransform RootTransform = InOutLinkData[ParentBoneIndex].GetTransform();
160   Объявляет — FTransform JointTransform = InOutLinkData[BoneIndex].GetTransform();
161   Объявляет — FTransform ChildTransform = InOutLinkData[ChildBoneIndex].GetTransform();
163   Объявляет — FVector JointTarget = (bUseLocalDir)? CalculateCurrentPoleVectorDir(RootTransform, JointTransform, ChildTransform, InOutLinkData[BoneIndex].LocalFrame) : PoleVector;
165   Вызывает AnimationCore::SolveTwoBoneIK(RootTransform, JointTransform, ChildTransform, JointTarget, ChildTransform.GetLocation(), false, 1.f, 1.f)
167   Объявляет — auto UpdateTransform = [&](int32 LinkIndex, const FTransform& ParentTransform, const FTransform& InTransform) { InOutLocalTransforms[LinkIndex] = InTransform.GetRelativeTransform(ParentTransform); InOutLocalTransforms[LinkIndex].NormalizeRotation(); InOutLinkData[LinkIndex].SetTransform(InTransform); };
175   Если (InOutLinkData[ParentBoneIndex].ParentLinkIndex != INDEX_NONE)
177     Вызывает UpdateTransform(ParentBoneIndex, InOutLinkData[InOutLinkData[ParentBoneIndex].ParentLinkIndex].GetTransform(), RootTransform)
179   Иначе
182     Вызывает ensure(false)
183     Вызывает UpdateTransform(ParentBoneIndex, FTransform::Identity, RootTransform)
186   Вызывает UpdateTransform(BoneIndex, RootTransform, JointTransform)
187   Вызывает UpdateTransform(ChildBoneIndex, JointTransform, ChildTransform)
191   Цикл — for (int32 ChildIndex = ParentBoneIndex + 1; ChildIndex < InOutLinkData.Num(); ++ChildIndex)
193     Если (ChildIndex != BoneIndex && ChildIndex != ChildBoneIndex)
195       Объявляет — const int32 ParentIndex = InOutLinkData[ChildIndex].ParentLinkIndex;
196       Вызывает InOutLinkData[ChildIndex].SetTransform(InOutLocalTransforms[ChildIndex] * InOutLinkData[ParentIndex].GetTransform())
200   Возвращает true
203 Возвращает false
```

<a id="sym-245095"></a>

## FPoleVectorConstraint::ApplyConstraint::__anon5558c9b70302

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/FBIKConstraint.cpp, строка 168 · function

```
FPoleVectorConstraint::ApplyConstraint::__anon5558c9b70302(int32 LinkIndex, const FTransform& ParentTransform, const FTransform& InTransform)
```

Лямбда AST · строки 168–173

```
167 Захват лямбды — [&]
169 Записывает в InOutLocalTransforms[LinkIndex] значение InTransform.GetRelativeTransform(ParentTransform)
170 Вызывает InOutLocalTransforms[LinkIndex].NormalizeRotation()
172 Вызывает InOutLinkData[LinkIndex].SetTransform(InTransform)
```

<a id="sym-245096"></a>

## FBIKConstraintLib::ApplyConstraint

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/FBIKConstraintLib.cpp, строка 11 · function

```
void FBIKConstraintLib::ApplyConstraint(TArray<FFBIKLinkData> & InOutLinkData,TArray<ConstraintType> * Constraints)
```

AST · строки 11–40

```
13 Если (Constraints)
16   Объявляет — TArray<FTransform> LocalTransforms;
17   Вызывает LocalTransforms.SetNum(InOutLinkData.Num())
19   Цикл — for (int32 LinkIndex = 0; LinkIndex < InOutLinkData.Num(); ++LinkIndex)
22     Объявляет — const int32 ParentIndex = InOutLinkData[LinkIndex].ParentLinkIndex;
23     Если (ParentIndex != INDEX_NONE)
25       Записывает в LocalTransforms[LinkIndex] значение InOutLinkData[LinkIndex].GetTransform().GetRelativeTransform(InOutLinkData[ParentIndex].GetTransform())
27     Иначе
29       Записывает в LocalTransforms[LinkIndex] значение InOutLinkData[LinkIndex].GetTransform()
32     Вызывает LocalTransforms[LinkIndex].NormalizeRotation()
35   Цикл — for (int32 Index = 0; Index < Constraints->Num(); ++Index)
37     Вызывает Visit([&](auto& Obj) { Obj.ApplyConstraint(InOutLinkData, LocalTransforms); }, (*Constraints)[Index])
```

<a id="sym-245097"></a>

## FBIKConstraintLib::ApplyConstraint::__anonf726c0ae0102

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/FBIKConstraintLib.cpp, строка 37 · function

```
FBIKConstraintLib::ApplyConstraint::__anonf726c0ae0102(auto& Obj)
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — [&]
37 Вызывает Obj.ApplyConstraint(InOutLinkData, LocalTransforms)
```

<a id="sym-245098"></a>

## FBIKConstraintLib::BuildConstraints

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/FBIKConstraintLib.cpp, строка 43 · function

```
void FBIKConstraintLib::BuildConstraints(const TArrayView<const FFBIKConstraintOption> & Constraints,TArray<ConstraintType> & OutConstraints,const URigHierarchy * Hierarchy,TArray<FFBIKLinkData> & InOutLinkData,const TMap<int32,FRigElementKey> & LinkDataToHierarchyIndices,const TMap<FRigElementKey,int32> & HierarchyToLinkDataMap)
```

AST · строки 43–163

```
47 Вызывает OutConstraints.Reset()
49 Цикл — for (int32 Index = 0; Index < Constraints.Num(); ++Index)
51   Если (Constraints[Index].bEnabled)
53     Объявляет — const FRigElementKey& Item = Constraints[Index].Item;
54     Если (Item.IsValid())
59       Объявляет — const int32* Found = HierarchyToLinkDataMap.Find(Item);
60       Если (Found)
62         Объявляет — int32 LinkIndex = *Found;
64         Объявляет — auto GetLimit = [](EFBIKBoneLimitType Type, FVector::FReal DesiredLimit, FVector::FReal& OutLimit) -> bool { OutLimit = (Type == EFBIKBoneLimitType::Locked) ? 0.f : DesiredLimit; return (Type != EFBIKBoneLimitType::Free); };
71         Если (Constraints[Index].IsAngularlyLimited())
74           Если (InOutLinkData[LinkIndex].ParentLinkIndex != INDEX_NONE)
76             Объявляет — const FRigElementKey& ParentItem = LinkDataToHierarchyIndices.FindChecked(InOutLinkData[LinkIndex].ParentLinkIndex);
79             Объявляет — FRotationLimitConstraint NewLimitConstraint;
81             Записывает в NewLimitConstraint.BaseIndex значение InOutLinkData[LinkIndex].ParentLinkIndex
82             Записывает в NewLimitConstraint.ConstrainedIndex значение LinkIndex
85             Записывает в NewLimitConstraint.bXLimitSet значение GetLimit(Constraints[Index].AngularLimit.LimitType_X, FMath::DegreesToRadians(Constraints[Index].AngularLimit.Limit.X), NewLimitConstraint.Limit.X)
86             Записывает в NewLimitConstraint.bYLimitSet значение GetLimit(Constraints[Index].AngularLimit.LimitType_Y, FMath::DegreesToRadians(Constraints[Index].AngularLimit.Limit.Y), NewLimitConstraint.Limit.Y)
87             Записывает в NewLimitConstraint.bZLimitSet значение GetLimit(Constraints[Index].AngularLimit.LimitType_Z, FMath::DegreesToRadians(Constraints[Index].AngularLimit.Limit.Z), NewLimitConstraint.Limit.Z)
89             Объявляет — FTransform LocalTransform = Hierarchy->GetInitialGlobalTransform(Item).GetRelativeTransform(Hierarchy->GetInitialGlobalTransform(ParentItem));
92             Записывает в NewLimitConstraint.BaseFrameOffset значение FQuat(Constraints[Index].OffsetRotation)
93             Записывает в NewLimitConstraint.RelativelRefPose значение LocalTransform
94             Вызывает OutConstraints.Add(ConstraintType(TInPlaceType<FRotationLimitConstraint>(), NewLimitConstraint))
99         Если (Constraints[Index].bUsePoleVector)
102           Если (InOutLinkData[LinkIndex].ParentLinkIndex != INDEX_NONE)
104             Объявляет — const FRigElementKey& ParentItem = LinkDataToHierarchyIndices.FindChecked(InOutLinkData[LinkIndex].ParentLinkIndex);
107             Объявляет — FPoleVectorConstraint PoleVectorConstraint;
110             Записывает в PoleVectorConstraint.ParentBoneIndex значение InOutLinkData[LinkIndex].ParentLinkIndex
111             Записывает в PoleVectorConstraint.BoneIndex значение LinkIndex
113             Объявляет — TArray<FRigElementKey> Children = Hierarchy->GetChildren(Item);
114             Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
116               Объявляет — const int32* ChildLinkIndex = HierarchyToLinkDataMap.Find(Children[ChildIndex]);
117               Если (ChildLinkIndex)
119                 Записывает в PoleVectorConstraint.ChildBoneIndex значение *ChildLinkIndex
120                 Записывает в PoleVectorConstraint.bUseLocalDir значение Constraints[Index].PoleVectorOption == EPoleVectorOption::Direction
121                 Записывает в PoleVectorConstraint.PoleVector значение Constraints[Index].PoleVector
122                 Если (PoleVectorConstraint.bUseLocalDir)
124                   Записывает в PoleVectorConstraint.PoleVector значение PoleVectorConstraint.PoleVector.GetSafeNormal()
127                 Вызывает OutConstraints.Add(ConstraintType(TInPlaceType<FPoleVectorConstraint>(), PoleVectorConstraint))
130                 Выходит из ближайшего цикла или switch — break;
136         Обновляет InOutLinkData[LinkIndex].LocalFrame операцией *= с FQuat(Constraints[Index].OffsetRotation)
137         Вызывает InOutLinkData[LinkIndex].LocalFrame.Normalize()
140         Вызывает InOutLinkData[LinkIndex].ResetMotionBases()
142         Если (Constraints[Index].bUseStiffness)
144           Объявляет — FMotionBase NewBase(FVector::ForwardVector);
145           Вызывает NewBase.SetAngularStiffness(Constraints[Index].AngularStiffness.X)
146           Вызывает NewBase.SetLinearStiffness(Constraints[Index].LinearStiffness.X)
147           Вызывает InOutLinkData[LinkIndex].AddMotionBase(NewBase)
149           Записывает в NewBase значение FMotionBase(FVector::RightVector)
150           Вызывает NewBase.SetAngularStiffness(Constraints[Index].AngularStiffness.Y)
151           Вызывает NewBase.SetLinearStiffness(Constraints[Index].LinearStiffness.Y)
152           Вызывает InOutLinkData[LinkIndex].AddMotionBase(NewBase)
154           Записывает в NewBase значение FMotionBase(FVector::UpVector)
155           Вызывает NewBase.SetAngularStiffness(Constraints[Index].AngularStiffness.Z)
156           Вызывает NewBase.SetLinearStiffness(Constraints[Index].LinearStiffness.Z)
157           Вызывает InOutLinkData[LinkIndex].AddMotionBase(NewBase)
```

<a id="sym-245099"></a>

## FBIKConstraintLib::BuildConstraints::__anonf726c0ae0202

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/FBIKConstraintLib.cpp, строка 65 · function

```
bool FBIKConstraintLib::BuildConstraints::__anonf726c0ae0202(EFBIKBoneLimitType Type, FVector::FReal DesiredLimit, FVector::FReal& OutLimit)
```

Лямбда AST · строки 65–68

```
64 Захват лямбды — []
66 Записывает в OutLimit значение (Type == EFBIKBoneLimitType::Locked) ? 0.f : DesiredLimit
67 Возвращает (Type != EFBIKBoneLimitType::Free)
```

<a id="sym-245100"></a>

## FJacobianSolver_FullbodyIK::InitializeSolver

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/FBIKShared.cpp, строка 8 · function

```
void FJacobianSolver_FullbodyIK::InitializeSolver(TArray<FFBIKLinkData> & InOutLinkData,TMap<int32,FFBIKEffectorTarget> & InOutEffectors) const
```

AST · строки 8–12

```
9 Пустое тело функции.
```

<a id="sym-245101"></a>

## FJacobianSolver_FullbodyIK::PreSolve

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/FBIKShared.cpp, строка 14 · function

```
void FJacobianSolver_FullbodyIK::PreSolve(TArray<FFBIKLinkData> & InOutLinkData,const TMap<int32,FFBIKEffectorTarget> & InEffectors) const
```

AST · строки 14–51

```
17 Цикл — for (int32 Index = 0; Index < InOutLinkData.Num(); ++Index)
20   Объявляет — const FQuat& LocalFrame = InOutLinkData[Index].LocalFrame;
22   Объявляет — FQuat CurrentFrame;
24   Если (InOutLinkData[Index].ParentLinkIndex != INDEX_NONE)
26     Записывает в CurrentFrame значение InOutLinkData[InOutLinkData[Index].ParentLinkIndex].GetTransform().GetRotation() * LocalFrame
28   Иначе
30     Записывает в CurrentFrame значение LocalFrame
34   Если (InOutLinkData[Index].GetNumMotionBases() == 3)
36     Записывает в InOutLinkData[Index].GetMotionBase(0).BaseAxis значение CurrentFrame.RotateVector(FVector::ForwardVector)
37     Записывает в InOutLinkData[Index].GetMotionBase(1).BaseAxis значение CurrentFrame.RotateVector(FVector::RightVector)
38     Записывает в InOutLinkData[Index].GetMotionBase(2).BaseAxis значение CurrentFrame.RotateVector(FVector::UpVector)
40   Иначе
42     Вызывает ensure(InOutLinkData[Index].GetNumMotionBases() == 0)
45     Вызывает InOutLinkData[Index].ResetMotionBases()
46     Вызывает InOutLinkData[Index].AddMotionBase(FMotionBase(CurrentFrame.RotateVector(FVector::ForwardVector)))
47     Вызывает InOutLinkData[Index].AddMotionBase(FMotionBase(CurrentFrame.RotateVector(FVector::RightVector)))
48     Вызывает InOutLinkData[Index].AddMotionBase(FMotionBase(CurrentFrame.RotateVector(FVector::UpVector)))
```

<a id="sym-245102"></a>

## FBIKUtil::CanCrossProduct

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/FBIKUtil.cpp, строка 10 · function

```
bool FBIKUtil::CanCrossProduct(const FVector & Vector1,const FVector & Vector2)
```

AST · строки 10–21

```
13 Если (Vector1.IsNearlyZero() || Vector2.IsNearlyZero())
15   Возвращает false
18 Объявляет — float Cosine = FVector::DotProduct(Vector1.GetUnsafeNormal(), Vector2.GetUnsafeNormal());
20 Возвращает !(FMath::IsNearlyEqual(FMath::Abs(Cosine), 1.f))
```

<a id="sym-245103"></a>

## FBIKUtil::GetScaledRotationAxis

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/FBIKUtil.cpp, строка 23 · function

```
FVector FBIKUtil::GetScaledRotationAxis(const FQuat & InQuat)
```

AST · строки 23–33

```
25 Объявляет — FVector Axis;
26 Объявляет — float Radian;
28 Вызывает InQuat.ToAxisAndAngle(Axis, Radian)
30 Вызывает Axis.Normalize()
32 Возвращает Axis * Radian
```

<a id="sym-245104"></a>

## FBIKUtil::GetBoneChain

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/FBIKUtil.cpp, строка 36 · function

```
bool FBIKUtil::GetBoneChain(URigHierarchy * Hierarchy,const FRigElementKey & Root,const FRigElementKey & Current,TArray<FRigElementKey> & ChainIndices)
```

AST · строки 36–59

```
38 Вызывает ChainIndices.Reset()
40 Объявляет — FRigElementKey Iterator = Current;
43 Цикл с условием — while (Iterator.IsValid() && Iterator != Root)
45   Вызывает ChainIndices.Insert(Iterator, 0)
46   Записывает в Iterator значение Hierarchy->GetFirstParent(Iterator)
50 Если (Iterator.IsValid())
52   Вызывает ChainIndices.Insert(Iterator, 0)
58 Возвращает ChainIndices.Num() > 0
```

<a id="sym-245105"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/FullBodyIK.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogIKSolver)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-245106"></a>

## FFullBodyIKModule::StartupModule

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/FullBodyIK.cpp, строка 10 · function

```
void FFullBodyIKModule::StartupModule()
```

AST · строки 10–13

```
11 Пустое тело функции.
```

<a id="sym-245107"></a>

## FFullBodyIKModule::ShutdownModule

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/FullBodyIK.cpp, строка 15 · function

```
void FFullBodyIKModule::ShutdownModule()
```

AST · строки 15–19

```
16 Пустое тело функции.
```

<a id="sym-245108"></a>

## JacobianIK::CalculateColumnCount

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianIK.cpp, строка 10 · function

```
int32 JacobianIK::CalculateColumnCount(const TArray<FFBIKLinkData> & InLinkData)
```

AST · строки 10–38

```
12 Объявляет — int32 ColCount = 0;
14 Цикл — for (int32 LinkIndex = 0; LinkIndex < InLinkData.Num(); ++LinkIndex)
19   Цикл — for (int32 AxisIndex = 0; AxisIndex < InLinkData[LinkIndex].GetNumMotionBases(); ++AxisIndex)
21     Если (InLinkData[LinkIndex].IsLinearMotionAllowed(AxisIndex))
23       Операция — ColCount++
28   Цикл — for (int32 AxisIndex = 0; AxisIndex < InLinkData[LinkIndex].GetNumMotionBases(); ++AxisIndex)
30     Если (InLinkData[LinkIndex].IsAngularMotionAllowed(AxisIndex))
32       Операция — ColCount++
37 Возвращает ColCount
```

<a id="sym-245109"></a>

## JacobianIK::CalculateRowCount

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianIK.cpp, строка 40 · function

```
int32 JacobianIK::CalculateRowCount(const TMap<int32,FFBIKEffectorTarget> & InEndEffectors)
```

AST · строки 40–57

```
42 Объявляет — int32 RowCount = 0;
43 Цикл — for (auto Iter = InEndEffectors.CreateConstIterator(); Iter; ++Iter)
45   Объявляет — const FFBIKEffectorTarget& Target = Iter.Value();
46   Если (Target.bPositionEnabled)
48     Операция — ++RowCount
50   Если (Target.bRotationEnabled)
52     Операция — ++RowCount
56 Возвращает RowCount * 3
```

<a id="sym-245110"></a>

## JacobianIK::ComputePositionalPartialDerivative

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianIK.cpp, строка 60 · function

```
FVector JacobianIK::ComputePositionalPartialDerivative(const FFBIKLinkData & InLinkData,const FFBIKLinkData & InEffectorLinkData,const FVector & RotationAxis)
```

AST · строки 60–73

```
62 Объявляет — FVector ToEffector = InEffectorLinkData.GetTransform().GetLocation() - InLinkData.GetTransform().GetLocation();
67 Если (FBIKUtil::CanCrossProduct(RotationAxis, ToEffector))
69   Возвращает FVector::CrossProduct(RotationAxis, ToEffector)
72 Возвращает FVector::ZeroVector
```

<a id="sym-245111"></a>

## JacobianIK::AllocateMatrix

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianIK.cpp, строка 75 · function

```
void JacobianIK::AllocateMatrix(Eigen::MatrixXf & InOutMatrix,const TArray<FFBIKLinkData> & InLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors)
```

AST · строки 75–88

```
81 Объявляет — const int32 NumEffectorElements = CalculateRowCount(InEndEffectors);
82 Объявляет — const int32 NumLinkElements = CalculateColumnCount(InLinkData);
84 Если (InOutMatrix.rows() != NumEffectorElements || InOutMatrix.cols() != NumLinkElements)
86   Вызывает InOutMatrix.resize(NumEffectorElements, NumLinkElements)
```

<a id="sym-245112"></a>

## JacobianIK::CreateJacobianMatrix

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianIK.cpp, строка 90 · function

```
bool JacobianIK::CreateJacobianMatrix(const TArray<FFBIKLinkData> & InLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors,Eigen::MatrixXf & InOutMatrix,FCalculatePartialDerivativesDelegate OnCalculatePartialDerivatives,const FSolverParameter & SolverParam)
```

AST · строки 90–189

```
96 Вызывает check(OnCalculatePartialDerivatives.IsBound())
98 Вызывает AllocateMatrix(InOutMatrix, InLinkData, InEndEffectors)
100 Объявляет — auto FillupPartialDerivativesForRow = [&](int32 InRowOffset, bool bInPositionTarget, const FFBIKEffectorTarget& InEffectorTarget, const FFBIKLinkData& InEffectorLinkData) { int32 ColOffset = 0; for (int32 LinkIndex = 0; LinkIndex < InLinkData.Num(); ++LinkIndex) { // if this effector cares for this link if (InEffectorTarget.LinkChain.Contains(LinkIndex)) { for (int32 LinkComponentIndex = 0; LinkComponentIndex < InLinkData[LinkIndex].GetNumMotionBases(); ++LinkComponentIndex) { if (InLinkData[LinkIndex].IsLinearMotionAllowed(LinkComponentIndex)) { FVector PartialDerivative = OnCalculatePartialDerivatives.Execute(InLinkData[LinkIndex], true, LinkComponentIndex, InEffectorLinkData, bInPositionTarget, SolverParam); InOutMatrix(InRowOffset, ColOffset) = PartialDerivative.X; InOutMatrix(InRowOffset + 1, ColOffset) = PartialDerivative.Y; InOutMatrix(InRowOffset + 2, ColOffset) = PartialDerivative.Z; ++ColOffset; } } for (int32 LinkComponentIndex = 0; LinkComponentIndex < InLinkData[LinkIndex].GetNumMotionBases(); ++LinkComponentIndex) { if (InLinkData[LinkIndex].IsAngularMotionAllowed(LinkComponentIndex)) { // @todo: when we support posional(3 at a time), we may want to create different delegate FVector PartialDerivative = OnCalculatePartialDerivatives.Execute(InLinkData[LinkIndex], false, LinkComponentIndex, InEffectorLinkData, bInPositionTarget, SolverParam); InOutMatrix(InRowOffset, ColOffset) = PartialDerivative.X; InOutMatrix(InRowOffset + 1, ColOffset) = PartialDerivative.Y; InOutMatrix(InRowOffset + 2, ColOffset) = PartialDerivative.Z; ++ColOffset; } } } else { for (int32 LinkComponentIndex = 0; LinkComponentIndex < InLinkData[LinkIndex].GetNumMotionBases(); ++LinkComponentIndex) { if (InLinkData[LinkIndex].IsLinearMotionAllowed(LinkComponentIndex)) { InOutMatrix(InRowOffset, ColOffset) = 0.f; InOutMatrix(InRowOffset + 1, ColOffset) = 0.f; InOutMatrix(InRowOffset + 2, ColOffset) = 0.f; ++ColOffset; } } for (int32 LinkComponentIndex = 0; LinkComponentIndex < InLinkData[LinkIndex].GetNumMotionBases(); ++LinkComponentIndex) { if (InLinkData[LinkIndex].IsAngularMotionAllowed(LinkComponentIndex)) { InOutMatrix(InRowOffset, ColOffset) = 0.f; InOutMatrix(InRowOffset + 1, ColOffset) = 0.f; InOutMatrix(InRowOffset + 2, ColOffset) = 0.f; ++ColOffset; } } } } ensure(ColOffset == InOutMatrix.cols()); };
163 Если (InOutMatrix.rows() > 0 && InOutMatrix.cols() > 0)
165   Объявляет — int32 EffectorRowCount = 0;
167   Цикл — for (auto Iter = InEndEffectors.CreateConstIterator(); Iter; ++Iter)
169     Объявляет — const int32 EffectorLinkIndex = Iter.Key();
170     Объявляет — const FFBIKEffectorTarget& EffectorTarget = Iter.Value();
171     Объявляет — const FFBIKLinkData& EffectorLinkData = InLinkData[EffectorLinkIndex];
172     Если (EffectorTarget.bPositionEnabled)
174       Вызывает FillupPartialDerivativesForRow(EffectorRowCount * 3, true, EffectorTarget, EffectorLinkData)
175       Операция — ++EffectorRowCount
177     Если (EffectorTarget.bRotationEnabled)
179       Вызывает FillupPartialDerivativesForRow(EffectorRowCount * 3, false, EffectorTarget, EffectorLinkData)
180       Операция — ++EffectorRowCount
184   Вызывает ensure(EffectorRowCount * 3 == InOutMatrix.rows())
185   Возвращает true
188 Возвращает false
```

<a id="sym-245113"></a>

## JacobianIK::CreateJacobianMatrix::__anon1d58fde10102

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianIK.cpp, строка 101 · function

```
JacobianIK::CreateJacobianMatrix::__anon1d58fde10102(int32 InRowOffset, bool bInPositionTarget, const FFBIKEffectorTarget& InEffectorTarget, const FFBIKLinkData& InEffectorLinkData)
```

Лямбда AST · строки 101–161

```
100 Захват лямбды — [&]
102 Объявляет — int32 ColOffset = 0;
104 Цикл — for (int32 LinkIndex = 0; LinkIndex < InLinkData.Num(); ++LinkIndex)
107   Если (InEffectorTarget.LinkChain.Contains(LinkIndex))
109     Цикл — for (int32 LinkComponentIndex = 0; LinkComponentIndex < InLinkData[LinkIndex].GetNumMotionBases(); ++LinkComponentIndex)
111       Если (InLinkData[LinkIndex].IsLinearMotionAllowed(LinkComponentIndex))
113         Объявляет — FVector PartialDerivative = OnCalculatePartialDerivatives.Execute(InLinkData[LinkIndex], true, LinkComponentIndex, InEffectorLinkData, bInPositionTarget, SolverParam);
114         Записывает в InOutMatrix(InRowOffset, ColOffset) значение PartialDerivative.X
115         Записывает в InOutMatrix(InRowOffset + 1, ColOffset) значение PartialDerivative.Y
116         Записывает в InOutMatrix(InRowOffset + 2, ColOffset) значение PartialDerivative.Z
117         Операция — ++ColOffset
120     Цикл — for (int32 LinkComponentIndex = 0; LinkComponentIndex < InLinkData[LinkIndex].GetNumMotionBases(); ++LinkComponentIndex)
122       Если (InLinkData[LinkIndex].IsAngularMotionAllowed(LinkComponentIndex))
125         Объявляет — FVector PartialDerivative = OnCalculatePartialDerivatives.Execute(InLinkData[LinkIndex], false, LinkComponentIndex, InEffectorLinkData, bInPositionTarget, SolverParam);
126         Записывает в InOutMatrix(InRowOffset, ColOffset) значение PartialDerivative.X
127         Записывает в InOutMatrix(InRowOffset + 1, ColOffset) значение PartialDerivative.Y
128         Записывает в InOutMatrix(InRowOffset + 2, ColOffset) значение PartialDerivative.Z
129         Операция — ++ColOffset
133   Иначе
135     Цикл — for (int32 LinkComponentIndex = 0; LinkComponentIndex < InLinkData[LinkIndex].GetNumMotionBases(); ++LinkComponentIndex)
137       Если (InLinkData[LinkIndex].IsLinearMotionAllowed(LinkComponentIndex))
139         Записывает в InOutMatrix(InRowOffset, ColOffset) значение 0.f
140         Записывает в InOutMatrix(InRowOffset + 1, ColOffset) значение 0.f
141         Записывает в InOutMatrix(InRowOffset + 2, ColOffset) значение 0.f
142         Операция — ++ColOffset
147     Цикл — for (int32 LinkComponentIndex = 0; LinkComponentIndex < InLinkData[LinkIndex].GetNumMotionBases(); ++LinkComponentIndex)
149       Если (InLinkData[LinkIndex].IsAngularMotionAllowed(LinkComponentIndex))
151         Записывает в InOutMatrix(InRowOffset, ColOffset) значение 0.f
152         Записывает в InOutMatrix(InRowOffset + 1, ColOffset) значение 0.f
153         Записывает в InOutMatrix(InRowOffset + 2, ColOffset) значение 0.f
154         Операция — ++ColOffset
160 Вызывает ensure(ColOffset == InOutMatrix.cols())
```

<a id="sym-245114"></a>

## JacobianIK::CreateAnglePartialDerivativesUsingJPIDLS

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianIK.cpp, строка 191 · function

```
bool JacobianIK::CreateAnglePartialDerivativesUsingJPIDLS(const TArray<FFBIKLinkData> & InLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors,const Eigen::MatrixXf & InJacobianMatrix,Eigen::MatrixXf & InOutAngleDerivativeMatrix,FCalculateTargetVectorDelegate OnCalculateTargetVector,const FSolverParameter & SolverParam)
```

AST · строки 191–257

```
198 Вызывает check(OnCalculateTargetVector.IsBound())
202 Объявляет — Eigen::MatrixXf JacobianTransposeMatrix = InJacobianMatrix.transpose();
204 Объявляет — Eigen::MatrixXf DampingIdentityMatrix;
205 Объявляет — const int32 NumEffectorRows = InJacobianMatrix.rows();
208 Вызывает DampingIdentityMatrix.resize(NumEffectorRows, NumEffectorRows)
209 Вызывает DampingIdentityMatrix.setIdentity()
211 Объявляет — const float Damping = SolverParam.DampingValue;
213 Объявляет — Eigen::MatrixXf JacobianSquare = InJacobianMatrix * JacobianTransposeMatrix;
214 Записывает в JacobianSquare значение JacobianSquare + Damping * Damping * DampingIdentityMatrix
215 Если (!FMath::IsNearlyZero(JacobianSquare.determinant()))
217   Объявляет — Eigen::MatrixXf InverseMatrix = JacobianSquare.inverse();
218   Объявляет — Eigen::MatrixXf EffectorDerivatives;
219   Вызывает EffectorDerivatives.resize(NumEffectorRows, 1)
221   Объявляет — int32 EffectorRowCount = 0;
222   Цикл — for (auto Iter = InEndEffectors.CreateConstIterator(); Iter; ++Iter)
224     Объявляет — int32 EffectorLinkIndex = Iter.Key();
225     Объявляет — const FFBIKEffectorTarget& EffectorTarget = Iter.Value();
226     Объявляет — const FFBIKLinkData& EffectorLink = InLinkData[EffectorLinkIndex];
228     Если (EffectorTarget.bPositionEnabled)
230       Объявляет — FVector ToTarget = OnCalculateTargetVector.Execute(InLinkData[EffectorLinkIndex], EffectorTarget, true, SolverParam);
231       Объявляет — const int32 RowOffset = (EffectorRowCount) * 3;
232       Записывает в EffectorDerivatives(RowOffset, 0) значение ToTarget.X
233       Записывает в EffectorDerivatives(RowOffset + 1, 0) значение ToTarget.Y
234       Записывает в EffectorDerivatives(RowOffset + 2, 0) значение ToTarget.Z
235       Операция — ++EffectorRowCount
238     Если (EffectorTarget.bRotationEnabled)
240       Объявляет — FVector ToTarget = OnCalculateTargetVector.Execute(InLinkData[EffectorLinkIndex], EffectorTarget, false, SolverParam);
241       Объявляет — const int32 RowOffset = (EffectorRowCount) * 3;
242       Записывает в EffectorDerivatives(RowOffset, 0) значение ToTarget.X
243       Записывает в EffectorDerivatives(RowOffset + 1, 0) значение ToTarget.Y
244       Записывает в EffectorDerivatives(RowOffset + 2, 0) значение ToTarget.Z
245       Операция — ++EffectorRowCount
249   Вызывает ensure(EffectorRowCount*3 == NumEffectorRows)
251   Записывает в InOutAngleDerivativeMatrix значение JacobianTransposeMatrix * InverseMatrix * EffectorDerivatives
253   Возвращает true
256 Возвращает false
```

<a id="sym-245115"></a>

## JacobianIK::CreateAnglePartialDerivativesUsingJT

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianIK.cpp, строка 259 · function

```
bool JacobianIK::CreateAnglePartialDerivativesUsingJT(const TArray<FFBIKLinkData> & InLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors,const Eigen::MatrixXf & InJacobianMatrix,Eigen::MatrixXf & InOutAngleDerivativeMatrix,FCalculateTargetVectorDelegate OnCalculateTargetVector,const FSolverParameter & SolverParam)
```

AST · строки 259–321

```
267 Вызывает check(OnCalculateTargetVector.IsBound())
271 Объявляет — Eigen::MatrixXf JacobianTransposeMatrix = InJacobianMatrix.transpose();
272 Объявляет — const int32 NumEffectorRows = InJacobianMatrix.rows();
274 Объявляет — Eigen::MatrixXf JacobianSquare = InJacobianMatrix * JacobianTransposeMatrix;
276 Объявляет — Eigen::MatrixXf EffectorDerivatives;
277 Вызывает EffectorDerivatives.resize(NumEffectorRows, 1)
279 Объявляет — int32 EffectorRowCount = 0;
280 Цикл — for (auto Iter = InEndEffectors.CreateConstIterator(); Iter; ++Iter)
282   Объявляет — int32 EffectorLinkIndex = Iter.Key();
283   Объявляет — const FFBIKEffectorTarget& EffectorTarget = Iter.Value();
284   Объявляет — const FFBIKLinkData& EffectorLink = InLinkData[EffectorLinkIndex];
286   Если (EffectorTarget.bPositionEnabled)
288     Объявляет — FVector ToTarget = OnCalculateTargetVector.Execute(InLinkData[EffectorLinkIndex], EffectorTarget, true, SolverParam);
289     Объявляет — const int32 RowOffset = (EffectorRowCount) * 3;
290     Записывает в EffectorDerivatives(RowOffset, 0) значение ToTarget.X
291     Записывает в EffectorDerivatives(RowOffset + 1, 0) значение ToTarget.Y
292     Записывает в EffectorDerivatives(RowOffset + 2, 0) значение ToTarget.Z
293     Операция — ++EffectorRowCount
296   Если (EffectorTarget.bRotationEnabled)
298     Объявляет — FVector ToTarget = OnCalculateTargetVector.Execute(InLinkData[EffectorLinkIndex], EffectorTarget, false, SolverParam);
299     Объявляет — const int32 RowOffset = (EffectorRowCount) * 3;
300     Записывает в EffectorDerivatives(RowOffset, 0) значение ToTarget.X
301     Записывает в EffectorDerivatives(RowOffset + 1, 0) значение ToTarget.Y
302     Записывает в EffectorDerivatives(RowOffset + 2, 0) значение ToTarget.Z
303     Операция — ++EffectorRowCount
307 Вызывает ensure(EffectorRowCount*3 == NumEffectorRows)
309 Объявляет — Eigen::VectorXf Result = JacobianSquare * EffectorDerivatives;
310 Объявляет — Eigen::VectorXf EffectorDerivativesVector = EffectorDerivatives;
311 Объявляет — float AlphaBottom = Result.dot(Result);
312 Объявляет — float AlphaUp = EffectorDerivativesVector.dot(Result);
314 Если (!FMath::IsNearlyZero(AlphaBottom))
316   Записывает в InOutAngleDerivativeMatrix значение (AlphaUp / AlphaBottom) * JacobianTransposeMatrix * EffectorDerivatives
317   Возвращает true
320 Возвращает false
```

<a id="sym-245116"></a>

## CalculateRotationAxisBasedOnEffectorPosition

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 12 · function

```
void CalculateRotationAxisBasedOnEffectorPosition(TArray<FFBIKLinkData> & InOutLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors)
```

AST · строки 12–80

```
14 Объявляет — auto CalculateRotationAxis = [&](const FVector& ToEffector, const FVector& ToTarget) -> FVector { FVector RotationAxis; // find rotation axis with normalized (cross product of (target-current) ^ (effector-current) if (FBIKUtil::CanCrossProduct(ToEffector, ToTarget)) { RotationAxis = FVector::CrossProduct(ToEffector, ToTarget); } else { // find better rotation axis if they all align if (FBIKUtil::CanCrossProduct(FVector::UpVector, ToTarget)) { RotationAxis = FVector::CrossProduct(FVector::UpVector, ToTarget); } else { RotationAxis = FVector::CrossProduct(FVector::ForwardVector, ToTarget); } } RotationAxis.Normalize(); return RotationAxis; };
41 Цикл — for (int32 LinkIndex = 0; LinkIndex < InOutLinkData.Num(); ++LinkIndex)
43   Цикл — for (auto Iter = InEndEffectors.CreateConstIterator(); Iter; ++Iter)
45     Объявляет — const int32 EffectorLinkIndex = Iter.Key();
46     Объявляет — const FFBIKEffectorTarget& Data = Iter.Value();
49     Если (Data.LinkChain.Contains(LinkIndex))
51       Объявляет — FVector ToEffector = InOutLinkData[EffectorLinkIndex].GetTransform().GetLocation() - InOutLinkData[LinkIndex].GetTransform().GetLocation();
52       Объявляет — FVector ToTarget = Data.Position - InOutLinkData[LinkIndex].GetTransform().GetLocation();
55       Объявляет — FMotionBase MotionBase(CalculateRotationAxis(ToEffector, ToTarget));
56       Вызывает MotionBase.SetAngularStiffness(0.f)
57       Вызывает MotionBase.SetLinearStiffness(1.f)
58       Вызывает InOutLinkData[LinkIndex].AddMotionBase(MotionBase)
63   Объявляет — const int32 NumMotionBases = InOutLinkData[LinkIndex].GetNumMotionBases();
64   Если (NumMotionBases > 0)
66     Объявляет — const FVector& FirstAxis = InOutLinkData[LinkIndex].GetRotationAxis(0);
68     Цикл — for (int32 MotionIndex = 1; MotionIndex < NumMotionBases; ++MotionIndex)
70       Объявляет — FVector TestAxis = InOutLinkData[LinkIndex].GetRotationAxis(MotionIndex);
71       Объявляет — float DotProduct = FVector::DotProduct(FirstAxis, TestAxis);
72       Если (DotProduct < 0.f)
74         Объявляет — FMotionBase& CurrentBase = InOutLinkData[LinkIndex].GetMotionBase(MotionIndex);
75         Обновляет CurrentBase.BaseAxis операцией *= с -1.f
```

<a id="sym-245117"></a>

## CalculateRotationAxisBasedOnEffectorPosition::__anon5a7b06280102

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 15 · function

```
FVector CalculateRotationAxisBasedOnEffectorPosition::__anon5a7b06280102(const FVector& ToEffector, const FVector& ToTarget)
```

Лямбда AST · строки 15–38

```
14 Захват лямбды — [&]
16 Объявляет — FVector RotationAxis;
18 Если (FBIKUtil::CanCrossProduct(ToEffector, ToTarget))
20   Записывает в RotationAxis значение FVector::CrossProduct(ToEffector, ToTarget)
22 Иначе
25   Если (FBIKUtil::CanCrossProduct(FVector::UpVector, ToTarget))
27     Записывает в RotationAxis значение FVector::CrossProduct(FVector::UpVector, ToTarget)
29   Иначе
31     Записывает в RotationAxis значение FVector::CrossProduct(FVector::ForwardVector, ToTarget)
35 Вызывает RotationAxis.Normalize()
37 Возвращает RotationAxis
```

<a id="sym-245118"></a>

## CalculateRotationAxisBasedOnEffectorRotation

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 82 · function

```
void CalculateRotationAxisBasedOnEffectorRotation(TArray<FFBIKLinkData> & InOutLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors)
```

AST · строки 82–104

```
85 Цикл — for (int32 LinkIndex = 0; LinkIndex < InOutLinkData.Num(); ++LinkIndex)
87   Цикл — for (auto Iter = InEndEffectors.CreateConstIterator(); Iter; ++Iter)
89     Объявляет — const int32 EffectorLinkIndex = Iter.Key();
90     Объявляет — const FFBIKEffectorTarget& Data = Iter.Value();
93     Если (Data.LinkChain.Contains(LinkIndex))
95       Объявляет — FQuat ToTarget = InOutLinkData[EffectorLinkIndex].GetTransform().GetRotation().Inverse() * Data.Rotation;
97       Объявляет — FMotionBase MotionBase(FBIKUtil::GetScaledRotationAxis(ToTarget));
98       Вызывает MotionBase.SetAngularStiffness(0.f)
99       Вызывает MotionBase.SetLinearStiffness(1.f)
100       Вызывает InOutLinkData[LinkIndex].AddMotionBase(MotionBase)
```

<a id="sym-245119"></a>

## FJacobianSolverBase::FJacobianSolverBase

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 110 · function

```
FJacobianSolverBase::FJacobianSolverBase()
```

AST · строки 110–115

```
112 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/FBIK"))
113 Записывает в OnCalculatePartialDerivativesDelegate значение FCalculatePartialDerivativesDelegate::CreateRaw(this, &FJacobianSolverBase::ComputePartialDerivative)
114 Записывает в OnCalculateTargetVectorDelegate значение FCalculateTargetVectorDelegate::CreateRaw(this, &FJacobianSolverBase::ComputeTargetVector)
```

<a id="sym-245120"></a>

## FJacobianSolverBase::ClampMag

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 118 · function

```
FVector FJacobianSolverBase::ClampMag(const FVector & ToTargetVector,float Length) const
```

AST · строки 118–128

```
120 Объявляет — float MaxLength = Length;
121 Если (ToTargetVector.SizeSquared() > MaxLength * MaxLength)
123   Объявляет — FVector ToTargetNorm = ToTargetVector.GetUnsafeNormal();
124   Возвращает ToTargetNorm * MaxLength
127 Возвращает ToTargetVector
```

<a id="sym-245121"></a>

## FJacobianSolverBase::ComputePartialDerivative

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 131 · function

```
FVector FJacobianSolverBase::ComputePartialDerivative(const FFBIKLinkData & InLinkData,bool bPositionChange,int32 LinkComponentIdx,const FFBIKLinkData & InEffectorLinkData,bool bPositionTarget,const FSolverParameter & InSolverParameter)
```

AST · строки 131–166

```
133 Если (bPositionChange)
135   Если (bPositionTarget)
138     Объявляет — float Strength = InLinkData.GetLinearMotionStrength() * InLinkData.GetMotionBase(LinkComponentIdx).GetLinearMotionScale();
139     Возвращает InLinkData.GetRotationAxis(LinkComponentIdx) * Strength
141   Иначе
145     Возвращает FVector::ZeroVector
148 Иначе
151   Объявляет — FVector RotationAxis = InLinkData.GetRotationAxis(LinkComponentIdx);
152   Если (bPositionTarget)
155     Объявляет — float Strength = InLinkData.GetAngularMotionStrength() * InLinkData.GetMotionBase(LinkComponentIdx).GetAngularMotionScale();
156     Возвращает JacobianIK::ComputePositionalPartialDerivative(InLinkData, InEffectorLinkData, RotationAxis) * Strength
158   Иначе
161     Объявляет — float Strength = InLinkData.GetAngularMotionStrength() * InLinkData.GetMotionBase(LinkComponentIdx).GetAngularMotionScale();
163     Возвращает RotationAxis * Strength
```

<a id="sym-245122"></a>

## FJacobianSolverBase::ComputeTargetVector

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 168 · function

```
FVector FJacobianSolverBase::ComputeTargetVector(const FFBIKLinkData & InEffectorLink,const FFBIKEffectorTarget & InEffectorTarget,bool bPositionTarget,const FSolverParameter & SolverParam)
```

AST · строки 168–188

```
170 Если (bPositionTarget)
172   Объявляет — FVector ToTarget = (InEffectorTarget.Position - InEffectorLink.GetTransform().GetLocation()) /** InEffectorTarget.LinearMotionStrength*/;
174   Если (SolverParam.bClampToTarget)
176     Записывает в ToTarget значение ClampMag(ToTarget, InEffectorTarget.GetCurrentLength()/** (1.f- NormalizedIterationProgress)*/)
179   Возвращает ToTarget
181 Иначе
183   Объявляет — FQuat ToTarget = InEffectorTarget.Rotation * InEffectorLink.GetTransform().GetRotation().Inverse();
184   Объявляет — FVector ToTargetVector = FBIKUtil::GetScaledRotationAxis(ToTarget);
186   Возвращает ToTargetVector
```

<a id="sym-245123"></a>

## FJacobianSolverBase::DidConverge

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 190 · function

```
bool FJacobianSolverBase::DidConverge(const TArray<FFBIKLinkData> & InLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors,float Tolerance,int32 Count) const
```

AST · строки 190–232

```
193 Объявляет — bool bConvergedAll = true;
194 Цикл — for (auto Iter = InEndEffectors.CreateConstIterator(); Iter; ++Iter)
196   Объявляет — const int32 Index = Iter.Key();
197   Объявляет — const FFBIKEffectorTarget& EffectorTarget = Iter.Value();
198   Если (EffectorTarget.bPositionEnabled)
200     Объявляет — FVector DiffVector = EffectorTarget.Position - InLinkData[Index].GetTransform().GetLocation();
201     Объявляет — float Distance = DiffVector.Size();
202     Объявляет — float ConvergeDistance = EffectorTarget.InitialPositionDistance * FMath::Clamp<float>(1.f - EffectorTarget.ConvergeScale, 0.f, 1.f);
203     Если (FMath::Abs(Distance - ConvergeDistance) > Tolerance)
205       Записывает в bConvergedAll значение false
206       Вызывает UE_LOGF(LogIKSolver, Log, "Converge Location Test - Iteration Count : %d, LinkIndex : %d, Current Distance of %0.5f", Count, Index, Distance)
208       Выходит из ближайшего цикла или switch — break;
213   Если (EffectorTarget.bRotationEnabled)
215     Объявляет — const FQuat Target = EffectorTarget.Rotation;
216     Объявляет — const FQuat Effector = InLinkData[Index].GetTransform().GetRotation();
217     Объявляет — FVector DiffVector = FBIKUtil::GetScaledRotationAxis(Target) - FBIKUtil::GetScaledRotationAxis(Effector);
218     Объявляет — float Distance = DiffVector.Size();
220     Если (FMath::Abs(Distance) > 0.1f)
222       Записывает в bConvergedAll значение false
223       Вызывает UE_LOGF(LogIKSolver, Log, "Converge Rotation Test - Count : %d, LinkIndex : %d, Current Distance of %0.5f", Count, Index, Distance)
225       Выходит из ближайшего цикла или switch — break;
231 Возвращает bConvergedAll
```

<a id="sym-245124"></a>

## FJacobianSolverBase::GetDeltaRotation

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 234 · function

```
FQuat FJacobianSolverBase::GetDeltaRotation(const FFBIKLinkData & LinkData,int32 & OutPartialDerivativesIndex) const
```

AST · строки 234–248

```
236 Объявляет — FQuat Result = FQuat::Identity;
238 Цикл — for (int32 BaseIndex = 0; BaseIndex < LinkData.GetNumMotionBases(); ++BaseIndex)
240   Объявляет — const FMotionBase& MotionBase = LinkData.GetMotionBase(BaseIndex);
241   Если (MotionBase.IsAngularMotionAllowed())
243     Записывает в Result значение Result * FQuat(LinkData.GetRotationAxis(BaseIndex), AnglePartialDerivatives(OutPartialDerivativesIndex++, 0) * MotionBase.GetAngularMotionScale())
247 Возвращает Result
```

<a id="sym-245125"></a>

## FJacobianSolverBase::GetDeltaPosition

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 250 · function

```
FVector FJacobianSolverBase::GetDeltaPosition(const FFBIKLinkData & LinkData,int32 & OutPartialDerivativesIndex) const
```

AST · строки 250–264

```
252 Объявляет — FVector Result = FVector::ZeroVector;
254 Цикл — for (int32 BaseIndex = 0; BaseIndex < LinkData.GetNumMotionBases(); ++BaseIndex)
256   Объявляет — const FMotionBase& MotionBase = LinkData.GetMotionBase(BaseIndex);
257   Если (MotionBase.IsLinearMotionAllowed())
259     Записывает в Result значение Result + LinkData.GetRotationAxis(BaseIndex) * AnglePartialDerivatives(OutPartialDerivativesIndex++, 0) * MotionBase.GetLinearMotionScale()
263 Возвращает Result
```

<a id="sym-245126"></a>

## FJacobianSolverBase::RunJacobianIK

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 266 · function

```
bool FJacobianSolverBase::RunJacobianIK(TArray<FFBIKLinkData> & InOutLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors,const FSolverParameter & InSolverParameter,float NormalizedIterationProgress)
```

AST · строки 266–306

```
270 Цикл — for (int32 Index = 0; Index < InOutLinkData.Num(); ++Index)
272   Вызывает InOutLinkData[Index].SavePreviousTransform()
275 Вызывает PreSolve(InOutLinkData, InEndEffectors)
278 Если (CreateJacobianMatrix(InOutLinkData, InEndEffectors, JacobianMatrix, OnCalculatePartialDerivativesDelegate, InSolverParameter))
281   Объявляет — bool bSuccess = false;
283   Если (InSolverParameter.JacobianSolver == EJacobianSolver::JacobianTranspose)
285     Записывает в bSuccess значение CreateAnglePartialDerivativesUsingJT(InOutLinkData, InEndEffectors, JacobianMatrix, AnglePartialDerivatives, OnCalculateTargetVectorDelegate, InSolverParameter)
290   Иначе
292     Записывает в bSuccess значение CreateAnglePartialDerivativesUsingJPIDLS(InOutLinkData, InEndEffectors, JacobianMatrix, AnglePartialDerivatives, OnCalculateTargetVectorDelegate, InSolverParameter)
298   Если (bSuccess)
300     Вызывает UpdateLinkData(InOutLinkData, AnglePartialDerivatives)
301     Возвращает true
305 Возвращает false
```

<a id="sym-245127"></a>

## FJacobianSolverBase::UpdateLinkData

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 308 · function

```
void FJacobianSolverBase::UpdateLinkData(TArray<FFBIKLinkData> & InOutLinkData,const Eigen::MatrixXf & InAnglePartialDerivatives) const
```

AST · строки 308–375

```
311 Объявляет — TArray<FTransform> LocalTransforms;
312 Вызывает LocalTransforms.SetNum(InOutLinkData.Num())
314 Цикл — for (int32 LinkIndex = 0; LinkIndex < InOutLinkData.Num(); ++LinkIndex)
317   Объявляет — const int32 ParentIndex = InOutLinkData[LinkIndex].ParentLinkIndex;
318   Если (ParentIndex != INDEX_NONE)
320     Записывает в LocalTransforms[LinkIndex] значение InOutLinkData[LinkIndex].GetTransform().GetRelativeTransform(InOutLinkData[ParentIndex].GetTransform())
322   Иначе
324     Записывает в LocalTransforms[LinkIndex] значение InOutLinkData[LinkIndex].GetTransform()
327   Вызывает LocalTransforms[LinkIndex].NormalizeRotation()
331 Объявляет — int32 PartialDerivatiesOffset = 0;
332 Цикл — for (int32 LinkIndex = 0; LinkIndex < InOutLinkData.Num(); ++LinkIndex)
334   Объявляет — FFBIKLinkData& LinkData = InOutLinkData[LinkIndex];
335   Объявляет — FTransform LinkTransform = InOutLinkData[LinkIndex].GetTransform();
341   Объявляет — FVector NewPosition = GetDeltaPosition(InOutLinkData[LinkIndex], PartialDerivatiesOffset);
342   Объявляет — FVector TargetPosition = NewPosition + LinkTransform.GetLocation();
343   Вызывает LinkTransform.SetLocation(TargetPosition)
350   Объявляет — FQuat NewRotation = GetDeltaRotation(InOutLinkData[LinkIndex], PartialDerivatiesOffset);
351   Объявляет — FQuat TargetRotation = NewRotation * LinkTransform.GetRotation();
352   Вызывает LinkTransform.SetRotation(TargetRotation)
353   Вызывает LinkTransform.NormalizeRotation()
356   Вызывает LinkData.SetTransform(LinkTransform)
359   Цикл — for (int32 ChildIndex = LinkIndex + 1; ChildIndex < InOutLinkData.Num(); ++ChildIndex)
361     Объявляет — const int32 ParentIndex = InOutLinkData[ChildIndex].ParentLinkIndex;
362     Вызывает ensure(ParentIndex != INDEX_NONE)
363     Вызывает InOutLinkData[ChildIndex].SetTransform(LocalTransforms[ChildIndex] * InOutLinkData[ParentIndex].GetTransform())
367 Вызывает ensure(PartialDerivatiesOffset == InAnglePartialDerivatives.rows())
374 Вызывает OnPostProcessDelegateForIteration.ExecuteIfBound(InOutLinkData)
```

<a id="sym-245128"></a>

## FJacobianSolverBase::SolveJacobianIK

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 377 · function

```
bool FJacobianSolverBase::SolveJacobianIK(TArray<FFBIKLinkData> & InOutLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors,const FSolverParameter & InSolverParameter,int32 IterationCount,float Tolerance,TArray<FJacobianDebugData> * DebugData)
```

AST · строки 377–439

```
382 Объявляет — TMap<int32, FFBIKEffectorTarget> EndEffectors = InEndEffectors;
384 Вызывает InitializeSolver(InOutLinkData, EndEffectors)
387 Если (InSolverParameter.bUpdateClampMagnitude)
390   Цикл — for (auto Iter = EndEffectors.CreateIterator(); Iter; ++Iter)
392     Объявляет — FFBIKEffectorTarget& Data = Iter.Value();
395     Записывает в Data.AdjustedLength значение Data.ChainLength * 10.f
400 Цикл — for (int32 Count = 0; Count < IterationCount; ++Count)
403   Объявляет — float NormalizedIterationProgress = (float)Count / (float)IterationCount;
404   Если (RunJacobianIK(InOutLinkData, EndEffectors, InSolverParameter, NormalizedIterationProgress))
406     Если (DebugData)
408       Объявляет — int32 DebugDataIndex = DebugData->AddZeroed();
409       Записывает в (*DebugData)[DebugDataIndex].LinkData значение InOutLinkData
411       Вызывает (*DebugData)[DebugDataIndex].TargetVectorSources.Reset()
412       Вызывает (*DebugData)[DebugDataIndex].TargetVectors.Reset()
413       Цикл — for (auto Iter = EndEffectors.CreateConstIterator(); Iter; ++Iter)
415         Объявляет — const FFBIKEffectorTarget& EffectorTarget = Iter.Value();
416         Если (EffectorTarget.bPositionEnabled)
418           Объявляет — const FFBIKLinkData& EffectorLink = InOutLinkData[Iter.Key()];
420           Вызывает (*DebugData)[DebugDataIndex].TargetVectorSources.Add(EffectorLink.GetPreviousTransform())
421           Вызывает (*DebugData)[DebugDataIndex].TargetVectors.Add(ComputeTargetVector(EffectorLink, EffectorTarget, true, InSolverParameter))
426     Если (DidConverge(InOutLinkData, EndEffectors, Tolerance, Count))
428       Возвращает true
431     Если (InSolverParameter.bUpdateClampMagnitude)
433       Вызывает UpdateClampMag(InOutLinkData, EndEffectors)
438 Возвращает false
```

<a id="sym-245129"></a>

## FJacobianSolverBase::UpdateClampMag

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 442 · function

```
void FJacobianSolverBase::UpdateClampMag(const TArray<FFBIKLinkData> & InLinkData,TMap<int32,FFBIKEffectorTarget> & InEndEffectors) const
```

AST · строки 442–466

```
445 Цикл — for (auto Iter = InEndEffectors.CreateIterator(); Iter; ++Iter)
447   Объявляет — const int32 Index = Iter.Key();
448   Объявляет — FFBIKEffectorTarget& EffectorTarget = Iter.Value();
449   Если (EffectorTarget.bPositionEnabled)
451     Объявляет — const FVector& SourceLocation = InLinkData[Index].GetPreviousTransform().GetLocation();
452     Объявляет — const FVector& NewLocation = InLinkData[Index].GetTransform().GetLocation();
453     Объявляет — float PreviousDistanceToEffector = (EffectorTarget.Position - SourceLocation).Size();
454     Объявляет — float NewDistanceToEffector = (EffectorTarget.Position - NewLocation).Size();
461     Объявляет — float DeltaMovement = (NewLocation - SourceLocation).Size();
462     Записывает в EffectorTarget.AdjustedLength значение DeltaMovement
```

<a id="sym-245130"></a>

## FJacobianSolver_PositionTarget_3DOF::FJacobianSolver_PositionTarget_3DOF

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 473 · function

```
FJacobianSolver_PositionTarget_3DOF::FJacobianSolver_PositionTarget_3DOF()
```

AST · строки 473–475

```
474 Инициализирует — : FJacobianSolverBase()
475 Пустое тело функции.
```

<a id="sym-245131"></a>

## FJacobianSolver_PositionTarget_3DOF::InitializeSolver

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 477 · function

```
void FJacobianSolver_PositionTarget_3DOF::InitializeSolver(TArray<FFBIKLinkData> & InOutLinkData,TMap<int32,FFBIKEffectorTarget> & InOutEndEffectors) const
```

AST · строки 477–496

```
481 Цикл — for (int32 Index = 0; Index < InOutLinkData.Num(); ++Index)
484   Вызывает InOutLinkData[Index].ResetMotionBases()
485   Вызывает InOutLinkData[Index].AddMotionBase(FMotionBase(FVector::ForwardVector))
486   Вызывает InOutLinkData[Index].AddMotionBase(FMotionBase(FVector::RightVector))
487   Вызывает InOutLinkData[Index].AddMotionBase(FMotionBase(FVector::UpVector))
490 Цикл — for (auto Iter = InOutEndEffectors.CreateIterator(); Iter; ++Iter)
492   Объявляет — FFBIKEffectorTarget& Target = Iter.Value();
493   Записывает в Target.bPositionEnabled значение true
494   Записывает в Target.bRotationEnabled значение false
```

<a id="sym-245132"></a>

## FJacobianSolver_PositionTarget_Quat::FJacobianSolver_PositionTarget_Quat

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 503 · function

```
FJacobianSolver_PositionTarget_Quat::FJacobianSolver_PositionTarget_Quat()
```

AST · строки 503–507

```
504 Инициализирует — : FJacobianSolverBase()
505 Пустое тело функции.
```

<a id="sym-245133"></a>

## FJacobianSolver_PositionTarget_Quat::InitializeSolver

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 509 · function

```
void FJacobianSolver_PositionTarget_Quat::InitializeSolver(TArray<FFBIKLinkData> & InOutLinkData,TMap<int32,FFBIKEffectorTarget> & InOutEndEffectors) const
```

AST · строки 509–517

```
511 Цикл — for (auto Iter = InOutEndEffectors.CreateIterator(); Iter; ++Iter)
513   Объявляет — FFBIKEffectorTarget& Target = Iter.Value();
514   Записывает в Target.bPositionEnabled значение true
515   Записывает в Target.bRotationEnabled значение false
```

<a id="sym-245134"></a>

## FJacobianSolver_PositionTarget_Quat::PreSolve

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 519 · function

```
void FJacobianSolver_PositionTarget_Quat::PreSolve(TArray<FFBIKLinkData> & InOutLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors) const
```

AST · строки 519–527

```
521 Цикл — for (int32 LinkIndex = 0; LinkIndex < InOutLinkData.Num(); ++LinkIndex)
523   Вызывает InOutLinkData[LinkIndex].ResetMotionBases()
526 Вызывает CalculateRotationAxisBasedOnEffectorPosition(InOutLinkData, InEndEffectors)
```

<a id="sym-245135"></a>

## FJacobianSolver_RotationTarget_Quat::FJacobianSolver_RotationTarget_Quat

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 535 · function

```
FJacobianSolver_RotationTarget_Quat::FJacobianSolver_RotationTarget_Quat()
```

AST · строки 535–538

```
536 Инициализирует — : FJacobianSolverBase()
537 Пустое тело функции.
```

<a id="sym-245136"></a>

## FJacobianSolver_RotationTarget_Quat::InitializeSolver

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 540 · function

```
void FJacobianSolver_RotationTarget_Quat::InitializeSolver(TArray<FFBIKLinkData> & InOutLinkData,TMap<int32,FFBIKEffectorTarget> & InOutEndEffectors) const
```

AST · строки 540–550

```
542 Вызывает FJacobianSolverBase::InitializeSolver(InOutLinkData, InOutEndEffectors)
544 Цикл — for (auto Iter = InOutEndEffectors.CreateIterator(); Iter; ++Iter)
546   Объявляет — FFBIKEffectorTarget& Target = Iter.Value();
547   Записывает в Target.bPositionEnabled значение false
548   Записывает в Target.bRotationEnabled значение true
```

<a id="sym-245137"></a>

## FJacobianSolver_RotationTarget_Quat::PreSolve

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 552 · function

```
void FJacobianSolver_RotationTarget_Quat::PreSolve(TArray<FFBIKLinkData> & InOutLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors) const
```

AST · строки 552–560

```
554 Цикл — for (int32 LinkIndex = 0; LinkIndex < InOutLinkData.Num(); ++LinkIndex)
556   Вызывает InOutLinkData[LinkIndex].ResetMotionBases()
559 Вызывает CalculateRotationAxisBasedOnEffectorRotation(InOutLinkData, InEndEffectors)
```

<a id="sym-245138"></a>

## FJacobianSolver_RotationTarget_3DOF::FJacobianSolver_RotationTarget_3DOF

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 568 · function

```
FJacobianSolver_RotationTarget_3DOF::FJacobianSolver_RotationTarget_3DOF()
```

AST · строки 568–571

```
569 Инициализирует — : FJacobianSolver_PositionTarget_3DOF()
570 Пустое тело функции.
```

<a id="sym-245139"></a>

## FJacobianSolver_RotationTarget_3DOF::InitializeSolver

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 573 · function

```
void FJacobianSolver_RotationTarget_3DOF::InitializeSolver(TArray<FFBIKLinkData> & InOutLinkData,TMap<int32,FFBIKEffectorTarget> & InOutEndEffectors) const
```

AST · строки 573–583

```
575 Вызывает FJacobianSolver_PositionTarget_3DOF::InitializeSolver(InOutLinkData, InOutEndEffectors)
577 Цикл — for (auto Iter = InOutEndEffectors.CreateIterator(); Iter; ++Iter)
579   Объявляет — FFBIKEffectorTarget& Target = Iter.Value();
580   Записывает в Target.bPositionEnabled значение false
581   Записывает в Target.bRotationEnabled значение true
```

<a id="sym-245140"></a>

## FJacobianSolver_PositionRotationTarget_3DOF::FJacobianSolver_PositionRotationTarget_3DOF

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 591 · function

```
FJacobianSolver_PositionRotationTarget_3DOF::FJacobianSolver_PositionRotationTarget_3DOF()
```

AST · строки 591–594

```
592 Инициализирует — : FJacobianSolver_PositionTarget_3DOF()
593 Пустое тело функции.
```

<a id="sym-245141"></a>

## FJacobianSolver_PositionRotationTarget_3DOF::InitializeSolver

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 596 · function

```
void FJacobianSolver_PositionRotationTarget_3DOF::InitializeSolver(TArray<FFBIKLinkData> & InOutLinkData,TMap<int32,FFBIKEffectorTarget> & InOutEndEffectors) const
```

AST · строки 596–606

```
598 Вызывает FJacobianSolver_PositionTarget_3DOF::InitializeSolver(InOutLinkData, InOutEndEffectors)
600 Цикл — for (auto Iter = InOutEndEffectors.CreateIterator(); Iter; ++Iter)
602   Объявляет — FFBIKEffectorTarget& Target = Iter.Value();
603   Записывает в Target.bPositionEnabled значение true
604   Записывает в Target.bRotationEnabled значение true
```

<a id="sym-245142"></a>

## FJacobianSolver_PositionRotationTarget_Quat::FJacobianSolver_PositionRotationTarget_Quat

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 615 · function

```
FJacobianSolver_PositionRotationTarget_Quat::FJacobianSolver_PositionRotationTarget_Quat()
```

AST · строки 615–618

```
616 Инициализирует — : FJacobianSolver_PositionTarget_Quat()
617 Пустое тело функции.
```

<a id="sym-245143"></a>

## FJacobianSolver_PositionRotationTarget_Quat::InitializeSolver

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 620 · function

```
void FJacobianSolver_PositionRotationTarget_Quat::InitializeSolver(TArray<FFBIKLinkData> & InOutLinkData,TMap<int32,FFBIKEffectorTarget> & InOutEndEffectors) const
```

AST · строки 620–628

```
622 Цикл — for (auto Iter = InOutEndEffectors.CreateIterator(); Iter; ++Iter)
624   Объявляет — FFBIKEffectorTarget& Target = Iter.Value();
625   Записывает в Target.bPositionEnabled значение true
626   Записывает в Target.bRotationEnabled значение true
```

<a id="sym-245144"></a>

## FJacobianSolver_PositionRotationTarget_Quat::PreSolve

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 630 · function

```
void FJacobianSolver_PositionRotationTarget_Quat::PreSolve(TArray<FFBIKLinkData> & InOutLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors) const
```

AST · строки 630–639

```
632 Цикл — for (int32 LinkIndex = 0; LinkIndex < InOutLinkData.Num(); ++LinkIndex)
634   Вызывает InOutLinkData[LinkIndex].ResetMotionBases()
637 Вызывает CalculateRotationAxisBasedOnEffectorPosition(InOutLinkData, InEndEffectors)
638 Вызывает CalculateRotationAxisBasedOnEffectorRotation(InOutLinkData, InEndEffectors)
```

<a id="sym-245145"></a>

## FJacobianSolver_PositionTarget_3DOF_Translation::FJacobianSolver_PositionTarget_3DOF_Translation

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 647 · function

```
FJacobianSolver_PositionTarget_3DOF_Translation::FJacobianSolver_PositionTarget_3DOF_Translation()
```

AST · строки 647–650

```
648 Инициализирует — : FJacobianSolver_PositionTarget_3DOF()
649 Пустое тело функции.
```

<a id="sym-245146"></a>

## FJacobianSolver_PositionTarget_3DOF_Translation::InitializeSolver

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 652 · function

```
void FJacobianSolver_PositionTarget_3DOF_Translation::InitializeSolver(TArray<FFBIKLinkData> & InOutLinkData,TMap<int32,FFBIKEffectorTarget> & InOutEndEffectors) const
```

AST · строки 652–674

```
654 Вызывает FJacobianSolver_PositionTarget_3DOF::InitializeSolver(InOutLinkData, InOutEndEffectors)
656 Цикл — for (auto Iter = InOutEndEffectors.CreateIterator(); Iter; ++Iter)
658   Объявляет — FFBIKEffectorTarget& Target = Iter.Value();
659   Записывает в Target.bPositionEnabled значение true
660   Записывает в Target.bRotationEnabled значение false
663 Перебор — for (FFBIKLinkData& LinkData : InOutLinkData)
665   Цикл — for (int32 BaseIdx = 0; BaseIdx < LinkData.GetNumMotionBases(); ++BaseIdx)
668     Объявляет — FMotionBase& MotionBase = LinkData.GetMotionBase(BaseIdx);
669     Вызывает MotionBase.SetLinearStiffness(0.f)
670     Вызывает MotionBase.SetAngularStiffness(1.f)
```

<a id="sym-245147"></a>

## FJacobianSolver_PositionRotationTarget_LocalFrame::FJacobianSolver_PositionRotationTarget_LocalFrame

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 682 · function

```
FJacobianSolver_PositionRotationTarget_LocalFrame::FJacobianSolver_PositionRotationTarget_LocalFrame()
```

AST · строки 682–685

```
683 Инициализирует — : FJacobianSolverBase()
684 Пустое тело функции.
```

<a id="sym-245148"></a>

## FJacobianSolver_PositionRotationTarget_LocalFrame::InitializeSolver

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 687 · function

```
void FJacobianSolver_PositionRotationTarget_LocalFrame::InitializeSolver(TArray<FFBIKLinkData> & InOutLinkData,TMap<int32,FFBIKEffectorTarget> & InOutEndEffectors) const
```

AST · строки 687–706

```
700 Цикл — for (auto Iter = InOutEndEffectors.CreateIterator(); Iter; ++Iter)
702   Объявляет — FFBIKEffectorTarget& Target = Iter.Value();
703   Записывает в Target.bPositionEnabled значение true
704   Записывает в Target.bRotationEnabled значение true
```

<a id="sym-245149"></a>

## FJacobianSolver_PositionRotationTarget_LocalFrame::PreSolve

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/JacobianSolver.cpp, строка 708 · function

```
void FJacobianSolver_PositionRotationTarget_LocalFrame::PreSolve(TArray<FFBIKLinkData> & InOutLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors) const
```

AST · строки 708–745

```
711 Цикл — for (int32 Index = 0; Index < InOutLinkData.Num(); ++Index)
714   Объявляет — const FQuat& LocalFrame = InOutLinkData[Index].LocalFrame;
716   Объявляет — FQuat CurrentFrame;
718   Если (InOutLinkData[Index].ParentLinkIndex != INDEX_NONE)
720     Записывает в CurrentFrame значение InOutLinkData[InOutLinkData[Index].ParentLinkIndex].GetTransform().GetRotation() * LocalFrame
722   Иначе
724     Записывает в CurrentFrame значение LocalFrame
728   Если (InOutLinkData[Index].GetNumMotionBases() == 3)
730     Записывает в InOutLinkData[Index].GetMotionBase(0).BaseAxis значение CurrentFrame.RotateVector(FVector::ForwardVector)
731     Записывает в InOutLinkData[Index].GetMotionBase(1).BaseAxis значение CurrentFrame.RotateVector(FVector::RightVector)
732     Записывает в InOutLinkData[Index].GetMotionBase(2).BaseAxis значение CurrentFrame.RotateVector(FVector::UpVector)
734   Иначе
736     Вызывает ensure(InOutLinkData[Index].GetNumMotionBases() == 0)
739     Вызывает InOutLinkData[Index].ResetMotionBases()
740     Вызывает InOutLinkData[Index].AddMotionBase(FMotionBase(CurrentFrame.RotateVector(FVector::ForwardVector)))
741     Вызывает InOutLinkData[Index].AddMotionBase(FMotionBase(CurrentFrame.RotateVector(FVector::RightVector)))
742     Вызывает InOutLinkData[Index].AddMotionBase(FMotionBase(CurrentFrame.RotateVector(FVector::UpVector)))
```

<a id="sym-245150"></a>

## EnsureToAddBoneToLinkData

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/RigUnit_FullbodyIK.cpp, строка 19 · function

```
float EnsureToAddBoneToLinkData(URigHierarchy * Hierarchy,const FRigElementKey & CurrentItem,TArray<FFBIKLinkData> & LinkData,TMap<FRigElementKey,int32> & HierarchyToLinkDataMap,TMap<int32,FRigElementKey> & LinkDataToHierarchyIndices)
```

AST · строки 19–60

```
22 Объявляет — float ChainLength = 0;
25 Объявляет — int32* FoundLinkIndex = HierarchyToLinkDataMap.Find(CurrentItem);
26 Если (!FoundLinkIndex)
28   Объявляет — int32 NewLinkIndex = LinkData.AddDefaulted();
29   Объявляет — FFBIKLinkData& NewLink = LinkData[NewLinkIndex];
32   Объявляет — FRigElementKey ParentItem = Hierarchy->GetFirstParent(CurrentItem);
34   Объявляет — const int32 CurrentItemIndex = Hierarchy->GetIndex(CurrentItem);
35   Объявляет — const int32 ParentItemIndex = Hierarchy->GetIndex(ParentItem);
37   Записывает в FoundLinkIndex значение HierarchyToLinkDataMap.Find(ParentItem)
38   Записывает в NewLink.ParentLinkIndex значение (FoundLinkIndex) ? *FoundLinkIndex : INDEX_NONE
39   Вызывает NewLink.SetTransform(Hierarchy->GetGlobalTransform(CurrentItem))
41   Если (ParentItem.IsValid())
43     Объявляет — FVector DiffLocation = Hierarchy->GetInitialGlobalTransform(CurrentItemIndex).GetLocation() - Hierarchy->GetInitialGlobalTransform(ParentItemIndex).GetLocation();
45     Записывает в NewLink.Length значение DiffLocation.Size()
49   Вызывает HierarchyToLinkDataMap.Add(CurrentItem, NewLinkIndex)
50   Вызывает LinkDataToHierarchyIndices.Add(NewLinkIndex, CurrentItem)
52   Записывает в ChainLength значение NewLink.Length
54 Иначе
56   Записывает в ChainLength значение LinkData[*FoundLinkIndex].Length
59 Возвращает ChainLength
```

<a id="sym-245151"></a>

## AddToEffectorTarget

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/RigUnit_FullbodyIK.cpp, строка 62 · function

```
void AddToEffectorTarget(int32 EffectorIndex,const FRigElementKey & Effector,TMap<int32,FFBIKEffectorTarget> & EffectorTargets,const TMap<FRigElementKey,int32> & HierarchyToLinkDataMap,TArray<int32> & EffectorLinkIndices,float ChainLength,const TArray<FRigElementKey> & ChainIndices,int32 PositionDepth,int32 RotationDepth)
```

AST · строки 62–84

```
65 Объявляет — const int32* EffectorLinkIndexID = HierarchyToLinkDataMap.Find(Effector);
66 Вызывает check(EffectorLinkIndexID)
67 Записывает в EffectorLinkIndices[EffectorIndex] значение *EffectorLinkIndexID
69 Объявляет — FFBIKEffectorTarget& EffectorTarget = EffectorTargets.FindOrAdd(*EffectorLinkIndexID);
70 Записывает в EffectorTarget.ChainLength значение ChainLength
73 Объявляет — const int32 MaxNum = FMath::Max(PositionDepth, RotationDepth);
74 Если (ensure(MaxNum <= ChainIndices.Num()))
76   Вызывает EffectorTarget.LinkChain.Reset(MaxNum)
77   Цикл — for (int32 Index = 0; Index< MaxNum; ++Index)
79     Объявляет — const FRigElementKey& Bone = ChainIndices[Index];
80     Объявляет — const int32* LinkIndexID = HierarchyToLinkDataMap.Find(Bone);
81     Вызывает EffectorTarget.LinkChain.Add(*LinkIndexID)
```

<a id="sym-245152"></a>

## AddEffectors

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/RigUnit_FullbodyIK.cpp, строка 86 · function

```
void AddEffectors(URigHierarchy * Hierarchy,const FRigElementKey & Root,const TArrayView<const FFBIKEndEffector> & Effectors,TArray<FFBIKLinkData> & LinkData,TMap<int32,FFBIKEffectorTarget> & EffectorTargets,TArray<int32> & EffectorLinkIndices,TMap<int32,FRigElementKey> & LinkDataToHierarchyIndices,TMap<FRigElementKey,int32> & HierarchyToLinkDataMap,const FSolverInput & SolverProperty)
```

AST · строки 86–177

```
90 Вызывает EffectorLinkIndices.SetNum(Effectors.Num())
92 Цикл — for (int32 Index = 0; Index < Effectors.Num(); ++Index)
95   Записывает в EffectorLinkIndices[Index] значение INDEX_NONE
97   Объявляет — const FRigElementKey& Item = Effectors[Index].Item;
98   Если (!Item.IsValid())
100     Переходит к следующей итерации — continue;
104   Если (Item.Type != ERigElementType::Bone)
106     Переходит к следующей итерации — continue;
109   Объявляет — const FFBIKEndEffector& CurrentEffector = Effectors[Index];
111   Объявляет — TArray<FRigElementKey> ChainIndices;
113   Если (FBIKUtil::GetBoneChain(Hierarchy, Root, Item, ChainIndices))
115     Объявляет — auto CalculateStrength = [&](int32 InBoneChainDepth, const int32 MaxDepth, float CurrentStrength, float MinStrength) -> float { const float Range = FMath::Max(CurrentStrength - MinStrength, 0.f); const float ApplicationStrength = (float)(1.f - (float)InBoneChainDepth / (float)MaxDepth) * Range; return ApplicationStrength + MinStrength; //return FMath::Clamp(ApplicationStrength + MinStrength, MinStrength, CurrentStrength); };
123     Объявляет — auto UpdateMotionStrength = [&](int32 InBoneChainDepth, const int32 MaxPositionDepth, const int32 MaxRotationDepth, FFBIKLinkData& InOutNewLink) { // add motion scales float LinearMotionStrength; float AngularMotionStrength; if (CurrentEffector.PositionDepth <= InBoneChainDepth) { LinearMotionStrength = 0.f; } else { LinearMotionStrength = CalculateStrength(InBoneChainDepth, MaxPositionDepth, SolverProperty.LinearMotionStrength, SolverProperty.MinLinearMotionStrength); } if (CurrentEffector.RotationDepth <= InBoneChainDepth) { AngularMotionStrength = 0.f; } else { AngularMotionStrength = CalculateStrength(InBoneChainDepth, MaxRotationDepth, SolverProperty.AngularMotionStrength, SolverProperty.MinAngularMotionStrength); } InOutNewLink.AddMotionStrength(LinearMotionStrength, AngularMotionStrength); };
153     Объявляет — const int32 PositionDepth = FMath::Min(CurrentEffector.PositionDepth, ChainIndices.Num());
154     Объявляет — const int32 RotationDepth = FMath::Min(CurrentEffector.RotationDepth, ChainIndices.Num());
156     Объявляет — float ChainLength = 0.f;
159     Цикл — for (int32 BoneChainIndex = 0; BoneChainIndex < ChainIndices.Num(); ++BoneChainIndex)
161       Объявляет — const FRigElementKey& CurrentItem = ChainIndices[BoneChainIndex];
162       Обновляет ChainLength операцией += с EnsureToAddBoneToLinkData(Hierarchy, CurrentItem, LinkData, HierarchyToLinkDataMap, LinkDataToHierarchyIndices)
165       Объявляет — const int32 ChainDepth = ChainIndices.Num() - BoneChainIndex;
166       Объявляет — int32* FoundLinkIndex = HierarchyToLinkDataMap.Find(CurrentItem);
169       Вызывает check(FoundLinkIndex)
170       Вызывает UpdateMotionStrength(ChainDepth, PositionDepth, RotationDepth, LinkData[*FoundLinkIndex])
174     Вызывает AddToEffectorTarget(Index, Item, EffectorTargets, HierarchyToLinkDataMap, EffectorLinkIndices, ChainLength, ChainIndices, PositionDepth, RotationDepth)
```

<a id="sym-245153"></a>

## AddEffectors::__anonb811d84c0102

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/RigUnit_FullbodyIK.cpp, строка 116 · function

```
float AddEffectors::__anonb811d84c0102(int32 InBoneChainDepth, const int32 MaxDepth, float CurrentStrength, float MinStrength)
```

Лямбда AST · строки 116–121

```
115 Захват лямбды — [&]
117 Объявляет — const float Range = FMath::Max(CurrentStrength - MinStrength, 0.f);
118 Объявляет — const float ApplicationStrength = (float)(1.f - (float)InBoneChainDepth / (float)MaxDepth) * Range;
119 Возвращает ApplicationStrength + MinStrength
```

<a id="sym-245154"></a>

## AddEffectors::__anonb811d84c0202

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/RigUnit_FullbodyIK.cpp, строка 125 · function

```
AddEffectors::__anonb811d84c0202(int32 InBoneChainDepth, const int32 MaxPositionDepth, const int32 MaxRotationDepth, FFBIKLinkData& InOutNewLink)
```

Лямбда AST · строки 125–149

```
123 Захват лямбды — [&]
127 Объявляет — float LinearMotionStrength;
128 Объявляет — float AngularMotionStrength;
130 Если (CurrentEffector.PositionDepth <= InBoneChainDepth)
132   Записывает в LinearMotionStrength значение 0.f
134 Иначе
136   Записывает в LinearMotionStrength значение CalculateStrength(InBoneChainDepth, MaxPositionDepth, SolverProperty.LinearMotionStrength, SolverProperty.MinLinearMotionStrength)
139 Если (CurrentEffector.RotationDepth <= InBoneChainDepth)
141   Записывает в AngularMotionStrength значение 0.f
143 Иначе
145   Записывает в AngularMotionStrength значение CalculateStrength(InBoneChainDepth, MaxRotationDepth, SolverProperty.AngularMotionStrength, SolverProperty.MinAngularMotionStrength)
148 Вызывает InOutNewLink.AddMotionStrength(LinearMotionStrength, AngularMotionStrength)
```

<a id="sym-245155"></a>

## FRigUnit_FullbodyIK_Execute

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/RigUnit_FullbodyIK.cpp, строка 181 · function

```
FRigUnit_FullbodyIK_Execute()
```

AST с фрагментами · строки 181–548

```
183 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
185 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
186 Если (Hierarchy == nullptr)
188   Завершает вызов без значения
192 Объявляет — TArray<FFBIKLinkData>& LinkData = WorkData.LinkData;
193 Объявляет — TMap<int32, FFBIKEffectorTarget>& EffectorTargets = WorkData.EffectorTargets;
194 Объявляет — TArray<int32>& EffectorLinkIndices = WorkData.EffectorLinkIndices;
195 Объявляет — TMap<int32, FRigElementKey>& LinkDataToHierarchyIndices = WorkData.LinkDataToHierarchyIndices;
196 Объявляет — TMap<FRigElementKey, int32>& HierarchyToLinkDataMap = WorkData.HierarchyToLinkDataMap;
197 Объявляет — TArray<ConstraintType>& InternalConstraints = WorkData.InternalConstraints;
200 Если (Root.IsValid() #if !WITH_EDITOR && LinkDataToHierarchyIndices.Num() == 0 #endif )
206   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER(TEXT("Init")) LinkData.Reset()
209   Вызывает EffectorTargets.Reset()
210   Вызывает EffectorLinkIndices.Reset()
211   Вызывает LinkDataToHierarchyIndices.Reset()
212   Вызывает HierarchyToLinkDataMap.Reset()
215   Объявляет — const TArrayView<const FFBIKEndEffector> EffectorsView(Effectors.GetData(), Effectors.Num());
216   Вызывает AddEffectors(Hierarchy, Root, EffectorsView, LinkData, EffectorTargets, EffectorLinkIndices, LinkDataToHierarchyIndices, HierarchyToLinkDataMap, SolverProperty)
219 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER(TEXT("Update"))
221 Если (LinkDataToHierarchyIndices.Num() > 0)
224   Если (Constraints.Num() > 0)
226     Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER(TEXT("Build Constraint"))
228     Объявляет — const TArrayView<const FFBIKConstraintOption> ConstraintsView(Constraints.GetData(), Constraints.Num());
229     Вызывает FBIKConstraintLib::BuildConstraints(ConstraintsView, InternalConstraints, Hierarchy, LinkData, LinkDataToHierarchyIndices, HierarchyToLinkDataMap)
235   Если (InternalConstraints.Num() > 0)
237     Вызывает WorkData.IKSolver.SetPostProcessDelegateForIteration(FPostProcessDelegateForIteration::CreateStatic(&FBIKConstraintLib::ApplyConstraint, &InternalConstraints))
239   Иначе
241     Вызывает WorkData.IKSolver.ClearPostProcessDelegateForIteration()
248   Цикл — for (int32 LinkIndex = 0; LinkIndex < LinkData.Num(); ++LinkIndex)
250     Объявляет — const FRigElementKey& Item = *LinkDataToHierarchyIndices.Find(LinkIndex);
251     Вызывает LinkData[LinkIndex].SetTransform(Hierarchy->GetGlobalTransform(Item))
254     Вызывает LinkData[LinkIndex].FinalizeForSolver()
259   Объявляет — const float LinearMotionStrength = FMath::Max(SolverProperty.LinearMotionStrength, SolverProperty.MinLinearMotionStrength);
260   Объявляет — const float AngularMotionStrength = FMath::Max(SolverProperty.AngularMotionStrength, SolverProperty.MinAngularMotionStrength);
261   Объявляет — const float LinearRange = LinearMotionStrength - SolverProperty.MinLinearMotionStrength;
262   Объявляет — const float AngularRange = AngularMotionStrength - SolverProperty.MinAngularMotionStrength;
265   Цикл — for (int32 EffectorIndex = 0; EffectorIndex < Effectors.Num(); ++EffectorIndex)
267     Объявляет — int32 EffectorLinkIndex = EffectorLinkIndices[EffectorIndex];
268     Если (EffectorLinkIndex != INDEX_NONE)
270       Объявляет — FFBIKEffectorTarget* EffectorTarget = EffectorTargets.Find(EffectorLinkIndex);
271       Если (EffectorTarget)
273         Объявляет — const FFBIKEndEffector& CurEffector = Effectors[EffectorIndex];
274         Объявляет — const FVector CurrentLinkLocation = LinkData[EffectorLinkIndex].GetTransform().GetLocation();
275         Объявляет — const FQuat CurrentLinkRotation = LinkData[EffectorLinkIndex].GetTransform().GetRotation();
276         Объявляет — const FVector& EffectorLocation = CurEffector.Position;
277         Объявляет — const FQuat& EffectorRotation = CurEffector.Rotation;
278         Записывает в EffectorTarget->Position значение FMath::Lerp(CurrentLinkLocation, EffectorLocation, CurEffector.PositionAlpha)
279         Записывает в EffectorTarget->Rotation значение FMath::Lerp(CurrentLinkRotation, EffectorRotation, CurEffector.RotationAlpha)
280         Записывает в EffectorTarget->InitialPositionDistance значение (EffectorLocation - CurrentLinkLocation).Size()
281         Записывает в EffectorTarget->InitialRotationDistance значение (FBIKUtil::GetScaledRotationAxis(EffectorRotation) - FBIKUtil::GetScaledRotationAxis(CurrentLinkRotation)).Size()
283         Объявляет — const float Pull = FMath::Clamp(CurEffector.Pull, 0.f, 1.f);
285         Объявляет — const float TargetClamp = FMath::Clamp(SolverProperty.DefaultTargetClamp, 0.f, 0.7f);
286         Объявляет — const float Scale = TargetClamp + Pull * (1.f - TargetClamp);
288         Записывает в EffectorTarget->LinearMotionStrength значение LinearRange * Scale + SolverProperty.MinLinearMotionStrength
289         Записывает в EffectorTarget->AngularMotionStrength значение AngularRange * Scale + SolverProperty.MinAngularMotionStrength
290         Записывает в EffectorTarget->ConvergeScale значение Scale
291         Записывает в EffectorTarget->TargetClampScale значение Scale
293         Записывает в EffectorTarget->bPositionEnabled значение true
294         Записывает в EffectorTarget->bRotationEnabled значение true
299   Объявляет — TArray<FJacobianDebugData>& DebugData = WorkData.DebugData;
300   Вызывает DebugData.Reset()
302   Объявляет — const bool bDebugEnabled = DebugOption.bDrawDebugHierarchy || DebugOption.bDrawDebugEffector || DebugOption.bDrawDebugConstraints;
306   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER(TEXT("Solver"))
307   Объявляет — FJacobianSolver_FullbodyIK& IKSolver = WorkData.IKSolver;
308   Вызывает IKSolver.SolveJacobianIK(LinkData, EffectorTargets, JacobianIK::FSolverParameter(SolverProperty.Damping, true, false, (SolverProperty.bUseJacobianTranspose) ? EJacobianSolver::JacobianTranspose : EJacobianSolver::JacobianPIDLS), SolverProperty.MaxIterations, SolverProperty.Precision, (bDebugEnabled) ? &DebugData : nullptr)
312   Если (MotionProperty.bForceEffectorRotationTarget)
315     Цикл — for (int32 EffectorIndex = 0; EffectorIndex < Effectors.Num(); ++EffectorIndex)
317       Объявляет — int32 EffectorLinkIndex = EffectorLinkIndices[EffectorIndex];
318       Если (EffectorLinkIndex != INDEX_NONE)
320         Объявляет — FFBIKEffectorTarget* EffectorTarget = EffectorTargets.Find(EffectorLinkIndex);
321         Если (EffectorTarget && EffectorTarget->bRotationEnabled)
323           Объявляет — bool bApplyRotation = true;
325           Если (MotionProperty.bOnlyApplyWhenReachedToTarget)
328             Объявляет — const FVector& BonePosition = LinkData[EffectorLinkIndex].GetTransform().GetLocation();
329             Объявляет — const FVector& TargetPosition = EffectorTarget->Position;
331             Записывает в bApplyRotation значение (FVector(BonePosition-TargetPosition).SizeSquared() <= SolverProperty.Precision * SolverProperty.Precision)
334           Если (bApplyRotation)
336             Объявляет — FQuat NewRotation = EffectorTarget->Rotation;
337             Объявляет — FTransform NewTransform = LinkData[EffectorLinkIndex].GetTransform();
338             Вызывает NewTransform.SetRotation(NewRotation)
339             Вызывает LinkData[EffectorLinkIndex].SetTransform(NewTransform)
350   Если (bDebugEnabled && ExecuteContext.GetDrawInterface() != nullptr)
352     Объявляет — const int32 DebugDataNum = DebugData.Num();
353     Если (DebugData.Num() > 0)
355       Цикл — for (int32 DebugIndex = DebugDataNum - 1; DebugIndex >= 0; --DebugIndex)
357         Объявляет — const TArray<FFBIKLinkData>& LocalLink = DebugData[DebugIndex].LinkData;
359         Объявляет — FTransform Offset = DebugOption.DrawWorldOffset;
360         Вызывает Offset.SetLocation(Offset.GetLocation() * (DebugDataNum - DebugIndex))
362         Если (DebugOption.bDrawDebugHierarchy)
364           Цикл — for (int32 LinkIndex = 0; LinkIndex < LocalLink.Num(); ++LinkIndex)
366             Объявляет — const FFBIKLinkData& Data = LocalLink[LinkIndex];
368             Объявляет — FLinearColor DrawColor = FLinearColor::White;
370             Объявляет — float LineThickness = 0.f;
371             Если (DebugOption.bColorAngularMotionStrength || DebugOption.bColorLinearMotionStrength)
373               Записывает в DrawColor значение FLinearColor::Black
374               Если (DebugOption.bColorAngularMotionStrength)
376                 Объявляет — const float Range = FMath::Max(SolverProperty.AngularMotionStrength - SolverProperty.MinAngularMotionStrength, 0.f);
377                 Если (Range > 0.f)
379                   Объявляет — float CurrentStrength = Data.GetAngularMotionStrength() - SolverProperty.MinAngularMotionStrength;
380                   Объявляет — float Alpha = FMath::Clamp(CurrentStrength / Range, 0.f, 1.f);
381                   Записывает в DrawColor.R значение LineThickness = Alpha
384               Иначе
384                 Если (DebugOption.bColorLinearMotionStrength)
386                   Объявляет — const float Range = FMath::Max(SolverProperty.LinearMotionStrength - SolverProperty.MinLinearMotionStrength, 0.f);
387                   Если (Range > 0.f)
389                     Объявляет — float CurrentStrength = Data.GetLinearMotionStrength() - SolverProperty.MinLinearMotionStrength;
390                     Объявляет — float Alpha = FMath::Clamp(CurrentStrength / Range, 0.f, 1.f);
391                     Записывает в DrawColor.B значение LineThickness = Alpha
396             Если (Data.ParentLinkIndex != INDEX_NONE)
398               Объявляет — const FFBIKLinkData& ParentData = LocalLink[Data.ParentLinkIndex];
399               Вызывает ExecuteContext.GetDrawInterface()->DrawLine(Offset, Data.GetPreviousTransform().GetLocation(), ParentData.GetPreviousTransform().GetLocation(), DrawColor, LineThickness)
402             Если (DebugOption.bDrawDebugAxes)
404               Вызывает ExecuteContext.GetDrawInterface()->DrawAxes(Offset, Data.GetPreviousTransform(), DebugOption.DrawSize)
409         Если (DebugOption.bDrawDebugEffector)
411           Цикл — for (auto Iter = EffectorTargets.CreateConstIterator(); Iter; ++Iter)
413             Объявляет — const FFBIKEffectorTarget& EffectorTarget = Iter.Value();
414             Если (EffectorTarget.bPositionEnabled)
417               Вызывает ExecuteContext.GetDrawInterface()->DrawBox(Offset, FTransform(EffectorTarget.Position), FLinearColor::Yellow, DebugOption.DrawSize)
421             Вызывает ExecuteContext.GetDrawInterface()->DrawBox(Offset, LocalLink[Iter.Key()].GetPreviousTransform(), FLinearColor::Green, DebugOption.DrawSize)
424           Цикл — for (int32 Index = 0; Index < DebugData[DebugIndex].TargetVectorSources.Num(); ++Index)
427             Вызывает ExecuteContext.GetDrawInterface()->DrawLine(Offset, DebugData[DebugIndex].TargetVectorSources[Index].GetLocation(), DebugData[DebugIndex].TargetVectorSources[Index].GetLocation() + DebugData[DebugIndex].TargetVectors[Index], FLinearColor::Red)
434     Если (DebugOption.bDrawDebugConstraints && InternalConstraints.Num())
436       Объявляет — FTransform Offset = FTransform::Identity;
439       Цикл — for (int32 Index = 0; Index < Constraints.Num(); ++Index)
441         Если (Constraints[Index].bEnabled)
443           Если (Constraints[Index].Item.IsValid())
445             Объявляет — const int32* Found = HierarchyToLinkDataMap.Find(Constraints[Index].Item);
446             Если (Found)
448               Объявляет — FTransform ConstraintFrame = LinkData[*Found].GetTransform();
449               Вызывает ConstraintFrame.ConcatenateRotation(FQuat(Constraints[Index].OffsetRotation))
450               Вызывает ExecuteContext.GetDrawInterface()->DrawAxes(Offset, ConstraintFrame, 2.f)
456       Цикл — for (int32 Index = 0; Index < InternalConstraints.Num(); ++Index)
459         Если (InternalConstraints[Index].IsType< FRotationLimitConstraint>())
461           Объявляет — FRotationLimitConstraint& LimitConstraint = InternalConstraints[Index].Get<FRotationLimitConstraint>();
462           Объявляет — const FQuat LocalRefRotation = LimitConstraint.RelativelRefPose.GetRotation();
463           Объявляет — FTransform RotationTransform = LinkData[LimitConstraint.ConstrainedIndex].GetTransform();
465           Объявляет — FTransform BaseTransform = FTransform(LocalRefRotation).GetRelativeTransformReverse(RotationTransform);
466           Вызывает BaseTransform.ConcatenateRotation(LimitConstraint.BaseFrameOffset)
467           Вызывает ExecuteContext.GetDrawInterface()->DrawAxes(Offset, BaseTransform, 5.f, 1.f)
470           Объявляет — const FQuat LocalRotation = BaseTransform.GetRotation().Inverse() * RotationTransform.GetRotation();
471           Объявляет — const FQuat DeltaTransform = LocalRefRotation.Inverse() * LocalRotation;
472           Вызывает RotationTransform.SetRotation(BaseTransform.GetRotation() * DeltaTransform)
473           Вызывает RotationTransform.NormalizeRotation()
474           Вызывает RotationTransform.SetLocation(BaseTransform.GetLocation())
477           Вызывает ExecuteContext.GetDrawInterface()->DrawAxes(Offset, RotationTransform, 10.f, 1.f)
479           Объявляет — FVector XAxis = BaseTransform.GetUnitAxis(EAxis::X);
480           Объявляет — FVector YAxis = BaseTransform.GetUnitAxis(EAxis::Y);
481           Объявляет — FVector ZAxis = BaseTransform.GetUnitAxis(EAxis::Z);
483           Если (LimitConstraint.bXLimitSet)
485             Объявляет — FTransform XAxisConeTM(YAxis, XAxis ^ YAxis, XAxis, BaseTransform.GetTranslation());
486             Вызывает XAxisConeTM.SetRotation(FQuat(XAxis, 0.f) * XAxisConeTM.GetRotation())
487             Вызывает XAxisConeTM.SetScale3D(FVector(30.f))
488             Вызывает ExecuteContext.GetDrawInterface()->DrawCone(Offset, XAxisConeTM, LimitConstraint.Limit.X, 0.0f, 24, false, FLinearColor::Red, GEngine->ConstraintLimitMaterialX->GetRenderProxy())
491           Если (LimitConstraint.bYLimitSet)
493             Объявляет — FTransform YAxisConeTM(ZAxis, YAxis ^ ZAxis, YAxis, BaseTransform.GetTranslation());
494             Вызывает YAxisConeTM.SetRotation(FQuat(YAxis, 0.f) * YAxisConeTM.GetRotation())
495             Вызывает YAxisConeTM.SetScale3D(FVector(30.f))
496             Вызывает ExecuteContext.GetDrawInterface()->DrawCone(Offset, YAxisConeTM, LimitConstraint.Limit.Y, 0.0f, 24, false, FLinearColor::Green, GEngine->ConstraintLimitMaterialY->GetRenderProxy())
499           Если (LimitConstraint.bZLimitSet)
501             Объявляет — FTransform ZAxisConeTM(XAxis, ZAxis ^ XAxis, ZAxis, BaseTransform.GetTranslation());
502             Вызывает ZAxisConeTM.SetRotation(FQuat(ZAxis, 0.f) * ZAxisConeTM.GetRotation())
503             Вызывает ZAxisConeTM.SetScale3D(FVector(30.f))
504             Вызывает ExecuteContext.GetDrawInterface()->DrawCone(Offset, ZAxisConeTM, LimitConstraint.Limit.Z, 0.0f, 24, false, FLinearColor::Blue, GEngine->ConstraintLimitMaterialZ->GetRenderProxy())
508         Если (InternalConstraints[Index].IsType<FPoleVectorConstraint>())
512           Объявляет — FPoleVectorConstraint& Constraint = InternalConstraints[Index].Get<FPoleVectorConstraint>();
513           Объявляет — FTransform RootTransform = LinkData[Constraint.ParentBoneIndex].GetTransform();
514           Объявляет — FTransform JointTransform = LinkData[Constraint.BoneIndex].GetTransform();
515           Объявляет — FTransform ChildTransform = LinkData[Constraint.ChildBoneIndex].GetTransform();
517           Объявляет — FVector JointTarget = (Constraint.bUseLocalDir)? Constraint.CalculateCurrentPoleVectorDir(RootTransform, JointTransform, ChildTransform, LinkData[Constraint.BoneIndex].LocalFrame) : Constraint.PoleVector;
520           Объявляет — TArray<FVector> Positions;
521           Вызывает Positions.Add(RootTransform.GetLocation())
522           Вызывает Positions.Add(ChildTransform.GetLocation())
523           Вызывает Positions.Add(ChildTransform.GetLocation())
524           Вызывает Positions.Add(JointTarget)
525           Вызывает Positions.Add(JointTarget)
526           Вызывает Positions.Add(RootTransform.GetLocation())
528           Вызывает ExecuteContext.GetDrawInterface()->DrawLines(Offset, Positions, FLinearColor::Gray, 1.2f)
529           Вызывает ExecuteContext.GetDrawInterface()->DrawLine(Offset, JointTransform.GetLocation(), JointTarget, FLinearColor::Red, 1.2f)
540 Цикл — for (int32 LinkIndex= 0; LinkIndex < LinkData.Num() ; ++LinkIndex)
544   Объявляет — const FRigElementKey& CurrentItem = *LinkDataToHierarchyIndices.Find(LinkIndex);
545   Объявляет — const FTransform& LinkTransform = LinkData[LinkIndex].GetTransform();
546   Вызывает Hierarchy->SetGlobalTransform(CurrentItem, LinkTransform, false, bPropagateToChildren)
```

<a id="sym-245156"></a>

## IMPLEMENT_RIGUNIT_AUTOMATION_TEST

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/RigUnit_FullbodyIK.cpp, строка 554 · function

```
IMPLEMENT_RIGUNIT_AUTOMATION_TEST(FRigUnit_FullbodyIK)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 554–599

```
598 Возвращает true
```

<a id="sym-245157"></a>

## FRigUnit_FullbodyIK::GetUpgradeInfo

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/RigUnit_FullbodyIK.cpp, строка 601 · function

```
FRigVMStructUpgradeInfo FRigUnit_FullbodyIK::GetUpgradeInfo() const
```

Возвращает результат FRigUnit_HighlevelBaseMutable::GetUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–604

```
603 Возвращает FRigUnit_HighlevelBaseMutable::GetUpgradeInfo()
```

<a id="sym-245158"></a>

## FFBIKEndEffector::FFBIKEndEffector

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/RigUnit_FullbodyIK.h, строка 53 · function

```
FFBIKEndEffector::FFBIKEndEffector()
```

AST · строки 53–58

```
54 Инициализирует — : Item(NAME_None, ERigElementType::Bone) , Position(FVector::ZeroVector) , Rotation(FQuat::Identity)
57 Пустое тело функции.
```

<a id="sym-245159"></a>

## FFBIKEndEffector::FFBIKEndEffector

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/RigUnit_FullbodyIK.h, строка 60 · function

```
FFBIKEndEffector::FFBIKEndEffector(const FFBIKEndEffector & Other)
```

AST · строки 60–63

```
62 Записывает в *this значение Other
```

<a id="sym-245160"></a>

## FFBIKEndEffector::operator =

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/RigUnit_FullbodyIK.h, строка 65 · function

```
FFBIKEndEffector & FFBIKEndEffector::operator =(const FFBIKEndEffector & Other)
```

Границы Ctags · строки 65–76

```
67 Записывает в Item значение Other.Item
68 Записывает в Position значение Other.Position
69 Записывает в PositionAlpha значение Other.PositionAlpha
70 Записывает в PositionDepth значение Other.PositionDepth
71 Записывает в Rotation значение Other.Rotation
72 Записывает в RotationAlpha значение Other.RotationAlpha
73 Записывает в RotationDepth значение Other.RotationDepth
74 Записывает в Pull значение Other.Pull
75 Возвращает *this
```

<a id="sym-245161"></a>

## FRigUnit_FullbodyIK_WorkData::FRigUnit_FullbodyIK_WorkData

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/RigUnit_FullbodyIK.h, строка 84 · function

```
FRigUnit_FullbodyIK_WorkData::FRigUnit_FullbodyIK_WorkData()
```

AST · строки 84–86

```
85 Пустое тело функции.
```

<a id="sym-245162"></a>

## FRigUnit_FullbodyIK::RIGVM_METHOD

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/RigUnit_FullbodyIK.h, строка 114 · prototype

```
FRigUnit_FullbodyIK::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-245163"></a>

## FRigUnit_FullbodyIK::FRigUnit_FullbodyIK

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/RigUnit_FullbodyIK.h, строка 117 · function

```
FRigUnit_FullbodyIK::FRigUnit_FullbodyIK()
```

AST · строки 117–121

```
118 Инициализирует — : Root(NAME_None, ERigElementType::Bone)
120 Записывает в MotionProperty.bForceEffectorRotationTarget значение true
```

<a id="sym-245164"></a>

## FRigUnit_FullbodyIK::RIGVM_METHOD

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Private/RigUnit_FullbodyIK.h, строка 155 · prototype

```
FRigUnit_FullbodyIK::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-245165"></a>

## FMotionBase::FMotionBase

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 19 · function

```
FMotionBase::FMotionBase(const FVector & InBaseAxis)
```

AST · строки 19–23

```
20 Инициализирует — : BaseAxis(InBaseAxis) , LinearStiffness(1.f) , AngularStiffness(0.f)
23 Пустое тело функции.
```

<a id="sym-245166"></a>

## FMotionBase::SetAngularStiffness

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 25 · function

```
void FMotionBase::SetAngularStiffness(float InStiffness)
```

AST · строки 25–28

```
27 Записывает в AngularStiffness значение FMath::Clamp(InStiffness, 0.f, 1.f)
```

<a id="sym-245167"></a>

## FMotionBase::SetLinearStiffness

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 30 · function

```
void FMotionBase::SetLinearStiffness(float InStiffness)
```

AST · строки 30–33

```
32 Записывает в LinearStiffness значение FMath::Clamp(InStiffness, 0.f, 1.f)
```

<a id="sym-245168"></a>

## FMotionBase::GetAngularMotionScale

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 35 · function

```
float FMotionBase::GetAngularMotionScale() const
```

AST · строки 35–38

```
37 Возвращает (1.f - AngularStiffness)
```

<a id="sym-245169"></a>

## FMotionBase::GetLinearMotionScale

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 40 · function

```
float FMotionBase::GetLinearMotionScale() const
```

AST · строки 40–43

```
42 Возвращает (1.f - LinearStiffness)
```

<a id="sym-245170"></a>

## FMotionBase::GetAngularStiffness

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 45 · function

```
float FMotionBase::GetAngularStiffness() const
```

AST · строки 45–48

```
47 Возвращает AngularStiffness
```

<a id="sym-245171"></a>

## FMotionBase::GetLinearStiffness

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 50 · function

```
float FMotionBase::GetLinearStiffness() const
```

AST · строки 50–53

```
52 Возвращает LinearStiffness
```

<a id="sym-245172"></a>

## FMotionBase::IsLinearMotionAllowed

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 55 · function

```
bool FMotionBase::IsLinearMotionAllowed() const
```

AST · строки 55–59

```
58 Возвращает (LinearStiffness < 1.f)
```

<a id="sym-245173"></a>

## FMotionBase::IsAngularMotionAllowed

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 61 · function

```
bool FMotionBase::IsAngularMotionAllowed() const
```

AST · строки 61–65

```
64 Возвращает (AngularStiffness < 1.f)
```

<a id="sym-245174"></a>

## FFBIKLinkData::FFBIKLinkData

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 80 · function

```
FFBIKLinkData::FFBIKLinkData()
```

AST · строки 80–88

```
81 Инициализирует — : ParentLinkIndex(INDEX_NONE) , Length(0.f) , LinkTransform(FTransform::Identity) , LinearMotionStrength(-1.f) , AngularMotionStrength(-1.f) , LocalFrame(FQuat::Identity)
87 Пустое тело функции.
```

<a id="sym-245175"></a>

## FFBIKLinkData::~FFBIKLinkData

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 90 · prototype

```
FFBIKLinkData::~FFBIKLinkData()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-245176"></a>

## FFBIKLinkData::GetNumMotionBases

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 92 · function

```
int32 FFBIKLinkData::GetNumMotionBases() const
```

Возвращает результат MotionBaseAxes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает MotionBaseAxes.Num()
```

<a id="sym-245177"></a>

## FFBIKLinkData::IsLinearMotionAllowed

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 95 · function

```
bool FFBIKLinkData::IsLinearMotionAllowed() const
```

AST · строки 95–107

```
98 Перебор — for (const FMotionBase& Axis : MotionBaseAxes)
100   Если (Axis.IsLinearMotionAllowed())
102     Возвращает true
106 Возвращает false
```

<a id="sym-245178"></a>

## FFBIKLinkData::IsLinearMotionAllowed

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 110 · function

```
bool FFBIKLinkData::IsLinearMotionAllowed(int32 BaseIndex) const
```

AST · строки 110–118

```
112 Если (MotionBaseAxes.IsValidIndex(BaseIndex))
114   Возвращает MotionBaseAxes[BaseIndex].IsLinearMotionAllowed()
117 Возвращает false
```

<a id="sym-245179"></a>

## FFBIKLinkData::IsAngularMotionAllowed

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 121 · function

```
bool FFBIKLinkData::IsAngularMotionAllowed() const
```

AST · строки 121–133

```
124 Перебор — for (const FMotionBase& Axis : MotionBaseAxes)
126   Если (Axis.IsAngularMotionAllowed())
128     Возвращает true
132 Возвращает false
```

<a id="sym-245180"></a>

## FFBIKLinkData::IsAngularMotionAllowed

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 136 · function

```
bool FFBIKLinkData::IsAngularMotionAllowed(int32 BaseIndex) const
```

AST · строки 136–144

```
138 Если (MotionBaseAxes.IsValidIndex(BaseIndex))
140   Возвращает MotionBaseAxes[BaseIndex].IsAngularMotionAllowed()
143 Возвращает false
```

<a id="sym-245181"></a>

## FFBIKLinkData::AddMotionStrength

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 147 · function

```
void FFBIKLinkData::AddMotionStrength(float InLinearScale,float InAngularScale)
```

AST · строки 147–154

```
152 Вызывает LinearMotionStrengthArray.Add(InLinearScale)
153 Вызывает AngularMotionStrengthArray.Add(InAngularScale)
```

<a id="sym-245182"></a>

## FFBIKLinkData::FinalizeForSolver

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 158 · function

```
void FFBIKLinkData::FinalizeForSolver()
```

AST · строки 158–181

```
162 Если (LinearMotionStrengthArray.Num() > 0)
164   Записывает в LinearMotionStrength значение 0.f
165   Перебор — for (float Scale : LinearMotionStrengthArray)
167     Записывает в LinearMotionStrength значение FMath::Max(Scale, LinearMotionStrength)
170   Записывает в AngularMotionStrength значение 0.f
171   Перебор — for (float Scale : AngularMotionStrengthArray)
173     Записывает в AngularMotionStrength значение FMath::Max(Scale, AngularMotionStrength)
176 Иначе
178   Записывает в LinearMotionStrength значение 0.f
179   Записывает в AngularMotionStrength значение 0.f
```

<a id="sym-245183"></a>

## FFBIKLinkData::GetLinearMotionStrength

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 184 · function

```
float FFBIKLinkData::GetLinearMotionStrength() const
```

AST · строки 184–187

```
186 Возвращает LinearMotionStrength
```

<a id="sym-245184"></a>

## FFBIKLinkData::GetAngularMotionStrength

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 189 · function

```
float FFBIKLinkData::GetAngularMotionStrength() const
```

AST · строки 189–192

```
191 Возвращает AngularMotionStrength
```

<a id="sym-245185"></a>

## FFBIKLinkData::ResetMotionBases

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 194 · function

```
void FFBIKLinkData::ResetMotionBases()
```

Передаёт управление MotionBaseAxes.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает MotionBaseAxes.Reset()
```

<a id="sym-245186"></a>

## FFBIKLinkData::AddMotionBase

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 199 · function

```
void FFBIKLinkData::AddMotionBase(const FMotionBase & InLinkAxis)
```

AST · строки 199–205

```
201 Если (!InLinkAxis.BaseAxis.Equals(FVector(0.f)))
203   Вызывает MotionBaseAxes.Add(InLinkAxis)
```

<a id="sym-245187"></a>

## FFBIKLinkData::GetMotionBase

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 207 · function

```
const FMotionBase & FFBIKLinkData::GetMotionBase(int32 Index) const
```

Границы Ctags · строки 207–211

```
209 Вызывает check(MotionBaseAxes.IsValidIndex(Index))
210 Возвращает MotionBaseAxes[Index]
```

<a id="sym-245188"></a>

## FFBIKLinkData::GetMotionBase

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 213 · function

```
FMotionBase & FFBIKLinkData::GetMotionBase(int32 Index)
```

Границы Ctags · строки 213–217

```
215 Вызывает check(MotionBaseAxes.IsValidIndex(Index))
216 Возвращает MotionBaseAxes[Index]
```

<a id="sym-245189"></a>

## FFBIKLinkData::GetRotationAxis

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 219 · function

```
const FVector & FFBIKLinkData::GetRotationAxis(int32 Index) const
```

Границы Ctags · строки 219–228

```
221 Если (MotionBaseAxes.IsValidIndex(Index))
223   Возвращает MotionBaseAxes[Index].BaseAxis
226 Вызывает ensure(false)
227 Возвращает FVector::ForwardVector
```

<a id="sym-245190"></a>

## FFBIKLinkData::SetTransform

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 234 · function

```
void FFBIKLinkData::SetTransform(const FTransform & InTransform)
```

AST · строки 234–238

```
236 Записывает в LinkTransform значение InTransform
237 Вызывает LinkTransform.NormalizeRotation()
```

<a id="sym-245191"></a>

## FFBIKLinkData::GetTransform

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 240 · function

```
const FTransform & FFBIKLinkData::GetTransform() const
```

Границы Ctags · строки 240–243

```
242 Возвращает LinkTransform
```

<a id="sym-245192"></a>

## FFBIKLinkData::SavePreviousTransform

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 245 · function

```
void FFBIKLinkData::SavePreviousTransform()
```

Выполняет присваивание PreviousLinkTransform из LinkTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–248

```
247 Записывает в PreviousLinkTransform значение LinkTransform
```

<a id="sym-245193"></a>

## FFBIKLinkData::GetPreviousTransform

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 250 · function

```
const FTransform & FFBIKLinkData::GetPreviousTransform() const
```

Границы Ctags · строки 250–253

```
252 Возвращает PreviousLinkTransform
```

<a id="sym-245194"></a>

## FPositionLimitConstraint::FPositionLimitConstraint

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 283 · function

```
FPositionLimitConstraint::FPositionLimitConstraint()
```

AST · строки 283–290

```
284 Инициализирует — : BaseIndex(INDEX_NONE) , ConstrainedIndex(INDEX_NONE) , bXLimitSet(false) , bYLimitSet(false) , bZLimitSet(false) , Limit(0.f)
290 Пустое тело функции.
```

<a id="sym-245195"></a>

## FPositionLimitConstraint::ApplyConstraint

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 305 · prototype

```
bool FPositionLimitConstraint::ApplyConstraint(TArray<FFBIKLinkData> & InOutLinkData,TArray<FTransform> & InOutLocalTransforms)
```

[Разбор связанной реализации](symbols-0246.md#sym-245089)

<a id="sym-245196"></a>

## FRotationLimitConstraint::FRotationLimitConstraint

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 310 · function

```
FRotationLimitConstraint::FRotationLimitConstraint()
```

AST · строки 310–317

```
311 Инициализирует — : BaseIndex(INDEX_NONE) , ConstrainedIndex(INDEX_NONE) , bXLimitSet(false) , bYLimitSet(false) , bZLimitSet(false) , Limit(0.f)
317 Пустое тело функции.
```

<a id="sym-245197"></a>

## FRotationLimitConstraint::ApplyConstraint

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 333 · prototype

```
bool FRotationLimitConstraint::ApplyConstraint(TArray<FFBIKLinkData> & InOutLinkData,TArray<FTransform> & InOutLocalTransforms)
```

[Разбор связанной реализации](symbols-0246.md#sym-245091)

<a id="sym-245198"></a>

## FPoleVectorConstraint::ApplyConstraint

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 347 · prototype

```
UE_API bool FPoleVectorConstraint::ApplyConstraint(TArray<FFBIKLinkData> & InOutLinkData,TArray<FTransform> & InOutLocalTransforms)
```

[Разбор связанной реализации](symbols-0246.md#sym-245094)

<a id="sym-245199"></a>

## FPoleVectorConstraint::CalculateCurrentPoleVectorDir

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraint.h, строка 348 · prototype

```
UE_API FVector FPoleVectorConstraint::CalculateCurrentPoleVectorDir(const FTransform & ParentTransform,const FTransform & BoneTransform,const FTransform & ChildTransform,const FQuat & LocalFrame) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245093)

<a id="sym-245200"></a>

## FBIKConstraintLib::ApplyConstraint

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraintLib.h, строка 14 · prototype

```
void FBIKConstraintLib::ApplyConstraint(TArray<FFBIKLinkData> & InOutLinkData,TArray<ConstraintType> * Constraints)
```

[Разбор связанной реализации](symbols-0246.md#sym-245096)

Комментарий исходника

```
constraint related
```

<a id="sym-245201"></a>

## FBIKConstraintLib::BuildConstraints

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraintLib.h, строка 15 · prototype

```
void FBIKConstraintLib::BuildConstraints(const TArrayView<const FFBIKConstraintOption> & Constraints,TArray<ConstraintType> & OutConstraints,const URigHierarchy * Hierarchy,TArray<FFBIKLinkData> & InOutLinkData,const TMap<int32,FRigElementKey> & LinkDataToHierarchyIndices,const TMap<FRigElementKey,int32> & HierarchyToLinkDataMap)
```

[Разбор связанной реализации](symbols-0246.md#sym-245098)

<a id="sym-245202"></a>

## FFBIKBoneLimit::FFBIKBoneLimit

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraintOption.h, строка 21 · function

```
FFBIKBoneLimit::FFBIKBoneLimit()
```

AST · строки 21–26

```
22 Инициализирует — : LimitType_X(EFBIKBoneLimitType::Locked) , LimitType_Y(EFBIKBoneLimitType::Locked) , LimitType_Z(EFBIKBoneLimitType::Locked) , Limit(EForceInit::ForceInitToZero)
26 Пустое тело функции.
```

<a id="sym-245203"></a>

## FFBIKConstraintOption::FFBIKConstraintOption

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraintOption.h, строка 54 · function

```
FFBIKConstraintOption::FFBIKConstraintOption()
```

AST · строки 54–65

```
55 Инициализирует — : Item(NAME_None, ERigElementType::Bone) , LinearStiffness(FVector(1.f)) , AngularStiffness(FVector::ZeroVector) , PoleVector(FVector::RightVector) , OffsetRotation(FRotator::ZeroRotator)
61 Записывает в AngularLimit.LimitType_X значение EFBIKBoneLimitType::Free
62 Записывает в AngularLimit.LimitType_Y значение EFBIKBoneLimitType::Free
63 Записывает в AngularLimit.LimitType_Z значение EFBIKBoneLimitType::Free
```

<a id="sym-245204"></a>

## FFBIKConstraintOption::IsLinearlyLimited

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraintOption.h, строка 106 · function

```
bool FFBIKConstraintOption::IsLinearlyLimited() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–109

```
108 Возвращает false
```

<a id="sym-245205"></a>

## FFBIKConstraintOption::IsAngularlyLimited

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKConstraintOption.h, строка 111 · function

```
bool FFBIKConstraintOption::IsAngularlyLimited() const
```

AST · строки 111–119

```
113 Если (bUseAngularLimit)
115   Возвращает !(AngularLimit.LimitType_X == EFBIKBoneLimitType::Free && AngularLimit.LimitType_Y == EFBIKBoneLimitType::Free && AngularLimit.LimitType_Z == EFBIKBoneLimitType::Free)
118 Возвращает false
```

<a id="sym-245206"></a>

## FFBIKDebugOption::FFBIKDebugOption

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKDebugOption.h, строка 38 · function

```
FFBIKDebugOption::FFBIKDebugOption()
```

AST · строки 38–41

```
40 Вызывает DrawWorldOffset.SetLocation(FVector(30.f, 0.f, 0.f))
```

<a id="sym-245207"></a>

## FJacobianSolver_FullbodyIK::FJacobianSolver_FullbodyIK

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKShared.h, строка 15 · function

```
FJacobianSolver_FullbodyIK::FJacobianSolver_FullbodyIK()
```

AST · строки 15–15

```
15 Инициализирует — : FJacobianSolverBase()
15 Пустое тело функции.
```

<a id="sym-245208"></a>

## FJacobianSolver_FullbodyIK::InitializeSolver

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKShared.h, строка 18 · prototype

```
UE_API void FJacobianSolver_FullbodyIK::InitializeSolver(TArray<FFBIKLinkData> & InOutLinkData,TMap<int32,FFBIKEffectorTarget> & InOutEndEffectors) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245100)

<a id="sym-245209"></a>

## FJacobianSolver_FullbodyIK::PreSolve

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKShared.h, строка 19 · prototype

```
UE_API void FJacobianSolver_FullbodyIK::PreSolve(TArray<FFBIKLinkData> & InOutLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245101)

<a id="sym-245210"></a>

## FBIKUtil::GetScaledRotationAxis

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKUtil.h, строка 13 · prototype

```
FVector FBIKUtil::GetScaledRotationAxis(const FQuat & InQuat)
```

[Разбор связанной реализации](symbols-0246.md#sym-245103)

Комментарий исходника

```
Utility functions
```

<a id="sym-245211"></a>

## FBIKUtil::CanCrossProduct

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKUtil.h, строка 14 · prototype

```
bool FBIKUtil::CanCrossProduct(const FVector & Vector1,const FVector & Vector2)
```

[Разбор связанной реализации](symbols-0246.md#sym-245102)

<a id="sym-245212"></a>

## FBIKUtil::GetBoneChain

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FBIKUtil.h, строка 15 · prototype

```
bool FBIKUtil::GetBoneChain(URigHierarchy * Hierarchy,const FRigElementKey & Root,const FRigElementKey & Current,TArray<FRigElementKey> & ChainIndices)
```

[Разбор связанной реализации](symbols-0246.md#sym-245104)

<a id="sym-245213"></a>

## FFullBodyIKModule::StartupModule

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FullBodyIK.h, строка 13 · prototype

```
void FFullBodyIKModule::StartupModule()
```

[Разбор связанной реализации](symbols-0246.md#sym-245106)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-245214"></a>

## FFullBodyIKModule::ShutdownModule

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FullBodyIK.h, строка 14 · prototype

```
void FFullBodyIKModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0246.md#sym-245107)

<a id="sym-245215"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/FullBodyIK.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIKSolver,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-245216"></a>

## JacobianIK::FFBIKEffectorTarget::FFBIKEffectorTarget

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianIK.h, строка 71 · function

```
JacobianIK::FFBIKEffectorTarget::FFBIKEffectorTarget()
```

AST · строки 71–82

```
72 Инициализирует — : Position(EForceInit::ForceInitToZero) , Rotation(EForceInit::ForceInitToZero) , LinearMotionStrength(0.5f) , AngularMotionStrength(0.5f) , ConvergeScale(0.5f) , ChainLength(0.f) , TargetClampScale(1.f) , AdjustedLength(0.f) , InitialPositionDistance(0.f) , InitialRotationDistance(0.f)
82 Пустое тело функции.
```

<a id="sym-245217"></a>

## JacobianIK::FFBIKEffectorTarget::GetCurrentLength

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianIK.h, строка 84 · function

```
float JacobianIK::FFBIKEffectorTarget::GetCurrentLength() const
```

AST · строки 84–87

```
86 Возвращает ChainLength* TargetClampScale + AdjustedLength
```

<a id="sym-245218"></a>

## JacobianIK::FSolverParameter::FSolverParameter

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianIK.h, строка 116 · function

```
JacobianIK::FSolverParameter::FSolverParameter()
```

AST · строки 116–121

```
117 Инициализирует — : DampingValue(10.f) , JacobianSolver(EJacobianSolver::JacobianPIDLS) , bClampToTarget(true) , bUpdateClampMagnitude(true)
121 Пустое тело функции.
```

<a id="sym-245219"></a>

## JacobianIK::FSolverParameter::FSolverParameter

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianIK.h, строка 123 · function

```
JacobianIK::FSolverParameter::FSolverParameter(float InDampingValue,bool bInClampToTarget,bool bInUpdateClampMagnitude,EJacobianSolver InJacobianSolver=EJacobianSolver::JacobianPIDLS)
```

AST · строки 123–131

```
127 Инициализирует — : DampingValue(InDampingValue) , JacobianSolver(InJacobianSolver) , bClampToTarget(bInClampToTarget) , bUpdateClampMagnitude(bInUpdateClampMagnitude)
131 Пустое тело функции.
```

<a id="sym-245220"></a>

## JacobianIK::DECLARE_DELEGATE_RetVal_SixParams

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianIK.h, строка 136 · prototype

```
JacobianIK::DECLARE_DELEGATE_RetVal_SixParams(FVector,FCalculatePartialDerivativesDelegate,const FFBIKLinkData &,bool,int32,const FFBIKLinkData &,bool,const FSolverParameter &)
```

Явное объявление · строки 136–136

```
Объявляет одноадресный делегат. Аргументы объявления — (FVector,FCalculatePartialDerivativesDelegate,const FFBIKLinkData &,bool,int32,const FFBIKLinkData &,bool,const FSolverParameter &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:99  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type))
```

<a id="sym-245221"></a>

## JacobianIK::DECLARE_DELEGATE_RetVal_FourParams

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianIK.h, строка 145 · prototype

```
JacobianIK::DECLARE_DELEGATE_RetVal_FourParams(FVector,FCalculateTargetVectorDelegate,const FFBIKLinkData &,const FFBIKEffectorTarget &,bool,const FSolverParameter &)
```

Явное объявление · строки 145–145

```
Объявляет одноадресный делегат. Аргументы объявления — (FVector,FCalculateTargetVectorDelegate,const FFBIKLinkData &,const FFBIKEffectorTarget &,bool,const FSolverParameter &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-245222"></a>

## JacobianIK::AllocateMatrix

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianIK.h, строка 151 · prototype

```
void JacobianIK::AllocateMatrix(Eigen::MatrixXf & InOutMatrix,const TArray<FFBIKLinkData> & InLinkData,int32 NumLinkComponent,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors,int32 NumEffectorComponent)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 98](symbols-0246.md#sym-245112)

<a id="sym-245223"></a>

## JacobianIK::ComputePositionalPartialDerivative

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianIK.h, строка 157 · prototype

```
FVector JacobianIK::ComputePositionalPartialDerivative(const FFBIKLinkData & InLinkData,const FFBIKLinkData & InEffectorLinkData,const FVector & RotationAxis)
```

[Разбор связанной реализации](symbols-0246.md#sym-245110)

<a id="sym-245224"></a>

## JacobianIK::CreateJacobianMatrix

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianIK.h, строка 163 · prototype

```
bool JacobianIK::CreateJacobianMatrix(const TArray<FFBIKLinkData> & InLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors,Eigen::MatrixXf & InOutMatrix,FCalculatePartialDerivativesDelegate OnCalculatePartialDerivatives,const FSolverParameter & SolverParam)
```

[Разбор связанной реализации](symbols-0246.md#sym-245112)

Комментарий исходника

```
Core jacobian solver functions
```

<a id="sym-245225"></a>

## JacobianIK::CreateAnglePartialDerivativesUsingJPIDLS

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianIK.h, строка 170 · prototype

```
bool JacobianIK::CreateAnglePartialDerivativesUsingJPIDLS(const TArray<FFBIKLinkData> & InLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors,const Eigen::MatrixXf & InJacobianMatrix,Eigen::MatrixXf & InOutAngleDerivativeMatrix,FCalculateTargetVectorDelegate OnCalculateTargetVector,const FSolverParameter & SolverParam)
```

[Разбор связанной реализации](symbols-0246.md#sym-245114)

Комментарий исходника

```
Create Angle PArtial Derivatives using Jacobian Psuedo Inverse Damped Least Square
```

<a id="sym-245226"></a>

## JacobianIK::CreateAnglePartialDerivativesUsingJT

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianIK.h, строка 178 · prototype

```
bool JacobianIK::CreateAnglePartialDerivativesUsingJT(const TArray<FFBIKLinkData> & InLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors,const Eigen::MatrixXf & InJacobianMatrix,Eigen::MatrixXf & InOutAngleDerivativeMatrix,FCalculateTargetVectorDelegate OnCalculateTargetVector,const FSolverParameter & SolverParam)
```

[Разбор связанной реализации](symbols-0246.md#sym-245115)

Комментарий исходника

```
Create Angle PArtial Derivatives using Jacobian Transpose
```

<a id="sym-245227"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 16 · prototype

```
DECLARE_DELEGATE_OneParam(FPostProcessDelegateForIteration,TArray<FFBIKLinkData> &)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FPostProcessDelegateForIteration,TArray<FFBIKLinkData> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-245228"></a>

## FJacobianSolverBase::FJacobianSolverBase

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 42 · prototype

```
UE_API FJacobianSolverBase::FJacobianSolverBase()
```

[Разбор связанной реализации](symbols-0246.md#sym-245119)

<a id="sym-245229"></a>

## FJacobianSolverBase::~FJacobianSolverBase

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 43 · prototype

```
FJacobianSolverBase::~FJacobianSolverBase()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-245230"></a>

## FJacobianSolverBase::SetPostProcessDelegateForIteration

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 45 · function

```
void FJacobianSolverBase::SetPostProcessDelegateForIteration(FPostProcessDelegateForIteration InDelegate)
```

Выполняет присваивание OnPostProcessDelegateForIteration из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–48

```
47 Записывает в OnPostProcessDelegateForIteration значение InDelegate
```

<a id="sym-245231"></a>

## FJacobianSolverBase::ClearPostProcessDelegateForIteration

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 50 · function

```
void FJacobianSolverBase::ClearPostProcessDelegateForIteration()
```

Передаёт управление OnPostProcessDelegateForIteration.Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает OnPostProcessDelegateForIteration.Unbind()
```

<a id="sym-245232"></a>

## FJacobianSolverBase::SolveJacobianIK

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 55 · prototype

```
UE_API bool FJacobianSolverBase::SolveJacobianIK(TArray<FFBIKLinkData> & InOutLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors,const FSolverParameter & InSolverParameter,int32 IterationCount=30,float Tolerance=1.f,TArray<FJacobianDebugData> * DebugData=nullptr)
```

[Разбор связанной реализации](symbols-0246.md#sym-245128)

<a id="sym-245233"></a>

## FJacobianSolverBase::RunJacobianIK

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 63 · prototype

```
UE_API bool FJacobianSolverBase::RunJacobianIK(TArray<FFBIKLinkData> & InOutLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors,const FSolverParameter & InSolverParameter,float NormalizedIterationProgress)
```

[Разбор связанной реализации](symbols-0246.md#sym-245126)

Комментарий исходника

```
Solver generic APIs  - private APIs to be used internally
```

<a id="sym-245234"></a>

## FJacobianSolverBase::UpdateClampMag

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 64 · prototype

```
UE_API void FJacobianSolverBase::UpdateClampMag(const TArray<FFBIKLinkData> & InLinkData,TMap<int32,FFBIKEffectorTarget> & InEndEffectors) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245129)

<a id="sym-245235"></a>

## FJacobianSolverBase::ComputePartialDerivative

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 66 · prototype

```
UE_API FVector FJacobianSolverBase::ComputePartialDerivative(const FFBIKLinkData & InLinkData,bool bPositionChange,int32 LinkComponentIdx,const FFBIKLinkData & InEffectorLinkData,bool PositionTarget,const FSolverParameter & InSolverParameter)
```

[Разбор связанной реализации](symbols-0246.md#sym-245121)

<a id="sym-245236"></a>

## FJacobianSolverBase::ComputeTargetVector

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 67 · prototype

```
UE_API FVector FJacobianSolverBase::ComputeTargetVector(const FFBIKLinkData & InEffectorLink,const FFBIKEffectorTarget & InEffectorData,bool bPositionTarget,const FSolverParameter & SolverParam)
```

[Разбор связанной реализации](symbols-0246.md#sym-245122)

<a id="sym-245237"></a>

## FJacobianSolverBase::GetDeltaRotation

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 69 · prototype

```
UE_API FQuat FJacobianSolverBase::GetDeltaRotation(const FFBIKLinkData & LinkData,int32 & OutPartialDerivativesIndex) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245124)

<a id="sym-245238"></a>

## FJacobianSolverBase::GetDeltaPosition

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 70 · prototype

```
UE_API FVector FJacobianSolverBase::GetDeltaPosition(const FFBIKLinkData & LinkData,int32 & OutPartialDerivativesIndex) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245125)

<a id="sym-245239"></a>

## FJacobianSolverBase::ClampMag

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 72 · prototype

```
UE_API FVector FJacobianSolverBase::ClampMag(const FVector & ToTargetVector,float Length) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245120)

<a id="sym-245240"></a>

## FJacobianSolverBase::UpdateLinkData

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 73 · prototype

```
UE_API void FJacobianSolverBase::UpdateLinkData(TArray<FFBIKLinkData> & InOutLinkData,const Eigen::MatrixXf & InAnglePartialDerivatives) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245127)

<a id="sym-245241"></a>

## FJacobianSolverBase::DidConverge

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 74 · prototype

```
UE_API bool FJacobianSolverBase::DidConverge(const TArray<FFBIKLinkData> & InLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors,float Tolerance,int32 Count) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245123)

<a id="sym-245242"></a>

## FJacobianSolverBase::InitializeSolver

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 79 · function

```
void FJacobianSolverBase::InitializeSolver(TArray<FFBIKLinkData> & InOutLinkData,TMap<int32,FFBIKEffectorTarget> & InOutEndEffectors) const
```

Границы Ctags · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-245243"></a>

## FJacobianSolverBase::PreSolve

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 81 · function

```
void FJacobianSolverBase::PreSolve(TArray<FFBIKLinkData> & InOutLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors) const
```

Границы Ctags · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-245244"></a>

## FJacobianSolver_PositionTarget_3DOF::FJacobianSolver_PositionTarget_3DOF

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 104 · prototype

```
UE_API FJacobianSolver_PositionTarget_3DOF::FJacobianSolver_PositionTarget_3DOF()
```

[Разбор связанной реализации](symbols-0246.md#sym-245130)

<a id="sym-245245"></a>

## FJacobianSolver_PositionTarget_3DOF::InitializeSolver

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 107 · prototype

```
UE_API void FJacobianSolver_PositionTarget_3DOF::InitializeSolver(TArray<FFBIKLinkData> & InOutLinkData,TMap<int32,FFBIKEffectorTarget> & InOutEndEffectors) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245131)

<a id="sym-245246"></a>

## FJacobianSolver_PositionTarget_Quat::FJacobianSolver_PositionTarget_Quat

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 118 · prototype

```
UE_API FJacobianSolver_PositionTarget_Quat::FJacobianSolver_PositionTarget_Quat()
```

[Разбор связанной реализации](symbols-0246.md#sym-245132)

<a id="sym-245247"></a>

## FJacobianSolver_PositionTarget_Quat::InitializeSolver

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 121 · prototype

```
UE_API void FJacobianSolver_PositionTarget_Quat::InitializeSolver(TArray<FFBIKLinkData> & InOutLinkData,TMap<int32,FFBIKEffectorTarget> & InOutEndEffectors) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245133)

<a id="sym-245248"></a>

## FJacobianSolver_PositionTarget_Quat::PreSolve

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 122 · prototype

```
UE_API void FJacobianSolver_PositionTarget_Quat::PreSolve(TArray<FFBIKLinkData> & InOutLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245134)

<a id="sym-245249"></a>

## FJacobianSolver_RotationTarget_Quat::FJacobianSolver_RotationTarget_Quat

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 132 · prototype

```
UE_API FJacobianSolver_RotationTarget_Quat::FJacobianSolver_RotationTarget_Quat()
```

[Разбор связанной реализации](symbols-0246.md#sym-245135)

<a id="sym-245250"></a>

## FJacobianSolver_RotationTarget_Quat::InitializeSolver

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 135 · prototype

```
UE_API void FJacobianSolver_RotationTarget_Quat::InitializeSolver(TArray<FFBIKLinkData> & InOutLinkData,TMap<int32,FFBIKEffectorTarget> & InOutEndEffectors) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245136)

<a id="sym-245251"></a>

## FJacobianSolver_RotationTarget_Quat::PreSolve

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 136 · prototype

```
UE_API void FJacobianSolver_RotationTarget_Quat::PreSolve(TArray<FFBIKLinkData> & InOutLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245137)

<a id="sym-245252"></a>

## FJacobianSolver_RotationTarget_3DOF::FJacobianSolver_RotationTarget_3DOF

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 145 · prototype

```
UE_API FJacobianSolver_RotationTarget_3DOF::FJacobianSolver_RotationTarget_3DOF()
```

[Разбор связанной реализации](symbols-0246.md#sym-245138)

<a id="sym-245253"></a>

## FJacobianSolver_RotationTarget_3DOF::InitializeSolver

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 148 · prototype

```
UE_API void FJacobianSolver_RotationTarget_3DOF::InitializeSolver(TArray<FFBIKLinkData> & InOutLinkData,TMap<int32,FFBIKEffectorTarget> & InOutEndEffectors) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245139)

<a id="sym-245254"></a>

## FJacobianSolver_PositionRotationTarget_3DOF::FJacobianSolver_PositionRotationTarget_3DOF

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 157 · prototype

```
UE_API FJacobianSolver_PositionRotationTarget_3DOF::FJacobianSolver_PositionRotationTarget_3DOF()
```

[Разбор связанной реализации](symbols-0246.md#sym-245140)

<a id="sym-245255"></a>

## FJacobianSolver_PositionRotationTarget_3DOF::InitializeSolver

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 160 · prototype

```
UE_API void FJacobianSolver_PositionRotationTarget_3DOF::InitializeSolver(TArray<FFBIKLinkData> & InOutLinkData,TMap<int32,FFBIKEffectorTarget> & InOutEndEffectors) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245141)

<a id="sym-245256"></a>

## FJacobianSolver_PositionRotationTarget_Quat::FJacobianSolver_PositionRotationTarget_Quat

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 170 · prototype

```
UE_API FJacobianSolver_PositionRotationTarget_Quat::FJacobianSolver_PositionRotationTarget_Quat()
```

[Разбор связанной реализации](symbols-0246.md#sym-245142)

<a id="sym-245257"></a>

## FJacobianSolver_PositionRotationTarget_Quat::InitializeSolver

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 173 · prototype

```
UE_API void FJacobianSolver_PositionRotationTarget_Quat::InitializeSolver(TArray<FFBIKLinkData> & InOutLinkData,TMap<int32,FFBIKEffectorTarget> & InOutEndEffectors) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245143)

<a id="sym-245258"></a>

## FJacobianSolver_PositionRotationTarget_Quat::PreSolve

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 174 · prototype

```
UE_API void FJacobianSolver_PositionRotationTarget_Quat::PreSolve(TArray<FFBIKLinkData> & InOutLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245144)

<a id="sym-245259"></a>

## FJacobianSolver_PositionTarget_3DOF_Translation::FJacobianSolver_PositionTarget_3DOF_Translation

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 183 · prototype

```
UE_API FJacobianSolver_PositionTarget_3DOF_Translation::FJacobianSolver_PositionTarget_3DOF_Translation()
```

[Разбор связанной реализации](symbols-0246.md#sym-245145)

<a id="sym-245260"></a>

## FJacobianSolver_PositionTarget_3DOF_Translation::InitializeSolver

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 186 · prototype

```
UE_API void FJacobianSolver_PositionTarget_3DOF_Translation::InitializeSolver(TArray<FFBIKLinkData> & InOutLinkData,TMap<int32,FFBIKEffectorTarget> & InOutEndEffectors) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245146)

<a id="sym-245261"></a>

## FJacobianSolver_PositionRotationTarget_LocalFrame::FJacobianSolver_PositionRotationTarget_LocalFrame

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 195 · prototype

```
UE_API FJacobianSolver_PositionRotationTarget_LocalFrame::FJacobianSolver_PositionRotationTarget_LocalFrame()
```

[Разбор связанной реализации](symbols-0246.md#sym-245147)

<a id="sym-245262"></a>

## FJacobianSolver_PositionRotationTarget_LocalFrame::InitializeSolver

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 198 · prototype

```
UE_API void FJacobianSolver_PositionRotationTarget_LocalFrame::InitializeSolver(TArray<FFBIKLinkData> & InOutLinkData,TMap<int32,FFBIKEffectorTarget> & InOutEndEffectors) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245148)

<a id="sym-245263"></a>

## FJacobianSolver_PositionRotationTarget_LocalFrame::PreSolve

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/Public/JacobianSolver.h, строка 199 · prototype

```
UE_API void FJacobianSolver_PositionRotationTarget_LocalFrame::PreSolve(TArray<FFBIKLinkData> & InOutLinkData,const TMap<int32,FFBIKEffectorTarget> & InEndEffectors) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245149)

<a id="sym-245264"></a>

## PBIK::FBone::FBone

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKBody.cpp, строка 10 · function

```
PBIK::FBone::FBone(const FName InName,const int & InParentIndex,const FVector & InOrigPosition,const FQuat & InOrigRotation,bool bInIsSolverRoot)
```

AST · строки 10–22

```
17 Записывает в Name значение InName
18 Записывает в ParentIndex значение InParentIndex
19 Записывает в Position значение InOrigPosition
20 Записывает в Rotation значение InOrigRotation
21 Записывает в bIsSolverRoot значение bInIsSolverRoot
```

<a id="sym-245265"></a>

## PBIK::FBone::HasChild

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKBody.cpp, строка 24 · function

```
bool PBIK::FBone::HasChild(const FBone * Bone)
```

AST · строки 24–35

```
26 Перебор — for (const FBone* Child : Children)
28   Если (Bone->Name == Child->Name)
30     Возвращает true
34 Возвращает false
```

<a id="sym-245266"></a>

## PBIK::FBone::UpdateFromInputs

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKBody.cpp, строка 37 · function

```
void PBIK::FBone::UpdateFromInputs()
```

AST · строки 37–48

```
39 Если (!bIsPartOfSolvedBranch || !Parent)
41   Завершает вызов без значения
44 Объявляет — const FQuat ParentRotInv = Parent->Rotation.Inverse();
45 Записывает в LocalPositionFromInput значение ParentRotInv * (Position - Parent->Position)
46 Записывает в LocalRotationFromInput значение ParentRotInv * Rotation
47 Записывает в Length значение LocalPositionFromInput.Size()
```

<a id="sym-245267"></a>

## PBIK::FRigidBody::FRigidBody

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKBody.cpp, строка 50 · function

```
PBIK::FRigidBody::FRigidBody(FBone * InBone)
```

AST · строки 50–54

```
52 Записывает в Bone значение InBone
53 Записывает в J значение FBoneSettings()
```

<a id="sym-245268"></a>

## PBIK::FRigidBody::Initialize

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKBody.cpp, строка 56 · function

```
void PBIK::FRigidBody::Initialize(const FBone * SolverRoot)
```

AST · строки 56–69

```
59 Вызывает UpdateTransformAndMassFromBones()
62 Записывает в NumBonesToRoot значение 0
63 Объявляет — const FBone* Parent = Bone;
64 Цикл с условием — while (Parent && Parent != SolverRoot)
66   Обновляет NumBonesToRoot операцией += с 1
67   Записывает в Parent значение Parent->Parent
```

<a id="sym-245269"></a>

## PBIK::FRigidBody::UpdateFromInputs

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKBody.cpp, строка 71 · function

```
void PBIK::FRigidBody::UpdateFromInputs(const FPBIKSolverSettings & Settings)
```

AST · строки 71–80

```
73 Вызывает UpdateTransformAndMassFromBones()
76 Объявляет — constexpr float MinMass = 0.5f;
77 Записывает в InvMass значение 1.0f / FMath::Max(MinMass,(Mass * Settings.MassMultiplier * GLOBAL_UNITS))
79 Записывает в SolverSettings значение &Settings
```

<a id="sym-245270"></a>

## PBIK::FRigidBody::UpdateTransformAndMassFromBones

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKBody.cpp, строка 82 · function

```
void PBIK::FRigidBody::UpdateTransformAndMassFromBones()
```

AST · строки 82–96

```
84 Объявляет — FVector Centroid = Bone->Position;
85 Записывает в Mass значение 0.0f
86 Перебор — for(const FBone* Child : Bone->Children)
88   Обновляет Centroid операцией += с Child->Position
89   Обновляет Mass операцией += с (Bone->Position - Child->Position).Size()
91 Записывает в Centroid значение Centroid * (1.0f / (Bone->Children.Num() + 1.0f))
93 Записывает в Position значение InputPosition = Centroid
94 Записывает в Rotation значение InitialRotation = Bone->Rotation
95 Записывает в BoneLocalPosition значение Bone->Rotation.Inverse() * (Bone->Position - Centroid)
```

<a id="sym-245271"></a>

## PBIK::FRigidBody::GetNumBonesToRoot

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKBody.cpp, строка 98 · function

```
int PBIK::FRigidBody::GetNumBonesToRoot() const
```

AST · строки 98–101

```
100 Возвращает NumBonesToRoot
```

<a id="sym-245272"></a>

## PBIK::FRigidBody::GetParentBody

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKBody.cpp, строка 103 · function

```
FRigidBody * PBIK::FRigidBody::GetParentBody() const
```

AST · строки 103–111

```
105 Если (Bone && Bone->Parent)
107   Возвращает Bone->Parent->Body
110 Возвращает nullptr
```

<a id="sym-245273"></a>

## PBIK::FRigidBody::IsPositionLocked

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKBody.cpp, строка 113 · function

```
bool PBIK::FRigidBody::IsPositionLocked() const
```

AST · строки 113–116

```
115 Возвращает bIsLockedBySubSolve || InvMass <= SMALL_NUMBER || FMath::IsNearlyEqual(J.PositionStiffness, 1.0f)
```

<a id="sym-245274"></a>

## PBIK::FRigidBody::IsRotationLocked

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKBody.cpp, строка 118 · function

```
bool PBIK::FRigidBody::IsRotationLocked() const
```

AST · строки 118–121

```
120 Возвращает bIsLockedBySubSolve || InvMass <= SMALL_NUMBER || FMath::IsNearlyEqual(J.RotationStiffness, 1.0f)
```

<a id="sym-245275"></a>

## PBIK::FRigidBody::ApplyPushToRotateBody

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKBody.cpp, строка 123 · function

```
void PBIK::FRigidBody::ApplyPushToRotateBody(const FVector & Push,const FVector & Offset)
```

AST · строки 123–135

```
125 Если (IsRotationLocked())
127   Завершает вызов без значения
131 Объявляет — const float Lambda = InvMass * (1.0f - J.RotationStiffness) * SolverSettings->OverRelaxation;
132 Объявляет — const FVector Omega = Lambda * FVector::CrossProduct(Offset, Push);
133 Объявляет — const FQuat DeltaQ(Omega.X, Omega.Y, Omega.Z, 0.0f);
134 Вызывает ApplyRotationDelta(DeltaQ)
```

<a id="sym-245276"></a>

## PBIK::FRigidBody::ApplyPositionDelta

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKBody.cpp, строка 137 · function

```
void PBIK::FRigidBody::ApplyPositionDelta(const FVector & DeltaP)
```

AST · строки 137–145

```
139 Если (IsPositionLocked())
141   Завершает вызов без значения
144 Обновляет Position операцией += с DeltaP * (1.0f - J.PositionStiffness) * SolverSettings->OverRelaxation
```

<a id="sym-245277"></a>

## PBIK::FRigidBody::ApplyRotationDelta

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKBody.cpp, строка 147 · function

```
void PBIK::FRigidBody::ApplyRotationDelta(const FQuat & DeltaQ)
```

AST · строки 147–164

```
149 Если (IsRotationLocked())
151   Завершает вызов без значения
155 Объявляет — FQuat ClampedDQ = DeltaQ;
156 Объявляет — const float MaxPhi = FMath::DegreesToRadians(SolverSettings->MaxAngle);
157 Объявляет — const float Phi = DeltaQ.Size();
158 Если (Phi > MaxPhi)
160   Обновляет ClampedDQ операцией *= с MaxPhi / Phi
163 Обновляет Rotation операцией += с (ClampedDQ * Rotation) * 0.5f
```

<a id="sym-245278"></a>

## PBIK::FJointConstraint::FJointConstraint

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKConstraint.cpp, строка 10 · function

```
PBIK::FJointConstraint::FJointConstraint(FRigidBody * InA,FRigidBody * InB)
```

AST · строки 10–26

```
12 Записывает в A значение InA
13 Записывает в B значение InB
15 Объявляет — const FVector PinPoint = B->Bone->Position;
16 Записывает в PinPointLocalToA значение A->Rotation.Inverse() * (PinPoint - A->Position)
17 Записывает в PinPointLocalToB значение B->Rotation.Inverse() * (PinPoint - B->Position)
19 Записывает в XOrig значение B->InitialRotation * FVector(1, 0, 0)
20 Записывает в YOrig значение B->InitialRotation * FVector(0, 1, 0)
21 Записывает в ZOrig значение B->InitialRotation * FVector(0, 0, 1)
23 Записывает в AngleX значение AngleY = AngleZ = 0
25 Записывает в bInFinalPass значение false
```

<a id="sym-245279"></a>

## PBIK::FJointConstraint::Solve

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKConstraint.cpp, строка 28 · function

```
void PBIK::FJointConstraint::Solve(const FPBIKSolverSettings & Settings)
```

AST · строки 28–68

```
31 Если (A->bIsLockedBySubSolve && B->bIsLockedBySubSolve)
33   Завершает вызов без значения
37 Объявляет — const float W = A->InvMass + B->InvMass;
38 Если (FMath::IsNearlyZero(W))
40   Завершает вызов без значения
44 Объявляет — FVector OffsetA;
45 Объявляет — FVector OffsetB;
46 Объявляет — FVector Correction = GetPositionCorrection(OffsetA, OffsetB);
47 Объявляет — FVector N;
48 Объявляет — float C;
49 Вызывает Correction.ToDirectionAndLength(N, C)
50 Объявляет — const FVector CorrectDir = N * (C * (1.0f / W));
51 Объявляет — const FVector CorrectA = CorrectDir * A->InvMass;
52 Объявляет — const FVector CorrectB = -CorrectDir * B->InvMass;
55 Вызывает A->ApplyPushToRotateBody(CorrectA, OffsetA)
56 Вызывает B->ApplyPushToRotateBody(CorrectB, OffsetB)
59 Вызывает UpdateJointLimits()
62 Вызывает A->ApplyPositionDelta(CorrectA)
63 Вызывает B->ApplyPositionDelta(CorrectB)
66 Вызывает A->Rotation.Normalize()
67 Вызывает B->Rotation.Normalize()
```

<a id="sym-245280"></a>

## PBIK::FJointConstraint::RemoveStretch

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKConstraint.cpp, строка 70 · function

```
void PBIK::FJointConstraint::RemoveStretch(const float Percent)
```

AST · строки 70–75

```
72 Объявляет — const FVector PinPointOnA = A->Position + A->Rotation * PinPointLocalToA;
73 Объявляет — const FVector PinPointOnB = B->Position + B->Rotation * PinPointLocalToB;
74 Обновляет B->Position операцией -= с (PinPointOnB - PinPointOnA) * Percent
```

<a id="sym-245281"></a>

## PBIK::FJointConstraint::FinalPass

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKConstraint.cpp, строка 77 · function

```
void PBIK::FJointConstraint::FinalPass()
```

AST · строки 77–87

```
79 Если (B->bIsLockedBySubSolve)
81   Завершает вызов без значения
84 Записывает в bInFinalPass значение true
85 Вызывает UpdateJointLimits()
86 Записывает в bInFinalPass значение false
```

<a id="sym-245282"></a>

## PBIK::FJointConstraint::UpdateFromInputs

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKConstraint.cpp, строка 89 · function

```
void PBIK::FJointConstraint::UpdateFromInputs()
```

AST · строки 89–94

```
91 Объявляет — const FVector PinPoint = B->Bone->Position;
92 Записывает в PinPointLocalToA значение A->Rotation.Inverse() * (PinPoint - A->Position)
93 Записывает в PinPointLocalToB значение B->Rotation.Inverse() * (PinPoint - B->Position)
```

<a id="sym-245283"></a>

## PBIK::FJointConstraint::GetPositionCorrection

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKConstraint.cpp, строка 96 · function

```
FVector PBIK::FJointConstraint::GetPositionCorrection(FVector & OutBodyToA,FVector & OutBodyToB) const
```

AST · строки 96–103

```
98 Записывает в OutBodyToA значение A->Rotation * PinPointLocalToA
99 Записывает в OutBodyToB значение B->Rotation * PinPointLocalToB
100 Объявляет — const FVector PinPointOnA = A->Position + OutBodyToA;
101 Объявляет — const FVector PinPointOnB = B->Position + OutBodyToB;
102 Возвращает (PinPointOnB - PinPointOnA)
```

<a id="sym-245284"></a>

## PBIK::FJointConstraint::ApplyRotationCorrection

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKConstraint.cpp, строка 105 · function

```
void PBIK::FJointConstraint::ApplyRotationCorrection(FQuat DeltaQ) const
```

AST · строки 105–109

```
107 Вызывает A->ApplyRotationDelta(DeltaQ * (1.0f - A->J.RotationStiffness))
108 Вызывает B->ApplyRotationDelta(DeltaQ * -1.0f * (1.0f - B->J.RotationStiffness))
```

<a id="sym-245285"></a>

## PBIK::FJointConstraint::UpdateJointLimits

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKConstraint.cpp, строка 111 · function

```
void PBIK::FJointConstraint::UpdateJointLimits()
```

AST · строки 111–196

```
113 Объявляет — FBoneSettings& J = B->J;
116 Если (J.X == ELimitType::Free && J.Y == ELimitType::Free && J.Z == ELimitType::Free)
120   Завершает вызов без значения
124 Записывает в J.MaxX значение J.MaxX < J.MinX ? J.MinX + 1 : J.MaxX
125 Записывает в J.MaxY значение J.MaxY < J.MinY ? J.MinY + 1 : J.MaxY
126 Записывает в J.MaxZ значение J.MaxZ < J.MinZ ? J.MinZ + 1 : J.MaxZ
129 Объявляет — constexpr float LockThresholdAngle = 2.0f;
130 Объявляет — const bool bLockX = (J.X == ELimitType::Locked) || (J.X == ELimitType::Limited && ((J.MaxX - J.MinX) < LockThresholdAngle));
131 Объявляет — const bool bLockY = (J.Y == ELimitType::Locked) || (J.Y == ELimitType::Limited && ((J.MaxY - J.MinY) < LockThresholdAngle));
132 Объявляет — const bool bLockZ = (J.Z == ELimitType::Locked) || (J.Z == ELimitType::Limited && ((J.MaxZ - J.MinZ) < LockThresholdAngle));
135 Если (bLockX && bLockY && bLockZ)
137   Объявляет — const FQuat OrigOffset = A->InitialRotation * B->InitialRotation.Inverse();
138   Объявляет — const FQuat CurrentOffset = A->Rotation * B->Rotation.Inverse();
139   Объявляет — const FQuat DeltaOffset = OrigOffset * CurrentOffset.Inverse();
140   Если (bInFinalPass)
142     Записывает в B->Rotation значение DeltaOffset.Inverse() * B->Rotation
143     Завершает вызов без значения
146   Объявляет — const FQuat DeltaQ = FQuat(DeltaOffset.X, DeltaOffset.Y, DeltaOffset.Z, 0.0f);
147   Вызывает ApplyRotationCorrection(DeltaQ)
148   Завершает вызов без значения
152 Объявляет — const bool bXHinge = !bLockX && bLockY && bLockZ;
153 Объявляет — const bool bYHinge = bLockX && !bLockY && bLockZ;
154 Объявляет — const bool bZHinge = bLockX && bLockY && !bLockZ;
157 Если (bXHinge)
159   Вызывает UpdateLocalRotateAxes(true, false, false)
160   Вызывает RotateToAlignAxes(XA, XB)
162 Иначе
162   Если (bYHinge)
164     Вызывает UpdateLocalRotateAxes(false, true, false)
165     Вызывает RotateToAlignAxes(YA, YB)
167   Иначе
167     Если (bZHinge)
169       Вызывает UpdateLocalRotateAxes(false, false, true)
170       Вызывает RotateToAlignAxes(ZA, ZB)
174 Объявляет — const bool bLimitX = J.X == ELimitType::Limited && !bLockX;
175 Объявляет — const bool bLimitY = J.Y == ELimitType::Limited && !bLockY;
176 Объявляет — const bool bLimitZ = J.Z == ELimitType::Limited && !bLockZ;
177 Если (bLimitX || bLimitY || bLimitZ)
179   Вызывает DecomposeRotationAngles()
182 Если (bLimitX)
184   Вызывает RotateWithinLimits(J.MinX, J.MaxX, AngleX, XA, ZBProjOnX, ZA)
187 Если (bLimitY)
189   Вызывает RotateWithinLimits(J.MinY, J.MaxY, AngleY, -YA, ZBProjOnY, ZA)
192 Если (bLimitZ)
194   Вызывает RotateWithinLimits(J.MinZ, J.MaxZ, AngleZ, ZA, YBProjOnZ, YA)
```

<a id="sym-245286"></a>

## PBIK::FJointConstraint::RotateToAlignAxes

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKConstraint.cpp, строка 198 · function

```
void PBIK::FJointConstraint::RotateToAlignAxes(const FVector & AxisA,const FVector & AxisB) const
```

AST · строки 198–220

```
200 Если (bInFinalPass)
202   Объявляет — const FQuat DeltaQ = FQuat::FindBetweenVectors(AxisB, AxisA);
203   Записывает в B->Rotation значение DeltaQ * B->Rotation
204   Завершает вызов без значения
207 Объявляет — const FVector ACrossB = FVector::CrossProduct(AxisA, AxisB);
208 Объявляет — FVector Axis;
209 Объявляет — float Magnitude;
210 Вызывает ACrossB.ToDirectionAndLength(Axis, Magnitude)
211 Объявляет — const float EffectiveInvMass = FVector::DotProduct(Axis, Axis);
212 Если (EffectiveInvMass < KINDA_SMALL_NUMBER)
214   Завершает вызов без значения
216 Объявляет — const float DeltaLambda = Magnitude / EffectiveInvMass;
217 Объявляет — const FVector Push = Axis * DeltaLambda;
218 Объявляет — const FQuat DeltaQ = FQuat(Push.X, Push.Y, Push.Z, 0.0f);
219 Вызывает ApplyRotationCorrection(DeltaQ)
```

<a id="sym-245287"></a>

## PBIK::FJointConstraint::RotateWithinLimits

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKConstraint.cpp, строка 222 · function

```
void PBIK::FJointConstraint::RotateWithinLimits(float MinAngle,float MaxAngle,float CurrentAngle,FVector RotAxis,FVector CurVec,FVector RefVec) const
```

AST · строки 222–240

```
230 Объявляет — const bool bBeyondMin = CurrentAngle < MinAngle;
231 Объявляет — const bool bBeyondMax = CurrentAngle > MaxAngle;
232 Если (!(bBeyondMin || bBeyondMax))
234   Завершает вызов без значения
236 Объявляет — const float TgtAngle = bBeyondMin ? MinAngle : MaxAngle;
237 Объявляет — const FQuat TgtRot = FQuat(RotAxis, FMath::DegreesToRadians(TgtAngle));
238 Объявляет — const FVector TgtVec = TgtRot * RefVec;
239 Вызывает RotateToAlignAxes(TgtVec, CurVec)
```

<a id="sym-245288"></a>

## PBIK::FJointConstraint::UpdateLocalRotateAxes

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKConstraint.cpp, строка 242 · function

```
void PBIK::FJointConstraint::UpdateLocalRotateAxes(bool bX,bool bY,bool bZ)
```

AST · строки 242–264

```
244 Объявляет — const FQuat ARot = A->Rotation * A->InitialRotation.Inverse();
245 Объявляет — const FQuat BRot = B->Rotation * B->InitialRotation.Inverse();
247 Если (bX)
249   Записывает в XA значение ARot * XOrig
250   Записывает в XB значение BRot * XOrig
253 Если (bY)
255   Записывает в YA значение ARot * YOrig
256   Записывает в YB значение BRot * YOrig
259 Если (bZ)
261   Записывает в ZA значение ARot * ZOrig
262   Записывает в ZB значение BRot * ZOrig
```

<a id="sym-245289"></a>

## PBIK::FJointConstraint::DecomposeRotationAngles

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKConstraint.cpp, строка 266 · function

```
void PBIK::FJointConstraint::DecomposeRotationAngles()
```

AST · строки 266–285

```
268 Объявляет — const FQuat ARot = A->Rotation * A->InitialRotation.Inverse();
269 Объявляет — const FQuat BRot = B->Rotation * B->InitialRotation.Inverse();
271 Записывает в XA значение ARot * XOrig
272 Записывает в YA значение ARot * YOrig
273 Записывает в ZA значение ARot * ZOrig
274 Записывает в XB значение BRot * XOrig
275 Записывает в YB значение BRot * YOrig
276 Записывает в ZB значение BRot * ZOrig
278 Записывает в ZBProjOnX значение FVector::VectorPlaneProject(ZB, XA).GetSafeNormal()
279 Записывает в ZBProjOnY значение FVector::VectorPlaneProject(ZB, YA).GetSafeNormal()
280 Записывает в YBProjOnZ значение FVector::VectorPlaneProject(YB, ZA).GetSafeNormal()
282 Записывает в AngleX значение SignedAngleBetweenNormals(ZA, ZBProjOnX, XA)
283 Записывает в AngleY значение -SignedAngleBetweenNormals(ZA, ZBProjOnY, YA)
284 Записывает в AngleZ значение SignedAngleBetweenNormals(YA, YBProjOnZ, ZA)
```

<a id="sym-245290"></a>

## PBIK::FJointConstraint::SignedAngleBetweenNormals

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKConstraint.cpp, строка 287 · function

```
float PBIK::FJointConstraint::SignedAngleBetweenNormals(const FVector & From,const FVector & To,const FVector & Axis) const
```

AST · строки 287–297

```
292 Объявляет — const float FromDotTo = FVector::DotProduct(From, To);
293 Объявляет — const float Angle = FMath::RadiansToDegrees(FMath::Acos(FromDotTo));
294 Объявляет — const FVector Cross = FVector::CrossProduct(From, To);
295 Объявляет — const float Dot = FVector::DotProduct(Cross, Axis);
296 Возвращает Dot >= 0 ? Angle : -Angle
```

<a id="sym-245291"></a>

## PBIK::FPinConstraint::FPinConstraint

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKConstraint.cpp, строка 299 · function

```
PBIK::FPinConstraint::FPinConstraint(FRigidBody * InBody,FBone * InPinBone)
```

AST · строки 299–307

```
301 Записывает в PinBone значение InPinBone
302 Записывает в Body значение InBody
303 Записывает в PinPointLocalToA значение Body->Rotation.Inverse() * (PinBone->Position - Body->Position)
305 Записывает в GoalPosition значение InPinBone->Position
306 Записывает в GoalRotation значение InPinBone->Rotation
```

<a id="sym-245292"></a>

## PBIK::FPinConstraint::Solve

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKConstraint.cpp, строка 309 · function

```
void PBIK::FPinConstraint::Solve(const FPBIKSolverSettings & Settings)
```

AST · строки 309–328

```
311 Если (!bEnabled || (Alpha <= KINDA_SMALL_NUMBER))
313   Завершает вызов без значения
317 Объявляет — FVector AToPinPoint;
318 Объявляет — FVector Correction = GetPositionCorrection(AToPinPoint);
321 Вызывает Body->ApplyPushToRotateBody(Correction, AToPinPoint)
326 Записывает в Correction значение GetPositionCorrection(AToPinPoint)
327 Обновляет Body->Position операцией += с Correction * Settings.OverRelaxation
```

<a id="sym-245293"></a>

## PBIK::FPinConstraint::SetGoal

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKConstraint.cpp, строка 330 · function

```
void PBIK::FPinConstraint::SetGoal(const FVector & InGoalPosition,const FQuat & InGoalRotation,const float InAlpha)
```

AST · строки 330–335

```
332 Записывает в GoalPosition значение InGoalPosition
333 Записывает в GoalRotation значение InGoalRotation
334 Записывает в Alpha значение InAlpha
```

<a id="sym-245294"></a>

## PBIK::FPinConstraint::GetCurrentPinPoint

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKConstraint.cpp, строка 337 · function

```
FVector PBIK::FPinConstraint::GetCurrentPinPoint() const
```

AST · строки 337–340

```
339 Возвращает Body->Position + (Body->Rotation * PinPointLocalToA)
```

<a id="sym-245295"></a>

## PBIK::FPinConstraint::UpdateFromInputs

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKConstraint.cpp, строка 342 · function

```
void PBIK::FPinConstraint::UpdateFromInputs()
```

AST · строки 342–345

```
344 Записывает в PinPointLocalToA значение Body->Rotation.Inverse() * (PinBone->Position - Body->Position)
```

<a id="sym-245296"></a>

## PBIK::FPinConstraint::GetPositionCorrection

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKConstraint.cpp, строка 347 · function

```
FVector PBIK::FPinConstraint::GetPositionCorrection(FVector & OutBodyToPinPoint) const
```

AST · строки 347–352

```
349 Записывает в OutBodyToPinPoint значение Body->Rotation * PinPointLocalToA
350 Объявляет — const FVector PinPoint = Body->Position + OutBodyToPinPoint;
351 Возвращает (GoalPosition - PinPoint) * Alpha
```

<a id="sym-245297"></a>

## PBIK::FEffector::FEffector

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 13 · function

```
PBIK::FEffector::FEffector(FBone * InBone)
```

AST · строки 13–18

```
15 Вызывает check(InBone)
16 Записывает в Bone значение InBone
17 Вызывает SetGoal(Bone->Position, Bone->Rotation, Settings)
```

<a id="sym-245298"></a>

## PBIK::FEffector::SetGoal

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 20 · function

```
void PBIK::FEffector::SetGoal(const FVector & InPositionGoal,const FQuat & InRotationGoal,const FEffectorSettings & InSettings)
```

AST · строки 20–28

```
25 Записывает в Settings значение InSettings
26 Записывает в PositionGoal значение InPositionGoal
27 Записывает в RotationGoal значение InRotationGoal
```

<a id="sym-245299"></a>

## PBIK::FEffector::UpdateChainStates

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 30 · function

```
void PBIK::FEffector::UpdateChainStates()
```

AST · строки 30–63

```
34 Записывает в ChainRootBody значение nullptr
35 Объявляет — const int32 MaxDepth = Settings.ChainDepth;
36 Объявляет — const FBone* Parent = Bone->Parent;
37 Объявляет — const FBone* Child = Bone;
38 Объявляет — int32 Depth = 1;
39 Цикл с условием — while (Parent)
41   Если (!Parent->bIsSolved)
43     Выходит из ближайшего цикла или switch — break;
48   Объявляет — const bool bIsAtAnyRoot = Parent->bIsSubRoot || Parent->bIsSolverRoot;
49   Объявляет — const bool bIsAtChainRoot = MaxDepth > 0 ? Depth > MaxDepth || bIsAtAnyRoot : bIsAtAnyRoot;
50   Если (bIsAtChainRoot)
52     Записывает в ChainRootBody значение Child->Body
53     Выходит из ближайшего цикла или switch — break;
56   Записывает в Parent->Body->bIsPartOfSubChain значение true
57   Операция — ++Depth
58   Записывает в Child значение Parent
59   Записывает в Parent значение Parent->Parent
62 Записывает в ChainDepthInitializedWith значение Settings.ChainDepth
```

<a id="sym-245300"></a>

## PBIK::FEffector::UpdateFromInputs

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 65 · function

```
void PBIK::FEffector::UpdateFromInputs(const FBone & InSolverRoot,const bool bAllowStretch)
```

AST · строки 65–108

```
68 Записывает в PositionOrig значение Bone->Position
69 Записывает в RotationOrig значение Bone->Rotation
72 Записывает в PositionFinal значение FMath::Lerp(PositionOrig, PositionGoal, Settings.PositionAlpha)
73 Записывает в RotationFinal значение FQuat::Slerp(RotationOrig, RotationGoal, Settings.RotationAlpha)
77 Если (FMath::IsNearlyZero(InSolverRoot.Body->InvMass) && !bAllowStretch)
79   Объявляет — const float DistToSolveRootAlongBones = CalculateDistanceToSolveRootAlongBones();
80   Записывает в PositionFinal значение InSolverRoot.Position + (PositionFinal - InSolverRoot.Position).GetClampedToMaxSize(DistToSolveRootAlongBones)
84 Вызывает Pin->SetGoal(PositionFinal, RotationFinal, Settings.StrengthAlpha)
87 Записывает в DistToChainRootInInputPose значение CalculateDistanceToChainRoot()
90 Если (ChainRootBody)
92   Вызывает DistancesFromEffector.Reset()
93   Записывает в DistToChainRootAlongBones значение 0.0
94   Объявляет — const FBone* Parent = Bone;
95   Цикл с условием — while (true)
97     Вызывает DistancesFromEffector.Add(DistToChainRootAlongBones)
99     Если (!Parent || Parent->Body == ChainRootBody)
101       Выходит из ближайшего цикла или switch — break;
104     Обновляет DistToChainRootAlongBones операцией += с Parent->Length
105     Записывает в Parent значение Parent->Parent
```

<a id="sym-245301"></a>

## PBIK::FEffector::CalculateDistanceToChainRoot

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 110 · function

```
float PBIK::FEffector::CalculateDistanceToChainRoot() const
```

AST · строки 110–121

```
113 Если (ChainRootBody)
115   Объявляет — const FEffector* ParentEffector = ChainRootBody->Effector;
116   Объявляет — const FVector ParentSubRootPosition = ParentEffector ? ParentEffector->PositionOrig : ChainRootBody->Position;
117   Возвращает (ParentSubRootPosition - Bone->Position).Size()
120 Возвращает 0.f
```

<a id="sym-245302"></a>

## PBIK::FEffector::CalculateDistanceToSolveRootAlongBones

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 123 · function

```
float PBIK::FEffector::CalculateDistanceToSolveRootAlongBones() const
```

AST · строки 123–133

```
125 Объявляет — FBone* CurrentBone = Bone;
126 Объявляет — float DistanceTotal = 0.0f;
127 Цикл с условием — while (!CurrentBone->bIsSolverRoot)
129   Обновляет DistanceTotal операцией += с CurrentBone->Length
130   Записывает в CurrentBone значение CurrentBone->Parent
132 Возвращает DistanceTotal
```

<a id="sym-245303"></a>

## PBIK::FEffector::ApplyPreferredAngles

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 135 · function

```
void PBIK::FEffector::ApplyPreferredAngles() const
```

AST · строки 135–218

```
141 Если (!ChainRootBody)
143   Завершает вызов без значения
147 Если (DistToChainRootInInputPose <= SMALL_NUMBER)
149   Завершает вызов без значения
155 Объявляет — const FEffector* ParentEffector = ChainRootBody->Effector;
156 Объявляет — const FVector ParentSubRootPosition = ParentEffector ? ParentEffector->PositionFinal : ChainRootBody->Position;
157 Объявляет — const float DistToSubRootCurrent = (ParentSubRootPosition - PositionFinal).Size();
158 Если (DistToSubRootCurrent >= DistToChainRootInInputPose)
160   Завершает вызов без значения
164 Объявляет — const float DeltaSquash = DistToChainRootInInputPose - DistToSubRootCurrent;
165 Объявляет — float SquashPercent = DeltaSquash / DistToChainRootInInputPose;
166 Записывает в SquashPercent значение PBIK::CircularEaseOut(SquashPercent)
167 Если (FMath::IsNearlyZero(SquashPercent))
169   Завершает вызов без значения
173 Объявляет — const FBone* Parent = Bone->Parent;
174 Цикл с условием — while (Parent && Parent->bIsSolved)
176   Объявляет — FRigidBody* Body = Parent->Body;
177   Если (Body->J.bUsePreferredAngles)
179     Объявляет — const FRigidBody* CurrentParent = Body->GetParentBody();
180     Объявляет — FQuat CurrentLocalRotation = CurrentParent ? CurrentParent->Rotation.Inverse() * Body->Rotation : Body->Rotation;
181     Объявляет — FQuat InitialLocalRotation = CurrentParent ? CurrentParent->InitialRotation.Inverse() * Body->InitialRotation : Body->InitialRotation;
182     Объявляет — FQuat LocalOffsetRotation = CurrentLocalRotation * InitialLocalRotation.Inverse();
183     Объявляет — const FRotator AnglesFromInput = LocalOffsetRotation.Rotator();
184     Объявляет — const FRotator PreferredAngles = Body->J.PreferredAngles * SquashPercent;
186     Объявляет — auto CalcDeltaAngle = [](double PreferredAngle, double InputAngle) -> double { if (FMath::Abs(PreferredAngle) <= SMALL_NUMBER) { return 0.f; // apply no delta, preferred angle was unset at 0 } // if the target angle is greater than the input pose, return a delta if (FMath::Abs(PreferredAngle) > FMath::Abs(InputAngle)) { return PreferredAngle - InputAngle; } // body is already bent more than the preferred angle return 0.f; };
203     Объявляет — FRotator LocalDeltaAngles;
204     Записывает в LocalDeltaAngles.Pitch значение CalcDeltaAngle(PreferredAngles.Pitch, AnglesFromInput.Pitch)
205     Записывает в LocalDeltaAngles.Yaw значение CalcDeltaAngle(PreferredAngles.Yaw, AnglesFromInput.Yaw)
206     Записывает в LocalDeltaAngles.Roll значение CalcDeltaAngle(PreferredAngles.Roll, AnglesFromInput.Roll)
207     Записывает в Body->Rotation значение Body->Rotation * LocalDeltaAngles.Quaternion()
208     Вызывает Body->Rotation.Normalize()
211   Если (Parent == ChainRootBody->Bone)
213     Завершает вызов без значения
216   Записывает в Parent значение Parent->Parent
```

<a id="sym-245304"></a>

## PBIK::FEffector::ApplyPreferredAngles::__anonf8dbbfa00102

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 187 · function

```
double PBIK::FEffector::ApplyPreferredAngles::__anonf8dbbfa00102(double PreferredAngle, double InputAngle)
```

Лямбда AST · строки 187–201

```
186 Захват лямбды — []
188 Если (FMath::Abs(PreferredAngle) <= SMALL_NUMBER)
190   Возвращает 0.f
194 Если (FMath::Abs(PreferredAngle) > FMath::Abs(InputAngle))
196   Возвращает PreferredAngle - InputAngle
200 Возвращает 0.f
```

<a id="sym-245305"></a>

## FPBIKSolver::Solve

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 221 · function

```
void FPBIKSolver::Solve(const FPBIKSolverSettings & InSolverSettings)
```

AST · строки 221–279

```
223 Вызывает SCOPE_CYCLE_COUNTER(STAT_PBIK_Solve)
225 Объявляет — using PBIK::FEffector;
226 Объявляет — using PBIK::FRigidBody;
227 Объявляет — using PBIK::FBone;
228 Объявляет — using PBIK::FBoneSettings;
231 Если (!Initialize())
233   Завершает вызов без значения
239 Перебор — for (FBone& Bone : Bones)
241   Вызывает Bone.UpdateFromInputs()
245 Перебор — for (FRigidBody& Body : Bodies)
247   Вызывает Body.UpdateFromInputs(InSolverSettings)
251 Если (InSolverSettings.RootBehavior == EPBIKRootBehavior::PinToInput)
255   Записывает в SolverRoot->Body->InvMass значение 0.0f
259 Объявляет — constexpr bool bForceUpdate = false;
260 Вызывает UpdateEffectorDepths(bForceUpdate)
263 Перебор — for (FEffector& Effector : Effectors)
265   Вызывает Effector.UpdateFromInputs(*SolverRoot, InSolverSettings.bAllowStretch)
269 Перебор — for (const TSharedPtr<PBIK::FConstraint>& Constraint : Constraints)
271   Вызывает Constraint->UpdateFromInputs()
275 Вызывает UpdateBodies(InSolverSettings)
278 Вызывает UpdateBonesFromBodies()
```

<a id="sym-245306"></a>

## FPBIKSolver::UpdateBodies

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 281 · function

```
void FPBIKSolver::UpdateBodies(const FPBIKSolverSettings & Settings)
```

AST · строки 281–297

```
283 Объявляет — using PBIK::FRigidBody;
287 Вызывает ApplyRootPrePull(Settings.RootBehavior, Settings.PrePullRootSettings)
290 Вызывает ApplyPreferredAngles()
293 Вызывает ApplyPullChainAlpha(Settings.GlobalPullChainAlpha)
296 Вызывает SolveConstraints(Settings)
```

<a id="sym-245307"></a>

## FPBIKSolver::UpdateBonesFromBodies

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 299 · function

```
void FPBIKSolver::UpdateBonesFromBodies()
```

AST · строки 299–365

```
301 Объявляет — using PBIK::FRigidBody;
302 Объявляет — using PBIK::FBone;
303 Объявляет — using PBIK::FEffector;
306 Перебор — for (FBone& Bone : Bones)
309   Если (!Bone.bIsPartOfSolvedBranch)
311     Переходит к следующей итерации — continue;
315   Если (!Bone.bIsSolved && Bone.Parent)
317     Записывает в Bone.Position значение Bone.Parent->Position + Bone.Parent->Rotation * Bone.LocalPositionFromInput
318     Записывает в Bone.Rotation значение Bone.Parent->Rotation * Bone.LocalRotationFromInput
319     Переходит к следующей итерации — continue;
323   Если (Bone.Body)
325     Записывает в Bone.Position значение Bone.Body->Position + Bone.Body->Rotation * Bone.Body->BoneLocalPosition
326     Записывает в Bone.Rotation значение Bone.Body->Rotation
330   Если (Bone.EffectorIndex != INDEX_NONE)
333     Объявляет — const FEffector& Effector = Effectors[Bone.EffectorIndex];
338     Если (!Bone.Body)
340       Если (Bone.Parent)
342         Записывает в Bone.Position значение Bone.Parent->Position + Bone.Parent->Rotation * Bone.LocalPositionFromInput
344       Иначе
347         Записывает в Bone.Position значение Effector.PositionFinal
352     Если (FMath::IsNearlyEqual(Effector.Settings.PinRotation, 1.0f))
354       Записывает в Bone.Rotation значение Effector.RotationFinal
356     Иначе
359       Объявляет — const FQuat RotationWithoutEffector = Bone.Parent ? Bone.Parent->Rotation * Bone.LocalRotationFromInput : Bone.Rotation;
360       Объявляет — const float RotAmount = FMath::Clamp(Effector.Settings.PinRotation, 0.0f, 1.0f);
361       Записывает в Bone.Rotation значение FQuat::FastLerp(RotationWithoutEffector, Effector.RotationFinal, RotAmount).GetNormalized()
```

<a id="sym-245308"></a>

## FPBIKSolver::ApplyRootPrePull

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 367 · function

```
void FPBIKSolver::ApplyRootPrePull(const EPBIKRootBehavior RootBehavior,const FRootPrePullSettings & PrePullSettings)
```

AST · строки 367–422

```
369 Объявляет — using PBIK::FEffector;
370 Объявляет — using PBIK::FRigidBody;
372 Если (RootBehavior != EPBIKRootBehavior::PrePull)
374   Завершает вызов без значения
378 Объявляет — TArray<FVector, TInlineAllocator<8>> InitialPoints;
379 Объявляет — TArray<FVector, TInlineAllocator<8>> CurrentPoints;
380 Вызывает InitialPoints.Reserve(Effectors.Num())
381 Вызывает CurrentPoints.Reserve(Effectors.Num())
382 Перебор — for (FEffector& Effector : Effectors)
384   Вызывает InitialPoints.Add(Effector.PositionOrig)
385   Вызывает CurrentPoints.Add(Effector.PositionFinal)
389 Объявляет — FVector InitialCentroid = FVector::ZeroVector;
390 Объявляет — FVector CurrentCentroid = FVector::ZeroVector;
391 Объявляет — const FQuat RotationOffset = GetRotationFromDeformedPoints( InitialPoints, CurrentPoints, InitialCentroid, CurrentCentroid);
398 Объявляет — FVector PositionOffset = CurrentCentroid - InitialCentroid;
399 Обновляет PositionOffset операцией *= с FVector(PrePullSettings.PositionAlphaX, PrePullSettings.PositionAlphaY, PrePullSettings.PositionAlphaZ)
401 Обновляет PositionOffset операцией *= с PrePullSettings.PositionAlpha
404 Объявляет — const FVector Euler = RotationOffset.Euler() * FVector(PrePullSettings.RotationAlphaX, PrePullSettings.RotationAlphaY, PrePullSettings.RotationAlphaZ);
405 Объявляет — FQuat FinalRotationOffset = FQuat::MakeFromEuler(Euler);
407 Записывает в FinalRotationOffset значение FQuat::FastLerp(FQuat::Identity, FinalRotationOffset, PrePullSettings.RotationAlpha).GetNormalized()
410 Объявляет — const FRigidBody* RootBody = SolverRoot->Body;
411 Объявляет — const FVector RootPosition = RootBody->Position;
412 Объявляет — const FQuat RootRotationInv = RootBody->Rotation.Inverse();
413 Объявляет — const FVector NewRootPosition = RootPosition + PositionOffset;
414 Объявляет — const FQuat NewRootRotation = FinalRotationOffset * RootBody->Rotation;
415 Перебор — for (FRigidBody& Body : Bodies)
417   Объявляет — FVector BodyLocalPos = RootRotationInv * (Body.Position - RootPosition);
418   Объявляет — FQuat LocalRot = RootRotationInv * Body.Rotation;
419   Записывает в Body.Position значение NewRootPosition + (NewRootRotation * BodyLocalPos)
420   Записывает в Body.Rotation значение NewRootRotation * LocalRot
```

<a id="sym-245309"></a>

## FPBIKSolver::ApplyPullChainAlpha

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 424 · function

```
void FPBIKSolver::ApplyPullChainAlpha(const float GlobalPullChainAlpha)
```

AST · строки 424–512

```
426 Объявляет — using PBIK::FEffector;
427 Объявляет — using PBIK::FBone;
428 Объявляет — using PBIK::FRigidBody;
430 Если (FMath::IsNearlyZero(GlobalPullChainAlpha))
432   Завершает вызов без значения
435 Перебор — for (FEffector& Effector : Effectors)
437   Если (!Effector.ChainRootBody)
439     Переходит к следующей итерации — continue;
442   Если (Effector.DistToChainRootAlongBones < SMALL_NUMBER)
444     Переходит к следующей итерации — continue;
447   Если (Effector.Settings.PullChainAlpha < SMALL_NUMBER)
449     Переходит к следующей итерации — continue;
453   Объявляет — FRigidBody* RootBody = Effector.ChainRootBody;
454   Объявляет — FVector ChainStartPosition = RootBody->Position + RootBody->Rotation * RootBody->BoneLocalPosition;
457   Если (RootBody->Effector)
459     Объявляет — const FEffector* RootEffector = RootBody->Effector;
460     Объявляет — FVector RootEffectorDelta = RootEffector->PositionFinal - RootEffector->PositionOrig;
461     Обновляет ChainStartPosition операцией += с RootEffectorDelta
465   Объявляет — FVector ChainVecCurrent;
466   Объявляет — float ChainLenCurrent;
467   Вызывает (Effector.Pin->GetCurrentPinPoint() - ChainStartPosition).ToDirectionAndLength(ChainVecCurrent, ChainLenCurrent)
470   Объявляет — FVector ChainVecNew;
471   Объявляет — float ChainLenNew;
472   Вызывает (Effector.PositionFinal - ChainStartPosition).ToDirectionAndLength(ChainVecNew, ChainLenNew)
474   Объявляет — FQuat ChainDeltaRotation = FQuat::FindBetweenNormals(ChainVecCurrent, ChainVecNew);
475   Объявляет — const float ChainDeltaAlpha = Effector.Settings.PullChainAlpha * Effector.Settings.StrengthAlpha * GlobalPullChainAlpha;
476   Записывает в ChainDeltaRotation значение FQuat::FastLerp(FQuat::Identity, ChainDeltaRotation, ChainDeltaAlpha).GetNormalized()
477   Объявляет — FVector ChainDeltaPosition = ChainVecNew * (ChainLenNew - ChainLenCurrent) * ChainDeltaAlpha;
479   Объявляет — const FBone* Bone = Effector.Bone->Parent;
480   Объявляет — int32 ChainIndex = 0;
481   Объявляет — const float InvChainLength = 1.0f / Effector.DistToChainRootAlongBones;
482   Цикл с условием — while (Bone)
485     Если (!Bone->Body->IsPositionLocked())
488       Объявляет — const FVector BodyRelativeToChain = Bone->Body->Position - ChainStartPosition;
489       Объявляет — const FVector RotatedBodyPos = ChainStartPosition + ChainDeltaRotation.RotateVector(BodyRelativeToChain);
490       Записывает в Bone->Body->Position значение RotatedBodyPos
493       Объявляет — const float Strength = 1.0f - (Effector.DistancesFromEffector[ChainIndex] * InvChainLength);
494       Обновляет Bone->Body->Position операцией += с ChainDeltaPosition * Strength
498     Если (!Bone->Body->IsRotationLocked())
500       Записывает в Bone->Body->Rotation значение ChainDeltaRotation * Bone->Body->Rotation
503     Если (Bone->Body == RootBody)
505       Выходит из ближайшего цикла или switch — break;
508     Записывает в Bone значение Bone->Parent
509     Операция — ++ChainIndex
```

<a id="sym-245310"></a>

## FPBIKSolver::ApplyPreferredAngles

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 514 · function

```
void FPBIKSolver::ApplyPreferredAngles()
```

AST · строки 514–529

```
517 Объявляет — using PBIK::FEffector;
518 Перебор — for (FEffector& Effector : Effectors)
520   Вызывает Effector.ApplyPreferredAngles()
524 Цикл — for (int32 C = Constraints.Num() - 1; C >= 0; --C)
526   Объявляет — constexpr float FullAmount = 1.0f;
527   Вызывает Constraints[C]->RemoveStretch(FullAmount)
```

<a id="sym-245311"></a>

## FPBIKSolver::SolveConstraints

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 531 · function

```
void FPBIKSolver::SolveConstraints(const FPBIKSolverSettings & InSolverSettings)
```

AST · строки 531–605

```
533 Объявляет — using PBIK::FRigidBody;
535 Объявляет — auto RunConstraintPass = [this, &InSolverSettings](int32 CurrentIteration, int32 MaxIterations) { // solve all constraints for (const TSharedPtr<PBIK::FConstraint>& Constraint : Constraints) { Constraint->Solve(InSolverSettings); } // on final iteration, run FinalPass if (CurrentIteration == MaxIterations - 1) { // iterate in root-to-leaf order to force exact rotation limits for (int32 C = Constraints.Num() - 1; C >= 0; --C) { Constraints[C]->FinalPass(); } } // do post-pass to remove stretch if (!InSolverSettings.bAllowStretch) { const float StretchAmount = FMath::Min(1.0f, static_cast<float>(CurrentIteration+1) / (MaxIterations / 2.0f)); // iterate in reverse order (root to leaf) for (int32 C = Constraints.Num() - 1; C >= 0; --C) { Constraints[C]->RemoveStretch(StretchAmount); } } };
565 Объявляет — auto RunSubIterations = [this, &RunConstraintPass, &InSolverSettings]() { // run pre-pass where we lock everything not in a sub-chain if (!bHasSubChains || InSolverSettings.SubIterations <= 0) { return; } // first lock all the bodies not in a sub chain for (FRigidBody& Body : Bodies) { Body.bIsLockedBySubSolve = !Body.bIsPartOfSubChain; } // solve all constraints (locked constraints are skipped in this pass) for (int32 I = 0; I < InSolverSettings.SubIterations; ++I) { RunConstraintPass(I, InSolverSettings.SubIterations); } // unlock all bodies so we can proceed with normal constraint solve for (FRigidBody& Body : Bodies) { Body.bIsLockedBySubSolve = false; } };
591 Объявляет — auto RunMainIterations = [this, &RunConstraintPass, &InSolverSettings]() { // run main constraint pass for (int32 I = 0; I < InSolverSettings.Iterations; ++I) { RunConstraintPass(I, InSolverSettings.Iterations); } };
601 Вызывает RunSubIterations()
604 Вызывает RunMainIterations()
```

<a id="sym-245312"></a>

## FPBIKSolver::SolveConstraints::__anonf8dbbfa00202

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 536 · function

```
FPBIKSolver::SolveConstraints::__anonf8dbbfa00202(int32 CurrentIteration, int32 MaxIterations)
```

Лямбда AST · строки 536–563

```
535 Захват лямбды — [this, &InSolverSettings]
538 Перебор — for (const TSharedPtr<PBIK::FConstraint>& Constraint : Constraints)
540   Вызывает Constraint->Solve(InSolverSettings)
544 Если (CurrentIteration == MaxIterations - 1)
547   Цикл — for (int32 C = Constraints.Num() - 1; C >= 0; --C)
549     Вызывает Constraints[C]->FinalPass()
554 Если (!InSolverSettings.bAllowStretch)
556   Объявляет — const float StretchAmount = FMath::Min(1.0f, static_cast<float>(CurrentIteration+1) / (MaxIterations / 2.0f));
558   Цикл — for (int32 C = Constraints.Num() - 1; C >= 0; --C)
560     Вызывает Constraints[C]->RemoveStretch(StretchAmount)
```

<a id="sym-245313"></a>

## FPBIKSolver::SolveConstraints::__anonf8dbbfa00302

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 566 · function

```
FPBIKSolver::SolveConstraints::__anonf8dbbfa00302()
```

Лямбда AST · строки 566–589

```
565 Захват лямбды — [this, &RunConstraintPass, &InSolverSettings]
568 Если (!bHasSubChains || InSolverSettings.SubIterations <= 0)
570   Завершает вызов без значения
573 Перебор — for (FRigidBody& Body : Bodies)
575   Записывает в Body.bIsLockedBySubSolve значение !Body.bIsPartOfSubChain
579 Цикл — for (int32 I = 0; I < InSolverSettings.SubIterations; ++I)
581   Вызывает RunConstraintPass(I, InSolverSettings.SubIterations)
585 Перебор — for (FRigidBody& Body : Bodies)
587   Записывает в Body.bIsLockedBySubSolve значение false
```

<a id="sym-245314"></a>

## FPBIKSolver::SolveConstraints::__anonf8dbbfa00402

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 592 · function

```
FPBIKSolver::SolveConstraints::__anonf8dbbfa00402()
```

Лямбда AST · строки 592–598

```
591 Захват лямбды — [this, &RunConstraintPass, &InSolverSettings]
594 Цикл — for (int32 I = 0; I < InSolverSettings.Iterations; ++I)
596   Вызывает RunConstraintPass(I, InSolverSettings.Iterations)
```

<a id="sym-245315"></a>

## FPBIKSolver::Initialize

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 607 · function

```
bool FPBIKSolver::Initialize()
```

AST · строки 607–636

```
609 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/FBIK"))
611 Если (bReadyToSimulate)
613   Возвращает true
616 Записывает в bReadyToSimulate значение false
618 Если (!InitBones())
620   Возвращает false
623 Если (!InitBodies())
625   Возвращает false
628 Если (!InitConstraints())
630   Возвращает false
633 Записывает в bReadyToSimulate значение true
635 Возвращает true
```

<a id="sym-245316"></a>

## FPBIKSolver::InitBones

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 638 · function

```
bool FPBIKSolver::InitBones()
```

AST · строки 638–763

```
640 Объявляет — using PBIK::FEffector;
641 Объявляет — using PBIK::FBone;
643 Если (Bones.IsEmpty())
645   Вызывает UE_LOGF(LogPBIKSolver, Warning, "PBIK: no bones added to solver. Cannot initialize.")
646   Возвращает false
649 Если (Effectors.IsEmpty())
651   Вызывает UE_LOGF(LogPBIKSolver, Warning, "PBIK: no effectors added to solver. Cannot initialize.")
652   Возвращает false
656 Объявляет — int32 NumSolverRoots = 0;
657 Перебор — for (FBone& Bone : Bones)
659   Если (Bone.bIsSolverRoot)
661     Записывает в SolverRoot значение &Bone
662     Операция — ++NumSolverRoots
666 Если (!SolverRoot)
668   Вызывает UE_LOGF(LogPBIKSolver, Warning, "PBIK: root bone not set or not found. Cannot initialize.")
669   Возвращает false
672 Если (NumSolverRoots > 1)
674   Вызывает UE_LOGF(LogPBIKSolver, Warning, "PBIK: more than 1 bone was marked as solver root. Cannot initialize.")
675   Возвращает false
679 Перебор — for (FBone& Bone : Bones)
682   Если (Bone.ParentIndex == -1)
684     Переходит к следующей итерации — continue;
688   Объявляет — const bool bIndexInRange = Bone.ParentIndex >= 0 && Bone.ParentIndex < Bones.Num();
689   Если (!bIndexInRange)
691     Вызывает UE_LOGF(LogPBIKSolver, Warning, "PBIK: bone found with invalid parent index. Cannot initialize.")
692     Возвращает false
696   Записывает в Bone.Parent значение &Bones[Bone.ParentIndex]
700 Перебор — for (FBone& Bone : Bones)
702   Если (Bone.bIsSolverRoot)
704     Записывает в Bone.bIsPartOfSolvedBranch значение true
705     Переходит к следующей итерации — continue;
708   Объявляет — FBone* CurrentParent = Bone.Parent;
709   Цикл с условием — while (CurrentParent)
711     Если (CurrentParent->bIsSolverRoot)
713       Записывает в Bone.bIsPartOfSolvedBranch значение true
714       Выходит из ближайшего цикла или switch — break;
716     Записывает в CurrentParent значение CurrentParent->Parent
721 Перебор — for (const FEffector& Effector : Effectors)
723   Объявляет — FBone* CurrentBone = Effector.Bone;
724   Записывает в CurrentBone->bIsSolved значение true
725   Цикл с условием — while (CurrentBone)
727     Если (CurrentBone->bIsSolverRoot)
729       Записывает в CurrentBone->bIsSolved значение true
730       Выходит из ближайшего цикла или switch — break;
732     Записывает в CurrentBone->bIsSolved значение true
733     Записывает в CurrentBone значение CurrentBone->Parent
738 Перебор — for (FBone& Parent : Bones)
740   Перебор — for (FBone& Child : Bones)
742     Если (Child.bIsSolved && Child.Parent == &Parent)
744       Вызывает Parent.Children.Add(&Child)
750 Перебор — for (FBone& Bone : Bones)
752   Записывает в Bone.bIsSubRoot значение Bone.Children.Num() > 1 || Bone.bIsSolverRoot || Bone.EffectorIndex != INDEX_NONE
756 Перебор — for (FBone& Bone : Bones)
758   Объявляет — const FQuat LocalRotation = Bone.Parent ? Bone.Parent->Rotation.Inverse() * Bone.Rotation : Bone.Rotation;
759   Записывает в Bone.LocalRotationInitial значение LocalRotation.Rotator()
762 Возвращает true
```

<a id="sym-245317"></a>

## FPBIKSolver::InitBodies

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 765 · function

```
bool FPBIKSolver::InitBodies()
```

AST · строки 765–813

```
767 Объявляет — using PBIK::FEffector;
768 Объявляет — using PBIK::FRigidBody;
769 Объявляет — using PBIK::FBone;
771 Вызывает Bodies.Empty()
774 Перебор — for (const FEffector& Effector : Effectors)
776   Объявляет — FBone* NextBone = Effector.Bone;
777   Цикл с условием — while (true)
779     Объявляет — FBone* BodyBone = NextBone->bIsSolverRoot ? NextBone : NextBone->Parent;
780     Если (!BodyBone)
782       Вызывает UE_LOGF(LogPBIKSolver, Warning, "PBIK: effector is on bone that is not on or below root bone.")
783       Возвращает false
786     Вызывает AddBodyForBone(BodyBone)
788     Записывает в NextBone значение BodyBone
789     Если (NextBone == SolverRoot)
791       Выходит из ближайшего цикла или switch — break;
797 Перебор — for (FRigidBody& Body : Bodies)
799   Вызывает Body.Initialize(SolverRoot)
803 Вызывает Bodies.Sort()
804 Вызывает Algo::Reverse(Bodies)
807 Перебор — for (FRigidBody& Body : Bodies)
809   Записывает в Body.Bone->Body значение &Body
812 Возвращает true
```

<a id="sym-245318"></a>

## FPBIKSolver::AddBodyForBone

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 815 · function

```
void FPBIKSolver::AddBodyForBone(PBIK::FBone * Bone)
```

AST · строки 815–826

```
817 Объявляет — using PBIK::FRigidBody;
818 Перебор — for (const FRigidBody& Body : Bodies)
820   Если (Body.Bone == Bone)
822     Завершает вызов без значения
825 Вызывает Bodies.Emplace(Bone)
```

<a id="sym-245319"></a>

## FPBIKSolver::InitConstraints

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 828 · function

```
bool FPBIKSolver::InitConstraints()
```

AST · строки 828–876

```
830 Объявляет — using PBIK::FEffector;
831 Объявляет — using PBIK::FBone;
832 Объявляет — using PBIK::FRigidBody;
833 Объявляет — using PBIK::FPinConstraint;
834 Объявляет — using PBIK::FJointConstraint;
836 Вызывает Constraints.Empty()
840 Перебор — for (FEffector& Effector : Effectors)
842   Объявляет — const FBone* BodyBone = Effector.Bone->bIsSolverRoot ? Effector.Bone : Effector.Bone->Parent;
843   Если (!BodyBone)
845     Вызывает UE_LOGF(LogPBIKSolver, Warning, "PBIK: effector is on bone that does not have a parent.")
846     Возвращает false
849   Объявляет — FRigidBody* Body = BodyBone->Body;
850   Объявляет — TSharedPtr<FPinConstraint> Constraint = MakeShared<FPinConstraint>(Body, Effector.Bone);
851   Записывает в Effector.Pin значение Constraint.Get()
852   Записывает в Body->Effector значение &Effector
853   Записывает в Body->Pin значение Constraint.Get()
854   Вызывает Constraints.Add(Constraint)
859 Перебор — for (FRigidBody& Body : Bodies)
861   Объявляет — FRigidBody* ParentBody = Body.GetParentBody();
862   Если (!ParentBody)
864     Переходит к следующей итерации — continue;
867   Объявляет — TSharedPtr<FJointConstraint> Constraint = MakeShared<FJointConstraint>(ParentBody, &Body);
868   Вызывает Constraints.Add(Constraint)
872 Объявляет — constexpr bool bForceUpdate = true;
873 Вызывает UpdateEffectorDepths(bForceUpdate)
875 Возвращает true
```

<a id="sym-245320"></a>

## FPBIKSolver::UpdateEffectorDepths

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 878 · function

```
void FPBIKSolver::UpdateEffectorDepths(bool bForceUpdate)
```

AST · строки 878–914

```
880 Объявляет — using PBIK::FEffector;
881 Объявляет — using PBIK::FBone;
882 Объявляет — using PBIK::FRigidBody;
886 Объявляет — bool bIsEffectorDepthDirty = false;
887 Записывает в bHasSubChains значение false
888 Перебор — for (const FEffector& Effector : Effectors)
890   Если (bForceUpdate || (Effector.ChainDepthInitializedWith != Effector.Settings.ChainDepth))
892     Записывает в bIsEffectorDepthDirty значение true
894   Если (Effector.Settings.ChainDepth > 0)
896     Записывает в bHasSubChains значение true
900 Если (bIsEffectorDepthDirty)
903   Перебор — for (FRigidBody& Body : Bodies)
905     Записывает в Body.bIsPartOfSubChain значение false
906     Записывает в Body.bIsLockedBySubSolve значение false
909   Перебор — for (FEffector& EffectorToUpdate : Effectors)
911     Вызывает EffectorToUpdate.UpdateChainStates()
```

<a id="sym-245321"></a>

## FPBIKSolver::GetDebugDraw

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 916 · function

```
PBIK::FDebugDraw * FPBIKSolver::GetDebugDraw()
```

AST · строки 916–920

```
918 Записывает в DebugDraw.Solver значение this
919 Возвращает &DebugDraw
```

<a id="sym-245322"></a>

## FPBIKSolver::Reset

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 922 · function

```
void FPBIKSolver::Reset()
```

AST · строки 922–932

```
924 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/FBIK"))
926 Записывает в bReadyToSimulate значение false
927 Записывает в SolverRoot значение nullptr
928 Вызывает Bodies.Reset()
929 Вызывает Bones.Reset()
930 Вызывает Constraints.Reset()
931 Вызывает Effectors.Reset()
```

<a id="sym-245323"></a>

## FPBIKSolver::IsReadyToSimulate

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 934 · function

```
bool FPBIKSolver::IsReadyToSimulate() const
```

AST · строки 934–937

```
936 Возвращает bReadyToSimulate
```

<a id="sym-245324"></a>

## FPBIKSolver::AddBone

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 939 · function

```
int32 FPBIKSolver::AddBone(const FName Name,const int32 ParentIndex,const FVector & InOrigPosition,const FQuat & InOrigRotation,bool bIsSolverRoot)
```

Возвращает результат Bones.Emplace с аргументами Name, ParentIndex, InOrigPosition, InOrigRotation, bIsSolverRoot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 939–947

```
946 Возвращает Bones.Emplace(Name, ParentIndex, InOrigPosition, InOrigRotation, bIsSolverRoot)
```

<a id="sym-245325"></a>

## FPBIKSolver::AddEffector

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 949 · function

```
int32 FPBIKSolver::AddEffector(const FName BoneName)
```

AST · строки 949–962

```
951 Перебор — for (PBIK::FBone& Bone : Bones)
953   Если (Bone.Name == BoneName)
955     Объявляет — const int32 NewEffectorIndex = Effectors.Emplace(&Bone);
956     Записывает в Bone.EffectorIndex значение NewEffectorIndex
957     Возвращает NewEffectorIndex
961 Возвращает -1
```

<a id="sym-245326"></a>

## FPBIKSolver::SetBoneTransform

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 964 · function

```
void FPBIKSolver::SetBoneTransform(const int32 Index,const FTransform & InTransform)
```

AST · строки 964–972

```
968 Вызывает check(Index >= 0 && Index < Bones.Num())
969 Записывает в Bones[Index].Position значение InTransform.GetLocation()
970 Записывает в Bones[Index].Rotation значение InTransform.GetRotation()
971 Записывает в Bones[Index].Scale значение InTransform.GetScale3D()
```

<a id="sym-245327"></a>

## FPBIKSolver::GetBoneSettings

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 974 · function

```
PBIK::FBoneSettings * FPBIKSolver::GetBoneSettings(const int32 Index)
```

AST · строки 974–996

```
977 Если (!ensureMsgf(bReadyToSimulate, TEXT("PBIK: trying to access Bone Settings before Solver is initialized.")))
979   Возвращает nullptr
982 Если (!ensureMsgf(Bones.IsValidIndex(Index), TEXT("PBIK: trying to access Bone Settings with invalid bone index.")))
984   Возвращает nullptr
987 Если (!Bones[Index].Body)
992   Возвращает nullptr
995 Возвращает &Bones[Index].Body->J
```

<a id="sym-245328"></a>

## FPBIKSolver::GetBoneGlobalTransform

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 998 · function

```
void FPBIKSolver::GetBoneGlobalTransform(const int32 Index,FTransform & OutTransform)
```

AST · строки 998–1005

```
1000 Вызывает check(Index >= 0 && Index < Bones.Num())
1001 Объявляет — const PBIK::FBone& Bone = Bones[Index];
1002 Вызывает OutTransform.SetLocation(Bone.Position)
1003 Вызывает OutTransform.SetRotation(Bone.Rotation)
1004 Вызывает OutTransform.SetScale3D(Bone.Scale)
```

<a id="sym-245329"></a>

## FPBIKSolver::GetBoneIndex

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 1007 · function

```
int32 FPBIKSolver::GetBoneIndex(FName BoneName) const
```

AST · строки 1007–1010

```
1009 Возвращает Bones.IndexOfByPredicate([&BoneName](const PBIK::FBone& Bone) { return Bone.Name == BoneName; })
```

<a id="sym-245330"></a>

## FPBIKSolver::GetBoneIndex::__anonf8dbbfa00502

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 1009 · function

```
FPBIKSolver::GetBoneIndex::__anonf8dbbfa00502(const PBIK::FBone& Bone)
```

Лямбда AST · строки 1009–1009

```
1009 Захват лямбды — [&BoneName]
1009 Возвращает Bone.Name == BoneName
```

<a id="sym-245331"></a>

## FPBIKSolver::SetEffectorGoal

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 1012 · function

```
void FPBIKSolver::SetEffectorGoal(const int32 Index,const FVector & InGoalPosition,const FQuat & InGoalRotation,const PBIK::FEffectorSettings & InSettings)
```

AST · строки 1012–1020

```
1018 Вызывает check(Index >= 0 && Index < Effectors.Num())
1019 Вызывает Effectors[Index].SetGoal(InGoalPosition, InGoalRotation, InSettings)
```

<a id="sym-245332"></a>

## FPBIKSolver::GetRotationFromDeformedPoints

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/Core/PBIKSolver.cpp, строка 1025 · function

```
FQuat FPBIKSolver::GetRotationFromDeformedPoints(const TArrayView<FVector> & InInitialPoints,const TArrayView<FVector> & InCurrentPoints,FVector & OutInitialCentroid,FVector & OutCurrentCentroid)
```

AST · строки 1025–1099

```
1031 Вызывает check(InInitialPoints.Num() == InCurrentPoints.Num())
1034 Если (InInitialPoints.Num() <= 1)
1036   Записывает в OutInitialCentroid значение (InInitialPoints.Num() == 1) ? InInitialPoints[0] : FVector::ZeroVector
1037   Записывает в OutCurrentCentroid значение (InCurrentPoints.Num() == 1) ? InCurrentPoints[0] : FVector::ZeroVector
1038   Возвращает FQuat::Identity
1042 Записывает в OutInitialCentroid значение FVector::ZeroVector
1043 Записывает в OutCurrentCentroid значение FVector::ZeroVector
1044 Цикл — for (int32 PointIndex=0; PointIndex<InInitialPoints.Num(); ++PointIndex)
1046   Обновляет OutInitialCentroid операцией += с InInitialPoints[PointIndex]
1047   Обновляет OutCurrentCentroid операцией += с InCurrentPoints[PointIndex]
1051 Объявляет — const float InvNumEffectors = 1.0f / static_cast<float>(InInitialPoints.Num());
1052 Обновляет OutInitialCentroid операцией *= с InvNumEffectors
1053 Обновляет OutCurrentCentroid операцией *= с InvNumEffectors
1056 Объявляет — FVector DX = FVector::ZeroVector;
1057 Объявляет — FVector DY = FVector::ZeroVector;
1058 Объявляет — FVector DZ = FVector::ZeroVector;
1059 Цикл — for (int32 PointIndex=0; PointIndex<InInitialPoints.Num(); ++PointIndex)
1067   Объявляет — FVector P = (InInitialPoints[PointIndex] - OutInitialCentroid).GetSafeNormal();
1068   Объявляет — FVector Q = (InCurrentPoints[PointIndex] - OutCurrentCentroid).GetSafeNormal();
1071   Обновляет DX операцией += с FVector(P[0]*Q[0], P[0]*Q[1], P[0]*Q[2])
1072   Обновляет DY операцией += с FVector(P[1]*Q[0], P[1]*Q[1], P[1]*Q[2])
1073   Обновляет DZ операцией += с FVector(P[2]*Q[0], P[2]*Q[1], P[2]*Q[2])
1077 Объявляет — FQuat Q = FQuat::Identity;
1078 Объявляет — constexpr int32 MaxIter = 50;
1081 Цикл — for (unsigned int Iter = 0; Iter < MaxIter; Iter++)
1083   Объявляет — FMatrix R = FRotationMatrix::Make(Q);
1084   Объявляет — FVector RCol0(R.M[0][0], R.M[0][1], R.M[0][2]);
1085   Объявляет — FVector RCol1(R.M[1][0], R.M[1][1], R.M[1][2]);
1086   Объявляет — FVector RCol2(R.M[2][0], R.M[2][1], R.M[2][2]);
1087   Объявляет — FVector Omega = RCol0.Cross(DX) + RCol1.Cross(DY) + RCol2.Cross(DZ);
1088   Обновляет Omega операцией *= с 1.0f / (fabs(RCol0.Dot(DX) + RCol1.Dot(DY) + RCol2.Dot(DZ)) + SMALL_NUMBER)
1089   Объявляет — const float W = Omega.Size();
1090   Если (W < SMALL_NUMBER)
1092     Выходит из ближайшего цикла или switch — break;
1094   Записывает в Q значение FQuat(FQuat((1.0 / W) * Omega, W)) * Q
1095   Вызывает Q.Normalize()
1098 Возвращает Q
```

<a id="sym-245333"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/PBIK.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogPBIKSolver)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-245334"></a>

## FPBIKModule::StartupModule

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/PBIK.cpp, строка 10 · function

```
void FPBIKModule::StartupModule()
```

AST · строки 10–13

```
11 Пустое тело функции.
```

<a id="sym-245335"></a>

## FPBIKModule::ShutdownModule

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/PBIK.cpp, строка 15 · function

```
void FPBIKModule::ShutdownModule()
```

AST · строки 15–19

```
16 Пустое тело функции.
```

<a id="sym-245336"></a>

## FRigUnit_PBIK_Execute

Plugins/Experimental/FullBodyIK/Source/PBIK/Private/RigUnit_PBIK.cpp, строка 13 · function

```
FRigUnit_PBIK_Execute()
```

AST с фрагментами · строки 13–204

```
15 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
16 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/FBIK"))
18 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
19 Если (Hierarchy == nullptr)
21   Завершает вызов без значения
25 Объявляет — FHashBuilder HashBuilder;
26 Перебор — for (const FPBIKEffector& Effector : Effectors)
28   Операция — HashBuilder << Effector.Bone
30 Перебор — for (const FPBIKBoneSetting& BoneSetting : BoneSettings)
32   Операция — HashBuilder << BoneSetting.Bone
34 Объявляет — uint32 Hash = HashBuilder.GetHash();
35 Записывает в WorkData.bNeedsInit значение WorkData.bNeedsInit ? true : Hash != WorkData.HashInitializedWith
38 Если (WorkData.bNeedsInit)
40   Вызывает WorkData.BoneSettingToSolverBoneIndex.Reset()
41   Вызывает WorkData.Solver.Reset()
42   Вызывает WorkData.SolverBoneToElementIndex.Reset()
43   Вызывает EffectorSolverIndices.Reset()
46   Объявляет — int NumEffectors = 0;
47   Перебор — for (const FPBIKEffector& Effector : Effectors)
49     Если (Hierarchy->GetIndex(FRigElementKey(Effector.Bone, ERigElementType::Bone)) != INDEX_NONE)
51       Операция — ++NumEffectors
56   Объявляет — bool bHasEffectors = NumEffectors > 0;
57   Объявляет — bool bRootIsAssigned = Root != NAME_None;
58   Если (!(bHasEffectors && bRootIsAssigned))
60     Завершает вызов без значения
64   Объявляет — TArray<FRigBoneElement*> BoneElements = Hierarchy->GetBones(true);
65   Цикл — for (int B = 0; B < BoneElements.Num(); ++B)
67     Вызывает WorkData.SolverBoneToElementIndex.Add(BoneElements[B]->GetIndex())
71   Цикл — for (int B = 0; B < BoneElements.Num(); ++B)
73     Объявляет — FName Name = BoneElements[B]->GetFName();
76     Объявляет — int32 ParentElementIndex = INDEX_NONE;
77     Объявляет — FRigBaseElement* ParentElement = Hierarchy->GetFirstParent(BoneElements[B]);
78     Цикл с условием — while (ParentElement)
80       Если (!ExcludedBones.Contains(ParentElement->GetKey().Name))
82         Записывает в ParentElementIndex значение ParentElement->GetIndex()
83         Выходит из ближайшего цикла или switch — break;
85       Записывает в ParentElement значение Hierarchy->GetFirstParent(ParentElement)
89     Объявляет — int ParentIndex = -1;
90     Цикл — for (int P=0; P<WorkData.SolverBoneToElementIndex.Num(); ++P)
92       Если (WorkData.SolverBoneToElementIndex[P] == ParentElementIndex)
94         Записывает в ParentIndex значение P
95         Выходит из ближайшего цикла или switch — break;
99     Объявляет — const FTransform OrigTransform = Hierarchy->GetTransform(BoneElements[B], ERigTransformType::InitialGlobal);
100     Объявляет — const FVector InOrigPosition = OrigTransform.GetLocation();
101     Объявляет — const FQuat InOrigRotation = OrigTransform.GetRotation();
102     Объявляет — bool bIsRoot = BoneElements[B]->GetFName() == Root;
103     Вызывает WorkData.Solver.AddBone(Name, ParentIndex, InOrigPosition, InOrigRotation, bIsRoot)
107   Перебор — for (const FPBIKEffector& Effector : Effectors)
109     Объявляет — int32 IndexInSolver = WorkData.Solver.AddEffector(Effector.Bone);
110     Вызывает EffectorSolverIndices.Add(IndexInSolver)
114   Если (!WorkData.Solver.Initialize())
116     Вызывает UE_LOGF(LogPBIKSolver, Warning, "PBIK: Solver failed to initialize in '%ls'", *GetPathNameSafe(Hierarchy))
118   Записывает в WorkData.bNeedsInit значение false
119   Записывает в WorkData.HashInitializedWith значение Hash
122 Если (!WorkData.Solver.IsReadyToSimulate())
124   Завершает вызов без значения
127 Если (EffectorSolverIndices.Num() != Effectors.Num())
129   Завершает вызов без значения
133 Цикл — for(int32 BoneIndex = 0; BoneIndex < WorkData.Solver.GetNumBones(); BoneIndex++)
135   Объявляет — const FTransform GlobalTransform = Hierarchy->GetGlobalTransform(WorkData.SolverBoneToElementIndex[BoneIndex]);
136   Вызывает WorkData.Solver.SetBoneTransform(BoneIndex, GlobalTransform)
140 Если (WorkData.BoneSettingToSolverBoneIndex.Num() != BoneSettings.Num())
142   Вызывает WorkData.BoneSettingToSolverBoneIndex.Reset()
143   Цикл с условием — while(WorkData.BoneSettingToSolverBoneIndex.Num() < BoneSettings.Num())
145     Вызывает WorkData.BoneSettingToSolverBoneIndex.Add(INDEX_NONE)
150 Цикл — for (int32 BoneSettingIndex = 0; BoneSettingIndex < BoneSettings.Num(); BoneSettingIndex++)
152   Объявляет — const FPBIKBoneSetting& BoneSetting = BoneSettings[BoneSettingIndex];
154   Если (WorkData.BoneSettingToSolverBoneIndex[BoneSettingIndex] == INDEX_NONE)
156     Записывает в WorkData.BoneSettingToSolverBoneIndex[BoneSettingIndex] значение WorkData.Solver.GetBoneIndex(BoneSetting.Bone)
157     Если (WorkData.BoneSettingToSolverBoneIndex[BoneSettingIndex] == INDEX_NONE)
159       Переходит к следующей итерации — continue;
163   Объявляет — int32 BoneIndex = WorkData.BoneSettingToSolverBoneIndex[BoneSettingIndex];
164   Если (PBIK::FBoneSettings* InternalSettings = WorkData.Solver.GetBoneSettings(BoneIndex))
166     Вызывает BoneSetting.CopyToCoreStruct(*InternalSettings)
171 Цикл — for (int E = 0; E < Effectors.Num(); ++E)
173   Если (EffectorSolverIndices[E] == -1)
175     Переходит к следующей итерации — continue;
178   Объявляет — const FPBIKEffector& Effector = Effectors[E];
179   Объявляет — FVector Position = Effector.Transform.GetLocation();
180   Объявляет — FQuat Rotation = Effector.Transform.GetRotation();
182   Объявляет — PBIK::FEffectorSettings EffectorSettings;
183   Записывает в EffectorSettings.PositionAlpha значение Effector.PositionAlpha
184   Записывает в EffectorSettings.RotationAlpha значение Effector.RotationAlpha
185   Записывает в EffectorSettings.StrengthAlpha значение Effector.StrengthAlpha
186   Записывает в EffectorSettings.ChainDepth значение Effector.ChainDepth
187   Записывает в EffectorSettings.PullChainAlpha значение Effector.PullChainAlpha
188   Записывает в EffectorSettings.PinRotation значение Effector.PinRotation
190   Вызывает WorkData.Solver.SetEffectorGoal(EffectorSolverIndices[E], Position, Rotation, EffectorSettings)
194 Вызывает WorkData.Solver.Solve(Settings)
197 Цикл — for(int32 BoneIndex = 0; BoneIndex < WorkData.Solver.GetNumBones(); BoneIndex++)
199   Объявляет — FTransform NewTransform;
200   Вызывает WorkData.Solver.GetBoneGlobalTransform(BoneIndex, NewTransform)
201   Объявляет — constexpr bool bPropagateTransform = false;
202   Вызывает Hierarchy->SetGlobalTransform(WorkData.SolverBoneToElementIndex[BoneIndex], NewTransform, false, bPropagateTransform)
```

<a id="sym-245337"></a>

## PBIK::FBone::FBone

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKBody.h, строка 39 · prototype

```
PBIK::FBone::FBone(const FName InName,const int32 & InParentIndex,const FVector & InOrigPosition,const FQuat & InOrigRotation,bool bInIsSolverRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-245338"></a>

## PBIK::FBone::HasChild

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKBody.h, строка 46 · prototype

```
bool PBIK::FBone::HasChild(const FBone * Bone)
```

[Разбор связанной реализации](symbols-0246.md#sym-245265)

<a id="sym-245339"></a>

## PBIK::FBone::UpdateFromInputs

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKBody.h, строка 47 · prototype

```
void PBIK::FBone::UpdateFromInputs()
```

[Разбор связанной реализации](symbols-0246.md#sym-245266)

<a id="sym-245340"></a>

## PBIK::FRigidBody::FRigidBody

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKBody.h, строка 106 · prototype

```
PBIK::FRigidBody::FRigidBody(FBone * InBone)
```

[Разбор связанной реализации](symbols-0246.md#sym-245267)

<a id="sym-245341"></a>

## PBIK::FRigidBody::Initialize

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKBody.h, строка 108 · prototype

```
void PBIK::FRigidBody::Initialize(const FBone * SolverRoot)
```

[Разбор связанной реализации](symbols-0246.md#sym-245268)

<a id="sym-245342"></a>

## PBIK::FRigidBody::UpdateFromInputs

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKBody.h, строка 110 · prototype

```
void PBIK::FRigidBody::UpdateFromInputs(const FPBIKSolverSettings & Settings)
```

[Разбор связанной реализации](symbols-0246.md#sym-245269)

<a id="sym-245343"></a>

## PBIK::FRigidBody::UpdateTransformAndMassFromBones

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKBody.h, строка 112 · prototype

```
void PBIK::FRigidBody::UpdateTransformAndMassFromBones()
```

[Разбор связанной реализации](symbols-0246.md#sym-245270)

<a id="sym-245344"></a>

## PBIK::FRigidBody::GetNumBonesToRoot

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKBody.h, строка 114 · prototype

```
int PBIK::FRigidBody::GetNumBonesToRoot() const
```

[Разбор связанной реализации](symbols-0246.md#sym-245271)

<a id="sym-245345"></a>

## PBIK::FRigidBody::GetParentBody

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKBody.h, строка 116 · prototype

```
FRigidBody * PBIK::FRigidBody::GetParentBody() const
```

[Разбор связанной реализации](symbols-0246.md#sym-245272)

<a id="sym-245346"></a>

## PBIK::FRigidBody::IsPositionLocked

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKBody.h, строка 118 · prototype

```
bool PBIK::FRigidBody::IsPositionLocked() const
```

[Разбор связанной реализации](symbols-0246.md#sym-245273)

<a id="sym-245347"></a>

## PBIK::FRigidBody::IsRotationLocked

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKBody.h, строка 120 · prototype

```
bool PBIK::FRigidBody::IsRotationLocked() const
```

[Разбор связанной реализации](symbols-0246.md#sym-245274)

<a id="sym-245348"></a>

## PBIK::FRigidBody::ApplyPushToRotateBody

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKBody.h, строка 122 · prototype

```
void PBIK::FRigidBody::ApplyPushToRotateBody(const FVector & Push,const FVector & Offset)
```

[Разбор связанной реализации](symbols-0246.md#sym-245275)

<a id="sym-245349"></a>

## PBIK::FRigidBody::ApplyPositionDelta

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKBody.h, строка 124 · prototype

```
void PBIK::FRigidBody::ApplyPositionDelta(const FVector & InDeltaP)
```

[Разбор связанной реализации](symbols-0246.md#sym-245276)

<a id="sym-245350"></a>

## PBIK::FRigidBody::ApplyRotationDelta

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKBody.h, строка 126 · prototype

```
void PBIK::FRigidBody::ApplyRotationDelta(const FQuat & InDelta)
```

[Разбор связанной реализации](symbols-0246.md#sym-245277)

<a id="sym-245351"></a>

## PBIK::operator <

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKBody.h, строка 130 · function

```
bool PBIK::operator <(const FRigidBody & Lhs,const FRigidBody & Rhs)
```

AST · строки 130–133

```
132 Возвращает Lhs.GetNumBonesToRoot() < Rhs.GetNumBonesToRoot()
```

<a id="sym-245352"></a>

## PBIK::FConstraint::Solve

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 18 · prototype

```
void PBIK::FConstraint::Solve(const FPBIKSolverSettings & Settings)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-245353"></a>

## PBIK::FConstraint::RemoveStretch

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 19 · function

```
void PBIK::FConstraint::RemoveStretch(const float Percent)
```

Границы Ctags · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-245354"></a>

## PBIK::FConstraint::FinalPass

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 20 · function

```
void PBIK::FConstraint::FinalPass()
```

Границы Ctags · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-245355"></a>

## PBIK::FConstraint::UpdateFromInputs

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 21 · function

```
void PBIK::FConstraint::UpdateFromInputs()
```

Границы Ctags · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-245356"></a>

## PBIK::FJointConstraint::FJointConstraint

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 58 · prototype

```
PBIK::FJointConstraint::FJointConstraint(FRigidBody * InA,FRigidBody * InB)
```

[Разбор связанной реализации](symbols-0246.md#sym-245278)

<a id="sym-245357"></a>

## PBIK::FJointConstraint::~FJointConstraint

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 60 · prototype

```
PBIK::FJointConstraint::~FJointConstraint()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-245358"></a>

## PBIK::FJointConstraint::Solve

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 62 · prototype

```
void PBIK::FJointConstraint::Solve(const FPBIKSolverSettings & Settings)
```

[Разбор связанной реализации](symbols-0246.md#sym-245279)

<a id="sym-245359"></a>

## PBIK::FJointConstraint::RemoveStretch

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 64 · prototype

```
void PBIK::FJointConstraint::RemoveStretch(const float Percent)
```

[Разбор связанной реализации](symbols-0246.md#sym-245280)

<a id="sym-245360"></a>

## PBIK::FJointConstraint::FinalPass

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 66 · prototype

```
void PBIK::FJointConstraint::FinalPass()
```

[Разбор связанной реализации](symbols-0246.md#sym-245281)

<a id="sym-245361"></a>

## PBIK::FJointConstraint::UpdateFromInputs

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 68 · prototype

```
void PBIK::FJointConstraint::UpdateFromInputs()
```

[Разбор связанной реализации](symbols-0246.md#sym-245282)

<a id="sym-245362"></a>

## PBIK::FJointConstraint::GetPositionCorrection

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 72 · prototype

```
FVector PBIK::FJointConstraint::GetPositionCorrection(FVector & OutBodyToA,FVector & OutBodyToB) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245283)

<a id="sym-245363"></a>

## PBIK::FJointConstraint::ApplyRotationCorrection

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 74 · prototype

```
void PBIK::FJointConstraint::ApplyRotationCorrection(FQuat DeltaQ) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245284)

<a id="sym-245364"></a>

## PBIK::FJointConstraint::UpdateJointLimits

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 76 · prototype

```
void PBIK::FJointConstraint::UpdateJointLimits()
```

[Разбор связанной реализации](symbols-0246.md#sym-245285)

<a id="sym-245365"></a>

## PBIK::FJointConstraint::RotateWithinLimits

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 78 · prototype

```
void PBIK::FJointConstraint::RotateWithinLimits(float MinAngle,float MaxAngle,float CurrentAngle,FVector RotAxis,FVector CurVec,FVector RefVec) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245287)

<a id="sym-245366"></a>

## PBIK::FJointConstraint::RotateToAlignAxes

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 86 · prototype

```
void PBIK::FJointConstraint::RotateToAlignAxes(const FVector & AxisA,const FVector & AxisB) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245286)

<a id="sym-245367"></a>

## PBIK::FJointConstraint::UpdateLocalRotateAxes

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 88 · prototype

```
void PBIK::FJointConstraint::UpdateLocalRotateAxes(bool bX,bool bY,bool bZ)
```

[Разбор связанной реализации](symbols-0246.md#sym-245288)

<a id="sym-245368"></a>

## PBIK::FJointConstraint::DecomposeRotationAngles

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 90 · prototype

```
void PBIK::FJointConstraint::DecomposeRotationAngles()
```

[Разбор связанной реализации](symbols-0246.md#sym-245289)

<a id="sym-245369"></a>

## PBIK::FJointConstraint::SignedAngleBetweenNormals

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 92 · prototype

```
float PBIK::FJointConstraint::SignedAngleBetweenNormals(const FVector & From,const FVector & To,const FVector & Axis) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245290)

<a id="sym-245370"></a>

## PBIK::FPinConstraint::FPinConstraint

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 112 · prototype

```
PBIK::FPinConstraint::FPinConstraint(FRigidBody * InBody,FBone * InPinBone)
```

[Разбор связанной реализации](symbols-0246.md#sym-245291)

<a id="sym-245371"></a>

## PBIK::FPinConstraint::~FPinConstraint

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 114 · prototype

```
PBIK::FPinConstraint::~FPinConstraint()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-245372"></a>

## PBIK::FPinConstraint::Solve

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 116 · prototype

```
void PBIK::FPinConstraint::Solve(const FPBIKSolverSettings & Settings)
```

[Разбор связанной реализации](symbols-0246.md#sym-245292)

<a id="sym-245373"></a>

## PBIK::FPinConstraint::UpdateFromInputs

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 118 · prototype

```
void PBIK::FPinConstraint::UpdateFromInputs()
```

[Разбор связанной реализации](symbols-0246.md#sym-245295)

<a id="sym-245374"></a>

## PBIK::FPinConstraint::SetGoal

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 120 · prototype

```
void PBIK::FPinConstraint::SetGoal(const FVector & InGoalPosition,const FQuat & InGoalRotation,const float InAlpha)
```

[Разбор связанной реализации](symbols-0246.md#sym-245293)

<a id="sym-245375"></a>

## PBIK::FPinConstraint::GetCurrentPinPoint

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 122 · prototype

```
FVector PBIK::FPinConstraint::GetCurrentPinPoint() const
```

[Разбор связанной реализации](symbols-0246.md#sym-245294)

<a id="sym-245376"></a>

## PBIK::FPinConstraint::GetPositionCorrection

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKConstraint.h, строка 126 · prototype

```
FVector PBIK::FPinConstraint::GetPositionCorrection(FVector & OutBodyToPinPoint) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245296)

<a id="sym-245377"></a>

## PBIK::FDebugLine::FDebugLine

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKDebug.h, строка 16 · function

```
PBIK::FDebugLine::FDebugLine(const FVector & InA,const FVector & InB)
```

AST · строки 16–20

```
18 Записывает в A значение InA
19 Записывает в B значение InB
```

<a id="sym-245378"></a>

## PBIK::FDebugDraw::GetDebugLinesForBodies

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKDebug.h, строка 27 · prototype

```
void PBIK::FDebugDraw::GetDebugLinesForBodies(TArray<FDebugLine> & OutLines)
```

Реализация для этой записи пока не установлена.

<a id="sym-245379"></a>

## PBIK::QuarticEaseOut

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 23 · function

```
float PBIK::QuarticEaseOut(const float & Input)
```

AST · строки 23–23

```
23 Возвращает (FMath::Pow(Input-1.0f, 4.0f) * -1.0f) + 1.0f
```

<a id="sym-245380"></a>

## PBIK::CircularEaseOut

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 25 · function

```
float PBIK::CircularEaseOut(const float & Input)
```

AST · строки 25–25

```
25 Возвращает FMath::Sqrt(1.0f - FMath::Pow(Input - 1.0f, 2.0f))
```

<a id="sym-245381"></a>

## PBIK::SquaredEaseOut

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 27 · function

```
float PBIK::SquaredEaseOut(const float & Input)
```

AST · строки 27–27

```
27 Возвращает (FMath::Pow(Input-1.0f, 2.0f) * -1.0f) + 1.0f
```

<a id="sym-245382"></a>

## PBIK::FEffector::FEffector

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 85 · prototype

```
PBIK::FEffector::FEffector(FBone * InBone)
```

[Разбор связанной реализации](symbols-0246.md#sym-245297)

<a id="sym-245383"></a>

## PBIK::FEffector::SetGoal

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 87 · prototype

```
void PBIK::FEffector::SetGoal(const FVector & InPositionGoal,const FQuat & InRotationGoal,const FEffectorSettings & InSettings)
```

[Разбор связанной реализации](symbols-0246.md#sym-245298)

<a id="sym-245384"></a>

## PBIK::FEffector::UpdateChainStates

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 92 · prototype

```
void PBIK::FEffector::UpdateChainStates()
```

[Разбор связанной реализации](symbols-0246.md#sym-245299)

<a id="sym-245385"></a>

## PBIK::FEffector::UpdateFromInputs

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 93 · prototype

```
void PBIK::FEffector::UpdateFromInputs(const FBone & InSolverRoot,const bool bAllowStretch)
```

[Разбор связанной реализации](symbols-0246.md#sym-245300)

<a id="sym-245386"></a>

## PBIK::FEffector::CalculateDistanceToChainRoot

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 94 · prototype

```
float PBIK::FEffector::CalculateDistanceToChainRoot() const
```

[Разбор связанной реализации](symbols-0246.md#sym-245301)

<a id="sym-245387"></a>

## PBIK::FEffector::CalculateDistanceToSolveRootAlongBones

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 95 · prototype

```
float PBIK::FEffector::CalculateDistanceToSolveRootAlongBones() const
```

[Разбор связанной реализации](symbols-0246.md#sym-245302)

<a id="sym-245388"></a>

## PBIK::FEffector::ApplyPreferredAngles

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 96 · prototype

```
void PBIK::FEffector::ApplyPreferredAngles() const
```

[Разбор связанной реализации](symbols-0246.md#sym-245303)

<a id="sym-245389"></a>

## FPBIKSolver::operator =

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 205 · function

```
FPBIKSolver & FPBIKSolver::operator =(const FPBIKSolver &)
```

Границы Ctags · строки 205–209

```
207 Записывает в bReadyToSimulate значение false
208 Возвращает *this
```

<a id="sym-245390"></a>

## FPBIKSolver::GetDebugDraw

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 211 · prototype

```
PBIK::FDebugDraw * FPBIKSolver::GetDebugDraw()
```

[Разбор связанной реализации](symbols-0246.md#sym-245321)

<a id="sym-245391"></a>

## FPBIKSolver::Initialize

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 217 · prototype

```
bool FPBIKSolver::Initialize()
```

[Разбор связанной реализации](symbols-0246.md#sym-245315)

<a id="sym-245392"></a>

## FPBIKSolver::Solve

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 219 · prototype

```
void FPBIKSolver::Solve(const FPBIKSolverSettings & InSolverSettings)
```

[Разбор связанной реализации](symbols-0246.md#sym-245305)

<a id="sym-245393"></a>

## FPBIKSolver::Reset

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 221 · prototype

```
void FPBIKSolver::Reset()
```

[Разбор связанной реализации](symbols-0246.md#sym-245322)

<a id="sym-245394"></a>

## FPBIKSolver::IsReadyToSimulate

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 223 · prototype

```
bool FPBIKSolver::IsReadyToSimulate() const
```

[Разбор связанной реализации](symbols-0246.md#sym-245323)

<a id="sym-245395"></a>

## FPBIKSolver::SetBoneTransform

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 229 · prototype

```
void FPBIKSolver::SetBoneTransform(const int32 Index,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0246.md#sym-245326)

<a id="sym-245396"></a>

## FPBIKSolver::GetBoneSettings

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 231 · prototype

```
PBIK::FBoneSettings * FPBIKSolver::GetBoneSettings(const int32 Index)
```

[Разбор связанной реализации](symbols-0246.md#sym-245327)

<a id="sym-245397"></a>

## FPBIKSolver::SetEffectorGoal

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 233 · prototype

```
void FPBIKSolver::SetEffectorGoal(const int32 Index,const FVector & InGoalPosition,const FQuat & InGoalRotation,const PBIK::FEffectorSettings & Settings)
```

[Разбор связанной реализации](symbols-0246.md#sym-245331)

<a id="sym-245398"></a>

## FPBIKSolver::GetBoneGlobalTransform

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 239 · prototype

```
void FPBIKSolver::GetBoneGlobalTransform(const int32 Index,FTransform & OutTransform)
```

[Разбор связанной реализации](symbols-0246.md#sym-245328)

<a id="sym-245399"></a>

## FPBIKSolver::GetNumBones

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 241 · function

```
int32 FPBIKSolver::GetNumBones() const
```

Возвращает результат Bones.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–241

```
241 Возвращает Bones.Num()
```

<a id="sym-245400"></a>

## FPBIKSolver::GetBoneIndex

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 243 · prototype

```
int32 FPBIKSolver::GetBoneIndex(FName BoneName) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245329)

<a id="sym-245401"></a>

## FPBIKSolver::AddBone

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 249 · prototype

```
int32 FPBIKSolver::AddBone(const FName Name,const int32 ParentIndex,const FVector & InOrigPosition,const FQuat & InOrigRotation,bool bIsSolverRoot)
```

[Разбор связанной реализации](symbols-0246.md#sym-245324)

<a id="sym-245402"></a>

## FPBIKSolver::AddEffector

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 256 · prototype

```
int32 FPBIKSolver::AddEffector(const FName BoneName)
```

[Разбор связанной реализации](symbols-0246.md#sym-245325)

<a id="sym-245403"></a>

## FPBIKSolver::InitBones

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 260 · prototype

```
bool FPBIKSolver::InitBones()
```

[Разбор связанной реализации](symbols-0246.md#sym-245316)

<a id="sym-245404"></a>

## FPBIKSolver::InitBodies

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 262 · prototype

```
bool FPBIKSolver::InitBodies()
```

[Разбор связанной реализации](symbols-0246.md#sym-245317)

<a id="sym-245405"></a>

## FPBIKSolver::InitConstraints

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 264 · prototype

```
bool FPBIKSolver::InitConstraints()
```

[Разбор связанной реализации](symbols-0246.md#sym-245319)

<a id="sym-245406"></a>

## FPBIKSolver::UpdateEffectorDepths

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 266 · prototype

```
void FPBIKSolver::UpdateEffectorDepths(bool bForceUpdate)
```

[Разбор связанной реализации](symbols-0246.md#sym-245320)

<a id="sym-245407"></a>

## FPBIKSolver::AddBodyForBone

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 268 · prototype

```
void FPBIKSolver::AddBodyForBone(PBIK::FBone * Bone)
```

[Разбор связанной реализации](symbols-0246.md#sym-245318)

<a id="sym-245408"></a>

## FPBIKSolver::UpdateBodies

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 270 · prototype

```
void FPBIKSolver::UpdateBodies(const FPBIKSolverSettings & Settings)
```

[Разбор связанной реализации](symbols-0246.md#sym-245306)

<a id="sym-245409"></a>

## FPBIKSolver::UpdateBonesFromBodies

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 272 · prototype

```
void FPBIKSolver::UpdateBonesFromBodies()
```

[Разбор связанной реализации](symbols-0246.md#sym-245307)

<a id="sym-245410"></a>

## FPBIKSolver::SolveConstraints

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 274 · prototype

```
void FPBIKSolver::SolveConstraints(const FPBIKSolverSettings & InSolverSettings)
```

[Разбор связанной реализации](symbols-0246.md#sym-245311)

<a id="sym-245411"></a>

## FPBIKSolver::ApplyRootPrePull

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 276 · prototype

```
void FPBIKSolver::ApplyRootPrePull(const EPBIKRootBehavior RootBehavior,const FRootPrePullSettings & PrePullSettings)
```

[Разбор связанной реализации](symbols-0246.md#sym-245308)

<a id="sym-245412"></a>

## FPBIKSolver::ApplyPullChainAlpha

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 278 · prototype

```
void FPBIKSolver::ApplyPullChainAlpha(const float GlobalPullChainAlpha)
```

[Разбор связанной реализации](symbols-0246.md#sym-245309)

<a id="sym-245413"></a>

## FPBIKSolver::ApplyPreferredAngles

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 280 · prototype

```
void FPBIKSolver::ApplyPreferredAngles()
```

[Разбор связанной реализации](symbols-0246.md#sym-245310)

<a id="sym-245414"></a>

## FPBIKSolver::GetRotationFromDeformedPoints

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/Core/PBIKSolver.h, строка 287 · prototype

```
FQuat FPBIKSolver::GetRotationFromDeformedPoints(const TArrayView<FVector> & InInitialPoints,const TArrayView<FVector> & InCurrentPoints,FVector & OutInitialCentroid,FVector & OutCurrentCentroid)
```

[Разбор связанной реализации](symbols-0246.md#sym-245332)

Комментарий исходника

```
given a set of points in an initial configuration and the same set of points in a deformed configuration,
this function outputs a quaternion that represents the "best fit" rotation that rotates the initial points to the
current points.
```

<a id="sym-245415"></a>

## FPBIKModule::StartupModule

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/PBIK.h, строка 13 · prototype

```
void FPBIKModule::StartupModule()
```

[Разбор связанной реализации](symbols-0246.md#sym-245334)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-245416"></a>

## FPBIKModule::ShutdownModule

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/PBIK.h, строка 14 · prototype

```
void FPBIKModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0246.md#sym-245335)

<a id="sym-245417"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/PBIK.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPBIKSolver,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-245418"></a>

## FPBIKBoneSetting::FPBIKBoneSetting

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/PBIK_Shared.h, строка 23 · function

```
FPBIKBoneSetting::FPBIKBoneSetting()
```

AST · строки 23–28

```
24 Инициализирует — : Bone(NAME_None), X(EPBIKLimitType::Free), Y(EPBIKLimitType::Free), Z(EPBIKLimitType::Free), PreferredAngles(FVector::ZeroVector)
28 Пустое тело функции.
```

<a id="sym-245419"></a>

## FPBIKBoneSetting::CopyToCoreStruct

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/PBIK_Shared.h, строка 92 · function

```
void FPBIKBoneSetting::CopyToCoreStruct(PBIK::FBoneSettings & Settings) const
```

AST · строки 92–109

```
94 Записывает в Settings.RotationStiffness значение RotationStiffness
95 Записывает в Settings.PositionStiffness значение PositionStiffness
96 Записывает в Settings.X значение static_cast<PBIK::ELimitType>(X)
97 Записывает в Settings.MinX значение MinX
98 Записывает в Settings.MaxX значение MaxX
99 Записывает в Settings.Y значение static_cast<PBIK::ELimitType>(Y)
100 Записывает в Settings.MinY значение MinY
101 Записывает в Settings.MaxY значение MaxY
102 Записывает в Settings.Z значение static_cast<PBIK::ELimitType>(Z)
103 Записывает в Settings.MinZ значение MinZ
104 Записывает в Settings.MaxZ значение MaxZ
105 Записывает в Settings.bUsePreferredAngles значение bUsePreferredAngles
106 Записывает в Settings.PreferredAngles.Pitch значение PreferredAngles.Y
107 Записывает в Settings.PreferredAngles.Yaw значение PreferredAngles.Z
108 Записывает в Settings.PreferredAngles.Roll значение PreferredAngles.X
```

<a id="sym-245420"></a>

## FPBIKDebug::Draw

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/RigUnit_PBIK.h, строка 35 · function

```
void FPBIKDebug::Draw(FRigVMDrawInterface * DrawInterface,FPBIKSolver * Solver) const
```

AST · строки 35–44

```
37 Если (!(DrawInterface && Solver && bDrawDebug))
39   Завершает вызов без значения
42 Объявляет — const FLinearColor Bright = FLinearColor(0.f, 1.f, 1.f, 1.f);
43 Вызывает DrawInterface->DrawBox(FTransform::Identity, FTransform(FQuat::Identity, FVector(0, 0, 0), FVector(1.f, 1.f, 1.f) * DrawScale * 0.1f), Bright)
```

<a id="sym-245421"></a>

## FPBIKEffector::FPBIKEffector

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/RigUnit_PBIK.h, строка 52 · function

```
FPBIKEffector::FPBIKEffector()
```

AST · строки 52–59

```
52 Инициализирует — : Bone(NAME_None), PositionAlpha(1.0f), RotationAlpha(1.0f), StrengthAlpha(1.0f), ChainDepth(0), PullChainAlpha(1.0f), PinRotation(1.0f)
59 Пустое тело функции.
```

<a id="sym-245422"></a>

## FPBIKWorkData::FPBIKWorkData

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/RigUnit_PBIK.h, строка 110 · function

```
FPBIKWorkData::FPBIKWorkData()
```

AST · строки 110–114

```
110 Инициализирует — : bNeedsInit(true), HashInitializedWith(-1)
113 Пустое тело функции.
```

<a id="sym-245423"></a>

## FRigUnit_PBIK::RIGVM_METHOD

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/RigUnit_PBIK.h, строка 140 · prototype

```
FRigUnit_PBIK::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-245424"></a>

## FRigUnit_PBIK::FRigUnit_PBIK

Plugins/Experimental/FullBodyIK/Source/PBIK/Public/RigUnit_PBIK.h, строка 143 · function

```
FRigUnit_PBIK::FRigUnit_PBIK()
```

AST · строки 143–143

```
143 Инициализирует — : Root(NAME_None)
143 Пустое тело функции.
```

<a id="sym-245425"></a>

## ComputeBrickLayoutPosition

Plugins/Experimental/GPULightmass/Shaders/Private/BrickAllocationDefs.ush, строка 9 · function

```
uint3 ComputeBrickLayoutPosition(int BrickLayoutAllocation,uint3 BrickLayoutDimensions)
```

AST · строки 9–17

```
11 Объявляет — uint3 BrickPosition = uint3( (BrickLayoutAllocation % BrickLayoutDimensions.x), (BrickLayoutAllocation / BrickLayoutDimensions.x) % BrickLayoutDimensions.y, (BrickLayoutAllocation / BrickLayoutDimensions.x) / BrickLayoutDimensions.y);
16 Возвращает BrickPosition
```

<a id="sym-245426"></a>

## ComputeBrickLinearAddress

Plugins/Experimental/GPULightmass/Shaders/Private/BrickAllocationDefs.ush, строка 19 · function

```
uint ComputeBrickLinearAddress(uint3 BrickPosition,uint3 BrickLayoutDimensions)
```

AST · строки 19–22

```
21 Возвращает BrickPosition.x + BrickPosition.y * BrickLayoutDimensions.x + BrickPosition.z * BrickLayoutDimensions.x * BrickLayoutDimensions.y
```

<a id="sym-245427"></a>

## DilateWithValidityMask

Plugins/Experimental/GPULightmass/Shaders/Private/BrickAllocationManagement.usf, строка 164 · function

```
float3 DilateWithValidityMask(RWTexture3D<float3> Texture,RWTexture3D<uint> CoverageMask,float3 UVW)
```

AST · строки 164–203

```
166 Объявляет — float AccumulatedWeight = 0.0f;
167 Объявляет — float3 Value = float3(0, 0, 0);
169 Объявляет — float BrickSize;
170 Объявляет — const int PaddedBrickSize = 5;
173 Объявляет — float3 IndirectionTextureUVW = UVW;
174 Объявляет — int3 IndirectionTextureCoordinates = floor(IndirectionTextureUVW);
175 Объявляет — uint4 IndirectionTextureValue = IndirectionTexture[IndirectionTextureCoordinates];
176 Записывает в BrickSize значение IndirectionTextureValue.w
179 Цикл — for (int z = -1; z <= 1; z++)
181   Цикл — for (int y = -1; y <= 1; y++)
183     Цикл — for (int x = -1; x <= 1; x++)
185       Объявляет — float3 IndirectionTextureUVW = UVW + int3(x, y, z) / BrickSize / 4.0f;
186       Объявляет — int3 IndirectionTextureCoordinates = floor(IndirectionTextureUVW);
187       Объявляет — uint4 IndirectionTextureValue = IndirectionTexture[IndirectionTextureCoordinates];
189       Объявляет — int3 BrickOrigin = (IndirectionTextureCoordinates / IndirectionTextureValue.w) * IndirectionTextureValue.w;
190       Объявляет — float3 BrickUVW = IndirectionTextureValue.xyz * PaddedBrickSize + frac(IndirectionTextureUVW / IndirectionTextureValue.w) * 4;
192       Объявляет — int3 Coord = BrickUVW;
193       Если (CoverageMask[Coord] == 1)
195         Обновляет Value операцией += с Texture[Coord]
196         Обновляет AccumulatedWeight операцией += с 1
202 Возвращает Value / max(AccumulatedWeight, 0.00001f)
```

<a id="sym-245428"></a>

## DilateWithValidityMask

Plugins/Experimental/GPULightmass/Shaders/Private/BrickAllocationManagement.usf, строка 205 · function

```
UNORM float4 DilateWithValidityMask(RWTexture3D<UNORM float4> Texture,RWTexture3D<uint> CoverageMask,float3 UVW)
```

AST · строки 205–246

```
207 Объявляет — int3 Coord = UVW;
208 Объявляет — float3 CoordinateFraction = frac(UVW);
209 Объявляет — float AccumulatedWeight = 0.0f;
210 Объявляет — float4 Value = float4(0, 0, 0, 0);
212 Объявляет — float BrickSize;
213 Объявляет — const int PaddedBrickSize = 5;
216 Объявляет — float3 IndirectionTextureUVW = UVW;
217 Объявляет — int3 IndirectionTextureCoordinates = floor(IndirectionTextureUVW);
218 Объявляет — uint4 IndirectionTextureValue = IndirectionTexture[IndirectionTextureCoordinates];
219 Записывает в BrickSize значение IndirectionTextureValue.w
222 Цикл — for (int z = -1; z <= 1; z++)
224   Цикл — for (int y = -1; y <= 1; y++)
226     Цикл — for (int x = -1; x <= 1; x++)
228       Объявляет — float3 IndirectionTextureUVW = UVW + int3(x, y, z) / BrickSize / 4.0f;
229       Объявляет — int3 IndirectionTextureCoordinates = floor(IndirectionTextureUVW);
230       Объявляет — uint4 IndirectionTextureValue = IndirectionTexture[IndirectionTextureCoordinates];
232       Объявляет — int3 BrickOrigin = (IndirectionTextureCoordinates / IndirectionTextureValue.w) * IndirectionTextureValue.w;
233       Объявляет — float3 BrickUVW = IndirectionTextureValue.xyz * PaddedBrickSize + frac(IndirectionTextureUVW / IndirectionTextureValue.w) * 4;
235       Объявляет — int3 Coord = BrickUVW;
236       Если (CoverageMask[Coord] == 1)
238         Обновляет Value операцией += с Texture[Coord]
239         Обновляет AccumulatedWeight операцией += с 1
245 Возвращает Value / max(AccumulatedWeight, 0.00001f)
```

<a id="sym-245429"></a>

## DilateWithValidityMask

Plugins/Experimental/GPULightmass/Shaders/Private/BrickAllocationManagement.usf, строка 248 · function

```
UNORM float DilateWithValidityMask(RWTexture3D<UNORM float> Texture,RWTexture3D<uint> CoverageMask,float3 UVW)
```

AST · строки 248–289

```
250 Объявляет — int3 Coord = UVW;
251 Объявляет — float3 CoordinateFraction = frac(UVW);
252 Объявляет — float AccumulatedWeight = 0.0f;
253 Объявляет — float Value = 0;
255 Объявляет — float BrickSize;
256 Объявляет — const int PaddedBrickSize = 5;
259 Объявляет — float3 IndirectionTextureUVW = UVW;
260 Объявляет — int3 IndirectionTextureCoordinates = floor(IndirectionTextureUVW);
261 Объявляет — uint4 IndirectionTextureValue = IndirectionTexture[IndirectionTextureCoordinates];
262 Записывает в BrickSize значение IndirectionTextureValue.w
265 Цикл — for (int z = -1; z <= 1; z++)
267   Цикл — for (int y = -1; y <= 1; y++)
269     Цикл — for (int x = -1; x <= 1; x++)
271       Объявляет — float3 IndirectionTextureUVW = UVW + int3(x, y, z) / BrickSize / 4.0f;
272       Объявляет — int3 IndirectionTextureCoordinates = floor(IndirectionTextureUVW);
273       Объявляет — uint4 IndirectionTextureValue = IndirectionTexture[IndirectionTextureCoordinates];
275       Объявляет — int3 BrickOrigin = (IndirectionTextureCoordinates / IndirectionTextureValue.w) * IndirectionTextureValue.w;
276       Объявляет — float3 BrickUVW = IndirectionTextureValue.xyz * PaddedBrickSize + frac(IndirectionTextureUVW / IndirectionTextureValue.w) * 4;
278       Объявляет — int3 Coord = BrickUVW;
279       Если (CoverageMask[Coord] == 1)
281         Обновляет Value операцией += с Texture[Coord]
282         Обновляет AccumulatedWeight операцией += с 1
288 Возвращает Value / max(AccumulatedWeight, 0.00001f)
```

<a id="sym-245430"></a>

## ManualTrilinearFilter

Plugins/Experimental/GPULightmass/Shaders/Private/BrickAllocationManagement.usf, строка 291 · function

```
float3 ManualTrilinearFilter(RWTexture3D<float3> Texture,float3 UVW)
```

AST · строки 291–313

```
293 Объявляет — int3 Coord = UVW;
294 Объявляет — float3 CoordinateFraction = frac(UVW);
295 Объявляет — float3 Weight;
296 Объявляет — float3 Value = float3(0, 0, 0);
298 Цикл — for (int z = 0; z <= 1; z++)
300   Записывает в Weight.z значение (z == 0 ? 1 - CoordinateFraction.z : CoordinateFraction.z)
301   Цикл — for (int y = 0; y <= 1; y++)
303     Записывает в Weight.y значение (y == 0 ? 1 - CoordinateFraction.y : CoordinateFraction.y)
304     Цикл — for (int x = 0; x <= 1; x++)
306       Записывает в Weight.x значение (x == 0 ? 1 - CoordinateFraction.x : CoordinateFraction.x)
307       Обновляет Value операцией += с Texture[Coord + int3(x, y, z)] * Weight.x * Weight.y * Weight.z
312 Возвращает Value
```

<a id="sym-245431"></a>

## ManualTrilinearFilter

Plugins/Experimental/GPULightmass/Shaders/Private/BrickAllocationManagement.usf, строка 315 · function

```
UNORM float4 ManualTrilinearFilter(RWTexture3D<UNORM float4> Texture,float3 UVW)
```

AST · строки 315–337

```
317 Объявляет — int3 Coord = UVW;
318 Объявляет — float3 CoordinateFraction = frac(UVW);
319 Объявляет — float3 Weight;
320 Объявляет — float4 Value = float4(0, 0, 0, 0);
322 Цикл — for (int z = 0; z <= 1; z++)
324   Записывает в Weight.z значение (z == 0 ? 1 - CoordinateFraction.z : CoordinateFraction.z)
325   Цикл — for (int y = 0; y <= 1; y++)
327     Записывает в Weight.y значение (y == 0 ? 1 - CoordinateFraction.y : CoordinateFraction.y)
328     Цикл — for (int x = 0; x <= 1; x++)
330       Записывает в Weight.x значение (x == 0 ? 1 - CoordinateFraction.x : CoordinateFraction.x)
331       Обновляет Value операцией += с Texture[Coord + int3(x, y, z)] * Weight.x * Weight.y * Weight.z
336 Возвращает Value
```

<a id="sym-245432"></a>

## ManualTrilinearFilter

Plugins/Experimental/GPULightmass/Shaders/Private/BrickAllocationManagement.usf, строка 339 · function

```
float ManualTrilinearFilter(RWTexture3D<UNORM float> Texture,float3 UVW)
```

AST · строки 339–361

```
341 Объявляет — int3 Coord = UVW;
342 Объявляет — float3 CoordinateFraction = frac(UVW);
343 Объявляет — float3 Weight;
344 Объявляет — float Value = 0;
346 Цикл — for (int z = 0; z <= 1; z++)
348   Записывает в Weight.z значение (z == 0 ? 1 - CoordinateFraction.z : CoordinateFraction.z)
349   Цикл — for (int y = 0; y <= 1; y++)
351     Записывает в Weight.y значение (y == 0 ? 1 - CoordinateFraction.y : CoordinateFraction.y)
352     Цикл — for (int x = 0; x <= 1; x++)
354       Записывает в Weight.x значение (x == 0 ? 1 - CoordinateFraction.x : CoordinateFraction.x)
355       Обновляет Value операцией += с Texture[Coord + int3(x, y, z)] * Weight.x * Weight.y * Weight.z
360 Возвращает Value
```

<a id="sym-245433"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/GPULightmass/Shaders/Private/FirstBounceRayGuidingCDFBuild.usf, строка 53 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-245434"></a>

## ICKeyMix

Plugins/Experimental/GPULightmass/Shaders/Private/IrradianceCachingCommon.ush, строка 17 · function

```
uint ICKeyMix(uint2 Key)
```

AST · строки 17–20

```
19 Возвращает MurmurMix(MurmurAdd(Key.x, Key.y))
```

<a id="sym-245435"></a>

## ICHashTableAdd

Plugins/Experimental/GPULightmass/Shaders/Private/IrradianceCachingCommon.ush, строка 22 · function

```
bool ICHashTableAdd(uint2 Key,out uint Index)
```

AST с фрагментами · строки 22–91

```
25 Операция — Key++
27 Операция — LOOP [allow_uav_condition]
29 Цикл — for(Index = ICKeyMix(Key); ; Index++)
31   Записывает в Index значение Index % IrradianceCachingParameters.HashTableSize
33   Объявляет — uint2 StoredKey = 0;
35   Объявляет — bool bAtomicReadSuccessful = false;
36   Объявляет — uint SemaphoreState;
37   Вызывает InterlockedCompareExchange(IrradianceCachingParameters.HashTableSemaphore[Index], 0, 1, SemaphoreState)
38   Если (SemaphoreState == 0 || SemaphoreState == 1)
40     Записывает в StoredKey значение IrradianceCachingParameters.RWHashTable[Index]
41     Записывает в bAtomicReadSuccessful значение true
43     Если (SemaphoreState == 0)
45       Вызывает InterlockedCompareExchange(IrradianceCachingParameters.HashTableSemaphore[Index], 1, 0, SemaphoreState)
49   Если (!bAtomicReadSuccessful)
51     Возвращает false
54   Если (any(StoredKey != Key))
56     Если (any(StoredKey != 0))
57       Переходит к следующей итерации — continue;
59     Объявляет — uint2 PrevKey = 0xffffffff;
61     Объявляет — bool bAtomicWriteSuccessful = false;
62     Вызывает InterlockedCompareExchange(IrradianceCachingParameters.HashTableSemaphore[Index], 0, 2, SemaphoreState)
63     Если (SemaphoreState == 0)
65       Записывает в bAtomicWriteSuccessful значение true
66       Записывает в PrevKey значение IrradianceCachingParameters.RWHashTable[ Index ]
67       Если (all(PrevKey == 0))
69         Записывает в IrradianceCachingParameters.RWHashTable[Index] значение Key
71       Вызывает InterlockedCompareExchange(IrradianceCachingParameters.HashTableSemaphore[Index], 2, 0, SemaphoreState)
74     Если (bAtomicWriteSuccessful)
76       Если (all(PrevKey == 0))
77         Возвращает true
78       Иначе
78         Если (any(PrevKey != Key))
79           Переходит к следующей итерации — continue;
81     Иначе
83       Возвращает false
87   Выходит из ближайшего цикла или switch — break;
90 Возвращает false
```

<a id="sym-245436"></a>

## ICHashTableFind

Plugins/Experimental/GPULightmass/Shaders/Private/IrradianceCachingCommon.ush, строка 95 · function

```
bool ICHashTableFind(uint2 Key,out uint Index)
```

AST с фрагментами · строки 95–141

```
98 Операция — Key++
100 Операция — LOOP [allow_uav_condition]
102 Цикл — for(Index = ICKeyMix(Key); ; Index++)
104   Записывает в Index значение Index % IrradianceCachingParameters.HashTableSize
106   Объявляет — uint2 StoredKey = 0;
108   Объявляет — bool bAtomicReadSuccessful = false;
109   Объявляет — uint SemaphoreState;
110   Вызывает InterlockedCompareExchange(IrradianceCachingParameters.HashTableSemaphore[Index], 0, 1, SemaphoreState)
111   Если (SemaphoreState == 0 || SemaphoreState == 1)
113     Записывает в StoredKey значение IrradianceCachingParameters.RWHashTable[Index]
114     Записывает в bAtomicReadSuccessful значение true
116     Если (SemaphoreState == 0)
118       Вызывает InterlockedCompareExchange(IrradianceCachingParameters.HashTableSemaphore[Index], 1, 0, SemaphoreState)
122   Если (!bAtomicReadSuccessful)
124     Возвращает false
127   Если (any(StoredKey != Key))
129     Если (any(StoredKey != 0))
130       Переходит к следующей итерации — continue;
132   Иначе
134     Возвращает true
137   Выходит из ближайшего цикла или switch — break;
140 Возвращает false
```

<a id="sym-245437"></a>

## EncodeVoxelKey

Plugins/Experimental/GPULightmass/Shaders/Private/IrradianceCachingCommon.ush, строка 143 · function

```
uint3 EncodeVoxelKey(float3 VoxelPos)
```

AST · строки 143–153

```
145 Объявляет — int3 Signed = int3( VoxelPos ) + 0x3ffff;
146 Объявляет — uint3 Voxel = uint3( Signed ) & 0x7ffff;
148 Объявляет — uint3 Key;
149 Записывает в Key.x значение Voxel.x
150 Записывает в Key.y значение Voxel.y
151 Записывает в Key.z значение Voxel.z
152 Возвращает Key
```

<a id="sym-245438"></a>

## EncodePositionKey

Plugins/Experimental/GPULightmass/Shaders/Private/IrradianceCachingCommon.ush, строка 155 · function

```
float3 EncodePositionKey(float3 WorldPosition,float3 WorldNormal,float Spacing)
```

AST · строки 155–181

```
160 Объявляет — const int CompressionFactor = 4;
162 Если (abs(WorldNormal.x) >= abs(WorldNormal.y) && abs(WorldNormal.x) >= abs(WorldNormal.z))
164   Обновляет WorldPosition.x операцией *= с CompressionFactor
165   Возвращает floor(WorldPosition / Spacing)
168 Если (abs(WorldNormal.y) >= abs(WorldNormal.x) && abs(WorldNormal.y) >= abs(WorldNormal.z))
170   Обновляет WorldPosition.y операцией *= с CompressionFactor
171   Возвращает floor(WorldPosition / Spacing)
174 Если (abs(WorldNormal.z) >= abs(WorldNormal.x) && abs(WorldNormal.z) >= abs(WorldNormal.y))
176   Обновляет WorldPosition.z операцией *= с CompressionFactor
177   Возвращает floor(WorldPosition / Spacing)
180 Возвращает floor(WorldPosition / Spacing)
```

<a id="sym-245439"></a>

## EncodeNormalBits

Plugins/Experimental/GPULightmass/Shaders/Private/IrradianceCachingCommon.ush, строка 183 · function

```
uint EncodeNormalBits(float3 WorldNormal)
```

AST · строки 183–192

```
185 Возвращает (WorldNormal.x >= 0.01 ? (1 << 5) : 0) | (WorldNormal.y >= 0.01 ? (1 << 4) : 0) | (WorldNormal.z >= 0.01 ? (1 << 3) : 0) | (abs(WorldNormal.x) > abs(WorldNormal.y) && abs(WorldNormal.x) > abs(WorldNormal.z) ? (1 << 2) : 0) | (abs(WorldNormal.y) > abs(WorldNormal.x) && abs(WorldNormal.y) > abs(WorldNormal.z) ? (1 << 1) : 0) | (abs(WorldNormal.z) > abs(WorldNormal.x) && abs(WorldNormal.z) > abs(WorldNormal.y) ? (1 << 0) : 0)
```

<a id="sym-245440"></a>

## EncodeICHashKey

Plugins/Experimental/GPULightmass/Shaders/Private/IrradianceCachingCommon.ush, строка 194 · function

```
uint2 EncodeICHashKey(float3 WorldPosition,float3 WorldNormal,float Spacing)
```

AST · строки 194–218

```
196 Объявляет — float3 PosKey = EncodePositionKey(WorldPosition, WorldNormal, Spacing);
197 Объявляет — uint3 Key = EncodeVoxelKey(PosKey);
198 Объявляет — uint NormalDirectionBits = EncodeNormalBits(WorldNormal);
200 Объявляет — uint2 HashKey = uint2(0, 0);
210 Записывает в HashKey.x значение HashKey.x | NormalDirectionBits << 26
211 Записывает в HashKey.x значение HashKey.x | ((Key.x & 0x7fff) << 7)
212 Записывает в HashKey.x значение HashKey.x | ((Key.y & 0x7f) << 0)
214 Записывает в HashKey.y значение HashKey.y | (Key.y & 0xfff) << 20
215 Записывает в HashKey.y значение HashKey.y | (Key.z & 0x7fff) << 1
217 Возвращает HashKey
```

<a id="sym-245441"></a>

## EmitGeometryHitPoint

Plugins/Experimental/GPULightmass/Shaders/Private/IrradianceCachingCommon.ush, строка 236 · function

```
void EmitGeometryHitPoint(FFinalGatherHitPoint HitPoint,uint Size)
```

AST · строки 236–253

```
238 Объявляет — uint Index;
239 Если (ICHashTableAdd(EncodeICHashKey(HitPoint.WorldPosition, HitPoint.WorldNormal, Size), Index))
241   Объявляет — uint RecordIndex = 0;
242   Вызывает InterlockedAdd(IrradianceCachingParameters.RecordAllocator[0], 1, RecordIndex)
243   Обновляет RecordIndex операцией %= с IrradianceCachingParameters.CacheSize
244   Записывает в IrradianceCachingParameters.RWHashToIndex[Index] значение RecordIndex
245   Если (IrradianceCachingParameters.RWIndexToHash[RecordIndex] != 0)
247     Записывает в IrradianceCachingParameters.RWHashTable[IrradianceCachingParameters.RWIndexToHash[RecordIndex]] значение 0
249   Записывает в IrradianceCachingParameters.RWIndexToHash[RecordIndex] значение Index
250   Записывает в IrradianceCachingParameters.IrradianceCacheRecords[RecordIndex] значение uint4(0, 0, 0, 0)
251   Записывает в IrradianceCachingParameters.IrradianceCacheRecordBackfaceHits[RecordIndex] значение uint4(0, 0, 0, 0)
```

<a id="sym-245442"></a>

## GetIrradianceCachingQuality

Plugins/Experimental/GPULightmass/Shaders/Private/IrradianceCachingCommon.ush, строка 255 · function

```
int GetIrradianceCachingQuality()
```

AST · строки 255–258

```
257 Возвращает IrradianceCachingParameters.Quality
```

<a id="sym-245443"></a>

## FinalizeLightmapIrradiance

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapBufferClear.usf, строка 56 · prototype

```
FinalizeLightmapIrradiance(OutputColor,SH,StagingHQLayer0[TexelIndexInStagingPool])
```

Вхождение вызова · строки 56–56

```
56 В теле другой функции вызывается FinalizeLightmapIrradiance(OutputColor, SH, StagingHQLayer0[TexelIndexInStagingPool]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-245444"></a>

## FinalizeLightmapSH

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapBufferClear.usf, строка 57 · prototype

```
FinalizeLightmapSH(OutputColor,SH,StagingHQLayer1[TexelIndexInStagingPool])
```

Вхождение вызова · строки 57–57

```
57 В теле другой функции вызывается FinalizeLightmapSH(OutputColor, SH, StagingHQLayer1[TexelIndexInStagingPool]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-245445"></a>

## TraceLightmapVisibilityRay

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapCommon.ush, строка 7 · function

```
FMinimalPayload TraceLightmapVisibilityRay(in RaytracingAccelerationStructure TLAS,in uint RayFlags,in FRayDesc Ray)
```

AST · строки 7–30

```
13 Объявляет — FPackedPathTracingPayload PackedPayload = InitPathTracingVisibilityPayload(1.0f);
15 Вызывает TraceRay( TLAS, RayFlags, PATHTRACER_MASK_SHADOW, RAY_TRACING_SHADER_SLOT_SHADOW, RAY_TRACING_NUM_SHADER_SLOTS, 0, Ray.GetNativeDesc(), PackedPayload)
27 Объявляет — FMinimalPayload MinimalPayload = (FMinimalPayload)0;
28 Записывает в MinimalPayload.HitT значение PackedPayload.HitT
29 Возвращает MinimalPayload
```

<a id="sym-245446"></a>

## SHBasisFunctionFloat

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapEncoding.ush, строка 2 · function

```
float4 SHBasisFunctionFloat(float3 InputVector)
```

AST · строки 2–11

```
4 Объявляет — float4 Result;
6 Записывает в Result.x значение 0.282095f
7 Записывает в Result.y значение -0.488603f * InputVector.y
8 Записывает в Result.z значение 0.488603f * InputVector.z
9 Записывает в Result.w значение -0.488603f * InputVector.x
10 Возвращает Result
```

<a id="sym-245447"></a>

## FL2SHAndCorrection::AddIncomingRadiance

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapEncoding.ush, строка 18 · function

```
void FL2SHAndCorrection::AddIncomingRadiance(float Luminance,float3 WorldDirection,float TangentZ)
```

AST · строки 18–27

```
20 Если (TangentZ <= 0)
20   Завершает вызов без значения
22 Обновляет L2SHCoefficients операцией += с Luminance * SHBasisFunctionFloat(WorldDirection)
24 Объявляет — float4 SHInTangentSpace = SHBasisFunctionFloat(float3(0, 0, TangentZ));
26 Обновляет Correction операцией += с Luminance * dot(SHInTangentSpace, SHBasisFunctionFloat(float3(2.0f / 3, 2.0f / 3, 2.0f / 3)))
```

<a id="sym-245448"></a>

## FinalizeLightmapSH

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapEncoding.ush, строка 30 · function

```
void FinalizeLightmapSH(in float3 Irradiance,in FL2SHAndCorrection L2SHAndCorrection,inout float4 EncodedSH)
```

AST · строки 30–49

```
37 Ветка препроцессора — #if 1
38   Объявляет — float4 SH = L2SHAndCorrection.L2SHCoefficients;
40   Обновляет SH операцией *= с SHBasisFunctionFloat(float3(2.0f / 3, 2.0f / 3, 2.0f / 3))
42   Обновляет SH операцией /= с max(0.0001f, L2SHAndCorrection.Correction)
43   Ветка препроцессора — #else
45     Объявляет — float4 SH = float4(1, 0, 0, 0);
48 Записывает в EncodedSH значение SH.yzwx
```

<a id="sym-245449"></a>

## FinalizeLightmapIrradiance

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapEncoding.ush, строка 51 · function

```
void FinalizeLightmapIrradiance(in float3 Irradiance,in FL2SHAndCorrection L2SHAndCorrection,inout float4 EncodedIrradiance)
```

AST · строки 51–72

```
57 Объявляет — const half LogBlackPoint = 0.01858136;
59 Ветка препроцессора — #if 1
60   Объявляет — float4 SH = L2SHAndCorrection.L2SHCoefficients;
62   Обновляет SH операцией *= с SHBasisFunctionFloat(float3(2.0f / 3, 2.0f / 3, 2.0f / 3))
64   Обновляет SH операцией /= с max(0.0001f, L2SHAndCorrection.Correction)
65   Ветка препроцессора — #else
67     Объявляет — float4 SH = float4(1, 0, 0, 0);
70 Объявляет — float4 EncodedSH = SH.yzwx;
71 Записывает в EncodedIrradiance значение float4(sqrt(max(Irradiance, float3(0.00001, 0.00001, 0.00001))), log2( 1 + LogBlackPoint ) - (EncodedSH.w / 255 - 0.5 / 255))
```

<a id="sym-245450"></a>

## LightmapGBufferVS

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapGBuffer.usf, строка 29 · function

```
void LightmapGBufferVS(FVertexFactoryInput Input,out FLightmapGBufferVSToPS Output)
```

AST · строки 29–66

```
34 Записывает в ResolvedView значение ResolveView()
36 Объявляет — FVertexFactoryIntermediates VFIntermediates = GetVertexFactoryIntermediates(Input);
37 Объявляет — float3 WorldPosition = VertexFactoryGetWorldPosition(Input, VFIntermediates).xyz;
38 Объявляет — float3x3 TangentToLocal = VertexFactoryGetTangentToLocal(Input, VFIntermediates);
40 Объявляет — FMaterialVertexParameters VertexParameters = GetMaterialVertexParameters(Input, VFIntermediates, WorldPosition, TangentToLocal);
42 Записывает в Output.FactoryInterpolants значение VertexFactoryGetInterpolantsVSToPS(Input, VFIntermediates, VertexParameters)
44 Объявляет — float2 LightmapUV, UnusedLightmapUV1;
45 Объявляет — uint UnusedLightmapDataIndex;
46 Вызывает GetLightMapCoordinates(Output.FactoryInterpolants, LightmapUV, UnusedLightmapUV1, UnusedLightmapDataIndex)
48 Обновляет LightmapUV операцией *= с float2(1, 2)
50 Объявляет — float2 LightmapUVYInverted = (LightmapUV * VirtualTexturePhysicalTileCoordinateScaleAndBias.xy + VirtualTexturePhysicalTileCoordinateScaleAndBias.zw) * 2.0f - 1.0f;
51 Записывает в LightmapUVYInverted.y значение -LightmapUVYInverted.y
53 Объявляет — uint SampleIndex = 0;
54 Объявляет — float2 RandSample = float2( Halton(RenderPassIndex, 2), Halton(RenderPassIndex, 3) );
59 Объявляет — const float FilterWidth = 2.0f;
60 Объявляет — float2 RandOffset = FilterWidth * (- 1.0f + 2 * RandSample) / GPreviewLightmapPhysicalTileSize;
62 Записывает в Output.Position значение float4(LightmapUVYInverted + RandOffset, 0.0f, 1.0f)
63 Записывает в Output.SavedWorldPosition значение VertexFactoryGetWorldPosition(Input, VFIntermediates)
```

<a id="sym-245451"></a>

## LightmapGBufferPS

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapGBuffer.usf, строка 71 · function

```
void LightmapGBufferPS(FLightmapGBufferVSToPS Input OPTIONAL_IsFrontFace)
```

AST · строки 71–95

```
76 Записывает в ResolvedView значение ResolveView()
77 Объявляет — FMaterialPixelParameters MaterialParameters = GetMaterialPixelParameters(Input.FactoryInterpolants, Input.SavedWorldPosition);
78 Объявляет — FPixelMaterialInputs PixelMaterialInputs;
81 Вызывает CalcMaterialParametersEx(MaterialParameters, PixelMaterialInputs, float4(0, 0, 0, 0), float4(0, 0, 0, 0), bIsFrontFace, Input.SavedWorldPosition.xyz, Input.SavedWorldPosition.xyz)
83 Объявляет — float4 OutWorldPosition = float4(WSHackToFloat(GetWorldPosition(MaterialParameters)) * WorldPositionScalar, 1.0f);
85 Объявляет — float4 OutWorldNormal = float4(normalize(cross(ddx(OutWorldPosition.xyz), ddy(OutWorldPosition.xyz))), 1.0f);
86 Обновляет OutWorldNormal операцией *= с CondMask(bIsFrontFace, 1.0f, -1.0f)
87 Обновляет OutWorldNormal операцией *= с GetPrimitive_DeterminantSign(MaterialParameters.PrimitiveId)
89 Объявляет — float4 OutShadingNormal = float4(MaterialParameters.TangentToWorld[2], bMaterialTwoSided);
92 Записывает в LightmapGBufferParams.ScratchTilePoolLayer0[ScratchTilePoolOffset + Input.Position.xy] значение OutWorldPosition
93 Записывает в LightmapGBufferParams.ScratchTilePoolLayer1[ScratchTilePoolOffset + Input.Position.xy] значение OutWorldNormal
94 Записывает в LightmapGBufferParams.ScratchTilePoolLayer2[ScratchTilePoolOffset + Input.Position.xy] значение OutShadingNormal
```

<a id="sym-245452"></a>

## FinalizeLightmapIrradiance

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapOutput.usf, строка 51 · prototype

```
FinalizeLightmapIrradiance(OutputColor,SH,OutputTileAtlas[LaunchIndex+BatchedTiles[TileIndex].OutputLayer0Position])
```

Вхождение вызова · строки 51–51

```
51 В теле другой функции вызывается FinalizeLightmapIrradiance(OutputColor, SH, OutputTileAtlas[LaunchIndex + BatchedTiles[TileIndex].OutputLayer0Position]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-245453"></a>

## FinalizeLightmapSH

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapOutput.usf, строка 56 · prototype

```
FinalizeLightmapSH(OutputColor,SH,OutputTileAtlas[LaunchIndex+BatchedTiles[TileIndex].OutputLayer1Position])
```

Вхождение вызова · строки 56–56

```
56 В теле другой функции вызывается FinalizeLightmapSH(OutputColor, SH, OutputTileAtlas[LaunchIndex + BatchedTiles[TileIndex].OutputLayer1Position]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-245454"></a>

## GenerateCosineNormalRay

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapPathTracing.usf, строка 57 · function

```
void GenerateCosineNormalRay(float3 TranslatedWorldPosition,float3 WorldNormal,inout FRandomSequence RandSequence,out float3 RayOrigin,out float3 RayDirection,out float3 TangentDirection,out float RayTMin,out float RayTMax,out float RayPdf)
```

AST · строки 57–83

```
70 Объявляет — float2 BufferSize = View.BufferSizeAndInvSize.xy;
71 Объявляет — float2 RandSample = RandSequence.Get2D();
74 Объявляет — float4 Direction_Tangent = CosineSampleHemisphere(RandSample);
75 Записывает в TangentDirection значение Direction_Tangent.xyz
76 Объявляет — float3 Direction_World = TangentToWorld(Direction_Tangent.xyz, WorldNormal);
78 Записывает в RayOrigin значение TranslatedWorldPosition
79 Записывает в RayDirection значение Direction_World
80 Записывает в RayTMin значение 0.01
81 Записывает в RayTMax значение 1e20
82 Записывает в RayPdf значение 1.0f
```

<a id="sym-245455"></a>

## SHBasisFunction3Float

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapPathTracing.usf, строка 99 · function

```
FThreeBandSHVectorFloat SHBasisFunction3Float(float3 InputVector)
```

AST · строки 99–116

```
101 Объявляет — FThreeBandSHVectorFloat Result;
103 Записывает в Result.V0.x значение 0.282095f
104 Записывает в Result.V0.y значение -0.488603f * InputVector.y
105 Записывает в Result.V0.z значение 0.488603f * InputVector.z
106 Записывает в Result.V0.w значение -0.488603f * InputVector.x
108 Объявляет — half3 VectorSquared = InputVector * InputVector;
109 Записывает в Result.V1.x значение 1.092548f * InputVector.x * InputVector.y
110 Записывает в Result.V1.y значение -1.092548f * InputVector.y * InputVector.z
111 Записывает в Result.V1.z значение 0.315392f * (3.0f * VectorSquared.z - 1.0f)
112 Записывает в Result.V1.w значение -1.092548f * InputVector.x * InputVector.z
113 Записывает в Result.V2 значение 0.546274f * (VectorSquared.x - VectorSquared.y)
115 Возвращает Result
```

<a id="sym-245456"></a>

## AccumulateRadiance

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapPathTracing.usf, строка 138 · function

```
void AccumulateRadiance(inout float3 TotalRadiance,float3 PathRadiance)
```

AST · строки 138–152

```
140 Объявляет — float MaxPathIntensity = 0;
141 Если (MaxPathIntensity > 0)
145   Обновляет TotalRadiance операцией += с min(PathRadiance, MaxPathIntensity)
147 Иначе
150   Обновляет TotalRadiance операцией += с PathRadiance
```

<a id="sym-245457"></a>

## IsInvalidSurfaceHit

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapPathTracing.usf, строка 154 · function

```
bool IsInvalidSurfaceHit(FPathTracingPayload Payload)
```

AST · строки 154–157

```
156 Возвращает !Payload.IsFrontFace() && !Payload.IsMaterialTransmissive() && !Payload.IsMaterialTwoSided()
```

<a id="sym-245458"></a>

## TraceTransparentRay

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapPathTracing.usf, строка 159 · function

```
FPathTracingPayload TraceTransparentRay(FRayDesc Ray,bool IsCameraRay,bool LastBounce,bool IncludeEmission,uint2 LaunchIndex,uint NumLights,inout RandomSequence RandSequence,inout float3 PathThroughput,inout float3 Radiance)
```

AST · строки 159–273

```
161 Объявляет — const uint RayFlags = 0;
162 Объявляет — const uint MissShaderIndex = 0;
163 Объявляет — float SelectionWeightSum = 0;
164 Объявляет — float3 PayloadThroughput = PathThroughput;
165 Объявляет — FPathTracingPayload Payload;
166 Если (!IncludeEmission && LastBounce)
168   Вызывает Payload.SetMiss()
169   Записывает в PathThroughput значение 0
170   Возвращает Payload
172 Цикл — for (;;)
174   Объявляет — FPackedPathTracingPayload PackedPayload = InitPathTracingPayload(IsCameraRay ? PATHTRACER_SCATTER_CAMERA : PATHTRACER_SCATTER_DIFFUSE, 1.0);
176   Вызывает TraceRay( TLAS, RayFlags, PATHTRACER_MASK_ALL, RAY_TRACING_SHADER_SLOT_MATERIAL, RAY_TRACING_NUM_SHADER_SLOTS, MissShaderIndex, Ray.GetNativeDesc(), PackedPayload)
188   Цикл — for (uint LightId = 0; LightId < NumLights; ++LightId)
190     Объявляет — FRayDesc LightRay = Ray;
191     Записывает в LightRay.TMax значение PackedPayload.IsMiss() ? Ray.TMax : PackedPayload.HitT
192     Объявляет — float3 LightRadiance = TraceLight(LightRay, LightId).Radiance;
193     Вызывает AccumulateRadiance(Radiance, PathThroughput * LightRadiance)
196   Если (PackedPayload.IsMiss())
199     Выходит из ближайшего цикла или switch — break;
203   Объявляет — FPathTracingPayload HitPayload = UnpackPathTracingPayload(PackedPayload, Ray);
206   Если (IncludeEmission)
208     Вызывает AccumulateRadiance(Radiance, PathThroughput * HitPayload.Radiance)
211   Если (!LastBounce)
213     Объявляет — float3 Contrib = PathThroughput * EstimateMaterialAlbedo(HitPayload);
215     Объявляет — float SelectionWeight = max3(Contrib.x, Contrib.y, Contrib.z);
216     Обновляет SelectionWeightSum операцией += с SelectionWeight
217     Объявляет — bool AcceptHit = false;
220     Если (SelectionWeight > 0)
222       Если (SelectionWeight < SelectionWeightSum)
226         Объявляет — float RandValue = RandSequence.Get1D();
227         Записывает в AcceptHit значение RandValue * SelectionWeightSum < SelectionWeight
229       Иначе
232         Записывает в AcceptHit значение true
236     Если (AcceptHit)
239       Записывает в Payload значение HitPayload
240       Записывает в PayloadThroughput значение PathThroughput / SelectionWeight
244   Если (IsInvalidSurfaceHit(HitPayload))
247     Записывает в Payload значение HitPayload
248     Выходит из ближайшего цикла или switch — break;
253   Обновляет PathThroughput операцией *= с HitPayload.TransparencyColor
254   Записывает в Ray.TMin значение asfloat(asuint(HitPayload.HitT) + 1)
256   Если (all(PathThroughput == 0))
258     Выходит из ближайшего цикла или switch — break;
262 Если (SelectionWeightSum > 0)
265   Записывает в PathThroughput значение PayloadThroughput * SelectionWeightSum
267 Иначе
269   Записывает в PathThroughput значение 0
270   Вызывает Payload.SetMiss()
272 Возвращает Payload
```

<a id="sym-245459"></a>

## TraceTransparentVisibilityRay

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapPathTracing.usf, строка 275 · function

```
float3 TraceTransparentVisibilityRay(FRayDesc Ray,float PathRoughness)
```

AST · строки 275–299

```
277 Объявляет — const uint RayFlags = RAY_FLAG_ACCEPT_FIRST_HIT_AND_END_SEARCH | RAY_FLAG_SKIP_CLOSEST_HIT_SHADER;
278 Объявляет — const uint InstanceInclusionMask = PATHTRACER_MASK_SHADOW;
279 Объявляет — const uint RayContributionToHitGroupIndex = RAY_TRACING_SHADER_SLOT_SHADOW;
280 Объявляет — const uint MultiplierForGeometryContributionToShaderIndex = RAY_TRACING_NUM_SHADER_SLOTS;
281 Объявляет — const uint MissShaderIndex = 0;
283 Объявляет — FPackedPathTracingPayload PackedPayload = InitPathTracingVisibilityPayload(PathRoughness);
284 Вызывает TraceRay( TLAS, RayFlags, InstanceInclusionMask, RayContributionToHitGroupIndex, MultiplierForGeometryContributionToShaderIndex, MissShaderIndex, Ray.GetNativeDesc(), PackedPayload)
293 Если (PackedPayload.IsHit())
296   Возвращает 0.0
298 Возвращает PackedPayload.GetRayThroughput()
```

<a id="sym-245460"></a>

## PathTracingKernel

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapPathTracing.usf, строка 301 · function

```
void PathTracingKernel(in uint RenderPassIndex,float3 TranslatedWorldPosition,float3 ShadingNormal,inout RandomSequence RandSequence,inout uint SampleIndex,inout bool bIsValidSample,inout float3 RadianceValue,inout float3 RadianceDirection,inout float3 DirectLightingIrradiance,inout FL2SHAndCorrection DirectLightingSH,inout float LuminanceForFirstBounceRayGuiding,inout float3 SkyLightBentNormal,inout float4 PrimaryRandSample)
```

AST с фрагментами · строки 301–842

```
320 Объявляет — uint2 LaunchIndex = uint2(0, 0);
322 Ветка препроцессора — #if USE_IRRADIANCE_CACHING
323   Объявляет — bool bShouldEmitGeometryHitPoint = false;
325   Объявляет — FFinalGatherHitPoint IrradianceCacheFinalGatherHitPoint = (FFinalGatherHitPoint)0;
326   Объявляет — float RadianceProbe_Pdf = 1.0f / (2 * PI);
328   Объявляет — uint NewEntrySize = 32;
329   Объявляет — int NearestCacheEntryID = -1;
332 Объявляет — float3 Radiance = 0;
335 Объявляет — FRayDesc Ray;
336 Записывает в Ray.Origin значение TranslatedWorldPosition + ShadingNormal
337 Записывает в Ray.Direction значение -ShadingNormal
338 Записывает в Ray.TMin значение -0.01f
339 Записывает в Ray.TMax значение 1.01f
343 Объявляет — float LightPickingCdf[RAY_TRACING_LIGHT_COUNT_MAXIMUM];
345 Записывает в Ray.Direction значение normalize(Ray.Direction)
348 Объявляет — float3 PathThroughput = 1.0;
349 Объявляет — float PathRoughness = 0;
352 Объявляет — uint NumVisibleLights = SceneVisibleLightCount;
354 Цикл — for (int Bounce = 0; Bounce <= MaxBounces; Bounce++)
356   Объявляет — const bool bIsCameraRay = Bounce == 0;
357   Объявляет — const bool bIsLastBounce = Bounce == MaxBounces;
358   Объявляет — const bool bIncludeEmissive = EnableEmissive;
359   Объявляет — FPathTracingPayload Payload = (FPathTracingPayload)0;
361   Если (bIsCameraRay)
364     Записывает в Payload.TranslatedWorldPos значение TranslatedWorldPosition
365     Записывает в Payload.WorldNormal значение ShadingNormal
366     Записывает в Payload.WorldGeoNormal значение ShadingNormal
367     Записывает в Payload.Radiance значение 0
368     Записывает в Payload.BaseColor значение 1
369     Записывает в Payload.SubsurfaceColor значение 0
370     Записывает в Payload.BSDFOpacity значение 1
371     Записывает в Payload.TransparencyColor значение 0
372     Записывает в Payload.PathTracingShadingModelID значение PATH_TRACING_SHADINGMODELID_BASIC
373     Записывает в Payload.PrimitiveLightingChannelMask значение 0b111
374     Записывает в Payload.HitT значение 1.0f
375     Вызывает Payload.SetFrontFace()
377   Иначе
379     Записывает в Payload значение TraceTransparentRay(Ray, false , bIsLastBounce, bIncludeEmissive, LaunchIndex, NumVisibleLights, RandSequence, PathThroughput, Radiance)
382   Если (Payload.IsMiss())
385     Выходит из ближайшего цикла или switch — break;
388   Если (IsInvalidSurfaceHit(Payload))
390     Записывает в bIsValidSample значение false
391     Выходит из ближайшего цикла или switch — break;
394   Ветка препроцессора — #if USE_IRRADIANCE_CACHING
395     Объявляет — float3 TexelPosition = TranslatedWorldPosition - DFHackToFloat(PrimaryView.PreViewTranslation);
396     Объявляет — float3 HitPosition = Payload.TranslatedWorldPos - DFHackToFloat(PrimaryView.PreViewTranslation);
397     Объявляет — float DistanceFromTexelToHit = length(HitPosition - TexelPosition);
398     Объявляет — bool bRejectedByCornerRejection = RenderPassIndex >= GetIrradianceCachingQuality() && DistanceFromTexelToHit < IrradianceCachingParameters.Spacing * IrradianceCachingParameters.CornerRejection;
402     Объявляет — float CellArea = IrradianceCachingParameters.Spacing * IrradianceCachingParameters.Spacing;
403     Объявляет — float TotalSamplesOverAllICPasses = GPreviewLightmapPhysicalTileSize * GPreviewLightmapPhysicalTileSize * GetIrradianceCachingQuality();
404     Объявляет — float DistanceFraction = CellArea / (2 * PI * DistanceFromTexelToHit * DistanceFromTexelToHit);
408     Объявляет — bool bRejectedByMaxLookupDistace = false;
409     Если (TotalSamplesOverAllICPasses * DistanceFraction < 1)
411       Записывает в bRejectedByMaxLookupDistace значение true
414     Если (NearestCacheEntryID == -1 && Bounce >= 1 && !bRejectedByCornerRejection && !bRejectedByMaxLookupDistace)
416       Объявляет — bool bIrradianceQuerySuccessful = false;
417       Объявляет — bool bGeometryQuerySuccessful = false;
419       Объявляет — uint NearestRecordIndex = 0;
420       Объявляет — float3 RecordIrradiance;
422       Объявляет — uint Index;
423       Если (ICHashTableFind(EncodeICHashKey(HitPosition, Payload.WorldNormal, IrradianceCachingParameters.Spacing), Index))
425         Объявляет — uint RecordIndex = IrradianceCachingParameters.RWHashToIndex[Index];
427         Объявляет — uint4 RecordIrradianceAndSampleCount = IrradianceCachingParameters.IrradianceCacheRecords[RecordIndex];
428         Объявляет — uint BackfaceHitsCount = IrradianceCachingParameters.IrradianceCacheRecordBackfaceHits[RecordIndex].a;
434         Объявляет — bool bShouldAcceptCacheEntry = false;
436         Объявляет — uint SampleCountThreshold;
438         Если (RenderPassIndex < GetIrradianceCachingQuality())
440           Записывает в SampleCountThreshold значение TotalSamplesOverAllICPasses * DistanceFraction
442         Иначе
444           Записывает в SampleCountThreshold значение 4
447         Записывает в bShouldAcceptCacheEntry значение RecordIrradianceAndSampleCount.w >= SampleCountThreshold
449         Ветка препроцессора — #if IC_BACKFACE_DETECTION
451           Если (RenderPassIndex >= GetIrradianceCachingQuality() && BackfaceHitsCount > RecordIrradianceAndSampleCount.w * BackfaceThresholdRejection)
453             Записывает в bShouldAcceptCacheEntry значение false
457           Если (RenderPassIndex >= GetIrradianceCachingQuality() && BackfaceHitsCount > RecordIrradianceAndSampleCount.w * BackfaceThresholdInsideGeometry)
459             Записывает в bIsValidSample значение false
460             Выходит из ближайшего цикла или switch — break;
464         Если (bShouldAcceptCacheEntry)
466           Записывает в bIrradianceQuerySuccessful значение true
468           Записывает в RecordIrradiance значение asfloat(RecordIrradianceAndSampleCount.xyz) / RecordIrradianceAndSampleCount.w
471         Записывает в bGeometryQuerySuccessful значение true
472         Записывает в NearestRecordIndex значение RecordIndex
475       Если (bIrradianceQuerySuccessful)
478         Обновляет Radiance операцией += с RecordIrradiance * PathThroughput
479         Обновляет LuminanceForFirstBounceRayGuiding операцией += с Luminance(RecordIrradiance * PathThroughput)
480         Выходит из ближайшего цикла или switch — break;
482       Иначе
485         Если (Bounce == 1)
488           Если (RenderPassIndex < GetIrradianceCachingQuality())
490             Если (!bGeometryQuerySuccessful)
493               Объявляет — bool bShouldPlaceNewEntry = RenderPassIndex < 16;
495               Если (bShouldPlaceNewEntry)
497                 Записывает в bShouldEmitGeometryHitPoint значение true
498                 Записывает в IrradianceCacheFinalGatherHitPoint.WorldPosition значение HitPosition
499                 Записывает в IrradianceCacheFinalGatherHitPoint.WorldNormal значение Payload.WorldNormal
500                 Записывает в NewEntrySize значение IrradianceCachingParameters.Spacing
501                 Выходит из ближайшего цикла или switch — break;
504             Иначе
506               Записывает в NearestCacheEntryID значение NearestRecordIndex
514   Объявляет — FLightLoopCount LightLoopCount = LightGridLookup(Payload.TranslatedWorldPos);
517   Объявляет — float4 RandSample = RandSequence.Get4D();
519   Объявляет — float LightPickingCdfSum = 0;
522   Если (MISMode != 0 && SceneLightCount > 0)
525     Объявляет — float3 TranslatedWorldPos = Payload.TranslatedWorldPos;
526     Объявляет — float3 WorldNormal = Payload.WorldNormal;
527     Объявляет — uint PrimitiveLightingChannelMask = Payload.PrimitiveLightingChannelMask;
529     Объявляет — bool IsTransmissiveMaterial = ENABLE_TRANSMISSION && Payload.IsMaterialTransmissive();
531     Цикл — for (uint Index = 0, Num = LightLoopCount.NumLights; Index < Num; ++Index)
533       Объявляет — uint LightIndex = GetLightId(Index, LightLoopCount);
534       Обновляет LightPickingCdfSum операцией += с EstimateLight(LightIndex, TranslatedWorldPos, WorldNormal, PrimitiveLightingChannelMask, IsTransmissiveMaterial)
535       Записывает в LightPickingCdf[Index] значение LightPickingCdfSum
538     Если (LightPickingCdfSum > 0)
541       Объявляет — int LightId;
542       Объявляет — float LightPickPdf = 0;
544       Вызывает SelectLight(RandSample.x * LightPickingCdfSum, LightLoopCount.NumLights, LightPickingCdf, LightId, LightPickPdf)
546       Записывает в LightId значение GetLightId(LightId, LightLoopCount)
548       Объявляет — FLightSample LightSample = SampleLight(LightId, RandSample.yz, TranslatedWorldPos, WorldNormal);
550       Обновляет LightPickPdf операцией /= с LightPickingCdfSum
552       Обновляет LightSample.RadianceOverPdf операцией /= с LightPickPdf
553       Обновляет LightSample.Pdf операцией *= с LightPickPdf
554       Если (LightSample.Pdf > 0)
556         Объявляет — float3 Visibility = float3(1, 1, 1);
558         Если (CastsShadow(LightId))
561           Объявляет — const float SignedPositionBias = IsTransmissiveMaterial ? sign(dot(Payload.WorldNormal, LightSample.Direction)) : 1.0;
563           Объявляет — FRayDesc LightRay;
564           Записывает в LightRay.Origin значение TranslatedWorldPos
565           Записывает в LightRay.TMin значение 0
566           Записывает в LightRay.Direction значение LightSample.Direction
567           Записывает в LightRay.TMax значение LightSample.Distance
568           Вызывает ApplyRayBias(LightRay.Origin, Payload.HitT, SignedPositionBias * Payload.WorldGeoNormal)
570           Объявляет — float AvgRoughness = ApproximateCaustics ? GetAverageRoughness(Payload) : 0.0;
572           Записывает в Visibility значение TraceTransparentVisibilityRay(LightRay, AvgRoughness)
573           Обновляет LightSample.RadianceOverPdf операцией *= с Visibility
577         Если (any(LightSample.RadianceOverPdf > 0))
580           Объявляет — FMaterialEval MaterialEval;
581           Если (Bounce == 0)
583             Записывает в MaterialEval значение RadianceProbe_EvalMaterial(LightSample.Direction, Payload)
585           Иначе
587             Записывает в MaterialEval значение EvalMaterial(-Ray.Direction, LightSample.Direction, Payload, float2(1.0, 0.0))
592           Объявляет — float3 LightContrib = PathThroughput * LightSample.RadianceOverPdf * MaterialEval.Weight * MaterialEval.Pdf;
593           Объявляет — float3 BentNormalVector = LightSample.Direction / LightSample.Pdf / PI * Visibility;
594           Если (MISMode == 2)
596             Обновляет LightContrib операцией *= с MISWeightPower(LightSample.Pdf, MaterialEval.Pdf)
597             Обновляет BentNormalVector операцией *= с MISWeightPower(LightSample.Pdf, MaterialEval.Pdf)
601           Если (Bounce > 0)
603             Вызывает AccumulateRadiance(Radiance, LightContrib)
604             Обновляет LuminanceForFirstBounceRayGuiding операцией += с Luminance(LightContrib)
606           Иначе
609             Если (!IsStationary(LightId))
611               Ветка препроцессора — #ifdef LIGHTMAP_PATH_TRACING_MAIN_RG
612                 Объявляет — float TangentZ = saturate(dot(LightSample.Direction, Payload.WorldNormal));
613                 Вызывает DirectLightingSH.AddIncomingRadiance(Luminance(LightContrib), LightSample.Direction, TangentZ)
614                 Обновляет DirectLightingIrradiance операцией += с LightContrib * TangentZ
615                 Ветка препроцессора — #else
616                   Записывает в DirectLightingSH.R.V0 значение SHBasisFunction3Float(LightSample.Direction).V0 * LightContrib.r
617                   Записывает в DirectLightingSH.R.V1 значение SHBasisFunction3Float(LightSample.Direction).V1 * LightContrib.r
618                   Записывает в DirectLightingSH.R.V2 значение SHBasisFunction3Float(LightSample.Direction).V2 * LightContrib.r
619                   Записывает в DirectLightingSH.G.V0 значение SHBasisFunction3Float(LightSample.Direction).V0 * LightContrib.g
620                   Записывает в DirectLightingSH.G.V1 значение SHBasisFunction3Float(LightSample.Direction).V1 * LightContrib.g
621                   Записывает в DirectLightingSH.G.V2 значение SHBasisFunction3Float(LightSample.Direction).V2 * LightContrib.g
622                   Записывает в DirectLightingSH.B.V0 значение SHBasisFunction3Float(LightSample.Direction).V0 * LightContrib.b
623                   Записывает в DirectLightingSH.B.V1 значение SHBasisFunction3Float(LightSample.Direction).V1 * LightContrib.b
624                   Записывает в DirectLightingSH.B.V2 значение SHBasisFunction3Float(LightSample.Direction).V2 * LightContrib.b
628             Если (IsStationary(LightId) && IsEnvironmentLight(LightId) && CastsShadow(LightId))
630               Обновляет SkyLightBentNormal операцией += с BentNormalVector
639   Объявляет — FMaterialSample MaterialSample;
640   Если (Bounce == 0)
642     Записывает в MaterialSample значение RadianceProbe_SampleMaterial(Payload, RandSample.xyz)
644   Иначе
646     Записывает в MaterialSample значение SampleMaterial(-Ray.Direction, Payload, RandSample.xyz)
649   Если (MaterialSample.Pdf < 0 || asuint(MaterialSample.Pdf) > 0x7F800000)
652     Записывает в Radiance значение float3(1, 0, 1)
653     Выходит из ближайшего цикла или switch — break;
656   Если (!(MaterialSample.Pdf > 0))
659     Выходит из ближайшего цикла или switch — break;
662   Объявляет — float3 NextPathThroughput = PathThroughput * MaterialSample.Weight;
663   Если (!any(NextPathThroughput > 0))
666     Выходит из ближайшего цикла или switch — break;
677   Объявляет — float ContinuationProb = sqrt(saturate(max(NextPathThroughput.x, max(NextPathThroughput.y, NextPathThroughput.z)) / max(PathThroughput.x, max(PathThroughput.y, PathThroughput.z))));
678   Если (ContinuationProb < 1)
681     Объявляет — float RussianRouletteRand = RandSample.w;
682     Если (RussianRouletteRand >= ContinuationProb)
685       Выходит из ближайшего цикла или switch — break;
687     Записывает в PathThroughput значение NextPathThroughput / ContinuationProb
689   Иначе
691     Записывает в PathThroughput значение NextPathThroughput
695   Записывает в Ray.Origin значение Payload.TranslatedWorldPos
696   Записывает в Ray.Direction значение MaterialSample.Direction
697   Записывает в Ray.TMin значение 0
698   Записывает в Ray.TMax значение RAY_DEFAULT_T_MAX
699   Вызывает ApplyRayBias(Ray.Origin, Payload.HitT, MaterialSample.PositionBiasSign * Payload.WorldGeoNormal)
701   Если (ApproximateCaustics)
704     Записывает в PathRoughness значение max(PathRoughness, MaterialSample.Roughness)
707   Если (Bounce == 0)
709     Записывает в RadianceDirection значение Ray.Direction
710     Ветка препроцессора — #if USE_IRRADIANCE_CACHING
711       Записывает в RadianceProbe_Pdf значение MaterialSample.Pdf
713     Записывает в PrimaryRandSample значение RandSample
717   Если (MISMode != 1)
722     Объявляет — const bool bUseMIS = MISMode == 2 && LightPickingCdfSum > 0;
723     Цикл — for (uint Index = 0, Num = LightLoopCount.NumMISLights; Index < Num; ++Index)
725       Объявляет — uint LightId = GetLightId(Index, LightLoopCount);
726       Если ((Payload.PrimitiveLightingChannelMask & GetLightingChannelMask(LightId)) == 0)
729         Переходит к следующей итерации — continue;
732       Объявляет — FLightHit LightResult = TraceLight(Ray, LightId);
734       Если (LightResult.IsMiss())
736         Переходит к следующей итерации — continue;
739       Объявляет — float3 LightContrib = PathThroughput * LightResult.Radiance;
740       Объявляет — float3 BentNormalVector = PathThroughput * MaterialSample.Direction / PI;
742       Если (bUseMIS)
744         Объявляет — float PreviousCdfValue = 0.0;
745         Объявляет — BRANCH if (Index > 0)
747         Записывает в PreviousCdfValue значение LightPickingCdf[Index - 1]
749         Объявляет — float LightPickPdf = (LightPickingCdf[Index] - PreviousCdfValue) / LightPickingCdfSum;
751         Обновляет LightContrib операцией *= с MISWeightPower(MaterialSample.Pdf, LightResult.Pdf * LightPickPdf)
754         Обновляет BentNormalVector операцией *= с MISWeightPower(MaterialSample.Pdf, LightResult.Pdf * LightPickPdf)
757       Если (any(LightContrib > 0))
759         Если (CastsShadow(LightId))
761           Объявляет — FRayDesc LightRay = Ray;
762           Записывает в LightRay.TMax значение LightResult.HitT
763           Объявляет — float3 Visibility = TraceTransparentVisibilityRay(LightRay, PathRoughness);
764           Обновляет LightContrib операцией *= с Visibility
767           Обновляет BentNormalVector операцией *= с Visibility
770         Если (Bounce > 0)
773           Вызывает AccumulateRadiance(Radiance, LightContrib)
775         Иначе
777           Если (!IsStationary(LightId))
779             Ветка препроцессора — #ifdef LIGHTMAP_PATH_TRACING_MAIN_RG
780               Объявляет — float TangentZ = saturate(dot(MaterialSample.Direction, Payload.WorldNormal));
781               Вызывает DirectLightingSH.AddIncomingRadiance(Luminance(LightContrib), MaterialSample.Direction, TangentZ)
782               Обновляет DirectLightingIrradiance операцией += с LightContrib * TangentZ
783               Ветка препроцессора — #else
784                 Записывает в DirectLightingSH.R.V0 значение SHBasisFunction3Float(MaterialSample.Direction).V0 * LightContrib.r
785                 Записывает в DirectLightingSH.R.V1 значение SHBasisFunction3Float(MaterialSample.Direction).V1 * LightContrib.r
786                 Записывает в DirectLightingSH.R.V2 значение SHBasisFunction3Float(MaterialSample.Direction).V2 * LightContrib.r
787                 Записывает в DirectLightingSH.G.V0 значение SHBasisFunction3Float(MaterialSample.Direction).V0 * LightContrib.g
788                 Записывает в DirectLightingSH.G.V1 значение SHBasisFunction3Float(MaterialSample.Direction).V1 * LightContrib.g
789                 Записывает в DirectLightingSH.G.V2 значение SHBasisFunction3Float(MaterialSample.Direction).V2 * LightContrib.g
790                 Записывает в DirectLightingSH.B.V0 значение SHBasisFunction3Float(MaterialSample.Direction).V0 * LightContrib.b
791                 Записывает в DirectLightingSH.B.V1 значение SHBasisFunction3Float(MaterialSample.Direction).V1 * LightContrib.b
792                 Записывает в DirectLightingSH.B.V2 значение SHBasisFunction3Float(MaterialSample.Direction).V2 * LightContrib.b
796           Если (IsStationary(LightId) && IsEnvironmentLight(LightId) && CastsShadow(LightId))
798             Обновляет SkyLightBentNormal операцией += с BentNormalVector
802         Обновляет LuminanceForFirstBounceRayGuiding операцией += с Luminance(LightContrib)
810   Записывает в NumVisibleLights значение 0
813 Ветка препроцессора — #if USE_IRRADIANCE_CACHING
814   Если (bIsValidSample)
816     Если (bShouldEmitGeometryHitPoint)
818       Вызывает EmitGeometryHitPoint(IrradianceCacheFinalGatherHitPoint, NewEntrySize)
821     Если (NearestCacheEntryID != -1)
823       Объявляет — float3 IrradianceToAccumulate = Radiance * RadianceProbe_Pdf;
824       Вызывает ATOMIC_ADD_FLOAT(IrradianceCachingParameters.IrradianceCacheRecords[NearestCacheEntryID].r, IrradianceToAccumulate.r)
825       Вызывает ATOMIC_ADD_FLOAT(IrradianceCachingParameters.IrradianceCacheRecords[NearestCacheEntryID].g, IrradianceToAccumulate.g)
826       Вызывает ATOMIC_ADD_FLOAT(IrradianceCachingParameters.IrradianceCacheRecords[NearestCacheEntryID].b, IrradianceToAccumulate.b)
827       Вызывает InterlockedAdd(IrradianceCachingParameters.IrradianceCacheRecords[NearestCacheEntryID].a, 1)
830   Иначе
832     Ветка препроцессора — #if IC_BACKFACE_DETECTION
833       Если (NearestCacheEntryID != -1)
835         Вызывает InterlockedAdd(IrradianceCachingParameters.IrradianceCacheRecordBackfaceHits[NearestCacheEntryID].a, 1)
841 Записывает в RadianceValue значение Radiance
```

<a id="sym-245461"></a>

## LightmapPathTracingMainRG

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapPathTracing.usf, строка 845 · function

```
[shader ("raygeneration")]void LightmapPathTracingMainRG()
```

AST с фрагментами · строки 845–1049

```
847 Объявляет — uint2 BatchedLaunchIndex = DispatchRaysIndex().xy;
849 Объявляет — uint2 LaunchIndex = uint2(BatchedLaunchIndex.x % GPreviewLightmapPhysicalTileSize, BatchedLaunchIndex.y);
850 Объявляет — int TileIndex = BatchedLaunchIndex.x / GPreviewLightmapPhysicalTileSize;
851 Объявляет — uint2 TexelIndexInPool = LaunchIndex + BatchedTiles[TileIndex].WorkingSetPosition;
852 Объявляет — uint2 TexelIndexInScratch = LaunchIndex + BatchedTiles[TileIndex].ScratchPosition;
854 Объявляет — float3 WorldNormal = GBufferWorldNormal[TexelIndexInScratch].xyz;
855 Объявляет — float3 ShadingNormal = GBufferShadingNormal[TexelIndexInScratch].xyz;
856 Объявляет — bool bMaterialTwoSided = GBufferShadingNormal[TexelIndexInScratch].w;
858 Объявляет — float4 EncodedGBufferWorldPosition = GBufferWorldPosition[TexelIndexInScratch];
860 Объявляет — bool bGBufferSampleValid = true;
861 Если (EncodedGBufferWorldPosition.w == 0.0f)
863   Записывает в bGBufferSampleValid значение false
866 Объявляет — float3 TranslatedWorldPosition = EncodedGBufferWorldPosition.xyz / WorldPositionScalar + DFHackToFloat(PrimaryView.PreViewTranslation);
868 Объявляет — int EffectiveRenderPassIndex = BatchedTiles[TileIndex].RenderPassIndex;
869 Ветка препроцессора — #if USE_IRRADIANCE_CACHING
870   Если (EffectiveRenderPassIndex >= GetIrradianceCachingQuality())
872     Обновляет EffectiveRenderPassIndex операцией -= с GetIrradianceCachingQuality()
874     Ветка препроцессора — #if USE_FIRST_BOUNCE_RAY_GUIDING
875       Если (EffectiveRenderPassIndex >= NumRayGuidingTrialSamples)
877         Обновляет EffectiveRenderPassIndex операцией -= с NumRayGuidingTrialSamples
883 Если (EffectiveRenderPassIndex == 0)
885   Записывает в IrradianceAndSampleCount[TexelIndexInPool] значение float4(0, 0, 0, 0)
886   Записывает в SHDirectionality[TexelIndexInPool] значение float4(0, 0, 0, 0)
887   Записывает в SHCorrectionAndStationarySkyLightBentNormal[TexelIndexInPool] значение float4(0, 0, 0, 0)
890 Если (NumTotalSamples <= 0 || (NumTotalSamples > 0 && BatchedTiles[TileIndex].RenderPassIndex < NumTotalSamples - 1))
892   Объявляет — bool bAnyHemispherePathSampleValid = false;
894   Если (bGBufferSampleValid)
897     Объявляет — uint2 VirtualTextureSpacePosition = BatchedTiles[TileIndex].VirtualTilePosition + LaunchIndex - uint2(2, 2);
898     Объявляет — uint Seed = VirtualTextureSpacePosition.y * BatchedTiles[TileIndex].LightmapSize.x + VirtualTextureSpacePosition.x;
900     Объявляет — float4 PrimaryRandSample = float4(-1, -1, -1, -1);
903     Вызывает UNROLL_N(2)
904     Цикл — for (int HemisphereIndex = 0; HemisphereIndex < (bMaterialTwoSided ? 2 : 1); HemisphereIndex++)
906       Объявляет — FRandomSequence RandSequence = RandomSequenceCreate(Seed, EffectiveRenderPassIndex);
908       Объявляет — uint SampleIndex = 2;
910       Объявляет — float3 RadianceValue = 0;
911       Объявляет — float3 RadianceDirection = 0;
912       Объявляет — float3 DirectLightingIrradiance = 0;
913       Ветка препроцессора — #ifdef LIGHTMAP_PATH_TRACING_MAIN_RG
914         Объявляет — FL2SHAndCorrection DirectLightingSH = (FL2SHAndCorrection)0;
915         Ветка препроцессора — #else
916           Объявляет — FThreeBandSHVectorRGBFloat DirectLightingSH = (FThreeBandSHVectorRGBFloat)0;
918       Объявляет — float LuminanceForFirstBounceRayGuiding = 0;
919       Объявляет — float3 SkyLightBentNormal = 0;
921       Объявляет — float3 EffectiveShadingNormal = HemisphereIndex == 0 ? ShadingNormal : -ShadingNormal;
923       Объявляет — bool bPathSampleValid = true;
925       Вызывает PathTracingKernel( BatchedTiles[TileIndex].RenderPassIndex, TranslatedWorldPosition, EffectiveShadingNormal, RandSequence, SampleIndex, bPathSampleValid, RadianceValue, RadianceDirection, DirectLightingIrradiance, DirectLightingSH, LuminanceForFirstBounceRayGuiding, SkyLightBentNormal, PrimaryRandSample )
941       Если (any(isnan(RadianceValue)) || any(RadianceValue < 0) || any(isinf(RadianceValue)))
943         Записывает в bPathSampleValid значение false
946       Если (bPathSampleValid)
948         Ветка препроцессора — #if USE_FIRST_BOUNCE_RAY_GUIDING
949           Объявляет — int MinRenderPassIndex = 0;
950           Объявляет — int MaxRenderPassIndex = NumRayGuidingTrialSamples;
952           Ветка препроцессора — #if USE_IRRADIANCE_CACHING
953             Обновляет MinRenderPassIndex операцией += с GetIrradianceCachingQuality()
954             Обновляет MaxRenderPassIndex операцией += с GetIrradianceCachingQuality()
957           Если (BatchedTiles[TileIndex].RenderPassIndex >= MinRenderPassIndex && BatchedTiles[TileIndex].RenderPassIndex < MaxRenderPassIndex)
959             Объявляет — float2 Point = PrimaryRandSample.yx;
960             Объявляет — int2 ClusterPosition = clamp((int2)LaunchIndex - int2(2, 2), int2(0, 0), int2(63, 63)) / TEXEL_CLUSTER_SIZE;
961             Объявляет — float2 JitteredBin = Point * DIRECTIONAL_BINS_ONE_DIM;
962             Объявляет — int2 PositionInBin = clamp(JitteredBin, float2(0, 0), float2(DIRECTIONAL_BINS_ONE_DIM - 1, DIRECTIONAL_BINS_ONE_DIM - 1));
963             Объявляет — int2 FinalPosition = ClusterPosition * DIRECTIONAL_BINS_ONE_DIM + PositionInBin;
966             Объявляет — float Illuminance = LuminanceForFirstBounceRayGuiding * saturate(dot(RadianceDirection, EffectiveShadingNormal));
968             Вызывает InterlockedMax(RayGuidingLuminance[BatchedTiles[TileIndex].WorkingSetPosition / GPreviewLightmapPhysicalTileSize * CDF_TILE_SIZE + FinalPosition], asuint(max(Illuminance, 0)))
974         Объявляет — FL2SHAndCorrection SH = (FL2SHAndCorrection)0;
976         Объявляет — float TangentZ = saturate(dot(RadianceDirection, EffectiveShadingNormal));
977         Вызывает SH.AddIncomingRadiance(Luminance(RadianceValue), RadianceDirection, TangentZ)
979         Обновляет IrradianceAndSampleCount[TexelIndexInPool].rgb операцией += с float3(RadianceValue * TangentZ / PI)
980         Обновляет SHDirectionality[TexelIndexInPool] операцией += с SH.L2SHCoefficients
981         Обновляет SHCorrectionAndStationarySkyLightBentNormal[TexelIndexInPool].x операцией += с SH.Correction
984         Ветка препроцессора — #ifdef LIGHTMAP_PATH_TRACING_MAIN_RG
986           Обновляет IrradianceAndSampleCount[TexelIndexInPool].rgb операцией += с DirectLightingIrradiance / PI
987           Обновляет SHDirectionality[TexelIndexInPool] операцией += с DirectLightingSH.L2SHCoefficients
988           Обновляет SHCorrectionAndStationarySkyLightBentNormal[TexelIndexInPool].x операцией += с DirectLightingSH.Correction
992         Обновляет SHCorrectionAndStationarySkyLightBentNormal[TexelIndexInPool].yzw операцией += с SkyLightBentNormal
995       Записывает в bAnyHemispherePathSampleValid значение bAnyHemispherePathSampleValid || bPathSampleValid
999   Объявляет — uint SampleCount = asuint(IrradianceAndSampleCount[TexelIndexInPool].w);
1001   Ветка препроцессора — #if 0 // Smooth invalidation. This path is currently disabled to avoid inconsistency when saving baked results.
1002     Если (BatchedTiles[TileIndex].FrameIndex < LastInvalidationFrame)
1004       Если (SampleCount > 0)
1006         Объявляет — float L = Luminance(IrradianceAndSampleCount[TexelIndexInPool].rgb / SampleCount);
1007         Объявляет — int HistoryWeight = 2.0f / (1.0f + L * L);
1008         Записывает в IrradianceAndSampleCount[TexelIndexInPool].rgb значение IrradianceAndSampleCount[TexelIndexInPool].rgb / SampleCount * HistoryWeight
1009         Записывает в SHDirectionality[TexelIndexInPool] значение SHDirectionality[TexelIndexInPool] / SampleCount * HistoryWeight
1010         Записывает в SampleCount значение HistoryWeight
1015   Если (bAnyHemispherePathSampleValid)
1016     Операция — SampleCount++
1018   Записывает в IrradianceAndSampleCount[TexelIndexInPool].a значение asfloat(SampleCount)
1021 Ветка препроцессора — #if 0 // Debug: Ray guiding PDF visualization
1023   Объявляет — int2 ClusterPosition = clamp((int2)LaunchIndex - int2(2, 2), int2(0, 0), int2(63, 63)) / TEXEL_CLUSTER_SIZE;
1024   Объявляет — int2 PositionInBin = clamp((int2)LaunchIndex - int2(2, 2), int2(0, 0), int2(63, 63)) % DIRECTIONAL_BINS_ONE_DIM;
1025   Объявляет — int2 FinalPosition = ClusterPosition * DIRECTIONAL_BINS_ONE_DIM + PositionInBin;
1027   Записывает в IrradianceAndSampleCount[TexelIndexInPool].rgb значение ( asfloat(RayGuidingCDF[BatchedTiles[TileIndex].WorkingSetPosition / GPreviewLightmapPhysicalTileSize * CDF_TILE_SIZE + LaunchIndex]).xxx / (1 + asuint(IrradianceAndSampleCount[TexelIndexInPool].a)) )
1031   Записывает в SHDirectionality[TexelIndexInPool] значение float4(1, 0, 0, 0)
1032   Записывает в SHCorrectionAndStationarySkyLightBentNormal[TexelIndexInPool].x значение 1
1036 Ветка препроцессора — #if 0 // Debug: GBuffer shading normal visualization
1038   Объявляет — const half LogBlackPoint = 0.01858136;
1040   Объявляет — float3 ShadingNormal = GBufferShadingNormal[TexelIndexInScratch].xyz * 0.5f + 0.5f;
1042   Записывает в IrradianceAndSampleCount[TexelIndexInPool].rgb значение ShadingNormal
1043   Записывает в IrradianceAndSampleCount[TexelIndexInPool].a значение asfloat(1)
1045   Записывает в SHDirectionality[TexelIndexInPool] значение float4(1, 0, 0, 0)
1046   Записывает в SHCorrectionAndStationarySkyLightBentNormal[TexelIndexInPool].x значение 1
```

<a id="sym-245462"></a>

## MortonEncode3

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapPathTracing.usf, строка 1072 · function

```
uint MortonEncode3(uint3 Pixel)
```

AST · строки 1072–1076

```
1074 Объявляет — uint Morton = MortonCode3(Pixel.x & 0xFF) | (MortonCode3(Pixel.y & 0xFF) << 1) | (MortonCode3(Pixel.z & 0xFF) << 1);
1075 Возвращает Morton
```

<a id="sym-245463"></a>

## FLightShaderConstants::FillLightShaderParameters

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapPathTracing.usf, строка 1097 · function

```
void FLightShaderConstants::FillLightShaderParameters(inout FLightShaderParameters LightShaderParameters)
```

AST · строки 1097–1115

```
1099 Объявляет — const FDFVector3 WorldPosition = MakeDFVector3(PositionHigh, PositionLow);
1101 Записывает в LightShaderParameters.TranslatedWorldPosition значение DFFastAddDemote(WorldPosition, PrimaryView.PreViewTranslation)
1102 Записывает в LightShaderParameters.InvRadius значение InvRadius
1103 Записывает в LightShaderParameters.Color значение Color
1104 Записывает в LightShaderParameters.FalloffExponent значение FalloffExponent
1105 Записывает в LightShaderParameters.Direction значение Direction
1106 Записывает в LightShaderParameters.SpecularScale значение SpecularScale
1107 Записывает в LightShaderParameters.DiffuseScale значение DiffuseScale
1108 Записывает в LightShaderParameters.Tangent значение Tangent
1109 Записывает в LightShaderParameters.SourceRadius значение SourceRadius
1110 Записывает в LightShaderParameters.SpotAngles значение SpotAngles
1111 Записывает в LightShaderParameters.SoftSourceRadius значение SoftSourceRadius
1112 Записывает в LightShaderParameters.SourceLength значение SourceLength
1113 Записывает в LightShaderParameters.RectLightBarnCosAngle значение RectLightBarnCosAngle
1114 Записывает в LightShaderParameters.RectLightBarnLength значение RectLightBarnLength
```

<a id="sym-245464"></a>

## GenerateOcclusionRay

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapPathTracing.usf, строка 1118 · function

```
bool GenerateOcclusionRay(int LightType,FLightShaderParameters LightParameters,float3 TranslatedWorldPosition,float3 WorldNormal,float2 RandSample,inout float3 RayOrigin,inout float3 RayDirection,inout float RayTMin,inout float RayTMax)
```

AST · строки 1118–1192

```
1130 Если (LightType == LIGHT_TYPE_DIRECTIONAL)
1132   Вызывает GenerateDirectionalLightOcclusionRay( LightParameters, TranslatedWorldPosition, WorldNormal, RandSample, /* out */ RayOrigin, /* out */ RayDirection, /* out */ RayTMin, /* out */ RayTMax)
1141 Иначе
1141   Если (LightType == LIGHT_TYPE_POINT || LightType == LIGHT_TYPE_SPOT)
1143     Если (LightType == LIGHT_TYPE_SPOT)
1146       Объявляет — float3 LightDirection = normalize(LightParameters.TranslatedWorldPosition - TranslatedWorldPosition);
1147       Объявляет — float CosAngle = LightParameters.SpotAngles.x;
1148       Если (!(dot(LightDirection, LightParameters.Direction) >= CosAngle))
1151         Возвращает false
1154     Объявляет — float RayPdf;
1155     Если (LightParameters.SourceLength > 0.0)
1157       Возвращает GenerateCapsuleLightOcclusionRayWithSolidAngleSampling( LightParameters, TranslatedWorldPosition, WorldNormal, RandSample, /* out */ RayOrigin, /* out */ RayDirection, /* out */ RayTMin, /* out */ RayTMax, /* out */ RayPdf)
1167     Возвращает GenerateSphereLightOcclusionRayWithSolidAngleSampling( LightParameters, TranslatedWorldPosition, WorldNormal, RandSample, /* out */ RayOrigin, /* out */ RayDirection, /* out */ RayTMin, /* out */ RayTMax, /* out */ RayPdf)
1177   Иначе
1177     Если (LightType == LIGHT_TYPE_RECT)
1179       Объявляет — float RayPdf = 0.0;
1180       Возвращает GenerateRectLightOcclusionRay( LightParameters, TranslatedWorldPosition, WorldNormal, RandSample, /* out */ RayOrigin, /* out */ RayDirection, /* out */ RayTMin, /* out */ RayTMax, /* out */ RayPdf)
1191 Возвращает true
```

<a id="sym-245465"></a>

## VolumetricLightmapPathTracingMainRG

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapPathTracing.usf, строка 1197 · function

```
[shader ("raygeneration")]void VolumetricLightmapPathTracingMainRG()
```

AST с фрагментами · строки 1197–1388

```
1199 Объявляет — uint BrickVolumeSize = 4 * 4 * 4;
1200 Объявляет — uint BrickIndex = DispatchRaysIndex().x / BrickVolumeSize + BrickBatchOffset;
1201 Если (BrickIndex >= NumTotalBricks)
1201   Завершает вызов без значения
1202 Объявляет — uint CellIndex = DispatchRaysIndex().x % BrickVolumeSize;
1203 Объявляет — uint3 CellPosInBrick = ComputeBrickLayoutPosition(CellIndex, uint3(4, 4, 4));
1204 Объявляет — uint PaddedBrickSize = 4 + 1;
1205 Объявляет — uint3 VoxelPos = ComputeBrickLayoutPosition(DispatchRaysIndex().x / BrickVolumeSize, uint3(256, 256, 256)) * PaddedBrickSize + CellPosInBrick;
1207 Объявляет — bool bIsValidSample = true;
1209 Объявляет — int EffectiveRenderPassIndex = FrameNumber;
1210 Ветка препроцессора — #if USE_IRRADIANCE_CACHING
1211   Если (EffectiveRenderPassIndex >= GetIrradianceCachingQuality())
1213     Обновляет EffectiveRenderPassIndex операцией -= с GetIrradianceCachingQuality()
1217 Если (EffectiveRenderPassIndex == 0)
1219   Записывает в AmbientVector[VoxelPos] значение float4(0, 0, 0, 0)
1221   Записывает в SHCoefficients0R[VoxelPos] значение float4(0, 0, 0, 0)
1222   Записывает в SHCoefficients1R[VoxelPos] значение float4(0, 0, 0, 0)
1224   Записывает в SHCoefficients0G[VoxelPos] значение float4(0, 0, 0, 0)
1225   Записывает в SHCoefficients1G[VoxelPos] значение float4(0, 0, 0, 0)
1227   Записывает в SHCoefficients0B[VoxelPos] значение float4(0, 0, 0, 0)
1228   Записывает в SHCoefficients1B[VoxelPos] значение float4(0, 0, 0, 0)
1230   Записывает в SkyBentNormal[VoxelPos] значение float4(0, 0, 0, 0)
1233 Объявляет — int3 CellPosInVLM = (BrickRequests[BrickIndex].xyz * 4 + CellPosInBrick) * BrickRequests[BrickIndex].w;
1234 Объявляет — uint Seed = ComputeBrickLinearAddress(CellPosInVLM, IndirectionTextureDim * 4);
1236 Объявляет — float3 RandSample = float3( Halton(MortonEncode3(CellPosInVLM) + EffectiveRenderPassIndex, 2), Halton(MortonEncode3(CellPosInVLM) + EffectiveRenderPassIndex, 3), Halton(MortonEncode3(CellPosInVLM) + EffectiveRenderPassIndex, 5) );
1241 Объявляет — float3 Jitter = RandSample;
1243 Объявляет — float3 JitteredCellPosInVLM = (BrickRequests[BrickIndex].xyz * 4 + CellPosInBrick + Jitter - float3(0.5, 0.5, 0.5)) * BrickRequests[BrickIndex].w;
1244 Объявляет — float3 DetailCellSize = VolumeSize.xyz / IndirectionTextureDim / 4;
1245 Объявляет — float3 WorldPosition = VolumeMin.xyz + DetailCellSize * JitteredCellPosInVLM;
1246 Объявляет — float3 TranslatedWorldPosition = WorldPosition + DFHackToFloat(PrimaryView.PreViewTranslation);
1248 Объявляет — int NumValidHalfSamples = 0;
1250 Вызывает UNROLL_N(2)
1251 Цикл — for (int HalfSampleIndex = 0; HalfSampleIndex < 2; HalfSampleIndex++)
1253   Объявляет — float3 ShadingNormal = float3(0, 0, (HalfSampleIndex == 0) ? 1 : -1);
1255   Объявляет — float3 RadianceValue = 0;
1256   Объявляет — float3 RadianceDirection = 0;
1257   Объявляет — float3 DirectLightingIrradiance = 0;
1258   Ветка препроцессора — #ifdef LIGHTMAP_PATH_TRACING_MAIN_RG
1259     Объявляет — FL2SHAndCorrection DirectLightingSH = (FL2SHAndCorrection)0;
1260     Ветка препроцессора — #else
1261       Объявляет — FThreeBandSHVectorRGBFloat DirectLightingSH = (FThreeBandSHVectorRGBFloat)0;
1263   Объявляет — float LuminanceForFirstBounceRayGuiding = 0;
1264   Объявляет — float3 SkyLightBentNormal = 0;
1265   Объявляет — float4 PrimaryRandSample;
1267   Если (bIsValidSample)
1269     Объявляет — RandomSequence RandSequence = RandomSequenceCreate(Seed, EffectiveRenderPassIndex);
1270     Объявляет — uint SampleIndex = 4;
1272     Вызывает PathTracingKernel( FrameNumber, TranslatedWorldPosition, ShadingNormal, RandSequence, SampleIndex, bIsValidSample, RadianceValue, RadianceDirection, DirectLightingIrradiance, DirectLightingSH, LuminanceForFirstBounceRayGuiding, SkyLightBentNormal, PrimaryRandSample)
1288   Если (any(isnan(RadianceValue)) || any(RadianceValue < 0))
1290     Записывает в bIsValidSample значение false
1293   Если (bIsValidSample)
1295     Операция — NumValidHalfSamples++
1297     Объявляет — FThreeBandSHVectorRGBFloat SH;
1298     Записывает в SH.R.V0 значение SHBasisFunction3Float(RadianceDirection).V0 * RadianceValue.r
1299     Записывает в SH.R.V1 значение SHBasisFunction3Float(RadianceDirection).V1 * RadianceValue.r
1300     Записывает в SH.R.V2 значение SHBasisFunction3Float(RadianceDirection).V2 * RadianceValue.r
1301     Записывает в SH.G.V0 значение SHBasisFunction3Float(RadianceDirection).V0 * RadianceValue.g
1302     Записывает в SH.G.V1 значение SHBasisFunction3Float(RadianceDirection).V1 * RadianceValue.g
1303     Записывает в SH.G.V2 значение SHBasisFunction3Float(RadianceDirection).V2 * RadianceValue.g
1304     Записывает в SH.B.V0 значение SHBasisFunction3Float(RadianceDirection).V0 * RadianceValue.b
1305     Записывает в SH.B.V1 значение SHBasisFunction3Float(RadianceDirection).V1 * RadianceValue.b
1306     Записывает в SH.B.V2 значение SHBasisFunction3Float(RadianceDirection).V2 * RadianceValue.b
1308     Обновляет AmbientVector[VoxelPos].x операцией += с SH.R.V0.x
1309     Обновляет AmbientVector[VoxelPos].y операцией += с SH.G.V0.x
1310     Обновляет AmbientVector[VoxelPos].z операцией += с SH.B.V0.x
1312     Обновляет SHCoefficients0R[VoxelPos] операцией += с float4(SH.R.V0.yzw, SH.R.V1.x)
1313     Обновляет SHCoefficients1R[VoxelPos] операцией += с float4(SH.R.V1.yzw, SH.R.V2)
1315     Обновляет SHCoefficients0G[VoxelPos] операцией += с float4(SH.G.V0.yzw, SH.G.V1.x)
1316     Обновляет SHCoefficients1G[VoxelPos] операцией += с float4(SH.G.V1.yzw, SH.G.V2)
1318     Обновляет SHCoefficients0B[VoxelPos] операцией += с float4(SH.B.V0.yzw, SH.B.V1.x)
1319     Обновляет SHCoefficients1B[VoxelPos] операцией += с float4(SH.B.V1.yzw, SH.B.V2)
1321     Если (HalfSampleIndex == 0)
1323       Обновляет SkyBentNormal[VoxelPos].rgb операцией += с SkyLightBentNormal
1326     Ветка препроцессора — #ifndef LIGHTMAP_PATH_TRACING_MAIN_RG
1327       Обновляет AmbientVector[VoxelPos].x операцией += с DirectLightingSH.R.V0.x
1328       Обновляет AmbientVector[VoxelPos].y операцией += с DirectLightingSH.G.V0.x
1329       Обновляет AmbientVector[VoxelPos].z операцией += с DirectLightingSH.B.V0.x
1331       Обновляет SHCoefficients0R[VoxelPos] операцией += с float4(DirectLightingSH.R.V0.yzw, DirectLightingSH.R.V1.x)
1332       Обновляет SHCoefficients1R[VoxelPos] операцией += с float4(DirectLightingSH.R.V1.yzw, DirectLightingSH.R.V2)
1334       Обновляет SHCoefficients0G[VoxelPos] операцией += с float4(DirectLightingSH.G.V0.yzw, DirectLightingSH.G.V1.x)
1335       Обновляет SHCoefficients1G[VoxelPos] операцией += с float4(DirectLightingSH.G.V1.yzw, DirectLightingSH.G.V2)
1337       Обновляет SHCoefficients0B[VoxelPos] операцией += с float4(DirectLightingSH.B.V0.yzw, DirectLightingSH.B.V1.x)
1338       Обновляет SHCoefficients1B[VoxelPos] операцией += с float4(DirectLightingSH.B.V1.yzw, DirectLightingSH.B.V2)
1343 Если (NumValidHalfSamples > 0)
1345   Объявляет — uint SampleCount = asuint(AmbientVector[VoxelPos].w);
1346   Записывает в AmbientVector[VoxelPos].w значение asfloat(SampleCount + 1)
1350 Если (FrameNumber < 32 && length(LightShaderParametersArray[0].Direction) > 0)
1352   Если (FrameNumber == 0)
1354     Записывает в DirectionalLightShadowing[VoxelPos] значение 0
1357   Объявляет — FLightShaderParameters LightParameters;
1358   Вызывает LightShaderParametersArray[0].FillLightShaderParameters(LightParameters)
1360   Объявляет — float2 RandSample = float2( Halton(StrongIntegerHash(Seed) + FrameNumber, 5), Halton(StrongIntegerHash(Seed) + FrameNumber, 7) );
1365   Объявляет — FRayDesc Ray;
1366   Объявляет — bool bIsValidRay = GenerateOcclusionRay( LIGHT_TYPE_DIRECTIONAL, LightParameters, TranslatedWorldPosition, float3(0, 0, 1), RandSample, /* out */ Ray.Origin, /* out */ Ray.Direction, /* out */ Ray.TMin, /* out */ Ray.TMax);
1376   Если (bIsValidRay)
1378     Объявляет — uint RayFlags = RAY_FLAG_ACCEPT_FIRST_HIT_AND_END_SEARCH;
1380     Объявляет — FMinimalPayload MinimalPayload = TraceLightmapVisibilityRay( TLAS, RayFlags, Ray);
1385     Обновляет DirectionalLightShadowing[VoxelPos] операцией += с (MinimalPayload.IsMiss() ? 1 : 0) / 32.0f
```

<a id="sym-245466"></a>

## StationaryLightShadowTracingMainRG

Plugins/Experimental/GPULightmass/Shaders/Private/LightmapPathTracing.usf, строка 1397 · function

```
[shader ("raygeneration")]void StationaryLightShadowTracingMainRG()
```

AST с фрагментами · строки 1397–1484

```
1399 Объявляет — uint2 BatchedLaunchIndex = DispatchRaysIndex().xy;
1401 Объявляет — uint2 LaunchIndex = uint2(BatchedLaunchIndex.x % GPreviewLightmapPhysicalTileSize, BatchedLaunchIndex.y);
1402 Объявляет — int TileIndex = BatchedLaunchIndex.x / GPreviewLightmapPhysicalTileSize;
1403 Объявляет — uint2 TexelIndexInPool = LaunchIndex + BatchedTiles[TileIndex].WorkingSetPosition;
1404 Объявляет — uint2 TexelIndexInScratch = LaunchIndex + BatchedTiles[TileIndex].ScratchPosition;
1406 Объявляет — int ChannelIndex = ChannelIndexArray[TileIndex];
1408 Объявляет — bool bGBufferSampleValid = true;
1410 Объявляет — float4 EncodedGBufferWorldPosition = GBufferWorldPosition[TexelIndexInScratch];
1412 Если (EncodedGBufferWorldPosition.w == 0.0f)
1414   Записывает в bGBufferSampleValid значение false
1417 Объявляет — float3 TranslatedWorldPosition = EncodedGBufferWorldPosition.xyz / WorldPositionScalar + DFHackToFloat(PrimaryView.PreViewTranslation);
1419 Если (bGBufferSampleValid)
1421   Объявляет — float3 WorldNormal = GBufferWorldNormal[TexelIndexInScratch].xyz;
1422   Объявляет — float3 ShadingNormal = GBufferShadingNormal[TexelIndexInScratch].xyz;
1423   Объявляет — bool bMaterialTwoSided = GBufferShadingNormal[TexelIndexInScratch].w;
1426   Объявляет — uint2 VirtualTextureSpacePosition = BatchedTiles[TileIndex].VirtualTilePosition + LaunchIndex - uint2(2, 2);
1427   Объявляет — uint Seed = VirtualTextureSpacePosition.y * BatchedTiles[TileIndex].LightmapSize.x + VirtualTextureSpacePosition.x;
1429   Объявляет — int LightType = LightTypeArray[TileIndex];
1430   Объявляет — FLightShaderParameters LightParameters;
1431   Вызывает LightShaderParametersArray[TileIndex].FillLightShaderParameters(LightParameters)
1433   Объявляет — bool bAnyHemisphereRaySampleValid = false;
1434   Объявляет — uint Visibility = 0;
1436   Вызывает UNROLL_N(2)
1437   Цикл — for (int HemisphereIndex = 0; HemisphereIndex < (bMaterialTwoSided ? 2 : 1); HemisphereIndex++)
1439     Объявляет — float2 RandSample = float2( Halton(StrongIntegerHash(Seed) + LightSampleIndexArray[TileIndex], 5), Halton(StrongIntegerHash(Seed) + LightSampleIndexArray[TileIndex], 7) );
1444     Объявляет — float3 EffectiveWorldNormal = HemisphereIndex == 0 ? WorldNormal : -WorldNormal;
1446     Объявляет — bool bRaySampleValid = true;
1448     Объявляет — FRayDesc Ray;
1449     Обновляет bRaySampleValid операцией &= с GenerateOcclusionRay( LightType, LightParameters, TranslatedWorldPosition, EffectiveWorldNormal, RandSample, /* out */ Ray.Origin, /* out */ Ray.Direction, /* out */ Ray.TMin, /* out */ Ray.TMax)
1459     Вызывает ApplyRayBias(Ray.Origin, LightType == LIGHT_TYPE_DIRECTIONAL ? 1.0f : max(Ray.TMax - Ray.TMin, 0.0f), EffectiveWorldNormal)
1461     Если (bRaySampleValid)
1463       Объявляет — uint RayFlags = RAY_FLAG_ACCEPT_FIRST_HIT_AND_END_SEARCH;
1465       Объявляет — FMinimalPayload MinimalPayload = TraceLightmapVisibilityRay( TLAS, RayFlags, Ray);
1470       Записывает в Visibility значение max(Visibility, MinimalPayload.IsMiss() ? 1 : 0)
1473     Записывает в bAnyHemisphereRaySampleValid значение bAnyHemisphereRaySampleValid || bRaySampleValid
1476   Если (bAnyHemisphereRaySampleValid)
1478     Записывает в ShadowMask[TexelIndexInPool][ChannelIndex] значение asfloat(asuint(ShadowMask[TexelIndexInPool][ChannelIndex]) + Visibility)
1479     Объявляет — uint SampleCount = asuint(ShadowMaskSampleCount[TexelIndexInPool][ChannelIndex]);
1480     Операция — SampleCount++
1481     Записывает в ShadowMaskSampleCount[TexelIndexInPool][ChannelIndex] значение asfloat(SampleCount)
```

<a id="sym-245467"></a>

## StaticShadowDepthMapTracingRG

Plugins/Experimental/GPULightmass/Shaders/Private/StaticShadowDepthMap.usf, строка 18 · function

```
[shader ("raygeneration")]void StaticShadowDepthMapTracingRG()
```

AST · строки 18–73

```
20 Объявляет — const float2 Fraction = float2(DispatchRaysIndex().xy) / ((ShadowMapSize - 1) * StaticShadowDepthMapSuperSampleFactor);
21 Ветка препроцессора — #if LIGHT_TYPE == 0
22   Объявляет — const float4 LightSpaceStartPosition = float4( LightSpaceImportanceBoundsMin.xy + Fraction * (LightSpaceImportanceBoundsMax.xy - LightSpaceImportanceBoundsMin.xy), LightSpaceImportanceBoundsMin.z, 1);
26   Объявляет — const float4 LightSpaceEndPosition = float4(LightSpaceStartPosition.x, LightSpaceStartPosition.y, LightSpaceImportanceBoundsMax.z, 1);
27   Ветка препроцессора — #elif LIGHT_TYPE == 1
28     Объявляет — const float4 LightSpaceStartPosition = float4(0, 0, 0, 1);
29     Объявляет — const float4 LightSpaceEndPosition = float4( LightSpaceImportanceBoundsMin.xy + Fraction * (LightSpaceImportanceBoundsMax.xy - LightSpaceImportanceBoundsMin.xy), LightSpaceImportanceBoundsMax.z, 1);
33     Ветка препроцессора — #else
34       Объявляет — const float Phi = Fraction.y * PI;
35       Объявляет — const float SinPhi = sin(Phi);
36       Объявляет — const float Theta = Fraction.x * 2 * PI;
37       Объявляет — const float3 Direction = normalize(float3(cos(Theta) * SinPhi, sin(Theta) * SinPhi, cos(Phi)));
39       Объявляет — const float4 LightSpaceStartPosition = float4(0, 0, 0, 1);
40       Объявляет — const float4 LightSpaceEndPosition = float4(Direction * MaxPossibleDistance, 1);
43 Объявляет — const float3 WorldSpaceStartPosition = mul(LightSpaceStartPosition, LightToWorld).xyz;
44 Объявляет — const float3 WorldSpaceEndPosition = mul(LightSpaceEndPosition, LightToWorld).xyz;
46 Объявляет — FRayDesc Ray;
47 Записывает в Ray.Origin значение WorldSpaceStartPosition
48 Записывает в Ray.Direction значение normalize(WorldSpaceEndPosition - WorldSpaceStartPosition)
49 Записывает в Ray.TMin значение 0
50 Записывает в Ray.TMax значение length(WorldSpaceEndPosition - WorldSpaceStartPosition)
52 Объявляет — const uint RayFlags = 0;
54 Объявляет — FMinimalPayload MinimalPayload = TraceLightmapVisibilityRay( TLAS, RayFlags, Ray);
59 Если (MinimalPayload.IsHit())
61   Ветка препроцессора — #if LIGHT_TYPE == 0 || LIGHT_TYPE == 2
62     Записывает в DepthMapTexture[DispatchRaysIndex().xy] значение MinimalPayload.HitT / MaxPossibleDistance
63     Ветка препроцессора — #elif LIGHT_TYPE == 1
64       Объявляет — const float4 WorldSpaceHitPosition = float4(Ray.Origin + Ray.Direction * MinimalPayload.HitT, 1);
65       Объявляет — const float4 LightSpaceHitPosition = mul(WorldSpaceHitPosition, WorldToLight);
66       Записывает в DepthMapTexture[DispatchRaysIndex().xy] значение LightSpaceHitPosition.z / MaxPossibleDistance
69 Иначе
71   Записывает в DepthMapTexture[DispatchRaysIndex().xy] значение 1
```

<a id="sym-245468"></a>

## VLMVoxelizationVS

Plugins/Experimental/GPULightmass/Shaders/Private/VolumetricLightmapVoxelization.usf, строка 22 · function

```
void VLMVoxelizationVS(FVertexFactoryInput Input,out FVLMVoxelizationVSToGS Output)
```

AST · строки 22–32

```
27 Записывает в ResolvedView значение ResolveView()
29 Объявляет — FVertexFactoryIntermediates VFIntermediates = GetVertexFactoryIntermediates(Input);
30 Записывает в Output.WorldPosition значение VertexFactoryGetWorldPosition(Input, VFIntermediates) - float4(DFHackToFloat(ResolvedView.PreViewTranslation), 0.0f)
31 Записывает в Output.WorldPosition значение float4((Output.WorldPosition.xyz - VLMVoxelizationParams.VolumeCenter.xyz) / max(VLMVoxelizationParams.VolumeExtent.xyz, float3(0.0001, 0.0001, 0.0001)), 1.0f)
```

<a id="sym-245469"></a>

## VLMVoxelizationGS

Plugins/Experimental/GPULightmass/Shaders/Private/VolumetricLightmapVoxelization.usf, строка 44 · function

```
[maxvertexcount (3)]void VLMVoxelizationGS(triangle FVLMVoxelizationVSToGS Inputs[3],inout TriangleStream<FVLMVoxelizationVertex> OutStream)
```

AST · строки 44–151

```
47 Объявляет — float3 TriangleNormal = normalize(cross(Inputs[1].WorldPosition.xyz - Inputs[0].WorldPosition.xyz, Inputs[2].WorldPosition.xyz - Inputs[0].WorldPosition.xyz));
48 Объявляет — float3 AxisProjection = abs(TriangleNormal);
50 Объявляет — float MaxAxisProjection = -1;
51 Объявляет — uint DominantAxis;
52 Если (AxisProjection.x > MaxAxisProjection)
54   Записывает в MaxAxisProjection значение AxisProjection.x
55   Записывает в DominantAxis значение 0
57 Если (AxisProjection.y > MaxAxisProjection)
59   Записывает в MaxAxisProjection значение AxisProjection.y
60   Записывает в DominantAxis значение 1
62 Если (AxisProjection.z > MaxAxisProjection)
64   Записывает в MaxAxisProjection значение AxisProjection.z
65   Записывает в DominantAxis значение 2
69 Объявляет — FVLMVoxelizationVertex Vertices[3];
71 Цикл — for (int i = 0; i < 3; i++)
73   Объявляет — FVLMVoxelizationVSToGS Input = Inputs[i];
75   Объявляет — FVLMVoxelizationVertex Vertex = (FVLMVoxelizationVertex)0;
76   Если (DominantAxis == 0)
78     Записывает в Vertex.ScreenPosition.xyz значение Input.WorldPosition.yzx
80   Иначе
80     Если (DominantAxis == 1)
82       Записывает в Vertex.ScreenPosition.xyz значение Input.WorldPosition.zxy
84     Иначе
86       Записывает в Vertex.ScreenPosition.xyz значение Input.WorldPosition.xyz
88   Записывает в Vertex.ScreenPosition.w значение 1.0f
90   Записывает в Vertex.DominantAxis значение DominantAxis
92   Записывает в Vertices[i] значение Vertex
95 Ветка препроцессора — #if SOFTWARE_CONSERVATIVE_RASTERIZATION
97   Объявляет — float4 AABB;
98   Записывает в AABB.xy значение Vertices[0].ScreenPosition.xy
99   Записывает в AABB.zw значение Vertices[0].ScreenPosition.xy
100   Записывает в AABB.xy значение min(AABB.xy, Vertices[1].ScreenPosition.xy)
101   Записывает в AABB.zw значение max(AABB.zw, Vertices[1].ScreenPosition.xy)
102   Записывает в AABB.xy значение min(AABB.xy, Vertices[2].ScreenPosition.xy)
103   Записывает в AABB.zw значение max(AABB.zw, Vertices[2].ScreenPosition.xy)
104   Обновляет AABB.xy операцией -= с float2(1.0f / VLMVoxelizationParams.VolumeMaxDim / SUPER_RESOLUTION_FACTOR, 1.0f / VLMVoxelizationParams.VolumeMaxDim / SUPER_RESOLUTION_FACTOR)
105   Обновляет AABB.zw операцией += с float2(1.0f / VLMVoxelizationParams.VolumeMaxDim / SUPER_RESOLUTION_FACTOR, 1.0f / VLMVoxelizationParams.VolumeMaxDim / SUPER_RESOLUTION_FACTOR)
107   Записывает в Vertices[0].AABB значение AABB
108   Записывает в Vertices[1].AABB значение AABB
109   Записывает в Vertices[2].AABB значение AABB
111   Объявляет — float3 Edge[3] = { Vertices[1].ScreenPosition.xyz - Vertices[0].ScreenPosition.xyz, Vertices[2].ScreenPosition.xyz - Vertices[1].ScreenPosition.xyz, Vertices[0].ScreenPosition.xyz - Vertices[2].ScreenPosition.xyz };
117   Объявляет — float3 SemiDiagonalVectors[4] = { { sqrt(2.0f) / VLMVoxelizationParams.VolumeMaxDim / SUPER_RESOLUTION_FACTOR, sqrt(2.0f) / VLMVoxelizationParams.VolumeMaxDim / SUPER_RESOLUTION_FACTOR, 0.0f}, { sqrt(2.0f) / VLMVoxelizationParams.VolumeMaxDim / SUPER_RESOLUTION_FACTOR, -sqrt(2.0f) / VLMVoxelizationParams.VolumeMaxDim / SUPER_RESOLUTION_FACTOR, 0.0f}, {-sqrt(2.0f) / VLMVoxelizationParams.VolumeMaxDim / SUPER_RESOLUTION_FACTOR, sqrt(2.0f) / VLMVoxelizationParams.VolumeMaxDim / SUPER_RESOLUTION_FACTOR, 0.0f}, {-sqrt(2.0f) / VLMVoxelizationParams.VolumeMaxDim / SUPER_RESOLUTION_FACTOR, -sqrt(2.0f) / VLMVoxelizationParams.VolumeMaxDim / SUPER_RESOLUTION_FACTOR, 0.0f} };
124   Объявляет — float MaxProj[3] = {0, 0, 0};
125   Объявляет — float3 EdgeNormal[3];
127   Цикл — for (int i = 0; i < 3; i++)
129     Записывает в EdgeNormal[i] значение cross(Edge[i], float3(0, 0, TriangleNormal[DominantAxis] > 0 ? 1 : -1))
130     Цикл — for (int Dir = 0; Dir < 4; Dir++)
132       Записывает в MaxProj[i] значение max(dot(SemiDiagonalVectors[Dir], EdgeNormal[i]), MaxProj[i])
137   Обновляет Vertices[0].ScreenPosition.xyz операцией += с ( MaxProj[0] * Edge[2]/dot(Edge[2].xy,EdgeNormal[0].xy) + MaxProj[2] * Edge[0]/dot(Edge[0].xy,EdgeNormal[2].xy) )
138   Обновляет Vertices[1].ScreenPosition.xyz операцией += с ( MaxProj[1] * Edge[0]/dot(Edge[0].xy,EdgeNormal[1].xy) + MaxProj[0] * Edge[1]/dot(Edge[1].xy,EdgeNormal[0].xy) )
139   Обновляет Vertices[2].ScreenPosition.xyz операцией += с ( MaxProj[2] * Edge[1]/dot(Edge[1].xy,EdgeNormal[2].xy) + MaxProj[1] * Edge[2]/dot(Edge[2].xy,EdgeNormal[1].xy) )
143 Цикл — for (int i = 0; i < 3; i++)
145   Обновляет Vertices[i].ScreenPosition.z операцией += с 1
146   Обновляет Vertices[i].ScreenPosition.z операцией /= с 2
148   Вызывает OutStream.Append(Vertices[i])
```

<a id="sym-245470"></a>

## VLMVoxelizationPS

Plugins/Experimental/GPULightmass/Shaders/Private/VolumetricLightmapVoxelization.usf, строка 153 · function

```
void VLMVoxelizationPS(FVLMVoxelizationVertex Input)
```

AST · строки 153–199

```
158 Обновляет Input.ScreenPosition.xyz операцией /= с 0.5f
159 Обновляет Input.ScreenPosition.xy операцией /= с VLMVoxelizationParams.VolumeMaxDim * SUPER_RESOLUTION_FACTOR
160 Обновляет Input.ScreenPosition.x операцией -= с 1
161 Записывает в Input.ScreenPosition.y значение 1 - Input.ScreenPosition.y
162 Обновляет Input.ScreenPosition.z операцией -= с 1
164 Ветка препроцессора — #if SOFTWARE_CONSERVATIVE_RASTERIZATION
165   Если (any(Input.ScreenPosition.xy < Input.AABB.xy) || any(Input.ScreenPosition.xy > Input.AABB.zw))
165     Операция — discard
168 Объявляет — float3 WorldPosition;
170 Если (Input.DominantAxis == 0)
172   Записывает в WorldPosition.yzx значение Input.ScreenPosition.xyz
174 Иначе
174   Если (Input.DominantAxis == 1)
176     Записывает в WorldPosition.zxy значение Input.ScreenPosition.xyz
178   Иначе
180     Записывает в WorldPosition.xyz значение Input.ScreenPosition.xyz
183 Объявляет — float3 VoxelPos = (WorldPosition + 1.0f) * 0.5f * VLMVoxelizationParams.VolumeMaxDim;
186 Цикл — for (int dx = -1; dx <= 1; dx++)
188   Цикл — for (int dy = -1; dy <= 1; dy++)
190     Цикл — for (int dz = -1; dz <= 1; dz++)
192       Если (VLMVoxelizationParams.VoxelizeVolume[VoxelPos + float3(dx, dy, dz) / SUPER_RESOLUTION_FACTOR] == BRICK_IN_IMPORTANCE_VOLUME)
194         Записывает в VLMVoxelizationParams.VoxelizeVolume[VoxelPos + float3(dx, dy, dz) / SUPER_RESOLUTION_FACTOR] значение BRICK_ALLOCATED
```

<a id="sym-245471"></a>

## FCompactingObjectHandleBase::FCompactingObjectHandleBase

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 22 · prototype

```
FCompactingObjectHandleBase::FCompactingObjectHandleBase()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-245472"></a>

## FCompactingObjectHandleBase::FCompactingObjectHandleBase

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 24 · function

```
FCompactingObjectHandleBase::FCompactingObjectHandleBase(int32 ObjectAddress,TSet<int32> * HandleTrackingTable,TSparseArray<int32> * HandleAllocator)
```

AST · строки 24–38

```
25 Инициализирует — : HandleAllocator(HandleAllocator) , HandleTrackingTable(HandleTrackingTable)
30 Записывает в HandleAddress значение HandleAllocator->Add(ObjectAddress)
31 Если (ObjectAddress != INDEX_NONE)
34   Вызывает check(!HandleTrackingTable->Contains(HandleAddress))
36   Вызывает HandleTrackingTable->Add(HandleAddress)
```

<a id="sym-245473"></a>

## FCompactingObjectHandleBase::Unregister

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 40 · function

```
void FCompactingObjectHandleBase::Unregister()
```

AST · строки 40–51

```
42 Если (GetObjectAddress() != INDEX_NONE)
44   Вызывает HandleTrackingTable->Remove(HandleAddress)
48 Записывает в (*HandleAllocator)[HandleAddress] значение INDEX_NONE
50 Вызывает HandleAllocator->RemoveAt(HandleAddress)
```

<a id="sym-245474"></a>

## FCompactingObjectHandleBase::~FCompactingObjectHandleBase

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 53 · function

```
FCompactingObjectHandleBase::~FCompactingObjectHandleBase()
```

AST · строки 53–59

```
55 Если (HandleAddress != INDEX_NONE)
57   Вызывает Unregister()
```

<a id="sym-245475"></a>

## FCompactingObjectHandleBase::operator =

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 61 · function

```
FCompactingObjectHandleBase & FCompactingObjectHandleBase::operator =(const FCompactingObjectHandleBase & Other)
```

Границы Ctags · строки 61–67

```
64 Вызывает FCompactingObjectHandleBase::~FCompactingObjectHandleBase()
65 Операция — new (this) FCompactingObjectHandleBase(Other.GetObjectAddress(), Other.HandleTrackingTable, Other.HandleAllocator)
66 Возвращает *this
```

<a id="sym-245476"></a>

## FCompactingObjectHandleBase::FCompactingObjectHandleBase

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 69 · function

```
FCompactingObjectHandleBase::FCompactingObjectHandleBase(const FCompactingObjectHandleBase & Other)
```

AST · строки 69–74

```
72 Вызывает FCompactingObjectHandleBase::~FCompactingObjectHandleBase()
73 Операция — new (this) FCompactingObjectHandleBase(Other.GetObjectAddress(), Other.HandleTrackingTable, Other.HandleAllocator)
```

<a id="sym-245477"></a>

## FCompactingObjectHandleBase::operator ==

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 77 · function

```
bool FCompactingObjectHandleBase::operator ==(const FCompactingObjectHandleBase & Other) const
```

AST · строки 77–80

```
79 Возвращает HandleAllocator == Other.HandleAllocator && GetObjectAddress() == Other.GetObjectAddress()
```

<a id="sym-245478"></a>

## FCompactingObjectHandleBase::GetObjectAddress

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 82 · function

```
int32 FCompactingObjectHandleBase::GetObjectAddress() const
```

AST · строки 82–85

```
84 Возвращает (*HandleAllocator)[HandleAddress]
```

<a id="sym-245479"></a>

## FCompactingObjectHandleBase::IsInitialized

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 87 · function

```
bool FCompactingObjectHandleBase::IsInitialized() const
```

AST · строки 87–90

```
89 Возвращает HandleAddress != INDEX_NONE && HandleAllocator != nullptr && HandleTrackingTable != nullptr
```

<a id="sym-245480"></a>

## FCompactingObjectHandleBase::GetObjectAddressChecked

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 92 · function

```
int32 FCompactingObjectHandleBase::GetObjectAddressChecked() const
```

AST · строки 92–96

```
94 Вызывает check(IsInitialized())
95 Возвращает GetObjectAddress()
```

<a id="sym-245481"></a>

## FCompactingObjectHandleBase::PointsToValidObject

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 98 · function

```
bool FCompactingObjectHandleBase::PointsToValidObject() const
```

AST · строки 98–101

```
100 Возвращает IsInitialized() && GetObjectAddress() != INDEX_NONE
```

<a id="sym-245482"></a>

## FCompactingObjectHandleBase::GetValidObjectAddress

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 103 · function

```
int32 FCompactingObjectHandleBase::GetValidObjectAddress() const
```

AST · строки 103–107

```
105 Вызывает check(PointsToValidObject())
106 Возвращает GetObjectAddress()
```

<a id="sym-245483"></a>

## TObjectHandle::TObjectHandle

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 123 · prototype

```
TObjectHandle::TObjectHandle()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-245484"></a>

## TObjectHandle::TObjectHandle

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 124 · function

```
TObjectHandle::TObjectHandle(int32 ObjectAddress,TSet<int32> * HandleTrackingTable,TSparseArray<int32> * HandleAllocator,FDynamicallyIndexableContainer * ObjectStorage,ObjectAccessorFuncType ObjectAccessor)
```

AST · строки 124–125

```
125 Инициализирует — : FCompactingObjectHandleBase(ObjectAddress, HandleTrackingTable, HandleAllocator), ObjectStorage(ObjectStorage), ObjectAccessor(ObjectAccessor)
125 Пустое тело функции.
```

<a id="sym-245485"></a>

## TObjectHandle::Get

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 127 · function

```
ObjectType & TObjectHandle::Get() const
```

Границы Ctags · строки 127–127

```
127 Возвращает ObjectAccessor(ObjectStorage, GetValidObjectAddress())
```

<a id="sym-245486"></a>

## TObjectHandle::operator *

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 128 · function

```
ObjectType & TObjectHandle::operator *() const
```

Границы Ctags · строки 128–128

```
128 Возвращает ObjectAccessor(ObjectStorage, GetValidObjectAddress())
```

<a id="sym-245487"></a>

## TObjectHandle::operator ->

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 129 · function

```
ObjectType * TObjectHandle::operator ->() const
```

AST · строки 129–129

```
129 Возвращает &Get()
```

<a id="sym-245488"></a>

## TObjectHandle::operator ObjectType&

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 130 · function

```
TObjectHandle::operator ObjectType&() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 130–130

```
130 Возвращает Get()
```

<a id="sym-245489"></a>

## TCompactingObjectPool::Emplace

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 143 · function

```
TObjectHandle<ObjectType> TCompactingObjectPool::Emplace(ArgsType &&...Args)
```

AST · строки 143–148

```
145 Вызывает Objects.Emplace(Forward<ArgsType>(Args)...)
146 Вызывает HandleTrackingTablePerObject.AddDefaulted()
147 Возвращает GetHandleForObject(Objects.Last())
```

<a id="sym-245490"></a>

## TCompactingObjectPool::ObjectAccessor

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 159 · function

```
InterfaceType & TCompactingObjectPool::ObjectAccessor(FDynamicallyIndexableContainer * ObjectStorage,int32 ObjectAddress)
```

Границы Ctags · строки 159–164

```
163 Возвращает static_cast<TCompactingObjectPool<ObjectType>*>(ObjectStorage)->Objects[ObjectAddress]
```

<a id="sym-245491"></a>

## TCompactingObjectPool::GetHandleForObject

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 167 · function

```
TObjectHandle<InterfaceType> TCompactingObjectPool::GetHandleForObject(ObjectType & Object)
```

AST · строки 167–172

```
169 Вызывает check(&Object >= Objects.GetData() && &Object < Objects.GetData() + Objects.Num())
170 Объявляет — int32 ObjectAddress = &Object - Objects.GetData();
171 Возвращает TObjectHandle<InterfaceType>(ObjectAddress, &HandleTrackingTablePerObject[ObjectAddress], &HandleAllocator, this, ObjectAccessor)
```

<a id="sym-245492"></a>

## TCompactingObjectPool::RemoveAt

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 175 · function

```
void TCompactingObjectPool::RemoveAt(int32 ObjectAddress,bool bCheckNoActiveHandle=false)
```

AST · строки 175–220

```
177 Вызывает Objects.RangeCheck(ObjectAddress)
179 Объявляет — const bool bRemovingLastObject = ObjectAddress == Objects.Num() - 1;
182 Если (!bRemovingLastObject)
184   Объявляет — TSet<int32>& HandleTrackingTableForTheLastObject = HandleTrackingTablePerObject[Objects.Num() - 1];
185   Перебор — for (int32 HandleAddress : HandleTrackingTableForTheLastObject)
187     Записывает в HandleAllocator[HandleAddress] значение ObjectAddress
191 Если (bCheckNoActiveHandle)
193   Вызывает check(HandleTrackingTablePerObject[ObjectAddress].Num() == 0)
196 Объявляет — TSet<int32>& HandleTrackingTable = HandleTrackingTablePerObject[ObjectAddress];
197 Объявляет — TArray<int32> AddressesOfHandlesToInvalidate = HandleTrackingTable.Array();
198 Перебор — for (int32 HandleAddress : AddressesOfHandlesToInvalidate)
200   Записывает в HandleAllocator[HandleAddress] значение INDEX_NONE
204 Если (!bRemovingLastObject)
206   Записывает в HandleTrackingTablePerObject[ObjectAddress] значение HandleTrackingTablePerObject[Objects.Num() - 1]
210 Вызывает HandleTrackingTablePerObject.Pop()
214 Если (!bRemovingLastObject)
216   Операция — new (&Objects[ObjectAddress]) ObjectType(MoveTemp(Objects.Last()))
219 Вызывает Objects.Pop()
```

<a id="sym-245493"></a>

## TCompactingObjectPool::Remove

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 222 · function

```
void TCompactingObjectPool::Remove(TObjectHandle<ObjectType> & Handle)
```

AST · строки 222–227

```
224 Вызывает RemoveAt(Handle.GetObjectAddress())
226 Вызывает check(HandleAllocator[Handle.GetObjectAddress()] == INDEX_NONE)
```

<a id="sym-245494"></a>

## TCompactingObjectPool::operator []

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 229 · function

```
ObjectType & TCompactingObjectPool::operator [](int32 Index)
```

Возвращает результат индексирования Objects значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Objects.

Границы Ctags · строки 229–232

```
231 Возвращает Objects[Index]
```

<a id="sym-245495"></a>

## TCompactingObjectPool::operator []

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 234 · function

```
const ObjectType & TCompactingObjectPool::operator [](int32 Index) const
```

Возвращает результат индексирования Objects значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Objects.

Границы Ctags · строки 234–237

```
236 Возвращает Objects[Index]
```

<a id="sym-245496"></a>

## TCompactingObjectPool::Num

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 239 · function

```
int32 TCompactingObjectPool::Num()
```

Возвращает результат Objects.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает Objects.Num()
```

<a id="sym-245497"></a>

## TCompactingObjectPool::TIterator::operator ++

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 249 · function

```
TIterator & TCompactingObjectPool::TIterator::operator ++()
```

Границы Ctags · строки 249–253

```
251 Операция — ++Index
252 Возвращает *this
```

<a id="sym-245498"></a>

## TCompactingObjectPool::TIterator::operator !=

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 255 · function

```
bool TCompactingObjectPool::TIterator::operator !=(const TIterator & Other)
```

Результат определяет оператор != для левого операнда Index и правого операнда Other.Index.

AST · строки 255–259

```
258 Возвращает Index != Other.Index
```

<a id="sym-245499"></a>

## TCompactingObjectPool::TIterator::operator *

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 261 · function

```
ObjectType & TCompactingObjectPool::TIterator::operator *() const
```

Возвращает результат индексирования ObjectStorage значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа ObjectStorage.

Границы Ctags · строки 261–264

```
263 Возвращает ObjectStorage[Index]
```

<a id="sym-245500"></a>

## TCompactingObjectPool::TIterator::operator ->

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 266 · function

```
ObjectType & TCompactingObjectPool::TIterator::operator ->() const
```

Возвращает результат индексирования ObjectStorage значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа ObjectStorage.

Границы Ctags · строки 266–269

```
268 Возвращает ObjectStorage[Index]
```

<a id="sym-245501"></a>

## TCompactingObjectPool::begin

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 272 · function

```
TIterator TCompactingObjectPool::begin()
```

AST · строки 272–272

```
272 Возвращает TIterator {Objects, 0}
```

<a id="sym-245502"></a>

## TCompactingObjectPool::end

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPool.h, строка 273 · function

```
TIterator TCompactingObjectPool::end()
```

AST · строки 273–273

```
273 Возвращает TIterator {Objects, Objects.Num()}
```

<a id="sym-245503"></a>

## Base::operator int&

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPoolTest.cpp, строка 10 · function

```
Base::operator int&()
```

Границы Ctags · строки 10–10

```
10 Возвращает a
```

<a id="sym-245504"></a>

## RunCompactingObjectPoolTests

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/CompactingObjectPoolTest.cpp, строка 18 · function

```
void RunCompactingObjectPoolTests()
```

AST · строки 18–80

```
20 Объявляет — TCompactingObjectPool<int32> MyPoolForInts;
21 Вызывает MyPoolForInts.Emplace(99)
22 Вызывает MyPoolForInts.Emplace(100)
23 Вызывает MyPoolForInts.Emplace(101)
25 Перебор — for (int32& myint : MyPoolForInts)
27   Объявляет — TObjectHandle<int32> MyHandleToAPooledInt = MyPoolForInts.GetHandleForObject(myint);
28   Вызывает ensure(*MyHandleToAPooledInt == myint)
31 Цикл — for (auto It = MyPoolForInts.begin(); It != MyPoolForInts.end(); ++It)
33   Объявляет — int32 Index = It.Index;
34   Объявляет — int32 myint = *It;
35   Объявляет — int32& myint2 = *It;
38 Цикл — for (int32 Index = 0; Index < MyPoolForInts.Num(); Index++)
40   Объявляет — int32 myint = MyPoolForInts[Index];
41   Объявляет — int32& myint2 = MyPoolForInts[Index];
44 Объявляет — TObjectHandle<int32> MyHandleToAPooledInt2 = MyPoolForInts.GetHandleForObject(MyPoolForInts[2]);
45 Вызывает MyPoolForInts.RemoveAt(1)
46 Вызывает ensure(MyPoolForInts[1] == 101)
47 Вызывает ensure(MyHandleToAPooledInt2 == 101)
49 Объявляет — TCompactingObjectPool<Base> MyPoolForBase;
50 Объявляет — TCompactingObjectPool<Derived> MyPoolForDerived;
52 Вызывает MyPoolForBase.Emplace(Base {0})
53 Вызывает MyPoolForBase.Emplace(Base {10})
54 Вызывает MyPoolForBase.Emplace(Base {100})
55 Вызывает MyPoolForDerived.Emplace(Derived {{1}, 2})
56 Вызывает MyPoolForDerived.Emplace(Derived {{10}, 20})
57 Вызывает MyPoolForDerived.Emplace(Derived {{100}, 200})
59 Записывает в static_cast<int&>(MyPoolForDerived[0]) значение 3
61 Объявляет — TObjectHandle<Base> MyDynamicHandle;
62 Записывает в MyDynamicHandle значение MyPoolForBase.GetHandleForObject(MyPoolForBase[0])
63 Вызывает ensure(MyDynamicHandle->a == 0)
64 Записывает в MyDynamicHandle значение MyPoolForDerived.GetHandleForObject<Base>(MyPoolForDerived[0])
65 Вызывает ensure(MyDynamicHandle->a == 3)
69 Объявляет — TObjectHandle<int> MyDynamicHandleToIntPart = MyPoolForDerived.GetHandleForObject<int>(MyPoolForDerived[0]);
72 Записывает в *MyDynamicHandleToIntPart значение 4
73 Вызывает ensure(MyDynamicHandle->a == 4)
75 Вызывает MyPoolForBase.RemoveAt(0)
76 Вызывает MyPoolForDerived.RemoveAt(0)
78 Вызывает ensure(!MyDynamicHandle.PointsToValidObject())
79 Вызывает ensure(!MyDynamicHandleToIntPart.PointsToValidObject())
```

<a id="sym-245505"></a>

## FGenericEntityRef::FGenericEntityRef

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 128 · function

```
FGenericEntityRef::FGenericEntityRef()
```

AST · строки 128–130

```
128 Инициализирует — : Addr(-1), RefsArrayPtr(nullptr), RefAllocatorPtr(nullptr)
129 Пустое тело функции.
```

<a id="sym-245506"></a>

## FGenericEntityRef::FGenericEntityRef

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 132 · function

```
FGenericEntityRef::FGenericEntityRef(int32 ElementId,TArray<TSet<RefAddr>> & Refs,TSparseArray<int32> & RefAllocator)
```

AST · строки 132–142

```
133 Инициализирует — : RefsArrayPtr(&Refs) , RefAllocatorPtr(&RefAllocator)
136 Записывает в Addr значение RefAllocator.Add(ElementId)
137 Если (ElementId != INDEX_NONE)
139   Вызывает check(!Refs[ElementId].Contains(Addr))
140   Вызывает Refs[ElementId].Add(Addr)
```

<a id="sym-245507"></a>

## FGenericEntityRef::Unregister

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 144 · function

```
void FGenericEntityRef::Unregister()
```

AST · строки 144–154

```
146 Объявляет — int32 ElementId = GetElementId();
147 Если (ElementId != INDEX_NONE)
149   Вызывает (*RefsArrayPtr)[ElementId].Remove(Addr)
152 Записывает в (*RefAllocatorPtr)[Addr] значение INDEX_NONE
153 Вызывает RefAllocatorPtr->RemoveAt(Addr)
```

<a id="sym-245508"></a>

## FGenericEntityRef::operator =

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 156 · function

```
FGenericEntityRef & FGenericEntityRef::operator =(const FGenericEntityRef & Other)
```

Границы Ctags · строки 156–171

```
158 Вызывает Unregister()
160 Записывает в RefsArrayPtr значение Other.RefsArrayPtr
161 Записывает в RefAllocatorPtr значение Other.RefAllocatorPtr
162 Объявляет — int32 ElementId = (*RefAllocatorPtr)[Other.Addr];
163 Вызывает check(ElementId < RefsArrayPtr->Num())
164 Записывает в Addr значение RefAllocatorPtr->Add(ElementId)
165 Если (ElementId != INDEX_NONE)
167   Вызывает (*RefsArrayPtr)[ElementId].Add(Addr)
170 Возвращает *this
```

<a id="sym-245509"></a>

## FGenericEntityRef::FGenericEntityRef

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 173 · function

```
FGenericEntityRef::FGenericEntityRef(const FGenericEntityRef & Other)
```

AST · строки 173–184

```
175 Записывает в RefsArrayPtr значение Other.RefsArrayPtr
176 Записывает в RefAllocatorPtr значение Other.RefAllocatorPtr
177 Объявляет — int32 ElementId = (*RefAllocatorPtr)[Other.Addr];
178 Вызывает check(ElementId < RefsArrayPtr->Num())
179 Записывает в Addr значение RefAllocatorPtr->Add(ElementId)
180 Если (ElementId != INDEX_NONE)
182   Вызывает (*RefsArrayPtr)[ElementId].Add(Addr)
```

<a id="sym-245510"></a>

## FGenericEntityRef::~FGenericEntityRef

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 186 · function

```
FGenericEntityRef::~FGenericEntityRef()
```

Передаёт управление Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает Unregister()
```

<a id="sym-245511"></a>

## FGenericEntityRef::GetElementId

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 191 · function

```
int32 FGenericEntityRef::GetElementId() const
```

AST · строки 191–194

```
193 Возвращает (*RefAllocatorPtr)[Addr]
```

<a id="sym-245512"></a>

## FGenericEntityRef::IsValid

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 196 · function

```
bool FGenericEntityRef::IsValid() const
```

AST · строки 196–199

```
198 Возвращает Addr != INDEX_NONE && RefsArrayPtr != nullptr && RefAllocatorPtr != nullptr && GetElementId() != INDEX_NONE
```

<a id="sym-245513"></a>

## FGenericEntityRef::GetElementIdChecked

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 201 · function

```
int32 FGenericEntityRef::GetElementIdChecked() const
```

AST · строки 201–205

```
203 Вызывает check(IsValid())
204 Возвращает (*RefAllocatorPtr)[Addr]
```

<a id="sym-245514"></a>

## FGenericEntityRef::operator ==

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 207 · function

```
bool FGenericEntityRef::operator ==(const FGenericEntityRef & Other) const
```

AST · строки 207–210

```
209 Возвращает RefsArrayPtr == Other.RefsArrayPtr && GetElementId() == Other.GetElementId()
```

<a id="sym-245515"></a>

## TEntityArray::EntityRefType::EntityRefType

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 225 · prototype

```
TEntityArray::EntityRefType::EntityRefType()
```

[Разбор связанной реализации](symbols-0246.md#sym-245530)

<a id="sym-245516"></a>

## TEntityArray::EntityRefType::EntityRefType

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 226 · prototype

```
TEntityArray::EntityRefType::EntityRefType(const EntityRefType & Other)
```

[Разбор связанной реализации](symbols-0246.md#sym-245531)

<a id="sym-245517"></a>

## TEntityArray::EntityRefType::EntityRefType

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 227 · prototype

```
TEntityArray::EntityRefType::EntityRefType(const T & Element,TEntityArray<T> & Container)
```

[Разбор связанной реализации](symbols-0246.md#sym-245532)

<a id="sym-245518"></a>

## TEntityArray::EntityRefType::EntityRefType

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 228 · prototype

```
TEntityArray::EntityRefType::EntityRefType(TEntityArray<T> & Container)
```

[Разбор связанной реализации](symbols-0246.md#sym-245533)

<a id="sym-245519"></a>

## TEntityArray::EntityRefType::~EntityRefType

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 229 · function

```
TEntityArray::EntityRefType::~EntityRefType()
```

AST · строки 229–229

```
229 Пустое тело функции.
```

<a id="sym-245520"></a>

## TEntityArray::EntityRefType::GetUnderlyingAddress_Unsafe

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 231 · function

```
T * TEntityArray::EntityRefType::GetUnderlyingAddress_Unsafe() const
```

AST · строки 231–231

```
231 Возвращает &(*ElementsPtr)[GetElementIdChecked()]
```

<a id="sym-245521"></a>

## TEntityArray::EntityRefType::operator ->

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 232 · function

```
T * TEntityArray::EntityRefType::operator ->() const
```

AST · строки 232–232

```
232 Возвращает &(*ElementsPtr)[GetElementIdChecked()]
```

<a id="sym-245522"></a>

## TEntityArray::EntityRefType::GetReference_Unsafe

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 233 · function

```
T & TEntityArray::EntityRefType::GetReference_Unsafe() const
```

Границы Ctags · строки 233–233

```
233 Возвращает (*ElementsPtr)[GetElementIdChecked()]
```

<a id="sym-245523"></a>

## TEntityArray::EntityRefType::operator T&

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 234 · function

```
TEntityArray::EntityRefType::operator T&() const
```

Границы Ctags · строки 234–234

```
234 Возвращает (*ElementsPtr)[GetElementIdChecked()]
```

<a id="sym-245524"></a>

## TEntityArray::EntityRefType::IsValid

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 235 · function

```
bool TEntityArray::EntityRefType::IsValid() const
```

AST · строки 235–238

```
237 Возвращает FGenericEntityRef::IsValid() && ElementsPtr != nullptr && GetElementId() < ElementsPtr->Num()
```

<a id="sym-245525"></a>

## TEntityArray::EntityRefType::operator ==

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 239 · function

```
bool TEntityArray::EntityRefType::operator ==(const EntityRefType & Other) const
```

AST · строки 239–242

```
241 Возвращает FGenericEntityRef::operator==(Other) && ElementsPtr == Other.ElementsPtr
```

<a id="sym-245526"></a>

## TEntityArray::RemoveAt

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 248 · function

```
void TEntityArray::RemoveAt(int32 Index,bool bCheckNoActiveRef=false)
```

AST · строки 248–285

```
250 Вызывает Elements.RangeCheck(Index)
252 Если (Index != Elements.Num() - 1)
254   Перебор — for (int32 RefAddr : Refs[Elements.Num() - 1])
256     Записывает в RefAllocator[RefAddr] значение Index
260 Если (bCheckNoActiveRef)
262   Вызывает check(Refs[Index].Num() == 0)
265 Объявляет — auto RefsToInvalidate = Refs[Index].Array();
266 Перебор — for (int32 RefAddr : RefsToInvalidate)
268   Записывает в RefAllocator[RefAddr] значение INDEX_NONE
271 Если (Index != Elements.Num() - 1)
273   Записывает в Refs[Index] значение Refs[Elements.Num() - 1]
276 Вызывает Refs.RemoveAt(Elements.Num() - 1)
278 Если (Index != Elements.Num() - 1)
280   Вызывает Elements[Index].~T()
281   Операция — new (&Elements[Index]) T(MoveTemp(Elements.Last()))
284 Вызывает Elements.RemoveAt(Elements.Num() - 1)
```

<a id="sym-245527"></a>

## TEntityArray::Remove

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 287 · function

```
void TEntityArray::Remove(EntityRefType & Ref)
```

AST · строки 287–292

```
289 Вызывает RemoveAt(RefAllocator[Ref.Addr])
291 Вызывает check(RefAllocator[Ref.Addr] == INDEX_NONE)
```

<a id="sym-245528"></a>

## TEntityArray::Emplace

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 295 · function

```
EntityRefType TEntityArray::Emplace(ArgsType &&...Args)
```

AST · строки 295–300

```
297 Вызывает Elements.Emplace(Forward<ArgsType>(Args)...)
298 Вызывает Refs.AddDefaulted()
299 Возвращает EntityRefType(Elements.Last(), *this)
```

<a id="sym-245529"></a>

## TEntityArray::CreateNullRef

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 302 · function

```
EntityRefType TEntityArray::CreateNullRef()
```

Возвращает результат EntityRefType с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает EntityRefType(*this)
```

<a id="sym-245530"></a>

## TEntityArray::EntityRefType::EntityRefType

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 314 · function

```
TEntityArray::EntityRefType::EntityRefType()
```

Границы Ctags · строки 314–318

```
317 Пустое тело функции.
```

<a id="sym-245531"></a>

## TEntityArray::EntityRefType::EntityRefType

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 321 · function

```
TEntityArray::EntityRefType::EntityRefType(const EntityRefType & Other)
```

Границы Ctags · строки 321–325

```
324 Пустое тело функции.
```

<a id="sym-245532"></a>

## TEntityArray::EntityRefType::EntityRefType

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 328 · function

```
TEntityArray::EntityRefType::EntityRefType(const T & Element,TEntityArray<T> & Container)
```

Границы Ctags · строки 328–333

```
332 Вызывает check(GetElementId() < ElementsPtr->Num())
```

<a id="sym-245533"></a>

## TEntityArray::EntityRefType::EntityRefType

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 336 · function

```
TEntityArray::EntityRefType::EntityRefType(TEntityArray<T> & Container)
```

Границы Ctags · строки 336–340

```
339 Пустое тело функции.
```

<a id="sym-245534"></a>

## GetTypeHash

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/EntityArray.h, строка 343 · function

```
uint32 GetTypeHash(const typename TEntityArray<T>::EntityRefType & Ref)
```

AST · строки 343–346

```
345 Возвращает 0
```

<a id="sym-245535"></a>

## FGPULightmass::FGPULightmass

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 15 · function

```
FGPULightmass::FGPULightmass(UWorld * InWorld,FGPULightmassModule * InGPULightmassModule,UGPULightmassSettings * InSettings)
```

AST · строки 15–30

```
16 Инициализирует — : World(InWorld) , GPULightmassModule(InGPULightmassModule) , Settings(InSettings) , Scene(this) , LightBuildPercentage(0)
22 Вызывает check(IsInGameThread())
23 Вызывает check(Settings)
25 Вызывает InstallGameThreadEventHooks()
27 Записывает в SettingsGuard значение MakeUnique<FGCObjectScopeGuard>(Settings)
29 Записывает в StartTime значение FPlatformTime::Seconds()
```

<a id="sym-245536"></a>

## FGPULightmass::ShowLightBuildNotification

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 32 · function

```
void FGPULightmass::ShowLightBuildNotification()
```

AST · строки 32–65

```
34 Если (!IsEngineExitRequested() && !LightBuildNotification.IsValid())
37   Объявляет — FNotificationInfo Info(LOCTEXT("LightBuildMessage", "Building lighting"));
38   Записывает в Info.bFireAndForget значение false
40   Если (Settings->Mode == EGPULightmassMode::BakeWhatYouSee)
42     Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( LOCTEXT("Save", "Save and Stop"), FText::GetEmpty(), FSimpleDelegate::CreateLambda([WorldPtr = World, this]() { this->Scene.ApplyFinishedLightmapsToWorld(); WorldPtr->GetSubsystem<UGPULightmassSubsystem>()->Stop(); })))
51   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( LOCTEXT("LightBuildCancel", "Cancel"), LOCTEXT("LightBuildCancelToolTip", "Cancels the lighting build in progress."), FSimpleDelegate::CreateLambda([WorldPtr = World]() { WorldPtr->GetSubsystem<UGPULightmassSubsystem>()->Stop(); WorldPtr->GetSubsystem<UGPULightmassSubsystem>()->OnLightBuildEnded().Broadcast(); })))
59   Записывает в LightBuildNotification значение FSlateNotificationManager::Get().AddNotification(Info)
60   Если (LightBuildNotification.IsValid())
62     Вызывает LightBuildNotification->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-245537"></a>

## FGPULightmass::ShowLightBuildNotification::__anon5680cd140102

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 45 · function

```
FGPULightmass::ShowLightBuildNotification::__anon5680cd140102()
```

Лямбда AST · строки 45–48

```
45 Захват лямбды — [WorldPtr = World, this]
46 Вызывает this->Scene.ApplyFinishedLightmapsToWorld()
47 Вызывает WorldPtr->GetSubsystem<UGPULightmassSubsystem>()->Stop()
```

<a id="sym-245538"></a>

## FGPULightmass::ShowLightBuildNotification::__anon5680cd140202

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 54 · function

```
FGPULightmass::ShowLightBuildNotification::__anon5680cd140202()
```

Лямбда AST · строки 54–57

```
54 Захват лямбды — [WorldPtr = World]
55 Вызывает WorldPtr->GetSubsystem<UGPULightmassSubsystem>()->Stop()
56 Вызывает WorldPtr->GetSubsystem<UGPULightmassSubsystem>()->OnLightBuildEnded().Broadcast()
```

<a id="sym-245539"></a>

## FGPULightmass::RemoveLightBuildNotification

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 67 · function

```
void FGPULightmass::RemoveLightBuildNotification()
```

AST · строки 67–78

```
69 Если (LightBuildNotification.IsValid())
72   Объявляет — FText CompletedText = LOCTEXT("LightBuildDoneMessage", "Lighting build completed");
73   Вызывает LightBuildNotification->SetText(CompletedText)
74   Вызывает LightBuildNotification->SetCompletionState(SNotificationItem::CS_Success)
75   Вызывает LightBuildNotification->ExpireAndFadeout()
76   Вызывает LightBuildNotification.Reset()
```

<a id="sym-245540"></a>

## FGPULightmass::GameThreadDestroy

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 80 · function

```
void FGPULightmass::GameThreadDestroy()
```

AST · строки 80–90

```
82 Вызывает check(IsInGameThread())
84 Вызывает UE_LOGF(LogGPULightmass, Log, "Total lighting time: %ls", *FPlatformTime::PrettyTime(FPlatformTime::Seconds() - StartTime))
86 Вызывает RemoveGameThreadEventHooks()
87 Вызывает RemoveLightBuildNotification()
89 Вызывает Scene.RemoveAllComponents()
```

<a id="sym-245541"></a>

## FGPULightmass::~FGPULightmass

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 92 · function

```
FGPULightmass::~FGPULightmass()
```

AST · строки 92–96

```
95 Вызывает check(IsInRenderingThread())
```

<a id="sym-245542"></a>

## FGPULightmass::InstallGameThreadEventHooks

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 98 · function

```
void FGPULightmass::InstallGameThreadEventHooks()
```

AST · строки 98–110

```
100 Вызывает FWorldDelegates::OnPreWorldFinishDestroy.AddRaw(this, &FGPULightmass::OnPreWorldFinishDestroy)
102 Вызывает FStaticLightingSystemInterface::OnPrimitiveComponentRegistered.AddRaw(this, &FGPULightmass::OnPrimitiveComponentRegistered)
103 Вызывает FStaticLightingSystemInterface::OnPrimitiveComponentUnregistered.AddRaw(this, &FGPULightmass::OnPrimitiveComponentUnregistered)
104 Вызывает FStaticLightingSystemInterface::OnLightComponentRegistered.AddRaw(this, &FGPULightmass::OnLightComponentRegistered)
105 Вызывает FStaticLightingSystemInterface::OnLightComponentUnregistered.AddRaw(this, &FGPULightmass::OnLightComponentUnregistered)
106 Вызывает FStaticLightingSystemInterface::OnStationaryLightChannelReassigned.AddRaw(this, &FGPULightmass::OnStationaryLightChannelReassigned)
107 Вызывает FStaticLightingSystemInterface::OnLightmassImportanceVolumeModified.AddRaw(this, &FGPULightmass::OnLightmassImportanceVolumeModified)
108 Вызывает FStaticLightingSystemInterface::OnMaterialInvalidated.AddRaw(this, &FGPULightmass::OnMaterialInvalidated)
109 Вызывает FStaticLightingSystemInterface::OnSkyAtmosphereModified.AddRaw(this, &FGPULightmass::OnSkyAtmosphereModified)
```

<a id="sym-245543"></a>

## FGPULightmass::RemoveGameThreadEventHooks

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 112 · function

```
void FGPULightmass::RemoveGameThreadEventHooks()
```

AST · строки 112–124

```
114 Вызывает FWorldDelegates::OnPreWorldFinishDestroy.RemoveAll(this)
116 Вызывает FStaticLightingSystemInterface::OnPrimitiveComponentRegistered.RemoveAll(this)
117 Вызывает FStaticLightingSystemInterface::OnPrimitiveComponentUnregistered.RemoveAll(this)
118 Вызывает FStaticLightingSystemInterface::OnLightComponentRegistered.RemoveAll(this)
119 Вызывает FStaticLightingSystemInterface::OnLightComponentUnregistered.RemoveAll(this)
120 Вызывает FStaticLightingSystemInterface::OnStationaryLightChannelReassigned.RemoveAll(this)
121 Вызывает FStaticLightingSystemInterface::OnLightmassImportanceVolumeModified.RemoveAll(this)
122 Вызывает FStaticLightingSystemInterface::OnMaterialInvalidated.RemoveAll(this)
123 Вызывает FStaticLightingSystemInterface::OnSkyAtmosphereModified.RemoveAll(this)
```

<a id="sym-245544"></a>

## FGPULightmass::OnPrimitiveComponentRegistered

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 126 · function

```
void FGPULightmass::OnPrimitiveComponentRegistered(UPrimitiveComponent * InComponent)
```

AST · строки 126–147

```
128 Если (InComponent->GetWorld() != World)
128   Завершает вызов без значения
130 Если (!InComponent->IsRegistered())
130   Завершает вызов без значения
131 Если (!InComponent->IsVisible())
131   Завершает вызов без значения
133 Вызывает check(InComponent->HasValidSettingsForStaticLighting(false))
135 Если (ULandscapeComponent* LandscapeComponent = Cast<ULandscapeComponent>(InComponent))
137   Вызывает Scene.AddGeometryInstanceFromComponent(LandscapeComponent)
139 Иначе
139   Если (UInstancedStaticMeshComponent* InstancedStaticMeshComponent = Cast<UInstancedStaticMeshComponent>(InComponent))
141     Вызывает Scene.AddGeometryInstanceFromComponent(InstancedStaticMeshComponent)
143   Иначе
143     Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(InComponent))
145       Вызывает Scene.AddGeometryInstanceFromComponent(StaticMeshComponent)
```

<a id="sym-245545"></a>

## FGPULightmass::OnPrimitiveComponentUnregistered

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 149 · function

```
void FGPULightmass::OnPrimitiveComponentUnregistered(UPrimitiveComponent * InComponent)
```

AST · строки 149–165

```
151 Если (InComponent->GetWorld() != World)
151   Завершает вызов без значения
153 Если (ULandscapeComponent* LandscapeComponent = Cast<ULandscapeComponent>(InComponent))
155   Вызывает Scene.RemoveGeometryInstanceFromComponent(LandscapeComponent)
157 Если (UInstancedStaticMeshComponent* InstancedStaticMeshComponent = Cast<UInstancedStaticMeshComponent>(InComponent))
159   Вызывает Scene.RemoveGeometryInstanceFromComponent(InstancedStaticMeshComponent)
161 Иначе
161   Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(InComponent))
163     Вызывает Scene.RemoveGeometryInstanceFromComponent(StaticMeshComponent)
```

<a id="sym-245546"></a>

## FGPULightmass::OnLightComponentRegistered

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 167 · function

```
void FGPULightmass::OnLightComponentRegistered(ULightComponentBase * InComponent)
```

AST · строки 167–194

```
169 Если (InComponent->GetWorld() != World)
169   Завершает вызов без значения
171 Если (!InComponent->IsRegistered())
171   Завершает вызов без значения
172 Если (!InComponent->IsVisible())
172   Завершает вызов без значения
174 Если (UDirectionalLightComponent* DirectionalLight = Cast<UDirectionalLightComponent>(InComponent))
176   Вызывает Scene.AddLight(DirectionalLight)
178 Иначе
178   Если (URectLightComponent* RectLight = Cast<URectLightComponent>(InComponent))
180     Вызывает Scene.AddLight(RectLight)
182   Иначе
182     Если (USpotLightComponent* SpotLight = Cast<USpotLightComponent>(InComponent))
184       Вызывает Scene.AddLight(SpotLight)
186     Иначе
186       Если (UPointLightComponent* PointLight = Cast<UPointLightComponent>(InComponent))
188         Вызывает Scene.AddLight(PointLight)
190       Иначе
190         Если (USkyLightComponent* SkyLight = Cast<USkyLightComponent>(InComponent))
192           Вызывает Scene.AddLight(SkyLight)
```

<a id="sym-245547"></a>

## FGPULightmass::OnLightComponentUnregistered

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 196 · function

```
void FGPULightmass::OnLightComponentUnregistered(ULightComponentBase * InComponent)
```

AST · строки 196–220

```
198 Если (InComponent->GetWorld() != World)
198   Завершает вызов без значения
200 Если (UDirectionalLightComponent* DirectionalLight = Cast<UDirectionalLightComponent>(InComponent))
202   Вызывает Scene.RemoveLight(DirectionalLight)
204 Иначе
204   Если (URectLightComponent* RectLight = Cast<URectLightComponent>(InComponent))
206     Вызывает Scene.RemoveLight(RectLight)
208   Иначе
208     Если (USpotLightComponent* SpotLight = Cast<USpotLightComponent>(InComponent))
210       Вызывает Scene.RemoveLight(SpotLight)
212     Иначе
212       Если (UPointLightComponent* PointLight = Cast<UPointLightComponent>(InComponent))
214         Вызывает Scene.RemoveLight(PointLight)
216       Иначе
216         Если (USkyLightComponent* SkyLight = Cast<USkyLightComponent>(InComponent))
218           Вызывает Scene.RemoveLight(SkyLight)
```

<a id="sym-245548"></a>

## FGPULightmass::OnStationaryLightChannelReassigned

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 222 · function

```
void FGPULightmass::OnStationaryLightChannelReassigned(ULightComponentBase * InComponent,int32 NewShadowMapChannel)
```

AST · строки 222–258

```
224 Если (InComponent->GetWorld() != World)
224   Завершает вызов без значения
226 Если (UDirectionalLightComponent* DirectionalLight = Cast<UDirectionalLightComponent>(InComponent))
228   Если (Scene.HasLight(DirectionalLight))
230     Вызывает Scene.RemoveLight(DirectionalLight)
231     Вызывает Scene.AddLight(DirectionalLight)
234 Иначе
234   Если (URectLightComponent* RectLight = Cast<URectLightComponent>(InComponent))
236     Если (Scene.HasLight(RectLight))
238       Вызывает Scene.RemoveLight(RectLight)
239       Вызывает Scene.AddLight(RectLight)
242   Иначе
242     Если (USpotLightComponent* SpotLight = Cast<USpotLightComponent>(InComponent))
244       Если (Scene.HasLight(SpotLight))
246         Вызывает Scene.RemoveLight(SpotLight)
247         Вызывает Scene.AddLight(SpotLight)
250     Иначе
250       Если (UPointLightComponent* PointLight = Cast<UPointLightComponent>(InComponent))
252         Если (Scene.HasLight(PointLight))
254           Вызывает Scene.RemoveLight(PointLight)
255           Вызывает Scene.AddLight(PointLight)
```

<a id="sym-245549"></a>

## FGPULightmass::OnSkyAtmosphereModified

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 260 · function

```
void FGPULightmass::OnSkyAtmosphereModified()
```

Передаёт управление Scene.OnSkyAtmosphereModified без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает Scene.OnSkyAtmosphereModified()
```

<a id="sym-245550"></a>

## FGPULightmass::OnPreWorldFinishDestroy

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 265 · function

```
void FGPULightmass::OnPreWorldFinishDestroy(UWorld * InWorld)
```

AST · строки 265–271

```
267 Если (InWorld != World)
267   Завершает вызов без значения
270 Вызывает GPULightmassModule->RemoveGPULightmassFromWorld(World)
```

<a id="sym-245551"></a>

## FGPULightmass::EditorTick

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 273 · function

```
void FGPULightmass::EditorTick()
```

Передаёт управление Scene.BackgroundTick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает Scene.BackgroundTick()
```

<a id="sym-245552"></a>

## FGPULightmass::GetPrimitiveMeshMapBuildData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 278 · function

```
const FMeshMapBuildData * FGPULightmass::GetPrimitiveMeshMapBuildData(const UPrimitiveComponent * Component,int32 LODIndex)
```

AST · строки 278–283

```
280 Если (Component->GetWorld() != World)
280   Возвращает nullptr
282 Возвращает Scene.GetComponentLightmapData(Component, LODIndex)
```

<a id="sym-245553"></a>

## FGPULightmass::GetLightComponentMapBuildData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 285 · function

```
const FLightComponentMapBuildData * FGPULightmass::GetLightComponentMapBuildData(const ULightComponent * Component)
```

AST · строки 285–290

```
287 Если (Component->GetWorld() != World)
287   Возвращает nullptr
289 Возвращает Scene.GetComponentLightmapData(Component)
```

<a id="sym-245554"></a>

## FGPULightmass::GetPrecomputedVolumetricLightmap

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 292 · function

```
const FPrecomputedVolumetricLightmap * FGPULightmass::GetPrecomputedVolumetricLightmap()
```

AST · строки 292–297

```
294 Вызывает check(IsInParallelRenderingThread())
296 Возвращает Scene.RenderState.VolumetricLightmapRenderer->GetPrecomputedVolumetricLightmapForPreview()
```

<a id="sym-245555"></a>

## FGPULightmass::OnLightmassImportanceVolumeModified

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 299 · function

```
void FGPULightmass::OnLightmassImportanceVolumeModified()
```

Выполняет присваивание Scene.bNeedsVoxelization из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 299–302

```
301 Записывает в Scene.bNeedsVoxelization значение true
```

<a id="sym-245556"></a>

## FGPULightmass::OnMaterialInvalidated

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 304 · function

```
void FGPULightmass::OnMaterialInvalidated(FMaterialRenderProxy * Material)
```

AST · строки 304–314

```
306 Вызывает ENQUEUE_RENDER_COMMAND(OnMaterialInvalidatedRenderThread)([&RenderState = Scene.RenderState](FRHICommandListImmediate&) mutable { if (RenderState.CachedRayTracingScene.IsValid()) { RenderState.CachedRayTracingScene.Reset(); UE_LOGF(LogGPULightmass, Log, "Cached ray tracing scene is invalidated due to material changes"); } })
```

<a id="sym-245557"></a>

## FGPULightmass::OnMaterialInvalidated::__anon5680cd140302

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 307 · function

```
FGPULightmass::OnMaterialInvalidated::__anon5680cd140302(FRHICommandListImmediate&)
```

Лямбда AST · строки 307–313

```
306 Захват лямбды — [&RenderState = Scene.RenderState]
308 Если (RenderState.CachedRayTracingScene.IsValid())
310   Вызывает RenderState.CachedRayTracingScene.Reset()
311   Вызывает UE_LOGF(LogGPULightmass, Log, "Cached ray tracing scene is invalidated due to material changes")
```

<a id="sym-245558"></a>

## FGPULightmass::StartRecordingVisibleTiles

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 316 · function

```
void FGPULightmass::StartRecordingVisibleTiles()
```

AST · строки 316–322

```
318 Вызывает ENQUEUE_RENDER_COMMAND(BackgroundTickRenderThread)([&RenderState = Scene.RenderState](FRHICommandListImmediate&) mutable { RenderState.LightmapRenderer->RecordedTileRequests.Empty(); RenderState.LightmapRenderer->bIsRecordingTileRequests = true; })
```

<a id="sym-245559"></a>

## FGPULightmass::StartRecordingVisibleTiles::__anon5680cd140402

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 318 · function

```
FGPULightmass::StartRecordingVisibleTiles::__anon5680cd140402(FRHICommandListImmediate&)
```

Лямбда AST · строки 318–321

```
318 Захват лямбды — [&RenderState = Scene.RenderState]
319 Вызывает RenderState.LightmapRenderer->RecordedTileRequests.Empty()
320 Записывает в RenderState.LightmapRenderer->bIsRecordingTileRequests значение true
```

<a id="sym-245560"></a>

## FGPULightmass::EndRecordingVisibleTiles

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 323 · function

```
void FGPULightmass::EndRecordingVisibleTiles()
```

AST · строки 323–329

```
325 Вызывает ENQUEUE_RENDER_COMMAND(BackgroundTickRenderThread)([&RenderState = Scene.RenderState](FRHICommandListImmediate&) mutable { RenderState.LightmapRenderer->bIsRecordingTileRequests = false; RenderState.LightmapRenderer->DeduplicateRecordedTileRequests(); })
```

<a id="sym-245561"></a>

## FGPULightmass::EndRecordingVisibleTiles::__anon5680cd140502

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.cpp, строка 325 · function

```
FGPULightmass::EndRecordingVisibleTiles::__anon5680cd140502(FRHICommandListImmediate&)
```

Лямбда AST · строки 325–328

```
325 Захват лямбды — [&RenderState = Scene.RenderState]
326 Записывает в RenderState.LightmapRenderer->bIsRecordingTileRequests значение false
327 Вызывает RenderState.LightmapRenderer->DeduplicateRecordedTileRequests()
```

<a id="sym-245562"></a>

## FGPULightmass::FGPULightmass

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 15 · prototype

```
FGPULightmass::FGPULightmass(UWorld * InWorld,FGPULightmassModule * GPULightmassModule,UGPULightmassSettings * InSettings=nullptr)
```

[Разбор связанной реализации](symbols-0246.md#sym-245535)

<a id="sym-245563"></a>

## FGPULightmass::~FGPULightmass

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 16 · prototype

```
FGPULightmass::~FGPULightmass()
```

[Разбор связанной реализации](symbols-0246.md#sym-245541)

<a id="sym-245564"></a>

## FGPULightmass::GameThreadDestroy

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 17 · prototype

```
void FGPULightmass::GameThreadDestroy()
```

[Разбор связанной реализации](symbols-0246.md#sym-245540)

<a id="sym-245565"></a>

## FGPULightmass::GetPrimitiveMeshMapBuildData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 19 · prototype

```
const FMeshMapBuildData * FGPULightmass::GetPrimitiveMeshMapBuildData(const UPrimitiveComponent * Component,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0246.md#sym-245552)

<a id="sym-245566"></a>

## FGPULightmass::GetLightComponentMapBuildData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 20 · prototype

```
const FLightComponentMapBuildData * FGPULightmass::GetLightComponentMapBuildData(const ULightComponent * Component)
```

[Разбор связанной реализации](symbols-0246.md#sym-245553)

<a id="sym-245567"></a>

## FGPULightmass::GetPrecomputedVolumetricLightmap

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 21 · prototype

```
const FPrecomputedVolumetricLightmap * FGPULightmass::GetPrecomputedVolumetricLightmap()
```

[Разбор связанной реализации](symbols-0246.md#sym-245554)

<a id="sym-245568"></a>

## FGPULightmass::InstallGameThreadEventHooks

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 30 · prototype

```
void FGPULightmass::InstallGameThreadEventHooks()
```

[Разбор связанной реализации](symbols-0246.md#sym-245542)

<a id="sym-245569"></a>

## FGPULightmass::RemoveGameThreadEventHooks

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 31 · prototype

```
void FGPULightmass::RemoveGameThreadEventHooks()
```

[Разбор связанной реализации](symbols-0246.md#sym-245543)

<a id="sym-245570"></a>

## FGPULightmass::ShowLightBuildNotification

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 33 · prototype

```
void FGPULightmass::ShowLightBuildNotification()
```

[Разбор связанной реализации](symbols-0246.md#sym-245536)

<a id="sym-245571"></a>

## FGPULightmass::RemoveLightBuildNotification

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 34 · prototype

```
void FGPULightmass::RemoveLightBuildNotification()
```

[Разбор связанной реализации](symbols-0246.md#sym-245539)

<a id="sym-245572"></a>

## FGPULightmass::StartRecordingVisibleTiles

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 36 · prototype

```
void FGPULightmass::StartRecordingVisibleTiles()
```

[Разбор связанной реализации](symbols-0246.md#sym-245558)

<a id="sym-245573"></a>

## FGPULightmass::EndRecordingVisibleTiles

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 37 · prototype

```
void FGPULightmass::EndRecordingVisibleTiles()
```

[Разбор связанной реализации](symbols-0246.md#sym-245560)

<a id="sym-245574"></a>

## FGPULightmass::EditorTick

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 45 · prototype

```
void FGPULightmass::EditorTick()
```

[Разбор связанной реализации](symbols-0246.md#sym-245551)

<a id="sym-245575"></a>

## FGPULightmass::OnPreWorldFinishDestroy

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 49 · prototype

```
void FGPULightmass::OnPreWorldFinishDestroy(UWorld * World)
```

[Разбор связанной реализации](symbols-0246.md#sym-245550)

Комментарий исходника

```
Game thread event hooks
```

<a id="sym-245576"></a>

## FGPULightmass::OnPrimitiveComponentRegistered

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 51 · prototype

```
void FGPULightmass::OnPrimitiveComponentRegistered(UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-0246.md#sym-245544)

<a id="sym-245577"></a>

## FGPULightmass::OnPrimitiveComponentUnregistered

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 52 · prototype

```
void FGPULightmass::OnPrimitiveComponentUnregistered(UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-0246.md#sym-245545)

<a id="sym-245578"></a>

## FGPULightmass::OnLightComponentRegistered

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 53 · prototype

```
void FGPULightmass::OnLightComponentRegistered(ULightComponentBase * InComponent)
```

[Разбор связанной реализации](symbols-0246.md#sym-245546)

<a id="sym-245579"></a>

## FGPULightmass::OnLightComponentUnregistered

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 54 · prototype

```
void FGPULightmass::OnLightComponentUnregistered(ULightComponentBase * InComponent)
```

[Разбор связанной реализации](symbols-0246.md#sym-245547)

<a id="sym-245580"></a>

## FGPULightmass::OnStationaryLightChannelReassigned

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 55 · prototype

```
void FGPULightmass::OnStationaryLightChannelReassigned(ULightComponentBase * InComponent,int32 NewShadowMapChannel)
```

[Разбор связанной реализации](symbols-0246.md#sym-245548)

<a id="sym-245581"></a>

## FGPULightmass::OnLightmassImportanceVolumeModified

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 56 · prototype

```
void FGPULightmass::OnLightmassImportanceVolumeModified()
```

[Разбор связанной реализации](symbols-0246.md#sym-245555)

<a id="sym-245582"></a>

## FGPULightmass::OnMaterialInvalidated

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 57 · prototype

```
void FGPULightmass::OnMaterialInvalidated(FMaterialRenderProxy * Material)
```

[Разбор связанной реализации](symbols-0246.md#sym-245556)

<a id="sym-245583"></a>

## FGPULightmass::OnSkyAtmosphereModified

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmass.h, строка 58 · prototype

```
void FGPULightmass::OnSkyAtmosphereModified()
```

[Разбор связанной реализации](symbols-0246.md#sym-245549)

<a id="sym-245584"></a>

## FTileVirtualCoordinates::FTileVirtualCoordinates

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassCommon.h, строка 17 · prototype

```
FTileVirtualCoordinates::FTileVirtualCoordinates()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-245585"></a>

## FTileVirtualCoordinates::FTileVirtualCoordinates

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassCommon.h, строка 19 · function

```
FTileVirtualCoordinates::FTileVirtualCoordinates(uint32 vAddress,uint8 vLevel)
```

AST · строки 19–19

```
19 Инициализирует — : Position((int32)FMath::ReverseMortonCode2(vAddress), (int32)FMath::ReverseMortonCode2(vAddress >> 1)), MipLevel(vLevel)
19 Пустое тело функции.
```

<a id="sym-245586"></a>

## FTileVirtualCoordinates::FTileVirtualCoordinates

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassCommon.h, строка 20 · function

```
FTileVirtualCoordinates::FTileVirtualCoordinates(FIntPoint InPosition,uint8 vLevel)
```

AST · строки 20–20

```
20 Инициализирует — : Position(InPosition), MipLevel(vLevel)
20 Пустое тело функции.
```

<a id="sym-245587"></a>

## FTileVirtualCoordinates::GetVirtualAddress

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassCommon.h, строка 22 · function

```
uint32 FTileVirtualCoordinates::GetVirtualAddress() const
```

AST · строки 22–22

```
22 Возвращает FMath::MortonCode2(Position.X) | (FMath::MortonCode2(Position.Y) << 1)
```

<a id="sym-245588"></a>

## FTileVirtualCoordinates::operator ==

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassCommon.h, строка 24 · function

```
bool FTileVirtualCoordinates::operator ==(const FTileVirtualCoordinates & Rhs) const
```

AST · строки 24–27

```
26 Возвращает Position == Rhs.Position && MipLevel == Rhs.MipLevel
```

<a id="sym-245589"></a>

## GetTypeHash

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassCommon.h, строка 30 · function

```
uint32 GetTypeHash(const FTileVirtualCoordinates & Tile)
```

AST · строки 30–33

```
32 Возвращает HashCombine(GetTypeHash(Tile.Position), GetTypeHash(Tile.MipLevel))
```

<a id="sym-245590"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassModule.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogGPULightmass)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-245591"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassModule.cpp, строка 17 · function

```
IMPLEMENT_MODULE(FGPULightmassModule,GPULightmass)
```

Границы Ctags · строки 17–23

```
21 Объявляет — extern void RunCompactingObjectPoolTests();
22 Вызывает RunCompactingObjectPoolTests()
```

<a id="sym-245592"></a>

## FGPULightmassModule::StartupModule

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassModule.cpp, строка 25 · function

```
void FGPULightmassModule::StartupModule()
```

AST · строки 25–36

```
27 Вызывает RunSelfTests()
29 Вызывает UE_LOGF(LogGPULightmass, Log, "GPULightmass module is loaded")
32 Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("GPULightmass"))->GetBaseDir(), TEXT("Shaders"));
33 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/GPULightmass"), PluginShaderDir)
35 Вызывает FStaticLightingSystemInterface::Get()->RegisterImplementation(FName(TEXT("GPULightmass")), this)
```

<a id="sym-245593"></a>

## FGPULightmassModule::ShutdownModule

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassModule.cpp, строка 38 · function

```
void FGPULightmassModule::ShutdownModule()
```

AST · строки 38–45

```
40 Вызывает FStaticLightingSystemInterface::Get()->UnregisterImplementation(FName(TEXT("GPULightmass")))
43 Вызывает check(StaticLightingSystems.Num() == 0)
```

<a id="sym-245594"></a>

## FGPULightmassModule::CreateGPULightmassForWorld

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassModule.cpp, строка 47 · function

```
FGPULightmass * FGPULightmassModule::CreateGPULightmassForWorld(UWorld * InWorld,UGPULightmassSettings * Settings)
```

AST · строки 47–60

```
49 Вызывает check(StaticLightingSystems.Find(InWorld) == nullptr)
51 Объявляет — FGPULightmass* GPULightmass = new FGPULightmass(InWorld, this, Settings);
53 Вызывает StaticLightingSystems.Add(InWorld, GPULightmass)
55 Вызывает FlushRenderingCommands()
57 Вызывает OnStaticLightingSystemsChanged.Broadcast()
59 Возвращает GPULightmass
```

<a id="sym-245595"></a>

## FGPULightmassModule::RemoveGPULightmassFromWorld

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassModule.cpp, строка 62 · function

```
void FGPULightmassModule::RemoveGPULightmassFromWorld(UWorld * InWorld)
```

AST · строки 62–78

```
64 Если (StaticLightingSystems.Find(InWorld) != nullptr)
66   Объявляет — FGPULightmass* GPULightmass = StaticLightingSystems[InWorld];
68   Вызывает StaticLightingSystems.Remove(InWorld)
70   Вызывает GPULightmass->GameThreadDestroy()
72   Вызывает ENQUEUE_RENDER_COMMAND(DeleteGPULightmassCmd)([GPULightmass](FRHICommandListImmediate& RHICmdList) { delete GPULightmass; })
74   Вызывает FlushRenderingCommands()
76   Вызывает OnStaticLightingSystemsChanged.Broadcast()
```

<a id="sym-245596"></a>

## FGPULightmassModule::RemoveGPULightmassFromWorld::__anon00c91c9a0102

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassModule.cpp, строка 72 · function

```
FGPULightmassModule::RemoveGPULightmassFromWorld::__anon00c91c9a0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — [GPULightmass]
72 Операция — delete GPULightmass
```

<a id="sym-245597"></a>

## FGPULightmassModule::GetStaticLightingSystemForWorld

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassModule.cpp, строка 80 · function

```
IStaticLightingSystem * FGPULightmassModule::GetStaticLightingSystemForWorld(UWorld * InWorld)
```

AST · строки 80–83

```
82 Возвращает StaticLightingSystems.Find(InWorld) != nullptr ? *StaticLightingSystems.Find(InWorld) : nullptr
```

<a id="sym-245598"></a>

## FGPULightmassModule::EditorTick

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassModule.cpp, строка 85 · function

```
void FGPULightmassModule::EditorTick()
```

AST · строки 85–103

```
87 Объявляет — TArray<FGPULightmass*> FinishedStaticLightingSystems;
89 Перебор — for (auto& StaticLightingSystem : StaticLightingSystems)
91   Объявляет — FGPULightmass* GPULightmass = StaticLightingSystem.Value;
92   Вызывает GPULightmass->EditorTick()
93   Если (GPULightmass->LightBuildPercentage >= 100 && GPULightmass->Settings->Mode != EGPULightmassMode::BakeWhatYouSee)
95     Вызывает FinishedStaticLightingSystems.Add(GPULightmass)
99 Перебор — for (FGPULightmass* StaticLightingSystem : FinishedStaticLightingSystems)
101   Вызывает StaticLightingSystem->World->GetSubsystem<UGPULightmassSubsystem>()->Stop()
```

<a id="sym-245599"></a>

## FGPULightmassModule::IsStaticLightingSystemRunning

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassModule.cpp, строка 105 · function

```
bool FGPULightmassModule::IsStaticLightingSystemRunning()
```

AST · строки 105–108

```
107 Возвращает StaticLightingSystems.Num() > 0
```

<a id="sym-245600"></a>

## FGPULightmassModule::IsRealtimeOn

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassModule.cpp, строка 110 · function

```
bool FGPULightmassModule::IsRealtimeOn()
```

AST · строки 110–113

```
112 Возвращает GCurrentLevelEditingViewportClient && GCurrentLevelEditingViewportClient->IsRealtime()
```

<a id="sym-245601"></a>

## AGPULightmassSettingsActor::AGPULightmassSettingsActor

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassSettings.cpp, строка 22 · function

```
AGPULightmassSettingsActor::AGPULightmassSettingsActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–31

```
23 Инициализирует — : Super(ObjectInitializer.DoNotCreateDefaultSubobject(TEXT("Sprite")))
25 Ветка препроцессора — #if WITH_EDITORONLY_DATA
26   Записывает в bActorLabelEditable значение false
28 Записывает в bIsEditorOnlyActor значение true
30 Записывает в Settings значение ObjectInitializer.CreateDefaultSubobject<UGPULightmassSettings>(this, TEXT("GPULightmassSettings"))
```

<a id="sym-245602"></a>

## UGPULightmassSettings::ApplyImmediateSettingsToRunningInstances

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassSettings.cpp, строка 33 · function

```
void UGPULightmassSettings::ApplyImmediateSettingsToRunningInstances()
```

AST · строки 33–49

```
36 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
37 Если (World)
39   Объявляет — FGPULightmassModule& GPULightmassModule = FModuleManager::LoadModuleChecked<FGPULightmassModule>(TEXT("GPULightmass"));
40   Объявляет — FGPULightmass* GPULightmass = (FGPULightmass*)GPULightmassModule.GetStaticLightingSystemForWorld(World);
41   Если (GPULightmass)
43     Записывает в GPULightmass->Settings->bShowProgressBars значение bShowProgressBars
44     Записывает в GPULightmass->Settings->TilePassesInSlowMode значение FMath::Min(TilePassesInSlowMode, GISamples - 1)
45     Записывает в GPULightmass->Settings->TilePassesInFullSpeedMode значение FMath::Min(TilePassesInFullSpeedMode, GISamples - 1)
46     Записывает в GPULightmass->Settings->bVisualizeIrradianceCache значение bVisualizeIrradianceCache
```

<a id="sym-245603"></a>

## UGPULightmassSettings::PostEditChangeProperty

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassSettings.cpp, строка 52 · function

```
void UGPULightmassSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 52–84

```
54 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
55 Если (PropertyThatChanged)
57   Объявляет — FName PropertyName = PropertyThatChanged->GetFName();
58   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UGPULightmassSettings, bUseIrradianceCaching))
60     Если (!bUseIrradianceCaching)
62       Записывает в bUseFirstBounceRayGuiding значение false
65   Иначе
65     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UGPULightmassSettings, bShowProgressBars))
67       Вызывает ApplyImmediateSettingsToRunningInstances()
69     Иначе
69       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UGPULightmassSettings, TilePassesInSlowMode))
71         Вызывает ApplyImmediateSettingsToRunningInstances()
73       Иначе
73         Если (PropertyName == GET_MEMBER_NAME_CHECKED(UGPULightmassSettings, TilePassesInFullSpeedMode))
75           Вызывает ApplyImmediateSettingsToRunningInstances()
77         Иначе
77           Если (PropertyName == GET_MEMBER_NAME_CHECKED(UGPULightmassSettings, bVisualizeIrradianceCache))
79             Вызывает ApplyImmediateSettingsToRunningInstances()
83 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-245604"></a>

## UGPULightmassSettings::CanEditChange

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassSettings.cpp, строка 86 · function

```
bool UGPULightmassSettings::CanEditChange(const FProperty * InProperty) const
```

AST · строки 86–119

```
88 Объявляет — FName PropertyName = InProperty->GetFName();
89 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UGPULightmassSettings, bShowProgressBars))
91   Возвращает true
94 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UGPULightmassSettings, TilePassesInSlowMode))
96   Возвращает true
99 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UGPULightmassSettings, TilePassesInFullSpeedMode))
101   Возвращает true
104 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UGPULightmassSettings, bVisualizeIrradianceCache))
106   Возвращает true
109 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
110 Если (World)
112   Если (World->GetSubsystem<UGPULightmassSubsystem>()->IsRunning())
114     Возвращает false
118 Возвращает true
```

<a id="sym-245605"></a>

## UGPULightmassSubsystem::PostInitialize

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassSettings.cpp, строка 122 · function

```
void UGPULightmassSubsystem::PostInitialize()
```

AST · строки 122–145

```
124 Вызывает Super::PostInitialize()
126 Объявляет — UWorld* World = Cast<UWorld>(GetOuter());
128 Если (!World)
128   Завершает вызов без значения
130 Объявляет — AGPULightmassSettingsActor* SettingsActor = GetSettingsActor();
132 Если (SettingsActor == nullptr)
134   Объявляет — FActorSpawnParameters SpawnInfo;
135   Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
136   Записывает в SpawnInfo.Name значение AGPULightmassSettingsActor::StaticClass()->GetFName()
137   Записывает в SpawnInfo.bHideFromSceneOutliner значение true
138   Записывает в SettingsActor значение World->SpawnActor<AGPULightmassSettingsActor>(AGPULightmassSettingsActor::StaticClass(), SpawnInfo)
141 Если (SettingsActor == nullptr)
143   Вызывает UE_LOGF(LogGPULightmass, Warning, "Failed to spawn settings actor in World: %ls", *World->GetName())
```

<a id="sym-245606"></a>

## CheckStaticMeshesForLightmapUVVersionUpgrade

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassSettings.cpp, строка 147 · function

```
bool CheckStaticMeshesForLightmapUVVersionUpgrade(const UWorld * World)
```

AST · строки 147–193

```
149 Объявляет — TSet<UStaticMesh*> StaticMeshesToUpgradeLightmapUVVersion;
151 Перебор — for (const UStaticMeshComponent* Component : TObjectRange<UStaticMeshComponent>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage))
153   Если (Component->GetWorld() == World && Component->HasValidSettingsForStaticLighting(false) && Component->GetStaticMesh() && Component->GetStaticMesh()->GetLightmapUVVersion() != (int32)ELightmapUVVersion::Latest)
158     Вызывает StaticMeshesToUpgradeLightmapUVVersion.Add(Component->GetStaticMesh().Get())
162 Если (!StaticMeshesToUpgradeLightmapUVVersion.IsEmpty())
164   Объявляет — const EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("MeshLMUVNotLatestMessage", "Some meshes in your scene are not using the latest lightmap UV generation algorithm. Would you like to upgrade them? This can break existing lightmaps."));
167   Если (Response == EAppReturnType::Yes)
169     Если (GCurrentLevelEditingViewportClient)
171       Вызывает GCurrentLevelEditingViewportClient->SetShowStats(true)
174     Вызывает UStaticMesh::BatchBuild(StaticMeshesToUpgradeLightmapUVVersion.Array())
176     Перебор — for (UStaticMesh* Mesh : StaticMeshesToUpgradeLightmapUVVersion)
178       Вызывает FMessageLog("LightingResults").Info() ->AddToken(FUObjectToken::Create(Mesh)) ->AddToken(FTextToken::Create(LOCTEXT("LightingResults_LMUVVersionUpdated", "lightmap UV version has been upgraded and need to be resaved.")))
182       Вызывает Mesh->MarkPackageDirty()
183       Вызывает Mesh->OnMeshChanged.Broadcast()
186     Вызывает FMessageLog("LightingResults").Open()
188     Возвращает true
192 Возвращает false
```

<a id="sym-245607"></a>

## UGPULightmassSubsystem::Launch

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassSettings.cpp, строка 195 · function

```
void UGPULightmassSubsystem::Launch()
```

AST · строки 195–295

```
197 Объявляет — UWorld* World = Cast<UWorld>(GetOuter());
199 Если (!World)
199   Завершает вызов без значения
201 Объявляет — FGPULightmassModule& GPULightmassModule = FModuleManager::LoadModuleChecked<FGPULightmassModule>(TEXT("GPULightmass"));
203 Если (!GPULightmassModule.GetStaticLightingSystemForWorld(World))
205   Объявляет — UGPULightmassSettings* SettingsCopy = DuplicateObject(GetSettings(), GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UGPULightmassSettings::StaticClass()));
207   Если (CheckStaticMeshesForLightmapUVVersionUpgrade(World))
209     Завершает вызов без значения
212   Объявляет — FScopedSlowTask SlowTask(1);
213   Вызывает SlowTask.MakeDialog()
214   Вызывает SlowTask.EnterProgressFrame(1, LOCTEXT("StartingStaticLightingSystem", "Starting static lighting system"))
216   Вызывает World->UpdateAllSkyCaptures()
219   Объявляет — FGlobalComponentRecreateRenderStateContext RecreateRenderStateContext;
221   Вызывает FlushRenderingCommands()
223   Объявляет — FGPULightmass* StaticLightingSystem = GPULightmassModule.CreateGPULightmassForWorld(World, SettingsCopy);
225   Если (StaticLightingSystem)
227     Вызывает UE_LOGF(LogTemp, Log, "Static lighting system is created for world %ls.", *World->GetPathName(World->GetOuter()))
229     Вызывает ULightComponent::ReassignStationaryLightChannels(World, false, NULL)
230     Ветка препроцессора — #if WITH_EDITOR
231       Если (!GIsEditor)
233         Если (GEngine)
235           Вызывает GEngine->OnPostEditorTick().AddStatic(&FStaticLightingSystemInterface::GameTick)
240     Объявляет — int32 NumPrimitiveComponents = 0;
241     Объявляет — int32 NumLightComponents = 0;
243     Перебор — for (UPrimitiveComponent* Component : TObjectRange<UPrimitiveComponent>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage))
245       Если (Component->HasValidSettingsForStaticLighting(false))
247         Операция — NumPrimitiveComponents++
251     Перебор — for (ULightComponentBase* Component : TObjectRange<ULightComponentBase>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage))
253       Если (Component->bAffectsWorld && Component->HasStaticShadowing())
255         Операция — NumLightComponents++
259     Объявляет — FScopedSlowTask SubSlowTask(NumPrimitiveComponents + NumLightComponents, LOCTEXT("RegisteringComponentsWithStaticLightingSystem", "Registering components with static lighting system"));
260     Вызывает SubSlowTask.MakeDialog()
262     Перебор — for (UPrimitiveComponent* Component : TObjectRange<UPrimitiveComponent>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage))
264       Если (Component->HasValidSettingsForStaticLighting(false))
266         Вызывает FStaticLightingSystemInterface::OnPrimitiveComponentRegistered.Broadcast(Component)
268         Вызывает SubSlowTask.EnterProgressFrame(1, LOCTEXT("RegisteringComponentsWithStaticLightingSystem", "Registering components with static lighting system"))
272     Перебор — for (ULightComponentBase* Component : TObjectRange<ULightComponentBase>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage))
274       Если (Component->bAffectsWorld && Component->HasStaticShadowing())
276         Вызывает FStaticLightingSystemInterface::OnLightComponentRegistered.Broadcast(Component)
278         Вызывает SubSlowTask.EnterProgressFrame(1, LOCTEXT("RegisteringComponentsWithStaticLightingSystem", "Registering components with static lighting system"))
282     Если (FEngineAnalytics::IsAvailable())
284       Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("GPULightmass.Capture"))
287   Иначе
289     Вызывает UE_LOGF(LogTemp, Log, "Tried to create static lighting system for world %ls, but failed", *World->GetPathName(World->GetOuter()))
293   Вызывает FlushRenderingCommands()
```

<a id="sym-245608"></a>

## UGPULightmassSubsystem::Stop

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassSettings.cpp, строка 297 · function

```
void UGPULightmassSubsystem::Stop()
```

AST · строки 297–361

```
299 Объявляет — UWorld* World = Cast<UWorld>(GetOuter());
301 Если (!World)
301   Завершает вызов без значения
303 Объявляет — FGPULightmassModule& GPULightmassModule = FModuleManager::LoadModuleChecked<FGPULightmassModule>(TEXT("GPULightmass"));
305 Если (GPULightmassModule.GetStaticLightingSystemForWorld(World))
307   Объявляет — FScopedSlowTask SlowTask(1);
308   Вызывает SlowTask.MakeDialog()
309   Вызывает SlowTask.EnterProgressFrame(1, LOCTEXT("RemovingStaticLightingSystem", "Removing static lighting system"))
312   Объявляет — FGlobalComponentRecreateRenderStateContext RecreateRenderStateContext;
314   Вызывает FlushRenderingCommands()
316   Объявляет — int32 NumPrimitiveComponents = 0;
317   Объявляет — int32 NumLightComponents = 0;
319   Перебор — for (UPrimitiveComponent* Component : TObjectRange<UPrimitiveComponent>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage))
321     Операция — NumPrimitiveComponents++
324   Перебор — for (ULightComponentBase* Component : TObjectRange<ULightComponentBase>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage))
326     Операция — NumLightComponents++
329   Объявляет — FScopedSlowTask SubSlowTask(NumPrimitiveComponents + NumLightComponents, LOCTEXT("UnregisteringComponentsWithStaticLightingSystem", "Unregistering components with static lighting system"));
332   Перебор — for (ULandscapeComponent* Component : TObjectRange<ULandscapeComponent>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage))
334     Вызывает FStaticLightingSystemInterface::OnPrimitiveComponentUnregistered.Broadcast(Component)
337   Перебор — for (UPrimitiveComponent* Component : TObjectRange<UPrimitiveComponent>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage))
339     Вызывает FStaticLightingSystemInterface::OnPrimitiveComponentUnregistered.Broadcast(Component)
341     Вызывает SubSlowTask.EnterProgressFrame(1, LOCTEXT("UnregisteringComponentsWithStaticLightingSystem", "Unregistering components with static lighting system"))
344   Перебор — for (ULightComponentBase* Component : TObjectRange<ULightComponentBase>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage))
346     Вызывает FStaticLightingSystemInterface::OnLightComponentUnregistered.Broadcast(Component)
348     Вызывает SubSlowTask.EnterProgressFrame(1, LOCTEXT("UnregisteringComponentsWithStaticLightingSystem", "Unregistering components with static lighting system"))
351   Вызывает GPULightmassModule.RemoveGPULightmassFromWorld(World)
353   Вызывает UE_LOGF(LogTemp, Log, "Static lighting system is removed for world %ls.", *World->GetPathName(World->GetOuter()))
356   Вызывает FlushRenderingCommands()
360 Вызывает SetRealtime(true)
```

<a id="sym-245609"></a>

## UGPULightmassSubsystem::IsRunning

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassSettings.cpp, строка 363 · function

```
bool UGPULightmassSubsystem::IsRunning()
```

AST · строки 363–372

```
365 Объявляет — UWorld* World = Cast<UWorld>(GetOuter());
367 Если (!World)
367   Возвращает false
369 Объявляет — FGPULightmassModule& GPULightmassModule = FModuleManager::LoadModuleChecked<FGPULightmassModule>(TEXT("GPULightmass"));
371 Возвращает GPULightmassModule.GetStaticLightingSystemForWorld(World) != nullptr
```

<a id="sym-245610"></a>

## UGPULightmassSubsystem::GetSettingsActor

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassSettings.cpp, строка 374 · function

```
AGPULightmassSettingsActor * UGPULightmassSubsystem::GetSettingsActor()
```

AST · строки 374–388

```
376 Объявляет — UWorld* World = Cast<UWorld>(GetOuter());
378 Если (!World)
378   Возвращает nullptr
380 Объявляет — AGPULightmassSettingsActor* SettingsActor = nullptr;
382 Если (TActorIterator<AGPULightmassSettingsActor> It(World, AGPULightmassSettingsActor::StaticClass(), EActorIteratorFlags::SkipPendingKill); It)
384   Записывает в SettingsActor значение *It
387 Возвращает SettingsActor
```

<a id="sym-245611"></a>

## UGPULightmassSubsystem::GetSettings

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassSettings.cpp, строка 390 · function

```
UGPULightmassSettings * UGPULightmassSubsystem::GetSettings()
```

AST · строки 390–393

```
392 Возвращает GetSettingsActor() ? GetSettingsActor()->Settings : nullptr
```

<a id="sym-245612"></a>

## UGPULightmassSubsystem::StartRecordingVisibleTiles

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassSettings.cpp, строка 395 · function

```
void UGPULightmassSubsystem::StartRecordingVisibleTiles()
```

AST · строки 395–408

```
398 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
399 Если (World)
401   Объявляет — FGPULightmassModule& GPULightmassModule = FModuleManager::LoadModuleChecked<FGPULightmassModule>(TEXT("GPULightmass"));
402   Объявляет — FGPULightmass* GPULightmass = (FGPULightmass*)GPULightmassModule.GetStaticLightingSystemForWorld(World);
403   Если (GPULightmass)
405     Вызывает GPULightmass->StartRecordingVisibleTiles()
```

<a id="sym-245613"></a>

## UGPULightmassSubsystem::EndRecordingVisibleTiles

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassSettings.cpp, строка 410 · function

```
void UGPULightmassSubsystem::EndRecordingVisibleTiles()
```

AST · строки 410–423

```
413 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
414 Если (World)
416   Объявляет — FGPULightmassModule& GPULightmassModule = FModuleManager::LoadModuleChecked<FGPULightmassModule>(TEXT("GPULightmass"));
417   Объявляет — FGPULightmass* GPULightmass = (FGPULightmass*)GPULightmassModule.GetStaticLightingSystemForWorld(World);
418   Если (GPULightmass)
420     Вызывает GPULightmass->EndRecordingVisibleTiles()
```

<a id="sym-245614"></a>

## UGPULightmassSubsystem::GetPercentage

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassSettings.cpp, строка 425 · function

```
int32 UGPULightmassSubsystem::GetPercentage()
```

AST · строки 425–440

```
427 Объявляет — UWorld* World = Cast<UWorld>(GetOuter());
429 Если (!World)
429   Возвращает 0
431 Объявляет — FGPULightmassModule& GPULightmassModule = FModuleManager::LoadModuleChecked<FGPULightmassModule>(TEXT("GPULightmass"));
433 Если (GPULightmassModule.StaticLightingSystems.Find(World) != nullptr)
435   Объявляет — FGPULightmass* GPULightmass = GPULightmassModule.StaticLightingSystems[World];
436   Возвращает GPULightmass->LightBuildPercentage
439 Возвращает 0
```

<a id="sym-245615"></a>

## UGPULightmassSubsystem::SetRealtime

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassSettings.cpp, строка 442 · function

```
void UGPULightmassSubsystem::SetRealtime(bool bInRealtime)
```

AST · строки 442–452

```
444 Если (GCurrentLevelEditingViewportClient != nullptr)
446   Вызывает GCurrentLevelEditingViewportClient->SetRealtime(bInRealtime)
448 Иначе
450   Вызывает UE_LOGF(LogGPULightmass, Warning, "CurrentLevelEditingViewportClient is NULL!")
```

<a id="sym-245616"></a>

## UGPULightmassSubsystem::Save

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/GPULightmassSettings.cpp, строка 454 · function

```
void UGPULightmassSubsystem::Save()
```

AST · строки 454–467

```
456 Объявляет — UWorld* World = Cast<UWorld>(GetOuter());
458 Если (!World)
458   Завершает вызов без значения
460 Объявляет — FGPULightmassModule& GPULightmassModule = FModuleManager::LoadModuleChecked<FGPULightmassModule>(TEXT("GPULightmass"));
462 Если (GPULightmassModule.StaticLightingSystems.Find(World) != nullptr)
464   Объявляет — FGPULightmass* GPULightmass = GPULightmassModule.StaticLightingSystems[World];
465   Вызывает GPULightmass->Scene.ApplyFinishedLightmapsToWorld()
465   Операция — ;
```

<a id="sym-245617"></a>

## FIrradianceCache::FIrradianceCache

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/IrradianceCaching.cpp, строка 14 · function

```
FIrradianceCache::FIrradianceCache(FRHICommandList & RHICmdList,int32 Quality,float Spacing,float CornerRejection)
```

AST · строки 14–83

```
16 Объявляет — uint32 IrradianceCacheTotalBytes = 0;
19 Объявляет — const FRHIBufferCreateDesc RecordsDesc = FRHIBufferCreateDesc::CreateStructured<FVector4>(TEXT("FIrradianceCache"), IrradianceCacheMaxSize) .AddUsage(BUF_UnorderedAccess | BUF_ShaderResource) .DetermineInitialState();
23 Записывает в IrradianceCacheRecords значение RHICmdList.CreateBuffer(RecordsDesc)
24 Записывает в IrradianceCacheRecordsUAV значение RHICmdList.CreateUnorderedAccessView(IrradianceCacheRecords, FRHIViewDesc::CreateBufferUAV().SetTypeFromBuffer(IrradianceCacheRecords))
26 Объявляет — const FRHIBufferCreateDesc RecordBackfaceHitsDesc = FRHIBufferCreateDesc::CreateStructured<FVector4>(TEXT("FIrradianceCache"), IrradianceCacheMaxSize) .AddUsage(BUF_UnorderedAccess | BUF_ShaderResource) .DetermineInitialState();
30 Записывает в IrradianceCacheRecordBackfaceHits значение RHICmdList.CreateBuffer(RecordBackfaceHitsDesc)
31 Записывает в IrradianceCacheRecordBackfaceHitsUAV значение RHICmdList.CreateUnorderedAccessView(IrradianceCacheRecordBackfaceHits, FRHIViewDesc::CreateBufferUAV().SetTypeFromBuffer(IrradianceCacheRecordBackfaceHits))
33 Обновляет IrradianceCacheTotalBytes операцией += с RecordsDesc.Size
34 Обновляет IrradianceCacheTotalBytes операцией += с RecordBackfaceHitsDesc.Size
36 Вызывает RHICmdList.ClearUAVUint(IrradianceCacheRecordsUAV, FUintVector4(0, 0, 0, 0))
37 Вызывает RHICmdList.ClearUAVUint(IrradianceCacheRecordBackfaceHitsUAV, FUintVector4(0, 0, 0, 0))
40 Объявляет — int32 HashTableSize = IrradianceCacheMaxSize * 4;
44 Вызывает HashTable.Initialize(RHICmdList, TEXT("ICHashTable"), sizeof(uint32) * 2, HashTableSize, PF_R32G32_UINT, BUF_UnorderedAccess | BUF_ShaderResource)
45 Вызывает HashToIndex.Initialize(RHICmdList, TEXT("ICHashToIndex"), sizeof(uint32), HashTableSize, PF_R32_UINT, BUF_UnorderedAccess | BUF_ShaderResource)
46 Вызывает IndexToHash.Initialize(RHICmdList, TEXT("ICIndexToHash"), sizeof(uint32), HashTableSize, PF_R32_UINT, BUF_UnorderedAccess | BUF_ShaderResource)
47 Вызывает HashTableSemaphore.Initialize(RHICmdList, TEXT("ICHashTableSemaphore"), sizeof(uint32), HashTableSize, PF_R32_UINT, BUF_UnorderedAccess | BUF_ShaderResource)
49 Обновляет IrradianceCacheTotalBytes операцией += с HashTable.NumBytes
50 Обновляет IrradianceCacheTotalBytes операцией += с HashToIndex.NumBytes
51 Обновляет IrradianceCacheTotalBytes операцией += с IndexToHash.NumBytes
52 Обновляет IrradianceCacheTotalBytes операцией += с HashTableSemaphore.NumBytes
54 Вызывает RHICmdList.ClearUAVUint(HashTable.UAV, FUintVector4(0, 0, 0, 0))
55 Вызывает RHICmdList.ClearUAVUint(HashToIndex.UAV, FUintVector4(0, 0, 0, 0))
56 Вызывает RHICmdList.ClearUAVUint(IndexToHash.UAV, FUintVector4(0, 0, 0, 0))
57 Вызывает RHICmdList.ClearUAVUint(HashTableSemaphore.UAV, FUintVector4(0, 0, 0, 0))
60 Вызывает RecordAllocator.Initialize(RHICmdList, TEXT("ICAllocator"), sizeof(uint32), 1, PF_R32_UINT, BUF_UnorderedAccess | BUF_ShaderResource)
61 Вызывает RHICmdList.ClearUAVUint(RecordAllocator.UAV, FUintVector4(0, 0, 0, 0))
63 Обновляет IrradianceCacheTotalBytes операцией += с 4
67 Вызывает UE_LOGF(LogGPULightmass, Log, "Irradiance cache initialized with %.2fMB", IrradianceCacheTotalBytes / 1024.0f / 1024.0f)
69 Объявляет — FIrradianceCachingParameters IrradianceCachingParameters;
70 Записывает в IrradianceCachingParameters.IrradianceCacheRecords значение IrradianceCacheRecordsUAV
71 Записывает в IrradianceCachingParameters.IrradianceCacheRecordBackfaceHits значение IrradianceCacheRecordBackfaceHitsUAV
72 Записывает в IrradianceCachingParameters.Quality значение Quality
73 Записывает в IrradianceCachingParameters.Spacing значение Spacing
74 Записывает в IrradianceCachingParameters.CornerRejection значение CornerRejection
75 Записывает в IrradianceCachingParameters.HashTableSize значение HashTableSize
76 Записывает в IrradianceCachingParameters.CacheSize значение IrradianceCacheMaxSize
77 Записывает в IrradianceCachingParameters.RWHashTable значение HashTable.UAV
78 Записывает в IrradianceCachingParameters.RWHashToIndex значение HashToIndex.UAV
79 Записывает в IrradianceCachingParameters.RWIndexToHash значение IndexToHash.UAV
80 Записывает в IrradianceCachingParameters.RecordAllocator значение RecordAllocator.UAV
81 Записывает в IrradianceCachingParameters.HashTableSemaphore значение HashTableSemaphore.UAV
82 Записывает в IrradianceCachingParametersUniformBuffer значение TUniformBufferRef<FIrradianceCachingParameters>::CreateUniformBufferImmediate(IrradianceCachingParameters, EUniformBufferUsage::UniformBuffer_MultiFrame)
```

<a id="sym-245618"></a>

## FIrradianceCache::FIrradianceCache

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/IrradianceCaching.h, строка 38 · prototype

```
FIrradianceCache::FIrradianceCache(FRHICommandList & RHICmdList,int32 Quality,float Spacing,float CornerRejection)
```

[Разбор связанной реализации](symbols-0246.md#sym-245617)

<a id="sym-245619"></a>

## FVisualizeIrradianceCachePS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/IrradianceCaching.h, строка 52 · prototype

```
FVisualizeIrradianceCachePS::DECLARE_GLOBAL_SHADER(FVisualizeIrradianceCachePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-245620"></a>

## FVisualizeIrradianceCachePS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/IrradianceCaching.h, строка 53 · function

```
FVisualizeIrradianceCachePS::SHADER_USE_PARAMETER_STRUCT(FVisualizeIrradianceCachePS,FGlobalShader)
```

Границы Ctags · строки 53–65

```
64 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-245621"></a>

## FDenoiserFilterSet::FDenoiserFilterSet

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.cpp, строка 7 · function

```
FDenoiserFilterSet::FDenoiserFilterSet(FDenoiserContext & Context,FIntPoint NewSize,bool bSHDenoiser)
```

AST · строки 7–29

```
8 Инициализирует — : Context(Context)
10 Объявляет — double Start = FPlatformTime::Seconds();
12 Записывает в Size значение NewSize
13 Вызывает InputBuffer.Empty(Size.X * Size.Y)
14 Вызывает OutputBuffer.Empty(Size.X * Size.Y)
16 Вызывает InputBuffer.AddZeroed(Size.X * Size.Y)
17 Вызывает OutputBuffer.AddZeroed(Size.X * Size.Y)
19 Ветка препроцессора — #if WITH_INTELOIDN
20   Записывает в filter значение Context.OIDNDevice.newFilter("RTLightmap")
21   Вызывает filter.setImage("color", InputBuffer.GetData(), oidn::Format::Float3, Size.X, Size.Y)
22   Вызывает filter.setImage("output", OutputBuffer.GetData(), oidn::Format::Float3, Size.X, Size.Y)
23   Вызывает filter.set("directional", bSHDenoiser)
24   Вызывает filter.commit()
27 Обновляет Context.FilterInitTime операцией += с FPlatformTime::Seconds() - Start
28 Операция — Context.NumFilterInit++
```

<a id="sym-245622"></a>

## FDenoiserFilterSet::Execute

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.cpp, строка 31 · function

```
void FDenoiserFilterSet::Execute()
```

AST · строки 31–41

```
33 Объявляет — double Start = FPlatformTime::Seconds();
35 Ветка препроцессора — #if WITH_INTELOIDN
36   Вызывает filter.execute()
39 Обновляет Context.FilterExecutionTime операцией += с FPlatformTime::Seconds() - Start
40 Операция — Context.NumFilterExecution++
```

<a id="sym-245623"></a>

## FDenoiserFilterSet::Clear

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.cpp, строка 43 · function

```
void FDenoiserFilterSet::Clear()
```

AST · строки 43–47

```
45 Вызывает FMemory::Memset(InputBuffer.GetData(), 0, InputBuffer.GetTypeSize() * InputBuffer.Num())
46 Вызывает FMemory::Memset(OutputBuffer.GetData(), 0, OutputBuffer.GetTypeSize() * OutputBuffer.Num())
```

<a id="sym-245624"></a>

## TonemapLightingForDenoising

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.cpp, строка 49 · function

```
FLinearColor TonemapLightingForDenoising(FLinearColor Lighting)
```

AST · строки 49–55

```
51 Записывает в Lighting.R значение FMath::Sqrt(Lighting.R)
52 Записывает в Lighting.G значение FMath::Sqrt(Lighting.G)
53 Записывает в Lighting.B значение FMath::Sqrt(Lighting.B)
54 Возвращает Lighting
```

<a id="sym-245625"></a>

## InverseTonemapLightingForDenoising

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.cpp, строка 57 · function

```
FLinearColor InverseTonemapLightingForDenoising(FLinearColor Lighting)
```

AST · строки 57–63

```
59 Записывает в Lighting.R значение FMath::Square(Lighting.R)
60 Записывает в Lighting.G значение FMath::Square(Lighting.G)
61 Записывает в Lighting.B значение FMath::Square(Lighting.B)
62 Возвращает Lighting
```

<a id="sym-245626"></a>

## EncodeOffset

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.cpp, строка 67 · function

```
int32 EncodeOffset(FIntPoint D)
```

AST · строки 67–70

```
69 Возвращает (D.Y + WindowSize) * (WindowSize * 2 + 1) + D.X + WindowSize
```

<a id="sym-245627"></a>

## DecodeOffset

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.cpp, строка 72 · function

```
FIntPoint DecodeOffset(int32 EncodedIndex)
```

AST · строки 72–78

```
74 Объявляет — FIntPoint D;
75 Записывает в D.Y значение EncodedIndex / (WindowSize * 2 + 1) - WindowSize
76 Записывает в D.X значение EncodedIndex % (WindowSize * 2 + 1) - WindowSize
77 Возвращает D
```

<a id="sym-245628"></a>

## IsColorValid

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.cpp, строка 80 · function

```
bool IsColorValid(FLinearColor Color)
```

AST · строки 80–84

```
82 Возвращает FMath::IsFinite(Color.R) && FMath::IsFinite(Color.G) && FMath::IsFinite(Color.B) && FMath::IsFinite(Color.A) && Color.R >= 0 && Color.G >= 0 && Color.B >= 0 && Color.A >= 0
```

<a id="sym-245629"></a>

## SimpleFireflyFilter

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.cpp, строка 86 · function

```
void SimpleFireflyFilter(FLightSampleDataProvider & SampleData)
```

AST · строки 86–150

```
88 Объявляет — const FIntPoint Size = SampleData.GetSize();
90 Объявляет — TArray<int32> Buffer;
91 Вызывает Buffer.AddDefaulted(Size.X * Size.Y)
93 Вызывает ParallelFor(Size.Y, [&](int32 Y) { for (int32 X = 0; X < Size.X; X++) { if (SampleData.IsMapped({X, Y})) { int32 ValidCount = 0; int32 BiggerCount = 0; TArray<int32, TFixedAllocator<(WindowSize * 2 + 1) * (WindowSize * 2 + 1)>> ValidTexelIndices; for (int32 dx = -WindowSize; dx <= WindowSize; dx++) { for (int32 dy = -WindowSize; dy <= WindowSize; dy++) { if (Y + dy >= 0 && Y + dy < Size.Y && X + dx >= 0 && X + dx < Size.X) { if (SampleData.IsMapped(FIntPoint {X, Y} + FIntPoint {dx, dy})) { ValidCount++; ValidTexelIndices.Add(EncodeOffset({dx, dy})); if (SampleData.GetL({X, Y}) >= 1.01 * SampleData.GetL(FIntPoint {X, Y} + FIntPoint {dx, dy})) { BiggerCount++; } } } } } if (BiggerCount >= 1 && BiggerCount > ValidCount * 0.75) { ValidTexelIndices.Sort([&SampleData, X, Y](const int32& A, const int32& B) { return SampleData.GetL(FIntPoint {X, Y} + DecodeOffset(A)) > SampleData.GetL(FIntPoint {X, Y} + DecodeOffset(B)); }); Buffer[Y * Size.X + X] = ValidTexelIndices[ValidCount / 2]; } else { Buffer[Y * Size.X + X] = EncodeOffset({0, 0}); } } } })
140 Вызывает ParallelFor(Size.Y, [&](int32 Y) { for (int32 X = 0; X < Size.X; X++) { if (SampleData.IsMapped({X, Y})) { SampleData.OverwriteTexel({X, Y}, FIntPoint {X, Y} + DecodeOffset(Buffer[Y * Size.X + X])); } } })
```

<a id="sym-245630"></a>

## SimpleFireflyFilter::__anone1796d720102

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.cpp, строка 94 · function

```
SimpleFireflyFilter::__anone1796d720102(int32 Y)
```

Лямбда AST · строки 94–138

```
93 Захват лямбды — [&]
95 Цикл — for (int32 X = 0; X < Size.X; X++)
97   Если (SampleData.IsMapped({X, Y}))
99     Объявляет — int32 ValidCount = 0;
100     Объявляет — int32 BiggerCount = 0;
101     Объявляет — TArray<int32, TFixedAllocator<(WindowSize * 2 + 1) * (WindowSize * 2 + 1)>> ValidTexelIndices;
103     Цикл — for (int32 dx = -WindowSize; dx <= WindowSize; dx++)
105       Цикл — for (int32 dy = -WindowSize; dy <= WindowSize; dy++)
107         Если (Y + dy >= 0 && Y + dy < Size.Y && X + dx >= 0 && X + dx < Size.X)
109           Если (SampleData.IsMapped(FIntPoint {X, Y} + FIntPoint {dx, dy}))
111             Операция — ValidCount++
112             Вызывает ValidTexelIndices.Add(EncodeOffset({dx, dy}))
114             Если (SampleData.GetL({X, Y}) >= 1.01 * SampleData.GetL(FIntPoint {X, Y} + FIntPoint {dx, dy}))
116               Операция — BiggerCount++
123     Если (BiggerCount >= 1 && BiggerCount > ValidCount * 0.75)
125       Вызывает ValidTexelIndices.Sort([&SampleData, X, Y](const int32& A, const int32& B) { return SampleData.GetL(FIntPoint {X, Y} + DecodeOffset(A)) > SampleData.GetL(FIntPoint {X, Y} + DecodeOffset(B)); })
130       Записывает в Buffer[Y * Size.X + X] значение ValidTexelIndices[ValidCount / 2]
132     Иначе
134       Записывает в Buffer[Y * Size.X + X] значение EncodeOffset({0, 0})
```

<a id="sym-245631"></a>

## SimpleFireflyFilter::__anone1796d720102::__anone1796d720202

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.cpp, строка 126 · function

```
SimpleFireflyFilter::__anone1796d720102::__anone1796d720202(const int32& A, const int32& B)
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — [&SampleData, X, Y]
127 Возвращает SampleData.GetL(FIntPoint {X, Y} + DecodeOffset(A)) > SampleData.GetL(FIntPoint {X, Y} + DecodeOffset(B))
```

<a id="sym-245632"></a>

## SimpleFireflyFilter::__anone1796d720302

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.cpp, строка 141 · function

```
SimpleFireflyFilter::__anone1796d720302(int32 Y)
```

Лямбда AST · строки 141–149

```
140 Захват лямбды — [&]
142 Цикл — for (int32 X = 0; X < Size.X; X++)
144   Если (SampleData.IsMapped({X, Y}))
146     Вызывает SampleData.OverwriteTexel({X, Y}, FIntPoint {X, Y} + DecodeOffset(Buffer[Y * Size.X + X]))
```

<a id="sym-245633"></a>

## NormalizeDirectionalLuminancePair

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.cpp, строка 152 · function

```
void NormalizeDirectionalLuminancePair(FIntPoint Size,TArray<FLinearColor> & IncidentLighting,TArray<FLinearColor> & LuminanceSH)
```

AST · строки 152–202

```
157 Вызывает ParallelFor(Size.Y, [&](int32 Y) { for (int32 X = 0; X < Size.X; X++) { if (IncidentLighting[Y * Size.X + X].A >= 0.0f) { float DirLuma[4]; DirLuma[0] = LuminanceSH[Y * Size.X + X].A / 0.282095f; // Revert diffuse conv done in LightmapEncoding.ush for preview to get actual luma DirLuma[1] = LuminanceSH[Y * Size.X + X].R; // Keep the rest as we need to diffuse conv them anyway DirLuma[2] = LuminanceSH[Y * Size.X + X].G; // Keep the rest as we need to diffuse conv them anyway DirLuma[3] = LuminanceSH[Y * Size.X + X].B; // Keep the rest as we need to diffuse conv them anyway float DirScale = 1.0f / DirLuma[0]; float ColorScale = DirLuma[0]; if (DirLuma[0] < 0.00001f) { DirScale = 0.0f; ColorScale = 0.0f; } { IncidentLighting[Y * Size.X + X].R = ColorScale * IncidentLighting[Y * Size.X + X].R * IncidentLighting[Y * Size.X + X].R; IncidentLighting[Y * Size.X + X].G = ColorScale * IncidentLighting[Y * Size.X + X].G * IncidentLighting[Y * Size.X + X].G; IncidentLighting[Y * Size.X + X].B = ColorScale * IncidentLighting[Y * Size.X + X].B * IncidentLighting[Y * Size.X + X].B; LuminanceSH[Y * Size.X + X].A = 1.0f; LuminanceSH[Y * Size.X + X].R = DirLuma[1] * DirScale; LuminanceSH[Y * Size.X + X].G = DirLuma[2] * DirScale; LuminanceSH[Y * Size.X + X].B = DirLuma[3] * DirScale; } } else { IncidentLighting[Y * Size.X + X].R = 0; IncidentLighting[Y * Size.X + X].G = 0; IncidentLighting[Y * Size.X + X].B = 0; LuminanceSH[Y * Size.X + X].A = 0; LuminanceSH[Y * Size.X + X].R = 0; LuminanceSH[Y * Size.X + X].G = 0; LuminanceSH[Y * Size.X + X].B = 0; } } })
```

<a id="sym-245634"></a>

## NormalizeDirectionalLuminancePair::__anone1796d720402

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.cpp, строка 158 · function

```
NormalizeDirectionalLuminancePair::__anone1796d720402(int32 Y)
```

Лямбда AST · строки 158–201

```
157 Захват лямбды — [&]
159 Цикл — for (int32 X = 0; X < Size.X; X++)
161   Если (IncidentLighting[Y * Size.X + X].A >= 0.0f)
163     Объявляет — float DirLuma[4];
164     Записывает в DirLuma[0] значение LuminanceSH[Y * Size.X + X].A / 0.282095f
165     Записывает в DirLuma[1] значение LuminanceSH[Y * Size.X + X].R
166     Записывает в DirLuma[2] значение LuminanceSH[Y * Size.X + X].G
167     Записывает в DirLuma[3] значение LuminanceSH[Y * Size.X + X].B
169     Объявляет — float DirScale = 1.0f / DirLuma[0];
170     Объявляет — float ColorScale = DirLuma[0];
172     Если (DirLuma[0] < 0.00001f)
174       Записывает в DirScale значение 0.0f
175       Записывает в ColorScale значение 0.0f
179     Записывает в IncidentLighting[Y * Size.X + X].R значение ColorScale * IncidentLighting[Y * Size.X + X].R * IncidentLighting[Y * Size.X + X].R
180     Записывает в IncidentLighting[Y * Size.X + X].G значение ColorScale * IncidentLighting[Y * Size.X + X].G * IncidentLighting[Y * Size.X + X].G
181     Записывает в IncidentLighting[Y * Size.X + X].B значение ColorScale * IncidentLighting[Y * Size.X + X].B * IncidentLighting[Y * Size.X + X].B
183     Записывает в LuminanceSH[Y * Size.X + X].A значение 1.0f
184     Записывает в LuminanceSH[Y * Size.X + X].R значение DirLuma[1] * DirScale
185     Записывает в LuminanceSH[Y * Size.X + X].G значение DirLuma[2] * DirScale
186     Записывает в LuminanceSH[Y * Size.X + X].B значение DirLuma[3] * DirScale
189   Иначе
191     Записывает в IncidentLighting[Y * Size.X + X].R значение 0
192     Записывает в IncidentLighting[Y * Size.X + X].G значение 0
193     Записывает в IncidentLighting[Y * Size.X + X].B значение 0
195     Записывает в LuminanceSH[Y * Size.X + X].A значение 0
196     Записывает в LuminanceSH[Y * Size.X + X].R значение 0
197     Записывает в LuminanceSH[Y * Size.X + X].G значение 0
198     Записывает в LuminanceSH[Y * Size.X + X].B значение 0
```

<a id="sym-245635"></a>

## DilateDirectionalLuminancePairForDenoising

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.cpp, строка 204 · function

```
void DilateDirectionalLuminancePairForDenoising(FIntPoint Size,TArray<FLinearColor> & IncidentLighting,TArray<FLinearColor> & LuminanceSH)
```

AST · строки 204–254

```
209 Объявляет — TArray<float> DilationMask;
210 Вызывает DilationMask.AddZeroed(Size.X * Size.Y)
212 Объявляет — const int32 TotalIteration = 2;
214 Цикл — for (int32 IterationIndex = 0; IterationIndex < TotalIteration; IterationIndex++)
216   Цикл — for (int32 Y = 0; Y < Size.Y; Y++)
218     Цикл — for (int32 X = 0; X < Size.X; X++)
220       Если (!(IncidentLighting[Y * Size.X + X].A >= 0.0f))
222         Цикл — for (int32 dx = -1; dx <= 1; dx++)
224           Цикл — for (int32 dy = -1; dy <= 1; dy++)
226             Если (Y + dy >= 0 && Y + dy < Size.Y && X + dx >= 0 && X + dx < Size.X)
228               Если (IncidentLighting[(Y + dy) * Size.X + (X + dx)].A >= 0.0f)
230                 Записывает в IncidentLighting[Y * Size.X + X] значение IncidentLighting[(Y + dy) * Size.X + (X + dx)]
231                 Записывает в LuminanceSH[Y * Size.X + X] значение LuminanceSH[(Y + dy) * Size.X + (X + dx)]
232                 Записывает в DilationMask[Y * Size.X + X] значение IncidentLighting[Y * Size.X + X].A
233                 Записывает в IncidentLighting[Y * Size.X + X].A значение -1.0f
242   Цикл — for (int32 Y = 0; Y < Size.Y; Y++)
244     Цикл — for (int32 X = 0; X < Size.X; X++)
246       Если (DilationMask[Y * Size.X + X] > 0.0f)
248         Записывает в IncidentLighting[Y * Size.X + X].A значение DilationMask[Y * Size.X + X]
249         Записывает в DilationMask[Y * Size.X + X] значение 0
```

<a id="sym-245636"></a>

## ReencodeDirectionalLuminancePair

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.cpp, строка 256 · function

```
void ReencodeDirectionalLuminancePair(FIntPoint Size,TArray<FLinearColor> & IncidentLighting,TArray<FLinearColor> & LuminanceSH)
```

AST · строки 256–272

```
261 Вызывает ParallelFor(Size.Y, [&](int32 Y) { for (int32 X = 0; X < Size.X; X++) { IncidentLighting[Y * Size.X + X].R = FMath::Sqrt(IncidentLighting[Y * Size.X + X].R); IncidentLighting[Y * Size.X + X].G = FMath::Sqrt(IncidentLighting[Y * Size.X + X].G); IncidentLighting[Y * Size.X + X].B = FMath::Sqrt(IncidentLighting[Y * Size.X + X].B); LuminanceSH[Y * Size.X + X].A *= 0.282095f; } })
```

<a id="sym-245637"></a>

## ReencodeDirectionalLuminancePair::__anone1796d720502

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.cpp, строка 262 · function

```
ReencodeDirectionalLuminancePair::__anone1796d720502(int32 Y)
```

Лямбда AST · строки 262–271

```
261 Захват лямбды — [&]
263 Цикл — for (int32 X = 0; X < Size.X; X++)
265   Записывает в IncidentLighting[Y * Size.X + X].R значение FMath::Sqrt(IncidentLighting[Y * Size.X + X].R)
266   Записывает в IncidentLighting[Y * Size.X + X].G значение FMath::Sqrt(IncidentLighting[Y * Size.X + X].G)
267   Записывает в IncidentLighting[Y * Size.X + X].B значение FMath::Sqrt(IncidentLighting[Y * Size.X + X].B)
269   Обновляет LuminanceSH[Y * Size.X + X].A операцией *= с 0.282095f
```

<a id="sym-245638"></a>

## DenoiseDirectionalLuminancePair

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.cpp, строка 274 · function

```
void DenoiseDirectionalLuminancePair(FIntPoint Size,TArray<FLinearColor> & IncidentLighting,TArray<FLinearColor> & LuminanceSH,FDenoiserContext & DenoiserContext)
```

AST · строки 274–343

```
284 Объявляет — FDenoiserFilterSet& FilterSet = DenoiserContext.GetFilterForSize(FIntPoint(FMath::DivideAndRoundUp(Size.X, 64) * 64, FMath::DivideAndRoundUp(Size.Y, 64) * 64));
286 Цикл — for (int32 Y = 0; Y < Size.Y; Y++)
288   Цикл — for (int32 X = 0; X < Size.X; X++)
290     Если (IncidentLighting[Y * Size.X + X].A >= 0)
292       Записывает в FilterSet.InputBuffer[Y * FilterSet.Size.X + X][0] значение TonemapLightingForDenoising(IncidentLighting[Y * Size.X + X]).R
293       Записывает в FilterSet.InputBuffer[Y * FilterSet.Size.X + X][1] значение TonemapLightingForDenoising(IncidentLighting[Y * Size.X + X]).G
294       Записывает в FilterSet.InputBuffer[Y * FilterSet.Size.X + X][2] значение TonemapLightingForDenoising(IncidentLighting[Y * Size.X + X]).B
299 Вызывает FilterSet.Execute()
301 Цикл — for (int32 Y = 0; Y < Size.Y; Y++)
303   Цикл — for (int32 X = 0; X < Size.X; X++)
305     Записывает в IncidentLighting[Y * Size.X + X].R значение InverseTonemapLightingForDenoising(FLinearColor(FilterSet.OutputBuffer[Y * FilterSet.Size.X + X])).R
306     Записывает в IncidentLighting[Y * Size.X + X].G значение InverseTonemapLightingForDenoising(FLinearColor(FilterSet.OutputBuffer[Y * FilterSet.Size.X + X])).G
307     Записывает в IncidentLighting[Y * Size.X + X].B значение InverseTonemapLightingForDenoising(FLinearColor(FilterSet.OutputBuffer[Y * FilterSet.Size.X + X])).B
316 Объявляет — FDenoiserFilterSet& FilterSet = DenoiserContext.GetFilterForSize(FIntPoint(FMath::DivideAndRoundUp(Size.X, 64) * 64, FMath::DivideAndRoundUp(Size.Y, 64) * 64), true);
318 Цикл — for (int32 Y = 0; Y < Size.Y; Y++)
320   Цикл — for (int32 X = 0; X < Size.X; X++)
322     Если (IncidentLighting[Y * Size.X + X].A >= 0)
324       Записывает в FilterSet.InputBuffer[Y * FilterSet.Size.X + X][0] значение LuminanceSH[Y * Size.X + X].R
325       Записывает в FilterSet.InputBuffer[Y * FilterSet.Size.X + X][1] значение LuminanceSH[Y * Size.X + X].G
326       Записывает в FilterSet.InputBuffer[Y * FilterSet.Size.X + X][2] значение LuminanceSH[Y * Size.X + X].B
331 Вызывает FilterSet.Execute()
333 Цикл — for (int32 Y = 0; Y < Size.Y; Y++)
335   Цикл — for (int32 X = 0; X < Size.X; X++)
337     Записывает в LuminanceSH[Y * Size.X + X].R значение FilterSet.OutputBuffer[Y * FilterSet.Size.X + X][0]
338     Записывает в LuminanceSH[Y * Size.X + X].G значение FilterSet.OutputBuffer[Y * FilterSet.Size.X + X][1]
339     Записывает в LuminanceSH[Y * Size.X + X].B значение FilterSet.OutputBuffer[Y * FilterSet.Size.X + X][2]
```

<a id="sym-245639"></a>

## DenoiseSkyBentNormal

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.cpp, строка 345 · function

```
void DenoiseSkyBentNormal(FIntPoint Size,TArray<FLinearColor> & ValidityMask,TArray<FVector3f> & BentNormal,FDenoiserContext & DenoiserContext)
```

AST · строки 345–430

```
351 Объявляет — TArray<int32> DilationMask;
352 Вызывает DilationMask.AddZeroed(Size.X * Size.Y)
354 Цикл — for (int32 Y = 0; Y < Size.Y; Y++)
356   Цикл — for (int32 X = 0; X < Size.X; X++)
358     Записывает в DilationMask[Y * Size.X + X] значение ValidityMask[Y * Size.X + X].A >= 0.0f ? 1 : 0
362 Объявляет — const int32 TotalIteration = 2;
364 Цикл — for (int32 IterationIndex = 0; IterationIndex < TotalIteration; IterationIndex++)
366   Цикл — for (int32 Y = 0; Y < Size.Y; Y++)
368     Цикл — for (int32 X = 0; X < Size.X; X++)
370       Если (DilationMask[Y * Size.X + X] == 0)
372         Цикл — for (int32 dx = -1; dx <= 1; dx++)
374           Цикл — for (int32 dy = -1; dy <= 1; dy++)
376             Если (Y + dy >= 0 && Y + dy < Size.Y && X + dx >= 0 && X + dx < Size.X)
378               Если (DilationMask[(Y + dy) * Size.X + (X + dx)] == 1)
380                 Записывает в BentNormal[Y * Size.X + X] значение BentNormal[(Y + dy) * Size.X + (X + dx)]
381                 Записывает в DilationMask[Y * Size.X + X] значение 2
390   Цикл — for (int32 Y = 0; Y < Size.Y; Y++)
392     Цикл — for (int32 X = 0; X < Size.X; X++)
394       Если (DilationMask[Y * Size.X + X] == 2)
396         Записывает в DilationMask[Y * Size.X + X] значение 1
403 Объявляет — FDenoiserFilterSet& FilterSet = DenoiserContext.GetFilterForSize(FIntPoint(FMath::DivideAndRoundUp(Size.X, 64) * 64, FMath::DivideAndRoundUp(Size.Y, 64) * 64), true);
405 Цикл — for (int32 Y = 0; Y < Size.Y; Y++)
407   Цикл — for (int32 X = 0; X < Size.X; X++)
409     Объявляет — const int32 LinearIndex = Y * Size.X + X;
410     Объявляет — const FVector3f N = BentNormal[LinearIndex];
411     Записывает в FilterSet.InputBuffer[LinearIndex].X значение FMath::Sign(N.X) * FMath::Sqrt(FMath::Abs(N.X))
412     Записывает в FilterSet.InputBuffer[LinearIndex].Y значение FMath::Sign(N.Y) * FMath::Sqrt(FMath::Abs(N.Y))
413     Записывает в FilterSet.InputBuffer[LinearIndex].Z значение FMath::Sign(N.Z) * FMath::Sqrt(FMath::Abs(N.Z))
417 Вызывает FilterSet.Execute()
419 Цикл — for (int32 Y = 0; Y < Size.Y; Y++)
421   Цикл — for (int32 X = 0; X < Size.X; X++)
423     Объявляет — const int32 LinearIndex = Y * Size.X + X;
424     Объявляет — const FVector3f N = FilterSet.OutputBuffer[LinearIndex];
425     Записывает в BentNormal[LinearIndex].X значение FMath::Sign(N.X) * FMath::Square(N.X)
426     Записывает в BentNormal[LinearIndex].Y значение FMath::Sign(N.Y) * FMath::Square(N.Y)
427     Записывает в BentNormal[LinearIndex].Z значение FMath::Sign(N.Z) * FMath::Square(N.Z)
```

<a id="sym-245640"></a>

## DenoiseRawData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.cpp, строка 432 · function

```
void DenoiseRawData(FIntPoint Size,TArray<FLinearColor> & IncidentLighting,TArray<FLinearColor> & LuminanceSH,FDenoiserContext & DenoiserContext,bool bPrepadTexels)
```

AST · строки 432–447

```
440 Вызывает NormalizeDirectionalLuminancePair(Size, IncidentLighting, LuminanceSH)
441 Если (bPrepadTexels)
443   Вызывает DilateDirectionalLuminancePairForDenoising(Size, IncidentLighting, LuminanceSH)
445 Вызывает DenoiseDirectionalLuminancePair(Size, IncidentLighting, LuminanceSH, DenoiserContext)
446 Вызывает ReencodeDirectionalLuminancePair(Size, IncidentLighting, LuminanceSH)
```

<a id="sym-245641"></a>

## FDenoiserFilterSet::FDenoiserFilterSet

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 30 · prototype

```
FDenoiserFilterSet::FDenoiserFilterSet(FDenoiserContext & Context,FIntPoint NewSize,bool bSHDenoiser=false)
```

[Разбор связанной реализации](symbols-0246.md#sym-245621)

<a id="sym-245642"></a>

## FDenoiserFilterSet::Execute

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 32 · prototype

```
void FDenoiserFilterSet::Execute()
```

[Разбор связанной реализации](symbols-0246.md#sym-245622)

<a id="sym-245643"></a>

## FDenoiserFilterSet::Clear

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 34 · prototype

```
void FDenoiserFilterSet::Clear()
```

[Разбор связанной реализации](symbols-0246.md#sym-245623)

<a id="sym-245644"></a>

## FDenoiserContext::FDenoiserContext

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 51 · function

```
FDenoiserContext::FDenoiserContext()
```

AST · строки 51–57

```
53 Ветка препроцессора — #if WITH_INTELOIDN
54   Записывает в OIDNDevice значение oidn::newDevice()
55   Вызывает OIDNDevice.commit()
```

<a id="sym-245645"></a>

## FDenoiserContext::~FDenoiserContext

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 59 · function

```
FDenoiserContext::~FDenoiserContext()
```

AST · строки 59–62

```
61 Вызывает UE_LOGF(LogTemp, Log, "Denoising: %.2lfs initializing filters (%d), %.2lfs executing filters (%d)", FilterInitTime, NumFilterInit, FilterExecutionTime, NumFilterExecution)
```

<a id="sym-245646"></a>

## FDenoiserContext::GetFilterForSize

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 64 · function

```
FDenoiserFilterSet & FDenoiserContext::GetFilterForSize(FIntPoint Size,bool bSHDenoiser=false)
```

Границы Ctags · строки 64–88

```
66 Если (!bSHDenoiser)
68   Если (!Filters.Contains(Size))
70     Вызывает Filters.Add(Size, FDenoiserFilterSet(*this, Size))
73   Вызывает Filters[Size].Clear()
75   Возвращает Filters[Size]
77 Иначе
79   Если (!SHFilters.Contains(Size))
81     Вызывает SHFilters.Add(Size, FDenoiserFilterSet(*this, Size, true))
84   Вызывает SHFilters[Size].Clear()
86   Возвращает SHFilters[Size]
```

<a id="sym-245647"></a>

## DenoiseSkyBentNormal

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 91 · prototype

```
void DenoiseSkyBentNormal(FIntPoint Size,TArray<FLinearColor> & ValidityMask,TArray<FVector3f> & BentNormal,FDenoiserContext & DenoiserContext)
```

[Разбор связанной реализации](symbols-0246.md#sym-245639)

<a id="sym-245648"></a>

## DenoiseRawData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 97 · prototype

```
void DenoiseRawData(FIntPoint Size,TArray<FLinearColor> & IncidentLighting,TArray<FLinearColor> & LuminanceSH,FDenoiserContext & DenoiserContext,bool bPrepadTexels=true)
```

[Разбор связанной реализации](symbols-0246.md#sym-245640)

<a id="sym-245649"></a>

## FLightSampleDataProvider::~FLightSampleDataProvider

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 106 · function

```
FLightSampleDataProvider::~FLightSampleDataProvider()
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-245650"></a>

## FLightSampleDataProvider::GetSize

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 107 · prototype

```
FIntPoint FLightSampleDataProvider::GetSize() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-245651"></a>

## FLightSampleDataProvider::IsMapped

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 108 · prototype

```
bool FLightSampleDataProvider::IsMapped(FIntPoint Location) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-245652"></a>

## FLightSampleDataProvider::GetL

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 109 · prototype

```
float FLightSampleDataProvider::GetL(FIntPoint Location) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-245653"></a>

## FLightSampleDataProvider::OverwriteTexel

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 110 · prototype

```
void FLightSampleDataProvider::OverwriteTexel(FIntPoint Dst,FIntPoint Src)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-245654"></a>

## TLightSampleDataProvider::TLightSampleDataProvider

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 123 · function

```
TLightSampleDataProvider::TLightSampleDataProvider(FIntPoint Size,TArray<FLinearColor> & IncidentLighting,TArray<FLinearColor> & LuminanceSH)
```

AST · строки 123–131

```
127 Инициализирует — : Size(Size) , IncidentLighting(IncidentLighting) , LuminanceSH(LuminanceSH)
130 Пустое тело функции.
```

<a id="sym-245655"></a>

## TLightSampleDataProvider::GetSize

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 133 · function

```
FIntPoint TLightSampleDataProvider::GetSize() const
```

AST · строки 133–136

```
135 Возвращает Size
```

<a id="sym-245656"></a>

## TLightSampleDataProvider::IsMapped

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 138 · function

```
bool TLightSampleDataProvider::IsMapped(FIntPoint Location) const
```

AST · строки 138–141

```
140 Возвращает IncidentLighting[Location.Y * Size.X + Location.X].A >= 0
```

<a id="sym-245657"></a>

## TLightSampleDataProvider::GetL

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 143 · function

```
float TLightSampleDataProvider::GetL(FIntPoint Location) const
```

AST · строки 143–146

```
145 Возвращает IncidentLighting[Location.Y * Size.X + Location.X].GetLuminance()
```

<a id="sym-245658"></a>

## TLightSampleDataProvider::OverwriteTexel

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 148 · function

```
void TLightSampleDataProvider::OverwriteTexel(FIntPoint Dst,FIntPoint Src)
```

AST · строки 148–152

```
150 Записывает в IncidentLighting[Dst.Y * Size.X + Dst.X] значение IncidentLighting[Src.Y * Size.X + Src.X]
151 Записывает в LuminanceSH[Dst.Y * Size.X + Dst.X] значение LuminanceSH[Src.Y * Size.X + Src.X]
```

<a id="sym-245659"></a>

## TLightSampleDataProvider::TLightSampleDataProvider

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 162 · function

```
TLightSampleDataProvider::TLightSampleDataProvider(FIntPoint Size,TArray<FLinearColor> & IncidentLightingAsValidityMask,TArray<FVector3f> & SkyBentNormal)
```

AST · строки 162–170

```
166 Инициализирует — : Size(Size) , IncidentLightingAsValidityMask(IncidentLightingAsValidityMask) , SkyBentNormal(SkyBentNormal)
169 Пустое тело функции.
```

<a id="sym-245660"></a>

## TLightSampleDataProvider::GetSize

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 172 · function

```
FIntPoint TLightSampleDataProvider::GetSize() const
```

AST · строки 172–175

```
174 Возвращает Size
```

<a id="sym-245661"></a>

## TLightSampleDataProvider::IsMapped

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 177 · function

```
bool TLightSampleDataProvider::IsMapped(FIntPoint Location) const
```

AST · строки 177–180

```
179 Возвращает IncidentLightingAsValidityMask[Location.Y * Size.X + Location.X].A >= 0
```

<a id="sym-245662"></a>

## TLightSampleDataProvider::GetL

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 182 · function

```
float TLightSampleDataProvider::GetL(FIntPoint Location) const
```

AST · строки 182–185

```
184 Возвращает SkyBentNormal[Location.Y * Size.X + Location.X].Length()
```

<a id="sym-245663"></a>

## TLightSampleDataProvider::OverwriteTexel

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 187 · function

```
void TLightSampleDataProvider::OverwriteTexel(FIntPoint Dst,FIntPoint Src)
```

AST · строки 187–190

```
189 Записывает в SkyBentNormal[Dst.Y * Size.X + Dst.X] значение SkyBentNormal[Src.Y * Size.X + Src.X]
```

<a id="sym-245664"></a>

## SimpleFireflyFilter

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapDenoising.h, строка 193 · prototype

```
void SimpleFireflyFilter(FLightSampleDataProvider & SampleData)
```

[Разбор связанной реализации](symbols-0246.md#sym-245629)

<a id="sym-245665"></a>

## GetLUVW

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapEncoding.cpp, строка 8 · function

```
void GetLUVW(const float RGB[3],float & L,float & U,float & V,float & W)
```

AST · строки 8–27

```
10 Объявляет — float R = FMath::Max(0.0f, RGB[0]);
11 Объявляет — float G = FMath::Max(0.0f, RGB[1]);
12 Объявляет — float B = FMath::Max(0.0f, RGB[2]);
14 Записывает в L значение 0.3f * R + 0.59f * G + 0.11f * B
15 Если (L < 1e-4f)
17   Записывает в U значение 1.0f
18   Записывает в V значение 1.0f
19   Записывает в W значение 1.0f
21 Иначе
23   Записывает в U значение R / L
24   Записывает в V значение G / L
25   Записывает в W значение B / L
```

<a id="sym-245666"></a>

## QuantizeLightSamples

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapEncoding.cpp, строка 35 · function

```
void QuantizeLightSamples(TArray<FLightSampleData> InLightSamples,TArray<FLightMapCoefficients> & OutLightSamples,float OutMultiply[NUM_STORED_LIGHTMAP_COEF][4],float OutAdd[NUM_STORED_LIGHTMAP_COEF][4])
```

AST · строки 35–310

```
41 Объявляет — FMemMark MemMark(FMemStack::Get());
44 Объявляет — const float LogScale = 11.5f;
45 Объявляет — const float LogBlackPoint = FMath::Pow(2.0f, -0.5f * LogScale);
46 Объявляет — const float SimpleLogScale = 16.0f;
47 Объявляет — const float SimpleLogBlackPoint = FMath::Pow(2.0f, -0.5f * SimpleLogScale);
49 Объявляет — const int32 NumSamplesPerTask = 4096;
50 Объявляет — const int32 NumTasks = FMath::DivideAndRoundUp(InLightSamples.Num(), NumSamplesPerTask);
51 Объявляет — TArray<MinMaxCoefficients, TMemStackAllocator<>> TaskStorage;
52 Вызывает TaskStorage.AddUninitialized(NumTasks)
53 Вызывает ParallelFor(NumTasks,[&](int32 TaskIndex) { float (&MinCoefficient)[NUM_STORED_LIGHTMAP_COEF][4] = TaskStorage[TaskIndex].MinCoefficient; float (&MaxCoefficient)[NUM_STORED_LIGHTMAP_COEF][4] = TaskStorage[TaskIndex].MaxCoefficient; for (int32 CoefficientIndex = 0; CoefficientIndex < NUM_STORED_LIGHTMAP_COEF; CoefficientIndex += 2) { for (int32 ColorIndex = 0; ColorIndex < 4; ColorIndex++) { // Color MinCoefficient[CoefficientIndex][ColorIndex] = 10000.0f; MaxCoefficient[CoefficientIndex][ColorIndex] = -10000.0f; // Direction MinCoefficient[CoefficientIndex + 1][ColorIndex] = 10000.0f; MaxCoefficient[CoefficientIndex + 1][ColorIndex] = -10000.0f; } } // go over all samples looking for min and max values for (int32 SampleIndex = TaskIndex * NumSamplesPerTask; SampleIndex < (TaskIndex + 1) * NumSamplesPerTask && SampleIndex < InLightSamples.Num(); SampleIndex++) { const FLightSampleData& SourceSample = InLightSamples[SampleIndex]; if (SourceSample.bIsMapped) { { // Complex float L, U, V, W; GetLUVW(SourceSample.Coefficients[0], L, U, V, W); float LogL = FMath::Log2(L + LogBlackPoint); MinCoefficient[0][0] = FMath::Min(MinCoefficient[0][0], U); MaxCoefficient[0][0] = FMath::Max(MaxCoefficient[0][0], U); MinCoefficient[0][1] = FMath::Min(MinCoefficient[0][1], V); MaxCoefficient[0][1] = FMath::Max(MaxCoefficient[0][1], V); MinCoefficient[0][2] = FMath::Min(MinCoefficient[0][2], W); MaxCoefficient[0][2] = FMath::Max(MaxCoefficient[0][2], W); MinCoefficient[0][3] = FMath::Min(MinCoefficient[0][3], LogL); MaxCoefficient[0][3] = FMath::Max(MaxCoefficient[0][3], LogL); // Dampen dark texel's contribution on the directionality min and max
					float DampenDirectionality = FMath::Clamp(L * 100, 0.0f, 1.0f);

					for (int32 ColorIndex = 0; ColorIndex < 3; ColorIndex++)
					{
						MinCoefficient[1][ColorIndex] = FMath::Min(MinCoefficient[1][ColorIndex], DampenDirectionality * SourceSample.Coefficients[1][ColorIndex]);
						MaxCoefficient[1][ColorIndex] = FMath::Max(MaxCoefficient[1][ColorIndex], DampenDirectionality * SourceSample.Coefficients[1][ColorIndex]);
					}
				}

				{
					// Simple
					float L, U, V, W;
					GetLUVW(SourceSample.Coefficients[2], L, U, V, W);

					float LogL = FMath::Log2(L + SimpleLogBlackPoint) / SimpleLogScale + 0.5f;

					float LogR = LogL * U;
					float LogG = LogL * V;
					float LogB = LogL * W;

					MinCoefficient[2][0] = FMath::Min(MinCoefficient[2][0], LogR);
					MaxCoefficient[2][0] = FMath::Max(MaxCoefficient[2][0], LogR);

					MinCoefficient[2][1] = FMath::Min(MinCoefficient[2][1], LogG);
					MaxCoefficient[2][1] = FMath::Max(MaxCoefficient[2][1], LogG);

					MinCoefficient[2][2] = FMath::Min(MinCoefficient[2][2], LogB);
					MaxCoefficient[2][2] = FMath::Max(MaxCoefficient[2][2], LogB);

					// Dampen dark texel's contribution on the directionality min and max float DampenDirectionality = FMath::Clamp(L * 100, 0.0f, 1.0f); for (int32 ColorIndex = 0; ColorIndex < 3; ColorIndex++) { MinCoefficient[3][ColorIndex] = FMath::Min(MinCoefficient[3][ColorIndex], DampenDirectionality * SourceSample.Coefficients[3][ColorIndex]); MaxCoefficient[3][ColorIndex] = FMath::Max(MaxCoefficient[3][ColorIndex], DampenDirectionality * SourceSample.Coefficients[3][ColorIndex]); } } } } })
141 Объявляет — float MinCoefficient[NUM_STORED_LIGHTMAP_COEF][4];
142 Объявляет — float MaxCoefficient[NUM_STORED_LIGHTMAP_COEF][4];
144 Цикл — for (int32 CoefficientIndex = 0; CoefficientIndex < NUM_STORED_LIGHTMAP_COEF; CoefficientIndex += 2)
146   Цикл — for (int32 ColorIndex = 0; ColorIndex < 4; ColorIndex++)
149     Записывает в MinCoefficient[CoefficientIndex][ColorIndex] значение 10000.0f
150     Записывает в MaxCoefficient[CoefficientIndex][ColorIndex] значение -10000.0f
153     Записывает в MinCoefficient[CoefficientIndex + 1][ColorIndex] значение 10000.0f
154     Записывает в MaxCoefficient[CoefficientIndex + 1][ColorIndex] значение -10000.0f
158 Цикл — for(int32 TaskIndex = 0; TaskIndex < NumTasks; TaskIndex++)
160   Цикл — for (int32 CoefficientIndex = 0; CoefficientIndex < NUM_STORED_LIGHTMAP_COEF; CoefficientIndex += 2)
162     Цикл — for (int32 ColorIndex = 0; ColorIndex < 4; ColorIndex++)
165       Записывает в MinCoefficient[CoefficientIndex][ColorIndex] значение FMath::Min(MinCoefficient[CoefficientIndex][ColorIndex], TaskStorage[TaskIndex].MinCoefficient[CoefficientIndex][ColorIndex])
166       Записывает в MaxCoefficient[CoefficientIndex][ColorIndex] значение FMath::Max(MaxCoefficient[CoefficientIndex][ColorIndex], TaskStorage[TaskIndex].MaxCoefficient[CoefficientIndex][ColorIndex])
169       Записывает в MinCoefficient[CoefficientIndex + 1][ColorIndex] значение FMath::Min(MinCoefficient[CoefficientIndex + 1][ColorIndex],TaskStorage[TaskIndex].MinCoefficient[CoefficientIndex + 1][ColorIndex])
170       Записывает в MaxCoefficient[CoefficientIndex + 1][ColorIndex] значение FMath::Max(MaxCoefficient[CoefficientIndex + 1][ColorIndex],TaskStorage[TaskIndex].MaxCoefficient[CoefficientIndex + 1][ColorIndex])
177 Цикл — for (int32 CoefficientIndex = 0; CoefficientIndex < NUM_STORED_LIGHTMAP_COEF; CoefficientIndex++)
179   Цикл — for (int32 ColorIndex = 0; ColorIndex < 4; ColorIndex++)
181     Если (MinCoefficient[CoefficientIndex][ColorIndex] > MaxCoefficient[CoefficientIndex][ColorIndex])
183       Записывает в MinCoefficient[CoefficientIndex][ColorIndex] значение 0.0f
184       Записывает в MaxCoefficient[CoefficientIndex][ColorIndex] значение 0.0f
190 Объявляет — float CoefficientMultiply[NUM_STORED_LIGHTMAP_COEF][4];
191 Объявляет — float CoefficientAdd[NUM_STORED_LIGHTMAP_COEF][4];
193 Цикл — for (int32 CoefficientIndex = 0; CoefficientIndex < NUM_STORED_LIGHTMAP_COEF; CoefficientIndex++)
195   Цикл — for (int32 ColorIndex = 0; ColorIndex < 4; ColorIndex++)
201     Записывает в CoefficientMultiply[CoefficientIndex][ColorIndex] значение 1.0f / FMath::Max<float>(MaxCoefficient[CoefficientIndex][ColorIndex] - MinCoefficient[CoefficientIndex][ColorIndex], DELTA)
202     Записывает в CoefficientAdd[CoefficientIndex][ColorIndex] значение -MinCoefficient[CoefficientIndex][ColorIndex] / FMath::Max<float>(MaxCoefficient[CoefficientIndex][ColorIndex] - MinCoefficient[CoefficientIndex][ColorIndex], DELTA)
205     Записывает в OutMultiply[CoefficientIndex][ColorIndex] значение 1.0f / CoefficientMultiply[CoefficientIndex][ColorIndex]
206     Записывает в OutAdd[CoefficientIndex][ColorIndex] значение -CoefficientAdd[CoefficientIndex][ColorIndex] / CoefficientMultiply[CoefficientIndex][ColorIndex]
211 Цикл — for (int32 ColorIndex = 0; ColorIndex < 3; ColorIndex++)
213   Записывает в OutAdd[2][ColorIndex] значение FMath::Max(OutAdd[2][ColorIndex], 1e-2f)
217 Записывает в OutMultiply[1][3] значение 0.0f
218 Записывает в OutAdd[1][3] значение 0.282095f
219 Записывает в OutMultiply[3][3] значение 0.0f
220 Записывает в OutAdd[3][3] значение 0.282095f
223 Вызывает OutLightSamples.Empty(InLightSamples.Num())
224 Вызывает OutLightSamples.AddUninitialized(InLightSamples.Num())
226 Вызывает ParallelFor(NumTasks,[&](int32 TaskIndex) { // quantize each sample using the above scaling for (int32 SampleIndex = TaskIndex * NumSamplesPerTask; SampleIndex < (TaskIndex + 1) * NumSamplesPerTask && SampleIndex < InLightSamples.Num(); SampleIndex++) { const FLightSampleData& SourceSample = InLightSamples[SampleIndex]; FLightMapCoefficients& DestCoefficients = OutLightSamples[SampleIndex]; DestCoefficients.Coverage = SourceSample.bIsMapped ? 255 : 0; const FVector BentNormal(SourceSample.SkyOcclusion[0], SourceSample.SkyOcclusion[1], SourceSample.SkyOcclusion[2]); const float BentNormalLength = BentNormal.Size(); const FVector NormalizedBentNormal = BentNormal.GetSafeNormal() * FVector(.5f) + FVector(.5f); DestCoefficients.SkyOcclusion[0] = (uint8)FMath::Clamp<int32>(FMath::RoundToInt(NormalizedBentNormal[0] * 255.0f), 0, 255); DestCoefficients.SkyOcclusion[1] = (uint8)FMath::Clamp<int32>(FMath::RoundToInt(NormalizedBentNormal[1] * 255.0f), 0, 255); DestCoefficients.SkyOcclusion[2] = (uint8)FMath::Clamp<int32>(FMath::RoundToInt(NormalizedBentNormal[2] * 255.0f), 0, 255); // Sqrt on length to allocate more precision near 0 DestCoefficients.SkyOcclusion[3] = (uint8)FMath::Clamp<int32>(FMath::RoundToInt(FMath::Sqrt(BentNormalLength) * 255.0f), 0, 255); // Sqrt to allocate more precision near 0 DestCoefficients.AOMaterialMask = (uint8)FMath::Clamp<int32>(FMath::RoundToInt(FMath::Sqrt(SourceSample.AOMaterialMask) * 255.0f), 0, 255); { float L, U, V, W; GetLUVW(SourceSample.Coefficients[0], L, U, V, W); // LogLUVW encode color float LogL = FMath::Log2(L + LogBlackPoint); U = U * CoefficientMultiply[0][0] + CoefficientAdd[0][0]; V = V * CoefficientMultiply[0][1] + CoefficientAdd[0][1]; W = W * CoefficientMultiply[0][2] + CoefficientAdd[0][2]; LogL = LogL * CoefficientMultiply[0][3] + CoefficientAdd[0][3]; float Residual = LogL * 255.0f - FMath::RoundToFloat(LogL * 255.0f) + 0.5f; // U, V, W, LogL // UVW stored in gamma space DestCoefficients.Coefficients[0][0] = (uint8)FMath::Clamp<int32>(FMath::RoundToInt(FMath::Sqrt(U) * 255.0f), 0, 255); DestCoefficients.Coefficients[0][1] = (uint8)FMath::Clamp<int32>(FMath::RoundToInt(FMath::Sqrt(V) * 255.0f), 0, 255); DestCoefficients.Coefficients[0][2] = (uint8)FMath::Clamp<int32>(FMath::RoundToInt(FMath::Sqrt(W) * 255.0f), 0, 255); DestCoefficients.Coefficients[0][3] = (uint8)FMath::Clamp<int32>(FMath::RoundToInt(LogL * 255.0f), 0, 255); float Dx = SourceSample.Coefficients[1][0] * CoefficientMultiply[1][0] + CoefficientAdd[1][0]; float Dy = SourceSample.Coefficients[1][1] * CoefficientMultiply[1][1] + CoefficientAdd[1][1]; float Dz = SourceSample.Coefficients[1][2] * CoefficientMultiply[1][2] + CoefficientAdd[1][2]; // Dx, Dy, Dz, Residual DestCoefficients.Coefficients[1][0] = (uint8)FMath::Clamp<int32>(FMath::RoundToInt(Dx * 255.0f), 0, 255); DestCoefficients.Coefficients[1][1] = (uint8)FMath::Clamp<int32>(FMath::RoundToInt(Dy * 255.0f), 0, 255); DestCoefficients.Coefficients[1][2] = (uint8)FMath::Clamp<int32>(FMath::RoundToInt(Dz * 255.0f), 0, 255); DestCoefficients.Coefficients[1][3] = (uint8)FMath::Clamp<int32>(FMath::RoundToInt(Residual * 255.0f), 0, 255); } { float L, U, V, W; GetLUVW(SourceSample.Coefficients[2], L, U, V, W); // LogRGB encode color float LogL = FMath::Log2(L + SimpleLogBlackPoint) / SimpleLogScale + 0.5f; float LogR = LogL * U * CoefficientMultiply[2][0] + CoefficientAdd[2][0]; float LogG = LogL * V * CoefficientMultiply[2][1] + CoefficientAdd[2][1]; float LogB = LogL * W * CoefficientMultiply[2][2] + CoefficientAdd[2][2]; // LogR, LogG, LogB DestCoefficients.Coefficients[2][0] = (uint8)FMath::Clamp<int32>(FMath::RoundToInt(LogR * 255.0f), 0, 255); DestCoefficients.Coefficients[2][1] = (uint8)FMath::Clamp<int32>(FMath::RoundToInt(LogG * 255.0f), 0, 255); DestCoefficients.Coefficients[2][2] = (uint8)FMath::Clamp<int32>(FMath::RoundToInt(LogB * 255.0f), 0, 255); DestCoefficients.Coefficients[2][3] = 255; float Dx = SourceSample.Coefficients[3][0] * CoefficientMultiply[3][0] + CoefficientAdd[3][0]; float Dy = SourceSample.Coefficients[3][1] * CoefficientMultiply[3][1] + CoefficientAdd[3][1]; float Dz = SourceSample.Coefficients[3][2] * CoefficientMultiply[3][2] + CoefficientAdd[3][2]; // Dx, Dy, Dz DestCoefficients.Coefficients[3][0] = (uint8)FMath::Clamp<int32>(FMath::RoundToInt(Dx * 255.0f), 0, 255); DestCoefficients.Coefficients[3][1] = (uint8)FMath::Clamp<int32>(FMath::RoundToInt(Dy * 255.0f), 0, 255); DestCoefficients.Coefficients[3][2] = (uint8)FMath::Clamp<int32>(FMath::RoundToInt(Dz * 255.0f), 0, 255); DestCoefficients.Coefficients[3][3] = 255; } } })
```

<a id="sym-245667"></a>

## QuantizeLightSamples::__anon4e5d8e390102

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapEncoding.cpp, строка 54 · function

```
QuantizeLightSamples::__anon4e5d8e390102(int32 TaskIndex)
```

Лямбда AST · строки 54–139

```
53 Захват лямбды — [&]
55 Записывает в float (&MinCoefficient)[NUM_STORED_LIGHTMAP_COEF][4] значение TaskStorage[TaskIndex].MinCoefficient
56 Записывает в float (&MaxCoefficient)[NUM_STORED_LIGHTMAP_COEF][4] значение TaskStorage[TaskIndex].MaxCoefficient
58 Цикл — for (int32 CoefficientIndex = 0; CoefficientIndex < NUM_STORED_LIGHTMAP_COEF; CoefficientIndex += 2)
60   Цикл — for (int32 ColorIndex = 0; ColorIndex < 4; ColorIndex++)
63     Записывает в MinCoefficient[CoefficientIndex][ColorIndex] значение 10000.0f
64     Записывает в MaxCoefficient[CoefficientIndex][ColorIndex] значение -10000.0f
67     Записывает в MinCoefficient[CoefficientIndex + 1][ColorIndex] значение 10000.0f
68     Записывает в MaxCoefficient[CoefficientIndex + 1][ColorIndex] значение -10000.0f
73 Цикл — for (int32 SampleIndex = TaskIndex * NumSamplesPerTask; SampleIndex < (TaskIndex + 1) * NumSamplesPerTask && SampleIndex < InLightSamples.Num(); SampleIndex++)
75   Объявляет — const FLightSampleData& SourceSample = InLightSamples[SampleIndex];
77   Если (SourceSample.bIsMapped)
81     Объявляет — float L, U, V, W;
82     Вызывает GetLUVW(SourceSample.Coefficients[0], L, U, V, W)
84     Объявляет — float LogL = FMath::Log2(L + LogBlackPoint);
86     Записывает в MinCoefficient[0][0] значение FMath::Min(MinCoefficient[0][0], U)
87     Записывает в MaxCoefficient[0][0] значение FMath::Max(MaxCoefficient[0][0], U)
89     Записывает в MinCoefficient[0][1] значение FMath::Min(MinCoefficient[0][1], V)
90     Записывает в MaxCoefficient[0][1] значение FMath::Max(MaxCoefficient[0][1], V)
92     Записывает в MinCoefficient[0][2] значение FMath::Min(MinCoefficient[0][2], W)
93     Записывает в MaxCoefficient[0][2] значение FMath::Max(MaxCoefficient[0][2], W)
95     Записывает в MinCoefficient[0][3] значение FMath::Min(MinCoefficient[0][3], LogL)
96     Записывает в MaxCoefficient[0][3] значение FMath::Max(MaxCoefficient[0][3], LogL)
99     Объявляет — float DampenDirectionality = FMath::Clamp(L * 100, 0.0f, 1.0f);
101     Цикл — for (int32 ColorIndex = 0; ColorIndex < 3; ColorIndex++)
103       Записывает в MinCoefficient[1][ColorIndex] значение FMath::Min(MinCoefficient[1][ColorIndex], DampenDirectionality * SourceSample.Coefficients[1][ColorIndex])
104       Записывает в MaxCoefficient[1][ColorIndex] значение FMath::Max(MaxCoefficient[1][ColorIndex], DampenDirectionality * SourceSample.Coefficients[1][ColorIndex])
110     Объявляет — float L, U, V, W;
111     Вызывает GetLUVW(SourceSample.Coefficients[2], L, U, V, W)
113     Объявляет — float LogL = FMath::Log2(L + SimpleLogBlackPoint) / SimpleLogScale + 0.5f;
115     Объявляет — float LogR = LogL * U;
116     Объявляет — float LogG = LogL * V;
117     Объявляет — float LogB = LogL * W;
119     Записывает в MinCoefficient[2][0] значение FMath::Min(MinCoefficient[2][0], LogR)
120     Записывает в MaxCoefficient[2][0] значение FMath::Max(MaxCoefficient[2][0], LogR)
122     Записывает в MinCoefficient[2][1] значение FMath::Min(MinCoefficient[2][1], LogG)
123     Записывает в MaxCoefficient[2][1] значение FMath::Max(MaxCoefficient[2][1], LogG)
125     Записывает в MinCoefficient[2][2] значение FMath::Min(MinCoefficient[2][2], LogB)
126     Записывает в MaxCoefficient[2][2] значение FMath::Max(MaxCoefficient[2][2], LogB)
129     Объявляет — float DampenDirectionality = FMath::Clamp(L * 100, 0.0f, 1.0f);
131     Цикл — for (int32 ColorIndex = 0; ColorIndex < 3; ColorIndex++)
133       Записывает в MinCoefficient[3][ColorIndex] значение FMath::Min(MinCoefficient[3][ColorIndex], DampenDirectionality * SourceSample.Coefficients[3][ColorIndex])
134       Записывает в MaxCoefficient[3][ColorIndex] значение FMath::Max(MaxCoefficient[3][ColorIndex], DampenDirectionality * SourceSample.Coefficients[3][ColorIndex])
```

<a id="sym-245668"></a>

## QuantizeLightSamples::__anon4e5d8e390202

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapEncoding.cpp, строка 227 · function

```
QuantizeLightSamples::__anon4e5d8e390202(int32 TaskIndex)
```

Лямбда AST · строки 227–309

```
226 Захват лямбды — [&]
229 Цикл — for (int32 SampleIndex = TaskIndex * NumSamplesPerTask; SampleIndex < (TaskIndex + 1) * NumSamplesPerTask && SampleIndex < InLightSamples.Num(); SampleIndex++)
231   Объявляет — const FLightSampleData& SourceSample = InLightSamples[SampleIndex];
232   Объявляет — FLightMapCoefficients& DestCoefficients = OutLightSamples[SampleIndex];
234   Записывает в DestCoefficients.Coverage значение SourceSample.bIsMapped ? 255 : 0
236   Объявляет — const FVector BentNormal(SourceSample.SkyOcclusion[0], SourceSample.SkyOcclusion[1], SourceSample.SkyOcclusion[2]);
237   Объявляет — const float BentNormalLength = BentNormal.Size();
238   Объявляет — const FVector NormalizedBentNormal = BentNormal.GetSafeNormal() * FVector(.5f) + FVector(.5f);
240   Записывает в DestCoefficients.SkyOcclusion[0] значение (uint8)FMath::Clamp<int32>(FMath::RoundToInt(NormalizedBentNormal[0] * 255.0f), 0, 255)
241   Записывает в DestCoefficients.SkyOcclusion[1] значение (uint8)FMath::Clamp<int32>(FMath::RoundToInt(NormalizedBentNormal[1] * 255.0f), 0, 255)
242   Записывает в DestCoefficients.SkyOcclusion[2] значение (uint8)FMath::Clamp<int32>(FMath::RoundToInt(NormalizedBentNormal[2] * 255.0f), 0, 255)
244   Записывает в DestCoefficients.SkyOcclusion[3] значение (uint8)FMath::Clamp<int32>(FMath::RoundToInt(FMath::Sqrt(BentNormalLength) * 255.0f), 0, 255)
247   Записывает в DestCoefficients.AOMaterialMask значение (uint8)FMath::Clamp<int32>(FMath::RoundToInt(FMath::Sqrt(SourceSample.AOMaterialMask) * 255.0f), 0, 255)
250   Объявляет — float L, U, V, W;
251   Вызывает GetLUVW(SourceSample.Coefficients[0], L, U, V, W)
254   Объявляет — float LogL = FMath::Log2(L + LogBlackPoint);
256   Записывает в U значение U * CoefficientMultiply[0][0] + CoefficientAdd[0][0]
257   Записывает в V значение V * CoefficientMultiply[0][1] + CoefficientAdd[0][1]
258   Записывает в W значение W * CoefficientMultiply[0][2] + CoefficientAdd[0][2]
259   Записывает в LogL значение LogL * CoefficientMultiply[0][3] + CoefficientAdd[0][3]
261   Объявляет — float Residual = LogL * 255.0f - FMath::RoundToFloat(LogL * 255.0f) + 0.5f;
265   Записывает в DestCoefficients.Coefficients[0][0] значение (uint8)FMath::Clamp<int32>(FMath::RoundToInt(FMath::Sqrt(U) * 255.0f), 0, 255)
266   Записывает в DestCoefficients.Coefficients[0][1] значение (uint8)FMath::Clamp<int32>(FMath::RoundToInt(FMath::Sqrt(V) * 255.0f), 0, 255)
267   Записывает в DestCoefficients.Coefficients[0][2] значение (uint8)FMath::Clamp<int32>(FMath::RoundToInt(FMath::Sqrt(W) * 255.0f), 0, 255)
268   Записывает в DestCoefficients.Coefficients[0][3] значение (uint8)FMath::Clamp<int32>(FMath::RoundToInt(LogL * 255.0f), 0, 255)
270   Объявляет — float Dx = SourceSample.Coefficients[1][0] * CoefficientMultiply[1][0] + CoefficientAdd[1][0];
271   Объявляет — float Dy = SourceSample.Coefficients[1][1] * CoefficientMultiply[1][1] + CoefficientAdd[1][1];
272   Объявляет — float Dz = SourceSample.Coefficients[1][2] * CoefficientMultiply[1][2] + CoefficientAdd[1][2];
275   Записывает в DestCoefficients.Coefficients[1][0] значение (uint8)FMath::Clamp<int32>(FMath::RoundToInt(Dx * 255.0f), 0, 255)
276   Записывает в DestCoefficients.Coefficients[1][1] значение (uint8)FMath::Clamp<int32>(FMath::RoundToInt(Dy * 255.0f), 0, 255)
277   Записывает в DestCoefficients.Coefficients[1][2] значение (uint8)FMath::Clamp<int32>(FMath::RoundToInt(Dz * 255.0f), 0, 255)
278   Записывает в DestCoefficients.Coefficients[1][3] значение (uint8)FMath::Clamp<int32>(FMath::RoundToInt(Residual * 255.0f), 0, 255)
282   Объявляет — float L, U, V, W;
283   Вызывает GetLUVW(SourceSample.Coefficients[2], L, U, V, W)
286   Объявляет — float LogL = FMath::Log2(L + SimpleLogBlackPoint) / SimpleLogScale + 0.5f;
288   Объявляет — float LogR = LogL * U * CoefficientMultiply[2][0] + CoefficientAdd[2][0];
289   Объявляет — float LogG = LogL * V * CoefficientMultiply[2][1] + CoefficientAdd[2][1];
290   Объявляет — float LogB = LogL * W * CoefficientMultiply[2][2] + CoefficientAdd[2][2];
293   Записывает в DestCoefficients.Coefficients[2][0] значение (uint8)FMath::Clamp<int32>(FMath::RoundToInt(LogR * 255.0f), 0, 255)
294   Записывает в DestCoefficients.Coefficients[2][1] значение (uint8)FMath::Clamp<int32>(FMath::RoundToInt(LogG * 255.0f), 0, 255)
295   Записывает в DestCoefficients.Coefficients[2][2] значение (uint8)FMath::Clamp<int32>(FMath::RoundToInt(LogB * 255.0f), 0, 255)
296   Записывает в DestCoefficients.Coefficients[2][3] значение 255
298   Объявляет — float Dx = SourceSample.Coefficients[3][0] * CoefficientMultiply[3][0] + CoefficientAdd[3][0];
299   Объявляет — float Dy = SourceSample.Coefficients[3][1] * CoefficientMultiply[3][1] + CoefficientAdd[3][1];
300   Объявляет — float Dz = SourceSample.Coefficients[3][2] * CoefficientMultiply[3][2] + CoefficientAdd[3][2];
303   Записывает в DestCoefficients.Coefficients[3][0] значение (uint8)FMath::Clamp<int32>(FMath::RoundToInt(Dx * 255.0f), 0, 255)
304   Записывает в DestCoefficients.Coefficients[3][1] значение (uint8)FMath::Clamp<int32>(FMath::RoundToInt(Dy * 255.0f), 0, 255)
305   Записывает в DestCoefficients.Coefficients[3][2] значение (uint8)FMath::Clamp<int32>(FMath::RoundToInt(Dz * 255.0f), 0, 255)
306   Записывает в DestCoefficients.Coefficients[3][3] значение 255
```

<a id="sym-245669"></a>

## ConvertToLightSample

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapEncoding.cpp, строка 312 · function

```
FLightSampleData ConvertToLightSample(FLinearColor IncidentLighting,FLinearColor LuminanceSH)
```

AST · строки 312–349

```
314 Объявляет — FLightSampleData Sample;
316 Записывает в Sample.bIsMapped значение IncidentLighting.A >= 0.0f
318 Объявляет — float DirLuma[4];
319 Записывает в DirLuma[0] значение LuminanceSH.A / 0.282095f
320 Записывает в DirLuma[1] значение LuminanceSH.R
321 Записывает в DirLuma[2] значение LuminanceSH.G
322 Записывает в DirLuma[3] значение LuminanceSH.B
324 Объявляет — float DirScale = 1.0f / FMath::Max(0.0001f, DirLuma[0]);
325 Объявляет — float ColorScale = DirLuma[0];
328 Записывает в Sample.Coefficients[0][0] значение ColorScale * IncidentLighting.R * IncidentLighting.R
329 Записывает в Sample.Coefficients[0][1] значение ColorScale * IncidentLighting.G * IncidentLighting.G
330 Записывает в Sample.Coefficients[0][2] значение ColorScale * IncidentLighting.B * IncidentLighting.B
332 Записывает в Sample.Coefficients[1][0] значение DirLuma[1] * DirScale
333 Записывает в Sample.Coefficients[1][1] значение DirLuma[2] * DirScale
334 Записывает в Sample.Coefficients[1][2] значение DirLuma[3] * DirScale
339 Записывает в Sample.Coefficients[2][0] значение ColorScale * IncidentLighting.R * IncidentLighting.R
340 Записывает в Sample.Coefficients[2][1] значение ColorScale * IncidentLighting.G * IncidentLighting.G
341 Записывает в Sample.Coefficients[2][2] значение ColorScale * IncidentLighting.B * IncidentLighting.B
343 Записывает в Sample.Coefficients[3][0] значение DirLuma[1] * DirScale
344 Записывает в Sample.Coefficients[3][1] значение DirLuma[2] * DirScale
345 Записывает в Sample.Coefficients[3][2] значение DirLuma[3] * DirScale
348 Возвращает Sample
```

<a id="sym-245670"></a>

## ConvertToShadowSample

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapEncoding.cpp, строка 351 · function

```
FQuantizedSignedDistanceFieldShadowSample ConvertToShadowSample(FLinearColor ShadowMask,int32 ChannelIndex)
```

AST · строки 351–359

```
353 Объявляет — FQuantizedSignedDistanceFieldShadowSample Sample;
355 Записывает в Sample.Distance значение FVector4f(ShadowMask)[ChannelIndex] * 255.0f
356 Записывает в Sample.Coverage значение FVector4f(ShadowMask)[ChannelIndex] >= 0.0f ? 255 : 0
357 Записывает в Sample.PenumbraSize значение 0
358 Возвращает Sample
```

<a id="sym-245671"></a>

## FLightSampleData::FLightSampleData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapEncoding.h, строка 14 · function

```
FLightSampleData::FLightSampleData()
```

AST · строки 14–22

```
16 Записывает в bIsMapped значение false
17 Вызывает FMemory::Memzero(Coefficients, sizeof(Coefficients))
18 Записывает в SkyOcclusion[0] значение 0
19 Записывает в SkyOcclusion[1] значение 0
20 Записывает в SkyOcclusion[2] значение 0
21 Записывает в AOMaterialMask значение 0
```

<a id="sym-245672"></a>

## FLightSampleData::GetColor

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapEncoding.h, строка 43 · function

```
FColor FLightSampleData::GetColor(int32 Component) const
```

AST · строки 43–50

```
45 Возвращает FColor( (uint8)FMath::Clamp<int32>(Coefficients[Component][0] * 255, 0, 255), (uint8)FMath::Clamp<int32>(Coefficients[Component][1] * 255, 0, 255), (uint8)FMath::Clamp<int32>(Coefficients[Component][2] * 255, 0, 255), 0)
```

<a id="sym-245673"></a>

## ConvertToLightSample

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapEncoding.h, строка 53 · prototype

```
FLightSampleData ConvertToLightSample(FLinearColor IncidentLighting,FLinearColor LuminanceSH)
```

[Разбор связанной реализации](symbols-0246.md#sym-245669)

<a id="sym-245674"></a>

## QuantizeLightSamples

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapEncoding.h, строка 55 · prototype

```
void QuantizeLightSamples(TArray<FLightSampleData> InLightSamples,TArray<FLightMapCoefficients> & OutLightSamples,float OutMultiply[NUM_STORED_LIGHTMAP_COEF][4],float OutAdd[NUM_STORED_LIGHTMAP_COEF][4])
```

[Разбор связанной реализации](symbols-0246.md#sym-245666)

<a id="sym-245675"></a>

## ConvertToShadowSample

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapEncoding.h, строка 61 · prototype

```
FQuantizedSignedDistanceFieldShadowSample ConvertToShadowSample(FLinearColor ShadowMask,int32 ChannelIndex)
```

[Разбор связанной реализации](symbols-0246.md#sym-245670)

<a id="sym-245676"></a>

## FLightmapElementData::FLightmapElementData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapGBuffer.h, строка 31 · function

```
FLightmapElementData::FLightmapElementData(const FLightCacheInterface * LCI)
```

AST · строки 31–31

```
31 Инициализирует — : LCI(LCI)
31 Пустое тело функции.
```

<a id="sym-245677"></a>

## FLightmapGBufferVS::DECLARE_SHADER_TYPE

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapGBuffer.h, строка 36 · prototype

```
FLightmapGBufferVS::DECLARE_SHADER_TYPE(FLightmapGBufferVS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-245678"></a>

## FLightmapGBufferVS::LAYOUT_FIELD

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapGBuffer.h, строка 38 · prototype

```
FLightmapGBufferVS::LAYOUT_FIELD(FShaderParameter,VirtualTexturePhysicalTileCoordinateScaleAndBias)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-245679"></a>

## FLightmapGBufferVS::FLightmapGBufferVS

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapGBuffer.h, строка 44 · function

```
FLightmapGBufferVS::FLightmapGBufferVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 44–50

```
45 Инициализирует — : FMeshMaterialShader(Initializer)
47 Вызывает PrecomputedLightingBufferParameter.Bind(Initializer.ParameterMap, TEXT("PrecomputedLightingBuffer"))
48 Вызывает VirtualTexturePhysicalTileCoordinateScaleAndBias.Bind(Initializer.ParameterMap, TEXT("VirtualTexturePhysicalTileCoordinateScaleAndBias"))
49 Вызывает RenderPassIndex.Bind(Initializer.ParameterMap, TEXT("RenderPassIndex"))
```

<a id="sym-245680"></a>

## FLightmapGBufferVS::FLightmapGBufferVS

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapGBuffer.h, строка 52 · prototype

```
FLightmapGBufferVS::FLightmapGBufferVS()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-245681"></a>

## FLightmapGBufferVS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapGBuffer.h, строка 54 · function

```
void FLightmapGBufferVS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 54–61

```
56 Вызывает FMeshMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
57 Вызывает OutEnvironment.SetDefine(TEXT("RANDOM_SAMPLER"), (int)2)
58 Вызывает OutEnvironment.SetDefine(TEXT("NEEDS_LIGHTMAP_COORDINATE"), 1)
59 Вызывает OutEnvironment.SetDefine(TEXT("SCENE_TEXTURES_DISABLED"), 1)
60 Вызывает OutEnvironment.SetDefine(TEXT("GPreviewLightmapPhysicalTileSize"), GPreviewLightmapPhysicalTileSize)
```

<a id="sym-245682"></a>

## FLightmapGBufferVS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapGBuffer.h, строка 63 · function

```
bool FLightmapGBufferVS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 63–79

```
65 Объявляет — const bool bAllowStaticLighting = IsStaticLightingAllowed();
67 Если (EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) && bAllowStaticLighting && Parameters.VertexFactoryType->SupportsStaticLighting() && Parameters.MaterialParameters.bIsSpecialEngineMaterial)
73   Возвращает true
75 Иначе
77   Возвращает false
```

<a id="sym-245683"></a>

## FLightmapGBufferVS::GetShaderBindings

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapGBuffer.h, строка 82 · function

```
void FLightmapGBufferVS::GetShaderBindings(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,const FLightmapElementData & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings) const
```

AST · строки 82–107

```
91 Вызывает FMeshMaterialShader::GetShaderBindings(Scene, FeatureLevel, PrimitiveSceneProxy, MaterialRenderProxy, Material, ShaderElementData, ShaderBindings)
93 Если (PrecomputedLightingBufferParameter.IsBound())
95   Если (!ShaderElementData.LCI || !ShaderElementData.LCI->GetPrecomputedLightingBuffer())
97     Вызывает ShaderBindings.Add(PrecomputedLightingBufferParameter, GEmptyPrecomputedLightingUniformBuffer.GetUniformBufferRHI())
99   Иначе
101     Вызывает ShaderBindings.Add(PrecomputedLightingBufferParameter, ShaderElementData.LCI->GetPrecomputedLightingBuffer())
105 Вызывает ShaderBindings.Add(VirtualTexturePhysicalTileCoordinateScaleAndBias, ShaderElementData.VirtualTexturePhysicalTileCoordinateScaleAndBias)
106 Вызывает ShaderBindings.Add(RenderPassIndex, ShaderElementData.RenderPassIndex)
```

<a id="sym-245684"></a>

## FLightmapGBufferPS::DECLARE_SHADER_TYPE

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapGBuffer.h, строка 112 · prototype

```
FLightmapGBufferPS::DECLARE_SHADER_TYPE(FLightmapGBufferPS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-245685"></a>

## FLightmapGBufferPS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapGBuffer.h, строка 117 · function

```
bool FLightmapGBufferPS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 117–133

```
119 Объявляет — const bool bAllowStaticLighting = IsStaticLightingAllowed();
121 Если (EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) && bAllowStaticLighting && Parameters.VertexFactoryType->SupportsStaticLighting() && Parameters.MaterialParameters.bIsSpecialEngineMaterial)
127   Возвращает true
129 Иначе
131   Возвращает false
```

<a id="sym-245686"></a>

## FLightmapGBufferPS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapGBuffer.h, строка 135 · function

```
void FLightmapGBufferPS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 135–142

```
137 Вызывает FMeshMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
138 Вызывает OutEnvironment.SetRenderTargetOutputFormat(0, PF_A32B32G32R32F)
139 Вызывает OutEnvironment.SetDefine(TEXT("NEEDS_LIGHTMAP_COORDINATE"), 1)
140 Вызывает OutEnvironment.SetDefine(TEXT("SCENE_TEXTURES_DISABLED"), 1)
141 Вызывает OutEnvironment.SetDefine(TEXT("GPreviewLightmapPhysicalTileSize"), GPreviewLightmapPhysicalTileSize)
```

<a id="sym-245687"></a>

## FLightmapGBufferPS::FLightmapGBufferPS

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapGBuffer.h, строка 144 · prototype

```
FLightmapGBufferPS::FLightmapGBufferPS()
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-245688"></a>

## FLightmapGBufferPS::FLightmapGBufferPS

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapGBuffer.h, строка 146 · function

```
FLightmapGBufferPS::FLightmapGBufferPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 146–151

```
147 Инициализирует — : FMeshMaterialShader(Initializer)
149 Вызывает ScratchTilePoolOffset.Bind(Initializer.ParameterMap, TEXT("ScratchTilePoolOffset"))
150 Вызывает bMaterialTwoSided.Bind(Initializer.ParameterMap, TEXT("bMaterialTwoSided"))
```

<a id="sym-245689"></a>

## FLightmapGBufferPS::GetShaderBindings

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapGBuffer.h, строка 153 · function

```
void FLightmapGBufferPS::GetShaderBindings(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,const FLightmapElementData & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings) const
```

AST · строки 153–165

```
162 Вызывает FMeshMaterialShader::GetShaderBindings(Scene, FeatureLevel, PrimitiveSceneProxy, MaterialRenderProxy, Material, ShaderElementData, ShaderBindings)
163 Вызывает ShaderBindings.Add(ScratchTilePoolOffset, ShaderElementData.ScratchTilePoolOffset)
164 Вызывает ShaderBindings.Add(bMaterialTwoSided, ShaderElementData.bMaterialTwoSided)
```

<a id="sym-245690"></a>

## FLightmapGBufferMeshProcessor::FLightmapGBufferMeshProcessor

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapGBuffer.h, строка 171 · function

```
FLightmapGBufferMeshProcessor::FLightmapGBufferMeshProcessor(const FScene * InScene,const FSceneView * InView,FMeshPassDrawListContext * InDrawListContext,FVector4f VirtualTexturePhysicalTileCoordinateScaleAndBias,int32 RenderPassIndex,FIntPoint ScratchTilePoolOffset)
```

AST · строки 171–186

```
179 Инициализирует — : FMeshPassProcessor(TEXT("LightmapGBuffer"), InScene, InView->GetFeatureLevel(), InView, InDrawListContext) , VirtualTexturePhysicalTileCoordinateScaleAndBias(VirtualTexturePhysicalTileCoordinateScaleAndBias) , RenderPassIndex(RenderPassIndex) , ScratchTilePoolOffset(ScratchTilePoolOffset)
184 Вызывает DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_Always>::GetRHI())
185 Вызывает DrawRenderState.SetBlendState(TStaticBlendState<>::GetRHI())
```

<a id="sym-245691"></a>

## FLightmapGBufferMeshProcessor::AddMeshBatch

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapGBuffer.h, строка 188 · function

```
void FLightmapGBufferMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId=-1)
```

AST · строки 188–203

```
190 Если (MeshBatch.bUseForMaterial)
192   Объявляет — bool bMaterialTwoSided = false;
193   Если (MeshBatch.MaterialRenderProxy && MeshBatch.MaterialRenderProxy->GetMaterialNoFallback(FeatureLevel))
195     Записывает в bMaterialTwoSided значение MeshBatch.MaterialRenderProxy->GetMaterialNoFallback(FeatureLevel)->IsTwoSided()
198   Объявляет — const FMaterialRenderProxy& DefaultProxy = *UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy();
199   Объявляет — const FMaterial& DefaultMaterial = *DefaultProxy.GetMaterialNoFallback(FeatureLevel);
201   Вызывает Process(MeshBatch, BatchElementMask, StaticMeshId, bMaterialTwoSided, PrimitiveSceneProxy, DefaultProxy, DefaultMaterial)
```

<a id="sym-245692"></a>

## FLightmapGBufferMeshProcessor::Process

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapGBuffer.h, строка 206 · function

```
bool FLightmapGBufferMeshProcessor::Process(const FMeshBatch & MeshBatch,uint64 BatchElementMask,int32 StaticMeshId,bool bMaterialTwoSided,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource)
```

AST · строки 206–259

```
215 Объявляет — const FVertexFactory* VertexFactory = MeshBatch.VertexFactory;
217 Объявляет — FMaterialShaderTypes ShaderTypes;
218 Вызывает ShaderTypes.AddShaderType<FLightmapGBufferVS>()
219 Вызывает ShaderTypes.AddShaderType<FLightmapGBufferPS>()
221 Объявляет — FMaterialShaders MaterialShaders;
222 Вызывает verify(MaterialResource.TryGetShaders(ShaderTypes, MeshBatch.VertexFactory->GetType(), MaterialShaders))
224 Объявляет — TMeshProcessorShaders< FLightmapGBufferVS, FLightmapGBufferPS> Shaders;
228 Вызывает MaterialShaders.TryGetVertexShader(Shaders.VertexShader)
229 Вызывает MaterialShaders.TryGetPixelShader(Shaders.PixelShader)
231 Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(MeshBatch);
232 Объявляет — ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(MaterialResource, OverrideSettings);
233 Объявляет — ERasterizerCullMode MeshCullMode = CM_None;
235 Объявляет — FLightmapElementData ShaderElementData(MeshBatch.LCI);
236 Вызывает ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, false)
237 Записывает в ShaderElementData.VirtualTexturePhysicalTileCoordinateScaleAndBias значение VirtualTexturePhysicalTileCoordinateScaleAndBias
238 Записывает в ShaderElementData.RenderPassIndex значение RenderPassIndex
239 Записывает в ShaderElementData.ScratchTilePoolOffset значение ScratchTilePoolOffset
240 Записывает в ShaderElementData.bMaterialTwoSided значение bMaterialTwoSided
242 Объявляет — FMeshDrawCommandSortKey SortKey {};
244 Вызывает BuildMeshDrawCommands( MeshBatch, BatchElementMask, PrimitiveSceneProxy, MaterialRenderProxy, MaterialResource, DrawRenderState, Shaders, MeshFillMode, MeshCullMode, SortKey, EMeshPassFeatures::Default, ShaderElementData)
258 Возвращает true
```

<a id="sym-245693"></a>

## GPULightmass::FLightmapPreviewVirtualTexture::FLightmapPreviewVirtualTexture

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapPreviewVirtualTexture.cpp, строка 14 · function

```
GPULightmass::FLightmapPreviewVirtualTexture::FLightmapPreviewVirtualTexture(FLightmapRenderStateRef LightmapRenderState,FLightmapRenderer * Renderer)
```

AST · строки 14–63

```
15 Инициализирует — : LightmapRenderState(LightmapRenderState) , LightmapRenderer(Renderer)
18 Объявляет — FIntPoint SizeInTiles = LightmapRenderState->GetPaddedSizeInTiles();
20 Объявляет — FVTProducerDescription ProducerDesc;
23 Записывает в ProducerDesc.bPersistentHighestMip значение false
24 Записывает в ProducerDesc.bContinuousUpdate значение true
25 Записывает в ProducerDesc.Dimensions значение 2
26 Записывает в ProducerDesc.TileSize значение GPreviewLightmapVirtualTileSize
27 Записывает в ProducerDesc.TileBorderSize значение GPreviewLightmapTileBorderSize
28 Записывает в ProducerDesc.BlockWidthInTiles значение SizeInTiles.X
29 Записывает в ProducerDesc.BlockHeightInTiles значение SizeInTiles.Y
30 Записывает в ProducerDesc.DepthInTiles значение 1
31 Записывает в ProducerDesc.NumTextureLayers значение 4
32 Записывает в ProducerDesc.NumPhysicalGroups значение 4
33 Записывает в ProducerDesc.LayerFormat[0] значение EPixelFormat::PF_A32B32G32R32F
34 Записывает в ProducerDesc.LayerFormat[1] значение EPixelFormat::PF_A32B32G32R32F
35 Записывает в ProducerDesc.LayerFormat[2] значение EPixelFormat::PF_A32B32G32R32F
36 Записывает в ProducerDesc.LayerFormat[3] значение EPixelFormat::PF_A32B32G32R32F
37 Записывает в ProducerDesc.PhysicalGroupIndex[0] значение 0
38 Записывает в ProducerDesc.PhysicalGroupIndex[1] значение 1
39 Записывает в ProducerDesc.PhysicalGroupIndex[2] значение 2
40 Записывает в ProducerDesc.PhysicalGroupIndex[3] значение 3
41 Записывает в ProducerDesc.MaxLevel значение FMath::Min((int32)FMath::CeilLogTwo((uint32)FMath::Min(SizeInTiles.X, SizeInTiles.Y)), GPreviewLightmapMipmapMaxLevel)
43 Записывает в ProducerHandle значение GetRendererModule().RegisterVirtualTextureProducer(ProducerDesc, this)
47 Объявляет — FAllocatedVTDescription Desc;
49 Записывает в Desc.Dimensions значение ProducerDesc.Dimensions
50 Записывает в Desc.TileSize значение ProducerDesc.TileSize
51 Записывает в Desc.TileBorderSize значение ProducerDesc.TileBorderSize
52 Записывает в Desc.NumTextureLayers значение ProducerDesc.NumTextureLayers
54 Цикл — for (uint32 LayerIndex = 0u; LayerIndex < Desc.NumTextureLayers; ++LayerIndex)
56   Записывает в Desc.ProducerHandle[LayerIndex] значение ProducerHandle
57   Записывает в Desc.ProducerLayerIndex[LayerIndex] значение LayerIndex
60 Записывает в AllocatedVT значение GetRendererModule().AllocateVirtualTexture(Desc)
61 Вызывает ensure(AllocatedVT->GetVirtualAddress() != ~0u)
```

<a id="sym-245694"></a>

## GPULightmass::FLightmapPreviewVirtualTexture::RequestPageData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapPreviewVirtualTexture.cpp, строка 65 · function

```
FVTRequestPageResult GPULightmass::FLightmapPreviewVirtualTexture::RequestPageData(FRHICommandListBase & RHICmdList,const FVirtualTextureProducerHandle & InProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,EVTRequestPagePriority Priority)
```

Возвращает результат FVTRequestPageResult с аргументами EVTRequestPageStatus::Available, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–74

```
73 Возвращает FVTRequestPageResult(EVTRequestPageStatus::Available, 0)
```

<a id="sym-245695"></a>

## GPULightmass::FLightmapPreviewVirtualTexture::ProducePageData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapPreviewVirtualTexture.cpp, строка 76 · function

```
IVirtualTextureFinalizer * GPULightmass::FLightmapPreviewVirtualTexture::ProducePageData(FRHICommandListBase & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,EVTProducePageFlags Flags,const FVirtualTextureProducerHandle & InProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,uint64 RequestHandle,const FVTProduceTargetLayer * TargetLayers)
```

AST · строки 76–108

```
87 Вызывает check(vAddress <= MAX_uint32)
89 Объявляет — FLightmapTileRequest TileRequest(LightmapRenderState, FTileVirtualCoordinates((uint32)vAddress, vLevel));
91 Если (!LightmapRenderState->IsTileCoordinatesValid(TileRequest.VirtualCoordinates))
93   Возвращает nullptr
96 Цикл — for (int32 LayerIndex = 0; LayerIndex < 8; LayerIndex++)
98   Если (LayerMask & (1u << LayerIndex))
100     Записывает в TileRequest.OutputPhysicalCoordinates[LayerIndex] значение FIntPoint(TargetLayers[LayerIndex].pPageLocation.X, TargetLayers[LayerIndex].pPageLocation.Y)
101     Записывает в TileRequest.OutputRenderTargets[LayerIndex] значение TargetLayers[LayerIndex].PooledRenderTarget
105 Вызывает LightmapRenderer->AddRequest(TileRequest)
107 Возвращает LightmapRenderer
```

<a id="sym-245696"></a>

## GPULightmass::FLightmapPreviewVirtualTexture::FLightmapPreviewVirtualTexture

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapPreviewVirtualTexture.h, строка 19 · prototype

```
GPULightmass::FLightmapPreviewVirtualTexture::FLightmapPreviewVirtualTexture(FLightmapRenderStateRef LightmapRenderState,FLightmapRenderer * Renderer)
```

[Разбор связанной реализации](symbols-0246.md#sym-245693)

<a id="sym-245697"></a>

## GPULightmass::FLightmapPreviewVirtualTexture::IsPageStreamed

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapPreviewVirtualTexture.h, строка 21 · function

```
bool GPULightmass::FLightmapPreviewVirtualTexture::IsPageStreamed(uint8 vLevel,uint32 vAddress) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–24

```
23 Возвращает false
```

<a id="sym-245698"></a>

## GPULightmass::FLightmapPreviewVirtualTexture::RequestPageData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapPreviewVirtualTexture.h, строка 26 · prototype

```
FVTRequestPageResult GPULightmass::FLightmapPreviewVirtualTexture::RequestPageData(FRHICommandListBase & RHICmdList,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,EVTRequestPagePriority Priority)
```

[Разбор связанной реализации](symbols-0246.md#sym-245694)

<a id="sym-245699"></a>

## GPULightmass::FLightmapPreviewVirtualTexture::ProducePageData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapPreviewVirtualTexture.h, строка 35 · prototype

```
IVirtualTextureFinalizer * GPULightmass::FLightmapPreviewVirtualTexture::ProducePageData(FRHICommandListBase & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,EVTProducePageFlags Flags,const FVirtualTextureProducerHandle & InProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,uint64 RequestHandle,const FVTProduceTargetLayer * TargetLayers)
```

[Разбор связанной реализации](symbols-0246.md#sym-245695)

<a id="sym-245700"></a>

## IsSupportedVertexFactoryType

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRayTracing.cpp, строка 6 · function

```
bool IsSupportedVertexFactoryType(const FVertexFactoryType * VertexFactoryType)
```

Возвращает результат VertexFactoryType->SupportsLightmapBaking без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6–9

```
8 Возвращает VertexFactoryType->SupportsLightmapBaking()
```

<a id="sym-245701"></a>

## FLightmapRayTracingMeshProcessor::FLightmapRayTracingMeshProcessor

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRayTracing.cpp, строка 13 · function

```
FLightmapRayTracingMeshProcessor::FLightmapRayTracingMeshProcessor(FRayTracingMeshCommandContext * InCommandContext)
```

AST · строки 13–16

```
14 Инициализирует — : FRayTracingMeshProcessor(InCommandContext, nullptr, nullptr, ERayTracingType::LightMapTracing)
15 Пустое тело функции.
```

<a id="sym-245702"></a>

## FLightmapRayTracingMeshProcessor::FLightmapRayTracingMeshProcessor

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRayTracing.h, строка 33 · prototype

```
FLightmapRayTracingMeshProcessor::FLightmapRayTracingMeshProcessor(FRayTracingMeshCommandContext * InCommandContext)
```

[Разбор связанной реализации](symbols-0246.md#sym-245701)

<a id="sym-245703"></a>

## FLightmapPathTracingRGS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRayTracing.h, строка 47 · function

```
bool FLightmapPathTracingRGS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 47–57

```
49 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
51 Если (!PermutationVector.Get<FUseIrradianceCaching>())
53   Если (PermutationVector.Get<FUseICBackfaceDetection>())
53     Возвращает false
54   Если (PermutationVector.Get<FUseFirstBounceRayGuiding>())
54     Возвращает false
56 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShouldCompileRayTracingShadersForProject(Parameters.Platform) && IsPCPlatform(Parameters.Platform)
```

<a id="sym-245704"></a>

## FLightmapPathTracingRGS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRayTracing.h, строка 59 · function

```
void FLightmapPathTracingRGS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 59–66

```
61 Вызывает OutEnvironment.SetDefine(TEXT("GPreviewLightmapPhysicalTileSize"), GPreviewLightmapPhysicalTileSize)
62 Вызывает OutEnvironment.SetDefine(TEXT("LIGHTMAP_PATH_TRACING_MAIN_RG"), 1)
63 Вызывает OutEnvironment.SetDefine(TEXT("USE_RECT_LIGHT_TEXTURES"), 1)
64 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
65 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_WarningsAsErrors)
```

<a id="sym-245705"></a>

## FLightmapPathTracingRGS::GetRayTracingPayloadType

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRayTracing.h, строка 68 · function

```
ERayTracingPayloadType FLightmapPathTracingRGS::GetRayTracingPayloadType(const int32 PermutationId)
```

AST · строки 68–71

```
70 Возвращает ERayTracingPayloadType::GPULightmass
```

<a id="sym-245706"></a>

## FVolumetricLightmapPathTracingRGS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRayTracing.h, строка 115 · function

```
bool FVolumetricLightmapPathTracingRGS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 115–118

```
117 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShouldCompileRayTracingShadersForProject(Parameters.Platform) && IsPCPlatform(Parameters.Platform)
```

<a id="sym-245707"></a>

## FVolumetricLightmapPathTracingRGS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRayTracing.h, строка 120 · function

```
void FVolumetricLightmapPathTracingRGS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 120–127

```
122 Вызывает OutEnvironment.SetDefine(TEXT("GPreviewLightmapPhysicalTileSize"), GPreviewLightmapPhysicalTileSize)
123 Вызывает OutEnvironment.SetDefine(TEXT("VOLUMETRIC_LIGHTMAP_PATH_TRACING_MAIN_RG"), 1)
124 Вызывает OutEnvironment.SetDefine(TEXT("USE_RECT_LIGHT_TEXTURES"), 1)
125 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
126 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_WarningsAsErrors)
```

<a id="sym-245708"></a>

## FVolumetricLightmapPathTracingRGS::GetRayTracingPayloadType

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRayTracing.h, строка 129 · function

```
ERayTracingPayloadType FVolumetricLightmapPathTracingRGS::GetRayTracingPayloadType(const int32 PermutationId)
```

AST · строки 129–132

```
131 Возвращает ERayTracingPayloadType::GPULightmass
```

<a id="sym-245709"></a>

## FStationaryLightShadowTracingRGS::SHADER_USE_ROOT_PARAMETER_STRUCT

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRayTracing.h, строка 174 · function

```
FStationaryLightShadowTracingRGS FStationaryLightShadowTracingRGS::SHADER_USE_ROOT_PARAMETER_STRUCT(FStationaryLightShadowTracingRGS,FGlobalShader)
```

Границы Ctags · строки 174–179

```
178 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShouldCompileRayTracingShadersForProject(Parameters.Platform) && IsPCPlatform(Parameters.Platform)
```

<a id="sym-245710"></a>

## FStationaryLightShadowTracingRGS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRayTracing.h, строка 181 · function

```
void FStationaryLightShadowTracingRGS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 181–186

```
183 Вызывает OutEnvironment.SetDefine(TEXT("GPreviewLightmapPhysicalTileSize"), GPreviewLightmapPhysicalTileSize)
184 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
185 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_WarningsAsErrors)
```

<a id="sym-245711"></a>

## FStationaryLightShadowTracingRGS::GetRayTracingPayloadType

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRayTracing.h, строка 188 · function

```
ERayTracingPayloadType FStationaryLightShadowTracingRGS::GetRayTracingPayloadType(const int32 PermutationId)
```

AST · строки 188–191

```
190 Возвращает ERayTracingPayloadType::GPULightmass
```

<a id="sym-245712"></a>

## FFirstBounceRayGuidingCDFBuildCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRayTracing.h, строка 217 · prototype

```
FFirstBounceRayGuidingCDFBuildCS::DECLARE_GLOBAL_SHADER(FFirstBounceRayGuidingCDFBuildCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-245713"></a>

## FFirstBounceRayGuidingCDFBuildCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRayTracing.h, строка 218 · prototype

```
FFirstBounceRayGuidingCDFBuildCS::SHADER_USE_PARAMETER_STRUCT(FFirstBounceRayGuidingCDFBuildCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-245714"></a>

## FFirstBounceRayGuidingCDFBuildCS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRayTracing.h, строка 220 · function

```
bool FFirstBounceRayGuidingCDFBuildCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 220–223

```
222 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShouldCompileRayTracingShadersForProject(Parameters.Platform) && IsPCPlatform(Parameters.Platform)
```

<a id="sym-245715"></a>

## FFirstBounceRayGuidingCDFBuildCS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRayTracing.h, строка 225 · function

```
void FFirstBounceRayGuidingCDFBuildCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 225–230

```
227 Вызывает OutEnvironment.SetDefine(TEXT("GPreviewLightmapPhysicalTileSize"), GPreviewLightmapPhysicalTileSize)
228 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_WaveOperations)
229 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_WarningsAsErrors)
```

<a id="sym-245716"></a>

## FStaticShadowDepthMapTracingRGS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRayTracing.h, строка 250 · function

```
bool FStaticShadowDepthMapTracingRGS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 250–253

```
252 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShouldCompileRayTracingShadersForProject(Parameters.Platform) && IsPCPlatform(Parameters.Platform)
```

<a id="sym-245717"></a>

## FStaticShadowDepthMapTracingRGS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRayTracing.h, строка 255 · function

```
void FStaticShadowDepthMapTracingRGS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 255–259

```
257 Вызывает OutEnvironment.SetDefine(TEXT("GPreviewLightmapPhysicalTileSize"), GPreviewLightmapPhysicalTileSize)
258 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_WarningsAsErrors)
```

<a id="sym-245718"></a>

## FStaticShadowDepthMapTracingRGS::GetRayTracingPayloadType

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRayTracing.h, строка 261 · function

```
ERayTracingPayloadType FStaticShadowDepthMapTracingRGS::GetRayTracingPayloadType(const int32 PermutationId)
```

AST · строки 261–264

```
263 Возвращает ERayTracingPayloadType::GPULightmass
```

<a id="sym-245719"></a>

## BlendModeToRayTracingInstanceMask

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 40 · prototype

```
uint8 BlendModeToRayTracingInstanceMask(const EBlendMode BlendMode,bool bIsDitherMasked,bool bCastShadow,ERayTracingType RayTracingType)
```

Реализация для этой записи пока не установлена.

<a id="sym-245720"></a>

## FCopyConvergedLightmapTilesCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 45 · function

```
FCopyConvergedLightmapTilesCS FCopyConvergedLightmapTilesCS::SHADER_USE_PARAMETER_STRUCT(FCopyConvergedLightmapTilesCS,FGlobalShader)
```

Границы Ctags · строки 45–50

```
49 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShouldCompileRayTracingShadersForProject(Parameters.Platform) && IsPCPlatform(Parameters.Platform)
```

<a id="sym-245721"></a>

## FCopyConvergedLightmapTilesCS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 52 · function

```
void FCopyConvergedLightmapTilesCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 52–56

```
54 Вызывает OutEnvironment.SetDefine(TEXT("GPreviewLightmapPhysicalTileSize"), GPreviewLightmapPhysicalTileSize)
55 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
```

<a id="sym-245722"></a>

## FUploadConvergedLightmapTilesCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 77 · function

```
FUploadConvergedLightmapTilesCS FUploadConvergedLightmapTilesCS::SHADER_USE_PARAMETER_STRUCT(FUploadConvergedLightmapTilesCS,FGlobalShader)
```

Границы Ctags · строки 77–82

```
81 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShouldCompileRayTracingShadersForProject(Parameters.Platform) && IsPCPlatform(Parameters.Platform)
```

<a id="sym-245723"></a>

## FUploadConvergedLightmapTilesCS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 84 · function

```
void FUploadConvergedLightmapTilesCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 84–88

```
86 Вызывает OutEnvironment.SetDefine(TEXT("GPreviewLightmapPhysicalTileSize"), GPreviewLightmapPhysicalTileSize)
87 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
```

<a id="sym-245724"></a>

## FSelectiveLightmapOutputCS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 108 · function

```
bool FSelectiveLightmapOutputCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 108–111

```
110 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShouldCompileRayTracingShadersForProject(Parameters.Platform) && IsPCPlatform(Parameters.Platform)
```

<a id="sym-245725"></a>

## FSelectiveLightmapOutputCS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 113 · function

```
void FSelectiveLightmapOutputCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 113–117

```
115 Вызывает OutEnvironment.SetDefine(TEXT("GPreviewLightmapPhysicalTileSize"), GPreviewLightmapPhysicalTileSize)
116 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
```

<a id="sym-245726"></a>

## FMultiTileClearCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 137 · function

```
FMultiTileClearCS FMultiTileClearCS::SHADER_USE_PARAMETER_STRUCT(FMultiTileClearCS,FGlobalShader)
```

Границы Ctags · строки 137–142

```
141 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShouldCompileRayTracingShadersForProject(Parameters.Platform) && IsPCPlatform(Parameters.Platform)
```

<a id="sym-245727"></a>

## FMultiTileClearCS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 144 · function

```
void FMultiTileClearCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 144–148

```
146 Вызывает OutEnvironment.SetDefine(TEXT("GPreviewLightmapPhysicalTileSize"), GPreviewLightmapPhysicalTileSize)
147 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
```

<a id="sym-245728"></a>

## GPULightmass::FGPUBatchedTileRequests::BuildFromTileDescs

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 186 · function

```
void GPULightmass::FGPUBatchedTileRequests::BuildFromTileDescs(TArray<FLightmapTileRequest> & TileRequests,FLightmapTilePoolGPU & LightmapTilePoolGPU,FLightmapTilePoolGPU & ScratchTilePoolGPU)
```

AST · строки 186–203

```
188 Перебор — for (const FLightmapTileRequest& Tile : TileRequests)
190   Объявляет — FGPUTileDescription TileDesc = {};
191   Записывает в TileDesc.LightmapSize значение Tile.RenderState->GetSize()
192   Записывает в TileDesc.VirtualTilePosition значение Tile.VirtualCoordinates.Position * GPreviewLightmapVirtualTileSize
193   Записывает в TileDesc.WorkingSetPosition значение LightmapTilePoolGPU.GetPositionFromLinearAddress(Tile.TileAddressInWorkingSet) * GPreviewLightmapPhysicalTileSize
194   Записывает в TileDesc.ScratchPosition значение ScratchTilePoolGPU.GetPositionFromLinearAddress(Tile.TileAddressInScratch) * GPreviewLightmapPhysicalTileSize
195   Записывает в TileDesc.OutputLayer0Position значение Tile.OutputPhysicalCoordinates[0] * GPreviewLightmapPhysicalTileSize
196   Записывает в TileDesc.OutputLayer1Position значение Tile.OutputPhysicalCoordinates[1] * GPreviewLightmapPhysicalTileSize
197   Записывает в TileDesc.OutputLayer2Position значение Tile.OutputPhysicalCoordinates[2] * GPreviewLightmapPhysicalTileSize
198   Записывает в TileDesc.OutputLayer3Position значение Tile.OutputPhysicalCoordinates[3] * GPreviewLightmapPhysicalTileSize
199   Записывает в TileDesc.FrameIndex значение Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).Revision
200   Записывает в TileDesc.RenderPassIndex значение Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).RenderPassIndex
201   Вызывает BatchedTilesDesc.Add(TileDesc)
```

<a id="sym-245729"></a>

## GPULightmass::FGPUBatchedTileRequests::Commit

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 205 · function

```
void GPULightmass::FGPUBatchedTileRequests::Commit(uint32 GPUIndex)
```

AST · строки 205–221

```
207 Если (BatchedTilesDesc.Num() > 0)
209   Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
211   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured<FGPUTileDescription>(TEXT("BatchedTilesBuffer"), BatchedTilesDesc.Num()) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .SetGPUMask(FRHIGPUMask::FromIndex(GPUIndex)) .SetInitActionResourceArray(&BatchedTilesDesc) .DetermineInitialState();
218   Записывает в BatchedTilesBuffer значение RHICmdList.CreateBuffer(CreateDesc)
219   Записывает в BatchedTilesSRV значение RHICmdList.CreateShaderResourceView(BatchedTilesBuffer, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(BatchedTilesBuffer))
```

<a id="sym-245730"></a>

## GPULightmass::FLightmapRenderer::FLightmapRenderer

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 224 · function

```
GPULightmass::FLightmapRenderer::FLightmapRenderer(FRHICommandList & RHICmdList,FSceneRenderState * InScene)
```

AST · строки 224–279

```
225 Инициализирует — : Scene(InScene) , LightmapTilePoolGPU(FIntPoint(Scene->Settings->LightmapTilePoolSize))
228 Записывает в NumTotalPassesToRender значение Scene->Settings->GISamples
230 Если (Scene->Settings->bUseIrradianceCaching)
232   Обновляет NumTotalPassesToRender операцией += с Scene->Settings->IrradianceCacheQuality
235 Если (Scene->Settings->bUseFirstBounceRayGuiding)
237   Обновляет NumTotalPassesToRender операцией += с Scene->Settings->FirstBounceRayGuidingTrialSamples
240 Если (!Scene->Settings->bUseFirstBounceRayGuiding)
242   Вызывает LightmapTilePoolGPU.Initialize( RHICmdList, { { PF_A32B32G32R32F, FIntPoint(GPreviewLightmapPhysicalTileSize) }, // IrradianceAndSampleCount { PF_A32B32G32R32F, FIntPoint(GPreviewLightmapPhysicalTileSize) }, // SHDirectionality { PF_A32B32G32R32F, FIntPoint(GPreviewLightmapPhysicalTileSize) }, // ShadowMask { PF_A32B32G32R32F, FIntPoint(GPreviewLightmapPhysicalTileSize) }, // ShadowMaskSampleCount { PF_A32B32G32R32F, FIntPoint(GPreviewLightmapPhysicalTileSize) }, // SHCorrectionAndStationarySkyLightBentNormal })
252 Иначе
254   Вызывает LightmapTilePoolGPU.Initialize( RHICmdList, { { PF_A32B32G32R32F, FIntPoint(GPreviewLightmapPhysicalTileSize) }, // IrradianceAndSampleCount { PF_A32B32G32R32F, FIntPoint(GPreviewLightmapPhysicalTileSize) }, // SHDirectionality { PF_A32B32G32R32F, FIntPoint(GPreviewLightmapPhysicalTileSize) }, // ShadowMask { PF_A32B32G32R32F, FIntPoint(GPreviewLightmapPhysicalTileSize) }, // ShadowMaskSampleCount { PF_A32B32G32R32F, FIntPoint(GPreviewLightmapPhysicalTileSize) }, // SHCorrectionAndStationarySkyLightBentNormal { PF_R32_UINT, FIntPoint(128) }, // RayGuidingLuminance { PF_R32_FLOAT, FIntPoint(128) }, // RayGuidingCDFX { PF_R32_FLOAT, FIntPoint(32) }, // RayGuidingCDFY })
268 Записывает в bDenoiseDuringInteractiveBake значение Scene->Settings->DenoisingOptions == EGPULightmassDenoisingOptions::DuringInteractivePreview
269 Записывает в bOnlyBakeWhatYouSee значение Scene->Settings->Mode == EGPULightmassMode::BakeWhatYouSee
270 Записывает в DenoisingThreadPool значение FQueuedThreadPool::Allocate()
271 Вызывает DenoisingThreadPool->Create(1, 64 * 1024 * 1024)
273 Если (bOnlyBakeWhatYouSee)
275   Вызывает TilesVisibleLastFewFrames.AddDefaulted(60)
278 Записывает в IrradianceCacheVisualizationDelegateHandle значение GetRendererModule().RegisterPostOpaqueRenderDelegate(FPostOpaqueRenderDelegate::CreateRaw(this, &FLightmapRenderer::RenderIrradianceCacheVisualization))
```

<a id="sym-245731"></a>

## GPULightmass::FLightmapRenderer::~FLightmapRenderer

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 281 · function

```
GPULightmass::FLightmapRenderer::~FLightmapRenderer()
```

AST · строки 281–286

```
283 Операция — delete DenoisingThreadPool
285 Вызывает GetRendererModule().RemovePostOpaqueRenderDelegate(IrradianceCacheVisualizationDelegateHandle)
```

<a id="sym-245732"></a>

## GPULightmass::FLightmapRenderer::AddRequest

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 288 · function

```
void GPULightmass::FLightmapRenderer::AddRequest(FLightmapTileRequest TileRequest)
```

Передаёт управление PendingTileRequests.AddUnique с аргументами TileRequest. Сам вызов записан как отдельная инструкция.

AST · строки 288–291

```
290 Вызывает PendingTileRequests.AddUnique(TileRequest)
```

<a id="sym-245733"></a>

## GPULightmass::FSceneRenderState::GetPrimitiveIdForGPUScene

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 293 · function

```
int32 GPULightmass::FSceneRenderState::GetPrimitiveIdForGPUScene(const FGeometryInstanceRenderStateRef & GeometryInstanceRef) const
```

AST · строки 293–304

```
295 Объявляет — int32 PrimitiveId = GeometryInstanceRef.GetElementIdChecked();
296 Если (StaticMeshInstanceRenderStates.Contains(GeometryInstanceRef))
296   Возвращает PrimitiveId
297 Обновляет PrimitiveId операцией += с StaticMeshInstanceRenderStates.Elements.Num()
298 Если (InstanceGroupRenderStates.Contains(GeometryInstanceRef))
298   Возвращает PrimitiveId
299 Обновляет PrimitiveId операцией += с InstanceGroupRenderStates.Elements.Num()
300 Если (LandscapeRenderStates.Contains(GeometryInstanceRef))
300   Возвращает PrimitiveId
302 Вызывает checkf(false, TEXT("The referenced geometry isn't in any of the geometry arrays"))
303 Возвращает INDEX_NONE
```

<a id="sym-245734"></a>

## GPULightmass::FCachedRayTracingSceneData::SetupViewAndSceneUniformBufferFromSceneRenderState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 306 · function

```
void GPULightmass::FCachedRayTracingSceneData::SetupViewAndSceneUniformBufferFromSceneRenderState(FRDGBuilder & GraphBuilder,FSceneRenderState & Scene,FSceneUniformBuffer & SceneUniforms)
```

AST · строки 306–634

```
308 Объявляет — TArray<FPrimitiveSceneShaderData> PrimitiveSceneData;
309 Объявляет — TArray<FLightmapSceneShaderData> LightmapSceneData;
310 Объявляет — TArray<FInstanceSceneShaderData> InstanceSceneData;
311 Объявляет — TArray<FVector4f> InstancePayloadData;
313 Вызывает PrimitiveSceneData.AddZeroed(Scene.StaticMeshInstanceRenderStates.Elements.Num())
314 Вызывает InstanceSceneData.AddZeroed(Scene.StaticMeshInstanceRenderStates.Elements.Num())
315 Вызывает InstanceDataOriginalOffsets.AddZeroed(Scene.StaticMeshInstanceRenderStates.Elements.Num())
317 Объявляет — TArray<int32> LightmapSceneDataStartOffsets;
318 Вызывает LightmapSceneDataStartOffsets.AddZeroed(Scene.StaticMeshInstanceRenderStates.Elements.Num())
319 Вызывает LightmapSceneDataStartOffsets.AddZeroed(Scene.InstanceGroupRenderStates.Elements.Num())
320 Вызывает LightmapSceneDataStartOffsets.AddZeroed(Scene.LandscapeRenderStates.Elements.Num())
323 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ComputePrefixSum)
325 Объявляет — int32 ConservativeLightmapEntriesNum = 0;
326 Объявляет — int32 PrimitiveId = 0;
328 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < Scene.StaticMeshInstanceRenderStates.Elements.Num(); InstanceIndex++)
330   Объявляет — FStaticMeshInstanceRenderState& Instance = Scene.StaticMeshInstanceRenderStates.Elements[InstanceIndex];
331   Записывает в LightmapSceneDataStartOffsets[PrimitiveId++] значение ConservativeLightmapEntriesNum
332   Обновляет ConservativeLightmapEntriesNum операцией += с Instance.LODLightmapRenderStates.Num()
335 Цикл — for (int32 InstanceGroupIndex = 0; InstanceGroupIndex < Scene.InstanceGroupRenderStates.Elements.Num(); InstanceGroupIndex++)
337   Объявляет — FInstanceGroupRenderState& InstanceGroup = Scene.InstanceGroupRenderStates.Elements[InstanceGroupIndex];
338   Записывает в LightmapSceneDataStartOffsets[PrimitiveId++] значение ConservativeLightmapEntriesNum
339   Обновляет ConservativeLightmapEntriesNum операцией += с InstanceGroup.LODLightmapRenderStates.Num()
342 Цикл — for (int32 LandscapeIndex = 0; LandscapeIndex < Scene.LandscapeRenderStates.Elements.Num(); LandscapeIndex++)
344   Объявляет — FLandscapeRenderState& Landscape = Scene.LandscapeRenderStates.Elements[LandscapeIndex];
345   Записывает в LightmapSceneDataStartOffsets[PrimitiveId++] значение ConservativeLightmapEntriesNum
346   Обновляет ConservativeLightmapEntriesNum операцией += с Landscape.LODLightmapRenderStates.Num()
349 Вызывает LightmapSceneData.AddZeroed(ConservativeLightmapEntriesNum)
353 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SetupGPUScene)
355 Вызывает ParallelFor(Scene.StaticMeshInstanceRenderStates.Elements.Num(), [ this, &Scene, &PrimitiveSceneData, &LightmapSceneData, &LightmapSceneDataStartOffsets, &InstanceSceneData, &InstanceDataOffsets = InstanceDataOriginalOffsets ](int32 InstanceIndex = 0) { FStaticMeshInstanceRenderState& Instance = Scene.StaticMeshInstanceRenderStates.Elements[InstanceIndex]; FPrimitiveUniformShaderParameters PrimitiveUniformShaderParameters = FPrimitiveUniformShaderParametersBuilder{} .Defaults() .LocalToWorld(Instance.LocalToWorld) .ActorWorldPosition(Instance.ActorPosition) .WorldBounds(Instance.WorldBounds) .LocalBounds(Instance.LocalBounds) .LightingChannelMask(0b111) .LightmapDataIndex(LightmapSceneDataStartOffsets[InstanceIndex]) .InstanceSceneDataOffset(InstanceIndex) .NumInstanceSceneDataEntries(1) .InstancePayloadDataOffset(INDEX_NONE) .InstancePayloadDataStride(0) .Build(); PrimitiveSceneData[InstanceIndex] = FPrimitiveSceneShaderData(PrimitiveUniformShaderParameters); InstanceDataOffsets[InstanceIndex] = InstanceIndex; FInstanceSceneShaderData& SceneData = InstanceSceneData[InstanceIndex]; SceneData.Build ( InstanceIndex, /* Primitive Id */ 0, /* Relative Instance Id */ 0, /* Payload Data Flags */ INVALID_LAST_UPDATE_FRAME, 0, /* Custom Data Count */ 0.0f, /* Random ID */ FRenderTransform::Identity, PrimitiveUniformShaderParameters.LocalToRelativeWorld ); for (int32 LODIndex = 0; LODIndex < Instance.LODLightmapRenderStates.Num(); LODIndex++) { FPrecomputedLightingUniformParameters LightmapParams; GetDefaultPrecomputedLightingParameters(LightmapParams); if (Instance.LODLightmapRenderStates[LODIndex].IsValid()) { LightmapParams.LightmapVTPackedPageTableUniform[0] = Instance.LODLightmapRenderStates[LODIndex]->LightmapVTPackedPageTableUniform[0]; for (uint32 LayerIndex = 0u; LayerIndex < 5u; ++LayerIndex) { LightmapParams.LightmapVTPackedUniform[LayerIndex] = Instance.LODLightmapRenderStates[LODIndex]->LightmapVTPackedUniform[LayerIndex]; } LightmapParams.LightMapCoordinateScaleBias = Instance.LODLightmapRenderStates[LODIndex]->LightmapCoordinateScaleBias; } LightmapSceneData[LightmapSceneDataStartOffsets[InstanceIndex] + LODIndex] = FLightmapSceneShaderData(LightmapParams); } })
420 Объявляет — int32 PrimitiveId = Scene.StaticMeshInstanceRenderStates.Elements.Num();
422 Цикл — for (int32 InstanceGroupIndex = 0; InstanceGroupIndex < Scene.InstanceGroupRenderStates.Elements.Num(); InstanceGroupIndex++)
424   Объявляет — FInstanceGroupRenderState& InstanceGroup = Scene.InstanceGroupRenderStates.Elements[InstanceGroupIndex];
426   Объявляет — int32 NumInstancesThisGroup = (int32)InstanceGroup.NumInstances;
428   Объявляет — FPrimitiveUniformShaderParameters PrimitiveUniformShaderParameters = FPrimitiveUniformShaderParametersBuilder{} .Defaults() .LocalToWorld(InstanceGroup.LocalToWorld) .ActorWorldPosition(InstanceGroup.ActorPosition) .WorldBounds(InstanceGroup.WorldBounds) .LocalBounds(InstanceGroup.LocalBounds) .LightingChannelMask(0b111) .LightmapDataIndex(LightmapSceneDataStartOffsets[PrimitiveId]) .InstanceSceneDataOffset(InstanceSceneData.Num()) .NumInstanceSceneDataEntries(NumInstancesThisGroup) .InstancePayloadDataOffset(InstancePayloadData.Num()) .InstancePayloadDataStride(1) .Build();
443   Вызывает InstanceDataOriginalOffsets.Add(InstanceSceneData.Num())
445   Цикл — for (int32 LODIndex = 0; LODIndex < InstanceGroup.LODLightmapRenderStates.Num(); LODIndex++)
447     Объявляет — FPrecomputedLightingUniformParameters LightmapParams;
448     Вызывает GetDefaultPrecomputedLightingParameters(LightmapParams)
450     Если (InstanceGroup.LODLightmapRenderStates[LODIndex].IsValid())
452       Записывает в LightmapParams.LightmapVTPackedPageTableUniform[0] значение InstanceGroup.LODLightmapRenderStates[LODIndex]->LightmapVTPackedPageTableUniform[0]
453       Цикл — for (uint32 LayerIndex = 0u; LayerIndex < 5u; ++LayerIndex)
455         Записывает в LightmapParams.LightmapVTPackedUniform[LayerIndex] значение InstanceGroup.LODLightmapRenderStates[LODIndex]->LightmapVTPackedUniform[LayerIndex]
458       Записывает в LightmapParams.LightMapCoordinateScaleBias значение InstanceGroup.LODLightmapRenderStates[LODIndex]->LightmapCoordinateScaleBias
461     Записывает в LightmapSceneData[LightmapSceneDataStartOffsets[PrimitiveId] + LODIndex] значение FLightmapSceneShaderData(LightmapParams)
464   Объявляет — FInstanceSceneDataBuffers::FReadView InstanceData = InstanceGroup.InstanceSceneDataBuffers->GetReadView();
465   Цикл — for (int32 InstanceIdx = 0; InstanceIdx < NumInstancesThisGroup; InstanceIdx++)
467     Объявляет — FInstanceSceneShaderData& SceneData = InstanceSceneData.Emplace_GetRef();
468     Вызывает SceneData.BuildInternal( PrimitiveId, InstanceIdx, /* Relative Instance Id */ INSTANCE_SCENE_DATA_FLAG_HAS_LIGHTSHADOW_UV_BIAS, /* Payload Data Flags */ INVALID_LAST_UPDATE_FRAME, 0, /* Custom Data Count */ 0.0f, /* Random ID */ InstanceGroup.InstanceSceneDataBuffers->GetInstanceToPrimitiveRelative(InstanceIdx), true, FInstanceSceneShaderData::SupportsCompressedTransforms() )
480     Вызывает InstancePayloadData.Emplace(InstanceData.InstanceLightShadowUVBias[InstanceIdx])
483   Вызывает PrimitiveSceneData.Add(FPrimitiveSceneShaderData(PrimitiveUniformShaderParameters))
485   Операция — PrimitiveId++
488 Цикл — for (int32 LandscapeIndex = 0; LandscapeIndex < Scene.LandscapeRenderStates.Elements.Num(); LandscapeIndex++)
490   Объявляет — FLandscapeRenderState& Landscape = Scene.LandscapeRenderStates.Elements[LandscapeIndex];
492   Объявляет — FPrimitiveUniformShaderParameters PrimitiveUniformShaderParameters = FPrimitiveUniformShaderParametersBuilder{} .Defaults() .LocalToWorld(Landscape.LocalToWorld) .ActorWorldPosition(Landscape.ActorPosition) .WorldBounds(Landscape.WorldBounds) .LocalBounds(Landscape.LocalBounds) .LightingChannelMask(0b111) .LightmapDataIndex(LightmapSceneDataStartOffsets[PrimitiveId]) .InstanceSceneDataOffset(InstanceSceneData.Num()) .NumInstanceSceneDataEntries(1) .Build();
505   Вызывает InstanceDataOriginalOffsets.Add(InstanceSceneData.Num())
507   Цикл — for (int32 LODIndex = 0; LODIndex < Landscape.LODLightmapRenderStates.Num(); LODIndex++)
509     Объявляет — FPrecomputedLightingUniformParameters LightmapParams;
510     Вызывает GetDefaultPrecomputedLightingParameters(LightmapParams)
512     Если (Landscape.LODLightmapRenderStates[LODIndex].IsValid())
514       Записывает в LightmapParams.LightmapVTPackedPageTableUniform[0] значение Landscape.LODLightmapRenderStates[LODIndex]->LightmapVTPackedPageTableUniform[0]
515       Цикл — for (uint32 LayerIndex = 0u; LayerIndex < 5u; ++LayerIndex)
517         Записывает в LightmapParams.LightmapVTPackedUniform[LayerIndex] значение Landscape.LODLightmapRenderStates[LODIndex]->LightmapVTPackedUniform[LayerIndex]
520       Записывает в LightmapParams.LightMapCoordinateScaleBias значение Landscape.LODLightmapRenderStates[LODIndex]->LightmapCoordinateScaleBias
523     Записывает в LightmapSceneData[LightmapSceneDataStartOffsets[PrimitiveId] + LODIndex] значение FLightmapSceneShaderData(LightmapParams)
526   Объявляет — FInstanceSceneShaderData& Instance = InstanceSceneData.Emplace_GetRef();
527   Вызывает Instance.BuildInternal ( PrimitiveId, 0, /* Relative Instance Id */ 0, /* Payload Data Flags */ INVALID_LAST_UPDATE_FRAME, 0, /* Custom Data Count */ 0.0f, /* Random ID */ PrimitiveUniformShaderParameters.LocalToRelativeWorld, true, FInstanceSceneShaderData::SupportsCompressedTransforms() )
540   Вызывает PrimitiveSceneData.Add(FPrimitiveSceneShaderData(PrimitiveUniformShaderParameters))
542   Операция — PrimitiveId++
547 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SetupSceneBuffers)
549 Объявляет — FGPUSceneResourceParameters GPUScene{};
551 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PrimitiveSceneData)
553 Если (PrimitiveSceneData.Num() == 0)
555   Вызывает PrimitiveSceneData.Add(FPrimitiveSceneShaderData(GetIdentityPrimitiveParameters()))
558 Объявляет — FRDGBufferRef RDGPrimitiveSceneDataBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("PrimitiveSceneDataBuffer"), PrimitiveSceneData);
559 Записывает в GPUScenePrimitiveDataBuffer значение GraphBuilder.ConvertToExternalBuffer(RDGPrimitiveSceneDataBuffer)
560 Записывает в GPUScene.GPUScenePrimitiveSceneData значение GraphBuilder.CreateSRV(RDGPrimitiveSceneDataBuffer)
564 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LightmapSceneData)
566 Если (LightmapSceneData.Num() == 0)
568   Вызывает LightmapSceneData.Add(FLightmapSceneShaderData())
571 Объявляет — FRDGBufferRef RDGLightmapSceneDataBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("LightmapSceneDataBuffer"), LightmapSceneData);
572 Записывает в GPUSceneLightmapDataBuffer значение GraphBuilder.ConvertToExternalBuffer(RDGLightmapSceneDataBuffer)
573 Записывает в GPUScene.GPUSceneLightmapData значение GraphBuilder.CreateSRV(RDGLightmapSceneDataBuffer)
577 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InstanceSceneData)
579 Записывает в GPUSceneNumInstances значение InstanceSceneData.Num()
580 Записывает в GPUSceneInstanceDataSOAStride значение FMath::Max(1u, FMath::RoundUpToPowerOfTwo(InstanceSceneData.Num()))
582 Объявляет — FRDGBufferRef RDGInstanceSceneDataBuffer = nullptr;
584 Объявляет — TArray<FVector4f> InstanceSceneDataSOA;
585 Вызывает InstanceSceneDataSOA.AddZeroed(FInstanceSceneShaderData::GetDataStrideInFloat4s() * GPUSceneInstanceDataSOAStride)
586 Цикл — for (uint32 ArrayIndex = 0; ArrayIndex < FInstanceSceneShaderData::GetDataStrideInFloat4s(); ArrayIndex++)
588   Цикл — for (int32 DataIndex = 0; DataIndex < InstanceSceneData.Num(); DataIndex++)
590     Записывает в InstanceSceneDataSOA[ArrayIndex * GPUSceneInstanceDataSOAStride + DataIndex] значение InstanceSceneData[DataIndex].Data[ArrayIndex]
594 Если (InstanceSceneDataSOA.Num() == 0)
596   Вызывает InstanceSceneDataSOA.AddZeroed(FInstanceSceneShaderData::GetDataStrideInFloat4s())
599 Записывает в RDGInstanceSceneDataBuffer значение CreateStructuredBuffer(GraphBuilder, TEXT("InstanceSceneDataBuffer"), MoveTemp(InstanceSceneDataSOA))
601 Записывает в GPUSceneInstanceDataBuffer значение GraphBuilder.ConvertToExternalBuffer(RDGInstanceSceneDataBuffer)
602 Записывает в GPUScene.GPUSceneInstanceSceneData значение GraphBuilder.CreateSRV(RDGInstanceSceneDataBuffer)
604 Вызывает check(FMath::IsPowerOfTwo(GPUSceneInstanceDataSOAStride))
605 Записывает в GPUScene.CommonParameters.GPUSceneInstanceDataTileSizeLog2 значение FMath::FloorLog2(GPUSceneInstanceDataSOAStride)
606 Записывает в GPUScene.CommonParameters.GPUSceneInstanceDataTileSizeMask значение (1u << GPUScene.CommonParameters.GPUSceneInstanceDataTileSizeLog2) - 1u
607 Записывает в GPUScene.CommonParameters.GPUSceneInstanceDataTileStride значение FInstanceSceneShaderData::GetDataStrideInFloat4s() << GPUScene.CommonParameters.GPUSceneInstanceDataTileSizeLog2
608 Записывает в GPUScene.CommonParameters.GPUSceneFrameNumber значение 0u
609 Записывает в GPUScene.CommonParameters.GPUSceneMaxAllocatedInstanceId значение GPUSceneNumInstances
610 Записывает в GPUScene.CommonParameters.GPUSceneMaxPersistentPrimitiveIndex значение 0
614 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InstancePayloadData)
616 Если (InstancePayloadData.Num() == 0)
618   Вызывает InstancePayloadData.Add(FVector4f())
621 Объявляет — FRDGBufferRef RDGInstancePayloadDataBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("InstancePayloadDataBuffer"), InstancePayloadData);
622 Записывает в GPUSceneInstancePayloadDataBuffer значение GraphBuilder.ConvertToExternalBuffer(RDGInstancePayloadDataBuffer)
623 Записывает в GPUScene.GPUSceneInstancePayloadData значение GraphBuilder.CreateSRV(RDGInstancePayloadDataBuffer)
627 Объявляет — FRDGBufferRef RDGLightDataBuffer = GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(FLightSceneData));
628 Записывает в GPUSceneLightDataBuffer значение GraphBuilder.ConvertToExternalBuffer(RDGLightDataBuffer)
629 Записывает в GPUScene.GPUSceneLightData значение GraphBuilder.CreateSRV(RDGLightDataBuffer)
632 Вызывает SceneUniforms.Set(SceneUB::GPUScene, GPUScene)
```

<a id="sym-245735"></a>

## GPULightmass::FCachedRayTracingSceneData::SetupViewAndSceneUniformBufferFromSceneRenderState::__anond268e5c90102

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 365 · function

```
GPULightmass::FCachedRayTracingSceneData::SetupViewAndSceneUniformBufferFromSceneRenderState::__anond268e5c90102(int32 InstanceIndex = 0)
```

Лямбда AST · строки 365–418

```
356 Захват лямбды — [ this, &Scene, &PrimitiveSceneData, &LightmapSceneData, &LightmapSceneDataStartOffsets, &InstanceSceneData, &InstanceDataOffsets = InstanceDataOriginalOffsets ]
366 Объявляет — FStaticMeshInstanceRenderState& Instance = Scene.StaticMeshInstanceRenderStates.Elements[InstanceIndex];
368 Объявляет — FPrimitiveUniformShaderParameters PrimitiveUniformShaderParameters = FPrimitiveUniformShaderParametersBuilder{} .Defaults() .LocalToWorld(Instance.LocalToWorld) .ActorWorldPosition(Instance.ActorPosition) .WorldBounds(Instance.WorldBounds) .LocalBounds(Instance.LocalBounds) .LightingChannelMask(0b111) .LightmapDataIndex(LightmapSceneDataStartOffsets[InstanceIndex]) .InstanceSceneDataOffset(InstanceIndex) .NumInstanceSceneDataEntries(1) .InstancePayloadDataOffset(INDEX_NONE) .InstancePayloadDataStride(0) .Build();
383 Записывает в PrimitiveSceneData[InstanceIndex] значение FPrimitiveSceneShaderData(PrimitiveUniformShaderParameters)
385 Записывает в InstanceDataOffsets[InstanceIndex] значение InstanceIndex
387 Объявляет — FInstanceSceneShaderData& SceneData = InstanceSceneData[InstanceIndex];
388 Вызывает SceneData.Build ( InstanceIndex, /* Primitive Id */ 0, /* Relative Instance Id */ 0, /* Payload Data Flags */ INVALID_LAST_UPDATE_FRAME, 0, /* Custom Data Count */ 0.0f, /* Random ID */ FRenderTransform::Identity, PrimitiveUniformShaderParameters.LocalToRelativeWorld )
400 Цикл — for (int32 LODIndex = 0; LODIndex < Instance.LODLightmapRenderStates.Num(); LODIndex++)
402   Объявляет — FPrecomputedLightingUniformParameters LightmapParams;
403   Вызывает GetDefaultPrecomputedLightingParameters(LightmapParams)
405   Если (Instance.LODLightmapRenderStates[LODIndex].IsValid())
407     Записывает в LightmapParams.LightmapVTPackedPageTableUniform[0] значение Instance.LODLightmapRenderStates[LODIndex]->LightmapVTPackedPageTableUniform[0]
408     Цикл — for (uint32 LayerIndex = 0u; LayerIndex < 5u; ++LayerIndex)
410       Записывает в LightmapParams.LightmapVTPackedUniform[LayerIndex] значение Instance.LODLightmapRenderStates[LODIndex]->LightmapVTPackedUniform[LayerIndex]
413     Записывает в LightmapParams.LightMapCoordinateScaleBias значение Instance.LODLightmapRenderStates[LODIndex]->LightmapCoordinateScaleBias
416   Записывает в LightmapSceneData[LightmapSceneDataStartOffsets[InstanceIndex] + LODIndex] значение FLightmapSceneShaderData(LightmapParams)
```

<a id="sym-245736"></a>

## GPULightmass::FRayTracingMaskAndStatus::UpdateInstanceMaskAndStatus

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 646 · function

```
void GPULightmass::FRayTracingMaskAndStatus::UpdateInstanceMaskAndStatus(ERHIFeatureLevel::Type FeatureLevel,TArray<FMeshBatch> & MeshBatches)
```

AST · строки 646–662

```
648 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < MeshBatches.Num(); SegmentIndex++)
650   Объявляет — const FMeshBatch& MeshBatch = MeshBatches[SegmentIndex];
652   Объявляет — const FMaterial& Material = MeshBatch.MaterialRenderProxy->GetIncompleteMaterialWithFallback(FeatureLevel);
653   Объявляет — const EBlendMode BlendMode = Material.GetBlendMode();
655   Объявляет — const bool bSegmentCastsShadow = MeshBatch.CastRayTracedShadow && Material.CastsRayTracedShadows();
657   Обновляет bAllSegmentsUnlit операцией &= с Material.GetShadingModels().HasOnlyShadingModel(MSM_Unlit) || !MeshBatch.CastShadow
658   Обновляет bAllSegmentsOpaque операцией &= с Material.GetBlendMode() == EBlendMode::BLEND_Opaque
659   Обновляет bAnySegmentsCastShadow операцией |= с bSegmentCastsShadow
660   Обновляет InstanceMask операцией |= с BlendModeToRayTracingInstanceMask(Material.GetBlendMode(), Material.IsDitherMasked(), bSegmentCastsShadow, ERayTracingType::LightMapTracing)
```

<a id="sym-245737"></a>

## GPULightmass::FCachedRayTracingSceneData::SetupFromSceneRenderState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 665 · function

```
void GPULightmass::FCachedRayTracingSceneData::SetupFromSceneRenderState(FSceneRenderState & Scene)
```

AST · строки 665–814

```
667 Ветка препроцессора — #if RHI_RAYTRACING
668   Вызывает RayTracingGeometryInstancesPerLOD.AddDefaulted(MAX_STATIC_MESH_LODS)
669   Вызывает ShaderBindingsPerLOD.AddDefaulted(MAX_STATIC_MESH_LODS)
670   Вызывает RayTracingNumSegmentsPerLOD.AddDefaulted(MAX_STATIC_MESH_LODS)
672   Вызывает FMaterialRenderProxy::UpdateDeferredCachedUniformExpressions()
674   Цикл — for (int32 LODIndex = 0; LODIndex < MAX_STATIC_MESH_LODS; LODIndex++)
676     Объявляет — bool bShouldIncludeThisLODLevel = false;
678     Цикл — for (int32 StaticMeshIndex = 0; StaticMeshIndex < Scene.StaticMeshInstanceRenderStates.Elements.Num(); StaticMeshIndex++)
680       Объявляет — FStaticMeshInstanceRenderState& Instance = Scene.StaticMeshInstanceRenderStates.Elements[StaticMeshIndex];
681       Объявляет — int32 LODIndexToUse = FMath::Clamp(LODIndex, Instance.ClampedMinLOD, Instance.RenderData->LODResources.Num() - 1);
682       Если (LODIndexToUse == LODIndex)
684         Записывает в bShouldIncludeThisLODLevel значение true
685         Выходит из ближайшего цикла или switch — break;
689     Цикл — for (int32 InstanceGroupIndex = 0; InstanceGroupIndex < Scene.InstanceGroupRenderStates.Elements.Num(); InstanceGroupIndex++)
691       Объявляет — FInstanceGroupRenderState& InstanceGroup = Scene.InstanceGroupRenderStates.Elements[InstanceGroupIndex];
692       Объявляет — int32 LODIndexToUse = FMath::Clamp(LODIndex, 0, InstanceGroup.ComponentUObject->GetStaticMesh()->GetRenderData()->LODResources.Num() - 1);
693       Если (LODIndexToUse == LODIndex)
695         Записывает в bShouldIncludeThisLODLevel значение true
696         Выходит из ближайшего цикла или switch — break;
700     Если (!bShouldIncludeThisLODLevel)
702       Переходит к следующей итерации — continue;
705     Вызывает RayTracingGeometryInstancesPerLOD[LODIndex].Reserve(Scene.StaticMeshInstanceRenderStates.Elements.Num())
707     Цикл — for (int32 StaticMeshIndex = 0; StaticMeshIndex < Scene.StaticMeshInstanceRenderStates.Elements.Num(); StaticMeshIndex++)
709       Объявляет — FStaticMeshInstanceRenderState& Instance = Scene.StaticMeshInstanceRenderStates.Elements[StaticMeshIndex];
711       Объявляет — int32 LODIndexToUse = FMath::Clamp(LODIndex, Instance.ClampedMinLOD, Instance.RenderData->LODResources.Num() - 1);
713       Объявляет — TArray<FMeshBatch> MeshBatches = Instance.GetMeshBatchesForGBufferRendering(LODIndexToUse);
715       Объявляет — FRayTracingMaskAndStatus RayTracingMaskAndStatus;
716       Вызывает RayTracingMaskAndStatus.UpdateInstanceMaskAndStatus(Scene.FeatureLevel, MeshBatches)
718       Если (!RayTracingMaskAndStatus.bAllSegmentsUnlit)
720         Объявляет — FRayTracingSBTAllocation* SBTAllocation = RaytracingSBT.AllocateStaticRange(ERayTracingShaderBindingLayerMask::Base, MeshBatches.Num());
721         Вызывает StaticSBTAllocations.Add(SBTAllocation)
723         Обновляет RayTracingNumSegmentsPerLOD[LODIndex] операцией += с MeshBatches.Num()
725         Объявляет — const FRayTracingGeometry* RayTracingGeometry = Instance.RenderData->RayTracingProxy->LODs[LODIndexToUse].RayTracingGeometry;
727         Объявляет — FRayTracingGeometryInstance& RayTracingInstance = RayTracingGeometryInstancesPerLOD[LODIndex].AddDefaulted_GetRef();
728         Записывает в RayTracingInstance.GeometryRHI значение RayTracingGeometry->GetRHI()
729         Записывает в RayTracingInstance.Transforms значение MakeArrayView(&Instance.LocalToWorld, 1)
730         Записывает в RayTracingInstance.NumTransforms значение 1
731         Записывает в RayTracingInstance.InstanceContributionToHitGroupIndex значение SBTAllocation->GetInstanceContributionToHitGroupIndex(ERayTracingShaderBindingLayer::Base)
732         Записывает в RayTracingInstance.DefaultUserData значение (uint32)StaticMeshIndex
733         Записывает в RayTracingInstance.Mask значение RayTracingMaskAndStatus.InstanceMask
734         Если (RayTracingMaskAndStatus.bAllSegmentsOpaque)
736           Обновляет RayTracingInstance.Flags операцией |= с ERayTracingInstanceFlags::ForceOpaque
739         Вызывает ensure(RayTracingInstance.GeometryRHI->GetNumSegments() == MeshBatches.Num())
741         Цикл — for (int32 SegmentIndex = 0; SegmentIndex < MeshBatches.Num(); SegmentIndex++)
743           Объявляет — FFullyCachedRayTracingMeshCommandContext CommandContext(MeshCommandStorage, ShaderBindingsPerLOD[LODIndex], RayTracingInstance.GeometryRHI, SegmentIndex, RayTracingGeometry->GetInitializer().bAllowUpdate, SBTAllocation);
744           Объявляет — FLightmapRayTracingMeshProcessor RayTracingMeshProcessor(&CommandContext);
746           Вызывает RayTracingMeshProcessor.AddMeshBatch(MeshBatches[SegmentIndex], 1, nullptr)
751     Вызывает RayTracingGeometryInstancesPerLOD[LODIndex].Reserve(Scene.InstanceGroupRenderStates.Elements.Num())
753     Цикл — for (int32 InstanceGroupIndex = 0; InstanceGroupIndex < Scene.InstanceGroupRenderStates.Elements.Num(); InstanceGroupIndex++)
755       Объявляет — FInstanceGroupRenderState& InstanceGroup = Scene.InstanceGroupRenderStates.Elements[InstanceGroupIndex];
757       Объявляет — int32 LODIndexToUse = FMath::Clamp(LODIndex, 0, InstanceGroup.ComponentUObject->GetStaticMesh()->GetRenderData()->LODResources.Num() - 1);
759       Объявляет — TArray<FMeshBatch> MeshBatches = InstanceGroup.GetMeshBatchesForGBufferRendering(LODIndexToUse, FTileVirtualCoordinates{});
761       Объявляет — FRayTracingMaskAndStatus RayTracingMaskAndStatus;
762       Вызывает RayTracingMaskAndStatus.UpdateInstanceMaskAndStatus(Scene.FeatureLevel, MeshBatches)
764       Если (!RayTracingMaskAndStatus.bAllSegmentsUnlit)
766         Объявляет — FRayTracingSBTAllocation* SBTAllocation = RaytracingSBT.AllocateStaticRange(ERayTracingShaderBindingLayerMask::Base, MeshBatches.Num());
767         Вызывает StaticSBTAllocations.Add(SBTAllocation)
769         Обновляет RayTracingNumSegmentsPerLOD[LODIndex] операцией += с MeshBatches.Num()
771         Объявляет — const FRayTracingGeometry* RayTracingGeometry = InstanceGroup.ComponentUObject->GetStaticMesh()->GetRenderData()->RayTracingProxy->LODs[LODIndexToUse].RayTracingGeometry;
773         Объявляет — FRayTracingGeometryInstance& RayTracingInstance = RayTracingGeometryInstancesPerLOD[LODIndex].AddDefaulted_GetRef();
774         Записывает в RayTracingInstance.GeometryRHI значение RayTracingGeometry->GetRHI()
776         Объявляет — const int32 NumInstances = (int32)InstanceGroup.NumInstances;
777         Объявляет — TArrayView<FMatrix> NewTransforms = MakeArrayView( OwnedRayTracingInstanceTransforms.Add_GetRef(TUniquePtr<FMatrix>(new FMatrix[NumInstances])).Get(), NumInstances);
781         Цикл — for (int32 InstanceIdx = 0; InstanceIdx < NumInstances; InstanceIdx++)
783           Записывает в NewTransforms[InstanceIdx] значение InstanceGroup.InstanceSceneDataBuffers->GetInstanceToWorld(InstanceIdx)
786         Записывает в RayTracingInstance.Transforms значение NewTransforms
787         Записывает в RayTracingInstance.NumTransforms значение NumInstances
789         Записывает в RayTracingInstance.InstanceContributionToHitGroupIndex значение SBTAllocation->GetInstanceContributionToHitGroupIndex(ERayTracingShaderBindingLayer::Base)
791         Записывает в RayTracingInstance.DefaultUserData значение (uint32)(Scene.StaticMeshInstanceRenderStates.Elements.Num() + InstanceGroupIndex)
792         Записывает в RayTracingInstance.Mask значение RayTracingMaskAndStatus.InstanceMask
794         Если (RayTracingMaskAndStatus.bAllSegmentsOpaque)
796           Обновляет RayTracingInstance.Flags операцией |= с ERayTracingInstanceFlags::ForceOpaque
799         Вызывает ensure(RayTracingInstance.GeometryRHI->GetNumSegments() == MeshBatches.Num())
801         Цикл — for (int32 SegmentIndex = 0; SegmentIndex < MeshBatches.Num(); SegmentIndex++)
803           Объявляет — FFullyCachedRayTracingMeshCommandContext CommandContext(MeshCommandStorage, ShaderBindingsPerLOD[LODIndex], RayTracingInstance.GeometryRHI, SegmentIndex, RayTracingGeometry->GetInitializer().bAllowUpdate, SBTAllocation);
804           Объявляет — FLightmapRayTracingMeshProcessor RayTracingMeshProcessor(&CommandContext);
806           Вызывает RayTracingMeshProcessor.AddMeshBatch(MeshBatches[SegmentIndex], 1, nullptr)
811   Ветка препроцессора — #else // RHI_RAYTRACING
812     Вызывает checkNoEntry()
```

<a id="sym-245738"></a>

## GPULightmass::FCachedRayTracingSceneData::RestoreCachedBuffers

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 816 · function

```
void GPULightmass::FCachedRayTracingSceneData::RestoreCachedBuffers(FRDGBuilder & GraphBuilder,FSceneUniformBuffer & SceneUniforms)
```

AST с фрагментами · строки 816–846

```
818 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RestoreCachedBuffers)
820 Объявляет — FGPUSceneResourceParameters GPUScene = {};
822 Записывает в check(GPUScenePrimitiveDataBuffer.IsValid()) GPUScene.GPUScenePrimitiveSceneData значение GraphBuilder.CreateSRV(GraphBuilder.RegisterExternalBuffer(GPUScenePrimitiveDataBuffer))
825 Записывает в check(GPUSceneLightmapDataBuffer.IsValid()) GPUScene.GPUSceneLightmapData значение GraphBuilder.CreateSRV(GraphBuilder.RegisterExternalBuffer(GPUSceneLightmapDataBuffer))
828 Записывает в check(GPUSceneInstanceDataBuffer.IsValid()) GPUScene.GPUSceneInstanceSceneData значение GraphBuilder.CreateSRV(GraphBuilder.RegisterExternalBuffer(GPUSceneInstanceDataBuffer))
831 Вызывает check(FMath::IsPowerOfTwo(GPUSceneInstanceDataSOAStride))
832 Записывает в GPUScene.CommonParameters.GPUSceneInstanceDataTileSizeLog2 значение FMath::FloorLog2(GPUSceneInstanceDataSOAStride)
833 Записывает в GPUScene.CommonParameters.GPUSceneInstanceDataTileSizeMask значение (1u << GPUScene.CommonParameters.GPUSceneInstanceDataTileSizeLog2) - 1u
834 Записывает в GPUScene.CommonParameters.GPUSceneInstanceDataTileStride значение FInstanceSceneShaderData::GetDataStrideInFloat4s() << GPUScene.CommonParameters.GPUSceneInstanceDataTileSizeLog2
835 Записывает в GPUScene.CommonParameters.GPUSceneFrameNumber значение 0u
836 Записывает в GPUScene.CommonParameters.GPUSceneMaxAllocatedInstanceId значение GPUSceneNumInstances
837 Записывает в GPUScene.CommonParameters.GPUSceneMaxPersistentPrimitiveIndex значение 0
839 Записывает в check(GPUSceneInstancePayloadDataBuffer.IsValid()) GPUScene.GPUSceneInstancePayloadData значение GraphBuilder.CreateSRV(GraphBuilder.RegisterExternalBuffer(GPUSceneInstancePayloadDataBuffer))
842 Записывает в check(GPUSceneLightDataBuffer.IsValid()) GPUScene.GPUSceneLightData значение GraphBuilder.CreateSRV(GraphBuilder.RegisterExternalBuffer(GPUSceneLightDataBuffer))
845 Вызывает SceneUniforms.Set(SceneUB::GPUScene, GPUScene)
```

<a id="sym-245739"></a>

## GPULightmass::FCachedRayTracingSceneData::~FCachedRayTracingSceneData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 848 · function

```
GPULightmass::FCachedRayTracingSceneData::~FCachedRayTracingSceneData()
```

AST · строки 848–860

```
851 Перебор — for (FRayTracingSBTAllocation* SBTAllocation : StaticSBTAllocations)
853   Вызывает RaytracingSBT.FreeStaticRange(SBTAllocation)
856 Вызывает RaytracingSBT.FlushAllocationsToClear(FRHICommandListImmediate::Get())
859 Вызывает FRHICommandListImmediate::Get().EnqueueLambda([OwnedRayTracingInstanceTransforms = MoveTemp(OwnedRayTracingInstanceTransforms)](FRHICommandList&){})
```

<a id="sym-245740"></a>

## GPULightmass::FCachedRayTracingSceneData::~FCachedRayTracingSceneData::__anond268e5c90202

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 859 · function

```
GPULightmass::FCachedRayTracingSceneData::~FCachedRayTracingSceneData::__anond268e5c90202(FRHICommandList&)
```

Лямбда AST · строки 859–859

```
859 Захват лямбды — [OwnedRayTracingInstanceTransforms = MoveTemp(OwnedRayTracingInstanceTransforms)]
859 Пустое тело функции.
```

<a id="sym-245741"></a>

## GPULightmass::SHADER_PARAMETER_STRUCT_REF

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 863 · function

```
FRayTracingSceneBuildPassParams, GPULightmass::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

Границы Ctags с фрагментами · строки 863–1454

```
869 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SetupRayTracingScene)
872 Вызывает SceneUniforms.GetBuffer(GraphBuilder)
874 Ветка препроцессора — #if RHI_RAYTRACING
876   Объявляет — bool bBuildAll = true;
877   Вызывает GRayTracingGeometryManager->ProcessBuildRequests(GraphBuilder.RHICmdList, bBuildAll)
880 Если (CachedRayTracingScene.IsValid())
882   Вызывает CachedRayTracingScene->RestoreCachedBuffers(GraphBuilder, SceneUniforms)
884 Иначе
886   Записывает в CachedRayTracingScene значение MakeUnique<FCachedRayTracingSceneData>()
888   Вызывает CachedRayTracingScene->SetupViewAndSceneUniformBufferFromSceneRenderState(GraphBuilder, *this, SceneUniforms)
889   Вызывает CachedRayTracingScene->SetupFromSceneRenderState(*this)
891   Вызывает CalculateDistributionPrefixSumForAllLightmaps()
895 Если (LODIndex == INDEX_NONE)
897   Цикл — for (int32 NonEmptyLODIndex = 0; NonEmptyLODIndex < MAX_STATIC_MESH_LODS; NonEmptyLODIndex++)
899     Если (CachedRayTracingScene->RayTracingGeometryInstancesPerLOD[NonEmptyLODIndex].Num() > 0)
901       Записывает в LODIndex значение NonEmptyLODIndex
902       Выходит из ближайшего цикла или switch — break;
907 Ветка препроцессора — #if 0 // Debug: verify cached ray tracing scene has up-to-date shader bindings
908   Объявляет — TUniquePtr<FCachedRayTracingSceneData> VerificationRayTracingScene = MakeUnique<FCachedRayTracingSceneData>();
909   Вызывает VerificationRayTracingScene->SetupFromSceneRenderState(*this)
911   Вызывает check(CachedRayTracingScene->VisibleRayTracingMeshCommands.Num() == VerificationRayTracingScene->VisibleRayTracingMeshCommands.Num())
912   Вызывает check(CachedRayTracingScene->MeshCommandStorage.Num() == VerificationRayTracingScene->MeshCommandStorage.Num())
914   Цикл — for (int32 CommandIndex = 0; CommandIndex < CachedRayTracingScene->VisibleRayTracingMeshCommands.Num(); CommandIndex++)
916     Объявляет — const FVisibleRayTracingMeshCommand& VisibleMeshCommand = CachedRayTracingScene->VisibleRayTracingMeshCommands[CommandIndex];
917     Объявляет — const FRayTracingMeshCommand& MeshCommand = *VisibleMeshCommand.RayTracingMeshCommand;
918     Объявляет — const FRayTracingMeshCommand& VerificationMeshCommand = *VerificationRayTracingScene->VisibleRayTracingMeshCommands[CommandIndex].RayTracingMeshCommand;
919     Вызывает check(MeshCommand.ShaderBindings.GetDynamicInstancingHash() == VerificationMeshCommand.ShaderBindings.GetDynamicInstancingHash())
920     Вызывает MeshCommand.ShaderBindings.MatchesForDynamicInstancing(VerificationMeshCommand.ShaderBindings)
924 Объявляет — FSceneViewFamily ViewFamily(FSceneViewFamily::ConstructionValues( nullptr, nullptr, FEngineShowFlags(ESFIM_Game)) .SetTime(FGameTime()));
930 Объявляет — const FIntRect ViewRect(FIntPoint(0, 0), FIntPoint(GPreviewLightmapPhysicalTileSize, GPreviewLightmapPhysicalTileSize));
933 Объявляет — FSceneViewInitOptions ViewInitOptions;
934 Записывает в ViewInitOptions.ViewFamily значение &ViewFamily
935 Вызывает ViewInitOptions.SetViewRectangle(ViewRect)
936 Записывает в ViewInitOptions.ViewOrigin значение FVector::ZeroVector
937 Записывает в ViewInitOptions.ViewRotationMatrix значение FMatrix::Identity
938 Записывает в ViewInitOptions.ProjectionMatrix значение FCanvas::CalcBaseTransform2D(GPreviewLightmapPhysicalTileSize, GPreviewLightmapPhysicalTileSize)
939 Записывает в ViewInitOptions.BackgroundColor значение FLinearColor::Black
940 Записывает в ViewInitOptions.OverlayColor значение FLinearColor::White
942 Записывает в ReferenceView значение MakeShared<FViewInfo>(ViewInitOptions)
943 Объявляет — FViewInfo& View = *ReferenceView;
944 Вызывает ViewFamily.Views.Add(ReferenceView.Get())
945 Записывает в View.ViewRect значение View.UnscaledViewRect
948 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SetupViewBuffers)
951 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SetupUniformBufferParameters)
954 Записывает в View.CachedViewUniformShaderParameters значение MakeUnique<FViewUniformShaderParameters>()
956 Объявляет — FBox UnusedVolumeBounds[TVC_MAX];
957 Вызывает View.SetupUniformBufferParameters( UnusedVolumeBounds, TVC_MAX, *View.CachedViewUniformShaderParameters)
962 Если (LightSceneRenderState.SkyLight.IsSet())
964   Записывает в View.CachedViewUniformShaderParameters->SkyIrradianceEnvironmentMap значение LightSceneRenderState.SkyLight->SkyIrradianceEnvironmentMap.SRV
966 Иначе
968   Записывает в View.CachedViewUniformShaderParameters->SkyIrradianceEnvironmentMap значение GIdentityPrimitiveBuffer.SkyIrradianceEnvironmentMapSRV
971 Записывает в View.ViewUniformBuffer значение TUniformBufferRef<FViewUniformShaderParameters>::CreateUniformBufferImmediate(*View.CachedViewUniformShaderParameters, UniformBuffer_SingleFrame)
974 Записывает в const_cast<TRange<int32>&>(View.DynamicPrimitiveCollector.GetPrimitiveIdRange()) значение TRange<int32>(0, FMath::Max(StaticMeshInstanceRenderStates.Elements.Num(), FMath::Max(InstanceGroupRenderStates.Elements.Num(), LandscapeRenderStates.Elements.Num())) )
977 Вызывает View.DynamicPrimitiveCollector.Commit()
981 Если ((LODIndex == INDEX_NONE || CachedRayTracingScene->RayTracingGeometryInstancesPerLOD[LODIndex].Num() == 0) && LandscapeRenderStates.Elements.Num() == 0)
983   Возвращает false
986 Ветка препроцессора — #if RHI_RAYTRACING
989   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RayTracingScene)
991   Объявляет — FRayTracingSceneBuildPassParams* PassParameters = GraphBuilder.AllocParameters<FRayTracingSceneBuildPassParams>();
992   Записывает в PassParameters->View значение ReferenceView->ViewUniformBuffer
993   Записывает в PassParameters->Scene значение SceneUniforms.GetBuffer(GraphBuilder)
995   Вызывает SCOPED_DRAW_EVENTF(GraphBuilder.RHICmdList, GPULightmassUpdateRayTracingScene, TEXT("GPULightmass UpdateRayTracingScene %d Instances"), StaticMeshInstanceRenderStates.Elements.Num())
997   Объявляет — TArray<FRayTracingGeometryInstance, SceneRenderingAllocator>& RayTracingGeometryInstances = GraphBuilder.AllocArray<FRayTracingGeometryInstance>();
998   Если (LODIndex != INDEX_NONE)
1000     Вызывает RayTracingGeometryInstances.Append(CachedRayTracingScene->RayTracingGeometryInstancesPerLOD[LODIndex])
1003   Объявляет — uint32 RayTracingNumSegments = LODIndex != INDEX_NONE ? CachedRayTracingScene->RayTracingNumSegmentsPerLOD[LODIndex] : 0;
1004   Объявляет — FRayTracingShaderBindingTable& RayTracingSBT = CachedRayTracingScene->RaytracingSBT;
1005   Вызывает RayTracingSBT.ResetDynamicAllocationData()
1007   Объявляет — int32 LandscapeStartOffset = RayTracingGeometryInstances.Num();
1008   Перебор — for (FLandscapeRenderState& Landscape : LandscapeRenderStates.Elements)
1010     Цикл — for (int32 SubY = 0; SubY < Landscape.NumSubsections; SubY++)
1012       Цикл — for (int32 SubX = 0; SubX < Landscape.NumSubsections; SubX++)
1014         Вызывает RayTracingGeometryInstances.AddDefaulted(1)
1019   Объявляет — FRayTracingShaderBindingDataOneFrameArray DynamicRTShaderBindings;
1020   Объявляет — FDynamicRayTracingMeshCommandStorage DynamicRayTracingMeshCommandStorage;
1022   Объявляет — TArray<TUniquePtr<FMatrix>> LandscapeTransforms;
1025   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Landscapes)
1027   Объявляет — int32 NumLandscapeInstances = 0;
1029   Цикл — for (int32 LandscapeIndex = 0; LandscapeIndex < LandscapeRenderStates.Elements.Num(); LandscapeIndex++)
1031     Объявляет — FLandscapeRenderState& Landscape = LandscapeRenderStates.Elements[LandscapeIndex];
1033     Цикл — for (int32 SubY = 0; SubY < Landscape.NumSubsections; SubY++)
1035       Цикл — for (int32 SubX = 0; SubX < Landscape.NumSubsections; SubX++)
1037         Объявляет — const int8 SubSectionIdx = SubX + SubY * Landscape.NumSubsections;
1038         Объявляет — uint32 NumPrimitives = FMath::Square(Landscape.SubsectionSizeVerts - 1) * 2;
1040         Объявляет — int32 InstanceIndex = LandscapeStartOffset + NumLandscapeInstances;
1041         Операция — NumLandscapeInstances++
1043         Если (!Landscape.SectionRayTracingStates[SubSectionIdx].IsValid())
1045           Объявляет — FRayTracingGeometryInitializer GeometryInitializer;
1046           Записывает в GeometryInitializer.IndexBuffer значение Landscape.SharedBuffers->ZeroOffsetIndexBuffers[0]->IndexBufferRHI
1047           Записывает в GeometryInitializer.TotalPrimitiveCount значение NumPrimitives
1048           Записывает в GeometryInitializer.GeometryType значение RTGT_Triangles
1049           Записывает в GeometryInitializer.bFastBuild значение false
1050           Записывает в GeometryInitializer.bAllowUpdate значение false
1052           Объявляет — FRayTracingGeometrySegment Segment;
1053           Записывает в Segment.VertexBuffer значение nullptr
1054           Записывает в Segment.VertexBufferStride значение sizeof(FVector3f)
1055           Записывает в Segment.VertexBufferElementType значение VET_Float3
1056           Записывает в Segment.MaxVertices значение FMath::Square(Landscape.SubsectionSizeVerts)
1057           Записывает в Segment.NumPrimitives значение NumPrimitives
1058           Вызывает GeometryInitializer.Segments.Add(Segment)
1060           Записывает в Landscape.SectionRayTracingStates[SubSectionIdx] значение MakeUnique<FLandscapeRenderState::FLandscapeSectionRayTracingState>()
1061           Вызывает Landscape.SectionRayTracingStates[SubSectionIdx]->Geometry.SetInitializer(GeometryInitializer)
1062           Вызывает Landscape.SectionRayTracingStates[SubSectionIdx]->Geometry.InitResource(GraphBuilder.RHICmdList)
1064           Объявляет — FRayTracingDynamicGeometryUpdateManager& DynamicGeometryUpdateManager = *GraphBuilder.AllocObject<FRayTracingDynamicGeometryUpdateManager>();
1066           Объявляет — TArray<FMeshBatch> MeshBatches = Landscape.GetMeshBatchesForGBufferRendering(0);
1068           Объявляет — FLandscapeVertexFactoryMVFParameters UniformBufferParams;
1069           Записывает в UniformBufferParams.SubXY значение FIntPoint(SubX, SubY)
1070           Записывает в Landscape.SectionRayTracingStates[SubSectionIdx]->UniformBuffer значение FLandscapeVertexFactoryMVFUniformBufferRef::CreateUniformBufferImmediate(UniformBufferParams, UniformBuffer_MultiFrame)
1072           Объявляет — FLandscapeBatchElementParams& BatchElementParams = *(FLandscapeBatchElementParams*)MeshBatches[0].Elements[0].UserData;
1073           Записывает в BatchElementParams.LandscapeVertexFactoryMVFUniformBuffer значение Landscape.SectionRayTracingStates[SubSectionIdx]->UniformBuffer
1075           Записывает в MeshBatches[0].Elements[0].IndexBuffer значение Landscape.SharedBuffers->ZeroOffsetIndexBuffers[0]
1076           Записывает в MeshBatches[0].Elements[0].FirstIndex значение 0
1077           Записывает в MeshBatches[0].Elements[0].NumPrimitives значение NumPrimitives
1078           Записывает в MeshBatches[0].Elements[0].MinVertexIndex значение 0
1079           Записывает в MeshBatches[0].Elements[0].MaxVertexIndex значение 0
1081           Записывает в MeshBatches[0].Elements[0].DynamicPrimitiveIndex значение LandscapeIndex
1082           Обновляет MeshBatches[0].Elements[0].DynamicPrimitiveIndex операцией += с StaticMeshInstanceRenderStates.Elements.Num()
1083           Обновляет MeshBatches[0].Elements[0].DynamicPrimitiveIndex операцией += с InstanceGroupRenderStates.Elements.Num()
1085           Перебор — for (FMeshBatch& MeshBatch : MeshBatches)
1088             Записывает в MeshBatch.MaterialRenderProxy значение UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy()
1091           Объявляет — FRayTracingDynamicGeometryUpdateParams UpdateParams;
1092           Записывает в UpdateParams.MeshBatchesView значение MeshBatches
1093           Записывает в UpdateParams.NumVertices значение (uint32)FMath::Square(Landscape.SubsectionSizeVerts)
1094           Записывает в UpdateParams.VertexBufferSize значение (uint32)FMath::Square(Landscape.SubsectionSizeVerts) * (uint32)sizeof(FVector3f)
1095           Записывает в UpdateParams.NumTriangles значение (uint32)FMath::Square(Landscape.SubsectionSizeVerts - 1) * 2
1096           Записывает в UpdateParams.Geometry значение &Landscape.SectionRayTracingStates[SubSectionIdx]->Geometry
1097           Записывает в UpdateParams.Buffer значение &Landscape.SectionRayTracingStates[SubSectionIdx]->RayTracingDynamicVertexBuffer
1098           Записывает в UpdateParams.bApplyWorldPositionOffset значение false
1100           Вызывает DynamicGeometryUpdateManager.AddDynamicGeometryToUpdate( GraphBuilder.RHICmdList, Landscape.ComponentUObject->GetWorld()->Scene->GetRenderScene(), ReferenceView.Get(), nullptr, UpdateParams, StaticMeshInstanceRenderStates.Elements.Num() + InstanceGroupRenderStates.Elements.Num() + LandscapeIndex )
1109           Вызывает DynamicGeometryUpdateManager.ScheduleUpdates(GraphBuilder, /*bUseTracingFeedback*/ false)
1111           Объявляет — FRDGBufferRef DynamicGeometryScratchBuffer;
1112           Вызывает DynamicGeometryUpdateManager.AddDynamicGeometryUpdatePass( GraphBuilder, ERDGPassFlags::Compute, SceneUniforms.GetBuffer(GraphBuilder), ERHIPipeline::Graphics, DynamicGeometryScratchBuffer)
1121           Вызывает Landscape.SectionRayTracingStates[SubSectionIdx]->RayTracingDynamicVertexBuffer.Release()
1124         Объявляет — TArray<FMeshBatch> MeshBatches = Landscape.GetMeshBatchesForGBufferRendering(0);
1125         Вызывает ensure(MeshBatches.Num() == 1)
1127         Объявляет — const uint32 SegmentCount = Landscape.SectionRayTracingStates[SubSectionIdx]->Geometry.GetInitializer().Segments.Num();
1128         Объявляет — FRayTracingSBTAllocation* SBTAllocation = RayTracingSBT.AllocateDynamicRange(ERayTracingShaderBindingLayerMask::Base, SegmentCount);
1129         Обновляет RayTracingNumSegments операцией += с SegmentCount
1131         Объявляет — const FRayTracingGeometry& RayTracingGeometry = Landscape.SectionRayTracingStates[SubSectionIdx]->Geometry;
1133         Объявляет — FRayTracingGeometryInstance& RayTracingInstance = RayTracingGeometryInstances[InstanceIndex];
1134         Записывает в RayTracingInstance.GeometryRHI значение RayTracingGeometry.GetRHI()
1135         Записывает в RayTracingInstance.Transforms значение MakeArrayView(GraphBuilder.AllocObject<FMatrix>(Landscape.LocalToWorld), 1)
1136         Записывает в RayTracingInstance.NumTransforms значение 1
1137         Записывает в RayTracingInstance.InstanceContributionToHitGroupIndex значение SBTAllocation->GetInstanceContributionToHitGroupIndex(ERayTracingShaderBindingLayer::Base)
1138         Записывает в RayTracingInstance.DefaultUserData значение (uint32)(StaticMeshInstanceRenderStates.Elements.Num() + InstanceGroupRenderStates.Elements.Num() + LandscapeIndex)
1140         Объявляет — FLandscapeBatchElementParams& BatchElementParams = *(FLandscapeBatchElementParams*)MeshBatches[0].Elements[0].UserData;
1141         Записывает в BatchElementParams.LandscapeVertexFactoryMVFUniformBuffer значение Landscape.SectionRayTracingStates[SubSectionIdx]->UniformBuffer
1143         Записывает в MeshBatches[0].Elements[0].IndexBuffer значение Landscape.SharedBuffers->ZeroOffsetIndexBuffers[0]
1144         Записывает в MeshBatches[0].Elements[0].FirstIndex значение 0
1145         Записывает в MeshBatches[0].Elements[0].NumPrimitives значение NumPrimitives
1146         Записывает в MeshBatches[0].Elements[0].MinVertexIndex значение 0
1147         Записывает в MeshBatches[0].Elements[0].MaxVertexIndex значение 0
1149         Перебор — for (const FMeshBatch& MeshBatch : MeshBatches)
1151           Объявляет — FDynamicRayTracingMeshCommandContext CommandContext(DynamicRayTracingMeshCommandStorage, DynamicRTShaderBindings, RayTracingInstance.GeometryRHI, MeshBatch.SegmentIndex, RayTracingGeometry.GetInitializer().bAllowUpdate, SBTAllocation);
1152           Объявляет — FLightmapRayTracingMeshProcessor RayTracingMeshProcessor(&CommandContext);
1154           Вызывает RayTracingMeshProcessor.AddMeshBatch(MeshBatch, 1, nullptr)
1157         Объявляет — FRayTracingMaskAndStatus RayTracingMaskAndStatus;
1158         Вызывает RayTracingMaskAndStatus.UpdateInstanceMaskAndStatus(FeatureLevel, MeshBatches)
1160         Если (RayTracingMaskAndStatus.bAllSegmentsUnlit)
1162           Записывает в RayTracingInstance.Mask значение 0
1164         Иначе
1166           Записывает в RayTracingInstance.Mask значение RayTracingMaskAndStatus.InstanceMask
1169         Если (RayTracingMaskAndStatus.bAllSegmentsOpaque)
1171           Обновляет RayTracingInstance.Flags операцией |= с ERayTracingInstanceFlags::ForceOpaque
1178   Если (IsRayTracingEnabled())
1180     Вызывает SCOPED_GPU_MASK(GraphBuilder.RHICmdList, FRHIGPUMask::All())
1182     Объявляет — FRayTracingInstanceBufferBuilder RayTracingInstanceBufferBuilder;
1183     Вызывает RayTracingInstanceBufferBuilder.Init(RayTracingGeometryInstances, View.ViewMatrices.GetPreViewTranslation())
1186     Объявляет — FRayTracingSceneInitializer Initializer;
1187     Записывает в Initializer.DebugName значение FName(TEXT("LightmapRendererRayTracingScene"))
1188     Записывает в Initializer.MaxNumInstances значение RayTracingInstanceBufferBuilder.GetMaxNumInstances()
1189     Записывает в Initializer.BuildFlags значение ERayTracingAccelerationStructureFlags::FastTrace
1191     Записывает в RayTracingScene значение RHICreateRayTracingScene(MoveTemp(Initializer))
1194     Объявляет — const FRayTracingSceneInitializer& SceneInitializer = RayTracingScene->GetInitializer();
1196     Объявляет — FRayTracingAccelerationStructureSize SizeInfo = RHICalcRayTracingSceneSize(SceneInitializer);
1198     Объявляет — const FRHIBufferCreateDesc SceneCreateDesc = FRHIBufferCreateDesc::Create(TEXT("LightmassRayTracingSceneBuffer"), SizeInfo.ResultSize, 0, EBufferUsageFlags::AccelerationStructure) .SetInitialState(ERHIAccess::BVHWrite);
1202     Записывает в RayTracingSceneBuffer значение GraphBuilder.RHICmdList.CreateBuffer(SceneCreateDesc)
1203     Записывает в RayTracingSceneSRV значение GraphBuilder.RHICmdList.CreateShaderResourceView(FShaderResourceViewInitializer(RayTracingSceneBuffer, RayTracingScene, 0))
1205     Объявляет — const FRHIBufferCreateDesc ScratchCreateDesc = FRHIBufferCreateDesc::Create(TEXT("LightmassRayTracingScratchBuffer"), SizeInfo.BuildScratchSize, GRHIRayTracingScratchBufferAlignment, EBufferUsageFlags::StructuredBuffer | EBufferUsageFlags::RayTracingScratch) .SetInitialState(ERHIAccess::UAVCompute);
1209     Объявляет — FBufferRHIRef ScratchBuffer = GraphBuilder.RHICmdList.CreateBuffer(ScratchCreateDesc);
1211     Объявляет — FRWBufferStructured InstanceBuffer;
1212     Вызывает InstanceBuffer.Initialize(GraphBuilder.RHICmdList, TEXT("LightmassRayTracingInstanceBuffer"), GRHIRayTracingInstanceDescriptorSize, SceneInitializer.MaxNumInstances)
1214     Объявляет — FRWBufferStructured HitGroupContributionsBuffer;
1216     Если (GRHIGlobals.RayTracing.RequiresSeparateHitGroupContributionsBuffer)
1218       Вызывает HitGroupContributionsBuffer.Initialize(GraphBuilder.RHICmdList, TEXT("LightmassRayTracingHitGroupBuffer"), 4, SceneInitializer.MaxNumInstances)
1221     Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("GPULM::RayTracingBuildScene"), PassParameters, ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, [ RayTracingScene = RayTracingScene, RayTracingSceneBuffer = RayTracingSceneBuffer, ScratchBuffer = ScratchBuffer, MaxNumInstances = SceneInitializer.MaxNumInstances, InstanceBufferUAV = InstanceBuffer.UAV, InstanceBufferRHI = InstanceBuffer.Buffer, bRequiresSeparateHitGroupContributionsBuffer = GRHIGlobals.RayTracing.RequiresSeparateHitGroupContributionsBuffer, HitGroupContributionsBufferUAV = HitGroupContributionsBuffer.UAV, HitGroupContributionsBufferRHI = HitGroupContributionsBuffer.Buffer, RayTracingInstanceBufferBuilder = MoveTemp(RayTracingInstanceBufferBuilder)](FRHICommandListImmediate& RHICmdList) mutable { RayTracingInstanceBufferBuilder.FillRayTracingInstanceUploadBuffer(RHICmdList); RayTracingInstanceBufferBuilder.FillAccelerationStructureAddressesBuffer(RHICmdList); RayTracingInstanceBufferBuilder.BuildRayTracingInstanceBuffer( RHICmdList, nullptr, nullptr, nullptr, InstanceBufferUAV, bRequiresSeparateHitGroupContributionsBuffer ? HitGroupContributionsBufferUAV : nullptr, MaxNumInstances, nullptr, false, nullptr, 0, nullptr); FRayTracingSceneBuildParams BuildParams; BuildParams.Scene = RayTracingScene; BuildParams.ScratchBuffer = ScratchBuffer; BuildParams.ScratchBufferOffset = 0; BuildParams.InstanceBuffer = InstanceBufferRHI; BuildParams.InstanceBufferOffset = 0; if (bRequiresSeparateHitGroupContributionsBuffer) { BuildParams.HitGroupContributionsBuffer = HitGroupContributionsBufferRHI; BuildParams.HitGroupContributionsBufferOffset = 0; } BuildParams.ReferencedGeometries = RayTracingInstanceBufferBuilder.GetReferencedGeometries(); BuildParams.NumInstances = RayTracingInstanceBufferBuilder.GetMaxNumInstances(); RHICmdList.BindAccelerationStructureMemory(RayTracingScene, RayTracingSceneBuffer, 0); RHICmdList.BuildAccelerationStructure(BuildParams); })
1275     Вызывает GraphBuilder.RHICmdList.EnqueueLambda([LandscapeTransforms = MoveTemp(LandscapeTransforms)](FRHICommandList&){})
1277     Объявляет — FRayTracingPipelineStateInitializer PSOInitializer;
1279     Записывает в PSOInitializer.MaxPayloadSizeInBytes значение GetRayTracingPayloadTypeMaxSize(ERayTracingPayloadType::GPULightmass)
1281     Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(FeatureLevel);
1283     Объявляет — TArray<FRHIRayTracingShader*> RayGenShaderTable;
1285     Объявляет — FLightmapPathTracingRGS::FPermutationDomain PermutationVector;
1286     Вызывает PermutationVector.Set<FLightmapPathTracingRGS::FUseFirstBounceRayGuiding>(Settings->bUseIrradianceCaching && Settings->bUseFirstBounceRayGuiding)
1287     Вызывает PermutationVector.Set<FLightmapPathTracingRGS::FUseIrradianceCaching>(Settings->bUseIrradianceCaching)
1288     Вызывает PermutationVector.Set<FLightmapPathTracingRGS::FUseICBackfaceDetection>(Settings->bUseIrradianceCaching && Settings->bUseIrradianceCacheBackfaceDetection)
1289     Вызывает RayGenShaderTable.Add(GlobalShaderMap->GetShader<FLightmapPathTracingRGS>(PermutationVector).GetRayTracingShader())
1292     Вызывает RayGenShaderTable.Add(GlobalShaderMap->GetShader<FStationaryLightShadowTracingRGS>().GetRayTracingShader())
1294     Объявляет — FStaticShadowDepthMapTracingRGS::FPermutationDomain PermutationVector;
1295     Вызывает PermutationVector.Set<FStaticShadowDepthMapTracingRGS::FLightType>(0)
1296     Вызывает RayGenShaderTable.Add(GlobalShaderMap->GetShader<FStaticShadowDepthMapTracingRGS>(PermutationVector).GetRayTracingShader())
1297     Вызывает PermutationVector.Set<FStaticShadowDepthMapTracingRGS::FLightType>(1)
1298     Вызывает RayGenShaderTable.Add(GlobalShaderMap->GetShader<FStaticShadowDepthMapTracingRGS>(PermutationVector).GetRayTracingShader())
1299     Вызывает PermutationVector.Set<FStaticShadowDepthMapTracingRGS::FLightType>(2)
1300     Вызывает RayGenShaderTable.Add(GlobalShaderMap->GetShader<FStaticShadowDepthMapTracingRGS>(PermutationVector).GetRayTracingShader())
1303     Объявляет — FVolumetricLightmapPathTracingRGS::FPermutationDomain PermutationVector;
1304     Вызывает PermutationVector.Set<FVolumetricLightmapPathTracingRGS::FUseIrradianceCaching>(Settings->bUseIrradianceCaching)
1305     Вызывает RayGenShaderTable.Add(GlobalShaderMap->GetShader<FVolumetricLightmapPathTracingRGS>(PermutationVector).GetRayTracingShader())
1307     Вызывает PSOInitializer.SetRayGenShaderTable(RayGenShaderTable)
1309     Объявляет — EShaderPlatform ShaderPlatform = View.GetShaderPlatform();
1311     Объявляет — auto DefaultClosestHitShader = GetGPULightmassDefaultOpaqueHitShader(GlobalShaderMap);
1312     Объявляет — TArray<FRHIRayTracingShader*> RayTracingHitGroupLibrary;
1313     Вызывает FShaderMapResource::GetRayTracingHitGroupLibrary(ShaderPlatform, RayTracingHitGroupLibrary, DefaultClosestHitShader)
1315     Объявляет — FRHIRayTracingShader* HiddenMaterialShader = GetGPULightmassDefaultHiddenHitShader(View.ShaderMap);
1316     Вызывает RayTracingHitGroupLibrary.Add(HiddenMaterialShader)
1318     Вызывает PSOInitializer.SetHitGroupTable(RayTracingHitGroupLibrary)
1320     Объявляет — FRHIRayTracingShader* MissTable[] = { GetGPULightmassDefaultMissShader(GlobalShaderMap) };
1321     Вызывает PSOInitializer.SetMissShaderTable(MissTable)
1323     Записывает в RayTracingPipelineState значение PipelineStateCache::GetAndOrCreateRayTracingPipelineState(GraphBuilder.RHICmdList, PSOInitializer)
1325     Вызывает RayTracingSBT.ResetStaticAllocationLock()
1327     Записывает в SBT значение RayTracingSBT.AllocateTransientRHI(GraphBuilder.RHICmdList, ERayTracingShaderBindingMode::RTPSO, ERayTracingHitGroupIndexingMode::Allow, PSOInitializer.GetMaxLocalBindingDataSize())
1329     Объявляет — const int32 HiddenMaterialIndex = FindRayTracingHitGroupIndex(RayTracingPipelineState, HiddenMaterialShader, true);
1331     Объявляет — TUniquePtr<FRayTracingLocalShaderBindingWriter> BindingWriter = MakeUnique<FRayTracingLocalShaderBindingWriter>();
1334     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SetRayTracingShaderBindings)
1336     Если (LODIndex != INDEX_NONE)
1338       Перебор — for (const FRayTracingShaderBindingData& ShaderBindingData : CachedRayTracingScene->ShaderBindingsPerLOD[LODIndex])
1340         Объявляет — const FRayTracingMeshCommand& MeshCommand = *ShaderBindingData.RayTracingMeshCommand;
1342         Объявляет — const int32 MaterialShaderIndex = MeshCommand.bDecal ? HiddenMaterialIndex : MeshCommand.MaterialShaderIndex;
1344         Вызывает MeshCommand.SetRayTracingShaderBindingsForHitGroup(BindingWriter.Get(), View.ViewUniformBuffer, PRAGMA_DISABLE_DEPRECATION_WARNINGS SceneUniforms.GetBufferRHI(GraphBuilder), PRAGMA_ENABLE_DEPRECATION_WARNINGS nullptr, ShaderBindingData.SBTRecordIndex + RAY_TRACING_SHADER_SLOT_MATERIAL, ShaderBindingData.RayTracingGeometry, MeshCommand.GeometrySegmentIndex, MaterialShaderIndex, ERayTracingLocalShaderBindingType::Transient)
1356         Вызывает MeshCommand.SetRayTracingShaderBindingsForHitGroup(BindingWriter.Get(), View.ViewUniformBuffer, PRAGMA_DISABLE_DEPRECATION_WARNINGS SceneUniforms.GetBufferRHI(GraphBuilder), PRAGMA_ENABLE_DEPRECATION_WARNINGS nullptr, ShaderBindingData.SBTRecordIndex + RAY_TRACING_SHADER_SLOT_SHADOW, ShaderBindingData.RayTracingGeometry, MeshCommand.GeometrySegmentIndex, MaterialShaderIndex, ERayTracingLocalShaderBindingType::Transient)
1370     Перебор — for (const FRayTracingShaderBindingData& ShaderBindingData : DynamicRTShaderBindings)
1372       Объявляет — const FRayTracingMeshCommand& MeshCommand = *ShaderBindingData.RayTracingMeshCommand;
1374       Объявляет — const int32 MaterialShaderIndex = MeshCommand.bDecal ? HiddenMaterialIndex : MeshCommand.MaterialShaderIndex;
1376       Вызывает MeshCommand.SetRayTracingShaderBindingsForHitGroup(BindingWriter.Get(), View.ViewUniformBuffer, PRAGMA_DISABLE_DEPRECATION_WARNINGS SceneUniforms.GetBufferRHI(GraphBuilder), PRAGMA_ENABLE_DEPRECATION_WARNINGS nullptr, ShaderBindingData.SBTRecordIndex + RAY_TRACING_SHADER_SLOT_MATERIAL, ShaderBindingData.RayTracingGeometry, MeshCommand.GeometrySegmentIndex, MaterialShaderIndex, ERayTracingLocalShaderBindingType::Transient)
1388       Вызывает MeshCommand.SetRayTracingShaderBindingsForHitGroup(BindingWriter.Get(), View.ViewUniformBuffer, PRAGMA_DISABLE_DEPRECATION_WARNINGS SceneUniforms.GetBufferRHI(GraphBuilder), PRAGMA_ENABLE_DEPRECATION_WARNINGS nullptr, ShaderBindingData.SBTRecordIndex + RAY_TRACING_SHADER_SLOT_SHADOW, ShaderBindingData.RayTracingGeometry, MeshCommand.GeometrySegmentIndex, MaterialShaderIndex, ERayTracingLocalShaderBindingType::Transient)
1401     Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("GPULM::SetRayTracingBindings"), PassParameters, ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, [BindingWriter = MoveTemp(BindingWriter), RayTracingPipelineState = RayTracingPipelineState, SBT = SBT](FRHICommandListImmediate& RHICmdList) mutable { uint32 NumTotalBindings = 0; for (const FRayTracingLocalShaderBindingWriter::FChunk* Chunk = BindingWriter->GetFirstChunk(); Chunk; Chunk = Chunk->Next) { NumTotalBindings += Chunk->Num; } FConcurrentLinearBulkObjectAllocator Allocator; const uint32 MergedBindingsSize = sizeof(FRayTracingLocalShaderBindings) * NumTotalBindings; FRayTracingLocalShaderBindings* MergedBindings = static_cast<FRayTracingLocalShaderBindings*>(RHICmdList.Bypass() ? Allocator.Malloc(MergedBindingsSize, alignof(FRayTracingLocalShaderBindings)) : RHICmdList.Alloc(MergedBindingsSize, alignof(FRayTracingLocalShaderBindings))); uint32 MergedBindingIndex = 0; for (const FRayTracingLocalShaderBindingWriter::FChunk* Chunk = BindingWriter->GetFirstChunk(); Chunk; Chunk = Chunk->Next) { const uint32 Num = Chunk->Num; for (uint32_t i = 0; i < Num; ++i) { MergedBindings[MergedBindingIndex] = Chunk->Bindings[i]; MergedBindingIndex++; } } const bool bCopyDataToInlineStorage = false; // Storage is already allocated from RHICmdList, no extra copy necessary RHICmdList.SetRayTracingHitGroups( SBT, RayTracingPipelineState, NumTotalBindings, MergedBindings, bCopyDataToInlineStorage); // there is only one miss shader, so it must be at index 0 by definition RHICmdList.SetRayTracingMissShader(SBT, 0, RayTracingPipelineState, 0 /* ShaderIndexInPipeline */, 0, nullptr, 0); RHICmdList.CommitShaderBindingTable(SBT); // Move the ray tracing binding container ownership to the command list, so that memory will be // released on the RHI thread timeline, after the commands that reference it are processed. // TUniquePtr<> auto destructs when exiting the lambda RHICmdList.EnqueueLambda([BindingWriter = MoveTemp(BindingWriter)](FRHICommandListImmediate&) {}); })
1453 Возвращает true
```

<a id="sym-245742"></a>

## GPULightmass::SHADER_PARAMETER_STRUCT_REF::__anond268e5c90302

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 1236 · function

```
GPULightmass::SHADER_PARAMETER_STRUCT_REF::__anond268e5c90302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1236–1272

```
1225 Захват лямбды — [ RayTracingScene = RayTracingScene, RayTracingSceneBuffer = RayTracingSceneBuffer, ScratchBuffer = ScratchBuffer, MaxNumInstances = SceneInitializer.MaxNumInstances, InstanceBufferUAV = InstanceBuffer.UAV, InstanceBufferRHI = InstanceBuffer.Buffer, bRequiresSeparateHitGroupContributionsBuffer = GRHIGlobals.RayTracing.RequiresSeparateHitGroupContributionsBuffer, HitGroupContributionsBufferUAV = HitGroupContributionsBuffer.UAV, HitGroupContributionsBufferRHI = HitGroupContributionsBuffer.Buffer, RayTracingInstanceBufferBuilder = MoveTemp(RayTracingInstanceBufferBuilder)]
1237 Вызывает RayTracingInstanceBufferBuilder.FillRayTracingInstanceUploadBuffer(RHICmdList)
1238 Вызывает RayTracingInstanceBufferBuilder.FillAccelerationStructureAddressesBuffer(RHICmdList)
1240 Вызывает RayTracingInstanceBufferBuilder.BuildRayTracingInstanceBuffer( RHICmdList, nullptr, nullptr, nullptr, InstanceBufferUAV, bRequiresSeparateHitGroupContributionsBuffer ? HitGroupContributionsBufferUAV : nullptr, MaxNumInstances, nullptr, false, nullptr, 0, nullptr)
1254 Объявляет — FRayTracingSceneBuildParams BuildParams;
1255 Записывает в BuildParams.Scene значение RayTracingScene
1256 Записывает в BuildParams.ScratchBuffer значение ScratchBuffer
1257 Записывает в BuildParams.ScratchBufferOffset значение 0
1258 Записывает в BuildParams.InstanceBuffer значение InstanceBufferRHI
1259 Записывает в BuildParams.InstanceBufferOffset значение 0
1261 Если (bRequiresSeparateHitGroupContributionsBuffer)
1263   Записывает в BuildParams.HitGroupContributionsBuffer значение HitGroupContributionsBufferRHI
1264   Записывает в BuildParams.HitGroupContributionsBufferOffset значение 0
1267 Записывает в BuildParams.ReferencedGeometries значение RayTracingInstanceBufferBuilder.GetReferencedGeometries()
1268 Записывает в BuildParams.NumInstances значение RayTracingInstanceBufferBuilder.GetMaxNumInstances()
1270 Вызывает RHICmdList.BindAccelerationStructureMemory(RayTracingScene, RayTracingSceneBuffer, 0)
1271 Вызывает RHICmdList.BuildAccelerationStructure(BuildParams)
```

<a id="sym-245743"></a>

## GPULightmass::SHADER_PARAMETER_STRUCT_REF::__anond268e5c90402

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 1275 · function

```
GPULightmass::SHADER_PARAMETER_STRUCT_REF::__anond268e5c90402(FRHICommandList&)
```

Лямбда AST · строки 1275–1275

```
1275 Захват лямбды — [LandscapeTransforms = MoveTemp(LandscapeTransforms)]
1275 Пустое тело функции.
```

<a id="sym-245744"></a>

## GPULightmass::SHADER_PARAMETER_STRUCT_REF::__anond268e5c90502

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 1406 · function

```
GPULightmass::SHADER_PARAMETER_STRUCT_REF::__anond268e5c90502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1406–1447

```
1405 Захват лямбды — [BindingWriter = MoveTemp(BindingWriter), RayTracingPipelineState = RayTracingPipelineState, SBT = SBT]
1407 Объявляет — uint32 NumTotalBindings = 0;
1409 Цикл — for (const FRayTracingLocalShaderBindingWriter::FChunk* Chunk = BindingWriter->GetFirstChunk(); Chunk; Chunk = Chunk->Next)
1411   Обновляет NumTotalBindings операцией += с Chunk->Num
1414 Объявляет — FConcurrentLinearBulkObjectAllocator Allocator;
1416 Объявляет — const uint32 MergedBindingsSize = sizeof(FRayTracingLocalShaderBindings) * NumTotalBindings;
1417 Объявляет — FRayTracingLocalShaderBindings* MergedBindings = static_cast<FRayTracingLocalShaderBindings*>(RHICmdList.Bypass() ? Allocator.Malloc(MergedBindingsSize, alignof(FRayTracingLocalShaderBindings)) : RHICmdList.Alloc(MergedBindingsSize, alignof(FRayTracingLocalShaderBindings)));
1421 Объявляет — uint32 MergedBindingIndex = 0;
1422 Цикл — for (const FRayTracingLocalShaderBindingWriter::FChunk* Chunk = BindingWriter->GetFirstChunk(); Chunk; Chunk = Chunk->Next)
1424   Объявляет — const uint32 Num = Chunk->Num;
1425   Цикл — for (uint32_t i = 0; i < Num; ++i)
1427     Записывает в MergedBindings[MergedBindingIndex] значение Chunk->Bindings[i]
1428     Операция — MergedBindingIndex++
1432 Объявляет — const bool bCopyDataToInlineStorage = false;
1433 Вызывает RHICmdList.SetRayTracingHitGroups( SBT, RayTracingPipelineState, NumTotalBindings, MergedBindings, bCopyDataToInlineStorage)
1440 Вызывает RHICmdList.SetRayTracingMissShader(SBT, 0, RayTracingPipelineState, 0 /* ShaderIndexInPipeline */, 0, nullptr, 0)
1441 Вызывает RHICmdList.CommitShaderBindingTable(SBT)
1446 Вызывает RHICmdList.EnqueueLambda([BindingWriter = MoveTemp(BindingWriter)](FRHICommandListImmediate&) {})
```

<a id="sym-245745"></a>

## GPULightmass::SHADER_PARAMETER_STRUCT_REF::__anond268e5c90502::__anond268e5c90602

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 1446 · function

```
GPULightmass::SHADER_PARAMETER_STRUCT_REF::__anond268e5c90502::__anond268e5c90602(FRHICommandListImmediate&)
```

Лямбда AST · строки 1446–1446

```
1446 Захват лямбды — [BindingWriter = MoveTemp(BindingWriter)]
1446 Пустое тело функции.
```

<a id="sym-245746"></a>

## GPULightmass::FSceneRenderState::DestroyRayTracingScene

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 1456 · function

```
void GPULightmass::FSceneRenderState::DestroyRayTracingScene()
```

AST · строки 1456–1460

```
1458 Вызывает ReferenceView.Reset()
1459 Вызывает SBT.SafeRelease()
```

<a id="sym-245747"></a>

## GPULightmass::FSceneRenderState::CalculateDistributionPrefixSumForAllLightmaps

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 1462 · function

```
void GPULightmass::FSceneRenderState::CalculateDistributionPrefixSumForAllLightmaps()
```

AST · строки 1462–1471

```
1464 Объявляет — uint32 PrefixSum = 0;
1466 Перебор — for (FLightmapRenderState& Lightmap : LightmapRenderStates.Elements)
1468   Записывает в Lightmap.DistributionPrefixSum значение PrefixSum
1469   Обновляет PrefixSum операцией += с Lightmap.GetNumTilesAcrossAllMipmapLevels()
```

<a id="sym-245748"></a>

## GPULightmass::SHADER_PARAMETER_STRUCT_REF

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 1474 · function

```
FLightmapGBufferPassParameters, GPULightmass::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

Границы Ctags · строки 1474–1532

```
1483 Объявляет — bool bLoadingOutOfBounds = false;
1485 Если (SrcVirtualTexelPosition.X < 0)
1487   Обновляет SrcTileToLoad.X операцией -= с 1
1489   Если (SrcTileToLoad.X < 0)
1491     Записывает в bLoadingOutOfBounds значение true
1494   Обновляет SrcVirtualTexelPosition.X операцией += с GPreviewLightmapVirtualTileSize
1496 Иначе
1496   Если (SrcVirtualTexelPosition.X >= GPreviewLightmapVirtualTileSize)
1498     Обновляет SrcTileToLoad.X операцией += с 1
1500     Если (SrcTileToLoad.X >= SizeInTiles.X)
1502       Записывает в bLoadingOutOfBounds значение true
1505     Обновляет SrcVirtualTexelPosition.X операцией -= с GPreviewLightmapVirtualTileSize
1508 Если (SrcVirtualTexelPosition.Y < 0)
1510   Обновляет SrcTileToLoad.Y операцией -= с 1
1512   Если (SrcTileToLoad.Y < 0)
1514     Записывает в bLoadingOutOfBounds значение true
1517   Обновляет SrcVirtualTexelPosition.Y операцией += с GPreviewLightmapVirtualTileSize
1519 Иначе
1519   Если (SrcVirtualTexelPosition.Y >= GPreviewLightmapVirtualTileSize)
1521     Обновляет SrcTileToLoad.Y операцией += с 1
1523     Если (SrcTileToLoad.Y >= SizeInTiles.Y)
1525       Записывает в bLoadingOutOfBounds значение true
1528     Обновляет SrcVirtualTexelPosition.Y операцией -= с GPreviewLightmapVirtualTileSize
1531 Возвращает bLoadingOutOfBounds
```

<a id="sym-245749"></a>

## GPULightmass::FLightmapRenderer::RenderMeshBatchesIntoGBuffer

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 1534 · function

```
void GPULightmass::FLightmapRenderer::RenderMeshBatchesIntoGBuffer(FRHICommandList & RHICmdList,const FSceneView * View,int32 GPUScenePrimitiveId,TArray<FMeshBatch> MeshBatches,FVector4f VirtualTexturePhysicalTileCoordinateScaleAndBias,int32 RenderPassIndex,FIntPoint ScratchTilePoolOffset)
```

AST · строки 1534–1609

```
1543 Объявляет — TArray<FMeshBatch> MeshBatchesToDrawImmediately;
1544 Объявляет — TArray<FMeshBatch> MeshBatchesNeedingInstanceOffsetUpdates;
1546 Перебор — for (auto& MeshBatch : MeshBatches)
1548   Объявляет — FMeshBatchElement& Element = MeshBatch.Elements[0];
1549   Записывает в Element.DynamicPrimitiveIndex значение GPUScenePrimitiveId
1550   Если (Element.UserIndex == INDEX_NONE)
1552     Вызывает MeshBatchesToDrawImmediately.Add(MeshBatch)
1554   Иначе
1556     Вызывает MeshBatchesNeedingInstanceOffsetUpdates.Add(MeshBatch)
1560 Вызывает DrawDynamicMeshPass( *View, RHICmdList, [ View, MeshBatchesToDrawImmediately, VirtualTexturePhysicalTileCoordinateScaleAndBias, RenderPassIndex, ScratchTilePoolOffset ](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FLightmapGBufferMeshProcessor MeshProcessor(nullptr, View, DynamicMeshPassContext, VirtualTexturePhysicalTileCoordinateScaleAndBias, RenderPassIndex, ScratchTilePoolOffset); for (auto& MeshBatch : MeshBatchesToDrawImmediately) { MeshProcessor.AddMeshBatch(MeshBatch, ~0ull, nullptr); } })
1578 Перебор — for (auto& MeshBatch : MeshBatchesNeedingInstanceOffsetUpdates)
1580   Объявляет — FDynamicMeshDrawCommandStorage DynamicMeshDrawCommandStorage;
1581   Объявляет — FMeshCommandOneFrameArray VisibleMeshDrawCommands;
1582   Объявляет — FGraphicsMinimalPipelineStateSet GraphicsMinimalPipelineStateSet;
1583   Объявляет — bool NeedsShaderInitialisation;
1585   Объявляет — FDynamicPassMeshDrawListContext DynamicMeshPassContext(DynamicMeshDrawCommandStorage, VisibleMeshDrawCommands, GraphicsMinimalPipelineStateSet, NeedsShaderInitialisation);
1587   Объявляет — FLightmapGBufferMeshProcessor MeshProcessor(nullptr, View, &DynamicMeshPassContext, VirtualTexturePhysicalTileCoordinateScaleAndBias, RenderPassIndex, ScratchTilePoolOffset);
1589   Вызывает MeshProcessor.AddMeshBatch(MeshBatch, ~0ull, nullptr)
1591   Объявляет — const uint32 InstanceFactor = 1;
1592   Объявляет — FRHIBuffer* PrimitiveIdVertexBuffer = nullptr;
1593   Объявляет — const bool bDynamicInstancing = false;
1594   Объявляет — const uint32 PrimitiveIdBufferStride = FInstanceCullingContext::GetInstanceIdBufferStride(View->GetShaderPlatform());
1596   Перебор — for (FVisibleMeshDrawCommand& Cmd : VisibleMeshDrawCommands)
1598     Записывает в Cmd.PrimitiveIdInfo.DrawPrimitiveId значение Scene->CachedRayTracingScene->InstanceDataOriginalOffsets[MeshBatch.Elements[0].DynamicPrimitiveIndex] + MeshBatch.Elements[0].UserIndex
1601   Вызывает SortAndMergeDynamicPassMeshDrawCommands(*View, RHICmdList, VisibleMeshDrawCommands, DynamicMeshDrawCommandStorage, PrimitiveIdVertexBuffer, InstanceFactor, nullptr)
1603   Объявляет — FMeshDrawCommandSceneArgs SceneArgs;
1604   Записывает в SceneArgs.PrimitiveIdsBuffer значение PrimitiveIdVertexBuffer
1605   Вызывает SubmitMeshDrawCommands(VisibleMeshDrawCommands, GraphicsMinimalPipelineStateSet, SceneArgs, PrimitiveIdBufferStride, bDynamicInstancing, InstanceFactor, RHICmdList)
1608 Вызывает GPrimitiveIdVertexBufferPool.DiscardAll()
```

<a id="sym-245750"></a>

## GPULightmass::FLightmapRenderer::RenderMeshBatchesIntoGBuffer::__anond268e5c90702

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 1569 · function

```
GPULightmass::FLightmapRenderer::RenderMeshBatchesIntoGBuffer::__anond268e5c90702(FDynamicPassMeshDrawListContext* DynamicMeshPassContext)
```

Лямбда AST · строки 1569–1576

```
1562 Захват лямбды — [ View, MeshBatchesToDrawImmediately, VirtualTexturePhysicalTileCoordinateScaleAndBias, RenderPassIndex, ScratchTilePoolOffset ]
1570 Объявляет — FLightmapGBufferMeshProcessor MeshProcessor(nullptr, View, DynamicMeshPassContext, VirtualTexturePhysicalTileCoordinateScaleAndBias, RenderPassIndex, ScratchTilePoolOffset);
1572 Перебор — for (auto& MeshBatch : MeshBatchesToDrawImmediately)
1574   Вызывает MeshProcessor.AddMeshBatch(MeshBatch, ~0ull, nullptr)
```

<a id="sym-245751"></a>

## GPULightmass::ClearScratchTilePoolForMultipleTiles

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 1611 · function

```
void GPULightmass::ClearScratchTilePoolForMultipleTiles(FRDGBuilder & GraphBuilder,const TResourceArray<FIntPoint> & TilePositionsToClear,const TStaticArray<FRDGTextureUAVRef,3> & ScratchTilePoolLayerUAVs,const FGlobalShaderMap * GlobalShaderMap)
```

AST · строки 1611–1638

```
1617 Цикл — for (int ScratchLayerIndex = 0; ScratchLayerIndex < ScratchTilePoolLayerUAVs.Num(); ScratchLayerIndex++)
1619   Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::All())
1621   Объявляет — FRDGBufferDesc TilePositionsBufferDesc = FRDGBufferDesc::CreateBufferDesc(TilePositionsToClear.GetTypeSize(), TilePositionsToClear.Num());
1622   Объявляет — const FRDGBufferRef TilePositionsBuffer = CreateVertexBuffer(GraphBuilder, TEXT("TilePositionsBufferForClear"), TilePositionsBufferDesc, TilePositionsToClear.GetData(), TilePositionsToClear.GetResourceDataSize());
1623   Объявляет — const FRDGBufferSRVRef TilePositionsBufferSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(TilePositionsBuffer, PF_R32G32_UINT));
1624   Объявляет — FMultiTileClearCS::FParameters* Parameters = GraphBuilder.AllocParameters<FMultiTileClearCS::FParameters>();
1625   Записывает в Parameters->NumTiles значение TilePositionsToClear.Num()
1626   Записывает в Parameters->TileSize значение GPreviewLightmapPhysicalTileSize
1627   Записывает в Parameters->TilePositions значение TilePositionsBufferSRV
1628   Записывает в Parameters->TilePool значение ScratchTilePoolLayerUAVs[ScratchLayerIndex]
1630   Объявляет — TShaderMapRef<FMultiTileClearCS> ComputeShader(GlobalShaderMap);
1631   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("MultiTileClear"), ComputeShader, Parameters, FComputeShaderUtils::GetGroupCount(FIntPoint(GPreviewLightmapPhysicalTileSize * TilePositionsToClear.Num(), GPreviewLightmapPhysicalTileSize), FComputeShaderUtils::kGolden2DGroupSize))
```

<a id="sym-245752"></a>

## GPULightmass::FLightmapRenderer::Finalize

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 1640 · function

```
void GPULightmass::FLightmapRenderer::Finalize(FRDGBuilder & GraphBuilder)
```

AST · строки 1640–3212

```
1642 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLightmapRenderer::Finalize)
1644 Объявляет — bool bIsCompilingShaders = GShaderCompilingManager && GShaderCompilingManager->IsCompiling();
1646 Если (bIsCompilingShaders)
1648   Вызывает PendingTileRequests.Empty()
1649   Завершает вызов без значения
1652 Если (PendingTileRequests.Num() == 0)
1654   Завершает вызов без значения
1657 Объявляет — FRHICommandListImmediate& RHICmdList = GraphBuilder.RHICmdList;
1659 Объявляет — const auto HoldReference = [](FRDGBuilder& GraphBuilder, const FShaderResourceViewRHIRef& View) -> const FShaderResourceViewRHIRef& { return *GraphBuilder.AllocObject<FShaderResourceViewRHIRef>(View); };
1664 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(Scene->FeatureLevel);
1668 Объявляет — TArray<FLightmapTileRequest> TileUploadRequests = PendingTileRequests.FilterByPredicate( [CurrentRevision = CurrentRevision, bDenoiseDuringInteractiveBake = bDenoiseDuringInteractiveBake](const FLightmapTileRequest& Tile) { return Tile.RenderState->DoesTileHaveValidCPUData(Tile.VirtualCoordinates, CurrentRevision) || (bDenoiseDuringInteractiveBake && Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).OngoingReadbackRevision == CurrentRevision && Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).bCanBeDenoised); });
1674 Если (TileUploadRequests.Num() > 0)
1676   Вызывает SCOPED_DRAW_EVENTF(RHICmdList, GPULightmassUploadConvergedTiles, TEXT("GPULightmass UploadConvergedTiles %d tiles"), TileUploadRequests.Num())
1678   Объявляет — int32 NewSize = FMath::CeilToInt(FMath::Sqrt(static_cast<float>(TileUploadRequests.Num())));
1679   Если (!UploadTilePoolGPU.IsValid() || UploadTilePoolGPU->SizeInTiles.X < NewSize)
1681     Записывает в UploadTilePoolGPU значение MakeUnique<FLightmapTilePoolGPU>(GraphBuilder.RHICmdList, 4, FIntPoint(NewSize, NewSize), FIntPoint(GPreviewLightmapPhysicalTileSize, GPreviewLightmapPhysicalTileSize))
1682     Вызывает UE_LOGF(LogGPULightmass, Log, "Resizing GPULightmass upload tile pool to (%d, %d) %dx%d", NewSize, NewSize, NewSize * GPreviewLightmapPhysicalTileSize, NewSize * GPreviewLightmapPhysicalTileSize)
1686   Объявляет — uint32 DstRowPitch;
1687   Объявляет — FLinearColor* Texture[4];
1688   Вызывает check(UE_ARRAY_COUNT(Texture) == UploadTilePoolGPU->PooledRenderTargets.Num())
1689   Цикл — for (int32 LayerIndex = 0; LayerIndex < UE_ARRAY_COUNT(Texture); LayerIndex++)
1691     Записывает в Texture[LayerIndex] значение (FLinearColor*)RHICmdList.LockTexture2D(UploadTilePoolGPU->PooledRenderTargets[LayerIndex]->GetRHI(), 0, RLM_WriteOnly, DstRowPitch, false)
1694   Объявляет — TSet<FVirtualTile> TilesToDecompress;
1696   Вызывает FTileDataLayer::Evict()
1698   Перебор — for (FLightmapTileRequest& Tile : TileUploadRequests)
1700     Объявляет — FIntPoint Positions[] = { FIntPoint(0, 0), FIntPoint(0, GPreviewLightmapPhysicalTileSize - 1), FIntPoint(GPreviewLightmapPhysicalTileSize - 1, 0), FIntPoint(GPreviewLightmapPhysicalTileSize - 1, GPreviewLightmapPhysicalTileSize - 1), FIntPoint(GPreviewLightmapPhysicalTileSize / 2, GPreviewLightmapPhysicalTileSize / 2), FIntPoint(GPreviewLightmapPhysicalTileSize / 2, 0), FIntPoint(0, GPreviewLightmapPhysicalTileSize / 2), FIntPoint(GPreviewLightmapPhysicalTileSize / 2, GPreviewLightmapPhysicalTileSize - 1), FIntPoint(GPreviewLightmapPhysicalTileSize - 1, GPreviewLightmapPhysicalTileSize / 2) };
1712     Перебор — for (FIntPoint Position : Positions)
1714       Объявляет — FIntPoint SrcVirtualTexelPosition = Position - FIntPoint(GPreviewLightmapTileBorderSize, GPreviewLightmapTileBorderSize);
1715       Объявляет — FIntPoint SrcTileToLoad = Tile.VirtualCoordinates.Position;
1717       Объявляет — bool bLoadingOutOfBounds = ClampTexelPositionAndOffsetTile(SrcVirtualTexelPosition, SrcTileToLoad, Tile.RenderState->GetPaddedSizeInTilesAtMipLevel(Tile.VirtualCoordinates.MipLevel));
1719       Объявляет — FTileVirtualCoordinates SrcTileCoords(SrcTileToLoad, Tile.VirtualCoordinates.MipLevel);
1721       Если (!bLoadingOutOfBounds)
1723         Если (!Tile.RenderState->DoesTileHaveValidCPUData(SrcTileCoords, CurrentRevision))
1725           Если (!bDenoiseDuringInteractiveBake)
1727             Записывает в bLoadingOutOfBounds значение true
1729           Иначе
1729             Если (Tile.RenderState->RetrieveTileState(SrcTileCoords).OngoingReadbackRevision != CurrentRevision || !Tile.RenderState->RetrieveTileState(SrcTileCoords).bCanBeDenoised)
1731               Записывает в bLoadingOutOfBounds значение true
1736       Если (!bLoadingOutOfBounds)
1738         Цикл — for (int32 LayerIndex = 0; LayerIndex < UE_ARRAY_COUNT(Texture); LayerIndex++)
1740           Вызывает Tile.RenderState->TileStorage[SrcTileCoords].CPUTextureData[LayerIndex]->Decompress()
1746   Вызывает ParallelFor(TileUploadRequests.Num(), [&](int32 TileIndex) { FIntPoint SrcTilePosition(TileUploadRequests[TileIndex].VirtualCoordinates.Position); FIntPoint DstTilePosition(TileIndex % UploadTilePoolGPU->SizeInTiles.X, TileIndex / UploadTilePoolGPU->SizeInTiles.X); const int32 SrcRowPitchInPixels = TileUploadRequests[TileIndex].RenderState->GetPaddedSizeAtMipLevel(TileUploadRequests[TileIndex].VirtualCoordinates.MipLevel).X; const int32 DstRowPitchInPixels = DstRowPitch / sizeof(FLinearColor); for (int32 Y = 0; Y < GPreviewLightmapPhysicalTileSize; Y++) { for (int32 X = 0; X < GPreviewLightmapPhysicalTileSize; X++) { bool bLoadingOutOfBounds = false; FIntPoint SrcVirtualTexelPosition = FIntPoint(X, Y) - FIntPoint(GPreviewLightmapTileBorderSize, GPreviewLightmapTileBorderSize); FIntPoint SrcTileToLoad = SrcTilePosition; bLoadingOutOfBounds = ClampTexelPositionAndOffsetTile(SrcVirtualTexelPosition, SrcTileToLoad, TileUploadRequests[TileIndex].RenderState->GetPaddedSizeInTilesAtMipLevel(TileUploadRequests[TileIndex].VirtualCoordinates.MipLevel)); int32 SrcLinearIndex = SrcVirtualTexelPosition.Y * GPreviewLightmapVirtualTileSize + SrcVirtualTexelPosition.X; FIntPoint DstPixelPosition = DstTilePosition * GPreviewLightmapPhysicalTileSize + FIntPoint(X, Y); int32 DstLinearIndex = DstPixelPosition.Y * DstRowPitchInPixels + DstPixelPosition.X; FTileVirtualCoordinates SrcTileCoords(SrcTileToLoad, TileUploadRequests[TileIndex].VirtualCoordinates.MipLevel); if (!bLoadingOutOfBounds) { if (!TileUploadRequests[TileIndex].RenderState->DoesTileHaveValidCPUData(SrcTileCoords, CurrentRevision)) { if (!bDenoiseDuringInteractiveBake) { bLoadingOutOfBounds = true; } else if (TileUploadRequests[TileIndex].RenderState->RetrieveTileState(SrcTileCoords).OngoingReadbackRevision != CurrentRevision || !TileUploadRequests[TileIndex].RenderState->RetrieveTileState(SrcTileCoords).bCanBeDenoised) { bLoadingOutOfBounds = true; } } } for (int32 LayerIndex = 0; LayerIndex < UE_ARRAY_COUNT(Texture); LayerIndex++) { Texture[LayerIndex][DstLinearIndex] = !bLoadingOutOfBounds ? TileUploadRequests[TileIndex].RenderState->TileStorage[SrcTileCoords].CPUTextureData[LayerIndex]->Data[SrcLinearIndex] : FLinearColor(0, 0, 0, 0); } } } })
1794   Цикл — for (int32 LayerIndex = 0; LayerIndex < UE_ARRAY_COUNT(Texture); LayerIndex++)
1796     Вызывает RHICmdList.UnlockTexture2D(UploadTilePoolGPU->PooledRenderTargets[LayerIndex]->GetRHI(), 0, false)
1800   Объявляет — FGPUBatchedTileRequests GPUBatchedTileRequests;
1801   Вызывает GPUBatchedTileRequests.BuildFromTileDescs(TileUploadRequests, LightmapTilePoolGPU, *ScratchTilePoolGPU)
1802   Вызывает GPUBatchedTileRequests.Commit(0)
1804   Объявляет — IPooledRenderTarget* OutputRenderTargets[4] = { nullptr, nullptr, nullptr, nullptr };
1806   Перебор — for (auto& Tile : TileUploadRequests)
1808     Цикл — for (int32 RenderTargetIndex = 0; RenderTargetIndex < UE_ARRAY_COUNT(OutputRenderTargets); RenderTargetIndex++)
1810       Если (Tile.OutputRenderTargets[RenderTargetIndex] != nullptr)
1812         Если (OutputRenderTargets[RenderTargetIndex] == nullptr)
1814           Записывает в OutputRenderTargets[RenderTargetIndex] значение Tile.OutputRenderTargets[RenderTargetIndex]
1816         Иначе
1818           Вызывает ensure(OutputRenderTargets[RenderTargetIndex] == Tile.OutputRenderTargets[RenderTargetIndex])
1824   Объявляет — FIntPoint DispatchResolution;
1825   Записывает в DispatchResolution.X значение GPreviewLightmapPhysicalTileSize * GPUBatchedTileRequests.BatchedTilesDesc.Num()
1826   Записывает в DispatchResolution.Y значение GPreviewLightmapPhysicalTileSize
1828   Объявляет — FString StagingTextureNames[4] = { TEXT("StagingHQLayer0"), TEXT("StagingHQLayer1"), TEXT("StagingShadowMask"), TEXT("StagingSkyOcclusion") };
1830   Цикл — for (int32 RenderTargetIndex = 0; RenderTargetIndex < UE_ARRAY_COUNT(OutputRenderTargets); RenderTargetIndex++)
1832     Если (OutputRenderTargets[RenderTargetIndex] != nullptr)
1834       Объявляет — FRDGTextureRef StagingTexture = GraphBuilder.RegisterExternalTexture(UploadTilePoolGPU->PooledRenderTargets[RenderTargetIndex], *StagingTextureNames[RenderTargetIndex]);
1836       Объявляет — FBufferRHIRef SrcTilePositionsBuffer;
1837       Объявляет — FShaderResourceViewRHIRef SrcTilePositionsSRV;
1838       Объявляет — FBufferRHIRef DstTilePositionsBuffer;
1839       Объявляет — FShaderResourceViewRHIRef DstTilePositionsSRV;
1841       Объявляет — TResourceArray<FIntPoint> SrcTilePositions;
1842       Объявляет — TResourceArray<FIntPoint> DstTilePositions;
1844       Цикл — for (int32 TileIndex = 0; TileIndex < TileUploadRequests.Num(); TileIndex++)
1846         Вызывает SrcTilePositions.Add(FIntPoint(TileIndex % UploadTilePoolGPU->SizeInTiles.X, TileIndex / UploadTilePoolGPU->SizeInTiles.X) * GPreviewLightmapPhysicalTileSize)
1847         Вызывает DstTilePositions.Add(TileUploadRequests[TileIndex].OutputPhysicalCoordinates[RenderTargetIndex] * GPreviewLightmapPhysicalTileSize)
1851       Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured<FIntPoint>(TEXT("SrcTilePositionsBuffer"), SrcTilePositions.Num()) .AddUsage(EBufferUsageFlags::Dynamic | EBufferUsageFlags::ShaderResource) .SetGPUMask(FRHIGPUMask::GPU0()) .SetInitActionResourceArray(&SrcTilePositions) .DetermineInitialState();
1858       Записывает в SrcTilePositionsBuffer значение RHICmdList.CreateBuffer(CreateDesc)
1859       Записывает в SrcTilePositionsSRV значение RHICmdList.CreateShaderResourceView(SrcTilePositionsBuffer, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(SrcTilePositionsBuffer))
1863       Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured<FIntPoint>(TEXT("DstTilePositionsBuffer"), DstTilePositions.Num()) .AddUsage(EBufferUsageFlags::Dynamic | EBufferUsageFlags::ShaderResource) .SetGPUMask(FRHIGPUMask::GPU0()) .SetInitActionResourceArray(&DstTilePositions) .DetermineInitialState();
1870       Записывает в DstTilePositionsBuffer значение RHICmdList.CreateBuffer(CreateDesc)
1871       Записывает в DstTilePositionsSRV значение RHICmdList.CreateShaderResourceView(DstTilePositionsBuffer, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(DstTilePositionsBuffer))
1875       Объявляет — FString& DynamicDebugName = *GraphBuilder.AllocObject<FString>();
1876       Записывает в DynamicDebugName значение TEXT("GPULightmassRenderTargetTileAtlas_") + StagingTextureNames[RenderTargetIndex]
1877       Объявляет — FRDGTextureRef RenderTargetTileAtlas = GraphBuilder.RegisterExternalTexture(OutputRenderTargets[RenderTargetIndex], *DynamicDebugName);
1879       Объявляет — FUploadConvergedLightmapTilesCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FUploadConvergedLightmapTilesCS::FParameters>();
1881       Записывает в PassParameters->NumBatchedTiles значение GPUBatchedTileRequests.BatchedTilesDesc.Num()
1882       Записывает в PassParameters->SrcTexture значение GraphBuilder.CreateUAV(StagingTexture)
1883       Записывает в PassParameters->DstTexture значение GraphBuilder.CreateUAV(RenderTargetTileAtlas)
1884       Записывает в PassParameters->SrcTilePositions значение HoldReference(GraphBuilder, SrcTilePositionsSRV)
1885       Записывает в PassParameters->DstTilePositions значение HoldReference(GraphBuilder, DstTilePositionsSRV)
1887       Объявляет — TShaderMapRef<FUploadConvergedLightmapTilesCS> ComputeShader(GlobalShaderMap);
1888       Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("UploadConvergedLightmapTiles"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(DispatchResolution, FComputeShaderUtils::kGolden2DGroupSize))
1900 Записывает в PendingTileRequests значение PendingTileRequests.FilterByPredicate([CurrentRevision = CurrentRevision](const FLightmapTileRequest& Tile) { return !Tile.RenderState->DoesTileHaveValidCPUData(Tile.VirtualCoordinates, CurrentRevision); })
1903 Записывает в PendingTileRequests значение PendingTileRequests.FilterByPredicate([CurrentRevision = CurrentRevision](const FLightmapTileRequest& Tile) { return Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).OngoingReadbackRevision != CurrentRevision; })
1905 Если (!bInsideBackgroundTick && !bOnlyBakeWhatYouSee)
1907   Объявляет — TArray<FLightmapTileRequest> RoundRobinFilteredRequests;
1908   Если (PendingTileRequests.Num() > (128 * (int32)GNumExplicitGPUsForRendering))
1910     Объявляет — int32 RoundRobinDivisor = PendingTileRequests.Num() / (128 * (int32)GNumExplicitGPUsForRendering);
1912     Цикл — for (int32 Index = 0; Index < PendingTileRequests.Num(); Index++)
1914       Если (Index % RoundRobinDivisor == FrameNumber % RoundRobinDivisor)
1916         Вызывает RoundRobinFilteredRequests.Add(PendingTileRequests[Index])
1920     Записывает в PendingTileRequests значение RoundRobinFilteredRequests
1924 Если (!bInsideBackgroundTick && bOnlyBakeWhatYouSee)
1926   Объявляет — TArray<FLightmapTileRequest> ScreenOutputTiles = PendingTileRequests.FilterByPredicate([](const FLightmapTileRequest& Tile) { return Tile.IsScreenOutputTile(); });
1927   Если (ScreenOutputTiles.Num() > 0)
1929     Записывает в TilesVisibleLastFewFrames[(FrameNumber - 1 + TilesVisibleLastFewFrames.Num()) % TilesVisibleLastFewFrames.Num()] значение ScreenOutputTiles
1931     Если (bIsRecordingTileRequests)
1933       Перебор — for (FLightmapTileRequest& Tile : ScreenOutputTiles)
1935         Вызывает RecordedTileRequests.AddUnique(Tile)
1940   Если (!bIsRecordingTileRequests && RecordedTileRequests.Num() > 0)
1942     Записывает в PendingTileRequests значение PendingTileRequests.FilterByPredicate([&RecordedTileRequests = RecordedTileRequests](const FLightmapTileRequest& Tile) { return RecordedTileRequests.Find(Tile) != INDEX_NONE; })
1946 Вызывает PendingTileRequests.Sort([](const FLightmapTileRequest& A, const FLightmapTileRequest& B) { return A.RenderState.GetElementId() < B.RenderState.GetElementId() || A.RenderState.GetElementId() == B.RenderState.GetElementId() && A.VirtualCoordinates.GetVirtualAddress() < B.VirtualCoordinates.GetVirtualAddress(); })
1955 Объявляет — TArray<FVirtualTile> TilesToQuery;
1956 Перебор — for (auto& Tile : PendingTileRequests)
1958   Вызывает checkSlow(TilesToQuery.Find(FVirtualTile{ Tile.RenderState, Tile.VirtualCoordinates.MipLevel, (int32)Tile.VirtualCoordinates.GetVirtualAddress() }) == INDEX_NONE)
1959   Вызывает TilesToQuery.Add(FVirtualTile{ Tile.RenderState, Tile.VirtualCoordinates.MipLevel, (int32)Tile.VirtualCoordinates.GetVirtualAddress() })
1961 Объявляет — TArray<uint32> TileAddressIfResident;
1962 Вызывает LightmapTilePoolGPU.QueryResidency(TilesToQuery, TileAddressIfResident)
1965 Объявляет — TArray<FVirtualTile> NonResidentTilesToAllocate;
1966 Объявляет — TArray<int32> NonResidentTileRequestIndices;
1967 Объявляет — TArray<int32> ResidentTilesToLock;
1968 Цикл — for (int32 TileIndex = 0; TileIndex < TileAddressIfResident.Num(); TileIndex++)
1970   Если (TileAddressIfResident[TileIndex] == ~0u)
1972     Вызывает NonResidentTilesToAllocate.Add(TilesToQuery[TileIndex])
1973     Вызывает NonResidentTileRequestIndices.Add(TileIndex)
1975   Иначе
1977     Вызывает ResidentTilesToLock.Add(TileAddressIfResident[TileIndex])
1978     Записывает в PendingTileRequests[TileIndex].TileAddressInWorkingSet значение TileAddressIfResident[TileIndex]
1983 Перебор — for (const FVirtualTile& Tile : NonResidentTilesToAllocate)
1985   Если (Tile.RenderState.IsValid())
1987     Записывает в Tile.RenderState->RetrieveTileState(FTileVirtualCoordinates(Tile.VirtualAddress, Tile.MipLevel)).Revision значение -1
1988     Записывает в Tile.RenderState->RetrieveTileState(FTileVirtualCoordinates(Tile.VirtualAddress, Tile.MipLevel)).RenderPassIndex значение 0
1992 Вызывает LightmapTilePoolGPU.Lock(ResidentTilesToLock)
1995 Объявляет — TArray<int32> SuccessfullyAllocatedTiles;
1996 Вызывает LightmapTilePoolGPU.AllocAndLock(NonResidentTilesToAllocate.Num(), SuccessfullyAllocatedTiles)
1999 Объявляет — TArray<FVirtualTile> TilesToMap;
2000 Цикл — for (int32 TileIndex = 0; TileIndex < SuccessfullyAllocatedTiles.Num(); TileIndex++)
2002   Вызывает TilesToMap.Add(NonResidentTilesToAllocate[TileIndex])
2004   Объявляет — auto& Tile = PendingTileRequests[NonResidentTileRequestIndices[TileIndex]];
2005   Записывает в Tile.TileAddressInWorkingSet значение SuccessfullyAllocatedTiles[TileIndex]
2010 Объявляет — TArray<FVirtualTile> TilesEvicted;
2011 Вызывает LightmapTilePoolGPU.Map(TilesToMap, SuccessfullyAllocatedTiles, TilesEvicted)
2015 Перебор — for (const FVirtualTile& Tile : TilesEvicted)
2017   Если (Tile.RenderState.IsValid())
2019     Записывает в Tile.RenderState->RetrieveTileState(FTileVirtualCoordinates(Tile.VirtualAddress, Tile.MipLevel)).Revision значение -1
2020     Записывает в Tile.RenderState->RetrieveTileState(FTileVirtualCoordinates(Tile.VirtualAddress, Tile.MipLevel)).RenderPassIndex значение 0
2024 Вызывает LightmapTilePoolGPU.MakeAvailable(SuccessfullyAllocatedTiles, FrameNumber)
2027 Вызывает LightmapTilePoolGPU.MakeAvailable(ResidentTilesToLock, FrameNumber)
2030 Объявляет — bool bScratchAllocationSucceeded = false;
2032 Цикл с условием — while (!bScratchAllocationSucceeded)
2034   Если (ScratchTilePoolGPU.IsValid())
2036     Объявляет — TArray<int32> SuccessfullyAllocatedTiles;
2037     Вызывает ScratchTilePoolGPU->AllocAndLock(TilesToQuery.Num(), SuccessfullyAllocatedTiles)
2039     Если (SuccessfullyAllocatedTiles.Num() == TilesToQuery.Num())
2041       Цикл — for (int32 TileIndex = 0; TileIndex < SuccessfullyAllocatedTiles.Num(); TileIndex++)
2043         Объявляет — auto& Tile = PendingTileRequests[TileIndex];
2044         Записывает в Tile.TileAddressInScratch значение SuccessfullyAllocatedTiles[TileIndex]
2047       Записывает в bScratchAllocationSucceeded значение true
2050     Вызывает ScratchTilePoolGPU->MakeAvailable(SuccessfullyAllocatedTiles, FrameNumber)
2053   Если (!bScratchAllocationSucceeded)
2055     Если (ScratchTilePoolGPU.IsValid() && ScratchTilePoolGPU->SizeInTiles.X >= 64)
2059       Выходит из ближайшего цикла или switch — break;
2062     Объявляет — int32 NewSize = FMath::Min(FMath::CeilToInt(FMath::Sqrt(static_cast<float>(TilesToQuery.Num()))), 64);
2063     Записывает в ScratchTilePoolGPU значение MakeUnique<FLightmapTilePoolGPU>(GraphBuilder.RHICmdList, 3, FIntPoint(NewSize, NewSize), FIntPoint(GPreviewLightmapPhysicalTileSize, GPreviewLightmapPhysicalTileSize))
2064     Вызывает UE_LOGF(LogGPULightmass, Log, "Resizing GPULightmass scratch tile pool to (%d, %d) %dx%d", NewSize, NewSize, NewSize * GPreviewLightmapPhysicalTileSize, NewSize * GPreviewLightmapPhysicalTileSize)
2070 Записывает в PendingTileRequests значение PendingTileRequests.FilterByPredicate([](const FLightmapTileRequest& TileRequest) { return TileRequest.TileAddressInWorkingSet != ~0u && TileRequest.TileAddressInScratch != ~0u; })
2074 Если (PendingTileRequests.Num() == 0)
2076   Завершает вызов без значения
2079 Объявляет — const bool bIsViewportNonRealtime = !FGPULightmassModule::IsRealtimeOn();
2081 Объявляет — int32 MostCommonLODIndex = 0;
2083 Объявляет — int32 NumRequestsPerLOD[MAX_STATIC_MESH_LODS] = { 0 };
2085 Перебор — for (const FLightmapTileRequest& Tile : PendingTileRequests)
2087   Операция — NumRequestsPerLOD[Tile.RenderState->GeometryInstanceRef.LODIndex]++
2090 Если (bInsideBackgroundTick && bIsViewportNonRealtime)
2093   Цикл — for (int32 Index = 0; Index < MAX_STATIC_MESH_LODS; Index++)
2095     Если (NumRequestsPerLOD[Index] > NumRequestsPerLOD[MostCommonLODIndex])
2097       Записывает в MostCommonLODIndex значение Index
2101 Иначе
2104   Объявляет — TArray<int32> NonZeroLODIndices;
2106   Цикл — for (int32 Index = 0; Index < MAX_STATIC_MESH_LODS; Index++)
2108     Если (NumRequestsPerLOD[Index] > 0)
2110       Вызывает NonZeroLODIndices.Add(Index)
2114   Вызывает check(NonZeroLODIndices.Num() > 0)
2116   Записывает в MostCommonLODIndex значение NonZeroLODIndices[FrameNumber % NonZeroLODIndices.Num()]
2119 Вызывает RectLightAtlas::UpdateAtlasTexture(GraphBuilder, Scene->FeatureLevel)
2120 Вызывает IESAtlas::UpdateAtlasTexture(GraphBuilder, GetFeatureLevelShaderPlatform(Scene->FeatureLevel))
2122 Объявляет — FSceneUniformBuffer SceneUniforms{};
2123 Если (!Scene->SetupRayTracingScene(GraphBuilder, SceneUniforms, MostCommonLODIndex))
2125   Завершает вызов без значения
2128 Объявляет — TStaticArray<FRDGTextureUAVRef, 3> ScratchTilePoolLayerUAVs;
2130 Цикл — for (int32 Index = 0; Index < ScratchTilePoolLayerUAVs.Num(); ++Index)
2132   Записывает в ScratchTilePoolLayerUAVs[Index] значение GraphBuilder.CreateUAV(GraphBuilder.RegisterExternalTexture(ScratchTilePoolGPU->PooledRenderTargets[Index]))
2135 Объявляет — TRDGUniformBufferRef<FLightmapGBufferParams> PassUniformBuffer = nullptr;
2138 Объявляет — auto* LightmapGBufferParameters = GraphBuilder.AllocParameters<FLightmapGBufferParams>();
2139 Записывает в LightmapGBufferParameters->ScratchTilePoolLayer0 значение ScratchTilePoolLayerUAVs[0]
2140 Записывает в LightmapGBufferParameters->ScratchTilePoolLayer1 значение ScratchTilePoolLayerUAVs[1]
2141 Записывает в LightmapGBufferParameters->ScratchTilePoolLayer2 значение ScratchTilePoolLayerUAVs[2]
2142 Записывает в PassUniformBuffer значение GraphBuilder.CreateUniformBuffer(LightmapGBufferParameters)
2145 Объявляет — TRDGUniformBufferRef<FInstanceCullingGlobalUniforms> InstanceCullingUniformBuffer = nullptr;
2147 Объявляет — FRDGBufferRef InstanceIdsIdentityBuffer = nullptr;
2149 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InstanceIdsIdentityBuffer)
2151 Объявляет — TArray<uint32, SceneRenderingAllocator> InstanceIdsIdentity;
2152 Цикл — for (uint32 Index = 0U; Index < FMath::Max(1U, uint32(Scene->CachedRayTracingScene->GPUSceneInstanceDataSOAStride)); ++Index)
2154   Вызывает InstanceIdsIdentity.Add(Index)
2157 Записывает в InstanceIdsIdentityBuffer значение CreateStructuredBuffer(GraphBuilder, TEXT("InstanceIdsIdentityBuffer"), InstanceIdsIdentity, ERDGInitialDataFlags::NoCopy)
2159 Объявляет — FInstanceCullingGlobalUniforms* InstanceCullingUniforms = GraphBuilder.AllocParameters<FInstanceCullingGlobalUniforms>();
2161 Записывает в InstanceCullingUniforms->InstanceIdsBuffer значение GraphBuilder.CreateSRV(InstanceIdsIdentityBuffer)
2163 Записывает в InstanceCullingUniforms->PageInfoBuffer значение GraphBuilder.CreateSRV(InstanceIdsIdentityBuffer)
2164 Записывает в InstanceCullingUniforms->BufferCapacity значение 0
2165 Записывает в InstanceCullingUniformBuffer значение GraphBuilder.CreateUniformBuffer(InstanceCullingUniforms)
2168 Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::GPU0())
2170 Объявляет — IPooledRenderTarget* OutputRenderTargets[5] = { nullptr, nullptr, nullptr, nullptr, nullptr };
2171 Операция — static_assert(UE_ARRAY_COUNT(OutputRenderTargets) <= UE_ARRAY_COUNT(FLightmapTileRequest::OutputRenderTargets));
2173 Перебор — for (auto& Tile : PendingTileRequests)
2175   Цикл — for (int32 RenderTargetIndex = 0; RenderTargetIndex < UE_ARRAY_COUNT(OutputRenderTargets); RenderTargetIndex++)
2177     Если (Tile.OutputRenderTargets[RenderTargetIndex] != nullptr)
2179       Если (OutputRenderTargets[RenderTargetIndex] == nullptr)
2181         Записывает в OutputRenderTargets[RenderTargetIndex] значение Tile.OutputRenderTargets[RenderTargetIndex]
2183       Иначе
2185         Вызывает ensure(OutputRenderTargets[RenderTargetIndex] == Tile.OutputRenderTargets[RenderTargetIndex])
2194 Цикл — for (int PoolLayerIndex = 0; PoolLayerIndex < LightmapTilePoolGPU.PooledRenderTargets.Num(); PoolLayerIndex++)
2196   Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::All())
2198   Объявляет — TArray<FVector4f, SceneRenderingAllocator> ViewportsToClear;
2200   Перебор — for (auto& Tile : PendingTileRequests)
2202     Если (Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).Revision != CurrentRevision)
2204       Вызывает ViewportsToClear.Emplace( LightmapTilePoolGPU.GetPositionFromLinearAddress(Tile.TileAddressInWorkingSet).X * LightmapTilePoolGPU.LayerFormatAndTileSize[PoolLayerIndex].TileSize.X, LightmapTilePoolGPU.GetPositionFromLinearAddress(Tile.TileAddressInWorkingSet).Y * LightmapTilePoolGPU.LayerFormatAndTileSize[PoolLayerIndex].TileSize.Y, (LightmapTilePoolGPU.GetPositionFromLinearAddress(Tile.TileAddressInWorkingSet).X + 1) * LightmapTilePoolGPU.LayerFormatAndTileSize[PoolLayerIndex].TileSize.X, (LightmapTilePoolGPU.GetPositionFromLinearAddress(Tile.TileAddressInWorkingSet).Y + 1) * LightmapTilePoolGPU.LayerFormatAndTileSize[PoolLayerIndex].TileSize.Y)
2212   Если (ViewportsToClear.Num())
2214     Объявляет — FRDGTextureRef Texture = GraphBuilder.RegisterExternalTexture(LightmapTilePoolGPU.PooledRenderTargets[PoolLayerIndex]);
2216     Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FRenderTargetParameters>();
2217     Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(Texture, ERenderTargetLoadAction::ENoAction)
2219     Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ClearLightmapTilePoolGPU"), PassParameters, ERDGPassFlags::Raster, [LocalViewportsToClear = MoveTemp(ViewportsToClear)](FRHICommandList& RHICmdList) { for (FVector4f Viewport : LocalViewportsToClear) { RHICmdList.SetViewport(Viewport.X, Viewport.Y, 0.0f, Viewport.Z, Viewport.W, 1.0f); DrawClearQuad(RHICmdList, FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)); } })
2234 Перебор — for (auto& Tile : PendingTileRequests)
2236   Если (Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).Revision != CurrentRevision)
2240     Вызывает Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).Invalidate()
2245     Вызывает Tile.RenderState->RetrieveTileRelevantLightSampleState(Tile.VirtualCoordinates).RelevantDirectionalLightSampleCount.Empty()
2246     Вызывает Tile.RenderState->RetrieveTileRelevantLightSampleState(Tile.VirtualCoordinates).RelevantPointLightSampleCount.Empty()
2247     Вызывает Tile.RenderState->RetrieveTileRelevantLightSampleState(Tile.VirtualCoordinates).RelevantSpotLightSampleCount.Empty()
2248     Вызывает Tile.RenderState->RetrieveTileRelevantLightSampleState(Tile.VirtualCoordinates).RelevantRectLightSampleCount.Empty()
2250     Перебор — for (FDirectionalLightRenderState& DirectionalLight : Scene->LightSceneRenderState.DirectionalLights.Elements)
2252       Если (DirectionalLight.bStationary)
2254         Вызывает Tile.RenderState->RetrieveTileRelevantLightSampleState(Tile.VirtualCoordinates).RelevantDirectionalLightSampleCount.Add(FDirectionalLightRenderStateRef(DirectionalLight, Scene->LightSceneRenderState.DirectionalLights), 0)
2258     Перебор — for (FPointLightRenderStateRef& PointLight : Tile.RenderState->RelevantPointLights)
2260       Вызывает check(PointLight->bStationary)
2262       Вызывает Tile.RenderState->RetrieveTileRelevantLightSampleState(Tile.VirtualCoordinates).RelevantPointLightSampleCount.Add(PointLight, 0)
2265     Перебор — for (FSpotLightRenderStateRef& SpotLight : Tile.RenderState->RelevantSpotLights)
2267       Вызывает check(SpotLight->bStationary)
2269       Вызывает Tile.RenderState->RetrieveTileRelevantLightSampleState(Tile.VirtualCoordinates).RelevantSpotLightSampleCount.Add(SpotLight, 0)
2272     Перебор — for (FRectLightRenderStateRef& RectLight : Tile.RenderState->RelevantRectLights)
2274       Вызывает check(RectLight->bStationary)
2276       Вызывает Tile.RenderState->RetrieveTileRelevantLightSampleState(Tile.VirtualCoordinates).RelevantRectLightSampleCount.Add(RectLight, 0)
2282     Записывает в Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).Revision значение CurrentRevision
2288 Объявляет — int32 NumSamplesPerFrame = (bInsideBackgroundTick && bIsViewportNonRealtime) ? Scene->Settings->TilePassesInFullSpeedMode : Scene->Settings->TilePassesInSlowMode;
2289 Записывает в NumSamplesPerFrame значение FMath::Max(FMath::Min(NumSamplesPerFrame, NumTotalPassesToRender - 1), 0)
2292 Ветка препроцессора — #if RHI_RAYTRACING
2293   Объявляет — FLightmapPathTracingRGS::FParameters* PreviousPassParameters[MAX_NUM_GPUS] = {};
2297 Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamplesPerFrame; SampleIndex++)
2299   Объявляет — TArray<FLightmapTileRequest> PendingGITileRequests = PendingTileRequests.FilterByPredicate([NumTotalPassesToRender = NumTotalPassesToRender, MostCommonLODIndex](const FLightmapTileRequest& Tile) { return !Tile.RenderState->IsTileGIConverged(Tile.VirtualCoordinates, NumTotalPassesToRender) && Tile.RenderState->GeometryInstanceRef.LODIndex == MostCommonLODIndex; });
2305   Если (PendingGITileRequests.Num() > 0)
2307     Объявляет — const int32 AAvsGIMultiplier = 8;
2309     Если (SampleIndex % AAvsGIMultiplier == 0)
2311       Объявляет — TArray<int32>& PendingGIRenderPassIndices = *GraphBuilder.AllocObject<TArray<int32>>();
2313       Перебор — for (auto& Tile : PendingGITileRequests)
2315         Вызывает PendingGIRenderPassIndices.Add(Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).RenderPassIndex)
2318       Объявляет — TResourceArray<FIntPoint> TilePositionsToClear;
2319       Перебор — for (auto& Tile : PendingGITileRequests)
2321         Вызывает TilePositionsToClear.Add(ScratchTilePoolGPU->GetPositionFromLinearAddress(Tile.TileAddressInScratch))
2324       Вызывает ClearScratchTilePoolForMultipleTiles(GraphBuilder, TilePositionsToClear, ScratchTilePoolLayerUAVs, GlobalShaderMap)
2327       Цикл — for (uint32 GPUIndex = 0; GPUIndex < GNumExplicitGPUsForRendering; GPUIndex++)
2329         Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::FromIndex(GPUIndex))
2331         Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FLightmapGBufferPassParameters>();
2332         Записывает в PassParameters->View значение Scene->ReferenceView->ViewUniformBuffer
2333         Записывает в PassParameters->Scene значение SceneUniforms.GetBuffer(GraphBuilder)
2334         Записывает в PassParameters->PassUniformBuffer значение PassUniformBuffer
2335         Записывает в PassParameters->InstanceCulling значение InstanceCullingUniformBuffer
2337         Цикл — for (int32 Index = 0; Index < PendingGITileRequests.Num(); Index++)
2339           Объявляет — const FLightmapTileRequest& Tile = PendingGITileRequests[Index];
2341           Объявляет — uint32 AssignedGPUIndex = (Tile.RenderState->DistributionPrefixSum + Tile.RenderState->RetrieveTileStateIndex(Tile.VirtualCoordinates)) % GNumExplicitGPUsForRendering;
2342           Если (AssignedGPUIndex != GPUIndex)
2342             Переходит к следующей итерации — continue;
2344           Объявляет — float ScaleX = Tile.RenderState->GetPaddedSizeInTiles().X * GPreviewLightmapVirtualTileSize * 1.0f / (1 << Tile.VirtualCoordinates.MipLevel) / GPreviewLightmapPhysicalTileSize;
2345           Объявляет — float ScaleY = Tile.RenderState->GetPaddedSizeInTiles().Y * GPreviewLightmapVirtualTileSize * 1.0f / (1 << Tile.VirtualCoordinates.MipLevel) / GPreviewLightmapPhysicalTileSize;
2346           Объявляет — float BiasX = (1.0f * (-Tile.VirtualCoordinates.Position.X * GPreviewLightmapVirtualTileSize) - (-GPreviewLightmapTileBorderSize)) / GPreviewLightmapPhysicalTileSize;
2347           Объявляет — float BiasY = (1.0f * (-Tile.VirtualCoordinates.Position.Y * GPreviewLightmapVirtualTileSize) - (-GPreviewLightmapTileBorderSize)) / GPreviewLightmapPhysicalTileSize;
2349           Объявляет — FVector4f VirtualTexturePhysicalTileCoordinateScaleAndBias = FVector4f(ScaleX, ScaleY, BiasX, BiasY);
2351           Объявляет — TArray<FMeshBatch> MeshBatches = Tile.RenderState->GeometryInstanceRef.GetMeshBatchesForGBufferRendering(Tile.VirtualCoordinates);
2353           Объявляет — int32 EffectiveRenderPassIndex = PendingGIRenderPassIndices[Index];
2355           Если (Scene->Settings->bUseIrradianceCaching)
2357             Если (EffectiveRenderPassIndex >= Scene->Settings->IrradianceCacheQuality)
2359               Обновляет EffectiveRenderPassIndex операцией -= с Scene->Settings->IrradianceCacheQuality
2361               Если (Scene->Settings->bUseFirstBounceRayGuiding)
2363                 Если (EffectiveRenderPassIndex >= Scene->Settings->FirstBounceRayGuidingTrialSamples)
2365                   Обновляет EffectiveRenderPassIndex операцией -= с Scene->Settings->FirstBounceRayGuidingTrialSamples
2371           Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("LightmapGBufferTile"), PassParameters, ERDGPassFlags::Raster, [ this, ReferenceView = Scene->ReferenceView, PrimitiveId = Scene->GetPrimitiveIdForGPUScene(Tile.RenderState->GeometryInstanceRef), MeshBatches, VirtualTexturePhysicalTileCoordinateScaleAndBias, EffectiveRenderPassIndex, AAvsGIMultiplier, ScratchTilePoolOffset = ScratchTilePoolGPU->GetPositionFromLinearAddress(Tile.TileAddressInScratch) * GPreviewLightmapPhysicalTileSize ](FRHICommandListImmediate& RHICmdList) { RHICmdList.SetViewport(0, 0, 0.0f, GPreviewLightmapPhysicalTileSize, GPreviewLightmapPhysicalTileSize, 1.0f); RenderMeshBatchesIntoGBuffer( RHICmdList, ReferenceView.Get(), PrimitiveId, MeshBatches, VirtualTexturePhysicalTileCoordinateScaleAndBias, EffectiveRenderPassIndex / AAvsGIMultiplier, ScratchTilePoolOffset); GPrimitiveIdVertexBufferPool.DiscardAll(); })
2404     Ветка препроцессора — #if RHI_RAYTRACING
2405       Если (IsRayTracingEnabled())
2407         Цикл — for (uint32 GPUIndex = 0; GPUIndex < GNumExplicitGPUsForRendering; GPUIndex++)
2409           Объявляет — FGPUBatchedTileRequests GPUBatchedTileRequests;
2411           Объявляет — TArray<FLightmapTileRequest> TileRequestsThisGPU;
2413           Перебор — for (const FLightmapTileRequest& Tile : PendingGITileRequests)
2415             Объявляет — uint32 AssignedGPUIndex = (Tile.RenderState->DistributionPrefixSum + Tile.RenderState->RetrieveTileStateIndex(Tile.VirtualCoordinates)) % GNumExplicitGPUsForRendering;
2416             Если (AssignedGPUIndex != GPUIndex)
2416               Переходит к следующей итерации — continue;
2418             Вызывает TileRequestsThisGPU.Add(Tile)
2420             Если (!Tile.RenderState->IsTileGIConverged(Tile.VirtualCoordinates, NumTotalPassesToRender))
2422               Операция — Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).RenderPassIndex++
2424               Если (/*Tile.VirtualCoordinates.MipLevel == 0 && */SampleIndex == 0)
2426                 Если (!bInsideBackgroundTick)
2428                   Операция — Mip0WorkDoneLastFrame++
2434           Вызывает GPUBatchedTileRequests.BuildFromTileDescs(TileRequestsThisGPU, LightmapTilePoolGPU, *ScratchTilePoolGPU)
2435           Вызывает GPUBatchedTileRequests.Commit(GPUIndex)
2437           Вызывает GraphBuilder.AllocObject<FShaderResourceViewRHIRef>(GPUBatchedTileRequests.BatchedTilesSRV)
2439           Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::FromIndex(GPUIndex))
2441           Если (TileRequestsThisGPU.Num() > 0)
2443             Объявляет — FRDGTextureRef GBufferWorldPosition = GraphBuilder.RegisterExternalTexture(ScratchTilePoolGPU->PooledRenderTargets[0], TEXT("GBufferWorldPosition"));
2444             Объявляет — FRDGTextureRef GBufferWorldNormal = GraphBuilder.RegisterExternalTexture(ScratchTilePoolGPU->PooledRenderTargets[1], TEXT("GBufferWorldNormal"));
2445             Объявляет — FRDGTextureRef GBufferShadingNormal = GraphBuilder.RegisterExternalTexture(ScratchTilePoolGPU->PooledRenderTargets[2], TEXT("GBufferShadingNormal"));
2446             Объявляет — FRDGTextureRef IrradianceAndSampleCount = GraphBuilder.RegisterExternalTexture(LightmapTilePoolGPU.PooledRenderTargets[0], TEXT("IrradianceAndSampleCount"));
2447             Объявляет — FRDGTextureRef SHDirectionality = GraphBuilder.RegisterExternalTexture(LightmapTilePoolGPU.PooledRenderTargets[1], TEXT("SHDirectionality"));
2448             Объявляет — FRDGTextureRef SHCorrectionAndStationarySkyLightBentNormal = GraphBuilder.RegisterExternalTexture(LightmapTilePoolGPU.PooledRenderTargets[4], TEXT("SHCorrectionAndStationarySkyLightBentNormal"));
2450             Объявляет — FRDGTextureRef RayGuidingLuminance = nullptr;
2451             Объявляет — FRDGTextureRef RayGuidingCDFX = nullptr;
2452             Объявляет — FRDGTextureRef RayGuidingCDFY = nullptr;
2454             Если (Scene->Settings->bUseFirstBounceRayGuiding)
2456               Записывает в RayGuidingLuminance значение GraphBuilder.RegisterExternalTexture(LightmapTilePoolGPU.PooledRenderTargets[5], TEXT("RayGuidingLuminance"))
2457               Записывает в RayGuidingCDFX значение GraphBuilder.RegisterExternalTexture(LightmapTilePoolGPU.PooledRenderTargets[6], TEXT("RayGuidingCDFX"))
2458               Записывает в RayGuidingCDFY значение GraphBuilder.RegisterExternalTexture(LightmapTilePoolGPU.PooledRenderTargets[7], TEXT("RayGuidingCDFY"))
2461             Объявляет — FIntPoint RayTracingResolution;
2462             Записывает в RayTracingResolution.X значение GPreviewLightmapPhysicalTileSize * GPUBatchedTileRequests.BatchedTilesDesc.Num()
2463             Записывает в RayTracingResolution.Y значение GPreviewLightmapPhysicalTileSize
2468             Объявляет — FLightmapPathTracingRGS::FParameters* PassParameters = GraphBuilder.AllocParameters<FLightmapPathTracingRGS::FParameters>();
2469             Записывает в PassParameters->LastInvalidationFrame значение LastInvalidationFrame
2470             Записывает в PassParameters->NumTotalSamples значение NumTotalPassesToRender
2471             Записывает в PassParameters->TLAS значение Scene->RayTracingSceneSRV
2472             Записывает в PassParameters->GBufferWorldPosition значение GBufferWorldPosition
2473             Записывает в PassParameters->GBufferWorldNormal значение GBufferWorldNormal
2474             Записывает в PassParameters->GBufferShadingNormal значение GBufferShadingNormal
2475             Записывает в PassParameters->IrradianceAndSampleCount значение GraphBuilder.CreateUAV(IrradianceAndSampleCount)
2476             Записывает в PassParameters->SHCorrectionAndStationarySkyLightBentNormal значение GraphBuilder.CreateUAV(SHCorrectionAndStationarySkyLightBentNormal)
2477             Записывает в PassParameters->SHDirectionality значение GraphBuilder.CreateUAV(SHDirectionality)
2479             Если (Scene->Settings->bUseFirstBounceRayGuiding)
2481               Записывает в PassParameters->RayGuidingLuminance значение GraphBuilder.CreateUAV(RayGuidingLuminance)
2482               Записывает в PassParameters->RayGuidingCDFX значение RayGuidingCDFX
2483               Записывает в PassParameters->RayGuidingCDFY значение RayGuidingCDFY
2484               Записывает в PassParameters->NumRayGuidingTrialSamples значение Scene->Settings->FirstBounceRayGuidingTrialSamples
2487             Записывает в PassParameters->BatchedTiles значение GPUBatchedTileRequests.BatchedTilesSRV
2488             Записывает в PassParameters->ViewUniformBuffer значение Scene->ReferenceView->ViewUniformBuffer
2489             Записывает в PassParameters->Scene значение SceneUniforms.GetBuffer(GraphBuilder)
2490             Записывает в PassParameters->IrradianceCachingParameters значение Scene->IrradianceCache->IrradianceCachingParametersUniformBuffer
2492             Если (PreviousPassParameters[GPUIndex] == nullptr)
2494               Вызывает SetupPathTracingLightParameters(Scene->LightSceneRenderState, GraphBuilder, *Scene->ReferenceView, PassParameters)
2496               Записывает в PreviousPassParameters[GPUIndex] значение PassParameters
2498             Иначе
2500               Записывает в PassParameters->LightGridParameters значение PreviousPassParameters[GPUIndex]->LightGridParameters
2501               Записывает в PassParameters->SceneLightCount значение PreviousPassParameters[GPUIndex]->SceneLightCount
2502               Записывает в PassParameters->SceneVisibleLightCount значение PreviousPassParameters[GPUIndex]->SceneVisibleLightCount
2503               Записывает в PassParameters->SceneLights значение PreviousPassParameters[GPUIndex]->SceneLights
2504               Записывает в PassParameters->SkylightTexture значение PreviousPassParameters[GPUIndex]->SkylightTexture
2505               Записывает в PassParameters->SkylightTextureSampler значение PreviousPassParameters[GPUIndex]->SkylightTextureSampler
2506               Записывает в PassParameters->SkylightPdf значение PreviousPassParameters[GPUIndex]->SkylightPdf
2507               Записывает в PassParameters->SkylightInvResolution значение PreviousPassParameters[GPUIndex]->SkylightInvResolution
2508               Записывает в PassParameters->SkylightMipCount значение PreviousPassParameters[GPUIndex]->SkylightMipCount
2511             Объявляет — FLightmapPathTracingRGS::FPermutationDomain PermutationVector;
2512             Вызывает PermutationVector.Set<FLightmapPathTracingRGS::FUseFirstBounceRayGuiding>(Scene->Settings->bUseIrradianceCaching && Scene->Settings->bUseFirstBounceRayGuiding)
2513             Вызывает PermutationVector.Set<FLightmapPathTracingRGS::FUseIrradianceCaching>(Scene->Settings->bUseIrradianceCaching)
2514             Вызывает PermutationVector.Set<FLightmapPathTracingRGS::FUseICBackfaceDetection>(Scene->Settings->bUseIrradianceCaching && Scene->Settings->bUseIrradianceCacheBackfaceDetection)
2515             Объявляет — auto RayGenerationShader = GlobalShaderMap->GetShader<FLightmapPathTracingRGS>(PermutationVector);
2516             Вызывает ClearUnusedGraphResources(RayGenerationShader, PassParameters)
2518             Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("LightmapPathTracing %dx%d", RayTracingResolution.X, RayTracingResolution.Y), PassParameters, ERDGPassFlags::Compute, [PassParameters, this, PipelineState = Scene->RayTracingPipelineState, SBT = Scene->SBT, RayGenerationShader, RayTracingResolution, GPUIndex](FRHICommandList& RHICmdList) { FRHIBatchedShaderParameters& GlobalResources = RHICmdList.GetScratchShaderParameters(); SetShaderParameters(GlobalResources, RayGenerationShader, *PassParameters); check(RHICmdList.GetGPUMask().HasSingleIndex()); RHICmdList.RayTraceDispatch(PipelineState, RayGenerationShader.GetRayTracingShader(), SBT, GlobalResources, RayTracingResolution.X, RayTracingResolution.Y); })
2533             Если (Scene->Settings->bUseFirstBounceRayGuiding)
2535               Объявляет — FFirstBounceRayGuidingCDFBuildCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FFirstBounceRayGuidingCDFBuildCS::FParameters>();
2537               Записывает в PassParameters->BatchedTiles значение GPUBatchedTileRequests.BatchedTilesSRV
2538               Записывает в PassParameters->RayGuidingLuminance значение GraphBuilder.CreateUAV(RayGuidingLuminance)
2539               Записывает в PassParameters->RayGuidingCDFX значение GraphBuilder.CreateUAV(RayGuidingCDFX)
2540               Записывает в PassParameters->RayGuidingCDFY значение GraphBuilder.CreateUAV(RayGuidingCDFY)
2541               Записывает в PassParameters->RayGuidingEndPassIndex значение Scene->Settings->FirstBounceRayGuidingTrialSamples - 1
2543               Если (Scene->Settings->bUseIrradianceCaching)
2545                 Обновляет PassParameters->RayGuidingEndPassIndex операцией += с Scene->Settings->IrradianceCacheQuality
2548               Объявляет — TShaderMapRef<FFirstBounceRayGuidingCDFBuildCS> ComputeShader(GlobalShaderMap);
2549               Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("FirstBounceRayGuidingCDFBuild"), ComputeShader, PassParameters, FIntVector(GPUBatchedTileRequests.BatchedTilesDesc.Num() * 256, 1, 1))
2565 Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamplesPerFrame; SampleIndex++)
2569   Объявляет — TArray<FLightmapTileRequest> PendingShadowTileRequestsOnAllGPUs = PendingTileRequests.FilterByPredicate([NumShadowSamples = Scene->Settings->StationaryLightShadowSamples, MostCommonLODIndex](const FLightmapTileRequest& Tile) { return !Tile.RenderState->IsTileShadowConverged(Tile.VirtualCoordinates, NumShadowSamples) && Tile.RenderState->GeometryInstanceRef.LODIndex == MostCommonLODIndex; });
2573   Если (PendingShadowTileRequestsOnAllGPUs.Num() > 0)
2575     Цикл — for (uint32 GPUIndex = 0; GPUIndex < GNumExplicitGPUsForRendering; GPUIndex++)
2577       Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::FromIndex(GPUIndex))
2579       Объявляет — TArray<FLightmapTileRequest> PendingShadowTileRequests = PendingShadowTileRequestsOnAllGPUs.FilterByPredicate( [GPUIndex](const FLightmapTileRequest& Tile) { uint32 AssignedGPUIndex = (Tile.RenderState->DistributionPrefixSum + Tile.RenderState->RetrieveTileStateIndex(Tile.VirtualCoordinates)) % GNumExplicitGPUsForRendering; return AssignedGPUIndex == GPUIndex; });
2586       Если (PendingShadowTileRequests.Num() == 0)
2586         Переходит к следующей итерации — continue;
2588       Объявляет — TResourceArray<FIntPoint> TilePositionsToClear;
2589       Перебор — for (auto& Tile : PendingShadowTileRequests)
2591         Вызывает TilePositionsToClear.Add(ScratchTilePoolGPU->GetPositionFromLinearAddress(Tile.TileAddressInScratch))
2594       Вызывает ClearScratchTilePoolForMultipleTiles(GraphBuilder, TilePositionsToClear, ScratchTilePoolLayerUAVs, GlobalShaderMap)
2596       Объявляет — FRDGTextureRef GBufferWorldPosition = GraphBuilder.RegisterExternalTexture(ScratchTilePoolGPU->PooledRenderTargets[0], TEXT("GBufferWorldPosition"));
2597       Объявляет — FRDGTextureRef GBufferWorldNormal = GraphBuilder.RegisterExternalTexture(ScratchTilePoolGPU->PooledRenderTargets[1], TEXT("GBufferWorldNormal"));
2598       Объявляет — FRDGTextureRef GBufferShadingNormal = GraphBuilder.RegisterExternalTexture(ScratchTilePoolGPU->PooledRenderTargets[2], TEXT("GBufferShadingNormal"));
2600       Объявляет — FRDGTextureRef ShadowMask = GraphBuilder.RegisterExternalTexture(LightmapTilePoolGPU.PooledRenderTargets[2], TEXT("ShadowMask"));
2601       Объявляет — FRDGTextureRef ShadowMaskSampleCount = GraphBuilder.RegisterExternalTexture(LightmapTilePoolGPU.PooledRenderTargets[3], TEXT("ShadowMaskSampleCount"));
2603       Объявляет — TResourceArray<int32> LightTypeArray;
2604       Объявляет — FBufferRHIRef LightTypeBuffer;
2605       Объявляет — FShaderResourceViewRHIRef LightTypeSRV;
2607       Объявляет — TResourceArray<int32> ChannelIndexArray;
2608       Объявляет — FBufferRHIRef ChannelIndexBuffer;
2609       Объявляет — FShaderResourceViewRHIRef ChannelIndexSRV;
2611       Объявляет — auto& LightSampleIndexArray = *GraphBuilder.AllocObject<TResourceArray<int32>>();
2612       Объявляет — FBufferRHIRef LightSampleIndexBuffer;
2613       Объявляет — FShaderResourceViewRHIRef LightSampleIndexSRV;
2615       Объявляет — TResourceArray<FLightShaderConstants> LightShaderParameterArray;
2616       Объявляет — FBufferRHIRef LightShaderParameterBuffer;
2617       Объявляет — FShaderResourceViewRHIRef LightShaderParameterSRV;
2619       Перебор — for (const FLightmapTileRequest& Tile : PendingShadowTileRequests)
2622         Объявляет — TArray<int32> UnconvergedLightTypeArray;
2623         Объявляет — TArray<int32> UnconvergedChannelIndexArray;
2624         Объявляет — TArray<int32> UnconvergedLightSampleIndexArray;
2625         Объявляет — TArray<FLightShaderConstants> UnconvergedLightShaderParameterArray;
2627         Перебор — for (auto& Pair : Tile.RenderState->RetrieveTileRelevantLightSampleState(Tile.VirtualCoordinates).RelevantDirectionalLightSampleCount)
2629           Если (Pair.Value < Scene->Settings->StationaryLightShadowSamples)
2631             Вызывает UnconvergedLightTypeArray.Add(0)
2632             Вызывает UnconvergedChannelIndexArray.Add(Pair.Key->ShadowMapChannel)
2633             Вызывает UnconvergedLightShaderParameterArray.Add(FLightShaderConstants(Pair.Key->GetLightShaderParameters()))
2634             Вызывает UnconvergedLightSampleIndexArray.Add(Pair.Value)
2638         Перебор — for (auto& Pair : Tile.RenderState->RetrieveTileRelevantLightSampleState(Tile.VirtualCoordinates).RelevantPointLightSampleCount)
2640           Если (Pair.Value < Scene->Settings->StationaryLightShadowSamples)
2642             Вызывает UnconvergedLightTypeArray.Add(1)
2643             Вызывает UnconvergedChannelIndexArray.Add(Pair.Key->ShadowMapChannel)
2644             Вызывает UnconvergedLightShaderParameterArray.Add(FLightShaderConstants(Pair.Key->GetLightShaderParameters()))
2645             Вызывает UnconvergedLightSampleIndexArray.Add(Pair.Value)
2649         Перебор — for (auto& Pair : Tile.RenderState->RetrieveTileRelevantLightSampleState(Tile.VirtualCoordinates).RelevantSpotLightSampleCount)
2651           Если (Pair.Value < Scene->Settings->StationaryLightShadowSamples)
2653             Вызывает UnconvergedLightTypeArray.Add(2)
2654             Вызывает UnconvergedChannelIndexArray.Add(Pair.Key->ShadowMapChannel)
2655             Вызывает UnconvergedLightShaderParameterArray.Add(FLightShaderConstants(Pair.Key->GetLightShaderParameters()))
2656             Вызывает UnconvergedLightSampleIndexArray.Add(Pair.Value)
2660         Перебор — for (auto& Pair : Tile.RenderState->RetrieveTileRelevantLightSampleState(Tile.VirtualCoordinates).RelevantRectLightSampleCount)
2662           Если (Pair.Value < Scene->Settings->StationaryLightShadowSamples)
2664             Вызывает UnconvergedLightTypeArray.Add(3)
2665             Вызывает UnconvergedChannelIndexArray.Add(Pair.Key->ShadowMapChannel)
2666             Вызывает UnconvergedLightShaderParameterArray.Add(FLightShaderConstants(Pair.Key->GetLightShaderParameters()))
2667             Вызывает UnconvergedLightSampleIndexArray.Add(Pair.Value)
2671         Объявляет — int32 PickedLightIndex = Tile.RenderState->RetrieveTileRelevantLightSampleState(Tile.VirtualCoordinates).RoundRobinIndex % UnconvergedLightTypeArray.Num();
2673         Вызывает LightTypeArray.Add(UnconvergedLightTypeArray[PickedLightIndex])
2674         Вызывает ChannelIndexArray.Add(UnconvergedChannelIndexArray[PickedLightIndex])
2675         Вызывает LightSampleIndexArray.Add(UnconvergedLightSampleIndexArray[PickedLightIndex])
2676         Вызывает LightShaderParameterArray.Add(UnconvergedLightShaderParameterArray[PickedLightIndex])
2678         Операция — Tile.RenderState->RetrieveTileRelevantLightSampleState(Tile.VirtualCoordinates).RoundRobinIndex++
2681         Объявляет — int32 LightIndex = 0;
2682         Объявляет — bool bFoundPickedLight = false;
2684         Перебор — for (auto& Pair : Tile.RenderState->RetrieveTileRelevantLightSampleState(Tile.VirtualCoordinates).RelevantDirectionalLightSampleCount)
2686           Если (Pair.Value < Scene->Settings->StationaryLightShadowSamples)
2688             Если (LightIndex == PickedLightIndex)
2690               Операция — Pair.Value++
2691               Записывает в bFoundPickedLight значение true
2692               Выходит из ближайшего цикла или switch — break;
2694             Операция — LightIndex++
2698         Перебор — for (auto& Pair : Tile.RenderState->RetrieveTileRelevantLightSampleState(Tile.VirtualCoordinates).RelevantPointLightSampleCount)
2700           Если (Pair.Value < Scene->Settings->StationaryLightShadowSamples)
2702             Если (LightIndex == PickedLightIndex)
2704               Операция — Pair.Value++
2705               Записывает в bFoundPickedLight значение true
2706               Выходит из ближайшего цикла или switch — break;
2708             Операция — LightIndex++
2712         Перебор — for (auto& Pair : Tile.RenderState->RetrieveTileRelevantLightSampleState(Tile.VirtualCoordinates).RelevantSpotLightSampleCount)
2714           Если (Pair.Value < Scene->Settings->StationaryLightShadowSamples)
2716             Если (LightIndex == PickedLightIndex)
2718               Операция — Pair.Value++
2719               Записывает в bFoundPickedLight значение true
2720               Выходит из ближайшего цикла или switch — break;
2722             Операция — LightIndex++
2726         Перебор — for (auto& Pair : Tile.RenderState->RetrieveTileRelevantLightSampleState(Tile.VirtualCoordinates).RelevantRectLightSampleCount)
2728           Если (Pair.Value < Scene->Settings->StationaryLightShadowSamples)
2730             Если (LightIndex == PickedLightIndex)
2732               Операция — Pair.Value++
2733               Записывает в bFoundPickedLight значение true
2734               Выходит из ближайшего цикла или switch — break;
2736             Операция — LightIndex++
2740         Вызывает check(bFoundPickedLight)
2744       Вызывает check(PendingShadowTileRequests.Num() == LightTypeArray.Num())
2747       Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("LightTypeBuffer"), LightTypeArray.GetResourceDataSize()) .AddUsage(EBufferUsageFlags::Dynamic | EBufferUsageFlags::ShaderResource) .SetGPUMask(FRHIGPUMask::FromIndex(GPUIndex)) .SetInitActionResourceArray(&LightTypeArray) .DetermineInitialState();
2754       Записывает в LightTypeBuffer значение RHICmdList.CreateBuffer(CreateDesc)
2755       Записывает в LightTypeSRV значение RHICmdList.CreateShaderResourceView( LightTypeBuffer, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_SINT))
2763       Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("ChannelIndexBuffer"), ChannelIndexArray.GetResourceDataSize()) .AddUsage(EBufferUsageFlags::Dynamic | EBufferUsageFlags::ShaderResource) .SetGPUMask(FRHIGPUMask::FromIndex(GPUIndex)) .SetInitActionResourceArray(&ChannelIndexArray) .DetermineInitialState();
2770       Записывает в ChannelIndexBuffer значение RHICmdList.CreateBuffer(CreateDesc)
2771       Записывает в ChannelIndexSRV значение RHICmdList.CreateShaderResourceView( ChannelIndexBuffer, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_SINT))
2779       Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("LightSampleIndexSRV"), LightSampleIndexArray.GetResourceDataSize()) .AddUsage(EBufferUsageFlags::Dynamic | EBufferUsageFlags::ShaderResource) .SetGPUMask(FRHIGPUMask::FromIndex(GPUIndex)) .SetInitActionResourceArray(&LightSampleIndexArray) .DetermineInitialState();
2786       Записывает в LightSampleIndexBuffer значение RHICmdList.CreateBuffer(CreateDesc)
2787       Записывает в LightSampleIndexSRV значение RHICmdList.CreateShaderResourceView( LightSampleIndexBuffer, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_SINT))
2795       Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured<FLightShaderConstants>(TEXT("LightShaderParameterBuffer"), LightShaderParameterArray.Num()) .AddUsage(EBufferUsageFlags::Dynamic | EBufferUsageFlags::ShaderResource) .SetGPUMask(FRHIGPUMask::FromIndex(GPUIndex)) .SetInitActionResourceArray(&LightShaderParameterArray) .DetermineInitialState();
2802       Записывает в LightShaderParameterBuffer значение RHICmdList.CreateBuffer(CreateDesc)
2803       Записывает в LightShaderParameterSRV значение RHICmdList.CreateShaderResourceView(LightShaderParameterBuffer, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(LightShaderParameterBuffer))
2808       Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FLightmapGBufferPassParameters>();
2809       Записывает в PassParameters->View значение Scene->ReferenceView->ViewUniformBuffer
2810       Записывает в PassParameters->Scene значение SceneUniforms.GetBuffer(GraphBuilder)
2811       Записывает в PassParameters->PassUniformBuffer значение PassUniformBuffer
2812       Записывает в PassParameters->InstanceCulling значение InstanceCullingUniformBuffer
2814       Цикл — for (int32 TileIndex = 0; TileIndex < PendingShadowTileRequests.Num(); TileIndex++)
2816         Объявляет — const FLightmapTileRequest& Tile = PendingShadowTileRequests[TileIndex];
2818         Объявляет — float ScaleX = Tile.RenderState->GetPaddedSizeInTiles().X * GPreviewLightmapVirtualTileSize * 1.0f / (1 << Tile.VirtualCoordinates.MipLevel) / GPreviewLightmapPhysicalTileSize;
2819         Объявляет — float ScaleY = Tile.RenderState->GetPaddedSizeInTiles().Y * GPreviewLightmapVirtualTileSize * 1.0f / (1 << Tile.VirtualCoordinates.MipLevel) / GPreviewLightmapPhysicalTileSize;
2820         Объявляет — float BiasX = (1.0f * (-Tile.VirtualCoordinates.Position.X * GPreviewLightmapVirtualTileSize) - (-GPreviewLightmapTileBorderSize)) / GPreviewLightmapPhysicalTileSize;
2821         Объявляет — float BiasY = (1.0f * (-Tile.VirtualCoordinates.Position.Y * GPreviewLightmapVirtualTileSize) - (-GPreviewLightmapTileBorderSize)) / GPreviewLightmapPhysicalTileSize;
2823         Объявляет — FVector4f VirtualTexturePhysicalTileCoordinateScaleAndBias = FVector4f(ScaleX, ScaleY, BiasX, BiasY);
2825         Объявляет — TArray<FMeshBatch> MeshBatches = Tile.RenderState->GeometryInstanceRef.GetMeshBatchesForGBufferRendering(Tile.VirtualCoordinates);
2827         Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("LightmapGBuffer"), PassParameters, ERDGPassFlags::Raster, [ this, ReferenceView = Scene->ReferenceView, PrimitiveId = Scene->GetPrimitiveIdForGPUScene(Tile.RenderState->GeometryInstanceRef), MeshBatches, VirtualTexturePhysicalTileCoordinateScaleAndBias, RenderPassIndex = LightSampleIndexArray[TileIndex], ScratchTilePoolOffset = ScratchTilePoolGPU->GetPositionFromLinearAddress(Tile.TileAddressInScratch) * GPreviewLightmapPhysicalTileSize ](FRHICommandListImmediate& RHICmdList) { RHICmdList.SetViewport(0, 0, 0.0f, GPreviewLightmapPhysicalTileSize, GPreviewLightmapPhysicalTileSize, 1.0f); RenderMeshBatchesIntoGBuffer( RHICmdList, ReferenceView.Get(), PrimitiveId, MeshBatches, VirtualTexturePhysicalTileCoordinateScaleAndBias, RenderPassIndex, ScratchTilePoolOffset); GPrimitiveIdVertexBufferPool.DiscardAll(); })
2857       Ветка препроцессора — #if RHI_RAYTRACING
2858         Если (IsRayTracingEnabled())
2860           Объявляет — FGPUBatchedTileRequests GPUBatchedTileRequests;
2861           Вызывает GPUBatchedTileRequests.BuildFromTileDescs(PendingShadowTileRequests,LightmapTilePoolGPU, *ScratchTilePoolGPU)
2862           Цикл — for (int32 TileIndex = 0; TileIndex < PendingShadowTileRequests.Num(); TileIndex++)
2864             Записывает в GPUBatchedTileRequests.BatchedTilesDesc[TileIndex].RenderPassIndex значение LightSampleIndexArray[TileIndex]
2866           Вызывает GPUBatchedTileRequests.Commit(GPUIndex)
2869           Вызывает GraphBuilder.AllocObject<FShaderResourceViewRHIRef>(GPUBatchedTileRequests.BatchedTilesSRV)
2871           Объявляет — FIntPoint RayTracingResolution;
2872           Записывает в RayTracingResolution.X значение GPreviewLightmapPhysicalTileSize * GPUBatchedTileRequests.BatchedTilesDesc.Num()
2873           Записывает в RayTracingResolution.Y значение GPreviewLightmapPhysicalTileSize
2875           Объявляет — FStationaryLightShadowTracingRGS::FParameters* PassParameters = GraphBuilder.AllocParameters<FStationaryLightShadowTracingRGS::FParameters>();
2876           Записывает в PassParameters->ViewUniformBuffer значение Scene->ReferenceView->ViewUniformBuffer
2877           Записывает в PassParameters->Scene значение SceneUniforms.GetBuffer(GraphBuilder)
2878           Записывает в PassParameters->TLAS значение Scene->RayTracingSceneSRV
2879           Записывает в PassParameters->BatchedTiles значение GPUBatchedTileRequests.BatchedTilesSRV
2880           Записывает в PassParameters->LightTypeArray значение HoldReference(GraphBuilder, LightTypeSRV)
2881           Записывает в PassParameters->ChannelIndexArray значение HoldReference(GraphBuilder, ChannelIndexSRV)
2882           Записывает в PassParameters->LightSampleIndexArray значение HoldReference(GraphBuilder, LightSampleIndexSRV)
2883           Записывает в PassParameters->LightShaderParametersArray значение HoldReference(GraphBuilder, LightShaderParameterSRV)
2884           Записывает в PassParameters->GBufferWorldPosition значение GBufferWorldPosition
2885           Записывает в PassParameters->GBufferWorldNormal значение GBufferWorldNormal
2886           Записывает в PassParameters->GBufferShadingNormal значение GBufferShadingNormal
2887           Записывает в PassParameters->ShadowMask значение GraphBuilder.CreateUAV(ShadowMask)
2888           Записывает в PassParameters->ShadowMaskSampleCount значение GraphBuilder.CreateUAV(ShadowMaskSampleCount)
2890           Объявляет — auto RayGenerationShader = GlobalShaderMap->GetShader<FStationaryLightShadowTracingRGS>();
2891           Вызывает ClearUnusedGraphResources(RayGenerationShader, PassParameters)
2893           Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("StationaryLightShadowTracing %dx%d", RayTracingResolution.X, RayTracingResolution.Y), PassParameters, ERDGPassFlags::Compute, [PassParameters, this, PipelineState = Scene->RayTracingPipelineState, SBT = Scene->SBT, RayGenerationShader, RayTracingResolution](FRHICommandList& RHICmdList) { FRHIBatchedShaderParameters& GlobalResources = RHICmdList.GetScratchShaderParameters(); SetShaderParameters(GlobalResources, RayGenerationShader, *PassParameters); RHICmdList.RayTraceDispatch(PipelineState, RayGenerationShader.GetRayTracingShader(), SBT, GlobalResources, RayTracingResolution.X, RayTracingResolution.Y); })
2912 Если (!bInsideBackgroundTick)
2914   Объявляет — TArray<FTransferResourceParams> Params;
2916   Перебор — for (const FLightmapTileRequest& Tile : PendingTileRequests)
2918     Объявляет — uint32 AssignedGPUIndex = (Tile.RenderState->DistributionPrefixSum + Tile.RenderState->RetrieveTileStateIndex(Tile.VirtualCoordinates)) % GNumExplicitGPUsForRendering;
2919     Если (AssignedGPUIndex != 0)
2921       Объявляет — auto TransferTexture = [&](int32 RenderTargetIndex) { FIntRect GPURect; GPURect.Min = LightmapTilePoolGPU.GetPositionFromLinearAddress(Tile.TileAddressInWorkingSet) * LightmapTilePoolGPU.LayerFormatAndTileSize[RenderTargetIndex].TileSize; GPURect.Max = GPURect.Min + LightmapTilePoolGPU.LayerFormatAndTileSize[RenderTargetIndex].TileSize; Params.Add(FTransferResourceParams(LightmapTilePoolGPU.PooledRenderTargets[RenderTargetIndex]->GetRHI(), GPURect, AssignedGPUIndex, 0, true, true)); };
2928       Вызывает TransferTexture(0)
2929       Вызывает TransferTexture(1)
2930       Вызывает TransferTexture(2)
2931       Вызывает TransferTexture(3)
2932       Вызывает TransferTexture(4)
2934       Если (Scene->Settings->bUseFirstBounceRayGuiding)
2936         Вызывает TransferTexture(5)
2937         Вызывает TransferTexture(6)
2938         Вызывает TransferTexture(7)
2943   Вызывает AddPass(GraphBuilder, RDG_EVENT_NAME("TransferResources"), [LocalParams = MoveTemp(Params)](FRHICommandList& RHICmdList) { RHICmdList.TransferResources(LocalParams); })
2951 Объявляет — FGPUBatchedTileRequests GPUBatchedTileRequests;
2952 Вызывает GPUBatchedTileRequests.BuildFromTileDescs(PendingTileRequests, LightmapTilePoolGPU, *ScratchTilePoolGPU)
2953 Вызывает GPUBatchedTileRequests.Commit(0)
2955 Вызывает GraphBuilder.AllocObject<FShaderResourceViewRHIRef>(GPUBatchedTileRequests.BatchedTilesSRV)
2958 Объявляет — FRDGTextureRef IrradianceAndSampleCount = GraphBuilder.RegisterExternalTexture(LightmapTilePoolGPU.PooledRenderTargets[0], TEXT("IrradianceAndSampleCount"));
2959 Объявляет — FRDGTextureRef SHDirectionality = GraphBuilder.RegisterExternalTexture(LightmapTilePoolGPU.PooledRenderTargets[1], TEXT("SHDirectionality"));
2960 Объявляет — FRDGTextureRef ShadowMask = GraphBuilder.RegisterExternalTexture(LightmapTilePoolGPU.PooledRenderTargets[2], TEXT("ShadowMask"));
2961 Объявляет — FRDGTextureRef ShadowMaskSampleCount = GraphBuilder.RegisterExternalTexture(LightmapTilePoolGPU.PooledRenderTargets[3], TEXT("ShadowMaskSampleCount"));
2962 Объявляет — FRDGTextureRef SHCorrectionAndStationarySkyLightBentNormal = GraphBuilder.RegisterExternalTexture(LightmapTilePoolGPU.PooledRenderTargets[4], TEXT("SHCorrectionAndStationarySkyLightBentNormal"));
2964 Объявляет — FIntPoint RayTracingResolution;
2965 Записывает в RayTracingResolution.X значение GPreviewLightmapPhysicalTileSize * GPUBatchedTileRequests.BatchedTilesDesc.Num()
2966 Записывает в RayTracingResolution.Y значение GPreviewLightmapPhysicalTileSize
2968 Если (OutputRenderTargets[0] != nullptr)
2970   Объявляет — FRDGTextureRef RenderTargetTileAtlas = GraphBuilder.RegisterExternalTexture(OutputRenderTargets[0], TEXT("GPULightmassRenderTargetTileAtlas0"));
2972   Объявляет — FSelectiveLightmapOutputCS::FPermutationDomain PermutationVector;
2973   Вызывает PermutationVector.Set<FSelectiveLightmapOutputCS::FOutputLayerDim>(0)
2974   Вызывает PermutationVector.Set<FSelectiveLightmapOutputCS::FDrawProgressBars>(Scene->Settings->bShowProgressBars)
2976   Объявляет — auto Shader = GlobalShaderMap->GetShader<FSelectiveLightmapOutputCS>(PermutationVector);
2978   Объявляет — FSelectiveLightmapOutputCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FSelectiveLightmapOutputCS::FParameters>();
2979   Записывает в PassParameters->NumBatchedTiles значение GPUBatchedTileRequests.BatchedTilesDesc.Num()
2980   Записывает в PassParameters->NumTotalSamples значение NumTotalPassesToRender
2981   Записывает в PassParameters->NumIrradianceCachePasses значение Scene->Settings->bUseIrradianceCaching ? Scene->Settings->IrradianceCacheQuality : 0
2982   Записывает в PassParameters->NumRayGuidingTrialSamples значение Scene->Settings->bUseFirstBounceRayGuiding ? Scene->Settings->FirstBounceRayGuidingTrialSamples : 0
2983   Записывает в PassParameters->BatchedTiles значение GPUBatchedTileRequests.BatchedTilesSRV
2984   Записывает в PassParameters->OutputTileAtlas значение GraphBuilder.CreateUAV(RenderTargetTileAtlas)
2985   Записывает в PassParameters->IrradianceAndSampleCount значение GraphBuilder.CreateUAV(IrradianceAndSampleCount)
2986   Записывает в PassParameters->SHDirectionality значение GraphBuilder.CreateUAV(SHDirectionality)
2987   Записывает в PassParameters->SHCorrectionAndStationarySkyLightBentNormal значение GraphBuilder.CreateUAV(SHCorrectionAndStationarySkyLightBentNormal)
2989   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("SelectiveLightmapOutput 0"), Shader, PassParameters, FComputeShaderUtils::GetGroupCount(RayTracingResolution, FComputeShaderUtils::kGolden2DGroupSize))
2997 Если (OutputRenderTargets[1] != nullptr)
2999   Объявляет — FRDGTextureRef RenderTargetTileAtlas = GraphBuilder.RegisterExternalTexture(OutputRenderTargets[1], TEXT("GPULightmassRenderTargetTileAtlas1"));
3001   Объявляет — FSelectiveLightmapOutputCS::FPermutationDomain PermutationVector;
3002   Вызывает PermutationVector.Set<FSelectiveLightmapOutputCS::FOutputLayerDim>(1)
3003   Вызывает PermutationVector.Set<FSelectiveLightmapOutputCS::FDrawProgressBars>(Scene->Settings->bShowProgressBars)
3005   Объявляет — auto Shader = GlobalShaderMap->GetShader<FSelectiveLightmapOutputCS>(PermutationVector);
3007   Объявляет — FSelectiveLightmapOutputCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FSelectiveLightmapOutputCS::FParameters>();
3008   Записывает в PassParameters->NumBatchedTiles значение GPUBatchedTileRequests.BatchedTilesDesc.Num()
3009   Записывает в PassParameters->NumTotalSamples значение NumTotalPassesToRender
3010   Записывает в PassParameters->NumIrradianceCachePasses значение Scene->Settings->bUseIrradianceCaching ? Scene->Settings->IrradianceCacheQuality : 0
3011   Записывает в PassParameters->NumRayGuidingTrialSamples значение Scene->Settings->bUseFirstBounceRayGuiding ? Scene->Settings->FirstBounceRayGuidingTrialSamples : 0
3012   Записывает в PassParameters->BatchedTiles значение GPUBatchedTileRequests.BatchedTilesSRV
3013   Записывает в PassParameters->OutputTileAtlas значение GraphBuilder.CreateUAV(RenderTargetTileAtlas)
3014   Записывает в PassParameters->IrradianceAndSampleCount значение GraphBuilder.CreateUAV(IrradianceAndSampleCount)
3015   Записывает в PassParameters->SHDirectionality значение GraphBuilder.CreateUAV(SHDirectionality)
3016   Записывает в PassParameters->SHCorrectionAndStationarySkyLightBentNormal значение GraphBuilder.CreateUAV(SHCorrectionAndStationarySkyLightBentNormal)
3018   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("SelectiveLightmapOutput 1"), Shader, PassParameters, FComputeShaderUtils::GetGroupCount(RayTracingResolution, FComputeShaderUtils::kGolden2DGroupSize))
3026 Если (OutputRenderTargets[2] != nullptr)
3028   Объявляет — FRDGTextureRef RenderTargetTileAtlas = GraphBuilder.RegisterExternalTexture(OutputRenderTargets[2], TEXT("GPULightmassRenderTargetTileAtlas2"));
3030   Объявляет — FSelectiveLightmapOutputCS::FPermutationDomain PermutationVector;
3031   Вызывает PermutationVector.Set<FSelectiveLightmapOutputCS::FOutputLayerDim>(2)
3032   Вызывает PermutationVector.Set<FSelectiveLightmapOutputCS::FDrawProgressBars>(false)
3034   Объявляет — auto Shader = GlobalShaderMap->GetShader<FSelectiveLightmapOutputCS>(PermutationVector);
3036   Объявляет — FSelectiveLightmapOutputCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FSelectiveLightmapOutputCS::FParameters>();
3037   Записывает в PassParameters->NumBatchedTiles значение GPUBatchedTileRequests.BatchedTilesDesc.Num()
3038   Записывает в PassParameters->NumTotalSamples значение NumTotalPassesToRender
3039   Записывает в PassParameters->BatchedTiles значение GPUBatchedTileRequests.BatchedTilesSRV
3040   Записывает в PassParameters->OutputTileAtlas значение GraphBuilder.CreateUAV(RenderTargetTileAtlas)
3041   Записывает в PassParameters->ShadowMask значение GraphBuilder.CreateUAV(ShadowMask)
3042   Записывает в PassParameters->ShadowMaskSampleCount значение GraphBuilder.CreateUAV(ShadowMaskSampleCount)
3044   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("SelectiveLightmapOutput 2"), Shader, PassParameters, FComputeShaderUtils::GetGroupCount(RayTracingResolution, FComputeShaderUtils::kGolden2DGroupSize))
3052 Если (OutputRenderTargets[3] != nullptr)
3054   Объявляет — FRDGTextureRef RenderTargetTileAtlas = GraphBuilder.RegisterExternalTexture(OutputRenderTargets[3], TEXT("GPULightmassRenderTargetTileAtlas3"));
3056   Объявляет — FSelectiveLightmapOutputCS::FPermutationDomain PermutationVector;
3057   Вызывает PermutationVector.Set<FSelectiveLightmapOutputCS::FOutputLayerDim>(3)
3058   Вызывает PermutationVector.Set<FSelectiveLightmapOutputCS::FDrawProgressBars>(false)
3060   Объявляет — auto Shader = GlobalShaderMap->GetShader<FSelectiveLightmapOutputCS>(PermutationVector);
3062   Объявляет — FSelectiveLightmapOutputCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FSelectiveLightmapOutputCS::FParameters>();
3063   Записывает в PassParameters->NumBatchedTiles значение GPUBatchedTileRequests.BatchedTilesDesc.Num()
3064   Записывает в PassParameters->BatchedTiles значение GPUBatchedTileRequests.BatchedTilesSRV
3065   Записывает в PassParameters->OutputTileAtlas значение GraphBuilder.CreateUAV(RenderTargetTileAtlas)
3066   Записывает в PassParameters->IrradianceAndSampleCount значение GraphBuilder.CreateUAV(IrradianceAndSampleCount)
3067   Записывает в PassParameters->SHCorrectionAndStationarySkyLightBentNormal значение GraphBuilder.CreateUAV(SHCorrectionAndStationarySkyLightBentNormal)
3069   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("SelectiveLightmapOutput 3"), Shader, PassParameters, FComputeShaderUtils::GetGroupCount(RayTracingResolution, FComputeShaderUtils::kGolden2DGroupSize))
3079 Вызывает GraphBuilder.AddPostExecuteCallback([this] { Scene->DestroyRayTracingScene(); })
3086 Объявляет — auto ConvergedTileRequests = PendingTileRequests.FilterByPredicate( [ NumGISamples = NumTotalPassesToRender, NumShadowSamples = Scene->Settings->StationaryLightShadowSamples, bOnlyBakeWhatYouSee = bOnlyBakeWhatYouSee, bDenoiseDuringInteractiveBake = bDenoiseDuringInteractiveBake ](const FLightmapTileRequest& TileRequest) { return (TileRequest.VirtualCoordinates.MipLevel == 0 || bDenoiseDuringInteractiveBake || bOnlyBakeWhatYouSee) && // Only mip 0 tiles will be saved TileRequest.RenderState->IsTileGIConverged(TileRequest.VirtualCoordinates, NumGISamples) && TileRequest.RenderState->IsTileShadowConverged(TileRequest.VirtualCoordinates, NumShadowSamples); } );
3100 Если (ConvergedTileRequests.Num() > 0)
3102   Объявляет — int32 NewSize = FMath::CeilToInt(FMath::Sqrt(static_cast<float>(ConvergedTileRequests.Num())));
3104   Перебор — for (const FLightmapTileRequest& Tile : ConvergedTileRequests)
3106     Записывает в Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).OngoingReadbackRevision значение CurrentRevision
3109   Цикл — for (uint32 GPUIndex = 0; GPUIndex < GNumExplicitGPUsForRendering; GPUIndex++)
3111     Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::FromIndex(GPUIndex))
3113     Объявляет — auto ConvergedTileRequestsOnCurrentGPU = ConvergedTileRequests.FilterByPredicate( [GPUIndex](const FLightmapTileRequest& Tile) { uint32 AssignedGPUIndex = (Tile.RenderState->DistributionPrefixSum + Tile.RenderState->RetrieveTileStateIndex(Tile.VirtualCoordinates)) % GNumExplicitGPUsForRendering; return AssignedGPUIndex == GPUIndex; });
3120     Если (ConvergedTileRequestsOnCurrentGPU.Num() == 0)
3120       Переходит к следующей итерации — continue;
3122     Объявляет — FLightmapReadbackGroup* ReadbackGroupToUse = nullptr;
3124     Перебор — for (TUniquePtr<FLightmapReadbackGroup>& ReadbackGroup : RecycledReadbacks)
3126       Если (ReadbackGroup->bIsFree && ReadbackGroup->ReadbackTilePoolGPU->SizeInTiles.X >= NewSize && ReadbackGroup->GPUIndex == GPUIndex)
3128         Записывает в ReadbackGroupToUse значение ReadbackGroup.Get()
3129         Выходит из ближайшего цикла или switch — break;
3133     Если (ReadbackGroupToUse == nullptr)
3135       Объявляет — int32 NewIndex = RecycledReadbacks.Add(MakeUnique<FLightmapReadbackGroup>());
3136       Записывает в ReadbackGroupToUse значение RecycledReadbacks[NewIndex].Get()
3139     Объявляет — FLightmapReadbackGroup& LightmapReadbackGroup = *ReadbackGroupToUse;
3140     Записывает в LightmapReadbackGroup.bIsFree значение false
3141     Записывает в LightmapReadbackGroup.Revision значение CurrentRevision
3142     Записывает в LightmapReadbackGroup.GPUIndex значение GPUIndex
3143     Записывает в LightmapReadbackGroup.ConvergedTileRequests значение ConvergedTileRequestsOnCurrentGPU
3144     Если (!LightmapReadbackGroup.ReadbackTilePoolGPU.IsValid())
3146       Записывает в LightmapReadbackGroup.ReadbackTilePoolGPU значение MakeUnique<FLightmapTilePoolGPU>(GraphBuilder.RHICmdList, 4, FIntPoint(NewSize, NewSize), FIntPoint(GPreviewLightmapPhysicalTileSize, GPreviewLightmapPhysicalTileSize))
3147       Записывает в LightmapReadbackGroup.StagingHQLayer0Readback значение MakeUnique<FRHIGPUTextureReadback>(TEXT("StagingHQLayer0Readback"))
3148       Записывает в LightmapReadbackGroup.StagingHQLayer1Readback значение MakeUnique<FRHIGPUTextureReadback>(TEXT("StagingHQLayer1Readback"))
3149       Записывает в LightmapReadbackGroup.StagingShadowMaskReadback значение MakeUnique<FRHIGPUTextureReadback>(TEXT("StagingShadowMaskReadback"))
3150       Записывает в LightmapReadbackGroup.StagingSkyOcclusionReadback значение MakeUnique<FRHIGPUTextureReadback>(TEXT("StagingSkyOcclusionReadback"))
3153     Объявляет — FGPUBatchedTileRequests GPUBatchedTileRequests;
3154     Вызывает GPUBatchedTileRequests.BuildFromTileDescs(LightmapReadbackGroup.ConvergedTileRequests, LightmapTilePoolGPU, *ScratchTilePoolGPU)
3155     Вызывает GPUBatchedTileRequests.Commit(GPUIndex)
3157     Вызывает GraphBuilder.AllocObject<FShaderResourceViewRHIRef>(GPUBatchedTileRequests.BatchedTilesSRV)
3159     Объявляет — FIntPoint DispatchResolution;
3160     Записывает в DispatchResolution.X значение GPreviewLightmapPhysicalTileSize * GPUBatchedTileRequests.BatchedTilesDesc.Num()
3161     Записывает в DispatchResolution.Y значение GPreviewLightmapPhysicalTileSize
3163     Объявляет — FRDGTextureRef IrradianceAndSampleCount = GraphBuilder.RegisterExternalTexture(LightmapTilePoolGPU.PooledRenderTargets[0], TEXT("IrradianceAndSampleCount"));
3164     Объявляет — FRDGTextureRef SHDirectionality = GraphBuilder.RegisterExternalTexture(LightmapTilePoolGPU.PooledRenderTargets[1], TEXT("SHDirectionality"));
3165     Объявляет — FRDGTextureRef ShadowMask = GraphBuilder.RegisterExternalTexture(LightmapTilePoolGPU.PooledRenderTargets[2], TEXT("ShadowMask"));
3166     Объявляет — FRDGTextureRef ShadowMaskSampleCount = GraphBuilder.RegisterExternalTexture(LightmapTilePoolGPU.PooledRenderTargets[3], TEXT("ShadowMaskSampleCount"));
3167     Объявляет — FRDGTextureRef SHCorrectionAndStationarySkyLightBentNormal = GraphBuilder.RegisterExternalTexture(LightmapTilePoolGPU.PooledRenderTargets[4], TEXT("SHCorrectionAndStationarySkyLightBentNormal"));
3169     Объявляет — FRDGTextureRef StagingHQLayer0 = GraphBuilder.RegisterExternalTexture(LightmapReadbackGroup.ReadbackTilePoolGPU->PooledRenderTargets[0], TEXT("StagingHQLayer0"));
3170     Объявляет — FRDGTextureRef StagingHQLayer1 = GraphBuilder.RegisterExternalTexture(LightmapReadbackGroup.ReadbackTilePoolGPU->PooledRenderTargets[1], TEXT("StagingHQLayer1"));
3171     Объявляет — FRDGTextureRef StagingShadowMask = GraphBuilder.RegisterExternalTexture(LightmapReadbackGroup.ReadbackTilePoolGPU->PooledRenderTargets[2], TEXT("StagingShadowMask"));
3172     Объявляет — FRDGTextureRef StagingSkyOcclusion = GraphBuilder.RegisterExternalTexture(LightmapReadbackGroup.ReadbackTilePoolGPU->PooledRenderTargets[3], TEXT("StagingSkyOcclusion"));
3175     Объявляет — FCopyConvergedLightmapTilesCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FCopyConvergedLightmapTilesCS::FParameters>();
3177     Записывает в PassParameters->NumBatchedTiles значение GPUBatchedTileRequests.BatchedTilesDesc.Num()
3178     Записывает в PassParameters->StagingPoolSizeX значение LightmapReadbackGroup.ReadbackTilePoolGPU->SizeInTiles.X
3179     Записывает в PassParameters->BatchedTiles значение GPUBatchedTileRequests.BatchedTilesSRV
3180     Записывает в PassParameters->IrradianceAndSampleCount значение GraphBuilder.CreateUAV(IrradianceAndSampleCount)
3181     Записывает в PassParameters->SHDirectionality значение GraphBuilder.CreateUAV(SHDirectionality)
3182     Записывает в PassParameters->SHCorrectionAndStationarySkyLightBentNormal значение GraphBuilder.CreateUAV(SHCorrectionAndStationarySkyLightBentNormal)
3183     Записывает в PassParameters->ShadowMask значение GraphBuilder.CreateUAV(ShadowMask)
3184     Записывает в PassParameters->ShadowMaskSampleCount значение GraphBuilder.CreateUAV(ShadowMaskSampleCount)
3185     Записывает в PassParameters->StagingHQLayer0 значение GraphBuilder.CreateUAV(StagingHQLayer0)
3186     Записывает в PassParameters->StagingHQLayer1 значение GraphBuilder.CreateUAV(StagingHQLayer1)
3187     Записывает в PassParameters->StagingShadowMask значение GraphBuilder.CreateUAV(StagingShadowMask)
3188     Записывает в PassParameters->StagingSkyOcclusion значение GraphBuilder.CreateUAV(StagingSkyOcclusion)
3190     Объявляет — TShaderMapRef<FCopyConvergedLightmapTilesCS> ComputeShader(GlobalShaderMap);
3191     Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("CopyConvergedLightmapTiles"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(DispatchResolution, FComputeShaderUtils::kGolden2DGroupSize))
3199     Вызывает AddEnqueueCopyPass(GraphBuilder, LightmapReadbackGroup.StagingHQLayer0Readback.Get(), StagingHQLayer0)
3200     Вызывает AddEnqueueCopyPass(GraphBuilder, LightmapReadbackGroup.StagingHQLayer1Readback.Get(), StagingHQLayer1)
3201     Вызывает AddEnqueueCopyPass(GraphBuilder, LightmapReadbackGroup.StagingShadowMaskReadback.Get(), StagingShadowMask)
3202     Вызывает AddEnqueueCopyPass(GraphBuilder, LightmapReadbackGroup.StagingSkyOcclusionReadback.Get(), StagingSkyOcclusion)
3204     Вызывает OngoingReadbacks.Emplace(ReadbackGroupToUse)
3209 Вызывает PendingTileRequests.Empty()
3211 Операция — FrameNumber++
```

<a id="sym-245753"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c90802

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 1660 · function

```
const FShaderResourceViewRHIRef & GPULightmass::FLightmapRenderer::Finalize::__anond268e5c90802(FRDGBuilder& GraphBuilder, const FShaderResourceViewRHIRef& View)
```

Лямбда AST · строки 1660–1662

```
1659 Захват лямбды — []
1661 Возвращает *GraphBuilder.AllocObject<FShaderResourceViewRHIRef>(View)
```

<a id="sym-245754"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c90902

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 1670 · function

```
GPULightmass::FLightmapRenderer::Finalize::__anond268e5c90902(const FLightmapTileRequest& Tile)
```

Лямбда AST · строки 1670–1672

```
1669 Захват лямбды — [CurrentRevision = CurrentRevision, bDenoiseDuringInteractiveBake = bDenoiseDuringInteractiveBake]
1671 Возвращает Tile.RenderState->DoesTileHaveValidCPUData(Tile.VirtualCoordinates, CurrentRevision) || (bDenoiseDuringInteractiveBake && Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).OngoingReadbackRevision == CurrentRevision && Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).bCanBeDenoised)
```

<a id="sym-245755"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c90a02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 1747 · function

```
GPULightmass::FLightmapRenderer::Finalize::__anond268e5c90a02(int32 TileIndex)
```

Лямбда AST · строки 1747–1792

```
1746 Захват лямбды — [&]
1748 Объявляет — FIntPoint SrcTilePosition(TileUploadRequests[TileIndex].VirtualCoordinates.Position);
1749 Объявляет — FIntPoint DstTilePosition(TileIndex % UploadTilePoolGPU->SizeInTiles.X, TileIndex / UploadTilePoolGPU->SizeInTiles.X);
1751 Объявляет — const int32 SrcRowPitchInPixels = TileUploadRequests[TileIndex].RenderState->GetPaddedSizeAtMipLevel(TileUploadRequests[TileIndex].VirtualCoordinates.MipLevel).X;
1752 Объявляет — const int32 DstRowPitchInPixels = DstRowPitch / sizeof(FLinearColor);
1754 Цикл — for (int32 Y = 0; Y < GPreviewLightmapPhysicalTileSize; Y++)
1756   Цикл — for (int32 X = 0; X < GPreviewLightmapPhysicalTileSize; X++)
1758     Объявляет — bool bLoadingOutOfBounds = false;
1760     Объявляет — FIntPoint SrcVirtualTexelPosition = FIntPoint(X, Y) - FIntPoint(GPreviewLightmapTileBorderSize, GPreviewLightmapTileBorderSize);
1761     Объявляет — FIntPoint SrcTileToLoad = SrcTilePosition;
1763     Записывает в bLoadingOutOfBounds значение ClampTexelPositionAndOffsetTile(SrcVirtualTexelPosition, SrcTileToLoad, TileUploadRequests[TileIndex].RenderState->GetPaddedSizeInTilesAtMipLevel(TileUploadRequests[TileIndex].VirtualCoordinates.MipLevel))
1765     Объявляет — int32 SrcLinearIndex = SrcVirtualTexelPosition.Y * GPreviewLightmapVirtualTileSize + SrcVirtualTexelPosition.X;
1766     Объявляет — FIntPoint DstPixelPosition = DstTilePosition * GPreviewLightmapPhysicalTileSize + FIntPoint(X, Y);
1767     Объявляет — int32 DstLinearIndex = DstPixelPosition.Y * DstRowPitchInPixels + DstPixelPosition.X;
1769     Объявляет — FTileVirtualCoordinates SrcTileCoords(SrcTileToLoad, TileUploadRequests[TileIndex].VirtualCoordinates.MipLevel);
1771     Если (!bLoadingOutOfBounds)
1773       Если (!TileUploadRequests[TileIndex].RenderState->DoesTileHaveValidCPUData(SrcTileCoords, CurrentRevision))
1775         Если (!bDenoiseDuringInteractiveBake)
1777           Записывает в bLoadingOutOfBounds значение true
1779         Иначе
1779           Если (TileUploadRequests[TileIndex].RenderState->RetrieveTileState(SrcTileCoords).OngoingReadbackRevision != CurrentRevision || !TileUploadRequests[TileIndex].RenderState->RetrieveTileState(SrcTileCoords).bCanBeDenoised)
1781             Записывает в bLoadingOutOfBounds значение true
1786     Цикл — for (int32 LayerIndex = 0; LayerIndex < UE_ARRAY_COUNT(Texture); LayerIndex++)
1788       Записывает в Texture[LayerIndex][DstLinearIndex] значение !bLoadingOutOfBounds ? TileUploadRequests[TileIndex].RenderState->TileStorage[SrcTileCoords].CPUTextureData[LayerIndex]->Data[SrcLinearIndex] : FLinearColor(0, 0, 0, 0)
```

<a id="sym-245756"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c90b02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 1900 · function

```
GPULightmass::FLightmapRenderer::Finalize::__anond268e5c90b02(const FLightmapTileRequest& Tile)
```

Лямбда AST · строки 1900–1900

```
1900 Захват лямбды — [CurrentRevision = CurrentRevision]
1900 Возвращает !Tile.RenderState->DoesTileHaveValidCPUData(Tile.VirtualCoordinates, CurrentRevision)
```

<a id="sym-245757"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c90c02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 1903 · function

```
GPULightmass::FLightmapRenderer::Finalize::__anond268e5c90c02(const FLightmapTileRequest& Tile)
```

Лямбда AST · строки 1903–1903

```
1903 Захват лямбды — [CurrentRevision = CurrentRevision]
1903 Возвращает Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).OngoingReadbackRevision != CurrentRevision
```

<a id="sym-245758"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c90d02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 1926 · function

```
GPULightmass::FLightmapRenderer::Finalize::__anond268e5c90d02(const FLightmapTileRequest& Tile)
```

Лямбда AST · строки 1926–1926

```
1926 Захват лямбды — []
1926 Возвращает Tile.IsScreenOutputTile()
```

<a id="sym-245759"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c90e02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 1942 · function

```
GPULightmass::FLightmapRenderer::Finalize::__anond268e5c90e02(const FLightmapTileRequest& Tile)
```

Лямбда AST · строки 1942–1942

```
1942 Захват лямбды — [&RecordedTileRequests = RecordedTileRequests]
1942 Возвращает RecordedTileRequests.Find(Tile) != INDEX_NONE
```

<a id="sym-245760"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c90f02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 1946 · function

```
GPULightmass::FLightmapRenderer::Finalize::__anond268e5c90f02(const FLightmapTileRequest& A, const FLightmapTileRequest& B)
```

Лямбда AST · строки 1946–1950

```
1946 Захват лямбды — []
1947 Возвращает A.RenderState.GetElementId() < B.RenderState.GetElementId() || A.RenderState.GetElementId() == B.RenderState.GetElementId() && A.VirtualCoordinates.GetVirtualAddress() < B.VirtualCoordinates.GetVirtualAddress()
```

<a id="sym-245761"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91002

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 2070 · function

```
GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91002(const FLightmapTileRequest& TileRequest)
```

Лямбда AST · строки 2070–2070

```
2070 Захват лямбды — []
2070 Возвращает TileRequest.TileAddressInWorkingSet != ~0u && TileRequest.TileAddressInScratch != ~0u
```

<a id="sym-245762"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91102

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 2224 · function

```
GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 2224–2230

```
2223 Захват лямбды — [LocalViewportsToClear = MoveTemp(ViewportsToClear)]
2225 Перебор — for (FVector4f Viewport : LocalViewportsToClear)
2227   Вызывает RHICmdList.SetViewport(Viewport.X, Viewport.Y, 0.0f, Viewport.Z, Viewport.W, 1.0f)
2228   Вызывает DrawClearQuad(RHICmdList, FLinearColor(0.0f, 0.0f, 0.0f, 0.0f))
```

<a id="sym-245763"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91202

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 2301 · function

```
GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91202(const FLightmapTileRequest& Tile)
```

Лямбда AST · строки 2301–2303

```
2300 Захват лямбды — [NumTotalPassesToRender = NumTotalPassesToRender, MostCommonLODIndex]
2302 Возвращает !Tile.RenderState->IsTileGIConverged(Tile.VirtualCoordinates, NumTotalPassesToRender) && Tile.RenderState->GeometryInstanceRef.LODIndex == MostCommonLODIndex
```

<a id="sym-245764"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91302

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 2385 · function

```
GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2385–2398

```
2375 Захват лямбды — [ this, ReferenceView = Scene->ReferenceView, PrimitiveId = Scene->GetPrimitiveIdForGPUScene(Tile.RenderState->GeometryInstanceRef), MeshBatches, VirtualTexturePhysicalTileCoordinateScaleAndBias, EffectiveRenderPassIndex, AAvsGIMultiplier, ScratchTilePoolOffset = ScratchTilePoolGPU->GetPositionFromLinearAddress(Tile.TileAddressInScratch) * GPreviewLightmapPhysicalTileSize ]
2386 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, GPreviewLightmapPhysicalTileSize, GPreviewLightmapPhysicalTileSize, 1.0f)
2388 Вызывает RenderMeshBatchesIntoGBuffer( RHICmdList, ReferenceView.Get(), PrimitiveId, MeshBatches, VirtualTexturePhysicalTileCoordinateScaleAndBias, EffectiveRenderPassIndex / AAvsGIMultiplier, ScratchTilePoolOffset)
2397 Вызывает GPrimitiveIdVertexBufferPool.DiscardAll()
```

<a id="sym-245765"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91402

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 2523 · function

```
GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91402(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 2523–2530

```
2522 Захват лямбды — [PassParameters, this, PipelineState = Scene->RayTracingPipelineState, SBT = Scene->SBT, RayGenerationShader, RayTracingResolution, GPUIndex]
2524 Объявляет — FRHIBatchedShaderParameters& GlobalResources = RHICmdList.GetScratchShaderParameters();
2525 Вызывает SetShaderParameters(GlobalResources, RayGenerationShader, *PassParameters)
2527 Вызывает check(RHICmdList.GetGPUMask().HasSingleIndex())
2529 Вызывает RHICmdList.RayTraceDispatch(PipelineState, RayGenerationShader.GetRayTracingShader(), SBT, GlobalResources, RayTracingResolution.X, RayTracingResolution.Y)
```

<a id="sym-245766"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91502

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 2569 · function

```
GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91502(const FLightmapTileRequest& Tile)
```

Лямбда AST · строки 2569–2571

```
2569 Захват лямбды — [NumShadowSamples = Scene->Settings->StationaryLightShadowSamples, MostCommonLODIndex]
2570 Возвращает !Tile.RenderState->IsTileShadowConverged(Tile.VirtualCoordinates, NumShadowSamples) && Tile.RenderState->GeometryInstanceRef.LODIndex == MostCommonLODIndex
```

<a id="sym-245767"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91602

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 2581 · function

```
GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91602(const FLightmapTileRequest& Tile)
```

Лямбда AST · строки 2581–2584

```
2580 Захват лямбды — [GPUIndex]
2582 Объявляет — uint32 AssignedGPUIndex = (Tile.RenderState->DistributionPrefixSum + Tile.RenderState->RetrieveTileStateIndex(Tile.VirtualCoordinates)) % GNumExplicitGPUsForRendering;
2583 Возвращает AssignedGPUIndex == GPUIndex
```

<a id="sym-245768"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91702

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 2840 · function

```
GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2840–2853

```
2831 Захват лямбды — [ this, ReferenceView = Scene->ReferenceView, PrimitiveId = Scene->GetPrimitiveIdForGPUScene(Tile.RenderState->GeometryInstanceRef), MeshBatches, VirtualTexturePhysicalTileCoordinateScaleAndBias, RenderPassIndex = LightSampleIndexArray[TileIndex], ScratchTilePoolOffset = ScratchTilePoolGPU->GetPositionFromLinearAddress(Tile.TileAddressInScratch) * GPreviewLightmapPhysicalTileSize ]
2841 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, GPreviewLightmapPhysicalTileSize, GPreviewLightmapPhysicalTileSize, 1.0f)
2843 Вызывает RenderMeshBatchesIntoGBuffer( RHICmdList, ReferenceView.Get(), PrimitiveId, MeshBatches, VirtualTexturePhysicalTileCoordinateScaleAndBias, RenderPassIndex, ScratchTilePoolOffset)
2852 Вызывает GPrimitiveIdVertexBufferPool.DiscardAll()
```

<a id="sym-245769"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91802

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 2898 · function

```
GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91802(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 2898–2903

```
2897 Захват лямбды — [PassParameters, this, PipelineState = Scene->RayTracingPipelineState, SBT = Scene->SBT, RayGenerationShader, RayTracingResolution]
2899 Объявляет — FRHIBatchedShaderParameters& GlobalResources = RHICmdList.GetScratchShaderParameters();
2900 Вызывает SetShaderParameters(GlobalResources, RayGenerationShader, *PassParameters)
2902 Вызывает RHICmdList.RayTraceDispatch(PipelineState, RayGenerationShader.GetRayTracingShader(), SBT, GlobalResources, RayTracingResolution.X, RayTracingResolution.Y)
```

<a id="sym-245770"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91902

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 2921 · function

```
GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91902(int32 RenderTargetIndex)
```

Лямбда AST · строки 2921–2926

```
2921 Захват лямбды — [&]
2922 Объявляет — FIntRect GPURect;
2923 Записывает в GPURect.Min значение LightmapTilePoolGPU.GetPositionFromLinearAddress(Tile.TileAddressInWorkingSet) * LightmapTilePoolGPU.LayerFormatAndTileSize[RenderTargetIndex].TileSize
2924 Записывает в GPURect.Max значение GPURect.Min + LightmapTilePoolGPU.LayerFormatAndTileSize[RenderTargetIndex].TileSize
2925 Вызывает Params.Add(FTransferResourceParams(LightmapTilePoolGPU.PooledRenderTargets[RenderTargetIndex]->GetRHI(), GPURect, AssignedGPUIndex, 0, true, true))
```

<a id="sym-245771"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91a02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 2944 · function

```
GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91a02(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 2944–2946

```
2943 Захват лямбды — [LocalParams = MoveTemp(Params)]
2945 Вызывает RHICmdList.TransferResources(LocalParams)
```

<a id="sym-245772"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91b02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 3080 · function

```
GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91b02
```

Лямбда AST · строки 3080–3082

```
3079 Захват лямбды — [this]
3081 Вызывает Scene->DestroyRayTracingScene()
```

<a id="sym-245773"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91c02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 3093 · function

```
GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91c02(const FLightmapTileRequest& TileRequest)
```

Лямбда AST · строки 3093–3097

```
3087 Захват лямбды — [ NumGISamples = NumTotalPassesToRender, NumShadowSamples = Scene->Settings->StationaryLightShadowSamples, bOnlyBakeWhatYouSee = bOnlyBakeWhatYouSee, bDenoiseDuringInteractiveBake = bDenoiseDuringInteractiveBake ]
3094 Возвращает (TileRequest.VirtualCoordinates.MipLevel == 0 || bDenoiseDuringInteractiveBake || bOnlyBakeWhatYouSee) && // Only mip 0 tiles will be saved TileRequest.RenderState->IsTileGIConverged(TileRequest.VirtualCoordinates, NumGISamples) && TileRequest.RenderState->IsTileShadowConverged(TileRequest.VirtualCoordinates, NumShadowSamples)
```

<a id="sym-245774"></a>

## GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91d02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 3115 · function

```
GPULightmass::FLightmapRenderer::Finalize::__anond268e5c91d02(const FLightmapTileRequest& Tile)
```

Лямбда AST · строки 3115–3118

```
3114 Захват лямбды — [GPUIndex]
3116 Объявляет — uint32 AssignedGPUIndex = (Tile.RenderState->DistributionPrefixSum + Tile.RenderState->RetrieveTileStateIndex(Tile.VirtualCoordinates)) % GNumExplicitGPUsForRendering;
3117 Возвращает AssignedGPUIndex == GPUIndex
```

<a id="sym-245775"></a>

## GPULightmass::FLightmapTileDenoiseAsyncTask::DoThreadedWork

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 3216 · function

```
void GPULightmass::FLightmapTileDenoiseAsyncTask::DoThreadedWork()
```

AST · строки 3216–3274

```
3218 Объявляет — TArray<FVector3f> SkyBentNormal;
3219 Вызывает SkyBentNormal.AddZeroed(Size.X * Size.Y)
3221 Цикл — for (int32 Y = 0 ; Y < Size.Y; Y++)
3223   Цикл — for (int32 X = 0 ; X < Size.X; X++)
3225     Объявляет — int32 LinearIndex = Y * Size.X + X;
3227     Объявляет — FLinearColor SkyOcclusion = TextureData->Texture[3][LinearIndex];
3230     Объявляет — float Length = SkyOcclusion.A * SkyOcclusion.A;
3231     Объявляет — FVector3f UnpackedBentNormalVector = FVector3f(SkyOcclusion) * 2.0f - 1.0f;
3232     Записывает в SkyBentNormal[LinearIndex] значение UnpackedBentNormalVector * Length
3236 Если (Denoiser == EGPULightmassDenoiser::SimpleFireflyRemover)
3238   Объявляет — TLightSampleDataProvider<FLinearColor> GISampleData(Size, TextureData->Texture[0], TextureData->Texture[1]);
3239   Вызывает SimpleFireflyFilter(GISampleData)
3241   Объявляет — TLightSampleDataProvider<FVector3f> SkyBentNormalSampleData(Size, TextureData->Texture[0], SkyBentNormal);
3242   Вызывает SimpleFireflyFilter(SkyBentNormalSampleData)
3244 Иначе
3246   Объявляет — static FDenoiserContext DenoiserContext;
3248   Вызывает DenoiseRawData( Size, TextureData->Texture[0], TextureData->Texture[1], DenoiserContext)
3254   Вызывает DenoiseSkyBentNormal(Size, TextureData->Texture[0], SkyBentNormal, DenoiserContext)
3257 Цикл — for (int32 Y = 0 ; Y < Size.Y; Y++)
3259   Цикл — for (int32 X = 0 ; X < Size.X; X++)
3261     Объявляет — int32 LinearIndex = Y * Size.X + X;
3263     Объявляет — float Length = SkyBentNormal[LinearIndex].Length();
3264     Объявляет — FVector3f PackedVector = SkyBentNormal[LinearIndex].GetSafeNormal() * 0.5f + 0.5f;
3266     Записывает в TextureData->Texture[3][LinearIndex].R значение PackedVector.X
3267     Записывает в TextureData->Texture[3][LinearIndex].G значение PackedVector.Y
3268     Записывает в TextureData->Texture[3][LinearIndex].B значение PackedVector.Z
3269     Записывает в TextureData->Texture[3][LinearIndex].A значение FMath::Sqrt(Length)
3273 Вызывает FPlatformAtomics::AtomicStore(&TextureData->bDenoisingFinished, 1)
```

<a id="sym-245776"></a>

## GPULightmass::CompareMostSignificantBit

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 3276 · function

```
bool GPULightmass::CompareMostSignificantBit(uint32 A,uint32 B)
```

AST · строки 3276–3279

```
3278 Возвращает A < B && A < (A ^ B)
```

<a id="sym-245777"></a>

## GPULightmass::MortonCompare

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 3281 · function

```
bool GPULightmass::MortonCompare(FUintVector A,FUintVector B)
```

AST · строки 3281–3293

```
3283 Объявляет — int32 MostSignificantDim = 0;
3284 Цикл — for (int32 Dim = 1; Dim < FUintVector::Num(); Dim++)
3286   Если (CompareMostSignificantBit(A[MostSignificantDim] ^ B[MostSignificantDim], A[Dim] ^ B[Dim]))
3288     Записывает в MostSignificantDim значение Dim
3292 Возвращает A[MostSignificantDim] < B[MostSignificantDim]
```

<a id="sym-245778"></a>

## GPULightmass::FSceneRenderState::BuildMortonSortedLightmapRefList

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 3295 · function

```
void GPULightmass::FSceneRenderState::BuildMortonSortedLightmapRefList()
```

AST · строки 3295–3319

```
3297 Объявляет — FBox SceneBounds(ForceInit);
3299 Перебор — for (FLightmapRenderState& Lightmap : LightmapRenderStates.Elements)
3301   Обновляет SceneBounds операцией += с Lightmap.GeometryInstanceRef.GetOrigin()
3304 Перебор — for (FLightmapRenderState& Lightmap : LightmapRenderStates.Elements)
3306   Вызывает MortonSortedLightmapRefList.Add(FLightmapRenderStateRef(Lightmap, LightmapRenderStates))
3309 Если (SceneBounds.GetSize().GetMax() > UE_DOUBLE_SMALL_NUMBER)
3311   Вызывает MortonSortedLightmapRefList.Sort( [SceneBounds](const FLightmapRenderStateRef& A, const FLightmapRenderStateRef& B) { const FUintVector QuantizedPosA = FUintVector((A->GeometryInstanceRef.GetOrigin() - SceneBounds.Min) / SceneBounds.GetSize().GetMax() * UINT_MAX); const FUintVector QuantizedPosB = FUintVector((B->GeometryInstanceRef.GetOrigin() - SceneBounds.Min) / SceneBounds.GetSize().GetMax() * UINT_MAX); return MortonCompare(QuantizedPosA, QuantizedPosB); })
```

<a id="sym-245779"></a>

## GPULightmass::FSceneRenderState::BuildMortonSortedLightmapRefList::__anond268e5c91e02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 3313 · function

```
GPULightmass::FSceneRenderState::BuildMortonSortedLightmapRefList::__anond268e5c91e02(const FLightmapRenderStateRef& A, const FLightmapRenderStateRef& B)
```

Лямбда AST · строки 3313–3317

```
3312 Захват лямбды — [SceneBounds]
3314 Объявляет — const FUintVector QuantizedPosA = FUintVector((A->GeometryInstanceRef.GetOrigin() - SceneBounds.Min) / SceneBounds.GetSize().GetMax() * UINT_MAX);
3315 Объявляет — const FUintVector QuantizedPosB = FUintVector((B->GeometryInstanceRef.GetOrigin() - SceneBounds.Min) / SceneBounds.GetSize().GetMax() * UINT_MAX);
3316 Возвращает MortonCompare(QuantizedPosA, QuantizedPosB)
```

<a id="sym-245780"></a>

## GPULightmass::FLightmapRenderer::BackgroundTick

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 3321 · function

```
void GPULightmass::FLightmapRenderer::BackgroundTick(FRHICommandListImmediate & RHICmdList)
```

AST · строки 3321–3897

```
3324 Объявляет — TArray<FLightmapTileDenoiseGroup> FilteredDenoiseGroups;
3326 Вызывает FTileDataLayer::Evict()
3328 Перебор — for (FLightmapTileDenoiseGroup& DenoiseGroup : OngoingDenoiseGroups)
3330   Объявляет — bool bPipelineFinished = false;
3332   Если (DenoiseGroup.Revision != CurrentRevision)
3334     Записывает в bPipelineFinished значение true
3335     Переходит к следующей итерации — continue;
3338   Если (DenoiseGroup.bShouldBeCancelled)
3340     Если (DenoisingThreadPool->RetractQueuedWork(DenoiseGroup.AsyncDenoisingWork))
3342       Операция — delete DenoiseGroup.AsyncDenoisingWork
3343       Записывает в bPipelineFinished значение true
3344       Переходит к следующей итерации — continue;
3346     Иначе
3349       Записывает в DenoiseGroup.bShouldBeCancelled значение false
3353   Если (FPlatformAtomics::AtomicRead(&DenoiseGroup.TextureData->bDenoisingFinished) == 1)
3355     Объявляет — FLightmapTileRequest& Tile = DenoiseGroup.TileRequest;
3357     Объявляет — FIntPoint SrcTilePosition(DenoiseTileProximity / 2, DenoiseTileProximity / 2);
3358     Объявляет — FIntPoint DstTilePosition(Tile.VirtualCoordinates.Position.X, Tile.VirtualCoordinates.Position.Y);
3360     Объявляет — const int32 DstRowPitchInPixels = GPreviewLightmapVirtualTileSize;
3361     Объявляет — const int32 SrcRowPitchInPixels = DenoiseTileProximity * GPreviewLightmapVirtualTileSize;
3364     Вызывает Tile.RenderState->TileStorage[Tile.VirtualCoordinates].CPUTextureData[0]->Decompress()
3365     Вызывает Tile.RenderState->TileStorage[Tile.VirtualCoordinates].CPUTextureData[1]->Decompress()
3366     Вызывает Tile.RenderState->TileStorage[Tile.VirtualCoordinates].CPUTextureData[2]->Decompress()
3367     Вызывает Tile.RenderState->TileStorage[Tile.VirtualCoordinates].CPUTextureData[3]->Decompress()
3369     Цикл — for (int32 Y = 0; Y < GPreviewLightmapVirtualTileSize; Y++)
3371       Цикл — for (int32 X = 0; X < GPreviewLightmapVirtualTileSize; X++)
3373         Объявляет — FIntPoint SrcPixelPosition = SrcTilePosition * GPreviewLightmapVirtualTileSize + FIntPoint(X, Y);
3374         Объявляет — FIntPoint DstPixelPosition = FIntPoint(X, Y);
3376         Объявляет — int32 SrcLinearIndex = SrcPixelPosition.Y * SrcRowPitchInPixels + SrcPixelPosition.X;
3377         Объявляет — int32 DstLinearIndex = DstPixelPosition.Y * DstRowPitchInPixels + DstPixelPosition.X;
3379         Записывает в Tile.RenderState->TileStorage[Tile.VirtualCoordinates].CPUTextureData[0]->Data[DstLinearIndex] значение DenoiseGroup.TextureData->Texture[0][SrcLinearIndex]
3380         Записывает в Tile.RenderState->TileStorage[Tile.VirtualCoordinates].CPUTextureData[1]->Data[DstLinearIndex] значение DenoiseGroup.TextureData->Texture[1][SrcLinearIndex]
3381         Записывает в Tile.RenderState->TileStorage[Tile.VirtualCoordinates].CPUTextureData[2]->Data[DstLinearIndex] значение DenoiseGroup.TextureData->Texture[2][SrcLinearIndex]
3382         Записывает в Tile.RenderState->TileStorage[Tile.VirtualCoordinates].CPUTextureData[3]->Data[DstLinearIndex] значение DenoiseGroup.TextureData->Texture[3][SrcLinearIndex]
3386     Записывает в DenoiseGroup.TileRequest.RenderState->RetrieveTileState(DenoiseGroup.TileRequest.VirtualCoordinates).CPURevision значение CurrentRevision
3387     Записывает в DenoiseGroup.TileRequest.RenderState->RetrieveTileState(DenoiseGroup.TileRequest.VirtualCoordinates).OngoingReadbackRevision значение -1
3389     Операция — delete DenoiseGroup.AsyncDenoisingWork
3391     Записывает в bPipelineFinished значение true
3394   Если (!bPipelineFinished)
3396     Вызывает FilteredDenoiseGroups.Emplace(MoveTemp(DenoiseGroup))
3400 Записывает в OngoingDenoiseGroups значение MoveTemp(FilteredDenoiseGroups)
3403 Объявляет — TArray<FLightmapReadbackGroup*> FilteredReadbackGroups;
3405 Объявляет — TArray<FLightmapTileRequest> TilesWaitingForDenoising;
3407 Вызывает FTileDataLayer::Evict()
3409 Цикл — for (int32 Index = 0; Index < OngoingReadbacks.Num(); Index++)
3411   Объявляет — FLightmapReadbackGroup& ReadbackGroup = *OngoingReadbacks[Index];
3413   Если (ReadbackGroup.Revision != CurrentRevision)
3415     Переходит к следующей итерации — continue;
3418   Объявляет — bool bPipelineFinished = false;
3420   Если (ReadbackGroup.StagingHQLayer0Readback->IsReady(FRHIGPUMask::FromIndex(ReadbackGroup.GPUIndex)) && ReadbackGroup.StagingHQLayer1Readback->IsReady(FRHIGPUMask::FromIndex(ReadbackGroup.GPUIndex)) && ReadbackGroup.StagingShadowMaskReadback->IsReady(FRHIGPUMask::FromIndex(ReadbackGroup.GPUIndex)) && ReadbackGroup.StagingSkyOcclusionReadback->IsReady(FRHIGPUMask::FromIndex(ReadbackGroup.GPUIndex)))
3425     Вызывает SCOPED_GPU_MASK(RHICmdList, FRHIGPUMask::FromIndex(ReadbackGroup.GPUIndex))
3427     Записывает в ReadbackGroup.TextureData значение MakeUnique<FLightmapReadbackGroup::FTextureData>()
3429     Записывает в ReadbackGroup.TextureData->SizeInTiles значение ReadbackGroup.ReadbackTilePoolGPU->SizeInTiles
3433     Объявляет — void* LockedData[4];
3434     Записывает в LockedData[0] значение ReadbackGroup.StagingHQLayer0Readback->Lock(ReadbackGroup.TextureData->RowPitchInPixels[0])
3435     Записывает в LockedData[1] значение ReadbackGroup.StagingHQLayer1Readback->Lock(ReadbackGroup.TextureData->RowPitchInPixels[1])
3436     Записывает в LockedData[2] значение ReadbackGroup.StagingShadowMaskReadback->Lock(ReadbackGroup.TextureData->RowPitchInPixels[2])
3437     Записывает в LockedData[3] значение ReadbackGroup.StagingSkyOcclusionReadback->Lock(ReadbackGroup.TextureData->RowPitchInPixels[3])
3439     Вызывает ReadbackGroup.TextureData->Texture[0].AddUninitialized(ReadbackGroup.ReadbackTilePoolGPU->SizeInTiles.Y * GPreviewLightmapPhysicalTileSize * ReadbackGroup.TextureData->RowPitchInPixels[0])
3440     Вызывает ReadbackGroup.TextureData->Texture[1].AddUninitialized(ReadbackGroup.ReadbackTilePoolGPU->SizeInTiles.Y * GPreviewLightmapPhysicalTileSize * ReadbackGroup.TextureData->RowPitchInPixels[1])
3441     Вызывает ReadbackGroup.TextureData->Texture[2].AddUninitialized(ReadbackGroup.ReadbackTilePoolGPU->SizeInTiles.Y * GPreviewLightmapPhysicalTileSize * ReadbackGroup.TextureData->RowPitchInPixels[2])
3442     Вызывает ReadbackGroup.TextureData->Texture[3].AddUninitialized(ReadbackGroup.ReadbackTilePoolGPU->SizeInTiles.Y * GPreviewLightmapPhysicalTileSize * ReadbackGroup.TextureData->RowPitchInPixels[3])
3443     Вызывает FMemory::Memcpy(ReadbackGroup.TextureData->Texture[0].GetData(), LockedData[0], ReadbackGroup.ReadbackTilePoolGPU->SizeInTiles.Y * GPreviewLightmapPhysicalTileSize * ReadbackGroup.TextureData->RowPitchInPixels[0] * sizeof(FLinearColor))
3444     Вызывает FMemory::Memcpy(ReadbackGroup.TextureData->Texture[1].GetData(), LockedData[1], ReadbackGroup.ReadbackTilePoolGPU->SizeInTiles.Y * GPreviewLightmapPhysicalTileSize * ReadbackGroup.TextureData->RowPitchInPixels[1] * sizeof(FLinearColor))
3445     Вызывает FMemory::Memcpy(ReadbackGroup.TextureData->Texture[2].GetData(), LockedData[2], ReadbackGroup.ReadbackTilePoolGPU->SizeInTiles.Y * GPreviewLightmapPhysicalTileSize * ReadbackGroup.TextureData->RowPitchInPixels[2] * sizeof(FLinearColor))
3446     Вызывает FMemory::Memcpy(ReadbackGroup.TextureData->Texture[3].GetData(), LockedData[3], ReadbackGroup.ReadbackTilePoolGPU->SizeInTiles.Y * GPreviewLightmapPhysicalTileSize * ReadbackGroup.TextureData->RowPitchInPixels[3] * sizeof(FLinearColor))
3448     Вызывает ReadbackGroup.StagingHQLayer0Readback->Unlock()
3449     Вызывает ReadbackGroup.StagingHQLayer1Readback->Unlock()
3450     Вызывает ReadbackGroup.StagingShadowMaskReadback->Unlock()
3451     Вызывает ReadbackGroup.StagingSkyOcclusionReadback->Unlock()
3453     Цикл — for (int32 TileIndex = 0; TileIndex < ReadbackGroup.ConvergedTileRequests.Num(); TileIndex++)
3455       Объявляет — FIntPoint SrcTilePosition(TileIndex % ReadbackGroup.ReadbackTilePoolGPU->SizeInTiles.X, TileIndex / ReadbackGroup.ReadbackTilePoolGPU->SizeInTiles.X);
3456       Объявляет — FIntPoint DstTilePosition(ReadbackGroup.ConvergedTileRequests[TileIndex].VirtualCoordinates.Position);
3458       Вызывает check(ReadbackGroup.TextureData->RowPitchInPixels[0] == ReadbackGroup.TextureData->RowPitchInPixels[1])
3459       Объявляет — const int32 SrcRowPitchInPixels = ReadbackGroup.TextureData->RowPitchInPixels[0];
3460       Объявляет — const int32 DstRowPitchInPixels = GPreviewLightmapVirtualTileSize;
3462       Если (!ReadbackGroup.ConvergedTileRequests[TileIndex].RenderState->TileStorage.Contains(ReadbackGroup.ConvergedTileRequests[TileIndex].VirtualCoordinates))
3464         Вызывает ReadbackGroup.ConvergedTileRequests[TileIndex].RenderState->TileStorage.Add(ReadbackGroup.ConvergedTileRequests[TileIndex].VirtualCoordinates, FTileStorage{})
3467       Объявляет — FTileStorage& TileStorage = ReadbackGroup.ConvergedTileRequests[TileIndex].RenderState->TileStorage[ReadbackGroup.ConvergedTileRequests[TileIndex].VirtualCoordinates];
3469       Если (bDenoiseDuringInteractiveBake)
3471         Вызывает TileStorage.CPUTextureRawData[0]->Decompress()
3472         Вызывает TileStorage.CPUTextureRawData[1]->Decompress()
3473         Вызывает TileStorage.CPUTextureRawData[2]->Decompress()
3474         Вызывает TileStorage.CPUTextureRawData[3]->Decompress()
3477       Вызывает TileStorage.CPUTextureData[0]->Decompress()
3478       Вызывает TileStorage.CPUTextureData[1]->Decompress()
3479       Вызывает TileStorage.CPUTextureData[2]->Decompress()
3480       Вызывает TileStorage.CPUTextureData[3]->Decompress()
3482       Цикл — for (int32 Y = 0; Y < GPreviewLightmapVirtualTileSize; Y++)
3484         Цикл — for (int32 X = 0; X < GPreviewLightmapVirtualTileSize; X++)
3486           Объявляет — FIntPoint SrcPixelPosition = SrcTilePosition * GPreviewLightmapPhysicalTileSize + FIntPoint(X, Y) + FIntPoint(GPreviewLightmapTileBorderSize, GPreviewLightmapTileBorderSize);
3487           Объявляет — FIntPoint DstPixelPosition = FIntPoint(X, Y);
3489           Объявляет — int32 SrcLinearIndex = SrcPixelPosition.Y * SrcRowPitchInPixels + SrcPixelPosition.X;
3490           Объявляет — int32 DstLinearIndex = DstPixelPosition.Y * DstRowPitchInPixels + DstPixelPosition.X;
3492           Если (bDenoiseDuringInteractiveBake)
3494             Записывает в TileStorage.CPUTextureRawData[0]->Data[DstLinearIndex] значение ReadbackGroup.TextureData->Texture[0][SrcLinearIndex]
3495             Записывает в TileStorage.CPUTextureRawData[1]->Data[DstLinearIndex] значение ReadbackGroup.TextureData->Texture[1][SrcLinearIndex]
3496             Записывает в TileStorage.CPUTextureRawData[2]->Data[DstLinearIndex] значение ReadbackGroup.TextureData->Texture[2][SrcLinearIndex]
3497             Записывает в TileStorage.CPUTextureRawData[3]->Data[DstLinearIndex] значение ReadbackGroup.TextureData->Texture[3][SrcLinearIndex]
3501           Записывает в TileStorage.CPUTextureData[0]->Data[DstLinearIndex] значение ReadbackGroup.TextureData->Texture[0][SrcLinearIndex]
3502           Записывает в TileStorage.CPUTextureData[1]->Data[DstLinearIndex] значение ReadbackGroup.TextureData->Texture[1][SrcLinearIndex]
3505           Записывает в TileStorage.CPUTextureData[2]->Data[DstLinearIndex] значение ReadbackGroup.TextureData->Texture[2][SrcLinearIndex]
3506           Записывает в TileStorage.CPUTextureData[3]->Data[DstLinearIndex] значение ReadbackGroup.TextureData->Texture[3][SrcLinearIndex]
3511     Перебор — for (FLightmapTileRequest& Tile : ReadbackGroup.ConvergedTileRequests)
3513       Записывает в Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).bCanBeDenoised значение true
3515       Если (!bDenoiseDuringInteractiveBake)
3517         Записывает в Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).CPURevision значение CurrentRevision
3518         Записывает в Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).OngoingReadbackRevision значение -1
3520       Иначе
3522         Вызывает TilesWaitingForDenoising.Add(Tile)
3524         Цикл — for (int Dx = -(DenoiseTileProximity / 2); Dx <= (DenoiseTileProximity / 2); Dx++)
3526           Цикл — for (int Dy = -(DenoiseTileProximity / 2); Dy <= (DenoiseTileProximity / 2); Dy++)
3528             Объявляет — FIntPoint TilePositionToLookAt(Tile.VirtualCoordinates.Position.X + Dx, Tile.VirtualCoordinates.Position.Y + Dy);
3529             Записывает в TilePositionToLookAt.X значение FMath::Clamp(TilePositionToLookAt.X, 0, Tile.RenderState->GetPaddedSizeInTilesAtMipLevel(Tile.VirtualCoordinates.MipLevel).X - 1)
3530             Записывает в TilePositionToLookAt.Y значение FMath::Clamp(TilePositionToLookAt.Y, 0, Tile.RenderState->GetPaddedSizeInTilesAtMipLevel(Tile.VirtualCoordinates.MipLevel).Y - 1)
3532             Если (Tile.RenderState->RetrieveTileState(FTileVirtualCoordinates(TilePositionToLookAt, Tile.VirtualCoordinates.MipLevel)).bWasDenoisedWithoutProximity)
3534               Объявляет — FLightmapTileRequest TileToDenoise(Tile.RenderState, FTileVirtualCoordinates(TilePositionToLookAt, Tile.VirtualCoordinates.MipLevel));
3536               Вызывает TilesWaitingForDenoising.Add(TileToDenoise)
3538               Записывает в Tile.RenderState->RetrieveTileState(TileToDenoise.VirtualCoordinates).CPURevision значение -1
3539               Записывает в Tile.RenderState->RetrieveTileState(TileToDenoise.VirtualCoordinates).OngoingReadbackRevision значение CurrentRevision
3546     Записывает в ReadbackGroup.bIsFree значение true
3548     Записывает в bPipelineFinished значение true
3551   Если (!bPipelineFinished)
3553     Вызывает FilteredReadbackGroups.Emplace(OngoingReadbacks[Index])
3557 Записывает в OngoingReadbacks значение MoveTemp(FilteredReadbackGroups)
3560 Объявляет — int32 NumFreeReadbackGroups = 0;
3562 Цикл — for (int32 Index = 0; Index < RecycledReadbacks.Num(); Index++)
3564   Если (RecycledReadbacks[Index]->bIsFree)
3566     Операция — NumFreeReadbackGroups++
3570 Объявляет — const int32 MaxPooledFreeReadbackGroups = 100;
3571 Объявляет — int32 FreeReadbackGroupsToRemove = NumFreeReadbackGroups - MaxPooledFreeReadbackGroups;
3572 Если (FreeReadbackGroupsToRemove > 0)
3574   Цикл — for (int32 Index = 0; Index < RecycledReadbacks.Num(); Index++)
3576     Если (RecycledReadbacks[Index]->bIsFree)
3578       Вызывает RecycledReadbacks.RemoveAt(Index)
3579       Операция — Index--
3580       Операция — FreeReadbackGroupsToRemove--
3582       Если (FreeReadbackGroupsToRemove == 0)
3582         Выходит из ближайшего цикла или switch — break;
3588 Вызывает FTileDataLayer::Evict()
3591 Перебор — for (FLightmapTileRequest& Tile : TilesWaitingForDenoising)
3593   Объявляет — auto AllTilesInProximityDenoised = [&Lightmap = Tile.RenderState, &PendingTileRequests = PendingTileRequests, &Tile = Tile](FTileVirtualCoordinates Coords) -> bool { bool bAll3x3TilesHaveBeenReadback = true; for (int Dx = -(DenoiseTileProximity / 2); Dx <= (DenoiseTileProximity / 2); Dx++) { for (int Dy = -(DenoiseTileProximity / 2); Dy <= (DenoiseTileProximity / 2); Dy++) { FIntPoint TilePositionToLookAt(Coords.Position.X + Dx, Coords.Position.Y + Dy); TilePositionToLookAt.X = FMath::Clamp(TilePositionToLookAt.X, 0, Lightmap->GetPaddedSizeInTilesAtMipLevel(Coords.MipLevel).X - 1); TilePositionToLookAt.Y = FMath::Clamp(TilePositionToLookAt.Y, 0, Lightmap->GetPaddedSizeInTilesAtMipLevel(Coords.MipLevel).Y - 1); if (!Lightmap->RetrieveTileState(FTileVirtualCoordinates(TilePositionToLookAt, Coords.MipLevel)).bCanBeDenoised) { bAll3x3TilesHaveBeenReadback = false; break; } } } return bAll3x3TilesHaveBeenReadback; };
3617   Перебор — for (FLightmapTileDenoiseGroup& DenoiseGroup : OngoingDenoiseGroups)
3619     Если (DenoiseGroup.TileRequest == Tile)
3621       Записывает в DenoiseGroup.bShouldBeCancelled значение true
3625   Объявляет — FLightmapTileDenoiseGroup DenoiseGroup(Tile);
3626   Записывает в DenoiseGroup.Revision значение CurrentRevision
3627   Записывает в DenoiseGroup.TextureData значение MakeShared<FLightmapTileDenoiseGroup::FTextureData, ESPMode::ThreadSafe>()
3629   Вызывает DenoiseGroup.TextureData->Texture[0].AddZeroed(DenoiseTileProximity * DenoiseTileProximity * GPreviewLightmapVirtualTileSize * GPreviewLightmapVirtualTileSize)
3630   Вызывает DenoiseGroup.TextureData->Texture[1].AddZeroed(DenoiseTileProximity * DenoiseTileProximity * GPreviewLightmapVirtualTileSize * GPreviewLightmapVirtualTileSize)
3631   Вызывает DenoiseGroup.TextureData->Texture[2].AddZeroed(DenoiseTileProximity * DenoiseTileProximity * GPreviewLightmapVirtualTileSize * GPreviewLightmapVirtualTileSize)
3632   Вызывает DenoiseGroup.TextureData->Texture[3].AddZeroed(DenoiseTileProximity * DenoiseTileProximity * GPreviewLightmapVirtualTileSize * GPreviewLightmapVirtualTileSize)
3634   Цикл — for (int Dx = -(DenoiseTileProximity / 2); Dx <= (DenoiseTileProximity / 2); Dx++)
3636     Цикл — for (int Dy = -(DenoiseTileProximity / 2); Dy <= (DenoiseTileProximity / 2); Dy++)
3638       Объявляет — FIntPoint SrcTilePosition(Tile.VirtualCoordinates.Position.X + Dx, Tile.VirtualCoordinates.Position.Y + Dy);
3639       Записывает в SrcTilePosition.X значение FMath::Clamp(SrcTilePosition.X, 0, Tile.RenderState->GetPaddedSizeInTilesAtMipLevel(Tile.VirtualCoordinates.MipLevel).X - 1)
3640       Записывает в SrcTilePosition.Y значение FMath::Clamp(SrcTilePosition.Y, 0, Tile.RenderState->GetPaddedSizeInTilesAtMipLevel(Tile.VirtualCoordinates.MipLevel).Y - 1)
3641       Объявляет — FIntPoint DstTilePosition(Dx + (DenoiseTileProximity / 2), Dy + (DenoiseTileProximity / 2));
3643       Объявляет — const int32 SrcRowPitchInPixels = GPreviewLightmapVirtualTileSize;
3644       Объявляет — const int32 DstRowPitchInPixels = DenoiseTileProximity * GPreviewLightmapVirtualTileSize;
3646       Объявляет — bool bShouldWriteZero = false;
3648       Если (!Tile.RenderState->RetrieveTileState(FTileVirtualCoordinates(SrcTilePosition, Tile.VirtualCoordinates.MipLevel)).bCanBeDenoised)
3650         Записывает в bShouldWriteZero значение true
3653       Если (!bShouldWriteZero)
3655         Вызывает Tile.RenderState->TileStorage[FTileVirtualCoordinates(SrcTilePosition, Tile.VirtualCoordinates.MipLevel)].CPUTextureRawData[0]->Decompress()
3656         Вызывает Tile.RenderState->TileStorage[FTileVirtualCoordinates(SrcTilePosition, Tile.VirtualCoordinates.MipLevel)].CPUTextureRawData[1]->Decompress()
3657         Вызывает Tile.RenderState->TileStorage[FTileVirtualCoordinates(SrcTilePosition, Tile.VirtualCoordinates.MipLevel)].CPUTextureRawData[2]->Decompress()
3658         Вызывает Tile.RenderState->TileStorage[FTileVirtualCoordinates(SrcTilePosition, Tile.VirtualCoordinates.MipLevel)].CPUTextureRawData[3]->Decompress()
3661       Цикл — for (int32 Y = 0; Y < GPreviewLightmapVirtualTileSize; Y++)
3663         Цикл — for (int32 X = 0; X < GPreviewLightmapVirtualTileSize; X++)
3665           Объявляет — FIntPoint SrcPixelPosition = FIntPoint(X, Y);
3666           Объявляет — FIntPoint DstPixelPosition = DstTilePosition * GPreviewLightmapVirtualTileSize + FIntPoint(X, Y);
3668           Объявляет — int32 SrcLinearIndex = SrcPixelPosition.Y * SrcRowPitchInPixels + SrcPixelPosition.X;
3669           Объявляет — int32 DstLinearIndex = DstPixelPosition.Y * DstRowPitchInPixels + DstPixelPosition.X;
3671           Записывает в DenoiseGroup.TextureData->Texture[0][DstLinearIndex] значение !bShouldWriteZero ? Tile.RenderState->TileStorage[FTileVirtualCoordinates(SrcTilePosition, Tile.VirtualCoordinates.MipLevel)].CPUTextureRawData[0]->Data[SrcLinearIndex] : FLinearColor(0, 0, 0, 0)
3672           Записывает в DenoiseGroup.TextureData->Texture[1][DstLinearIndex] значение !bShouldWriteZero ? Tile.RenderState->TileStorage[FTileVirtualCoordinates(SrcTilePosition, Tile.VirtualCoordinates.MipLevel)].CPUTextureRawData[1]->Data[SrcLinearIndex] : FLinearColor(0, 0, 0, 0)
3673           Записывает в DenoiseGroup.TextureData->Texture[2][DstLinearIndex] значение !bShouldWriteZero ? Tile.RenderState->TileStorage[FTileVirtualCoordinates(SrcTilePosition, Tile.VirtualCoordinates.MipLevel)].CPUTextureRawData[2]->Data[SrcLinearIndex] : FLinearColor(0, 0, 0, 0)
3674           Записывает в DenoiseGroup.TextureData->Texture[3][DstLinearIndex] значение !bShouldWriteZero ? Tile.RenderState->TileStorage[FTileVirtualCoordinates(SrcTilePosition, Tile.VirtualCoordinates.MipLevel)].CPUTextureRawData[3]->Data[SrcLinearIndex] : FLinearColor(0, 0, 0, 0)
3680   Записывает в DenoiseGroup.AsyncDenoisingWork значение new FLightmapTileDenoiseAsyncTask()
3681   Записывает в DenoiseGroup.AsyncDenoisingWork->Size значение FIntPoint(DenoiseTileProximity * GPreviewLightmapVirtualTileSize, DenoiseTileProximity * GPreviewLightmapVirtualTileSize)
3682   Записывает в DenoiseGroup.AsyncDenoisingWork->TextureData значение DenoiseGroup.TextureData
3683   Записывает в DenoiseGroup.AsyncDenoisingWork->Denoiser значение Scene->Settings->Denoiser
3684   Вызывает DenoisingThreadPool->AddQueuedWork(DenoiseGroup.AsyncDenoisingWork)
3686   Вызывает OngoingDenoiseGroups.Add(MoveTemp(DenoiseGroup))
3688   Записывает в Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).bWasDenoisedWithoutProximity значение !AllTilesInProximityDenoised(Tile.VirtualCoordinates)
3692 Объявляет — const bool bIsViewportNonRealtime = !FGPULightmassModule::IsRealtimeOn();
3694 Если (bIsViewportNonRealtime && !bWasRunningAtFullSpeed)
3696   Записывает в bWasRunningAtFullSpeed значение true
3697   Вызывает UE_LOGF(LogGPULightmass, Log, "GPULightmass is now running at full speed")
3700 Если (!bIsViewportNonRealtime && bWasRunningAtFullSpeed)
3702   Записывает в bWasRunningAtFullSpeed значение false
3703   Вызывает UE_LOGF(LogGPULightmass, Log, "GPULightmass is now throttled for realtime preview")
3706 Если (!bOnlyBakeWhatYouSee)
3708   Объявляет — const int32 NumWorkPerFrame = !bIsViewportNonRealtime ? 32 : 128;
3710   Если (Mip0WorkDoneLastFrame < NumWorkPerFrame)
3712     Объявляет — int32 WorkToGenerate = NumWorkPerFrame - Mip0WorkDoneLastFrame;
3713     Объявляет — int32 WorkGenerated = 0;
3715     Объявляет — TArray<FString> SelectedLightmapNames;
3717     Если (Scene->MortonSortedLightmapRefList.IsEmpty())
3719       Вызывает Scene->BuildMortonSortedLightmapRefList()
3723     Цикл — for (int32 LODIndex = MAX_STATIC_MESH_LODS - 1; LODIndex >= 0; LODIndex--)
3725       Объявляет — bool bLODIndexSelected = false;
3727       Перебор — for (const FLightmapRenderStateRef& Lightmap : Scene->MortonSortedLightmapRefList)
3729         Если (Lightmap->GeometryInstanceRef.LODIndex != LODIndex)
3731           Переходит к следующей итерации — continue;
3734         Объявляет — bool bAnyTileSelected = false;
3736         Цикл — for (int32 Y = 0; Y < Lightmap->GetPaddedSizeInTiles().Y; Y++)
3738           Цикл — for (int32 X = 0; X < Lightmap->GetPaddedSizeInTiles().X; X++)
3740             Объявляет — FTileVirtualCoordinates VirtualCoordinates(FIntPoint(X, Y), 0);
3742             Если (!Lightmap->DoesTileHaveValidCPUData(VirtualCoordinates, CurrentRevision) && Lightmap->RetrieveTileState(VirtualCoordinates).OngoingReadbackRevision != CurrentRevision)
3744               Записывает в bAnyTileSelected значение true
3746               Объявляет — FVTProduceTargetLayer TargetLayers[4];
3748               Вызывает Lightmap->LightmapPreviewVirtualTexture->ProducePageData( RHICmdList, Scene->FeatureLevel, EVTProducePageFlags::None, FVirtualTextureProducerHandle(), 0b1111, 0, FMath::MortonCode2(X) | (FMath::MortonCode2(Y) << 1), 0, TargetLayers)
3759               Операция — WorkGenerated++
3761               Если (WorkGenerated >= WorkToGenerate)
3763                 Выходит из ближайшего цикла или switch — break;
3768           Если (WorkGenerated >= WorkToGenerate)
3770             Выходит из ближайшего цикла или switch — break;
3774         Если (bAnyTileSelected)
3776           Записывает в bLODIndexSelected значение true
3777           Вызывает SelectedLightmapNames.Add(Lightmap->Name)
3780         Если (WorkGenerated >= WorkToGenerate)
3782           Выходит из ближайшего цикла или switch — break;
3787       Если (bLODIndexSelected || WorkGenerated >= WorkToGenerate)
3789         Выходит из ближайшего цикла или switch — break;
3793     Если (!SelectedLightmapNames.IsEmpty() && bIsViewportNonRealtime && FrameNumber % 100 == 0)
3795       Объявляет — FString AllNames;
3796       Перебор — for (FString& Name : SelectedLightmapNames)
3798         Обновляет AllNames операцией += с Name.RightChop(FString(TEXT("Lightmap_")).Len()) + TEXT(" ")
3800       Вызывает UE_LOGF(LogGPULightmass, Log, "Working on: %ls", *AllNames)
3804   Записывает в Mip0WorkDoneLastFrame значение 0
3807 Если (bOnlyBakeWhatYouSee)
3809   Если (bIsViewportNonRealtime)
3811     Объявляет — int32 WorkGenerated = 0;
3813     Объявляет — const int32 WorkToGenerate = 512;
3815     Если (RecordedTileRequests.Num() > 0)
3817       Цикл — for (int32 LODIndex = MAX_STATIC_MESH_LODS - 1; LODIndex >= 0; LODIndex--)
3819         Перебор — for (FLightmapTileRequest& Tile : RecordedTileRequests)
3821           Если (Tile.RenderState->GeometryInstanceRef.LODIndex != LODIndex)
3823             Переходит к следующей итерации — continue;
3826           Если (!Tile.RenderState->DoesTileHaveValidCPUData(Tile.VirtualCoordinates, CurrentRevision) && Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).OngoingReadbackRevision != CurrentRevision)
3828             Вызывает PendingTileRequests.AddUnique(Tile)
3830             Операция — WorkGenerated++
3832             Если (WorkGenerated >= WorkToGenerate)
3834               Выходит из ближайшего цикла или switch — break;
3839         Если (WorkGenerated >= WorkToGenerate)
3841           Выходит из ближайшего цикла или switch — break;
3845     Иначе
3847       Цикл — for (int32 LODIndex = MAX_STATIC_MESH_LODS - 1; LODIndex >= 0; LODIndex--)
3849         Перебор — for (TArray<FLightmapTileRequest>& FrameRequests : TilesVisibleLastFewFrames)
3851           Перебор — for (FLightmapTileRequest& Tile : FrameRequests)
3853             Если (Tile.RenderState->GeometryInstanceRef.LODIndex != LODIndex)
3855               Переходит к следующей итерации — continue;
3858             Если (!Tile.RenderState->DoesTileHaveValidCPUData(Tile.VirtualCoordinates, CurrentRevision) && Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).OngoingReadbackRevision != CurrentRevision)
3860               Вызывает PendingTileRequests.AddUnique(Tile)
3862               Операция — WorkGenerated++
3864               Если (WorkGenerated >= WorkToGenerate)
3866                 Выходит из ближайшего цикла или switch — break;
3872         Если (WorkGenerated >= WorkToGenerate)
3874           Выходит из ближайшего цикла или switch — break;
3881 Записывает в bInsideBackgroundTick значение true
3885 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
3886 Вызывает Finalize(GraphBuilder)
3887 Вызывает GraphBuilder.Execute()
3890 Записывает в bInsideBackgroundTick значение false
3892 Если (bIsViewportNonRealtime)
3895   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
```

<a id="sym-245781"></a>

## GPULightmass::FLightmapRenderer::BackgroundTick::__anond268e5c91f02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 3594 · function

```
bool GPULightmass::FLightmapRenderer::BackgroundTick::__anond268e5c91f02(FTileVirtualCoordinates Coords)
```

Лямбда AST · строки 3594–3615

```
3593 Захват лямбды — [&Lightmap = Tile.RenderState, &PendingTileRequests = PendingTileRequests, &Tile = Tile]
3595 Объявляет — bool bAll3x3TilesHaveBeenReadback = true;
3597 Цикл — for (int Dx = -(DenoiseTileProximity / 2); Dx <= (DenoiseTileProximity / 2); Dx++)
3599   Цикл — for (int Dy = -(DenoiseTileProximity / 2); Dy <= (DenoiseTileProximity / 2); Dy++)
3601     Объявляет — FIntPoint TilePositionToLookAt(Coords.Position.X + Dx, Coords.Position.Y + Dy);
3602     Записывает в TilePositionToLookAt.X значение FMath::Clamp(TilePositionToLookAt.X, 0, Lightmap->GetPaddedSizeInTilesAtMipLevel(Coords.MipLevel).X - 1)
3603     Записывает в TilePositionToLookAt.Y значение FMath::Clamp(TilePositionToLookAt.Y, 0, Lightmap->GetPaddedSizeInTilesAtMipLevel(Coords.MipLevel).Y - 1)
3605     Если (!Lightmap->RetrieveTileState(FTileVirtualCoordinates(TilePositionToLookAt, Coords.MipLevel)).bCanBeDenoised)
3607       Записывает в bAll3x3TilesHaveBeenReadback значение false
3609       Выходит из ближайшего цикла или switch — break;
3614 Возвращает bAll3x3TilesHaveBeenReadback
```

<a id="sym-245782"></a>

## GPULightmass::FLightmapRenderer::BumpRevision

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 3899 · function

```
void GPULightmass::FLightmapRenderer::BumpRevision()
```

AST · строки 3899–3915

```
3901 Записывает в FrameNumber значение 0
3902 Операция — CurrentRevision++
3904 Перебор — for (TArray<FLightmapTileRequest>& FrameRequests : TilesVisibleLastFewFrames)
3906   Вызывает FrameRequests.Empty()
3909 Вызывает PendingTileRequests.Empty()
3910 Вызывает RecordedTileRequests.Empty()
3912 Вызывает LightmapTilePoolGPU.UnmapAll()
3914 Вызывает Scene->MortonSortedLightmapRefList.Empty()
```

<a id="sym-245783"></a>

## GPULightmass::FLightmapRenderer::DeduplicateRecordedTileRequests

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 3917 · function

```
void GPULightmass::FLightmapRenderer::DeduplicateRecordedTileRequests()
```

AST · строки 3917–3964

```
3919 Вызывает RecordedTileRequests.Sort([](const FLightmapTileRequest& A, const FLightmapTileRequest& B) { return A.VirtualCoordinates.MipLevel > B.VirtualCoordinates.MipLevel; })
3921 Объявляет — int32 OldNum = RecordedTileRequests.Num();
3923 Цикл — for (int32 Index = 0; Index < RecordedTileRequests.Num(); Index++)
3925   Объявляет — FLightmapTileRequest& Tile = RecordedTileRequests[Index];
3926   Если ( Tile.VirtualCoordinates.MipLevel > 0 && RecordedTileRequests.FindByPredicate([&Tile](const FLightmapTileRequest& Entry) { return Entry.VirtualCoordinates.MipLevel == Tile.VirtualCoordinates.MipLevel - 1 && Entry.RenderState == Tile.RenderState && (Entry.VirtualCoordinates.Position.X == Tile.VirtualCoordinates.Position.X * 2 + 0) && (Entry.VirtualCoordinates.Position.Y == Tile.VirtualCoordinates.Position.Y * 2 + 0) ; }) && RecordedTileRequests.FindByPredicate([&Tile](const FLightmapTileRequest& Entry) { return Entry.VirtualCoordinates.MipLevel == Tile.VirtualCoordinates.MipLevel - 1 && Entry.RenderState == Tile.RenderState && (Entry.VirtualCoordinates.Position.X == Tile.VirtualCoordinates.Position.X * 2 + 0) && (Entry.VirtualCoordinates.Position.Y == FMath::Min(Tile.VirtualCoordinates.Position.Y * 2 + 1, Tile.RenderState->GetPaddedSizeInTilesAtMipLevel(Tile.VirtualCoordinates.MipLevel - 1).Y - 1)) ; }) && RecordedTileRequests.FindByPredicate([&Tile](const FLightmapTileRequest& Entry) { return Entry.VirtualCoordinates.MipLevel == Tile.VirtualCoordinates.MipLevel - 1 && Entry.RenderState == Tile.RenderState && (Entry.VirtualCoordinates.Position.X == FMath::Min(Tile.VirtualCoordinates.Position.X * 2 + 1, Tile.RenderState->GetPaddedSizeInTilesAtMipLevel(Tile.VirtualCoordinates.MipLevel - 1).X - 1)) && (Entry.VirtualCoordinates.Position.Y == Tile.VirtualCoordinates.Position.Y * 2 + 0) ; }) && RecordedTileRequests.FindByPredicate([&Tile](const FLightmapTileRequest& Entry) { return Entry.VirtualCoordinates.MipLevel == Tile.VirtualCoordinates.MipLevel - 1 && Entry.RenderState == Tile.RenderState && (Entry.VirtualCoordinates.Position.X == FMath::Min(Tile.VirtualCoordinates.Position.X * 2 + 1, Tile.RenderState->GetPaddedSizeInTilesAtMipLevel(Tile.VirtualCoordinates.MipLevel - 1).X - 1)) && (Entry.VirtualCoordinates.Position.Y == FMath::Min(Tile.VirtualCoordinates.Position.Y * 2 + 1, Tile.RenderState->GetPaddedSizeInTilesAtMipLevel(Tile.VirtualCoordinates.MipLevel - 1).Y - 1)) ; }) )
3958     Вызывает RecordedTileRequests.RemoveAt(Index)
3959     Операция — Index--
3963 Вызывает UE_LOGF(LogGPULightmass, Log, "Tile deduplication removed %d tiles", OldNum - RecordedTileRequests.Num())
```

<a id="sym-245784"></a>

## GPULightmass::FLightmapRenderer::DeduplicateRecordedTileRequests::__anond268e5c92002

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 3919 · function

```
GPULightmass::FLightmapRenderer::DeduplicateRecordedTileRequests::__anond268e5c92002(const FLightmapTileRequest& A, const FLightmapTileRequest& B)
```

Лямбда AST · строки 3919–3919

```
3919 Захват лямбды — []
3919 Возвращает A.VirtualCoordinates.MipLevel > B.VirtualCoordinates.MipLevel
```

<a id="sym-245785"></a>

## GPULightmass::FLightmapRenderer::DeduplicateRecordedTileRequests::__anond268e5c92102

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 3928 · function

```
GPULightmass::FLightmapRenderer::DeduplicateRecordedTileRequests::__anond268e5c92102(const FLightmapTileRequest& Entry)
```

Лямбда AST · строки 3928–3934

```
3928 Захват лямбды — [&Tile]
3929 Возвращает Entry.VirtualCoordinates.MipLevel == Tile.VirtualCoordinates.MipLevel - 1 && Entry.RenderState == Tile.RenderState && (Entry.VirtualCoordinates.Position.X == Tile.VirtualCoordinates.Position.X * 2 + 0) && (Entry.VirtualCoordinates.Position.Y == Tile.VirtualCoordinates.Position.Y * 2 + 0)
```

<a id="sym-245786"></a>

## GPULightmass::FLightmapRenderer::DeduplicateRecordedTileRequests::__anond268e5c92202

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 3935 · function

```
GPULightmass::FLightmapRenderer::DeduplicateRecordedTileRequests::__anond268e5c92202(const FLightmapTileRequest& Entry)
```

Лямбда AST · строки 3935–3941

```
3935 Захват лямбды — [&Tile]
3936 Возвращает Entry.VirtualCoordinates.MipLevel == Tile.VirtualCoordinates.MipLevel - 1 && Entry.RenderState == Tile.RenderState && (Entry.VirtualCoordinates.Position.X == Tile.VirtualCoordinates.Position.X * 2 + 0) && (Entry.VirtualCoordinates.Position.Y == FMath::Min(Tile.VirtualCoordinates.Position.Y * 2 + 1, Tile.RenderState->GetPaddedSizeInTilesAtMipLevel(Tile.VirtualCoordinates.MipLevel - 1).Y - 1))
```

<a id="sym-245787"></a>

## GPULightmass::FLightmapRenderer::DeduplicateRecordedTileRequests::__anond268e5c92302

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 3942 · function

```
GPULightmass::FLightmapRenderer::DeduplicateRecordedTileRequests::__anond268e5c92302(const FLightmapTileRequest& Entry)
```

Лямбда AST · строки 3942–3948

```
3942 Захват лямбды — [&Tile]
3943 Возвращает Entry.VirtualCoordinates.MipLevel == Tile.VirtualCoordinates.MipLevel - 1 && Entry.RenderState == Tile.RenderState && (Entry.VirtualCoordinates.Position.X == FMath::Min(Tile.VirtualCoordinates.Position.X * 2 + 1, Tile.RenderState->GetPaddedSizeInTilesAtMipLevel(Tile.VirtualCoordinates.MipLevel - 1).X - 1)) && (Entry.VirtualCoordinates.Position.Y == Tile.VirtualCoordinates.Position.Y * 2 + 0)
```

<a id="sym-245788"></a>

## GPULightmass::FLightmapRenderer::DeduplicateRecordedTileRequests::__anond268e5c92402

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 3949 · function

```
GPULightmass::FLightmapRenderer::DeduplicateRecordedTileRequests::__anond268e5c92402(const FLightmapTileRequest& Entry)
```

Лямбда AST · строки 3949–3955

```
3949 Захват лямбды — [&Tile]
3950 Возвращает Entry.VirtualCoordinates.MipLevel == Tile.VirtualCoordinates.MipLevel - 1 && Entry.RenderState == Tile.RenderState && (Entry.VirtualCoordinates.Position.X == FMath::Min(Tile.VirtualCoordinates.Position.X * 2 + 1, Tile.RenderState->GetPaddedSizeInTilesAtMipLevel(Tile.VirtualCoordinates.MipLevel - 1).X - 1)) && (Entry.VirtualCoordinates.Position.Y == FMath::Min(Tile.VirtualCoordinates.Position.Y * 2 + 1, Tile.RenderState->GetPaddedSizeInTilesAtMipLevel(Tile.VirtualCoordinates.MipLevel - 1).Y - 1))
```

<a id="sym-245789"></a>

## GPULightmass::FLightmapRenderer::RenderIrradianceCacheVisualization

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 3966 · function

```
void GPULightmass::FLightmapRenderer::RenderIrradianceCacheVisualization(FPostOpaqueRenderParameters & Parameters)
```

AST · строки 3966–4021

```
3968 Если (!Scene->Settings->bVisualizeIrradianceCache)
3970   Завершает вызов без значения
3973 Объявляет — FRDGBuilder& GraphBuilder = *Parameters.GraphBuilder;
3974 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = Scene->FeatureLevel;
3976 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FVisualizeIrradianceCachePS::FParameters>();
3977 Записывает в PassParameters->View значение Parameters.View->ViewUniformBuffer
3978 Записывает в PassParameters->SceneTextures значение Parameters.SceneTexturesUniformParams
3979 Записывает в PassParameters->IrradianceCachingParameters значение Scene->IrradianceCache->IrradianceCachingParametersUniformBuffer
3980 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(Parameters.ColorTexture, ERenderTargetLoadAction::ELoad)
3982 Объявляет — const FIntRect ViewportRect = Parameters.ViewportRect;
3983 Объявляет — const FIntPoint TextureExtent = Parameters.ColorTexture->Desc.Extent;
3985 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ClearIrradiance"), PassParameters, ERDGPassFlags::Raster, [ViewportRect, PassParameters, TextureExtent, FeatureLevel] (FRHICommandList& RHICmdList) { RHICmdList.SetViewport(0, 0, 0.0f, ViewportRect.Width(), ViewportRect.Height(), 1.0f); TShaderMapRef<FPostProcessVS> VertexShader(GetGlobalShaderMap(FeatureLevel)); TShaderMapRef<FVisualizeIrradianceCachePS> PixelShader(GetGlobalShaderMap(FeatureLevel)); FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<FM_Solid, CM_None>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GFilterVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PassParameters); UE::Renderer::PostProcess::DrawRectangle( RHICmdList, VertexShader, 0, 0, ViewportRect.Width(), ViewportRect.Height(), 0, 0, ViewportRect.Width(), ViewportRect.Height(), FIntPoint(ViewportRect.Width(), ViewportRect.Height()), TextureExtent ); })
```

<a id="sym-245790"></a>

## GPULightmass::FLightmapRenderer::RenderIrradianceCacheVisualization::__anond268e5c92502

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.cpp, строка 3990 · function

```
GPULightmass::FLightmapRenderer::RenderIrradianceCacheVisualization::__anond268e5c92502(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 3990–4020

```
3989 Захват лямбды — [ViewportRect, PassParameters, TextureExtent, FeatureLevel]
3991 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, ViewportRect.Width(), ViewportRect.Height(), 1.0f)
3993 Объявляет — TShaderMapRef<FPostProcessVS> VertexShader(GetGlobalShaderMap(FeatureLevel));
3994 Объявляет — TShaderMapRef<FVisualizeIrradianceCachePS> PixelShader(GetGlobalShaderMap(FeatureLevel));
3996 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
3997 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
3998 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
3999 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
4000 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
4001 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
4002 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
4003 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
4004 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
4006 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
4008 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PassParameters)
4010 Вызывает UE::Renderer::PostProcess::DrawRectangle( RHICmdList, VertexShader, 0, 0, ViewportRect.Width(), ViewportRect.Height(), 0, 0, ViewportRect.Width(), ViewportRect.Height(), FIntPoint(ViewportRect.Width(), ViewportRect.Height()), TextureExtent )
```

<a id="sym-245791"></a>

## GPULightmass::FLightmapTileRequest::FLightmapTileRequest

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.h, строка 26 · function

```
GPULightmass::FLightmapTileRequest::FLightmapTileRequest(FLightmapRenderStateRef RenderState,FTileVirtualCoordinates VirtualCoordinates)
```

AST · строки 26–31

```
29 Инициализирует — : RenderState(RenderState) , VirtualCoordinates(VirtualCoordinates)
31 Пустое тело функции.
```

<a id="sym-245792"></a>

## GPULightmass::FLightmapTileRequest::~FLightmapTileRequest

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.h, строка 33 · function

```
GPULightmass::FLightmapTileRequest::~FLightmapTileRequest()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-245793"></a>

## GPULightmass::FLightmapTileRequest::operator ==

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.h, строка 40 · function

```
bool GPULightmass::FLightmapTileRequest::operator ==(const FLightmapTileRequest & Rhs) const
```

AST · строки 40–43

```
42 Возвращает RenderState == Rhs.RenderState && VirtualCoordinates == Rhs.VirtualCoordinates
```

<a id="sym-245794"></a>

## GPULightmass::FLightmapTileRequest::IsScreenOutputTile

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.h, строка 45 · function

```
bool GPULightmass::FLightmapTileRequest::IsScreenOutputTile() const
```

AST · строки 45–56

```
47 Перебор — for (IPooledRenderTarget* RenderTarget : OutputRenderTargets)
49   Если (RenderTarget != nullptr)
51     Возвращает true
55 Возвращает false
```

<a id="sym-245795"></a>

## GPULightmass::FLightmapTileDenoiseGroup::FLightmapTileDenoiseGroup

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.h, строка 86 · function

```
GPULightmass::FLightmapTileDenoiseGroup::FLightmapTileDenoiseGroup(FLightmapTileRequest & TileRequest)
```

AST · строки 86–86

```
86 Инициализирует — : TileRequest(TileRequest)
86 Пустое тело функции.
```

<a id="sym-245796"></a>

## GPULightmass::FLightmapTileDenoiseAsyncTask::DoThreadedWork

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.h, строка 110 · prototype

```
void GPULightmass::FLightmapTileDenoiseAsyncTask::DoThreadedWork()
```

[Разбор связанной реализации](symbols-0246.md#sym-245775)

<a id="sym-245797"></a>

## GPULightmass::FLightmapTileDenoiseAsyncTask::Abandon

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.h, строка 111 · function

```
void GPULightmass::FLightmapTileDenoiseAsyncTask::Abandon()
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-245798"></a>

## GPULightmass::FLightmapRenderer::FLightmapRenderer

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.h, строка 117 · prototype

```
GPULightmass::FLightmapRenderer::FLightmapRenderer(FRHICommandList & RHICmdList,FSceneRenderState * InScene)
```

[Разбор связанной реализации](symbols-0246.md#sym-245730)

<a id="sym-245799"></a>

## GPULightmass::FLightmapRenderer::AddRequest

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.h, строка 119 · prototype

```
void GPULightmass::FLightmapRenderer::AddRequest(FLightmapTileRequest TileRequest)
```

[Разбор связанной реализации](symbols-0246.md#sym-245732)

<a id="sym-245800"></a>

## GPULightmass::FLightmapRenderer::RenderMeshBatchesIntoGBuffer

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.h, строка 121 · prototype

```
void GPULightmass::FLightmapRenderer::RenderMeshBatchesIntoGBuffer(FRHICommandList & RHICmdList,const FSceneView * View,int32 GPUScenePrimitiveId,TArray<FMeshBatch> MeshBatches,FVector4f VirtualTexturePhysicalTileCoordinateScaleAndBias,int32 RenderPassIndex,FIntPoint ScratchTilePoolOffset)
```

[Разбор связанной реализации](symbols-0246.md#sym-245749)

<a id="sym-245801"></a>

## GPULightmass::FLightmapRenderer::Finalize

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.h, строка 130 · prototype

```
void GPULightmass::FLightmapRenderer::Finalize(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0246.md#sym-245752)

<a id="sym-245802"></a>

## GPULightmass::FLightmapRenderer::~FLightmapRenderer

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.h, строка 132 · prototype

```
GPULightmass::FLightmapRenderer::~FLightmapRenderer()
```

[Разбор связанной реализации](symbols-0246.md#sym-245731)

<a id="sym-245803"></a>

## GPULightmass::FLightmapRenderer::BackgroundTick

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.h, строка 134 · prototype

```
void GPULightmass::FLightmapRenderer::BackgroundTick(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0246.md#sym-245780)

<a id="sym-245804"></a>

## GPULightmass::FLightmapRenderer::BumpRevision

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.h, строка 136 · prototype

```
void GPULightmass::FLightmapRenderer::BumpRevision()
```

[Разбор связанной реализации](symbols-0246.md#sym-245782)

<a id="sym-245805"></a>

## GPULightmass::FLightmapRenderer::GetCurrentRevision

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.h, строка 137 · function

```
int32 GPULightmass::FLightmapRenderer::GetCurrentRevision()
```

AST · строки 137–137

```
137 Возвращает CurrentRevision
```

<a id="sym-245806"></a>

## GPULightmass::FLightmapRenderer::DeduplicateRecordedTileRequests

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.h, строка 150 · prototype

```
void GPULightmass::FLightmapRenderer::DeduplicateRecordedTileRequests()
```

[Разбор связанной реализации](symbols-0246.md#sym-245783)

<a id="sym-245807"></a>

## GPULightmass::FLightmapRenderer::RenderIrradianceCacheVisualization

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapRenderer.h, строка 177 · prototype

```
void GPULightmass::FLightmapRenderer::RenderIrradianceCacheVisualization(FPostOpaqueRenderParameters & Parameters)
```

[Разбор связанной реализации](symbols-0246.md#sym-245789)

<a id="sym-245808"></a>

## GPULightmass::FTileDataLayer::Compress

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.cpp, строка 22 · function

```
int64 GPULightmass::FTileDataLayer::Compress(bool bParallelCompression)
```

AST · строки 22–54

```
24 Объявляет — const int32 CompressMemoryBound = FOodleDataCompression::CompressedBufferSizeNeeded(sizeof(FLinearColor) * GPreviewLightmapVirtualTileSize * GPreviewLightmapVirtualTileSize);
26 Если (Data.Num() > 0)
28   Вызывает CompressedData.Empty()
29   Вызывает CompressedData.AddUninitialized(CompressMemoryBound)
30   Объявляет — int32 CompressedSize = CompressMemoryBound;
32   Записывает в CompressedSize значение FOodleDataCompression::Compress( CompressedData.GetData(), CompressedSize, Data.GetData(), sizeof(FLinearColor) * GPreviewLightmapVirtualTileSize * GPreviewLightmapVirtualTileSize, FOodleDataCompression::ECompressor::Selkie, FOodleDataCompression::ECompressionLevel::VeryFast)
37   Вызывает CompressedData.SetNum(CompressedSize)
38   Вызывает Data.Empty()
40   Вызывает check(bNodeAddedToList)
41   Если (!bParallelCompression)
43     Вызывает AllUncompressedTiles.RemoveNode(&Node, false)
45   Записывает в bNodeAddedToList значение false
47   Возвращает sizeof(FLinearColor) * GPreviewLightmapVirtualTileSize * GPreviewLightmapVirtualTileSize - CompressedSize
49 Иначе
51   Вызывает check(CompressedData.Num() > 0)
52   Возвращает 0
```

<a id="sym-245809"></a>

## GPULightmass::FTileDataLayer::Decompress

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.cpp, строка 56 · function

```
void GPULightmass::FTileDataLayer::Decompress()
```

AST · строки 56–80

```
59 Если (bNodeAddedToList)
61   Вызывает AllUncompressedTiles.RemoveNode(&Node, false)
64 Вызывает AllUncompressedTiles.AddHead(&Node)
65 Записывает в bNodeAddedToList значение true
67 Если (CompressedData.Num() != 0)
69   Вызывает Data.Empty()
70   Вызывает Data.AddUninitialized(GPreviewLightmapVirtualTileSize * GPreviewLightmapVirtualTileSize)
71   Вызывает check(FOodleDataCompression::Decompress( Data.GetData(), sizeof(FLinearColor) * GPreviewLightmapVirtualTileSize * GPreviewLightmapVirtualTileSize, CompressedData.GetData(), CompressedData.Num()))
74   Вызывает CompressedData.Empty()
76 Иначе
78   Вызывает check(Data.Num() > 0)
```

<a id="sym-245810"></a>

## GPULightmass::FTileDataLayer::Evict

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.cpp, строка 82 · function

```
void GPULightmass::FTileDataLayer::Evict()
```

AST · строки 82–111

```
84 Объявляет — int32 OldNum = AllUncompressedTiles.Num();
85 Объявляет — double StartTime = FPlatformTime::Seconds();
87 Объявляет — TArray<FTileDataLayer*> TileDataLayersToCompress;
89 Цикл с условием — while (AllUncompressedTiles.Num() > 65536) // 4 gig
91   Объявляет — FTileDataLayer* TileDataLayerToCompress = AllUncompressedTiles.GetTail()->GetValue();
92   Вызывает AllUncompressedTiles.RemoveNode(AllUncompressedTiles.GetTail(), false)
93   Вызывает TileDataLayersToCompress.Add(TileDataLayerToCompress)
96 Объявляет — int64 EvictedMemorySize = 0;
98 Вызывает ParallelFor(TileDataLayersToCompress.Num(), [&TileDataLayersToCompress, &EvictedMemorySize](int32 Index) { FTileDataLayer* TileDataLayerToCompress = TileDataLayersToCompress[Index]; FPlatformAtomics::InterlockedAdd(&EvictedMemorySize, TileDataLayerToCompress->Compress(true)); })
105 Объявляет — double EndTime = FPlatformTime::Seconds();
107 Если (OldNum > AllUncompressedTiles.Num() && EndTime - StartTime > 1.0)
109   Вызывает UE_LOGF(LogGPULightmass, Log, "CPU tile management: evicted %d tiles in %ls, released %.2fMB", OldNum - AllUncompressedTiles.Num(), *FPlatformTime::PrettyTime(EndTime - StartTime), EvictedMemorySize / 1024.0f / 1024.0f)
```

<a id="sym-245811"></a>

## GPULightmass::FTileDataLayer::Evict::__anon6e2051270102

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.cpp, строка 100 · function

```
GPULightmass::FTileDataLayer::Evict::__anon6e2051270102(int32 Index)
```

Лямбда AST · строки 100–103

```
99 Захват лямбды — [&TileDataLayersToCompress, &EvictedMemorySize]
101 Объявляет — FTileDataLayer* TileDataLayerToCompress = TileDataLayersToCompress[Index];
102 Вызывает FPlatformAtomics::InterlockedAdd(&EvictedMemorySize, TileDataLayerToCompress->Compress(true))
```

<a id="sym-245812"></a>

## GPULightmass::FLightmap::FLightmap

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.cpp, строка 113 · function

```
GPULightmass::FLightmap::FLightmap(FString InName,FIntPoint InSize)
```

AST · строки 113–118

```
114 Инициализирует — : Name(InName) , Size(InSize)
117 Вызывает check(IsInGameThread())
```

<a id="sym-245813"></a>

## GPULightmass::FLightmap::CreateGameThreadResources

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.cpp, строка 120 · function

```
void GPULightmass::FLightmap::CreateGameThreadResources()
```

AST · строки 120–157

```
122 Записывает в TextureUObject значение NewObject<ULightMapVirtualTexture2D>(GetTransientPackage(), FName(*Name))
123 Записывает в TextureUObject->VirtualTextureStreaming значение true
124 Записывает в TextureUObject->bPreviewLightmap значение true
128 Вызывает TextureUObject->SetLayerForType(ELightMapVirtualTextureType::LightmapLayer0, 0)
129 Вызывает TextureUObject->SetLayerForType(ELightMapVirtualTextureType::LightmapLayer1, 1)
130 Вызывает TextureUObject->SetLayerForType(ELightMapVirtualTextureType::ShadowMask, 2)
131 Вызывает TextureUObject->SetLayerForType(ELightMapVirtualTextureType::SkyOcclusion, 3)
134 Записывает в TextureUObjectGuard значение MakeUnique<FGCObjectScopeGuard>(TextureUObject)
136 Записывает в LightmapObject значение new FLightMap2D()
138 Записывает в LightmapObject->CoordinateScale.X значение (float)(Size.X - 2) / (GetPaddedSizeInTiles().X * GPreviewLightmapVirtualTileSize)
139 Записывает в LightmapObject->CoordinateScale.Y значение (float)(Size.Y - 2) / (GetPaddedSizeInTiles().Y * GPreviewLightmapVirtualTileSize)
140 Записывает в LightmapObject->CoordinateBias.X значение 1.0f / (GetPaddedSizeInTiles().X * GPreviewLightmapVirtualTileSize)
141 Записывает в LightmapObject->CoordinateBias.Y значение 1.0f / (GetPaddedSizeInTiles().Y * GPreviewLightmapVirtualTileSize)
143 Цикл — for (int32 CoefIndex = 0; CoefIndex < NUM_STORED_LIGHTMAP_COEF; CoefIndex++)
145   Записывает в LightmapObject->ScaleVectors[CoefIndex] значение FVector4f(1.0f, 1.0f, 1.0f, 1.0f)
146   Записывает в LightmapObject->AddVectors[CoefIndex] значение FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
149 Записывает в LightmapObject->VirtualTextures[0] значение TextureUObject
151 Записывает в ResourceCluster значение MakeUnique<FLightmapResourceCluster>()
152 Записывает в ResourceCluster->Input.LightMapVirtualTextures[0] значение TextureUObject
154 Записывает в MeshMapBuildData значение MakeUnique<FMeshMapBuildData>()
155 Записывает в MeshMapBuildData->LightMap значение LightmapObject
156 Записывает в MeshMapBuildData->ResourceCluster значение ResourceCluster.Get()
```

<a id="sym-245814"></a>

## GPULightmass::FLightmapRenderState::FLightmapRenderState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.cpp, строка 159 · function

```
GPULightmass::FLightmapRenderState::FLightmapRenderState(Initializer InInitializer,FGeometryInstanceRenderStateRef GeometryInstanceRef)
```

AST · строки 159–176

```
160 Инициализирует — : Name(InInitializer.Name) , ResourceCluster(InInitializer.ResourceCluster) , LightmapCoordinateScaleBias(InInitializer.LightmapCoordinateScaleBias) , GeometryInstanceRef(GeometryInstanceRef) , Size(InInitializer.Size) , MaxLevel(InInitializer.MaxLevel)
167 Цикл — for (int32 MipLevel = 0; MipLevel <= MaxLevel; MipLevel++)
169   Вызывает TileStates.AddDefaulted(GetPaddedSizeInTilesAtMipLevel(MipLevel).X * GetPaddedSizeInTilesAtMipLevel(MipLevel).Y)
172 Цикл — for (int32 MipLevel = 0; MipLevel <= MaxLevel; MipLevel++)
174   Вызывает TileRelevantLightSampleCountStates.AddDefaulted(GetPaddedSizeInTilesAtMipLevel(MipLevel).X * GetPaddedSizeInTilesAtMipLevel(MipLevel).Y)
```

<a id="sym-245815"></a>

## GPULightmass::FLightmapRenderState::IsTileGIConverged

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.cpp, строка 178 · function

```
bool GPULightmass::FLightmapRenderState::IsTileGIConverged(FTileVirtualCoordinates Coords,int32 NumGISamples)
```

AST · строки 178–181

```
180 Возвращает RetrieveTileState(Coords).RenderPassIndex >= NumGISamples
```

<a id="sym-245816"></a>

## GPULightmass::FLightmapRenderState::IsTileShadowConverged

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.cpp, строка 183 · function

```
bool GPULightmass::FLightmapRenderState::IsTileShadowConverged(FTileVirtualCoordinates Coords,int32 NumShadowSamples)
```

AST · строки 183–203

```
185 Объявляет — bool bConverged = true;
186 Перебор — for (auto& Pair : RetrieveTileRelevantLightSampleState(Coords).RelevantDirectionalLightSampleCount)
188   Обновляет bConverged операцией &= с Pair.Value >= NumShadowSamples
190 Перебор — for (auto& Pair : RetrieveTileRelevantLightSampleState(Coords).RelevantPointLightSampleCount)
192   Обновляет bConverged операцией &= с Pair.Value >= NumShadowSamples
194 Перебор — for (auto& Pair : RetrieveTileRelevantLightSampleState(Coords).RelevantSpotLightSampleCount)
196   Обновляет bConverged операцией &= с Pair.Value >= NumShadowSamples
198 Перебор — for (auto& Pair : RetrieveTileRelevantLightSampleState(Coords).RelevantRectLightSampleCount)
200   Обновляет bConverged операцией &= с Pair.Value >= NumShadowSamples
202 Возвращает bConverged
```

<a id="sym-245817"></a>

## GPULightmass::FLightmapRenderState::DoesTileHaveValidCPUData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.cpp, строка 204 · function

```
bool GPULightmass::FLightmapRenderState::DoesTileHaveValidCPUData(FTileVirtualCoordinates Coords,int32 CurrentRevision)
```

AST · строки 204–207

```
206 Возвращает RetrieveTileState(Coords).CPURevision == CurrentRevision
```

<a id="sym-245818"></a>

## GPULightmass::CreateLightmapPreviewVirtualTexture

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.cpp, строка 209 · function

```
void GPULightmass::CreateLightmapPreviewVirtualTexture(FLightmapRenderStateRef LightmapRenderState,ERHIFeatureLevel::Type FeatureLevel,FLightmapRenderer * LightmapRenderer)
```

AST · строки 209–234

```
211 Записывает в LightmapRenderState->LightmapPreviewVirtualTexture значение new FLightmapPreviewVirtualTexture(LightmapRenderState, LightmapRenderer)
212 Записывает в LightmapRenderState->ResourceCluster->AllocatedVT значение LightmapRenderState->LightmapPreviewVirtualTexture->AllocatedVT
213 Вызывает LightmapRenderState->ResourceCluster->InitResource(FRHICommandListImmediate::Get())
216 Объявляет — IAllocatedVirtualTexture* AllocatedVT = LightmapRenderState->LightmapPreviewVirtualTexture->AllocatedVT;
218 Вызывает check(AllocatedVT)
220 Вызывает AllocatedVT->GetPackedPageTableUniform(&LightmapRenderState->LightmapVTPackedPageTableUniform[0])
221 Объявляет — uint32 NumLightmapVTLayers = AllocatedVT->GetNumTextureLayers();
222 Цикл — for (uint32 LayerIndex = 0u; LayerIndex < NumLightmapVTLayers; ++LayerIndex)
224   Вызывает AllocatedVT->GetPackedUniform(&LightmapRenderState->LightmapVTPackedUniform[LayerIndex], LayerIndex)
226 Цикл — for (uint32 LayerIndex = NumLightmapVTLayers; LayerIndex < 5u; ++LayerIndex)
228   Записывает в LightmapRenderState->LightmapVTPackedUniform[LayerIndex] значение FUintVector4(ForceInitToZero)
232 Вызывает LightmapRenderState->ResourceCluster->SetFeatureLevelAndInitialize(FeatureLevel)
233 Вызывает LightmapRenderState->SetResourceCluster(nullptr)
```

<a id="sym-245819"></a>

## GPULightmass::FLightmapRenderState::ReleasePreviewVirtualTexture

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.cpp, строка 236 · function

```
void GPULightmass::FLightmapRenderState::ReleasePreviewVirtualTexture()
```

AST · строки 236–245

```
238 Вызывает ResourceCluster->ReleaseResource()
240 Если (LightmapPreviewVirtualTexture != nullptr)
242   Объявляет — FVirtualTextureProducerHandle ProducerHandle = LightmapPreviewVirtualTexture->ProducerHandle;
243   Вызывает GetRendererModule().ReleaseVirtualTextureProducer(ProducerHandle)
```

<a id="sym-245820"></a>

## GPULightmass::FTileDataLayer::FTileDataLayer

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 25 · function

```
GPULightmass::FTileDataLayer::FTileDataLayer()
```

AST · строки 25–31

```
25 Инициализирует — : Node(this)
27 Вызывает Data.AddZeroed(GPreviewLightmapVirtualTileSize * GPreviewLightmapVirtualTileSize)
29 Вызывает AllUncompressedTiles.AddHead(&Node)
30 Записывает в bNodeAddedToList значение true
```

<a id="sym-245821"></a>

## GPULightmass::FTileDataLayer::~FTileDataLayer

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 33 · function

```
GPULightmass::FTileDataLayer::~FTileDataLayer()
```

AST · строки 33–39

```
35 Если (bNodeAddedToList)
37   Вызывает AllUncompressedTiles.RemoveNode(&Node, false)
```

<a id="sym-245822"></a>

## GPULightmass::FTileDataLayer::Compress

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 41 · prototype

```
int64 GPULightmass::FTileDataLayer::Compress(bool bParallelCompression=false)
```

[Разбор связанной реализации](symbols-0246.md#sym-245808)

<a id="sym-245823"></a>

## GPULightmass::FTileDataLayer::Decompress

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 42 · prototype

```
void GPULightmass::FTileDataLayer::Decompress()
```

[Разбор связанной реализации](symbols-0246.md#sym-245809)

<a id="sym-245824"></a>

## GPULightmass::FTileDataLayer::AllocateForWrite

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 43 · prototype

```
void GPULightmass::FTileDataLayer::AllocateForWrite()
```

Реализация для этой записи пока не установлена.

<a id="sym-245825"></a>

## GPULightmass::FTileDataLayer::Evict

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 44 · prototype

```
void GPULightmass::FTileDataLayer::Evict()
```

[Разбор связанной реализации](symbols-0246.md#sym-245810)

<a id="sym-245826"></a>

## GPULightmass::FTileStorage::FTileStorage

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 52 · function

```
GPULightmass::FTileStorage::FTileStorage()
```

AST · строки 52–63

```
54 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(CPUTextureData); Index++)
56   Записывает в CPUTextureData[Index] значение MakeUnique<FTileDataLayer>()
59 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(CPUTextureRawData); Index++)
61   Записывает в CPUTextureRawData[Index] значение MakeUnique<FTileDataLayer>()
```

<a id="sym-245827"></a>

## GPULightmass::FLightmap::FLightmap

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 69 · prototype

```
GPULightmass::FLightmap::FLightmap(FString InName,FIntPoint InSize)
```

[Разбор связанной реализации](symbols-0246.md#sym-245812)

<a id="sym-245828"></a>

## GPULightmass::FLightmap::CreateGameThreadResources

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 71 · prototype

```
void GPULightmass::FLightmap::CreateGameThreadResources()
```

[Разбор связанной реализации](symbols-0246.md#sym-245813)

<a id="sym-245829"></a>

## GPULightmass::FLightmap::GetPaddedSizeInTiles

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 73 · function

```
FIntPoint GPULightmass::FLightmap::GetPaddedSizeInTiles() const
```

AST · строки 73–78

```
75 Возвращает FIntPoint( FMath::DivideAndRoundUp(Size.X, GPreviewLightmapVirtualTileSize), FMath::DivideAndRoundUp(Size.Y, GPreviewLightmapVirtualTileSize))
```

<a id="sym-245830"></a>

## GPULightmass::FLightmap::GetPaddedSize

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 79 · function

```
FIntPoint GPULightmass::FLightmap::GetPaddedSize() const
```

AST · строки 79–79

```
79 Возвращает GetPaddedSizeInTiles() * GPreviewLightmapVirtualTileSize
```

<a id="sym-245831"></a>

## GPULightmass::FLightmapRenderState::Initializer::IsValid

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 106 · function

```
bool GPULightmass::FLightmapRenderState::Initializer::IsValid()
```

AST · строки 106–109

```
108 Возвращает Size.X > 0 && Size.Y > 0 && MaxLevel >= 0 && ResourceCluster != nullptr
```

<a id="sym-245832"></a>

## GPULightmass::FLightmapRenderState::FLightmapRenderState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 112 · prototype

```
GPULightmass::FLightmapRenderState::FLightmapRenderState(Initializer InInitializer,FGeometryInstanceRenderStateRef GeometryInstanceRef)
```

[Разбор связанной реализации](symbols-0246.md#sym-245814)

<a id="sym-245833"></a>

## GPULightmass::FLightmapRenderState::GetSize

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 114 · function

```
FIntPoint GPULightmass::FLightmapRenderState::GetSize() const
```

AST · строки 114–114

```
114 Возвращает Size
```

<a id="sym-245834"></a>

## GPULightmass::FLightmapRenderState::GetMaxLevel

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 115 · function

```
int32 GPULightmass::FLightmapRenderState::GetMaxLevel() const
```

AST · строки 115–115

```
115 Возвращает MaxLevel
```

<a id="sym-245835"></a>

## GPULightmass::FLightmapRenderState::GetNumTilesAcrossAllMipmapLevels

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 116 · function

```
uint32 GPULightmass::FLightmapRenderState::GetNumTilesAcrossAllMipmapLevels() const
```

Возвращает результат TileStates.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает TileStates.Num()
```

<a id="sym-245836"></a>

## GPULightmass::FLightmapRenderState::GetPaddedSizeInTiles

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 117 · function

```
FIntPoint GPULightmass::FLightmapRenderState::GetPaddedSizeInTiles() const
```

AST · строки 117–122

```
119 Возвращает FIntPoint( FMath::DivideAndRoundUp(Size.X, GPreviewLightmapVirtualTileSize), FMath::DivideAndRoundUp(Size.Y, GPreviewLightmapVirtualTileSize))
```

<a id="sym-245837"></a>

## GPULightmass::FLightmapRenderState::GetPaddedSize

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 123 · function

```
FIntPoint GPULightmass::FLightmapRenderState::GetPaddedSize() const
```

AST · строки 123–123

```
123 Возвращает GetPaddedSizeInTiles() * GPreviewLightmapVirtualTileSize
```

<a id="sym-245838"></a>

## GPULightmass::FLightmapRenderState::GetPaddedPhysicalSize

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 124 · function

```
FIntPoint GPULightmass::FLightmapRenderState::GetPaddedPhysicalSize() const
```

AST · строки 124–124

```
124 Возвращает GetPaddedSizeInTiles() * GPreviewLightmapPhysicalTileSize
```

<a id="sym-245839"></a>

## GPULightmass::FLightmapRenderState::GetPaddedSizeAtMipLevel

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 125 · function

```
FIntPoint GPULightmass::FLightmapRenderState::GetPaddedSizeAtMipLevel(int32 MipLevel) const
```

AST · строки 125–125

```
125 Возвращает GetPaddedSizeInTilesAtMipLevel(MipLevel) * GPreviewLightmapVirtualTileSize
```

<a id="sym-245840"></a>

## GPULightmass::FLightmapRenderState::GetPaddedSizeInTilesAtMipLevel

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 126 · function

```
FIntPoint GPULightmass::FLightmapRenderState::GetPaddedSizeInTilesAtMipLevel(int32 MipLevel) const
```

AST · строки 126–129

```
128 Возвращает FIntPoint(FMath::DivideAndRoundUp(GetPaddedSizeInTiles().X, 1 << MipLevel), FMath::DivideAndRoundUp(GetPaddedSizeInTiles().Y, 1 << MipLevel))
```

<a id="sym-245841"></a>

## GPULightmass::FLightmapRenderState::FTileState::Invalidate

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 140 · function

```
void GPULightmass::FLightmapRenderState::FTileState::Invalidate()
```

AST · строки 140–145

```
142 Записывает в Revision значение -1
143 Записывает в RenderPassIndex значение 0
144 Вызывает InvalidateCPUData()
```

<a id="sym-245842"></a>

## GPULightmass::FLightmapRenderState::FTileState::InvalidateCPUData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 147 · function

```
void GPULightmass::FLightmapRenderState::FTileState::InvalidateCPUData()
```

AST · строки 147–153

```
149 Записывает в CPURevision значение -1
150 Записывает в bCanBeDenoised значение false
151 Записывает в bWasDenoisedWithoutProximity значение false
152 Записывает в OngoingReadbackRevision значение -1
```

<a id="sym-245843"></a>

## GPULightmass::FLightmapRenderState::IsTileCoordinatesValid

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 156 · function

```
bool GPULightmass::FLightmapRenderState::IsTileCoordinatesValid(FTileVirtualCoordinates Coords)
```

AST · строки 156–171

```
158 Если (Coords.MipLevel > MaxLevel)
160   Возвращает false
163 Объявляет — FIntPoint SizeAtMipLevel(FMath::DivideAndRoundUp(GetPaddedSizeInTiles().X, 1 << Coords.MipLevel), FMath::DivideAndRoundUp(GetPaddedSizeInTiles().Y, 1 << Coords.MipLevel));
165 Если (Coords.Position.X >= SizeAtMipLevel.X || Coords.Position.Y >= SizeAtMipLevel.Y)
167   Возвращает false
170 Возвращает true
```

<a id="sym-245844"></a>

## GPULightmass::FLightmapRenderState::RetrieveTileState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 173 · function

```
FTileState & GPULightmass::FLightmapRenderState::RetrieveTileState(FTileVirtualCoordinates Coords)
```

Границы Ctags · строки 173–185

```
175 Вызывает check(Coords.MipLevel <= MaxLevel)
177 Объявляет — int32 MipOffset = 0;
178 Цикл — for (int32 MipLevel = 0; MipLevel < Coords.MipLevel; MipLevel++)
180   Обновляет MipOffset операцией += с FMath::DivideAndRoundUp(GetPaddedSizeInTiles().X, 1 << MipLevel) * FMath::DivideAndRoundUp(GetPaddedSizeInTiles().Y, 1 << MipLevel)
183 Объявляет — int32 LinearIndex = MipOffset + Coords.Position.Y * FMath::DivideAndRoundUp(GetPaddedSizeInTiles().X, 1 << Coords.MipLevel) + Coords.Position.X;
184 Возвращает TileStates[LinearIndex]
```

<a id="sym-245845"></a>

## GPULightmass::FLightmapRenderState::RetrieveTileStateIndex

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 187 · function

```
uint32 GPULightmass::FLightmapRenderState::RetrieveTileStateIndex(FTileVirtualCoordinates Coords)
```

AST · строки 187–199

```
189 Вызывает check(Coords.MipLevel <= MaxLevel)
191 Объявляет — int32 MipOffset = 0;
192 Цикл — for (int32 MipLevel = 0; MipLevel < Coords.MipLevel; MipLevel++)
194   Обновляет MipOffset операцией += с FMath::DivideAndRoundUp(GetPaddedSizeInTiles().X, 1 << MipLevel) * FMath::DivideAndRoundUp(GetPaddedSizeInTiles().Y, 1 << MipLevel)
197 Объявляет — int32 LinearIndex = MipOffset + Coords.Position.Y * FMath::DivideAndRoundUp(GetPaddedSizeInTiles().X, 1 << Coords.MipLevel) + Coords.Position.X;
198 Возвращает LinearIndex
```

<a id="sym-245846"></a>

## GPULightmass::FLightmapRenderState::RetrieveTileRelevantLightSampleState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 210 · function

```
FTileRelevantLightSampleCountState & GPULightmass::FLightmapRenderState::RetrieveTileRelevantLightSampleState(FTileVirtualCoordinates Coords)
```

Границы Ctags · строки 210–222

```
212 Вызывает check(Coords.MipLevel <= MaxLevel)
214 Объявляет — int32 MipOffset = 0;
215 Цикл — for (int32 MipLevel = 0; MipLevel < Coords.MipLevel; MipLevel++)
217   Обновляет MipOffset операцией += с FMath::DivideAndRoundUp(GetPaddedSizeInTiles().X, 1 << MipLevel) * FMath::DivideAndRoundUp(GetPaddedSizeInTiles().Y, 1 << MipLevel)
220 Объявляет — int32 LinearIndex = MipOffset + Coords.Position.Y * FMath::DivideAndRoundUp(GetPaddedSizeInTiles().X, 1 << Coords.MipLevel) + Coords.Position.X;
221 Возвращает TileRelevantLightSampleCountStates[LinearIndex]
```

<a id="sym-245847"></a>

## GPULightmass::FLightmapRenderState::IsTileGIConverged

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 224 · prototype

```
bool GPULightmass::FLightmapRenderState::IsTileGIConverged(FTileVirtualCoordinates Coords,int32 NumGISamples)
```

[Разбор связанной реализации](symbols-0246.md#sym-245815)

<a id="sym-245848"></a>

## GPULightmass::FLightmapRenderState::IsTileShadowConverged

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 225 · prototype

```
bool GPULightmass::FLightmapRenderState::IsTileShadowConverged(FTileVirtualCoordinates Coords,int32 NumShadowSamples)
```

[Разбор связанной реализации](symbols-0246.md#sym-245816)

<a id="sym-245849"></a>

## GPULightmass::FLightmapRenderState::DoesTileHaveValidCPUData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 226 · prototype

```
bool GPULightmass::FLightmapRenderState::DoesTileHaveValidCPUData(FTileVirtualCoordinates Coords,int32 CurrentRevision)
```

[Разбор связанной реализации](symbols-0246.md#sym-245817)

<a id="sym-245850"></a>

## GPULightmass::FLightmapRenderState::AddRelevantLight

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 249 · function

```
void GPULightmass::FLightmapRenderState::AddRelevantLight(FDirectionalLightRenderStateRef Light)
```

AST · строки 249–252

```
250 Пустое тело функции.
```

<a id="sym-245851"></a>

## GPULightmass::FLightmapRenderState::RemoveRelevantLight

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 254 · function

```
void GPULightmass::FLightmapRenderState::RemoveRelevantLight(FDirectionalLightRenderStateRef Light)
```

AST · строки 254–257

```
255 Пустое тело функции.
```

<a id="sym-245852"></a>

## GPULightmass::FLightmapRenderState::AddRelevantLight

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 259 · function

```
void GPULightmass::FLightmapRenderState::AddRelevantLight(FPointLightRenderStateRef Light)
```

Передаёт управление RelevantPointLights.Add с аргументами Light. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает RelevantPointLights.Add(Light)
```

<a id="sym-245853"></a>

## GPULightmass::FLightmapRenderState::RemoveRelevantLight

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 264 · function

```
void GPULightmass::FLightmapRenderState::RemoveRelevantLight(FPointLightRenderStateRef Light)
```

Передаёт управление RelevantPointLights.Remove с аргументами Light. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает RelevantPointLights.Remove(Light)
```

<a id="sym-245854"></a>

## GPULightmass::FLightmapRenderState::AddRelevantLight

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 269 · function

```
void GPULightmass::FLightmapRenderState::AddRelevantLight(FSpotLightRenderStateRef Light)
```

Передаёт управление RelevantSpotLights.Add с аргументами Light. Сам вызов записан как отдельная инструкция.

AST · строки 269–272

```
271 Вызывает RelevantSpotLights.Add(Light)
```

<a id="sym-245855"></a>

## GPULightmass::FLightmapRenderState::RemoveRelevantLight

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 274 · function

```
void GPULightmass::FLightmapRenderState::RemoveRelevantLight(FSpotLightRenderStateRef Light)
```

Передаёт управление RelevantSpotLights.Remove с аргументами Light. Сам вызов записан как отдельная инструкция.

AST · строки 274–277

```
276 Вызывает RelevantSpotLights.Remove(Light)
```

<a id="sym-245856"></a>

## GPULightmass::FLightmapRenderState::AddRelevantLight

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 279 · function

```
void GPULightmass::FLightmapRenderState::AddRelevantLight(FRectLightRenderStateRef Light)
```

Передаёт управление RelevantRectLights.Add с аргументами Light. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает RelevantRectLights.Add(Light)
```

<a id="sym-245857"></a>

## GPULightmass::FLightmapRenderState::RemoveRelevantLight

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 284 · function

```
void GPULightmass::FLightmapRenderState::RemoveRelevantLight(FRectLightRenderStateRef Light)
```

Передаёт управление RelevantRectLights.Remove с аргументами Light. Сам вызов записан как отдельная инструкция.

AST · строки 284–287

```
286 Вызывает RelevantRectLights.Remove(Light)
```

<a id="sym-245858"></a>

## GPULightmass::FLightmapRenderState::GetInteraction

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 289 · function

```
FLightInteraction GPULightmass::FLightmapRenderState::GetInteraction(const class FLightSceneProxy * LightSceneProxy) const
```

Возвращает результат FLightInteraction::LightMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает FLightInteraction::LightMap()
```

<a id="sym-245859"></a>

## GPULightmass::FLightmapRenderState::ReleasePreviewVirtualTexture

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 294 · prototype

```
void GPULightmass::FLightmapRenderState::ReleasePreviewVirtualTexture()
```

[Разбор связанной реализации](symbols-0246.md#sym-245819)

<a id="sym-245860"></a>

## GPULightmass::CreateLightmapPreviewVirtualTexture

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 305 · prototype

```
void GPULightmass::CreateLightmapPreviewVirtualTexture(FLightmapRenderStateRef LightmapRenderState,ERHIFeatureLevel::Type FeatureLevel,class FLightmapRenderer * LightmapRenderer)
```

[Разбор связанной реализации](symbols-0246.md#sym-245818)

<a id="sym-245861"></a>

## GetTypeHash

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapStorage.h, строка 309 · function

```
uint32 GetTypeHash(const GPULightmass::FLightmapRenderStateRef & Ref)
```

AST · строки 309–312

```
311 Возвращает GetTypeHash(Ref.GetElementId())
```

<a id="sym-245862"></a>

## FLightmapTilePool::FLightmapTilePool

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.cpp, строка 6 · function

```
FLightmapTilePool::FLightmapTilePool(int32 InNumTotalTiles)
```

AST · строки 6–13

```
7 Инициализирует — : NumTotalTiles(InNumTotalTiles)
9 Цикл — for (int32 TileIndex = 0; TileIndex < NumTotalTiles; TileIndex++)
11   Вызывает FreeHeap.Add(0, TileIndex)
```

<a id="sym-245863"></a>

## FLightmapTilePool::AllocAndLock

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.cpp, строка 15 · function

```
void FLightmapTilePool::AllocAndLock(int32 NumTilesToAllocate,TArray<int32> & OutSuccessfullyAllocatedTiles)
```

AST · строки 15–30

```
19 Цикл — for (; NumTilesToAllocate > 0; NumTilesToAllocate--)
21   Если (FreeHeap.Num() == 0)
23     Выходит из ближайшего цикла или switch — break;
26   Объявляет — uint32 TileIndex = FreeHeap.Top();
27   Вызывает OutSuccessfullyAllocatedTiles.Add(TileIndex)
28   Вызывает FreeHeap.Pop()
```

<a id="sym-245864"></a>

## FLightmapTilePool::Lock

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.cpp, строка 32 · function

```
void FLightmapTilePool::Lock(const TArrayView<int32> InTiles)
```

AST · строки 32–39

```
34 Цикл — for (int32 TileIndex = 0; TileIndex < InTiles.Num(); TileIndex++)
36   Вызывает checkSlow(FreeHeap.IsPresent(InTiles[TileIndex]))
37   Вызывает FreeHeap.Remove(InTiles[TileIndex])
```

<a id="sym-245865"></a>

## FLightmapTilePool::MakeAvailable

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.cpp, строка 41 · function

```
void FLightmapTilePool::MakeAvailable(const TArrayView<int32> InSuccessfullyAllocatedTiles,const uint32 NewTileKey)
```

AST · строки 41–47

```
43 Цикл — for (int32 TileIndex = 0; TileIndex < InSuccessfullyAllocatedTiles.Num(); TileIndex++)
45   Вызывает FreeHeap.Add(NewTileKey, InSuccessfullyAllocatedTiles[TileIndex])
```

<a id="sym-245866"></a>

## FLightmapTilePool::QueryResidency

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.cpp, строка 49 · function

```
void FLightmapTilePool::QueryResidency(const TArrayView<FVirtualTile> InTilesToQuery,TArray<uint32> & OutTileIndexIfResident)
```

AST · строки 49–63

```
51 Цикл — for (int32 TileIndex = 0; TileIndex < InTilesToQuery.Num(); TileIndex++)
53   Если (VirtualTileToTileIndexMap.Find(InTilesToQuery[TileIndex]) != nullptr)
55     Вызывает checkSlow(OutTileIndexIfResident.Find(VirtualTileToTileIndexMap[InTilesToQuery[TileIndex]]) == INDEX_NONE)
56     Вызывает OutTileIndexIfResident.Add(VirtualTileToTileIndexMap[InTilesToQuery[TileIndex]])
58   Иначе
60     Вызывает OutTileIndexIfResident.Add(~0u)
```

<a id="sym-245867"></a>

## FLightmapTilePool::Map

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.cpp, строка 65 · function

```
void FLightmapTilePool::Map(const TArrayView<FVirtualTile> InVirtualTiles,const TArrayView<int32> InTiles,TArray<FVirtualTile> & OutVirtualTilesEvicted)
```

AST · строки 65–86

```
67 Вызывает ensure(InVirtualTiles.Num() == InTiles.Num())
69 Цикл — for (int32 TileIndex = 0; TileIndex < InVirtualTiles.Num(); TileIndex++)
71   Вызывает checkSlow(VirtualTileToTileIndexMap.Find(InVirtualTiles[TileIndex]) == nullptr)
73   Если (TileIndexToVirtualTileMap.Find(InTiles[TileIndex]) != nullptr)
75     Вызывает OutVirtualTilesEvicted.Add(TileIndexToVirtualTileMap[InTiles[TileIndex]])
76     Вызывает VirtualTileToTileIndexMap.Remove(TileIndexToVirtualTileMap[InTiles[TileIndex]])
77     Записывает в TileIndexToVirtualTileMap[InTiles[TileIndex]] значение InVirtualTiles[TileIndex]
79   Иначе
81     Вызывает TileIndexToVirtualTileMap.Add(InTiles[TileIndex], InVirtualTiles[TileIndex])
84   Вызывает VirtualTileToTileIndexMap.Add(InVirtualTiles[TileIndex], InTiles[TileIndex])
```

<a id="sym-245868"></a>

## FLightmapTilePool::Unmap

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.cpp, строка 88 · function

```
void FLightmapTilePool::Unmap(const TArrayView<FVirtualTile> InVirtualTiles)
```

AST · строки 88–97

```
90 Цикл — for (int32 TileIndex = 0; TileIndex < InVirtualTiles.Num(); TileIndex++)
92   Если (VirtualTileToTileIndexMap.Find(InVirtualTiles[TileIndex]) != nullptr)
94     Вызывает VirtualTileToTileIndexMap.Remove(InVirtualTiles[TileIndex])
```

<a id="sym-245869"></a>

## FLightmapTilePool::UnmapAll

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.cpp, строка 99 · function

```
void FLightmapTilePool::UnmapAll()
```

AST · строки 99–109

```
101 Вызывает TileIndexToVirtualTileMap.Empty()
102 Вызывает VirtualTileToTileIndexMap.Empty()
104 Вызывает FreeHeap.Free()
105 Цикл — for (int32 TileIndex = 0; TileIndex < NumTotalTiles; TileIndex++)
107   Вызывает FreeHeap.Add(0, TileIndex)
```

<a id="sym-245870"></a>

## FLightmapTilePoolGPU::FLightmapTilePoolGPU

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.cpp, строка 111 · function

```
FLightmapTilePoolGPU::FLightmapTilePoolGPU(FRHICommandListBase & RHICmdList,int32 NumLayers,FIntPoint InSizeInTiles,FIntPoint TileSize)
```

AST · строки 111–148

```
112 Инициализирует — : FLightmapTilePool(InSizeInTiles.X * InSizeInTiles.Y) , SizeInTiles(InSizeInTiles)
115 Вызывает ensure(SizeInTiles.X == SizeInTiles.Y)
117 Объявляет — FIntPoint TextureSize(SizeInTiles.X * TileSize.X, SizeInTiles.Y * TileSize.Y);
119 Объявляет — EPixelFormat RenderTargetFormat = PF_A32B32G32R32F;
121 Вызывает PooledRenderTargets.AddDefaulted(NumLayers)
123 Объявляет — int64 MemorySize = 0;
125 Вызывает PooledRenderTargetDebugNames.AddDefaulted(NumLayers)
127 Цикл — for (int32 RenderTargetIndex = 0; RenderTargetIndex < NumLayers; RenderTargetIndex++)
129   Вызывает LayerFormatAndTileSize.Add( { RenderTargetFormat, TileSize } )
131   Объявляет — const FPooledRenderTargetDesc Desc = FPooledRenderTargetDesc::Create2DDesc( TextureSize, RenderTargetFormat, FClearValueBinding::None, TexCreate_None, TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_UAV, false);
139   Записывает в PooledRenderTargetDebugNames[RenderTargetIndex] значение FString::Printf(TEXT("LightmapTilePoolGPU%d"), RenderTargetIndex)
140   Вызывает GRenderTargetPool.FindFreeElement(RHICmdList, Desc, PooledRenderTargets[RenderTargetIndex], *PooledRenderTargetDebugNames[RenderTargetIndex])
142   Обновляет MemorySize операцией += с PooledRenderTargets[RenderTargetIndex]->ComputeMemorySize()
144   Вызывает ensure(PooledRenderTargets[RenderTargetIndex].IsValid())
```

<a id="sym-245871"></a>

## FLightmapTilePoolGPU::Initialize

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.cpp, строка 150 · function

```
void FLightmapTilePoolGPU::Initialize(FRHICommandListBase & RHICmdList,TArray<FLayerFormatAndTileSize> Layers)
```

AST · строки 150–183

```
152 Вызывает ensure(SizeInTiles.X == SizeInTiles.Y)
154 Вызывает PooledRenderTargets.AddDefaulted(Layers.Num())
156 Объявляет — int64 MemorySize = 0;
158 Вызывает PooledRenderTargetDebugNames.AddDefaulted(Layers.Num())
160 Цикл — for (int32 RenderTargetIndex = 0; RenderTargetIndex < Layers.Num(); RenderTargetIndex++)
162   Вызывает LayerFormatAndTileSize.Add(Layers[RenderTargetIndex])
164   Объявляет — FIntPoint TextureSize(SizeInTiles.X * Layers[RenderTargetIndex].TileSize.X, SizeInTiles.Y * Layers[RenderTargetIndex].TileSize.Y);
166   Объявляет — const FPooledRenderTargetDesc Desc = FPooledRenderTargetDesc::Create2DDesc( TextureSize, Layers[RenderTargetIndex].Format, FClearValueBinding::None, TexCreate_None, TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_UAV, false);
174   Записывает в PooledRenderTargetDebugNames[RenderTargetIndex] значение FString::Printf(TEXT("LightmapTilePoolGPU%d"), RenderTargetIndex)
175   Вызывает GRenderTargetPool.FindFreeElement(RHICmdList, Desc, PooledRenderTargets[RenderTargetIndex], *PooledRenderTargetDebugNames[RenderTargetIndex])
177   Обновляет MemorySize операцией += с PooledRenderTargets[RenderTargetIndex]->ComputeMemorySize()
179   Вызывает ensure(PooledRenderTargets[RenderTargetIndex].IsValid())
182 Вызывает UE_LOGF(LogGPULightmass, Log, "LightmapTilePool created with %.2fMB", MemorySize / 1024.0f / 1024.0f)
```

<a id="sym-245872"></a>

## FLightmapTilePoolGPU::GetPositionFromLinearAddress

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.cpp, строка 185 · function

```
FIntPoint FLightmapTilePoolGPU::GetPositionFromLinearAddress(uint32 Address)
```

Возвращает результат FIntPoint с аргументами Address % SizeInTiles.X, Address / SizeInTiles.X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает FIntPoint(Address % SizeInTiles.X, Address / SizeInTiles.X)
```

<a id="sym-245873"></a>

## FLightmapTilePoolGPU::ReleaseRenderTargets

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.cpp, строка 190 · function

```
void FLightmapTilePoolGPU::ReleaseRenderTargets()
```

AST · строки 190–196

```
192 Цикл — for (int32 RenderTargetIndex = 0; RenderTargetIndex < PooledRenderTargets.Num(); RenderTargetIndex++)
194   Вызывает PooledRenderTargets[RenderTargetIndex].SafeRelease()
```

<a id="sym-245874"></a>

## GetTypeHash

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.h, строка 18 · function

```
uint32 GetTypeHash(const FVirtualTile & TypeVar)
```

AST · строки 18–21

```
20 Возвращает HashCombine(GetTypeHash(TypeVar.RenderState), HashCombine(GetTypeHash(TypeVar.MipLevel), GetTypeHash(TypeVar.VirtualAddress)))
```

<a id="sym-245875"></a>

## operator ==

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.h, строка 23 · function

```
bool operator ==(const FVirtualTile & LHS,const FVirtualTile & RHS)
```

AST · строки 23–26

```
25 Возвращает LHS.RenderState == RHS.RenderState && LHS.MipLevel == RHS.MipLevel && LHS.VirtualAddress == RHS.VirtualAddress
```

<a id="sym-245876"></a>

## FLightmapTilePool::FLightmapTilePool

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.h, строка 31 · prototype

```
FLightmapTilePool::FLightmapTilePool(int32 InNumTotalTiles)
```

[Разбор связанной реализации](symbols-0246.md#sym-245862)

<a id="sym-245877"></a>

## FLightmapTilePool::AllocAndLock

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.h, строка 35 · prototype

```
void FLightmapTilePool::AllocAndLock(int32 NumTilesToAllocate,TArray<int32> & OutSuccessfullyAllocatedTiles)
```

[Разбор связанной реализации](symbols-0246.md#sym-245863)

<a id="sym-245878"></a>

## FLightmapTilePool::Lock

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.h, строка 36 · prototype

```
void FLightmapTilePool::Lock(const TArrayView<int32> InTiles)
```

[Разбор связанной реализации](symbols-0246.md#sym-245864)

<a id="sym-245879"></a>

## FLightmapTilePool::MakeAvailable

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.h, строка 37 · prototype

```
void FLightmapTilePool::MakeAvailable(const TArrayView<int32> InSuccessfullyAllocatedTiles,const uint32 NewTileKey)
```

[Разбор связанной реализации](symbols-0246.md#sym-245865)

<a id="sym-245880"></a>

## FLightmapTilePool::QueryResidency

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.h, строка 38 · prototype

```
void FLightmapTilePool::QueryResidency(const TArrayView<FVirtualTile> InTilesToQuery,TArray<uint32> & OutTileIndexIfResident)
```

[Разбор связанной реализации](symbols-0246.md#sym-245866)

<a id="sym-245881"></a>

## FLightmapTilePool::Map

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.h, строка 39 · prototype

```
void FLightmapTilePool::Map(const TArrayView<FVirtualTile> InVirtualTiles,const TArrayView<int32> InTiles,TArray<FVirtualTile> & OutVirtualTilesEvicted)
```

[Разбор связанной реализации](symbols-0246.md#sym-245867)

<a id="sym-245882"></a>

## FLightmapTilePool::Unmap

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.h, строка 40 · prototype

```
void FLightmapTilePool::Unmap(const TArrayView<FVirtualTile> InVirtualTiles)
```

[Разбор связанной реализации](symbols-0246.md#sym-245868)

<a id="sym-245883"></a>

## FLightmapTilePool::UnmapAll

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.h, строка 41 · prototype

```
void FLightmapTilePool::UnmapAll()
```

[Разбор связанной реализации](symbols-0246.md#sym-245869)

<a id="sym-245884"></a>

## FLightmapTilePoolGPU::FLightmapTilePoolGPU

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.h, строка 58 · function

```
FLightmapTilePoolGPU::FLightmapTilePoolGPU(FIntPoint InSizeInTiles)
```

AST · строки 58–58

```
58 Инициализирует — : FLightmapTilePool(InSizeInTiles.X * InSizeInTiles.Y), SizeInTiles(InSizeInTiles)
58 Пустое тело функции.
```

<a id="sym-245885"></a>

## FLightmapTilePoolGPU::FLightmapTilePoolGPU

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.h, строка 59 · prototype

```
FLightmapTilePoolGPU::FLightmapTilePoolGPU(FRHICommandListBase & RHICmdList,int32 NumLayers,FIntPoint InSizeInTiles,FIntPoint TileSize)
```

[Разбор связанной реализации](symbols-0246.md#sym-245870)

<a id="sym-245886"></a>

## FLightmapTilePoolGPU::Initialize

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.h, строка 61 · prototype

```
void FLightmapTilePoolGPU::Initialize(FRHICommandListBase & RHICmdList,TArray<FLayerFormatAndTileSize> Layers)
```

[Разбор связанной реализации](symbols-0246.md#sym-245871)

<a id="sym-245887"></a>

## FLightmapTilePoolGPU::GetPositionFromLinearAddress

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.h, строка 69 · prototype

```
FIntPoint FLightmapTilePoolGPU::GetPositionFromLinearAddress(uint32 Address)
```

[Разбор связанной реализации](symbols-0246.md#sym-245872)

<a id="sym-245888"></a>

## FLightmapTilePoolGPU::ReleaseRenderTargets

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/LightmapTilePool.h, строка 71 · prototype

```
void FLightmapTilePoolGPU::ReleaseRenderTargets()
```

[Разбор связанной реализации](symbols-0246.md#sym-245873)

<a id="sym-245889"></a>

## PrepareLightGrid

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/PathTracingLightParameters.inl, строка 12 · prototype

```
void PrepareLightGrid(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FPathTracingLightGrid * LightGridParameters,const FPathTracingLight * Lights,uint32 NumLights,uint32 NumInfiniteLights,FRDGBufferSRV * LightsSRV)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 162](symbols-0246.md#sym-245891)

<a id="sym-245890"></a>

## EncodeToF16x2

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/PathTracingLightParameters.inl, строка 14 · function

```
uint32 EncodeToF16x2(const FVector2f & In)
```

AST · строки 14–17

```
16 Возвращает FFloat16(In.X).Encoded | (FFloat16(In.Y).Encoded << 16)
```

<a id="sym-245891"></a>

## SetupPathTracingLightParameters

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/PathTracingLightParameters.inl, строка 20 · function

```
void SetupPathTracingLightParameters(const GPULightmass::FLightSceneRenderState & LightScene,FRDGBuilder & GraphBuilder,const FViewInfo & View,PassParameterType * PassParameters)
```

AST · строки 20–163

```
26 Объявляет — TArray<FPathTracingLight> Lights;
28 Если (LightScene.SkyLight.IsSet())
30   Объявляет — FPathTracingLight& DestLight = Lights.AddDefaulted_GetRef();
31   Записывает в DestLight.Color значение FVector3f(LightScene.SkyLight->Color)
32   Записывает в DestLight.Flags значение PATHTRACER_FLAG_TRANSMISSION_MASK
33   Обновляет DestLight.Flags операцией |= с PATHTRACER_FLAG_LIGHTING_CHANNEL_MASK
34   Обновляет DestLight.Flags операцией |= с LightScene.SkyLight->bCastShadow ? PATHTRACER_FLAG_CAST_SHADOW_MASK : 0
35   Объявляет — bool SkyLightIsStationary = LightScene.SkyLight->bStationary;
36   Обновляет DestLight.Flags операцией |= с SkyLightIsStationary ? PATHTRACER_FLAG_STATIONARY_MASK : 0
37   Обновляет DestLight.Flags операцией |= с PATHTRACING_LIGHT_SKY
39   Записывает в PassParameters->SkylightTexture значение GraphBuilder.RegisterExternalTexture(LightScene.SkyLight->PathTracingSkylightTexture, TEXT("PathTracer.Skylight"))
40   Записывает в PassParameters->SkylightTextureSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
41   Записывает в PassParameters->SkylightPdf значение GraphBuilder.RegisterExternalTexture(LightScene.SkyLight->PathTracingSkylightPdf, TEXT("PathTracer.SkylightPdf"))
42   Записывает в PassParameters->SkylightInvResolution значение LightScene.SkyLight->SkylightInvResolution
43   Записывает в PassParameters->SkylightMipCount значение LightScene.SkyLight->SkylightMipCount
45 Иначе
47   Записывает в PassParameters->SkylightTexture значение GraphBuilder.RegisterExternalTexture(GSystemTextures.BlackDummy)
48   Записывает в PassParameters->SkylightTextureSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
49   Записывает в PassParameters->SkylightPdf значение GraphBuilder.RegisterExternalTexture(GSystemTextures.BlackDummy)
50   Записывает в PassParameters->SkylightInvResolution значение 0
51   Записывает в PassParameters->SkylightMipCount значение 0
55 Перебор — for (auto Light : LightScene.DirectionalLights.Elements)
57   Объявляет — FPathTracingLight& DestLight = Lights.AddDefaulted_GetRef();
59   Записывает в DestLight.Normal значение (FVector3f)-Light.Direction
60   Записывает в DestLight.Color значение FVector3f(Light.Color)
61   Записывает в DestLight.Dimensions значение FVector2f( FMath::Sin(0.5f * FMath::DegreesToRadians(Light.LightSourceAngle)), 0.0f)
64   Записывает в DestLight.Attenuation значение 1.0
65   Записывает в DestLight.IESAtlasIndex значение INDEX_NONE
67   Записывает в DestLight.Flags значение PATHTRACER_FLAG_TRANSMISSION_MASK
68   Обновляет DestLight.Flags операцией |= с PATHTRACER_FLAG_LIGHTING_CHANNEL_MASK
69   Обновляет DestLight.Flags операцией |= с Light.bCastShadow ? PATHTRACER_FLAG_CAST_SHADOW_MASK : 0
70   Обновляет DestLight.Flags операцией |= с Light.bStationary ? PATHTRACER_FLAG_STATIONARY_MASK : 0
71   Обновляет DestLight.Flags операцией |= с PATHTRACING_LIGHT_DIRECTIONAL
74 Объявляет — uint32 NumInfiniteLights = Lights.Num();
76 Перебор — for (auto Light : LightScene.PointLights.Elements)
78   Объявляет — FPathTracingLight& DestLight = Lights.AddDefaulted_GetRef();
80   Записывает в DestLight.TranslatedWorldPosition значение FVector3f(Light.Position + View.ViewMatrices.GetPreViewTranslation())
81   Записывает в DestLight.Color значение (FVector3f)(Light.Color)
82   Записывает в DestLight.Normal значение (FVector3f)Light.Direction
83   Записывает в DestLight.Tangent значение (FVector3f)Light.Tangent
85   Записывает в DestLight.Dimensions значение FVector2f(Light.SourceRadius, Light.SourceLength)
86   Записывает в DestLight.Attenuation значение 1.0f / Light.AttenuationRadius
87   Записывает в DestLight.FalloffExponent значение Light.FalloffExponent
88   Записывает в DestLight.IESAtlasIndex значение Light.GetIESAtlasIndex()
90   Записывает в DestLight.Flags значение PATHTRACER_FLAG_TRANSMISSION_MASK
91   Обновляет DestLight.Flags операцией |= с PATHTRACER_FLAG_LIGHTING_CHANNEL_MASK
92   Обновляет DestLight.Flags операцией |= с Light.bCastShadow ? PATHTRACER_FLAG_CAST_SHADOW_MASK : 0
93   Обновляет DestLight.Flags операцией |= с Light.IsInverseSquared ? 0 : PATHTRACER_FLAG_NON_INVERSE_SQUARE_FALLOFF_MASK
94   Обновляет DestLight.Flags операцией |= с Light.bStationary ? PATHTRACER_FLAG_STATIONARY_MASK : 0
95   Обновляет DestLight.Flags операцией |= с PATHTRACING_LIGHT_POINT
98 Перебор — for (auto Light : LightScene.SpotLights.Elements)
100   Объявляет — FPathTracingLight& DestLight = Lights.AddDefaulted_GetRef();
102   Записывает в DestLight.TranslatedWorldPosition значение FVector3f(Light.Position + View.ViewMatrices.GetPreViewTranslation())
103   Записывает в DestLight.Normal значение (FVector3f)Light.Direction
104   Записывает в DestLight.Tangent значение (FVector3f)Light.Tangent
105   Записывает в DestLight.Color значение FVector3f(Light.Color)
106   Записывает в DestLight.Dimensions значение FVector2f(Light.SourceRadius, Light.SourceLength)
107   Записывает в DestLight.Shaping значение FVector2f(Light.SpotAngles)
108   Записывает в DestLight.Attenuation значение 1.0f / Light.AttenuationRadius
109   Записывает в DestLight.FalloffExponent значение Light.FalloffExponent
110   Записывает в DestLight.IESAtlasIndex значение Light.GetIESAtlasIndex()
112   Записывает в DestLight.Flags значение PATHTRACER_FLAG_TRANSMISSION_MASK
113   Обновляет DestLight.Flags операцией |= с PATHTRACER_FLAG_LIGHTING_CHANNEL_MASK
114   Обновляет DestLight.Flags операцией |= с Light.bCastShadow ? PATHTRACER_FLAG_CAST_SHADOW_MASK : 0
115   Обновляет DestLight.Flags операцией |= с Light.IsInverseSquared ? 0 : PATHTRACER_FLAG_NON_INVERSE_SQUARE_FALLOFF_MASK
116   Обновляет DestLight.Flags операцией |= с Light.bStationary ? PATHTRACER_FLAG_STATIONARY_MASK : 0
117   Обновляет DestLight.Flags операцией |= с PATHTRACING_LIGHT_SPOT
120 Перебор — for (auto Light : LightScene.RectLights.Elements)
122   Объявляет — FPathTracingLight& DestLight = Lights.AddDefaulted_GetRef();
124   Записывает в DestLight.TranslatedWorldPosition значение FVector3f(Light.Position + View.ViewMatrices.GetPreViewTranslation())
125   Записывает в DestLight.Normal значение (FVector3f)Light.Direction
126   Записывает в DestLight.Tangent значение (FVector3f)Light.Tangent
128   Объявляет — FLinearColor LightColor = Light.Color;
129   Обновляет LightColor операцией /= с 0.5f * Light.SourceWidth * Light.SourceHeight
130   Записывает в DestLight.Color значение FVector3f(LightColor)
132   Записывает в DestLight.Dimensions значение FVector2f(Light.SourceWidth, Light.SourceHeight)
133   Записывает в DestLight.Attenuation значение 1.0f / Light.AttenuationRadius
134   Записывает в DestLight.Shaping значение FVector2f(FMath::Cos(FMath::DegreesToRadians(Light.BarnDoorAngle)), Light.BarnDoorLength)
135   Записывает в DestLight.IESAtlasIndex значение Light.GetIESAtlasIndex()
137   Записывает в DestLight.Flags значение PATHTRACER_FLAG_TRANSMISSION_MASK
138   Обновляет DestLight.Flags операцией |= с PATHTRACER_FLAG_LIGHTING_CHANNEL_MASK
139   Обновляет DestLight.Flags операцией |= с Light.bCastShadow ? PATHTRACER_FLAG_CAST_SHADOW_MASK : 0
140   Обновляет DestLight.Flags операцией |= с Light.bStationary ? PATHTRACER_FLAG_STATIONARY_MASK : 0
141   Обновляет DestLight.Flags операцией |= с PATHTRACING_LIGHT_RECT
143   Записывает в DestLight.RectLightAtlasUVOffset значение Light.RectLightAtlasUVOffset
144   Записывает в DestLight.RectLightAtlasUVScale значение Light.RectLightAtlasUVScale
145   Если (Light.RectLightAtlasMaxLevel < 16)
147     Обновляет DestLight.Flags операцией |= с PATHTRACER_FLAG_HAS_RECT_TEXTURE_MASK
151 Записывает в PassParameters->SceneLightCount значение Lights.Num()
155 Если (Lights.Num() == 0)
157   Вызывает Lights.AddDefaulted()
159 Записывает в PassParameters->SceneLights значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(CreateStructuredBuffer(GraphBuilder, TEXT("PathTracer.LightsBuffer"), sizeof(FPathTracingLight), Lights.Num(), Lights.GetData(), sizeof(FPathTracingLight) * Lights.Num())))
162 Вызывает PrepareLightGrid(GraphBuilder, View.GetFeatureLevel(), &PassParameters->LightGridParameters, Lights.GetData(), PassParameters->SceneLightCount, NumInfiniteLights, PassParameters->SceneLights)
```

<a id="sym-245892"></a>

## GPULightmass::FGeometryInstanceRenderStateRef::GetMeshBatchesForGBufferRendering

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.cpp, строка 9 · function

```
TArray<FMeshBatch> GPULightmass::FGeometryInstanceRenderStateRef::GetMeshBatchesForGBufferRendering(FTileVirtualCoordinates CoordsForCulling)
```

Возвращает результат Collection.GetMeshBatchesForGBufferRendering с аргументами *this, CoordsForCulling. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает Collection.GetMeshBatchesForGBufferRendering(*this, CoordsForCulling)
```

<a id="sym-245893"></a>

## GPULightmass::FGeometryInstanceRenderStateRef::GetOrigin

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.cpp, строка 14 · function

```
FVector GPULightmass::FGeometryInstanceRenderStateRef::GetOrigin() const
```

AST · строки 14–17

```
16 Возвращает Collection.Get(GetElementIdChecked()).LocalToWorld.GetOrigin()
```

<a id="sym-245894"></a>

## GPULightmass::FGeometry::~FGeometry

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 31 · function

```
GPULightmass::FGeometry::~FGeometry()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-245895"></a>

## GPULightmass::FGeometry::FGeometry

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 32 · prototype

```
GPULightmass::FGeometry::FGeometry()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-245896"></a>

## GPULightmass::FGeometry::FGeometry

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 33 · prototype

```
GPULightmass::FGeometry::FGeometry(FGeometry && In)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-245897"></a>

## GPULightmass::FGeometry::GetComponentUObject

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 42 · prototype

```
UPrimitiveComponent * GPULightmass::FGeometry::GetComponentUObject() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-245898"></a>

## GPULightmass::FGeometryInstanceRenderStateRef::FGeometryInstanceRenderStateRef

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 50 · function

```
GPULightmass::FGeometryInstanceRenderStateRef::FGeometryInstanceRenderStateRef(FGeometryInstanceRenderStateCollectionBase & Collection,TArray<TSet<RefAddr>> & Refs,TSparseArray<int32> & RefAllocator,int32 ElementId,int32 LODIndex)
```

AST · строки 50–59

```
56 Инициализирует — : FGenericEntityRef(ElementId, Refs, RefAllocator) , LODIndex(LODIndex) , Collection(Collection)
59 Пустое тело функции.
```

<a id="sym-245899"></a>

## GPULightmass::FGeometryInstanceRenderStateRef::GetMeshBatchesForGBufferRendering

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 61 · prototype

```
TArray<FMeshBatch> GPULightmass::FGeometryInstanceRenderStateRef::GetMeshBatchesForGBufferRendering(FTileVirtualCoordinates CoordsForCulling=FTileVirtualCoordinates{})
```

[Разбор связанной реализации](symbols-0246.md#sym-245892)

<a id="sym-245900"></a>

## GPULightmass::FGeometryInstanceRenderStateRef::GetOrigin

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 62 · prototype

```
FVector GPULightmass::FGeometryInstanceRenderStateRef::GetOrigin() const
```

[Разбор связанной реализации](symbols-0246.md#sym-245893)

<a id="sym-245901"></a>

## GPULightmass::FGeometryInstanceRenderStateCollectionBase::~FGeometryInstanceRenderStateCollectionBase

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 75 · function

```
GPULightmass::FGeometryInstanceRenderStateCollectionBase::~FGeometryInstanceRenderStateCollectionBase()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-245902"></a>

## GPULightmass::FGeometryInstanceRenderStateCollectionBase::GetMeshBatchesForGBufferRendering

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 76 · prototype

```
TArray<FMeshBatch> GPULightmass::FGeometryInstanceRenderStateCollectionBase::GetMeshBatchesForGBufferRendering(const FGeometryInstanceRenderStateRef & GeometryInstanceRef,FTileVirtualCoordinates CoordsForCulling)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-245903"></a>

## GPULightmass::FGeometryInstanceRenderStateCollectionBase::Get

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 77 · prototype

```
FGeometryRenderState & GPULightmass::FGeometryInstanceRenderStateCollectionBase::Get(int32 ElementId)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-245904"></a>

## GPULightmass::TGeometryInstanceRenderStateCollection::GetMeshBatchesForGBufferRendering

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 84 · prototype

```
TArray<FMeshBatch> GPULightmass::TGeometryInstanceRenderStateCollection::GetMeshBatchesForGBufferRendering(const FGeometryInstanceRenderStateRef & GeometryInstanceRef,FTileVirtualCoordinates CoordsForCulling)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0246.md#sym-245924) · [вариант 2](symbols-0246.md#sym-245935) · [вариант 3](symbols-0247.md#sym-246165)

<a id="sym-245905"></a>

## GPULightmass::TGeometryInstanceRenderStateCollection::CreateGeometryInstanceRef

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 86 · function

```
FGeometryInstanceRenderStateRef GPULightmass::TGeometryInstanceRenderStateCollection::CreateGeometryInstanceRef(const GeometryType & Element,int32 LODIndex)
```

AST · строки 86–89

```
88 Возвращает FGeometryInstanceRenderStateRef(*this, this->Refs, this->RefAllocator, &Element - this->Elements.GetData(), LODIndex)
```

<a id="sym-245906"></a>

## GPULightmass::TGeometryInstanceRenderStateCollection::ResolveGeometryInstanceRef

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 91 · function

```
GeometryType & GPULightmass::TGeometryInstanceRenderStateCollection::ResolveGeometryInstanceRef(const FGeometryInstanceRenderStateRef & GeometryInstanceRef)
```

Границы Ctags · строки 91–94

```
93 Возвращает this->Elements[GeometryInstanceRef.GetElementIdChecked()]
```

<a id="sym-245907"></a>

## GPULightmass::TGeometryInstanceRenderStateCollection::Contains

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 96 · function

```
bool GPULightmass::TGeometryInstanceRenderStateCollection::Contains(const FGeometryInstanceRenderStateRef & GeometryInstanceRef) const
```

AST · строки 96–99

```
98 Возвращает &GeometryInstanceRef.Collection == this
```

<a id="sym-245908"></a>

## GPULightmass::TGeometryInstanceRenderStateCollection::Get

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 101 · function

```
FGeometryRenderState & GPULightmass::TGeometryInstanceRenderStateCollection::Get(int32 ElementId)
```

Возвращает результат индексирования this->Elements значением ElementId. Проверка допустимости индекса внутри оператора [] зависит от типа this->Elements.

Границы Ctags · строки 101–104

```
103 Возвращает this->Elements[ElementId]
```

<a id="sym-245909"></a>

## GPULightmass::FGeometryArrayBase::~FGeometryArrayBase

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 109 · function

```
GPULightmass::FGeometryArrayBase::~FGeometryArrayBase()
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-245910"></a>

## GPULightmass::FGeometryArrayBase::Num

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 110 · prototype

```
int32 GPULightmass::FGeometryArrayBase::Num() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-245911"></a>

## GPULightmass::FGeometryArrayBase::Get

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 111 · prototype

```
FGeometry & GPULightmass::FGeometryArrayBase::Get(int32 Index)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-245912"></a>

## GPULightmass::FGeometryArrayBase::LinkRenderStateArray

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 112 · function

```
void GPULightmass::FGeometryArrayBase::LinkRenderStateArray(FGeometryInstanceRenderStateCollectionBase & InRenderStateArray)
```

AST · строки 112–112

```
112 Записывает в RenderStateArray значение &InRenderStateArray
```

<a id="sym-245913"></a>

## GPULightmass::FGeometryArrayBase::GetRenderStateArray

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 113 · function

```
FGeometryInstanceRenderStateCollectionBase * GPULightmass::FGeometryArrayBase::GetRenderStateArray()
```

AST · строки 113–113

```
113 Возвращает RenderStateArray
```

<a id="sym-245914"></a>

## GPULightmass::TGeometryArray::Num

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 123 · function

```
int32 GPULightmass::TGeometryArray::Num() const
```

Возвращает результат this->Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает this->Elements.Num()
```

<a id="sym-245915"></a>

## GPULightmass::TGeometryArray::Get

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 124 · function

```
FGeometry & GPULightmass::TGeometryArray::Get(int32 Index)
```

Возвращает результат индексирования this->Elements значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа this->Elements.

Границы Ctags · строки 124–124

```
124 Возвращает this->Elements[Index]
```

<a id="sym-245916"></a>

## GPULightmass::FGeometryAndItsArray::GetGeometry

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 132 · function

```
FGeometry & GPULightmass::FGeometryAndItsArray::GetGeometry()
```

Возвращает результат Array.Get с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 132–132

```
132 Возвращает Array.Get(Index)
```

<a id="sym-245917"></a>

## GPULightmass::FGeometryIterator::operator ++

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 141 · function

```
FGeometryIterator & GPULightmass::FGeometryIterator::operator ++()
```

Границы Ctags · строки 141–158

```
143 Вызывает check(ArrayIndex < ArraysToIterate.Num())
144 Вызывает check(IndexInCurrentArray < ArraysToIterate[ArrayIndex]->Num())
146 Операция — ++IndexInCurrentArray
148 Цикл с условием — while (ArrayIndex < ArraysToIterate.Num() && IndexInCurrentArray == ArraysToIterate[ArrayIndex]->Num())
150   Операция — ++ArrayIndex
151   Если (ArrayIndex < ArraysToIterate.Num())
153     Записывает в IndexInCurrentArray значение 0
157 Возвращает *this
```

<a id="sym-245918"></a>

## GPULightmass::FGeometryIterator::operator !=

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 160 · function

```
bool GPULightmass::FGeometryIterator::operator !=(const FGeometryIterator & Other)
```

AST · строки 160–164

```
163 Возвращает IndexInCurrentArray != Other.IndexInCurrentArray || ArrayIndex != Other.ArrayIndex
```

<a id="sym-245919"></a>

## GPULightmass::FGeometryIterator::operator *

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/GeometryInterface.h, строка 166 · function

```
FGeometryAndItsArray GPULightmass::FGeometryIterator::operator *() const
```

AST · строки 166–169

```
168 Возвращает FGeometryAndItsArray{ IndexInCurrentArray, *ArraysToIterate[ArrayIndex] }
```

<a id="sym-245920"></a>

## GPULightmass::FInstanceGroup::FInstanceGroup

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/InstancedStaticMesh.cpp, строка 15 · function

```
GPULightmass::FInstanceGroup::FInstanceGroup(UInstancedStaticMeshComponent * ComponentUObject)
```

AST · строки 15–19

```
16 Инициализирует — : ComponentUObject(ComponentUObject)
17 Пустое тело функции.
```

<a id="sym-245921"></a>

## GPULightmass::FInstanceGroup::GetMeshMapBuildDataForLODIndex

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/InstancedStaticMesh.cpp, строка 21 · function

```
const FMeshMapBuildData * GPULightmass::FInstanceGroup::GetMeshMapBuildDataForLODIndex(int32 LODIndex)
```

AST · строки 21–25

```
24 Возвращает (LODLightmaps.Num() > 0 && LODLightmaps[0].IsValid()) ? LODLightmaps[0]->MeshMapBuildData.Get() : nullptr
```

<a id="sym-245922"></a>

## GPULightmass::FInstanceGroup::AllocateLightmaps

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/InstancedStaticMesh.cpp, строка 27 · function

```
void GPULightmass::FInstanceGroup::AllocateLightmaps(TEntityArray<FLightmap> & LightmapContainer)
```

AST · строки 27–127

```
29 Цикл — for (int32 LODIndex = 0; LODIndex < ComponentUObject->GetStaticMesh()->GetRenderData()->LODResources.Num(); LODIndex++)
31   Объявляет — FStaticMeshLODResources& LODModel = ComponentUObject->GetStaticMesh()->GetRenderData()->LODResources[LODIndex];
33   Объявляет — int32 LightMapWidth = 0;
34   Объявляет — int32 LightMapHeight = 0;
35   Вызывает ComponentUObject->GetLightMapResolution(LightMapWidth, LightMapHeight)
37   Объявляет — bool bFit = false;
38   Объявляет — bool bReduced = false;
39   Цикл с условием — while (1)
41     Объявляет — const int32 OneLessThanMaximumSupportedResolution = 1 << (GMaxTextureMipCount - 2);
43     Объявляет — const int32 MaxInstancesInMaxSizeLightmap = (OneLessThanMaximumSupportedResolution / LightMapWidth) * ((OneLessThanMaximumSupportedResolution / 2) / LightMapHeight);
44     Если (ComponentUObject->PerInstanceSMData.Num() > MaxInstancesInMaxSizeLightmap)
46       Если (LightMapWidth < 4 || LightMapHeight < 4)
48         Выходит из ближайшего цикла или switch — break;
50       Обновляет LightMapWidth операцией /= с 2
51       Обновляет LightMapHeight операцией /= с 2
52       Записывает в bReduced значение true
54     Иначе
56       Записывает в bFit значение true
57       Выходит из ближайшего цикла или switch — break;
61   Если (!bFit)
63     Вызывает FMessageLog("LightingResults").Message(EMessageSeverity::Error) ->AddToken(FUObjectToken::Create(ComponentUObject)) ->AddToken(FTextToken::Create(NSLOCTEXT("InstancedStaticMesh", "FailedStaticLightingWarning", "The total lightmap size for this InstancedStaticMeshComponent is too big no matter how much we reduce the per-instance size, the number of mesh instances in this component must be reduced")))
67   Если (bReduced)
69     Вызывает FMessageLog("LightingResults").Message(EMessageSeverity::Warning) ->AddToken(FUObjectToken::Create(ComponentUObject)) ->AddToken(FTextToken::Create(NSLOCTEXT("InstancedStaticMesh", "ReducedStaticLightingWarning", "The total lightmap size for this InstancedStaticMeshComponent was too big and it was automatically reduced. Consider reducing the component's lightmap resolution or number of mesh instances in this component")))
74   Объявляет — const int32 LightMapSize = ComponentUObject->GetWorld()->GetWorldSettings()->PackedLightAndShadowMapTextureSize;
75   Объявляет — const int32 MaxInstancesInDefaultSizeLightmap = (LightMapSize / LightMapWidth) * ((LightMapSize / 2) / LightMapHeight);
76   Если (ComponentUObject->PerInstanceSMData.Num() > MaxInstancesInDefaultSizeLightmap)
78     Вызывает FMessageLog("LightingResults").Message(EMessageSeverity::Warning) ->AddToken(FUObjectToken::Create(ComponentUObject)) ->AddToken(FTextToken::Create(NSLOCTEXT("InstancedStaticMesh", "LargeStaticLightingWarning", "The total lightmap size for this InstancedStaticMeshComponent is large, consider reducing the component's lightmap resolution or number of mesh instances in this component")))
83   Ветка препроцессора — #if 0
86     Если (!ComponentUObject->GetStaticMesh()->CanLODsShareStaticLighting())
89       Вызывает FMessageLog("LightingResults").Message(EMessageSeverity::Warning) ->AddToken(FUObjectToken::Create(ComponentUObject)) ->AddToken(FTextToken::Create(NSLOCTEXT("InstancedStaticMesh", "UniqueStaticLightingForLODWarning", "Instanced meshes don't yet support unique static lighting for each LOD. Lighting on LOD 1+ may be incorrect unless lightmap UVs are the same for all LODs.")))
95   Объявляет — bool bValidTextureMap = false;
96   Если (bFit && LightMapWidth > 0 && LightMapHeight > 0 && ComponentUObject->GetStaticMesh()->GetLightMapCoordinateIndex() >= 0 && (uint32)ComponentUObject->GetStaticMesh()->GetLightMapCoordinateIndex() < LODModel.VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords())
102     Записывает в bValidTextureMap значение true
106   Если (bValidTextureMap && LODIndex == 0 && ComponentUObject->GetLightmapType() != ELightmapType::ForceVolumetric)
108     Вызывает check(LightMapWidth == LightMapHeight)
110     Объявляет — int32 TotalLightmapRes = LightMapWidth * FMath::CeilToInt(FMath::Sqrt(static_cast<float>(ComponentUObject->PerInstanceSMData.Num())));
113     Объявляет — const int32 TotalLightMapWidth = /*LODIndex > 0 ? FMath::Max(TotalLightmapRes / (2 << (LODIndex - 1)), 32) : */ TotalLightmapRes;
114     Объявляет — const int32 TotalLightMapHeight = /*LODIndex > 0 ? FMath::Max(TotalLightmapRes / (2 << (LODIndex - 1)), 32) : */ TotalLightmapRes;
116     Объявляет — FString LightmapName = TEXT("Lightmap_") + (ComponentUObject->GetOwner() ? ComponentUObject->GetOwner()->GetActorLabel() : FString());
118     Вызывает LODLightmaps.Add(LightmapContainer.Emplace(LightmapName, FIntPoint(TotalLightMapWidth, TotalLightMapHeight)))
119     Вызывает LODPerInstanceLightmapSize.Add(FIntPoint(LightMapWidth, LightMapHeight))
121   Иначе
123     Вызывает LODLightmaps.Add(LightmapContainer.CreateNullRef())
124     Вызывает LODPerInstanceLightmapSize.Add(FIntPoint(0, 0))
```

<a id="sym-245923"></a>

## GPULightmass::FInstanceGroupRenderState::GetMeshBatchesForGBufferRendering

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/InstancedStaticMesh.cpp, строка 129 · function

```
TArray<FMeshBatch> GPULightmass::FInstanceGroupRenderState::GetMeshBatchesForGBufferRendering(int32 LODIndex,FTileVirtualCoordinates CoordsForCulling)
```

AST · строки 129–225

```
131 Объявляет — TArray<FMeshBatch> MeshBatches;
133 Объявляет — FInstancedStaticMeshVFLooseUniformShaderParameters LooseParameters{};
134 Объявляет — FUniformBufferRHIRef LooseParametersUniformBuffer = CreateUniformBufferImmediate(LooseParameters, EUniformBufferUsage::UniformBuffer_SingleFrame);
137 Объявляет — FStaticMeshLODResources& LODModel = RenderData->LODResources[LODIndex];
138 Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); SectionIndex++)
140   Объявляет — const FStaticMeshSection& Section = LODModel.Sections[SectionIndex];
141   Если (Section.NumTriangles == 0)
143     Переходит к следующей итерации — continue;
146   Объявляет — FMeshBatch MeshBatch;
148   Объявляет — FMeshBatchElement& MeshBatchElement = MeshBatch.Elements[0];
150   Если (CoordsForCulling.MipLevel == -1 || !InstancedRenderData.IsValid())
158     Записывает в MeshBatch.VertexFactory значение &RenderData->LODVertexFactories[LODIndex].VertexFactory
160   Иначе
162     Записывает в MeshBatch.VertexFactory значение &InstancedRenderData->VertexFactories[LODIndex]
165   Записывает в MeshBatchElement.VertexFactoryUserData значение RenderData->LODVertexFactories[LODIndex].VertexFactory.GetUniformBuffer()
166   Записывает в MeshBatchElement.IndexBuffer значение &LODModel.IndexBuffer
167   Записывает в MeshBatchElement.FirstIndex значение Section.FirstIndex
168   Записывает в MeshBatchElement.NumPrimitives значение Section.NumTriangles
169   Записывает в MeshBatchElement.MinVertexIndex значение Section.MinVertexIndex
170   Записывает в MeshBatchElement.MaxVertexIndex значение Section.MaxVertexIndex
171   Записывает в MeshBatchElement.PrimitiveIdMode значение PrimID_DynamicPrimitiveShaderData
172   Записывает в MeshBatchElement.LooseParametersUniformBuffer значение LooseParametersUniformBuffer
174   Записывает в MeshBatchElement.InstancedLODIndex значение LODIndex
175   Записывает в MeshBatch.LODIndex значение LODIndex
176   Записывает в MeshBatch.SegmentIndex значение SectionIndex
177   Записывает в MeshBatch.CastShadow значение bCastShadow && Section.bCastShadow
178   Записывает в MeshBatch.LCI значение LODLightmapRenderStates[LODIndex].IsValid() ? LODLightmapRenderStates[LODIndex].GetUnderlyingAddress_Unsafe() : nullptr
180   Если (ComponentUObject->GetMaterial(Section.MaterialIndex) != nullptr)
182     Записывает в MeshBatch.MaterialRenderProxy значение ComponentUObject->GetMaterial(Section.MaterialIndex)->GetRenderProxy()
184     Если (CoordsForCulling.MipLevel == -1)
187       Записывает в MeshBatchElement.UserIndex значение INDEX_NONE
188       Записывает в MeshBatchElement.NumInstances значение NumInstances
190       Вызывает MeshBatches.Add(MeshBatch)
192     Иначе
194       Если (LODLightmapRenderStates[LODIndex].IsValid())
196         Если ((LODPerInstanceLightmapSize[LODIndex].X >> CoordsForCulling.MipLevel) > 0 && (LODPerInstanceLightmapSize[LODIndex].Y >> CoordsForCulling.MipLevel) > 0)
198           Объявляет — FIntPoint Size = LODLightmapRenderStates[LODIndex]->GetPaddedSizeInTilesAtMipLevel(CoordsForCulling.MipLevel) * GPreviewLightmapVirtualTileSize;
199           Объявляет — FIntPoint Min = (CoordsForCulling.Position * GPreviewLightmapVirtualTileSize - FIntPoint(GPreviewLightmapTileBorderSize, GPreviewLightmapTileBorderSize)).ComponentMax(FIntPoint(0, 0));
200           Объявляет — FIntPoint Max = ((CoordsForCulling.Position + FIntPoint(1, 1)) * GPreviewLightmapVirtualTileSize + FIntPoint(GPreviewLightmapTileBorderSize, GPreviewLightmapTileBorderSize)).ComponentMin(Size);
201           Объявляет — FIntPoint MinInInstanceTile(FMath::DivideAndRoundDown(Min.X, LODPerInstanceLightmapSize[LODIndex].X >> CoordsForCulling.MipLevel), FMath::DivideAndRoundDown(Min.Y, LODPerInstanceLightmapSize[LODIndex].Y >> CoordsForCulling.MipLevel));
202           Объявляет — FIntPoint MaxInInstanceTile(FMath::DivideAndRoundUp(Max.X, LODPerInstanceLightmapSize[LODIndex].X >> CoordsForCulling.MipLevel), FMath::DivideAndRoundUp(Max.Y, LODPerInstanceLightmapSize[LODIndex].Y >> CoordsForCulling.MipLevel));
204           Объявляет — int32 InstancesPerRow = FMath::CeilToInt(FMath::Sqrt(static_cast<float>(NumInstances)));
206           Цикл — for (int32 Y = MinInInstanceTile.Y; Y < MaxInInstanceTile.Y; Y++)
208             Объявляет — int32 MinInstanceIndex = Y * InstancesPerRow + MinInInstanceTile.X;
209             Объявляет — int32 MaxInstanceIndex = Y * InstancesPerRow + MaxInInstanceTile.X;
211             Записывает в MinInstanceIndex значение FMath::Min(MinInstanceIndex, (int32)NumInstances - 1)
213             Записывает в MeshBatchElement.UserIndex значение MinInstanceIndex
214             Записывает в MeshBatchElement.NumInstances значение FMath::Min(MaxInstanceIndex - MinInstanceIndex, NumInstances - MinInstanceIndex)
216             Вызывает MeshBatches.Add(MeshBatch)
224 Возвращает MeshBatches
```

<a id="sym-245924"></a>

## GPULightmass::TGeometryInstanceRenderStateCollection::GetMeshBatchesForGBufferRendering

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/InstancedStaticMesh.cpp, строка 228 · function

```
TArray<FMeshBatch> GPULightmass::TGeometryInstanceRenderStateCollection::GetMeshBatchesForGBufferRendering(const FGeometryInstanceRenderStateRef & GeometryInstanceRef,FTileVirtualCoordinates CoordsForCulling)
```

AST · строки 228–233

```
230 Объявляет — FInstanceGroupRenderState& Instance = ResolveGeometryInstanceRef(GeometryInstanceRef);
232 Возвращает Instance.GetMeshBatchesForGBufferRendering(GeometryInstanceRef.LODIndex, CoordsForCulling)
```

<a id="sym-245925"></a>

## GPULightmass::FInstanceGroupRenderState::GetMeshBatchesForGBufferRendering

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/InstancedStaticMesh.h, строка 24 · prototype

```
TArray<FMeshBatch> GPULightmass::FInstanceGroupRenderState::GetMeshBatchesForGBufferRendering(int32 LODIndex,FTileVirtualCoordinates CoordsForCulling)
```

[Разбор связанной реализации](symbols-0246.md#sym-245923)

<a id="sym-245926"></a>

## GPULightmass::FInstanceGroup::FInstanceGroup

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/InstancedStaticMesh.h, строка 32 · prototype

```
GPULightmass::FInstanceGroup::FInstanceGroup(UInstancedStaticMeshComponent * ComponentUObject)
```

[Разбор связанной реализации](symbols-0246.md#sym-245920)

<a id="sym-245927"></a>

## GPULightmass::FInstanceGroup::GetMeshMapBuildDataForLODIndex

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/InstancedStaticMesh.h, строка 34 · prototype

```
const class FMeshMapBuildData * GPULightmass::FInstanceGroup::GetMeshMapBuildDataForLODIndex(int32 LODIndex)
```

[Разбор связанной реализации](symbols-0246.md#sym-245921)

<a id="sym-245928"></a>

## GPULightmass::FInstanceGroup::AllocateLightmaps

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/InstancedStaticMesh.h, строка 38 · prototype

```
void GPULightmass::FInstanceGroup::AllocateLightmaps(TEntityArray<FLightmap> & LightmapContainer)
```

[Разбор связанной реализации](symbols-0246.md#sym-245922)

<a id="sym-245929"></a>

## GPULightmass::FInstanceGroup::GetComponentUObject

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/InstancedStaticMesh.h, строка 41 · function

```
UPrimitiveComponent * GPULightmass::FInstanceGroup::GetComponentUObject() const
```

AST · строки 41–41

```
41 Возвращает ComponentUObject
```

<a id="sym-245930"></a>

## GetTerrainExpandPatchCount

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Landscape.cpp, строка 9 · function

```
float GetTerrainExpandPatchCount(float LightMapRes,int32 & X,int32 & Y,int32 ComponentSize,int32 LightmapSize,int32 & DesiredSize,uint32 LightingLOD)
```

AST · строки 9–46

```
11 Если (LightMapRes <= 0)
11   Возвращает 0.f
14 Объявляет — int32 PixelPaddingX = GPixelFormats[PF_DXT1].BlockSizeX;
15 Объявляет — int32 PixelPaddingY = GPixelFormats[PF_DXT1].BlockSizeY;
16 Объявляет — int32 PatchExpandCountX = (LightMapRes >= 1.f) ? (PixelPaddingX) / LightMapRes : (PixelPaddingX);
17 Объявляет — int32 PatchExpandCountY = (LightMapRes >= 1.f) ? (PixelPaddingY) / LightMapRes : (PixelPaddingY);
19 Записывает в X значение FMath::Max<int32>(1, PatchExpandCountX >> LightingLOD)
20 Записывает в Y значение FMath::Max<int32>(1, PatchExpandCountY >> LightingLOD)
22 Записывает в DesiredSize значение (LightMapRes >= 1.f) ? FMath::Min<int32>((int32)((ComponentSize + 1) * LightMapRes), 4096) : FMath::Min<int32>((int32)((LightmapSize)*LightMapRes), 4096)
23 Объявляет — int32 CurrentSize = (LightMapRes >= 1.f) ? FMath::Min<int32>((int32)((2 * (X << LightingLOD) + ComponentSize + 1) * LightMapRes), 4096) : FMath::Min<int32>((int32)((2 * (X << LightingLOD) + LightmapSize) * LightMapRes), 4096);
26 Если (CurrentSize > DesiredSize)
29   Объявляет — int32 PriorSize = DesiredSize;
30   Цикл с условием — while (DesiredSize > 0)
32     Записывает в PriorSize значение DesiredSize
33     Записывает в DesiredSize значение DesiredSize & ~(DesiredSize & ~(DesiredSize - 1))
36   Записывает в DesiredSize значение PriorSize << 1
37   Если (CurrentSize * CurrentSize <= ((PriorSize * PriorSize) << 1))
39     Записывает в DesiredSize значение PriorSize
43 Объявляет — int32 DestSize = (float)DesiredSize / CurrentSize * (ComponentSize * LightMapRes);
44 Объявляет — float LightMapRatio = (float)DestSize / (ComponentSize * LightMapRes) * CurrentSize / DesiredSize;
45 Возвращает LightMapRatio
```

<a id="sym-245931"></a>

## GPULightmass::FLandscape::FLandscape

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Landscape.cpp, строка 51 · function

```
GPULightmass::FLandscape::FLandscape(ULandscapeComponent * ComponentUObject)
```

AST · строки 51–55

```
52 Инициализирует — : ComponentUObject(ComponentUObject)
53 Пустое тело функции.
```

<a id="sym-245932"></a>

## GPULightmass::FLandscape::GetMeshMapBuildDataForLODIndex

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Landscape.cpp, строка 57 · function

```
const FMeshMapBuildData * GPULightmass::FLandscape::GetMeshMapBuildDataForLODIndex(int32 LODIndex)
```

AST · строки 57–60

```
59 Возвращает LODLightmaps[0].IsValid() ? LODLightmaps[0]->MeshMapBuildData.Get() : nullptr
```

<a id="sym-245933"></a>

## GPULightmass::FLandscape::AllocateLightmaps

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Landscape.cpp, строка 62 · function

```
void GPULightmass::FLandscape::AllocateLightmaps(TEntityArray<FLightmap> & LightmapContainer)
```

AST · строки 62–80

```
64 Объявляет — const float LightMapRes = ComponentUObject->StaticLightingResolution > 0.f ? ComponentUObject->StaticLightingResolution : ComponentUObject->GetLandscapeProxy()->StaticLightingResolution;
65 Объявляет — const int32 LightingLOD = ComponentUObject->GetLandscapeProxy()->StaticLightingLOD;
67 Объявляет — int32 PatchExpandCountX = 0;
68 Объявляет — int32 PatchExpandCountY = 0;
69 Объявляет — int32 DesiredSize = 1;
70 Объявляет — const float LightMapRatio = GetTerrainExpandPatchCount(LightMapRes, PatchExpandCountX, PatchExpandCountY, ComponentUObject->ComponentSizeQuads, (ComponentUObject->NumSubsections * (ComponentUObject->SubsectionSizeQuads + 1)), DesiredSize, LightingLOD);
72 Объявляет — int32 SizeX = DesiredSize;
73 Объявляет — int32 SizeY = DesiredSize;
75 Если (SizeX > 0 && SizeY > 0)
77   Объявляет — FString LightmapName = TEXT("Lightmap_") + (ComponentUObject->GetOwner() ? ComponentUObject->GetOwner()->GetActorLabel() : FString());
78   Вызывает LODLightmaps.Add(LightmapContainer.Emplace(LightmapName, FIntPoint(SizeX, SizeY)))
```

<a id="sym-245934"></a>

## GPULightmass::FLandscapeRenderState::GetMeshBatchesForGBufferRendering

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Landscape.cpp, строка 82 · function

```
TArray<FMeshBatch> GPULightmass::FLandscapeRenderState::GetMeshBatchesForGBufferRendering(int32 InLODIndex)
```

AST · строки 82–124

```
85 Объявляет — int32 LODIndex = 0;
87 Объявляет — TArray<FMeshBatch> MeshBatches;
89 Объявляет — FMeshBatch MeshBatch;
91 Записывает в MeshBatch.VertexFactory значение SharedBuffers->FixedGridVertexFactory
92 Записывает в MeshBatch.MaterialRenderProxy значение MaterialInterface->GetRenderProxy()
94 Записывает в MeshBatch.LCI значение LODLightmapRenderStates[LODIndex].IsValid() ? LODLightmapRenderStates[LODIndex].GetUnderlyingAddress_Unsafe() : nullptr
95 Записывает в MeshBatch.CastShadow значение true
96 Записывает в MeshBatch.bUseForDepthPass значение true
97 Записывает в MeshBatch.bUseAsOccluder значение true
98 Записывает в MeshBatch.bUseForMaterial значение true
99 Записывает в MeshBatch.Type значение PT_TriangleList
100 Записывает в MeshBatch.DepthPriorityGroup значение SDPG_World
101 Записывает в MeshBatch.LODIndex значение LODIndex
102 Записывает в MeshBatch.bDitheredLODTransition значение false
103 Записывает в MeshBatch.SegmentIndex значение 0
106 Объявляет — FMeshBatchElement& BatchElement = MeshBatch.Elements[0];
108 Записывает в BatchElementParams.LandscapeUniformShaderParametersResource значение LandscapeUniformShaderParameters.Get()
109 Записывает в BatchElementParams.FixedGridUniformShaderParameters значение &LandscapeFixedGridUniformShaderParameters
110 Записывает в BatchElementParams.SceneProxy значение nullptr
111 Записывает в BatchElementParams.CurrentLOD значение LODIndex
113 Записывает в BatchElement.UserData значение &BatchElementParams
114 Записывает в BatchElement.IndexBuffer значение SharedBuffers->IndexBuffers[LODIndex]
115 Записывает в BatchElement.NumPrimitives значение FMath::Square((SubsectionSizeVerts >> LODIndex) - 1) * FMath::Square(NumSubsections) * 2
116 Записывает в BatchElement.FirstIndex значение 0
117 Записывает в BatchElement.MinVertexIndex значение SharedBuffers->IndexRanges[LODIndex].MinIndexFull
118 Записывает в BatchElement.MaxVertexIndex значение SharedBuffers->IndexRanges[LODIndex].MaxIndexFull
119 Записывает в BatchElement.PrimitiveIdMode значение PrimID_DynamicPrimitiveShaderData
121 Вызывает MeshBatches.Add(MeshBatch)
123 Возвращает MeshBatches
```

<a id="sym-245935"></a>

## GPULightmass::TGeometryInstanceRenderStateCollection::GetMeshBatchesForGBufferRendering

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Landscape.cpp, строка 127 · function

```
TArray<FMeshBatch> GPULightmass::TGeometryInstanceRenderStateCollection::GetMeshBatchesForGBufferRendering(const FGeometryInstanceRenderStateRef & GeometryInstanceRef,FTileVirtualCoordinates CoordsForCulling)
```

AST · строки 127–132

```
129 Объявляет — FLandscapeRenderState& Instance = ResolveGeometryInstanceRef(GeometryInstanceRef);
131 Возвращает Instance.GetMeshBatchesForGBufferRendering(GeometryInstanceRef.LODIndex)
```

<a id="sym-245936"></a>

## GPULightmass::FLandscapeRenderState::FLandscapeSectionRayTracingState::FLandscapeSectionRayTracingState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Landscape.h, строка 47 · function

```
GPULightmass::FLandscapeRenderState::FLandscapeSectionRayTracingState::FLandscapeSectionRayTracingState()
```

AST · строки 47–47

```
47 Инициализирует — : CurrentLOD(-1)
47 Пустое тело функции.
```

<a id="sym-245937"></a>

## GPULightmass::FLandscapeRenderState::GetMeshBatchesForGBufferRendering

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Landscape.h, строка 64 · prototype

```
TArray<FMeshBatch> GPULightmass::FLandscapeRenderState::GetMeshBatchesForGBufferRendering(int32 LODIndex)
```

[Разбор связанной реализации](symbols-0246.md#sym-245934)

<a id="sym-245938"></a>

## GPULightmass::FLandscape::FLandscape

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Landscape.h, строка 72 · prototype

```
GPULightmass::FLandscape::FLandscape(ULandscapeComponent * ComponentUObject)
```

[Разбор связанной реализации](symbols-0246.md#sym-245931)

<a id="sym-245939"></a>

## GPULightmass::FLandscape::GetMeshMapBuildDataForLODIndex

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Landscape.h, строка 74 · prototype

```
const class FMeshMapBuildData * GPULightmass::FLandscape::GetMeshMapBuildDataForLODIndex(int32 LODIndex)
```

[Разбор связанной реализации](symbols-0246.md#sym-245932)

<a id="sym-245940"></a>

## GPULightmass::FLandscape::AllocateLightmaps

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Landscape.h, строка 76 · prototype

```
void GPULightmass::FLandscape::AllocateLightmaps(TEntityArray<FLightmap> & LightmapContainer)
```

[Разбор связанной реализации](symbols-0246.md#sym-245933)

<a id="sym-245941"></a>

## GPULightmass::FLandscape::GetComponentUObject

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Landscape.h, строка 79 · function

```
UPrimitiveComponent * GPULightmass::FLandscape::GetComponentUObject() const
```

AST · строки 79–79

```
79 Возвращает ComponentUObject
```

<a id="sym-245942"></a>

## PrepareSkyTexture_Internal

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 18 · prototype

```
void PrepareSkyTexture_Internal(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FReflectionUniformParameters & Parameters,uint32 Size,FLinearColor SkyColor,bool UseMISCompensation,FRDGTextureRef & SkylightTexture,FRDGTextureRef & SkylightPdf,float & SkylightInvResolution,int32 & SkylightMipCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-245943"></a>

## GPULightmass::FLightBuildInfoRef::RemoveFromAray

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 36 · function

```
void GPULightmass::FLightBuildInfoRef::RemoveFromAray()
```

AST · строки 36–41

```
38 Вызывает LightArray.Remove(*this)
40 Вызывает check(!IsValid())
```

<a id="sym-245944"></a>

## GPULightmass::FLightBuildInfoRef::Resolve

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 43 · function

```
FLocalLightBuildInfo & GPULightmass::FLightBuildInfoRef::Resolve()
```

Возвращает результат LightArray.ResolveAsLocalLightBuildInfo с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 43–46

```
45 Возвращает LightArray.ResolveAsLocalLightBuildInfo(*this)
```

<a id="sym-245945"></a>

## GPULightmass::FLightRenderStateRef::Resolve

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 48 · function

```
FLocalLightRenderState & GPULightmass::FLightRenderStateRef::Resolve()
```

Возвращает результат LightRenderStateArray.ResolveAsLocalLightRenderState с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 48–51

```
50 Возвращает LightRenderStateArray.ResolveAsLocalLightRenderState(*this)
```

<a id="sym-245946"></a>

## GPULightmass::FLocalLightBuildInfo::FLocalLightBuildInfo

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 53 · function

```
GPULightmass::FLocalLightBuildInfo::FLocalLightBuildInfo(ULightComponent * LightComponent)
```

AST · строки 53–60

```
55 Записывает в bStationary значение LightComponent->Mobility == EComponentMobility::Stationary
56 Записывает в bCastShadow значение LightComponent->CastShadows && LightComponent->CastStaticShadows
57 Записывает в ShadowMapChannel значение LightComponent->PreviewShadowMapChannel
58 Записывает в LightComponentMapBuildData значение MakeShared<FLightComponentMapBuildData>()
59 Записывает в LightComponentMapBuildData->ShadowMapChannel значение ShadowMapChannel
```

<a id="sym-245947"></a>

## GPULightmass::FLocalLightRenderState::FLocalLightRenderState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 62 · function

```
GPULightmass::FLocalLightRenderState::FLocalLightRenderState(ULightComponent * LightComponent)
```

AST · строки 62–68

```
64 Записывает в bStationary значение LightComponent->Mobility == EComponentMobility::Stationary
65 Записывает в bCastShadow значение LightComponent->CastShadows && LightComponent->CastStaticShadows
66 Записывает в ShadowMapChannel значение LightComponent->PreviewShadowMapChannel
67 Записывает в IESTexture значение LightComponent->IESTexture ? LightComponent->IESTexture.Get() : nullptr
```

<a id="sym-245948"></a>

## GPULightmass::FLocalLightRenderState::RenderThreadInit

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 70 · function

```
void GPULightmass::FLocalLightRenderState::RenderThreadInit()
```

AST · строки 70–76

```
72 Если (IESTexture)
74   Записывает в IESAtlasId значение IESAtlas::AddTexture(IESTexture)
```

<a id="sym-245949"></a>

## GPULightmass::FLocalLightRenderState::GetIESAtlasIndex

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 78 · function

```
float GPULightmass::FLocalLightRenderState::GetIESAtlasIndex() const
```

AST · строки 78–85

```
80 Если (IESAtlasId != INDEX_NONE)
82   Возвращает IESAtlas::GetAtlasSlot(IESAtlasId)
84 Возвращает float(INDEX_NONE)
```

<a id="sym-245950"></a>

## GPULightmass::FLocalLightRenderState::RenderThreadFinalize

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 87 · function

```
void GPULightmass::FLocalLightRenderState::RenderThreadFinalize()
```

AST · строки 87–93

```
89 Если (IESTexture)
91   Вызывает IESAtlas::RemoveTexture(IESAtlasId)
```

<a id="sym-245951"></a>

## GPULightmass::FDirectionalLightBuildInfo::FDirectionalLightBuildInfo

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 95 · function

```
GPULightmass::FDirectionalLightBuildInfo::FDirectionalLightBuildInfo(UDirectionalLightComponent * DirectionalLightComponent)
```

AST · строки 95–99

```
96 Инициализирует — : FLocalLightBuildInfo(DirectionalLightComponent)
98 Записывает в ComponentUObject значение DirectionalLightComponent
```

<a id="sym-245952"></a>

## GPULightmass::FDirectionalLightRenderState::FDirectionalLightRenderState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 101 · function

```
GPULightmass::FDirectionalLightRenderState::FDirectionalLightRenderState(UDirectionalLightComponent * DirectionalLightComponent)
```

AST · строки 101–123

```
102 Инициализирует — : FLocalLightRenderState(DirectionalLightComponent)
104 Записывает в Color значение DirectionalLightComponent->GetColoredLightBrightness()
106 Если (DirectionalLightComponent->IsUsedAsAtmosphereSunLight())
108   Перебор — for (USkyAtmosphereComponent* SkyAtmosphere : TObjectRange<USkyAtmosphereComponent>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage))
110     Если (SkyAtmosphere->GetWorld() == DirectionalLightComponent->GetWorld())
112       Объявляет — FAtmosphereSetup AtmosphereSetup(*SkyAtmosphere);
113       Объявляет — FLinearColor SunLightAtmosphereTransmittance = AtmosphereSetup.GetTransmittanceAtGroundLevel(-DirectionalLightComponent->GetDirection());
114       Обновляет Color операцией *= с SunLightAtmosphereTransmittance
115       Выходит из ближайшего цикла или switch — break;
120 Записывает в Direction значение DirectionalLightComponent->GetDirection()
121 Записывает в LightSourceAngle значение DirectionalLightComponent->LightSourceAngle
122 Записывает в LightSourceSoftAngle значение DirectionalLightComponent->LightSourceSoftAngle
```

<a id="sym-245953"></a>

## GPULightmass::FPointLightBuildInfo::FPointLightBuildInfo

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 125 · function

```
GPULightmass::FPointLightBuildInfo::FPointLightBuildInfo(UPointLightComponent * PointLightComponent)
```

AST · строки 125–131

```
126 Инициализирует — : FLocalLightBuildInfo(PointLightComponent)
128 Записывает в ComponentUObject значение PointLightComponent
129 Записывает в Position значение PointLightComponent->GetLightPosition()
130 Записывает в AttenuationRadius значение PointLightComponent->AttenuationRadius
```

<a id="sym-245954"></a>

## GPULightmass::FPointLightBuildInfo::AffectsBounds

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 133 · function

```
bool GPULightmass::FPointLightBuildInfo::AffectsBounds(const FBoxSphereBounds & InBounds) const
```

AST · строки 133–136

```
135 Возвращает (InBounds.Origin - Position).SizeSquared() <= FMath::Square(AttenuationRadius + InBounds.SphereRadius)
```

<a id="sym-245955"></a>

## GPULightmass::FPointLightRenderState::FPointLightRenderState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 138 · function

```
GPULightmass::FPointLightRenderState::FPointLightRenderState(UPointLightComponent * PointLightComponent)
```

AST · строки 138–155

```
139 Инициализирует — : FLocalLightRenderState(PointLightComponent)
141 Записывает в Color значение PointLightComponent->GetColoredLightBrightness()
142 Записывает в Position значение PointLightComponent->GetLightPosition()
143 Записывает в Direction значение PointLightComponent->GetDirection()
145 Объявляет — FMatrix LightToWorld = PointLightComponent->GetComponentTransform().ToMatrixNoScale();
146 Записывает в Tangent значение FVector(LightToWorld.M[2][0], LightToWorld.M[2][1], LightToWorld.M[2][2])
148 Записывает в AttenuationRadius значение PointLightComponent->AttenuationRadius
149 Записывает в SourceRadius значение PointLightComponent->SourceRadius
150 Записывает в SourceSoftRadius значение PointLightComponent->SoftSourceRadius
151 Записывает в SourceLength значение PointLightComponent->SourceLength
152 Записывает в ShadowMapChannel значение PointLightComponent->PreviewShadowMapChannel
153 Записывает в FalloffExponent значение PointLightComponent->LightFalloffExponent
154 Записывает в IsInverseSquared значение PointLightComponent->bUseInverseSquaredFalloff
```

<a id="sym-245956"></a>

## GPULightmass::FSpotLightBuildInfo::FSpotLightBuildInfo

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 157 · function

```
GPULightmass::FSpotLightBuildInfo::FSpotLightBuildInfo(USpotLightComponent * SpotLightComponent)
```

AST · строки 157–168

```
158 Инициализирует — : FLocalLightBuildInfo(SpotLightComponent)
160 Записывает в ComponentUObject значение SpotLightComponent
161 Записывает в Position значение SpotLightComponent->GetLightPosition()
162 Записывает в Direction значение SpotLightComponent->GetDirection()
163 Записывает в AttenuationRadius значение SpotLightComponent->AttenuationRadius
165 Объявляет — const FVector2f ClampedConeAngles = SpotLightComponent->GetClampedConeAngles();
166 Записывает в InnerConeAngle значение ClampedConeAngles.X
167 Записывает в OuterConeAngle значение ClampedConeAngles.Y
```

<a id="sym-245957"></a>

## GPULightmass::FSpotLightBuildInfo::AffectsBounds

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 170 · function

```
bool GPULightmass::FSpotLightBuildInfo::AffectsBounds(const FBoxSphereBounds & InBounds) const
```

AST · строки 170–194

```
172 Если ((InBounds.Origin - Position).SizeSquared() <= FMath::Square(AttenuationRadius + InBounds.SphereRadius))
174   Объявляет — float Sin = FMath::Sin(OuterConeAngle);
175   Объявляет — float Cos = FMath::Cos(OuterConeAngle);
177   Объявляет — FVector U = Position - (InBounds.SphereRadius / Sin) * Direction;
178   Объявляет — FVector D = InBounds.Origin - U;
179   Объявляет — float dsqr = D | D;
180   Объявляет — float E = Direction | D;
181   Если (E > 0.0f && E * E >= dsqr * FMath::Square(Cos))
183     Записывает в D значение InBounds.Origin - Position
184     Записывает в dsqr значение D | D
185     Записывает в E значение -(Direction | D)
186     Если (E > 0.0f && E * E >= dsqr * FMath::Square(Sin))
187       Возвращает dsqr <= FMath::Square(InBounds.SphereRadius)
188     Иначе
189       Возвращает true
193 Возвращает false
```

<a id="sym-245958"></a>

## GPULightmass::FSpotLightRenderState::FSpotLightRenderState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 196 · function

```
GPULightmass::FSpotLightRenderState::FSpotLightRenderState(USpotLightComponent * SpotLightComponent)
```

AST · строки 196–220

```
197 Инициализирует — : FLocalLightRenderState(SpotLightComponent)
199 Записывает в Color значение SpotLightComponent->GetColoredLightBrightness()
200 Записывает в Position значение SpotLightComponent->GetLightPosition()
201 Записывает в Direction значение SpotLightComponent->GetDirection()
203 Объявляет — const FVector2f ClampedConeAngles = SpotLightComponent->GetClampedConeAngles();
204 Объявляет — const float CosOuterCone = FMath::Cos(ClampedConeAngles.Y);
205 Объявляет — const float CosInnerCone = FMath::Cos(ClampedConeAngles.X);
206 Объявляет — const float InvCosConeDifference = 1.0f / (CosInnerCone - CosOuterCone);
207 Записывает в SpotAngles значение FVector2D(CosOuterCone, InvCosConeDifference)
210 Объявляет — FMatrix LightToWorld = SpotLightComponent->GetComponentTransform().ToMatrixNoScale();
211 Записывает в Tangent значение FVector(LightToWorld.M[2][0], LightToWorld.M[2][1], LightToWorld.M[2][2])
213 Записывает в AttenuationRadius значение SpotLightComponent->AttenuationRadius
214 Записывает в SourceRadius значение SpotLightComponent->SourceRadius
215 Записывает в SourceSoftRadius значение SpotLightComponent->SoftSourceRadius
216 Записывает в SourceLength значение SpotLightComponent->SourceLength
217 Записывает в ShadowMapChannel значение SpotLightComponent->PreviewShadowMapChannel
218 Записывает в FalloffExponent значение SpotLightComponent->LightFalloffExponent
219 Записывает в IsInverseSquared значение SpotLightComponent->bUseInverseSquaredFalloff
```

<a id="sym-245959"></a>

## GPULightmass::FRectLightBuildInfo::FRectLightBuildInfo

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 222 · function

```
GPULightmass::FRectLightBuildInfo::FRectLightBuildInfo(URectLightComponent * RectLightComponent)
```

AST · строки 222–228

```
223 Инициализирует — : FLocalLightBuildInfo(RectLightComponent)
225 Записывает в ComponentUObject значение RectLightComponent
226 Записывает в Position значение RectLightComponent->GetLightPosition()
227 Записывает в AttenuationRadius значение RectLightComponent->AttenuationRadius
```

<a id="sym-245960"></a>

## GPULightmass::FRectLightBuildInfo::AffectsBounds

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 230 · function

```
bool GPULightmass::FRectLightBuildInfo::AffectsBounds(const FBoxSphereBounds & InBounds) const
```

AST · строки 230–233

```
232 Возвращает (InBounds.Origin - Position).SizeSquared() <= FMath::Square(AttenuationRadius + InBounds.SphereRadius)
```

<a id="sym-245961"></a>

## GPULightmass::FRectLightRenderState::FRectLightRenderState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 235 · function

```
GPULightmass::FRectLightRenderState::FRectLightRenderState(URectLightComponent * RectLightComponent)
```

AST · строки 235–252

```
236 Инициализирует — : FLocalLightRenderState(RectLightComponent)
238 Записывает в Color значение RectLightComponent->GetColoredLightBrightness()
239 Записывает в Position значение RectLightComponent->GetLightPosition()
240 Записывает в Direction значение RectLightComponent->GetDirection()
242 Объявляет — FMatrix LightToWorld = RectLightComponent->GetComponentTransform().ToMatrixNoScale();
243 Записывает в Tangent значение FVector(LightToWorld.M[2][0], LightToWorld.M[2][1], LightToWorld.M[2][2])
245 Записывает в SourceWidth значение RectLightComponent->SourceWidth
246 Записывает в SourceHeight значение RectLightComponent->SourceHeight
247 Записывает в BarnDoorAngle значение FMath::Clamp(RectLightComponent->BarnDoorAngle, 0.f, GetRectLightBarnDoorMaxAngle())
248 Записывает в BarnDoorLength значение FMath::Max(0.1f, RectLightComponent->BarnDoorLength)
249 Записывает в AttenuationRadius значение RectLightComponent->AttenuationRadius
250 Записывает в ShadowMapChannel значение RectLightComponent->PreviewShadowMapChannel
251 Записывает в SourceTexture значение RectLightComponent->SourceTexture
```

<a id="sym-245962"></a>

## GPULightmass::FRectLightRenderState::RenderThreadInit

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 254 · function

```
void GPULightmass::FRectLightRenderState::RenderThreadInit()
```

AST · строки 254–263

```
256 Вызывает FLocalLightRenderState::RenderThreadInit()
257 Записывает в RectAtlasId значение RectLightAtlas::AddTexture(SourceTexture)
259 Объявляет — const RectLightAtlas::FAtlasSlotDesc Slot = RectLightAtlas::GetAtlasSlot(RectAtlasId);
260 Записывает в RectLightAtlasUVOffset значение Slot.UVOffset
261 Записывает в RectLightAtlasUVScale значение Slot.UVScale
262 Записывает в RectLightAtlasMaxLevel значение Slot.MaxMipLevel
```

<a id="sym-245963"></a>

## GPULightmass::FRectLightRenderState::RenderThreadFinalize

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 265 · function

```
void GPULightmass::FRectLightRenderState::RenderThreadFinalize()
```

AST · строки 265–270

```
267 Вызывает FLocalLightRenderState::RenderThreadFinalize()
268 Вызывает RectLightAtlas::RemoveTexture(RectAtlasId)
269 Записывает в RectAtlasId значение INDEX_NONE
```

<a id="sym-245964"></a>

## GPULightmass::FDirectionalLightRenderState::GetLightShaderParameters

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 272 · function

```
FLightRenderParameters GPULightmass::FDirectionalLightRenderState::GetLightShaderParameters() const
```

AST · строки 272–297

```
274 Объявляет — FLightRenderParameters LightParameters;
276 Записывает в LightParameters.WorldPosition значение FVector::ZeroVector
277 Записывает в LightParameters.InvRadius значение 0.0f
280 Записывает в LightParameters.Color значение Color
281 Записывает в LightParameters.FalloffExponent значение 0.0f
283 Записывает в LightParameters.Direction значение (FVector3f)-Direction
284 Записывает в LightParameters.Tangent значение (FVector3f)-Direction
286 Записывает в LightParameters.SpotAngles значение FVector2f(0, 0)
287 Записывает в LightParameters.SpecularScale значение 0
288 Записывает в LightParameters.DiffuseScale значение 0
289 Записывает в LightParameters.SourceRadius значение FMath::Sin(0.5f * FMath::DegreesToRadians(LightSourceAngle))
290 Записывает в LightParameters.SoftSourceRadius значение 0
291 Записывает в LightParameters.SourceLength значение 0.0f
292 Записывает в LightParameters.RectLightAtlasUVOffset значение FVector2f::ZeroVector
293 Записывает в LightParameters.RectLightAtlasUVScale значение FVector2f::ZeroVector
294 Записывает в LightParameters.RectLightAtlasMaxLevel значение FLightRenderParameters::GetRectLightAtlasInvalidMIPLevel()
296 Возвращает LightParameters
```

<a id="sym-245965"></a>

## GPULightmass::FPointLightRenderState::GetLightShaderParameters

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 299 · function

```
FLightRenderParameters GPULightmass::FPointLightRenderState::GetLightShaderParameters() const
```

AST · строки 299–313

```
301 Объявляет — FLightRenderParameters LightParameters;
303 Записывает в LightParameters.WorldPosition значение Position
304 Записывает в LightParameters.Direction значение (FVector3f)-Direction
305 Записывает в LightParameters.Tangent значение (FVector3f)Tangent
306 Записывает в LightParameters.InvRadius значение 1.0f / AttenuationRadius
307 Записывает в LightParameters.Color значение Color
308 Записывает в LightParameters.SourceRadius значение SourceRadius
309 Записывает в LightParameters.RectLightAtlasUVOffset значение FVector2f::ZeroVector
310 Записывает в LightParameters.RectLightAtlasUVScale значение FVector2f::ZeroVector
311 Записывает в LightParameters.RectLightAtlasMaxLevel значение FLightRenderParameters::GetRectLightAtlasInvalidMIPLevel()
312 Возвращает LightParameters
```

<a id="sym-245966"></a>

## GPULightmass::FSpotLightRenderState::GetLightShaderParameters

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 315 · function

```
FLightRenderParameters GPULightmass::FSpotLightRenderState::GetLightShaderParameters() const
```

AST · строки 315–331

```
317 Объявляет — FLightRenderParameters LightParameters;
319 Записывает в LightParameters.WorldPosition значение Position
320 Записывает в LightParameters.Direction значение (FVector3f)-Direction
321 Записывает в LightParameters.Tangent значение (FVector3f)Tangent
322 Записывает в LightParameters.SpotAngles значение FVector2f(SpotAngles)
323 Записывает в LightParameters.InvRadius значение 1.0f / AttenuationRadius
324 Записывает в LightParameters.Color значение Color
325 Записывает в LightParameters.SourceRadius значение SourceRadius
326 Записывает в LightParameters.RectLightAtlasUVOffset значение FVector2f::ZeroVector
327 Записывает в LightParameters.RectLightAtlasUVScale значение FVector2f::ZeroVector
328 Записывает в LightParameters.RectLightAtlasMaxLevel значение FLightRenderParameters::GetRectLightAtlasInvalidMIPLevel()
330 Возвращает LightParameters
```

<a id="sym-245967"></a>

## GPULightmass::FRectLightRenderState::GetLightShaderParameters

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 333 · function

```
FLightRenderParameters GPULightmass::FRectLightRenderState::GetLightShaderParameters() const
```

AST · строки 333–352

```
335 Объявляет — FLightRenderParameters LightParameters;
337 Записывает в LightParameters.WorldPosition значение Position
338 Записывает в LightParameters.Direction значение (FVector3f)-Direction
339 Записывает в LightParameters.Tangent значение (FVector3f)Tangent
340 Записывает в LightParameters.InvRadius значение 1.0f / AttenuationRadius
342 Объявляет — FLinearColor LightColor = Color;
343 Обновляет LightColor операцией /= с 0.5f * SourceWidth * SourceHeight
344 Записывает в LightParameters.Color значение LightColor
346 Записывает в LightParameters.SourceRadius значение SourceWidth * 0.5f
347 Записывает в LightParameters.SourceLength значение SourceHeight * 0.5f
348 Записывает в LightParameters.RectLightBarnCosAngle значение FMath::Cos(FMath::DegreesToRadians(BarnDoorAngle))
349 Записывает в LightParameters.RectLightBarnLength значение BarnDoorLength
351 Возвращает LightParameters
```

<a id="sym-245968"></a>

## GPULightmass::FSkyLightRenderState::PrepareSkyTexture

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 354 · function

```
void GPULightmass::FSkyLightRenderState::PrepareSkyTexture(FRHICommandListImmediate & RHICmdList,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 354–392

```
356 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
358 Объявляет — FRDGTextureRef SkylightTexture;
359 Объявляет — FRDGTextureRef SkylightPdf;
361 Объявляет — FReflectionUniformParameters Parameters;
362 Записывает в Parameters.SkyLightCubemap значение RegisterExternalTexture(GraphBuilder, ProcessedTexture, TEXT("SkyLightTexture"))
363 Записывает в Parameters.SkyLightCubemapSampler значение ProcessedTextureSampler
364 Записывает в Parameters.SkyLightBlendDestinationCubemap значение ProcessedTexture
365 Записывает в Parameters.SkyLightBlendDestinationCubemapSampler значение ProcessedTextureSampler
366 Записывает в Parameters.SkyLightParameters значение FVector4f(1, 1, 0, 0)
368 Объявляет — FLinearColor SkyColor = Color;
370 Объявляет — uint32 Size = FMath::RoundUpToPowerOfTwo(2 * TextureDimensions.X);
372 Объявляет — const bool UseMISCompensation = true;
374 Вызывает PrepareSkyTexture_Internal( GraphBuilder, FeatureLevel, Parameters, Size, SkyColor, UseMISCompensation, // Out SkylightTexture, SkylightPdf, SkylightInvResolution, SkylightMipCount )
388 Вызывает GraphBuilder.QueueTextureExtraction(SkylightTexture, &PathTracingSkylightTexture)
389 Вызывает GraphBuilder.QueueTextureExtraction(SkylightPdf, &PathTracingSkylightPdf)
391 Вызывает GraphBuilder.Execute()
```

<a id="sym-245969"></a>

## GPULightmass::FDirectionalLightRenderState::RenderStaticShadowDepthMap

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 394 · function

```
void GPULightmass::FDirectionalLightRenderState::RenderStaticShadowDepthMap(FRHICommandListImmediate & RHICmdList,FSceneRenderState & Scene)
```

AST · строки 394–493

```
396 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
397 Объявляет — FSceneUniformBuffer SceneUniforms;
399 Если (!Scene.SetupRayTracingScene(GraphBuilder, SceneUniforms))
401   Завершает вызов без значения
404 Объявляет — FVector XAxis, YAxis;
405 Вызывает Direction.FindBestAxisVectors(XAxis, YAxis)
407 Объявляет — FMatrix WorldToLight = FBasisVectorMatrix(XAxis, YAxis, Direction, FVector4(0, 0, 0));
409 Объявляет — const FBox LightSpaceImportanceBounds = Scene.CombinedImportanceVolume.TransformBy(WorldToLight);
411 Объявляет — const float ClampedResolutionScale = 1.0f;
412 Объявляет — const float StaticShadowDepthMapTransitionSampleDistanceX = 10;
413 Объявляет — const float StaticShadowDepthMapTransitionSampleDistanceY = 10;
415 Объявляет — int32 ShadowMapSizeX = FMath::TruncToInt(FMath::Max(LightSpaceImportanceBounds.GetExtent().X * 2.0f * ClampedResolutionScale / StaticShadowDepthMapTransitionSampleDistanceX, 4.0f));
416 Объявляет — int32 ShadowMapSizeY = FMath::TruncToInt(FMath::Max(LightSpaceImportanceBounds.GetExtent().Y * 2.0f * ClampedResolutionScale / StaticShadowDepthMapTransitionSampleDistanceY, 4.0f));
418 Объявляет — const uint64 StaticShadowDepthMapMaxSamples = 16777216;
421 Если ((uint64)ShadowMapSizeX * (uint64)ShadowMapSizeY > StaticShadowDepthMapMaxSamples)
423   Объявляет — const float AspectRatio = ShadowMapSizeX / (float)ShadowMapSizeY;
424   Записывает в ShadowMapSizeY значение FMath::TruncToInt(FMath::Sqrt(StaticShadowDepthMapMaxSamples / AspectRatio))
425   Записывает в ShadowMapSizeX значение FMath::TruncToInt(StaticShadowDepthMapMaxSamples / (float)ShadowMapSizeY)
428 Объявляет — FRDGTextureRef DepthMapTexture = GraphBuilder.CreateTexture( FRDGTextureDesc::Create2D( FIntPoint{ShadowMapSizeX, ShadowMapSizeY}, PF_R16F, FClearValueBinding::DepthFar, ETextureCreateFlags::ShaderResource | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::UAV ), TEXT("GPULMStaticShadowDepthMap"));
436 Объявляет — FStaticShadowDepthMapTracingRGS::FParameters* PassParameters = GraphBuilder.AllocParameters<FStaticShadowDepthMapTracingRGS::FParameters>();
437 Записывает в PassParameters->ViewUniformBuffer значение Scene.ReferenceView->ViewUniformBuffer
438 Записывает в PassParameters->TLAS значение Scene.RayTracingSceneSRV
439 Записывает в PassParameters->ShadowMapSize значение FIntPoint{ShadowMapSizeX, ShadowMapSizeY}
440 Записывает в PassParameters->StaticShadowDepthMapSuperSampleFactor значение 1
441 Записывает в PassParameters->LightSpaceImportanceBoundsMin значение FVector3f(LightSpaceImportanceBounds.Min)
442 Записывает в PassParameters->LightSpaceImportanceBoundsMax значение FVector3f(LightSpaceImportanceBounds.Max)
443 Записывает в PassParameters->LightToWorld значение FMatrix44f(WorldToLight.InverseFast())
444 Записывает в PassParameters->MaxPossibleDistance значение LightSpaceImportanceBounds.Max.Z - LightSpaceImportanceBounds.Min.Z
445 Записывает в PassParameters->DepthMapTexture значение GraphBuilder.CreateUAV(DepthMapTexture)
447 Объявляет — FStaticShadowDepthMapTracingRGS::FPermutationDomain PermutationVector;
448 Вызывает PermutationVector.Set<FStaticShadowDepthMapTracingRGS::FLightType>(0)
449 Объявляет — auto RayGenShader = GetGlobalShaderMap(GMaxRHIFeatureLevel)->GetShader<FStaticShadowDepthMapTracingRGS>(PermutationVector);
450 Вызывает ClearUnusedGraphResources(RayGenShader, PassParameters)
452 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("StaticShadowDepthMapTracing"), PassParameters, ERDGPassFlags::Compute, [PassParameters, RayGenShader, RayTracingPipelineState = Scene.RayTracingPipelineState, SBT = Scene.SBT](FRHICommandList& RHICmdList) { FRHIBatchedShaderParameters& GlobalResources = RHICmdList.GetScratchShaderParameters(); SetShaderParameters(GlobalResources, RayGenShader, *PassParameters); RHICmdList.RayTraceDispatch(RayTracingPipelineState, RayGenShader.GetRayTracingShader(), SBT, GlobalResources, PassParameters->ShadowMapSize.X, PassParameters->ShadowMapSize.Y); } )
465 Объявляет — FRHIGPUTextureReadback DepthMapTextureReadback(TEXT("GPULMStaticShadowDepthMapReadback"));
467 Вызывает AddEnqueueCopyPass(GraphBuilder, &DepthMapTextureReadback, DepthMapTexture)
469 Вызывает GraphBuilder.Execute()
471 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
473 Вызывает check(DepthMapTextureReadback.IsReady())
475 Объявляет — int32 RowPitchInPixels;
476 Объявляет — FFloat16* LockedData = (FFloat16*)DepthMapTextureReadback.Lock(RowPitchInPixels);
477 Вызывает LightComponentMapBuildData->DepthMap.Empty()
478 Вызывает LightComponentMapBuildData->DepthMap.DepthSamples.AddZeroed(ShadowMapSizeX * ShadowMapSizeY)
479 Цикл — for (int32 Y = 0; Y < ShadowMapSizeY; Y++)
481   Цикл — for (int32 X = 0; X < ShadowMapSizeX; X++)
483     Записывает в LightComponentMapBuildData->DepthMap.DepthSamples[Y * ShadowMapSizeX + X] значение LockedData[Y * RowPitchInPixels + X]
486 Записывает в LightComponentMapBuildData->DepthMap.ShadowMapSizeX значение ShadowMapSizeX
487 Записывает в LightComponentMapBuildData->DepthMap.ShadowMapSizeY значение ShadowMapSizeY
488 Обновляет WorldToLight операцией *= с FTranslationMatrix(-LightSpaceImportanceBounds.Min) * FScaleMatrix(FVector(1.0) / (LightSpaceImportanceBounds.Max - LightSpaceImportanceBounds.Min))
489 Записывает в LightComponentMapBuildData->DepthMap.WorldToLight значение WorldToLight
490 Вызывает DepthMapTextureReadback.Unlock()
492 Вызывает Scene.DestroyRayTracingScene()
```

<a id="sym-245970"></a>

## GPULightmass::FDirectionalLightRenderState::RenderStaticShadowDepthMap::__anon76fa94640102

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 457 · function

```
GPULightmass::FDirectionalLightRenderState::RenderStaticShadowDepthMap::__anon76fa94640102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 457–462

```
456 Захват лямбды — [PassParameters, RayGenShader, RayTracingPipelineState = Scene.RayTracingPipelineState, SBT = Scene.SBT]
458 Объявляет — FRHIBatchedShaderParameters& GlobalResources = RHICmdList.GetScratchShaderParameters();
459 Вызывает SetShaderParameters(GlobalResources, RayGenShader, *PassParameters)
461 Вызывает RHICmdList.RayTraceDispatch(RayTracingPipelineState, RayGenShader.GetRayTracingShader(), SBT, GlobalResources, PassParameters->ShadowMapSize.X, PassParameters->ShadowMapSize.Y)
```

<a id="sym-245971"></a>

## GPULightmass::FSpotLightRenderState::RenderStaticShadowDepthMap

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 495 · function

```
void GPULightmass::FSpotLightRenderState::RenderStaticShadowDepthMap(FRHICommandListImmediate & RHICmdList,FSceneRenderState & Scene)
```

AST · строки 495–613

```
497 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
498 Объявляет — FSceneUniformBuffer SceneUniforms;
500 Если (!Scene.SetupRayTracingScene(GraphBuilder, SceneUniforms))
502   Завершает вызов без значения
505 Объявляет — FVector XAxis, YAxis;
506 Вызывает Direction.FindBestAxisVectors(XAxis, YAxis)
508 Объявляет — FMatrix WorldToLight = FTranslationMatrix(-Position) * FBasisVectorMatrix(XAxis, YAxis, Direction, FVector4(0, 0, 0));
511 Объявляет — const float HalfCrossSectionLength = AttenuationRadius * FMath::Tan(FMath::Acos(SpotAngles.X));
513 Объявляет — const FBox LightSpaceImportanceBounds { FVector{-HalfCrossSectionLength, -HalfCrossSectionLength, 0}, FVector{HalfCrossSectionLength, HalfCrossSectionLength, AttenuationRadius}, };
519 Объявляет — const float ClampedResolutionScale = 1.0f;
520 Объявляет — const float StaticShadowDepthMapTransitionSampleDistanceX = 10;
521 Объявляет — const float StaticShadowDepthMapTransitionSampleDistanceY = 10;
523 Объявляет — int32 ShadowMapSizeX = FMath::TruncToInt(FMath::Max(HalfCrossSectionLength * ClampedResolutionScale / StaticShadowDepthMapTransitionSampleDistanceX, 4.0f));
524 Объявляет — int32 ShadowMapSizeY = ShadowMapSizeX;
526 Объявляет — const uint64 StaticShadowDepthMapMaxSamples = 16777216;
529 Если ((uint64)ShadowMapSizeX * (uint64)ShadowMapSizeY > StaticShadowDepthMapMaxSamples)
531   Объявляет — const float AspectRatio = ShadowMapSizeX / (float)ShadowMapSizeY;
532   Записывает в ShadowMapSizeY значение FMath::TruncToInt(FMath::Sqrt(StaticShadowDepthMapMaxSamples / AspectRatio))
533   Записывает в ShadowMapSizeX значение FMath::TruncToInt(StaticShadowDepthMapMaxSamples / (float)ShadowMapSizeY)
536 Объявляет — FRDGTextureRef DepthMapTexture = GraphBuilder.CreateTexture( FRDGTextureDesc::Create2D( FIntPoint{ShadowMapSizeX, ShadowMapSizeY}, PF_R16F, FClearValueBinding::DepthFar, ETextureCreateFlags::ShaderResource | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::UAV ), TEXT("GPULMStaticShadowDepthMap"));
544 Объявляет — const float MaxPossibleDistance = LightSpaceImportanceBounds.Max.Z - LightSpaceImportanceBounds.Min.Z;
545 Объявляет — const FMatrix LightToWorld = WorldToLight.InverseFast();
547 Объявляет — FStaticShadowDepthMapTracingRGS::FParameters* PassParameters = GraphBuilder.AllocParameters<FStaticShadowDepthMapTracingRGS::FParameters>();
548 Записывает в PassParameters->ViewUniformBuffer значение Scene.ReferenceView->ViewUniformBuffer
549 Записывает в PassParameters->TLAS значение Scene.RayTracingSceneSRV
550 Записывает в PassParameters->ShadowMapSize значение FIntPoint{ShadowMapSizeX, ShadowMapSizeY}
551 Записывает в PassParameters->StaticShadowDepthMapSuperSampleFactor значение 1
552 Записывает в PassParameters->LightSpaceImportanceBoundsMin значение FVector3f(LightSpaceImportanceBounds.Min)
553 Записывает в PassParameters->LightSpaceImportanceBoundsMax значение FVector3f(LightSpaceImportanceBounds.Max)
554 Записывает в PassParameters->LightToWorld значение FMatrix44f(LightToWorld)
555 Записывает в PassParameters->WorldToLight значение FMatrix44f(WorldToLight)
556 Записывает в PassParameters->MaxPossibleDistance значение MaxPossibleDistance
557 Записывает в PassParameters->DepthMapTexture значение GraphBuilder.CreateUAV(DepthMapTexture)
559 Объявляет — FStaticShadowDepthMapTracingRGS::FPermutationDomain PermutationVector;
560 Вызывает PermutationVector.Set<FStaticShadowDepthMapTracingRGS::FLightType>(1)
561 Объявляет — auto RayGenShader = GetGlobalShaderMap(GMaxRHIFeatureLevel)->GetShader<FStaticShadowDepthMapTracingRGS>(PermutationVector);
562 Вызывает ClearUnusedGraphResources(RayGenShader, PassParameters)
564 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("StaticShadowDepthMapTracing"), PassParameters, ERDGPassFlags::Compute, [PassParameters, RayGenShader, RayTracingPipelineState = Scene.RayTracingPipelineState, SBT = Scene.SBT](FRHICommandList& RHICmdList) { FRHIBatchedShaderParameters& GlobalResources = RHICmdList.GetScratchShaderParameters(); SetShaderParameters(GlobalResources, RayGenShader, *PassParameters); RHICmdList.RayTraceDispatch(RayTracingPipelineState, RayGenShader.GetRayTracingShader(), SBT, GlobalResources, PassParameters->ShadowMapSize.X, PassParameters->ShadowMapSize.Y); } )
577 Объявляет — FRHIGPUTextureReadback DepthMapTextureReadback(TEXT("GPULMStaticShadowDepthMapReadback"));
579 Вызывает AddEnqueueCopyPass(GraphBuilder, &DepthMapTextureReadback, DepthMapTexture)
581 Вызывает GraphBuilder.Execute()
583 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
585 Вызывает check(DepthMapTextureReadback.IsReady())
587 Объявляет — int32 RowPitchInPixels;
588 Объявляет — FFloat16* LockedData = (FFloat16*)DepthMapTextureReadback.Lock(RowPitchInPixels);
589 Вызывает LightComponentMapBuildData->DepthMap.Empty()
590 Вызывает LightComponentMapBuildData->DepthMap.DepthSamples.AddZeroed(ShadowMapSizeX * ShadowMapSizeY)
591 Цикл — for (int32 Y = 0; Y < ShadowMapSizeY; Y++)
593   Цикл — for (int32 X = 0; X < ShadowMapSizeX; X++)
595     Записывает в LightComponentMapBuildData->DepthMap.DepthSamples[Y * ShadowMapSizeX + X] значение LockedData[Y * RowPitchInPixels + X]
598 Записывает в LightComponentMapBuildData->DepthMap.ShadowMapSizeX значение ShadowMapSizeX
599 Записывает в LightComponentMapBuildData->DepthMap.ShadowMapSizeY значение ShadowMapSizeY
600 Обновляет WorldToLight операцией *= // Perspective projection sized to the spotlight cone с FPerspectiveMatrix(FMath::Acos(SpotAngles.X), 1, 1, 0, AttenuationRadius) // Convert from NDC to texture space, normalize Z * FMatrix( FPlane(.5, 0, 0, 0), FPlane(0, .5, 0, 0), FPlane(0, 0, 1.0 / LightSpaceImportanceBounds.Max.Z, 0), FPlane(.5, .5, 0, 1))
609 Записывает в LightComponentMapBuildData->DepthMap.WorldToLight значение WorldToLight
610 Вызывает DepthMapTextureReadback.Unlock()
612 Вызывает Scene.DestroyRayTracingScene()
```

<a id="sym-245972"></a>

## GPULightmass::FSpotLightRenderState::RenderStaticShadowDepthMap::__anon76fa94640202

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 569 · function

```
GPULightmass::FSpotLightRenderState::RenderStaticShadowDepthMap::__anon76fa94640202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 569–574

```
568 Захват лямбды — [PassParameters, RayGenShader, RayTracingPipelineState = Scene.RayTracingPipelineState, SBT = Scene.SBT]
570 Объявляет — FRHIBatchedShaderParameters& GlobalResources = RHICmdList.GetScratchShaderParameters();
571 Вызывает SetShaderParameters(GlobalResources, RayGenShader, *PassParameters)
573 Вызывает RHICmdList.RayTraceDispatch(RayTracingPipelineState, RayGenShader.GetRayTracingShader(), SBT, GlobalResources, PassParameters->ShadowMapSize.X, PassParameters->ShadowMapSize.Y)
```

<a id="sym-245973"></a>

## GPULightmass::FPointLightRenderState::RenderStaticShadowDepthMap

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 615 · function

```
void GPULightmass::FPointLightRenderState::RenderStaticShadowDepthMap(FRHICommandListImmediate & RHICmdList,FSceneRenderState & Scene)
```

AST · строки 615–707

```
617 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
618 Объявляет — FSceneUniformBuffer SceneUniforms;
620 Если (!Scene.SetupRayTracingScene(GraphBuilder, SceneUniforms))
622   Завершает вызов без значения
625 Объявляет — const float ClampedResolutionScale = 1.0f;
626 Объявляет — const float StaticShadowDepthMapTransitionSampleDistanceX = 10;
627 Объявляет — const float StaticShadowDepthMapTransitionSampleDistanceY = 10;
629 Объявляет — int32 ShadowMapSizeX = FMath::TruncToInt(FMath::Max(AttenuationRadius * 4 * ClampedResolutionScale / StaticShadowDepthMapTransitionSampleDistanceX, 4.0f));
630 Объявляет — int32 ShadowMapSizeY = ShadowMapSizeX;
632 Объявляет — const uint64 StaticShadowDepthMapMaxSamples = 16777216;
635 Если ((uint64)ShadowMapSizeX * (uint64)ShadowMapSizeY > StaticShadowDepthMapMaxSamples)
637   Объявляет — const float AspectRatio = ShadowMapSizeX / (float)ShadowMapSizeY;
638   Записывает в ShadowMapSizeY значение FMath::TruncToInt(FMath::Sqrt(StaticShadowDepthMapMaxSamples / AspectRatio))
639   Записывает в ShadowMapSizeX значение FMath::TruncToInt(StaticShadowDepthMapMaxSamples / (float)ShadowMapSizeY)
642 Объявляет — FRDGTextureRef DepthMapTexture = GraphBuilder.CreateTexture( FRDGTextureDesc::Create2D( FIntPoint{ShadowMapSizeX, ShadowMapSizeY}, PF_R16F, FClearValueBinding::DepthFar, ETextureCreateFlags::ShaderResource | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::UAV ), TEXT("GPULMStaticShadowDepthMap"));
650 Объявляет — FStaticShadowDepthMapTracingRGS::FParameters* PassParameters = GraphBuilder.AllocParameters<FStaticShadowDepthMapTracingRGS::FParameters>();
651 Записывает в PassParameters->ViewUniformBuffer значение Scene.ReferenceView->ViewUniformBuffer
652 Записывает в PassParameters->TLAS значение Scene.RayTracingSceneSRV
653 Записывает в PassParameters->ShadowMapSize значение FIntPoint{ShadowMapSizeX, ShadowMapSizeY}
654 Записывает в PassParameters->StaticShadowDepthMapSuperSampleFactor значение 1
655 Записывает в PassParameters->LightSpaceImportanceBoundsMin значение FVector3f{EForceInit::ForceInitToZero}
656 Записывает в PassParameters->LightSpaceImportanceBoundsMax значение FVector3f{EForceInit::ForceInitToZero}
657 Записывает в PassParameters->LightToWorld значение FTranslationMatrix44f(FVector3f(Position))
658 Записывает в PassParameters->WorldToLight значение FTranslationMatrix44f(-FVector3f(Position))
659 Записывает в PassParameters->MaxPossibleDistance значение AttenuationRadius
660 Записывает в PassParameters->DepthMapTexture значение GraphBuilder.CreateUAV(DepthMapTexture)
662 Объявляет — FStaticShadowDepthMapTracingRGS::FPermutationDomain PermutationVector;
663 Вызывает PermutationVector.Set<FStaticShadowDepthMapTracingRGS::FLightType>(2)
664 Объявляет — auto RayGenShader = GetGlobalShaderMap(GMaxRHIFeatureLevel)->GetShader<FStaticShadowDepthMapTracingRGS>(PermutationVector);
665 Вызывает ClearUnusedGraphResources(RayGenShader, PassParameters)
667 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("StaticShadowDepthMapTracing"), PassParameters, ERDGPassFlags::Compute, [PassParameters, RayGenShader, RayTracingPipelineState = Scene.RayTracingPipelineState, SBT = Scene.SBT](FRHICommandList& RHICmdList) { FRHIBatchedShaderParameters& GlobalResources = RHICmdList.GetScratchShaderParameters(); SetShaderParameters(GlobalResources, RayGenShader, *PassParameters); RHICmdList.RayTraceDispatch(RayTracingPipelineState, RayGenShader.GetRayTracingShader(), SBT, GlobalResources, PassParameters->ShadowMapSize.X, PassParameters->ShadowMapSize.Y); } )
680 Объявляет — FRHIGPUTextureReadback DepthMapTextureReadback(TEXT("GPULMStaticShadowDepthMapReadback"));
682 Вызывает AddEnqueueCopyPass(GraphBuilder, &DepthMapTextureReadback, DepthMapTexture)
684 Вызывает GraphBuilder.Execute()
686 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
688 Вызывает check(DepthMapTextureReadback.IsReady())
690 Объявляет — int32 RowPitchInPixels;
691 Объявляет — FFloat16* LockedData = (FFloat16*)DepthMapTextureReadback.Lock(RowPitchInPixels);
692 Вызывает LightComponentMapBuildData->DepthMap.Empty()
693 Вызывает LightComponentMapBuildData->DepthMap.DepthSamples.AddZeroed(ShadowMapSizeX * ShadowMapSizeY)
694 Цикл — for (int32 Y = 0; Y < ShadowMapSizeY; Y++)
696   Цикл — for (int32 X = 0; X < ShadowMapSizeX; X++)
698     Записывает в LightComponentMapBuildData->DepthMap.DepthSamples[Y * ShadowMapSizeX + X] значение LockedData[Y * RowPitchInPixels + X]
701 Записывает в LightComponentMapBuildData->DepthMap.ShadowMapSizeX значение ShadowMapSizeX
702 Записывает в LightComponentMapBuildData->DepthMap.ShadowMapSizeY значение ShadowMapSizeY
703 Записывает в LightComponentMapBuildData->DepthMap.WorldToLight значение FMatrix::Identity
704 Вызывает DepthMapTextureReadback.Unlock()
706 Вызывает Scene.DestroyRayTracingScene()
```

<a id="sym-245974"></a>

## GPULightmass::FPointLightRenderState::RenderStaticShadowDepthMap::__anon76fa94640302

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 672 · function

```
GPULightmass::FPointLightRenderState::RenderStaticShadowDepthMap::__anon76fa94640302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 672–677

```
671 Захват лямбды — [PassParameters, RayGenShader, RayTracingPipelineState = Scene.RayTracingPipelineState, SBT = Scene.SBT]
673 Объявляет — FRHIBatchedShaderParameters& GlobalResources = RHICmdList.GetScratchShaderParameters();
674 Вызывает SetShaderParameters(GlobalResources, RayGenShader, *PassParameters)
676 Вызывает RHICmdList.RayTraceDispatch(RayTracingPipelineState, RayGenShader.GetRayTracingShader(), SBT, GlobalResources, PassParameters->ShadowMapSize.X, PassParameters->ShadowMapSize.Y)
```

<a id="sym-245975"></a>

## GPULightmass::FRectLightRenderState::RenderStaticShadowDepthMap

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 709 · function

```
void GPULightmass::FRectLightRenderState::RenderStaticShadowDepthMap(FRHICommandListImmediate & RHICmdList,FSceneRenderState & Scene)
```

AST · строки 709–801

```
711 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
712 Объявляет — FSceneUniformBuffer SceneUniforms;
714 Если (!Scene.SetupRayTracingScene(GraphBuilder, SceneUniforms))
716   Завершает вызов без значения
719 Объявляет — const float ClampedResolutionScale = 1.0f;
720 Объявляет — const float StaticShadowDepthMapTransitionSampleDistanceX = 10;
721 Объявляет — const float StaticShadowDepthMapTransitionSampleDistanceY = 10;
723 Объявляет — int32 ShadowMapSizeX = FMath::TruncToInt(FMath::Max(AttenuationRadius * 4 * ClampedResolutionScale / StaticShadowDepthMapTransitionSampleDistanceX, 4.0f));
724 Объявляет — int32 ShadowMapSizeY = ShadowMapSizeX;
726 Объявляет — const uint64 StaticShadowDepthMapMaxSamples = 16777216;
729 Если ((uint64)ShadowMapSizeX * (uint64)ShadowMapSizeY > StaticShadowDepthMapMaxSamples)
731   Объявляет — const float AspectRatio = ShadowMapSizeX / (float)ShadowMapSizeY;
732   Записывает в ShadowMapSizeY значение FMath::TruncToInt(FMath::Sqrt(StaticShadowDepthMapMaxSamples / AspectRatio))
733   Записывает в ShadowMapSizeX значение FMath::TruncToInt(StaticShadowDepthMapMaxSamples / (float)ShadowMapSizeY)
736 Объявляет — FRDGTextureRef DepthMapTexture = GraphBuilder.CreateTexture( FRDGTextureDesc::Create2D( FIntPoint{ShadowMapSizeX, ShadowMapSizeY}, PF_R16F, FClearValueBinding::DepthFar, ETextureCreateFlags::ShaderResource | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::UAV ), TEXT("GPULMStaticShadowDepthMap"));
744 Объявляет — FStaticShadowDepthMapTracingRGS::FParameters* PassParameters = GraphBuilder.AllocParameters<FStaticShadowDepthMapTracingRGS::FParameters>();
745 Записывает в PassParameters->ViewUniformBuffer значение Scene.ReferenceView->ViewUniformBuffer
746 Записывает в PassParameters->TLAS значение Scene.RayTracingSceneSRV
747 Записывает в PassParameters->ShadowMapSize значение FIntPoint{ShadowMapSizeX, ShadowMapSizeY}
748 Записывает в PassParameters->StaticShadowDepthMapSuperSampleFactor значение 1
749 Записывает в PassParameters->LightSpaceImportanceBoundsMin значение FVector3f{EForceInit::ForceInitToZero}
750 Записывает в PassParameters->LightSpaceImportanceBoundsMax значение FVector3f{EForceInit::ForceInitToZero}
751 Записывает в PassParameters->LightToWorld значение FTranslationMatrix44f(FVector3f(Position))
752 Записывает в PassParameters->WorldToLight значение FTranslationMatrix44f(-FVector3f(Position))
753 Записывает в PassParameters->MaxPossibleDistance значение AttenuationRadius
754 Записывает в PassParameters->DepthMapTexture значение GraphBuilder.CreateUAV(DepthMapTexture)
756 Объявляет — FStaticShadowDepthMapTracingRGS::FPermutationDomain PermutationVector;
757 Вызывает PermutationVector.Set<FStaticShadowDepthMapTracingRGS::FLightType>(2)
758 Объявляет — auto RayGenShader = GetGlobalShaderMap(GMaxRHIFeatureLevel)->GetShader<FStaticShadowDepthMapTracingRGS>(PermutationVector);
759 Вызывает ClearUnusedGraphResources(RayGenShader, PassParameters)
761 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("StaticShadowDepthMapTracing"), PassParameters, ERDGPassFlags::Compute, [PassParameters, RayGenShader, RayTracingPipelineState = Scene.RayTracingPipelineState, SBT = Scene.SBT](FRHICommandList& RHICmdList) { FRHIBatchedShaderParameters& GlobalResources = RHICmdList.GetScratchShaderParameters(); SetShaderParameters(GlobalResources, RayGenShader, *PassParameters); RHICmdList.RayTraceDispatch(RayTracingPipelineState, RayGenShader.GetRayTracingShader(), SBT, GlobalResources, PassParameters->ShadowMapSize.X, PassParameters->ShadowMapSize.Y); } )
774 Объявляет — FRHIGPUTextureReadback DepthMapTextureReadback(TEXT("GPULMStaticShadowDepthMapReadback"));
776 Вызывает AddEnqueueCopyPass(GraphBuilder, &DepthMapTextureReadback, DepthMapTexture)
778 Вызывает GraphBuilder.Execute()
780 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
782 Вызывает check(DepthMapTextureReadback.IsReady())
784 Объявляет — int32 RowPitchInPixels;
785 Объявляет — FFloat16* LockedData = (FFloat16*)DepthMapTextureReadback.Lock(RowPitchInPixels);
786 Вызывает LightComponentMapBuildData->DepthMap.Empty()
787 Вызывает LightComponentMapBuildData->DepthMap.DepthSamples.AddZeroed(ShadowMapSizeX * ShadowMapSizeY)
788 Цикл — for (int32 Y = 0; Y < ShadowMapSizeY; Y++)
790   Цикл — for (int32 X = 0; X < ShadowMapSizeX; X++)
792     Записывает в LightComponentMapBuildData->DepthMap.DepthSamples[Y * ShadowMapSizeX + X] значение LockedData[Y * RowPitchInPixels + X]
795 Записывает в LightComponentMapBuildData->DepthMap.ShadowMapSizeX значение ShadowMapSizeX
796 Записывает в LightComponentMapBuildData->DepthMap.ShadowMapSizeY значение ShadowMapSizeY
797 Записывает в LightComponentMapBuildData->DepthMap.WorldToLight значение FMatrix::Identity
798 Вызывает DepthMapTextureReadback.Unlock()
800 Вызывает Scene.DestroyRayTracingScene()
```

<a id="sym-245976"></a>

## GPULightmass::FRectLightRenderState::RenderStaticShadowDepthMap::__anon76fa94640402

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.cpp, строка 766 · function

```
GPULightmass::FRectLightRenderState::RenderStaticShadowDepthMap::__anon76fa94640402(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 766–771

```
765 Захват лямбды — [PassParameters, RayGenShader, RayTracingPipelineState = Scene.RayTracingPipelineState, SBT = Scene.SBT]
767 Объявляет — FRHIBatchedShaderParameters& GlobalResources = RHICmdList.GetScratchShaderParameters();
768 Вызывает SetShaderParameters(GlobalResources, RayGenShader, *PassParameters)
770 Вызывает RHICmdList.RayTraceDispatch(RayTracingPipelineState, RayGenShader.GetRayTracingShader(), SBT, GlobalResources, PassParameters->ShadowMapSize.X, PassParameters->ShadowMapSize.Y)
```

<a id="sym-245977"></a>

## FLightShaderConstants::FLightShaderConstants

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 34 · prototype

```
FLightShaderConstants::FLightShaderConstants()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-245978"></a>

## FLightShaderConstants::FLightShaderConstants

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 36 · function

```
FLightShaderConstants::FLightShaderConstants(const FLightRenderParameters & LightShaderParameters)
```

AST · строки 36–55

```
38 Объявляет — const FDFVector3 AbsoluteWorldPosition(LightShaderParameters.WorldPosition);
40 Записывает в PositionHigh значение AbsoluteWorldPosition.High
41 Записывает в InvRadius значение LightShaderParameters.InvRadius
42 Записывает в Color значение FVector3f(LightShaderParameters.Color)
43 Записывает в FalloffExponent значение LightShaderParameters.FalloffExponent
44 Записывает в Direction значение LightShaderParameters.Direction
45 Записывает в SpecularScale значение LightShaderParameters.SpecularScale
46 Записывает в DiffuseScale значение LightShaderParameters.DiffuseScale
47 Записывает в Tangent значение LightShaderParameters.Tangent
48 Записывает в SourceRadius значение LightShaderParameters.SourceRadius
49 Записывает в PositionLow значение AbsoluteWorldPosition.Low
50 Записывает в SourceLength значение LightShaderParameters.SourceLength
51 Записывает в SpotAngles значение LightShaderParameters.SpotAngles
52 Записывает в SoftSourceRadius значение LightShaderParameters.SoftSourceRadius
53 Записывает в RectLightBarnCosAngle значение LightShaderParameters.RectLightBarnCosAngle
54 Записывает в RectLightBarnLength значение LightShaderParameters.RectLightBarnLength
```

<a id="sym-245979"></a>

## GPULightmass::FLocalLightBuildInfo::FLocalLightBuildInfo

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 70 · prototype

```
GPULightmass::FLocalLightBuildInfo::FLocalLightBuildInfo(ULightComponent * LightComponent)
```

[Разбор связанной реализации](symbols-0246.md#sym-245946)

<a id="sym-245980"></a>

## GPULightmass::FLocalLightBuildInfo::~FLocalLightBuildInfo

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 71 · function

```
GPULightmass::FLocalLightBuildInfo::~FLocalLightBuildInfo()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-245981"></a>

## GPULightmass::FLocalLightBuildInfo::FLocalLightBuildInfo

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 72 · prototype

```
GPULightmass::FLocalLightBuildInfo::FLocalLightBuildInfo(FLocalLightBuildInfo && In)
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-245982"></a>

## GPULightmass::FLocalLightBuildInfo::AffectsBounds

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 81 · prototype

```
bool GPULightmass::FLocalLightBuildInfo::AffectsBounds(const FBoxSphereBounds & InBounds) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-245983"></a>

## GPULightmass::FLocalLightBuildInfo::GetComponentUObject

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 82 · prototype

```
ULightComponent * GPULightmass::FLocalLightBuildInfo::GetComponentUObject() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-245984"></a>

## GPULightmass::FLocalLightBuildInfo::CastsStationaryShadow

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 83 · function

```
bool GPULightmass::FLocalLightBuildInfo::CastsStationaryShadow()
```

AST · строки 83–83

```
83 Возвращает bStationary && bCastShadow
```

<a id="sym-245985"></a>

## GPULightmass::FLocalLightBuildInfo::AllocateMapBuildData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 85 · prototype

```
void GPULightmass::FLocalLightBuildInfo::AllocateMapBuildData(ULevel * StorageLevel)
```

[Разбор связанной реализации](symbols-0247.md#sym-246104)

<a id="sym-245986"></a>

## GPULightmass::FLocalLightRenderState::FLocalLightRenderState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 90 · prototype

```
GPULightmass::FLocalLightRenderState::FLocalLightRenderState(ULightComponent * LightComponent)
```

[Разбор связанной реализации](symbols-0246.md#sym-245947)

<a id="sym-245987"></a>

## GPULightmass::FLocalLightRenderState::RenderThreadInit

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 91 · prototype

```
void GPULightmass::FLocalLightRenderState::RenderThreadInit()
```

[Разбор связанной реализации](symbols-0246.md#sym-245948)

<a id="sym-245988"></a>

## GPULightmass::FLocalLightRenderState::RenderThreadFinalize

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 92 · prototype

```
void GPULightmass::FLocalLightRenderState::RenderThreadFinalize()
```

[Разбор связанной реализации](symbols-0246.md#sym-245950)

<a id="sym-245989"></a>

## GPULightmass::FLocalLightRenderState::~FLocalLightRenderState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 93 · function

```
GPULightmass::FLocalLightRenderState::~FLocalLightRenderState()
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-245990"></a>

## GPULightmass::FLocalLightRenderState::GetIESAtlasIndex

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 101 · prototype

```
float GPULightmass::FLocalLightRenderState::GetIESAtlasIndex() const
```

[Разбор связанной реализации](symbols-0246.md#sym-245949)

<a id="sym-245991"></a>

## GPULightmass::FLocalLightRenderState::GetLightShaderParameters

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 105 · prototype

```
FLightRenderParameters GPULightmass::FLocalLightRenderState::GetLightShaderParameters() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-245992"></a>

## GPULightmass::FLocalLightRenderState::RenderStaticShadowDepthMap

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 106 · function

```
void GPULightmass::FLocalLightRenderState::RenderStaticShadowDepthMap(FRHICommandListImmediate & RHICmdList,class FSceneRenderState & RenderState)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-245993"></a>

## GPULightmass::FLightBuildInfoRef::FLightBuildInfoRef

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 114 · function

```
GPULightmass::FLightBuildInfoRef::FLightBuildInfoRef(FLightArrayBase & LightArray,TArray<TSet<RefAddr>> & Refs,TSparseArray<int32> & RefAllocator,int32 ElementId)
```

AST · строки 114–121

```
119 Инициализирует — : FGenericEntityRef(ElementId, Refs, RefAllocator) , LightArray(LightArray)
121 Пустое тело функции.
```

<a id="sym-245994"></a>

## GPULightmass::FLightBuildInfoRef::RemoveFromAray

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 123 · prototype

```
void GPULightmass::FLightBuildInfoRef::RemoveFromAray()
```

[Разбор связанной реализации](symbols-0246.md#sym-245943)

<a id="sym-245995"></a>

## GPULightmass::FLightBuildInfoRef::Resolve

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 124 · prototype

```
FLocalLightBuildInfo & GPULightmass::FLightBuildInfoRef::Resolve()
```

[Разбор связанной реализации](symbols-0246.md#sym-245944)

<a id="sym-245996"></a>

## GPULightmass::FLightRenderStateRef::FLightRenderStateRef

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 138 · function

```
GPULightmass::FLightRenderStateRef::FLightRenderStateRef(FLightRenderStateArrayBase & LightArray,TArray<TSet<RefAddr>> & Refs,TSparseArray<int32> & RefAllocator,int32 ElementId)
```

AST · строки 138–145

```
143 Инициализирует — : FGenericEntityRef(ElementId, Refs, RefAllocator) , LightRenderStateArray(LightArray)
145 Пустое тело функции.
```

<a id="sym-245997"></a>

## GPULightmass::FLightRenderStateRef::FLightRenderStateRef

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 147 · function

```
GPULightmass::FLightRenderStateRef::FLightRenderStateRef(FLightRenderStateArrayBase & LightArray,const FGenericEntityRef & InRef)
```

AST · строки 147–150

```
148 Инициализирует — : FGenericEntityRef(InRef) , LightRenderStateArray(LightArray)
150 Пустое тело функции.
```

<a id="sym-245998"></a>

## GPULightmass::FLightRenderStateRef::Resolve

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 152 · prototype

```
FLocalLightRenderState & GPULightmass::FLightRenderStateRef::Resolve()
```

[Разбор связанной реализации](symbols-0246.md#sym-245945)

<a id="sym-245999"></a>

## GPULightmass::FDirectionalLightBuildInfo::FDirectionalLightBuildInfo

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 163 · prototype

```
GPULightmass::FDirectionalLightBuildInfo::FDirectionalLightBuildInfo(UDirectionalLightComponent * DirectionalLightComponent)
```

[Разбор связанной реализации](symbols-0246.md#sym-245951)

<a id="sym-246000"></a>

## GPULightmass::FDirectionalLightBuildInfo::GetComponentUObject

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 167 · function

```
ULightComponent * GPULightmass::FDirectionalLightBuildInfo::GetComponentUObject() const
```

AST · строки 167–167

```
167 Возвращает ComponentUObject
```

